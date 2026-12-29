"""検算（微分・ベクトル解析・微分形式・外積代数）の行を、決まりから大量に作り、答えを別の方法（sympy の式の計算・自分で書いた
外積と符号の総当たり・分数の計算）で出す。

    python3 gen.py 種 1組の数 [組の名前…] > 表.tsv

出力: 組 <TAB> 期待 <TAB> LaTeX の行（`;;` 区切り。最後が調べる行、`$n=4` はスライダー）
期待: 真・偽／数／無（値が無い）
間違えた主張は、正しい答えを少し崩したもの。崩したものが本当に違うことも、sympy で確かめてから出す
"""
import itertools
import random
import sys
from fractions import Fraction as F

import sympy as sp

import more
import written
from algebra import Clifford, Form, wedge

R = random.Random()
GROUPS = {}
x, y, z, t, u, v, r, s = sp.symbols("x y z t u v r s", real=True)
th, ph = sp.symbols("theta varphi", real=True)


def group(f):
    GROUPS[f.__name__] = f
    return f


def L(e):
    return sp.latex(sp.sympify(e), ln_notation=True, order="lex").replace(r"\, ", " ")


def tf(v):
    return "真" if v else "偽"


def num(e):
    """答えの数（小数 17 桁か分数）"""
    e = sp.nsimplify(e) if isinstance(e, (int, F)) else sp.sympify(e)
    return str(e) if e.is_Rational else repr(float(sp.N(e, 25)))


def same(a, b):
    d = sp.simplify(sp.expand(sp.sympify(a) - sp.sympify(b)))
    return d == 0


def nz(lo=-4, hi=4):
    return R.choice([k for k in range(lo, hi + 1) if k])


def poly(vs, deg=3, terms=3):
    e = 0
    while not e.free_symbols if isinstance(e, sp.Basic) else True:
        e = sum(nz() * sp.prod([w ** R.randint(0, 2) for w in vs]) for _ in range(terms))
        e = sp.sympify(e)
        if e.free_symbols and sp.Poly(e, *vs).total_degree() > deg + 1:
            e = sp.sympify(0)
    return sp.expand(e)


def smooth(w):
    """1 変数のなめらかな関数"""
    a, b, n = nz(-3, 3), nz(-3, 3), R.randint(2, 4)
    return R.choice([
        lambda: w ** n * sp.exp(a * w), lambda: sp.sin(a * w) * sp.exp(w), lambda: sp.cos(w ** 2 + b), lambda: sp.ln(w ** 2 + abs(a)),
        lambda: w * sp.sin(b * w), lambda: sp.sqrt(w ** 2 + abs(b)), lambda: sp.atan(a * w), lambda: (a * w + b) ** n, lambda: w / (w ** 2 + abs(a)),
        lambda: sp.exp(-w ** 2 / 2), lambda: sp.sin(w) ** n, lambda: sp.sinh(w) + a * w ** 2, lambda: (w ** 2 + a) / (w ** 2 + 1), lambda: sp.exp(sp.sin(w)),
        lambda: a * w ** 3 + b * w ** 2 + n * w,
    ])()


def smooth2(vs=(x, y)):
    a, b = nz(-3, 3), nz(-3, 3)
    p, q = vs[0], vs[-1]
    return R.choice([
        lambda: poly(vs), lambda: p ** 2 * sp.exp(a * q), lambda: sp.sin(a * p + b * q), lambda: sp.ln(p ** 2 + q ** 2 + abs(a)), lambda: p * q * sp.cos(q),
        lambda: sp.exp(p * q), lambda: p / (q ** 2 + abs(a)), lambda: p ** 3 * q + b * q ** 2, lambda: sp.atan(p * q),
    ])()


def bend(e, vs):
    """式を少しだけ崩す（変わったことを確かめる）"""
    e = sp.sympify(e)
    while True:
        k = R.randrange(4)
        terms = list(sp.Add.make_args(sp.expand(e)))
        if k == 0:
            g = e + R.choice([1, -1])
        elif k == 1 and len(terms) > 1:
            i = R.randrange(len(terms))
            g = sum(terms[:i] + terms[i + 1:]) - terms[i]
        elif k == 2:
            g = 2 * e
        else:
            g = e + nz(-2, 2) * R.choice(list(vs))
        if not same(g, e):
            return g


def vec(c):
    return r"\left(" + ",".join(L(k) for k in c) + r"\right)"


def args(p):
    return "(" + ",".join(L(k) for k in p) + ")"


def pt(n, lo=-2, hi=2):
    return [R.randint(lo, hi) for _ in range(n)]


def at(e, vs, p):
    return sp.simplify(sp.sympify(e).subs(dict(zip(vs, p)), simultaneous=True))


# ---- 1 変数の微分 ----
@group
def values_1d():
    f, a = smooth(x), R.randint(-2, 2)
    n = R.randint(1, 4)
    n_ = R.choice(["f", "g", "h", "p"])
    d = at(sp.diff(f, x, n), [x], [a])
    if not d.is_finite:
        return
    head = {1: f"{n_}'({a})", 2: f"{n_}''({a})"}.get(n, rf"{n_}^{{({n})}}({a})")
    rows = [f"{n_}(x)={L(f)}"]
    yield rows, head, num(d)
    yield rows, rf"\left.\frac{{d{'^{%d}' % n if n > 1 else ''}}}{{dx{'^{%d}' % n if n > 1 else ''}}}{n_}(x)\right|_{{x={a}}}", num(d)
    k = "" if n == 1 else "^{%d}" % n
    yield [], rf"\left.\frac{{d{k}}}{{dx{k}}}\left({L(f)}\right)\right|_{{x={a}}}", num(d)


@group
def identities_1d():
    f, n = smooth(x), R.randint(1, 3)
    d = sp.simplify(sp.diff(f, x, n))
    k = "" if n == 1 else "^{%d}" % n
    yield [], rf"\frac{{d{k}}}{{dx{k}}}\left({L(f)}\right)={L(d)}", "真"
    yield [], rf"\frac{{d{k}}}{{dx{k}}}\left({L(f)}\right)={L(bend(d, [x]))}", "偽"
    yield [f"f(x)={L(f)}"], "f" + ("'" * n) + f"(x)={L(d)}", "真"
    yield [f"f(x)={L(f)}"], "f" + ("'" * n) + f"(x)={L(bend(d, [x]))}", "偽"


@group
def compositions():
    f, g, a = smooth(x), smooth(x), R.randint(-1, 2)
    d = sp.N(at(sp.diff(f.subs(x, g), x), [x], [a]), 25)
    rows = [f"f(x)={L(f)}", f"g(x)={L(g)}"]
    if abs(d) > 1e8 or not d.is_real:
        return
    yield rows, rf"(f\circ g)'({a})", num(d)
    yield rows, rf"f'(g({a}))g'({a})", num(d)
    yield rows, rf"\left.\frac{{d}}{{dx}}f(g(x))\right|_{{x={a}}}", num(d)
    yield rows, r"(f\circ g)'(x)=f'(g(x))g'(x)", "真"
    yield rows, r"(f\circ g)'(x)=f'(x)g'(x)", tf(same(sp.diff(f.subs(x, g), x), sp.diff(f, x) * sp.diff(g, x)))
    yield rows, r"(fg)'(x)=f'(x)g(x)+f(x)g'(x)", "真"
    yield rows, r"(fg)''(x)=f''(x)g(x)+f(x)g''(x)", tf(same(sp.diff(f, x) * sp.diff(g, x), 0))
    p2 = at(sp.diff(f.subs(x, g), x, 2), [x], [a])
    yield rows, rf"(f\circ g)''({a})", num(p2)


@group
def inverses():
    a = R.randint(0, 2)
    f = R.choice([x ** 3 + abs(nz()) * x, x ** 5 + 2 * x + nz(), sp.exp(x) + abs(nz()) * x, 2 * x + sp.sin(x), sp.sinh(x) + x])
    b = f.subs(x, a)
    d1, d2 = sp.diff(f, x), sp.diff(f, x, 2)
    if not b.is_Integer:
        return
    rows = [f"f(x)={L(f)}"]
    yield rows, rf"(f^{{-1}})'({L(b)})", num(at(1 / d1, [x], [a]))
    yield rows, rf"\frac{{1}}{{f'(f^{{-1}}({L(b)}))}}", num(at(1 / d1, [x], [a]))
    yield rows, rf"(f^{{-1}})''({L(b)})", num(at(-d2 / d1 ** 3, [x], [a]))
    yield rows + ["g(x)=f^{-1}(x)"], rf"g'({L(b)})", num(at(1 / d1, [x], [a]))


@group
def implicits():
    a, b = nz(-2, 2), nz(-2, 2)
    e = x ** R.randint(2, 3) + nz(-2, 2) * x * y + y ** R.randint(2, 3)
    c = e.subs({x: a, y: b})
    fx, fy = sp.diff(e, x), sp.diff(e, y)
    if at(fy, [x, y], [a, b]) == 0:
        return
    d = at(-fx / fy, [x, y], [a, b])
    Y = -fx / fy
    dd = at(sp.diff(Y, x) + sp.diff(Y, y) * Y, [x, y], [a, b])
    yield [f"F(x,y)={L(e - c)}"], rf"-\frac{{F_x({a},{b})}}{{F_y({a},{b})}}", num(d)
    yield [f"{L(e)}={c}"], rf"\left.\frac{{dy}}{{dx}}\right|_{{({a},{b})}}", num(d)
    yield [f"{L(e)}={c}"], rf"\left.\frac{{d^2y}}{{dx^2}}\right|_{{({a},{b})}}", num(dd)


