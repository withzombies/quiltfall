"""Fit a Bradley-Terry ranking of simulation policies, centered at 1500."""
import csv
import sys
import numpy as np

names = ["Random", "Development", "Position", "Balanced", "Learned",
         "Learned + development", "Learned + position", "Learned + threats"]
styles = sys.argv[1].endswith(".csv")
if styles:
    with open(sys.argv[1]) as file:
        records = list(csv.DictReader(file))
    names = list(dict.fromkeys(r[key] for r in records for key in ["a", "b"]))

size = len(names)
wins = np.zeros((size, size))
if styles:
    pairs = int(sys.argv[2])
    for row in records:
        a, b = names.index(row["a"]), names.index(row["b"])
        wins[a,b] = int(row["a_first"]) + int(row["a_second"])
        wins[b,a] = 2*pairs - int(row["cap_first"]) - int(row["cap_second"]) - wins[a,b]
else:
    for a, b, x, y, capped in np.loadtxt(sys.argv[1], dtype=int):
        wins[a, b], wins[b, a] = x, y
        if capped:
            print("Excluded capped games", a, b, capped)

# Newton iterations with sum of log strengths fixed at zero.
strength = np.zeros(size)
for _ in range(30):
    p = 1 / (1 + np.exp(strength[None, :] - strength[:, None]))
    g = (wins - (wins + wins.T) * p).sum(axis=1)
    h = (wins + wins.T) * p * (1 - p)
    step = np.linalg.solve(np.diag(h.sum(axis=1)) - h + 1/size, g)
    strength += step
    if np.abs(step).max() < 1e-9:
        break
rating = 1500 + 400 / np.log(10) * strength
for i in rating.argsort()[::-1]:
    print(names[i], round(rating[i]), int(wins[i].sum()), int(wins[:, i].sum()))
if not styles:
    print("Improved vs baseline", int(wins[4:, :4].sum()), int(wins[:4, 4:].sum()))
