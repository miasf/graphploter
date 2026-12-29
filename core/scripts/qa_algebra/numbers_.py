"""検算の行: 数論（最大公約数・合同・中国式剰余・オイラー関数・約数の和・メビウス・平方剰余・連分数・ペル方程式）"""
import math

from base import *


@group
def gcd_lcm():
    g = R.randint(1, 12)
    a, b = g * R.randint(1, 30), g * R.randint(1, 30)
    k = R.randrange(7)
    lcm = r"\operatorname{lcm}"
    if k == 0:
        yield [], rf"\gcd({a},{b})", math.gcd(a, b)
        yield [], rf"{lcm}({a},{b})", math.lcm(a, b)
    elif k == 1:
        c = g * R.randint(1, 20)
        yield [], rf"\gcd({a},{b},{c})", math.gcd(a, b, c)
        yield [], rf"\gcd(\gcd({a},{b}),{c})", math.gcd(a, b, c)
        yield [], rf"{lcm}({a},{b},{c})", math.lcm(a, b, c)
    elif k == 2:
        yield [], rf"\gcd(-{a},{b})", math.gcd(a, b)
        yield [], rf"\gcd({a},0)", a
    elif k == 3:
        d = math.gcd(a, b)
        for c in (d * R.randint(1, 9), d * R.randint(1, 9) + R.randint(1, 9)):
            yield [], rf"\exists x,y\in\mathbb Z,\ {a}x+{b}y={c}", tf(c % d == 0)
            yield [], rf"\exists x\in\mathbb Z\ \exists y\in\mathbb Z\ \left({a}x-{b}y={c}\right)", tf(c % d == 0)
    elif k == 4:
        yield from pair([], lambda v: rf"\gcd({a},{b})\cdot{lcm}({a},{b})={v}", a * b, near(a * b))
        yield from pair([f"$a={a}", f"$b={b}"], lambda v: rf"\gcd(a,b)={v}", math.gcd(a, b), near(math.gcd(a, b), 1))
    elif k == 5:
        m, n = R.randint(2, 9), R.randint(2, 9)
        x = R.choice([2, 3])
        v = math.gcd(x**m - 1, x**n - 1)
        yield [], rf"\gcd({x}^{{{m}}}-1,{x}^{{{n}}}-1)", v
        yield from pair([], lambda e: rf"\gcd({x}^{m}-1,{x}^{n}-1)={x}^{{{e}}}-1", math.gcd(m, n), near(math.gcd(m, n), 1))
    else:
        c = R.randint(2, 6)
        s = R.randint(0, 6)
        right = all(math.gcd(n, n + c) == math.gcd(n, c) for n in range(1, 200))
        yield [], rf"\forall n\in\mathbb N,\ \gcd(n,n+{c})=\gcd(n,{c})", tf(right)
        a1, b1, c1, d1 = 2, 1, R.randint(3, 6), s
        yield [], rf"\forall n\in\mathbb N,\ \gcd(2n+1,{c1}n+{d1})=1", tf(all(math.gcd(a1 * n + b1, c1 * n + d1) == 1 for n in range(1, 400)))


