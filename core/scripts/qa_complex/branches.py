"""枝のある関数の値（ln・√・z^a・Arg・逆三角関数。主値）と、その等式"""
from base import *

ANG = [(1, 0), (1, 1), (0, 1), (-1, 1), (-1, 0), (-1, -1), (0, -1), (1, -1)]


def point():
    """偏角が π/4 の整数倍の点と、偏角 ÷ π（−1 より大きく 1 以下）"""
    k, r = R.randrange(8), R.randint(1, 3)
    return G(ANG[k][0] * r, ANG[k][1] * r), F(k if k <= 4 else k - 8, 4)


def pi(x):
    return times(G(x), r"\pi")


def principal(x):
    """偏角 ÷ π を −1 より大きく 1 以下に"""
    while x > 1:
        x -= 2
    while x <= -1:
        x += 2
    return x


def Log(u):
    return r"\operatorname{Log}\left(%s\right)" % u


@group
def principal_arguments():
    (z, th), (w, t2) = point(), point()
    A = lambda u: r"\operatorname{Arg}\left(%s\right)" % u
    yield from pair([], A(cnum(z)), pi(th), [pi(th + 2), pi(th - 2), pi(-th), pi(th + F(1, 4))])
    s = th + t2
    v = principal(s)
    zw = par(cnum(z)) + par(cnum(w))
    yield from pair([], A(zw), pi(v), [pi(v + 2), pi(v - 2), pi(s)])
    yield [], Log(zw) + "=" + Log(cnum(z)) + "+" + Log(cnum(w)), tf(v == s)
    n = R.randint(2, 7)
    v = principal(th * n)
    yield [], Log(par(cnum(z)) + "^{%d}" % n) + "=%d" % n + Log(cnum(z)), tf(v == th * n)
    yield from pair([], r"\operatorname{Im}\left(%s\right)" % Log(par(cnum(z)) + "^{%d}" % n), pi(v), [pi(v + 2), pi(th * n), pi(-v)])
    yield [], Log(r"\overline{%s}" % cnum(z)) + r"=\overline{" + Log(cnum(z)) + "}", tf(th != 1)
    yield [], Log(r"\frac{1}{%s}" % cnum(z)) + "=-" + Log(cnum(z)), tf(th != 1)


def rnd(r=4):
    while True:
        z = G(R.randint(-r, r), R.randint(-r, r))
        if z.b != 0:
            return z


@group
def log_and_root_values():
    z = R.choice([rnd(), G(-R.randint(1, 6))])
    t = z.mp()
    yield from values([], r"\ln\left(%s\right)" % cnum(z), mp.log(t))
    yield from values([], r"\sqrt{%s}" % cnum(z), mp.sqrt(t))
    z = rnd()
    t = z.mp()
    e = F(*R.choice([(1, 3), (2, 3), (1, 4), (3, 4), (-1, 2), (-2, 3), (3, 2), (5, 2), (1, 5)]))
    yield from values([], r"\left(%s\right)^{%s}" % (cnum(z), num(e)), mp.exp(mp.log(t) * q(e)))
    w = rnd(2)
    yield from values([], r"\left(%s\right)^{%s}" % (cnum(z), cnum(w)), mp.exp(mp.log(t) * w.mp()))
    n, fn = R.choice([(r"\arcsin", mp.asin), (r"\arccos", mp.acos), (r"\arctan", mp.atan), (r"\operatorname{arcsinh}", mp.asinh), (r"\operatorname{arctanh}", mp.atanh),
                      (r"\operatorname{arccosh}", mp.acosh)])
    # 虚軸・実軸の切れ目の上は、本によって値が違うので外す
    if z.a != 0:
        yield from values([], n + r"\left(%s\right)" % cnum(z), fn(t))


def eq(p, r):
    return abs(p - r) < mp.mpf(10) ** -30


@group
def root_identities():
    """√z√w=√(zw)・(z^n)^{1/n}=z・Log の足し算: 真かどうかは 40 桁で"""
    z, w = rnd(3), rnd(3)
    a, b = z.mp(), w.mp()
    S = lambda u: r"\sqrt{%s}" % u
    prod = par(cnum(z)) + par(cnum(w))
    two = mp.sqrt(a) * mp.sqrt(b)
    yield [], S(cnum(z)) + S(cnum(w)) + "=" + S(prod), tf(eq(two, mp.sqrt((z * w).mp())))
    yield [], S(cnum(z)) + S(cnum(w)) + "=-" + S(prod), tf(eq(two, -mp.sqrt((z * w).mp())))
    yield [], r"\frac{%s}{%s}=%s" % (S(cnum(z)), S(cnum(w)), S(r"\frac{%s}{%s}" % (cnum(z), cnum(w)))), tf(eq(mp.sqrt(a) / mp.sqrt(b), mp.sqrt((z / w).mp())))
    s = z * z
    yield [], S(cnum(s)) + "=" + cnum(z), tf(eq(mp.sqrt(s.mp()), a))
    yield [], S(par(cnum(z)) + "^2") + "=" + cnum(-z), tf(eq(mp.sqrt(s.mp()), -a))
    n = R.randint(2, 5)
    yield [], r"\left(\left(%s\right)^{%d}\right)^{\frac{1}{%d}}=%s" % (cnum(z), n, n, cnum(z)), tf(eq(mp.exp(mp.log((z ** n).mp()) / n), a))
    big = G(z.a, R.randint(-7, 7))
    yield [], Log("e^{%s}" % cnum(big)) + "=" + cnum(big), tf(-3 <= big.b <= 3)
    yield from pair([], r"e^{%s}" % Log(cnum(z)), cnum(z), cnear(z))
    yield [], Log(cnum(z * w)) + "=" + Log(cnum(z)) + "+" + Log(cnum(w)), tf(eq(mp.log((z * w).mp()), mp.log(a) + mp.log(b)))


