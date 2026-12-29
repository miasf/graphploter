"""検算（複素解析・級数・特殊関数・厳密値）の台本の共通の部品: 組の登録・LaTeX の書き方・ガウス有理数とべき級数の計算。"""
import random
from fractions import Fraction as F

import mpmath as mp

mp.mp.dps = 40
R = random.Random()
GROUPS = {}


def group(f):
    GROUPS[f.__name__] = f
    return f


def tf(v):
    return "真" if v else "偽"


def real(v):
    """期待の欄の小数（20 桁）"""
    return mp.nstr(mp.chop(mp.re(v), mp.mpf(10) ** -30), 20)


def values(defs, latex, v):
    """複素数の値の行: 実部と虚部"""
    yield defs, r"\operatorname{Re}\left(" + latex + r"\right)", real(v)
    yield defs, r"\operatorname{Im}\left(" + latex + r"\right)", real(mp.im(v))


def pair(defs, left, right, wrongs):
    yield defs, f"{left}={right}", "真"
    w = [x for x in wrongs if x != right]
    if w:
        yield defs, f"{left}={R.choice(w)}", "偽"


class G:
    """ガウス有理数 a+bi"""

    def __init__(self, a, b=0):
        self.a, self.b = F(a), F(b)

    def __add__(s, o):
        o = g(o)
        return G(s.a + o.a, s.b + o.b)

    def __sub__(s, o):
        o = g(o)
        return G(s.a - o.a, s.b - o.b)

    def __mul__(s, o):
        o = g(o)
        return G(s.a * o.a - s.b * o.b, s.a * o.b + s.b * o.a)

    def __truediv__(s, o):
        o = g(o)
        n = o.a ** 2 + o.b ** 2
        return G((s.a * o.a + s.b * o.b) / n, (s.b * o.a - s.a * o.b) / n)

    __radd__ = __add__
    __rmul__ = __mul__

    def __rsub__(s, o):
        return g(o) - s

    def __rtruediv__(s, o):
        return g(o) / s

    def __neg__(s):
        return G(-s.a, -s.b)

    def __pow__(s, n):
        out = G(1)
        for _ in range(abs(n)):
            out = out * s
        return out if n >= 0 else G(1) / out

    def __eq__(s, o):
        o = g(o)
        return s.a == o.a and s.b == o.b

    def __hash__(s):
        return hash((s.a, s.b))

    def abs2(s):
        return s.a ** 2 + s.b ** 2

    def conj(s):
        return G(s.a, -s.b)

    def mp(s):
        return mp.mpc(q(s.a), q(s.b))


def g(x):
    return x if isinstance(x, G) else G(x)


def q(x):
    x = F(x)
    return mp.mpf(x.numerator) / x.denominator


# ---- 書き方 ----
def num(x):
    x = F(x)
    if x.denominator == 1:
        return str(x.numerator)
    return ("-" if x < 0 else "") + r"\frac{%d}{%d}" % (abs(x.numerator), x.denominator)


def cnum(z, unit="i"):
    """a+bi（unit に \\pi i など）"""
    z = g(z)
    if z.b == 0:
        return num(z.a)
    im = "" if abs(z.b) == 1 else num(abs(z.b))
    s = ("-" if z.b < 0 else "+" if z.a else "") + im + unit
    return (num(z.a) if z.a else "") + s


def times(z, body):
    """z·body（body は \\pi i など、正の字の並び）"""
    z = g(z)
    if z == 0:
        return "0"
    if z.b == 0:
        return ("-" if z.a < 0 else "") + ("" if abs(z.a) == 1 else num(abs(z.a))) + body
    return r"\left(" + cnum(z) + r"\right)" + body


def par(s):
    return r"\left(" + s + r"\right)"


def shift(a, x="z"):
    """x − a"""
    a = g(a)
    if a == 0:
        return x
    n = cnum(-a)
    return x + (n if n[0] == "-" else "+" + n)


