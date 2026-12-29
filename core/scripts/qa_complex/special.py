"""Γ・B・ζ・erf・ベッセル・楕円積分・多重対数の値と恒等式"""
from base import *


def half(n):
    return num(F(n, 2))


def gam(u):
    return r"\Gamma\left(%s\right)" % u


@group
def gamma_values():
    n = R.randint(-4, 6)
    v = F(1)
    if n >= 0:
        for k in range(n):
            v *= F(2 * k + 1, 2)
    else:
        for k in range(1, -n + 1):
            v /= F(1, 2) - k
    s = lambda x: times(x, r"\sqrt{\pi}")
    yield from pair([], gam(num(F(2 * n + 1, 2))), s(v), [s(v * 2), s(-v), s(v + 1)])
    m = R.randint(1, 8)
    yield from pair([], gam(str(m)), str(fact(m - 1)), [str(fact(m)), str(fact(m - 1) + 1)])
    yield [], gam(str(-R.randint(0, 5))), "無"
    p, d = R.randint(1, 5), R.choice([3, 4, 5, 6])
    x = F(p, d)
    if x.denominator > 1:
        # 相反公式（x が 1 を超えても）
        r = r"\frac{\pi}{\sin\left(%s\right)}"
        same = lambda v: abs(v - mp.gamma(q(x)) * mp.gamma(1 - q(x))) < mp.mpf(10) ** -30
        yield [], gam(num(x)) + gam(num(1 - x)) + "=" + r % times(x, r"\pi"), "真"
        yield [], gam(num(x)) + gam(num(1 - x)) + "=" + r % times(x / 2, r"\pi"), tf(same(mp.pi / mp.sin(mp.pi * q(x) / 2)))
        yield [], gam(num(x)) + gam(num(1 - x)) + "=" + r"\frac{\pi}{\cos\left(%s\right)}" % times(x, r"\pi"), tf(same(mp.pi / mp.cos(mp.pi * q(x))))
        k = R.randint(1, 3)
        up = F(1)
        for j in range(k):
            up *= x + j
        g0 = gam(num(x))
        yield from pair([], gam(num(x + k)), times(up, g0), [times(up * x, g0), times(up + 1, g0)])
        yield [], gam(num(x)), real(mp.gamma(q(x)))
        dup = lambda c: "2^{%s}\\sqrt{\\pi}" % num(c) + gam(num(2 * x))
        yield from pair([], gam(num(x)) + gam(num(x + F(1, 2))), dup(1 - 2 * x), [dup(2 * x - 1), dup(2 - 2 * x)])
    z = G(R.randint(-2, 3), R.choice([-2, -1, 1, 2]))
    yield from values([], gam(cnum(z)), mp.gamma(z.mp()))
    b = R.randint(1, 3)
    ab = lambda c: r"\frac{%s}{\sinh\left(%s\right)}" % (times(c, r"\pi"), times(b, r"\pi"))
    yield from pair([], r"\left|%s\right|^2" % gam("1+" + (str(b) if b > 1 else "") + "i"), ab(b), [ab(b + 1), ab(F(b, 2))])


@group
def beta_values():
    a, b = R.randint(1, 5), R.randint(1, 5)
    v = F(fact(a - 1) * fact(b - 1), fact(a + b - 1))
    yield from pair([], "B(%d,%d)" % (a, b), num(v), [num(v * 2), num(v + 1)])
    yield from pair([], r"\int_0^1t^{%d}(1-t)^{%d}dt" % (a, b), num(v * F(a * b, (a + b) * (a + b + 1))), [num(v)])
    m, n = R.randint(0, 4), R.randint(0, 4)
    # B(m+1/2, n+1/2) = Γ(m+½)Γ(n+½)/(m+n)!
    h = lambda k: F(fact(2 * k), 4 ** k * fact(k))
    v = h(m) * h(n) / fact(m + n)
    yield from pair([], r"B\left(%s,%s\right)" % (half(2 * m + 1), half(2 * n + 1)), times(v, r"\pi"), [times(v * 2, r"\pi"), times(v / 2, r"\pi")])
    yield from pair([], r"\int_0^{\frac{\pi}{2}}\sin^{%d}\theta\cos^{%d}\theta\,d\theta" % (2 * m + 2, 2 * n + 2), times(h(m + 1) * h(n + 1) / fact(m + n + 2) / 2, r"\pi"), [times(v / 2, r"\pi")])
    x, y = F(R.randint(1, 7), 3), F(R.randint(1, 7), 4)
    B = lambda s, t: r"B\left(%s,%s\right)" % (num(s), num(t))
    yield [], B(x, y), real(mp.beta(q(x), q(y)))
    yield from pair([], B(x, y) + "=" + B(x + 1, y) + "+" + B(x, y + 1) + ";;;".replace(";;;", ""), "", []) if False else ()
    yield [], B(x, y) + "=" + B(x + 1, y) + "+" + B(x, y + 1), "真"
    yield [], B(x, y) + "=" + B(x + 1, y) + "+" + B(x + 1, y + 1), "偽"


