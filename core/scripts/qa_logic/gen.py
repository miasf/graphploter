"""検算（集合・論理・整数・数え上げ・関係）の行を、決まりから大量に作り、答えを別の方法（総当たり・区間の端の厳密な計算・量化記号消去）で出す。

    python3 gen.py 種 1組の数 [組の名前…] > 表.tsv

出力: 組 <TAB> 期待 <TAB> LaTeX の行（`;;` 区切り。最後が調べる行、`$n=4` はスライダー）
期待: 真・偽／数（分数か小数）／∞・-∞／無（値が無い）
間違えた主張の答えも、正しい主張と同じ計算で出す（崩した主張がたまたま正しいことがあるので、決めつけない）
"""
import itertools
import math
import multiprocessing
import random
import sys
from fractions import Fraction as F

import z3

INF = float("inf")
R = random.Random()
GROUPS = {}


def group(f):
    GROUPS[f.__name__] = f
    return f


def tf(v):
    return "真" if v else "偽"


def num(q):
    if q == INF:
        return r"\infty"
    if q == -INF:
        return r"-\infty"
    q = F(q)
    if q.denominator == 1:
        return str(q.numerator)
    s = "-" if q < 0 else ""
    return s + r"\frac{%d}{%d}" % (abs(q.numerator), q.denominator)


def val(v):
    if v is None:
        return "無"
    if v == INF:
        return "∞"
    if v == -INF:
        return "-∞"
    return str(v)


def lin(a, x, b):
    """a x + b の LaTeX"""
    a, b = F(a), F(b)
    if a == 0:
        return num(b)
    s = x if a == 1 else "-" + x if a == -1 else num(a) + x
    return s if b == 0 else s + ("+" if b > 0 else "-") + num(abs(b))


def poly(cs, x):
    """係数（高い次数から）の多項式の LaTeX"""
    out = ""
    n = len(cs) - 1
    for i, c in enumerate(cs):
        d = n - i
        if c == 0:
            continue
        body = "" if d == 0 else x if d == 1 else "%s^{%d}" % (x, d)
        mag = "" if abs(c) == 1 and d else num(abs(c))
        out += ("-" if c < 0 else "+" if out else "") + mag + body
    return out or "0"


OPS = {"<": lambda a, b: a < b, r"\le": lambda a, b: a <= b, ">": lambda a, b: a > b, r"\ge": lambda a, b: a >= b, "=": lambda a, b: a == b, r"\ne": lambda a, b: a != b}


def rel(op, a, b):
    return f"{a}{op}{' ' if op[0] == chr(92) and b[:1].isalpha() else ''}{b}"


# ---- 有限集合 ----
def fin(s):
    return r"\varnothing" if not s else r"\{" + ",".join(num(v) for v in sorted(s)) + r"\}"


def rset(lo=0, hi=6, kmax=5):
    return frozenset(R.sample(range(lo, hi + 1), R.randint(1, kmax)))


SETOP = {r"\cup ": lambda a, b: a | b, r"\cap ": lambda a, b: a & b, r"\setminus ": lambda a, b: a - b, r"\triangle ": lambda a, b: a ^ b}


def finexpr(names, depth):
    if depth == 0 or R.random() < 0.15:
        if R.random() < 0.8:
            n = R.choice(list(names))
            return n, names[n]
        s = rset()
        return fin(s), s
    (l, a), (r, b) = finexpr(names, depth - 1), finexpr(names, depth - 1)
    o = R.choice(list(SETOP))
    w = lambda t: r"\left(" + t + r"\right)" if any(k.strip() in t for k in SETOP) else t
    return w(l) + o + w(r), SETOP[o](a, b)


@group
def finite_sets():
    names = {n: rset() for n in "ABC"}
    defs = [f"{n}={fin(s)}" for n, s in names.items()]
    e, v = finexpr(names, R.randint(1, 3))
    k = R.randrange(7)
    if k == 0:
        w = set(v) ^ {R.randint(0, 6)}
        if len(e) == 1:
            return
        for t in (v, w):
            yield defs, f"{e}={fin(t)}", tf(set(t) == set(v))
    elif k == 1:
        e2, v2 = finexpr(names, 2)
        yield defs, rf"{e}\subseteq {e2}", tf(v <= v2)
        yield defs, rf"\left({e}\right)\cap\left({e2}\right)=\varnothing", tf(not v & v2)
        yield defs, rf"{e}\subsetneq {e2}", tf(v < v2)
    elif k == 2:
        yield defs, rf"\left|{e}\right|", len(v)
    elif k == 3:
        x = R.randint(0, 6)
        yield defs, rf"{x}\in {e}", tf(x in v)
        yield defs, rf"{x}\notin {e}", tf(x not in v)
    elif k == 4:
        f, g = R.choice([("k", lambda k: k), ("k^2", lambda k: k * k), ("(2k-1)", lambda k: 2 * k - 1), (r"\frac{1}{k+1}", lambda k: F(1, k + 1))])
        yield defs + [f"D={e}"], rf"\sum_{{k\in D}}{f}", sum((g(k) for k in v), F(0))
        yield defs + [f"D={e}"], rf"\prod_{{k\in D}}{f}", math.prod((F(g(k)) for k in v), start=F(1))
    elif k == 5:
        for o, h in ((r"\max", max), (r"\min", min)):
            yield defs + [f"D={e}"], rf"{o} D", h(v) if v else None
    else:
        # 量化で書いた包含
        e2, v2 = finexpr(names, 1)
        yield defs + [f"D={e}", f"E={e2}"], r"\forall x\left(x\in D\Rightarrow x\in E\right)", tf(v <= v2)
        yield defs + [f"D={e}", f"E={e2}"], r"\exists x\in D\left(x\notin E\right)", tf(bool(v - v2))


# ---- 数直線の集合（端の開閉まで厳密に） ----
class L:
    """境目の点と、点・すき間ごとの所属"""

    def __init__(s, crit, member):
        s.c = sorted(set(F(c) for c in crit))
        s.f = member

    def cells(s):
        c = s.c or [F(0)]
        gaps = [(-INF, c[0], c[0] - 1)] + [(a, b, (a + b) / 2) for a, b in zip(c, c[1:])] + [(c[-1], INF, c[-1] + 1)]
        out = []
        for i, (a, b, m) in enumerate(gaps):
            out.append(("gap", a, b, s.f(m)))
            if i < len(c):
                out.append(("pt", c[i], c[i], s.f(c[i])))
        return out

    def parts(s):
        """[(lo, hi, lo が入る, hi が入る)]"""
        out, cur = [], None
        for kind, a, b, inside in s.cells():
            if inside:
                if cur is None:
                    cur = [a, b, kind == "pt", kind == "pt"]
                else:
                    cur[1], cur[3] = b, kind == "pt"
            elif cur is not None:
                out.append(tuple(cur))
                cur = None
        if cur is not None:
            out.append(tuple(cur))
        return out


def parts_tex(ps):
    if not ps:
        return r"\varnothing"
    if ps == [(-INF, INF, False, False)]:
        return r"\mathbb R"
    out, pts = [], []
    for a, b, l, r in ps:
        if a == b:
            pts.append(a)
        else:
            out.append((r"\left[" if l else r"\left(") + num(a) + "," + num(b) + (r"\right]" if r else r"\right)"))
    if pts:
        out.append(fin(pts))
    return r"\cup ".join(out)


def spoil(ps):
    """端の開閉・端の値・1 点のどれかを崩す"""
    ps = list(ps)
    if not ps:
        a = F(R.randint(-3, 3))
        return [(a, a, True, True)]
    i = R.randrange(len(ps))
    a, b, l, r = ps[i]
    if a == b:
        ps.pop(i)
        return ps
    k = R.randrange(3)
    if k == 0 and a != -INF:
        ps[i] = (a, b, not l, r)
    elif k == 1 and b != INF:
        ps[i] = (a, b, l, not r)
    elif b != INF:
        ps[i] = (a, b + F(1, 2), l, r)
    elif a != -INF:
        ps[i] = (a - F(1, 2), b, l, r)
    else:
        return [(-INF, F(0), False, False), (F(0), INF, False, False)]
    return ps


def of_parts(ps):
    crit = [e for a, b, _, _ in ps for e in (a, b) if abs(e) != INF]
    return L(crit, lambda x: any((a < x or l and a == x) and (x < b or r and x == b) for a, b, l, r in ps))


def same(s, t):
    c = s.c + t.c
    return L(c, s.f).parts() == L(c, t.f).parts()


def half():
    return F(R.randint(-8, 8), R.choice([1, 1, 1, 2, 3]))


def interval():
    a, b = sorted([half(), half()])
    if a == b:
        b += 1
    k = R.random()
    if k < 0.1:
        a = -INF
    elif k < 0.2:
        b = INF
    return [(a, b, a != -INF and R.random() < 0.5, b != INF and R.random() < 0.5)]


def lineexpr(depth):
    if depth == 0:
        if R.random() < 0.15:
            s = sorted({half() for _ in range(R.randint(1, 3))})
            return fin(s), L(s, lambda x, s=frozenset(s): x in s)
        p = interval()
        return parts_tex(p), of_parts(p)
    (l, a), (r, b) = lineexpr(depth - 1), lineexpr(R.randint(0, depth - 1))
    o = R.choice([r"\cup ", r"\cap ", r"\setminus ", r"\triangle "])
    f = {r"\cup ": lambda x: a.f(x) or b.f(x), r"\cap ": lambda x: a.f(x) and b.f(x), r"\setminus ": lambda x: a.f(x) and not b.f(x), r"\triangle ": lambda x: a.f(x) != b.f(x)}[o]
    w = lambda t: r"\left(" + t + r"\right)" if any(k in t for k in ("cup", "cap", "setminus", "triangle")) else t
    e = w(l) + o + w(r)
    s = L(a.c + b.c, f)
    if R.random() < 0.15:
        return r"\mathbb R\setminus\left(" + e + r"\right)", L(s.c, lambda x: not f(x))
    return e, s


