"""根号と三角関数の厳密値の等式（正しいものと、小数 12 桁まで似た偽物）"""
from base import *
from analytic import root


def plus(ts):
    """項の並びの和"""
    out = ""
    for t in ts:
        out += t if not out or t[0] == "-" else "+" + t
    return out


def close(v, digits=12):
    """v に digits 桁ほど合う分数（連分数の近似分数）"""
    a, x, h, k = [], mp.mpf(v), (1, 0), (0, 1)
    while True:
        n = int(mp.floor(x))
        h, k = (n * h[0] + h[1], h[0]), (n * k[0] + k[1], k[0])
        if abs(mp.mpf(h[0]) / k[0] - v) < mp.mpf(10) ** -digits:
            return F(h[0], k[0])
        x = 1 / (x - n)


@group
def nested_square_roots():
    """√(a+b±2√ab) = √a±√b"""
    a, b = sorted(R.sample(range(1, 20), 2))
    c = R.choice([1, 1, 2, 3])
    for s in (1, -1):
        left = r"\sqrt{%d%s2\sqrt{%d}}" % ((a + b) * c * c, "+" if s > 0 else "-", a * b * c ** 4)
        r = lambda x, y, t: root(F(y * c * c)) + ("+" if t > 0 else "-") + root(F(x * c * c))
        yield [], left + "=" + r(a, b, s), "真"
        yield [], left + "=" + r(a, b, -s), "偽"
        yield [], left + "=" + r(a, b + 1, s), "偽"
    # 差の向きを取り違えると負
    yield [], r"\sqrt{%d-2\sqrt{%d}}=\sqrt{%d}-\sqrt{%d}" % (a + b, a * b, a, b), "偽"
    # √(p²+q²r+2pq√r) = p+q√r
    p, w, r = R.randint(-5, 5), R.randint(1, 4), R.choice([2, 3, 5, 6, 7])
    if p:
        v = p + w * mp.sqrt(r)
        t = plus([str(p), ("" if w == 1 else str(w)) + r"\sqrt{%d}" % r])
        left = r"\sqrt{%d%+d\sqrt{%d}}" % (p * p + w * w * r, 2 * p * w, r)
        yield [], left + "=" + t, tf(v > 0)
        yield [], left + r"=\left|%s\right|" % t, "真"


@group
def cube_roots():
    """∛((p+q√r)³) = p+q√r と、その共役の和"""
    p, w, r = R.randint(1, 4), R.randint(1, 3), R.choice([2, 3, 5, 6, 7])
    a, b = p ** 3 + 3 * p * w * w * r, 3 * p * p * w + w ** 3 * r
    t = lambda s, u: r"\sqrt[3]{%d%s%d\sqrt{%d}}" % (a + u, s, b, r)
    rt = ("" if w == 1 else str(w)) + r"\sqrt{%d}" % r
    yield [], t("+", 0) + "=%d+%s" % (p, rt), "真"
    yield [], t("+", 1) + "=%d+%s" % (p, rt), "偽"
    yield [], t("-", 0) + "=%d-%s" % (p, rt), "真"
    yield [], t("+", 0) + "+" + t("-", 0) + "=%d" % (2 * p), "真"
    yield [], t("+", 0) + "+" + t("-", 1) + "=%d" % (2 * p), "偽"
    yield [], t("+", 0) + "-" + t("-", 0) + "=" + ("" if 2 * w == 1 else str(2 * w)) + r"\sqrt{%d}" % r, "真"
    n = R.choice([2, 3, 5, 6, 7])
    yield from pair([], r"\frac{1}{\sqrt[3]{%d}-1}" % n, r"\frac{\sqrt[3]{%d}+\sqrt[3]{%d}+1}{%d}" % (n * n, n, n - 1), [r"\frac{\sqrt[3]{%d}+\sqrt[3]{%d}+1}{%d}" % (n * n, n, n), r"\frac{\sqrt[3]{%d}+\sqrt[3]{%d}-1}{%d}" % (n * n, n, n - 1)])


