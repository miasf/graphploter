r"""検算の表の 3 つ目: 面・線の積分、写像とヤコビアン、重心と慣性、2 次形式と標準形、接平面、行列の族（使い方・欄は generate.py と同じ）"""

import mpmath as mp
import sympy as sp
from sympy import Matrix, Rational as Q, cos, diff, eye, integrate, pi, simplify, sin, sqrt, symbols

import generate as g
from generate import L, M, R, T, both, cross, dot, emit, low, mat, nudge, num, off, pair, poly, regular, r, smooth, t, th, u, v, value, vec, x, y, z

w_ = symbols("w", real=True)


def line_rows():
    a, b = R.randint(1, 3), R.randint(1, 3)
    c = R.choice([[t, t**2], [cos(t), sin(t)], [a * t, b * t], [1 - t, t], [t**2, t**3]])
    F = [poly([x, y], 2, 2), poly([x, y], 2, 2)]
    on = dict(zip((x, y), c))
    I = integrate(sp.expand(sum(sp.sympify(f).subs(on, simultaneous=True) * diff(k, t) for f, k in zip(F, c))), (t, 0, 1))
    d = ["F(x,y)=" + T(F), r"C=\{" + T(c) + r"\mid0\le t\le1\}"]
    num("線積分", d, r"\int_CF\cdot dr", I)
    num("線積分", d[1:], rf"\int_C\left({L(F[0])}\right)dx+\left({L(F[1])}\right)dy", I)
    f = R.choice([x, y, x * y, 1 + x, sp.Integer(1)])
    ds = sqrt(sum(diff(k, t) ** 2 for k in c))
    value("弧長の積分", d[1:], rf"\int_C\left({L(f)}\right)ds", sp.Float(mp.quad(sp.lambdify(t, f.subs(on, simultaneous=True) * ds, "mpmath"), [0, 1])))
    # 保存場
    p = poly([x, y], 3, 3)
    G = [diff(p, x), diff(p, y)]
    val = p.subs(on, simultaneous=True)
    d = ["F(x,y)=" + T(G), d[1]]
    num("保存場", d, r"\int_CF\cdot dr", val.subs(t, 1) - val.subs(t, 0))
    both("保存場", ["p(x,y)=" + L(p), d[0]], r"\nabla p=F", r"\nabla p=2F" if any(G) else r"\nabla p=F+(1,0)")
    # 空間の 1 周: 平面の円
    H = [poly([x, y, z], 1, 1) for _ in range(3)]
    s = [a * cos(t), a * sin(t), sp.Integer(b)]
    on = dict(zip((x, y, z), s))
    J = integrate(sp.expand(sum(sp.sympify(f).subs(on, simultaneous=True) * diff(k, t) for f, k in zip(H, s))), (t, 0, 2 * pi))
    num("線積分", ["F(x,y,z)=" + T(H), "r(t)=" + T(s)], r"\int_0^{2\pi}F(r(t))\cdot r'(t)\,dt", J)
    num("ストークス", ["F(x,y,z)=" + T(H)], rf"\iint_{{x^2+y^2\le{a * a}}}\left(\operatorname{{rot}}F(x,y,{b})\right)\cdot(0,0,1)\,dx\,dy", J)


def flux_rows():
    a = R.randint(1, 3)
    F = [poly([x, y, z], 1, 1) for _ in range(3)]
    dv = sum(diff(f, k) for f, k in zip(F, (x, y, z)))
    # 球面の外向きの流束 = 発散の体積分
    X = [r * sin(th) * cos(v), r * sin(th) * sin(v), r * cos(th)]
    tot = integrate(integrate(integrate(sp.expand(sp.sympify(dv).subs(dict(zip((x, y, z), X)), simultaneous=True) * r**2 * sin(th)), (r, 0, a)), (th, 0, pi)), (v, 0, 2 * pi))
    num("流束", ["F(x,y,z)=" + T(F), rf"S=\{{(x,y,z)\mid x^2+y^2+z^2={a * a}\}}"], r"\iint_SF\cdot dS", tot)
    num("ガウス", ["F(x,y,z)=" + T(F), rf"V=\{{(x,y,z)\mid x^2+y^2+z^2\le{a * a}\}}"], r"\iiint_V\operatorname{div}F\,dx\,dy\,dz", tot)
    f = R.choice([x**2, z**2, x**2 + y**2, sp.Integer(1), z + 1])
    on = {x: a * sin(u) * cos(v), y: a * sin(u) * sin(v), z: a * cos(u)}
    num("面積分", [rf"S=\{{(x,y,z)\mid x^2+y^2+z^2={a * a}\}}"], rf"\iint_S\left({L(f)}\right)dS", integrate(integrate(sp.expand(f.subs(on, simultaneous=True) * a * a * sin(u)), (u, 0, pi)), (v, 0, 2 * pi)))
    # グラフの面積
    b, c = R.randint(1, 3), R.randint(0, 3)
    num("面積分", [rf"S=\{{(x,y,z)\mid z={L(b * x + c * y)},\ 0\le x\le1,\ 0\le y\le{a}\}}"], r"\iint_SdS", a * sqrt(1 + b * b + c * c))


