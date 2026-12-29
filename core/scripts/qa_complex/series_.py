"""無限級数と無限積の値・収束半径・収束の種類"""
from base import *
from analytic import isqrt


def small():
    """|z| < 1 のガウス有理数"""
    while True:
        d = R.randint(2, 5)
        z = G(F(R.randint(-4, 4), d), F(R.choice([0, R.randint(-4, 4)]), d))
        if z != 0 and z.abs2() < 1:
            return z


def powtex(z, n="n"):
    t = cnum(z)
    return "%s^%s" % (t if F(z.a).denominator == 1 and z.b == 0 and z.a > 0 else par(t), n if len(n) == 1 else "{%s}" % n)


@group
def geometric_series():
    z, k = small(), R.randint(0, 3)
    one = 1 / (1 - z)
    s = r"\sum_{n=%d}^{\infty}" % k
    yield from pair([], s + powtex(z), cnum(z ** k * one), cnear(z ** k * one, F(1, 2)))
    s = r"\sum_{n=1}^{\infty}"
    v1, v2 = z * one ** 2, z * (1 + z) * one ** 3
    yield from pair([], s + "n" + powtex(z), cnum(v1), cnear(v1, F(1, 2)))
    yield from pair([], s + "n^2" + powtex(z), cnum(v2), cnear(v2, F(1, 2)))
    a, b = R.randint(1, 3), R.randint(-3, 3)
    v = v1 * a + z * one * b
    yield from pair([], s + par("%sn%s" % (a if a > 1 else "", "%+d" % b if b else "")) + powtex(z), cnum(v), cnear(v))
    w = gauss(2, False)
    if w.abs2() >= 1:
        yield [], r"\sum_{n=0}^{\infty}" + powtex(w), "無"


@group
def rational_term_series():
    """Σ 1/((n+a)(n+b)) は部分分数で、Σ 1/(n²+a²) は π coth πa で"""
    a, b = R.sample(range(0, 6), 2)
    a, b = min(a, b), max(a, b)
    v = sum((F(1, n) for n in range(a + 1, b + 1)), F(0)) / (b - a)
    t = lambda c: "n" if c == 0 else "(n+%d)" % c
    left = r"\sum_{n=1}^{\infty}\frac{1}{%s}" % (t(a) + t(b))
    yield from pair([], left, num(v), [num(v + F(1, 2)), num(v / 2), num(v + F(1, 60))])
    c = R.randint(1, 3)
    den = r"n^2+%d" % (c * c)
    coth = lambda x: r"\frac{%s\coth\left(%s\right)-1}{%d}" % (times(x, r"\pi"), times(c, r"\pi"), 2 * c * c)
    yield from pair([], r"\sum_{n=1}^{\infty}\frac{1}{%s}" % den, coth(c), [coth(c + 1)])
    # 交代
    p = R.randint(1, 5)
    v = mp.nsum(lambda n: (-1) ** int(n) / (n * (n + p)), [1, mp.inf])
    yield [], r"\sum_{n=1}^{\infty}\frac{(-1)^n}{n(n+%d)}" % p, real(v)
    m = R.randint(1, 4)
    v = sum((F(1, k) for k in range(1, m + 1)), F(0)) / m
    yield [], r"\sum_{n=1}^{\infty}\left(\frac{1}{n}-\frac{1}{n+%d}\right)=%s" % (m, num(v * m)), "真"
    yield [], r"\sum_{n=1}^{\infty}\left(\frac{1}{n}-\frac{1}{n+%d}\right)=%s" % (m, num(v * m + F(1, 7))), "偽"
    # 有理式の項の値（ディガンマ）
    p, r = R.randint(1, 5), R.randint(1, 4)
    v = mp.nsum(lambda n: 1 / (n ** 3 + p * n + r), [1, mp.inf])
    yield [], r"\sum_{n=1}^{\infty}\frac{1}{n^3+%sn+%d}" % (p if p > 1 else "", r), real(v)


def bern(n):
    b = mp.bernfrac(n)
    return F(int(b[0]), int(b[1]))


def pip(x, k):
    """x π^k"""
    x = F(x)
    p = r"\pi" if k == 1 else r"\pi^{%d}" % k
    return ("-" if x < 0 else "") + (p if abs(x) == 1 else r"\frac{%s%s}{%d}" % (abs(x.numerator) if abs(x.numerator) > 1 else "", p, x.denominator) if x.denominator > 1 else "%d%s" % (abs(x), p))


