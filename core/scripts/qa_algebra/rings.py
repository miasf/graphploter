"""検算の行: 環・体・多項式（単元・零因子・イデアル・有限体・因数分解・最小多項式・終結式・判別式・割り算・根と係数・対称式）"""
import itertools
import math

import sympy as sp

from base import *

X = sp.Symbol("x")


@group
def residue_ring_elements():
    n = R.randint(4, 30)
    D = [rf"R=\mathbb Z/{n}\mathbb Z"]
    U = [x for x in range(n) if math.gcd(x, n) == 1]
    k = R.randrange(8)
    zd = [x for x in range(n) if any(x * y % n == 0 for y in range(1, n))]
    if k == 0:
        yield D, r"\left|R^\times\right|", len(U)
        yield D, rf"R^\times={fin(U)}", "真"
        yield D, r"\left|\{a\in R\mid\exists b\in R,\ ab=1\}\right|", len(U)
    elif k == 1:
        yield D, r"\left|\{a\in R\mid\exists b\in R,\ b\ne0\land ab=0\}\right|", len(zd)
        yield D, r"\left|\{a\in R\mid a\ne0,\ \exists b\in R\setminus\{0\},\ ab=0\}\right|", len(zd) - 1
    elif k == 2:
        yield D, r"\left|\{e\in R\mid e^2=e\}\right|", sum(x * x % n == x for x in range(n))
        yield D, r"\left|\{a\in R\mid\exists k\in\mathbb N,\ a^k=0\}\right|", sum(pow(x, 10, n) == 0 for x in range(n))
    elif k == 3:
        yield D, r"\forall a,b\in R\left(ab=0\Rightarrow a=0\lor b=0\right)", tf(is_prime(n))
        yield D, r"\forall a\in R\left(a\ne0\Rightarrow\exists b\in R,\ ab=1\right)", tf(is_prime(n))
        yield D, r"R\ \text{は体}", tf(is_prime(n))
        yield D, r"R\ \text{は整域}", tf(is_prime(n))
    elif k == 4:
        a, b = R.randrange(n), R.randrange(n)
        v = a * b % n
        for w in (v, (v + 1) % n):
            yield D, rf"[{a}][{b}]=[{w}]\text{{ in }}R", tf(w == v)
        v = (a * a + b) % n
        for w in (v, (v + 1) % n):
            yield D, rf"{a}^2+{b}={w}\text{{ in }}R", tf(w == v)
    elif k == 5:
        a, b, c = R.randint(1, n - 1), R.randint(0, n - 1), R.randint(0, n - 1)
        s = [x for x in range(n) if (a * x + b - c) % n == 0]
        yield D, rf"\left|\{{x\in R\mid {poly([a, b], 'x')}={c}\}}\right|", len(s)
        s = [x for x in range(n) if (x * x + a * x + b) % n == 0]
        yield D, rf"\left|\{{x\in R\mid {poly([1, a, b], 'x')}=0\}}\right|", len(s)
        yield D, rf"\{{x\in R\mid {poly([1, a, b], 'x')}=0\}}={fin(s)}", "真"
    elif k == 6:
        a = R.randrange(1, n)
        yield D, rf"{a}\in R^\times", tf(a in U)
        yield D, rf"\exists x\in R,\ {a}x=1", tf(a in U)
        if a in U:
            yield D, rf"{a}^{{-1}}={pow(a, -1, n)}\text{{ in }}R", "真"
            yield D, rf"{a}^{{-1}}={(pow(a, -1, n) + 1) % n}\text{{ in }}R", "偽"
    else:
        yield D, r"\sum_{x\in R}x=0\text{ in }R", tf(sum(range(n)) % n == 0)
        yield D, r"\forall a,b\in R,\ (a+b)^2=a^2+b^2", tf(n == 2)
        yield D, rf"\forall a\in R,\ {n}a=0", "真"