def ends(s):
    """(sup, 入るか, inf, 入るか)"""
    p = s.parts()
    if not p:
        return None
    return p[-1][1], p[-1][3], p[0][0], p[0][2]


def line_questions(defs, e, s, name):
    ps = s.parts()
    k = R.randrange(5)
    if k <= 1:
        for q in (ps, spoil(ps)):
            yield defs, f"{e}={parts_tex(q)}", tf(same(s, of_parts(q)))
    elif k == 2:
        d = defs + [f"{name}={e}"]
        z = ends(s)
        if z:
            yield d, rf"\sup {name}", z[0]
            yield d, rf"\inf {name}", z[2]
            yield d, rf"\max {name}", z[0] if z[1] else None
            yield d, rf"\min {name}", z[2] if z[3] else None
    elif k == 3:
        for x in R.sample(s.c, min(2, len(s.c))) if s.c else [F(0)]:
            yield defs, rf"{num(x)}\in {e}", tf(s.f(x))
    else:
        t, u = lineexpr(1)
        c = s.c + u.c
        both = L(c, lambda x: s.f(x) and not u.f(x))
        yield defs, rf"{e}\subseteq {t}", tf(not both.parts())
        cut = L(c, lambda x: s.f(x) and u.f(x)).parts()
        yield defs, rf"\left({e}\right)\cap\left({t}\right)=\varnothing", tf(not cut)
        yield defs + [f"P={e}", f"Q={t}"], r"\forall x\in P\left(x\in Q\right)", tf(not both.parts())


@group
def intervals():
    e, s = lineexpr(R.randint(1, 3))
    yield from line_questions([], e, s, "S")


# ---- 内包の条件 ----
def atom(x, whole=False):
    """条件 1 つ: (LaTeX, 所属, 境目)"""
    k = R.randrange(10)
    op = R.choice(["<", r"\le", ">", r"\ge"])
    o = OPS[op]
    if whole:
        half_ = lambda: F(R.randint(-6, 6))
    else:
        half_ = half
    if k == 0:
        a, b, c = R.choice([-3, -2, -1, 1, 2, 3]), R.randint(-5, 5), R.randint(-5, 5)
        return rel(op, lin(a, x, b), num(c)), lambda v: o(a * v + b, c), [F(c - b, a)]
    if k == 1:
        a, r = half_(), F(R.randint(1, 5))
        body = lin(1, x, -a)
        return rel(op, rf"\left|{body}\right|", num(r)), lambda v: o(abs(v - a), r), [a - r, a + r, a]
    if k == 2:
        a, b = F(R.randint(-4, 4)), F(R.randint(-4, 4))
        return rel(op, poly([1, -a - b, a * b], x), "0"), lambda v: o((v - a) * (v - b), 0), [a, b]
    if k == 3:
        a, b = sorted((half_(), half_()))
        p, q = R.choice(["<", r"\le"]), R.choice(["<", r"\le"])
        return rel(p, num(a), x) + q + num(b), lambda v: OPS[p](a, v) and OPS[q](v, b), [a, b]
    if k == 4:
        a = half_()
        return rel(r"\ne", x, num(a)), lambda v: v != a, [a]
    if k == 5:
        c = R.randint(1, 4)
        return rel(op, x + "^2", str(c * c)), lambda v: o(v * v, c * c), [F(c), F(-c), F(0)]
    if k == 6:
        t = interval()
        s = of_parts(t)
        neg = R.random() < 0.3
        return x + (r"\notin" if neg else r"\in") + parts_tex(t), lambda v: s.f(v) != neg, s.c
    if k == 7:
        # 分数の不等式
        a, b, c = R.randint(-3, 3), R.randint(-3, 3), R.randint(-2, 3)
        # (x-a)/(x-b) op c
        crit = [F(a), F(b)] + ([F(a - c * b, 1 - c)] if c != 1 else [])
        return rel(op, r"\frac{%s}{%s}" % (lin(1, x, -a), lin(1, x, -b)), str(c)), lambda v: v != b and o(F(v - a) / F(v - b), c), crit
    if k == 8:
        a, b, c = (F(R.randint(-3, 3)) for _ in range(3))
        cs = [1, -(a + b + c), a * b + b * c + c * a, -a * b * c]
        return rel(op, poly(cs, x), "0"), lambda v: o((v - a) * (v - b) * (v - c), 0), [a, b, c]
    a, b = F(R.randint(-4, 4)), F(R.randint(-4, 4))
    o2 = R.choice(["<", ">"])
    e = rf"\left|{lin(1, x, -a)}\right|{o2}\left|{lin(1, x, -b)}\right|"
    return e, lambda v: OPS[o2](abs(v - a), abs(v - b)), [a, b, (a + b) / 2]


def cond(x, depth, whole=False):
    if depth == 0:
        return atom(x, whole)
    while True:
        (l, f, c), (r, g, d) = cond(x, depth - 1, whole), cond(x, R.randint(0, depth - 1), whole)
        if r"\frac{" + x not in l + r and r"\frac{-" + x not in l + r:
            break
    w = lambda t: r"\left(" + t + r"\right)"
    k = R.randrange(7)
    if k <= 1:
        return w(l) + r"\land" + w(r), lambda v: f(v) and g(v), c + d
    if k <= 3:
        return w(l) + r"\lor" + w(r), lambda v: f(v) or g(v), c + d
    if k == 4:
        return w(l) + r"\Rightarrow" + w(r), lambda v: not f(v) or g(v), c + d
    if k == 5:
        return r"\lnot" + w(l), lambda v: not f(v), c
    return w(l) + r"\Leftrightarrow" + w(r), lambda v: f(v) == g(v), c + d


@group
def comprehension():
    x = R.choice(["x", "x", "t", "a", "s"])
    e, f, c = cond(x, R.randint(0, 2))
    if R.random() < 0.4:
        e = rf"\{{{x}\in\mathbb R\mid {e}\}}"
        s = L(c, f)
    elif R.random() < 0.5:
        p = interval()
        t = of_parts(p)
        e = rf"\{{{x}\in {parts_tex(p)}\mid {e}\}}"
        s = L(c + t.c, lambda v: t.f(v) and f(v))
    else:
        e, s = rf"\{{{x}\mid {e}\}}", L(c, f)
    yield from line_questions([], e, s, "S")


@group
def integer_comprehension():
    x = R.choice(["n", "k", "m", "x"])
    N = R.randint(4, 9)
    e, f, c = cond(x, R.randint(0, 1), whole=True)
    lo = R.choice([-N, 0, 1])
    m = R.randint(2, 5)
    extra, g = R.choice([
        ("", lambda v: True), (rf"\land {x}\equiv {R.randrange(m)}\pmod{{{m}}}", None), (rf"\land {m}\mid {x}", lambda v: v % m == 0), (rf"\land {m}\nmid {x}", lambda v: v % m != 0),
        (rf"\land {x}^2\equiv 1\pmod{{{m}}}", lambda v: (v * v - 1) % m == 0),
    ])
    if g is None:
        r = int(extra.split("equiv ")[1].split("\\")[0])
        g = lambda v: v % m == r
    if R.random() < 0.5:
        dom = rf"{x}\in\{{{lo},{lo+1},\dots,{N}\}}\mid \left({e}\right){extra}"
    else:
        dom = rf"{x}\in\mathbb Z\mid {lo}\le {x}\le{N}\land\left({e}\right){extra}"
    s = {v for v in range(lo, N + 1) if f(F(v)) and g(v)}
    e = r"\{" + dom + r"\}"
    k = R.randrange(4)
    if k == 0:
        for t in (s, s ^ {R.randint(lo, N)}):
            yield [], f"{e}={fin(t)}", tf(s == t)
    elif k == 1:
        yield [], rf"\left|{e}\right|", len(s)
    elif k == 2:
        yield [f"S={e}"], r"\sum_{j\in S}j", sum(s)
        yield [f"S={e}"], r"\max S", max(s) if s else None
        yield [f"S={e}"], r"\sum_{j\in S}j^2", sum(v * v for v in s)
    else:
        v = R.randint(lo, N)
        yield [f"S={e}"], rf"{v}\in S", tf(v in s)
        yield [f"S={e}"], rf"\forall j\in S\left(j\le{v}\right)", tf(all(j <= v for j in s))
        yield [f"S={e}"], rf"\exists j\in S\left(j>{v}\right)", tf(any(j > v for j in s))


# ---- 量化の入れ子（1 次の式は Ferrante–Rackoff の消去、有限・整数は総当たり） ----
class Atom:
    """Σ c_i x_i + d op 0（op は <, ≤, =, ≠）"""

    def __init__(s, co, d, op):
        s.co, s.d, s.op = {k: F(v) for k, v in co.items() if v}, F(d), op
        # 正の数で割って形をそろえる
        if s.co:
            m = abs(s.co[min(s.co)])
            if m != 1:
                s.co, s.d = {k: v / m for k, v in s.co.items()}, s.d / m
        s.key = (tuple(sorted(s.co.items())), s.d, op)

    def __eq__(s, o):
        return isinstance(o, Atom) and s.key == o.key

    def __hash__(s):
        return hash(s.key)

    def sub(s, x, co, d):
        k = s.co.get(x, 0)
        n = {v: c for v, c in s.co.items() if v != x}
        for v, c in co.items():
            n[v] = n.get(v, 0) + k * c
        return Atom(n, s.d + k * d, s.op)

    def simp(s):
        return OPS[s.op](s.d, 0) if not s.co else s


