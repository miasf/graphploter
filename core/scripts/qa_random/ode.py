"""微分方程式: 厳密解の値・正誤の対・特異点の手前と先・時間を逆に・連立・境界値。

値は、mpmath のテイラー展開の解（odefun）か、手で解いた式で出す。閉じた形の主張も、その数値と比べて作る。
"""
from base import *


def solve(f, x0, y0, x):
    """y' = f(x, y)（y は並び）の x での値"""
    x0, x = m(x0), m(x)
    if x == x0:
        return list(y0)
    if x > x0:
        return mp.odefun(f, x0, y0)(x)
    return mp.odefun(lambda t, y: [-v for v in f(-t, y)], -x0, y0)(-x)


NAMES = [("y", "x"), ("u", "t"), ("v", "s"), ("p", "t"), ("h", "x")]


def value_rows(defs, name, at, want, closed=None, wrong=None):
    left = f"{name}({num(at)})"
    yield defs, left, val(want)
    if closed:
        yield from claims(defs, left, closed, wrong)
    yield from between(defs, left, want)


@group
def first_order_linear():
    """y' = ay + b"""
    n, x = R.choice(NAMES)
    a, b, y0, x0, at = small(), small(zero=True), small(), F(R.choice([0, 0, 0, 1, -1])), F(R.choice([-1, 1, 2]), R.choice([1, 2]))
    want = solve(lambda t, y: [a * y[0] + b], x0, [m(y0)], at)[0]
    form = R.choice([f"{n}'", rf"\frac{{d{n}}}{{d{x}}}"])
    defs = [rf"{form}={add(coef(a, n), num(b))},\ {n}({num(x0)})={y0}"]
    c = F(y0) + F(b, a)
    e = "e^{%s}" % num(a * (at - x0))
    if at == x0:
        return
    yield from value_rows(defs, n, at, want, add(coef(c, e), num(-F(b, a))), add(coef(c + 1, e), num(1 - F(b, a))))


@group
def linear_with_forcing():
    n, x = R.choice(NAMES)
    a, y0, at = small(), small(), F(R.choice([-1, 1, 3]), 2)
    g, f = R.choice([(x, lambda t: t), (f"{x}^2", lambda t: t * t), (rf"\sin {x}", mp.sin), (rf"\cos(2{x})", lambda t: mp.cos(2 * t)), (f"e^{{{x}}}", mp.exp), (f"e^{{{coef(a, x)}}}", lambda t: mp.exp(a * t))])
    want = solve(lambda t, y: [a * y[0] + f(t)], F(0), [m(y0)], at)[0]
    form = R.choice([f"{n}'={add(coef(a, n), g)}", f"{add(n + chr(39), coef(-a, n))}={g}"])
    yield from value_rows([rf"{form},\ {n}(0)={y0}"], n, at, want)


@group
def variable_coefficients():
    n, x = R.choice(NAMES)
    k, y0, at = small(), small(), F(R.choice([-1, 1, 3]), 2)
    c, f = R.choice([(coef(k, x), lambda t: k * t), (coef(k, rf"\cos({x})"), lambda t: k * mp.cos(t)), (rf"\frac{{{k}}}{{1+{x}^2}}", lambda t: k / (1 + t * t)), (coef(k, f"{x}^2"), lambda t: k * t * t)])
    want = solve(lambda t, y: [f(t) * y[0]], F(0), [m(y0)], at)[0]
    yield from value_rows([rf"{n}'={c}{n},\ {n}(0)={y0}"], n, at, want)


@group
def logistic():
    n, x = R.choice(NAMES)
    r, K, y0, at = R.randint(1, 3), R.randint(1, 5), F(R.randint(1, 7), R.choice([1, 2])), F(R.choice([-1, 1, 2, 4]), 4)
    if y0 > K:
        at = abs(at)
    want = solve(lambda t, y: [r * y[0] * (1 - y[0] / K)], F(0), [m(y0)], at)[0]
    body = rf"\left(1-\frac{{{n}}}{{{K}}}\right)" if K > 1 else rf"\left(1-{n}\right)"
    defs = [rf"{n}'={coef(r, n)}{body},\ {n}(0)={num(y0)}"]
    e = "e^{%s}" % num(-r * at)
    k = F(K) / y0 - 1
    closed = lambda k: rf"\frac{{{K}}}{{{add('1', coef(k, e))}}}"
    yield from value_rows(defs, n, at, want, closed(k), closed(k + 1))
    yield defs, rf"\lim_{{{x}\to\infty}}{n}({x})", str(K)