@group
def ideals():
    n = R.choice([6, 8, 9, 10, 12, 15, 16, 18, 20, 24, 30, 36])
    a, b, c = (R.randint(1, n - 1) for _ in range(3))
    D = [rf"R=\mathbb Z/{n}\mathbb Z"]
    I = lambda *g: generated(g, lambda x, y: (x + y) % n, 0)
    k = R.randrange(7)
    if k == 0:
        yield D, rf"({a})+({b})=({c})\text{{ in }}R", tf(I(a, b) == I(c))
        yield D, rf"({a})+({b})=({math.gcd(a, b)})\text{{ in }}R", "真"
        yield D, rf"({a},{b})=({math.gcd(a, b)})\text{{ in }}R", "真"
    elif k == 1:
        yield D, rf"({a})\cap({b})=({c})\text{{ in }}R", tf(I(a) & I(b) == I(c))
        P = I(a * b % n)
        yield D, rf"({a})({b})=({a})\cap({b})\text{{ in }}R", tf(P == I(a) & I(b))
    elif k == 2:
        yield D + [rf"I=({a})\text{{ in }}R"], "|I|", len(I(a))
        yield D + [rf"I=({a})\text{{ in }}R"], r"\left|R/I\right|", n // len(I(a))
        yield D + [rf"I=({a})\text{{ in }}R"], rf"{b}\in I", tf(b in I(a))
        g = math.gcd(a, n)
        yield D + [rf"I=({a})\text{{ in }}R"], r"R/I\ \text{は体}", tf(is_prime(g))
    elif k == 3:
        yield D, rf"({a})\subseteq({b})\text{{ in }}R", tf(I(a) <= I(b))
        yield D, rf"({a})=({b})\text{{ in }}R", tf(I(a) == I(b))
    elif k == 4:
        yield D, r"\left|\{I\mid I\trianglelefteq R\}\right|", len(divisors(n))
        yield D, r"\left|\operatorname{Spec}R\right|", len(factors(n))
    elif k == 5:
        rad = {x for x in range(n) if any(pow(x, j, n) in I(a) for j in range(1, 8))}
        yield D, rf"\left|\sqrt{{({a})}}\right|", "無視"
        yield D, rf"\sqrt{{({a})}}=({c})\text{{ in }}R", tf(rad == I(c))
        yield D, rf"\sqrt{{(0)}}=({math.prod(factors(n))})\text{{ in }}R", "真"
    else:
        g, l = math.gcd(a, b), math.lcm(a, b)
        yield [], rf"{a}\mathbb Z+{b}\mathbb Z={g}\mathbb Z", "真"
        yield [], rf"{a}\mathbb Z+{b}\mathbb Z={g + 1}\mathbb Z", "偽"
        yield [], rf"{a}\mathbb Z\cap {b}\mathbb Z={l}\mathbb Z", "真"
        yield [], rf"{a}\mathbb Z\cap {b}\mathbb Z={l + 1}\mathbb Z", "偽"
        yield [], rf"{a}\mathbb Z\subseteq {b}\mathbb Z", tf(a % b == 0)


def rpoly(p, d, monic=True):
    return tuple(R.randrange(p) for _ in range(d)) + (1 if monic else R.randrange(1, p),)


@group
def fp_polynomials():
    p = R.choice([2, 3, 5, 7])
    x = R.choice(["x", "t", "X"])
    ring = rf"\mathbb F_{p}[{x}]"
    f, g = rpoly(p, R.randint(1, 3)), rpoly(p, R.randint(1, 3))
    h = pmul(f, g, p)
    k = R.randrange(8)
    if k == 0:
        w = padd(h, (1,), p)
        yield [], rf"{pl(h, x)}=({pl(f, x)})({pl(g, x)})\text{{ in }}{ring}", "真"
        yield [], rf"{pl(w, x)}=({pl(f, x)})({pl(g, x)})\text{{ in }}{ring}", "偽"
        yield [], rf"({pl(f, x)})({pl(g, x)})={pl(h, x)}\ ({ring})", "真"
    elif k == 1:
        q = rpoly(p, R.randint(2, 4))
        yield [], rf"{pl(q, x)}\ \text{{は}}\ {ring}\ \text{{で既約}}", tf(irreducible(q, p))
    elif k == 2:
        c = rpoly(p, 1)
        a, b = pmul(f, c, p), pmul(g, c, p)
        d = pgcd(a, b, p)
        yield [], rf"\gcd({pl(a, x)},{pl(b, x)})={pl(d, x)}\text{{ in }}{ring}", "真"
        yield [], rf"\gcd({pl(a, x)},{pl(b, x)})={pl(padd(d, (1,), p), x)}\text{{ in }}{ring}", "偽"
    elif k == 3:
        q = rpoly(p, R.randint(2, 4))
        roots = [a for a in range(p) if sum(c * a**i for i, c in enumerate(q)) % p == 0]
        yield [], rf"\left|\{{x\in\mathbb F_{p}\mid {pl(q, 'x')}=0\}}\right|", len(roots)
        yield [], rf"\{{x\in\mathbb F_{p}\mid {pl(q, 'x')}=0\}}={fin(roots)}", "真"
        yield [], rf"\exists x\in\mathbb F_{p},\ {pl(q, 'x')}=0", tf(bool(roots))
    elif k == 4:
        yield [], rf"({x}+1)^{p}={x}^{p}+1\text{{ in }}{ring}", "真"
        q = 6 if p == 5 else p + 1
        yield [], rf"({x}+1)^{q}={x}^{q}+1\text{{ in }}{ring}", "偽"
        yield [], rf"{x}^{p}-{x}=" + "".join(f"({x}-{a})" if a else x for a in range(p)) + rf"\text{{ in }}{ring}", "真"
    elif k == 5:
        q = rpoly(p, R.randint(3, 4))
        a, r = pdivmod(q, g, p)
        yield [], rf"{pl(q, x)}=({pl(g, x)})({pl(a, x)})+{pl(r, x)}\text{{ in }}{ring}", "真"
        r2 = padd(r, (1,), p)
        yield [], rf"{pl(q, x)}=({pl(g, x)})({pl(a, x)})+{pl(r2, x)}\text{{ in }}{ring}", "偽"
        yield [], rf"{pl(g, x)}\mid {pl(q, x)}\text{{ in }}{ring}", tf(not r)
        yield [], rf"({pl(q, x)})\bmod({pl(g, x)})={pl(r, x)}\text{{ in }}{ring}", "真"
    elif k == 6:
        n = R.randint(2, 4 if p < 4 else 2)
        c = sum(irreducible(q, p) for q in polys(p, n))
        yield [], rf"\frac1{n}\sum_{{d\mid {n}}}\mu(d){p}^{{\frac{n}d}}", c
    else:
        d = trim([i * c % p for i, c in enumerate(h)][1:])
        yield [], rf"({pl(h, x)})'={pl(d, x)}\text{{ in }}{ring}", "真"
        yield [], rf"({pl(h, x)})'={pl(padd(d, (1,), p), x)}\text{{ in }}{ring}", "偽"


