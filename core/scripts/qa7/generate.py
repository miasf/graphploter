r"""検算の表を作る: 行列・ベクトル・多変数の微積分・幾何（乱数の種は固定）。

    pip install sympy mpmath
    python3 generate.py [種] [くり返し] > 表.tsv

答えは計算エンジンを使わずに sympy の正確な計算で出す。真の主張には、少しだけ違う主張（係数・符号・1 だけずれた数）を必ず対にする。
欄: 番号 <TAB> 分野 <TAB> 行（LaTeX。;; でつなぐ） <TAB> 答え（真・偽・~値・無） <TAB> 理由
"""

import random
import sys

import sympy as sp
from sympy import Matrix, Rational as Q, cos, diff, eye, integrate, latex, pi, simplify, sin, sqrt, symbols, zeros

R = random.Random(int(sys.argv[1]) if len(sys.argv) > 1 else 7)
TIMES = int(sys.argv[2]) if len(sys.argv) > 2 else 12
rows = []
x, y, z, t, s, u, v = symbols("x y z t s u v", real=True)
r = symbols("r", nonnegative=True)
th = symbols("theta", real=True)


def L(e):
    return latex(sp.sympify(e)).replace(r"\log", r"\ln")


def M(m):
    return r"\begin{pmatrix}" + r"\\".join("&".join(L(m[i, j]) for j in range(m.cols)) for i in range(m.rows)) + r"\end{pmatrix}"


def T(p):
    return r"\left(" + ",".join(L(c) for c in p) + r"\right)"


def emit(field, defs, row, want, why=""):
    rows.append((field, ";;".join([*defs, row]), want, str(why).replace("\n", " ")))


def pair(field, defs, left, right, wrong, why=""):
    """正しい等式と、少し違う等式"""
    emit(field, defs, f"{left}={right}", "真", why)
    emit(field, defs, f"{left}={wrong}", "偽", f"正しくは {right}")


def both(field, defs, true, false, why=""):
    emit(field, defs, true, "真", why)
    emit(field, defs, false, "偽", why)


def value(field, defs, row, e):
    e = sp.N(e, 25)
    a, b = e.as_real_imag()
    emit(field, defs, row, f"~{float(a)!r}" + (f",{float(b)!r}" if b != 0 else ""))


def num(field, defs, left, e, why=""):
    """値の行と、正しい・少し違う等式の 3 行"""
    e = simplify(e)
    value(field, defs, left, e)
    off = R.choice([e + 1, -e if e != 0 else e - 1, e + Q(1, 2), e * Q(3, 2) if e != 0 else e + 2])
    pair(field, defs, left, L(e), L(off), why)


def entry(q=0.25, a=4):
    n = R.randint(-a, a)
    return Q(n, R.choice([2, 3])) if R.random() < q else Q(n)


def mat(n, m, q=0.2, a=4):
    return Matrix(n, m, lambda i, j: entry(q, a))


def low(n, m, k, a=2):
    """階数が k 以下の行列（わざと退化させる）"""
    return mat(n, k, 0, a) * mat(k, m, 0, a) if k else zeros(n, m)


def any_mat():
    n, m = R.choice([(1, 3), (3, 1), (2, 2), (2, 3), (3, 2), (3, 3), (3, 4), (4, 3), (4, 4), (1, 1 + R.randint(1, 3))])
    return low(n, m, R.randint(0, min(n, m))) if R.random() < 0.75 else mat(n, m)


def regular(n, q=0.1, a=3):
    while True:
        m = mat(n, n, q, a)
        if m.det() != 0:
            return m


def nudge(m):
    """1 つの成分だけを変えた行列"""
    m = m.as_mutable()
    i, j = R.randrange(m.rows), R.randrange(m.cols)
    m[i, j] = -m[i, j] if m[i, j] != 0 and R.random() < 0.5 else m[i, j] + R.choice([1, -1])
    return m


def vec(n, a=4, q=0.0):
    while True:
        p = [entry(q, a) for _ in range(n)]
        if any(p):
            return p


def dot(a, b):
    return sum(p * q for p, q in zip(a, b))


def cross(a, b):
    return list(Matrix(a).cross(Matrix(b)))


def off(p):
    p = list(p)
    k = R.randrange(len(p))
    p[k] = -p[k] if p[k] != 0 and R.random() < 0.5 else p[k] + 1
    return p


# ---- 行列 ----