def factor(a, k, x="z"):
    s = shift(a, x)
    if s != x and k != 1:
        s = par(s)
    return s + ("" if k == 1 else "^{%d}" % k)


def prodtex(fs, x="z"):
    """[(根, 重複度)] の積"""
    if len(fs) == 1:
        return factor(*fs[0], x)
    fs = sorted(fs, key=lambda t: t[0] != 0)
    return "".join(factor(a, k, x) if a == 0 or k != 1 else par(shift(a, x)) for a, k in fs)


def poly(cs, x="z"):
    """低い次数からの係数（ガウス有理数でもよい）"""
    out = ""
    for d in range(len(cs) - 1, -1, -1):
        c = g(cs[d])
        if c == 0:
            continue
        body = "" if d == 0 else x if d == 1 else "%s^{%d}" % (x, d)
        if c.b == 0 or c.a == 0:
            t = cnum(c)
            if d and t in ("1", "-1"):
                t = t[:-1]
            t += body
        else:
            t = par(cnum(c)) + body if d else cnum(c)
        out += ("+" if out and t[0] != "-" else "") + t
    return out or "0"


# ---- 係数の列（低い次数から n 項）の計算 ----
def smul(a, b, n):
    out = [G(0)] * n
    for i, x in enumerate(a[:n]):
        if x == 0:
            continue
        for j, y in enumerate(b[: n - i]):
            out[i + j] = out[i + j] + x * y
    return out


def sinv(a, n):
    a = list(a) + [G(0)] * n
    out = [1 / g(a[0])]
    for k in range(1, n):
        s = G(0)
        for j in range(1, k + 1):
            s = s + a[j] * out[k - j]
        out.append(-(s * out[0]))
    return out


def binom_series(c, k, n):
    """(c + w)^k の w の係数（k は負でもよい。c = 0 なら k は 0 以上）"""
    c = g(c)
    if c == 0:
        return [G(1) if j == k else G(0) for j in range(n)]
    out, b = [], G(1)
    for j in range(n):
        out.append(b * c ** (k - j))
        b = b * F(k - j, j + 1)
    return out


def fact(n):
    out = 1
    for i in range(2, n + 1):
        out *= i
    return out


def arg_tex(c):
    return "z" if c == 1 else "-z" if c == -1 else num(c) + "z"


def head(name):
    return lambda c: "\\" + name + (" z" if c == 1 else par(arg_tex(c)))


def coef(period):
    """べき級数の係数 f^{(n)}(0)/n!。period は導関数の値のくり返し"""
    return lambda c, n: g(c) ** n * F(period[n % len(period)], fact(n))


# 名前: (書き方, 係数, 値)
ENTIRE = {
    "exp": (lambda c: "e^{%s}" % arg_tex(c), coef([1]), lambda c, z: mp.exp(c * z)),
    "sin": (head("sin"), coef([0, 1, 0, -1]), lambda c, z: mp.sin(c * z)),
    "cos": (head("cos"), coef([1, 0, -1, 0]), lambda c, z: mp.cos(c * z)),
    "sinh": (head("sinh"), coef([0, 1]), lambda c, z: mp.sinh(c * z)),
    "cosh": (head("cosh"), coef([1, 0]), lambda c, z: mp.cosh(c * z)),
}


def ser(name, n, sh=0):
    """name(z) の係数を sh 番目から n 個"""
    return [ENTIRE[name][1](1, j + sh) for j in range(n)]


def gauss(r=3, zero=True):
    while True:
        z = G(R.randint(-r, r), R.choice([0, 0, R.randint(-r, r)]))
        if zero or z != 0:
            return z


def near(c, step=1):
    """すぐ隣の値・符号違い・i 倍"""
    c = g(c)
    return [c + step, c - step, -c, c * G(0, 1), c * 2, c + G(0, step), c * F(1, 2)]


def cnear(c, step=1):
    return [cnum(x) for x in near(c, step)]