@group
def finite_fields():
    p, n = R.choice([(2, 2), (2, 3), (3, 2), (2, 4), (5, 2)])
    f = R.choice([q for q in polys(p, n) if irreducible(q, p)] if R.random() < 0.7 else list(polys(p, n)))
    ok = irreducible(f, p)
    x = "t"
    D = [rf"K=\mathbb F_{p}[t]/({pl(f, x)})"]
    a = (0, 1)
    red = lambda q: pdivmod(q, f, p)[1]

    def pw(q, e):
        out = (1,)
        for _ in range(e):
            out = red(pmul(out, q, p))
        return out

    E = [trim(c) for c in itertools.product(range(p), repeat=n)]
    k = R.randrange(7)
    if k == 0:
        yield D, "|K|", p**n
        yield D, r"K\ \text{は体}", tf(ok)
        yield D, r"\left|K^\times\right|", sum(any(red(pmul(u, v, p)) == (1,) for v in E) for u in E)
    elif k == 1:
        e = R.randint(2, 12)
        v = pw(a, e)
        yield D + ["a=[t]"], rf"a^{{{e}}}={pl(v, 'a')}", "真"
        yield D + ["a=[t]"], rf"a^{{{e}}}={pl(padd(v, (1,), p), 'a')}", "偽"
        yield D, rf"[t]^{{{e}}}=[{pl(v, 't')}]", "真"
    elif k == 2 and ok:
        o = next(j for j in range(1, p**n) if pw(a, j) == (1,))
        yield D + ["a=[t]"], r"\operatorname{ord}(a)", o
        inv = pw(a, o - 1)
        yield D + ["a=[t]"], rf"a^{{-1}}={pl(inv, 'a')}", "真"
        yield D + ["a=[t]"], rf"a^{{-1}}={pl(padd(inv, (1,), p), 'a')}", "偽"
        yield D + ["a=[t]"], r"\{a^k\mid k\in\mathbb N\}=K^\times", tf(o == p**n - 1)
    elif k == 3:
        yield D, rf"\forall x\in K,\ x^{{{p**n}}}=x", tf(all(pw(u, p**n) == u for u in E))
        yield D, rf"\forall x\in K,\ x^{p}=x", tf(all(pw(u, p) == u for u in E))
        yield D, rf"\forall x,y\in K,\ (x+y)^{p}=x^{p}+y^{p}", "真"
    elif k == 4:
        c = R.randrange(p)
        s = sum(padd(pw(u, 2), (c,), p) == () for u in E)
        yield D, rf"\left|\{{x\in K\mid x^2+{c}=0\}}\right|", s
        yield D, rf"\left|\{{x^2\mid x\in K\}}\right|", len({pw(u, 2) for u in E})
        yield D, rf"\exists x\in K,\ x^2+{c}=0", tf(s > 0)
    elif k == 5:
        u, v = R.choice(E[1:]), R.choice(E[1:])
        w = red(pmul(u, v, p))
        yield D, rf"[{pl(u, 't')}][{pl(v, 't')}]=[{pl(w, 't')}]", "真"
        yield D, rf"[{pl(u, 't')}][{pl(v, 't')}]=[{pl(padd(w, (1,), p), 't')}]", "偽"
        w = padd(u, v, p)
        yield D, rf"[{pl(u, 't')}]+[{pl(v, 't')}]=[{pl(w, 't')}]", "真"
    else:
        q = R.choice([4, 8, 9, 16, 25])
        yield [], rf"\left|\mathbb F_{{{q}}}\right|", q
        yield [], rf"\left|\mathbb F_{{{q}}}^\times\right|", q - 1
        e = R.randint(1, q)
        s = 0 if e % (q - 1) else -1
        P = min(factors(q))
        yield [], rf"\sum_{{x\in\mathbb F_{{{q}}}}}x^{{{e}}}={s % P}", "真"
        yield [], rf"\sum_{{x\in\mathbb F_{{{q}}}}}x^{{{e}}}={(s + 1) % P}", "偽"


