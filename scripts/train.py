"""Fit on game folds 0-7, choose on fold 8, report on independent fold 9."""
import json
import sys
from pathlib import Path

import numpy as np

directory = Path(sys.argv[1])
names = (directory / "features.txt").read_text().split()
data = np.concatenate([np.fromfile(f, dtype=np.int8) for f in sorted(directory.glob("*.bin"))])
data = data.reshape(-1, len(names) + 4)
fold, strategy, stage, result = data[:, :4].T
train, valid, test = fold < 8, fold == 8, fold == 9
x = data[:, 4:]
y = result


def sigmoid(z):
    return 1 / (1 + np.exp(-z))


def fit(a, b):
    # Ridge logistic regression without an intercept preserves seat symmetry.
    w = np.zeros(a.shape[1])
    ridge = np.eye(len(w)) * len(a) * 0.0001
    for _ in range(8):
        h = ridge.copy()
        g = -ridge @ w
        for i in range(0, len(a), 250000):
            z = a[i:i + 250000].astype(float)
            p = sigmoid(z @ w)
            h += (z.T * (p * (1 - p))) @ z
            g += z.T @ (b[i:i + len(z)] - p)
        step = np.linalg.solve(h, g)
        assert np.isfinite(step).all()
        w += step
        if np.linalg.norm(step) < 1e-7:
            break
    return w


def network(a, b):
    # Odd activation and no bias give complementary odds under color reversal.
    rng = np.random.default_rng(77)
    scale = np.maximum(a[::19].std(axis=0), 0.1)
    u = rng.normal(0, 0.2, (a.shape[1], 8))
    v = rng.normal(0, 0.2, 8)
    m = np.zeros(u.size + v.size)
    r = np.zeros_like(m)
    for epoch in range(1 if len(a) > 10000000 else 6):
        indices = rng.permutation(len(a))
        for i in range(0, len(a), 4096):
            j = indices[i:i + 4096]
            z = a[j] / scale
            h = np.tanh(z @ u)
            e = (sigmoid(h @ v) - b[j]) / len(j)
            g = np.r_[(z.T @ (np.outer(e, v) * (1 - h*h))).ravel(), h.T @ e]
            m = 0.9*m + 0.1*g
            r = 0.999*r + 0.001*g*g
            d = (0.003 if epoch < 4 and i < len(a)*0.8 else 0.001)*m/(np.sqrt(r) + 1e-8)
            u -= d[:u.size].reshape(u.shape)
            v -= d[u.size:]
    return u / scale[:, None], v


def metrics(p, mask):
    error = np.abs(p[mask] - y[mask])
    return np.round([np.mean((error < .5) + .5*(error == .5)), np.mean(error**2)], 6)


print("positions train/val/test", *(m.sum() for m in (train, valid, test)))
w = fit(x[train], y[train])
print(dict(zip(names, w.round(5).tolist())))
(directory / "logistic.json").write_text(json.dumps(w.tolist(), indent=2) + "\n")
u, v = network(x[train], y[train])
assert np.isfinite(u).all() and np.isfinite(v).all()
material = fit(x[train, :1], y[train])
x, y, stage, strategy, fold = (a[~train] for a in (x, y, stage, strategy, fold))
valid, test = fold == 8, fold == 9
x = x.astype(float)
scores = {"material": sigmoid(x[:, :1] @ material),
          "logistic": sigmoid(x @ w), "neural": sigmoid(np.tanh(x @ u) @ v)}
for name, p in scores.items():
    assert np.all(np.isfinite(p))
    print(name, "validation accuracy/Brier", metrics(p, valid))
best = min(("logistic", "neural"), key=lambda n: metrics(scores[n], valid)[1])
print("Selected", best)
for name, p in scores.items():
    print(name, "test", metrics(p, test))
p = scores[best]
for i in range(4):
    print("stage", i, metrics(p, test & (stage == i)), "policy", i, metrics(p, test & (strategy == i)))
for i in range(10):
    mask = test & (np.floor(10*p) == i)
    if mask.any():
        print("forecast/actual", mask.sum(), round(p[mask].mean(), 4), round(y[mask].mean(), 4))
for name, model in {"logistic": w.tolist(), "neural": [u.T.tolist(), v.tolist()]}.items():
    (directory / (name + ".json")).write_text(json.dumps(model, indent=2) + "\n")
