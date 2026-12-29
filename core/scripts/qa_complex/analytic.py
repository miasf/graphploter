"""留数・極の位数・ローラン展開・線積分と回転数・偏角の原理・正則か・一次変換・留数で求まる実積分"""
from math import comb

from base import *


def laurent(fs, top, a, n):
    """top(z)/∏(z−a_i)^k_i の a のまわり。(極の位数, 係数 n 個。初めが (z−a)^{-位数} の係数)。top(a, n) は a のまわりの係数"""
    order = sum(k for b, k in fs if b == a)
    s = top(a, n)
    for b, k in fs:
        if b != a:
            s = smul(s, binom_series(a - b, -k, n), n)
    return order, s


def poly_top(cs):
    def at(a, n):
        out = [G(0)] * n
        for d, c in enumerate(cs):
            for j, x in enumerate(binom_series(a, d, min(n, d + 1))):
                out[j] = out[j] + x * c
        return out
    return at


def poly_at(cs, a):
    return sum((c * a ** d for d, c in enumerate(cs)), G(0))


def rational(maxpoles=3, maxk=3):
    n = R.randint(1, maxpoles)
    roots = []
    while len(roots) < n:
        a = gauss()
        if a not in roots:
            roots.append(a)
    fs = [(a, R.choice([1, 1, 2, maxk])) for a in roots]
    while True:
        cs = [G(R.randint(-3, 3)) for _ in range(R.randint(1, 3))]
        # 分子が極で 0 にならない（約分しない）
        if cs[-1] != 0 and all(poly_at(cs, a) != 0 for a, _ in fs):
            return fs, cs, r"\frac{%s}{%s}" % (poly(cs), prodtex(fs))


def residue_at(fs, top, a):
    order, s = laurent(fs, top, a, 12)
    return s[order - 1] if order else G(0)


@group
def residues_rational():
    fs, cs, tex = rational()
    a = R.choice(fs)[0]
    v = residue_at(fs, poly_top(cs), a)
    left = r"\operatorname{Res}_{z=%s}%s" % (cnum(a), tex)
    yield from pair([], left, cnum(v), cnear(v))
    yield from pair(["f(z)=" + tex], r"\operatorname{Res}\left(f,%s\right)" % cnum(a), cnum(v), cnear(v))
    yield from values([], left, v.mp())


@group
def residues_entire_top():
    name = R.choice(list(ENTIRE))
    show, cf, _ = ENTIRE[name]
    c = R.choice([1, 1, 2, -1, 3])
    fs = [(G(0), R.randint(1, 6))]
    if R.random() < 0.5:
        fs.append((gauss(zero=False), R.choice([1, 2])))
    tex = r"\frac{%s}{%s}" % (show(c), prodtex(fs))
    v = residue_at(fs, lambda a, n: [cf(c, j) for j in range(n)], G(0))
    yield from pair([], r"\operatorname{Res}_{z=0}%s" % tex, cnum(v), cnear(v, F(1, 6)))
    # 真性特異点: z^m f(c/z) の留数は m+1 番目の係数
    m = R.randint(0, 4)
    w = cf(c, m + 1)
    inner = r"\frac{%d}{z}" % c if c > 0 else r"-\frac{%d}{z}" % -c
    body = "e^{%s}" % inner if name == "exp" else "\\" + name + par(inner)
    zm = "" if m == 0 else "z" if m == 1 else "z^{%d}" % m
    yield from pair([], r"\operatorname{Res}_{z=0}%s%s" % (zm, body), cnum(w), cnear(w, F(1, 6)))