def fsub(f, x, co, d):
    if isinstance(f, bool):
        return f
    if isinstance(f, Atom):
        return f.sub(x, co, d).simp()
    o, *a = f
    a = [fsub(g, x, co, d) for g in a]
    if o == "not":
        return (not a[0]) if isinstance(a[0], bool) else ("not", a[0])
    if o == "and":
        if any(g is False for g in a):
            return False
        a = list(dict.fromkeys(g for g in a if g is not True))
        return True if not a else a[0] if len(a) == 1 else ("and", *a)
    if any(g is True for g in a):
        return True
    a = list(dict.fromkeys(g for g in a if g is not False))
    return False if not a else a[0] if len(a) == 1 else ("or", *a)


def atoms(f):
    if isinstance(f, Atom):
        yield f
    elif not isinstance(f, bool):
        for g in f[1:]:
            yield from atoms(g)


def exists_real(f, x):
    roots = {}
    for a in atoms(f):
        k = a.co.get(x, 0)
        if k:
            co = {v: -c / k for v, c in a.co.items() if v != x}
            roots[(tuple(sorted(co.items())), -a.d / k)] = (co, -a.d / k)
    rs = list(roots.values())
    if not rs:
        return f
    pts = [(co, d + e) for co, d in rs for e in (-1, 0, 1)]
    for (c1, d1), (c2, d2) in itertools.combinations(rs, 2):
        pts.append(({v: (c1.get(v, 0) + c2.get(v, 0)) / 2 for v in set(c1) | set(c2)}, (d1 + d2) / 2))
    out = []
    for co, d in pts:
        g = fsub(f, x, co, d)
        if g is True:
            return True
        if g is not False:
            out.append(g)
    out = list(dict.fromkeys(out))
    return False if not out else out[0] if len(out) == 1 else ("or", *out)


def decide(qs, f):
    """閉じた文の真偽。1 次の式の量化は z3（完全な判定）で。小さい文は自分の消去でも出して比べる"""
    def z(g):
        if isinstance(g, bool):
            return z3.BoolVal(g)
        if isinstance(g, Atom):
            e = sum((z3.Q(c.numerator, c.denominator) * z3.Real(v) for v, c in g.co.items()), z3.Q(g.d.numerator, g.d.denominator))
            return {"<": e < 0, r"\le": e <= 0, "=": e == 0, r"\ne": e != 0}[g.op]
        o, *a = g
        return z3.Not(z(a[0])) if o == "not" else z3.And(*map(z, a)) if o == "and" else z3.Or(*map(z, a))

    t = z(f)
    for q, x, dom in reversed(qs):
        v = z3.Real(x)
        if isinstance(dom[0], tuple):
            a, b, l, r = dom[0]
            d = [] if a == -INF else [v >= int(a) if l else v > int(a)]
            d += [] if b == INF else [v <= int(b) if r else v < int(b)]
        else:
            d = [z3.Or(*[v == int(k) for k in dom])]
        d = z3.And(*d) if d else z3.BoolVal(True)
        t = z3.ForAll([v], z3.Implies(d, t)) if q == "A" else z3.Exists([v], z3.And(d, t))
    s = z3.Solver()
    s.add(t)
    got = s.check()
    assert got != z3.unknown
    if len(qs) <= 2 and len(list(atoms(f))) <= 2:
        assert eliminate(qs, f) == (got == z3.sat)
    return got == z3.sat


def eliminate(qs, f):
    """qs: [(∀/∃, 文字, 範囲)]。範囲は区間の並びか、整数の一覧。量化の無い条件か真偽にする"""
    for q, x, dom in reversed(qs):
        if q == "A":
            f = ("not", f) if not isinstance(f, bool) else not f
        if isinstance(dom, list) and dom and isinstance(dom[0], tuple):
            a, b, l, r = dom[0]
            cs = [f]
            if a != -INF:
                cs.append(Atom({x: -1}, a, r"\le" if l else "<"))
            if b != INF:
                cs.append(Atom({x: 1}, -b, r"\le" if r else "<"))
            f = exists_real(("and", *cs) if not isinstance(f, bool) else f, x)
        else:
            subs = [fsub(f, x, {}, F(v)) for v in dom]
            f = True if any(g is True for g in subs) else fsub(("or", *subs), "_", {}, 0)
        if q == "A":
            f = (not f) if isinstance(f, bool) else ("not", f)
    return fsub(f, "_", {}, 0)


def lintex(co, names):
    out = ""
    for n in names:
        c = co.get(n, 0)
        if c:
            out += ("-" if c < 0 else "+" if out else "") + ("" if abs(c) == 1 else num(abs(c))) + n
    return out or "0"


def linatom(names):
    co = {n: R.choice([-2, -1, 0, 1, 1, 2]) for n in names}
    if not any(co.values()):
        co[names[0]] = 1
    d = R.randint(-3, 3)
    op = R.choice(["<", r"\le", ">", r"\ge", "=", r"\ne"])
    if op in ("=", r"\ne") and R.random() < 0.5:
        op = "<"
    neg = op in (">", r"\ge")
    a = Atom({k: -v if neg else v for k, v in co.items()}, d if neg else -d, {">": "<", r"\ge": r"\le"}.get(op, op))
    # 片側へ寄せた形と、両側に分けた形
    if R.random() < 0.5:
        return rel(op, lintex(co, names), str(d)), a
    left = {n: c for n, c in co.items() if c > 0}
    right = {n: -c for n, c in co.items() if c < 0}
    r = lintex(right, names)
    r = str(d) if r == "0" else r + (f"+{d}" if d > 0 else str(d) if d else "")
    return rel(op, lintex(left, names), r), a


def linform(names, depth):
    if depth == 0:
        return linatom(names)
    (l, f), (r, g) = linform(names, depth - 1), linform(names, 0)
    w = lambda t: r"\left(" + t + r"\right)"
    k = R.randrange(4)
    if k == 0:
        return w(l) + r"\land" + w(r), ("and", f, g)
    if k == 1:
        return w(l) + r"\lor" + w(r), ("or", f, g)
    if k == 2:
        return w(l) + r"\Rightarrow" + w(r), ("or", ("not", f), g)
    return w(l) + r"\Leftrightarrow" + w(r), ("or", ("and", f, g), ("and", ("not", f), ("not", g)))


def domain():
    k = R.randrange(6)
    if k == 0:
        return r"\mathbb R", [(-INF, INF, False, False)]
    if k <= 3:
        a = R.randint(-2, 1)
        p = [(F(a), F(a + R.randint(1, 3)), R.random() < 0.5, R.random() < 0.5)]
        return parts_tex(p), p
    if k == 4:
        s = sorted(R.sample(range(-3, 5), R.randint(1, 4)))
        return fin(s), s
    a, b = R.randint(-2, 1), R.randint(3, 6)
    return rf"\{{{a},{a+1},\dots,{b}\}}", list(range(a, b + 1))


@group
def linear_quantifiers():
    n = R.choice([1, 2, 2, 2, 3])
    names = R.choice([["x", "y", "z"], ["a", "b", "c"], ["s", "t", "u"]])[:n]
    qs, tex = [], ""
    for x in names:
        q = R.choice("AE")
        d, dom = domain()
        qs.append((q, x, dom))
        tex += (r"\forall " if q == "A" else r"\exists ") + x + r"\in " + d + r"\,"
    e, f = linform(names, R.randint(0, 2))
    yield [], tex + r"\left(" + e + r"\right)", tf(decide(qs, f))
    # 頭を ∀⇄∃ に替えて否定した文は、真偽が逆
    neg = "".join((r"\exists " if q == "A" else r"\forall ") + t for q, t in zip([q for q, _, _ in qs], [p for p in tex.replace(r"\forall ", "@").replace(r"\exists ", "@").split("@") if p]))
    yield [], neg + r"\lnot\left(" + e + r"\right)", tf(not decide(qs, f))


@group
def shadow_sets():
    """1 つの文字を残し、ほかを量化で消した集合"""
    names = R.choice([["x", "t"], ["y", "s"], ["x", "a"], ["x", "s", "t"]])
    qs, tex = [], ""
    for x in names[1:]:
        q = R.choice("AEE")
        d, dom = domain()
        qs.append((q, x, dom))
        tex += (r"\forall " if q == "A" else r"\exists ") + x + r"\in " + d + r"\,"
    e, f = linform(names, R.randint(0, 1) if len(qs) == 1 else 0)
    x = names[0]
    # 量化を消した条件は x だけの 1 次の条件なので、境目はその根の中にある
    g = eliminate(qs, f)
    s = L({-a.d / a.co[x] for a in atoms(g)}, lambda v: fsub(g, x, {}, F(v)))
    if len(s.parts()) > 6:
        return
    s = L([c for a, b, _, _ in s.parts() for c in (a, b) if abs(c) != INF], s.f)
    yield from line_questions([], rf"\{{{x}\in\mathbb R\mid {tex}\left({e}\right)\}}", s, "S")


