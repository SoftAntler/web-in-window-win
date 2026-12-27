#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct CliArgs {
    pub url: Option<String>,
    pub on_top: Option<bool>,
    pub minimal: bool,
    pub frameless: bool,
    pub home: bool,
    pub opacity: Option<u8>,
    pub width: Option<u32>,
    pub height: Option<u32>,
    pub title: Option<String>,
}

impl CliArgs {
    pub fn parse_from<I, S>(args: I) -> Self
    where
        I: IntoIterator<Item = S>,
        S: AsRef<str>,
    {
        let items: Vec<String> = args.into_iter().map(|s| s.as_ref().to_string()).collect();
        let mut out = Self::default();
        let mut i = 1;

        while i < items.len() {
            let arg = items[i].as_str();
            if let Some(val) = arg.strip_prefix("--url=") {
                out.url = normalize_url(val);
            } else if arg == "--url" {
                if let Some(next) = items.get(i + 1) {
                    out.url = normalize_url(next);
                    i += 1;
                }
            } else if arg == "--ontop" || arg == "--pin" || arg == "--always-on-top" {
                out.on_top = Some(true);
            } else if arg == "--no-ontop" {
                out.on_top = Some(false);
            } else if arg == "--minimal" || arg == "--zen" || arg == "--hide-bar" {
                out.minimal = true;
            } else if arg == "--frameless" || arg == "--borderless" {
                out.frameless = true;
            } else if arg == "--home" {
                out.home = true;
            } else if let Some(val) = arg.strip_prefix("--opacity=") {
                if let Ok(n) = val.parse::<u8>() {
                    out.opacity = Some(n.clamp(30, 100));
                }
            } else if arg == "--opacity" {
                if let Some(next) = items.get(i + 1) {
                    if let Ok(n) = next.parse::<u8>() {
                        out.opacity = Some(n.clamp(30, 100));
                    }
                    i += 1;
                }
            } else if let Some(val) = arg.strip_prefix("--width=") {
                if let Ok(n) = val.parse::<u32>() {
                    out.width = Some(n.clamp(320, 3840));
                }
            } else if arg == "--width" {
                if let Some(next) = items.get(i + 1) {
                    if let Ok(n) = next.parse::<u32>() {
                        out.width = Some(n.clamp(320, 3840));
                    }
                    i += 1;
                }
            } else if let Some(val) = arg.strip_prefix("--height=") {
                if let Ok(n) = val.parse::<u32>() {
                    out.height = Some(n.clamp(240, 2160));
                }
            } else if arg == "--height" {
                if let Some(next) = items.get(i + 1) {
                    if let Ok(n) = next.parse::<u32>() {
                        out.height = Some(n.clamp(240, 2160));
                    }
                    i += 1;
                }
            } else if let Some(val) = arg.strip_prefix("--title=") {
                if !val.trim().is_empty() {
                    out.title = Some(val.trim().to_string());
                }
            } else if arg == "--title" {
                if let Some(next) = items.get(i + 1) {
                    if !next.trim().is_empty() {
                        out.title = Some(next.trim().to_string());
                    }
                    i += 1;
                }
            } else if !arg.starts_with("--") && out.url.is_none() {
                out.url = normalize_url(arg);
            }
            i += 1;
        }

        out
    }
}

pub fn normalize_url(raw: &str) -> Option<String> {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return None;
    }
    let lower = trimmed.to_ascii_lowercase();
    if lower.starts_with("http://")
        || lower.starts_with("https://")
        || lower.starts_with("file://")
        || lower.starts_with("about:")
    {
        return Some(trimmed.to_string());
    }
    if let Some(port) = trimmed.strip_prefix(':') {
        if !port.is_empty() && port.chars().take_while(|c| *c != '/').all(|c| c.is_ascii_digit()) {
            return Some(format!("http://localhost:{}", port));
        }
    }
    if lower.starts_with("localhost")
        || lower.starts_with("127.0.0.1")
        || lower.starts_with("[::1]")
        || lower.starts_with("192.168.")
        || lower.starts_with("10.")
        || lower.starts_with("0.0.0.0")
    {
        return Some(format!("http://{}", trimmed));
    }
    if !trimmed.contains(' ') && trimmed.contains('.') {
        return Some(format!("https://{}", trimmed));
    }
    Some(format!(
        "https://duckduckgo.com/?q={}",
        percent_encode_query(trimmed)
    ))
}

fn percent_encode_query(input: &str) -> String {
    let mut out = String::with_capacity(input.len() * 2);
    for byte in input.bytes() {
        match byte {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' => {
                out.push(byte as char);
            }
            b' ' => out.push('+'),
            b => {
                out.push('%');
                out.push_str(&format!("{:02X}", b));
            }
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn normalizes_localhost_domains_ports_and_queries() {
        assert_eq!(normalize_url(":3000"), Some("http://localhost:3000".into()));
        assert_eq!(
            normalize_url("localhost:5173/app"),
            Some("http://localhost:5173/app".into())
        );
        assert_eq!(
            normalize_url("192.168.1.20:8080"),
            Some("http://192.168.1.20:8080".into())
        );
        assert_eq!(
            normalize_url("github.com/SoftAntler"),
            Some("https://github.com/SoftAntler".into())
        );
        assert_eq!(
            normalize_url("https://example.com"),
            Some("https://example.com".into())
        );
        assert_eq!(
            normalize_url("rust webview2 docs"),
            Some("https://duckduckgo.com/?q=rust+webview2+docs".into())
        );
        assert_eq!(normalize_url("   "), None);
    }

    #[test]
    fn parses_cli_flags_and_positional_url() {
        let parsed = CliArgs::parse_from([
            "web-in-window.exe",
            "localhost:3000",
            "--ontop",
            "--minimal",
            "--frameless",
            "--opacity=85",
            "--width",
            "500",
            "--height=720",
            "--title",
            "Dev Preview",
        ]);
        assert_eq!(parsed.url, Some("http://localhost:3000".into()));
        assert_eq!(parsed.on_top, Some(true));
        assert!(parsed.minimal);
        assert!(parsed.frameless);
        assert_eq!(parsed.opacity, Some(85));
        assert_eq!(parsed.width, Some(500));
        assert_eq!(parsed.height, Some(720));
        assert_eq!(parsed.title, Some("Dev Preview".into()));
    }
}
