"""Balance training across baseline, learned policies, and exhaustive players."""
from pathlib import Path
import shutil
import numpy as np

root = Path("target")
dest = root / "mixed"
dest.mkdir(exist_ok=True)
cohorts = ["baseline", "improved", "round1", "round2", "round3"]
folders = [root / (name + "-100000000") for name in cohorts]
folders.append(root / "exhaustive-500000")
shutil.copyfile(folders[0] / "features.txt", dest / "features.txt")
# Keep both seats, policies, stages and whole-game splits. Copy a balanced
# sample of games from each shard. The exhaustive set contains paired seeds.
for folder, limit in zip(folders, [62500, 15625, 15625, 15625, 15625, 62500]):
    files = sorted(folder.glob("*.bin"))
    assert len(files) == 16
    for file in files:
        assert file.stat().st_size >= 16 * limit or folder==folders[-1]
        rows = np.fromfile(file, dtype=np.int8, count=limit*16).reshape(-1, 16)
        rows.tofile(dest / (folder.name + "-" + file.name))