# ---- 有限の総当たりの文 ----
PRED1 = [
    (r"{x}^2\equiv {x}\pmod 2", lambda x: (x * x - x) % 2 == 0), (r"3\mid {x}^3-{x}", lambda x: (x**3 - x) % 3 == 0), (r"4\mid {x}^2-{x}", lambda x: (x * x - x) % 4 == 0),
    (r"{x}^2+{x}+1\ne0", lambda x: True), (r"\gcd({x},6)=1", lambda x: math.gcd(x, 6) == 1), (r"2^{{{x}}}\ge {x}+1", lambda x: 2**x >= x + 1),
    (r"2^{{{x}}}>{x}^2", lambda x: 2**x > x * x), (r"{x}!\ge 2^{{{x}}}", lambda x: math.factorial(x) >= 2**x), (r"6\mid {x}({x}+1)(2{x}+1)", lambda x: x * (x + 1) * (2 * x + 1) % 6 == 0),
    (r"{x}\bmod 3\le1", lambda x: x % 3 <= 1), (r"\left\lfloor\frac{{{x}}}{{2}}\right\rfloor\cdot2={x}", lambda x: x % 2 == 0), (r"5\mid {x}^5-{x}", lambda x: (x**5 - x) % 5 == 0),
    (r"5\mid {x}^4-1", lambda x: (x**4 - 1) % 5 == 0), (r"{x}^2-{x}+41\text{{ は素数}}", None), (r"8\mid {x}^2-1", lambda x: (x * x - 1) % 8 == 0),
]
PRED2 = [
    (r"{x}+{y}\le7", lambda x, y: x + y <= 7), (r"{x}\mid {y}", lambda x, y: y % x == 0), (r"\gcd({x},{y})=1", lambda x, y: math.gcd(x, y) == 1), (r"{x}{y}\equiv 1\pmod 5", lambda x, y: x * y % 5 == 1),
    (r"{x}^2+{y}^2\ne7", lambda x, y: x * x + y * y != 7), (r"{x}\equiv {y}\pmod 3", lambda x, y: (x - y) % 3 == 0), (r"{x}^{{{y}}}\ge {y}", lambda x, y: x**y >= y), (r"{x}<{y}", lambda x, y: x < y),
    (r"\max({x},{y})=\operatorname{{lcm}}({x},{y})", lambda x, y: max(x, y) == math.lcm(x, y)), (r"2{x}={y}+1", lambda x, y: 2 * x == y + 1), (r"\left|{x}-{y}\right|\le2", lambda x, y: abs(x - y) <= 2),
    (r"\gcd({x},{y})\cdot\operatorname{{lcm}}({x},{y})={x}{y}", lambda x, y: True), (r"\binom{{{x}+{y}}}{{{x}}}\ge {x}+{y}", lambda x, y: math.comb(x + y, x) >= x + y), (r"{x}\nmid {y}", lambda x, y: y % x != 0),
    (r"({x}+{y})^2\equiv {x}^2+{y}^2\pmod 2", lambda x, y: True), (r"({x}+{y})^3\equiv {x}^3+{y}^3\pmod 3", lambda x, y: True), (r"({x}+{y})^3\equiv {x}^3+{y}^3\pmod 4", lambda x, y: ((x + y) ** 3 - x**3 - y**3) % 4 == 0),
]
PRED1 = [p for p in PRED1 if p[1]]


def intdom(x):
    k = R.randrange(4)
    if k == 0:
        s = sorted(R.sample(range(1, 10), R.randint(2, 5)))
        return rf"{x}\in{fin(s)}", s
    b = R.randint(3, 8)
    if k == 1:
        return rf"{x}\in\{{1,2,\dots,{b}\}}", list(range(1, b + 1))
    if k == 2:
        a = R.randint(1, 3)
        return rf"{x}\in\mathbb Z\cap[{a},{b}]", list(range(a, b + 1))
    return rf"{x}\in\{{1,\dots,{b}\}}", list(range(1, b + 1))


def pform(names, depth):
    if depth == 0:
        if len(names) == 1 or R.random() < 0.35:
            x = R.choice(names)
            t, f = R.choice(PRED1)
            return t.format(x=x), lambda e, f=f, x=x: f(e[x])
        x, y = R.sample(names, 2)
        t, f = R.choice(PRED2)
        return t.format(x=x, y=y), lambda e, f=f, x=x, y=y: f(e[x], e[y])
    (l, f), (r, g) = pform(names, depth - 1), pform(names, 0)
    w = lambda t: r"\left(" + t + r"\right)"
    k = R.randrange(6)
    if k <= 1:
        return w(l) + r"\land" + w(r), lambda e: f(e) and g(e)
    if k == 2:
        return w(l) + r"\lor" + w(r), lambda e: f(e) or g(e)
    if k == 3:
        return w(l) + r"\Rightarrow" + w(r), lambda e: not f(e) or g(e)
    if k == 4:
        return r"\lnot" + w(l), lambda e: not f(e)
    return w(l) + r"\Leftrightarrow" + w(r), lambda e: f(e) == g(e)


def brute(qs, f, e=None):
    e = e or {}
    if not qs:
        return bool(f(e))
    (q, x, dom), rest = qs[0], qs[1:]
    n = sum(brute(rest, f, {**e, x: v}) for v in dom)
    return n == len(dom) if q == "A" else n > 0 if q == "E" else n == 1


@group
def integer_quantifiers():
    names = R.choice([["n", "m", "k"], ["a", "b", "c"], ["x", "y", "z"], ["p", "q", "r"]])[: R.choice([1, 2, 2, 3])]
    qs, tex = [], ""
    for x in names:
        q = R.choice("AAEEU")
        d, dom = intdom(x)
        qs.append((q, x, dom))
        tex += {"A": r"\forall ", "E": r"\exists ", "U": r"\exists!"}[q] + d + r"\,"
    e, f = pform(names, R.randint(0, 2))
    yield [], tex + r"\left(" + e + r"\right)", tf(brute(qs, f))


@group
def integer_counts():
    names = R.choice([["n", "m"], ["a", "b"], ["x", "y"], ["a", "b", "c"], ["i", "j"], ["n"]])
    b = R.randint(3, 7)
    e, f = pform(names, R.randint(0, 1))
    dom = r"\{1,2,\dots,%d\}" % b
    if len(names) == 1:
        head = rf"{names[0]}\in {dom}"
    else:
        head = rf"({','.join(names)})\in {dom}^{len(names)}"
    n = sum(bool(f(dict(zip(names, v)))) for v in itertools.product(range(1, b + 1), repeat=len(names)))
    s = rf"\{{{head}\mid {e}\}}"
    yield [], rf"\left|{s}\right|", n
    yield [], rf"\# {s}={n + R.choice([-1, 0, 1])}".replace("=-1", "=0"), None


# ---- 整数の関数 ----
def divisors(n):
    return [d for d in range(1, n + 1) if n % d == 0]


def is_prime(n):
    return n > 1 and all(n % d for d in range(2, int(n**0.5) + 1))


def phi(n):
    return sum(math.gcd(k, n) == 1 for k in range(1, n + 1))