@group
def quadratic_fields():
    d = R.choice([2, 3, 5, 6, 7, -1, -2, -3, -5])
    a, b, c, e = (R.randint(-4, 4) or 1 for _ in range(4))
    r = rf"\sqrt{{{d}}}" if d > 0 else (r"i" if d == -1 else rf"\sqrt{{{d}}}")
    K = [rf"K=\mathbb Q({r})"]
    el = lambda u, v: num(u) + ("+" if v > 0 else "-") + ("" if abs(v) == 1 else num(abs(v))) + r if v else num(u)
    k = R.randrange(6)
    if k == 0:
        yield K, rf"N_{{K/\mathbb Q}}({el(a, b)})", a * a - d * b * b
        yield K, rf"\operatorname{{Tr}}_{{K/\mathbb Q}}({el(a, b)})", 2 * a
    elif k == 1:
        u, v = a * c + d * b * e, a * e + b * c
        yield [], rf"({el(a, b)})({el(c, e)})={el(u, v)}", "真"
        yield [], rf"({el(a, b)})({el(c, e)})={el(u + 1, v)}", "偽"
    elif k == 2:
        N = a * a - d * b * b
        u, v = F(a, N), F(-b, N)
        yield K, rf"\frac1{{{el(a, b)}}}={el(u, v)}", "真"
        yield K, rf"\frac1{{{el(a, b)}}}={el(u, -v)}", "偽"
    elif k == 3:
        m = R.choice([2, 3, 5, 6, 7, 8, 12, 18, 20])
        inn = d > 0 and (math.isqrt(m * d) ** 2 == m * d)
        yield K, rf"\sqrt{{{m}}}\in K", tf(inn)
        yield K, rf"[K:\mathbb Q]", 2
        m1, m2 = R.sample([2, 3, 5, 6, 7, 10, 8, 12], 2)
        s = lambda q: math.prod(p for p, x in factors(q).items() if x % 2)
        deg = 2 if s(m1) == s(m2) else 4
        yield [], rf"[\mathbb Q(\sqrt{{{m1}}},\sqrt{{{m2}}}):\mathbb Q]", deg
    elif k == 4:
        n = R.randint(2, 30)
        m = R.choice([2, 3, 4, 5])
        x = sp.Symbol("x")
        deg = sp.degree(sp.minimal_polynomial(sp.root(n, m), x), x)
        yield [], rf"[\mathbb Q(\sqrt[{m}]{{{n}}}):\mathbb Q]", int(deg)
    else:
        n = R.randint(2, 40)
        yield [], rf"\left|\{{(a,b)\in\mathbb Z^2\mid a^2+b^2={n}\}}\right|", sum(u * u + v * v == n for u in range(-7, 8) for v in range(-7, 8))
        u, v, w, z = (R.randint(-5, 5) or 1 for _ in range(4))
        q = (u * w + v * z, v * w - u * z)
        div = all(t % (w * w + z * z) == 0 for t in q)
        g = lambda s, t: f"{s}{'+' if t > 0 else '-'}{'' if abs(t) == 1 else abs(t)}i"
        yield [], rf"{g(w, z)}\mid {g(u, v)}\text{{ in }}\mathbb Z[i]", tf(div)