@group
def blow_up():
    """y' = k y^2: 解は 1/(1/y0 - k x) まで。先の値は無い"""
    n, x = R.choice(NAMES)
    k, y0 = R.randint(1, 3), F(R.randint(1, 4), R.randint(1, 3))
    end = 1 / (k * y0)
    defs = [rf"{n}'={coef(k, n + '^2')},\ {n}(0)={num(y0)}"]
    for s in (F(1, 2), F(9, 10), F(-3)):
        at = end * s
        yield from pair(defs, f"{n}({num(at)})", 1 / (1 / y0 - k * at))
    for s in (F(1), F(3, 2), F(3)):
        yield defs, f"{n}({num(end * s)})", "無"


@group
def tangent_blow_up():
    n, x = R.choice(NAMES)
    y0 = R.choice([0, 0, 1])
    at = F(R.randint(1, 7), 10) if y0 else F(R.randint(1, 15), 10)
    defs = [rf"{n}'=1+{n}^2,\ {n}(0)={y0}"]
    want = mp.tan(m(at) + mp.atan(y0))
    c = rf"\tan\left({num(at)}{'+' + chr(92) + 'frac{' + chr(92) + 'pi}{4}' if y0 else ''}\right)"
    yield from value_rows(defs, n, at, want, c, c + r"+\frac{1}{100}")
    yield defs, f"{n}(2)", "無"


@group
def singular_coefficient():
    """x = 0 に特異点のある x y' + a y = b x^c（x > 0 の側だけ）"""
    n = R.choice("yuh")
    a, b, c, y1, at = R.randint(1, 3), small(), R.randint(0, 2), small(), R.choice([F(1, 2), F(2), F(3)])
    A = F(b, a + c)
    want = A * at**c + (y1 - A) / at**a
    defs = [rf"x{n}'+{coef(a, n)}={num(b) if c == 0 else coef(b, 'x' if c == 1 else 'x^2')},\ {n}(1)={y1}"]
    yield from pair(defs, f"{n}({num(at)})", want)
    if y1 != A:
        yield defs, f"{n}(-1)", "無"


@group
def separable_nonlinear():
    n, x = R.choice(NAMES)
    at = F(R.choice([1, 2, 3]), 4)
    y0 = R.randint(1, 3)
    rhs, f, y0 = R.choice([
        (f"-{x}{n}^2", lambda t, y: -t * y * y, y0), (f"e^{{-{n}}}", lambda t, y: mp.exp(-y), 0), (rf"\frac{{{x}}}{{{n}}}", lambda t, y: t / y, y0),
        (rf"\cos({x})\cos^2({n})", lambda t, y: mp.cos(t) * mp.cos(y) ** 2, 0), (rf"{n}-{n}^3", lambda t, y: y - y**3, F(1, 2)), (rf"{x}+{n}^2", lambda t, y: t + y * y, 0),
        (rf"\sin({x}{n})", lambda t, y: mp.sin(t * y), y0), (rf"\sqrt{{{n}}}", lambda t, y: mp.sqrt(y), y0), (rf"{n}\ln({n})", lambda t, y: y * mp.log(y), R.randint(2, 3))])
    want = solve(lambda t, y: [f(t, y[0])], F(0), [m(y0)], at)[0]
    yield from value_rows([rf"{n}'={rhs},\ {n}(0)={num(y0)}"], n, at, want)


@group
def second_order():
    """y'' + b y' + c y = g: 根が実数・重根・複素数、共鳴も"""
    n, x = R.choice(NAMES)
    b, c, y0, v0 = small(zero=True), small(zero=True), small(zero=True), small()
    g, f = R.choice([("0", lambda t: 0)] * 3 + [(x, lambda t: t), (rf"\sin({x})", mp.sin), (f"e^{{{x}}}", mp.exp), (f"e^{{-{x}}}", lambda t: mp.exp(-t)), ("2", lambda t: 2)])
    at = F(R.choice([-1, 1, 2, 3]), R.choice([1, 2]))
    want = solve(lambda t, y: [y[1], f(t) - b * y[1] - c * y[0]], F(0), [m(y0), m(v0)], at)
    defs = [rf"{add(n + chr(39) * 2, coef(b, n + chr(39)), coef(c, n))}={g},\ {n}(0)={y0},\ {n}'(0)={v0}"]
    yield from value_rows(defs, n, at, want[0])
    yield defs, f"{n}'({num(at)})", val(want[1])