def rank_rows():
    a = any_mat()
    k = a.rank()
    d = ["A=" + M(a)]
    wrong = k + 1 if k == 0 or R.random() < 0.5 else k - 1
    pair("階数", d, r"\operatorname{rank}A", k, wrong)
    pair("核の次元", d, r"\dim\ker A", a.cols - k, a.cols - k + 1)
    pair("像の次元", d, r"\dim\operatorname{Im}A", k, wrong)
    pair("階数", d, r"\operatorname{rank}(A^{\mathsf T}A)", k, wrong)
    value("階数", d, r"\operatorname{rank}A", k)
    # 核・像
    ns = a.nullspace()
    if ns:
        w = sum((R.choice([1, 2, -1]) * n for n in ns), zeros(a.cols, 1))
        both("核", d, T(w) + r"\in\ker A", T(vec(a.cols)) + r"\notin\ker A" if a.rank() == 0 else T(next(p for p in iter(lambda: vec(a.cols), 0) if any(a * Matrix(p)))) + r"\in\ker A")
        span = ",".join(T(n) for n in ns)
        emit("核", d, r"\ker A=\operatorname{span}\{" + span + r"\}", "真")
        if a.rank():
            bad = next(p for p in iter(lambda: vec(a.cols), 0) if any(a * Matrix(p)))
            emit("核", d, r"\ker A=\operatorname{span}\{" + ",".join([T(bad)] + [T(n) for n in ns[1:]]) + r"\}", "偽")
    else:
        both("核", d, r"\ker A=\{0\}", r"\ker A\ne\{0\}")
    b = a * Matrix(vec(a.cols))
    emit("像", d, T(b) + r"\in\operatorname{Im}A", "真")
    c = vec(a.rows)
    emit("像", d, T(c) + r"\in\operatorname{Im}A", "真" if a.row_join(Matrix(c)).rank() == k else "偽")
    emit("解", d + ["b=" + M(Matrix(c))], r"\operatorname{rank}\begin{pmatrix}A&b\end{pmatrix}=\operatorname{rank}A", "真" if a.row_join(Matrix(c)).rank() == k else "偽")
    emit("解", d, r"\exists x\in\mathbb R^" + str(a.cols) + r",\ Ax=" + M(Matrix(c)), "真" if a.row_join(Matrix(c)).rank() == k else "偽")


def det_rows():
    n = R.choice([2, 2, 3, 3, 4])
    a, b = mat(n, n), mat(n, n, 0)
    if R.random() < 0.3:
        a = low(n, n, n - 1)
    d = ["A=" + M(a), "B=" + M(b)]
    k = R.choice([2, -2, 3, Q(1, 2)])
    num("行列式", d, r"\det A", a.det())
    num("行列式", d, r"\det(AB)", (a * b).det())
    num("行列式", d, r"\det(A+B)", (a + b).det())
    num("行列式", d, rf"\det\left({L(k)}A\right)", k**n * a.det())
    both("行列式の公式", d, r"\det(AB)=\det A\det B", r"\det(AB)=\det A\det B+1")
    both("行列式の公式", d, rf"\det\left({L(k)}A\right)=\left({L(k)}\right)^{{{n}}}\det A", rf"\det\left({L(k)}A\right)=\left({L(k)}\right)^{{{n}}}\det A-1")
    emit("行列式の公式", d, rf"\det\left({L(k)}A\right)={L(k)}\det A", "真" if a.det() == 0 else "偽")
    emit("行列式の公式", d, r"\det(A+B)=\det A+\det B", "真" if (a + b).det() == a.det() + b.det() else "偽")
    pair("余因子", d, r"\operatorname{adj}(A)", M(a.adjugate()), M(nudge(a.adjugate())))
    pair("トレース", d, r"\operatorname{tr}(AB)", L((a * b).trace()), L((a * b).trace() + 1))
    pair("トレース", d, r"\operatorname{tr}(A^2)", L((a * a).trace()), L((a * a).trace() - 1))
    both("交換", d, r"\operatorname{tr}(AB-BA)=0", r"\operatorname{tr}(AB+BA)=2\operatorname{tr}(AB)+1")
    emit("交換", d, "AB=BA", "真" if a * b == b * a else "偽")
    both("転置", d, r"(AB)^{\mathsf T}=B^{\mathsf T}A^{\mathsf T}", r"(AB)^{\mathsf T}=B^{\mathsf T}A^{\mathsf T}+E_{12}")


def inverse_rows():
    n = R.choice([2, 2, 3])
    a, b = regular(n), regular(n)
    d = ["A=" + M(a), "B=" + M(b)]
    pair("逆行列", d, "A^{-1}", M(a.inv()), M(nudge(a.inv())))
    pair("逆行列", d, "A^{-2}", M(a.inv() ** 2), M(nudge(a.inv() ** 2)))
    pair("べき", d, "A^3", M(a**3), M(nudge(a**3)))
    emit("逆行列", d, "(AB)^{-1}=B^{-1}A^{-1}", "真")
    emit("逆行列", d, "(AB)^{-1}=A^{-1}B^{-1}", "真" if a * b == b * a else "偽")
    emit("逆行列", d, "(A+B)^{-1}=A^{-1}+B^{-1}", "偽") if (a + b).det() != 0 else emit("逆行列", d, r"\det(A+B)=0", "真")
    c = vec(n)
    w = a.inv() * Matrix(c)
    pair("解", d, "A^{-1}" + M(Matrix(c)), M(w), M(nudge(w)))
    pair("行列式", d, r"\det(A^{-1})", L(1 / a.det()), L(-1 / a.det()))
    # 特異な行列に逆行列は無い
    e = low(n, n, n - 1)
    value_none = ["S=" + M(e)]
    emit("逆行列が無い", value_none, r"\det(S^{-1})", "無")
    emit("逆行列が無い", value_none, r"\exists X\in\mathbb R^{%d\times%d},\ SX=I" % (n, n), "偽")


