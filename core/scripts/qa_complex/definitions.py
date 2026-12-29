"""短い名前でなく、教科書の定義の式をそのまま書いた行（コーシーの積分公式・ガンマ関数の積分・ベッセル関数の級数・極限で書いた半径など）"""
from base import *
from analytic import circle_tex, poly_at
from series_ import powtex


def dpoly(cs, k):
    for _ in range(k):
        cs = [c * j for j, c in enumerate(cs)][1:]
    return cs


@group
def cauchy_formula():
    """f^{(k)}(a) = k!/(2πi) ∮ f/(z−a)^{k+1}"""
    cs = [G(R.randint(-3, 3)) for _ in range(R.randint(2, 4))]
    if cs[-1] == 0:
        return
    a, k = gauss(1), R.randint(0, 2)
    v = poly_at(dpoly(cs, k) or [G(0)], a)
    f = "f(z)=" + poly(cs)
    r = R.choice([2, 3])
    top = "" if k == 0 else r"%d!\cdot " % k
    left = r"\frac{%s1}{2\pi i}\oint_{\left|z\right|=%d}\frac{f(z)}{%s}dz" % ("%d!" % k if k > 1 else "", r, factor(a, k + 1)) if False else \
        (r"\frac{%s}{2\pi i}" % ("%d!" % k if k > 1 else "1")) + r"\oint_{\left|z\right|=%d}\frac{f(z)}{%s}dz" % (r, factor(a, k + 1))
    yield from pair([f], left, "f" + "'" * k + r"\left(%s\right)" % cnum(a), ["f" + "'" * k + r"\left(%s\right)+1" % cnum(a), "f" + "'" * (k + 1) + r"\left(%s\right)" % cnum(a) if k < 2 and poly_at(dpoly(cs, k + 1) or [G(0)], a) != v else "-7"])
    yield from pair([f], left, cnum(v), cnear(v))
    # 平均値の性質
    yield from pair([f], r"\frac{1}{2\pi}\int_0^{2\pi}f\left(%s+2e^{it}\right)dt" % cnum(a) if a != 0 else r"\frac{1}{2\pi}\int_0^{2\pi}f\left(2e^{it}\right)dt", cnum(poly_at(cs, a)), cnear(poly_at(cs, a)))


@group
def residue_definitions():
    """留数・回転数・巻き数の、積分で書いた定義と、短い名前"""
    a, b = gauss(2), gauss(2)
    if a == b:
        return
    c = gauss(2, False)
    f = "f(z)=" + r"\frac{%s}{%s}" % (cnum(c), prodtex([(a, 1), (b, 2)]))
    v = c / (a - b) ** 2
    yield from pair([f], r"\frac{1}{2\pi i}\oint_{%s}f(z)\,dz" % circle_tex(a, F(1, 2)), r"\operatorname{Res}_{z=%s}f(z)" % cnum(a), [r"-\operatorname{Res}_{z=%s}f(z)" % cnum(a), r"\operatorname{Res}_{z=%s}f(z)" % cnum(b)])
    yield from pair([f], r"\operatorname{Res}_{z=%s}f(z)+\operatorname{Res}_{z=%s}f(z)" % (cnum(a), cnum(b)), "0", ["1", cnum(v)])
    yield from pair([f], r"\lim_{z\to %s}%sf(z)" % (cnum(a), par(shift(a)) if a != 0 else "z"), cnum(v), cnear(v))
    yield from pair([f], r"\operatorname{Res}_{z=\infty}f(z)", "0", [cnum(v)])


