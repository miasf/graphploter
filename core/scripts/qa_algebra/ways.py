"""検算の行: 同じことを、短い書き方・教科書の定義の式そのまま（∀・∃・Σ・場合分けのまま）の両方で書いた行。

名前と数は毎回変わる。真の値と、少しだけ違う値を必ず対にし、答えは定義のままの総当たりで出す。組の名前は `ways_…`
"""
import itertools
import math

from base import *


def both(defs, rows, v, wrongs):
    """rows: 値を渡すと主張になる書き方の並び。正しい値と違う値で"""
    w = R.choice([x for x in wrongs if x != v])
    for f in rows:
        yield defs, f(v), "真"
        yield defs, f(w), "偽"


def letters(*kinds):
    return R.sample(list(kinds), len(kinds))


@group
def ways_divisors():
    g = R.randint(1, 9)
    a, b = g * R.randint(2, 15), g * R.randint(2, 15)
    d, k = letters("d", "k")
    k0 = R.randrange(4)
    if k0 == 0:
        yield from both([], [
            lambda v: rf"\gcd({a},{b})={v}",
            lambda v: rf"\max\{{{d}\in\mathbb N\mid {d}\mid {a}\land {d}\mid {b}\}}={v}",
            lambda v: rf"{v}\mid {a}\land {v}\mid {b}\land\forall {d}\in\mathbb N\left({d}\mid {a}\land {d}\mid {b}\Rightarrow {d}\mid {v}\right)",
            lambda v: rf"{v}\mid {a}\land {v}\mid {b}\land\forall {d}\in\mathbb N\left({d}\mid {a}\land {d}\mid {b}\Rightarrow {d}\le {v}\right)",
            lambda v: rf"\min\{{{a}x+{b}y\mid x,y\in\mathbb Z,\ {a}x+{b}y>0\}}={v}",
        ], math.gcd(a, b), near(math.gcd(a, b), 1))
    elif k0 == 1:
        l = math.lcm(a, b)
        yield from both([], [
            lambda v: rf"\operatorname{{lcm}}({a},{b})={v}",
            lambda v: rf"\min\{{m\in\mathbb N\mid {a}\mid m\land {b}\mid m\}}={v}",
            lambda v: rf"{a}\mid {v}\land {b}\mid {v}\land\forall m\in\mathbb N\left({a}\mid m\land {b}\mid m\Rightarrow {v}\mid m\right)",
        ], l, [l * 2, l + a, l + b, l + 1])
    elif k0 == 2:
        n = R.randint(2, 60)
        yield from both([], [
            lambda v: rf"\varphi({n})={v}",
            lambda v: rf"\left|\{{{k}\in\{{1,\ldots,{n}\}}\mid\gcd({k},{n})=1\}}\right|={v}",
            lambda v: rf"\sum_{{\substack{{1\le {k}\le {n}\\\gcd({k},{n})=1}}}}1={v}",
            lambda v: rf"\left|\{{{k}\in\{{1,\ldots,{n}\}}\mid\forall {d}\in\mathbb N\left({d}\mid {k}\land {d}\mid {n}\Rightarrow {d}=1\right)\}}\right|={v}",
        ], phi(n), near(phi(n), 1))
    else:
        n = R.randint(2, 90)
        s = sum(divisors(n))
        yield from both([], [
            lambda v: rf"\sigma({n})={v}",
            lambda v: rf"\sum_{{{d}\mid {n}}}{d}={v}",
            lambda v: rf"\sum_{{{d}\in\{{x\in\mathbb N\mid x\mid {n}\}}}}{d}={v}",
            lambda v: rf"\sum_{{{d}\in\{{x\in\{{1,\ldots,{n}\}}\mid\exists y\in\mathbb N,\ xy={n}\}}}}{d}={v}",
        ], s, near(s, 1))


