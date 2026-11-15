#!/bin/bash
# Large-data check: 1,000,000 NYC taxi trips through examples/taxi.pp.
#
# Downloads the January 2024 yellow taxi file (about 48 MB) from the NYC TLC
# public site once, writes a 1M-row CSV and Parquet to .data/nyc/, then runs
# every sink of examples/taxi.pp in preview and full mode and prints the time.
set -euo pipefail
root=$(cd "$(dirname "$0")/.." && pwd)
data=$root/.data/nyc
mkdir -p "$data/out"
src=$data/yellow_tripdata_2024-01.parquet
if [ ! -f "$src" ]; then
  curl -fsSL -o "$src" https://d37ci6vzurychx.cloudfront.net/trip-data/yellow_tripdata_2024-01.parquet
fi
py=$root/.venv/bin/python
[ -x "$py" ] || py=python3
if [ ! -f "$data/taxi_1m.csv" ]; then
  "$py" -I -c "
import pandas as pd, sys
d = pd.read_parquet(sys.argv[1]).head(1_000_000)
d.to_csv(sys.argv[2], index=False)
d.to_parquet(sys.argv[3], index=False)
" "$src" "$data/taxi_1m.csv" "$data/taxi_1m.parquet"
fi
bin=$root/target/debug/ompp
[ -x "$bin" ] || { echo "build first: cargo build -p ompp"; exit 1; }
export OMPP_WORKER=$root/worker
for node in n6 n9 n10 n11 n12 n16 n18; do
  for mode in preview full; do
    flag=""; [ "$mode" = full ] && flag="--full"
    start=$(date +%s.%N)
    code=0
    "$bin" run "$root/examples/taxi.pp" --node "$node" $flag --output "$data/out/$node-$mode.csv" \
      2> "$data/out/$node-$mode.err" || code=$?
    end=$(date +%s.%N)
    rows=$(( $(wc -l < "$data/out/$node-$mode.csv") - 1 ))
    printf "%-4s %-8s exit=%s %6.2fs rows=%s\n" "$node" "$mode" "$code" "$(echo "$end - $start" | bc)" "$rows"
  done
done