@group
def near_misses():
    """根号・π・e の数と、12 桁まで合う分数・根号"""
    a, b = R.sample([2, 3, 5, 6, 7, 10, 11, 13], 2)
    left, v = R.choice([(r"\sqrt{%d}" % a, mp.sqrt(a)), (r"\sqrt{%d}+\sqrt{%d}" % (a, b), mp.sqrt(a) + mp.sqrt(b)), (r"\sqrt[3]{%d}" % a, mp.cbrt(a)), (r"\sqrt{%d}\sqrt[3]{%d}" % (a, b), mp.sqrt(a) * mp.cbrt(b)),
                        (r"\cos\frac{\pi}{%d}" % (a + 5), mp.cos(mp.pi / (a + 5))), (r"\pi", mp.pi), ("e", mp.e), (r"\ln %d" % a, mp.log(a)), (r"\sqrt{%d}\pi" % a, mp.sqrt(a) * mp.pi), (r"\sin %d" % b, abs(mp.sin(b))),
                        (r"\arctan %d" % a, mp.atan(a)), ("e^{%s}" % num(F(1, a)), mp.exp(mp.mpf(1) / a)), (r"\zeta\left(3\right)", mp.zeta(3)), (r"\tan\frac{\pi}{%d}" % (a + 5), mp.tan(mp.pi / (a + 5)))])
    if left[:4] == "\\sin":
        left = r"\left|%s\right|" % left
    d = R.choice([8, 12, 12, 14])
    yield [], left + "=" + num(close(v, d)), "偽"
    yield [], left + r"=\sqrt{%s}" % num(close(v * v, d)), tf("sqrt" in left and left.count("sqrt") == 1 and "[" not in left and "pi" not in left)
    yield [], left + ("<" if q(close(v, d)) > v else ">") + num(close(v, d)), "真"
    yield [], left + (">" if q(close(v, d)) > v else "<") + num(close(v, d)), "偽"
    # 2 つの根号の和を、別の根号の和で
    c = R.choice([x for x in (2, 3, 5, 6, 7, 10, 11) if x not in (a, b)])
    r = close(mp.sqrt(a) + mp.sqrt(b) - mp.sqrt(c), 12)
    yield [], r"\sqrt{%d}+\sqrt{%d}=\sqrt{%d}%s%s" % (a, b, c, "+" if r > 0 else "", num(r)), "偽"


# cos の値（π/60 の倍数のうち、根号で短く書けるもの）
VAL = {(1, 5): r"\frac{1+\sqrt{5}}{4}", (2, 5): r"\frac{\sqrt{5}-1}{4}", (1, 12): r"\frac{\sqrt{6}+\sqrt{2}}{4}", (5, 12): r"\frac{\sqrt{6}-\sqrt{2}}{4}", (1, 8): r"\frac{\sqrt{2+\sqrt{2}}}{2}",
       (3, 8): r"\frac{\sqrt{2-\sqrt{2}}}{2}", (1, 10): r"\frac{\sqrt{10+2\sqrt{5}}}{4}", (3, 10): r"\frac{\sqrt{10-2\sqrt{5}}}{4}", (1, 16): r"\frac{\sqrt{2+\sqrt{2+\sqrt{2}}}}{2}", (1, 24): r"\frac{\sqrt{2+\sqrt{2+\sqrt{3}}}}{2}"}


def ang(x):
    x = F(x)
    return r"\frac{%s\pi}{%d}" % ("" if x.numerator == 1 else x.numerator, x.denominator) if x.denominator > 1 else times(x, r"\pi")


