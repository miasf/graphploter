"""三角級数・複素数の無限積・遅い級数・累乗の主値・実の積分と留数の行き来など、値だけでは誤りに気づきにくい行"""
from base import *
from analytic import poly_at


def ang(a, x="n"):
    return x if a == 1 else "%s%s" % (num(a), x)


@group
def trigonometric_series():
    """Σ cos(an)/n^p = Re Li_p(e^{ia})"""
    a = F(R.randint(1, 9), R.choice([1, 2, 3]))
    p = R.choice([F(1, 2), F(1), F(1), F(3, 2), F(2), F(3)])
    v = mp.polylog(q(p), mp.exp(1j * q(a)))
    den = {F(1): "n", F(1, 2): r"\sqrt{n}"}.get(p, "n^{%s}" % num(p))
    s = r"\sum_{n=1}^{\infty}"
    yield [], s + r"\frac{\cos\left(%s\right)}{%s}" % (ang(a), den), real(v)
    yield [], s + r"\frac{\sin\left(%s\right)}{%s}" % (ang(a), den), real(mp.im(v))
    yield from values([], s + r"\frac{e^{%si}}{%s}" % (ang(a), den), v)
    w = mp.polylog(q(p), -mp.exp(1j * q(a)))
    yield [], s + r"\frac{(-1)^n\cos\left(%s\right)}{%s}" % (ang(a), den), real(w)
    b = R.randint(1, 5)
    # Σ cos(an) r^n
    z = mp.exp(1j * q(a)) / (b + 1)
    yield [], r"\sum_{n=0}^{\infty}\frac{\cos\left(%s\right)}{%d^n}" % (ang(a), b + 1), real(1 / (1 - z))
    yield [], s + r"\cos\left(%s\right)" % ang(a), "無"
    yield [], s + r"\sin\left(%s\right)" % ang(a), "無"
    yield [], s + r"\frac{n\cos\left(%s\right)}{n+1}" % ang(a), "無"


@group
def divergent_and_slow():
    a = F(R.randint(1, 9), 10)
    s = r"\sum_{n=2}^{\infty}"
    yield [], s + r"\frac{1}{n^{%s}}" % num(a), "無"
    yield [], s + r"\frac{1}{n\ln n}", "無"
    yield [], s + r"\frac{(-1)^n}{n^{%s}}" % num(a), real(1 - (1 - mp.power(2, 1 - q(a))) * mp.zeta(q(a)))
    k = R.randint(1, 4)
    yield [], s + r"\left(\frac{1}{n}+\frac{%d}{n^2}\right)" % k, "無"
    yield [], s + r"\left(1+\frac{%d}{n}\right)^n" % k, "無"
    yield [], s + r"\frac{(-1)^nn}{%dn+1}" % k, "無"
    yield [], s + r"\frac{\ln n}{n^{%s}}" % num(1 + a), real(-mp.diff(mp.zeta, 1 + q(a)))
    yield [], s + r"\left(\sqrt[n]{%d}-1\right)" % (k + 1), "無"
    yield [], r"\prod_{n=2}^{\infty}\left(1-\frac{%d}{n+%d}\right)" % (k, k), "0"
    yield [], r"\prod_{n=1}^{\infty}\left(1+\frac{1}{n^{%s}}\right)" % num(a), "無"


@group
def complex_products():
    """∏(1+z/n²) = sin(π√(−z))/(π√(−z))、∏(1 + z^{2^n}) = 1/(1−z)"""
    z = gauss(3, False)
    t = cnum(z)
    c = "+" + t if z.b == 0 and z.a > 0 else "+" + par(t) if z.a != 0 and z.b != 0 else ("" if t[0] == "-" else "+") + t
    top = r"\frac{%s}{n^2}" % t
    w = mp.pi * mp.sqrt(-z.mp())
    yield from values([], r"\prod_{n=1}^{\infty}\left(1+%s\right)" % top, mp.sin(w) / w)
    from series_ import small, powtex
    u = small()
    yield from values([], r"\prod_{n=0}^{\infty}\left(1+%s\right)" % powtex(u, "2^n"), 1 / (1 - u.mp()))
    yield from pair([], r"\prod_{n=0}^{\infty}\left(1+%s\right)" % powtex(u, "2^n"), cnum(1 / (1 - u)), cnear(1 / (1 - u), F(1, 2)))
    n = R.randint(3, 8)
    # 1 の n 乗根: ∏(z − ζ^k) = z^n − 1
    v = z ** n - 1
    yield from pair([], r"\prod_{k=0}^{%d}\left(%s-e^{\frac{2\pi ik}{%d}}\right)" % (n - 1, t if z.b == 0 or z.a == 0 else par(t), n), cnum(v), cnear(v))


