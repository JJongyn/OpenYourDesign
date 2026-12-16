use crate::policy::{blocked_name, literal_ip, select_address};
use anyhow::{bail, Context, Result};
use std::{
    io::{Read, Write},
    net::{IpAddr, Shutdown, TcpListener, TcpStream},
    sync::{
        atomic::{AtomicBool, AtomicUsize, Ordering},
        Arc,
    },
    thread,
    time::{Duration, Instant},
};

#[derive(Clone, Debug, Default)]
pub struct ProxyStats {
    pub blocked: usize,
    pub allowed: usize,
}

pub struct Proxy {
    port: u16,
    shutdown: Arc<AtomicBool>,
    blocked: Arc<AtomicUsize>,
    allowed: Arc<AtomicUsize>,
    thread: Option<thread::JoinHandle<()>>,
}

impl Proxy {
    pub fn start() -> Result<Self> {
        let listener =
            TcpListener::bind("127.0.0.1:0").context("Could not bind the egress proxy")?;
        let port = listener.local_addr()?.port();
        let shutdown = Arc::new(AtomicBool::new(false));
        let blocked = Arc::new(AtomicUsize::new(0));
        let allowed = Arc::new(AtomicUsize::new(0));
        let flag = shutdown.clone();
        let blocked_count = blocked.clone();
        let allowed_count = allowed.clone();
        let thread = thread::spawn(move || serve(listener, flag, blocked_count, allowed_count));
        Ok(Self {
            port,
            shutdown,
            blocked,
            allowed,
            thread: Some(thread),
        })
    }

    pub fn port(&self) -> u16 {
        self.port
    }

    pub fn url(&self) -> String {
        format!("http://127.0.0.1:{}", self.port)
    }

    pub fn stats(&self) -> ProxyStats {
        ProxyStats {
            blocked: self.blocked.load(Ordering::Relaxed),
            allowed: self.allowed.load(Ordering::Relaxed),
        }
    }
}

impl Drop for Proxy {
    fn drop(&mut self) {
        self.shutdown.store(true, Ordering::Relaxed);
        let _ = TcpStream::connect(("127.0.0.1", self.port));
        if let Some(thread) = self.thread.take() {
            let _ = thread.join();
        }
    }
}

fn serve(
    listener: TcpListener,
    shutdown: Arc<AtomicBool>,
    blocked: Arc<AtomicUsize>,
    allowed: Arc<AtomicUsize>,
) {
    let _ = listener.set_nonblocking(false);
    while !shutdown.load(Ordering::Relaxed) {
        match listener.accept() {
            Ok((stream, peer)) => {
                if shutdown.load(Ordering::Relaxed) {
                    break;
                }
                if !peer.ip().is_loopback() {
                    continue;
                }
                let blocked = blocked.clone();
                let allowed = allowed.clone();
                thread::spawn(move || {
                    let _ = handle(stream, &blocked, &allowed);
                });
            }
            Err(_) => break,
        }
    }
}