@group
def conditions_in_rows():
    """条件を別の行に"""
    n, x = R.choice(NAMES)
    w, y0, v0 = R.randint(1, 3), small(), small()
    defs = [f"{n}''=-{coef(w * w, n)}", f"{n}(0)={y0}", f"{n}'(0)={v0}"]
    yield defs, rf"{n}(\frac{{\pi}}{{{2 * w}}})", val(F(v0, w))
    yield defs, rf"{n}(\pi)", val(y0 * (-1) ** w)
    yield defs, rf"{n}(\pi)={y0 * (-1) ** w}", "真"
    yield defs, rf"{n}(\pi)={-y0 * (-1) ** w}", "偽"


@group
def euler_type():
    n = R.choice("yuh")
    r, s, y1, v1 = small(), small(), small(zero=True), small()
    at = F(R.choice([2, 3, 4]))
    b, c = 1 - r - s, r * s
    want = solve(lambda t, y: [y[1], (-b * t * y[1] - c * y[0]) / t**2], F(1), [m(y1), m(v1)], at)[0]
    left = add(f"x^2{n}''", coef(b, f"x{n}'"), coef(c, n))
    defs = [rf"{left}=0,\ {n}(1)={y1},\ {n}'(1)={v1}"]
    if r != s:
        q = (F(v1 - s * y1, r - s)) * at**r + (F(v1 - r * y1, s - r)) * at**s
        assert abs(m(q) - want) < 1e-12 * (1 + abs(want)), (q, want)
        yield from pair(defs, f"{n}({num(at)})", q)
    else:
        yield from value_rows(defs, n, at, want)


@group
def third_and_fourth_order():
    n, x = R.choice(NAMES)
    k = R.choice([3, 4])
    cs = [small(-2, 2, True) for _ in range(k)]
    y0 = [small(-2, 2, True) for _ in range(k)]
    at = F(R.choice([1, 2]), 2)
    want = solve(lambda t, y: list(y[1:]) + [-sum(c * v for c, v in zip(cs, y))], F(0), [m(v) for v in y0], at)[0]
    d = lambda j: n + "'" * j
    left = add(d(k), *[coef(cs[j], d(j)) for j in reversed(range(k))])
    yield from value_rows([rf"{left}=0,\ " + r",\ ".join(f"{d(j)}(0)={v}" for j, v in enumerate(y0))], n, at, want)


@group
def linear_systems():
    n1, n2 = R.choice(["xy", "uv", "pq"])
    A = [[small(-2, 2, True) for _ in range(2)] for _ in range(2)]
    y0 = [small(), small(zero=True)]
    at = F(R.choice([-1, 1, 2]), 2)
    want = solve(lambda t, y: [A[0][0] * y[0] + A[0][1] * y[1], A[1][0] * y[0] + A[1][1] * y[1]], F(0), [m(v) for v in y0], at)
    rhs = [add(*[coef(a, v) for a, v in zip(r, (n1, n2))]) for r in A]
    one = rf"{n1}'={rhs[0]},\ {n2}'={rhs[1]},\ {n1}(0)={y0[0]},\ {n2}(0)={y0[1]}"
    two = [f"{n1}'={rhs[0]}", f"{n2}'={rhs[1]}", f"{n1}(0)={y0[0]}", f"{n2}(0)={y0[1]}"]
    defs = [one] if R.random() < 0.7 else two
    yield from value_rows(defs, n1, at, want[0])
    yield from value_rows(defs, n2, at, want[1])


@group
def nonlinear_systems():
    at = F(R.choice([1, 2, 3]), 2)
    rows, f, y0, names = R.choice([
        (r"x'=x-xy,\ y'=xy-y", lambda t, y: [y[0] - y[0] * y[1], y[0] * y[1] - y[1]], (2, 1), "xy"),
        (r"q'=p,\ p'=-\sin(q)", lambda t, y: [y[1], -mp.sin(y[0])], (1, 0), "qp"),
        (r"S'=-SI,\ I'=SI-I", lambda t, y: [-y[0] * y[1], y[0] * y[1] - y[1]], (2, 1), "SI"),
        (r"x'=y,\ y'=(1-x^2)y-x", lambda t, y: [y[1], (1 - y[0] ** 2) * y[1] - y[0]], (1, 1), "xy"),
        (r"u'=v^2,\ v'=-uv", lambda t, y: [y[1] ** 2, -y[0] * y[1]], (0, 1), "uv")])
    y0 = [v + R.choice([0, 0, 1]) for v in y0]
    want = solve(f, F(0), [m(v) for v in y0], at)
    defs = [rows + "".join(rf",\ {n}(0)={v}" for n, v in zip(names, y0))]
    for n, w in zip(names, want):
        yield from value_rows(defs, n, at, w)