@group
def zeta_like_series():
    k = R.randint(1, 4)
    z = abs(bern(2 * k)) * 2 ** (2 * k - 1) / fact(2 * k)
    bad = lambda v: [pip(v * F(5, 4), 2 * k), pip(v / 2, 2 * k), pip(v + F(1, 1000), 2 * k)]
    p = 2 * k
    for left, v in ((r"\sum_{n=1}^{\infty}\frac{1}{n^{%d}}" % p, z), (r"\sum_{n=1}^{\infty}\frac{(-1)^{n+1}}{n^{%d}}" % p, z * (1 - F(2, 2 ** p))),
                    (r"\sum_{n=0}^{\infty}\frac{1}{(2n+1)^{%d}}" % p, z * (1 - F(1, 2 ** p))), (r"\sum_{n=1}^{\infty}\frac{1}{(2n)^{%d}}" % p, z / 2 ** p),
                    (r"\zeta\left(%d\right)" % p, z)):
        if R.random() < 0.6:
            yield from pair([], left, pip(v, p), bad(v))
    # β(2k+1) = E_{2k} π^{2k+1} / (4^{k+1}(2k)!)
    j = R.randint(0, 3)
    v = F(abs(int(mp.eulernum(2 * j))), 4 ** (j + 1) * fact(2 * j))
    yield from pair([], r"\sum_{n=0}^{\infty}\frac{(-1)^n}{%s}" % ("2n+1" if j == 0 else "(2n+1)^{%d}" % (2 * j + 1)), pip(v, 2 * j + 1), [pip(v * 2, 2 * j + 1), pip(v * F(9, 8), 2 * j + 1)])
    # 3 で割った余りで符号の変わる和 Σ χ(n)/n = π/(3√3)
    yield from pair([], r"\sum_{n=0}^{\infty}\left(\frac{1}{3n+1}-\frac{1}{3n+2}\right)", r"\frac{\pi}{3\sqrt{3}}", [r"\frac{\pi}{2\sqrt{3}}", r"\frac{\pi}{9}"])
    c = R.randint(3, 6)
    yield from pair([], r"\sum_{n=0}^{\infty}\left(\frac{1}{%dn+1}-\frac{1}{%dn+%d}\right)" % (c, c, c - 1), r"\frac{\pi}{%d}\cot\frac{\pi}{%d}" % (c, c), [r"\frac{\pi}{%d}\cot\frac{\pi}{%d}" % (c + 1, c)])


@group
def exponential_series():
    c = F(*R.choice([(1, 1), (2, 1), (1, 2), (-1, 1), (3, 1), (-1, 2)]))
    e = "e" if c == 1 else "e^{%s}" % num(c)
    m = R.randint(1, 5)
    # Σ n^m c^n/n! = e^c Σ S(m,k)c^k（スターリング数を漸化式で）
    row = [1]
    for _ in range(m):
        row = [(row[k - 1] if k else 0) + (k * row[k] if k < len(row) else 0) for k in range(len(row) + 1)]
    v = sum((s * c ** k for k, s in enumerate(row)), F(0))
    show = lambda x: times(x, e)
    top = "n^{%d}" % m if m > 1 else "n"
    top += "" if c == 1 else powtex(G(c)) if c.denominator == 1 and c > 0 else powtex(G(c))
    if m > 1 and c == 1 or c != 1:
        yield from pair([], r"\sum_{n=0}^{\infty}\frac{%s}{n!}" % top, show(v), [show(v + 1), show(v - F(1, 2))])
    yield from pair([], r"\sum_{n=0}^{\infty}\frac{%s}{(2n)!}" % powtex(G(-c * c)), r"\cos %s" % (num(abs(c))), [r"\sin %s" % num(abs(c)), r"\cosh %s" % num(abs(c))])
    x = F(R.randint(-4, 4), 5)
    if x:
        yield from pair([], r"\sum_{n=1}^{\infty}\frac{%s}{n}" % powtex(G(x)), r"-\ln%s" % par(num(1 - x)), [r"\ln%s" % par(num(1 - x)), r"-\ln%s" % par(num(1 + x))])
        yield from pair([], r"\sum_{n=0}^{\infty}\binom{2n}{n}%s" % powtex(G(x / 4)), r"\frac{1}{\sqrt{%s}}" % num(1 - x), [r"\frac{1}{\sqrt{%s}}" % num(1 + x), r"\sqrt{%s}" % num(1 - x)])
    z = small()
    yield from values([], r"\sum_{n=1}^{\infty}\frac{%s}{n}" % powtex(z), -mp.log((1 - z).mp()))
    yield from values([], r"\sum_{n=0}^{\infty}\frac{%s}{n!}" % powtex(z * 2), mp.exp(2 * z.mp()))


