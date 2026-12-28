"""Combine matching seeds and the 12 × 12 style pairs into replay counts."""
import csv
import sys
from collections import Counter, defaultdict

fields = ("n grow1 grow4 grow8 own_grow8 threat4 own_threat4 responder_win8 "
          "mover_win8 pair2 pair4 pair8 no_cat_next no_cat4 no_cat8").split()
writer = csv.writer(sys.stdout, lineterminator="\n")
writer.writerow(["move", "choice", "policy", *fields])
for label, path in [("normal", "target/positions.csv"), ("retain", "target/retain.csv")]:
    groups = defaultdict(Counter)
    pairs = defaultdict(set)
    with open(path) as f:
        for row in csv.DictReader(f):
            key = (int(row["move"]), row["choice"])
            pair = row["mover"], row["responder"]
            assert pair not in pairs[key]
            pairs[key].add(pair)
            for column in fields:
                if row[column]:
                    groups[key][column] += int(row[column])
    for key, totals in sorted(groups.items()):
        assert len(pairs[key]) == 144
        assert all(0 <= value <= totals["n"] for value in totals.values())
        writer.writerow([*key, label, *(totals.get(col, "") for col in fields)])
