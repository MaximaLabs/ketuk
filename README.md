# ketuk

Who knocked, and what did your server return? ketuk reads nginx and Apache Common or Combined logs and Caddy JSON, then counts requests by source and outcome. Only counts and fixed labels reach reports. Diagnostics omit filenames and raw fields.

[Bahasa Indonesia](README.id.md) · [Offline HTML](examples/flow.html) · [JSON](examples/flows.json)

![Request flows from the synthetic example](examples/flow.svg)

## Try it

Rust 2021, MSRV 1.83.0. From the project root on Linux, run this with gzip installed. Each run creates a fresh output directory.

```sh
cargo build --release --locked
export PATH="$PWD/target/release:$PATH"
demo=$(mktemp -d)
ketuk examples/access.log --svg "$demo/out.svg" --html "$demo/out.html"
gzip -c examples/access.log > "$demo/access.log.1.gz"
zcat "$demo/access.log.1.gz" | ketuk - --json
ketuk --since 7d --assets "$demo"/access.log.*.gz
```

The first command after setup prints this [synthetic example](examples/access.log).

```text
source        served  redirected   refused     total
browser            4           1         0         5
crawler            2           0         1         3
tool               1           1         0         2
scanner            0           0         4         4
total              7           2         5        14
malformed: 0
```

Pass multiple files together, e.g. `ketuk access.log access.log.1 access.log.*.gz`. The shell expands wildcards. Overlapping files count twice. Reports require new destinations. HTML and SVG work offline and respect reduced motion.

## Limits

- Each request counts once. Bots can imitate a browser name. Known search and AI agents count as crawlers. Tools include unknown agents and Common requests without an agent. Probe paths, known scanner names and methods other than GET or HEAD suggest scanners, including legitimate form posts.
- Served covers 2xx and 304. Other 3xx redirect. Refused includes all remaining statuses, including server errors.
- Static assets are skipped unless requested. Probe paths still count. Without `--since` all dates count. Use positive d, h or m durations ending now. The dated example may yield zero.
- Caddy needs numeric Unix seconds and a request with method and URI. Invalid UTF-8, broken records and lines over 64 KiB count as malformed. Unreadable files or damaged gzip streams stop the run.

## Measurement

One release run on Linux x86_64, Intel Core i5-10500H, 7.6 GiB RAM, Rust 1.99.1 took **1.87 s with 2,188 KiB peak RSS** for one million copies of the first synthetic Combined row. Run `sh examples/bench.sh` after building (GNU time and awk). File generation is excluded. The reader keeps one bounded line and twelve flow counters.

MIT. Built by MaximaLabs, an Independent AI-Driven Research Lab
