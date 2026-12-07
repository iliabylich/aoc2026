import re
import sys
from z3 import Real, Solver, sat

lines = [l for l in open(sys.argv[1]).read().splitlines() if l.strip()]
names = sorted(set(re.findall(r"[A-Za-z_]\w*", " ".join(lines))))
v = {n: Real(n) for n in names}

s = Solver()
for line in lines:
    lhs, rhs = line.split("=", 1)
    s.add(eval(lhs, {"__builtins__": {}}, v) == eval(rhs, {"__builtins__": {}}, v))

if s.check() != sat:
    sys.exit("no solution")

m = s.model()
for n in names:
    val = m[v[n]]
    print(n, "=", val.numerator_as_long() if val.denominator_as_long() == 1 else val.as_decimal(10))
