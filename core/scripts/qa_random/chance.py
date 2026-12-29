"""確率: 分布の平均・分散・分位、条件つき確率、ベイズ、和の分布、同時分布と周辺、相関、母関数、順序統計量、マルコフ連鎖。

離散の答えは、値と確率の表を分数で作って総当たりで足す。続いた値の答えは、密度の数値積分（mpmath の 25 桁）。
"""
import itertools
import math

from base import *

E = lambda s: rf"E[{s}]"
P = lambda s: rf"P({s})"
V = lambda s: rf"\operatorname{{Var}}({s})"


# ---- 離散: {値: 確率} ----
def binom(n, p):
    return {k: math.comb(n, k) * p**k * (1 - p) ** (n - k) for k in range(n + 1)}


def mean(d, g=lambda k: k):
    return sum(F(g(k)) * w for k, w in d.items())


def var(d, g=lambda k: k):
    return mean(d, lambda k: F(g(k)) ** 2) - mean(d, g) ** 2


def prob(d, c):
    return sum((w for k, w in d.items() if c(k)), F(0))


def both(a, b):
    return {(i, j): v * w for i, v in a.items() for j, w in b.items()}


def finite_law():
    """有限個の値の分布: (LaTeX, 表)"""
    k = R.randrange(5)
    p = R.choice([F(1, 2), F(1, 3), F(1, 4), F(3, 5), F(2, 5), F(3, 10)])
    if k == 0:
        n = R.randint(3, 10)
        return rf"\operatorname{{Bin}}({n},{num(p)})", binom(n, p)
    if k == 1:
        return rf"\operatorname{{Ber}}({num(p)})", binom(1, p)
    if k == 2:
        N, K, n = R.randint(8, 14), R.randint(3, 6), R.randint(2, 4)
        return rf"\operatorname{{HG}}({N},{K},{n})", {j: F(math.comb(K, j) * math.comb(N - K, n - j), math.comb(N, n)) for j in range(max(0, n - N + K), min(n, K) + 1)}
    vals = list(range(1, R.choice([4, 6, 8]) + 1)) if k == 3 else sorted(R.sample(range(-3, 9), R.randint(3, 5)))
    return r"\{" + ",".join(map(str, vals)) + r"\}", {v: F(1, len(vals)) for v in vals}


def letter():
    return R.choice(["X", "Y", "Z", "W", "T"])


SIDES = [(r"\le ", lambda a, b: a <= b), ("<", lambda a, b: a < b), (r"\ge ", lambda a, b: a >= b), (">", lambda a, b: a > b), ("=", lambda a, b: a == b), (r"\ne ", lambda a, b: a != b)]


@group
def finite_moments():
    X, (tex, d) = letter(), finite_law()
    defs = [rf"{X}\sim {tex}"]
    yield from pair(defs, E(X), mean(d))
    yield from pair(defs, V(X), var(d))
    yield from pair(defs, E(X + "^2"), mean(d, lambda k: k * k))
    a, b = small(), small()
    yield from pair(defs, V(add(coef(a, X), num(b))), a * a * var(d))
    yield from pair(defs, E(rf"({X}-1)^3"), mean(d, lambda k: (k - 1) ** 3))
    yield from pair(defs, E(rf"|{X}-2|"), mean(d, lambda k: abs(k - 2)))
    yield defs, rf"{V(X)}={E(X + '^2')}-{E(X)}^2", "真"
    yield defs, rf"{V(X)}={E(X + '^2')}-{E(X)}", tf(mean(d) ** 2 == mean(d))


@group
def finite_probabilities():
    X, (tex, d) = letter(), finite_law()
    defs = [rf"{X}\sim {tex}"]
    ks = list(d)
    a, b = sorted((R.choice(ks), R.choice(ks)))
    o, f = R.choice(SIDES)
    yield from pair(defs, P(f"{X}{o}{a}"), prob(d, lambda k: f(k, a)))
    yield from pair(defs, P(rf"{a}\le {X}\le {b}"), prob(d, lambda k: a <= k <= b))
    c = prob(d, lambda k: k >= a)
    yield from pair(defs, P(rf"{X}\le {b}\mid {X}\ge {a}"), prob(d, lambda k: a <= k <= b) / c)
    yield from pair(defs, E(rf"{X}\mid {X}\ge {a}"), sum(k * w for k, w in d.items() if k >= a) / c)
    yield from pair(defs, P(rf"{X}^2>{a + 1}"), prob(d, lambda k: k * k > a + 1))
    if min(ks) >= 0:
        yield from pair(defs, P(rf"{X}\text{{ は偶数}}") if False else P(rf"{X}\bmod 2=0"), prob(d, lambda k: k % 2 == 0))
    yield from pair(defs, rf"F_{X}({b})", prob(d, lambda k: k <= b))
    yield from pair(defs, P(rf"{X}={a}\lor {X}={b}"), prob(d, lambda k: k in (a, b)))


@group
def infinite_discrete():
    X, k, j = letter(), R.randrange(3), R.randint(1, 5)
    if k == 0:
        lam = R.choice([F(1), F(2), F(3), F(1, 2), F(5, 2)])
        defs = [rf"{X}\sim\operatorname{{Poisson}}({num(lam)})"]
        pm = lambda i: mp.exp(-m(lam)) * m(lam) ** i / mp.factorial(i)
        yield from pair(defs, E(X), lam)
        yield from pair(defs, V(X), lam)
        yield from pair(defs, E(f"{X}({X}-1)"), lam**2)
        yield from pair(defs, E(f"{X}^2"), lam**2 + lam)
        yield defs, P(f"{X}={j}"), val(pm(j))
        yield from claims(defs, P(f"{X}={j}"), rf"{num(lam**j / math.factorial(j))}e^{{-{num(lam)}}}", rf"{num(lam**j / math.factorial(j - 1) + (j == 1))}e^{{-{num(lam)}}}")
        yield defs, P(rf"{X}\ge {j}"), val(1 - sum(pm(i) for i in range(j)))
        yield defs, P(rf"{X}={j}\mid {X}\ge 1"), val(pm(j) / (1 - pm(0)))
        yield defs, E(f"2^{X}"), val(mp.exp(m(lam)))
        yield defs, P(rf"{X}\bmod 2=0"), val((1 + mp.exp(-2 * m(lam))) / 2)
    else:
        p, r = R.choice([F(1, 2), F(1, 3), F(1, 4), F(2, 5)]), 1 if k == 1 else R.randint(2, 4)
        defs = [rf"{X}\sim\operatorname{{Geom}}({num(p)})" if k == 1 else rf"{X}\sim\operatorname{{NB}}({r},{num(p)})"]
        pm = lambda i: math.comb(i - 1, r - 1) * p**r * (1 - p) ** (i - r)
        j += r
        yield from pair(defs, E(X), r / p)
        yield from pair(defs, V(X), r * (1 - p) / p**2)
        yield from pair(defs, P(f"{X}={j}"), pm(j))
        yield from pair(defs, P(rf"{X}>{j}"), 1 - sum(pm(i) for i in range(r, j + 1)))
        yield from pair(defs, E(f"{X}^2"), r * (1 - p) / p**2 + (r / p) ** 2)
        if k == 1:
            yield from pair(defs, P(rf"{X}>{j + 2}\mid {X}>{j}"), (1 - p) ** 2)
            yield from pair(defs, E(rf"{X}\mid {X}>{j}"), j + 1 / p)
            yield from pair(defs, P(rf"{X}\bmod 2=0"), (1 - p) / (2 - p))


