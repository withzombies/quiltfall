"""Pack candidate moves from certified play. Usage in docs/analysis.md."""

import collections
import json
import re
import sys
from pathlib import Path


def square(s):
    # The solver stores a 6 × 6 quilt inside an 8 × 8 bitboard.
    return ord(s[0]) - 64 + 8 * int(s[1])


def transform(p, symmetry):
    x, y = p % 8, p // 8
    if symmetry & 1:
        x, y = y, x
    if symmetry & 2:
        x = 7 - x
    if symmetry & 4:
        y = 7 - y
    return 8 * y + x


def add(position, depth, move):
    if depth < 5 or not move or move[0] == "g" or position[2] != "p":
        return
    pieces = re.findall(r"[ck](?:[A-F][1-6])?", position[3:])
    assert len(pieces) == 16 and position[0] == position[1]
    start = 8 * int(position[1])
    cats = [square(p[1:]) for p in pieces[start:start + 8]
            if len(p) == 3 and p[0] == "c"]
    if not cats:
        return
    # Keep only the player's adult formation. The same suggestion can
    # apply to many different enemy layouts, kittens and reserve counts.
    masks = [sum(1 << transform(p, t) for p in cats) for t in range(8)]
    key = min(masks)
    for t, mask in enumerate(masks):
        if mask == key:
            code = transform(square(move[1:]), t) + 64 * (move[0] == "c")
            votes[key][code] += 1
            limits[key][code] = max(depth, limits[key][code])


votes = collections.defaultdict(collections.Counter)
limits = collections.defaultdict(collections.Counter)

if __name__ == "__main__":
    for line in Path(sys.argv[1]).read_text().splitlines():
        state, bound, action = line.split()
        add(state, int(bound), action)
    for path in sys.argv[2:]:
        for state, (winner, bound, action) in json.loads(Path(path).read_text()).items():
            if action:
                assert int(state[1]) == winner
                add(state, bound, action)

    # Store one orientation. Low seven bytes hold the padded board. The
    # eighth byte counts the following (placement, search limit) byte pairs.
    out = bytearray()
    for key, counts in sorted(votes.items()):
        out.extend(key.to_bytes(7, "little"))
        out.append(len(counts))
        for code in sorted(counts, key=lambda c: (-limits[key][c], -counts[c], c)):
            out.extend([code, limits[key][code]])
    sys.stdout.buffer.write(out)