@group
def minimal_polynomials():
    x = X
    a, b = R.sample([2, 3, 5, 6, 7], 2)
    c = R.randint(1, 4)
    k = R.randrange(4)
    cases = [
        (rf"\sqrt{{{a}}}+\sqrt{{{b}}}", sp.sqrt(a) + sp.sqrt(b)),
        (rf"{c}+\sqrt{{{a}}}", c + sp.sqrt(a)),
        (rf"\sqrt[3]{{{a}}}", sp.cbrt(a)),
        (rf"\sqrt{{{a}+\sqrt{{{b}}}}}", sp.sqrt(a + sp.sqrt(b))),
        (rf"\frac{{{c}+\sqrt{{{a}}}}}2", (c + sp.sqrt(a)) / 2),
        (rf"\sqrt{{{a}}}+i", sp.sqrt(a) + sp.I),
    ]
    t, v = R.choice(cases)
    m = sp.Poly(sp.minimal_polynomial(v, x), x)
    cs = [F(int(q.p), int(q.q)) for q in m.monic().all_coeffs()]
    bad = cs[:-1] + [cs[-1] + 1]
    if k == 0:
        put = lambda c: poly(c, "X").replace("X", rf"\left({t}\right)") + "=0"
        yield [], put(cs), "真"
        yield [], put(bad), "偽"
    elif k == 1:
        yield [f"p(x)={poly(cs, 'x')}"], rf"p\left({t}\right)=0", "真"
        yield [f"p(x)={poly(bad, 'x')}"], rf"p\left({t}\right)=0", "偽"
        yield [], rf"[\mathbb Q({t}):\mathbb Q]", len(cs) - 1
    elif k == 2:
        n = R.choice([1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 12, 15])
        q = sp.Poly(sp.cyclotomic_poly(n, x), x).all_coeffs()
        yield [], rf"\prod_{{\substack{{1\le k\le {n}\\\gcd(k,{n})=1}}}}\left(2-e^{{\frac{{2\pi ik}}{{{n}}}}}\right)", int(sp.cyclotomic_poly(n, 2))
        yield [], rf"\Phi_{{{n}}}(2)", int(sp.cyclotomic_poly(n, 2))
        yield [], rf"\Phi_{{{n}}}(x)={poly([int(c) for c in q], 'x')}", "真"
    else:
        M = [[R.randint(-2, 3), R.randint(-2, 2)], [R.randint(-2, 2), R.randint(-2, 3)]]
        tr, de = M[0][0] + M[1][1], M[0][0] * M[1][1] - M[0][1] * M[1][0]
        mt = r"A=\begin{pmatrix}%d&%d\\%d&%d\end{pmatrix}" % (*M[0], *M[1])
        t1 = "" if tr == 0 else f"{'-' if tr > 0 else '+'}{'' if abs(tr) == 1 else abs(tr)}A"
        t2 = "" if de == 0 else f"{'+' if de > 0 else '-'}{'' if abs(de) == 1 else abs(de)}I"
        yield [mt], f"A^2{t1}{t2}=O", "真"
        yield [mt], f"A^2{t1}{t2}+I=O", "偽"


def rz(d, m=4, monic=False):
    return [1 if monic else R.choice([-2, -1, 1, 2, 3])] + [R.randint(-m, m) for _ in range(d)]


def sy(cs):
    return sp.Poly(cs, X)


def res(f, g):
    """シルベスターの行列の行列式（sympy の resultant は、次数の小さい方が先のとき符号が定義と違うことがある）"""
    m, n = len(f) - 1, len(g) - 1
    rows = [[0] * i + f + [0] * (n - 1 - i) for i in range(n)] + [[0] * i + g + [0] * (m - 1 - i) for i in range(m)]
    return int(sp.Matrix(rows).det()) if rows else 1


def num_of(q):
    q = sp.Rational(q)
    return F(int(q.p), int(q.q))


