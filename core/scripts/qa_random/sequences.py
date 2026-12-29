"""漸化式: 項・一般項・極限・周期・和・連立・どの番号でもの主張。答えは、分数の素直な繰り返しで出す。"""
from base import *


def run(step, start, n):
    a = list(start)
    while len(a) <= n:
        a.append(step(a, len(a)))
    return a


def names():
    return R.choice([("a", "n"), ("b", "n"), ("x", "n"), ("u", "k"), ("c", "m")])


def term(a, i):
    return f"{a}_{{{i}}}"


@group
def first_order():
    """a_{n+1} = p a_n + q"""
    a, n = names()
    p, q, c, k = R.choice([F(2), F(3), F(-1), F(-2), F(1, 2), F(2, 3), F(-1, 3), F(1)]), small(zero=True), small(zero=True), R.randint(4, 9)
    s = run(lambda s, i: p * s[-1] + q, [F(c)], 60)
    defs = [f"{term(a, n + '+1')}={add(coef(p, term(a, n)), num(q))}", f"{term(a, 0)}={c}"]
    if R.random() < 0.4:
        defs = [r",\ ".join(defs)]
    yield from pair(defs, term(a, k), s[k])
    base = num(p) if p.denominator == 1 and p > 0 else rf"\left({num(p)}\right)"
    gen = lambda add1: add(coef(c, "1") if p == 1 and c == 1 else num(c), coef(q + add1, n)) if p == 1 else add(coef(c - q / (1 - p) + add1, f"{base}^{n}") if p != 1 else "", num(q / (1 - p)))
    yield defs, rf"\forall {n}\in\mathbb{{N}}\ {term(a, n)}={gen(0)}", "真"
    yield defs, rf"\forall {n}\in\mathbb{{N}}\ {term(a, n)}={gen(1)}", "偽"
    lim = rf"\lim_{{{n}\to\infty}}{term(a, n)}"
    if abs(p) < 1:
        yield from pair(defs, lim, q / (1 - p))
    yield defs, rf"\sum_{{{n}=0}}^{{{k}}}{term(a, n)}", val(sum(s[:k + 1]))


@group
def second_order():
    a, n = names()
    r1, r2 = R.choice([(1, 2), (2, 3), (-1, 2), (1, -2), (3, 3), (2, 2), (-1, -1), (1, 1), (4, -1)])
    p, q = r1 + r2, -r1 * r2
    c0, c1, k = small(zero=True), small(), R.randint(5, 9)
    s = run(lambda s, i: p * s[-1] + q * s[-2], [F(c0), F(c1)], 40)
    ini = [f"{term(a, 0)}={c0}", f"{term(a, 1)}={c1}"]
    rule = R.choice([f"{term(a, n + '+2')}={add(coef(p, term(a, n + '+1')), coef(q, term(a, n)))}", f"{add(term(a, n + '+2'), coef(-p, term(a, n + '+1')), coef(-q, term(a, n)))}=0"])
    defs = [rule] + ini if R.random() < 0.6 else [r",\ ".join([rule] + ini)]
    yield from pair(defs, term(a, k), s[k])
    b = lambda r: str(r) if r > 0 else f"({r})"
    if r1 != r2:
        A, B = F(c1 - r2 * c0, r1 - r2), F(c1 - r1 * c0, r2 - r1)
        g = lambda e: add(coef(A, f"{b(r1)}^{n}") if r1 != 1 else num(A), coef(B + e, f"{b(r2)}^{n}") if r2 != 1 else num(B + e))
    else:
        A, B = F(c0), F(c1, r1) - c0
        g = lambda e: (rf"\left({add(num(A), coef(B + e, n))}\right)" + (f"{b(r1)}^{n}" if r1 != 1 else ""))
    yield from claims(defs, rf"\forall {n}\in\mathbb{{N}}\ {term(a, n)}", g(0), g(1))


