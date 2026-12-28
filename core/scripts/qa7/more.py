r"""検算の表の 2 つ目: 書き方と題材を替えたもの（使い方・欄は generate.py と同じ）。

分解・ブロック・余弦定理・べきの極限・漸化式・向きの付いた積分・極座標と球座標・グリーン・ガウス・ストークス・極値の種類・
陰関数の接平面・座標で書いた勾配・複素数の行列・長方形の行列の擬似逆・固有値の番号・複数の行にまたがる定義
"""

import mpmath as mp
import sympy as sp
from sympy import I as i1
from sympy import Matrix, Rational as Q, cos, diff, eye, integrate, pi, simplify, sin, sqrt, symbols, zeros

import generate as g
from generate import L, M, R, T, both, cross, dot, emit, low, mat, nudge, num, off, pair, poly, regular, smooth, t, th, u, v, value, vec, x, y, z

r = g.r
n_ = symbols("n", integer=True, positive=True)


def decomposition_rows():
    n = R.choice([2, 3])
    lo = Matrix(n, n, lambda i, j: 1 if i == j else (R.randint(-2, 2) if i > j else 0))
    up = Matrix(n, n, lambda i, j: R.choice([-2, -1, 1, 2, 3]) if i == j else (R.randint(-2, 2) if i < j else 0))
    a = lo * up
    d = ["A=" + M(a), "L=" + M(lo), "U=" + M(up)]
    both("分解", d, "A=LU", "A=UL" if lo * up != up * lo else "A=LU+I")
    pair("分解", d, r"\det A", L(up.det()), L(up.det() + 1))
    p = mat(n, 2, 0, 3)
    while p.rank() < 2:
        p = mat(n, 2, 0, 3)
    pj = p * (p.T * p).inv() * p.T
    d = ["C=" + M(p), r"P=C(C^{\mathsf T}C)^{-1}C^{\mathsf T}"]
    both("射影行列", d, "P^2=P", "P^2=2P")
    both("射影行列", d, "P=" + M(pj), "P=" + M(nudge(pj)))
    pair("射影行列", d, r"\operatorname{tr}P", 2, 3)
    pair("射影行列", d, r"\operatorname{rank}(I-P)", n - 2, n - 1)
    b = Matrix(vec(n))
    s = (p.T * p).inv() * p.T * b
    pair("最小二乗", ["C=" + M(p), "b=" + M(b)], r"(C^{\mathsf T}C)^{-1}C^{\mathsf T}b", M(s), M(nudge(s)))
    pair("擬似逆", ["C=" + M(p)], "C^+", M((p.T * p).inv() * p.T), M(nudge((p.T * p).inv() * p.T)))
    # ハウスホルダー・回転
    w = Matrix(vec(n, 3))
    h = eye(n) - 2 * w * w.T / (w.T * w)[0]
    d = ["w=" + M(w), r"H=I-2\frac{ww^{\mathsf T}}{w^{\mathsf T}w}"]
    both("鏡映", d, "H=" + M(h), "H=" + M(nudge(h)))
    both("鏡映", d, r"H^{\mathsf T}H=I", r"H^{\mathsf T}H=2I")
    pair("鏡映", d, r"\det H", -1, 1)
    al, be = R.choice([pi / 6, pi / 4, pi / 3, pi / 2, 2 * pi / 3]), R.choice([pi / 6, pi / 4, pi / 3])
    d = [r"R(\theta)=\begin{pmatrix}\cos\theta&-\sin\theta\\\sin\theta&\cos\theta\end{pmatrix}"]
    both("回転行列", d, rf"R\left({L(al)}\right)R\left({L(be)}\right)=R\left({L(al + be)}\right)", rf"R\left({L(al)}\right)R\left({L(be)}\right)=R\left({L(al - be)}\right)")
    q = vec(2)
    c = [simplify(q[0] * cos(al) - q[1] * sin(al)), simplify(q[0] * sin(al) + q[1] * cos(al))]
    pair("回転行列", d, rf"R\left({L(al)}\right)" + M(Matrix(q)), M(Matrix(c)), M(nudge(Matrix(c))))