@group
def ways_primes():
    n = R.randint(2, 120)
    p, d = letters("p", "d")
    k = R.randrange(4)
    if k == 0:
        t = tf(is_prime(n))
        yield [], rf"{n}\in\mathbb P", t
        yield [], rf"{n}>1\land\forall {d}\in\mathbb N\left({d}\mid {n}\Rightarrow {d}=1\lor {d}={n}\right)", t
        yield [], rf"\neg\exists a,b\in\mathbb N\left(a>1\land b>1\land ab={n}\right)", t
        yield [], rf"\left|\{{{d}\in\mathbb N\mid {d}\mid {n}\}}\right|=2", t
    elif k == 1:
        sq = any(e > 1 for e in factors(n).values())
        yield [], rf"\mu({n})=0", tf(sq)
        yield [], rf"\exists {p}\in\mathbb P,\ {p}^2\mid {n}", tf(sq)
        yield [], rf"\forall {p}\in\mathbb P,\ {p}^2\nmid {n}", tf(not sq)
        yield [], rf"\exists {d}\in\mathbb N\left({d}>1\land {d}^2\mid {n}\right)", tf(sq)
    elif k == 2:
        n = R.randint(1, 30)
        m = mobius(n)
        yield from both([], [
            lambda v: rf"\mu({n})={v}",
            lambda v: rf"\sum_{{\substack{{1\le k\le {n}\\\gcd(k,{n})=1}}}}e^{{\frac{{2\pi ik}}{{{n}}}}}={v}",
        ], m, [-1, 0, 1])
        f = r"f(n)=\begin{cases}1&n=1\\-\sum_{\substack{d\mid n\\d<n}}f(d)&n>1\end{cases}"
        yield [f], f"f({n})", m
    else:
        q = R.choice([2, 3, 5])
        m = q ** R.randint(0, 4) * R.randint(1, 20)
        v0 = factors(m).get(q, 0)
        yield from both([], [
            lambda v: rf"v_{q}({m})={v}",
            lambda v: rf"{q}^{{{v}}}\mid {m}\land {q}^{{{v}+1}}\nmid {m}",
            lambda v: rf"\max\{{k\in\mathbb N_0\mid {q}^k\mid {m}\}}={v}",
        ], v0, near(v0, 0))