@group
def special_functions_by_integrals():
    x = F(R.randint(1, 9), R.choice([1, 2, 3]))
    t = num(x)
    e = x - 1
    p = "" if e == 0 else "t" if e == 1 else "t^{%s}" % num(e)
    G_ = r"\Gamma\left(%s\right)" % t
    yield from pair([], r"\int_0^{\infty}%se^{-t}dt" % p, G_, [r"\Gamma\left(%s\right)" % num(x + 1) if x != 1 else "2"])
    a = R.randint(2, 4)
    yield from pair([], r"\int_0^{\infty}%se^{-%dt}dt" % (p, a), r"\frac{%s}{%d^{%s}}" % (G_, a, t), [r"\frac{%s}{%d^{%s}}" % (G_, a + 1, t)])
    n = R.randint(0, 3)
    y = R.randint(1, 5)
    s = lambda sg: r"\sum_{m=0}^{\infty}\frac{%s1}{m!(m+%d)!}\left(\frac{%d}{2}\right)^{2m+%d}" % ("", n, y, n) if sg else r"\sum_{m=0}^{\infty}\frac{(-1)^m}{m!(m+%d)!}\left(\frac{%d}{2}\right)^{2m+%d}" % (n, y, n)
    yield [], s(False), real(mp.besselj(n, y))
    yield [], s(True), real(mp.besseli(n, y))
    yield from pair([], s(False), "J_{%d}(%d)" % (n, y), ["J_{%d}(%d)" % (n + 1, y), "I_{%d}(%d)" % (n, y)])
    z = F(R.randint(-6, 6), R.choice([2, 3, 4]))
    if z:
        w = r"\left(%s\right)" % num(z) if z < 0 or z.denominator > 1 else num(z)
        yield [], r"\frac{2}{\sqrt{\pi}}\sum_{n=0}^{\infty}\frac{(-1)^n%s^{2n+1}}{n!(2n+1)}" % w, real(mp.erf(q(z)))
    u = F(R.randint(1, 9), 10)
    yield [], r"-\int_0^{%s}\frac{\ln(1-t)}{t}dt" % num(u), real(mp.polylog(2, q(u)))
    yield from pair([], r"-\int_0^{%s}\frac{\ln(1-t)}{t}dt" % num(u), r"\operatorname{Li}_2\left(%s\right)" % num(u), [r"\operatorname{Li}_2\left(%s\right)" % num(u + F(1, 20)), r"\operatorname{Li}_3\left(%s\right)" % num(u)])


@group
def radius_by_limits():
    c = gauss(4, False)
    k = R.randint(0, 3)
    a = r"a_n=\frac{%s}{%s}" % (powtex(c), "n^{%d}" % k if k > 1 else "n") if k else "a_n=" + powtex(c)
    from analytic import root
    r2 = 1 / c.abs2()
    for left in (r"\lim_{n\to\infty}\left|\frac{a_n}{a_{n+1}}\right|", r"\frac{1}{\limsup_{n\to\infty}\sqrt[n]{\left|a_n\right|}}"):
        yield from pair([a], left, root(r2), [root(r2 * 4), root(1 / r2) if r2 != 1 else "3"])
    yield [a], r"\sum_{n=1}^{\infty}a_nz^n\text{ の収束半径}=" + root(r2), "真"
    yield [a], r"\sum_{n=1}^{\infty}a_nz^n\text{ の収束半径}=" + root(r2 * 9), "偽"


@group
def complex_elementary():
    """複素数の指数・三角・双曲線の関係（数を入れた等式）"""
    z, w = gauss(2), gauss(2)
    Z, W = cnum(z), cnum(w)
    p = lambda f, u: "\\%s\\left(%s\\right)" % (f, u)
    yield [], r"\cos^2\left(%s\right)+\sin^2\left(%s\right)=1" % (Z, Z), "真"
    yield [], r"\cos^2\left(%s\right)-\sin^2\left(%s\right)=1" % (Z, Z), tf(z == 0)
    yield [], "e^{%s}e^{%s}=e^{%s}" % (Z, W, cnum(z + w)), "真"
    yield [], "e^{%s}e^{%s}=e^{%s}" % (Z, W, cnum(z + w + 1)), "偽"
    yield [], p("sin", cnum(z * G(0, 1))) + "=i" + p("sinh", Z), "真"
    yield [], p("sin", cnum(z * G(0, 1))) + "=-i" + p("sinh", Z), tf(z == 0)
    yield [], p("sin", cnum(z + w)) + "=" + p("sin", Z) + p("cos", W) + "+" + p("cos", Z) + p("sin", W), "真"
    yield [], p("sin", cnum(z + w)) + "=" + p("sin", Z) + p("cos", W) + "-" + p("cos", Z) + p("sin", W), tf(w == 0)
    yield [], r"\left|\sin\left(%s\right)\right|^2=\sin^2%s+\sinh^2%s" % (Z, par(num(z.a)), par(num(z.b))), "真"
    yield [], r"\left|\sin\left(%s\right)\right|^2=\cos^2%s+\sinh^2%s" % (Z, par(num(z.a)), par(num(z.b))), "偽"
    yield [], r"\left|e^{%s}\right|=e^{%s}" % (Z, num(z.a)), "真"
    yield [], r"\left|e^{%s}\right|=e^{%s}" % (Z, num(z.a + 1)), "偽"
    if z.a != 0:
        at = r"\frac{1}{2i}\operatorname{Log}\frac{1+i\left(%s\right)}{1-i\left(%s\right)}" % (Z, Z)
        yield [], r"\arctan\left(%s\right)=" % Z + at, "真"
        yield [], r"\arctan\left(%s\right)=-" % Z + at, "偽"