@group
def parametrics():
    X = R.choice([t ** 2 + t, sp.cos(t) + 2 * t, t ** 3 + 2 * t, sp.exp(t), 3 * sp.sin(t) + 4 * t])
    Y = R.choice([t ** 3 - t, sp.sin(t), t ** 2 * sp.exp(t), sp.cosh(t), 2 * t ** 2 - 1])
    a = R.randint(0, 2)
    d1 = sp.diff(Y, t) / sp.diff(X, t)
    d2 = sp.diff(d1, t) / sp.diff(X, t)
    rows = [f"x(t)={L(X)}", f"y(t)={L(Y)}"]
    yield rows, rf"\left.\frac{{dy}}{{dx}}\right|_{{t={a}}}", num(at(d1, [t], [a]))
    yield rows, rf"\frac{{y'({a})}}{{x'({a})}}", num(at(d1, [t], [a]))
    yield rows, rf"\left.\frac{{d^2y}}{{dx^2}}\right|_{{t={a}}}", num(at(d2, [t], [a]))
    yield rows, rf"\frac{{x'({a})y''({a})-x''({a})y'({a})}}{{x'({a})^3}}", num(at(d2, [t], [a]))
    g = [f"\\gamma(t)={vec([X, Y])}"]
    k = sp.Abs(sp.diff(X, t) * sp.diff(Y, t, 2) - sp.diff(X, t, 2) * sp.diff(Y, t)) / (sp.diff(X, t) ** 2 + sp.diff(Y, t) ** 2) ** sp.Rational(3, 2)
    yield g, rf"\frac{{\left|\det(\gamma'({a}),\gamma''({a}))\right|}}{{\left|\gamma'({a})\right|^3}}", num(at(k, [t], [a]))
    yield g, rf"\left|\gamma'({a})\right|", num(at(sp.sqrt(sp.diff(X, t) ** 2 + sp.diff(Y, t) ** 2), [t], [a]))


@group
def differentials_rules():
    f, a = smooth(x), R.randint(-1, 1)
    n = R.randint(3, 6)
    F0 = sp.Function("f")
    d = at(sp.diff(x ** 2 * f, x, n), [x], [a])
    yield [f"f(x)={L(f)}", "g(x)=x^2f(x)"], rf"g^{{({n})}}({a})", num(d)
    rows = [f"f(x)={L(f)}"]
    yield rows, r"\frac{d}{dx}\frac{f(x)}{x^2+1}=\frac{f'(x)(x^2+1)-2xf(x)}{(x^2+1)^2}", "真"
    yield rows, r"\frac{d}{dx}\frac{f(x)}{x^2+1}=\frac{f'(x)(x^2+1)+2xf(x)}{(x^2+1)^2}", "偽"
    yield rows, r"\frac{d}{dx}\int_0^{x^2}f(t)\,dt=2xf(x^2)", "真"
    yield rows, r"\frac{d}{dx}\int_0^{x^2}f(t)\,dt=f(x^2)", "偽"
    k = nz(-3, 3)
    yield rows, rf"\frac{{d}}{{dx}}f({L(k * x)})={k if abs(k) != 1 else '' if k == 1 else '-'}f'({L(k * x)})", "真"
    yield rows, rf"\frac{{d}}{{dx}}f({L(k * x)})=f'({L(k * x)})", tf(k == 1 or same(sp.diff(f, x).subs(x, k * x) * (k - 1), 0))


@group
def logarithmic():
    g, a = R.choice([x, x + 1, x ** 2 + 1, sp.sin(x) + 2]), R.randint(1, 2)
    h = R.choice([x, x ** 2, sp.sin(x), 2 * x + 1])
    f = g ** h
    d = at(sp.diff(f, x), [x], [a])
    yield [f"f(x)={L(f)}"], rf"f'({a})", num(d)
    yield [f"f(x)={L(f)}"], rf"\frac{{f'({a})}}{{f({a})}}", num(at(sp.diff(f, x) / f, [x], [a]))
    yield [], rf"\left.\frac{{d}}{{dx}}\ln\left({L(f)}\right)\right|_{{x={a}}}", num(at(sp.diff(f, x) / f, [x], [a]))


# ---- 偏微分 ----
def subs_(vs):
    return "".join(L(w) for w in vs)


@group
def partial_values():
    vs = R.choice([(x, y), (x, y, z)])
    f, p = smooth2(vs), pt(len(vs))
    if len(vs) == 3:
        f = f + nz() * x * y * z ** 2
    o = [R.choice(vs) for _ in range(R.randint(1, 3))]
    d = at(sp.diff(f, *o), vs, p)
    n = R.choice("fgu") if len(vs) == 2 else "f"
    rows = [f"{n}({','.join(map(L, vs))})={L(f)}"]
    yield rows, f"{n}_{{{subs_(o)}}}{args(p)}", num(d)
    k = "" if len(o) == 1 else "^{%d}" % len(o)
    low = "".join(rf"\partial {L(w)}" + ("" if c == 1 else "^{%d}" % c) for w, c in ((w, o.count(w)) for w in dict.fromkeys(reversed(o))))
    yield rows, rf"\frac{{\partial{k} {n}}}{{{low}}}{args(p)}", num(d)
    yield rows, rf"\left.\frac{{\partial{k}}}{{{low}}}{n}({','.join(map(L, vs))})\right|_{{({','.join(map(L, vs))})={args(p)}}}", num(d)


@group
def partial_identities():
    f = smooth2()
    fx, fy = sp.diff(f, x), sp.diff(f, y)
    rows = [f"f(x,y)={L(f)}"]
    yield rows, r"\frac{\partial^2 f}{\partial x\partial y}=\frac{\partial^2 f}{\partial y\partial x}", "真"
    yield rows, r"\frac{\partial^2 f}{\partial x^2}=\frac{\partial^2 f}{\partial y^2}", tf(same(sp.diff(fx, x), sp.diff(fy, y)))
    d = sp.simplify(sp.diff(fx, y))
    yield rows, rf"f_{{xy}}(x,y)={L(d)}", "真"
    yield rows, rf"f_{{xy}}(x,y)={L(bend(d, [x, y]))}", "偽"
    n = R.randint(2, 4)
    h = sum(nz() * x ** k * y ** (n - k) for k in R.sample(range(n + 1), 2))
    yield [f"f(x,y)={L(h)}"], rf"x\frac{{\partial f}}{{\partial x}}+y\frac{{\partial f}}{{\partial y}}={n}f", "真"
    yield [f"f(x,y)={L(h)}"], rf"x\frac{{\partial f}}{{\partial x}}+y\frac{{\partial f}}{{\partial y}}={n + 1}f", "偽"
    yield [f"f(x,y)={L(h)}"], rf"x^2f_{{xx}}+2xyf_{{xy}}+y^2f_{{yy}}={n * (n - 1)}f", "真"
    yield [f"f(x,y)={L(h)}"], rf"x^2f_{{xx}}+xyf_{{xy}}+y^2f_{{yy}}={n * (n - 1)}f", tf(same(x * y * sp.diff(h, x, y), 0))


@group
def partial_equations():
    c, k = R.randint(1, 3), R.randint(1, 3)
    w = sp.exp(-c * k ** 2 * t) * sp.sin(k * x)
    yield [f"u(x,t)={L(w)}"], rf"u_t={L(c) if c > 1 else ''}u_{{xx}}", "真"
    yield [f"u(x,t)={L(w)}"], rf"\frac{{\partial u}}{{\partial t}}={c + 1}\frac{{\partial^2u}}{{\partial x^2}}", "偽"
    q = sp.sin(k * (x - c * t)) + (x + c * t) ** 2
    yield [f"u(x,t)={L(q)}"], rf"u_{{tt}}={c * c if c > 1 else ''}u_{{xx}}", "真"
    yield [f"u(x,t)={L(q)}"], rf"u_{{tt}}={c * c + 1}u_{{xx}}", "偽"
    n = R.randint(2, 4)
    h = sp.expand(sp.re(sp.expand((x + sp.I * y) ** n)))
    yield [f"u(x,y)={L(h)}"], r"u_{xx}+u_{yy}=0", "真"
    yield [f"u(x,y)={L(h + x ** 2 * y)}"], r"u_{xx}+u_{yy}=0", "偽"
    yield [f"u(x,y)={L(h)}"], r"\Delta u=0", "真"
    yield [f"u(x,y)={L(h + x ** 2)}"], r"\nabla^2u=0", "偽"


