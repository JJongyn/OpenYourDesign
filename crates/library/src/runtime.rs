use anyhow::{bail, Context, Result};
use std::{
    io::{Read, Write},
    os::unix::process::CommandExt,
    process::{Child, Command, ExitStatus, Stdio},
    sync::{
        atomic::{AtomicBool, Ordering},
        Arc,
    },
    time::{Duration, Instant},
};

pub const ENV_ALLOW: &[&str] = &[
    "HOME", "USER", "LOGNAME", "PATH", "TMPDIR", "LANG", "LC_ALL", "LC_CTYPE", "TERM",
];

const ENV_DENY: &[&str] = &[
    "OPENAI_API_KEY",
    "ANTHROPIC_API_KEY",
    "CODEX_API_KEY",
    "GH_TOKEN",
    "GITHUB_TOKEN",
    "AWS_ACCESS_KEY_ID",
    "AWS_SECRET_ACCESS_KEY",
    "SSH_AUTH_SOCK",
    "DATABASE_URL",
];

pub fn scrub_env(vars: impl IntoIterator<Item = (String, String)>) -> Vec<(String, String)> {
    vars.into_iter()
        .filter(|(key, _)| ENV_ALLOW.contains(&key.as_str()) && !ENV_DENY.contains(&key.as_str()))
        .collect()
}

pub struct Group(Child);

impl Group {
    pub fn spawn(command: &mut Command) -> Result<Self> {
        Self::spawn_with_input(command, None)
    }

    fn spawn_with_input(command: &mut Command, input: Option<&[u8]>) -> Result<Self> {
        let child = command
            .stdin(if input.is_some() {
                Stdio::piped()
            } else {
                Stdio::null()
            })
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .process_group(0)
            .spawn()
            .context("Could not start the supervised process")?;
        let mut child = child;
        if let Some(input) = input {
            if let Some(mut stdin) = child.stdin.take() {
                stdin.write_all(input)?;
            }
        }
        Ok(Self(child))
    }

    pub fn id(&self) -> u32 {
        self.0.id()
    }

    pub fn wait(&mut self, timeout: Duration, cancel: &AtomicBool) -> Result<ExitStatus> {
        let start = Instant::now();
        loop {
            if cancel.load(Ordering::Relaxed) {
                self.stop();
                bail!("Cancelled");
            }
            if let Some(status) = self.0.try_wait()? {
                return Ok(status);
            }
            if start.elapsed() > timeout {
                self.stop();
                bail!("Timed out");
            }
            std::thread::sleep(Duration::from_millis(30));
        }
    }

    pub fn stop(&mut self) {
        unsafe { libc::kill(-(self.0.id() as i32), libc::SIGKILL) };
        let _ = self.0.wait();
    }
}

impl Drop for Group {
    fn drop(&mut self) {
        self.stop();
    }
}

pub fn run_command(
    program: &std::path::Path,
    args: &[&str],
    cwd: &std::path::Path,
    env: &[(String, String)],
    timeout: Duration,
    cancel: &AtomicBool,
) -> Result<(ExitStatus, Vec<u8>, Vec<u8>)> {
    run_command_with_input(program, args, cwd, env, &[], timeout, cancel)
}

pub fn run_command_with_input(
    program: &std::path::Path,
    args: &[&str],
    cwd: &std::path::Path,
    env: &[(String, String)],
    input: &[u8],
    timeout: Duration,
    cancel: &AtomicBool,
) -> Result<(ExitStatus, Vec<u8>, Vec<u8>)> {
    let mut command = Command::new(program);
    command
        .args(args)
        .current_dir(cwd)
        .env_clear()
        .envs(scrub_env(env.iter().cloned()));
    let mut group = Group::spawn_with_input(&mut command, Some(input))?;
    fn drain(
        mut pipe: impl Read + Send + 'static,
    ) -> std::thread::JoinHandle<std::io::Result<Vec<u8>>> {
        std::thread::spawn(move || {
            let mut output = Vec::new();
            (&mut pipe).take(64 * 1024).read_to_end(&mut output)?;
            std::io::copy(&mut pipe, &mut std::io::sink())?;
            Ok(output)
        })
    }
    let stdout = drain(group.0.stdout.take().context("Missing process stdout")?);
    let stderr = drain(group.0.stderr.take().context("Missing process stderr")?);
    let status = group.wait(timeout, cancel)?;
    drop(group);
    let stdout = stdout
        .join()
        .map_err(|_| anyhow::anyhow!("Process stdout reader interrupted"))??;
    let stderr = stderr
        .join()
        .map_err(|_| anyhow::anyhow!("Process stderr reader interrupted"))??;
    Ok((status, stdout, stderr))
}

pub fn shared_flag() -> Arc<AtomicBool> {
    Arc::new(AtomicBool::new(false))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn scrub_drops_secrets_and_keeps_the_allowlist() {
        let cleaned = scrub_env([
            ("HOME".into(), "/Users/example".into()),
            ("OPENAI_API_KEY".into(), "sk-test-should-not-pass".into()),
            ("GITHUB_TOKEN".into(), "ghp-test".into()),
            ("SECRET".into(), "value".into()),
            ("PATH".into(), "/usr/bin".into()),
        ]);
        let keys: Vec<_> = cleaned.iter().map(|(key, _)| key.as_str()).collect();
        assert_eq!(keys, ["HOME", "PATH"]);
        assert!(!cleaned.iter().any(|(_, value)| value.contains("sk-test")));
    }

    #[test]
    fn child_environment_excludes_secret_variables() -> Result<()> {
        let dir = tempfile::tempdir()?;
        let env = vec![
            ("HOME".into(), dir.path().display().to_string()),
            ("PATH".into(), "/usr/bin:/bin".into()),
            ("OPENAI_API_KEY".into(), "sk-test-should-not-pass".into()),
            ("OYD_SCRUB_SENTINEL".into(), "sentinel-value".into()),
        ];
        let (status, stdout, _) = run_command(
            std::path::Path::new("/usr/bin/env"),
            &[],
            dir.path(),
            &env,
            Duration::from_secs(3),
            &AtomicBool::new(false),
        )?;
        assert!(status.success());
        let text = String::from_utf8_lossy(&stdout);
        assert!(text.contains("HOME="));
        assert!(!text.contains("OPENAI_API_KEY"));
        assert!(!text.contains("sentinel-value"));
        assert!(!text.contains("OYD_SCRUB_SENTINEL"));
        Ok(())
    }

    #[test]
    fn cancellation_stops_the_child_process() -> Result<()> {
        let dir = tempfile::tempdir()?;
        let error = run_command(
            std::path::Path::new("/bin/sleep"),
            &["30"],
            dir.path(),
            &[],
            Duration::from_secs(5),
            &AtomicBool::new(true),
        )
        .unwrap_err();
        assert!(error.to_string().contains("Cancelled"));
        Ok(())
    }

    #[test]
    fn supervised_command_receives_bounded_protocol_input() -> Result<()> {
        let dir = tempfile::tempdir()?;
        let (status, stdout, _) = run_command_with_input(
            std::path::Path::new("/bin/cat"),
            &[],
            dir.path(),
            &[],
            b"model-list-request\n",
            Duration::from_secs(3),
            &AtomicBool::new(false),
        )?;
        assert!(status.success());
        assert_eq!(stdout, b"model-list-request\n");
        Ok(())
    }
}