@group
def fibonacci_like():
    a, n = names()
    c0, c1 = R.choice([(0, 1), (1, 1), (2, 1), (1, 3)])
    s = run(lambda s, i: s[-1] + s[-2], [F(c0), F(c1)], 60)
    defs = [f"{term(a, n + '+2')}={term(a, n + '+1')}+{term(a, n)}", f"{term(a, 0)}={c0}", f"{term(a, 1)}={c1}"]
    k = R.randint(10, 50)
    yield from pair(defs, term(a, k), s[k], s[k] + 1)
    ratio = rf"\lim_{{{n}\to\infty}}\frac{{{term(a, n + '+1')}}}{{{term(a, n)}}}"
    yield defs, ratio, val(mp.phi)
    yield from claims(defs, ratio, r"\frac{1+\sqrt5}{2}", r"\frac{1+\sqrt3}{2}")
    d = c1 * c1 - c0 * c1 - c0 * c0  # a_{n+1}^2 - a_{n+1}a_n - a_n^2 = d (-1)^n
    yield from claims(defs, rf"\forall {n}\in\mathbb{{N}}\ {term(a, n + '+1')}^2-{term(a, n + '+1')}{term(a, n)}-{term(a, n)}^2", rf"{coef(d, '(-1)^' + n)}", rf"{coef(d + 1 or 2, '(-1)^' + n)}")
    yield from claims(defs, rf"\forall {n}\in\mathbb{{N}}\ \sum_{{j=0}}^{{{n}}}{term(a, 'j')}", add(term(a, n + "+2"), num(-c1)), add(term(a, n + "+2"), num(1 - c1)))


@group
def with_forcing():
    a, n = names()
    p, c, k = R.choice([1, 2, 3, -1]), small(zero=True), R.randint(4, 8)
    g, f = R.choice([(n, lambda i: i), (f"{n}^2", lambda i: i * i), (f"2^{n}", lambda i: 2**i), (f"(-1)^{n}", lambda i: (-1) ** i), (f"2{n}+1", lambda i: 2 * i + 1), (rf"\frac{{1}}{{({n}+1)({n}+2)}}", lambda i: F(1, (i + 1) * (i + 2)))])
    s = run(lambda s, i: p * s[-1] + f(i - 1), [F(c)], 40)
    defs = [f"{term(a, n + '+1')}={add(coef(p, term(a, n)), g)}", f"{term(a, 0)}={c}"]
    yield from pair(defs, term(a, k), s[k])
    if p == 1:
        form = {n: rf"\frac{{{n}({n}-1)}}{{2}}", f"{n}^2": rf"\frac{{({n}-1){n}(2{n}-1)}}{{6}}", f"2^{n}": f"2^{n}-1", f"2{n}+1": f"{n}^2", f"(-1)^{n}": rf"\frac{{1-(-1)^{n}}}{{2}}"}.get(g, rf"\frac{{{n}}}{{{n}+1}}")
        yield from claims(defs, rf"\forall {n}\in\mathbb{{N}}\ {term(a, n)}", add(num(c), form), add(num(c + 1), form))


@group
def variable_coefficients():
    a, n = names()
    k = R.randint(4, 8)
    rhs, f, form, bad = R.choice([
        (f"({n}+1){term(a, n)}", lambda s, i: i * s[-1], f"{n}!", f"({n}+1)!"),
        (rf"\frac{{{n}+1}}{{{n}+2}}{term(a, n)}", lambda s, i: F(i, i + 1) * s[-1], rf"\frac{{1}}{{{n}+1}}", rf"\frac{{1}}{{{n}+2}}"),
        (rf"\frac{{{term(a, n)}}}{{1+{term(a, n)}}}", lambda s, i: s[-1] / (1 + s[-1]), rf"\frac{{1}}{{{n}+1}}", rf"\frac{{2}}{{{n}+1}}"),
        (rf"\frac{{2(2{n}+1)}}{{{n}+1}}{term(a, n)}", lambda s, i: F(2 * (2 * i - 1), i) * s[-1], rf"\binom{{2{n}}}{{{n}}}", rf"\binom{{2{n}+1}}{{{n}}}+1"),
        (rf"({n}+1){term(a, n)}+1", lambda s, i: i * s[-1] + 1, rf"\sum_{{j=0}}^{{{n}}}\frac{{{n}!}}{{j!}}", rf"\sum_{{j=0}}^{{{n}}}\frac{{{n}!}}{{j!}}+1")])
    s = run(f, [F(1)], 20)
    defs = [f"{term(a, n + '+1')}={rhs}", f"{term(a, 0)}=1"]
    yield from pair(defs, term(a, k), s[k])
    yield from claims(defs, rf"\forall {n}\in\mathbb{{N}}\ {term(a, n)}", form, bad)


