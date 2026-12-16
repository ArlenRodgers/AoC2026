from collections import defaultdict

d = defaultdict(int)

with open('/home/arlen/clones/aoc2026/day02/input.txt', 'r') as f:
    s = f.read()

for char in s:
    d[char] += 1

print(d)