def block_rows():
    a, b, d_ = mat(2, 2, 0, 3), mat(2, 2, 0, 3), mat(2, 2, 0, 3)
    c = mat(2, 2, 0, 2)
    d = ["A=" + M(a), "B=" + M(b), "C=" + M(c), "D=" + M(d_)]
    whole = Matrix(sp.BlockMatrix([[a, b], [c, d_]]))
    num("ブロック", d, r"\det\begin{pmatrix}A&B\\C&D\end{pmatrix}", whole.det())
    emit("ブロック", d, r"\det\begin{pmatrix}A&B\\C&D\end{pmatrix}=\det A\det D-\det B\det C", "真" if whole.det() == a.det() * d_.det() - b.det() * c.det() else "偽")
    k = Matrix(sp.BlockMatrix([[a, b], [zeros(2), d_]])).rank()
    pair("ブロック", d, r"\operatorname{rank}\begin{pmatrix}A&B\\O&D\end{pmatrix}", k, k + 1 if k < 4 else 3)
    kr = sp.kronecker_product(a, b)
    pair("テンソル積", d, r"\det(A\otimes B)", kr.det(), kr.det() + 1)
    pair("テンソル積", d, r"\operatorname{tr}(A\otimes B)", kr.trace(), kr.trace() + 1)
    pair("テンソル積", d, r"\operatorname{rank}(A\otimes B)", kr.rank(), kr.rank() + 1)
    pair("成分ごと", d, r"A\odot B", M(a.multiply_elementwise(b)), M(nudge(a.multiply_elementwise(b))))
    pair("交換子", d, "[A,B]", M(a * b - b * a), M(nudge(a * b - b * a)))
    emit("トレース", d, r"\operatorname{tr}(ABC)=\operatorname{tr}(CAB)", "真")
    emit("トレース", d, r"\operatorname{tr}(ABC)=\operatorname{tr}(ACB)", "真" if (a * b * c).trace() == (a * c * b).trace() else "偽")
    emit("階数の不等式", d, r"\operatorname{rank}(AB)\le\min(\operatorname{rank}A,\operatorname{rank}B)", "真")
    emit("階数の不等式", d, r"\operatorname{rank}(A+B)=\operatorname{rank}A+\operatorname{rank}B", "真" if (a + b).rank() == a.rank() + b.rank() else "偽")
    emit("べき零", d, r"A^2=O", "真" if a * a == zeros(2) else "偽")
    i, j = R.randint(1, 2), R.randint(1, 2)
    pair("成分", d, f"(AB)_{{{i}{j}}}", (a * b)[i - 1, j - 1], (a * b)[i - 1, j - 1] + 1)
    pair("成分", d, f"(A^3)_{{{i},{j}}}", (a**3)[i - 1, j - 1], (a**3)[i - 1, j - 1] - 1)
    both("行列の等式", d, "(A+B)^2=A^2+AB+BA+B^2", "(A+B)^2=A^2+AB+BA+2B^2" if b * b != zeros(2) else "(A+B)^2=A^2+I")
    emit("行列の等式", d, "(A+B)^2=A^2+2AB+B^2", "真" if a * b == b * a else "偽")
    emit("行列の等式", d, "(A-B)(A+B)=A^2-B^2", "真" if a * b == b * a else "偽")


def ordered_rows():
    """固有値の番号・べきの和・マルコフ行列"""
    n = R.choice([2, 3])
    p = regular(n, 0, 2)
    ev = [Q(R.randint(-4, 4), R.choice([1, 1, 2])) for _ in range(n)]
    if R.random() < 0.5:
        ev[0] = ev[-1]
    a = p * sp.diag(*ev) * p.inv()
    s = sorted(ev, reverse=True)
    d = ["A=" + M(a)]
    for k in range(n):
        pair("固有値の番号", d, rf"\lambda_{{{k + 1}}}(A)", L(s[k]), L(s[k] + 1))
    pair("固有値の番号", d, r"\lambda_{\max}(A)", L(s[0]), L(s[0] + Q(1, 2)))
    pair("固有値の番号", d, r"\lambda_{\min}(A)", L(s[-1]), L(s[-1] - 1))
    pair("固有値の番号", d, r"\rho(A)", L(max(map(abs, ev))), L(max(map(abs, ev)) + 1))
    k = R.randint(2, 5)
    pair("べきのトレース", d, rf"\operatorname{{tr}}(A^{k})", L(sum(e**k for e in ev)), L(sum(e**k for e in ev) + 1))
    emit("べきの極限", d, r"\lim_{n\to\infty}A^n=O", "真" if max(map(abs, ev)) < 1 else "偽")
    f, h = Q(R.randint(1, 4), 5), Q(R.randint(1, 4), 5)
    m = Matrix([[1 - f, h], [f, 1 - h]])
    pi_ = [h / (f + h), f / (f + h)]
    d = ["P=" + M(m)]
    pair("マルコフ", d, r"\lim_{n\to\infty}P^n", M(Matrix([[pi_[0]] * 2, [pi_[1]] * 2])), M(Matrix([[pi_[0]] * 2, [pi_[1] + Q(1, 7)] * 2])))
    both("マルコフ", d + ["q=" + M(Matrix(pi_))], "Pq=q", "Pq=2q")
    c = mat(2, 2, 0, 2) + i1 * mat(2, 2, 0, 2)
    d = ["Z=" + M(c)]
    h = c.H * c
    pair("複素行列", d, r"\det Z", L(sp.expand(c.det())), L(sp.expand(c.det()) + 1))
    pair("複素行列", d, r"Z^\dagger Z", M(h.applyfunc(sp.expand)), M(nudge(h.applyfunc(sp.expand))))
    value("複素行列", d, r"\lVert Z\rVert_F", sqrt(sp.expand(h.trace())))
    pair("複素行列", d, r"\operatorname{rank}Z", c.rank(), c.rank() + 1)


