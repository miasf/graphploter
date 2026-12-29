"""検算の組の続き（3 回目: 定義の式のままの書き方と、文字のまま動く文）。gen.py が読み込む。
∀ で動くベクトルの恒等式は、sympy の文字の成分で真偽を出し、偽の主張は、本当に違うことを確かめてから出す"""
import sympy as sp


def groups(g):
    R, L, vec, args, pt, at, num, smooth, smooth2, same, nz, cross = (g[k] for k in "R L vec args pt at num smooth smooth2 same nz cross".split())
    x, y, z, t = (g[k] for k in "x y z t".split())
    out = {}

    def group(f):
        out[f.__name__] = f
        return f

    def letters(names, n):
        return [sp.Matrix(sp.symbols(f"{a}1:{n + 1}", real=True)) for a in names]

    def minors(a, b):
        return [a[i] * b[j] - a[j] * b[i] for i in range(len(a)) for j in range(i + 1, len(a))]

    dot = lambda a, b: sum(p * q for p, q in zip(a, b))
    truth = lambda l, r: "真" if sp.expand(l - r) == 0 else "偽"

    @group
    def moving_vectors():
        n, names = R.choice([2, 3, 4, 5]), R.choice(["uvw", "abc", "pqr"])
        A, B, C = names
        a, b, c = letters(names, n)
        k, s = R.randint(1, 3), R.choice([1, -1])
        head = rf"\forall {A},{B}\in\mathbb R^{n},\ "
        area = dot(minors(a, b), minors(a, b))
        yield [], head + rf"|{A}\wedge {B}|^2=|{A}|^2|{B}|^2{'-' if s == 1 else '+'}({A}\cdot {B})^2", truth(area, dot(a, a) * dot(b, b) - s * dot(a, b) ** 2)
        yield [], head + rf"|{k}{A}\wedge {B}|^2={k * k if s == 1 else k + 1}|{A}\wedge {B}|^2", truth(k * k * area, (k * k if s == 1 else k + 1) * area)
        yield [], head + rf"|{A}+{B}|^2=|{A}|^2+{1 + s}{A}\cdot {B}+|{B}|^2", truth(dot(a + b, a + b), dot(a, a) + (1 + s) * dot(a, b) + dot(b, b))
        yield [], rf"\forall {A},{B},{C}\in\mathbb R^{n},\ \langle {A}\wedge {B},{A}\wedge {C}\rangle=|{A}|^2({B}\cdot {C}){'-' if s == 1 else '+'}({A}\cdot {B})({A}\cdot {C})", truth(
            dot(minors(a, b), minors(a, c)), dot(a, a) * dot(b, c) - s * dot(a, b) * dot(a, c))
        p, q = nz(-3, 3), nz(-3, 3)
        w = [rf"\omega={L(p)}\,dx\wedge dy"]
        a, b = letters(names[:2], 2)
        yield w, rf"\forall {A},{B}\in\mathbb R^2,\ \omega({A},{B})={'-' if s == 1 else ''}\omega({B},{A})", "真" if s == 1 else "偽"
        rows = [rf"\alpha={L(p)}\,dx+dy", rf"\beta=dx+{L(q) if q > 0 else '(' + L(q) + ')'}\,dy"]
        l = (p * a[0] + a[1]) * (b[0] + q * b[1]) - (p * b[0] + b[1]) * (a[0] + q * a[1])
        r = (p * a[0] + a[1]) * (b[0] + q * b[1]) - s * (p * b[0] + b[1]) * (a[0] + q * a[1])
        yield rows, rf"\forall {A},{B}\in\mathbb R^2,\ (\alpha\wedge\beta)({A},{B})=\alpha({A})\beta({B}){'-' if s == 1 else '+'}\alpha({B})\beta({A})", truth(l, r)

    @group
    def ends_of_integrals():
        f = R.choice([sp.exp(t ** 2), sp.sin(t ** 2), 1 / (1 + t ** 4), sp.sqrt(1 + t ** 2), t * sp.exp(-t), sp.cos(t) ** 2])
        a, b = R.choice([sp.Integer(0), sp.Integer(1), x]), R.choice([x ** 2, 2 * x, x ** 3, sp.sin(x)])
        d = f.subs(t, b) * sp.diff(b, x) - f.subs(t, a) * sp.diff(a, x)
        whole = rf"\int_{{{L(a)}}}^{{{L(b)}}}{L(f)}\,dt"
        yield [], rf"\frac{{d}}{{dx}}{whole}={L(d)}", "真"
        yield [], rf"\frac{{d}}{{dx}}{whole}={L(d + x)}", "偽"
        yield [f"F(x)={whole}"], f"F'(x)={L(d)}", "真"
        yield [f"F(x)={whole}"], f"F'(x)={L(d + 1)}", "偽"
        yield [f"F(x)={whole}"], f"F''(x)={L(sp.diff(d, x))}", "真"
        yield [f"F(x)={whole}"], f"F'(1)={L(d.subs(x, 1))}", "真"

    @group
    def formulas_of_order_n():
        a, b, n = nz(-3, 3), R.randint(1, 4), R.choice(["n", "m", "k"])
        k = sp.Symbol(n, integer=True, nonnegative=True)
        table = [(sp.exp(a * x), rf"\left({a}\right)^{{{n}}}e^{{{L(a * x)}}}", rf"{n}\,e^{{{L(a * x)}}}"),
                 (1 / (x + b), rf"\frac{{(-1)^{n}{n}!}}{{(x+{b})^{{{n}+1}}}}", rf"\frac{{(-1)^{n}{n}!}}{{(x+{b})^{n}}}"),
                 (x * sp.exp(x), rf"(x+{n})e^x", rf"(x+2{n})e^x"),
                 (sp.sin(x), rf"\sin\left(x+\frac{{{n}\pi}}{{2}}\right)", rf"\sin\left(x+{n}\pi\right)"),
                 (sp.log(x), rf"\frac{{(-1)^{{{n}-1}}({n}-1)!}}{{x^{n}}}", rf"\frac{{(-1)^{{{n}-1}}{n}!}}{{x^{n}}}")]
        f, right, wrong = R.choice(table)
        for w, line in (("真", right), ("偽", wrong)):
            yield [f"f(x)={L(f)}"], rf"f^{{({n})}}(x)={line}", w
            yield [], rf"\frac{{d^{n}}}{{dx^{n}}}\left({L(f)}\right)={line}", w

    @group
    def difference_quotients():
        f = R.choice([x ** 2, x ** 3 - x, 1 / x, sp.sin(x), sp.exp(2 * x), sp.cos(3 * x), 1 / (x ** 2 + 1)])
        rows, d = [f"f(x)={L(f)}"], sp.diff(f, x)
        q = r"\lim_{h\to0}\frac{f(x+h)-f(x)}{h}"
        yield rows, "f'(x)=" + q, "真"
        yield rows, "f'(x)=2" + q, "偽"
        yield rows, q + "=" + L(d), "真"
        yield rows, q + "=" + L(d + 1), "偽"
        yield rows, r"\lim_{h\to0}\frac{f(x+h)-f(x-h)}{2h}=" + L(d), "真"
        yield rows, r"\lim_{h\to0}\frac{f(1+h)-f(1)}{h}", num(d.subs(x, 1))

    @group
    def minors_of_jacobians():
        F, p = [smooth2() + z * nz(), smooth2() * z, smooth2()], [1, R.randint(0, 2), 2]
        rows = [f"F(x,y,z)={vec(F)}"]
        i, j = R.choice([(0, 1), (0, 2), (1, 2)])
        a, b = R.choice([(x, y), (y, z), (x, z)])
        d = sp.expand(sp.Matrix([F[i], F[j]]).jacobian([a, b]).det())
        frac = rf"\frac{{\partial(F_{i + 1},F_{j + 1})}}{{\partial({a},{b})}}"
        yield rows, frac + args(p), num(at(d, [x, y, z], p))
        yield rows, rf"\left.{frac}\right|_{{{args(p)}}}", num(at(d, [x, y, z], p))
        yield rows, rf"{frac}+\frac{{\partial(F_{i + 1},F_{j + 1})}}{{\partial({b},{a})}}=0", "真"

    return out