@group
def zeta_values():
    n = R.randint(0, 9)
    b = mp.bernfrac(n + 1)
    v = -F(int(b[0]), int(b[1])) / (n + 1) if n else F(-1, 2)
    yield from pair([], r"\zeta\left(%d\right)" % -n if n else r"\zeta\left(0\right)", num(v), [num(-v) if v else "1", num(v + 1), num(v + F(1, 120))])
    s = F(R.randint(-5, 9), R.choice([2, 3]))
    if s != 1:
        yield [], r"\zeta\left(%s\right)" % num(s), real(mp.zeta(q(s)))
    yield [], r"\zeta\left(1\right)", "無"
    z = G(R.randint(-1, 3), R.choice([-2, -1, 1, 2, 5]))
    yield from values([], r"\zeta\left(%s\right)" % cnum(z), mp.zeta(z.mp()))
    k = R.randint(3, 6)
    yield from pair([], r"\sum_{n=1}^{\infty}\frac{(-1)^{n+1}}{n^{%d}}" % k, r"\left(1-2^{%d}\right)\zeta\left(%d\right)" % (1 - k, k), [r"\left(1-2^{%d}\right)\zeta\left(%d\right)" % (-k, k)])
    yield from pair([], r"\sum_{n=0}^{\infty}\frac{1}{(2n+1)^{%d}}" % k, r"\left(1-2^{%d}\right)\zeta\left(%d\right)" % (-k, k), [r"\left(1-2^{%d}\right)\zeta\left(%d\right)" % (1 - k, k)])
    yield from pair([], r"\int_0^{\infty}\frac{x^{%d}}{e^x-1}dx" % (k - 1), r"%d\zeta\left(%d\right)" % (fact(k - 1), k), [r"%d\zeta\left(%d\right)" % (fact(k), k)])
    yield from pair([], r"\sum_{n=2}^{\infty}\left(\zeta\left(n\right)-1\right)", "1", ["2", r"\frac{3}{4}"])


@group
def error_function():
    x = F(R.randint(-8, 8), R.choice([2, 3, 4]))
    t = num(x)
    E = lambda n, u: r"\operatorname{%s}\left(%s\right)" % (n, u)
    yield [], E("erf", t), real(mp.erf(q(x)))
    yield [], E("erfc", t), real(mp.erfc(q(x)))
    if x:
        yield [], E("erf", num(-x)) + "=-" + E("erf", t), "真"
        yield [], E("erf", num(-x)) + "=" + E("erf", t), "偽"
        yield [], E("erf", t) + "+" + E("erfc", t) + "=1", "真"
        yield [], E("erf", t) + "+" + E("erfc", num(-x)) + "=1", "偽"
        yield from pair([], r"\int_0^{%s}e^{-t^2}dt" % t, r"\frac{\sqrt{\pi}}{2}" + E("erf", t), [r"\sqrt{\pi}" + E("erf", t), r"\frac{\sqrt{\pi}}{2}" + E("erfc", t)])
    a, b = R.randint(1, 4), R.randint(1, 3)
    yield from pair([], r"\int_0^{%d}e^{-%dt^2}dt" % (b, a * a), r"\frac{\sqrt{\pi}}{%d}" % (2 * a) + E("erf", str(a * b)), [r"\frac{\sqrt{\pi}}{%d}" % (2 * a + 1) + E("erf", str(a * b)), r"\frac{\sqrt{\pi}}{%d}" % (2 * a) + E("erf", str(b))])
    yield [], r"\operatorname{erf}'\left(%s\right)=\frac{2}{\sqrt{\pi}}e^{-%s}" % (t, num(x * x)), "真"
    yield [], r"\operatorname{erf}'\left(%s\right)=\frac{1}{\sqrt{\pi}}e^{-%s}" % (t, num(x * x)), "偽"
    z = G(R.randint(-2, 2), R.choice([-1, 1, 2]))
    yield from values([], E("erf", cnum(z)), mp.erf(z.mp()))