def continuous():
    """(LaTeX, 密度, 下端, 上端, 中の点)"""
    a, b, s = R.randint(-2, 1), R.randint(2, 4), R.choice([1, 2, 3])
    ga = R.choice([F(1, 2), F(3, 2), F(2), F(3)])
    q = R.choice([F(1), F(2), F(3), F(1, 2)])
    al, be = R.randint(1, 4), R.randint(1, 4)
    nu = R.randint(1, 6)
    return R.choice([
        (rf"N({a},{s * s})", lambda x: mp.npdf(x, a, s), -mp.inf, mp.inf, mp.mpf(a)),
        (rf"N({a},{num(q)})", lambda x: mp.npdf(x, a, mp.sqrt(m(q))), -mp.inf, mp.inf, mp.mpf(a)),
        (rf"U({a},{b})", lambda x: mp.mpf(1) / (b - a), mp.mpf(a), mp.mpf(b), mp.mpf(a + b) / 2),
        (rf"\operatorname{{Exp}}({num(q)})", lambda x: m(q) * mp.exp(-m(q) * x), mp.mpf(0), mp.inf, 1 / m(q)),
        (rf"\operatorname{{Gamma}}({num(ga + 1)},{num(q)})", lambda x: x ** m(ga) * mp.exp(-x / m(q)) / mp.gamma(m(ga) + 1) / m(q) ** (m(ga) + 1), mp.mpf(0), mp.inf, m(q * (ga + 1))),
        (rf"\operatorname{{Beta}}({al},{be})", lambda x: x ** (al - 1) * (1 - x) ** (be - 1) / mp.beta(al, be), mp.mpf(0), mp.mpf(1), mp.mpf(al) / (al + be)),
        (rf"\chi^2({nu + 2})", lambda x: x ** (m(nu) / 2) * mp.exp(-x / 2) / 2 ** (m(nu) / 2 + 1) / mp.gamma(m(nu) / 2 + 1), mp.mpf(0), mp.inf, mp.mpf(nu)),
        (rf"\operatorname{{Weibull}}({s},{b})", lambda x: mp.mpf(s) / b * (x / b) ** (s - 1) * mp.exp(-(x / b) ** s), mp.mpf(0), mp.inf, mp.mpf(b))])


def integral(f, lo, hi, mid, cuts=()):
    pts = sorted({lo, hi, *(c for c in [mid, mid + 3, mid - 3, mid + 10, mid - 10, *cuts] if lo < c < hi)})
    return mp.quad(f, pts)


@group
def continuous_moments():
    X, (tex, f, lo, hi, mid) = letter(), continuous()
    defs = [rf"{X}\sim {tex}"]
    I = lambda g, cuts=(): integral(lambda x: g(x) * f(x), lo, hi, mid, cuts)
    assert abs(I(lambda x: 1) - 1) < 1e-9, tex
    mu, m2, m3 = I(lambda x: x), I(lambda x: x * x), I(lambda x: x**3)
    yield defs, E(X), val(mu)
    yield defs, V(X), val(m2 - mu * mu)
    yield defs, E(X + "^2"), val(m2)
    yield defs, E(X + "^3"), val(m3)
    yield defs, E(rf"|{X}|"), val(I(abs, [mp.mpf(0)]))
    yield defs, rf"\sigma({X})", val(mp.sqrt(m2 - mu * mu))
    yield defs, E(f"e^{{-{X}^2}}"), val(I(lambda x: mp.exp(-x * x), [mp.mpf(0)]))
    a, b = small(), small()
    yield defs, V(add(coef(a, X), num(b))), val(a * a * (m2 - mu * mu))
    yield defs, rf"{V(X)}={E(rf'({X}-{E(X)})^2')}", "真"
    yield defs, rf"{V(X)}={E(X + '^2')}", tf(abs(mu) < 1e-12)


@group
def continuous_probabilities():
    X, (tex, f, lo, hi, mid) = letter(), continuous()
    defs = [rf"{X}\sim {tex}"]
    unit = lo == 0 and hi == 1
    a, b = sorted(R.sample([F(k, 10) for k in range(1, 10)], 2)) if unit else sorted(R.sample([F(k, 2) for k in range(-1, 8)], 2))
    cdf = lambda t: mp.mpf(0) if m(t) <= lo else mp.mpf(1) if m(t) >= hi else integral(f, lo, m(t), mid)
    A, B = cdf(a), cdf(b)
    yield defs, P(rf"{X}\le {num(a)}"), val(A)
    yield defs, P(rf"{num(a)}<{X}<{num(b)}"), val(B - A)
    yield defs, P(rf"{X}\ge {num(b)}"), val(1 - B)
    yield defs, P(f"{X}={num(a)}"), "0"
    yield defs, rf"F_{X}({num(b)})", val(B)
    if lo < m(b) < hi:
        yield defs, rf"f_{X}({num(b)})", val(f(m(b)))
    if A < 0.999:
        yield defs, P(rf"{X}\le {num(b)}\mid {X}>{num(a)}"), val((B - A) / (1 - A))
        cut = max(lo, m(a))
        yield defs, E(rf"{X}\mid {X}>{num(a)}"), val(integral(lambda x: x * f(x), cut, hi, mid) / (1 - A))
    root = [mp.sqrt(m(abs(b)))]
    if b > 0:
        c = root[0]
        w = integral(f, max(lo, -c), min(hi, c), mid) if min(hi, c) > max(lo, -c) else 0
        yield defs, P(rf"{X}^2<{num(b)}"), val(w)
    yield defs, rf"{P(rf'{X}>{num(a)}')}=1-{P(rf'{X}<{num(a)}')}", "真"
    if 0 < A < 1:
        yield defs, rf"{P(rf'{X}>{num(a)}')}={P(rf'{X}<{num(a)}')}", tf(abs(A - 0.5) < 1e-12)


