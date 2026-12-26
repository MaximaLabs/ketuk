use std::{
    fs,
    io::Write,
    process::{Command, Output, Stdio},
};

fn run(args: &[&str], data: &[u8]) -> Output {
    let mut child = Command::new(env!("CARGO_BIN_EXE_ketuk"))
        .args(args)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    child.stdin.take().unwrap().write_all(data).unwrap();
    child.wait_with_output().unwrap()
}
const ROW: &str = r#"192.0.2.173 - - [26/Dec/2026:09:15:00 +0700] "GET /secret-path HTTP/1.1" 200 50 "https://secret-ref" "Mozilla/5.0 secret-agent<script>"
"#;
#[test]
fn private_in_all_formats_and_errors() {
    let tmp = std::env::temp_dir().join(format!("ketuk-{}", std::process::id()));
    fs::create_dir(&tmp).unwrap();
    let svg = tmp.join("flow.svg");
    let html = tmp.join("flow.html");
    let data = format!(
        "{ROW}broken {ROW}{}",
        r#"{"ts":1700000000,"status":403,"request":{"remote_ip":"192.0.2.173","uri":"/secret-path","method":"GET","headers":{"Referer":["secret-ref"],"User-Agent":["secret-agent"]}}}"#
    );
    let a = run(
        &[
            "-",
            "--html",
            html.to_str().unwrap(),
            "--svg",
            svg.to_str().unwrap(),
        ],
        data.as_bytes(),
    );
    let b = run(&["--json", "-"], data.as_bytes());
    assert!(a.status.success() && b.status.success());
    let j: serde_json::Value = serde_json::from_slice(&b.stdout).unwrap();
    assert_eq!(j["flows"]["browser"]["served"], 1);
    assert_eq!(j["flows"]["tool"]["refused"], 1);
    assert_eq!(j["malformed"], 1);
    let mut outputs = vec![
        a.stdout,
        a.stderr,
        b.stdout,
        b.stderr,
        fs::read(svg).unwrap(),
        fs::read(html).unwrap(),
    ];
    for args in [
        &["192.0.2.173/secret-path"][..],
        &["--secret-agent"],
        &["--since", "secret-ref", "-"],
        &["-", "--svg", "/secret-path/missing/output"],
        &["192.0.2.173.gz"],
    ] {
        let err = run(args, b"");
        assert!(!err.status.success());
        outputs.extend([err.stdout, err.stderr]);
    }
    for bytes in outputs {
        let s = String::from_utf8(bytes).unwrap();
        for marker in [
            "192.0.2.173",
            "secret-path",
            "secret-ref",
            "secret-agent",
            "<script>",
        ] {
            assert!(!s.contains(marker));
        }
    }
    fs::remove_dir_all(tmp).unwrap();
}

fn summary(args: &[&str], input: &[u8]) -> serde_json::Value {
    let out = run(args, input);
    assert!(out.status.success());
    assert!(out.stderr.is_empty());
    serde_json::from_slice(&out.stdout).unwrap()
}

#[test]
fn bounded_lines_recover() {
    let mut data = vec![b'x'; 1_000_000];
    data.extend_from_slice(b"\n\xff\n{}\n");
    data.extend_from_slice(ROW.trim_end().as_bytes());
    let j = summary(&["--json", "-"], &data);
    assert_eq!(j["malformed"], 3);
    assert_eq!(j["total"], 1);
}
#[test]
fn rotates_and_reads_concatenated_gzip() {
    use flate2::{write::GzEncoder, Compression};
    let path = std::env::temp_dir().join(format!("ketuk-{}.gz", std::process::id()));
    let mut file = fs::File::create_new(&path).unwrap();
    for _ in 0..2 {
        let mut gz = GzEncoder::new(&mut file, Compression::fast());
        gz.write_all(ROW.as_bytes()).unwrap();
        gz.finish().unwrap();
    }
    drop(file);
    let name = path.to_str().unwrap();
    let j = summary(
        &["--json", name, "examples/access.log", "-"],
        ROW.as_bytes(),
    );
    assert_eq!(j["total"], 17);
    fs::write(&path, b"secret-agent").unwrap();
    let out = run(&[name], b"");
    assert!(!out.status.success());
    assert_eq!(out.stderr, b"ketuk: cannot read input. Try --help.\n");
    fs::remove_file(path).unwrap();
}
#[test]
fn caddy_window_and_assets() {
    use std::time::SystemTime;
    let now = SystemTime::now()
        .duration_since(SystemTime::UNIX_EPOCH)
        .unwrap()
        .as_secs();
    let mut input = String::new();
    for (ts, uri) in [
        (now, "/"),
        (now, "/a.css?q"),
        (now - 700000, "/"),
        (now + 900, "/"),
    ] {
        let v = serde_json::json!({"ts":ts as f64+0.123,"status":304,"request":{"method":"HEAD","uri":uri,"headers":{"user-agent":["ClaudeBot"]}}});
        input.push_str(&v.to_string());
        input.push('\n');
    }
    for (args, n) in [
        (&["--json", "-", "--since", "7d"][..], 1),
        (&["--json", "-", "--since", "7d", "--assets"], 2),
        (&["--json", "-", "--assets"], 4),
    ] {
        let j = summary(args, input.as_bytes());
        assert_eq!(j["flows"]["crawler"]["served"], n);
        assert_eq!(j["malformed"], 0);
    }
}
#[test]
fn examples_match_binary() {
    let a = run(&["examples/access.log"], b"");
    assert_eq!(a.stdout, include_bytes!("../examples/table.txt"));
    let b = run(&["--json", "examples/access.log"], b"");
    assert_eq!(b.stdout, include_bytes!("../examples/flows.json"));
}