@group
def congruence():
    n = R.randint(3, 40)
    a, e = R.randint(2, 30), R.randint(2, 60)
    v = pow(a, e, n)
    k = R.randrange(8)
    if k == 0:
        yield [], rf"{a}^{{{e}}}\bmod {n}", v
        yield from pair([], lambda w: rf"{a}^{{{e}}}\equiv {w}\pmod{{{n}}}", v, [(v + d) % n for d in (1, 2, n - 1)])
    elif k == 1:
        b = a + n * R.randint(-3, 3) + R.choice([0, 0, 1])
        yield [], rf"{a}\equiv {b}\pmod{{{n}}}", tf((a - b) % n == 0)
        yield [], rf"{a}\not\equiv {b}\pmod{{{n}}}", tf((a - b) % n != 0)
        yield [], rf"{n}\mid {a}-({b})", tf((a - b) % n == 0)
    elif k == 2:
        if math.gcd(a, n) == 1:
            i = pow(a, -1, n)
            yield [], rf"{a}^{{-1}}\bmod {n}", i
            yield from pair([], lambda w: rf"{a}^{{-1}}\equiv {w}\pmod{{{n}}}", i, [(i + d) % n for d in (1, 2, n - 1)])
        else:
            yield [], rf"{a}^{{-1}}\bmod {n}", "無"
    elif k == 3:
        b = R.randint(0, n - 1)
        s = [x for x in range(n) if (a * x - b) % n == 0]
        yield [], rf"\left|\{{x\in\{{0,1,\ldots,{n-1}\}}\mid {a}x\equiv {b}\pmod{{{n}}}\}}\right|", len(s)
        yield [], rf"\exists x\in\mathbb Z,\ {a}x\equiv {b}\pmod{{{n}}}", tf(bool(s))
        if s:
            yield [], rf"\min\{{x\in\mathbb N\mid {a}x\equiv {b}\pmod{{{n}}}\}}", s[0] or s[1] if len(s) > 1 or s[0] else n
    elif k == 4:
        p = R.choice(PRIMES[2:9])
        yield [], rf"\forall a\in\mathbb Z,\ a^{{{p}}}\equiv a\pmod{{{p}}}", "真"
        q = R.choice([6, 8, 9, 10, 12, 14, 15, 21])
        yield [], rf"\forall a\in\mathbb Z,\ a^{{{q}}}\equiv a\pmod{{{q}}}", tf(all((pow(x, q, q) - x) % q == 0 for x in range(q)))
        yield from pair([], lambda w: rf"{p-1}!\equiv {w}\pmod{{{p}}}", -1, [1, 2, -2])
    elif k == 5:
        m = R.randint(3, 12)
        r = {x * x % m for x in range(m)}
        t = R.randint(0, m - 1)
        yield [], rf"\exists x\in\mathbb Z,\ x^2\equiv {t}\pmod{{{m}}}", tf(t in r)
        yield [], rf"\forall x\in\mathbb Z,\ x^2\not\equiv {t}\pmod{{{m}}}", tf(t not in r)
    elif k == 6:
        c, d, m = R.randint(1, 9), R.randint(1, 5), R.choice([2, 3, 4, 5, 6, 8, 12, 24])
        yield [], rf"\forall n\in\mathbb Z,\ {m}\mid n^3-n", tf(all((x**3 - x) % m == 0 for x in range(m)))
        yield [], rf"\forall n\in\mathbb N,\ {m}\mid n(n+{d})(n+{d+c})", tf(all(x * (x + d) * (x + d + c) % m == 0 for x in range(m)))
    else:
        b = R.randint(2, 9)
        yield [rf"$n={n}"], rf"{a}^{{{e}}}+{b}\bmod n", (v + b) % n if False else a**e + b % n
        yield [rf"$n={n}"], rf"({a}^{{{e}}}+{b})\bmod n", (v + b) % n


@group
def chinese_remainder():
    ms = R.sample([3, 4, 5, 6, 7, 8, 9, 10, 11, 13], R.randint(2, 3))
    rs = [R.randrange(m) for m in ms]
    L = math.lcm(*ms)
    s = [x for x in range(1, L + 1) if all((x - r) % m == 0 for r, m in zip(rs, ms))]
    conds = [rf"x\equiv {r}\pmod{{{m}}}" for r, m in zip(rs, ms)]
    k = R.randrange(5)
    if k == 0:
        yield [], r"\min\{x\in\mathbb N\mid " + r"\land ".join(conds) + r"\}", s[0] if s else "無"
        yield [], r"\min\{x\in\mathbb N\mid " + r",\ ".join(conds) + r"\}", s[0] if s else "無"
    elif k == 1:
        yield [], r"\exists x\in\mathbb Z,\ " + r"\land ".join(conds), tf(bool(s))
        yield [], r"\forall x\in\mathbb Z,\ \neg\left(" + r"\land ".join(conds) + r"\right)", tf(not s)
    elif k == 2 and s:
        for v in (s[0], s[0] + R.choice([-1, 1])):
            yield [], r"\forall x\in\mathbb Z\left(" + r"\land ".join(conds) + rf"\Leftrightarrow x\equiv {v}\pmod{{{L}}}\right)", tf(v == s[0])
    elif k == 3 and s:
        for v in (s[0], (s[0] + 1) % L):
            yield [], r"\{x\in\mathbb Z\mid " + r",\ ".join(conds) + rf"\}}=\{{{v}+{L}k\mid k\in\mathbb Z\}}", tf(v == s[0])
    else:
        n = L + R.randint(0, 2 * L)
        yield [], rf"\left|\{{x\in\mathbb N\mid x\le {n},\ " + r",\ ".join(conds) + r"\}\right|", sum(all((x - r) % m == 0 for r, m in zip(rs, ms)) for x in range(1, n + 1))


