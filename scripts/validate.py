"""Independently score the two model generations, with explicit contractions."""
from pathlib import Path
import json

import numpy as np


def evaluate(root):
    u, v = json.loads((root / "neural.json").read_text())
    width = len(u[0]) + 4
    test = []
    outputs = []
    for name in ("baseline", "improved", "round1", "round2", "round3", "exhaustive"):
        rows = np.concatenate([np.fromfile(f, dtype=np.int8).reshape(-1, width)
                               for f in sorted(root.glob(name + "-*.bin"))])
        rows = rows[rows[:, 0] == 9]
        h = np.tanh(np.einsum("ij,kj->ik", rows[:, 4:], np.array(u)))
        prob = 1 / (1 + np.exp(-np.einsum("ij,j->i", h, np.array(v))))
        assert np.isfinite(prob).all()
        err = np.abs(rows[:, 3] - prob)
        print(root.name, name, *score(err))
        test.append(rows)
        outputs.append(err)
    return np.concatenate(test), np.concatenate(outputs)


def score(err):
    return len(err), np.mean((err < .5) + .5 * (err == .5)), np.mean(err**2)


original, old = evaluate(Path("target/mixed"))
print("Original", *score(old))
if Path("target/layout/neural.json").exists():
    updated, new = evaluate(Path("target/layout"))
    # Features 7 and 8 now exclude pairs with both ends outside the quilt.
    same = [i for i in range(16) if i not in (11, 12)]
    assert np.array_equal(updated[:, same], original[:, same])
    corner = (updated[:, 11:13] != original[:, 11:13]).any(axis=1)
    gain = updated[:, 16] != 0
    print("Updated", *score(new))
    for kind, mask in [("Corner count changed", corner), ("Can gain a cat", gain)]:
        print(kind, "old", *score(old[mask]), "new", *score(new[mask]))