@group
def quantiles():
    X, (tex, f, lo, hi, mid) = letter(), continuous()
    defs = [rf"{X}\sim {tex}"]
    p = R.choice([F(1, 4), F(1, 2), F(9, 10), F(19, 20), F(39, 40), F(1, 10)])
    g = lambda t: integral(f, lo, t, mid) - m(p)
    a, b = (lo if lo > -mp.inf else mid - 40), (hi if hi < mp.inf else mid + 60)
    q = mp.findroot(g, (a, b), solver="anderson", tol=1e-20, maxsteps=200, verify=False)
    assert abs(g(q)) < 1e-15, (tex, p, g(q))
    yield defs, rf"\operatorname{{quantile}}({X},{dec(p) if R.random() < .5 else num(p)})", val(q)
    if p == F(1, 2):
        yield defs, rf"\operatorname{{median}}({X})", val(q)
    lo2 = F(int(mp.floor(q * 100)), 100)
    yield defs, rf"{P(rf'{X}\le {num(lo2 + F(1, 50))}')}>{num(p)}", "真"
    yield defs, rf"{P(rf'{X}\le {num(lo2 - F(1, 50))}')}>{num(p)}", "偽"


@group
def two_dice():
    X, Y = R.choice([("X", "Y"), ("A", "B"), ("U", "V"), ("X_1", "X_2")])
    n = R.choice([4, 6, 6, 8])
    die = {k: F(1, n) for k in range(1, n + 1)}
    j = both(die, die)
    dt = r"\{" + ",".join(map(str, die)) + r"\}"
    defs = [rf"{X},{Y}\sim {dt}"] if X != "X_1" else [rf"X_k\sim {dt}"]
    s, t = R.randint(3, 2 * n - 1), R.randint(1, n - 1)
    yield from pair(defs, P(f"{X}+{Y}={s}"), prob(j, lambda k: sum(k) == s))
    yield from pair(defs, P(rf"{X}+{Y}={s}\mid {X}>{t}") if s > t + 1 else P(f"{X}<{Y}"), prob(j, lambda k: sum(k) == s and k[0] > t) / prob(j, lambda k: k[0] > t) if s > t + 1 else prob(j, lambda k: k[0] < k[1]))
    yield from pair(defs, E(rf"\max({X},{Y})"), mean(j, max))
    yield from pair(defs, E(rf"{X}{Y}"), mean(j, lambda k: k[0] * k[1]))
    yield from pair(defs, V(f"{X}-2{Y}"), var(j, lambda k: k[0] - 2 * k[1]))
    yield from pair(defs, E(rf"{X}\mid {X}+{Y}={s}"), sum(k[0] * w for k, w in j.items() if sum(k) == s) / prob(j, lambda k: sum(k) == s))
    yield from pair(defs, rf"\operatorname{{Cov}}({X},{X}+{Y})", var(die))
    cov = mean(j, lambda k: k[0] * max(k)) - mean(die) * mean(j, max)
    yield from pair(defs, rf"\operatorname{{Cov}}({X},\max({X},{Y}))", cov)
    yield defs, rf"\rho({X},{X}+{Y})", val(1 / mp.sqrt(2))
    yield from pair(defs, P(rf"\max({X},{Y})\le {t}"), prob(j, lambda k: max(k) <= t))
    yield from pair(defs, P(rf"{X}{Y}\bmod 2=0"), prob(j, lambda k: k[0] * k[1] % 2 == 0))
    yield from pair(defs, P(rf"|{X}-{Y}|\ge {t}"), prob(j, lambda k: abs(k[0] - k[1]) >= t))
    yield from pair(defs, P(rf"\min({X},{Y})={t}\mid {X}\ne {Y}"), prob(j, lambda k: min(k) == t and k[0] != k[1]) / prob(j, lambda k: k[0] != k[1]))


@group
def three_dice():
    n = R.choice([4, 6])
    die = {k: F(1, n) for k in range(1, n + 1)}
    j = {k: F(1, n**3) for k in itertools.product(die, repeat=3)}
    defs = [r"X_1,X_2,X_3\sim\{" + ",".join(map(str, die)) + r"\}"]
    s = R.randint(6, 3 * n - 3)
    yield from pair(defs, P(rf"X_1+X_2+X_3={s}"), prob(j, lambda k: sum(k) == s))
    yield from pair(defs, P(rf"\sum_{{k=1}}^{{3}}X_k\ge {s}"), prob(j, lambda k: sum(k) >= s))
    yield from pair(defs, P(rf"\max(X_1,X_2,X_3)={n - 1}"), prob(j, lambda k: max(k) == n - 1))
    yield from pair(defs, E(r"\min(X_1,X_2,X_3)"), mean(j, min))
    yield from pair(defs, P(r"X_1<X_2<X_3"), prob(j, lambda k: k[0] < k[1] < k[2]))
    yield from pair(defs, V(r"\frac{X_1+X_2+X_3}{3}"), var(die) / 3)