@group
def chains():
    f = smooth2()
    X, Y = R.choice([t ** 2, sp.cos(t), 2 * t + 1]), R.choice([t ** 3, sp.sin(t), 1 - t])
    a = R.randint(0, 2)
    d = at(sp.diff(f.subs({x: X, y: Y}, simultaneous=True), t), [t], [a])
    rows = [f"f(x,y)={L(f)}", f"g(t)=f({L(X)},{L(Y)})"]
    yield rows, f"g'({a})", num(d)
    P, Q = at(X, [t], [a]), at(Y, [t], [a])
    if P.is_Integer and Q.is_Integer:
        yield rows[:1], rf"f_x({P},{Q})\cdot({L(at(sp.diff(X, t), [t], [a]))})+f_y({P},{Q})\cdot({L(at(sp.diff(Y, t), [t], [a]))})", num(d)
    # 極座標に移した偏微分
    g = f.subs({x: r * sp.cos(th), y: r * sp.sin(th)}, simultaneous=True)
    q = at(sp.diff(g, r), [r, th], [2, sp.pi / 2])
    yield [f"f(x,y)={L(f)}", r"h(r,\theta)=f(r\cos\theta,r\sin\theta)"], r"h_r(2,\frac{\pi}{2})", num(q)
    q = at(sp.diff(g, th), [r, th], [2, sp.pi / 2])
    yield [f"f(x,y)={L(f)}", r"h(r,\theta)=f(r\cos\theta,r\sin\theta)"], r"\frac{\partial h}{\partial\theta}(2,\frac{\pi}{2})", num(q)


@group
def jacobians():
    U, V, p = poly([x, y], 2, 2), smooth2(), pt(2)
    J = sp.Matrix([U, V]).jacobian([x, y])
    rows = [f"F(x,y)={vec([U, V])}"]
    d = at(J.det(), [x, y], p)
    yield rows, rf"\det DF{args(p)}", num(d)
    yield rows, rf"\det J_F{args(p)}", num(d)
    yield [f"u(x,y)={L(U)}", f"v(x,y)={L(V)}"], rf"\frac{{\partial(u,v)}}{{\partial(x,y)}}{args(p)}", num(d)
    M = J.subs(dict(zip([x, y], p)))
    m = lambda A: r"\begin{pmatrix}" + r"\\".join("&".join(L(A[i, j]) for j in range(A.cols)) for i in range(A.rows)) + r"\end{pmatrix}"
    yield rows, rf"DF{args(p)}={m(M)}", "真"
    yield rows, rf"DF{args(p)}={m(M.T)}", tf(M == M.T)
    yield rows, rf"\operatorname{{tr}}DF{args(p)}", num(M.trace())


# ---- ベクトル解析 ----
def field(vs=(x, y, z)):
    return [poly(R.sample(list(vs), 2), 3, 2) if R.random() < 0.7 else smooth2(R.sample(list(vs), 2)) for _ in vs]


def grad(f, vs=(x, y, z)):
    return [sp.diff(f, w) for w in vs]


def div(A, vs=(x, y, z)):
    return sum(sp.diff(a, w) for a, w in zip(A, vs))


def rot(A):
    return [sp.diff(A[2], y) - sp.diff(A[1], z), sp.diff(A[0], z) - sp.diff(A[2], x), sp.diff(A[1], x) - sp.diff(A[0], y)]


def cross(a, b):
    return [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]]


def bendv(c, vs):
    c = list(c)
    i = R.randrange(len(c))
    c[i] = bend(c[i], vs)
    return c


@group
def gradients():
    vs = R.choice([(x, y), (x, y, z)])
    f, p = poly(vs) + smooth2(vs), pt(len(vs))
    g = [at(k, vs, p) for k in grad(f, vs)]
    V = ",".join(map(L, vs))
    rows = [f"f({V})={L(f)}"]
    G = grad(f, vs)
    yield rows, rf"\nabla f={vec(G)}", "真"
    yield rows, rf"\nabla f={vec(bendv(G, vs))}", "偽"
    yield rows, rf"\operatorname{{grad}}f({V})={vec(G)}", "真"
    yield rows, rf"\left|\nabla f{args(p)}\right|", num(sp.sqrt(sum(k ** 2 for k in g)))
    w = pt(len(vs))
    if any(w):
        yield rows, rf"\nabla f{args(p)}\cdot{vec(w)}", num(sum(a * b for a, b in zip(g, w)))
    if all(k.is_Rational for k in g):
        yield rows, rf"\nabla f{args(p)}={vec(g)}", "真"
        yield rows, rf"\nabla f{args(p)}={vec(bendv(g, [sp.Integer(1)]))}", "偽"


@group
def divergences():
    A, p = field(), pt(3)
    n = R.choice(["F", "A", "V"])
    rows = [f"{n}(x,y,z)={vec(A)}"]
    d = sp.simplify(div(A))
    yield rows, rf"\nabla\cdot {n}={L(d)}", "真"
    yield rows, rf"\operatorname{{div}}{n}={L(bend(d, [x, y, z]))}", "偽"
    yield rows, rf"(\nabla\cdot {n}){args(p)}", num(at(d, [x, y, z], p))
    yield rows, rf"\operatorname{{div}}{n}{args(p)}", num(at(d, [x, y, z], p))
    B = field((x, y))
    e = sp.simplify(div(B, (x, y)))
    yield [f"{n}(x,y)={vec(B)}"], rf"\operatorname{{div}}{n}{args(p[:2])}", num(at(e, [x, y], p[:2]))


@group
def rotations():
    A, p = field(), pt(3)
    n = R.choice(["F", "A", "V"])
    rows = [f"{n}(x,y,z)={vec(A)}"]
    c = [sp.simplify(k) for k in rot(A)]
    q = [at(k, [x, y, z], p) for k in c]
    yield rows, rf"\nabla\times {n}={vec(c)}", "真"
    yield rows, rf"\operatorname{{rot}}{n}={vec(bendv(c, [x, y, z]))}", "偽"
    yield rows, rf"\operatorname{{curl}}{n}={vec(c)}", "真"
    yield rows, rf"\left|(\nabla\times {n}){args(p)}\right|", num(sp.sqrt(sum(k ** 2 for k in q)))
    yield rows, rf"\left|\operatorname{{rot}}{n}{args(p)}\right|", num(sp.sqrt(sum(k ** 2 for k in q)))
    if all(k.is_Rational for k in q):
        yield rows, rf"(\nabla\times {n}){args(p)}={vec(q)}", "真"
        yield rows, rf"\operatorname{{rot}}{n}{args(p)}={vec(bendv(q, [sp.Integer(1)]))}", "偽"


@group
def vector_identities():
    A, B, f, g = field(), field(), poly([x, y, z]), poly([x, y, z], 2, 2)
    rows = [f"F(x,y,z)={vec(A)}", f"G(x,y,z)={vec(B)}", f"f(x,y,z)={L(f)}", f"g(x,y,z)={L(g)}"]
    dA, dB, rA, rB = div(A), div(B), rot(A), rot(B)
    dot = lambda a, b: sum(i * j for i, j in zip(a, b))
    conv = lambda a, b: [dot(a, grad(k)) for k in b]
    zero = lambda c: all(same(k, 0) for k in c)
    diff_ = lambda a, b: [i - j for i, j in zip(a, b)]
    yield rows, r"\nabla\cdot(\nabla\times F)=0", "真"
    yield rows, r"\nabla\times(\nabla f)=0", "真"
    yield rows, r"\operatorname{rot}\operatorname{grad}f=0", "真"
    yield rows, r"\nabla\times(\nabla\times F)=0", tf(zero(rot(rA)))
    yield rows, r"\nabla\cdot(fF)=\nabla f\cdot F+f\nabla\cdot F", "真"
    yield rows, r"\nabla\cdot(fF)=f\nabla\cdot F", tf(same(dot(grad(f), A), 0))
    yield rows, r"\nabla\times(fF)=\nabla f\times F+f\nabla\times F", "真"
    yield rows, r"\nabla\times(fF)=f\nabla\times F-\nabla f\times F", tf(zero(cross(grad(f), A)))
    yield rows, r"\nabla\cdot(F\times G)=G\cdot(\nabla\times F)-F\cdot(\nabla\times G)", "真"
    yield rows, r"\nabla\cdot(F\times G)=F\cdot(\nabla\times G)-G\cdot(\nabla\times F)", tf(same(dot(B, rA), dot(A, rB)))
    yield rows, r"\nabla\times(\nabla\times F)=\nabla(\nabla\cdot F)-\Delta F", "真"
    yield rows, r"\nabla\times(\nabla\times F)=\nabla(\nabla\cdot F)+\Delta F", tf(zero([div(grad(k)) for k in A]))
    yield rows, r"\Delta(fg)=f\Delta g+2\nabla f\cdot\nabla g+g\Delta f", "真"
    yield rows, r"\Delta(fg)=f\Delta g+\nabla f\cdot\nabla g+g\Delta f", tf(same(dot(grad(f), grad(g)), 0))
    yield rows, r"\nabla(fg)=f\nabla g+g\nabla f", "真"
    yield rows, r"\nabla(fg)=f\nabla f+g\nabla g", tf(zero(diff_([f * i + g * j for i, j in zip(grad(g), grad(f))], [f * i + g * j for i, j in zip(grad(f), grad(g))])))
    lhs = rot(cross(A, B))
    rhs = [A[i] * dB - B[i] * dA + conv(B, A)[i] - conv(A, B)[i] for i in range(3)]
    assert zero(diff_(lhs, rhs))
    yield rows, r"\nabla\times(F\times G)=F(\nabla\cdot G)-G(\nabla\cdot F)+(G\cdot\nabla)F-(F\cdot\nabla)G", "真"
    yield rows, r"\nabla\times(F\times G)=F(\nabla\cdot G)-G(\nabla\cdot F)", tf(zero(diff_(conv(B, A), conv(A, B))))
    yield rows, r"\nabla(F\cdot G)=(F\cdot\nabla)G+(G\cdot\nabla)F+F\times(\nabla\times G)+G\times(\nabla\times F)", "真"
    yield rows, r"\nabla(F\cdot G)=(F\cdot\nabla)G+(G\cdot\nabla)F", tf(zero([a + b for a, b in zip(cross(A, rB), cross(B, rA))]))


