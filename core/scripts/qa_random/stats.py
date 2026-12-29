"""統計: データの平均・分散・分位・相関・回帰の係数・決定係数・最尤推定・信頼区間。答えは定義の式を分数で足す。"""
from base import *


def data(n=None, lo=-3, hi=9):
    return [F(R.randint(lo, hi)) for _ in range(n or R.randint(4, 7))]


def lst(v):
    return "[" + ",".join(num(q) for q in v) + "]"


def avg(v):
    return sum(v) / F(len(v))


def sq(v, w=None):
    w = w or v
    a, b = avg(v), avg(w)
    return sum((p - a) * (q - b) for p, q in zip(v, w))


@group
def one_variable():
    L, v = R.choice(["L", "D", "M"]), data()
    n = len(v)
    s = sorted(v)
    defs = [f"{L}={lst(v)}"]
    yield from pair(defs, rf"\operatorname{{mean}}({L})", avg(v))
    yield from pair(defs, rf"\operatorname{{var}}({L})", sq(v) / n)
    med = (s[(n - 1) // 2] + s[n // 2]) / 2
    yield from pair(defs, rf"\operatorname{{median}}({L})", med)
    yield defs, rf"\operatorname{{std}}({L})", val(mp.sqrt(m(sq(v) / n)))
    h = F(n - 1, 4)
    q1 = s[int(h)] + (h - int(h)) * (s[min(int(h) + 1, n - 1)] - s[int(h)])
    yield from pair(defs, rf"\operatorname{{quantile}}({L},\frac{{1}}{{4}})", q1)
    # 定義の式（添字は 1 から）
    yield from pair(defs, rf"\frac{{1}}{{{n}}}\sum_{{i=1}}^{{{n}}}{L}_i", avg(v))
    yield from pair(defs + [rf"m=\frac{{1}}{{{n}}}\sum_{{i=1}}^{{{n}}}{L}_i"], rf"\frac{{1}}{{{n - 1}}}\sum_{{i=1}}^{{{n}}}({L}_i-m)^2", sq(v) / (n - 1))
    yield from pair(defs, rf"\frac{{1}}{{{n - 1}}}\sum_{{i=1}}^{{{n}}}({L}_i-\bar{{{L}}})^2", sq(v) / (n - 1))
    yield from pair(defs, rf"\max({L})-\min({L})", s[-1] - s[0])


@group
def regression():
    n = R.randint(4, 6)
    x = [F(v) for v in sorted(R.sample(range(-2, 9), n))]
    y = data(n)
    sxx, sxy, syy = sq(x), sq(x, y), sq(y)
    if syy == 0:
        return
    b = sxy / sxx
    a = avg(y) - b * avg(x)
    pts = "[" + ",".join(f"({num(p)},{num(q)})" for p, q in zip(x, y)) + "]"
    A, B = R.choice([("X", "Y"), ("U", "V"), ("S", "T")])
    two = [f"{A}={lst(x)}", f"{B}={lst(y)}"]
    yield from pair(two, rf"\frac{{\sum_{{i=1}}^{{{n}}}({A}_i-\bar{{{A}}})({B}_i-\bar{{{B}}})}}{{\sum_{{i=1}}^{{{n}}}({A}_i-\bar{{{A}}})^2}}", b)
    yield from pair(two, rf"\operatorname{{Cov}}({A},{B})", sxy / n)
    yield two, rf"\rho({A},{B})", val(m(sxy) / mp.sqrt(m(sxx * syy)))
    M = r"\begin{pmatrix}" + r"\\".join(f"{num(v)}&1" for v in x) + r"\end{pmatrix}"
    v = r"\begin{pmatrix}" + r"\\".join(map(num, y)) + r"\end{pmatrix}"
    mt = [f"A={M}", f"b={v}"]
    ans = lambda a, b: rf"\begin{{pmatrix}}{num(b)}\\{num(a)}\end{{pmatrix}}"
    yield from claims(mt, r"\operatorname{lstsq}(A,b)", ans(a, b), ans(a + F(1, 7), b))
    yield from claims(mt, r"(A^TA)^{-1}A^Tb", ans(a, b), ans(a, b + F(1, 7)))
    line = lambda a, b: add(coef(b, "x"), num(a))
    pd = [f"P={pts}"]
    yield from claims(pd, r"\operatorname{fit}(P,ax+b)", line(a, b), line(a, b + F(1, 7)))
    # 残差の 2 乗和の最小値
    E = [f"{A}={lst(x)}", f"{B}={lst(y)}", rf"E(a,b)=\sum_{{i=1}}^{{{n}}}({B}_i-a{A}_i-b)^2"]
    yield from pair(E, f"E({num(b)},{num(a)})", syy - sxy**2 / sxx)
    yield from pair(E, r"\min_{(a,b)\in\mathbb{R}^2}E(a,b)", syy - sxy**2 / sxx)


@group
def likelihood():
    """最尤推定（argmax）と、対数尤度の微分が 0"""
    n, k = R.randint(5, 12), R.randint(1, 4)
    lk = rf"L(p)=\binom{{{n}}}{{{k}}}p^{k}(1-p)^{{{n - k}}}"
    arg = lambda v: rf"\operatorname{{argmax}}_{{p\in[0,1]}}L(p)={num(v)}"
    yield [lk], arg(F(k, n)), "真"
    yield [lk], arg(F(k, n) + F(1, 20)), "偽"
    yield [lk], rf"\max_{{p\in[0,1]}}L(p)", val(math_binom(n, k) * F(k, n) ** k * F(n - k, n) ** (n - k))
    s = R.randint(3, 9)
    l = rf"l(t)={s}\ln t-{n}t"
    yield [l], rf"\operatorname{{argmax}}_{{t>0}}l(t)={num(F(s, n))}", "真"
    yield [l], rf"\operatorname{{argmax}}_{{t>0}}l(t)={num(F(s + 1, n))}", "偽"
    yield [l], rf"l'({num(F(s, n))})=0", "真"
    yield [l], rf"l'({num(F(s + 1, n))})=0", "偽"


def math_binom(n, k):
    import math
    return math.comb(n, k)


@group
def tests_and_intervals():
    z = [r"Z\sim N(0,1)"]
    p = R.choice([F(39, 40), F(19, 20), F(199, 200)])
    yield z, rf"\operatorname{{quantile}}(Z,{dec(p)})", val(mp.sqrt(2) * mp.erfinv(2 * m(p) - 1))
    c = F(R.randint(10, 28), 10)
    yield z, rf"P(|Z|>{dec(c)})", val(2 * mp.ncdf(-m(c)))
    yield z, rf"2P(Z>{dec(c)})=P(|Z|>{dec(c)})", "真"
    yield z, rf"P(Z>{dec(c)})=P(|Z|>{dec(c)})", "偽"
    nu = R.randint(2, 12)
    f = lambda x: mp.gamma(mp.mpf(nu + 1) / 2) / mp.sqrt(nu * mp.pi) / mp.gamma(mp.mpf(nu) / 2) * (1 + x * x / nu) ** (-mp.mpf(nu + 1) / 2)
    up = lambda t: mp.quad(f, [t, t + 1, t + 10, mp.inf])
    yield [rf"T\sim t({nu})"], rf"P(T>{dec(c)})", val(up(m(c)))
    q = mp.findroot(lambda t: up(t) - mp.mpf(1) / 40, 2.3)
    yield [rf"T\sim t({nu})"], r"\operatorname{quantile}(T,0.975)", val(q)
    n, s = R.choice([9, 16, 25, 36]), R.randint(1, 4)
    mu, a = R.randint(0, 5), F(R.randint(1, 8), 4)
    iid = [rf"X_k\sim N({mu},{s * s})", rf"M=\frac{{1}}{{{n}}}\sum_{{k=1}}^{{{n}}}X_k"]
    yield iid, rf"P(|M-{mu}|\le {num(a)})", val(mp.erf(m(a) * mp.sqrt(n) / s / mp.sqrt(2)))
    yield iid, r"\operatorname{Var}(M)", val(F(s * s, n))
    yield iid, rf"P(M>{num(mu + a)})", val(mp.ncdf(-m(a) * mp.sqrt(n) / s))
    yield iid, rf"\frac{{M-{mu}}}{{{num(F(s))}/\sqrt{{{n}}}}}\sim N(0,1)", "真"
    yield iid, rf"\frac{{M-{mu}}}{{{num(F(s + 1))}/\sqrt{{{n}}}}}\sim N(0,1)", "偽"


@group
def bayes_estimates():
    """ベータ・二項の事後分布（密度の積分で）"""
    a, b, n = R.randint(1, 3), R.randint(1, 3), R.randint(3, 8)
    k = R.randint(0, n)
    num_ = lambda e: rf"\int_0^1p^{{{a - 1 + k + e}}}(1-p)^{{{b - 1 + n - k}}}\,dp"
    yield from pair([], rf"\frac{{{num_(1)}}}{{{num_(0)}}}", F(a + k, a + b + n))
    defs = [rf"\Theta\sim\operatorname{{Beta}}({a + k},{b + n - k})"]
    yield from pair(defs, r"E[\Theta]", F(a + k, a + b + n))
    t = F(1, 2)
    tot = lambda u: mp.quad(lambda p: p ** (a + k - 1) * (1 - p) ** (b + n - k - 1), [0, u])
    yield defs, r"P(\Theta>\frac{1}{2})", val(1 - tot(m(t)) / tot(1))
