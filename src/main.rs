mod log;
mod report;

use flate2::read::MultiGzDecoder;
use std::{
    env,
    fs::File,
    io::{self, BufRead, BufReader, Read, Write},
    path::PathBuf,
    process::ExitCode,
    time::SystemTime,
};

const HELP: &str = "ketuk [--since 7d] [--assets] [--json] [--svg FILE] [--html FILE] LOG...
Read common, combined or Caddy JSON. Use - for stdin or .gz for gzip.
Age units: d, h, m. Reports require new files. Counts represent requests.";
#[derive(Default)]
struct Counts {
    flows: [[u64; 3]; 4],
    malformed: u64,
}
#[derive(Default)]
struct Options {
    files: Vec<PathBuf>,
    svg: Option<PathBuf>,
    html: Option<PathBuf>,
    json: bool,
    assets: bool,
    window: Option<(i64, i64)>,
}
fn duration(s: &str) -> Option<i64> {
    let (n, unit) = s.split_at_checked(s.len().checked_sub(1)?)?;
    let n = n.parse::<i64>().ok().filter(|n| *n > 0)?;
    n.checked_mul(match unit {
        "d" => 86400,
        "h" => 3600,
        "m" => 60,
        _ => return None,
    })
}

fn options() -> Result<Option<Options>, &'static str> {
    let mut o = Options::default();
    let mut args = env::args_os().skip(1);
    while let Some(arg) = args.next() {
        match arg.to_str() {
            Some("-h" | "--help") => return Ok(None),
            Some("--") => {
                o.files.extend(args.map(PathBuf::from));
                break;
            }
            Some("--assets") => o.assets = true,
            Some("--json") => o.json = true,
            Some("--svg") => o.svg = Some(args.next().ok_or("missing SVG destination")?.into()),
            Some("--html") => o.html = Some(args.next().ok_or("missing HTML destination")?.into()),
            Some("--since") => {
                let age = args
                    .next()
                    .as_deref()
                    .and_then(|s| s.to_str())
                    .and_then(duration)
                    .ok_or("invalid duration")?;
                let now = SystemTime::now()
                    .duration_since(SystemTime::UNIX_EPOCH)
                    .map_err(|_| "invalid clock")?
                    .as_secs() as i64;
                o.window = Some((now - age, now));
            }
            Some(s) if s.starts_with('-') && s != "-" => return Err("unknown option"),
            _ => o.files.push(arg.into()),
        }
    }
    if o.files.is_empty() {
        return Err("missing input");
    }
    Ok(Some(o))
}

fn scan(mut input: impl BufRead, o: &Options, c: &mut Counts) -> io::Result<()> {
    const MAX: u64 = 65536;
    let mut line = Vec::new();
    loop {
        line.clear();
        let n = input.by_ref().take(MAX + 1).read_until(b'\n', &mut line)?;
        if n == 0 {
            return Ok(());
        }
        if n as u64 > MAX && line.last() != Some(&b'\n') {
            input.skip_until(b'\n')?;
            c.malformed += 1;
            continue;
        }
        let Some(v) = std::str::from_utf8(&line).ok().and_then(log::parse) else {
            c.malformed += 1;
            continue;
        };
        if (!v.asset || o.assets)
            && o.window
                .is_none_or(|(start, end)| (start..=end).contains(&v.time))
        {
            c.flows[v.source][v.result] += 1;
        }
    }
}
fn run() -> Result<(), &'static str> {
    let Some(o) = options()? else {
        return writeln!(io::stdout(), "{HELP}").map_err(|_| "output failed");
    };
    let mut c = Counts::default();
    for path in &o.files {
        if path.as_os_str() == "-" {
            scan(io::stdin().lock(), &o, &mut c)
        } else {
            let f = File::open(path).map_err(|_| "cannot open input")?;
            if path.extension().is_some_and(|e| e == "gz") {
                scan(BufReader::new(MultiGzDecoder::new(f)), &o, &mut c)
            } else {
                scan(BufReader::new(f), &o, &mut c)
            }
        }
        .map_err(|_| "cannot read input")?;
    }
    for (path, html) in [(&o.svg, false), (&o.html, true)] {
        if let Some(path) = path {
            let mut f =
                File::create_new(path).map_err(|_| "cannot create report (use a new file)")?;
            f.write_all(c.graphic(html).as_bytes())
                .map_err(|_| "cannot write report")?;
        }
    }
    io::stdout()
        .write_all(c.summary(o.json).as_bytes())
        .map_err(|_| "output failed")
}
fn main() -> ExitCode {
    match run() {
        Ok(()) => ExitCode::SUCCESS,
        Err(msg) => {
            let _ = writeln!(io::stderr(), "ketuk: {msg}. Try --help.");
            ExitCode::FAILURE
        }
    }
}
