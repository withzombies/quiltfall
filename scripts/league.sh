#!/bin/sh
# Run after training both the baseline and improved cohorts.
set -eu
export VECLIB_MAXIMUM_THREADS=1
size=100000000
previous=target/improved-$size
python3 - <<'PY'
import json
w = [round(1000*x) for x in json.load(open('target/baseline-100000000/logistic.json'))]
w[0] += 200
json.dump(w, open("target/improved-100000000/champ.json","w"))
PY
cargo build --locked --profile study --example cohort
for round in 1 2 3; do
    output=target/round$round-$size
    target/study/examples/cohort "$size" "$previous/logistic.json" "$round" "$previous/champ.json" >"target/round$round.log"
    python3 -u scripts/train.py "$output" >"target/round$round-train.log" 2>&1
    previous=$output
done