@group
def sums_of_laws():
    """和の分布: 名前の付いた分布の主張と、値"""
    k = R.randrange(5)
    if k == 0:
        a, b, p = R.randint(2, 5), R.randint(2, 5), R.choice([F(1, 2), F(1, 3), F(1, 4)])
        defs = [rf"X\sim\operatorname{{Bin}}({a},{num(p)})", rf"Y\sim\operatorname{{Bin}}({b},{num(p)})"]
        j = R.randint(1, a + b - 1)
        yield from pair(defs, P(f"X+Y={j}"), binom(a + b, p)[j])
        yield from pair(defs, P(rf"X={1}\mid X+Y={j}"), binom(a, p)[1] * binom(b, p).get(j - 1, 0) / binom(a + b, p)[j])
        yield defs, rf"X+Y\sim\operatorname{{Bin}}({a + b},{num(p)})", "真"
        yield defs, rf"X+Y\sim\operatorname{{Bin}}({a + b + 1},{num(p)})", "偽"
    elif k == 1:
        a, b = R.randint(1, 4), R.randint(1, 4)
        defs = [rf"X\sim\operatorname{{Poisson}}({a})", rf"Y\sim\operatorname{{Poisson}}({b})"]
        j = R.randint(1, 6)
        yield defs, P(f"X+Y={j}"), val(mp.exp(-a - b) * mp.mpf(a + b) ** j / mp.factorial(j))
        yield from pair(defs, P(rf"X=1\mid X+Y={j}"), binom(j, F(a, a + b))[1])
        yield from pair(defs, E(rf"X\mid X+Y={j}"), F(j * a, a + b))
        yield defs, rf"X+Y\sim\operatorname{{Poisson}}({a + b})", "真"
        yield defs, rf"X+Y\sim\operatorname{{Poisson}}({a + b + 1})", "偽"
    elif k == 2:
        a, b, s, t, c = small(), small(), R.randint(1, 4), R.randint(1, 4), small()
        defs = [rf"X\sim N({a},{s})", rf"Y\sim N({b},{t})"]
        mu, v = a + c * b, s + c * c * t
        z = add("X", coef(c, "Y"))
        q = R.randint(-3, 4)
        yield defs, P(rf"{z}\le {q}"), val(mp.ncdf(q, mu, mp.sqrt(v)))
        yield defs, rf"{z}\sim N({mu},{v})", "真"
        yield defs, rf"{z}\sim N({mu},{v + 1})", "偽"
        yield defs, rf"\operatorname{{quantile}}({z},0.9)", val(mu + mp.sqrt(v) * mp.sqrt(2) * mp.erfinv(mp.mpf(4) / 5))
        yield defs, P(r"X<Y"), val(mp.ncdf(0, a - b, mp.sqrt(s + t)))
    elif k == 3:
        q, a = R.choice([F(1), F(2), F(1, 2)]), R.randint(1, 3)
        defs = [rf"X,Y\sim\operatorname{{Exp}}({num(q)})"]
        l = m(q)
        yield defs, P(rf"X+Y\le {a}"), val(1 - mp.exp(-l * a) * (1 + l * a))
        yield defs, P(rf"\min(X,Y)>{a}"), val(mp.exp(-2 * l * a))
        yield defs, P(rf"\max(X,Y)\le {a}"), val((1 - mp.exp(-l * a)) ** 2)
        yield from pair(defs, P(r"X>2Y"), F(1, 3))
        yield from pair(defs, E(r"\max(X,Y)"), F(3, 2) / q)
        yield from pair(defs, E(r"|X-Y|"), 1 / q)
        yield defs, rf"X+Y\sim\operatorname{{Gamma}}(2,{num(1 / q)})", "真"
        yield defs, rf"X+Y\sim\operatorname{{Gamma}}(3,{num(1 / q)})", "偽"
        yield defs, rf"\min(X,Y)\sim\operatorname{{Exp}}({num(2 * q)})", "真"
        yield defs, rf"\min(X,Y)\sim\operatorname{{Exp}}({num(q)})", "偽"
    else:
        a = F(R.randint(1, 19), 10)
        defs = [r"X,Y\sim U(0,1)"]
        yield from pair(defs, P(rf"X+Y\le {num(a)}"), a * a / 2 if a <= 1 else 1 - (2 - a) ** 2 / 2)
        b = F(R.randint(1, 9), 10)
        yield defs, P(rf"XY\le {num(b)}"), val(m(b) * (1 - mp.log(m(b))))
        yield from pair(defs, P(rf"|X-Y|\le {num(b)}"), 1 - (1 - b) ** 2)
        yield from pair(defs, E(r"\max(X,Y)"), F(2, 3))
        yield from pair(defs, V(r"XY"), F(7, 144))
        yield from pair(defs, E(r"(X-Y)^2"), F(1, 6))
        yield defs, P(r"X^2+Y^2\le 1"), val(mp.pi / 4)
        yield from pair(defs, P(rf"Y\le X^2"), F(1, 3))


@group
def own_mass():
    """自分で決めた分布（離散）"""
    n = R.randint(3, 5)
    w = [R.randint(1, 5) for _ in range(n)]
    d = {k: F(w[k - 1], sum(w)) for k in range(1, n + 1)}
    X = R.choice("XYZ")
    k = R.randrange(3)
    if k == 0:
        t = n * (n + 1) // 2
        d = {i: F(i, t) for i in range(1, n + 1)}
        defs = [rf"p_{X}(k)=\frac{{k}}{{{t}}}\ (k={','.join(map(str, d))})"]
    elif k == 1:
        defs = [rf"P({X}={i})={num(q)}" for i, q in d.items()]
    else:
        defs = [",\\ ".join(rf"P({X}={i})={num(q)}" for i, q in d.items())]
    yield from pair(defs, E(X), mean(d))
    yield from pair(defs, V(X), var(d))
    yield from pair(defs, P(rf"{X}\ge 2"), prob(d, lambda i: i >= 2))
    yield from pair(defs, P(rf"{X}=2\mid {X}\ge 2"), d[2] / prob(d, lambda i: i >= 2))
    yield from pair(defs, E(rf"\frac{{1}}{{{X}}}"), mean(d, lambda i: F(1, i)))
    yield from pair(defs, E(rf"2^{X}"), mean(d, lambda i: 2**i))