@group
def trig_values():
    (p, n), t = R.choice(list(VAL.items()))
    x = F(p, n)
    wrong = R.choice([v for v in VAL.values() if v != t])
    yield [], r"\cos%s=%s" % (ang(x), t), "真"
    yield [], r"\cos%s=%s" % (ang(x), wrong), "偽"
    yield [], r"\cos%s=-%s" % (ang(1 - x), t), "真"
    yield [], r"\sin%s=%s" % (ang(F(1, 2) - x), t), "真"
    yield [], r"\sin%s=-%s" % (ang(F(1, 2) - x), t), "偽"
    yield [], r"\cos^2%s+\sin^2%s=1" % (ang(x), ang(x)), "真"
    n = R.choice([5, 7, 9, 11, 13, 15])
    # Σ_{k=1}^{(n−1)/2} cos(2kπ/n) = −1/2, ∏ cos(kπ/n) = 2^{−(n−1)/2}, ∏ sin(kπ/n) = n/2^{n−1}, Σ cot², ∏ tan
    s = plus([r"\cos%s" % ang(F(2 * k, n)) for k in range(1, (n + 1) // 2)])
    m = (n - 1) // 2
    yield from pair([], s, r"-\frac{1}{2}", [r"\frac{1}{2}", r"-\frac{1}{3}"])
    yield from pair([], "".join(r"\cos%s" % ang(F(k, n)) for k in range(1, m + 1)), num(F(1, 2 ** m)), [num(F(1, 2 ** m + 1)), num(F(-1, 2 ** m))])
    yield from pair([], "".join(r"\tan%s" % ang(F(k, n)) for k in range(1, m + 1)), r"\sqrt{%d}" % n, [r"\sqrt{%d}" % (n + 1), str(m)])
    yield from pair([], r"\prod_{k=1}^{%d}\sin\frac{k\pi}{%d}" % (n - 1, n), num(F(n, 2 ** (n - 1))), [num(F(n, 2 ** n)), num(F(n + 1, 2 ** (n - 1)))])
    yield from pair([], r"\sum_{k=1}^{%d}\cot^2\frac{k\pi}{%d}" % (m, n), num(F(m * (2 * m - 1), 3)), [num(F(m * (2 * m + 1), 3))])
    yield from pair([], r"\sum_{k=1}^{%d}\frac{1}{\sin^2\frac{k\pi}{%d}}" % (n - 1, n), num(F(n * n - 1, 3)), [num(F(n * n + 1, 3))])
    d = 3 * R.randint(1, 6) + R.choice([0, 1, 2])
    tri = lambda c: r"\sin%s\sin%s\sin%s=%s\sin%s" % (deg(d), deg(60 - d), deg(60 + d), c, deg(3 * d))
    yield [], tri(r"\frac{1}{4}"), "真"
    yield [], tri(r"\frac{1}{2}"), "偽"


def deg(d):
    return ang(F(d, 180))


@group
def arctan_sums():
    """マチンの形: Σ c_k arctan(1/a_k) = pπ/4 を、ガウス整数の積の偏角で"""
    cs = R.choice([((4, 5), (-1, 239)), ((1, 2), (1, 3)), ((2, 3), (1, 7)), ((2, 2), (-1, 7)), ((5, 7), (4, 53), (2, 4443)), ((12, 18), (8, 57), (-5, 239)), ((6, 8), (2, 57), (1, 239)), ((1, 2), (1, 5), (1, 8))])
    t = lambda ps: plus([("-" if c < 0 else "") + (str(abs(c)) if abs(c) != 1 else "") + r"\arctan\frac{1}{%d}" % a for c, a in ps])
    val = lambda ps: sum(c * mp.atan(mp.mpf(1) / a) for c, a in ps)
    k = R.randrange(len(cs))
    off = [(c, a + (j == k)) for j, (c, a) in enumerate(cs)]
    for ps in (cs, off):
        yield [], t(ps) + r"=\frac{\pi}{4}", tf(eq0(val(ps) - mp.pi / 4))
    a, b = R.randint(2, 9), R.randint(2, 9)
    # arctan a + arctan b = π − arctan((a+b)/(ab−1))
    r = num(F(a + b, a * b - 1))
    yield [], r"\arctan %d+\arctan %d=\pi-\arctan %s" % (a, b, r), "真"
    yield [], r"\arctan %d+\arctan %d=\arctan\left(%s\right)" % (a, b, num(F(a + b, 1 - a * b))), "偽"
    x = F(R.randint(1, 8), 9)
    yield [], r"\arcsin %s+\arccos %s=\frac{\pi}{2}" % (num(x), num(x)), "真"
    yield [], r"\arcsin %s+\arccos %s=\frac{\pi}{3}" % (num(x), num(x)), "偽"
    y = F(R.randint(-15, 15), R.choice([4, 5, 6, 7]))
    z = y
    while z > F(1, 2):
        z = z - 2 if z > F(3, 2) else 1 - z
    while z < F(-1, 2):
        z = z + 2 if z < F(-3, 2) else -1 - z
    yield from pair([], r"\arcsin\left(\sin%s\right)" % par(times(y, r"\pi") if y else "0"), times(z, r"\pi"), [times(z + F(1, 7), r"\pi"), times(-z if z else F(1, 2), r"\pi"), times(y, r"\pi")])


def eq0(v):
    return abs(v) < mp.mpf(10) ** -30


@group
def exp_log_equalities():
    a, b = R.randint(2, 12), R.randint(2, 12)
    yield from pair([], r"\ln %d+\ln %d" % (a, b), r"\ln %d" % (a * b), [r"\ln %d" % (a * b + 1), r"\ln %d" % (a + b)])
    k = R.randint(2, 5)
    yield from pair([], r"\frac{\ln %d}{\ln %d}" % (a ** k, a), str(k), [str(k + 1)])
    yield from pair([], r"\log_{%d}%d" % (a ** 2, a ** k), num(F(k, 2)), [num(F(k + 1, 2)), num(F(2, k))])
    yield from pair([], r"e^{%d\ln %d}" % (k, a), str(a ** k), [str(a ** k + 1)])
    c = R.randint(2, 9)
    yield from pair([], r"\operatorname{arsinh}%d" % c, r"\ln\left(%d+\sqrt{%d}\right)" % (c, c * c + 1), [r"\ln\left(%d+\sqrt{%d}\right)" % (c, c * c - 1)])
    yield from pair([], r"\operatorname{artanh}\frac{1}{%d}" % c, r"\frac{1}{2}\ln\frac{%d}{%d}" % (c + 1, c - 1), [r"\ln\frac{%d}{%d}" % (c + 1, c - 1)])
    yield from pair([], r"\cosh\left(\ln %d\right)" % c, num(F(c * c + 1, 2 * c)), [num(F(c * c - 1, 2 * c))])
    # e^{π√163} の類: ほとんど整数
    n, m = R.choice([(163, 262537412640768744), (67, 147197952744), (43, 884736744)])
    yield [], r"e^{\pi\sqrt{%d}}=%d" % (n, m), "偽"
    yield [], r"e^{\pi\sqrt{%d}}<%d" % (n, m), "真"
    yield [], r"e^{\pi\sqrt{%d}}>%d" % (n, m), "偽"