@group
def slow_and_conditional_series():
    s = F(R.choice([1, 2, 3, 4, 5]), R.choice([2, 3, 4]))
    p = r"\sqrt{n}" if s == F(1, 2) else "n^{%s}" % num(s)
    v = (1 - mp.power(2, 1 - q(s))) * mp.zeta(q(s)) if s != 1 else mp.log(2)
    yield [], r"\sum_{n=1}^{\infty}\frac{(-1)^{n+1}}{%s}" % p, real(v)
    if s > 1:
        yield [], r"\sum_{n=1}^{\infty}\frac{1}{%s}" % p, real(mp.zeta(q(s)))
    else:
        yield [], r"\sum_{n=1}^{\infty}\frac{1}{%s}" % p, "無"
    # Σ cos(nθ)/n = −ln(2 sin(θ/2)), Σ sin(nθ)/n = (π−θ)/2
    a = R.randint(1, 6)
    yield [], r"\sum_{n=1}^{\infty}\frac{\sin\left(%sn\right)}{n}" % (a if a > 1 else ""), real((mp.pi - a) / 2)
    yield [], r"\sum_{n=1}^{\infty}\frac{\cos\left(%sn\right)}{n}" % (a if a > 1 else ""), real(-mp.log(2 * mp.sin(mp.mpf(a) / 2)))
    yield [], r"\sum_{n=1}^{\infty}\frac{i^n}{n}=-\frac{\ln2}{2}+\frac{\pi i}{4}", "真"
    yield [], r"\sum_{n=1}^{\infty}\frac{i^n}{n}=\frac{\ln2}{2}+\frac{\pi i}{4}", "偽"


@group
def infinite_products():
    k, a = R.randrange(9), R.randint(1, 4)
    I = r"\prod_{n=%d}^{\infty}"
    if k == 0:
        # ∏_{n>a}(1−a²/n²) = a!·a!/(2a)! · … を素直に: ∏ (n−a)(n+a)/n² の打ち消し
        v = F(fact(a) ** 2, fact(2 * a))
        yield from pair([], I % (a + 1) + r"\left(1-\frac{%d}{n^2}\right)" % (a * a), num(v), [num(v * 2), num(v + F(1, 50))])
    elif k == 1:
        x = F(R.randint(1, 5), R.randint(2, 6))
        if x.denominator > 1:
            v = lambda y: r"\frac{\sin%s}{%s}" % (par(times(x, r"\pi")), times(y, r"\pi"))
            yield from pair([], I % 1 + r"\left(1-\frac{%s}{n^2}\right)" % num(x * x), v(x), [v(x * 2), v(x + 1)])
            w = lambda y: r"\frac{\sinh%s}{%s}" % (par(times(x, r"\pi")), times(y, r"\pi"))
            yield from pair([], I % 1 + r"\left(1+\frac{%s}{n^2}\right)" % num(x * x), w(x), [w(x * 2), w(x + 1)])
    elif k == 2:
        x = F(R.choice([1, 2, -1, -2, 1]), R.choice([3, 4, 5]))
        v = 1 / (1 - x)
        yield from pair([], I % 0 + r"\left(1+%s\right)" % powtex(G(x), "2^n"), num(v), [num(v + 1), num(1 / (1 + x))])
    elif k == 3:
        yield from pair([], I % 1 + r"\cos\frac{%s}{2^n}" % a, r"\frac{\sin %d}{%d}" % (a, a), [r"\frac{\sin %d}{%d}" % (a, a + 1), r"\frac{\cos %d}{%d}" % (a, a)])
        yield from pair([], I % 1 + r"\cos\frac{\pi}{2^{n+%d}}" % a, r"\frac{%d}{\pi}\sin\frac{\pi}{%d}" % (2 ** a, 2 ** a), [r"\frac{%d}{\pi}\sin\frac{\pi}{%d}" % (2 ** a + 1, 2 ** a)])
    elif k == 4:
        # ∏ (n²+… )/(…) の打ち消し: ∏_{n≥1} (1 + a/(n(n+a+1))) = ∏ (n+1)(n+a)/(n(n+a+1)) = a+1
        yield from pair([], I % 1 + r"\left(1+\frac{%d}{n(n+%d)}\right)" % (a, a + 1), str(a + 1), [str(a + 2), num(F(2 * a + 1, 2))])
    elif k == 5:
        yield from pair([], I % 2 + r"\frac{n^3-1}{n^3+1}", r"\frac{2}{3}", [r"\frac{3}{4}", r"\frac{1}{3}"])
        yield from pair([], I % 1 + r"\frac{4n^2}{4n^2-1}", r"\frac{\pi}{2}", [r"\frac{\pi}{3}", r"\frac{\pi}{4}"])
    elif k == 6:
        x = F(1, a + 1)
        v = mp.nprod(lambda n: 1 - q(x) ** n, [1, 300])
        yield [], I % 1 + r"\left(1-\frac{1}{%d^n}\right)" % (a + 1), real(v)
    elif k == 7:
        yield [], I % (a + 1) + r"\left(1-\frac{%d}{n}\right)" % a, "0"
        yield [], I % 1 + r"\left(1+\frac{%d}{n}\right)" % a, "無"
    else:
        # ∏(1 + (−1)^{n+1}/n) = 1, ∏(1+1/(n²+ …)) は mpmath（log の和）
        v = mp.exp(mp.nsum(lambda n: mp.log(1 + 1 / (n ** 3 + a)), [1, mp.inf]))
        yield [], I % 1 + r"\left(1+\frac{1}{n^3+%d}\right)" % a, real(v)