@group
def laplacians():
    f, p = poly([x, y, z]) + smooth2((x, z)), pt(3)
    d = sp.simplify(div(grad(f)))
    rows = [f"f(x,y,z)={L(f)}"]
    yield rows, rf"\Delta f{args(p)}", num(at(d, [x, y, z], p))
    yield rows, rf"\nabla^2f{args(p)}", num(at(d, [x, y, z], p))
    yield rows, rf"\Delta f={L(d)}", "真"
    yield rows, rf"\nabla^2f={L(bend(d, [x, y, z]))}", "偽"
    yield rows, r"\nabla\cdot\nabla f=f_{xx}+f_{yy}+f_{zz}", "真"
    g = smooth2()
    yield [f"g(x,y)={L(g)}"], rf"(\Delta g){args(p[:2])}", num(at(div(grad(g, (x, y)), (x, y)), [x, y], p[:2]))


@group
def curvilinear():
    n, a, b = R.randint(1, 3), nz(-2, 2), R.randint(1, 3)
    # 極座標
    f = R.choice([r ** n * sp.cos(b * th), r ** 2 * sp.sin(th) ** 2 + a * r, sp.ln(r) + a * r ** n, r ** b * sp.sin(b * th)])
    lap = sp.simplify(sp.diff(r * sp.diff(f, r), r) / r + sp.diff(f, th, 2) / r ** 2)
    rows = [rf"f(r,\theta)={L(f)}"]
    form = r"\frac{1}{r}\frac{\partial}{\partial r}\left(r\frac{\partial f}{\partial r}\right)+\frac{1}{r^2}\frac{\partial^2f}{\partial\theta^2}"
    yield rows, form + "=" + L(lap), "真"
    yield rows, form + "=" + L(bend(lap, [r])), "偽"
    yield rows, r"\star d\star df=" + L(lap), "真"
    yield rows, r"\star d\star df=" + L(bend(lap, [r])), "偽"
    # 球座標（θ は z 軸からの角）
    g = R.choice([r ** n * sp.cos(th), r ** 2 * sp.sin(th) ** 2 * sp.cos(2 * ph), r ** (-1) + a * r ** 2, r * sp.sin(th) * sp.sin(ph) + a * r ** n])
    gl = sp.simplify(sp.diff(r ** 2 * sp.diff(g, r), r) / r ** 2 + sp.diff(sp.sin(th) * sp.diff(g, th), th) / (r ** 2 * sp.sin(th)) + sp.diff(g, ph, 2) / (r ** 2 * sp.sin(th) ** 2))
    rows = [rf"g(r,\theta,\varphi)={L(g)}"]
    form = r"\frac{1}{r^2}\frac{\partial}{\partial r}\left(r^2\frac{\partial g}{\partial r}\right)+\frac{1}{r^2\sin\theta}\frac{\partial}{\partial\theta}\left(\sin\theta\frac{\partial g}{\partial\theta}\right)+\frac{1}{r^2\sin^2\theta}\frac{\partial^2g}{\partial\varphi^2}"
    yield rows, form + "=" + L(gl), "真"
    yield rows, form + "=" + L(bend(gl, [r])), "偽"
    yield rows, r"\star d\star dg=" + L(gl), "真"
    yield rows, r"\star d\star dg=" + L(bend(gl, [r])), "偽"


@group
def directional():
    vs = R.choice([(x, y), (x, y, z)])
    f, p = smooth2(vs), pt(len(vs))
    w = R.choice([[3, 4], [5, 12], [-3, 4]]) if len(vs) == 2 else R.choice([[1, 2, 2], [2, -1, 2], [2, 3, 6]])
    d = sum(at(k, vs, p) * c for k, c in zip(grad(f, vs), w))
    V = ",".join(map(L, vs))
    rows = [f"f({V})={L(f)}"]
    m = sp.sqrt(sum(c * c for c in w))
    yield rows + [f"v={vec(w)}"], rf"D_vf{args(p)}", num(d)
    yield rows + [rf"v=\frac{{1}}{{{m}}}{vec(w)}"], rf"\nabla f{args(p)}\cdot v", num(d / m)
    yield rows, rf"\lim_{{h\to0}}\frac{{f({','.join(L(a + c * sp.Symbol('h')) for a, c in zip(p, w))})-f{args(p)}}}{{h}}", num(d)


# ---- 線積分・面積分・積分定理 ----
def integ(e, *ls):
    for v_, a, b in ls:
        e = sp.integrate(sp.expand(sp.expand_trig(sp.sympify(e))), (v_, a, b))
    return sp.simplify(e)


@group
def line_integrals():
    P, Q = poly([x, y], 2, 2), poly([x, y], 2, 2)
    X, Y, a, b = R.choice([(t, t ** 2, 0, 1), (t ** 2, t ** 3, 0, 1), (2 * t + 1, 1 - t, 0, 2), (sp.cos(t), sp.sin(t), 0, sp.pi), (2 * sp.cos(t), 3 * sp.sin(t), 0, 2 * sp.pi)])
    w = integ(P.subs({x: X, y: Y}, simultaneous=True) * sp.diff(X, t) + Q.subs({x: X, y: Y}, simultaneous=True) * sp.diff(Y, t), (t, a, b))
    rows = [rf"\gamma(t)={vec([X, Y])},\ {L(a)}\le t\le {L(b)}"]
    form = rf"\left({L(P)}\right)\,dx+\left({L(Q)}\right)\,dy"
    yield rows, rf"\int_\gamma {form}", num(w)
    yield rows, rf"\int_\gamma {form}={L(w)}", "真"
    yield rows, rf"\int_\gamma {form}={L(w + R.choice([1, -1]))}", "偽"
    yield [rf"C=\{{{vec([X, Y])}\mid {L(a)}\le t\le {L(b)}\}}"], rf"\int_C {form}", num(w)
    yield [f"F(x,y)={vec([P, Q])}", rf"\gamma(t)={vec([X, Y])}"], rf"\int_{{{L(a)}}}^{{{L(b)}}}F(\gamma(t))\cdot\gamma'(t)\,dt", num(w)
    yield [f"F(x,y)={vec([P, Q])}"] + rows, r"\int_\gamma F\cdot dr", num(w)


@group
def arc_integrals():
    a, b = R.randint(1, 3), R.randint(1, 3)
    X, Y, Z, k, T = R.choice([(a * sp.cos(t), a * sp.sin(t), b * t, sp.sqrt(a * a + b * b), 2 * sp.pi), (3 * t, 4 * t, 12 * t, 13, 1), (a * sp.cos(t), a * sp.sin(t), sp.Integer(b), a, sp.pi)])
    f = R.choice([x ** 2 + z, y ** 2, x * y + z ** 2, x + b])
    d = integ(f.subs({x: X, y: Y, z: Z}, simultaneous=True) * k, (t, 0, T))
    rows = [rf"\gamma(t)={vec([X, Y, Z])},\ 0\le t\le {L(T)}"]
    yield rows, rf"\int_\gamma\left({L(f)}\right)\,ds", num(d)
    yield rows, r"\int_\gamma ds", num(k * T)
    yield [f"f(x,y,z)={L(f)}", rf"\gamma(t)={vec([X, Y, Z])}"], rf"\int_0^{{{L(T)}}}f(\gamma(t))\left|\gamma'(t)\right|\,dt", num(d)


@group
def potentials():
    f = poly([x, y, z], 3, 3)
    p, q = pt(3), pt(3)
    G = grad(f)
    d = at(f, [x, y, z], q) - at(f, [x, y, z], p)
    seg = [a + (b - a) * t for a, b in zip(p, q)]
    rows = [f"f(x,y,z)={L(f)}", rf"\gamma(t)={vec(seg)},\ 0\le t\le 1"]
    yield rows, r"\int_\gamma df", num(d)
    yield rows, r"\int_\gamma df=f(\gamma(1))-f(\gamma(0))", "真"
    yield rows, r"\int_\gamma df=f(\gamma(0))-f(\gamma(1))", tf(d == 0)
    yield [rf"\omega={'+'.join(rf'({L(g)})\,d{w}' for g, w in zip(G, 'xyz'))}"], r"d\omega=0", "真"
    H = bendv(G, [x * y, y * z])
    yield [rf"\omega={'+'.join(rf'({L(g)})\,d{w}' for g, w in zip(H, 'xyz'))}"], r"d\omega=0", tf(all(same(k, 0) for k in rot(H)))


