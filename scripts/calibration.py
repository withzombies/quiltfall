"""Measure post-search reliability on held-out games, excluding terminal proofs."""
import csv
import sys
import numpy as np

with open(sys.argv[1]) as f:
    rows = list(csv.DictReader(f))
active = [r for r in rows if int(r["proven"]) == 0]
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


# Fit a positive monotone mapping with a fixed midpoint, using whole games.
scale = min(np.arange(20, 251)/100, key=lambda k: brier(train, k))
print("Temperature multiplier", scale)
for name, mask in (("train", train), ("validation", valid), ("test", test),
                   ("test mirror", test & mirror), ("test mixed", test & ~mirror)):
    print(name, mask.sum(), "Brier unscaled / scaled", brier(mask, 1), brier(mask, scale))
chosen = scale if brier(valid, scale) < brier(valid, 1) else 1.
adjusted = predict(chosen)
print("Selected", chosen)
print("Bin, games, original, calibrated, observed")
for i in range(10):
    group = test & (np.floor(adjusted * 10) == i)
    if group.any():
        print(i, group.sum(), *(round(v[group].mean(), 3) for v in (p, adjusted, labels)))
