"""Measure post-search reliability on held-out games, excluding terminal proofs."""
import argparse
import csv
import numpy as np

parser = argparse.ArgumentParser(description=__doc__)
parser.add_argument("games")
parser.add_argument("--fixed", type=float, metavar="MULTIPLIER",
                    help="Evaluate a fixed multiplier on a separate cohort without fitting.")
parser.add_argument("--bins", metavar="CSV", help="Export the test reliability table.")
args = parser.parse_args()
if args.fixed is not None and not (0 < args.fixed < np.inf):
    parser.error("the fixed multiplier must be positive and finite")
with open(args.games) as f:
    rows = list(csv.DictReader(f))
active = [r for r in rows if int(r["proven"]) == 0]
if not active:
    parser.error("no unresolved positions to evaluate")
print("completed", len(rows), "unproven", len(active))
index = np.array([int(r["game"]) for r in active])
p = np.array([float(r["estimate"]) for r in active])
assert np.all((p > 0) & (p < 1))
labels = np.array([int(r["peach_won"]) for r in active])
mirror = np.array([r["peach"] == r["sage"] for r in active])
log_odds = np.log(p / (1 - p))
fold = index // 2 % 5
train = fold < 3
valid = fold == 3
test = fold == 4


def predict(slope):
    return 1 / (1 + np.exp(-slope * log_odds))


def brier(mask, slope):
    return np.mean((predict(slope)[mask] - labels[mask])**2)


if args.fixed is None:
    # Fit a positive monotone mapping with a fixed midpoint, using whole games.
    scale = min(np.arange(20, 251) / 100, key=lambda k: brier(train, k))
    print("Temperature multiplier", scale)
    groups = [("train", train), ("validation", valid)]
    chosen = scale if brier(valid, scale) < brier(valid, 1) else 1.
else:
    # All rows in this file must be new. Do not use the outcomes for tuning.
    scale = chosen = args.fixed
    groups = []
    test = np.ones_like(mirror, dtype=bool)
    print("Fixed multiplier", scale)

groups.extend([("test", test), ("test mirror", test & mirror),
               ("test mixed", test & ~mirror)])
for name, mask in groups:
    if mask.any():
        print(name, mask.sum(), "Brier unscaled / scaled", brier(mask, 1), brier(mask, scale))
adjusted = predict(chosen)
print("Selected", chosen)
print("Bin, games, original, calibrated, observed")
bins = []
for i in range(10):
    group = test & (np.minimum(9, np.floor(adjusted * 10)) == i)
    if group.any():
        means = [v[group].mean() for v in (p, adjusted, labels)]
        print(i, group.sum(), *(round(v, 3) for v in means))
        bins.append([i * 10, (i + 1) * 10, group.sum(), labels[group].sum(),
                     *(round(v, 6) for v in means)])
if args.bins:
    with open(args.bins, "w", newline="") as f:
        writer = csv.writer(f, lineterminator="\n")
        writer.writerow(["lower_pct", "upper_pct", "games", "peach_wins",
                         "raw_mean", "calibrated_mean", "observed"])
        writer.writerows(bins)