@group
def euler_phi():
    n = R.randint(2, 200)
    p = phi(n)
    k = R.randrange(9)
    if k == 0:
        yield [], rf"\varphi({n})", p
        yield [], rf"\phi({n})", p
    elif k == 1:
        yield from pair([], lambda v: rf"\varphi({n})={v}", p, near(p, 1))
    elif k == 2:
        yield [], rf"\left|\{{k\in\mathbb N\mid k\le {n},\ \gcd(k,{n})=1\}}\right|", p
        yield [], rf"\sum_{{\substack{{1\le k\le {n}\\\gcd(k,{n})=1}}}}k", sum(j for j in range(1, n + 1) if math.gcd(j, n) == 1)
    elif k == 3:
        yield [], rf"\sum_{{d\mid {n}}}\varphi(d)", n
        yield from pair([], lambda v: rf"\sum_{{d\mid {n}}}\varphi(d)={v}", n, near(n, 1))
    elif k == 4:
        a, b = R.randint(2, 30), R.randint(2, 30)
        yield [], rf"\varphi({a}\cdot {b})=\varphi({a})\varphi({b})", tf(phi(a * b) == phi(a) * phi(b))
    elif k == 5:
        a = R.randint(2, 20)
        yield [], rf"{a}^{{\varphi({n})}}\equiv 1\pmod{{{n}}}", tf(pow(a, p, n) == 1)
        yield [], rf"{a}^{{\varphi({n})}}\bmod {n}", pow(a, p, n)
    elif k == 6:
        N = R.randint(5, 40)
        yield [], rf"\sum_{{n=1}}^{{{N}}}\varphi(n)", sum(phi(j) for j in range(1, N + 1))
        v = R.randint(1, 12)
        yield [], rf"\left|\{{n\in\mathbb N\mid n\le {N},\ \varphi(n)={v}\}}\right|", sum(phi(j) == v for j in range(1, N + 1))
    elif k == 7:
        ps = list(factors(n))
        yield from pair([], lambda v: rf"\varphi({n})={v}" + "".join(rf"\left(1-\frac1{{{q}}}\right)" for q in ps), n, near(n, 1))
        yield [], rf"{n}\prod_{{p\mid {n}}}\left(1-\frac1p\right)", p if len(ps) == len(divisors(n)) else "無視"
        yield [], rf"{n}\prod_{{\substack{{p\mid {n}\\p\ \text{{素数}}}}}}\left(1-\frac1p\right)", p
    else:
        m = R.randint(2, 9)
        N = R.choice([10, 20, 30])
        yield [], rf"\forall n\in\{{1,\ldots,{N}\}},\ \varphi({m}n)={m}\varphi(n)", tf(all(phi(m * j) == m * phi(j) for j in range(1, N + 1)))
        yield [], rf"\exists n\in\{{1,\ldots,{N}\}},\ \varphi(n)={2*m+1}", tf(any(phi(j) == 2 * m + 1 for j in range(1, N + 1)))