@group
def resultants():
    f, g = rz(R.randint(1, 3)), rz(R.randint(1, 3))
    k = R.randrange(7)
    P, Q = poly(f, "x"), poly(g, "x")
    if k == 0:
        v = res(f, g)
        yield [], rf"\operatorname{{Res}}({P},{Q})", v
        yield [], rf"\operatorname{{Res}}_x({P},{Q})", v
        yield [f"f(x)={P}", f"g(x)={Q}"], r"\operatorname{Res}(f,g)", v
        yield from pair([], lambda w: rf"\operatorname{{Res}}({P},{Q})={w}", v, near(v))
    elif k == 1:
        f = rz(R.randint(2, 4))
        P = poly(f, "x")
        v = int(sp.discriminant(sy(f)))
        yield [], rf"\operatorname{{disc}}({P})", v
        yield [f"f(x)={P}"], r"\operatorname{disc}(f)", "無視"
        yield from pair([], lambda w: rf"\operatorname{{disc}}({P})={w}", v, near(v))
    elif k == 2:
        s, t = R.randint(1, 5), R.randint(-3, 3)
        yield [], rf"\operatorname{{disc}}(ax^2+bx+c)=b^2-4ac", "真"
        yield [], rf"\operatorname{{disc}}(ax^2+bx+c)=b^2+4ac", "偽"
        yield [], rf"\operatorname{{disc}}(x^3+px+q)=-4p^3-27q^2", "真"
        yield [], rf"\operatorname{{disc}}(x^3+px+q)=-4p^3+27q^2", "偽"
        e = sp.expand(sp.discriminant(X**3 + s * X**2 + sp.Symbol("q"), X))
        yield [], rf"\operatorname{{disc}}(x^3+{s}x^2+q)=-27q^2-{4*s**3}q", tf(sp.expand(e - (-27 * sp.Symbol("q") ** 2 - 4 * s**3 * sp.Symbol("q"))) == 0)
    elif k == 3:
        c = R.randint(-3, 3)
        a = [1, -c]
        A, B = sp.Poly(a, X) * sy(f), sp.Poly(a, X) * sy(g)
        A, B = [int(v) for v in A.all_coeffs()], [int(v) for v in B.all_coeffs()]
        yield [], rf"\operatorname{{Res}}({poly(A, 'x')},{poly(B, 'x')})", 0
        yield [], rf"\operatorname{{Res}}({poly(A, 'x')},{poly(B, 'x')})=0", "真"
    elif k == 4:
        m, n = len(f) - 1, len(g) - 1
        yield [], rf"\operatorname{{Res}}({P},{Q})=(-1)^{{{m}\cdot {n}}}\operatorname{{Res}}({Q},{P})", "真"
        v = res(f, g)
        yield [], rf"\operatorname{{Res}}({P},{Q})=\operatorname{{Res}}({Q},{P})", tf(m * n % 2 == 0 or v == 0)
    elif k == 5:
        r = R.sample(range(-4, 5), 3)
        v = math.prod((a - b) ** 2 for a, b in itertools.combinations(r, 2))
        c = [int(q) for q in sp.Poly(sp.prod(X - q for q in r), X).all_coeffs()]
        yield [], rf"\operatorname{{disc}}({poly(c, 'x')})", v
        fac = "".join("(x%s)" % (f"-{q}" if q > 0 else f"+{-q}") if q else "x" for q in r)
        yield [], rf"\operatorname{{disc}}({fac})", v
    else:
        a = R.randint(-4, 4)
        v = sum(c * a ** (len(f) - 1 - i) for i, c in enumerate(f))
        yield [], rf"\operatorname{{Res}}(x{'-' if a >= 0 else '+'}{abs(a)},{P})", v


