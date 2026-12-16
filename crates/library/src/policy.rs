use anyhow::{bail, Result};
use std::net::{IpAddr, Ipv4Addr, Ipv6Addr};

pub fn is_public_ip(ip: IpAddr) -> bool {
    match ip {
        IpAddr::V4(v4) => is_public_v4(v4),
        IpAddr::V6(v6) => {
            if let Some(v4) = v6.to_ipv4_mapped() {
                return is_public_v4(v4);
            }
            is_public_v6(v6)
        }
    }
}

fn is_public_v4(v4: Ipv4Addr) -> bool {
    let octets = v4.octets();
    !(v4.is_private()
        || v4.is_loopback()
        || v4.is_link_local()
        || v4.is_broadcast()
        || v4.is_documentation()
        || v4.is_unspecified()
        || v4.is_multicast()
        || octets[0] == 0
        || octets[0] >= 240
        || (octets[0] == 100 && (octets[1] & 0b1100_0000) == 64)
        || (octets[0] == 192 && octets[1] == 0 && octets[2] == 0)
        || (octets[0] == 198 && octets[1] >= 18 && octets[1] <= 19)
        || (octets[0] == 192 && octets[1] == 88 && octets[2] == 99))
}

fn is_public_v6(v6: Ipv6Addr) -> bool {
    let segments = v6.segments();
    let first = segments[0];
    !(v6.is_loopback()
        || v6.is_unspecified()
        || v6.is_multicast()
        || (first & 0xfe00) == 0xfc00
        || (first & 0xffc0) == 0xfe80
        || (first & 0xffc0) == 0xfec0
        || (first == 0x2001 && segments[1] == 0x0db8)
        || (first == 0x2001 && segments[1] == 0x0002)
        || (first == 0x0100 && segments[1] == 0)
        || (first == 0x0064 && segments[1] == 0xff9b)
        || v6.to_ipv4().is_some())
}

pub fn blocked_name(host: &str) -> bool {
    let host = host.trim_matches('.').to_ascii_lowercase();
    host.is_empty()
        || host == "localhost"
        || host.ends_with(".localhost")
        || host.ends_with(".local")
        || host.ends_with(".internal")
        || host.ends_with(".arpa")
        || host == "metadata.google.internal"
        || host.contains("metadata.google")
        || host.parse::<u128>().is_ok()
        || host.contains("0x")
        || ambiguous_ipv4(&host)
}

fn ambiguous_ipv4(host: &str) -> bool {
    let parts: Vec<&str> = host.split('.').collect();
    if parts.iter().any(|part| part.is_empty()) {
        return host.chars().all(|c| c.is_ascii_digit() || c == '.');
    }
    let numeric = parts
        .iter()
        .all(|part| part.chars().all(|c| c.is_ascii_digit()));
    if !numeric {
        return false;
    }
    if parts.len() != 4 {
        return true;
    }
    parts.iter().any(|part| {
        part.len() > 1 && part.starts_with('0')
            || part.parse::<u16>().map(|n| n > 255).unwrap_or(true)
    })
}

pub fn literal_ip(host: &str) -> Option<IpAddr> {
    let host = host.trim_matches(|c| c == '[' || c == ']');
    if let Ok(ip) = host.parse::<IpAddr>() {
        return Some(ip);
    }
    if host.chars().all(|c| c.is_ascii_digit()) {
        let value: u32 = host.parse().ok()?;
        return Some(IpAddr::V4(Ipv4Addr::from(value)));
    }
    None
}

pub fn capture_url(value: &str) -> Result<url::Url> {
    let url =
        url::Url::parse(value.trim()).map_err(|_| anyhow::anyhow!("Enter an HTTP or HTTPS URL"))?;
    if !matches!(url.scheme(), "http" | "https")
        || url.host_str().is_none()
        || !url.username().is_empty()
        || url.password().is_some()
    {
        bail!("Enter an HTTP or HTTPS URL without credentials");
    }
    let host = url.host_str().unwrap_or_default();
    if blocked_name(host) {
        bail!("That address is not available for public capture");
    }
    if let Some(ip) = literal_ip(host) {
        if !is_public_ip(ip) {
            bail!("That address is not available for public capture");
        }
    }
    let port = url
        .port()
        .unwrap_or(if url.scheme() == "https" { 443 } else { 80 });
    if port != 80 && port != 443 {
        bail!("Public capture allows ports 80 and 443");
    }
    Ok(url)
}

pub fn select_address(host: &str, port: u16, answers: &[IpAddr]) -> Result<std::net::SocketAddr> {
    if blocked_name(host) {
        bail!("That address is not available for public capture");
    }
    if let Some(ip) = literal_ip(host) {
        if !is_public_ip(ip) || (port != 80 && port != 443) {
            bail!("That address is not available for public capture");
        }
        return Ok(std::net::SocketAddr::new(ip, port));
    }
    if answers.is_empty() || answers.iter().any(|ip| !is_public_ip(*ip)) {
        bail!("DNS answer failed the public address policy");
    }
    if port != 80 && port != 443 {
        bail!("Public capture allows ports 80 and 443");
    }
    Ok(std::net::SocketAddr::new(answers[0], port))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rejects_nonpublic_and_ambiguous_addresses() {
        for ip in [
            "127.0.0.1",
            "10.1.2.3",
            "172.16.0.1",
            "192.168.1.1",
            "169.254.1.1",
            "0.0.0.0",
            "100.64.0.1",
            "192.0.2.1",
            "198.51.100.1",
            "203.0.113.1",
            "198.18.0.1",
            "255.255.255.255",
            "224.0.0.1",
            "240.0.0.1",
            "::1",
            "fe80::1",
            "fc00::1",
            "fd00::1",
            "::ffff:127.0.0.1",
            "::ffff:10.0.0.1",
            "64:ff9b::8.8.8.8",
            "2001:db8::1",
        ] {
            let parsed: IpAddr = ip.parse().unwrap();
            assert!(!is_public_ip(parsed), "{ip} should be blocked");
        }
        assert!(is_public_ip("8.8.8.8".parse().unwrap()));
        assert!(is_public_ip("1.1.1.1".parse().unwrap()));
        assert!(is_public_ip("::ffff:8.8.8.8".parse().unwrap()));
        assert!(is_public_ip("2606:4700:4700::1111".parse().unwrap()));
        assert!(blocked_name("localhost"));
        assert!(blocked_name("printer.local"));
        assert!(blocked_name("app.internal"));
        assert!(blocked_name("2130706433"));
        assert!(blocked_name("127.1"));
        assert!(blocked_name("127.0.0.01"));
        assert!(blocked_name("0x7f000001"));
        assert!(capture_url("http://127.0.0.1").is_err());
        assert!(capture_url("https://user:secret@example.com").is_err());
        assert!(capture_url("file:///etc/passwd").is_err());
        assert!(capture_url("https://example.com:8443").is_err());
        assert!(capture_url("http://[::ffff:127.0.0.1]/").is_err());
        assert_eq!(
            literal_ip("2130706433"),
            Some(IpAddr::V4(Ipv4Addr::new(127, 0, 0, 1)))
        );
        let mixed = vec!["1.1.1.1".parse().unwrap(), "10.0.0.1".parse().unwrap()];
        assert!(select_address("example.com", 443, &mixed).is_err());
        assert!(select_address("example.com", 443, &["8.8.8.8".parse().unwrap()]).is_ok());
        assert!(select_address("127.0.0.1", 443, &[]).is_err());
    }
}