@group
def fixed_points_and_orders():
    """一次変換の不動点・周期・3 点で決まる変換"""
    p, s = gauss(3), gauss(3)
    if p == s:
        return
    # (w−p)/(w−s) = k(z−p)/(z−s) の f
    k = R.choice([G(0, 1), G(-1), G(2), G(0, -1), G(1, 1)])
    a, b, c, d = p - k * s, p * s * (k - 1), 1 - k, k * p - s
    if c == 0:
        return
    from analytic import mob
    f = "f(z)=" + mob((a, b, g(c), d))
    yield from pair([f], r"f\left(%s\right)" % cnum(p), cnum(p), cnear(p))
    yield from pair([f], r"f\left(%s\right)" % cnum(s), cnum(s), cnear(s))
    # f'(p) = k（乗数）
    yield from pair([f], r"f'\left(%s\right)" % cnum(p), cnum(k), cnear(k))
    n = {(0, 1): 4, (0, -1): 4, (-1, 0): 2}.get((int(k.a), int(k.b)))
    z = gauss(2)
    w, fine = z, z not in (p, s)
    for _ in range(n or 0):
        fine = fine and g(c) * w + d != 0
        if not fine:
            return
        w = (a * w + b) / (g(c) * w + d)
    if n and fine:
        yield [f], "f(" * n + cnum(z) + ")" * n + "=" + cnum(z), "真"
        yield [f], "f(" * n + cnum(z) + ")" * n + "=" + cnum(z + 1), "偽"


@group
def euler_and_wallis():
    """無限積・無限和で書いた定数"""
    rows = [(r"\prod_{n=1}^{\infty}\frac{2n}{2n-1}\cdot\frac{2n}{2n+1}", r"\frac{\pi}{2}", r"\frac{\pi}{3}"), (r"\sum_{n=0}^{\infty}\frac{1}{n!}", "e", "3"),
            (r"\sum_{n=1}^{\infty}\frac{1}{n2^n}", r"\ln2", r"\ln3"), (r"\sum_{n=0}^{\infty}\frac{(-1)^n}{(2n+1)3^n}", r"\frac{\pi\sqrt{3}}{6}", r"\frac{\pi\sqrt{3}}{7}"),
            (r"\lim_{n\to\infty}\left(\sum_{k=1}^n\frac{1}{k}-\ln n\right)", r"-\Gamma'(1)", r"\Gamma'(1)"), (r"\prod_{n=2}^{\infty}\left(1-\frac{1}{n^2}\right)", r"\frac{1}{2}", r"\frac{1}{3}"),
            (r"\sum_{n=1}^{\infty}\frac{1}{n^2\binom{2n}{n}}", r"\frac{\pi^2}{18}", r"\frac{\pi^2}{17}"), (r"\sum_{n=1}^{\infty}\frac{(-1)^{n+1}}{n}", r"\ln2", r"\ln2+\frac{1}{10^{6}}"),
            (r"\sum_{n=1}^{\infty}\frac{1}{n^2+n}", "1", "2"), (r"\sum_{n=0}^{\infty}\frac{1}{(4n+1)(4n+3)}", r"\frac{\pi}{8}", r"\frac{\pi}{9}"),
            (r"\sum_{n=1}^{\infty}\arctan\frac{1}{n^2+n+1}", r"\frac{\pi}{4}", r"\frac{\pi}{3}"), (r"\sum_{n=2}^{\infty}\ln\left(1-\frac{1}{n^2}\right)", r"-\ln2", r"\ln2"),
            (r"\sum_{n=1}^{\infty}\frac{n}{(n+1)!}", "1", "2"), (r"\sum_{n=1}^{\infty}\frac{H_n}{2^n}" if False else r"\sum_{n=1}^{\infty}\frac{n^2}{2^n}", "6", "5"),
            (r"\sum_{n=-\infty}^{\infty}\frac{1}{n^2+1}", r"\pi\coth\pi", r"\pi\tanh\pi"), (r"\prod_{n=1}^{\infty}\left(1+\frac{1}{n^2}\right)", r"\frac{\sinh\pi}{\pi}", r"\frac{\cosh\pi}{\pi}"),
            (r"\prod_{n=1}^{\infty}\left(1-\frac{1}{4n^2}\right)", r"\frac{2}{\pi}", r"\frac{3}{\pi}"), (r"\int_0^{\infty}\frac{\sin x}{x}dx", r"\frac{\pi}{2}", r"\frac{\pi}{3}"),
            (r"\int_0^{\infty}\cos\left(x^2\right)dx", r"\sqrt{\frac{\pi}{8}}", r"\sqrt{\frac{\pi}{7}}"), (r"\int_0^1\frac{\ln x}{1+x}dx", r"-\frac{\pi^2}{12}", r"\frac{\pi^2}{12}")]
    left, right, bad = R.choice(rows)
    yield from pair([], left, right, [bad])
