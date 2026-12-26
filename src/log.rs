use chrono::DateTime;
use serde_json::Value;

pub struct Visit {
    pub time: i64,
    pub asset: bool,
    pub source: usize,
    pub result: usize,
}

fn quoted(s: &str) -> Option<(&str, &str)> {
    let s = s.trim_start().strip_prefix('"')?;
    let mut escaped = false;
    for (i, c) in s.bytes().enumerate() {
        if c == b'"' && !escaped {
            return Some((&s[..i], &s[i + 1..]));
        }
        escaped = c == b'\\' && !escaped;
    }
    None
}

fn field(s: &str) -> Option<(&str, &str)> {
    let s = s.trim_start();
    let end = s.find(char::is_whitespace).unwrap_or(s.len());
    (end > 0).then_some((&s[..end], &s[end..]))
}

fn common(line: &str) -> Option<Visit> {
    let (_, s) = field(line)?;
    let (_, s) = field(s)?;
    let (_, s) = field(s)?;
    let (date, s) = s.trim_start().strip_prefix('[')?.split_once(']')?;
    let time = DateTime::parse_from_str(date, "%d/%b/%Y:%H:%M:%S %z")
        .ok()?
        .timestamp();
    let (request, s) = quoted(s)?;
    let mut parts = request.split_ascii_whitespace();
    let method = parts.next()?;
    let uri = parts.next()?;
    let (code, s) = field(s)?;
    let (size, s) = field(s)?;
    if size != "-" && size.parse::<u64>().is_err() {
        return None;
    }
    let agent = if s.trim().is_empty() {
        ""
    } else {
        let (_, s) = quoted(s)?;
        let (agent, tail) = quoted(s)?;
        if !tail.trim().is_empty() {
            return None;
        }
        agent
    };
    classify(time, code.parse().ok()?, method, uri, agent)
}

fn caddy(line: &str) -> Option<Visit> {
    let v: Value = serde_json::from_str(line).ok()?;
    let req = &v["request"];
    let ts = v["ts"].as_f64()?.floor();
    if ts.abs() > 253402300799.0 {
        return None;
    }
    let agent = req["headers"]
        .as_object()
        .and_then(|h| h.iter().find(|(k, _)| k.eq_ignore_ascii_case("user-agent")))
        .and_then(|(_, v)| v[0].as_str().or_else(|| v.as_str()))
        .unwrap_or("");
    classify(
        ts as i64,
        v["status"].as_u64()?,
        req["method"].as_str()?,
        req["uri"].as_str()?,
        agent,
    )
}

pub fn parse(line: &str) -> Option<Visit> {
    if line.trim_start().starts_with('{') {
        caddy(line)
    } else {
        common(line)
    }
}

fn classify(time: i64, status: u64, method: &str, uri: &str, agent: &str) -> Option<Visit> {
    let result = match status {
        200..=299 | 304 => 0,
        300..=399 => 1,
        100..=199 | 400..=599 => 2,
        _ => return None,
    };
    if method.is_empty() || uri.is_empty() {
        return None;
    }
    let path = uri.split('?').next()?.to_ascii_lowercase();
    let ext = path.rsplit_once('.').map_or("", |(_, e)| e);
    let probe = path
        .split('/')
        .any(|p| p.starts_with('.') && p != ".well-known")
        || [
            "/wp-",
            "/wordpress",
            "/phpmyadmin",
            "/cgi-bin",
            "/vendor/",
            "/actuator",
            "/boaform",
            "/owa/",
            "/solr",
            "/geoserver",
            "/hnap1",
            "/sdk",
            "/manager/",
            "%2e%2e",
        ]
        .iter()
        .any(|s| path.contains(s))
        || matches!(
            ext,
            "php"
                | "asp"
                | "aspx"
                | "jsp"
                | "cgi"
                | "sql"
                | "bak"
                | "old"
                | "env"
                | "yaml"
                | "yml"
                | "ini"
                | "zip"
                | "tar"
                | "gz"
        )
        || (ext.len() == 4 && ext.starts_with("php") && ext.as_bytes()[3].is_ascii_digit());
    let asset = !probe
        && (["/assets/", "/fonts/", "/data/"]
            .iter()
            .any(|s| path.starts_with(s))
            || matches!(
                ext,
                "css"
                    | "js"
                    | "mjs"
                    | "map"
                    | "png"
                    | "jpg"
                    | "jpeg"
                    | "gif"
                    | "avif"
                    | "webp"
                    | "svg"
                    | "ico"
                    | "woff"
                    | "woff2"
                    | "ttf"
            ));
    let ua = agent.to_ascii_lowercase();
    let has = |names: &[&str]| names.iter().any(|n| ua.contains(n));
    let source = if probe
        || !matches!(method, "GET" | "HEAD")
        || has(&["sqlmap", "nikto", "nmap", "zgrab", "nuclei", "scanner"])
    {
        3
    } else if has(&[
        "googlebot",
        "google-",
        "bingbot",
        "duckduck",
        "yandex",
        "baidu",
        "applebot",
        "gptbot",
        "oai-",
        "chatgpt",
        "claude",
        "anthropic",
        "perplexity",
        "ccbot",
        "bytespider",
        "amazonbot",
        "meta-external",
        "facebookexternalhit",
        "twitterbot",
        "linkedinbot",
        "telegrambot",
        "whatsapp",
        "slackbot",
        "discordbot",
        "semrush",
        "ahrefs",
        "mj12",
        "dotbot",
        "petalbot",
        "crawl",
        "spider",
    ]) {
        1
    } else if ua.starts_with("mozilla/")
        && !has(&[
            "bot",
            "scan",
            "headless",
            "electron",
            "playwright",
            "puppeteer",
            "selenium",
            "monitor",
            "http-client",
            "python",
            "curl",
            "wget",
        ])
    {
        0
    } else {
        2
    };
    Some(Visit {
        time,
        asset,
        source,
        result,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn priority() {
        for (path, ua, source, asset) in [
            ("/", "Mozilla/5", 0, false),
            ("/", "Mozilla/5 GPTBot", 1, false),
            ("/", "Googlebot", 1, false),
            ("/", "Mozilla/5 HeadlessChrome", 2, false),
            ("/assets/.env", "Mozilla/5", 3, false),
            ("/a.JPG?v=1", "curl", 2, true),
            ("/.well-known/acme", "curl", 2, false),
        ] {
            let v = classify(0, 304, "GET", path, ua).unwrap();
            assert_eq!((v.source, v.asset, v.result), (source, asset, 0));
        }
    }
    #[test]
    fn timezone_and_common() {
        let v = parse(r#"::1 - - [01/Jan/1970:07:00:00 +0700] "HEAD / HTTP/1.1" 301 -"#).unwrap();
        assert_eq!((v.time, v.source, v.result), (0, 2, 1));
    }
}