def centroid_rows():
    a, b = R.randint(1, 3), R.randint(1, 3)
    # y = x^n の下の図形
    n = R.randint(1, 3)
    D = [rf"D=\{{(x,y)\mid0\le x\le{a},\ 0\le y\le {L(b * x**n)}\}}"]
    A = integrate(b * x**n, (x, 0, a))
    mx, my = integrate(x * b * x**n, (x, 0, a)), integrate((b * x**n) ** 2 / 2, (x, 0, a))
    num("重心", D, r"\frac{\iint_Dx\,dx\,dy}{\iint_Ddx\,dy}", mx / A)
    num("重心", D, r"\frac{\iint_Dy\,dx\,dy}{\iint_Ddx\,dy}", my / A)
    num("慣性", D, r"\iint_D(x^2+y^2)\,dx\,dy", integrate(integrate(x**2 + y**2, (y, 0, b * x**n)), (x, 0, a)))
    num("パップス", D, r"2\pi\iint_Dy\,dx\,dy", 2 * pi * my)
    # 半円・半球
    num("重心", [rf"D=\{{(x,y)\mid x^2+y^2\le{a * a},\ y\ge0\}}"], r"\frac{\iint_Dy\,dx\,dy}{\iint_Ddx\,dy}", Q(4 * a, 3) / pi)
    num("重心", [rf"V=\{{(x,y,z)\mid x^2+y^2+z^2\le{a * a},\ z\ge0\}}"], r"\frac{\iiint_Vz\,dx\,dy\,dz}{\iiint_Vdx\,dy\,dz}", Q(3 * a, 8))
    # 円柱・円錐
    num("立体", [rf"V=\{{(x,y,z)\mid x^2+y^2\le{a * a},\ 0\le z\le{b}\}}"], r"\iiint_V(x^2+y^2)\,dx\,dy\,dz", pi * Q(a**4 * b, 2))
    num("立体", [rf"V=\{{(x,y,z)\mid \sqrt{{x^2+y^2}}\le z\le{a}\}}"], r"\iiint_Vdx\,dy\,dz", pi * Q(a**3, 3))
    num("立体", [], rf"\int_0^{{{a}}}\int_0^{{{b}}}\int_0^{{x+y}}z\,dz\,dy\,dx", integrate(integrate((x + y) ** 2 / 2, (y, 0, b)), (x, 0, a)))
    # 2 曲線の間
    p, q = sorted(R.sample(range(-2, 4), 2))
    num("面積", [], rf"\int_{{{p}}}^{{{q}}}\left({L(sp.expand((x - p) * (q - x)))}\right)dx", Q((q - p) ** 3, 6))
    num("面積", [rf"D=\{{(x,y)\mid x^2\le y\le {L((p + q) * x - p * q)}\}}"], r"\iint_Ddx\,dy", Q((q - p) ** 3, 6))