def hessian_rows():
    """臨界点とその種類、接平面、陰関数"""
    a, b, c = R.choice([-2, -1, 1, 2]), R.choice([-3, -1, 1, 2]), R.randint(-2, 2)
    p, q = R.randint(-2, 2), R.randint(-2, 2)
    f = sp.expand(a * (x - p) ** 2 + c * (x - p) * (y - q) + b * (y - q) ** 2)
    disc = 4 * a * b - c * c
    d = ["f(x,y)=" + L(f)]
    P = f"({p},{q})"
    both("臨界点", d, rf"\nabla f{P}=0", rf"\nabla f({p + 1},{q})=0" if (2 * a, c) != (0, 0) else rf"\nabla f({p + 1},{q})=0")
    if disc != 0:
        emit("極値の種類", d, rf"\det H_f{P}>0\land f_{{xx}}{P}>0", "真" if disc > 0 and a > 0 else "偽")
        emit("極値の種類", d, rf"H_f{P}\succ0", "真" if disc > 0 and a > 0 else "偽")
        emit("極値の種類", d, rf"\forall x,y\in\mathbb R,\ f(x,y)\ge f{P}", "真" if disc > 0 and a > 0 else "偽")
        emit("極値の種類", d, rf"\det H_f{P}<0", "真" if disc < 0 else "偽")
        both("臨界点", d, rf"\{{(x,y)\in\mathbb R^2\mid\nabla f(x,y)=0\}}=\{{{P}\}}", rf"\{{(x,y)\in\mathbb R^2\mid\nabla f(x,y)=0\}}=\{{({p},{q + 1})\}}")
    if disc > 0 and a > 0:
        num("最小値", d, r"\min_{(x,y)\in\mathbb R^2}f(x,y)", 0)
    # 陰関数の微分 dy/dx = −F_x/F_y、点での値
    F = poly([x, y], 3, 3)
    X, Y = R.randint(-2, 2), R.randint(-2, 2)
    fx, fy = (diff(F, k).subs({x: X, y: Y}) for k in (x, y))
    d = ["F(x,y)=" + L(F)]
    if fy != 0:
        num("陰関数の微分", d, rf"-\frac{{F_x({X},{Y})}}{{F_y({X},{Y})}}", -fx / fy)
        num("陰関数の微分", d, rf"-\frac{{\partial F}}{{\partial x}}({X},{Y})/\frac{{\partial F}}{{\partial y}}({X},{Y})", -fx / fy)
    # 偏微分の積（分数の形）
    A, B = diff(F, x), diff(F, y)
    both("偏微分の積", d, r"\frac{\partial F}{\partial x}\frac{\partial F}{\partial y}=" + L(sp.expand(A * B)), r"\frac{\partial F}{\partial x}\frac{\partial F}{\partial y}=" + L(sp.expand(A * B) + 1))
    both("偏微分の積", d, r"\frac{\partial F}{\partial x}\cdot y+x\cdot\frac{\partial F}{\partial y}=" + L(sp.expand(A * y + x * B)), r"\frac{\partial F}{\partial x}\cdot y+x\cdot\frac{\partial F}{\partial y}=" + L(sp.expand(A * y + x * B) + x))
    # 連鎖律
    gt = [R.choice([t**2, t + 1, 2 * t]), R.choice([t**3, 1 - t, t**2 + t])]
    dv = sp.expand(diff(F.subs({x: gt[0], y: gt[1]}, simultaneous=True), t))
    t0 = R.randint(-1, 2)
    pair("連鎖律", d + ["c(t)=" + T(gt), "h(t)=F(c(t))"], f"h'({t0})", dv.subs(t, t0), dv.subs(t, t0) + 1)
    pair("連鎖律", d + ["c(t)=" + T(gt)], rf"\nabla F(c({t0}))\cdot c'({t0})", dv.subs(t, t0), dv.subs(t, t0) + 1)