@group
def periodic():
    a, n = names()
    t, t1 = term(a, n), term(a, n + "+1")
    c = R.choice([F(2), F(3), F(1, 3), F(-2), F(5, 2)])
    d = R.choice([F(3), F(2), F(5)])
    rule, f, start, per = R.choice([
        (rf"{t1}=\frac{{1}}{{1-{t}}}", lambda s, i: 1 / (1 - s[-1]), [c], 3),
        (rf"{t1}=1-\frac{{1}}{{{t}}}", lambda s, i: 1 - 1 / s[-1], [c], 3),
        (rf"{t1}=\frac{{1+{t}}}{{1-{t}}}", lambda s, i: (1 + s[-1]) / (1 - s[-1]), [c], 4),
        (rf"{term(a, n + '+2')}={t1}-{t}", lambda s, i: s[-1] - s[-2], [c, d], 6),
        (rf"{term(a, n + '+2')}=\frac{{1+{t1}}}{{{t}}}", lambda s, i: (1 + s[-1]) / s[-2], [abs(c), d], 5),
        (rf"{term(a, n + '+2')}=\frac{{{t1}}}{{{t}}}", lambda s, i: s[-1] / s[-2], [c, d], 6)])
    s = run(f, start, 120)
    assert all(s[i] == s[i + per] for i in range(60))
    defs = [rule] + [f"{term(a, i)}={num(v)}" for i, v in enumerate(start)]
    k = R.randint(50, 110)
    yield from pair(defs, term(a, k), s[k])
    yield defs, rf"\forall {n}\in\mathbb{{N}}\ {term(a, f'{n}+{per}')}={t}", "真"
    w = per - 1
    yield defs, rf"\forall {n}\in\mathbb{{N}}\ {term(a, f'{n}+{w}')}={t}", tf(all(s[i] == s[i + w] for i in range(60)))
    yield defs, rf"\lim_{{{n}\to\infty}}{t}", "無"


@group
def nonlinear_limits():
    a, n = names()
    t = term(a, n)
    k = R.choice([2, 3, 5, 7])
    rhs, f, c, lim, tex = R.choice([
        (rf"\frac{{1}}{{2}}\left({t}+\frac{{{k}}}{{{t}}}\right)", lambda v: (v + k / v) / 2, 1, mp.sqrt(k), rf"\sqrt{{{k}}}"),
        (rf"\sqrt{{{k}+{t}}}", lambda v: mp.sqrt(k + v), 1, (1 + mp.sqrt(1 + 4 * k)) / 2, rf"\frac{{1+\sqrt{{{1 + 4 * k}}}}}{{2}}"),
        (rf"1+\frac{{1}}{{{t}}}", lambda v: 1 + 1 / v, 1, mp.phi, r"\frac{1+\sqrt5}{2}"),
        (rf"\sqrt{{{k}{t}}}", lambda v: mp.sqrt(k * v), 1, mp.mpf(k), str(k)),
        (rf"\frac{{{t}+{k}}}{{{t}+1}}", lambda v: (v + k) / (v + 1), 1, mp.sqrt(k), rf"\sqrt{{{k}}}"),
        (rf"\cos({t})", mp.cos, 1, mp.findroot(lambda v: mp.cos(v) - v, 0.7), None)])
    v = mp.mpf(c)
    j = R.randint(2, 5)
    for _ in range(j):
        v = f(v)
    defs = [f"{term(a, n + '+1')}={rhs}", f"{term(a, 0)}={c}"]
    yield defs, term(a, j), val(v)
    L = rf"\lim_{{{n}\to\infty}}{t}"
    yield defs, L, val(lim)
    if tex:
        yield from claims(defs, L, tex, tex + r"+\frac{1}{10}")


