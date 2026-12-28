"""Update the offline matchup viewer and its rectangular CSV export."""
import csv
import json
import math
from pathlib import Path

names = "Engine Prevention Adaptive Reserve Balanced CenterLean Graduate Initiative Defensive Isolate Offensive Fork Center".split()
data = {}
with open("target/styles-12.csv") as file:
    for row in csv.DictReader(file):
        a, b = row["a"], row["b"]
        x, y, f, s, median, long = map(int, list(row.values())[2:])
        data[a+b] = [x, y, 2000-f, 2000-s, median, long]
        data[b+a] = [2000-s-y, 2000-f-x, 2000-s, 2000-f, median, long]

for line in Path("target/mirrors.log").read_text().splitlines():
    fields = line.split()
    a = fields[0]
    if fields[3] == "6":
        data[a+a] = [int(fields[7]), int(fields[9]), int(fields[5]), int(fields[5]),
                     int(fields[17]), int(fields[25])]

with open("target/engine-mirror.csv") as file:
    openings = sorted(csv.DictReader(file), key=lambda r: int(r["opening"]))
assert [int(r["opening"]) for r in openings] == list(range(1000))
assert all(r["winner"] in ("first", "second", "cap", "cycle") for r in openings)
assert all((int(r["period"]) > 0) == (r["winner"] == "cycle") for r in openings)
with open("docs/engine-mirror.csv", "w", newline="") as out:
    writer = csv.DictWriter(out, fieldnames=list(openings[0]), lineterminator="\n")
    writer.writeheader()
    writer.writerows(openings)


def mirror_stats(rows):
    played = sorted(int(r["placements"]) for r in rows if r["winner"] in ("first", "second"))
    n = len(played)
    first = sum(r["winner"] == "first" for r in rows)
    return [first, n-first, n, n, played[n//2], sum(m > 60 for m in played)]


for line in Path("target/final-review.log").read_text().splitlines():
    b, *values = line.split()
    x, y, f, s, median, long = map(int, values)
    if b == "Engine":
        # Confirm that the shared openings still reproduce the league run.
        assert mirror_stats(openings[:100]) == [x, 100-f-x, 100-f, 100-f, median, long]
        data[b+b] = mirror_stats(openings)
    else:
        data["Engine"+b] = [x, y, 100-f, 100-s, median, long]
        data[b+"Engine"] = [100-s-y, 100-f-x, 100-s, 100-f, median, long]

matrix = [[data[a+b] for b in names] for a in names]
for i, row in enumerate(matrix):
    for j, (x,y,n,m,median,long) in enumerate(row):
        assert 0 <= x <= n and 0 <= y <= m and 0 < median <= 300
        assert 0 <= long <= (n if i==j else n+m)
        assert matrix[j][i] == [m-y,n-x,m,n,median,long]
with open("docs/matchups.csv", "w", newline="") as out:
    writer = csv.writer(out, lineterminator="\n")
    writer.writerow(["Row win % (diagonal = first player)"] + names)
    for i, row in enumerate(matrix):
        writer.writerow([names[i]] + [f"{100*(x/n if i==j else (x+y)/(n+m)):.1f}"
                        for j, (x, y, n, m, _, _) in enumerate(row)])

viewer = Path("docs/matchups.html")
template = viewer.read_text()
finished = sorted(int(r["placements"]) for r in openings if r["winner"] in ("first", "second"))
cycles = sum(r["winner"] == "cycle" for r in openings)
caps = len(openings) - len(finished) - cycles
assert len(finished) == matrix[0][0][2]
info = (f"Of 1,000 engine mirror games, {len(finished)} finished. "
        f"The median was {matrix[0][0][4]} placements, "
        f"{matrix[0][0][5]} went past 60 and the longest went to {max(finished)}. "
        f"The 95th percentile among finishes was {finished[math.ceil(.95*len(finished))-1]}. "
        f"{cycles} games entered repeating loops.")
if caps:
    info += f" Another {caps} reached the limit."
start = template.index('<p id="engine-lengths">') + len('<p id="engine-lengths">')
end = template.index('</p>', start)
template = template[:start] + info + template[end:]
start = template.index('<script id="results" type="application/json">') + len('<script id="results" type="application/json">')
end = template.index("</script>", start)
viewer.write_text(template[:start] + json.dumps(matrix, separators=(",", ":")) + template[end:])

# Require a positive record against every personality, including cutoffs
# as non-wins in this acceptance check.
for j, (x, y, _, _, _, _) in enumerate(matrix[0][1:], start=1):
    if x + y <= 100:
        raise SystemExit(f"Engine failed against {names[j]} with {x+y}/200 wins")
print("Engine cleared all 12 matchups")