@group
def divisor_sums():
    n = R.randint(2, 180)
    ds = divisors(n)
    k = R.randrange(9)
    if k == 0:
        yield [], rf"\sigma({n})", sum(ds)
        yield [], rf"d({n})", len(ds)
        yield [], rf"\tau({n})", len(ds)
    elif k == 1:
        e = R.choice([0, 1, 2, 3])
        yield [], rf"\sigma_{e}({n})", sum(d**e for d in ds)
        yield [], rf"\sum_{{d\mid {n}}}d^{e}", sum(d**e for d in ds)
    elif k == 2:
        yield from pair([], lambda v: rf"\sum_{{d\mid {n}}}\frac1d=\frac{{{v}}}{{{n}}}", sum(ds), near(sum(ds)))
        yield [], rf"\sum_{{d\mid {n}}}1", len(ds)
        yield [], rf"\sum_{{d\mid {n}}}\frac{{{n}}}{{d}}", sum(ds)
    elif k == 3:
        n = R.randint(2, 40)
        ds = divisors(n)
        yield [], rf"\prod_{{d\mid {n}}}d", math.prod(ds)
        yield [], rf"\left|\{{d\in\mathbb N\mid d\mid {n}\}}\right|", len(ds)
        w = sorted(set(ds) ^ {R.choice(range(2, n + 2))})
        for s in (ds, w):
            yield [], rf"\{{d\in\mathbb N\mid d\mid {n}\}}={fin(s)}", tf(s == ds)
    elif k == 4:
        m = R.choice([6, 28, 496, 12, 20, 27, 120, 33])
        yield [], rf"\sigma({m})=2\cdot {m}", tf(sum(divisors(m)) == 2 * m)
        yield [], rf"\sum_{{\substack{{d\mid {m}\\d<{m}}}}}d={m}", tf(sum(divisors(m)) == 2 * m)
    elif k == 5:
        a, b = R.randint(2, 25), R.randint(2, 25)
        f = lambda x: sum(divisors(x))
        yield [], rf"\sigma({a}\cdot {b})=\sigma({a})\sigma({b})", tf(f(a * b) == f(a) * f(b))
    elif k == 6:
        yield [], rf"\omega({n})", len(factors(n))
        yield [], rf"\Omega({n})", sum(factors(n).values())
    elif k == 7:
        yield [rf"$n={n}"], r"\sum_{d\mid n}d", sum(ds)
        yield [rf"f(n)=\sum_{{d\mid n}}d"], rf"f({n})", sum(ds)
    else:
        N = R.randint(5, 30)
        yield [], rf"\sum_{{n=1}}^{{{N}}}d(n)", sum(len(divisors(j)) for j in range(1, N + 1))
        yield from pair([], lambda v: rf"\sum_{{n=1}}^{{{N}}}\left\lfloor\frac{{{N}}}n\right\rfloor={v}", sum(N // j for j in range(1, N + 1)), near(sum(N // j for j in range(1, N + 1))))


@group
def moebius_function():
    n = R.randint(1, 210)
    ds = divisors(n)
    k = R.randrange(7)
    if k == 0:
        yield [], rf"\mu({n})", mobius(n)
    elif k == 1:
        yield [], rf"\sum_{{d\mid {n}}}\mu(d)", int(n == 1)
        yield [], rf"\sum_{{d\mid {n}}}\left|\mu(d)\right|", sum(abs(mobius(d)) for d in ds)
    elif k == 2:
        p = phi(n)
        yield [], rf"\sum_{{d\mid {n}}}\mu(d)\frac{{{n}}}d", p
        yield from pair([], lambda v: rf"\sum_{{d\mid {n}}}\mu\left(\frac{{{n}}}d\right)d={v}", p, near(p))
    elif k == 3:
        N = R.randint(4, 60)
        yield [], rf"\sum_{{n=1}}^{{{N}}}\mu(n)", sum(mobius(j) for j in range(1, N + 1))
        yield [], rf"\sum_{{n\le {N}}}\mu(n)\left\lfloor\frac{{{N}}}n\right\rfloor", 1
        yield [], rf"\sum_{{n=1}}^{{{N}}}\mu(n)^2", sum(mobius(j) ** 2 for j in range(1, N + 1))
    elif k == 4:
        a, b = R.randint(2, 20), R.randint(2, 20)
        yield [], rf"\mu({a}\cdot {b})=\mu({a})\mu({b})", tf(mobius(a * b) == mobius(a) * mobius(b))
    elif k == 5:
        yield [], rf"\sum_{{d\mid {n}}}\mu(d)\varphi(d)", sum(mobius(d) * phi(d) for d in ds)
        yield [], rf"\sum_{{d\mid {n}}}\mu(d)\sigma\left(\frac{{{n}}}d\right)", n
    else:
        s = R.choice([-1, 0, 1])
        N = R.randint(8, 30)
        yield [], rf"\left|\{{n\in\mathbb N\mid n\le {N},\ \mu(n)={s}\}}\right|", sum(mobius(j) == s for j in range(1, N + 1))
        yield [], rf"\forall n\in\{{1,\ldots,{N}\}},\ \sum_{{d\mid n}}\mu(d)=\lfloor\frac1n\rfloor", "真"
        yield [], rf"\forall n\in\{{1,\ldots,{N}\}},\ \sum_{{d\mid n}}\mu(d)=0", "偽"


@group
def quadratic_residues():
    p = R.choice(PRIMES[1:14])
    a = R.randint(1, 60)
    v = legendre(a, p)
    k = R.randrange(8)
    sym = lambda x, y: rf"\left(\frac{{{x}}}{{{y}}}\right)"
    if k == 0:
        yield [], sym(a, p), v
        yield from pair([], lambda w: sym(a, p) + f"={w}", v, [-1, 0, 1])
    elif k == 1:
        q = R.choice([x for x in PRIMES[1:12] if x != p])
        s = legendre(p, q) * legendre(q, p)
        # (43/11)(11/43)=1 は、分数として正しい等式なので、分数と読む約束（相互法則の値が −1 でも真）
        yield [], sym(p, q) + sym(q, p) + "=1", "真"
        yield [], sym(p, q) + sym(q, p) + "=-1", tf(s == -1)
        yield from pair([], lambda w: sym(p, q) + sym(q, p) + rf"=(-1)^{{\frac{{{p}-1}}2\cdot\frac{{{q}-1}}2+{w}}}", 0, [1])
    elif k == 2:
        yield [], rf"{a}^{{\frac{{{p}-1}}2}}\equiv{sym(a, p)}\pmod{{{p}}}", "真"
        yield from pair([], lambda w: sym(-1, p) + f"={w}", legendre(-1, p), [-1, 1])
    elif k == 3:
        yield [], rf"\left|\{{x^2\bmod {p}\mid x\in\{{1,\ldots,{p-1}\}}\}}\right|", (p - 1) // 2
        s = sorted({x * x % p for x in range(1, p)})
        w = sorted(set(s) ^ {R.choice([x for x in range(1, p)])})
        for t in (s, w):
            yield [], rf"\{{x^2\mid x\in\mathbb F_{{{p}}}^\times\}}={fin(t)}", tf(s == t)
            yield [], rf"\{{x^2\bmod {p}\mid 1\le x<{p},\ x\in\mathbb Z\}}={fin(t)}", tf(s == t)
    elif k == 4:
        yield [], rf"\sum_{{a=1}}^{{{p-1}}}{sym('a', p)}", 0
        c = R.randint(1, p - 1)
        s = sum(legendre(x * x + c, p) for x in range(p))
        yield from pair([], lambda w: rf"\sum_{{x=0}}^{{{p-1}}}{sym(f'x^2+{c}', p)}={w}", s, near(s))
    elif k == 5:
        n = R.randint(4, 24)
        c = R.randint(0, n - 1)
        s = [x for x in range(n) if x * x % n == c]
        yield [], rf"\left|\{{x\in\mathbb Z/{n}\mathbb Z\mid x^2={c}\}}\right|", len(s)
        yield [], rf"\{{x\in\mathbb Z/{n}\mathbb Z\mid x^2={c}\}}={fin(s)}", "真"
        yield [], rf"\exists x\in\mathbb Z/{n}\mathbb Z,\ x^2={c}", tf(bool(s))
    elif k == 6:
        b = R.randint(1, 60)
        yield [], sym(rf"{a}\cdot {b}", p) + "=" + sym(a, p) + sym(b, p), "真"
        # 分数として正しい等式（(a+b)/p = a/p + b/p）は、分数と読む約束
        yield [], sym(rf"{a}+{b}", p) + "=" + sym(a, p) + "+" + sym(b, p), "真"
    else:
        b, c = R.randint(0, p - 1), R.randint(0, p - 1)
        s = [x for x in range(p) if (x * x + b * x + c) % p == 0]
        d = b * b - 4 * c
        q = poly([1, b, c], "x")
        yield [], rf"\left|\{{x\in\mathbb F_{{{p}}}\mid {q}=0\}}\right|", len(s)
        yield [], rf"\exists x\in\mathbb Z,\ {q}\equiv 0\pmod{{{p}}}", tf(bool(s))


@group
def continued_fractions():
    cs = [R.randint(0, 6)] + [R.randint(1, 9) for _ in range(R.randint(1, 4))]
    v = F(cs[-1])
    for c in reversed(cs[:-1]):
        v = c + 1 / v
    br = f"[{cs[0]};" + ",".join(map(str, cs[1:])) + "]"
    k = R.randrange(5)
    if k == 0:
        yield [], br, v
        yield from pair([], lambda w: br + "=" + num(w), v, [v + F(1, v.denominator), v - F(1, v.denominator), F(v.numerator, v.denominator + 1)])
    elif k == 1:
        t = str(cs[-1])
        for c in reversed(cs[:-1]):
            t = rf"{c}+\cfrac{{1}}{{{t}}}"
        yield [], t, v
        yield from pair([], lambda w: num(w) + "=" + br, v, [v + F(1, v.denominator + 1)])
    elif k == 2:
        d = R.choice([2, 3, 5, 6, 7, 8, 10, 11, 12, 13, 14, 15, 17, 18, 19, 23])
        a0 = math.isqrt(d)
        m, q, a, per = 0, 1, a0, []
        while a != 2 * a0:
            m = q * a - m
            q = (d - m * m) // q
            a = (a0 + m) // q
            per.append(a)
        good = f"[{a0};" + r"\overline{" + ",".join(map(str, per)) + "}]"
        bad = per[:-1] + [per[-1] + 1]
        yield [], rf"\sqrt{{{d}}}={good}", "真"
        yield [], good + rf"=\sqrt{{{d}}}", "真"
        yield [], rf"\sqrt{{{d}}}=[{a0};" + r"\overline{" + ",".join(map(str, bad)) + "}]", "偽"
    elif k == 3:
        a = R.randint(1, 6)
        yield from pair([], lambda s: rf"[{a};{a},{a},{a},\ldots]=\frac{{{a}+\sqrt{{{s}}}}}2", a * a + 4, [a * a + 3, a * a + 5])
        yield from pair([], lambda s: rf"[\overline{{{a}}}]=\frac{{{a}+\sqrt{{{s}}}}}2", a * a + 4, [a * a + 3, a * a + 5])
    else:
        p0, q0, p1, q1 = 1, 0, cs[0], 1
        for c in cs[1:]:
            p0, q0, p1, q1 = p1, q1, c * p1 + p0, c * q1 + q0
        n = len(cs) - 1
        a = f"a_0={cs[0]}"
        yield from pair([], lambda w: rf"{p1}\cdot {q0}-{p0}\cdot {q1}={w}", (-1) ** (n - 1), [(-1) ** n])
        yield [], rf"\left\lfloor\frac{{{v.numerator}}}{{{v.denominator}}}\right\rfloor", v.numerator // v.denominator


@group
def pell():
    d = R.choice([2, 3, 5, 6, 7, 8, 10, 11, 12, 14, 15])
    y = 1
    while math.isqrt(d * y * y + 1) ** 2 != d * y * y + 1:
        y += 1
    x = math.isqrt(d * y * y + 1)
    k = R.randrange(7)
    sol = lambda N, n: [(a, b) for a in range(1, N + 1) for b in range(1, N + 1) if a * a - d * b * b == n]
    if k == 0:
        yield [], rf"{x}^2-{d}\cdot {y}^2=1", "真"
        yield [], rf"{x}^2-{d}\cdot {y + 1}^2=1", "偽"
    elif k == 1:
        N = R.choice([10, 20, 50, 100])
        n = R.choice([1, 1, -1, 2, -2, 4])
        yield [], rf"\left|\{{(x,y)\in\mathbb N^2\mid x^2-{d}y^2={n},\ x\le {N},\ y\le {N}\}}\right|", len(sol(N, n))
    elif k == 2:
        yield [], rf"\min\{{x\in\mathbb N\mid x>1,\ \exists y\in\mathbb N,\ x^2-{d}y^2=1\}}", x
        yield [], rf"\exists x,y\in\mathbb N,\ x^2-{d}y^2=1", "真"
    elif k == 3:
        neg = {2: 1, 5: 1, 10: 1}
        yield [], rf"\exists x,y\in\mathbb Z,\ x^2-{d}y^2=-1", tf(d in neg)
        s = R.choice([4, 9, 16])
        yield [], rf"\exists x,y\in\mathbb N,\ x^2-{s}y^2=1", "偽"
    elif k == 4:
        a, b = x * x + d * y * y, 2 * x * y
        yield from pair([], lambda w: rf"\left({x}+{y}\sqrt{{{d}}}\right)^2={a}+{w}\sqrt{{{d}}}", b, near(b))
        yield from pair([], lambda w: rf"\left({x}+{y}\sqrt{{{d}}}\right)\left({x}-{y}\sqrt{{{d}}}\right)={w}", 1, [-1, 2])
    elif k == 5:
        yield [], rf"\forall x,y\in\mathbb Z\left(x^2-{d}y^2=1\Rightarrow({x}x+{d*y}y)^2-{d}({y}x+{x}y)^2=1\right)", "真"
        yield [], rf"\forall x,y\in\mathbb Z\left(x^2-{d}y^2=1\Rightarrow({x}x+{d*y}y)^2-{d}({y}x+{x}y)^2=2\right)", "偽"
    else:
        rec = [(x, y)]
        for _ in range(3):
            a, b = rec[-1]
            rec.append((x * a + d * y * b, y * a + x * b))
        i = R.randint(2, 4)
        yield [f"$x1={x}", f"$y1={y}", rf"x_{{n+1}}={x}x_n+{d*y}y_n", rf"y_{{n+1}}={y}x_n+{x}y_n"], rf"x_{i}", rec[i - 1][0]
        yield [], rf"\left|\{{(x,y)\in\mathbb Z^2\mid x^2-{d}y^2=1,\ |x|\le {x}\}}\right|", 6


@group
def orders_mod_n():
    n = R.randint(3, 60)
    a = R.choice([x for x in range(2, n + 20) if math.gcd(x, n) == 1])
    o = order_mod(a, n)
    k = R.randrange(5)
    if k == 0:
        yield [], rf"\min\{{k\in\mathbb N\mid {a}^k\equiv 1\pmod{{{n}}}\}}", o
        yield [], rf"\operatorname{{ord}}_{{{n}}}({a})", "無視" if is_prime(n) else o  # 素数の添字は v_p と読む約束
    elif k == 1:
        yield from pair([], lambda v: rf"\operatorname{{ord}}_{{{n}}}({a})={v}", o, near(o, 1)) if not is_prime(n) else ()
    elif k == 2:
        yield [], rf"\left|\{{{a}^k\bmod {n}\mid k\in\mathbb N\}}\right|", o
    elif k == 3:
        m = o * R.randint(1, 3) + R.choice([0, 1])
        yield [], rf"\forall k\in\mathbb N\left({a}^k\equiv 1\pmod{{{n}}}\Leftrightarrow {o}\mid k\right)", "真"
        yield [], rf"\forall k\in\mathbb N\left({a}^k\equiv 1\pmod{{{n}}}\Leftrightarrow {o + 1}\mid k\right)", "偽"
        yield [], rf"{a}^{{{m}}}\equiv 1\pmod{{{n}}}", tf(m % o == 0)
    else:
        p = R.choice(PRIMES[1:10])
        g = R.randint(2, p - 1) if p > 3 else 2
        full = order_mod(g, p) == p - 1
        yield [], rf"\{{{g}^k\bmod {p}\mid k\in\mathbb N\}}=\{{1,\ldots,{p-1}\}}", tf(full)
        yield [], rf"\langle {g}\rangle=(\mathbb Z/{p}\mathbb Z)^\times", tf(full)


@group
def valuations():
    p = R.choice([2, 3, 5, 7])
    n = R.randint(2, 40)
    v = sum(factors(j).get(p, 0) for j in range(1, n + 1))
    k = R.randrange(4)
    if k == 0:
        yield [], rf"v_{p}({n}!)", v
        yield [], rf"\sum_{{k=1}}^{{10}}\left\lfloor\frac{{{n}}}{{{p}^k}}\right\rfloor", v
    elif k == 1:
        m = p ** R.randint(0, 5) * R.randint(1, 30)
        yield [], rf"v_{p}({m})", factors(m).get(p, 0)
        yield from pair([], lambda w: rf"v_{p}({m})={w}", factors(m).get(p, 0), near(factors(m).get(p, 0), 0))
    elif k == 2:
        yield [], rf"\max\{{k\in\mathbb N\mid {p}^k\mid {n}!\}}", v if v else "無"
        yield [], rf"{p}^{{{v}}}\mid {n}!", "真"
        yield [], rf"{p}^{{{v+1}}}\mid {n}!", "偽"
    else:
        a, b = R.randint(2, 60), R.randint(2, 60)
        yield [], rf"v_{p}({a}\cdot {b})=v_{p}({a})+v_{p}({b})", "真"
        f = lambda x: factors(x).get(p, 0)
        yield [], rf"v_{p}({a}+{b})=\min(v_{p}({a}),v_{p}({b}))", tf(f(a + b) == min(f(a), f(b)))


@group
def prime_rows():
    n = R.randint(2, 150)
    k = R.randrange(6)
    if k == 0:
        yield [], rf"\pi({n})", "無視"
        yield [], rf"\left|\{{p\in\mathbb P\mid p\le {n}\}}\right|", sum(map(is_prime, range(n + 1)))
        yield [], rf"\sum_{{p\le {n}}}1", sum(map(is_prime, range(n + 1)))
    elif k == 1:
        yield [], rf"{n}\in\mathbb P", tf(is_prime(n))
        yield [], rf"{n}\ \text{{は素数}}", tf(is_prime(n))
    elif k == 2:
        n = R.randint(5, 40)
        yield [], rf"\sum_{{\substack{{p\le {n}\\p\ \text{{素数}}}}}}p", sum(p for p in range(n + 1) if is_prime(p))
        yield [], rf"\prod_{{p\le {n % 20 + 3}}}p", math.prod(p for p in range(n % 20 + 4) if is_prime(p))
    elif k == 3:
        c = R.randint(1, 9)
        N = R.randint(5, 20)
        yield [], rf"\forall n\in\{{0,1,\ldots,{N}\}},\ n^2+n+{c}\in\mathbb P", tf(all(is_prime(j * j + j + c) for j in range(N + 1)))
        yield [], rf"\left|\{{n\in\mathbb N\mid n\le {N},\ n^2+{c}\in\mathbb P\}}\right|", sum(is_prime(j * j + c) for j in range(1, N + 1))
    elif k == 4:
        fs = factors(n)
        s = r"\cdot ".join(f"{p}^{e}" if e > 1 else str(p) for p, e in fs.items())
        yield [], f"{n}={s}", "真"
        yield [], f"{n + 1}={s}", "偽"
        yield [], rf"\{{p\in\mathbb P\mid p\mid {n}\}}={fin(fs)}", "真"
    else:
        yield [], rf"\min\{{p\in\mathbb P\mid p>{n}\}}", next(j for j in range(n + 1, 400) if is_prime(j))
        yield [], rf"\max\{{p\in\mathbb P\mid p\mid {n}\}}", max(factors(n))


@group
def integer_solutions():
    n = R.randint(1, 60)
    k = R.randrange(6)
    if k == 0:
        s = sum(a * a + b * b == n for a in range(-8, 9) for b in range(-8, 9))
        yield [], rf"\left|\{{(x,y)\in\mathbb Z^2\mid x^2+y^2={n}\}}\right|", s
        yield [], rf"\exists x,y\in\mathbb Z,\ x^2+y^2={n}", tf(s > 0)
    elif k == 1:
        s = sum(n % a == 0 for a in range(1, n + 1))
        yield [], rf"\left|\{{(x,y)\in\mathbb N^2\mid xy={n}\}}\right|", s
        yield [], rf"\left|\{{(x,y)\in\mathbb Z^2\mid xy={n}\}}\right|", 2 * s
    elif k == 2:
        a, b = R.randint(2, 9), R.randint(2, 9)
        yield [], rf"\left|\{{(x,y)\in\mathbb N_0^2\mid {a}x+{b}y={n}\}}\right|", sum((n - a * x) % b == 0 for x in range(n // a + 1))
        yield [], rf"\exists x,y\in\mathbb N_0,\ {a}x+{b}y={n}", tf(any((n - a * x) % b == 0 for x in range(n // a + 1)))
    elif k == 3:
        s = [(a, b) for a in range(1, 40) for b in range(1, 2000) if (a + b) * n == a * b] if n < 12 else None
        if s is not None:
            q = n * n
            yield [], rf"\left|\{{(x,y)\in\mathbb N^2\mid \frac1x+\frac1y=\frac1{{{n}}}\}}\right|", len(divisors(q))
    elif k == 4:
        N = R.randint(5, 25)
        yield [], rf"\left|\{{(a,b,c)\in\mathbb N^3\mid a^2+b^2=c^2,\ a<b,\ c\le {N}\}}\right|", sum(a * a + b * b == c * c for c in range(1, N + 1) for b in range(1, c) for a in range(1, b))
    else:
        t = R.choice([3, 5, 7, 11])
        yield [], rf"\exists x,y\in\mathbb Z,\ x^2-{t}y^2={n}", "無視"
        m = R.choice([3, 7, 15, 23, 28, 31, 14, 30, 45])
        s = any(a * a + b * b + c * c == m for a in range(8) for b in range(8) for c in range(8))
        yield [], rf"\exists x,y,z\in\mathbb Z,\ x^2+y^2+z^2={m}", tf(s)


@group
def finite_sums_mod():
    n = R.randint(2, 30)
    k = R.randrange(5)
    if k == 0:
        m = R.randint(1, 30)
        c = sum(math.cos(2 * math.pi * j * m / n) for j in range(1, n + 1) if math.gcd(j, n) == 1)
        yield [], rf"\sum_{{\substack{{1\le k\le {n}\\\gcd(k,{n})=1}}}}\cos\frac{{2\pi k\cdot {m}}}{{{n}}}", round(c)
        yield [], rf"\sum_{{\substack{{1\le k\le {n}\\\gcd(k,{n})=1}}}}e^{{2\pi i\frac{{{m}k}}{{{n}}}}}", round(c)
    elif k == 1:
        yield [], rf"\sum_{{k=1}}^{{{n}}}\gcd(k,{n})", sum(math.gcd(j, n) for j in range(1, n + 1))
        yield from pair([], lambda w: rf"\sum_{{k=1}}^{{{n}}}\gcd(k,{n})=\sum_{{d\mid {n}}}d\,\varphi\left(\frac{{{n}}}d\right)+{w}", 0, [1])
    elif k == 2:
        yield [], rf"\left|\{{(a,b)\in\{{1,\ldots,{n}\}}^2\mid\gcd(a,b)=1\}}\right|", sum(math.gcd(a, b) == 1 for a in range(1, n + 1) for b in range(1, n + 1))
    elif k == 3:
        a = R.randint(2, 20)
        yield [], rf"\sum_{{k=1}}^{{{n-1}}}\left\lfloor\frac{{{a}k}}{{{n}}}\right\rfloor", sum(a * j // n for j in range(1, n))
        yield [], rf"\sum_{{k=1}}^{{{n}}}({a}k\bmod {n})", sum(a * j % n for j in range(1, n + 1))
    else:
        yield [], rf"\sum_{{\substack{{1\le i<j\le {n % 9 + 2}\\\gcd(i,j)=1}}}}1", sum(math.gcd(i, j) == 1 for j in range(1, n % 9 + 3) for i in range(1, j))
        yield [], rf"\left|\{{\frac ab\mid a,b\in\{{1,\ldots,{n % 9 + 2}\}},\ a<b\}}\right|", len({F(a, b) for b in range(1, n % 9 + 3) for a in range(1, b)})
