"""Texture-mixed flop list for growing the postflop library.

`library/flops.txt` adds flops by real-flop weight, so after the stratified
first slice its next ~270 flops are all unpaired rainbow boards. A library
cut there deals rainbow far more often than real play does. This script keeps
the first `keep` flops of that order (already built) and then adds flops so
the real-flop weight of each stratum (high card, suits, pairedness) tracks the
full 1,755-flop deck; within a stratum it takes the least covered texture
class first, ties broken by the order in flops.txt.

The v6 library (200 flops per spot) was built from
`library/flop-lists/v6-200-mixed.txt`, made with:

    python tools/library-build/scripts/make-flop-list.py \
        library/flops.txt library/flop-lists/v6-200-mixed.txt 200 65

It is deterministic (no randomness): the same flops.txt, N and keep give the
same list. Dealt mix of that list against all real flops: rainbow 41.0% /
39.8%, two-tone 54.8% / 55.1%, monotone 4.1% / 5.2%, paired 17.5% / 17.2%.

usage: make-flop-list.py <flops.txt> <out.txt> [N=200] [keep=65]
"""
import sys
from collections import Counter, defaultdict

flops_txt, out = sys.argv[1:3]
n = int(sys.argv[3]) if len(sys.argv) > 3 else 200
keep = int(sys.argv[4]) if len(sys.argv) > 4 else 65

rows = []
for line in open(flops_txt, encoding="utf-8"):
    if line.strip() and not line.startswith("#"):
        i, flop, weight, cls = line.split()
        rows.append((int(i), flop, int(weight), cls))


def stratum(cls):
    # Class id is high-suits-paired-connectedness; drop connectedness.
    return cls.rsplit("-", 1)[0]


total = sum(r[2] for r in rows)
share = Counter()
class_weight = Counter()
for r in rows:
    share[stratum(r[3])] += r[2] / total
    class_weight[r[3]] += r[2]

picked = rows[:keep]
have = Counter()
have_class = Counter()
for r in picked:
    have[stratum(r[3])] += r[2]
    have_class[r[3]] += r[2]
left = defaultdict(list)
for r in rows[keep:]:
    left[stratum(r[3])].append(r)

while len(picked) < n:
    weight = sum(have.values())
    # Stratum furthest below its real share, then its least covered class.
    s = max((s for s in left if left[s]), key=lambda s: share[s] * weight - have[s])
    r = min(left[s], key=lambda r: (have_class[r[3]] / class_weight[r[3]], r[0]))
    left[s].remove(r)
    picked.append(r)
    have[s] += r[2]
    have_class[r[3]] += r[2]

with open(out, "w", encoding="ascii", newline="\n") as f:
    f.write("\n".join(r[1] for r in picked) + "\n")

got = sum(r[2] for r in picked)
print(f"{len(picked)} flops, {got / total:.1%} of real flops")


def table(name, part):
    real, dealt, count = Counter(), Counter(), Counter()
    for r in rows:
        real[part(r)] += r[2] / total
    for r in picked:
        dealt[part(r)] += r[2] / got
        count[part(r)] += 1
    print(name)
    for k in sorted(real, key=real.get, reverse=True):
        print(f"  {k:4} flops {count[k]:3}  dealt {dealt[k]:6.1%}  real {real[k]:6.1%}")


table("suits", lambda r: r[3].rsplit("-", 3)[1])
table("paired", lambda r: r[3].rsplit("-", 3)[2])
table("high card", lambda r: r[3].rsplit("-", 3)[0])
