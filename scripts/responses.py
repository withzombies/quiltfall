"""Learn candidate replies from full-width studies. No wins or scores are stored."""

import collections
import re
import sys
from pathlib import Path

from formations import square, transform


def examples(lines):
    rotations = [[transform(i, t) for i in range(64)] for t in range(8)]
    training = collections.defaultdict(set)
    for row in lines:
        key, depth, move = row.split()
        if key[2] != "p" or move[0] == "g" or int(depth) < 5:
            continue
        pieces = re.findall(r"[ck](?:[A-F][1-6])?", key[3:])
        assert len(pieces) == 16 and key[0] == key[1]
        if key[0] == "1":
            pieces = pieces[8:] + pieces[:8]
        # Player's cats define the formation. The other three piece types
        # provide yes/no features on the same padded 8 × 8 board.
        placed = [(2 * (i >= 8) + (p[0] == "k"), square(p[1:]))
                  for i, p in enumerate(pieces) if len(p) == 3]
        cats = [sq for kind, sq in placed if kind == 0]
        # With every adult still in reserve, all eight orientations match.
        # Use the kittens and opposing adults to decide which cat to try.
        masks = [sum(1 << t[c] for c in cats) for t in rotations]
        best = min(masks)
        # Include all matching orientations if the formation is symmetric.
        for t, mask in zip(rotations, masks):
            if mask != best:
                continue
            features = sum(1 << (t[sq] + 64 * (kind - 1))
                           for kind, sq in placed if kind)
            action = t[square(move[1:])] + 64 * (move[0] == "c")
            training[best].add((features, action, int(depth)))
    return training


def split(data, counts):
    # Minimize weighted Gini impurity. In a tie, prefer balanced splits
    # and then the smaller feature index, independent of sample order.
    present = collections.defaultdict(collections.Counter)
    for features, action, _ in data:
        while features:
            bit = features & -features
            features ^= bit
            present[bit][action] += 1

    n = len(data)
    best = None
    for bit, yes in present.items():
        k = sum(yes.values())
        if k == n:
            continue
        purity = sum(v * v for v in yes.values()) / k
        purity += sum((v - yes[a]) ** 2 for a, v in counts.items()) / (n - k)
        rank = (purity, min(k, n - k), -bit)
        if best is None or rank > best:
            best = rank
    return -best[2] if best else None


def tree(data, stats):
    counts = collections.Counter(a for _, a, _ in data)
    # A small list is cheap to try directly. If the same features still
    # refer to several attacks, preserve every one for the solver to try.
    if len(counts) > 2 and (bit := split(data, counts)):
        no = tree([row for row in data if not row[0] & bit], stats)
        yes = tree([row for row in data if row[0] & bit], stats)
        stats["splits"] += 1
        return bytes([bit.bit_length() - 1]) + len(no).to_bytes(2, "little") + no + yes

    stats["leaves"] += 1
    limits = collections.Counter()
    for _, action, depth in data:
        limits[action] = max(depth, limits[action])
    stats["moves"] += len(limits)
    # Index 0 is padding and can never be a feature.
    packed = bytearray([0, len(counts)])
    for action in sorted(limits, key=lambda a: (-limits[a], -counts[a], a)):
        packed.extend([action, limits[action]])
    return packed


def main():
    training = examples(Path(sys.argv[1]).read_text().splitlines())
    stats = collections.Counter()
    for mask, samples in sorted(training.items()):
        raw = tree(sorted(samples), stats)
        sys.stdout.buffer.write(mask.to_bytes(7, "little"))
        sys.stdout.buffer.write(len(raw).to_bytes(2, "little"))
        sys.stdout.buffer.write(raw)
    print(len(training), stats, file=sys.stderr)


if __name__ == "__main__":
    main()