@group
def ways_congruences():
    n = R.randint(3, 25)
    a, b = R.randint(-20, 60), R.randint(0, 24)
    k = R.randrange(5)
    x, y = letters("x", "y")
    if k == 0:
        if R.random() < 0.5:
            b = a + n * R.randint(1, 4)
        t = tf((a - b) % n == 0)
        yield [], rf"{a}\equiv {b}\pmod{{{n}}}", t
        yield [], rf"\exists k\in\mathbb Z,\ {a}-{b}={n}k" if a >= 0 else rf"\exists k\in\mathbb Z,\ {a}={b}+{n}k", t
        yield [], rf"{n}\mid ({a}-{b})", t
        yield [], rf"{a}\bmod {n}={b}\bmod {n}", t
    elif k == 1:
        m1, m2 = R.sample([3, 4, 5, 6, 8, 9, 10], 2)
        r, s = R.randrange(m1), R.randrange(m2)
        t = tf((r - s) % math.gcd(m1, m2) == 0)
        yield [], rf"\exists {x}\in\mathbb Z\left({x}\equiv {r}\pmod{{{m1}}}\land {x}\equiv {s}\pmod{{{m2}}}\right)", t
        yield [], rf"\exists {x}\in\mathbb Z\ \exists k,l\in\mathbb Z\left({x}={r}+{m1}k\land {x}={s}+{m2}l\right)", t
        yield [], rf"\exists k,l\in\mathbb Z,\ {r}+{m1}k={s}+{m2}l", t
    elif k == 2:
        p = R.choice(PRIMES[1:9])
        a = R.randint(1, 40)
        s = legendre(a, p)
        yield [], rf"\left(\frac{{{a}}}{{{p}}}\right)=1", tf(s == 1)
        yield [], rf"\left(\frac{{{a}}}{{{p}}}\right)=-1", tf(s == -1)
        yield [], rf"{p}\nmid {a}\land\exists {x}\in\mathbb Z,\ {x}^2\equiv {a}\pmod{{{p}}}", tf(s == 1)
        yield [], rf"\exists {x}\in\{{1,\ldots,{p - 1}\}},\ {p}\mid {x}^2-{a}", tf(s == 1)
        yield [], rf"{a}^{{{(p - 1) // 2}}}\equiv 1\pmod{{{p}}}", tf(s == 1)
        yield [], rf"\forall {x}\in\mathbb Z,\ {x}^2\not\equiv {a}\pmod{{{p}}}", tf(s == -1)
    elif k == 3:
        n = R.choice([7, 8, 9, 10, 11, 13, 14, 15, 16, 20, 21])
        a = R.choice([c for c in range(2, n) if math.gcd(c, n) == 1])
        o = order_mod(a, n)
        yield from both([], [
            lambda v: rf"\min\{{k\in\mathbb N\mid {a}^k\equiv 1\pmod{{{n}}}\}}={v}",
            lambda v: rf"{a}^{{{v}}}\equiv 1\pmod{{{n}}}\land\forall k\in\{{1,\ldots,{v - 1}\}},\ {a}^k\not\equiv 1\pmod{{{n}}}" if v > 1 else rf"{a}\equiv 1\pmod{{{n}}}",
            lambda v: rf"\left|\{{{a}^k\bmod {n}\mid k\in\mathbb N\}}\right|={v}",
        ], o, near(o, 1))
        yield [f"G=(\\mathbb Z/{n}\\mathbb Z)^\\times"], rf"\operatorname{{ord}}({a})={o}", "真"
        yield [f"G=(\\mathbb Z/{n}\\mathbb Z)^\\times"], rf"\operatorname{{ord}}({a})={o + 1}", "偽"
    else:
        a = R.randint(2, 30)
        t = tf(math.gcd(a, n) == 1)
        yield [], rf"\gcd({a},{n})=1", t
        yield [], rf"\exists {x},{y}\in\mathbb Z,\ {a}{x}+{n}{y}=1", t
        yield [], rf"\exists {x}\in\mathbb Z,\ {a}{x}\equiv 1\pmod{{{n}}}", t
        yield [], rf"\forall d\in\mathbb N\left(d\mid {a}\land d\mid {n}\Rightarrow d=1\right)", t


@group
def ways_fractions_and_pell():
    k = R.randrange(3)
    if k == 0:
        c = [R.randint(0, 5), R.randint(1, 6), R.randint(2, 6)]
        v = c[0] + 1 / (c[1] + F(1, c[2]))
        yield from both([], [
            lambda w: f"[{c[0]};{c[1]},{c[2]}]={num(w)}",
            lambda w: rf"{c[0]}+\cfrac{{1}}{{{c[1]}+\cfrac{{1}}{{{c[2]}}}}}={num(w)}",
        ], v, [v + F(1, v.denominator), F(v.numerator + 1, v.denominator + 1), 1 / v])
    elif k == 1:
        d = R.choice([2, 3, 5, 6, 7, 8, 10, 11, 12, 15])
        y = next(y for y in range(1, 99) if math.isqrt(d * y * y + 1) ** 2 == d * y * y + 1)
        x = math.isqrt(d * y * y + 1)
        yield from both([], [
            lambda v: rf"\min\{{x\in\mathbb N\mid\exists y\in\mathbb N,\ x^2-{d}y^2=1\}}={v}",
            lambda v: rf"\exists y\in\mathbb N,\ {v}^2-{d}y^2=1",
        ], x, near(x, 2))
        yield [], rf"\forall x,y\in\mathbb N\left(x^2-{d}y^2=1\Rightarrow x\ge {x}\right)", "真"
        yield [], rf"\forall x,y\in\mathbb N\left(x^2-{d}y^2=1\Rightarrow x\ge {x + 1}\right)", "偽"
    else:
        n = R.randint(1, 50)
        s = [(a, b) for a in range(8) for b in range(8) if a * a + b * b == n]
        a, b = letters("a", "b")
        yield [], rf"\exists {a},{b}\in\mathbb Z,\ {n}={a}^2+{b}^2", tf(bool(s))
        yield [], rf"\{{({a},{b})\in\mathbb Z^2\mid {a}^2+{b}^2={n}\}}=\varnothing", tf(not s)
        yield [], rf"\left|\{{({a},{b})\in\mathbb Z^2\mid {a}^2+{b}^2={n}\}}\right|=0", tf(not s)