fn handle(mut client: TcpStream, blocked: &AtomicUsize, allowed: &AtomicUsize) -> Result<()> {
    client.set_read_timeout(Some(Duration::from_secs(8)))?;
    let header = read_header(&mut client)?;
    let mut lines = header.split("\r\n");
    let request = lines.next().unwrap_or_default();
    let mut parts = request.split_whitespace();
    let method = parts.next().unwrap_or_default();
    let target = parts.next().unwrap_or_default();
    let (host, port) = if method == "CONNECT" {
        split_host(target)?
    } else if method == "GET" || method == "HEAD" {
        let url = url::Url::parse(target).context("The proxy only accepts absolute HTTP URLs")?;
        let host = url.host_str().context("Missing host")?.to_owned();
        let port = url.port().unwrap_or(80);
        (host, port)
    } else {
        blocked.fetch_add(1, Ordering::Relaxed);
        return reject(&mut client, "405 Method Not Allowed");
    };
    if let Err(error) = authorize(&host, port) {
        blocked.fetch_add(1, Ordering::Relaxed);
        let _ = error;
        return reject(&mut client, "403 Forbidden");
    }
    let address = dial(&host, port)?;
    let mut upstream = TcpStream::connect_timeout(&address, Duration::from_secs(8))
        .context("Could not connect to the public origin")?;
    if upstream.peer_addr()?.ip() != address.ip() {
        blocked.fetch_add(1, Ordering::Relaxed);
        return reject(&mut client, "403 Forbidden");
    }
    allowed.fetch_add(1, Ordering::Relaxed);
    upstream.set_nodelay(true)?;
    client.set_nodelay(true)?;
    if method == "CONNECT" {
        client.write_all(b"HTTP/1.1 200 Connection Established\r\n\r\n")?;
        relay(client, upstream)
    } else {
        let path = url::Url::parse(target)
            .map(|url| url.path().to_owned())
            .unwrap_or_else(|_| "/".into());
        let query = url::Url::parse(target)
            .ok()
            .and_then(|url| url.query().map(|q| format!("?{q}")))
            .unwrap_or_default();
        let mut forwarded = format!("{method} {path}{query} HTTP/1.1\r\n");
        for line in lines {
            let lower = line.to_ascii_lowercase();
            if line.is_empty() || lower.starts_with("proxy-") {
                continue;
            }
            forwarded.push_str(line);
            forwarded.push_str("\r\n");
        }
        if !forwarded.to_ascii_lowercase().contains("\r\nhost:") {
            forwarded.push_str(&format!("Host: {host}\r\n"));
        }
        forwarded.push_str("\r\n");
        upstream.write_all(forwarded.as_bytes())?;
        relay(client, upstream)
    }
}

fn authorize(host: &str, port: u16) -> Result<()> {
    if blocked_name(host) {
        bail!("blocked");
    }
    if let Some(ip) = literal_ip(host) {
        select_address(host, port, &[ip])?;
        return Ok(());
    }
    let answers = resolve(host)?;
    select_address(host, port, &answers)?;
    Ok(())
}

fn dial(host: &str, port: u16) -> Result<std::net::SocketAddr> {
    if let Some(ip) = literal_ip(host) {
        return select_address(host, port, &[ip]);
    }
    select_address(host, port, &resolve(host)?)
}

fn resolve(host: &str) -> Result<Vec<IpAddr>> {
    use std::net::ToSocketAddrs;
    let answers = (host, 0)
        .to_socket_addrs()
        .context("Could not resolve the host")?
        .map(|address| address.ip())
        .collect::<Vec<_>>();
    if answers.is_empty() {
        bail!("DNS returned no addresses");
    }
    Ok(answers)
}

fn split_host(target: &str) -> Result<(String, u16)> {
    if let Some(host) = target.strip_prefix('[') {
        let (host, port) = host.split_once("]:").context("Invalid IPv6 target")?;
        return Ok((host.to_owned(), port.parse().context("Invalid port")?));
    }
    let (host, port) = target.split_once(':').context("Invalid CONNECT target")?;
    Ok((host.to_owned(), port.parse().context("Invalid port")?))
}

fn read_header(stream: &mut TcpStream) -> Result<String> {
    let mut bytes = Vec::new();
    let mut one = [0u8; 1];
    while bytes.len() < 8192 {
        let read = stream.read(&mut one)?;
        if read == 0 {
            break;
        }
        bytes.push(one[0]);
        if bytes.ends_with(b"\r\n\r\n") {
            break;
        }
    }
    if !bytes.ends_with(b"\r\n\r\n") {
        bail!("Proxy request was incomplete");
    }
    String::from_utf8(bytes).context("Proxy request was not text")
}

fn reject(stream: &mut TcpStream, status: &str) -> Result<()> {
    let body = b"blocked";
    write!(
        stream,
        "HTTP/1.1 {status}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
        body.len()
    )?;
    stream.write_all(body)?;
    let _ = stream.shutdown(Shutdown::Both);
    Ok(())
}