@group
def residues_trig_bottom():
    """分母が sin・cos・e^z−1 のもの。べき級数の逆数で"""
    n = 14
    kind = R.choice(["sin", "sinh", "tan", "cot", "exp", "cos1"])
    k, m = R.randint(1, 3), R.randint(0, 4)
    zm = "" if m == 0 else "z" if m == 1 else "z^{%d}" % m
    one = [G(1)] + [G(0)] * (n - 1)
    if kind in ("sin", "sinh", "exp"):
        s = one
        for _ in range(k):
            s = smul(s, sinv(ser(kind, n, 1), n), n)
        order = k + m
        if kind == "exp":
            dt = "e^z-1" if k == 1 else r"\left(e^z-1\right)^{%d}" % k
            if m and k == 1:
                dt = par(dt)
        else:
            dt = "\\" + kind + (" z" if k == 1 else "^{%d}z" % k)
        tex = r"\frac{1}{%s%s}" % (zm, dt)
    elif kind == "cos1":
        s = sinv([-x for x in ser("cos", n, 2)], n)
        order, tex = 2 + m, r"\frac{1}{%s\left(1-\cos z\right)}" % zm
    elif kind == "cot":
        s = smul(ser("cos", n), sinv(ser("sin", n, 1), n), n)
        order, tex = 1 + m, r"\frac{\cot z}{%s}" % zm if m else r"\cot z"
    else:
        s = smul(ser("sin", n), sinv(ser("cos", n), n), n)
        order, tex = m, r"\frac{\tan z}{%s}" % zm if m else r"\tan z"
    v = s[order - 1] if order else G(0)
    yield from pair([], r"\operatorname{Res}_{z=0}%s" % tex, cnum(v), cnear(v, F(1, 6)))
    # 0 でない極: π の整数倍
    j = R.choice([-2, -1, 1, 2])
    p = {1: r"\pi", -1: r"-\pi"}.get(j, r"%d\pi" % j)
    sg = (-1) ** j
    c = R.randint(1, 3)
    yield from pair([], r"\operatorname{Res}_{z=%s}\frac{z}{\sin z}" % p, times(sg * j, r"\pi"), [times(-sg * j, r"\pi"), times(sg * j * 2, r"\pi")])
    yield from pair([], r"\operatorname{Res}_{z=%s}\frac{e^{%sz}}{\sin z}" % (p, c if c > 1 else ""), ("-" if sg < 0 else "") + "e^{%s}" % times(c * j, r"\pi"), [("" if sg < 0 else "-") + "e^{%s}" % times(c * j, r"\pi"), "%d" % sg])


@group
def pole_orders():
    fs, cs, tex = rational()
    a, k = R.choice(fs)
    w = R.choice([x for x in (k - 1, k + 1) if x > 0])
    f = ["f(z)=" + tex]
    for m, v in ((k, True), (w, False)):
        yield f, r"z=%s\text{ は }f\text{ の }%d\text{ 位の極}" % (cnum(a), m), tf(v)
    # (z−a)^k f の極限が 0 でない有限の値
    v = laurent(fs, poly_top(cs), a, 6)[1][0]
    fz = factor(a, k) if a == 0 or k > 1 else par(factor(a, k))
    yield from pair([], r"\lim_{z\to %s}%s%s" % (cnum(a), fz, tex), cnum(v), cnear(v))


@group
def residue_by_derivative():
    """k 位の極の留数の公式を、そのまま書いた行"""
    fs, cs, tex = rational(2)
    a, k = R.choice(fs)
    v = residue_at(fs, poly_top(cs), a)
    fz = factor(a, k) if a == 0 or k > 1 else par(factor(a, k))
    if k == 1:
        left = r"\lim_{z\to %s}%s%s" % (cnum(a), fz, tex)
    else:
        d = r"\frac{d}{dz}" if k == 2 else r"\frac{d^{%d}}{dz^{%d}}" % (k - 1, k - 1)
        left = r"\frac{1}{%d!}\lim_{z\to %s}%s\left(%s%s\right)" % (k - 1, cnum(a), d, fz, tex)
    yield from pair([], left, cnum(v), cnear(v))