@group
def ways_permutations():
    n = R.randint(3, 5)
    s, t = rperm(n), rperm(n)
    a = R.choice([r"\sigma", r"\tau", r"\rho", "s"])
    D = [f"{a}={R.choice([cyc, two_line])(s)}"]
    k = R.randrange(4)
    if k == 0:
        o = perm_order(s)
        yield from both(D, [
            lambda v: rf"\operatorname{{ord}}({a})={v}",
            lambda v: rf"\min\{{k\in\mathbb N\mid {a}^k=e\}}={v}",
            lambda v: rf"{a}^{{{v}}}=e\land\forall k\in\{{1,\ldots,{v - 1}\}},\ {a}^k\ne e" if v > 1 else f"{a}=e",
        ], o, near(o, 1))
    elif k == 1:
        g = sign(s)
        inv = sum(s[i] > s[j] for i, j in itertools.combinations(range(n), 2))
        yield from both(D, [
            lambda v: rf"\operatorname{{sgn}}({a})={v}",
            lambda v: rf"(-1)^{{\left|\{{(i,j)\in\{{1,\ldots,{n}\}}^2\mid i<j\land {a}(i)>{a}(j)\}}\right|}}={v}",
            lambda v: rf"\prod_{{1\le i<j\le {n}}}\frac{{{a}(j)-{a}(i)}}{{j-i}}={v}",
        ], g, [1, -1])
        yield D, rf"\left|\{{(i,j)\in\{{1,\ldots,{n}\}}^2\mid i<j\land {a}(i)>{a}(j)\}}\right|={inv}", "真"
    elif k == 2:
        D = [rf"{a}={two_line(s)}", rf"\pi={two_line(t)}"]
        c = compose(s, t) == compose(t, s)
        yield D, rf"{a}\pi=\pi {a}", tf(c)
        yield D, rf"{a}\circ\pi=\pi\circ {a}", tf(c)
        yield D, rf"\forall i\in\{{1,\ldots,{n}\}},\ {a}(\pi(i))=\pi({a}(i))", tf(c)
    else:
        # 共役な置換は、巡回の長さが同じもの
        ct = lambda q: sorted(map(len, cycles(q)))
        n = min(n, 4)
        s, t = rperm(n), rperm(n)
        D = [rf"{a}={two_line(s)}", rf"\pi={two_line(t)}"]
        c = tf(ct(s) == ct(t))
        yield D, rf"\exists g\in S_{n},\ g {a} g^{{-1}}=\pi", c
        yield D, rf"\exists g\in S_{n},\ g\circ {a}=\pi\circ g", c
        yield D, rf"\pi\in\{{g {a} g^{{-1}}\mid g\in S_{n}\}}", c