def jordan():
    """固有値の分かっている行列（対角化できるもの・できないもの）"""
    n = R.choice([2, 2, 3])
    evs = [R.randint(-3, 3) for _ in range(n)]
    if R.random() < 0.6:
        evs[1] = evs[0]
    j = sp.diag(*evs)
    if evs[0] == evs[1] and R.random() < 0.6:
        j[0, 1] = 1
    while True:
        p = mat(n, n, 0, 2)
        if abs(p.det()) in (1, 2):
            return p * j * p.inv(), j, p


def eigen_rows():
    a, j, p = jordan()
    n = a.rows
    evs = [j[i, i] for i in range(n)]
    d = ["A=" + M(a)]
    ok = a.is_diagonalizable()
    e = R.choice(evs)
    f = next(k for k in range(9) if k not in evs)
    pair("固有値", d, rf"\det(A-{L(e)}I)" if e >= 0 else rf"\det(A+{L(-e)}I)", 0, 1)
    pair("固有値", d, rf"\det(A-{f}I)", L((a - f * eye(n)).det()), L((a - f * eye(n)).det() + 1))
    both("固有ベクトル", d + ["p=" + M(p[:, 0])], f"Ap={evs[0]}p", f"Ap={evs[0] + 1}p")
    both("固有ベクトル", d, rf"\exists w\in\mathbb R^{n},\ w\ne0\land Aw={e}w", rf"\exists w\in\mathbb R^{n},\ w\ne0\land Aw={f}w")
    num("スペクトル半径", d, r"\rho(A)", max(abs(k) for k in evs))
    g = a.cols - (a - e * eye(n)).rank()
    pair("固有空間", d, rf"\dim\ker(A-({e})I)", g, g + 1)
    lam = symbols("lambda")
    c = sp.expand((lam * eye(n) - a).det())
    pair("固有多項式", d, r"\det(\lambda I-A)", L(c), L(c + R.choice([1, lam])))
    pair("固有値の和", d, r"\operatorname{tr}A", sum(evs), sum(evs) + 1)
    pair("固有値の集合", d, r"\{\lambda\in\mathbb R\mid\det(A-\lambda I)=0\}", r"\{" + ",".join(str(k) for k in sorted(set(evs))) + r"\}", r"\{" + ",".join(str(k) for k in sorted({*evs, f})) + r"\}")
    good, bad = r"A\text{ は対角化可能である}", r"A\text{ は対角化できない}"
    both("対角化できるか", d, *((good, bad) if ok else (bad, good)))
    both("対角化できるか", d, rf"\exists P\in GL_{n}(\mathbb R),\ P^{{-1}}AP={M(j)}", rf"\exists P\in GL_{n}(\mathbb R),\ P^{{-1}}AP={M(j + sp.diag(*([1] + [0] * (n - 1))))}")
    both("対角化できるか", d + ["P=" + M(p)], rf"P^{{-1}}AP={M(j)}", rf"P^{{-1}}AP={M(nudge(j))}")
    both("ケイリー・ハミルトン", d, *[(f"A^2-({a.trace()})A+({a.det() + k})I=O" if n == 2 else f"A^3-({a.trace()})A^2+({(a.trace()**2 - (a * a).trace()) / 2})A-({a.det() + k})I=O") for k in (0, 1)])
    # 指数
    ex = simplify((p * (t * j).exp() * p.inv()))
    e1 = ex.subs(t, 1).applyfunc(sp.expand)
    i, k = R.randrange(n), R.randrange(n)
    pair("指数", d, rf"(e^A)_{{{i + 1}{k + 1}}}", L(e1[i, k]), L(e1[i, k] + 1))
    pair("指数", d, "e^A", M(e1), M(nudge(e1)))
    pair("指数", d, "e^{tA}", M(ex.applyfunc(sp.expand)), M(nudge(ex.applyfunc(sp.expand))))
    pair("指数", d, r"\det(e^A)", rf"e^{{{sum(evs)}}}", rf"e^{{{sum(evs) + 1}}}")
    emit("指数", d, r"\operatorname{tr}(e^A)=" + L(sum(sp.exp(k) for k in evs)), "真")


