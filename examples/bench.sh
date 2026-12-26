#!/bin/sh
set -eu
# Generate before timing. Only ketuk runs under GNU time.
log=$(mktemp)
trap 'rm -f "$log"' EXIT
awk 'NR==1 {for(i=0;i<1000000;i++) print; exit}' examples/access.log > "$log"
/usr/bin/time -f 'elapsed %e s, peak RSS %M KiB' target/release/ketuk "$log"