def surface_integral_rows():
    a, b = R.randint(1, 3), R.randint(1, 3)
    s, w = symbols("u v", real=True)
    # グラフの面と、円柱・球・回転面
    kinds = [
        ([s, w, a * s + b * w], (0, 1), (0, 1)),
        ([a * cos(w), a * sin(w), s], (0, b), (0, 2 * pi)),
        ([a * sin(s) * cos(w), a * sin(s) * sin(w), a * cos(s)], (0, pi), (0, 2 * pi)),
        ([s * cos(w), s * sin(w), s**2], (0, 1), (0, 2 * pi)),
        ([s, w, s * w], (0, 1), (0, 1)),
    ]
    S, us, vs = R.choice(kinds)
    Su, Sv = [diff(e, s) for e in S], [diff(e, w) for e in S]
    N = [simplify(e) for e in cross(Su, Sv)]
    F = [poly([x, y, z], 1, 1) for _ in range(3)]
    on = {x: S[0], y: S[1], z: S[2]}
    flux = integrate(integrate(sp.expand(sum(f.subs(on, simultaneous=True) * k for f, k in zip(F, N))), (s, *us)), (w, *vs))
    d = ["F(x,y,z)=" + T(F), "S(u,v)=" + T(S)]
    lim = rf"\int_{{{L(vs[0])}}}^{{{L(vs[1])}}}\int_{{{L(us[0])}}}^{{{L(us[1])}}}"
    ds, dt = r"\frac{\partial S}{\partial u}", r"\frac{\partial S}{\partial v}"
    num("流束", d, rf"{lim}F(S(u,v))\cdot\left({ds}\times {dt}\right)\,du\,dv", flux)
    size = sp.simplify(sqrt(simplify(dot(N, N))))
    val = sp.Float(mp.quad(sp.lambdify((s, w), size, "mpmath"), [float(k) for k in us], [float(k) for k in vs])) if S[2] in (s**2, s * w) else None
    row = rf"{lim}\left\lVert {ds}\times {dt}\right\rVert\,du\,dv"
    if val is not None:
        value("曲面積", d[1:], row, val)
        value("曲面積", d[1:], row.replace(ds, "S_u").replace(dt, "S_v"), val)
    else:
        num("曲面積", d[1:], row, integrate(integrate(sp.refine(sp.Abs(simplify(size)), sp.Q.nonnegative(sin(s))).replace(sp.Abs, lambda e: e), (s, *us)), (w, *vs)))
    # 第 1 基本形式の行列式
    E, f, G = dot(Su, Su), dot(Su, Sv), dot(Sv, Sv)
    u0, v0 = Q(R.randint(1, 2)), R.choice([Q(0), pi / 2, Q(1)])
    pt = {s: u0, w: v0}
    pair("基本形式", d[1:], rf"S_u({L(u0)},{L(v0)})\cdot S_v({L(u0)},{L(v0)})", L(simplify(f.subs(pt)) if hasattr(f, "subs") else f), L(simplify(sp.sympify(f).subs(pt)) + 1))
    # グリーン・ガウス
    P, W = poly([x, y], 2, 2), poly([x, y], 2, 2)
    curl = diff(W, x) - diff(P, y)
    circ = integrate(integrate(sp.expand(curl.subs({x: a * r * cos(th), y: a * r * sin(th)}, simultaneous=True) * a * a * r) if curl != 0 else 0, (r, 0, 1)), (th, 0, 2 * pi))
    d = ["F(x,y)=" + T([P, W])]
    num("グリーン", d, rf"\oint_{{x^2+y^2={a * a}}}F\cdot dr", circ)
    G3 = [poly([x, y, z], 1, 2) for _ in range(3)]
    dv = sum(diff(e, k) for e, k in zip(G3, (x, y, z)))
    cube = integrate(integrate(integrate(dv, (x, 0, a)), (y, 0, b)), (z, 0, 1))
    num("ガウス", ["F(x,y,z)=" + T(G3), rf"V=[0,{a}]\times[0,{b}]\times[0,1]"], r"\iiint_V\operatorname{div}F\,dx\,dy\,dz", cube)
    num("ガウス", ["F(x,y,z)=" + T(G3)], rf"\int_0^1\int_0^{b}\int_0^{a}\nabla\cdot F(x,y,z)\,dx\,dy\,dz", cube)


