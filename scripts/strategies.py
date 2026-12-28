"""Compare self-play with and without memory on exactly the same openings."""

import csv
import sys
from collections import Counter


def read(path):
    with open(path, newline="") as f:
        rows = list(csv.DictReader(f))
    ordered = sorted(rows, key=lambda row: int(row["opening"]))
    for index, row in enumerate(ordered):
        moves, period = int(row["placements"]), int(row["period"])
        if not (
            int(row["opening"]) == index
            and row["winner"] in ("first", "second", "cap", "cycle")
            and 6 <= moves <= 200
            and 0 <= period <= moves - 6
            and (period > 0) == (row["winner"] == "cycle")
            and (row["winner"] != "cap" or moves == 200)
        ):
            raise ValueError(f"Invalid or missing opening {index} in {path}")
    return ordered


if len(sys.argv) != 3:
    raise SystemExit("Usage: strategies.py RESET.csv RETAINED.csv")
independent, retained = map(read, sys.argv[1:])
if not independent or len(independent) != len(retained):
    raise SystemExit("The runs must cover the same nonempty set of openings")
out = csv.writer(sys.stdout, lineterminator="\n")
out.writerow(["opening", "reset_winner", "reset_placements", "reset_period",
              "retained_winner", "retained_placements", "retained_period"])
counts = Counter()
for a, b in zip(independent, retained):
    out.writerow([a["opening"], a["winner"], a["placements"], a["period"],
                  b["winner"], b["placements"], b["period"]])
    counts[a["winner"], b["winner"]] += 1
for (before, after), n in sorted(counts.items()):
    print(f"{before} -> {after}   {n}", file=sys.stderr)