@group
def bessel():
    n, x = R.randint(0, 5), F(R.randint(1, 20), R.choice([1, 2, 3]))
    t = num(x)
    K = R.choice("JYIK")
    fn = {"J": mp.besselj, "Y": mp.bessely, "I": mp.besseli, "K": mp.besselk}[K]
    f = lambda m, u=t: r"%s_{%s}\left(%s\right)" % (K, m, u)
    yield [], f(n), real(fn(n, q(x)))
    a = F(2 * R.randint(-2, 3) + 1, 2)
    if K in "JY":
        yield [], f(num(a)), real(fn(q(a), q(x)))
    # 漸化式
    rec = {"J": ("+", ""), "Y": ("+", ""), "I": ("-", ""), "K": ("-", "-")}[K]
    if n > 0:
        yield from pair([], f(n - 1) + rec[0] + f(n + 1), rec[1] + r"\frac{%s}{%s}" % (2 * n, t) + f(n), [rec[1] + r"\frac{%s}{%s}" % (n, t) + f(n), ("" if rec[1] else "-") + r"\frac{%s}{%s}" % (2 * n, t) + f(n)])
    d = {"J": "-", "Y": "-", "I": "", "K": "-"}[K]
    yield from pair([], r"%s_0'\left(%s\right)" % (K, t), d + f(1), [("" if d else "-") + f(1), d + f(2)])
    # 半整数の次数は初等関数
    sq = r"\sqrt{\frac{2}{\pi\cdot%s}}" % (t if x.denominator == 1 else par(t))
    J = lambda m: r"J_{%s}\left(%s\right)" % (m, t)
    yield from pair([], J(r"\frac{1}{2}"), sq + r"\sin%s" % par(t), [sq + r"\cos%s" % par(t)])
    yield from pair([], J(r"-\frac{1}{2}"), sq + r"\cos%s" % par(t), [sq + r"\sin%s" % par(t)])
    if n:
        yield from pair([], J(-n), ("-" if n % 2 else "") + J(n), [("" if n % 2 else "-") + J(n)])
    c = lambda m: r"\frac{1}{\pi}\int_0^{\pi}\cos\left(%s-%s\sin\theta\right)d\theta" % (m + r"\theta" if m != "0" else "0", t if x != 1 else "")
    if n:
        yield [], c(str(n) if n > 1 else ""), real(mp.besselj(n, q(x)))


@group
def elliptic():
    m = F(R.randint(-3, 8), 9)
    t = num(m)
    f = lambda k, u: r"\operatorname{elliptic%s}\left(%s\right)" % (k, u)
    yield [], f("K", t), real(mp.ellipk(q(m)))
    yield [], f("E", t), real(mp.ellipe(q(m)))
    v = lambda c: r"\frac{\pi}{%d}" % c
    yield from pair([], f("K", "0"), v(2), [v(3), v(4)])
    yield from pair([], r"\int_0^{\frac{\pi}{2}}\frac{d\theta}{\sqrt{1-%s\sin^2\theta}}" % par(t), f("K", t), [f("E", t), f("K", num(m + F(1, 9)))]) if 0 != m < F(8, 9) else ()
    yield [], r"\int_0^{\frac{\pi}{2}}\sqrt{1-%s\sin^2\theta}\,d\theta" % par(t), real(mp.ellipe(q(m)))
    # ルジャンドルの関係式
    if 0 < m < 1:
        c = num(1 - m)
        left = f("E", t) + f("K", c) + "+" + f("E", c) + f("K", t) + "-" + f("K", t) + f("K", c)
        yield from pair([], left, v(2), [v(3), v(4)])
    if 0 <= m:
        h = F(R.randint(1, 5), 4)
        yield [], r"\operatorname{ellipticF}\left(%s,%s\right)" % (num(h), t), real(mp.ellipf(q(h), q(m)))
        yield [], r"\operatorname{ellipticE}\left(%s,%s\right)" % (num(h), t), real(mp.ellipe(q(h), q(m)))
    yield from pair([], f("K", r"\frac{1}{2}"), r"\frac{\Gamma\left(\frac{1}{4}\right)^2}{4\sqrt{\pi}}", [r"\frac{\Gamma\left(\frac{1}{4}\right)^2}{2\sqrt{\pi}}"])