@group
def radii():
    c = small() if R.random() < 0.4 else gauss(4, False)
    r2 = 1 / c.abs2()
    from analytic import root
    m, a = R.randint(1, 3), R.randint(0, 3)
    pw = "z^n" if m == 1 else "z^{%dn}" % m
    na = "" if a == 0 else "n" if a == 1 else "n^{%d}" % a
    kind = R.randrange(7)
    say = lambda t: r"\sum_{n=1}^{\infty}%s\text{ の収束半径}" % t
    if kind == 0:
        t = r"\frac{%s}{%s}%s" % (powtex(c), na or "1", pw) if na else powtex(c) + pw
        # 半径は (1/|c|)^{1/m} = (1/|c|²)^{1/2m}
        ans = lambda x: root(x) if m == 1 else r"\sqrt[%d]{%s}" % (2 * m, num(x))
        yield from pair([], say(t), ans(r2), [ans(r2 * 4), ans(1 / r2) if r2 != 1 else "2"])
    elif kind == 1:
        k = R.randint(2, 3)
        v = F(k ** k)
        yield from pair([], say(r"\frac{(%dn)!}{(n!)^{%d}}z^n" % (k, k)), num(1 / v), [num(v), num(1 / v * 2)])
    elif kind == 2:
        yield from pair([], say(r"\frac{n!}{n^n}" + pw), "e" if m == 1 else r"e^{\frac{1}{%d}}" % m, ["e^{%d}" % (m + 1), "1"])
    elif kind == 3:
        yield [], say(r"\left(\frac{%s}{n!}+n!\right)" % powtex(c) + "z^n") + "=0", "真"
        yield [], say(r"\left(\frac{%s}{n!}+n!\right)" % powtex(c) + "z^n") + "=1", "偽"
        yield from pair([], say(r"\left(1+\frac{%d}{n}\right)^{n^2}z^n" % (a + 1)), "e^{-%d}" % (a + 1), ["e^{%d}" % (a + 1), "1"])
    elif kind == 4:
        u, v = R.sample([2, 3, 4, 5], 2)
        yield from pair([], say(r"\left(%d^n+%d^n\right)z^n" % (u, v)), num(F(1, max(u, v))), [num(F(1, min(u, v))), num(F(1, u + v))])
        yield from pair([], say(r"\left(%d+(-1)^n\right)^nz^n" % u), num(F(1, u + 1)), [num(F(1, u)), num(F(1, u - 1)) if u > 1 else "2"])
    elif kind == 5:
        # 有理関数・tan などの、中心から最も近い特異点までの距離
        p, d = gauss(3, False), gauss(3)
        if p != d:
            r2 = (p - d).abs2()
            f = r"f(z)=\frac{1}{%s}" % shift(p)
            yield from pair([f], r"\sum_{n=0}^{\infty}\frac{f^{(n)}\left(%s\right)}{n!}\left(%s\right)^n\text{ の収束半径}" % (cnum(d), shift(d)), root(r2), [root(r2 * 4)])
    else:
        yield from pair([], say(r"\frac{z^{n^2}}{2^n}"), "1", [r"\frac{1}{2}", "2"])
        yield from pair([], say("%d^nz^{n!}" % (a + 2)), "1", [r"\frac{1}{%d}" % (a + 2)])