def symmetric_rows():
    n = R.choice([2, 2, 3])
    m = mat(n, n, 0, 3)
    a = m + m.T if R.random() < 0.5 else m.T * m
    if n == 3 and R.random() < 0.4:
        w = Matrix(vec(3, 2))
        a = w * w.T
    ev = sorted((sp.re(sp.N(k, 30)) for k, c in a.eigenvals().items() for _ in range(c)))
    d = ["A=" + M(a)]
    tiny = 1e-15
    pos = a.is_positive_definite
    semi = a.is_positive_semidefinite
    emit("定値", d, r"A\succ0", "真" if pos else "偽", ev)
    emit("定値", d, r"A\succeq0", "真" if semi else "偽", ev)
    emit("定値", d, rf"\forall x\in\mathbb R^{n},\ x\ne0\Rightarrow x^{{\mathsf T}}Ax>0", "真" if pos else "偽", ev)
    emit("定値", d, rf"\forall x\in\mathbb R^{n},\ x^{{\mathsf T}}Ax\ge0", "真" if semi else "偽", ev)
    value("最大の固有値", d, r"\lambda_{\max}(A)", ev[-1])
    value("最大の固有値", d, r"\lambda_{\min}(A)", ev[0] if abs(ev[0]) > tiny else 0)
    value("ノルム", d, r"\lVert A\rVert_2", max(abs(ev[0]), abs(ev[-1])))
    if n == 2:
        q = sp.expand((Matrix([[x, y]]) * a * Matrix([x, y]))[0])
        e2 = sorted(a.eigenvals(), key=lambda k: sp.N(k))
        num("条件付き最大", ["f(x,y)=" + L(q)], r"\max_{x^2+y^2=1}f(x,y)", e2[-1])
        num("条件付き最大", ["f(x,y)=" + L(q)], r"\min_{x^2+y^2=1}f(x,y)", e2[0])
    b = mat(R.choice([2, 3]), R.choice([2, 3]), 0, 3)
    num("ノルム", ["B=" + M(b)], r"\lVert B\rVert_F", sqrt((b.T * b).trace()))
    num("ノルム", ["B=" + M(b)], r"\lVert B\rVert_1", max(sum(abs(c) for c in b[:, k]) for k in range(b.cols)))
    num("ノルム", ["B=" + M(b)], r"\lVert B\rVert_\infty", max(sum(abs(c) for c in b[k, :]) for k in range(b.rows)))


# ---- ベクトル ----

def vector_rows():
    n = R.choice([2, 3, 3, 4])
    a, b, c = vec(n, 4, 0.1), vec(n), vec(n)
    d = ["a=" + T(a), "b=" + T(b), "c=" + T(c)]
    num("内積", d, r"a\cdot b", dot(a, b))
    num("内積", d, r"\langle a+b,c\rangle", dot(a, c) + dot(b, c))
    num("長さ", d, r"\lVert a\rVert", sqrt(dot(a, a)))
    num("長さ", d, r"\lVert a-b\rVert^2", dot(a, a) - 2 * dot(a, b) + dot(b, b))
    pr = [dot(a, b) / dot(a, a) * k for k in a]
    pair("射影", d, r"\operatorname{proj}_ab", T(pr), T(off(pr)))
    pair("射影", d, r"\frac{a\cdot b}{\lVert a\rVert^2}a", T(pr), T(off(pr)))
    w = [q - p for p, q in zip(pr, b)]
    both("直交化", d + [r"p=b-\frac{\langle a,b\rangle}{\langle a,a\rangle}a"], "p=" + T(w), "p=" + T(off(w)))
    both("直交化", d + [r"p=b-\frac{\langle a,b\rangle}{\langle a,a\rangle}a"], r"p\cdot a=0", r"p\cdot a=1")
    emit("直交", d, r"a\perp b", "真" if dot(a, b) == 0 else "偽")
    emit("平行", d, r"a\parallel b", "真" if Matrix([a, b]).rank() < 2 else "偽")
    cosv = dot(a, b) / sqrt(dot(a, a) * dot(b, b))
    value("角", d, r"\angle(a,b)", sp.acos(cosv))
    num("角", d, r"\frac{a\cdot b}{\lVert a\rVert\lVert b\rVert}", cosv)
    k = Matrix([a, b, c]).rank()
    pair("張る空間", d, r"\dim\operatorname{span}\{a,b,c\}", k, k + 1 if R.random() < 0.5 or k == 0 else k - 1)
    both("不等式", d, r"\lvert a\cdot b\rvert\le\lVert a\rVert\lVert b\rVert", r"\lVert a+b\rVert>\lVert a\rVert+\lVert b\rVert")
    if n == 3:
        q = cross(a, b)
        pair("外積", d, r"a\times b", T(q), T(off(q)))
        num("外積", d, r"\lVert a\times b\rVert", sqrt(dot(q, q)))
        num("三重積", d, r"a\cdot(b\times c)", dot(a, cross(b, c)))
        num("三重積", d, r"\det(a,b,c)", dot(a, cross(b, c)))
        w = cross(a, cross(b, c))
        pair("三重積", d, r"a\times(b\times c)", T(w), T(off(w)))
        both("三重積", d, r"a\times(b\times c)=(a\cdot c)b-(a\cdot b)c", r"a\times(b\times c)=(a\cdot c)b-(a\cdot b)c+a")
        emit("三重積", d, r"(a\times b)\times c=a\times(b\times c)", "真" if cross(cross(a, b), c) == w else "偽")