@group
def green():
    P, Q = poly([x, y], 3, 2), poly([x, y], 3, 2)
    k = sp.diff(Q, x) - sp.diff(P, y)
    rad = R.randint(1, 3)
    X = (u * sp.cos(t), u * sp.sin(t))
    disc = integ(k.subs({x: X[0], y: X[1]}, simultaneous=True) * u, (u, 0, rad), (t, 0, 2 * sp.pi))
    a, b = R.randint(1, 2), R.randint(1, 3)
    box = integ(k, (x, 0, a), (y, 0, b))
    tri = integ(k, (y, 0, 1 - x), (x, 0, 1))
    form = rf"\left({L(P)}\right)\,dx+\left({L(Q)}\right)\,dy"
    disc_ = [rf"D=\{{(x,y)\mid x^2+y^2\le {rad ** 2}\}}"]
    box_ = [rf"D=\{{(x,y)\mid 0\le x\le {a},\ 0\le y\le {b}\}}"]
    tri_ = [r"D=\{(x,y)\mid x\ge0,\ y\ge0,\ x+y\le1\}"]
    for rows, d in ((disc_, disc), (box_, box), (tri_, tri)):
        yield rows, rf"\oint_{{\partial D}}{form}", num(d)
        yield rows, rf"\iint_D\left({L(k)}\right)\,dx\,dy", num(d)
    fs = [f"P(x,y)={L(P)}", f"Q(x,y)={L(Q)}"]
    yield fs + disc_, r"\oint_{\partial D}P\,dx+Q\,dy=\iint_D\left(\frac{\partial Q}{\partial x}-\frac{\partial P}{\partial y}\right)\,dx\,dy", "真"
    yield fs + disc_, r"\oint_{\partial D}P\,dx+Q\,dy=\iint_D\left(\frac{\partial Q}{\partial x}+\frac{\partial P}{\partial y}\right)\,dx\,dy", tf(same(integ(sp.diff(P, y).subs({x: X[0], y: X[1]}, simultaneous=True) * u, (u, 0, rad), (t, 0, 2 * sp.pi)), 0))
    yield [], rf"\oint_{{x^2+y^2={rad ** 2}}}{form}", num(disc)


@group
def surface_integrals():
    rad = R.randint(1, 3)
    S = [rad * sp.sin(u) * sp.cos(v), rad * sp.sin(u) * sp.sin(v), rad * sp.cos(u)]
    f = R.choice([x ** 2, z ** 2, x ** 2 * y ** 2, z ** 2 + x, x ** 2 + y ** 2, x ** 4])
    d = integ(f.subs(dict(zip((x, y, z), S)), simultaneous=True) * rad ** 2 * sp.sin(u), (u, 0, sp.pi), (v, 0, 2 * sp.pi))
    yield [], rf"\iint_{{x^2+y^2+z^2={rad ** 2}}}\left({L(f)}\right)\,dS", num(d)
    yield [rf"S=\{{(x,y,z)\mid x^2+y^2+z^2={rad ** 2}\}}"], rf"\iint_S\left({L(f)}\right)\,dS", num(d)
    # 平面の三角形・グラフの曲面の流束
    A = field()
    A = [poly([x, y, z], 2, 2) for _ in range(3)]
    h = R.choice([1 - x - y, x * y, x ** 2 + y ** 2, 2 * x + 3 * y])
    n = [-sp.diff(h, x), -sp.diff(h, y), 1]
    fl = integ(sum(k.subs(z, h) * m for k, m in zip(A, n)), (x, 0, 1), (y, 0, 1))
    rows = [f"F(x,y,z)={vec(A)}", rf"r(u,v)={vec([u, v, h.subs({x: u, y: v}, simultaneous=True)])}"]
    yield rows, r"\int_0^1\int_0^1F(r(u,v))\cdot\left(\frac{\partial r}{\partial u}\times\frac{\partial r}{\partial v}\right)\,du\,dv", num(fl)
    w = rf"\left({L(A[0])}\right)\,dy\wedge dz+\left({L(A[1])}\right)\,dz\wedge dx+\left({L(A[2])}\right)\,dx\wedge dy"
    yield [rf"S=\{{{vec([u, v, h.subs({x: u, y: v}, simultaneous=True)])}\mid 0\le u\le1,\ 0\le v\le1\}}"], rf"\int_S {w}", num(fl)
    yield rows[1:] + [rf"\omega={w}"], r"\int_{[0,1]^2}r^*\omega", num(fl)


@group
def gauss():
    A = [poly([x, y, z], 2, 2) for _ in range(3)]
    d = sp.expand(div(A))
    rad = R.randint(1, 2)
    S = [r * sp.sin(u) * sp.cos(v), r * sp.sin(u) * sp.sin(v), r * sp.cos(u)]
    ball = integ(d.subs(dict(zip((x, y, z), S)), simultaneous=True) * r ** 2 * sp.sin(u), (r, 0, rad), (u, 0, sp.pi), (v, 0, 2 * sp.pi))
    a, b, c = (R.randint(1, 2) for _ in range(3))
    box = integ(d, (x, 0, a), (y, 0, b), (z, 0, c))
    F_ = [f"F(x,y,z)={vec(A)}"]
    B = [rf"V=\{{(x,y,z)\mid x^2+y^2+z^2\le {rad ** 2}\}}"]
    X = [rf"V=\{{(x,y,z)\mid 0\le x\le {a},\ 0\le y\le {b},\ 0\le z\le {c}\}}"]
    for rows, w in ((B, ball), (X, box)):
        yield F_ + rows, r"\iiint_V\nabla\cdot F\,dV", num(w)
        yield F_ + rows, r"\iint_{\partial V}F\cdot n\,dS", num(w)
        yield F_ + rows, r"\iint_{\partial V}F\cdot dS=\iiint_V\operatorname{div}F\,dV", "真"
        yield F_ + rows, rf"\iint_{{\partial V}}F\cdot dS={L(w + 1)}", "偽"
        form = rf"\left({L(A[0])}\right)\,dy\wedge dz+\left({L(A[1])}\right)\,dz\wedge dx+\left({L(A[2])}\right)\,dx\wedge dy"
        yield rows + [rf"\omega={form}"], r"\int_{\partial V}\omega", num(w)
        yield rows + [rf"\omega={form}"], r"\int_{\partial V}\omega=\int_Vd\omega", "真"


@group
def stokes():
    A = [poly([x, y, z], 2, 2) for _ in range(3)]
    c = rot(A)
    rad = R.randint(1, 2)
    h = R.choice([sp.Integer(0), rad ** 2 - x ** 2 - y ** 2])
    n = [-sp.diff(h, x), -sp.diff(h, y), 1]
    X = {x: r * sp.cos(v), y: r * sp.sin(v)}
    w = integ(sum(k.subs(z, h) * m for k, m in zip(c, n)).subs(X, simultaneous=True) * r, (r, 0, rad), (v, 0, 2 * sp.pi))
    F_ = [f"F(x,y,z)={vec(A)}"]
    hh = sp.simplify(h.subs({x: r * sp.cos(v), y: r * sp.sin(v)}, simultaneous=True))
    form = "+".join(rf"\left({L(k)}\right)\,d{q}" for k, q in zip(A, "xyz"))
    S = [rf"S=\{{(r\cos v,r\sin v,{L(hh)})\mid 0\le r\le {rad},\ 0\le v\le 2\pi\}}"]
    yield F_ + [rf"\gamma(t)=({rad}\cos t,{rad}\sin t,0),\ 0\le t\le 2\pi"], r"\oint_\gamma F\cdot dr", num(w)
    yield [rf"\gamma(t)=({rad}\cos t,{rad}\sin t,0),\ 0\le t\le 2\pi"], rf"\oint_\gamma {form}", num(w)
    yield S + [rf"\omega={form}"], r"\int_{\partial S}\omega=\int_Sd\omega", "真"
    yield S + [rf"\omega={form}"], r"\int_Sd\omega", num(w)
    yield S + [rf"\omega={form}"], rf"\int_Sd\omega={L(w + 1)}", "偽"
    yield F_ + S, r"\iint_S(\nabla\times F)\cdot dS", num(w)


# ---- テイラー展開 ----
@group
def taylor():
    f = R.choice([sp.exp(nz(-3, 3) * x), sp.sin(R.randint(1, 3) * x), sp.ln(1 + R.randint(1, 3) * x), 1 / (1 - nz(-3, 3) * x), sp.sqrt(1 + R.randint(1, 4) * x), sp.exp(x) * sp.sin(x), sp.tan(x),
                  sp.cos(x) ** 2, sp.atan(x), x / (sp.exp(x) - 1), sp.exp(sp.sin(x)), 1 / sp.cos(x), sp.asin(x), sp.exp(-x ** 2)])
    n = R.randint(2, 5)
    ser = sp.series(f, x, 0, n + 1).removeO()
    c = ser.coeff(x, n)
    rows = [f"f(x)={L(f)}"]
    if f.subs(x, 0).is_finite:
        yield rows, rf"\frac{{f^{{({n})}}(0)}}{{{n}!}}", num(c)
    yield rows, rf"[x^{{{n}}}]f(x)", num(c)
    yield [], rf"[x^{{{n}}}]\left({L(f)}\right)", num(c)
    yield rows, rf"f(x)={L(ser)}+O(x^{{{n + 1}}})\ (x\to0)", "真"
    yield rows, rf"f(x)={L(ser + R.choice([1, -1]) * x ** R.randint(1, n))}+O(x^{{{n + 1}}})\ (x\to0)", "偽"
    yield [], rf"\lim_{{x\to0}}\frac{{{L(f)}-\left({L(sp.series(f, x, 0, n).removeO())}\right)}}{{x^{{{n}}}}}", num(c)