def polar_rows():
    a, b = R.randint(1, 3), R.randint(1, 3)
    al = R.choice([pi / 2, pi, 2 * pi, pi / 3])
    k = R.randint(0, 3)
    num("極座標", [], rf"\int_0^{{{L(al)}}}\int_0^{{{a}}}r^{k}\,r\,dr\,d\theta", al * Q(a ** (k + 2), k + 2))
    num("極座標", [], rf"\iint_{{x^2+y^2\le{a * a}}}(x^2+y^2)\,dx\,dy", pi * Q(a**4, 2))
    num("極座標", [rf"D=\{{(x,y)\mid {a * a}\le x^2+y^2\le{(a + b) ** 2}\}}"], r"\iint_D\frac1{x^2+y^2}\,dx\,dy", 2 * pi * sp.log(Q(a + b, a)))
    num("極座標", [rf"D=\{{(x,y)\mid {a * a}\le x^2+y^2\le{(a + b) ** 2},\ y\ge0\}}"], r"\iint_Dy\,dx\,dy", Q(2, 3) * ((a + b) ** 3 - a**3))
    num("極座標", [], r"\iint_{\mathbb R^2}e^{-%s(x^2+y^2)}\,dx\,dy" % (a if a > 1 else ""), pi / a)
    num("極座標の面積", [], rf"\frac12\int_0^{{2\pi}}({a}(1+\cos\theta))^2\,d\theta", Q(3, 2) * pi * a * a)
    value("極座標の長さ", [rf"r(\theta)={a}(1+\cos\theta)"], r"\int_0^{2\pi}\sqrt{r(\theta)^2+r'(\theta)^2}\,d\theta", 8 * a)
    num("球座標", [], rf"\int_0^{{2\pi}}\int_0^{{\pi}}\int_0^{{{a}}}\rho^2\sin\phi\,d\rho\,d\phi\,d\theta", Q(4, 3) * pi * a**3)
    num("球座標", [r"G(r,\theta,\phi)=(r\sin\theta\cos\phi,r\sin\theta\sin\phi,r\cos\theta)"], rf"\det DG\left({a},\frac\pi6,{b}\right)", Q(a * a, 2))
    m = regular(2, 0, 3)
    num("変数の変換", ["A=" + M(m), r"D=\{(x,y)\mid 0\le %s\le1,\ 0\le %s\le1\}" % (L(m[0, 0] * x + m[0, 1] * y), L(m[1, 0] * x + m[1, 1] * y))], r"\iint_Ddx\,dy", 1 / abs(m.det()))
    # 多角形の面積（靴ひも）・三角形の重心・四面体
    p = [vec(2), vec(2), vec(2)]
    ar = Matrix([[p[1][0] - p[0][0], p[1][1] - p[0][1]], [p[2][0] - p[0][0], p[2][1] - p[0][1]]]).det()
    if ar != 0:
        num("三角形", ["A=" + T(p[0]), "B=" + T(p[1]), "C=" + T(p[2])], r"\frac12\lvert\det(B-A,C-A)\rvert", abs(ar) / 2)
        c = [sum(q[k] for q in p) / 3 for k in (0, 1)]
        pair("三角形", ["A=" + T(p[0]), "B=" + T(p[1]), "C=" + T(p[2])], r"\frac{A+B+C}3", T(c), T(off(c)))
        num("三角形", ["A=" + T(p[0]), "B=" + T(p[1]), "C=" + T(p[2])], r"\lambda(\operatorname{conv}\{A,B,C\})", abs(ar) / 2)