@group
def pairs_of_sequences():
    a, b = R.choice(["ab", "xy", "pq", "uv"])
    p = [[small(-2, 2) for _ in range(2)] for _ in range(2)]
    c, k = [small(), small()], R.randint(3, 8)
    s = [tuple(map(F, c))]
    for _ in range(12):
        x, y = s[-1]
        s.append((p[0][0] * x + p[0][1] * y, p[1][0] * x + p[1][1] * y))
    A, B = f"{a}_n", f"{b}_n"
    defs = [f"{a}_{{n+1}}={add(coef(p[0][0], A), coef(p[0][1], B))}", f"{b}_{{n+1}}={add(coef(p[1][0], A), coef(p[1][1], B))}", f"{a}_0={c[0]}", f"{b}_0={c[1]}"]
    yield from pair(defs, f"{a}_{k}", s[k][0])
    yield from pair(defs, f"{b}_{k}", s[k][1])
    tr, dt = p[0][0] + p[1][1], p[0][0] * p[1][1] - p[0][1] * p[1][0]
    right = lambda t: add(coef(t, f"{a}_{{n+1}}"), coef(-dt, A))
    ok = lambda t: all(s[i + 2][0] == t * s[i + 1][0] - dt * s[i][0] for i in range(10))
    for t in (tr, tr + 1):
        yield defs, rf"\forall n\in\mathbb{{N}}\ {a}_{{n+2}}={right(t)}", tf(ok(t))


@group
def monotone_and_bounds():
    a, n = names()
    t, t1 = term(a, n), term(a, n + "+1")
    p, q, c = F(1, R.randint(2, 4)), R.randint(1, 3), small(zero=True)
    lim = q / (1 - p)
    if c == lim:
        return
    s = run(lambda s, i: p * s[-1] + q, [F(c)], 30)
    defs = [f"{t1}={add(coef(p, t), num(q))}", f"{term(a, 0)}={c}"]
    yield defs, rf"\forall {n}\in\mathbb{{N}}\ {t1}>{t}", tf(c < lim)
    yield defs, rf"\forall {n}\in\mathbb{{N}}\ {t}<{num(lim)}", tf(c < lim)
    b = lim - F(1, 50)
    yield defs, rf"\forall {n}\in\mathbb{{N}}\ {t}<{num(b)}", tf(all(v < b for v in s))
    yield defs, rf"\exists {n}\in\mathbb{{N}}\ {t}>{num(b)}", tf(any(v > b for v in s[1:]))
    yield defs, rf"\sum_{{{n}=0}}^{{\infty}}\left({t}-{num(lim)}\right)", val((c - lim) / (1 - p))


@group
def divisibility_of_terms():
    a, n = names()
    c0, c1, p, q = R.randint(0, 3), R.randint(1, 4), R.randint(1, 4), R.randint(1, 3)
    s = run(lambda s, i: p * s[-1] + q * s[-2], [c0, c1], 400)
    mod = R.choice([2, 3, 5, 7])
    defs = [f"{term(a, n + '+2')}={add(coef(p, term(a, n + '+1')), coef(q, term(a, n)))}", f"{term(a, 0)}={c0}", f"{term(a, 1)}={c1}"]
    k = R.randint(8, 20)
    yield defs, rf"{term(a, k)}\bmod {mod}", s[k] % mod
    r = s[k] % mod
    yield defs, rf"{term(a, k)}\equiv {r}\pmod{{{mod}}}", "真"
    yield defs, rf"{term(a, k)}\equiv {(r + 1) % mod}\pmod{{{mod}}}", "偽"
    st = R.choice([2, 3, 4, 5, 6])
    yield defs, rf"\forall {n}\in\mathbb{{N}}\ {mod}\mid {term(a, f'{st}{n}')}", tf(all(v % mod == 0 for v in s[st::st]))
    yield defs, rf"\gcd({term(a, k)},{term(a, k + 1)})", __import__("math").gcd(s[k], s[k + 1])