@group
def own_density():
    X = R.choice("XYZ")
    k = R.randint(1, 4)
    form, dens, lo, hi = R.choice([
        (rf"{num(k + 1)}x^{k}\ (0\le x\le 1)", lambda x: (k + 1) * x**k, 0, 1), (r"6x(1-x)\ (0\le x\le 1)", lambda x: 6 * x * (1 - x), 0, 1), (r"\frac{x}{8}\ (0\le x\le 4)", lambda x: x / 8, 0, 4),
        (r"2e^{-2x}\ (x\ge 0)", lambda x: 2 * mp.exp(-2 * x), 0, mp.inf), (r"\frac{1}{2}\sin x\ (0\le x\le\pi)", lambda x: mp.sin(x) / 2, 0, mp.pi), (r"\frac{3}{x^4}\ (x\ge 1)", lambda x: 3 / x**4, 1, mp.inf),
        (r"\frac{1}{2}e^{-|x|}", lambda x: mp.exp(-abs(x)) / 2, -mp.inf, mp.inf), (r"1-|x|\ (|x|\le 1)", lambda x: 1 - abs(x), -1, 1)])
    f = lambda g, a=lo, b=hi: mp.quad(lambda x: g(x) * dens(x), sorted({mp.mpf(a), mp.mpf(b), *(mp.mpf(c) for c in (0, 1, 5) if a < c < b)}))
    defs = [rf"f_{X}(x)={form}"]
    mu, m2 = f(lambda x: x), f(lambda x: x * x)
    yield defs, E(X), val(mp.chop(mu))
    yield defs, V(X), val(m2 - mu * mu)
    a = F(1, 2) if hi == 1 else F(3, 2)
    yield defs, P(rf"{X}\le {num(a)}"), val(f(lambda x: 1, lo, m(a)))
    yield defs, rf"F_{X}({num(a)})", val(f(lambda x: 1, lo, m(a)))
    yield defs, P(rf"{X}>{num(a / 2)}\mid {X}<{num(a)}") if m(a / 2) > lo else P(rf"{X}>2"), val(f(lambda x: 1, m(a / 2), m(a)) / f(lambda x: 1, lo, m(a)) if m(a / 2) > lo else f(lambda x: 1, 2, hi))
    yield defs, rf"\operatorname{{median}}({X})", val(mp.chop(mp.findroot(lambda t: f(lambda x: 1, lo, t) - 0.5, (m(a) * 0.9, m(a) * 1.1))))


@group
def joint_densities():
    form, dens = R.choice([("x+y", lambda x, y: x + y), ("4xy", lambda x, y: 4 * x * y), (r"\frac{3}{2}(x^2+y^2)", lambda x, y: (x * x + y * y) * 3 / 2), (r"\frac{6}{5}(x+y^2)", lambda x, y: (x + y * y) * 6 / 5), (r"6x^2y", lambda x, y: 6 * x * x * y)])
    I = lambda g: mp.quad(lambda x: mp.quad(lambda y: g(x, y) * dens(x, y), [0, 1]), [0, 1])
    fr = lambda v: F(int(mp.nint(v * 10**18)), 10**18).limit_denominator(5000)
    defs = [rf"f_{{X,Y}}(x,y)={form}\ (0\le x\le 1,\ 0\le y\le 1)"]
    ex, ey, exy = (I(g) for g in (lambda x, y: x, lambda x, y: y, lambda x, y: x * y))
    yield from pair(defs, E("X"), fr(ex))
    yield from pair(defs, E("XY"), fr(exy))
    yield from pair(defs, r"\operatorname{Cov}(X,Y)", fr(exy - ex * ey))
    yield from pair(defs, V("Y"), fr(I(lambda x, y: y * y) - ey**2))
    t = F(R.randint(1, 3), 4)
    fx = mp.quad(lambda y: dens(m(t), y), [0, 1])
    yield from pair(defs, f"f_X({num(t)})", fr(fx))
    yield from pair(defs, E(rf"Y\mid X={num(t)}"), fr(mp.quad(lambda y: y * dens(m(t), y), [0, 1]) / fx))
    yield from pair(defs, P(rf"X+Y\le 1"), fr(mp.quad(lambda x: mp.quad(lambda y: dens(x, y), [0, 1 - x]), [0, 1])))
    yield from pair(defs, P(rf"X<Y"), fr(mp.quad(lambda x: mp.quad(lambda y: dens(x, y), [x, 1]), [0, 1])))
    yield from pair(defs, P(rf"Y\le\frac{{1}}{{2}}\mid X\le {num(t)}"), fr(mp.quad(lambda x: mp.quad(lambda y: dens(x, y), [0, 0.5]), [0, m(t)]) / mp.quad(lambda x: mp.quad(lambda y: dens(x, y), [0, 1]), [0, m(t)])))
    yield defs, r"X\perp Y", tf(form in ("4xy", "6x^2y"))


@group
def joint_table():
    """同時分布の表から、周辺・条件つき・相関"""
    a, b = R.randint(2, 3), 2
    w = {(i, j): R.randint(0, 4) for i in range(a) for j in range(b)}
    t = sum(w.values())
    if t < 6 or any(sum(w[i, j] for j in range(b)) == 0 for i in range(a)) or any(sum(w[i, j] for i in range(a)) == 0 for j in range(b)):
        return
    d = {k: F(v, t) for k, v in w.items()}
    defs = [rf"P(X={i},Y={j})={num(q)}" for (i, j), q in d.items()]
    yield from pair(defs, P("X=1"), prob(d, lambda k: k[0] == 1))
    yield from pair(defs, E("Y"), mean(d, lambda k: k[1]))
    yield from pair(defs, E("XY"), mean(d, lambda k: k[0] * k[1]))
    yield from pair(defs, r"\operatorname{Cov}(X,Y)", mean(d, lambda k: k[0] * k[1]) - mean(d, lambda k: k[0]) * mean(d, lambda k: k[1]))
    yield from pair(defs, P(r"X=1\mid Y=1"), d[1, 1] / prob(d, lambda k: k[1] == 1))
    yield from pair(defs, E(r"X\mid Y=0"), sum(k[0] * q for k, q in d.items() if k[1] == 0) / prob(d, lambda k: k[1] == 0))
    yield from pair(defs, P(r"X=Y"), prob(d, lambda k: k[0] == k[1]))
    ind = all(q == prob(d, lambda k: k[0] == i) * prob(d, lambda k: k[1] == j) for (i, j), q in d.items())
    yield defs, r"X\perp Y", tf(ind)


@group
def bayes():
    p, s, f = F(R.choice([1, 2, 5, 10]), 100), F(R.choice([80, 90, 95, 99]), 100), F(R.choice([1, 5, 10]), 100)
    A, B = R.choice([("D", "T"), ("A", "B"), ("H", "E")])
    q = p * s + (1 - p) * f
    n = R.choice([num, dec])
    no = R.choice([rf"{A}^c", rf"\overline{{{A}}}", rf"\neg {A}"])
    defs = [rf"P({A})={n(p)}", rf"P({B}\mid {A})={n(s)}", rf"P({B}\mid {no})={n(f)}"]
    yield from pair(defs, rf"P({A}\mid {B})", p * s / q)
    yield from pair(defs, rf"P({B})", q)
    yield from pair(defs, rf"P({A}\cap {B})", p * s)
    # 同じ問いを、乱数で（ベルヌーイの混ぜ合わせ）
    d2 = [rf"D\sim\operatorname{{Ber}}({num(p)})", rf"S\sim\operatorname{{Ber}}({num(s)})", rf"G\sim\operatorname{{Ber}}({num(f)})", r"T=DS+(1-D)G"]
    yield from pair(d2, r"P(D=1\mid T=1)", p * s / q)
    yield from pair(d2, r"P(T=1)", q)