def jacobian_rows():
    e = R.choice([[u * v, u / v], [u + v, u * v], [u**2 - v**2, 2 * u * v], [u * cos(v), 2 * u * sin(v)], [sp.exp(u) * v, u - v], [2 * u + v, u - 3 * v]])
    J = simplify(Matrix(2, 2, lambda i, j: diff(e[i], (u, v)[j])).det())
    d = ["x(u,v)=" + L(e[0]), "y(u,v)=" + L(e[1])]
    both("ヤコビアン", d, r"\frac{\partial(x,y)}{\partial(u,v)}=" + L(J), r"\frac{\partial(x,y)}{\partial(u,v)}=" + L(-J if J != 0 else 1))
    both("ヤコビアン", d, r"\begin{vmatrix}\frac{\partial x}{\partial u}&\frac{\partial x}{\partial v}\\\frac{\partial y}{\partial u}&\frac{\partial y}{\partial v}\end{vmatrix}=" + L(J), r"\begin{vmatrix}\frac{\partial x}{\partial u}&\frac{\partial x}{\partial v}\\\frac{\partial y}{\partial u}&\frac{\partial y}{\partial v}\end{vmatrix}=" + L(simplify(J + 1)))
    F, G = ["F(x,y)=" + T([poly([x, y], 2, 2), poly([x, y], 2, 2)]) for _ in range(2)]
    f = [poly([x, y], 2, 2), poly([x, y], 2, 2)]
    h = [poly([x, y], 2, 2), poly([x, y], 2, 2)]
    comp = [sp.expand(sp.sympify(k).subs({x: f[0], y: f[1]}, simultaneous=True)) for k in h]
    p = [R.randint(-2, 2), R.randint(-2, 2)]
    J = Matrix(2, 2, lambda i, j: diff(comp[i], (x, y)[j]).subs({x: p[0], y: p[1]}))
    d = ["f(x,y)=" + T(f), "g(x,y)=" + T(h), "h(x,y)=g(f(x,y))"]
    pair("連鎖律", d, "Dh" + T(p), M(J), M(nudge(J)))
    pair("連鎖律", d[:2], "Dg(f" + T(p) + ")Df" + T(p), M(J), M(nudge(J)))
    # 接平面・法線
    q = smooth([x, y])
    at = lambda e: simplify(sp.sympify(e).subs({x: p[0], y: p[1]}))
    a, b, c = at(q), at(diff(q, x)), at(diff(q, y))
    d = ["f(x,y)=" + L(q), rf"L(x,y)=f({p[0]},{p[1]})+f_x({p[0]},{p[1]})(x-({p[0]}))+f_y({p[0]},{p[1]})(y-({p[1]}))"]
    X = [R.randint(-2, 3), R.randint(-2, 3)]
    num("接平面", d, f"L({X[0]},{X[1]})", simplify(a + b * (X[0] - p[0]) + c * (X[1] - p[1])))
    pair("接平面", d[:1], rf"\left(-f_x({p[0]},{p[1]}),-f_y({p[0]},{p[1]}),1\right)", T([-b, -c, 1]), T([simplify(-b + 1), -c, 1]))


def form_rows():
    n = R.choice([2, 3])
    m = mat(n, n, 0, 2)
    a = m + m.T
    vs = [x, y, z][:n]
    q = sp.expand((Matrix([vs]) * a * Matrix(vs))[0])
    d = ["A=" + M(a), "v=" + M(Matrix(vec(n)))]
    k = Matrix(vec(n))
    d = ["A=" + M(a), "v=" + M(k)]
    num("2 次形式", d, r"v^{\mathsf T}Av", (k.T * a * k)[0])
    pos = a.is_positive_definite
    neg = a.is_negative_definite
    emit("2 次形式", d[:1], r"A\prec0", "真" if neg else "偽")
    if n == 2:
        emit("2 次形式", [], rf"\forall x,y\in\mathbb R,\ {L(q)}\ge0", "真" if a.is_positive_semidefinite else "偽")
        emit("2 次形式", [], rf"\forall x,y\in\mathbb R,\ (x,y)\ne(0,0)\Rightarrow {L(q)}>0", "真" if pos else "偽")
        emit("2 次形式", [], rf"\exists x,y\in\mathbb R,\ {L(q)}<0", "偽" if a.is_positive_semidefinite else "真")
        emit("2 次形式", [], rf"\exists x,y\in\mathbb R,\ {L(q)}=-1", "偽" if a.is_positive_semidefinite else "真")
    # グラム行列・相似の不変量
    b = mat(R.choice([2, 3]), n, 0, 3)
    gm = b.T * b
    num("グラム行列", ["B=" + M(b)], r"\det(B^{\mathsf T}B)", gm.det())
    emit("グラム行列", ["B=" + M(b)], r"B^{\mathsf T}B\succ0", "真" if b.rank() == n else "偽")
    p = regular(n, 0, 2)
    c = p.inv() * a * p
    d = ["A=" + M(a), "P=" + M(p)]
    both("相似", d, r"\operatorname{tr}(P^{-1}AP)=\operatorname{tr}A", r"\operatorname{tr}(P^{-1}AP)=\operatorname{tr}A+1")
    both("相似", d, r"\det(P^{-1}AP)=\det A", r"\det(P^{-1}AP)=\det A+1")
    emit("相似", d, r"P^{-1}AP=A", "真" if c == a else "偽")
    s = mat(2, 2, 0, 3)
    e = s.eigenvals()
    if all(k.is_real for k in e) and len(e) == 2:
        lo, hi = sorted(e, key=lambda k: sp.N(k))
        d = ["A=" + M(s)]
        pair("固有値", d, r"\lambda_1(A)", L(hi), L(simplify(hi + 1)))
        pair("固有値", d, r"\lambda_2(A)", L(lo), L(simplify(lo - 1)))
        pair("固有値", d, r"\lambda_1(A)\lambda_2(A)", L(s.det()), L(s.det() + 1))
    sv = (s.T * s).eigenvals()
    top = max(sv, key=lambda k: sp.N(k))
    value("特異値", ["A=" + M(s)], r"\sigma_{\max}(A)", sqrt(top))
    value("特異値", ["A=" + M(s)], r"\sigma_1(A)\sigma_2(A)", abs(s.det()))
    # 文字の成分
    a, b = R.randint(1, 4), R.randint(1, 4)
    k = symbols("a")
    X = Matrix([[k, a], [b, k]])
    both("文字の成分", ["A=" + M(X)], r"\det A=" + L(X.det()), r"\det A=" + L(X.det() + 1))
    both("文字の成分", ["A=" + M(X)], r"A^2=" + M((X * X).applyfunc(sp.expand)), r"A^2=" + M(nudge((X * X).applyfunc(sp.expand))))