@group
def powers_and_principal_values():
    """累乗の法則が主値で成り立つ組と、成り立たない組"""
    from branches import rnd, eq
    z, w = rnd(3), rnd(3)
    a, b = F(R.randint(1, 5), R.choice([2, 3, 4])), F(R.randint(1, 5), R.choice([2, 3, 4]))
    P = lambda x, e: mp.exp(mp.log(x) * q(e))
    Z, W = par(cnum(z)), par(cnum(w))
    E = lambda e: "^{%s}" % num(e)
    yield [], Z + E(a) + Z + E(b) + "=" + Z + E(a + b), "真"
    yield [], Z + E(a) + Z + E(b) + "=" + Z + E(a + b + F(1, 2)), "偽"
    if a.denominator > 1:
        yield [], Z + E(a) + W + E(a) + "=" + par(Z + W) + E(a), tf(eq(P(z.mp(), a) * P(w.mp(), a), P((z * w).mp(), a)))
        yield [], par(Z + E(a)) + E(b) + "=" + Z + E(a * b), tf(eq(P(P(z.mp(), a), b) if b.denominator > 1 else P(z.mp(), a) ** int(b), P(z.mp(), a * b)))
        yield [], r"\overline{%s}=%s" % (Z + E(a), par(cnum(z.conj())) + E(a)), "真"
        yield [], r"\left|%s\right|=\left|%s\right|%s" % (Z + E(a), cnum(z), E(a)), "真"
    n = R.randint(2, 5)
    yield [], r"\operatorname{Log}\left(%s^{%d}\right)=%d\operatorname{Log}\left(%s\right)" % (Z, n, n, cnum(z)), tf(eq(mp.log((z ** n).mp()), n * mp.log(z.mp())))
    yield from values([], r"\operatorname{Log}\left(\operatorname{Log}\left(%s\right)\right)" % cnum(z), mp.log(mp.log(z.mp())))
    yield from values([], r"\sqrt{%s}+\sqrt{%s}" % (cnum(z), cnum(w)), mp.sqrt(z.mp()) + mp.sqrt(w.mp()))
    yield from values([], r"\ln\left(%s\right)^2" % cnum(z), mp.log(z.mp()) ** 2)


@group
def keyhole_and_cauchy():
    """留数で求まる実の積分（対数・累乗・指数）と主値"""
    a = F(R.randint(1, 5), 6)
    v = mp.pi / mp.sin(mp.pi * q(a))
    show = lambda x: r"\frac{\pi}{\sin%s}" % par(times(x, r"\pi"))
    yield from pair([], r"\int_0^{\infty}\frac{x^{%s}}{1+x}dx" % num(a - 1), show(a), [show(a) + "+1", r"\frac{2\pi}{\sin%s}" % par(times(a, r"\pi"))])
    b, c = R.randint(1, 4), R.randint(1, 3)
    yield from pair([], r"\int_0^{\infty}\frac{\ln x}{x^2+%d}dx" % (b * b), r"\frac{\pi\ln %d}{%d}" % (b, 2 * b) if b > 1 else "0", [r"\frac{\pi\ln %d}{%d}" % (b + 1, 2 * b)])
    yield from pair([], r"\int_{-\infty}^{\infty}\frac{x\sin\left(%sx\right)}{x^2+%d}dx" % (c if c > 1 else "", b * b), r"\pi e^{-%d}" % (b * c), [r"\pi e^{-%d}" % (b * c + 1), r"-\pi e^{-%d}" % (b * c)])
    yield from pair([], r"\int_0^{\infty}\frac{\sin^2\left(%sx\right)}{x^2}dx" % (c if c > 1 else ""), times(F(c, 2), r"\pi"), [times(F(c + 1, 2), r"\pi")])
    n = R.randint(1, 4)
    # ∫_0^{2π} cos^{2n} θ dθ = 2π C(2n,n)/4^n
    w = F(2 * fact(2 * n), 4 ** n * fact(n) ** 2)
    yield from pair([], r"\int_0^{2\pi}\cos^{%d}\theta\,d\theta" % (2 * n), times(w, r"\pi"), [times(w / 2, r"\pi"), times(w + F(1, 8), r"\pi")])
    yield from pair([], r"\int_0^{2\pi}e^{\cos\theta}\cos\left(%s\theta-\sin\theta\right)d\theta" % (n if n > 1 else ""), times(F(2, fact(n)), r"\pi"), [times(F(2, fact(n + 1)), r"\pi")])


@group
def polynomials_and_zeros():
    """偏角の原理で数えた零点の個数と、因数分解した根。絶対値の最大"""
    roots = [gauss(2) for _ in range(R.randint(2, 4))]
    cs = [G(1)]
    for a in roots:
        cs = [(cs[i - 1] if i else G(0)) - a * (cs[i] if i < len(cs) else 0) for i in range(len(cs) + 1)]
    r = R.choice([F(1, 2), F(3, 2), F(5, 2)])
    if any(a.abs2() == r * r for a in roots):
        return
    n = sum(a.abs2() < r * r for a in roots)
    f = ["f(z)=" + poly(cs)]
    yield from pair(f, r"\frac{1}{2\pi i}\oint_{\left|z\right|=%s}\frac{f'(z)}{f(z)}dz" % num(r), str(n), [str(n + 1), str(n - 1)])
    a = roots[0]
    yield from pair(f, r"f\left(%s\right)" % cnum(a), "0", ["1", "i"])
    z = gauss(3)
    v = poly_at(cs, z)
    yield from pair(f, r"f\left(%s\right)" % cnum(z), cnum(v), cnear(v))
    yield from pair(f, r"\left|f\left(%s\right)\right|^2" % cnum(z), num(v.abs2()), [num(v.abs2() + 1)])
