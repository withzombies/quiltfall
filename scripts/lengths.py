"""Measure placement counts from the compact cohort trace files."""
from pathlib import Path
import sys

import numpy as np

for folder in sys.argv[1:]:
    counts = np.zeros(301, dtype=np.int64)
    caps = starts = 0
    for f in sorted(Path(folder).glob("*.games")):
        data = np.memmap(f, dtype=np.uint8, mode="r")
        end = np.flatnonzero(data >= 128)
        won = data[end] != 130
        lengths = np.diff(end, prepend=-1) - 1
        counts += np.bincount(lengths[won], minlength=301)
        caps += int((~won).sum())
        starts += int((lengths[won] % 2).sum())
    n = counts.sum()
    if not n:
        continue
    print(folder, "completed", n, "caps", caps, "starter wins", starts)
    print("mean", np.arange(301).dot(counts) / n, "median/90/95/99/99.9/max",
          counts.cumsum().searchsorted(np.ceil(n*np.array([.5,.9,.95,.99,.999,1]))))
    print("over 60/80/100/150/200", [int(counts[i+1:].sum()) for i in [60,80,100,150,200]])