@group
def events_as_sets():
    n = R.choice([6, 8, 10, 12])
    om = range(1, n + 1)
    A, B = (sorted(R.sample(om, R.randint(2, n - 2))) for _ in range(2))
    st = lambda s: r"\{" + ",".join(map(str, s)) + r"\}"
    a, b = set(A), set(B)
    if not a & b:
        return
    defs = [rf"\Omega=\{{1,2,\dots,{n}\}}" if R.random() < 0.5 else rf"\Omega={st(om)}", f"A={st(A)}", f"B={st(B)}", r"P(E)=\frac{|E|}{|\Omega|}"]
    yield from pair(defs, r"P(A)", F(len(a), n))
    yield from pair(defs, r"P(A\cup B)", F(len(a | b), n))
    yield from pair(defs, r"P(A\mid B)", F(len(a & b), len(b)))
    yield defs, r"P(A\cap B)=P(A)P(B)", tf(F(len(a & b), n) == F(len(a), n) * F(len(b), n))
    yield defs, r"P(A\cup B)=P(A)+P(B)-P(A\cap B)", "真"
    yield defs, r"P(A\cup B)=P(A)+P(B)", tf(not a & b)
    yield defs, r"P(A\mid B)=\frac{P(B\mid A)P(A)}{P(B)}", "真"


@group
def order_statistics():
    n, k = R.randint(3, 6), R.randrange(3)
    if k == 0:
        defs = [rf"X_1,\dots,X_{n}\sim U(0,1)"]
        t = F(R.randint(1, 9), 10)
        mx, mn = rf"\max_{{1\le i\le {n}}}X_i", rf"\min_{{1\le i\le {n}}}X_i"
        yield from pair(defs, E(mx), F(n, n + 1))
        yield from pair(defs, E(mn), F(1, n + 1))
        yield from pair(defs, V(mx), F(n, (n + 1) ** 2 * (n + 2)))
        yield from pair(defs, P(rf"{mx}\le {num(t)}"), t**n)
        yield from pair(defs, P(rf"{mn}>{num(t)}"), (1 - t) ** n)
        j = R.randint(2, n - 1)
        yield from pair(defs, E(rf"X_{{({j})}}"), F(j, n + 1))
        yield from pair(defs, P(rf"X_{{({j})}}\le {num(t)}"), sum(binom(n, t)[i] for i in range(j, n + 1)))
        yield from pair(defs, E(f"{mx}-{mn}"), F(n - 1, n + 1))
    elif k == 1:
        q = R.choice([F(1), F(2), F(1, 2)])
        defs = [rf"X_1,\dots,X_{n}\sim\operatorname{{Exp}}({num(q)})"]
        yield from pair(defs, E(rf"\min(X_1,\dots,X_{n})"), 1 / (n * q))
        yield from pair(defs, E(rf"\max(X_1,\dots,X_{n})"), sum(F(1, i) for i in range(1, n + 1)) / q)
        yield defs, P(rf"\max(X_1,\dots,X_{n})\le 1"), val((1 - mp.exp(-m(q))) ** n)
        yield from pair(defs, E(rf"X_{{(2)}}"), (F(1, n) + F(1, n - 1)) / q)
    else:
        n = 3
        s = R.choice([4, 6])
        die = {t: F(1, s**n) for t in itertools.product(range(1, s + 1), repeat=n)}
        defs = [rf"X_1,X_2,X_3\sim\{{{','.join(map(str, range(1, s + 1)))}\}}"]
        yield from pair(defs, E(r"X_{(2)}"), mean(die, lambda t: sorted(t)[1]))
        yield from pair(defs, P(r"X_{(2)}=2"), prob(die, lambda t: sorted(t)[1] == 2))
        yield from pair(defs, E(r"\max_{1\le i\le 3}X_i"), mean(die, max))
        yield from pair(defs, P(r"X_{(3)}-X_{(1)}\le 1"), prob(die, lambda t: max(t) - min(t) <= 1))


@group
def generating_functions():
    X, k = R.choice("XYZ"), R.randrange(6)
    n, p, l = R.randint(2, 6), R.choice([F(1, 2), F(1, 3), F(1, 4)]), R.randint(1, 4)
    a, s = small(), R.randint(1, 3)
    law, M, bad, at, value = [
        (rf"\operatorname{{Bin}}({n},{num(p)})", rf"\left({num(1 - p)}+{num(p)}e^t\right)^{n}", rf"\left({num(1 - p)}+{num(p)}e^t\right)^{n + 1}", F(1), lambda t: (1 - m(p) + m(p) * mp.exp(t)) ** n),
        (rf"\operatorname{{Poisson}}({l})", rf"e^{{{l}(e^t-1)}}", rf"e^{{{l + 1}(e^t-1)}}", F(1), lambda t: mp.exp(l * (mp.exp(t) - 1))),
        (rf"N({a},{s * s})", rf"e^{{{add(coef(a, 't'), coef(F(s * s, 2), 't^2'))}}}", rf"e^{{{add(coef(a, 't'), coef(F(s * s), 't^2'))}}}", F(1, 2), lambda t: mp.exp(a * t + s * s * t * t / 2)),
        (rf"\operatorname{{Exp}}({l + 1})", rf"\frac{{{l + 1}}}{{{l + 1}-t}}", rf"\frac{{{l + 1}}}{{{l + 2}-t}}", F(1), lambda t: (l + 1) / (l + 1 - t)),
        (r"U(0,1)", r"\frac{e^t-1}{t}", r"\frac{e^t+1}{t}", F(1), lambda t: (mp.exp(t) - 1) / t),
        (rf"\operatorname{{Geom}}({num(p)})", rf"\frac{{{num(p)}e^t}}{{1-{num(1 - p)}e^t}}", rf"\frac{{{num(p)}}}{{1-{num(1 - p)}e^t}}", F(-1), lambda t: m(p) * mp.exp(t) / (1 - (1 - m(p)) * mp.exp(t)))][k]
    defs = [rf"{X}\sim {law}"]
    yield defs, E(rf"e^{{{num(at) if at != 1 else ''}{X}}}") if at != -1 else E(rf"e^{{-{X}}}"), val(value(m(at)))
    yield defs + [rf"M(t)={E(rf'e^{{t{X}}}')}"], rf"M({num(at)})", val(value(m(at)))
    yield defs + [rf"M(t)={E(rf'e^{{t{X}}}')}"], rf"M'(0)={E(X)}", "真"
    yield defs + [rf"M(t)={E(rf'e^{{t{X}}}')}"], rf"M'(0)={E(X)}+1", "偽"
    yield defs + [rf"M(t)={E(rf'e^{{t{X}}}')}"], rf"M''(0)-M'(0)^2={V(X)}", "真"
    if k in (0, 1, 2):
        yield from claims(defs, E(rf"e^{{t{X}}}"), M, bad)
        yield from claims(defs, rf"M_{X}(t)", M, bad)
    if k in (0, 1):
        G = rf"\left({num(1 - p)}+{num(p)}s\right)^{n}" if k == 0 else rf"e^{{{l}(s-1)}}"
        yield from claims(defs, E(rf"s^{X}"), G, G.replace("s", "2s"))
        yield defs, E(rf"{X}^3"), val(mp.diff(value, 0, 3))