@group
def ways_subgroups():
    n = R.randint(4, 18)
    g, h = letters("g", "h")
    G = rf"G=\mathbb Z/{n}\mathbb Z"
    a = R.randint(1, n - 1)
    H = sorted({a * j % n for j in range(n)})
    k = R.randrange(4)
    if k == 0:
        S = sorted(set(H) ^ ({R.randint(1, n - 1)} if R.random() < 0.5 else set())) or [0]
        t = tf(0 in S and all((x - y) % n in S for x in S for y in S))
        # 整数を並べただけの H は整数の集合。H ⊆ G の行で、G の中の集合になる約束
        D = [G, f"H={fin(S)}", r"H\subseteq G"]
        yield D, r"H\le G", t
        yield D, rf"\forall {g},{h}\in H,\ {g}-{h}\in H", t
        yield D, rf"0\in H\land\forall {g},{h}\in H,\ {g}+{h}\in H", t
        yield D, rf"0\in H\land\forall {g}\in H\ \forall {h}\in H\left({g}+{h}\in H\land -{g}\in H\right)", t
    elif k == 1:
        c = R.randint(1, n - 1)
        co = sorted((c + x) % n for x in H)
        bad = sorted(set(co) ^ {R.randrange(n)})
        D = [G, rf"H=\langle {a}\rangle"]
        for s, t in ((co, "真"), (bad, "偽")):
            yield D, rf"{c}+H={fin(s)}", t
            yield D, rf"\{{{c}+{h}\mid {h}\in H\}}={fin(s)}", t
            yield D, rf"\{{x\in G\mid x-{c}\in H\}}={fin(s)}", t
            yield D, rf"\{{x\in G\mid\exists {h}\in H,\ x={c}+{h}\}}={fin(s)}", t
    elif k == 2:
        for s, t in ((H, "真"), (sorted(set(H) ^ {R.randrange(n)}), "偽")):
            yield [G], rf"\langle {a}\rangle={fin(s)}", t
            yield [G], rf"\{{{a}k\bmod {n}\mid k\in\mathbb Z\}}={fin(s)}", t
            yield [G], rf"\{{k\cdot {a}\mid k\in G\}}={fin(s)}", t
    else:
        cy = len(H) == n
        yield [G], rf"\langle {a}\rangle=G", tf(cy)
        yield [G], rf"\forall {g}\in G\ \exists k\in\mathbb Z,\ {g}=k\cdot {a}", tf(cy)
        yield [G], rf"\left|\langle {a}\rangle\right|={len(H)}", "真"
        yield [G], rf"\left|\langle {a}\rangle\right|={len(H) + 1}", "偽"


@group
def ways_nonabelian():
    name, n = R.choice([("S", 3), ("A", 4), ("D", 4), ("S", 4), ("D", 5)])
    if name == "D":
        r, s = tuple((i + 1) % n for i in range(n)), tuple(-i % n for i in range(n))
        E = list(generated([r, s], compose, tuple(range(n))))
    else:
        E = [q for q in itertools.permutations(range(n)) if name == "S" or sign(q) == 1]
    e = tuple(range(n))
    G = f"G={name}_{n}"
    g, h = letters("g", "h")
    com = lambda a, b: compose(a, b) == compose(b, a)
    Z = [z for z in E if all(com(z, y) for y in E)]
    k = R.randrange(3)
    if k == 0:
        yield from both([G], [
            lambda v: rf"\left|Z(G)\right|={v}",
            lambda v: rf"\left|\{{z\in G\mid\forall {g}\in G,\ z{g}={g}z\}}\right|={v}",
            lambda v: rf"\left|\{{z\in G\mid\forall {g}\in G,\ {g}z{g}^{{-1}}=z\}}\right|={v}",
        ], len(Z), near(len(Z), 1))
    elif k == 1 and name != "D":
        x = R.choice([q for q in E if q != e])
        H = generated([x], compose, e)
        t = tf(all(compose(compose(q, y), inverse(q)) in H for q in E for y in H))
        D = [G, rf"H=\langle{cyc(x)}\rangle"]
        yield D, r"H\trianglelefteq G", t
        yield D, rf"\forall {g}\in G\ \forall {h}\in H,\ {g}{h}{g}^{{-1}}\in H", t
        yield D, rf"\forall {g}\in G,\ {g}H=H{g}", t
        yield D, rf"\forall {g}\in G,\ {g}H{g}^{{-1}}=H", t
    else:
        t = tf(len(Z) == len(E))
        yield [G], rf"\forall {g},{h}\in G,\ {g}{h}={h}{g}", t
        yield [G], rf"\exists {g},{h}\in G,\ {g}{h}\ne {h}{g}", tf(len(Z) != len(E))
        yield [G], rf"\forall {g},{h}\in G,\ {g}{h}{g}^{{-1}}{h}^{{-1}}=e", t
        m = R.choice([2, 3, 4, 6])
        c = sum(power(q, m) == e for q in E)
        yield [G], rf"\left|\{{{g}\in G\mid {g}^{m}=e\}}\right|={c}", "真"
        yield [G], rf"\left|\{{{g}\in G\mid {g}^{m}=e\}}\right|={c + 1}", "偽"