@group
def laurent_coefficients():
    fs, cs, tex = rational(2, 2)
    a = R.choice(fs)[0]
    order, s = laurent(fs, poly_top(cs), a, 10)
    f = ["f(z)=" + tex]
    base = shift(a) if a == 0 else par(shift(a))
    j = R.randint(0, 4)
    v, n = s[j], j - order
    yield from pair(f + [r"f(z)=\sum_{n=-\infty}^{\infty}c_n%s^n" % base], "2c_{%d}" % n, cnum(v * 2), cnear(v * 2))
    # 係数の積分の式
    rad = F(1, 2)
    circle = r"\left|%s\right|=%s" % (shift(a), num(rad))
    body = r"\frac{%s}{%s}" % (tex, factor(a, n + 1)) if n + 1 > 0 else ("" if n + 1 == 0 else factor(a, -n - 1) if a == 0 or n < -2 else par(shift(a))) + tex
    yield from pair([], r"\frac{1}{2\pi i}\oint_{%s}%s\,dz" % (circle, body), cnum(v), cnear(v, F(1, 2)))
    if len(fs) < 2:
        return
    lo, hi = sorted(x[0].abs2() for x in fs)
    if lo == hi or lo == 0:
        return
    # 0 のまわりの円環の中の展開の係数: 小さい方の極と 0 の留数の和
    m = R.randint(-3, 2)
    ex = fs + ([(G(0), m + 1)] if m + 1 > 0 else [])
    top = poly_top(cs if m + 1 >= 0 else [G(0)] * (-m - 1) + cs)
    v = sum((residue_at(ex, top, b) for b, _ in ex if b.abs2() <= lo), G(0))
    ring = r"%s<\left|z\right|<%s" % (root(lo), root(hi))
    yield from pair(f + [r"f(z)=\sum_{n=-\infty}^{\infty}c_nz^n", ring], "2c_{%d}" % m, cnum(v * 2), cnear(v * 2))


def isqrt(n):
    r = round(n ** 0.5)
    return r if r * r == n else None


def root(x):
    """√x（x は 0 以上の分数）"""
    x = F(x)
    p, d = x.numerator, x.denominator
    if isqrt(d) is None:
        p, d = p * d, d * d
    sq = 1
    for k in range(2, 60):
        while p % (k * k) == 0:
            p, sq = p // (k * k), sq * k
    c = F(sq, isqrt(d))
    if p == 1:
        return num(c)
    t = (str(c.numerator) if c.numerator != 1 else "") + r"\sqrt{%d}" % p
    return t if c.denominator == 1 else r"\frac{%s}{%d}" % (t, c.denominator)


def circle_tex(c, r):
    return r"\left|%s\right|=%s" % (shift(c), num(r))


@group
def circle_integrals():
    fs, cs, tex = rational()
    c = R.choice([G(0), G(0), gauss(2)])
    r = F(R.choice([F(1, 2), 1, F(3, 2), 2, F(5, 2), 3, 4, 5]))
    left = r"\oint_{%s}%s\,dz" % (circle_tex(c, r), tex)
    if any((a - c).abs2() == r * r for a, _ in fs):
        yield [], left, "無"
        return
    v = 2 * sum((residue_at(fs, poly_top(cs), a) for a, _ in fs if (a - c).abs2() < r * r), G(0))
    yield from pair([], left, times(v, r"\pi i"), [times(x, r"\pi i") for x in near(v)])
    yield from values([], left, v.mp() * mp.pi * 1j)
    if R.random() < 0.4:
        way = "C:z=%s%se^{it}\\ (0\\le t\\le2\\pi)" % ("" if c == 0 else cnum(c) + "+", num(r) if r != 1 else "")
        yield from pair([way], r"\int_C%s\,dz" % tex, times(v, r"\pi i"), [times(x, r"\pi i") for x in near(v)])


@group
def circle_integrals_entire():
    name = R.choice(list(ENTIRE))
    show, _, fn = ENTIRE[name]
    c, k, r = R.choice([1, 1, 2, -1]), R.randint(1, 4), R.choice([2, 3])
    a = gauss(1)
    # ∮ g/(z−a)^k dz = 2πi g^{(k−1)}(a)/(k−1)!
    v = 2j * mp.pi * mp.taylor(lambda z: fn(c, z), a.mp(), k - 1)[k - 1]
    left = r"\oint_{\left|z\right|=%d}\frac{%s}{%s}dz" % (r, show(c), factor(a, k))
    yield from values([], left, v)