def frenet_rows():
    """微分の分数の形で書いた速度・加速度"""
    c = R.choice([[t, t**2, t**3], [cos(t), sin(t), t], [sp.exp(t), sp.exp(-t), t], [t, t**2, 2 * t], [t**2, t**3, 1 - t]])
    d = ["r(t)=" + T(c)]
    v1, v2 = [diff(e, t) for e in c], [diff(e, t, 2) for e in c]
    w = [simplify(e) for e in cross(v1, v2)]
    a, b = r"\frac{dr}{dt}", r"\frac{d^2r}{dt^2}"
    pair("速度と加速度", d, rf"{a}\times{b}", T(w), T([w[0] + 1, *w[1:]]))
    p = R.randint(-1, 2)
    at = lambda e: simplify(sp.sympify(e).subs(t, p))
    num("速度と加速度", d, rf"r'({p})\cdot r''({p})", at(dot(v1, v2)))
    num("速度と加速度", d, rf"{a}({p})\cdot{b}({p})", at(dot(v1, v2)))
    num("速度と加速度", d, rf"\left.\frac{{d}}{{dt}}\lVert r(t)\rVert^2\right|_{{t={p}}}", at(diff(dot(c, c), t)))
    s = simplify(dot(v1, v2))
    both("速度と加速度", d, rf"r'(t)\cdot r''(t)={L(s)}", rf"r'(t)\cdot r''(t)={L(s + 1)}")
    u1 = [at(e) / sqrt(at(dot(v1, v1))) for e in v1]
    pair("接ベクトル", d, rf"\frac{{r'({p})}}{{\lVert r'({p})\rVert}}", T([simplify(e) for e in u1]), T(off([simplify(e) for e in u1])))
    f, h = R.choice([x**2, sin(x), sp.exp(x)]), R.choice([x**3, cos(x), 1 + x])
    d = ["f(x)=" + L(f), "g(x)=" + L(h)]
    p = R.randint(0, 2)
    at = lambda e: simplify(e.subs(x, p))
    num("積の微分", d, rf"\left.\frac{{df}}{{dx}}\cdot g\right|_{{x={p}}}", at(diff(f, x) * h))
    num("積の微分", d, rf"\int_0^1\frac{{df}}{{dx}}\,g\,dx", integrate(sp.expand(diff(f, x) * h), (x, 0, 1)))
    num("積の微分", d, rf"\int_0^1\frac{{df}}{{dx}}\frac{{dg}}{{dx}}\,dx", integrate(sp.expand(diff(f, x) * diff(h, x)), (x, 0, 1)))


def map_more_rows():
    a = regular(2, 0, 3)
    b = mat(2, 2, 0, 3)
    d = ["f(x,y)=" + T(list(a * Matrix([x, y]))), "g(x,y)=" + T(list(b * Matrix([x, y])))]
    p = vec(2)
    w = list(b * a * Matrix(p))
    pair("合成", d, r"(g\circ f)" + T(p), T(w), T(off(w)))
    pair("合成", d, "g(f" + T(p) + ")", T(w), T(off(w)))
    iv = list(a.inv() * Matrix(p))
    pair("逆写像", d[:1], "f^{-1}" + T(p), T(iv), T(off(iv)))
    ar = abs(a.det())
    num("像の面積", d[:1], r"\lambda(f([0,1]^2))", ar)
    c = vec(2)
    e = d[:1] + [r"h(x,y)=(x+%s,y+%s)" % tuple(map(L, c))]
    emit("線型か", e, r"\forall p,q\in\mathbb R^2,\ h(p+q)=h(p)+h(q)", "偽")
    emit("線型か", e, r"\forall p,q\in\mathbb R^2,\ f(p+q)=f(p)+f(q)", "真")
    bs = [regular(2, 0, 2) for _ in range(2)]
    rep = bs[1].inv() * a * bs[0]
    B, C = ("%s=(%s)" % (n, ",".join(T(m[:, j]) for j in range(2))) for n, m in zip("BC", bs))
    pair("表現行列", d[:1] + [B, C], "[f]_B^C", M(rep), M(nudge(rep)))
    pair("基底の変換", [B, C], "[I]_B^C", M(bs[1].inv() * bs[0]), M(nudge(bs[1].inv() * bs[0])))
    # 部分空間
    n = R.choice([3, 4])
    s1, s2 = low(n, 2, 2), low(n, 2, R.choice([1, 2]))
    span = lambda m: r"\operatorname{span}\{" + ",".join(T(m[:, j]) for j in range(m.cols)) + r"\}"
    if s1.rank() and s2.rank():
        k = s1.row_join(s2).rank()
        d = ["U=" + span(s1), "W=" + span(s2)]
        pair("部分空間", d, r"\dim(U+W)", k, k + 1 if k < n else k - 1)
        m = s1.rank() + s2.rank() - k
        pair("部分空間", d, r"\dim(U\cap W)", m, m + 1)
        pair("部分空間", d, r"\dim U^\perp", n - s1.rank(), n - s1.rank() + 1)
        emit("部分空間", d, r"U\subseteq W", "真" if s2.rank() == k else "偽")
        emit("部分空間", d, r"U=W", "真" if s2.rank() == k == s1.rank() else "偽")
    vs = [vec(3) for _ in range(3)]
    k = Matrix(vs).rank()
    d = [f"{c_}={T(w_)}" for c_, w_ in zip("abc", vs)]
    emit("一次独立", d, r"\{a,b,c\}\text{ は一次独立}", "真" if k == 3 else "偽")
    emit("一次独立", d, r"\forall s,t,u\in\mathbb R,\ sa+tb+uc=0\Rightarrow s=t=u=0", "真" if k == 3 else "偽")