@group
def taylor_2d():
    f, p = smooth2(), pt(2, 0, 1)
    h, k = sp.symbols("h k", real=True)
    i, j = R.choice([(1, 1), (2, 0), (2, 1), (0, 2), (1, 2)])
    d = at(sp.diff(f, x, i, y, j) if j and i else sp.diff(f, x, i) if i else sp.diff(f, y, j), [x, y], p)
    sub = "x" * i + "y" * j
    yield [f"f(x,y)={L(f)}"], rf"\frac{{f_{{{sub}}}{args(p)}}}{{{i}!{j}!}}", num(d / sp.factorial(i) / sp.factorial(j))
    H = sp.hessian(f, (x, y)).subs(dict(zip((x, y), p)))
    yield [f"f(x,y)={L(f)}"], rf"\det H_f{args(p)}", num(H.det())
    yield [f"f(x,y)={L(f)}"], rf"f_{{xx}}{args(p)}f_{{yy}}{args(p)}-f_{{xy}}{args(p)}^2", num(H.det())
    w = pt(2)
    if any(w):
        yield [f"f(x,y)={L(f)}"], rf"D^2f{args(p)}[{vec(w)},{vec(w)}]", num((sp.Matrix([w]) * H * sp.Matrix(w))[0])


# ---- 微分形式 ----
C3 = (x, y, z)


def rform(n, k, terms=2, vs=None):
    vs = vs or C3[:n]
    idx = list(itertools.combinations(range(n), k))
    return Form(vs, {i: poly(R.sample(list(vs), min(2, n)), 2, R.randint(1, 2)) for i in R.sample(idx, min(terms, len(idx)))})


def bendf(w):
    c = dict(w.c)
    idx = list(itertools.combinations(range(len(w.vs)), w.k))
    i = R.choice(list(c) or idx)
    c[i] = bend(c.get(i, 0), w.vs)
    return Form(w.vs, c, w.k)


@group
def exterior_derivatives():
    n = R.choice([2, 3, 3])
    p = R.randint(0, n - 1)
    a = rform(n, p) if p else Form(C3[:n], {(): smooth2(C3[:n])})
    d = a.d()
    rows = [rf"\omega={a.latex(L)}"] if p else [f"f({','.join('xyz'[:n])})={a.latex(L)}"]
    w = r"\omega" if p else "f"
    yield rows, rf"d{w}={d.latex(L)}", "真"
    yield rows, rf"d{w}={bendf(d).latex(L)}", "偽"
    yield rows, rf"d(d{w})=0", "真"
    q = R.randint(0, n - 1)
    b = rform(n, max(q, 1))
    if p:
        ro = rows + [rf"\eta={b.latex(L)}"]
        good, bad = ("-", "+") if p % 2 else ("+", "-")
        yield ro, rf"d(\omega\wedge\eta)=d\omega\wedge\eta{good}\omega\wedge d\eta", "真"
        yield ro, rf"d(\omega\wedge\eta)=d\omega\wedge\eta{bad}\omega\wedge d\eta", tf(wedge(a, b.d()).zero())
        ab, ba = wedge(a, b), wedge(b, a)
        sg = "-" if a.k * b.k % 2 else ""
        yield ro, rf"\omega\wedge\eta={sg}\eta\wedge\omega", "真"
        yield ro, rf"\omega\wedge\eta={'' if sg else '-'}\eta\wedge\omega", tf(ab.zero())
        if ab.k <= n and not ab.zero():
            yield ro, rf"\omega\wedge\eta={ab.latex(L)}", "真"
            yield ro, rf"\omega\wedge\eta={bendf(ab).latex(L)}", "偽"


@group
def pullbacks():
    n = R.choice([2, 3])
    vs = (u, v) if R.random() < 0.6 else (s, t)
    M = [R.choice([vs[0] * vs[1], vs[0] ** 2 - vs[1], sp.cos(vs[0]) * vs[1], vs[0] + 2 * vs[1], sp.exp(vs[0]), vs[1] ** 2]) for _ in range(n)]
    k = R.randint(1, 2)
    a = rform(n, k)
    b = a.pull(vs, M)
    V = ",".join(map(L, vs))
    rows = [rf"F({V})={vec(M)}", rf"\omega={a.latex(L)}"]
    yield rows, rf"F^*\omega={b.latex(L)}", "真"
    yield rows, rf"F^*\omega={bendf(b).latex(L)}", "偽"
    yield rows, r"F^*(d\omega)=d(F^*\omega)", "真"
    e = rform(n, 1)
    ro = rows + [rf"\eta={e.latex(L)}"]
    yield ro, r"F^*(\omega\wedge\eta)=F^*\omega\wedge F^*\eta", "真"
    yield ro, r"F^*(\omega\wedge\eta)=-F^*\omega\wedge F^*\eta", tf(wedge(a, e).pull(vs, M).zero())
    if k == 2 and not b.zero():
        c = b.at((1, 2), [(1, 0), (0, 1)])
        yield rows, r"(F^*\omega)_{(1,2)}((1,0),(0,1))", num(c)


@group
def stars():
    n = R.choice([2, 3, 3])
    k = R.randint(1, n)
    a, b = rform(n, k), rform(n, k)
    rows = [rf"\alpha={a.latex(L)}", rf"\beta={b.latex(L)}"]
    st = a.star()
    if n == 2 or {str(w) for f in (a,) for c in f.c.values() for w in c.free_symbols} | {"xyz"[i] for j in a.c for i in j} == set("xyz"[:n]):
        g3 = [r"g=dx^2+dy^2+dz^2"] if n == 3 else [r"g=dx^2+dy^2"]
        yield g3 + rows[:1], rf"\star\alpha={st.latex(L)}", "真"
        yield g3 + rows[:1], rf"\star\alpha={bendf(st).latex(L)}", "偽"
        sg = "-" if k * (n - k) % 2 else ""
        yield g3 + rows[:1], rf"\star\star\alpha={sg}\alpha", "真"
        yield g3 + rows[:1], rf"\star\star\alpha={'' if sg else '-'}\alpha", "偽"
        ip = a.inner(b)
        vol = r"\wedge ".join("d" + "xyz"[i] for i in range(n))
        yield g3 + rows, rf"\alpha\wedge\star\beta=({L(ip)})\,{vol}", "真"
        yield g3 + rows, r"\alpha\wedge\star\beta=\beta\wedge\star\alpha", "真"
        yield g3 + rows, rf"\langle\alpha,\beta\rangle={L(bend(ip, C3[:n]))}", "偽"


@group
def interiors():
    n = R.choice([2, 3, 3])
    vs = C3[:n]
    k = R.randint(1, n)
    a, b = rform(n, k), rform(n, 1)
    X, Y = [poly(vs, 1, 2) for _ in vs], [poly(vs, 1, 1) for _ in vs]
    V = ",".join(map(L, vs))
    rows = [f"X({V})={vec(X)}", f"Y({V})={vec(Y)}", rf"\alpha={a.latex(L)}", rf"\beta={b.latex(L)}"]
    i = a.inside(X)
    yield rows, rf"\iota_X\alpha={i.latex(L)}", "真"
    yield rows, rf"\iota_X\alpha={bendf(i).latex(L)}", "偽"
    yield rows, r"\iota_X(\iota_X\alpha)=0" if k > 1 else r"\iota_X(\alpha\wedge\alpha)=0", "真"
    if k > 1:
        yield rows, r"\iota_X(\iota_Y\alpha)=-\iota_Y(\iota_X\alpha)", "真"
        yield rows, r"\iota_X(\iota_Y\alpha)=\iota_Y(\iota_X\alpha)", tf(a.inside(Y).inside(X).zero())
    good, bad = ("-", "+") if k % 2 else ("+", "-")
    yield rows, rf"\iota_X(\alpha\wedge\beta)=(\iota_X\alpha)\wedge\beta{good}\alpha\wedge(\iota_X\beta)", "真"
    yield rows, rf"\iota_X(\alpha\wedge\beta)=(\iota_X\alpha)\wedge\beta{bad}\alpha\wedge(\iota_X\beta)", tf(wedge(a, b.inside(X)).zero())


