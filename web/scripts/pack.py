"""Rounds and compresses the first-round files of the solver for the site. Usage: python scripts/pack.py ../first public/first"""
import gzip, os, sys

source, target = sys.argv[1:3]
os.makedirs(target, exist_ok=True)
total = done = 0
for name in sorted(os.listdir(source)):
    data = open(os.path.join(source, name), "rb").read()
    # steps of 1/32; almost never and almost always become never and always
    small = bytes(0 if x <= 3 else 255 if x >= 252 else (x + 4) // 8 * 8 for x in data)
    packed = gzip.compress(small, 9, mtime=0)
    open(os.path.join(target, name + ".gz"), "wb").write(packed)
    total += len(packed)
    done += 1
print(done, "files,", round(total / 1e6, 1), "MB")