def geometry_rows():
    p = [vec(3) for _ in range(3)]
    n = cross([b - a for a, b in zip(p[0], p[1])], [b - a for a, b in zip(p[0], p[2])])
    d = ["A=" + T(p[0]), "B=" + T(p[1]), "C=" + T(p[2])]
    emit("共線", d, r"(B-A)\times(C-A)=(0,0,0)", "真" if not any(n) else "偽")
    ab, ac = ([b - a for a, b in zip(p[0], q)] for q in p[1:])
    if any(ab) and any(ac):
        value("角", d, r"\angle(B-A,C-A)", sp.acos(dot(ab, ac) / sqrt(dot(ab, ab) * dot(ac, ac))))
        value("角", d, r"\arccos\frac{(B-A)\cdot(C-A)}{\lVert B-A\rVert\lVert C-A\rVert}", sp.acos(dot(ab, ac) / sqrt(dot(ab, ab) * dot(ac, ac))))
    num("距離", d, r"\lVert A-B\rVert", sqrt(dot(ab, ab)))
    num("距離", d, "d(A,B)", sqrt(dot(ab, ab)))
    # ねじれの位置の 2 直線
    a, b = vec(3, 3), vec(3, 3)
    c = cross(a, b)
    if any(c):
        e = [j - i for i, j in zip(p[0], p[1])]
        num("ねじれの位置", d[:2] + ["a=" + T(a), "b=" + T(b)], r"\frac{\lvert(B-A)\cdot(a\times b)\rvert}{\lVert a\times b\rVert}", abs(dot(e, c)) / sqrt(dot(c, c)))
    # 直線と球の交わり
    k = R.randint(1, 5)
    s = R.choice([-1, 1]) * R.randint(1, 5)
    disc = k * k - Q(s * s, 2)
    row = rf"\{{(x,y)\mid x^2+y^2={k * k},\ x+y={s}\}}"
    if disc < 0:
        both("円と直線", [], row + r"=\varnothing", row + r"\ne\varnothing")
    else:
        h = sqrt(disc / 2)
        pts = [[Q(s, 2) + h, Q(s, 2) - h], [Q(s, 2) - h, Q(s, 2) + h]]
        pair("円と直線", [], row, r"\left\{" + ",".join(T(q) for q in pts) + r"\right\}", r"\left\{" + T(pts[0]) + r"\right\}" if h != 0 else r"\varnothing")
    q = [R.randint(-3, 3), R.randint(-3, 3)]
    a, b, c = R.randint(1, 4), R.choice([-3, -1, 1, 2]), R.randint(-5, 5)
    num("点と直線", ["p=" + T(q), rf"l=\{{(x,y)\mid {L(a * x + b * y)}={c}\}}"], "d(p,l)", Q(abs(a * q[0] + b * q[1] - c)) / sqrt(a * a + b * b))
    num("点と円", ["p=" + T(q), rf"C=\{{(x,y)\mid x^2+y^2={k * k}\}}"], "d(p,C)", abs(sqrt(dot(q, q)) - k))
    # 平面の鏡映
    n = vec(3, 2)
    ref = [a - 2 * dot(p[0], n) / dot(n, n) * b for a, b in zip(p[0], n)]
    both("鏡映", ["p=" + T(p[0]), "n=" + T(n), r"q=p-2\frac{p\cdot n}{n\cdot n}n"], "q=" + T(ref), "q=" + T(off(ref)))
    both("鏡映", ["p=" + T(p[0]), "n=" + T(n), r"q=p-2\frac{p\cdot n}{n\cdot n}n"], r"\lVert q\rVert=\lVert p\rVert", r"\lVert q\rVert=\lVert p\rVert+1")


ALL = [line_rows, flux_rows, centroid_rows, jacobian_rows, form_rows, geometry_rows]

if __name__ == "__main__":
    for f in ALL:
        for _ in range(g.TIMES):
            f()
    seen = set()
    for k, (field, text, want, why) in enumerate(g.rows, 1):
        if (text, want) not in seen:
            seen.add((text, want))
            print(k, field, text, want, why, sep="\t")