fn relay(mut left: TcpStream, mut right: TcpStream) -> Result<()> {
    let deadline = Instant::now() + Duration::from_secs(20);
    let left_reader = left.try_clone()?;
    let right_reader = right.try_clone()?;
    let done = Arc::new(AtomicBool::new(false));
    let left_done = done.clone();
    let copied = thread::spawn(move || copy_bound(left_reader, &mut right, deadline, &left_done));
    let _ = copy_bound(right_reader, &mut left, deadline, &done);
    done.store(true, Ordering::Relaxed);
    let _ = copied.join();
    Ok(())
}

fn copy_bound(
    mut from: TcpStream,
    to: &mut TcpStream,
    deadline: Instant,
    done: &AtomicBool,
) -> Result<()> {
    let _ = from.set_read_timeout(Some(Duration::from_millis(200)));
    let mut buffer = [0u8; 16 * 1024];
    let mut total = 0usize;
    while total < 8 * 1024 * 1024 && Instant::now() < deadline && !done.load(Ordering::Relaxed) {
        match from.read(&mut buffer) {
            Ok(0) => break,
            Ok(n) => {
                total += n;
                to.write_all(&buffer[..n])?;
            }
            Err(error)
                if error.kind() == std::io::ErrorKind::WouldBlock
                    || error.kind() == std::io::ErrorKind::TimedOut =>
            {
                continue;
            }
            Err(_) => break,
        }
    }
    let _ = to.shutdown(Shutdown::Both);
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn exchange(port: u16, request: &str) -> String {
        let mut client = TcpStream::connect(("127.0.0.1", port)).unwrap();
        client
            .set_read_timeout(Some(Duration::from_secs(2)))
            .unwrap();
        client.write_all(request.as_bytes()).unwrap();
        let mut response = String::new();
        let _ = client.read_to_string(&mut response);
        response
    }

    #[test]
    fn proxy_blocks_loopback_without_connecting() {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let target = listener.local_addr().unwrap().port();
        listener.set_nonblocking(true).unwrap();
        let proxy = Proxy::start().unwrap();
        let response = exchange(
            proxy.port(),
            &format!("CONNECT 127.0.0.1:{target} HTTP/1.1\r\nHost: 127.0.0.1:{target}\r\n\r\n"),
        );
        assert!(response.starts_with("HTTP/1.1 403"), "{response}");
        thread::sleep(Duration::from_millis(40));
        assert!(listener.accept().is_err());
        assert!(proxy.stats().blocked >= 1);
        assert_eq!(proxy.stats().allowed, 0);
    }

    #[test]
    fn proxy_blocks_private_literals_and_odd_ports() {
        let proxy = Proxy::start().unwrap();
        for request in [
            "CONNECT 10.1.2.3:443 HTTP/1.1\r\nHost: 10.1.2.3:443\r\n\r\n",
            "CONNECT 8.8.8.8:8080 HTTP/1.1\r\nHost: 8.8.8.8:8080\r\n\r\n",
            "CONNECT localhost:443 HTTP/1.1\r\nHost: localhost:443\r\n\r\n",
            "CONNECT [::ffff:127.0.0.1]:443 HTTP/1.1\r\nHost: [::ffff:127.0.0.1]:443\r\n\r\n",
            "GET http://169.254.169.254/latest HTTP/1.1\r\nHost: 169.254.169.254\r\n\r\n",
            "CONNECT [fe80::1]:443 HTTP/1.1\r\nHost: [fe80::1]:443\r\n\r\n",
            "CONNECT [::1]:443 HTTP/1.1\r\nHost: [::1]:443\r\n\r\n",
            "CONNECT 192.168.0.1:443 HTTP/1.1\r\nHost: 192.168.0.1:443\r\n\r\n",
            "GET http://127.0.0.1/redirect HTTP/1.1\r\nHost: 127.0.0.1\r\n\r\n",
        ] {
            let response = exchange(proxy.port(), request);
            assert!(
                response.starts_with("HTTP/1.1 403"),
                "{request} -> {response}"
            );
        }
        assert_eq!(proxy.stats().allowed, 0);
    }
}