@group
def argument_principle():
    pool, roots, poles = [], [], []
    for kind, n in ((roots, R.randint(1, 3)), (poles, R.randint(0, 2))):
        for _ in range(n):
            a = gauss()
            if a not in pool:
                pool.append(a)
                kind.append((a, R.choice([1, 1, 2, 3])))
    r = F(R.choice([F(3, 2), F(5, 2), F(7, 2), F(1, 2)]))
    if any(a.abs2() == r * r for a in pool):
        return
    f = ["f(z)=" + (r"\frac{%s}{%s}" % (prodtex(roots), prodtex(poles)) if poles else prodtex(roots))]
    every = [(a, k) for a, k in roots] + [(a, -k) for a, k in poles]
    n = sum(k for a, k in every if a.abs2() < r * r)
    around = r"\frac{1}{2\pi i}\oint_{\left|z\right|=%s}" % num(r)
    yield from pair(f, around + r"\frac{f'(z)}{f(z)}dz", str(n), [str(n + 1), str(n - 1)])
    s = sum((a * k for a, k in every if a.abs2() < r * r), G(0))
    yield from pair(f, around + r"\frac{zf'(z)}{f(z)}dz", cnum(s), cnear(s))


@group
def windings():
    k = R.choice([1, 1, 2, 3, -1, -2])
    c, r = gauss(2), R.randint(1, 3)
    path = "\\gamma(t)=%s%se^{%sit},\\ 0\\le t\\le2\\pi" % ("" if c == 0 else cnum(c) + "+", r if r != 1 else "", {1: "", -1: "-"}.get(k, k))
    a = gauss(4)
    d = (a - c).abs2()
    if d != r * r:
        n = k if d < r * r else 0
        bad = [str(n + 1), str(n - 1), str(-n)]
        yield from pair([path], r"\operatorname{ind}_{\gamma}\left(%s\right)" % cnum(a), str(n), bad)
        yield from pair([path], r"\frac{1}{2\pi i}\int_{\gamma}\frac{dz}{%s}" % shift(a), str(n), bad)
    # 折れ線: 頂点を見込む角の和
    pts = [gauss(3) for _ in range(R.randint(3, 5))]
    if len(set(pts)) < len(pts):
        return
    z = G(R.randint(-2, 2)) + G(F(1, 3), F(1, 7))
    tot = 0
    for p, w in zip(pts, pts[1:] + pts[:1]):
        x = (w - z) / (p - z)
        if x.b == 0 and x.a < 0:
            return
        tot += mp.arg(x.mp())
    n = int(mp.nint(tot / (2 * mp.pi)))
    walk = r"\to ".join(cnum(p) for p in pts + pts[:1])
    yield from pair([], r"\operatorname{ind}_{%s}\left(%s\right)" % (walk, cnum(z)), str(n), [str(n + 1), str(n - 1)])


@group
def path_integrals():
    """線分の上の多項式・\\bar z・|z|^2・Re z と、円の上の \\bar z^m z^n"""
    p, w = gauss(3), gauss(3)
    if p != w:
        d = w - p
        line, con = [p, d], [p.conj(), d.conj()]
        n = R.randint(1, 3)
        pw = [G(1)]
        for _ in range(n):
            pw = smul(pw, line, 8)
        tex, cs = R.choice([(poly([0] * n + [1]), pw), (r"\bar{z}", con), (r"\left|z\right|^2", smul(line, con, 8)), (r"\operatorname{Re}z", [G(p.a), G(d.a)]),
                            (r"\operatorname{Im}z", [G(p.b), G(d.b)]), (r"z\bar{z}^2", smul(smul(line, con, 8), con, 8))])
        v = d * sum((c * F(1, j + 1) for j, c in enumerate(cs)), G(0))
        yield from pair([], r"\int_{%s\to %s}%s\,dz" % (cnum(p), cnum(w), tex), cnum(v), cnear(v, F(1, 2)))
        if p != 0:
            yield from pair(["C:z=%s+%st\\ (0\\le t\\le1)" % (cnum(p), par(cnum(d)))], r"\int_C%s\,dz" % tex, cnum(v), cnear(v, F(1, 2)))
    r, a, b = R.randint(1, 3), R.randint(1, 3), R.randint(0, 3)
    v = 2 * r ** (2 * a) if b - a == -1 else 0
    zb = r"\bar{z}" + ("^{%d}" % a if a > 1 else "")
    zp = "" if b == 0 else "z" if b == 1 else "z^{%d}" % b
    yield from pair([], r"\oint_{\left|z\right|=%d}%s%s\,dz" % (r, zb, zp), times(v, r"\pi i"), [times(v + 2, r"\pi i"), times(-v, r"\pi i")])