@group
def ways_homomorphisms():
    m = R.randint(4, 14)
    n = R.choice([d for d in range(2, 15) if math.gcd(m, d) > 1])
    c = n // math.gcd(m, n) * R.randint(1, 3)
    f, x = R.choice(["f", r"\varphi", "h", r"\psi"]), R.choice(["x", "a", "t"])
    D = [rf"{f}:\mathbb Z/{m}\mathbb Z\to\mathbb Z/{n}\mathbb Z", f"{f}({x})={c if c > 1 else ''}{x}"]
    A = rf"\mathbb Z/{m}\mathbb Z"
    K = [a for a in range(m) if c * a % n == 0]
    I = sorted({c * a % n for a in range(m)})
    k = R.randrange(3)
    if k == 0:
        for s, t in ((K, "真"), (sorted(set(K) ^ {R.randint(1, m - 1)}), "偽")):
            yield D, rf"\ker {f}={fin(s)}", t
            yield D, rf"\{{u\in {A}\mid {f}(u)=0\}}={fin(s)}", t
            yield D, rf"{f}^{{-1}}(\{{0\}})={fin(s)}", t
    elif k == 1:
        for s, t in ((I, "真"), (sorted(set(I) ^ {R.randrange(n)}), "偽")):
            yield D, rf"\operatorname{{im}} {f}={fin(s)}", t
            yield D, rf"\{{{f}(u)\mid u\in {A}\}}={fin(s)}", t
            yield D, rf"\{{v\in\mathbb Z/{n}\mathbb Z\mid\exists u\in {A},\ {f}(u)=v\}}={fin(s)}", t
    else:
        t = tf(len(K) == 1)
        yield D, rf"\ker {f}=\{{0\}}", t
        yield D, rf"\forall a,b\in {A}\left({f}(a)={f}(b)\Rightarrow a=b\right)", t
        yield D, rf"{f}\ \text{{は単射}}", t
        t = tf(len(I) == n)
        yield D, rf"{f}\ \text{{は全射}}", t
        yield D, rf"\forall b\in\mathbb Z/{n}\mathbb Z\ \exists a\in {A},\ {f}(a)=b", t


@group
def ways_rings():
    n = R.randint(4, 24)
    N = R.choice(["R", "A", "S"])
    D = [rf"{N}=\mathbb Z/{n}\mathbb Z"]
    a, b = letters("a", "b")
    U = [x for x in range(n) if math.gcd(x, n) == 1]
    k = R.randrange(5)
    if k == 0:
        for s, t in ((U, "真"), (sorted(set(U) ^ {R.randrange(n)}), "偽")):
            yield D, rf"{N}^\times={fin(s)}", t
            yield D, rf"\{{{a}\in {N}\mid\exists {b}\in {N},\ {a}{b}=1\}}={fin(s)}", t
    elif k == 1:
        t = tf(is_prime(n))
        yield D, rf"{N}\ \text{{は体}}", t
        yield D, rf"\forall {a}\in {N}\left({a}\ne0\Rightarrow\exists {b}\in {N},\ {a}{b}=1\right)", t
        yield D, rf"{N}\ \text{{は整域}}", t
        yield D, rf"\forall {a},{b}\in {N}\left({a}{b}=0\Rightarrow {a}=0\lor {b}=0\right)", t
        yield D, rf"\neg\exists {a},{b}\in {N}\left({a}\ne0\land {b}\ne0\land {a}{b}=0\right)", t
    elif k == 2:
        u, v, w = (R.randint(1, n - 1) for _ in range(3))
        w = R.choice([w, math.gcd(u, v)])
        I = lambda *g: generated(g, lambda x, y: (x + y) % n, 0)
        t = tf(I(u, v) == I(w))
        yield D, rf"({u})+({v})=({w})\text{{ in }}{N}", t
        yield D, rf"\{{{u}x+{v}y\mid x,y\in {N}\}}=\{{{w}z\mid z\in {N}\}}", t
        yield D, rf"({u},{v})=({w})\text{{ in }}{N}", t
    elif k == 3:
        z = [x for x in range(n) if any(pow(x, j, n) == 0 for j in range(1, 6))]
        for s, t in ((z, "真"), (sorted(set(z) ^ {R.randint(1, n - 1)}), "偽")):
            yield D, rf"\{{{a}\in {N}\mid\exists k\in\mathbb N,\ {a}^k=0\}}={fin(s)}", t
            yield D, rf"\sqrt{{(0)}}={fin(s)}\text{{ in }}{N}", t
    else:
        c = R.randrange(n)
        s = [x for x in range(n) if (x * x - c) % n == 0]
        yield D, rf"\exists x\in {N},\ x^2={c}", tf(bool(s))
        yield [], rf"\exists x\in\mathbb Z,\ x^2\equiv {c}\pmod{{{n}}}", tf(bool(s))
        yield [], rf"\exists x\in\mathbb Z\ \exists k\in\mathbb Z,\ x^2={c}+{n}k", tf(bool(s))