@group
def polynomial_division():
    f, g = rz(R.randint(2, 4)), rz(R.randint(1, 2), monic=True)
    q, r = sp.div(sy(f), sy(g))
    ints = lambda p: [int(c) for c in p.all_coeffs()]
    P, Q = poly(f, "x"), poly(g, "x")
    A, B = poly(ints(q), "x"), poly(ints(r), "x")
    k = R.randrange(8)
    if k == 0:
        Z = R.choice([r"\mathbb Q[x]", r"\mathbb Z[x]", r"\mathbb R[x]"])
        yield [], rf"{P}=({Q})({A})+({B})\text{{ in }}{Z}", "真"
        yield [], rf"{P}=({Q})({A})+({B})+1\text{{ in }}{Z}", "偽"
        yield [], rf"\forall x\in\mathbb R,\ {P}=({Q})({A})+({B})", "真"
    elif k == 1:
        a = R.randint(-4, 4)
        v = sum(c * a ** (len(f) - 1 - i) for i, c in enumerate(f))
        yield [f"p(x)={P}"], f"p({a})", v
        s = f"x{'-' if a >= 0 else '+'}{abs(a)}"
        yield [], rf"{s}\mid {P}", tf(v == 0)
        yield [], rf"({P})\bmod({s})={v}\text{{ in }}\mathbb Q[x]", "真"
        yield [], rf"({P})\bmod({s})={v + 1}\text{{ in }}\mathbb Q[x]", "偽"
    elif k == 2:
        c = rz(1, monic=True)
        a, b = sy(f) * sy(c), sy(g) * sy(c)
        d = [num_of(t) for t in sp.gcd(a, b).monic().all_coeffs()]
        yield [], rf"\gcd({poly(ints(a), 'x')},{poly(ints(b), 'x')})={poly(d, 'x')}\text{{ in }}\mathbb Q[x]", "真"
        yield [], rf"\gcd({poly(ints(a), 'x')},{poly(ints(b), 'x')})={poly(d[:-1] + [d[-1] + 1], 'x')}\text{{ in }}\mathbb Q[x]", "偽"
    elif k == 3:
        h = sy(f) * sy(g)
        yield [], rf"{Q}\mid {poly(ints(h), 'x')}", "真"
        yield [], rf"{Q}\mid {poly(ints(h + 1), 'x')}", "偽"
        yield [f"f(x)={poly(ints(h), 'x')}", f"g(x)={Q}"], r"g\mid f", "真"
    elif k == 4:
        rs = R.sample(range(-5, 6), 3)
        c = [int(t) for t in sp.Poly(sp.prod(X - t for t in rs), X).all_coeffs()]
        p = poly(c, "x")
        yield [], rf"\{{x\in\mathbb R\mid {p}=0\}}={fin(sorted(rs))}", "真"
        w = sorted(rs[:-1] + [rs[-1] + 20])
        yield [], rf"\{{x\in\mathbb R\mid {p}=0\}}={fin(w)}", "偽"
        yield [], rf"\sum_{{x\in\{{x\in\mathbb R\mid {p}=0\}}}}x^2", sum(t * t for t in rs)
        yield [f"f(x)={p}"], r"\sum_{f(x)=0}x", sum(rs)
        fac = "".join("(x%s)" % (f"-{t}" if t > 0 else f"+{-t}") if t else "x" for t in rs)
        yield [], rf"{p}={fac}\text{{ in }}\mathbb Z[x]", "真"
        yield [], rf"{p}={fac}+x\text{{ in }}\mathbb Z[x]", "偽"
    elif k == 5:
        n = R.randint(3, 40)
        a = R.randint(-3, 3)
        v = (1 if a >= 0 or n % 2 == 0 else -1) * abs(a) ** n
        s = f"x{'-' if a > 0 else '+'}{abs(a)}" if a else "x"
        yield [], rf"x-1\mid x^{{{n}}}-1", "真"
        yield [], rf"x+1\mid x^{{{n}}}+1", tf(n % 2 == 1)
        m = R.randint(2, 9)
        yield [], rf"x^{m}-1\mid x^{{{n}}}-1", tf(n % m == 0)
    elif k == 6:
        cs = rz(R.randint(2, 4))
        fl = sp.factor_list(sy(cs))
        irr = len(fl[1]) == 1 and fl[1][0][1] == 1
        yield [], rf"{poly(cs, 'x')}\ \text{{は}}\ \mathbb Q[x]\ \text{{で既約}}", tf(irr)
    else:
        a, b = R.randint(1, 5), R.randint(1, 5)
        yield [], rf"x^4+4\cdot {a}^4=(x^2+{2*a}x+{2*a*a})(x^2-{2*a}x+{2*a*a})\text{{ in }}\mathbb Z[x]", "真"
        yield [], rf"x^4+{b}=(x^2+{2*a}x+{2*a*a})(x^2-{2*a}x+{2*a*a})\text{{ in }}\mathbb Q[x]", tf(b == 4 * a**4)