def plane_rows():
    n, p, q, m = vec(3, 3), vec(3), vec(3), vec(3, 3)
    k, h = R.randint(-4, 4), R.randint(-4, 4)
    lhs = lambda w, vs=(x, y, z): L(dot(w, vs))
    pl = rf"\{{(x,y,z)\in\mathbb R^3\mid {lhs(n)}={k}\}}"
    d = ["n=" + T(n), "p=" + T(p), "q=" + T(q)]
    dist = abs(dot(n, p) - k) / sqrt(dot(n, n))
    num("点と平面", d, rf"\frac{{\lvert n\cdot p-({k})\rvert}}{{\lVert n\rVert}}", dist)
    num("点と平面", ["p=" + T(p), "H=" + pl], "d(p,H)", dist)
    if len([c for c in n if c]) >= 1:
        value("点と平面", [], rf"\min\{{(x-({p[0]}))^2+(y-({p[1]}))^2+(z-({p[2]}))^2\mid {lhs(n)}={k}\}}", dist**2)
    num("点と直線", d, r"\frac{\lVert(p-q)\times n\rVert}{\lVert n\rVert}", sqrt(dot(cross([a - b for a, b in zip(p, q)], n), cross([a - b for a, b in zip(p, q)], n)) / dot(n, n)))
    foot = [c - (dot(n, p) - k) / dot(n, n) * w for c, w in zip(p, n)]
    both("足", ["H=" + pl], T(foot) + r"\in H", T([foot[0] + (1 if n[0] else 0), foot[1] + (1 if not n[0] and n[1] else 0), foot[2] + (1 if not n[0] and not n[1] else 0)]) + r"\in H")
    # 平面どうし・3 枚の平面・直線
    emit("平面の交わり", ["H=" + pl, rf"K=\{{(x,y,z)\in\mathbb R^3\mid {lhs(m)}={h}\}}"], r"H\cap K=\varnothing", "真" if Matrix([n, m]).rank() < 2 and Matrix([n + [k], m + [h]]).rank() == 2 else "偽")
    a = regular(3, 0, 3)
    c = vec(3)
    w = list(a.inv() * Matrix(c))
    eq = r",\ ".join(f"{lhs(list(a[i, :]))}={c[i]}" for i in range(3))
    pair("平面の交わり", [], rf"\{{(x,y,z)\mid {eq}\}}", r"\{" + T(w) + r"\}", r"\{" + T(off(w)) + r"\}")
    dd = vec(3, 3)
    if dot(dd, n):
        tt = (k - dot(n, q)) / dot(dd, n)
        g = [b + tt * e for b, e in zip(q, dd)]
        line = r"\{" + T([b + t * e for b, e in zip(q, dd)]) + r"\mid t\in\mathbb R\}"
        pair("直線と平面", ["H=" + pl, "l=" + line], r"H\cap l", r"\{" + T(g) + r"\}", r"\{" + T(off(g)) + r"\}")
    # 2 平面の角、三角形の面積、四面体の体積
    num("平面の角", ["n=" + T(n), "m=" + T(m)], r"\frac{\lvert n\cdot m\rvert}{\lVert n\rVert\lVert m\rVert}", abs(dot(n, m)) / sqrt(dot(n, n) * dot(m, m)))
    e, f, g = ([i - j for i, j in zip(w_, q)] for w_ in (p, n, m))
    dq = ["A=" + T(q), "B=" + T(p), "C=" + T(n), "D=" + T(m)]
    ar = cross(e, f)
    num("面積", dq, r"\frac12\lVert(B-A)\times(C-A)\rVert", sqrt(dot(ar, ar)) / 2)
    num("体積", dq, r"\frac16\lvert\det(B-A,C-A,D-A)\rvert", abs(dot(ar, g)) / 6)


# ---- 多変数の微分 ----

def poly(vs, terms=3, deg=3):
    e = 0
    for _ in range(terms):
        m = 1
        for w in vs:
            m *= w ** R.choice([0, 1, 1, 2, deg] if len(vs) < 3 else [0, 0, 1, 1, 2])
        e += R.choice([-3, -2, -1, 1, 2, 3]) * m
    return e if e != 0 and e.free_symbols else poly(vs, terms, deg)


def smooth(vs):
    e = poly(vs, 2, 3)
    if R.random() < 0.5:
        a = R.choice([sum(vs), vs[0] * vs[1], vs[0] - 2 * vs[1], vs[0] ** 2 + vs[1]])
        e += R.choice([1, 2, -1]) * R.choice([sin, cos, sp.exp, lambda k: sp.log(1 + k**2), lambda k: 1 / (1 + k**2)])(a)
    return e