@group
def ways_polynomials():
    k = R.randrange(6)
    if k == 0:
        p = R.choice([2, 3, 5])
        q = rp = tuple(R.randrange(p) for _ in range(R.randint(2, 3))) + (1,)
        t = tf(irreducible(rp, p))
        Q = pl(q, "x")
        yield [], rf"{Q}\ \text{{は}}\ \mathbb F_{p}[x]\ \text{{で既約}}", t
        # 次数 2・3 では、既約 ⇔ 根が無い
        yield [], rf"\forall x\in\mathbb F_{p},\ {Q}\ne0", t
        yield [], rf"\neg\exists a\in\mathbb F_{p},\ {pl(q, 'a')}=0", t
        yield [], rf"\{{x\in\{{0,\ldots,{p - 1}\}}\mid {Q}\equiv0\pmod{{{p}}}\}}=\varnothing", t
    elif k == 1:
        r = R.sample(range(-4, 6), 3)
        c = [1, -sum(r), r[0] * r[1] + r[1] * r[2] + r[2] * r[0], -math.prod(r)]
        P = poly(c, "x")
        disc = ((r[0] - r[1]) * (r[1] - r[2]) * (r[2] - r[0])) ** 2
        a, b, g = (f"({v})" if v < 0 else str(v) for v in r)
        yield from both([], [
            lambda v: rf"\operatorname{{disc}}({P})={v}",
            lambda v: rf"({a}-{b})^2({b}-{g})^2({g}-{a})^2={v}",
        ], disc, near(disc))
        for e, v in ((1, sum(r)), (2, sum(x * x for x in r)), (3, sum(x**3 for x in r))):
            yield from both([], [
                lambda w: rf"\sum_{{{P}=0}}x^{e}={w}",
                lambda w: rf"\sum_{{x\in\{{x\in\mathbb C\mid {P}=0\}}}}x^{e}={w}",
                lambda w: rf"{a}^{e}+{b}^{e}+{g}^{e}={w}",
            ], v, near(v))
    elif k == 2:
        # 終結式 = シルベスターの行列式 = 根の差の積
        r, s = R.sample(range(-3, 5), 2), R.randint(-3, 4)
        c = [1, -sum(r), math.prod(r)]
        v0 = math.prod(x - s for x in r)
        lin = poly([1, -s], "x")
        m = r"\begin{vmatrix}%d&%d&%d\\1&%d&0\\0&1&%d\end{vmatrix}" % (*c, -s, -s)
        yield from both([], [
            lambda v: rf"\operatorname{{Res}}({poly(c, 'x')},{lin})={v}",
            lambda v: rf"{m}={v}",
            lambda v: rf"\prod_{{{poly(c, 'x')}=0}}({lin})={v}",
        ], v0, near(v0))
    elif k == 3:
        a = R.randint(-3, 3)
        f = [1, R.randint(-4, 4), R.randint(-4, 4), R.randint(-6, 6)]
        if R.random() < 0.5:
            f[3] = -(a**3 + f[1] * a * a + f[2] * a)
        t = tf(a**3 + f[1] * a * a + f[2] * a + f[3] == 0)
        P, lin = poly(f, "x"), poly([1, -a], "x")
        yield [], rf"{lin}\mid {P}\text{{ in }}\mathbb Q[x]", t
        yield [f"p(x)={P}"], f"p({a})=0", t
        yield [], rf"\exists q\in\mathbb Q[x],\ {P}=({lin})q", t
        yield [], rf"\exists b,c\in\mathbb Z\ \forall x\in\mathbb R,\ {P}=({lin})(x^2+bx+c)", t
    elif k == 4:
        b, c = R.randint(-6, 6), R.randint(-6, 6)
        P = poly([1, b, c], "x")
        s = math.isqrt(b * b - 4 * c) ** 2 == b * b - 4 * c if b * b >= 4 * c else False
        yield [], rf"{P}\ \text{{は}}\ \mathbb Q[x]\ \text{{で既約}}", tf(not s)
        yield [], rf"\neg\exists x\in\mathbb Q,\ {P}=0", tf(not s)
        yield [], rf"\exists a,b\in\mathbb Z\ \forall x\in\mathbb R,\ {P}=(x-a)(x-b)", tf(s)
    else:
        a, b, c = letters("a", "b", "c")
        q = rf"\forall {a},{b},{c}\in\mathbb R,\ "
        e1, e2 = f"({a}+{b}+{c})", f"({a}{b}+{b}{c}+{c}{a})"
        yield [], q + rf"{a}^3+{b}^3+{c}^3={e1}^3-3{e1}{e2}+3{a}{b}{c}", "真"
        yield [], q + rf"{a}^3+{b}^3+{c}^3={e1}^3-3{e1}{e2}-3{a}{b}{c}", "偽"
        yield [], q + rf"{a}^2+{b}^2+{c}^2={e1}^2-2{e2}", "真"
        yield [], q + rf"{a}^2+{b}^2+{c}^2={e1}^2-{e2}", "偽"


