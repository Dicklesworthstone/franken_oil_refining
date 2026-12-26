import collections, sys
old, new = {}, {}
for path, into in zip(sys.argv[1:3], (old, new)):
    with open(path) as f:
        for line in f:
            if line.startswith(("#", "time_s")): continue
            t, o, q, v, u, l, s = line.rstrip("\n").split("\t")
            into[t, o, q] = (v, u, l, s)
gone = [k for k in old if k not in new]
moved = [k for k in old if k in new and old[k] != new[k]]
print("old", len(old), "new", len(new), "gone", len(gone), "moved", len(moved), "hours", len({k[0] for k in moved}))
print(collections.Counter(k[1] for k in moved))
print(collections.Counter(k[2] for k in moved))
objects = {k[1] for k in old}
print("new quantities on older objects", sorted({(k[1], k[2]) for k in new if k not in old and k[1] in objects})[:70])