def calculus_rows():
    n = R.choice([2, 3, 3])
    vs = [x, y, z][:n]
    names = ",".join(map(str, vs))
    f = smooth(vs)
    p = [Q(R.randint(-2, 2)) for _ in vs]
    at = lambda e: simplify(sp.sympify(e).subs(dict(zip(vs, p)), simultaneous=True))
    P = T(p)
    d = [f"f({names})=" + L(f)]
    grad = [diff(f, w) for w in vs]
    g = [at(e) for e in grad]
    pair("勾配", d, r"\nabla f" + P, T(g), T(off(g)))
    sym = T(grad)
    pair("勾配の式", d, rf"\nabla f({names})", sym, T([grad[0] + 1, *grad[1:]]))
    w = R.choice([v_ for v_ in vs])
    q = R.choice(vs)
    num("偏微分", d, rf"\frac{{\partial^2f}}{{\partial {w}\partial {q}}}" + P, at(diff(f, w, q)))
    num("ラプラシアン", d, r"\Delta f" + P, at(sum(diff(f, k, 2) for k in vs)))
    h = Matrix(n, n, lambda i, j: at(diff(f, vs[i], vs[j])))
    pair("ヘッセ行列", d, "H_f" + P, M(h), M(nudge(h)))
    num("ヘッセ行列", d, r"\det H_f" + P, h.det())
    a = vec(n, 3)
    pair("方向微分", d + ["a=" + T(a)], r"\nabla f" + P + r"\cdot a", L(simplify(dot(g, a))), L(simplify(dot(g, a)) + 1))
    value("方向微分", d, r"\lim_{h\to0}\frac{f" + T([c + symbols("h") * e for c, e in zip(p, a)]) + "-f" + P + "}h", dot(g, a))
    F = [smooth(vs) if R.random() < 0.4 else poly(vs, 2, 2) for _ in vs]
    dF = [f"F({names})=" + T(F)]
    div = sum(diff(e, k) for e, k in zip(F, vs))
    num("発散", dF, r"\operatorname{div}F" + P, at(div))
    num("発散", dF, r"\nabla\cdot F" + P, at(div))
    J = Matrix(n, n, lambda i, j: at(diff(F[i], vs[j])))
    pair("ヤコビ行列", dF, "J_F" + P, M(J), M(nudge(J)))
    num("ヤコビ行列", dF, r"\det DF" + P, J.det())
    if n == 3:
        c = [diff(F[2], y) - diff(F[1], z), diff(F[0], z) - diff(F[2], x), diff(F[1], x) - diff(F[0], y)]
        cp = [at(e) for e in c]
        pair("回転", dF, r"\operatorname{rot}F" + P, T(cp), T(off(cp)))
        pair("回転", dF, r"\nabla\times F" + P, T(cp), T(off(cp)))
        emit("恒等式", dF, r"\operatorname{div}(\operatorname{rot}F)=0", "真")
        emit("恒等式", dF, r"\operatorname{rot}F=0", "真" if all(simplify(e) == 0 for e in c) else "偽")
        emit("恒等式", dF + d, r"\nabla\times(\nabla f)=0", "真")
        both("恒等式", dF + d, r"\operatorname{div}(fF)=\nabla f\cdot F+f\operatorname{div}F", r"\operatorname{div}(fF)=\nabla f\cdot F-f\operatorname{div}F" if simplify(f * div) != 0 else r"\operatorname{div}(fF)=\nabla f\cdot F+1")
        # 2 次の項の交換
        both("恒等式", d, r"\nabla\cdot(\nabla f)=\Delta f", r"\nabla\cdot(\nabla f)=\Delta f+1")


def extremum_rows():
    a, b = R.randint(-3, 3) or 1, R.randint(-3, 3) or 2
    k = R.choice([1, 2, 3])
    m = sqrt(a * a + b * b) * k
    f = a * x + b * y
    d = ["f(x,y)=" + L(f)]
    num("条件付き最大", d, rf"\max_{{x^2+y^2={k * k}}}f(x,y)", m)
    num("条件付き最大", d, rf"\min\{{f(x,y)\mid x^2+y^2\le{k * k}\}}", -m)
    # 長方形の上の 2 次関数（内点・辺・角を全部比べる）
    q = R.choice([1, 2, -1]) * x**2 + R.choice([1, 2, -1, 3]) * y**2 + R.choice([-2, -1, 0, 1, 2]) * x * y + R.randint(-2, 2) * x + R.randint(-2, 2) * y
    box = [(R.randint(-2, 0), R.randint(1, 3)) for _ in range(2)]
    cand = [(i, j) for i in box[0] for j in box[1]]
    for w, o, bw, bo in ((x, y, box[0], box[1]), (y, x, box[1], box[0])):
        for e in bo:
            for c in sp.solve(diff(q.subs(o, e), w), w):
                if bw[0] <= c <= bw[1]:
                    cand.append((c, e) if w is x else (e, c))
    for c in sp.solve([diff(q, x), diff(q, y)], [x, y], dict=True):
        if x in c and y in c and c[x].is_number and box[0][0] <= c[x] <= box[0][1] and box[1][0] <= c[y] <= box[1][1]:
            cand.append((c[x], c[y]))
    vals = [q.subs({x: i, y: j}) for i, j in cand]
    d = ["g(x,y)=" + L(q)]
    D = rf"(x,y)\in[{box[0][0]},{box[0][1]}]\times[{box[1][0]},{box[1][1]}]"
    num("長方形の最大", d, rf"\max_{{{D}}}g(x,y)", max(vals))
    num("長方形の最大", d, rf"\min_{{{D}}}g(x,y)", min(vals))
    # 直線の上の最小（ラグランジュ）、楕円の上の積
    c = R.randint(1, 6)
    num("条件付き最大", [], rf"\min\{{x^2+y^2\mid {L(f)}={c}\}}", Q(c * c, a * a + b * b))
    A, B = R.randint(1, 3), R.randint(1, 3)
    num("条件付き最大", [], rf"\max\left\{{xy\mid \frac{{x^2}}{{{A * A}}}+\frac{{y^2}}{{{B * B}}}=1\right\}}", Q(A * B, 2))
    w = vec(3, 3)
    num("条件付き最大", [], rf"\max_{{x^2+y^2+z^2=1}}\left({L(dot(w, [x, y, z]))}\right)", sqrt(dot(w, w)))
    # 臨界点の種類
    h = Matrix([[diff(q, i, j) for i in (x, y)] for j in (x, y)])
    both("臨界点", d, rf"\det H_g(1,1)={h.det()}", rf"\det H_g(1,1)={-h.det() if h.det() else 1}")


