use std::io::{Read, Write};
use std::net::TcpStream;

struct Application<'a> {
    desired_role: &'a str,
    name: &'a str,
    email_address: &'a str,
    github_url: &'a str,
    linkedin_url: &'a str,
    personal_website_url: &'a str,
}

impl<'a> Application<'a> {
    fn to_json(&self) -> String {
        let fields = [
            ("desired_role", self.desired_role),
            ("name", self.name),
            ("email_address", self.email_address),
            ("github_url", self.github_url),
            ("linkedin_url", self.linkedin_url),
            ("personal_website_url", self.personal_website_url),
        ];
        let mut out = String::from("{");
        for (i, (k, v)) in fields.iter().enumerate() {
            if i > 0 {
                out.push(',');
            }
            out.push('"');
            out.push_str(&escape_json(k));
            out.push_str("\":\"");
            out.push_str(&escape_json(v));
            out.push('"');
        }
        out.push('}');
        out
    }
}

fn escape_json(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    for c in s.chars() {
        match c {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            c if (c as u32) < 0x20 => {
                out.push_str(&format!("\\u{:04x}", c as u32));
            }
            c => out.push(c),
        }
    }
    out
}

struct Url {
    scheme: String,
    host: String,
    port: u16,
    path: String,
}

fn parse_url(url: &str) -> Result<Url, String> {
    let (scheme, rest) = url
        .split_once("://")
        .ok_or_else(|| format!("missing scheme in url: {url}"))?;
    let (host_port, path) = match rest.find('/') {
        Some(i) => (&rest[..i], &rest[i..]),
        None => (rest, "/"),
    };
    let (host, port) = match host_port.rsplit_once(':') {
        Some((h, p)) => (
            h.to_string(),
            p.parse::<u16>()
                .map_err(|e| format!("invalid port {p}: {e}"))?,
        ),
        None => {
            let default_port = match scheme {
                "https" => 443,
                _ => 80,
            };
            (host_port.to_string(), default_port)
        }
    };
    Ok(Url {
        scheme: scheme.to_string(),
        host,
        port,
        path: path.to_string(),
    })
}

fn parse_status_line(line: &str) -> Option<(u16, &str)> {
    let mut parts = line.splitn(3, ' ');
    let _version = parts.next()?;
    let code: u16 = parts.next()?.parse().ok()?;
    let reason = parts.next().unwrap_or("").trim_end_matches(&['\r', '\n'][..]);
    Some((code, reason))
}

fn header_value<'a>(headers: &'a str, name: &str) -> Option<&'a str> {
    let lower_name = name.to_lowercase();
    for line in headers.lines().skip(1) {
        if let Some((k, v)) = line.split_once(':') {
            if k.trim().to_lowercase() == lower_name {
                return Some(v.trim());
            }
        }
    }
    None
}

fn decode_chunked(body: &[u8]) -> Vec<u8> {
    let mut out = Vec::new();
    let mut i = 0;
    while i < body.len() {
        let line_end = match body[i..].iter().position(|&b| b == b'\n') {
            Some(n) => i + n,
            None => break,
        };
        let size_line = std::str::from_utf8(&body[i..line_end])
            .unwrap_or("")
            .trim_end_matches(&['\r', '\n'][..])
            .split(';')
            .next()
            .unwrap_or("");
        let size = match usize::from_str_radix(size_line.trim(), 16) {
            Ok(n) => n,
            Err(_) => break,
        };
        i = line_end + 1;
        if size == 0 {
            break;
        }
        if i + size > body.len() {
            break;
        }
        out.extend_from_slice(&body[i..i + size]);
        i += size;
        if i + 2 <= body.len() && &body[i..i + 2] == b"\r\n" {
            i += 2;
        }
    }
    out
}

fn main() -> std::io::Result<()> {
    let payload = Application {
        desired_role: "Software Engineer",
        name: "Jane Doe",
        email_address: "you@example.com",
        github_url: "https://github.com/branchwag",
        linkedin_url: "https://linkedin.com/in/yourprofile",
        personal_website_url: "https://yoursite.com",
    };
    let body = payload.to_json();

    let url = std::env::var("POST_URL")
        .unwrap_or_else(|_| "http://127.0.0.1:3000/apply_by_api".to_string());

    let parsed = match parse_url(&url) {
        Ok(u) => u,
        Err(e) => {
            eprintln!("error: {e}");
            std::process::exit(1);
        }
    };

    if parsed.scheme != "http" {
        eprintln!(
            "error: only http:// is supported in the no-dependencies build (got {})",
            parsed.scheme
        );
        std::process::exit(1);
    }

    let mut stream = TcpStream::connect((parsed.host.as_str(), parsed.port))?;

    let request = format!(
        "POST {path} HTTP/1.1\r\n\
         Host: {host}:{port}\r\n\
         Content-Type: application/json\r\n\
         Content-Length: {len}\r\n\
         Connection: close\r\n\
         \r\n\
         {body}",
        path = parsed.path,
        host = parsed.host,
        port = parsed.port,
        len = body.len(),
        body = body,
    );
    stream.write_all(request.as_bytes())?;

    let mut raw = Vec::new();
    stream.read_to_end(&mut raw)?;

    let split = raw
        .windows(4)
        .position(|w| w == b"\r\n\r\n")
        .unwrap_or(raw.len());
    let headers_bytes = &raw[..split];
    let body_bytes = if split + 4 <= raw.len() {
        &raw[split + 4..]
    } else {
        &[][..]
    };

    let headers = String::from_utf8_lossy(headers_bytes);
    let status_line = headers.lines().next().unwrap_or("");
    let status_display = match parse_status_line(status_line) {
        Some((code, reason)) => format!("{code} {reason}"),
        None => status_line.to_string(),
    };

    let body_vec = if header_value(&headers, "Transfer-Encoding")
        .map(|v| v.to_lowercase().contains("chunked"))
        .unwrap_or(false)
    {
        decode_chunked(body_bytes)
    } else {
        body_bytes.to_vec()
    };
    let body_str = String::from_utf8_lossy(&body_vec);

    println!("Status: {status_display}");
    println!("Response: {body_str}");

    Ok(())
}
