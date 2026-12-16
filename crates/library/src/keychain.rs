use anyhow::{bail, Context, Result};

pub const ACCOUNT: &str = "openyourdesign";

pub fn service(provider: &str) -> Result<&'static str> {
    match provider {
        "openai" => Ok("app.openyourdesign.openai"),
        "anthropic" => Ok("app.openyourdesign.anthropic"),
        _ => bail!("This provider does not store an API key"),
    }
}

#[cfg(target_os = "macos")]
pub fn store(provider: &str, secret: &str) -> Result<()> {
    validate(secret)?;
    let service = service(provider)?;
    security_framework::passwords::set_generic_password(service, ACCOUNT, secret.as_bytes())
        .context("Could not save the key in the macOS Keychain")?;
    Ok(())
}

#[cfg(not(target_os = "macos"))]
pub fn store(_provider: &str, _secret: &str) -> Result<()> {
    bail!("Keychain storage is available on macOS")
}

#[cfg(target_os = "macos")]
pub fn present(provider: &str) -> bool {
    let Ok(service) = service(provider) else {
        return false;
    };
    security_framework::passwords::get_generic_password(service, ACCOUNT).is_ok()
}

#[cfg(not(target_os = "macos"))]
pub fn present(_provider: &str) -> bool {
    false
}

#[cfg(target_os = "macos")]
pub fn load(provider: &str) -> Result<String> {
    let service = service(provider)?;
    let bytes = security_framework::passwords::get_generic_password(service, ACCOUNT)
        .context("API key is not in the Keychain")?;
    let secret = String::from_utf8(bytes).context("API key is not valid text")?;
    validate(&secret)?;
    Ok(secret)
}

#[cfg(not(target_os = "macos"))]
pub fn load(_provider: &str) -> Result<String> {
    bail!("Keychain storage is available on macOS")
}

#[cfg(target_os = "macos")]
pub fn remove(provider: &str) -> Result<()> {
    let service = service(provider)?;
    security_framework::passwords::delete_generic_password(service, ACCOUNT)
        .context("Could not remove the key from the Keychain")?;
    Ok(())
}

#[cfg(not(target_os = "macos"))]
pub fn remove(_provider: &str) -> Result<()> {
    bail!("Keychain storage is available on macOS")
}

fn validate(secret: &str) -> Result<()> {
    if secret.len() < 8 || secret.len() > 400 || secret.chars().any(char::is_control) {
        bail!("Enter the API key issued by the provider");
    }
    Ok(())
}
