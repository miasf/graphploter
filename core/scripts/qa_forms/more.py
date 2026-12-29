"""検算の組の続き（2 回目に足した形: 積の結びつき・曲線の行と一緒の偏微分・計量のある座標・4 次元の形式・曲線と曲面の量など）。gen.py が読み込む"""
import itertools

import sympy as sp

from algebra import Clifford, Form, wedge


def groups(g):
    """gen.py の名前空間 g の道具で組を作って返す"""
    R, L, num, tf, vec, args, pt, at, poly, smooth, smooth2, bend, bendf, bendv, same, nz, rform, grad, div, rot, cross, integ, blade, ext, wedge_vectors = (
        g[k] for k in "R L num tf vec args pt at poly smooth smooth2 bend bendf bendv same nz rform grad div rot cross integ blade ext wedge_vectors".split())
    x, y, z, t, u, v, r, th, ph = (g[k] for k in "x y z t u v r th ph".split())
    out = {}

    def group(f):
        out[f.__name__] = f
        return f

    mat = lambda A: r"\begin{pmatrix}" + r"\\".join("&".join(L(A[i, j]) for j in range(A.cols)) for i in range(A.rows)) + r"\end{pmatrix}"

    @group
    def closed_products():
        f, h, a = smooth(x), smooth(x), R.randint(1, 2)
        rows = [f"f(x)={L(f)}", f"g(x)={L(h)}"]
        d, e = sp.diff(f, x), sp.diff(h, x)
        for s, w in ((r"\frac{df}{dx}g(x)", d * h), (r"\frac{df}{dx}\cdot g(x)", d * h), (r"\frac{df}{dx}\frac{dg}{dx}", d * e), (r"\frac{df}{dx}\cdot\frac{dg}{dx}+x", d * e + x), (r"f(x)\frac{dg}{dx}", f * e),
                     (r"\frac{df}{dx}x^2", d * x ** 2), (r"\frac{df}{dx}\cdot 3x", 3 * x * d), (r"\frac{d^2f}{dx^2}g(x)", sp.diff(d, x) * h), (r"\frac{d}{dx}f(x)g(x)", sp.diff(f * h, x)), (r"\frac{df}{dx}\sin x", d * sp.sin(x)),
                     (r"g(x)\frac{df}{dx}-f(x)\frac{dg}{dx}", d * h - f * e)):
            yield rows + [f"h(x)={s}"], f"h({a})", num(at(w, [x], [a]))

    @group
    def closed_partials():
        f, h, p = smooth2(), smooth2(), pt(2, 1, 2)
        rows = [f"f(x,y)={L(f)}", f"g(x,y)={L(h)}"]
        a, b, c, d = sp.diff(f, x), sp.diff(f, y), sp.diff(h, x), sp.diff(h, y)
        for s, w in ((r"\frac{\partial f}{\partial x}\frac{\partial g}{\partial y}-\frac{\partial f}{\partial y}\frac{\partial g}{\partial x}", a * d - b * c), (r"\frac{\partial f}{\partial x}g(x,y)", a * h),
                     (r"\frac{\partial f}{\partial x}\cdot g", a * h), (r"\partial_xf\,\partial_yg", a * d), (r"f_xg_y-f_yg_x", a * d - b * c), (r"\nabla f\cdot\nabla g", a * c + b * d), (r"x\frac{\partial f}{\partial y}-y\frac{\partial f}{\partial x}", x * b - y * a),
                     (r"\left(\frac{\partial f}{\partial x}\right)^2+\left(\frac{\partial f}{\partial y}\right)^2", a ** 2 + b ** 2), (r"f_x(x,y)^2+f_y(x,y)^2", a ** 2 + b ** 2)):
            yield rows + [f"h(x,y)={s}"], f"h{args(p)}", num(at(w, [x, y], p))

    @group
    def surface_vectors():
        S = R.choice([[u, v, u * v], [u, v, u ** 2 - v ** 2], [u * sp.cos(v), u * sp.sin(v), u], [u + v, u - v, u * v], [u ** 2, u * v, v ** 2]])
        p = pt(2, 1, 2)
        rows = [f"r(u,v)={vec(S)}"]
        a, b = [sp.diff(k, u) for k in S], [sp.diff(k, v) for k in S]
        dot = lambda i, j: sum(m * n for m, n in zip(i, j))
        n = cross(a, b)
        A = r"\frac{\partial r}{\partial u}"
        B = r"\frac{\partial r}{\partial v}"
        for s, w in ((rf"\left|{A}\times{B}\right|", sp.sqrt(dot(n, n))), (rf"{A}\cdot{B}", dot(a, b)), (r"\left|r_u\times r_v\right|", sp.sqrt(dot(n, n))), (r"r_u\cdot r_v", dot(a, b)), (r"\partial_ur\cdot\partial_ur", dot(a, a)),
                     (r"\left|\partial_ur\times\partial_vr\right|", sp.sqrt(dot(n, n))), (r"r_u(u,v)\cdot r_v(u,v)", dot(a, b)), (rf"\left|{A}\right|^2\left|{B}\right|^2-\left({A}\cdot{B}\right)^2", dot(n, n))):
            yield rows + [f"h(u,v)={s}"], f"h{args(p)}", num(at(w, [u, v], p))
        area = integ(dot(n, n), (u, 0, 1), (v, 0, 1))
        yield rows, rf"\int_0^1\int_0^1\left|{A}\times{B}\right|^2\,du\,dv", num(area)

    @group
    def curve_and_partials():
        X, Y = R.choice([t ** 2, 2 * t + 1, sp.exp(t), t ** 3 + t]), R.choice([t ** 3, sp.sin(t), 1 - t ** 2, sp.cos(t)])
        f, a, p = smooth2(), R.randint(1, 2), pt(2, 1, 3)
        rows = [f"x(t)={L(X)}", f"y(t)={L(Y)}", f"f(x,y)={L(f)}"]
        R.shuffle(rows)
        yield rows, rf"\frac{{\partial f}}{{\partial x}}{args(p)}", num(at(sp.diff(f, x), [x, y], p))
        yield rows, rf"f_y{args(p)}", num(at(sp.diff(f, y), [x, y], p))
        yield rows, rf"\frac{{\partial^2f}}{{\partial x^2}}{args(p)}", num(at(sp.diff(f, x, 2), [x, y], p))
        w = sp.diff(f.subs({x: X, y: Y}, simultaneous=True), t)
        yield rows + ["g(t)=f(x(t),y(t))"], f"g'({a})", num(at(w, [t], [a]))
        yield rows, rf"\left.\frac{{d}}{{dt}}f(x(t),y(t))\right|_{{t={a}}}", num(at(w, [t], [a]))
        yield rows, rf"f_x(x({a}),y({a}))x'({a})+f_y(x({a}),y({a}))y'({a})", num(at(w, [t], [a]))
        d = sp.diff(Y, t) / sp.diff(X, t)
        for n in (1, 2, 3):
            k = "" if n == 1 else "^%d" % n
            yield rows[:3], rf"\left.\frac{{d{k}y}}{{dx{k}}}\right|_{{t={a}}}", num(at(d, [t], [a]))
            d = sp.diff(d, t) / sp.diff(X, t)
        k = smooth(x)
        yield [f"x(t)={L(X)}", f"k(x)={L(k)}"], f"k'({a})", num(at(sp.diff(k, x), [x], [a]))
        yield [f"x(t)={L(X)}", f"k(x)={L(k)}"], rf"\frac{{dk}}{{dx}}({a})", num(at(sp.diff(k, x), [x], [a]))
        yield [f"p(t)={L(X)}", f"q(t)={L(Y)}"], rf"\left.\frac{{d^2q}}{{dp^2}}\right|_{{t={a}}}", num(at(sp.diff(sp.diff(Y, t) / sp.diff(X, t), t) / sp.diff(X, t), [t], [a]))

    @group
    def nth_derivatives():
        n, a, b = R.randint(3, 7), nz(-3, 3), R.randint(0, 2)
        s = [f"$n={n}"]
        f, c = smooth(x), smooth(x)
        yield s, rf"\left.\frac{{d^n}}{{dx^n}}e^{{{a}x}}\right|_{{x={b}}}", num(a ** n * sp.exp(a * b))
        yield s + [f"f(x)={L(x ** 2 * sp.exp(a * x))}"], f"f^{{(n)}}({b})", num(at(sp.diff(x ** 2 * sp.exp(a * x), x, n), [x], [b]))
        m = R.randint(2, 4)
        w = at(sp.diff(f * c, x, m), [x], [b])
        if w.is_finite:
            yield [f"f(x)={L(f)}", f"g(x)={L(c)}"], rf"(fg)^{{({m})}}({b})", num(w)
            yield [f"f(x)={L(f)}", f"g(x)={L(c)}"], rf"\sum_{{k=0}}^{{{m}}}\binom{{{m}}}{{k}}f^{{(k)}}({b})g^{{({m}-k)}}({b})", num(w)
        yield [], rf"\left.\frac{{d^{{{n}}}}}{{dx^{{{n}}}}}\frac{{1}}{{1+x}}\right|_{{x=0}}", num((-1) ** n * sp.factorial(n))
        yield s, r"\left.\frac{d^n}{dx^n}\ln(1+x)\right|_{x=0}=(-1)^{n-1}(n-1)!", "真"
        yield s, r"\left.\frac{d^n}{dx^n}\ln(1+x)\right|_{x=0}=(-1)^{n}(n-1)!", "偽"

    @group
    def integrals_with_ends():
        f, a = smooth(t), R.randint(1, 2)
        lo, hi = R.choice([(x, x ** 2), (sp.Integer(0), sp.sin(x)), (x, 2 * x), (-x, x), (sp.Integer(1), sp.exp(x))])
        w = f.subs(t, hi) * sp.diff(hi, x) - f.subs(t, lo) * sp.diff(lo, x)
        yield [], rf"\left.\frac{{d}}{{dx}}\int_{{{L(lo)}}}^{{{L(hi)}}}{L(f)}\,dt\right|_{{x={a}}}", num(at(w, [x], [a]))
        yield [rf"F(x)=\int_{{{L(lo)}}}^{{{L(hi)}}}\left({L(f)}\right)\,dt"], f"F'({a})", num(at(w, [x], [a]))
        w2 = sp.diff(w, x)
        yield [rf"F(x)=\int_{{{L(lo)}}}^{{{L(hi)}}}\left({L(f)}\right)\,dt"], f"F''({a})", num(at(w2, [x], [a]))
        q = poly([x, t], 2, 2)
        G = sp.integrate(q, (t, 0, x))
        yield [rf"G(x)=\int_0^x\left({L(q)}\right)\,dt"], f"G'({a})", num(at(sp.diff(G, x), [x], [a]))
        c = R.randint(1, 3)
        yield [rf"G(x)=\int_0^{{{c}}}\left({L(q)}\right)\,dt"], f"G'({a})", num(at(sp.diff(sp.integrate(q, (t, 0, c)), x), [x], [a]))

    @group
    def implicit_surfaces():
        p = [nz(-2, 2) for _ in range(3)]
        F = nz(-2, 2) * x ** 2 + nz(-2, 2) * y ** 2 + nz(-2, 2) * z ** 2 + R.randint(-2, 2) * x * y * z + z ** 3
        c = F.subs(dict(zip((x, y, z), p)))
        fz = at(sp.diff(F, z), [x, y, z], p)
        if fz == 0:
            return
        gx, gy = at(-sp.diff(F, x), [x, y, z], p) / fz, at(-sp.diff(F, y), [x, y, z], p) / fz
        rows = [f"F(x,y,z)={L(F - c)}"]
        yield rows, rf"-\frac{{F_x{args(p)}}}{{F_z{args(p)}}}", num(gx)
        yield [f"{L(F)}={c}"], rf"\left.\frac{{\partial z}}{{\partial x}}\right|_{{{args(p)}}}", num(gx)
        yield [f"{L(F)}={c}"], rf"\left.\frac{{\partial z}}{{\partial y}}\right|_{{{args(p)}}}", num(gy)
        yield rows, rf"-\frac{{\frac{{\partial F}}{{\partial y}}{args(p)}}}{{\frac{{\partial F}}{{\partial z}}{args(p)}}}", num(gy)

    @group
    def inverse_maps():
        a, b, c, d = (nz(-3, 3) for _ in range(4))
        M = sp.Matrix([[a, b], [c, d]])
        U, V = a * x + b * y + R.choice([0, x ** 2]), c * x + d * y + R.choice([0, y ** 3])
        J = sp.Matrix([U, V]).jacobian([x, y])
        p = pt(2, 0, 1)
        K = J.subs(dict(zip((x, y), p)))
        if K.det() == 0:
            return
        rows = [f"F(x,y)={vec([U, V])}"]
        yield rows, rf"(DF{args(p)})^{{-1}}={mat(K.inv())}", "真"
        yield rows, rf"(DF{args(p)})^{{-1}}={mat(K.inv().T)}", tf(K.inv() == K.inv().T)
        yield rows, rf"\frac{{1}}{{\det DF{args(p)}}}", num(1 / K.det())
        yield rows, rf"\det\left(DF{args(p)}\right)\det\left((DF{args(p)})^{{-1}}\right)=1", "真"
        yield rows + [f"G(x,y)={vec([x * y, x + y])}"], rf"\det D(G\circ F){args(p)}", num(at((sp.Matrix([U * V, U + V]).jacobian([x, y])).det(), [x, y], p))
        yield rows + [f"G(x,y)={vec([x * y, x + y])}"], rf"D(G\circ F){args(p)}=DG(F{args(p)})DF{args(p)}", "真"

    @group
    def curve_quantities():
        C = R.choice([[sp.cos(t), sp.sin(t), t], [t, t ** 2, t ** 3], [2 * sp.cos(t), 2 * sp.sin(t), 3 * t], [sp.exp(t), sp.exp(-t), t], [t, t ** 2, sp.Rational(2, 3) * t ** 3]])
        a = R.randint(0, 2)
        d1, d2, d3 = ([sp.diff(k, t, i) for k in C] for i in (1, 2, 3))
        n = cross(d1, d2)
        dot = lambda i, j: sum(m * k for m, k in zip(i, j))
        ka = sp.sqrt(dot(n, n)) / sp.sqrt(dot(d1, d1)) ** 3
        ta = dot(n, d3) / dot(n, n)
        rows = [rf"\gamma(t)={vec(C)}"]
        yield rows, rf"\frac{{\left|\gamma'({a})\times\gamma''({a})\right|}}{{\left|\gamma'({a})\right|^3}}", num(at(ka, [t], [a]))
        yield rows, rf"\frac{{(\gamma'({a})\times\gamma''({a}))\cdot\gamma'''({a})}}{{\left|\gamma'({a})\times\gamma''({a})\right|^2}}", num(at(ta, [t], [a]))
        yield rows, rf"\frac{{\det(\gamma'({a}),\gamma''({a}),\gamma'''({a}))}}{{\left|\gamma'({a})\times\gamma''({a})\right|^2}}", num(at(ta, [t], [a]))
        yield rows, r"\frac{d}{dt}\left|\gamma(t)\right|^2=2\gamma(t)\cdot\gamma'(t)", "真"
        yield rows, r"\frac{d}{dt}\left|\gamma(t)\right|^2=\gamma(t)\cdot\gamma'(t)", "偽"
        yield rows, r"\frac{d}{dt}\left(\gamma(t)\times\gamma'(t)\right)=\gamma(t)\times\gamma''(t)", "真"
        yield rows, r"\frac{d}{dt}\left(\gamma(t)\times\gamma'(t)\right)=\gamma'(t)\times\gamma''(t)", tf(all(same(i, 0) for i in [p_ - q_ for p_, q_ in zip(cross(C, d2), cross(d1, d2))]))
        yield rows, rf"\gamma'({a})\cdot\gamma''({a})", num(at(dot(d1, d2), [t], [a]))

    @group
    def polar_forms():
        n = R.randint(1, 3)
        rows = [r"F(r,\theta)=(r\cos\theta,r\sin\theta)"]
        yield rows, r"F^*(dx\wedge dy)=r\,dr\wedge d\theta", "真"
        yield rows, r"F^*(dx\wedge dy)=r^2\,dr\wedge d\theta", "偽"
        yield rows, r"F^*(x\,dy-y\,dx)=r^2\,d\theta", "真"
        yield rows, r"F^*(x\,dy-y\,dx)=r\,d\theta", "偽"
        yield rows, r"F^*(x\,dx+y\,dy)=r\,dr", "真"
        yield rows, r"F^*(x\,dx+y\,dy)=dr", "偽"
        S = [r"G(r,\theta,\varphi)=(r\sin\theta\cos\varphi,r\sin\theta\sin\varphi,r\cos\theta)"]
        yield S, r"G^*(dx\wedge dy\wedge dz)=r^2\sin\theta\,dr\wedge d\theta\wedge d\varphi", "真"
        yield S, r"G^*(dx\wedge dy\wedge dz)=-r^2\sin\theta\,dr\wedge d\theta\wedge d\varphi", "偽"
        f = R.choice([r ** n * sp.cos(n * th), r ** 2 + sp.sin(th), r * th])
        rows = [rf"f(r,\theta)={L(f)}"]
        a, b = sp.simplify(sp.diff(f, r)), sp.simplify(sp.diff(f, th))
        yield rows, rf"df=({L(a)})\,dr+({L(b)})\,d\theta", "真"
        yield rows, rf"df=({L(a)})\,dr+({L(bend(b, [r]))})\,d\theta", "偽"
        yield rows, rf"\star df=({L(sp.simplify(r * a))})\,d\theta-({L(sp.simplify(b / r))})\,dr", "真"
        yield rows, rf"\star df=({L(a)})\,d\theta-({L(b)})\,dr", tf(same(a * (r - 1), 0) and same(b * (1 / r - 1), 0))
        yield rows, r"\star(dr\wedge d\theta)=\frac{1}{r}", "真"
        yield rows, r"\star(dr\wedge d\theta)=r", "偽"
        yield rows, r"\left\langle d\theta,d\theta\right\rangle=\frac{1}{r^2}", "真"

    @group
    def lorentz_forms():
        g4 = [r"ds^2=-dt^2+dx^2+dy^2+dz^2"]
        vs = (t, x, y, z)
        k = R.randint(1, 3)
        idx = list(itertools.combinations(range(4), k))
        a = Form(vs, {i: nz(-3, 3) for i in R.sample(idx, min(2, len(idx)))}, k)
        # ⋆ の決まり α∧⋆β = <α,β> vol, vol = dt∧dx∧dy∧dz
        st = a.star()
        st = Form(vs, {i: e * (-1 if 0 not in i else 1) for i, e in st.c.items()}, 4 - k)
        rows = g4 + [rf"\alpha={a.latex(L)}"]
        yield rows, rf"\star\alpha={st.latex(L)}", "真"
        yield rows, rf"\star\alpha={bendf(st).latex(L)}", "偽"
        sg = (-1) ** (k * (4 - k) + 1)
        yield rows, rf"\star\star\alpha={'' if sg > 0 else '-'}\alpha", "真"
        yield rows, rf"\star\star\alpha={'-' if sg > 0 else ''}\alpha", "偽"
        ip = sum(e * e * (-1 if 0 in i else 1) for i, e in a.c.items())
        yield rows, rf"\left\langle\alpha,\alpha\right\rangle={ip}", "真"
        yield rows, rf"\left\langle\alpha,\alpha\right\rangle={-ip if ip else 1}", "偽"

    @group
    def dictionary():
        X, f = [poly([x, y, z], 2, 2) for _ in range(3)], poly([x, y, z], 2, 2)
        rows = [f"X(x,y,z)={vec(X)}", f"f(x,y,z)={L(f)}"]
        G, C = grad(f), rot(X)
        fl = Form((x, y, z), {(0,): X[0], (1,): X[1], (2,): X[2]}, 1)
        yield rows, rf"X^\flat={fl.latex(L)}", "真"
        yield rows, rf"dX^\flat=\iota_{{\operatorname{{rot}}X}}(dx\wedge dy\wedge dz)", "真"
        yield rows, r"\iota_X(dx\wedge dy\wedge dz)=\star X^\flat", "真"
        yield rows, r"\iota_X(dx\wedge dy\wedge dz)=-\star X^\flat", "偽"
        yield rows, r"d\star X^\flat=(\operatorname{div}X)\,dx\wedge dy\wedge dz", "真"
        yield rows, r"d\star X^\flat=-(\operatorname{div}X)\,dx\wedge dy\wedge dz", tf(same(div(X), 0))
        yield rows, r"\mathcal L_X(dx\wedge dy\wedge dz)=(\operatorname{div}X)\,dx\wedge dy\wedge dz", "真"
        yield rows, r"\nabla f=(df)^\sharp", "真"
        yield rows, r"\operatorname{rot}X=(\star dX^\flat)^\sharp", "真"
        yield rows, r"\operatorname{rot}X=-(\star dX^\flat)^\sharp", tf(all(same(k, 0) for k in C))
        yield rows, r"\star d\star df=\Delta f", "真"
        yield rows, r"\star d\star df=-\Delta f", tf(same(div(G), 0))
        yield rows, r"\delta X^\flat=-\operatorname{div}X", "真"

    @group
    def high_forms():
        n = 4
        vs = sp.symbols("x_1:5", real=True)
        k = R.randint(1, 2)
        a, b = rform(n, k, 2, vs), rform(n, R.randint(1, 2), 2, vs)
        rows = [rf"\omega={a.latex(L)}", rf"\eta={b.latex(L)}"]
        d = a.d()
        yield rows, rf"d\omega={d.latex(L)}", "真"
        yield rows, rf"d\omega={bendf(d).latex(L)}", "偽"
        ab = wedge(a, b)
        yield rows, rf"\omega\wedge\eta={ab.latex(L)}", "真"
        yield rows, rf"\omega\wedge\eta={bendf(ab).latex(L)}", "偽"
        s = "-" if a.k % 2 else "+"
        yield rows, rf"d(\omega\wedge\eta)=d\omega\wedge\eta{s}\omega\wedge d\eta", "真"
        yield rows, rf"d(\omega\wedge\eta)=d\omega\wedge\eta{'+' if s == '-' else '-'}\omega\wedge d\eta", tf(wedge(a, b.d()).zero())
        yield rows, r"d(d\eta)=0", "真"

    @group
    def closed_exact():
        f = poly([x, y], 3, 3)
        a, b = sp.diff(f, x), sp.diff(f, y)
        p, q = pt(2), pt(2)
        rows = [rf"\omega=({L(a)})\,dx+({L(b)})\,dy"]
        yield rows, r"\exists\eta\ (\omega=d\eta)", "真"
        yield rows, r"\omega\text{ は閉形式}", "真"
        c = bend(a, [y])
        rows2 = [rf"\omega=({L(c)})\,dx+({L(b)})\,dy"]
        w = tf(same(sp.diff(c, y), sp.diff(b, x)))
        yield rows2, r"\omega\text{ は閉形式}", w
        yield rows2, r"\exists\eta\ (\omega=d\eta)", w
        d = at(f, [x, y], q) - at(f, [x, y], p)
        if p != q:
            yield rows, rf"\int_{{{args(p)}\to{args(q)}}}\omega", num(d)
        yield rows, r"\oint_{x^2+y^2=1}\omega", "0"
        m = nz(-3, 3)
        yield [rf"\omega=\frac{{{m}(x\,dy-y\,dx)}}{{x^2+y^2}}"], r"\oint_{x^2+y^2=4}\omega", num(2 * sp.pi * m)
        yield [], rf"\oint_{{(x-3)^2+y^2=1}}\frac{{{m}(x\,dy-y\,dx)}}{{x^2+y^2}}", "0"

    @group
    def areas_by_lines():
        a, b = R.randint(1, 4), R.randint(1, 4)
        E = [rf"\gamma(t)=({a}\cos t,{b}\sin t),\ 0\le t\le 2\pi"]
        yield E, r"\frac12\oint_\gamma x\,dy-y\,dx", num(sp.pi * a * b)
        yield E, r"\oint_\gamma x\,dy", num(sp.pi * a * b)
        yield E, r"-\oint_\gamma y\,dx", num(sp.pi * a * b)
        P = [pt(2, -3, 3) for _ in range(3)]
        d = sp.Matrix([[P[1][0] - P[0][0], P[1][1] - P[0][1]], [P[2][0] - P[0][0], P[2][1] - P[0][1]]]).det()
        if d:
            path = r"\to".join(args(q) for q in P + P[:1])
            yield [], rf"\frac12\int_{{{path}}}x\,dy-y\,dx", num(sp.Rational(d, 2))
        c, k = R.randint(1, 2), R.randint(1, 3)
        yield [], rf"\oint_{{\frac{{x^2}}{{{a * a}}}+\frac{{y^2}}{{{b * b}}}=1}}({c}x-y)\,dx+({k}x+y)\,dy", num(sp.pi * a * b * (k + 1))
        yield [], rf"\oint_{{\left|x\right|+\left|y\right|={a}}}x\,dy", num(2 * a * a)

    @group
    def lambda_maps():
        n = R.choice([2, 3])
        A = sp.Matrix(n, n, lambda i, j: R.randint(-3, 3))
        B = sp.Matrix(n, n, lambda i, j: R.randint(-2, 2))
        I = list(itertools.combinations(range(n), 2))
        lam = lambda M: sp.Matrix(len(I), len(I), lambda i, j: M[list(I[i]), list(I[j])].det())
        rows = [f"A={mat(A)}", f"B={mat(B)}"]
        if n == 3:
            yield rows, rf"\Lambda^2A={mat(lam(A))}", "真"
            yield rows, rf"\Lambda^2A={mat(lam(A).T)}", tf(lam(A) == lam(A).T)
        yield rows, r"\Lambda^2(AB)=\Lambda^2A\,\Lambda^2B", "真"
        yield rows, r"\Lambda^2(AB)=\Lambda^2B\,\Lambda^2A", tf(lam(A * B) == lam(B) * lam(A))
        yield rows, r"\Lambda^2(A+B)=\Lambda^2A+\Lambda^2B", tf(lam(A + B) == lam(A) + lam(B))
        yield rows, r"\operatorname{tr}\Lambda^2A=\frac{(\operatorname{tr}A)^2-\operatorname{tr}A^2}{2}", "真"
        yield rows, r"\operatorname{tr}\Lambda^2A=\frac{(\operatorname{tr}A)^2+\operatorname{tr}A^2}{2}", tf((A * A).trace() == 0)
        yield rows, r"\operatorname{tr}\Lambda^2(AB)", num(lam(A * B).trace())
        a, b = pt(n, -2, 2), pt(n, -2, 2)
        yield rows + [f"a={vec(a)}", f"b={vec(b)}"], r"(\Lambda^2A)(a\wedge b)=Aa\wedge Ab", "真"
        yield rows[:1] + [f"a={vec(a)}", f"b={vec(b)}"], r"Aa\wedge Ab=a\wedge b", tf(wedge_vectors([list(A * sp.Matrix(a)), list(A * sp.Matrix(b))]) == wedge_vectors([a, b]))

    @group
    def grams():
        n = R.choice([2, 3, 4])
        a, b, c, d = (pt(n, -3, 3) for _ in range(4))
        dot = lambda i, j: sum(m * k for m, k in zip(i, j))
        rows = [f"a={vec(a)}", f"b={vec(b)}", f"c={vec(c)}", f"d={vec(d)}"]
        w = dot(a, c) * dot(b, d) - dot(a, d) * dot(b, c)
        yield rows, r"\left\langle a\wedge b,c\wedge d\right\rangle", num(w)
        yield rows, r"\left|a\wedge b\right|^2", num(dot(a, a) * dot(b, b) - dot(a, b) ** 2)
        yield rows, r"\left|a\wedge b\right|^2=\left|a\right|^2\left|b\right|^2-(a\cdot b)^2", "真"
        yield rows, r"\left|a\wedge b\right|^2=\left|a\right|^2\left|b\right|^2+(a\cdot b)^2", tf(dot(a, b) == 0)
        yield rows, r"(a+b)\wedge(a-b)=-2a\wedge b", "真"
        yield rows, r"(a+b)\wedge(a-b)=2a\wedge b", tf(not any(wedge_vectors([a, b]).values()))
        yield rows, r"(a+b)\wedge c=a\wedge c+b\wedge c", "真"
        yield rows, r"\left\|a\wedge b\right\|", num(sp.sqrt(dot(a, a) * dot(b, b) - dot(a, b) ** 2))
        if n >= 3:
            yield rows, r"(a\wedge b)\wedge c=a\wedge(b\wedge c)", "真"
            yield rows, r"a\wedge b\wedge c=c\wedge a\wedge b", "真"
            yield rows, r"a\wedge b\wedge c=c\wedge b\wedge a", tf(not any(wedge_vectors([a, b, c]).values()))

    @group
    def rotors():
        rules = [r"e_1^2=1,\ e_2^2=1,\ e_3^2=1", "e_1e_2=-e_2e_1", "e_1e_3=-e_3e_1", "e_2e_3=-e_3e_2"]
        al = Clifford([1, 1, 1])
        a, b = ({(i,): nz(-3, 3) for i in (1, 2, 3)} for _ in range(2))
        rows = rules + [f"a={al.latex(a)}", f"b={al.latex(b)}"]
        d = sum(a[k] * b[k] for k in a)
        W = ext(a, b)
        yield rows, rf"ab+ba={2 * d}", "真"
        yield rows, rf"ab+ba={2 * d + 1}", "偽"
        yield rows, rf"ab={d}+({blade(W)})", "真"
        yield rows, rf"ab-ba=2({blade(W)})", "真"
        yield rows, rf"ab-ba={blade(W)}", tf(not W)
        yield rows, r"(e_1e_2e_3)^2=-1", "真"
        yield rows, r"(e_1e_2e_3)^2=1", "偽"
        yield rows, r"e_1e_2e_3a=ae_1e_2e_3", "真"
        yield rows, r"e_1e_2a=ae_1e_2", tf(a[(1,)] == a[(2,)] == 0)
        m = sum(c * c for c in a.values())
        inv = {k: sp.Rational(c, m) for k, c in a.items()}
        yield rows, r"a^{-1}=\frac{a}{" + str(m) + "}", "真"
        yield rows, r"aa^{-1}=1", "真"
        aba = al.mul(al.mul(a, b), a)
        yield rows, rf"aba={al.latex(aba)}", "真"
        yield rows, rf"aba={al.latex({k: c + 1 for k, c in aba.items()})}", "偽"

    @group
    def critical_points():
        a, b = R.randint(1, 3), R.randint(1, 3)
        f = x ** 3 - 3 * a * a * x + y ** 3 - 3 * b * b * y
        rows = [f"f(x,y)={L(f)}"]
        yield rows, r"\left|\{(x,y)\in\mathbb R^2\mid\nabla f(x,y)=(0,0)\}\right|", "4"
        yield rows, r"\left|\{(x,y)\mid f_x(x,y)=0\land f_y(x,y)=0\}\right|", "4"
        yield rows, rf"\{{(x,y)\in\mathbb R^2\mid\nabla f(x,y)=(0,0)\}}=\{{({a},{b}),({a},-{b}),(-{a},{b}),(-{a},-{b})\}}", "真"
        yield rows, rf"\{{(x,y)\in\mathbb R^2\mid\nabla f(x,y)=(0,0)\}}=\{{({a},{b}),({a},-{b}),(-{a},{b})\}}", "偽"
        s1, s2 = R.choice([1, -1]), R.choice([1, -1])
        yield rows, rf"\det H_f({s1 * a},{s2 * b})", num(36 * a * b * s1 * s2)
        yield rows, rf"\det H_f({s1 * a},{s2 * b})>0\land f_{{xx}}({s1 * a},{s2 * b})>0", tf(s1 > 0 and s2 > 0)
        q = poly([x, y, z], 2, 3)
        p = pt(3)
        H = sp.hessian(q, (x, y, z)).subs(dict(zip((x, y, z), p)))
        yield [f"g(x,y,z)={L(q)}"], rf"\det H_g{args(p)}", num(H.det())
        yield [f"g(x,y,z)={L(q)}"], rf"\operatorname{{tr}}H_g{args(p)}", num(H.trace())
        yield [f"g(x,y,z)={L(q)}"], rf"\operatorname{{tr}}H_g{args(p)}=\Delta g{args(p)}", "真"

    @group
    def lagrange_sides():
        a, b, c = R.choice([(3, 4, 5), (5, 12, 13), (4, -3, 5)])
        rows = [f"f(x,y)={L(a * x + b * y)}", "g(x,y)=x^2+y^2"]
        P = (sp.Rational(a, c), sp.Rational(b, c))
        lam = sp.Rational(c, 2)
        yield rows, rf"\nabla f{args(P)}={L(lam)}\nabla g{args(P)}", "真"
        yield rows, rf"\nabla f{args(P)}={L(lam + 1)}\nabla g{args(P)}", "偽"
        yield rows, rf"\nabla f{args(P)}\times\nabla g{args(P)}=0", "真"
        k = R.randint(1, 4)
        yield [], rf"\max_{{x+y={2 * k},\ x\ge0,\ y\ge0}}xy", num(k * k)
        yield [], rf"\min_{{xy={k * k},\ x>0,\ y>0}}(x+y)", num(2 * k)
        yield [], rf"\max_{{x^2+y^2\le{k * k}}}(x+y)", num(k * sp.sqrt(2))
        yield [], rf"\min_{{x+y+z={3 * k}}}(x^2+y^2+z^2)", num(3 * k * k)
        yield [f"f(x,y)={L(x ** 2 + 2 * y ** 2)}"], rf"\max_{{x^2+y^2={k * k}}}f(x,y)", num(2 * k * k)
        yield [f"f(x,y)={L(x ** 2 + 2 * y ** 2)}"], rf"\min_{{x^2+y^2={k * k}}}f(x,y)", num(k * k)

    @group
    def cylinder_operators():
        n, k = R.randint(1, 3), nz(-2, 2)
        A = [R.choice([r ** n, r * sp.cos(th), r * z]), R.choice([r * sp.sin(th), r ** 2, k * r]), R.choice([z ** 2, r * z, sp.cos(th) + z])]
        d = sp.simplify(sp.diff(r * A[0], r) / r + sp.diff(A[1], th) / r + sp.diff(A[2], z))
        rows = [rf"P(r,\theta,z)={L(A[0])}", rf"Q(r,\theta,z)={L(A[1])}", rf"W(r,\theta,z)={L(A[2])}"]
        form = r"\frac1r\frac{\partial(rP)}{\partial r}+\frac1r\frac{\partial Q}{\partial\theta}+\frac{\partial W}{\partial z}"
        yield rows, form + "=" + L(d), "真"
        yield rows, form + "=" + L(bend(d, [r])), "偽"
        form = r"\frac1r\frac{\partial}{\partial r}\left(rP(r,\theta,z)\right)+\frac1r\frac{\partial}{\partial\theta}Q(r,\theta,z)+\frac{\partial}{\partial z}W(r,\theta,z)"
        yield rows, form + "=" + L(d), "真"
        yield rows, form + "=" + L(bend(d, [r])), "偽"
        yield rows, rf"\frac{{\partial(P,Q,W)}}{{\partial(r,\theta,z)}}(2,\pi,1)", num(at(sp.Matrix(A).jacobian([r, th, z]).det(), [r, th, z], [2, sp.pi, 1]))

    return out