COS = {F(0): "1", F(1, 6): r"\frac{\sqrt{3}}{2}", F(1, 4): r"\frac{\sqrt{2}}{2}", F(1, 3): r"\frac{1}{2}", F(1, 2): "0"}


def cosv(x):
    x = abs(principal(x))
    v = COS[1 - x if x > F(1, 2) else x]
    return "-" + v if x > F(1, 2) else v


def join(a, b):
    """a+bi（a・b は数の LaTeX）"""
    if b == "0":
        return a
    b = b.replace("1", "", 1) if b in ("1", "-1") else b
    return b + "i" if a == "0" else a + ("" if b[:1] == "-" else "+") + b + "i"


@group
def imaginary_powers():
    k = R.randint(1, 4)
    b, th = R.choice([("i", F(1, 2)), (r"\left(-i\right)", F(-1, 2)), (r"\left(-1\right)", F(1))])
    show = lambda x: "e^{%s}" % pi(x)
    e = -k * th
    yield from pair([], r"%s^{%si}" % (b, k if k > 1 else ""), show(e), [show(-e), show(e + 2), show(e - 2)])
    t = F(R.randint(-9, 9), R.choice([1, 2, 3, 4, 6]))
    x, y = cosv(t), cosv(t - F(1, 2))
    neg = lambda s: s[1:] if s[0] == "-" else s if s == "0" else "-" + s
    yield from pair([], r"e^{%s}" % (times(G(t), r"\pi i") if t else "0"), join(x, y), [join(y, x), join(x, neg(y)), join(neg(x), y)])
    z = rnd(2)
    n, fn = R.choice([("sin", mp.sin), ("cos", mp.cos), ("tan", mp.tan), ("sinh", mp.sinh), ("cosh", mp.cosh), ("tanh", mp.tanh)])
    yield from values([], "\\%s\\left(%s\\right)" % (n, cnum(z)), fn(z.mp()))
    if z.a > 0:
        s, m = ("+", "-") if z.b > 0 else ("-", "+")
        y = abs(int(z.b))
        yield from pair([], r"\sin\left(%s\right)" % cnum(z), r"\sin %d\cosh %d%si\cos %d\sinh %d" % (z.a, y, s, z.a, y), [r"\sin %d\cosh %d%si\cos %d\sinh %d" % (z.a, y, m, z.a, y)])
        yield from pair([], r"\cos\left(%s\right)" % cnum(z), r"\cos %d\cosh %d%si\sin %d\sinh %d" % (z.a, y, m, z.a, y), [r"\cos %d\cosh %d%si\sin %d\sinh %d" % (z.a, y, s, z.a, y)])


@group
def branch_circles():
    """大文字の Log は主値のまま積む"""
    r, c, n = R.randint(1, 4), R.choice([2, 3, 4, 5]), R.randint(1, 3)
    yield from pair([], r"\oint_{\left|z\right|=%d}\operatorname{Log}z\,dz" % r, times(-2 * r, r"\pi i"), [times(2 * r, r"\pi i"), "0"])
    if c > r:
        yield from pair([], r"\oint_{\left|z\right|=%d}\operatorname{Log}\left(z+%d\right)dz" % (r, c), "0", [r"2\pi i"])
        yield from pair([], r"\oint_{\left|z\right|=%d}\frac{\operatorname{Log}\left(z+%d\right)}{z}dz" % (r, c), r"2\pi i\ln %d" % c, [r"2\pi i\ln %d" % (c + 1), r"\pi i\ln %d" % c])
    # ∫_{−π}^{π} r^{n+1} e^{i(n+1)t}(ln r + it) i dt
    v = mp.quad(lambda t: (r * mp.exp(1j * t)) ** (n + 1) * 1j * (mp.log(r) + 1j * t), mp.linspace(-mp.pi, mp.pi, 9))
    yield from values([], r"\oint_{\left|z\right|=%d}z^{%d}\operatorname{Log}z\,dz" % (r, n), v)
    a = R.choice([F(1, 2), F(1, 3), F(3, 2), F(-1, 2)])
    v = mp.quad(lambda t: mp.exp(1j * t * (q(a) + 1)) * 1j, mp.linspace(-mp.pi, mp.pi, 9))
    yield from values([], r"\oint_{\left|z\right|=1}e^{%s\operatorname{Log}z}\,dz" % num(a), v)