@group
def lie_derivatives():
    n = R.choice([2, 3])
    vs = C3[:n]
    k = R.randint(1, 2)
    a, b = rform(n, k), rform(n, 1)
    X, Y = [poly(vs, 1, 2) for _ in vs], [poly(vs, 1, 1) for _ in vs]
    f = poly(vs, 2, 2)
    V = ",".join(map(L, vs))
    rows = [f"X({V})={vec(X)}", f"Y({V})={vec(Y)}", rf"\alpha={a.latex(L)}", rf"\beta={b.latex(L)}", f"f({V})={L(f)}"]
    l = a.lie(X)
    yield rows, rf"\mathcal L_X\alpha={l.latex(L)}", "真"
    yield rows, rf"\mathcal L_X\alpha={bendf(l).latex(L)}", "偽"
    yield rows, r"\mathcal L_X\alpha=d(\iota_X\alpha)+\iota_X(d\alpha)", "真"
    yield rows, r"\mathcal L_X\alpha=\iota_X(d\alpha)", tf(a.inside(X).d().zero())
    yield rows, r"\mathcal L_X(\alpha\wedge\beta)=\mathcal L_X\alpha\wedge\beta+\alpha\wedge\mathcal L_X\beta", "真"
    yield rows, r"\mathcal L_X(\alpha\wedge\beta)=\mathcal L_X\alpha\wedge\beta-\alpha\wedge\mathcal L_X\beta", tf(wedge(a, b.lie(X)).zero())
    yield rows, r"\mathcal L_X(f\alpha)=(Xf)\alpha+f\mathcal L_X\alpha", "真"
    br = [sum(X[j] * sp.diff(Y[i], vs[j]) - Y[j] * sp.diff(X[i], vs[j]) for j in range(n)) for i in range(n)]
    yield rows, rf"[X,Y]={vec([sp.expand(c) for c in br])}", "真"
    yield rows, rf"[X,Y]={vec([sp.expand(-c) for c in br])}", tf(all(same(c, 0) for c in br))
    yield rows, r"\mathcal L_X(\mathcal L_Y\alpha)-\mathcal L_Y(\mathcal L_X\alpha)=\mathcal L_{[X,Y]}\alpha", "真"
    yield rows, r"\iota_{[X,Y]}\alpha=\mathcal L_X(\iota_Y\alpha)-\iota_Y(\mathcal L_X\alpha)", "真"
    yield rows, r"\iota_{[X,Y]}\alpha=\mathcal L_X(\iota_Y\alpha)+\iota_Y(\mathcal L_X\alpha)", tf(a.lie(X).inside(Y).zero())
    yield rows, rf"\mathcal L_Xf={L(sp.expand(sum(c * sp.diff(f, w) for c, w in zip(X, vs))))}", "真"
    if k == 2:
        yield rows, r"d\beta(X,Y)=X(\beta(Y))-Y(\beta(X))-\beta([X,Y])", "真"


@group
def form_values():
    n = R.choice([2, 3])
    k = R.randint(1, n)
    a, p = rform(n, k), pt(n)
    ws = [pt(n, -3, 3) for _ in range(k)]
    d = a.at(p, ws)
    rows = [rf"\omega={a.latex(L)}"]
    yield rows, rf"\omega_{{{args(p)}}}({','.join(map(vec, ws))})", num(d)
    yield rows + [f"v_{i + 1}={vec(w)}" for i, w in enumerate(ws)], rf"\omega_{{{args(p)}}}({','.join(f'v_{i + 1}' for i in range(k))})", num(d)
    if k == 2:
        yield rows, rf"\omega_{{{args(p)}}}({vec(ws[1])},{vec(ws[0])})", num(-d)


# ---- 外積代数 ----
def blade(c, e="e_"):
    out = ""
    for i in sorted(c):
        k = F(c[i])
        if k:
            m = "" if abs(k) == 1 and i else L(sp.Rational(abs(k).numerator, abs(k).denominator))
            out += ("-" if k < 0 else "+" if out else "") + m + r"\wedge ".join(f"{e}{j}" for j in i)
    return out or "0"


def wedge_vectors(vs):
    n, k = len(vs[0]), len(vs)
    return {tuple(i + 1 for i in I): sp.Matrix(vs)[:, list(I)].det() for I in itertools.combinations(range(n), k)}


def ext(a, b):
    out = {}
    for (i, p), (j, q) in itertools.product(a.items(), b.items()):
        if set(i) & set(j):
            continue
        m = i + j
        sg = (-1) ** sum(m[a_] > m[b_] for a_ in range(len(m)) for b_ in range(a_ + 1, len(m)))
        k = tuple(sorted(m))
        out[k] = out.get(k, 0) + sg * p * q
    return {k: c for k, c in out.items() if c}


@group
def wedge_values():
    n = R.choice([3, 4, 5])
    k = R.randint(2, min(n, 3))
    vs = [pt(n, -3, 3) for _ in range(k)]
    w = wedge_vectors(vs)
    names = R.sample(["u", "v", "w", "a", "b"], k)
    rows = [f"{m}={vec(q)}" for m, q in zip(names, vs)]
    e = r"\wedge ".join(names)
    c = {i: int(q) for i, q in w.items() if q}
    b = dict(c)
    i = R.choice(list(w))
    b[i] = b.get(i, 0) + R.choice([1, -1])
    if n > 3 or k == 2:
        yield rows, f"{e}={blade(c)}", "真"
        yield rows, f"{e}={blade(b)}", "偽"
    sw = r"\wedge ".join([names[1], names[0]] + names[2:])
    yield rows, f"{e}=-{sw}", "真"
    yield rows, f"{e}={sw}", tf(not c)
    G = sp.Matrix(k, k, lambda i_, j: sum(a * b_ for a, b_ in zip(vs[i_], vs[j])))
    yield rows, rf"\left|{e}\right|", num(sp.sqrt(G.det()))
    yield rows, rf"{e}=0", tf(not c)
    g = [f"{m}={blade({(j + 1,): q_ for j, q_ in enumerate(q)})}" for m, q in zip(names, vs) if any(q)]
    if len(g) == k:
        yield g, f"{e}={blade(c)}", "真"
        yield g, f"{e}={blade(b)}", "偽"


@group
def wedge_determinants():
    n = R.randint(2, 4)
    M = sp.Matrix(n, n, lambda i, j: R.randint(-3, 3))
    d = M.det()
    cols = [list(M.col(j)) for j in range(n)]
    top = r"\wedge ".join(f"e_{i + 1}" for i in range(n))
    rows = [f"v_{j + 1}={vec(c)}" for j, c in enumerate(cols)]
    e = r"\wedge ".join(f"v_{j + 1}" for j in range(n))
    yield rows, rf"{e}={L(d) if abs(d) != 1 else '' if d == 1 else '-'}{top if d else ''}", "真"
    yield rows, rf"{e}={L(d + 1) if abs(d + 1) != 1 else '' if d + 1 == 1 else '-'}{top if d + 1 else ''}", "偽"
    yield rows, rf"{e}=\det(v_1,{','.join(f'v_{j}' for j in range(2, n + 1))})\,{top}", "真"
    m = r"\begin{pmatrix}" + r"\\".join("&".join(str(k) for k in M.row(i)) for i in range(n)) + r"\end{pmatrix}"
    yield [f"A={m}"], rf"Ae_1\wedge {'Ae_2' if n == 2 else r'Ae_2\wedge ' + r'\wedge '.join(f'Ae_{i}' for i in range(3, n + 1))}=\det(A)\,{top}", "真"
    tr = sum(M[list(I), list(I)].det() for I in itertools.combinations(range(n), 2))
    yield [f"A={m}"], r"\operatorname{tr}\Lambda^2A", num(tr)
    yield [f"A={m}"], rf"\det(\Lambda^{{{n - 1}}}A)", num(d ** (n - 1))
    yield [f"A={m}"], rf"\operatorname{{rank}}\Lambda^2A", num(sp.binomial(M.rank(), 2))


@group
def decomposables():
    n = R.choice([4, 4, 5])
    if R.random() < 0.5:
        w = {i: int(c) for i, c in wedge_vectors([pt(n), pt(n)]).items() if c}
    else:
        w = {i: nz(-3, 3) for i in R.sample(list(itertools.combinations(range(1, n + 1), 2)), R.randint(2, 4))}
    if not w:
        return
    flat = not ext(w, w)
    rows = [rf"\xi={blade(w)}"]
    yield rows, rf"\exists u,v\in\mathbb R^{n},\ \xi=u\wedge v", tf(flat)
    yield rows, r"\xi\wedge\xi=0", tf(flat)
    sq = ext(w, w)
    if sq:
        yield rows, rf"\xi\wedge\xi={blade(sq)}", "真"
        b = {k: c + 1 for k, c in sq.items()}
        yield rows, rf"\xi\wedge\xi={blade(b)}", "偽"
    a = {(i + 1,): q for i, q in enumerate(pt(n)) if q}
    if a:
        p = ext(w, a)
        yield rows, rf"\xi\wedge({blade(a)})={blade(p)}", "真"
        yield rows, rf"({blade(a)})\wedge\xi=\xi\wedge({blade(a)})", "真"
        yield rows, rf"\exists\eta\in\Lambda^1\mathbb R^{n},\ \xi=({blade(a)})\wedge\eta", tf(not p)


@group
def pfaffians():
    A = sp.zeros(4)
    for i, j in itertools.combinations(range(4), 2):
        A[i, j] = R.randint(-3, 3)
        A[j, i] = -A[i, j]
    pf = A[0, 1] * A[2, 3] - A[0, 2] * A[1, 3] + A[0, 3] * A[1, 2]
    m = r"\begin{pmatrix}" + r"\\".join("&".join(str(k) for k in A.row(i)) for i in range(4)) + r"\end{pmatrix}"
    yield [f"A={m}"], r"\operatorname{Pf}(A)", num(pf)
    yield [f"A={m}"], r"\operatorname{Pf}(A)^2=\det A", "真"
    yield [f"A={m}"], r"\operatorname{Pf}(A)=\det A", tf(pf == pf ** 2)
    w = {(i + 1, j + 1): int(A[i, j]) for i, j in itertools.combinations(range(4), 2) if A[i, j]}
    if w:
        yield [rf"\omega={blade(w)}"], rf"\omega\wedge\omega={blade({(1, 2, 3, 4): int(2 * pf)})}", "真"
        yield [rf"\omega={blade(w)}"], rf"\omega\wedge\omega={blade({(1, 2, 3, 4): int(2 * pf + 1)})}", "偽"