@group
def polylogarithms():
    L = lambda s, u: r"\operatorname{Li}_{%d}\left(%s\right)" % (s, u)
    x, s = F(R.randint(-9, 9), 10), R.randint(2, 4)
    t = num(x)
    yield [], L(s, t), real(mp.polylog(s, q(x)))
    if x:
        yield from pair([], L(1, t), r"-\ln%s" % par(num(1 - x)), [r"\ln%s" % par(num(1 - x)), r"-\ln%s" % par(num(1 + x))])
        # 倍角 Li_s(x)+Li_s(−x) = 2^{1−s}Li_s(x²)
        c = lambda k: r"\frac{1}{%d}" % k + L(s, num(x * x))
        yield from pair([], L(s, t) + "+" + L(s, num(-x)), c(2 ** (s - 1)), [c(2 ** s), c(2 ** (s - 1) + 1)])
        yield from pair([], r"\sum_{n=1}^{\infty}\frac{%s}{n^{%d}}" % (r"\left(%s\right)^n" % t, s), L(s, t), [L(s + 1, t), L(s, num(x / 2))])
    if 0 < x < 1:
        # オイラーの相反 Li₂(x)+Li₂(1−x) = π²/6 − ln x ln(1−x)
        r = lambda p, o: r"\frac{\pi^2}{%d}%s\ln%s\ln%s" % (p, o, par(t), par(num(1 - x)))
        yield from pair([], L(2, t) + "+" + L(2, num(1 - x)), r(6, "-"), [r(6, "+"), r(12, "-")])
        yield from pair([], L(2, num(x)) + "+" + L(2, num(-x / (1 - x))), r"-\frac{1}{2}\ln^2%s" % par(num(1 - x)), [r"\frac{1}{2}\ln^2%s" % par(num(1 - x))])
    yield from pair([], L(2, "1"), r"\frac{\pi^2}{6}", [r"\frac{\pi^2}{12}"])
    yield from pair([], L(2, "-1"), r"-\frac{\pi^2}{12}", [r"\frac{\pi^2}{12}"])
    yield from pair([], L(2, r"\frac{1}{2}"), r"\frac{\pi^2}{12}-\frac{\ln^22}{2}", [r"\frac{\pi^2}{12}+\frac{\ln^22}{2}", r"\frac{\pi^2}{6}-\frac{\ln^22}{2}"])
    k = R.randint(0, 3)
    # 0 以下の次数は有理式: (x d/dx)^k x/(1−x) を係数の計算で
    v = sum(((-1) ** (k + j) * fact(j) * st2(k + 1, j + 1) * (1 / (1 - x)) ** (j + 1) for j in range(k + 1)), F(0))
    v = {0: x / (1 - x), 1: x / (1 - x) ** 2, 2: x * (1 + x) / (1 - x) ** 3, 3: x * (1 + 4 * x + x * x) / (1 - x) ** 4}[k]
    yield from pair([], L(-k, t), num(v), [num(v + 1), num(v * 2 + F(1, 3))])
    z = G(R.randint(-3, 3), R.choice([-1, 1, 2])) / R.choice([1, 2, 4])
    yield from values([], L(s, cnum(z)), mp.polylog(s, z.mp()))


def st2(n, k):
    return 1 if n == k else 0 if k == 0 or k > n else k * st2(n - 1, k) + st2(n - 1, k - 1)