def slider_rows():
    """動く文字と同じ名前のスライダーがある一覧（答えは、スライダーの値に依らない）"""
    q = R.choice(["0.5", "2", "-1.5"])
    a, b = R.randint(1, 3), R.randint(1, 3)
    s = symbols("s", real=True)
    c = R.choice([[a * s, b], [s, s**2], [s, a * s, b], [cos(s), a * sin(s)]])
    d = [f"$s={q}", "r(s)=" + T(c)]
    size = dot(c, c)
    p = R.randint(1, 3)
    v = diff(sqrt(size), s).subs(s, p)
    value("同じ名前のスライダー", d, rf"\left.\frac{{d}}{{ds}}\lVert r(s)\rVert\right|_{{s={p}}}", v)
    num("同じ名前のスライダー", d, rf"\left.\frac{{d}}{{ds}}\lVert r(s)\rVert^2\right|_{{s={p}}}", diff(size, s).subs(s, p))
    value("同じ名前のスライダー", d, rf"\int_0^{b}\lVert r(s)\rVert\,ds", sp.Float(mp.quad(sp.lambdify(s, sqrt(size), "mpmath"), [0, b])))
    num("同じ名前のスライダー", d, rf"\int_0^{b}\lVert r(s)\rVert^2\,ds", integrate(size, (s, 0, b)))
    value("同じ名前のスライダー", d, rf"\int_0^{b}\lVert r'(s)\rVert\,ds", sp.Float(mp.quad(sp.lambdify(s, sqrt(sum(diff(e, s) ** 2 for e in c)), "mpmath"), [0, b])))
    value("同じ名前のスライダー", [f"$k={q}"], rf"\sum_{{k=1}}^{p + 1}\lVert(k,{a})\rVert", sum(sqrt(k * k + a * a) for k in range(1, p + 2)))
    num("同じ名前のスライダー", [f"$k={q}"], rf"\sum_{{k=1}}^{p + 1}\det\begin{{pmatrix}}k&{a}\\{b}&k\end{{pmatrix}}", sum(k * k - a * b for k in range(1, p + 2)))
    num("同じ名前のスライダー", [f"$s={q}"], rf"\int_0^1\operatorname{{tr}}\begin{{pmatrix}}s&{a}\\{b}&s^2\end{{pmatrix}}ds", Q(1, 2) + Q(1, 3))
    num("同じ名前のスライダー", [f"$s={q}"], rf"\int_0^1\lVert(s,{a})\times({b},s)\rVert^2\,ds", integrate((s * s - a * b) ** 2, (s, 0, 1)))


ALL = [slider_rows, decomposition_rows, block_rows, ordered_rows, hessian_rows, surface_integral_rows, polar_rows, frenet_rows, map_more_rows]

if __name__ == "__main__":
    for f in ALL:
        for _ in range(g.TIMES):
            f()
    seen = set()
    for k, (field, text, want, why) in enumerate(g.rows, 1):
        if (text, want) not in seen:
            seen.add((text, want))
            print(k, field, text, want, why, sep="\t")