@group
def number_values():
    a, b, m, n = R.randint(-30, 40), R.randint(2, 30), R.randint(2, 13), R.randint(2, 60)
    k = R.randint(0, 9)
    e, v = R.choice([
        (rf"{a}\bmod {m}", a % m), (rf"\left({a}\right)\bmod {m}", a % m), (rf"\gcd({a},{b})", math.gcd(a, b)), (rf"\operatorname{{lcm}}({n},{b})", math.lcm(n, b)), (rf"\varphi({n})", phi(n)),
        (rf"{b}^{{{n}}}\bmod {m}", pow(b, n, m)), (rf"\left|\{{d\in\mathbb N\mid d\mid {n}\}}\right|", len(divisors(n))), (rf"\sum_{{d\mid {n}}}d", sum(divisors(n))), (rf"\sum_{{d\mid {n}}}\varphi(d)", n),
        (rf"\sum_{{d\mid {n}}}\frac1d", sum(F(1, d) for d in divisors(n))), (rf"\left\lfloor\frac{{{a}}}{{{m}}}\right\rfloor", a // m), (rf"\left\lceil\frac{{{a}}}{{{m}}}\right\rceil", -(-a // m)),
        (rf"\sum_{{1\le k\le {n},\ \gcd(k,{n})=1}}k", sum(j for j in range(1, n + 1) if math.gcd(j, n) == 1)), (rf"\sum_{{p\le {n},\ p\text{{ は素数}}}}p", sum(j for j in range(n + 1) if is_prime(j))),
        (rf"\left|\{{k\in\{{1,\dots,{n}\}}\mid \gcd(k,{n})=1\}}\right|", phi(n)), (rf"\max\{{d\in\mathbb N\mid d\mid {n}\land d\mid {b}\}}", math.gcd(n, b)),
        (rf"\min\{{x\in\mathbb N\mid {n}\mid x\land {b}\mid x\}}", math.lcm(n, b)), (rf"\min\{{x\in\mathbb N\mid {b}x\equiv 1\pmod{{{m}}}\}}", pow(b, -1, m) if math.gcd(b, m) == 1 else None),
        (rf"\binom{{{n}}}{{{k}}}\bmod {m}", math.comb(n, k) % m), (rf"\prod_{{d\mid {n % 20 + 1}}}d", math.prod(divisors(n % 20 + 1))), (rf"\left|\{{x\in\{{0,1,\dots,{m - 1}\}}\mid x^2\equiv {k % m}\pmod{{{m}}}\}}\right|", sum(x * x % m == k % m for x in range(m))),
        (rf"\left|\{{x\in\{{1,\dots,{n}\}}\mid x\text{{ は素数}}\}}\right|", sum(map(is_prime, range(1, n + 1)))), (rf"\left|\{{k\in\mathbb Z\mid 1\le k\le {n},\ {m}\mid k\lor {m + 1}\mid k\}}\right|", sum(j % m == 0 or j % (m + 1) == 0 for j in range(1, n + 1))),
        (rf"\min\{{k\in\mathbb N\mid {b}^k\equiv 1\pmod{{{m}}}\}}", next((j for j in range(1, m + 1) if pow(b, j, m) == 1 % m), None)),
        (rf"\sum_{{k=1}}^{{{n}}}\left\lfloor\frac{{{n}}}{{k}}\right\rfloor", sum(n // j for j in range(1, n + 1))), (rf"\sum_{{k=0}}^{{{n}}}(k\bmod {m})", sum(j % m for j in range(n + 1))),
        (rf"\sum_{{\substack{{1\le k\le {n}\\ {m}\nmid k}}}}k", sum(j for j in range(1, n + 1) if j % m)), (rf"\left|\{{(x,y)\in\mathbb Z^2\mid x^2+y^2={n}\}}\right|", sum(x * x + y * y == n for x in range(-8, 9) for y in range(-8, 9))),
        (rf"\left|\{{(x,y)\in\mathbb Z^2\mid x^2+y^2\le{m}\}}\right|", sum(x * x + y * y <= m for x in range(-8, 9) for y in range(-8, 9))), (rf"\left|\{{(x,y)\in\mathbb N^2\mid xy={n}\}}\right|", len(divisors(n))),
        (rf"\left|\{{(x,y)\in\mathbb N^2\mid x+{m}y={n}\}}\right|", sum(n - m * y >= 1 for y in range(1, n))), (rf"\max\{{k\in\mathbb Z\mid {m}^k\le {n}\}}", max(j for j in range(9) if m**j <= n)),
    ])
    yield [], e, v


@group
def number_claims():
    a, b, m, n = R.randint(-20, 40), R.randint(-20, 30), R.randint(2, 13), R.randint(2, 60)
    c = R.randint(0, 5)
    r = n % m + R.choice([0, 0, 1])
    e, v = R.choice([
        (rf"{a}\equiv {b}\pmod{{{m}}}", (a - b) % m == 0), (rf"{a}\not\equiv {b}\pmod{{{m}}}", (a - b) % m != 0), (rf"{m}\mid{n}", n % m == 0), (rf"{m}\nmid{n}", n % m != 0), (rf"{n}\bmod{m}={r}", n % m == r),
        (rf"\exists x\in\mathbb Z\left({m}x+{c + 2}={n}\right)", (n - c - 2) % m == 0), (rf"\exists x\in\mathbb Z\,\exists y\in\mathbb Z\left({m}x+{c + 2}y={r + 1}\right)", (r + 1) % math.gcd(m, c + 2) == 0),
        (rf"\exists x\in\mathbb Z\left({m}\mid x^2{"-" + str(c) if c else ""}\right)", any((x * x - c) % m == 0 for x in range(m))), (rf"\forall n\in\mathbb Z\left({m}\mid n^{c + 2}-n\right)", all((x ** (c + 2) - x) % m == 0 for x in range(m))),
        (rf"\forall n\in\mathbb N\left({m}\mid {n}^n-1\right)", (n - 1) % m == 0), (rf"\exists k\in\mathbb N\left({n}={m}k\right)", n % m == 0), (rf"{n}\in\{{{m}k+{c}\mid k\in\mathbb Z\}}", (n - c) % m == 0),
        (rf"{a}\in\{{x\in\mathbb Z\mid x\equiv {c}\pmod{{{m}}}\}}", (a - c) % m == 0), (rf"\{{{m}k\mid k\in\mathbb Z\}}\subseteq\{{{c + 2}k\mid k\in\mathbb Z\}}", m % (c + 2) == 0),
        (rf"\{{{m}k\mid k\in\mathbb Z\}}\cap\{{{c + 2}k\mid k\in\mathbb Z\}}=\{{{math.lcm(m, c + 2) * R.choice([1, 1, 2])}k\mid k\in\mathbb Z\}}", None),
        (rf"\{{{m}x+{c + 2}y\mid x,y\in\mathbb Z\}}=\{{{math.gcd(m, c + 2) + R.choice([0, 0, 1])}k\mid k\in\mathbb Z\}}", None),
        (rf"\forall a\in\mathbb Z\,\forall b\in\mathbb Z\left({m}\mid ab\Rightarrow {m}\mid a\lor {m}\mid b\right)", is_prime(m)), (rf"\exists x\in\mathbb Z\left({c + 1}x\equiv {r}\pmod{{{m}}}\right)", r % math.gcd(c + 1, m) == 0),
        (rf"\forall x\in\mathbb Z\left(x^2\bmod{m}\ne{c}\right)", all(x * x % m != c for x in range(m))), (rf"\left|\{{x\in\mathbb Z\mid 0\le x<{m}\land x^2\equiv x\pmod{{{m}}}\}}\right|={r + 1}", sum((x * x - x) % m == 0 for x in range(m)) == r + 1),
        (rf"\forall n\in\mathbb Z\left({m}\mid n\Rightarrow{c + 2}\mid n\right)", m % (c + 2) == 0), (rf"\forall n\in\mathbb Z\left({m}\mid n\land{c + 2}\mid n\Leftrightarrow{m * (c + 2)}\mid n\right)", math.gcd(m, c + 2) == 1),
    ])
    if v is None:
        w = int(e.split(r"=\{")[1].split("k")[0])
        v = w == (math.lcm(m, c + 2) if r"\cap" in e else math.gcd(m, c + 2))
    yield [], e, tf(v)


# ---- Σ と Π の番号の条件 ----
TERM = [("{i}{j}", lambda i, j: i * j), ("({i}+{j})", lambda i, j: i + j), ("{i}^2{j}", lambda i, j: i * i * j), (r"\frac{{{i}}}{{{j}}}", lambda i, j: F(i, j)), ("1", lambda i, j: 1), (r"\min({i},{j})", min), (r"\gcd({i},{j})", math.gcd),
        (r"(-1)^{{{i}+{j}}}", lambda i, j: (-1) ** (i + j)), (r"\left|{i}-{j}\right|", lambda i, j: abs(i - j)), (r"\binom{{{i}}}{{{j}}}", math.comb)]
IDX = [(r"1\le {i}<{j}\le {n}", lambda i, j, n: i < j), (r"1\le {i}\le {j}\le {n}", lambda i, j, n: i <= j), (r"1\le {i},{j}\le {n}", lambda i, j, n: True), (r"\substack{{1\le {i},{j}\le {n}\\ {i}\ne {j}}}", lambda i, j, n: i != j),
       (r"\substack{{1\le {i}\le {n}\\1\le {j}\le {n}\\ {i}+{j}={n}}}", lambda i, j, n: i + j == n), (r"\substack{{1\le {i},{j}\le {n}\\ {i}\mid {j}}}", lambda i, j, n: j % i == 0), (r"\substack{{1\le {i}<{j}\le {n}\\ \gcd({i},{j})=1}}", lambda i, j, n: i < j and math.gcd(i, j) == 1),
       (r"\substack{{1\le {i},{j}\le {n}\\ {i}\equiv {j}\pmod 2}}", lambda i, j, n: (i - j) % 2 == 0), (r"({i},{j})\in\{{1,\dots,{n}\}}^2", lambda i, j, n: True), (r"{i}\ge1,\,{j}\ge1,\,{i}+{j}\le {n}", lambda i, j, n: i + j <= n),
       (r"\substack{{1\le {i},{j}\le {n}\\ {i}{j}\text{{ は偶数}}}}", lambda i, j, n: i * j % 2 == 0), (r"1\le {i}\le {n},\ {i}\le {j}\le 2{i}", None)]


@group
def index_conditions():
    i, j = R.choice([("i", "j"), ("k", "l"), ("m", "k"), ("a", "b"), ("j", "k")])
    n = R.randint(2, 7)
    (t, f), (c, g) = R.choice(TERM), R.choice(IDX)
    slide = R.random() < 0.3
    nn = "n" if slide else str(n)
    pre = [f"$n={n}"] if slide else []
    if g is None:
        items = [(p, q) for p in range(1, n + 1) for q in range(p, 2 * p + 1)]
    else:
        items = [(p, q) for p in range(1, n + 1) for q in range(1, n + 1) if g(p, q, n)]
    vals = [F(f(p, q)) for p, q in items]
    whole = all("i" <= x <= "n" for x in (i, j)) or any(w in c for w in ("mid", "gcd", "equiv", "偶数"))
    op, v = R.choice([(r"\sum", sum(vals, F(0)))] * 3 + [(r"\prod", math.prod(vals, start=F(1)))] + ([(r"\max", max(vals)), (r"\min", min(vals))] if vals and whole else [(r"\sum", sum(vals, F(0)))]))
    if abs(v) > 10**15:
        op, v = r"\sum", sum(vals, F(0))
    yield pre, op + "_{" + c.format(i=i, j=j, n=nn) + "}" + t.format(i=i, j=j), v
    # 入れ子の和
    a = R.randint(1, 3)
    vals = [F(f(p, q)) for p in range(1, n + 1) for q in range(a, p + 1)]
    yield pre, rf"\sum_{{{i}=1}}^{{{nn}}}\sum_{{{j}={a}}}^{{{i}}}" + t.format(i=i, j=j), sum(vals, F(0))


# ---- 数え上げ ----
def stirling(n, k):
    return sum((-1) ** j * math.comb(k, j) * (k - j) ** n for j in range(k + 1)) // math.factorial(k)


@group
def counting():
    n, k, m = R.randint(2, 5), R.randint(1, 4), R.randint(2, 4)
    S = r"\{1,2,\dots,%d\}" % n
    T = list(range(1, n + 1))
    tup = list(itertools.product(T, repeat=min(k, 3)))
    kk = min(k, 3)
    subs = [set(c) for r in range(n + 1) for c in itertools.combinations(T, r)]
    x = [f"x_{i + 1}" for i in range(kk)]
    e, v = R.choice([
        (rf"\binom{{{n + 3}}}{{{k}}}", math.comb(n + 3, k)), (rf"{{}}_{{{n}}}P_{{{kk}}}", math.perm(n, kk)), (rf"{{}}_{{{n + 2}}}C_{{{k}}}", math.comb(n + 2, k)), (rf"{{}}_{{{n}}}H_{{{k}}}", math.comb(n + k - 1, k)),
        (rf"\left|\mathcal P({S})\right|", 2**n), (rf"\left|\{{A\subseteq{S}\mid |A|={k}\}}\right|", math.comb(n, k)), (rf"\left|\{{A\in\mathcal P({S})\mid 1\in A\}}\right|", 2 ** (n - 1)),
        (rf"\left|\{{A\subseteq{S}\mid \sum_{{a\in A}}a={n + k}\}}\right|", sum(sum(s) == n + k for s in subs)), (rf"\left|\{{A\subseteq{S}\mid |A|\text{{ は偶数}}\}}\right|", 2 ** (n - 1)),
        (rf"\left|\{{(A,B)\in\mathcal P({S})^2\mid A\subseteq B\}}\right|", 3**n), (rf"\left|\{{(A,B)\in\mathcal P({S})^2\mid A\cap B=\varnothing\land A\cup B={S}\}}\right|", 2**n),
        (rf"\left|\{{(a,b)\in{S}^2\mid a<b\}}\right|", math.comb(n, 2)), (rf"\left|\{{(a,b,c)\in{S}^3\mid a<b<c\}}\right|", math.comb(n, 3)), (rf"\left|\{{(a,b,c)\in{S}^3\mid a\le b\le c\}}\right|", math.comb(n + 2, 3)),
        (rf"\left|\{{(a,b,c)\in{S}^3\mid a+b+c={n + k}\}}\right|", sum(a + b + c == n + k for a, b, c in itertools.product(T, repeat=3))), (rf"\left|\{{(a,b,c)\in{S}^3\mid a\ne b\land b\ne c\land c\ne a\}}\right|", math.perm(n, 3)),
        (rf"\left|\{{(a,b,c)\in\mathbb N^3\mid a+b+c={n + k}\}}\right|", math.comb(n + k - 1, 2)), (rf"\operatorname{{stirling}}({n + 1},{k})", stirling(n + 1, k)), (rf"\left|\{{x\in\{{0,1\}}^{{{n}}}\mid \sum_{{i=1}}^{{{n}}}x_i={k}\}}\right|", math.comb(n, k)),
        (rf"\left|{S}\times\{{0,1\}}^{{{k}}}\right|", n * 2**k), (rf"\sum_{{k=0}}^{{{n}}}\binom{{{n}}}{{k}}{m}^k", (m + 1) ** n), (rf"\sum_{{A\subseteq{S}}}|A|", n * 2 ** (n - 1)), (rf"\sum_{{A\subseteq{S},\ A\ne\varnothing}}\max A", sum(max(s) for s in subs if s)),
        (rf"\left|\{{a+b\mid a,b\in{S}\}}\right|", 2 * n - 1), (rf"\left|\{{ab\mid a,b\in{S}\}}\right|", len({a * b for a in T for b in T})), (rf"\left|\{{\frac ab\mid a\in{S},\ b\in{S}\}}\right|", len({F(a, b) for a in T for b in T})),
        (rf"\left|\{{\{{a,b\}}\mid a,b\in{S},\ a\ne b\}}\right|", math.comb(n, 2)), (rf"\left|\{{\{{a,b\}}\mid a,b\in{S}\}}\right|", math.comb(n, 2) + n),
        (rf"\left|\{{f\colon{S}\to\{{1,\dots,{m}\}}\}}\right|", m**n), (rf"\left|\{{1,\dots,{m}\}}^{S}\right|", m**n), (rf"\left|S_{{{n}}}\right|", math.factorial(n)),
    ])
    yield [], e, v
    yield [], f"{e}={v + R.choice([0, 1])}", None


# ---- 関係 ----
RELS = [(r"x\equiv y\pmod {k}", lambda x, y, k: (x - y) % k == 0), (r"x\le y", lambda x, y, k: x <= y), (r"x\mid y", lambda x, y, k: y % x == 0), (r"\left|x-y\right|\le1", lambda x, y, k: abs(x - y) <= 1), (r"x+y\text{{ は偶数}}", lambda x, y, k: (x + y) % 2 == 0),
        (r"x<y", lambda x, y, k: x < y), (r"x^2\equiv y^2\pmod {k}", lambda x, y, k: (x * x - y * y) % k == 0), (r"xy\text{{ は奇数}}", lambda x, y, k: x * y % 2 == 1), (r"\left\lfloor\frac x{k}\right\rfloor=\left\lfloor\frac y{k}\right\rfloor", lambda x, y, k: x // k == y // k),
        (r"\gcd(x,{k})=\gcd(y,{k})", lambda x, y, k: math.gcd(x, k) == math.gcd(y, k)), (r"x+y\le{k}", lambda x, y, k: x + y <= k), (r"x=y\lor x+y={k}", lambda x, y, k: x == y or x + y == k)]


@group
def relations():
    t, f = R.choice(RELS)
    k, n = R.randint(2, 6), R.randint(3, 6)
    X = range(1, n + 1)
    g = lambda x, y: f(x, y, k)
    c = t.format(k=k)
    refl = all(g(x, x) for x in X)
    sym = all(g(y, x) for x in X for y in X if g(x, y))
    trans = all(g(x, z) for x in X for y in X for z in X if g(x, y) and g(y, z))
    anti = all(x == y for x in X for y in X if g(x, y) and g(y, x))
    D = [rf"X=\{{1,2,\dots,{n}\}}", rf"R=\{{(x,y)\in X^2\mid {c}\}}"]
    q = R.randrange(7)
    if q == 0:
        yield D, r"\forall x\in X\left((x,x)\in R\right)", tf(refl)
        yield D, r"\forall x\in X\,\forall y\in X\left((x,y)\in R\Rightarrow(y,x)\in R\right)", tf(sym)
        yield D, r"\forall x\in X\,\forall y\in X\,\forall z\in X\left((x,y)\in R\land(y,z)\in R\Rightarrow(x,z)\in R\right)", tf(trans)
    elif q == 1:
        yield D, r"\left|R\right|", sum(g(x, y) for x in X for y in X)
    elif q == 2:
        yield D, r"\forall x,y\in X\left((x,y)\in R\land(y,x)\in R\Rightarrow x=y\right)", tf(anti)
        yield D, r"\forall x,y\in X\left((x,y)\in R\lor(y,x)\in R\right)", tf(all(g(x, y) or g(y, x) for x in X for y in X))
    elif q == 3:
        a = R.randint(1, n)
        s = {y for y in X if g(a, y)}
        yield D, rf"\{{y\in X\mid({a},y)\in R\}}={fin(s)}", "真"
        yield D, rf"\{{y\in X\mid({a},y)\in R\}}={fin(s ^ {R.randint(1, n)})}", "偽"
    elif q == 4:
        comp = {(x, z) for x in X for y in X for z in X if g(x, y) and g(y, z)}
        yield D, r"\left|\{(x,z)\in X^2\mid\exists y\in X\left((x,y)\in R\land(y,z)\in R\right)\}\right|", len(comp)
        yield D, r"\left|R\circ R\right|", len(comp)
    elif q == 5:
        E = rf"x\sim y\Leftrightarrow {c}"
        if refl and sym and trans:
            cl = {frozenset(y for y in X if g(x, y)) for x in X}
            yield [D[0], E], r"\left|X/{\sim}\right|", len(cl)
            yield [D[0], E], rf"\left|X/{{\sim}}\right|={len(cl) + 1}", "偽"
            yield D, r"\left|\{\{y\in X\mid(x,y)\in R\}\mid x\in X\}\right|", len(cl)
    else:
        yield D, r"\left|R\cap R^{-1}\right|", sum(g(x, y) and g(y, x) for x in X for y in X)
        yield D, r"R=R^{-1}", tf(sym)


# ---- 写像 ----
FUN = [("x^2", lambda x: x * x), ("2x+1", lambda x: 2 * x + 1), (r"\left|x\right|", abs), ("x^3-x", lambda x: x**3 - x), ("x^2-2x", lambda x: x * x - 2 * x), (r"x\bmod 3", lambda x: x % 3), ("3-x", lambda x: 3 - x), (r"\left\lfloor\frac x2\right\rfloor", lambda x: x // 2), ("(-1)^x", lambda x: (-1) ** (x % 2)),
       ("5x\\bmod 7", lambda x: 5 * x % 7), ("x^2\\bmod 5", lambda x: x * x % 5)]


@group
def finite_maps():
    t, f = R.choice(FUN)
    a, b = R.randint(-3, 1), R.randint(2, 4)
    A = list(range(a, b + 1))
    im = {f(x) for x in A}
    inj = len(im) == len(A)
    D = [f"A={fin(A)}", f"f(x)={t}"]
    q = R.randrange(6)
    if q == 0:
        yield D, r"\forall x,y\in A\left(f(x)=f(y)\Rightarrow x=y\right)", tf(inj)
        yield D, r"\forall x\in A\,\forall y\in A\left(x\ne y\Rightarrow f(x)\ne f(y)\right)", tf(inj)
    elif q == 1:
        yield D, f"f(A)={fin(im)}", "真"
        w = im ^ {R.choice(sorted(im) + [max(im) + 1])}
        yield D, f"f(A)={fin(w)}", "偽"
        yield D, r"\left|f(A)\right|", len(im)
    elif q == 2:
        B = im if R.random() < 0.5 else im | {max(im) + 1}
        yield D + [f"B={fin(B)}"], r"\forall y\in B\,\exists x\in A\left(f(x)=y\right)", tf(B == im)
        yield D + [f"B={fin(B)}"], r"\forall y\in B\,\exists!x\in A\left(f(x)=y\right)", tf(B == im and inj)
    elif q == 3:
        B = set(R.sample(sorted(im), R.randint(1, len(im)))) | {R.randint(-3, 9)}
        pre = {x for x in A if f(x) in B}
        yield D + [f"B={fin(B)}"], rf"\{{x\in A\mid f(x)\in B\}}={fin(pre)}", "真"
        yield D + [f"B={fin(B)}"], rf"\left|f^{{-1}}(B)\cap A\right|", len(pre)
    elif q == 4:
        P, Q = set(R.sample(A, 2)), set(R.sample(A, 2))
        im2 = lambda s: {f(x) for x in s}
        yield D + [f"P={fin(P)}", f"Q={fin(Q)}"], r"f(P\cap Q)=f(P)\cap f(Q)", tf(im2(P & Q) == im2(P) & im2(Q))
        yield D + [f"P={fin(P)}", f"Q={fin(Q)}"], r"f(P\cup Q)=f(P)\cup f(Q)", "真"
        yield D + [f"P={fin(P)}", f"Q={fin(Q)}"], r"f(P)\setminus f(Q)=f(P\setminus Q)", tf(im2(P) - im2(Q) == im2(P - Q))
    else:
        yield D, r"\sum_{x\in A}f(x)", sum(f(x) for x in A)
        yield D, r"\max_{x\in A}f(x)", max(im)
        yield D, r"\left|\{x\in A\mid f(x)>1\}\right|", sum(f(x) > 1 for x in A)


@group
def interval_maps():
    """2 次式・1 次式・絶対値の、区間の像と逆像"""
    k = R.randrange(3)
    c, d = R.randint(-2, 2), R.randint(-3, 3)
    if k == 0:
        t, f, turn, inv = poly([1, -2 * c, c * c + d], "x"), lambda x, c=c, d=d: (x - c) ** 2 + d, [F(c)], None
    elif k == 1:
        a = R.choice([-2, -1, 2, 3])
        t, f, turn = lin(a, "x", d), lambda x, a=a, d=d: a * x + d, []
    else:
        t, f, turn = rf"\left|{lin(1, 'x', -c)}\right|" + (f"+{d}" if d > 0 else str(d) if d else ""), lambda x: abs(x - c) + d, [F(c)]
    a, b = sorted(R.sample(range(-4, 5), 2))
    p = (F(a), F(b), R.random() < 0.5, R.random() < 0.5)
    name = lambda ps: rf"\{{x\mid {num(ps[0][0])}<x<{num(ps[0][1])}\}}" if len(ps) == 1 and ps[0][0] != ps[0][1] and not ps[0][2] and not ps[0][3] else parts_tex(ps)
    dom = of_parts([p])
    cand = [F(a), F(b)] + [x for x in turn if a < x < b]
    lo, hi = min(map(f, cand)), max(map(f, cand))
    img = [(lo, hi, any(f(x) == lo and dom.f(x) for x in cand), any(f(x) == hi and dom.f(x) for x in cand))]
    D = [f"f(x)={t}", f"A={name([p])}"]
    q = R.randrange(4)
    if q == 0:
        yield D, f"f(A)={parts_tex(img)}", "真"
        s = spoil(img)
        yield D, f"f(A)={parts_tex(s)}", tf(s == img)
    elif q == 1:
        yield D, r"\sup f(A)", hi
        yield D, r"\max_{x\in A}f(x)", hi if img[0][3] else None
        yield D, r"\min_{x\in A}f(x)", lo if img[0][2] else None
        yield D, r"\inf\{f(x)\mid x\in A\}", lo
    elif q == 2:
        inj = not any(a < x < b for x in turn)
        yield D, r"\forall x,y\in A\left(f(x)=f(y)\Rightarrow x=y\right)", tf(inj)
        v = F(R.randint(int(lo) - 1, int(hi) + 1))
        yield D, rf"\exists x\in A\left(f(x)={num(v)}\right)", tf(of_parts(img).f(v))
        yield D, rf"\forall x\in A\left(f(x)<{num(hi)}\right)", tf(not img[0][3])
        yield D, rf"\forall x\in A\left(f(x)>{num(lo)}\right)", tf(not img[0][2])
    else:
        # 平方数の端で、逆像の端も分数になる
        if k == 0:
            r1, r2 = sorted(R.sample(range(0, 4), 2))
            u, w = F(r1 * r1 + d), F(r2 * r2 + d)
            crit = [F(c - r2), F(c - r1), F(c + r1), F(c + r2)]
        else:
            u, w = sorted(map(F, R.sample(range(-4, 6), 2)))
            crit = [(u - d) / F(a_) for a_ in (1, -1, 2, -2, 3)] + [(w - d) / F(a_) for a_ in (1, -1, 2, -2, 3)] + [c + s * (e - d) for s in (1, -1) for e in (u, w)] + [F(c)]
        B = [(u, w, R.random() < 0.5, R.random() < 0.5)]
        m = of_parts(B)
        s = L(crit, lambda x: m.f(f(x)))
        yield [D[0], f"B={name(B)}"], f"f^{{-1}}(B)={parts_tex(s.parts())}", "真"
        z = spoil(s.parts())
        yield [D[0], f"B={name(B)}"], f"f^{{-1}}(B)={parts_tex(z)}", tf(same(s, of_parts(z)))


# ---- 上限・下限（番号の数列の値の集合） ----
@group
def bounds_of_sequences():
    a, b, c, d = R.randint(-3, 3), R.randint(1, 4), R.randint(1, 4), R.randint(0, 3)
    n = R.choice(["n", "k", "m"])
    # (an+b)/(cn+d) は単調なので、端は n = 1 と極限
    f = lambda k: F(a * k + b, c * k + d)
    vals, lim = [f(1), f(2)], F(a, c)
    t = r"\frac{%s}{%s}" % (lin(a, n, b), lin(c, n, d))
    kind = R.randrange(4)
    if kind == 0:
        e, lo, hi = t, min(f(1), lim), max(f(1), lim)
        at = {f(1)}
    elif kind == 1:
        # (-1)^n (an+b)/(cn+d): 偶数は +、奇数は −。極限 ±a/c
        e = rf"(-1)^{n}{t}"
        ev, od = [f(2), lim], [-f(1), -lim]
        lo, hi = min(ev + od), max(ev + od)
        at = {f(2), -f(1)}
    elif kind == 2:
        e = rf"\frac{{1}}{{{n}}}-\frac{{1}}{{m}}" if n != "m" else r"\frac{1}{n}-\frac{1}{m}"
        head = (n if n != "m" else "n") + r",m\in\mathbb N"
        D = [rf"S=\{{{e}\mid {head}\}}"]
        yield D, r"\sup S", 1
        yield D, r"\max S", None
        yield D, rf"\frac{{{b}}}{{{c * 6}}}\in S", tf(any(F(1, p) - F(1, q) == F(b, c * 6) for p in range(1, 200) for q in range(1, 200)))
        return
    else:
        e = rf"{n}^2-{2 * b + 1}{n}"
        vs = [k * k - (2 * b + 1) * k for k in range(1, 30)]
        lo, hi, at = min(vs), INF, set(vs)
    D = [rf"S=\{{{e}\mid {n}\in\mathbb N\}}"]
    if lo == hi:
        return
    yield D, r"\sup S", hi
    yield D, r"\inf S", lo
    yield D, r"\max S", hi if hi in at else None
    yield D, r"\min S", lo if lo in at else None
    if hi != INF:
        yield D, rf"\forall x\in S\left(x<{num(hi)}\right)", tf(hi not in at)
        yield D, rf"\exists x\in S\left(x>{num(hi - F(1, 100))}\right)", "真"
        yield D, rf"\exists x\in S\left(x\ge{num(hi)}\right)", tf(hi in at)


# ---- 命題論理 ----
def prop(names, depth):
    if depth == 0:
        p = R.choice(names)
        return (r"\lnot " + p, lambda e: not e[p]) if R.random() < 0.25 else (p, lambda e: e[p])
    (l, f), (r, g) = prop(names, depth - 1), prop(names, R.randint(0, depth - 1))
    w = lambda t: r"\left(" + t + r"\right)" if len(t) > 1 and not (t.startswith(r"\lnot ") and len(t) == 7) else t
    k = R.randrange(6)
    if k == 0:
        return w(l) + r"\land " + w(r), lambda e: f(e) and g(e)
    if k == 1:
        return w(l) + r"\lor " + w(r), lambda e: f(e) or g(e)
    if k == 2:
        return w(l) + r"\Rightarrow " + w(r), lambda e: not f(e) or g(e)
    if k == 3:
        return w(l) + r"\Leftrightarrow " + w(r), lambda e: f(e) == g(e)
    if k == 4:
        return w(l) + r"\oplus " + w(r), lambda e: f(e) != g(e)
    return r"\lnot" + r"\left(" + l + r"\right)", lambda e: not f(e)


@group
def propositions():
    names = ["p", "q", "r"][: R.randint(2, 3)]
    (l, f), (r, g) = prop(names, 2), prop(names, 2)
    rows = [dict(zip(names, v)) for v in itertools.product([False, True], repeat=len(names))]
    head = rf"\forall {','.join(names)}\in\{{0,1\}}"
    if "Leftrightarrow" not in l + r:
        yield [], rf"{head}\left(\left({l}\right)=\left({r}\right)\right)", tf(all(bool(f(e)) == bool(g(e)) for e in rows))
        yield [], rf"{head}\left(\left({l}\right)=1\Rightarrow\left({r}\right)=1\right)", tf(all(not f(e) or g(e) for e in rows))
        yield [], rf"\exists {','.join(names)}\in\{{0,1\}}\left(\left({l}\right)=1\land\left({r}\right)=0\right)", tf(any(f(e) and not g(e) for e in rows))
        yield [], rf"\left|\{{({','.join(names)})\in\{{0,1\}}^{len(names)}\mid\left({l}\right)=1\}}\right|", sum(bool(f(e)) for e in rows)


@group
def tautologies():
    names = ["A", "B", "C"][: R.randint(2, 3)]
    (l, f), (r, g) = prop(names, 2), prop(names, 1)
    rows = [dict(zip(names, v)) for v in itertools.product([False, True], repeat=len(names))]
    for e, h in ((rf"\left({l}\right)\Leftrightarrow\left({r}\right)", lambda e: bool(f(e)) == bool(g(e))), (rf"\left({l}\right)\Rightarrow\left({r}\right)", lambda e: not f(e) or g(e)), (l, f)):
        n = sum(bool(h(v)) for v in rows)
        yield [], e, "恒真" if n == len(rows) else "恒偽" if n == 0 else "どちらでもない"
    a, b = names[:2]
    law, bad = R.choice([
        (rf"\lnot\left({a}\land {b}\right)\Leftrightarrow\lnot {a}\lor\lnot {b}", rf"\lnot\left({a}\land {b}\right)\Leftrightarrow\lnot {a}\land\lnot {b}"),
        (rf"\left({a}\Rightarrow {b}\right)\Leftrightarrow\left(\lnot {b}\Rightarrow\lnot {a}\right)", rf"\left({a}\Rightarrow {b}\right)\Leftrightarrow\left({b}\Rightarrow {a}\right)"),
        (rf"\left({a}\land\left({a}\Rightarrow {b}\right)\right)\Rightarrow {b}", rf"\left({b}\land\left({a}\Rightarrow {b}\right)\right)\Rightarrow {a}"),
    ])
    yield [], law, "恒真"
    yield [], bad, "どちらでもない"


@group
def roots_in_ranges():
    """因数で作った方程式・不等式を展開して書き、区間の中の解の数・ただ 1 つかを聞く"""
    rs = [F(R.randint(-4, 4)) for _ in range(R.randint(1, 3))]
    cs = [F(1)]
    for r in rs:
        cs = [a - r * b for a, b in zip(cs + [F(0)], [F(0)] + cs)]
    p = interval()
    d, dom = parts_tex(p), of_parts(p)
    f = lambda x: math.prod(x - r for r in rs)
    inside = {r for r in rs if dom.f(r)}
    e = poly(cs, "x")
    yield [], rf"\exists!x\in {d}\left({e}=0\right)", tf(len(inside) == 1)
    yield [], rf"\exists x\in {d}\left({e}=0\right)", tf(bool(inside))
    yield [], rf"\left|\{{x\in {d}\mid {e}=0\}}\right|", len(inside)
    op = R.choice(["<", r"\le", ">", r"\ge"])
    s = L(dom.c + rs, lambda x: dom.f(x) and not OPS[op](f(x), 0))
    yield [], rf"\forall x\in {d}\left({e}{op} 0\right)", tf(not s.parts())


@group
def residue_sets():
    """等間隔の整数の集合の演算（最小公倍数の 1 回りで総当たり）"""
    def one():
        m, r = R.randint(2, 6), R.randint(0, 5)
        k = R.choice(["k", "n", "j"])
        t = R.choice([rf"\{{{lin(m, k, r)}\mid {k}\in\mathbb Z\}}", rf"\{{x\in\mathbb Z\mid x\equiv {r}\pmod{{{m}}}\}}"] + ([rf"\{{x\in\mathbb Z\mid {m}\mid x\}}"] if r % m == 0 else []))
        return t, m, lambda x: (x - r) % m == 0
    (a, m, f), (b, n, g), (c, k, h) = one(), one(), one()
    N = math.lcm(m, n, k)
    W = range(N)
    o, q = R.choice([(r"\cup ", lambda x: f(x) or g(x)), (r"\cap ", lambda x: f(x) and g(x)), (r"\setminus ", lambda x: f(x) and not g(x))])
    yield [], rf"{a}\subseteq {b}", tf(all(g(x) for x in W if f(x)))
    yield [], f"{a}{o}{b}={c}", tf(all(q(x) == h(x) for x in W))
    yield [], rf"{a}\cap {b}=\varnothing", tf(not any(f(x) and g(x) for x in W))
    if R.random() < 0.5:
        r0 = [x for x in range(m)]
        u = R.choice(["cup"])
        full = rf"\{{{m}k\mid k\in\mathbb Z\}}" + "".join(rf"\{u} \{{{m}k+{i}\mid k\in\mathbb Z\}}" for i in r0[1:])
        yield [], full + r"=\mathbb Z", "真"
        yield [], full.rsplit(r"\cup", 1)[0] + r"=\mathbb Z", "偽"
    v = R.randint(-40, 40)
    yield [], rf"{v}\in {a}{o}{b}", tf(q(v))
    yield [], rf"\min\{{x\in\mathbb N\mid x\equiv {r0_(f, m)}\pmod{{{m}}}\land x\equiv {r0_(g, n)}\pmod{{{n}}}\}}", next((x for x in range(1, N + 1) if f(x) and g(x)), None)


def r0_(f, m):
    return next(x for x in range(m) if f(x))


@group
def indexed_sets():
    """番号で並べた区間の和・共通部分（有限は端の計算、無限は端の極限）"""
    n = R.randint(2, 5)
    a, b, c, d = R.randint(-2, 2), R.randint(-3, 3), R.randint(-2, 2), R.randint(1, 4)
    k = R.choice(["k", "n", "i"])
    lo, hi = (lambda x: F(a * x + b)), (lambda x: F(a * x + b) + max(F(1, 2), c * x + d))
    l, r = R.random() < 0.5, R.random() < 0.5
    ps = [[(lo(x), hi(x), l, r)] for x in range(1, n + 1)]
    if c * 1 + d >= 1 and c * n + d >= 1:
        t = (r"\left[" if l else r"\left(") + lin(a, k, b) + "," + lin(a + c, k, b + d) + (r"\right]" if r else r"\right)")
        ls = [of_parts(p) for p in ps]
        cr = [x for s in ls for x in s.c]
        for op, q in ((r"\bigcup", any), (r"\bigcap", all)):
            s = L(cr, lambda x, q=q: q(i.f(x) for i in ls))
            for w in (s.parts(), spoil(s.parts())):
                yield [], rf"{op}_{{{k}=1}}^{{{n}}}{t}={parts_tex(w)}", tf(same(s, of_parts(w)))
    # 端が u ± v/n の無限個
    u, v = R.randint(-2, 2), R.randint(1, 3)
    kind = R.randrange(4)
    if kind == 0:
        # ⋃ [u, u+3−v/n…) は [u, u+3)、右端が閉じていても入らない
        e, ans = rf"\bigcup_{{n=1}}^{{\infty}}\left[{u - v},{u}-\frac{{{v}}}{{n}}" + (r"\right]" if r else r"\right)"), [(F(u - v), F(u), True, False)]
    elif kind == 1:
        e, ans = rf"\bigcap_{{n=1}}^{{\infty}}\left({u}-\frac{{{v}}}{{n}},{u + 1}+\frac1n" + (r"\right]" if r else r"\right)"), [(F(u), F(u + 1), True, True)]
    elif kind == 2:
        e, ans = rf"\bigcap_{{n=1}}^{{\infty}}\left({u},{u}+\frac{{{v}}}{{n}}" + (r"\right]" if r else r"\right)"), []
    else:
        e, ans = rf"\bigcup_{{n=1}}^{{\infty}}\left({u}+\frac{{{v}}}{{n}},{u + 4}" + (r"\right]" if r else r"\right)"), [(F(u), F(u + 4), False, r)]
    if kind == 0 and not r:
        pass  # n = 1 の [u−v, u−v) は空でも、n = 2 から u−v が入る
    for w in (ans, spoil(ans)):
        yield [], f"{e}={parts_tex(w)}", tf(same(of_parts(ans), of_parts(w)))


@group
def products():
    A, B, C = rset(kmax=3), rset(kmax=3), rset(kmax=3)
    D = [f"A={fin(A)}", f"B={fin(B)}", f"C={fin(C)}"]
    P = lambda s, t: set(itertools.product(s, t))
    x, y = R.randint(0, 6), R.randint(0, 6)
    yield D[:2], r"\left|A\times B\right|", len(A) * len(B)
    yield D[:2], rf"({x},{y})\in A\times B", tf(x in A and y in B)
    yield D, r"A\times(B\cup C)=(A\times B)\cup(A\times C)", "真"
    yield D, r"(A\times B)\cap(B\times A)=(A\cap B)\times(A\cap B)", "真"
    yield D, r"(A\cup B)\times C=(A\times C)\cup(B\times A)", tf(P(A | B, C) == P(A, C) | P(B, A))
    yield D[:2], r"A\times B=B\times A", tf(P(A, B) == P(B, A))
    yield D, r"\left|(A\times B)\setminus(B\times C)\right|", len(P(A, B) - P(B, C))
    yield D[:2], r"\forall(a,b)\in A\times B\left(a\le b\right)", tf(all(a <= b for a, b in P(A, B)))
    yield D[:2], rf"\left|\{{(a,b)\in A\times B\mid a+b\le{x + 2}\}}\right|", sum(a + b <= x + 2 for a, b in P(A, B))
    yield D[:2], r"\{a-b\mid a\in A,\ b\in B\}=" + fin({a - b for a, b in P(A, B)}), "真"
    yield D[:2], r"\{a-b\mid a\in A,\ b\in B\}=" + fin({a - b for a, b in P(A, B)} ^ {R.randint(-6, 6)}), "偽"
    yield D[:2], r"\max\{ab\mid a\in A,\ b\in B\}", max(a * b for a, b in P(A, B))


def rows(job):
    seed, count, name = job
    # 組ごとに種を決める（組を足しても、ほかの組の行が変わらない）
    R.seed(f"{seed}/{name}")
    out, seen, tries, last = [], set(), 0, None
    while len(out) < count and tries < 50 * count:
        tries += 1
        for defs, row, want in GROUPS[name]():
            if want is None and name in ("counting", "integer_counts") and "=" in row and last is not None:
                # 「個数 = 数」の真偽: 直前の行の値と比べる
                want = tf(F(row.rsplit("=", 1)[1]) == last)
            line = ";;".join([*defs, row])
            last = want
            if line not in seen:
                seen.add(line)
                out.append("\t".join([name, want if isinstance(want, str) else val(want), line]))
    return out


def main():
    seed, count, *only = sys.argv[1:]
    with multiprocessing.Pool() as pool:
        for lines in pool.imap(rows, [(seed, int(count), n) for n in only or GROUPS], chunksize=1):
            print("\n".join(lines), flush=True)


if __name__ == "__main__":
    main()