# ---- 曲線・面・立体 ----

def curve_rows():
    a, b = R.randint(1, 4), R.randint(1, 4)
    kind = R.randrange(5)
    c, T0, T1 = [
        ([a * cos(t), a * sin(t), b * t], 0, 2 * pi),
        ([t, t**2 * Q(a, 2), t**3 * Q(b, 3)], 0, 1),
        ([sp.exp(t) * cos(t), sp.exp(t) * sin(t), sp.exp(t)], 0, 1),
        ([a * cos(t), b * sin(t), 0], 0, 2 * pi),
        ([3 * t, 3 * t**2, 2 * t**3], 0, a),
    ][kind]
    d = ["r(t)=" + T(c)]
    c1, c2, c3 = ([diff(e, t, k) for e in c] for k in (1, 2, 3))
    speed = sqrt(simplify(dot(c1, c1)))
    if kind in (0, 2, 4):
        num("曲線の長さ", d, rf"\int_{{{L(T0)}}}^{{{L(T1)}}}\lVert r'(t)\rVert\,dt", integrate(sp.factor(speed).subs(sqrt((2 * t**2 + 1) ** 2), 2 * t**2 + 1) if kind != 4 else 3 + 6 * t**2, (t, T0, T1)))
    else:
        value("曲線の長さ", d, rf"\int_{{{L(T0)}}}^{{{L(T1)}}}\lVert r'(t)\rVert\,dt", sp.Integral(speed, (t, T0, T1)).evalf(20))
    p0 = R.choice([Q(0), Q(1)] if kind in (1, 4) else [Q(0), pi / 2, pi])
    at = lambda e: [simplify(k.subs(t, p0)) for k in e]
    v1, v2, v3 = at(c1), at(c2), at(c3)
    w = cross(v1, v2)
    P = L(p0)
    kap = sqrt(dot(w, w)) / sqrt(dot(v1, v1)) ** 3
    num("曲率", d, rf"\frac{{\lVert r'({P})\times r''({P})\rVert}}{{\lVert r'({P})\rVert^3}}", kap)
    num("曲率", d, rf"\kappa({P})", kap)
    if dot(w, w) != 0:
        tau = dot(w, v3) / dot(w, w)
        num("捩率", d, rf"\frac{{(r'({P})\times r''({P}))\cdot r'''({P})}}{{\lVert r'({P})\times r''({P})\rVert^2}}", tau)
        num("捩率", d, rf"\tau({P})", tau)
    f = poly([x], 2, 3)
    p1 = R.randint(-1, 2)
    num("曲率", ["f(x)=" + L(f)], rf"\frac{{\lvert f''({p1})\rvert}}{{(1+f'({p1})^2)^{{3/2}}}}", abs(diff(f, x, 2).subs(x, p1)) / (1 + diff(f, x).subs(x, p1) ** 2) ** Q(3, 2))
    # 線積分
    g = [poly([x, y], 2, 2), poly([x, y], 2, 2)]
    e = sum(k.subs({x: a * cos(t), y: b * sin(t)}, simultaneous=True) * w_ for k, w_ in zip(g, (-a * sin(t), b * cos(t))))
    num("線積分", ["F(x,y)=" + T(g), "r(t)=" + T([a * cos(t), b * sin(t)])], r"\int_0^{2\pi}F(r(t))\cdot r'(t)\,dt", integrate(sp.expand(e), (t, 0, 2 * pi)))