@group
def ways_fields():
    p, f = R.choice([(2, (1, 1, 1)), (2, (1, 1, 0, 1)), (3, (1, 0, 1)), (3, (2, 1, 1)), (5, (2, 0, 1)), (2, (1, 0, 0, 1, 1))])
    x, a = R.choice(["t", "x"]), R.choice(["a", r"\alpha", r"\theta"])
    D = [rf"K=\mathbb F_{p}[{x}]/({pl(f, x)})", f"{a}=[{x}]"]
    n = len(f) - 1
    pw = lambda e: pdivmod((0,) * e + (1,), f, p)[1]
    o = next(j for j in range(1, p**n) if pw(j) == (1,))
    k = R.randrange(3)
    if k == 0:
        yield from both(D, [
            lambda v: rf"\operatorname{{ord}}({a})={v}",
            lambda v: rf"\min\{{k\in\mathbb N\mid {a}^k=1\}}={v}",
            lambda v: rf"{a}^{{{v}}}=1\land\forall k\in\{{1,\ldots,{v - 1}\}},\ {a}^k\ne1" if v > 1 else f"{a}=1",
        ], o, near(o, 1))
    elif k == 1:
        yield D, rf"{pl(f, a)}=0", "真"
        yield D, rf"{pl(padd(f, (1,), p), a)}=0", "偽"
        yield D, rf"\forall u\in K\left(u\ne0\Rightarrow\exists v\in K,\ uv=1\right)", "真"
        yield D, rf"\forall u,v\in K\left(uv=0\Rightarrow u=0\lor v=0\right)", "真"
        yield D, rf"\exists u,v\in K\left(u\ne0\land v\ne0\land uv=0\right)", "偽"
    else:
        yield from both(D, [
            lambda v: rf"|K|={v}",
            lambda v: rf"\left|\{{u\in K\mid\exists v\in K,\ uv=1\}}\right|+1={v}",
            lambda v: rf"\left|K^\times\right|+1={v}",
        ], p**n, near(p**n, 1))