# 項, 収束, 絶対収束（教科書の判定で）
CONV = [(r"\frac{1}{n}", 0, 0), (r"\frac{(-1)^n}{n}", 1, 0), (r"\frac{(-1)^n}{\sqrt{n}}", 1, 0), (r"\frac{(-1)^n}{n^2}", 1, 1), (r"\frac{1}{n\sqrt{n}}", 1, 1), (r"\frac{n}{n^2+1}", 0, 0),
        (r"\frac{(-1)^nn}{n+1}", 0, 0), (r"\frac{n!}{n^n}", 1, 1), (r"\frac{2^nn!}{n^n}", 1, 1), (r"\frac{3^nn!}{n^n}", 0, 0), (r"\frac{\sin n}{n^2}", 1, 1), (r"\frac{\sin n}{n}", 1, 0),
        (r"\frac{\cos n}{n}", 1, 0), (r"\sin\frac{1}{n}", 0, 0), (r"\sin\frac{1}{n^2}", 1, 1), (r"\left(1-\cos\frac{1}{n}\right)", 1, 1), (r"(-1)^n\sin\frac{1}{n}", 1, 0), (r"\left(\sqrt{n+1}-\sqrt{n}\right)", 0, 0),
        (r"(-1)^n\left(\sqrt{n+1}-\sqrt{n}\right)", 1, 0), (r"\frac{1}{2^n+n}", 1, 1), (r"\left(\frac{n}{n+1}\right)^{n}", 0, 0), (r"\left(\frac{n}{n+1}\right)^{n^2}", 1, 1), (r"\frac{i^n}{n}", 1, 0),
        (r"\frac{i^n}{n^2}", 1, 1), (r"\frac{(1+i)^n}{2^n}", 1, 1), (r"\frac{(1+i)^n}{n}", 0, 0), (r"\frac{e^{in}}{n}", 1, 0), (r"\ln\left(1+\frac{1}{n}\right)", 0, 0), (r"\ln\left(1+\frac{1}{n^2}\right)", 1, 1),
        (r"\left(\frac{1}{n}-\ln\left(1+\frac{1}{n}\right)\right)", 1, 1), (r"\frac{\ln n}{n^2}", 1, 1), (r"\frac{(-1)^n\ln n}{n}", 1, 0), (r"\frac{(-1)^n}{n+(-1)^n+1}", 1, 0),
        (r"\left(\frac{(-1)^n}{\sqrt{n}}+\frac{1}{n}\right)", 0, 0), (r"\frac{(2n)!}{4^n(n!)^2}", 0, 0), (r"\frac{(-1)^n(2n)!}{4^n(n!)^2}", 1, 0), (r"\frac{(2n)!}{5^n(n!)^2}", 1, 1), (r"n^{-1-\frac{1}{n}}", 0, 0),
        (r"\frac{\left(-1\right)^{n}}{n^{\frac{1}{3}}}", 1, 0), (r"\frac{n^3}{3^n}", 1, 1), (r"\left(\sqrt[n]{2}-1\right)", 0, 0), (r"\frac{\cos\left(\pi n\right)}{n}", 1, 0), (r"\frac{1+(-1)^n}{n}", 0, 0),
        (r"\frac{\sin^2n}{n}", 0, 0), (r"\frac{\arctan n}{n^2}", 1, 1), (r"e^{-\sqrt{n}}", 1, 1), (r"\frac{1}{n^{\ln2}}", 0, 0), (r"\frac{1}{2^{\ln n}}", 0, 0), (r"\frac{1}{3^{\ln n}}", 1, 1)]


@group
def convergence_kinds():
    t, c, a = R.choice(CONV)
    s = r"\sum_{n=1}^{\infty}" + t
    yield [], s + r"\text{ が収束}", tf(c)
    yield [], s + r"\text{ が発散}", tf(not c)
    yield [], s + r"\text{ が絶対収束}", tf(a)
    yield [], s + r"\text{ が条件収束}", tf(c and not a)