@group
def normal_pairs():
    r = R.choice([F(1, 2), F(-1, 2), F(3, 5), F(-4, 5), F(0)])
    s, t, a, b = R.randint(1, 3), R.randint(1, 3), small(zero=True), small(zero=True)
    c = r * s * t
    defs = [rf"(X,Y)\sim N\left(({a},{b}),\begin{{pmatrix}}{s * s}&{num(c)}\\{num(c)}&{t * t}\end{{pmatrix}}\right)"]
    yield from pair(defs, r"\operatorname{Cov}(X,Y)", c)
    yield from pair(defs, r"\rho(X,Y)", r)
    yield from pair(defs, E("XY"), c + a * b)
    yield from pair(defs, V("X-Y"), s * s + t * t - 2 * c)
    x = small(zero=True)
    yield from pair(defs, E(rf"Y\mid X={x}"), b + c / (s * s) * (x - a))
    yield from pair(defs, V(rf"Y\mid X={x}"), t * t * (1 - r * r))
    yield defs, P("X<Y"), val(mp.ncdf(0, a - b, mp.sqrt(s * s + t * t - 2 * m(c))))
    yield defs, P(f"X>{a},Y>{b}"), val(mp.mpf(1) / 4 + mp.asin(m(r)) / (2 * mp.pi))
    yield defs, r"X\perp Y", tf(r == 0)
    yield from pair(defs, E("X^2Y") if False else E("X^2Y^2"), (s * s + a * a) * (t * t + b * b) + 2 * c * c + 4 * a * b * c)


def solve_linear(A, b):
    n = len(A)
    M = [list(map(F, r)) + [F(v)] for r, v in zip(A, b)]
    for i in range(n):
        p = next((r for r in range(i, n) if M[r][i]), None)
        if p is None:
            return None
        M[i], M[p] = M[p], M[i]
        M[i] = [v / M[i][i] for v in M[i]]
        for r in range(n):
            if r != i:
                M[r] = [v - M[r][i] * w for v, w in zip(M[r], M[i])]
    return [r[-1] for r in M]


def matrix(A):
    return r"\begin{pmatrix}" + r"\\".join("&".join(num(v) for v in r) for r in A) + r"\end{pmatrix}"


@group
def markov_chains():
    n, d = R.choice([2, 3]), R.choice([4, 5, 6, 10])
    A = []
    for _ in range(n):
        c = sorted(R.randint(1, d - 1) for _ in range(n - 1))
        A.append([F(v - u, d) for u, v in zip([0] + c, c + [d])])
    pi = solve_linear([[A[j][i] - (i == j) for j in range(n)] for i in range(n - 1)] + [[1] * n], [0] * (n - 1) + [1])
    if pi is None or any(sum(1 for v in r if v) < 2 for r in A):
        return
    S = R.choice(["P", "A", "T"])
    defs = [f"{S}={matrix(A)}"]
    tup = lambda v: r"\left(" + ",".join(num(q) for q in v) + r"\right)"
    row = lambda v: r"\begin{pmatrix}" + "&".join(num(q) for q in v) + r"\end{pmatrix}"
    bad = [pi[0] + F(1, 20), pi[1] - F(1, 20), *pi[2:]]
    yield defs, rf"\operatorname{{stationary}}({S})={tup(pi)}", "真"
    yield defs, rf"\operatorname{{stationary}}({S})={tup(bad)}", "偽"
    for w in (pi, bad):
        yield defs + [rf"\pi={row(w)}"], rf"\pi {S}=\pi", tf(w is pi)
        yield defs, rf"{row(w)}{S}={row(w)}", tf(w is pi)
    k = R.randint(2, 4)
    M = [[F(i == j) for j in range(n)] for i in range(n)]
    for _ in range(k):
        M = [[sum(M[i][l] * A[l][j] for l in range(n)) for j in range(n)] for i in range(n)]
    yield from pair(defs, rf"({S}^{k})_{{12}}", M[0][1])
    v0 = [F(1)] + [F(0)] * (n - 1)
    yield defs, rf"{row(v0)}{S}^{k}={row(M[0])}", "真"
    yield defs, rf"{row(v0)}{S}^{k}={row([M[0][0] + F(1, 50), M[0][1] - F(1, 50), *M[0][2:]])}", "偽"
    yield defs, rf"\lim_{{n\to\infty}}{S}^n={matrix([pi] * n)}", "真"
    yield defs, rf"\lim_{{n\to\infty}}{S}^n={matrix([bad] * n)}", "偽"
    yield defs, rf"\lim_{{n\to\infty}}({S}^n)_{{11}}", val(pi[0])


