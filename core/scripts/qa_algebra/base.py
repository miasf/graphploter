"""検算（数論・群・環・体・多項式）の台本の共通の部品: 組の登録・LaTeX の書き方・素直な計算。

答えはどれも、定義のままの総当たり（約数・余り・置換・元の全部）か、sympy の多項式の計算で出す。
"""
import itertools
import math
import random
from fractions import Fraction as F

R = random.Random()
GROUPS = {}


def group(f):
    GROUPS[f.__name__] = f
    return f


def tf(v):
    return "真" if v else "偽"


def pair(defs, claim, right, wrongs):
    """等式の主張を、正しい右辺と、少しだけ違う右辺の対で"""
    yield defs, claim(right), "真"
    w = R.choice([x for x in wrongs if x != right])
    yield defs, claim(w), "偽"


def near(n, least=None):
    out = [n + d for d in (-2, -1, 1, 2)]
    return [v for v in out if least is None or v >= least]


# ---- 書き方 ----
def num(q):
    q = F(q)
    if q.denominator == 1:
        return str(q.numerator)
    return ("-" if q < 0 else "") + r"\frac{%d}{%d}" % (abs(q.numerator), q.denominator)


def poly(cs, x):
    """係数（高い次数から）の多項式の LaTeX"""
    out, n = "", len(cs) - 1
    for i, c in enumerate(cs):
        d = n - i
        if c == 0:
            continue
        body = "" if d == 0 else x if d == 1 else "%s^{%d}" % (x, d) if d > 9 else "%s^%d" % (x, d)
        mag = "" if abs(c) == 1 and d else num(abs(c))
        out += ("-" if c < 0 else "+" if out else "") + mag + body
    return out or "0"


def fin(s, show=str):
    s = list(s)
    return r"\varnothing" if not s else r"\{" + ",".join(show(v) for v in s) + r"\}"


# ---- 整数 ----
def divisors(n):
    return [d for d in range(1, n + 1) if n % d == 0]


def is_prime(n):
    return n > 1 and all(n % d for d in range(2, math.isqrt(n) + 1))


def factors(n):
    out, d = {}, 2
    while n > 1:
        while n % d == 0:
            out[d] = out.get(d, 0) + 1
            n //= d
        d += 1
    return out


def phi(n):
    return sum(math.gcd(k, n) == 1 for k in range(1, n + 1))


def mobius(n):
    f = factors(n)
    return 0 if any(e > 1 for e in f.values()) else (-1) ** len(f)


def order_mod(a, n):
    if math.gcd(a, n) != 1:
        return None
    k, x = 1, a % n
    while x != 1 % n:
        x, k = x * a % n, k + 1
    return k


def legendre(a, p):
    a %= p
    return 0 if a == 0 else 1 if any(x * x % p == a for x in range(1, p)) else -1


PRIMES = [p for p in range(2, 200) if is_prime(p)]


# ---- 置換（0 から始まる像の組） ----
def compose(s, t):
    return tuple(s[t[i]] for i in range(len(s)))


def inverse(s):
    out = [0] * len(s)
    for i, v in enumerate(s):
        out[v] = i
    return tuple(out)


def cycles(s):
    seen, out = set(), []
    for i in range(len(s)):
        c = []
        while i not in seen:
            seen.add(i)
            c.append(i)
            i = s[i]
        if len(c) > 1:
            out.append(c)
    return out


def perm_order(s):
    return math.lcm(1, *(len(c) for c in cycles(s)))


def sign(s):
    return (-1) ** sum(s[i] > s[j] for i, j in itertools.combinations(range(len(s)), 2))


def power(s, k):
    if k < 0:
        s, k = inverse(s), -k
    out = tuple(range(len(s)))
    for _ in range(k):
        out = compose(s, out)
    return out


def cyc(s):
    """巡回の積の LaTeX"""
    c = cycles(s)
    return "".join("(" + r"\ ".join(str(i + 1) for i in x) + ")" for x in c) or "e"


def two_line(s):
    n = len(s)
    return r"\begin{pmatrix}" + "&".join(str(i + 1) for i in range(n)) + r"\\" + "&".join(str(v + 1) for v in s) + r"\end{pmatrix}"


def rperm(n, trivial=False):
    while True:
        s = list(range(n))
        R.shuffle(s)
        if trivial or s != sorted(s):
            return tuple(s)


def generated(gens, op, e):
    out, new = {e}, [e]
    while new:
        x = new.pop()
        for g in gens:
            y = op(x, g)
            if y not in out:
                out.add(y)
                new.append(y)
    return out


# ---- F_p の多項式（低い次数からの組） ----
def trim(a):
    a = list(a)
    while a and a[-1] == 0:
        a.pop()
    return tuple(a)


def pmul(a, b, p):
    if not a or not b:
        return ()
    out = [0] * (len(a) + len(b) - 1)
    for i, x in enumerate(a):
        for j, y in enumerate(b):
            out[i + j] = (out[i + j] + x * y) % p
    return trim(out)


def padd(a, b, p):
    n = max(len(a), len(b))
    return trim(((a[i] if i < len(a) else 0) + (b[i] if i < len(b) else 0)) % p for i in range(n))


def pdivmod(a, b, p):
    a, q = list(a), [0] * max(0, len(a) - len(b) + 1)
    inv = pow(b[-1], -1, p)
    for i in range(len(a) - len(b), -1, -1):
        c = a[i + len(b) - 1] * inv % p
        q[i] = c
        for j, y in enumerate(b):
            a[i + j] = (a[i + j] - c * y) % p
    return trim(q), trim(a)


def polys(p, d, monic=True):
    """次数 d の多項式の全部"""
    for low in itertools.product(range(p), repeat=d):
        for top in (1,) if monic else range(1, p):
            yield low + (top,)


def irreducible(f, p):
    n = len(f) - 1
    return n >= 1 and all(pdivmod(f, g, p)[1] for d in range(1, n // 2 + 1) for g in polys(p, d))


def pgcd(a, b, p):
    while b:
        a, b = b, pdivmod(a, b, p)[1]
    inv = pow(a[-1], -1, p)
    return trim(c * inv % p for c in a)


def pl(f, x):
    return poly(list(reversed(f)) or [0], x)