@group
def roots_and_coefficients():
    b, c = R.randint(-6, 6), R.randint(-6, 6) or 1
    d = b * b - 4 * c
    p2 = b * b - 2 * c
    k = R.randrange(5)
    s = poly([1, b, c], "x")
    if k == 0:
        yield [], rf"\forall \alpha,\beta\in\mathbb C\left(\alpha+\beta={-b}\land\alpha\beta={c}\Rightarrow\alpha^2+\beta^2={p2}\right)", "真"
        yield [], rf"\forall \alpha,\beta\in\mathbb C\left(\alpha+\beta={-b}\land\alpha\beta={c}\Rightarrow\alpha^2+\beta^2={p2 + 1}\right)", "偽"
    elif k == 1:
        yield [], rf"\left|\{{x\in\mathbb R\mid {s}=0\}}\right|", 2 if d > 0 else 1 if d == 0 else 0
        yield [], rf"\left|\{{x\in\mathbb C\mid {s}=0\}}\right|", 1 if d == 0 else 2
        if d != 0:
            yield [], rf"\sum_{{x\in\{{z\in\mathbb C\mid {poly([1, b, c], 'z')}=0\}}}}x^2", p2
    elif k == 2 and d > 0:
        sq = rf"\sqrt{{{d}}}"
        A, B = rf"\left(\frac{{{-b}+{sq}}}2\right)", rf"\left(\frac{{{-b}-{sq}}}2\right)"
        yield [], rf"{A}+{B}", -b
        yield [], rf"{A}{B}", c
        p3 = -b * p2 - c * -b
        yield [], rf"{A}^3+{B}^3", p3
        yield from pair([], lambda w: rf"{A}^3+{B}^3={w}", p3, near(p3))
        yield from pair([], lambda w: rf"\frac1{{{A}}}+\frac1{{{B}}}={w}", num(F(-b, c)), [num(F(b, c) + 1), num(F(-b + 1, c))])
    elif k == 3:
        e1, e2, e3 = R.randint(-3, 3), R.randint(-3, 3), R.randint(-3, 3)
        q = e1 * e1 - 2 * e2
        p3 = e1**3 - 3 * e1 * e2 + 3 * e3
        pre = rf"a+b+c={e1}\land ab+bc+ca={e2}\land abc={e3}"
        yield [], rf"\forall a,b,c\in\mathbb C\left({pre}\Rightarrow a^3+b^3+c^3={p3}\right)", "真"
        yield [], rf"\forall a,b,c\in\mathbb C\left({pre}\Rightarrow a^3+b^3+c^3={p3 + 1}\right)", "偽"
        yield [], rf"\forall a,b,c\in\mathbb C\left({pre}\Rightarrow a^2+b^2+c^2={q}\right)", "真"
    else:
        n = R.randint(2, 9)
        yield [], rf"\prod_{{k=1}}^{{{n-1}}}\left(1-e^{{\frac{{2\pi ik}}{{{n}}}}}\right)", n
        yield [], rf"\sum_{{\zeta\in\{{z\in\mathbb C\mid z^{n}=1\}}}}\zeta", 0
        yield [], rf"\left|\{{z\in\mathbb C\mid z^{n}=1\}}\right|", n


IDENT = [
    ("x^3+y^3", "(x+y)^3-3xy(x+y)"),
    ("x^3+y^3+z^3-3xyz", "(x+y+z)(x^2+y^2+z^2-xy-yz-zx)"),
    ("x^2+y^2+z^2", "(x+y+z)^2-2(xy+yz+zx)"),
    ("(a^2+b^2)(c^2+d^2)", "(ac-bd)^2+(ad+bc)^2"),
    ("x^4+y^4", "((x+y)^2-2xy)^2-2x^2y^2"),
    ("(x+y)(y+z)(z+x)", "(x+y+z)(xy+yz+zx)-xyz"),
    ("(a-b)(b-c)(c-a)", "ab^2+bc^2+ca^2-a^2b-b^2c-c^2a"),
    ("x^5+y^5", "(x+y)(x^4-x^3y+x^2y^2-xy^3+y^4)"),
    ("(x-y)^2", "(x+y)^2-4xy"),
    ("x^2y+xy^2+y^2z+yz^2+z^2x+zx^2", "(x+y+z)(xy+yz+zx)-3xyz"),
    ("a^3+b^3+c^3", "(a+b+c)^3-3(a+b)(b+c)(c+a)"),
    ("(a^2-2b^2)(c^2-2d^2)", "(ac+2bd)^2-2(ad+bc)^2"),
]


@group
def symmetric_identities():
    l, r = R.choice(IDENT)
    vs = sorted({ch for ch in l if ch.isalpha()})
    q = r"\forall " + ",".join(vs) + r"\in\mathbb R,\ "
    wrong = R.choice([r + "+" + vs[0], r + "+1", r + "-" + "".join(vs)])
    yield [], q + f"{l}={r}", "真"
    yield [], q + f"{l}={wrong}", "偽"
    if R.random() < 0.3:
        yield [], q.replace(r"\mathbb R", R.choice([r"\mathbb C", r"\mathbb Z", r"\mathbb Q"])) + f"{l}={wrong}", "偽"
        yield [], q.replace(r"\mathbb R", R.choice([r"\mathbb C", r"\mathbb Z", r"\mathbb Q"])) + f"{l}={r}", "真"