def area_rows():
    a, b = R.randint(1, 3), R.randint(1, 3)
    g = poly([x, y], 2, 2)
    # 三角形（向きは手で決める）
    tri = rf"D=\{{(x,y)\mid x\ge0,\ y\ge0,\ {L(b * x + a * y)}\le{a * b}\}}"
    top = b - Q(b, a) * x
    I = lambda e: integrate(integrate(sp.expand(e), (y, 0, top)), (x, 0, a))
    num("重積分", [tri], rf"\iint_D\left({L(g)}\right)dx\,dy", I(g))
    num("面積", [tri], r"\iint_Ddx\,dy", Q(a * b, 2))
    num("重心", [tri], r"\frac{\iint_Dx\,dx\,dy}{\iint_Ddx\,dy}", Q(a, 3))
    # 放物線と直線の間
    k = R.randint(1, 3)
    reg = rf"D=\{{(x,y)\mid x^2\le y\le {L(k * x)}\}}"
    num("重積分", [reg], rf"\iint_D\left({L(g)}\right)dx\,dy", integrate(integrate(sp.expand(g), (y, x**2, k * x)), (x, 0, k)))
    # 円板・楕円板・球
    h = integrate(integrate(sp.expand(g.subs({x: a * r * cos(th), y: b * r * sin(th)}, simultaneous=True) * a * b * r), (r, 0, 1)), (th, 0, 2 * pi))
    num("重積分", [rf"D=\left\{{(x,y)\mid \frac{{x^2}}{{{a * a}}}+\frac{{y^2}}{{{b * b}}}\le1\right\}}"], rf"\iint_D\left({L(g)}\right)dx\,dy", h)
    num("順の交換", [], rf"\int_0^{{{a}}}\int_{{0}}^{{{L(b * x)}}}\left({L(g)}\right)dy\,dx", integrate(integrate(sp.expand(g), (y, 0, b * x)), (x, 0, a)))
    c = R.randint(1, 3)
    vol = rf"V=\{{(x,y,z)\mid x\ge0,\ y\ge0,\ z\ge0,\ {L(x / a + y / b + z / c)}\le1\}}"
    e = R.choice([1, x, z, x * y, z**2, x + 2 * y])
    zt = c * (1 - x / a - y / b)
    num("体積", [vol], rf"\iiint_V\left({L(e)}\right)dx\,dy\,dz", integrate(integrate(integrate(sp.sympify(e), (z, 0, zt)).expand(), (y, 0, b * (1 - x / a))).expand(), (x, 0, a)))
    e = R.choice([1, z**2, x**2 + y**2, x**2])
    ball = {1: Q(4, 3) * pi * a**3, z**2: Q(4, 15) * pi * a**5, x**2: Q(4, 15) * pi * a**5, x**2 + y**2: Q(8, 15) * pi * a**5}[e]
    num("体積", [rf"V=\{{(x,y,z)\mid x^2+y^2+z^2\le{a * a}\}}"], rf"\iiint_V\left({L(e)}\right)dx\,dy\,dz", ball)
    num("体積", [rf"V=\{{(x,y,z)\mid x^2+y^2\le z\le{a}\}}"], r"\iiint_Vdx\,dy\,dz", pi * Q(a * a, 2))
    num("回転体", [], rf"\pi\int_0^{{{a}}}\left({L(b * x + 1)}\right)^2dx", pi * integrate((b * x + 1) ** 2, (x, 0, a)))
    num("曲面積", [rf"S(u,v)=\left(u\cos v,u\sin v,{b}u\right)"], rf"\int_0^{{2\pi}}\int_0^{{{a}}}\left\lVert\frac{{\partial S}}{{\partial u}}\times\frac{{\partial S}}{{\partial v}}\right\rVert\,du\,dv", pi * a * a * sqrt(1 + b * b))


# ---- 線型写像・座標の変換 ----

def map_rows():
    n, m = R.choice([(2, 2), (3, 3), (3, 2), (2, 3)])
    a = mat(m, n, 0, 3)
    if R.random() < 0.3:
        a = low(m, n, 1)
    vs = [x, y, z][:n]
    d = ["T(" + ",".join(map(str, vs)) + ")=" + T(list(a * Matrix(vs)))]
    p = vec(n)
    w = list(a * Matrix(p))
    pair("写像の値", d, "T" + T(p), T(w), T(off(w)))
    k = a.rank()
    pair("写像の核", d, r"\dim\ker T", n - k, n - k + 1)
    pair("写像の像", d, r"\operatorname{rank}T", k, k + 1)
    emit("写像の単射", d, r"T\text{ は単射}", "真" if k == n else "偽")
    emit("写像の単射", d, rf"\forall p,q\in\mathbb R^{n},\ T(p)=T(q)\Rightarrow p=q", "真" if k == n else "偽")
    if n == m:
        num("写像の行列式", d, r"\det T", a.det())
        bs = regular(n, 0, 2)
        rep = bs.inv() * a * bs
        base = "B=(" + ",".join(T(bs[:, j]) for j in range(n)) + ")"
        pair("表現行列", d + [base], "[T]_B", M(rep), M(nudge(rep)))
        c = list(bs.inv() * Matrix(p))
        pair("座標", [base, "p=" + T(p)], "[p]_B", T(c), T(off(c)))
        pair("表現行列", ["P=" + M(bs), "A=" + M(a)], "P^{-1}AP", M(rep), M(nudge(rep)))
        sq = list(a * a * Matrix(p))
        pair("写像の合成", d, r"(T\circ T)" + T(p), T(sq), T(off(sq)))
    g = [R.choice([u * cos(v), u + v, u * v, u**2 - v**2, sp.exp(u) * cos(v)]), R.choice([u * sin(v), u - 2 * v, u / (1 + v**2), 2 * u * v, sp.exp(u) * sin(v)])]
    q = [Q(R.randint(1, 3)), Q(R.randint(0, 2))]
    J = Matrix(2, 2, lambda i, j: diff(g[i], [u, v][j]))
    pair("座標の変換", ["G(u,v)=" + T(g)], rf"\det DG{T(q)}", L(simplify(J.det().subs(dict(zip([u, v], q))))), L(simplify(J.det().subs(dict(zip([u, v], q)))) + 1))
    both("座標の変換", ["G(u,v)=" + T(g)], r"\det DG(u,v)=" + L(simplify(J.det())), r"\det DG(u,v)=" + L(simplify(J.det()) + u))


ALL = [rank_rows, det_rows, inverse_rows, eigen_rows, symmetric_rows, vector_rows, plane_rows, calculus_rows, extremum_rows, curve_rows, area_rows, map_rows]

if __name__ == "__main__":
    for f in ALL:
        for _ in range(TIMES):
            f()
    seen = set()
    for k, (field, text, want, why) in enumerate(rows, 1):
        if (text, want) not in seen:
            seen.add((text, want))
            print(k, field, text, want, why, sep="\t")