@group
def boundary_values():
    """y'' = -w^2 y + g の両端の値"""
    n = R.choice("yuh")
    k, a, b = R.randrange(3), small(zero=True), small()
    if k == 0:  # y'' = c, y(0)=a, y(1)=b
        c, at = small(), F(R.randint(1, 3), 4)
        q = F(c, 2) * at * at + (b - a - F(c, 2)) * at + a
        yield from pair([rf"{n}''={c},\ {n}(0)={a},\ {n}(1)={b}"], f"{n}({num(at)})", q)
    elif k == 1:  # y'' + y = 0, y(0)=a, y(pi/2)=b
        defs = [rf"{n}''+{n}=0,\ {n}(0)={a},\ {n}(\frac{{\pi}}{{2}})={b}"]
        yield defs, f"{n}(1)", val(a * mp.cos(1) + b * mp.sin(1))
        yield from claims(defs, rf"{n}(\pi)", -a, 1 - a)
    else:  # y'' = y, y(0)=a, y(1)=b
        yield from value_rows([rf"{n}''={n},\ {n}(0)={a},\ {n}(1)={b}"], n, F(1, 2), (a + b) * mp.sinh(m(F(1, 2))) / mp.sinh(1))


@group
def solution_claims():
    """関数の行が方程式を満たすか（どの x でも）"""
    f, x = R.choice([("f", "x"), ("g", "t"), ("h", "s")])
    a, b, c = small(), small(), small()
    d2, d1, d0 = f"{f}''({x})", f"{f}'({x})", f"{f}({x})"
    body, claim, wrong = R.choice([
        (coef(c, "e^{%s}" % coef(a, x)), f"{d1}={coef(a, d0)}", f"{d1}={coef(a + 1 or 2, d0)}"),
        (rf"{coef(b, rf'{chr(92)}cos(2{x})')}+\sin(2{x})", f"{d2}+4{d0}=0", f"{d2}+2{d0}=0"),
        (rf"({add(num(b), coef(c, x))})e^{{{coef(a, x)}}}", f"{add(d2, coef(-2 * a, d1), coef(a * a, d0))}=0", f"{add(d2, coef(-2 * a, d1), coef(a * a + 1, d0))}=0"),
        (rf"\frac{{1}}{{1+{x}^2}}", f"{d1}=-2{x}{d0}^2", f"{d1}=-{x}{d0}^2"),
        (rf"e^{{-{x}}}\sin({x})", f"{d2}+2{d1}+2{d0}=0", f"{d2}+2{d1}+{d0}=0")])
    yield [f"{d0}={body}"], claim, "真"
    yield [f"{d0}={body}"], wrong, "偽"


@group
def integrals_of_solutions():
    n, x = R.choice([("u", "t"), ("p", "t"), ("h", "x"), ("y", "x")])
    a, y0 = small(), small()
    defs = [rf"{n}'={coef(a, n)},\ {n}(0)={y0}"]
    yield defs, rf"\int_0^1{n}({x})\,d{x}", val(y0 * (mp.exp(a) - 1) / a)
    if a < 0:
        yield defs, rf"\lim_{{{x}\to\infty}}{n}({x})", "0"
        yield defs, rf"\lim_{{{x}\to\infty}}{n}({x})=1", "偽"
        yield defs, rf"\int_0^{{\infty}}{n}({x})\,d{x}", val(F(y0, -a))


@group
def slider_equations():
    n, x = R.choice(NAMES)
    k, y0 = small(), small()
    defs = [f"$k={k}", rf"{n}'=k{n},\ {n}(0)={y0}"]
    yield defs, f"{n}(1)", val(y0 * mp.exp(k))
    yield from claims(defs, f"{n}(1)", coef(y0, "e^k"), coef(y0, "e^{-k}"))
    yield defs, f"{n}(2)={n}(1)^2", tf(y0 == 1)
    yield from claims(defs, f"{n}'(0)", k * y0, k * y0 + 1)