@group
def dual_values():
    n = R.choice([3, 4])
    vs = [pt(n, -3, 3) for _ in range(3)]
    I = R.sample(range(1, n + 1), 2)
    d = sp.Matrix(2, 2, lambda i, j: vs[j][I[i] - 1]).det()
    dl = [r"e^i(e_j)=\delta_{ij}"]
    yield dl + [f"u={vec(vs[0])}", f"v={vec(vs[1])}"], rf"(e^{I[0]}\wedge e^{I[1]})(u,v)", num(d)
    J = R.sample(range(1, n + 1), 3)
    d = sp.Matrix(3, 3, lambda i, j: vs[j][J[i] - 1]).det()
    yield dl + [f"u={vec(vs[0])}", f"v={vec(vs[1])}", f"w={vec(vs[2])}"], rf"(e^{J[0]}\wedge e^{J[1]}\wedge e^{J[2]})(u,v,w)", num(d)
    p = [nz(-3, 3) for _ in range(n)]
    al = "".join(("+" if c > 0 and i else "-" if c < 0 else "") + ("" if abs(c) == 1 else str(abs(c))) + f"e^{i + 1}" for i, c in enumerate(p))
    yield dl + [rf"\alpha={al}", f"u={vec(vs[0])}"], r"\alpha(u)", num(sum(a * b for a, b in zip(p, vs[0])))


@group
def cross_products():
    a, b, c = (pt(3, -3, 3) for _ in range(3))
    rows = [f"a={vec(a)}", f"b={vec(b)}", f"c={vec(c)}"]
    dot = lambda p, q: sum(i * j for i, j in zip(p, q))
    X = cross(a, b)
    yield rows, rf"a\times b={vec(X)}", "真"
    yield rows, rf"a\times b={vec([-k for k in X])}", tf(not any(X))
    yield rows, r"a\cdot(b\times c)", num(dot(a, cross(b, c)))
    yield rows, r"\det(a,b,c)", num(dot(a, cross(b, c)))
    yield rows, r"a\times(b\times c)=(a\cdot c)b-(a\cdot b)c", "真"
    yield rows, r"(a\times b)\times c=(a\cdot c)b-(a\cdot b)c", tf(cross(X, c) == [dot(a, c) * q - dot(a, b) * p for p, q in zip(c, b)])
    yield rows, r"\left|a\times b\right|^2=\left|a\right|^2\left|b\right|^2-(a\cdot b)^2", "真"
    yield rows, r"a\times(b\times c)+b\times(c\times a)+c\times(a\times b)=0", "真"
    yield rows, r"a\times(b\times c)=(a\times b)\times c", tf(cross(a, cross(b, c)) == cross(X, c))


@group
def cliffords():
    n = R.choice([2, 3])
    sg = [R.choice([1, 1, -1]) for _ in range(n)]
    al = Clifford(sg)
    rules = [",\\ ".join(f"e_{i + 1}^2={q}" for i, q in enumerate(sg))] + [f"e_{i}e_{j}=-e_{j}e_{i}" for i, j in itertools.combinations(range(1, n + 1), 2)]
    bl = [()] + [tuple(c) for k in (1, 2) for c in itertools.combinations(range(1, n + 1), k)]
    el = lambda: {b: nz(-3, 3) for b in R.sample(bl, 2)}
    a, b = el(), el()
    p = al.mul(a, b)
    w = lambda c: al.latex(c)
    yield rules, rf"({w(a)})({w(b)})={w(p)}", "真"
    q = dict(p)
    k = R.choice(bl)
    q[k] = q.get(k, 0) + R.choice([1, -1, 2])
    yield rules, rf"({w(a)})({w(b)})={w({k: c for k, c in q.items() if c})}", "偽"
    V = {(i + 1,): nz(-3, 3) for i in range(n)}
    m = sum(c * c * sg[i[0] - 1] for i, c in V.items())
    yield rules, rf"({w(V)})^2={m}", "真"
    yield rules, rf"({w(V)})^2={m + 1}", "偽"
    c = el()
    yield rules + [f"a={w(a)}", f"b={w(b)}", f"c={w(c)}"], r"(ab)c=a(bc)", "真"
    yield rules + [f"a={w(a)}", f"b={w(b)}"], r"ab=ba", tf(al.mul(a, b) == al.mul(b, a))


# ---- 極値・未定乗数 ----
@group
def extrema():
    a, b = sorted(R.sample(range(-3, 4), 2))
    f = sp.expand(sp.integrate(6 * (x - a) * (x - b), x)) + nz()
    rows = [f"f(x)={L(f)}"]
    yield rows, rf"\left|\{{x\in\mathbb R\mid f'(x)=0\}}\right|", "2"
    yield rows, rf"\{{x\in\mathbb R\mid f'(x)=0\}}=\{{{a},{b}\}}", "真"
    yield rows, rf"\{{x\in\mathbb R\mid f'(x)=0\}}=\{{{a},{b + 1}\}}", "偽"
    yield rows, rf"f'({a})=0\land f''({a})<0", "真"
    yield rows, rf"f'({b})=0\land f''({b})<0", "偽"
    hi, lo = b + 1, a - 1
    vals = [f.subs(x, k) for k in (lo, a, b, hi)]
    yield rows, rf"\max_{{{lo}\le x\le {hi}}}f(x)", num(max(vals))
    yield rows, rf"\min_{{x\in[{lo},{hi}]}}f(x)", num(min(vals))


@group
def extrema_2d():
    a, b = nz(-2, 2), nz(-2, 2)
    p, q, m = nz(-3, 3), nz(-3, 3), R.randint(-3, 3)
    f = sp.expand(p * (x - a) ** 2 + m * (x - a) * (y - b) + q * (y - b) ** 2 + nz())
    D = 4 * p * q - m * m
    rows = [f"f(x,y)={L(f)}"]
    yield rows, rf"\nabla f({a},{b})=(0,0)", "真"
    yield rows, rf"\nabla f({a},{b + 1})=(0,0)", "偽"
    yield rows, rf"f_{{xx}}({a},{b})f_{{yy}}({a},{b})-f_{{xy}}({a},{b})^2>0", tf(D > 0)
    yield rows, rf"\det H_f({a},{b})", num(D)
    if D > 0:
        c = f.subs({x: a, y: b})
        yield rows, (r"\max" if p < 0 else r"\min") + r"_{(x,y)\in\mathbb R^2}f(x,y)", num(c)
        yield rows, rf"\forall x,y\in\mathbb R,\ f(x,y){r'\le' if p < 0 else r'\ge'} {c}", "真"
        yield rows, rf"\forall x,y\in\mathbb R,\ f(x,y){r'\ge' if p < 0 else r'\le'} {c}", "偽"
    elif D < 0:
        c = f.subs({x: a, y: b})
        yield rows, rf"\forall x,y\in\mathbb R,\ f(x,y)\ge {c}", "偽"


@group
def multipliers():
    a, b, c = R.choice([(3, 4, 5), (5, 12, 13), (8, 6, 10), (-3, 4, 5)])
    m = R.randint(1, 3)
    con = rf"x^2+y^2={m * m if m > 1 else 1}"
    e = L(a * x + b * y)
    yield [], rf"\max_{{{con}}}({e})", num(c * m)
    yield [rf"S=\{{(x,y)\mid {con}\}}", f"f(x,y)={e}"], r"\max_{(x,y)\in S}f(x,y)", num(c * m)
    yield [rf"S=\{{(x,y)\mid {con}\}}"], rf"\min_{{(x,y)\in S}}({e})", num(-c * m)
    yield [], rf"\min_{{{con}}}xy", num(sp.Rational(-m * m, 2))
    k = R.randint(1, 4)
    yield [], rf"\min_{{x+y={2 * k}}}(x^2+y^2)", num(2 * k * k)
    p, q = R.randint(1, 4), R.randint(1, 4)
    # p x + q y = 1 の上の x^2+y^2 の最小 = 1/(p^2+q^2)
    yield [f"f(x,y)=x^2+y^2", f"g(x,y)={L(p * x + q * y)}"], r"\min_{g(x,y)=1}f(x,y)", num(sp.Rational(1, p * p + q * q))
    A, B = R.randint(1, 3), R.randint(1, 3)
    yield [], rf"\max_{{x^2+y^2+z^2={m * m}}}({L(A * x + B * y + 2 * z)})", num(m * sp.sqrt(A * A + B * B + 4))
    yield [], rf"\max_{{x^2+y^2=1}}({L(A * x ** 2 + 2 * B * x * y - y ** 2)})", num(sp.Rational(A - 1, 2) + sp.sqrt(sp.Rational((A + 1) ** 2, 4) + B * B))


GROUPS.update(more.groups(globals()))
GROUPS.update(written.groups(globals()))


def main():
    seed, per, *names = sys.argv[1:]
    for name in names or GROUPS:
        R.seed(f"{seed}/{name}")
        done, tries = 0, 0
        while done < int(per) and tries < 50 * int(per):
            tries += 1
            for rows, line, want in GROUPS[name]() or ():
                if done >= int(per):
                    break
                want = str(want)
                if want in ("nan", "zoo", "oo", "-oo") or "I" in want:
                    continue
                print(name, want, ";;".join(rows + [line]), sep="\t")
                done += 1


main()