# (式, 正則か)
FORMS = [("z^2", 1), (r"\bar{z}", 0), (r"\left|z\right|^2", 0), ("e^z", 1), (r"\sin z", 1), (r"z\bar{z}", 0), (r"\operatorname{Re}z", 0), ("z^3-iz", 1), (r"e^{\bar{z}}", 0),
         (r"\overline{\sin\bar{z}}", 1), (r"\overline{\bar{z}^2}", 1), (r"\operatorname{Re}z+i\operatorname{Im}z", 1), (r"\operatorname{Re}z-i\operatorname{Im}z", 0), (r"\cosh\left(2z\right)", 1),
         (r"\left(\operatorname{Re}z\right)^2-\left(\operatorname{Im}z\right)^2+2i\operatorname{Re}z\operatorname{Im}z", 1), (r"z\operatorname{Re}z", 0)]


@group
def holomorphic():
    (a, u), (b, v) = R.sample(FORMS, 2)
    c = R.choice([2, 3, -1, -2])
    say = r"f\text{ は正則}"
    if u or v:
        # 片方だけ正則なら、和は正則でない
        yield ["f(z)=%s%s%s" % (a, {-1: "-"}.get(c, "%+d" % c), par(b))], say, tf(u and v)
    yield ["f(z)=" + a], say, tf(u)
    yield ["f(z)=" + a], r"\frac{\partial f}{\partial\bar{z}}=0", tf(u)
    # k z^n の実部と虚部
    n, k = R.randint(2, 4), R.choice([1, 2, 3])
    part = lambda s: "".join(sgn(comb(n, j) * k * (-1) ** (j // 2)) + mono(n - j, j) for j in range(s, n + 1, 2)).lstrip("+")
    uv = ["u(x,y)=" + part(0), "v(x,y)=" + part(1)]
    yield uv, r"u+iv\text{ は正則}", "真"
    yield [uv[0], uv[1] + "+x"], r"u+iv\text{ は正則}", "偽"
    yield uv, r"\frac{\partial u}{\partial x}=\frac{\partial v}{\partial y}", "真"
    yield uv, r"\frac{\partial u}{\partial y}=\frac{\partial v}{\partial x}", "偽"


def sgn(c):
    return ("+" if c > 0 else "-") + ("" if abs(c) == 1 else str(abs(c)))


def mono(a, b):
    f = lambda x, n: "" if n == 0 else x if n == 1 else "%s^{%d}" % (x, n)
    return f("x", a) + f("y", b)


def mobius():
    while True:
        m = [gauss(3) for _ in range(4)]
        if m[0] * m[3] != m[1] * m[2] and m[2] != 0:
            return m


def mob(m, x="z"):
    return r"\frac{%s}{%s}" % (poly([m[1], m[0]], x), poly([m[3], m[2]], x))


@group
def moebius_maps():
    m, n = mobius(), mobius()
    a, b, c, d = m
    f, gg = "f(z)=" + mob(m), "g(z)=" + mob(n)
    z = gauss(3)
    if c * z + d != 0:
        v = (a * z + b) / (c * z + d)
        yield from pair([f], r"f\left(%s\right)" % cnum(z), cnum(v), cnear(v))
        yield from pair([f], r"f^{-1}\left(%s\right)" % cnum(v), cnum(z), cnear(z))
        dv = (a * d - b * c) / (c * z + d) ** 2
        yield from pair([f], r"f'\left(%s\right)" % cnum(z), cnum(dv), cnear(dv))
    comp = [m[0] * n[0] + m[1] * n[2], m[0] * n[1] + m[1] * n[3], m[2] * n[0] + m[3] * n[2], m[2] * n[1] + m[3] * n[3]]
    if comp[2] != 0:
        h = "h(z)=" + mob(comp)
        yield [f, gg], r"f\left(g\left(z\right)\right)=" + mob(comp), "真"
        if n[2] * z + n[3] != 0 and comp[2] * z + comp[3] != 0:
            v = (comp[0] * z + comp[1]) / (comp[2] * z + comp[3])
            yield from pair([f, gg], r"(f\circ g)\left(%s\right)" % cnum(z), cnum(v), cnear(v))
            yield [f, gg, h], r"f\left(g\left(%s\right)\right)=h\left(%s\right)" % (cnum(z), cnum(z)), "真"
            yield [f, gg, h], r"f\left(g\left(%s\right)\right)=h\left(%s\right)+1" % (cnum(z), cnum(z)), "偽"
    yield from pair([f], r"\lim_{z\to\infty}f(z)", cnum(a / c), cnear(a / c))
    ps = []
    while len(ps) < 4:
        p = gauss(3)
        if p not in ps:
            ps.append(p)
    # 複比と、それが一次変換で変わらないこと
    v = (ps[0] - ps[2]) * (ps[1] - ps[3]) / ((ps[0] - ps[3]) * (ps[1] - ps[2]))
    defs = [r"R(a,b,c,d)=\frac{(a-c)(b-d)}{(a-d)(b-c)}"]
    yield from pair(defs, r"R\left(%s\right)" % ",".join(map(cnum, ps)), cnum(v), cnear(v))
    if all(c * p + d != 0 for p in ps):
        yield from pair(defs + [f], r"R\left(%s\right)" % ",".join("f(%s)" % cnum(p) for p in ps), cnum(v), cnear(v))


@group
def moebius_circles():
    """円 |z|=r の像。中心と半径は公式で（z=−d/c が円の上でないとき）"""
    a, b, c, d = mobius()
    r = R.randint(1, 3)
    den = c.abs2() * r * r - d.abs2()
    if den == 0:
        return
    f = "f(z)=" + mob((a, b, c, d))
    mid = (a * c.conj() * r * r - b * d.conj()) / G(den)
    r2 = (a * d - b * c).abs2() * r * r / den ** 2
    A = r"A=\left\{z\in\mathbb{C}\mid\left|z\right|=%d\right\}" % r
    for m, s, v in ((mid, r2, "真"), (mid + 1, r2, "偽"), (mid, r2 * 4, "偽")):
        yield [f, A], r"f(A)=\left\{w\in\mathbb{C}\mid\left|%s\right|=%s\right\}" % (shift(m, "w"), root(s)), v
    # 円板の像は、極が円板の外なら円板
    D = r"D=\left\{z\in\mathbb{C}\mid\left|z\right|<%d\right\}" % r
    yield [f, D], r"f(D)=\left\{w\in\mathbb{C}\mid\left|%s\right|<%s\right\}" % (shift(mid, "w"), root(r2)), tf(den < 0)
    z = gauss(3)
    if c * z + d != 0:
        v = (a * z + b) / (c * z + d)
        yield [f, D], r"%s\in f(D)" % cnum(v), tf(z.abs2() < r * r)


@group
def real_integrals_by_residues():
    k = R.randrange(4)
    a, b = R.randint(1, 4), R.randint(1, 4)
    if k == 0:
        v = F(1, a * b * (a + b))
        den = r"\left(x^2+%d\right)\left(x^2+%d\right)" % (a * a, b * b) if a != b else r"\left(x^2+%d\right)^2" % (a * a)
        yield from pair([], r"\int_{-\infty}^{\infty}\frac{dx}{%s}" % den, times(v, r"\pi"), [times(v * 2, r"\pi"), times(v / 2, r"\pi")])
    elif k == 1:
        v = lambda s: times(F(s, a), r"\pi e^{-%d}" % (a * b))
        yield from pair([], r"\int_{-\infty}^{\infty}\frac{\cos\left(%sx\right)}{x^2+%d}dx" % (b if b > 1 else "", a * a), v(1), [v(2), v(-1)])
    elif k == 2:
        p, t = R.choice([(5, 4), (5, 3), (13, 5), (13, 12), (10, 6), (10, 8), (17, 8)])
        v = F(2, isqrt(p * p - t * t))
        yield from pair([], r"\int_0^{2\pi}\frac{d\theta}{%d+%d%s\theta}" % (p, t, R.choice([r"\cos", r"\sin"])), times(v, r"\pi"), [times(v * 2, r"\pi"), times(v / 2, r"\pi")])
    else:
        n = R.randint(2, 6)
        v = r"\frac{\pi}{%d\sin\frac{\pi}{%d}}"
        yield from pair([], r"\int_0^{\infty}\frac{dx}{1+x^{%d}}" % n, v % (n, n), [v % (n + 1, n)])