@group
def absorbing_walk():
    """端で止まる酔歩: 勝つ確率と平均の歩数を、連立方程式で"""
    N, p = R.randint(3, 5), R.choice([F(1, 2), F(1, 3), F(2, 5), F(3, 5)])
    i = R.randint(1, N - 1)
    A = [[F(r == c) - (p if c == r + 1 else 0) - (1 - p if c == r - 1 else 0) for c in range(N - 1)] for r in range(N - 1)]
    win = solve_linear(A, [p if r == N - 2 else 0 for r in range(N - 1)])
    dur = solve_linear(A, [1] * (N - 1))
    ends = [rf"h_0=0", rf"h_{N}=1"]
    sysw = [r",\ ".join(rf"h_{k}={num(p)}h_{k + 1}+{num(1 - p)}h_{k - 1}" for k in range(1, N))]
    T = [[F(1) if r == c and r in (0, N) else (p if c == r + 1 and 0 < r < N else 1 - p if c == r - 1 and 0 < r < N else F(0)) for c in range(N + 1)] for r in range(N + 1)]
    defs = [f"T={matrix(T)}"]
    yield from pair(defs, rf"\operatorname{{absorb}}(T)_{{{i + 1},2}}", win[i - 1])
    yield from pair(defs, rf"\operatorname{{absorbtime}}(T)_{{{i + 1}}}", dur[i - 1])
    yield from pair(defs, rf"\lim_{{n\to\infty}}(T^n)_{{{i + 1},{N + 1}}}", win[i - 1])
    # 基本行列
    Q = [[T[r][c] for c in range(1, N)] for r in range(1, N)]
    yield from pair([f"Q={matrix(Q)}", f"I={matrix([[F(r == c) for c in range(N - 1)] for r in range(N - 1)])}", r"M=(I-Q)^{-1}"], rf"\sum_{{j=1}}^{{{N - 1}}}M_{{{i},j}}", dur[i - 1])


@group
def many_draws():
    """独立な並びの和・平均"""
    n, (tex, d) = R.randint(3, 12), finite_law()
    defs = [rf"X_k\sim {tex}"]
    yield from pair(defs, E(rf"\sum_{{k=1}}^{{{n}}}X_k"), n * mean(d))
    yield from pair(defs, V(rf"\sum_{{k=1}}^{{{n}}}X_k"), n * var(d))
    yield from pair(defs, V(rf"\frac{{1}}{{{n}}}\sum_{{k=1}}^{{{n}}}X_k"), var(d) / n)
    yield from pair(defs, E(rf"\left(\sum_{{k=1}}^{{{n}}}X_k\right)^2"), n * var(d) + (n * mean(d)) ** 2)
    yield from pair(defs, V(rf"\sum_{{k=1}}^{{{n}}}kX_k"), sum(k * k for k in range(1, n + 1)) * var(d))
    s = {0: F(1)}
    for _ in range(n):
        t = {}
        for a, u in s.items():
            for b, w in d.items():
                t[a + b] = t.get(a + b, 0) + u * w
        s = t
    c = R.choice(list(s))
    yield from pair(defs, P(rf"\sum_{{k=1}}^{{{n}}}X_k\ge {c}"), prob(s, lambda v: v >= c))


@group
def inequalities():
    X, (tex, d) = letter(), finite_law()
    defs = [rf"{X}\sim {tex}"]
    a = R.randint(1, 5)
    mu, v = mean(d), var(d)
    if min(d) >= 0:
        yield defs, rf"{P(rf'{X}\ge {a}')}\le\frac{{{E(X)}}}{{{a}}}", "真"
    yield defs, rf"{P(rf'|{X}-{E(X)}|\ge {a}')}\le\frac{{{V(X)}}}{{{a * a}}}", "真"
    q = prob(d, lambda k: k >= a)
    yield defs, rf"{P(rf'{X}\ge {a}')}>\frac{{1}}{{3}}", tf(q > F(1, 3))
    yield defs, rf"{E(X)}^2\le {E(X + '^2')}", "真"
    yield defs, rf"{E(X)}^2>{E(X + '^2')}", "偽"
    yield defs, rf"{E(X)}>{V(X)}", tf(mu > v)


@group
def heavy_tails():
    """平均や分散の無い分布"""
    nu = R.choice([1, 2])
    X = letter()
    yield [rf"{X}\sim\operatorname{{Cauchy}}(0,1)"], E(X), "無"
    yield [rf"{X}\sim\operatorname{{Cauchy}}(0,1)"], P(rf"|{X}|\le 1"), "1/2"
    yield [rf"{X}\sim t({nu})"], V(X), "無" if nu == 1 else "∞"
    yield [rf"{X}\sim t(5)"], V(X), "5/3"
    d2 = R.randint(5, 9)
    yield [rf"{X}\sim F(3,{d2})"], E(X), val(F(d2, d2 - 2))
    yield [rf"f_{X}(x)=\frac{{1}}{{x^2}}\ (x\ge 1)"], E(X), "∞"
    yield [rf"f_{X}(x)=\frac{{2}}{{x^3}}\ (x\ge 1)"], V(X), "∞"
    yield [rf"{X}\sim\operatorname{{LogNormal}}(0,1)"], E(X), val(mp.exp(0.5))
    yield [rf"{X}\sim\operatorname{{LogNormal}}(0,1)"], P(rf"{X}\le 2"), val(mp.ncdf(mp.log(2)))


@group
def transformed():
    """乱数の式の平均・確率"""
    a = F(R.randint(1, 8), 4)
    n = [r"X\sim N(0,1)"]
    yield n, E(r"X^4"), "3"
    yield n, E(r"\cos X"), val(mp.exp(-0.5))
    yield n, P(rf"e^X\le {num(a)}"), val(mp.ncdf(mp.log(m(a))))
    yield n, P(rf"X^2\le {num(a)}"), val(mp.erf(mp.sqrt(m(a) / 2)))
    yield n + ["Y=X^2"], r"\operatorname{Cov}(X,Y)", "0"
    yield n + ["Y=X^2"], r"X\perp Y", "偽"
    yield n + ["Y=X^2"], rf"F_Y({num(a)})", val(mp.erf(mp.sqrt(m(a) / 2)))
    yield n + ["Y=X^2"], rf"f_Y({num(a)})", val(mp.exp(-m(a) / 2) / mp.sqrt(2 * mp.pi * m(a)))
    u = [r"U\sim U(0,1)"]
    k = R.randint(2, 5)
    yield from pair(u, E(f"U^{k}"), F(1, k + 1))
    yield from pair(u, V(f"U^{k}"), F(1, 2 * k + 1) - F(1, (k + 1) ** 2))
    yield from pair(u, E(r"-\ln U"), F(1))
    yield u, P(rf"-\ln U\le {num(a)}"), val(1 - mp.exp(-m(a)))
    yield from pair(u, P(rf"U^{k}\le {num(F(1, 2**k))}"), F(1, 2))
    yield from pair(u, E(r"\min(U,1-U)"), F(1, 4))
    yield u, E(r"\sqrt{1-U^2}"), val(mp.pi / 4)
