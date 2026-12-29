"""検算の行: 有限の群（置換の位数と符号・部分群・剰余類・準同型の核と像・共役類・直積）"""
import itertools
import math

from base import *


def namings():
    return R.choice([(r"\sigma", r"\tau"), ("s", "t"), (r"\alpha", r"\beta"), ("p", "q")])


@group
def permutations_():
    n = R.randint(3, 6)
    s, t = rperm(n), rperm(n)
    a, b = namings()
    w = R.choice([cyc, two_line])
    defs = [f"{a}={w(s)}", f"{b}={w(t)}"]
    k = R.randrange(9)
    if k == 0:
        yield defs[:1], rf"\operatorname{{sgn}}({a})", sign(s)
        yield defs[:1], rf"\operatorname{{ord}}({a})", perm_order(s)
    elif k == 1:
        i = R.randrange(max(map(max, cycles(s))) + 1)
        yield defs[:1], rf"{a}({i + 1})", s[i] + 1
        yield defs, rf"({a}\circ {b})({i + 1})", s[t[i]] + 1
        yield defs, rf"{a}({b}({i + 1}))", s[t[i]] + 1
    elif k == 2:
        good, bad = compose(s, t), compose(t, s)
        yield defs, rf"{a}\circ {b}={w(good)}", tf(True)
        yield defs, rf"{a}\circ {b}={w(bad)}", tf(good == bad)
        yield defs, rf"{a}\circ {b}={b}\circ {a}", tf(good == bad)
        yield defs, rf"{a} {b}={b} {a}", tf(good == bad)
    elif k == 3:
        good = inverse(s)
        yield defs[:1], rf"{a}^{{-1}}={w(good)}", tf(True)
        yield defs[:1], rf"{a}^{{-1}}={a}", tf(good == s)
    elif k == 4:
        e = R.randint(2, 7)
        good, bad = power(s, e), power(s, e + 1)
        if good != tuple(range(n)):
            yield defs[:1], rf"{a}^{e}={w(good)}", "真"
        else:
            yield defs[:1], rf"{a}^{e}=e", "真"
            yield defs[:1], rf"{a}^{e}=\operatorname{{id}}", "真"
        if bad != tuple(range(n)):
            yield defs[:1], rf"{a}^{e}={w(bad)}", tf(good == bad)
    elif k == 5:
        x, y = cyc(s), cyc(t)
        good = compose(s, t)
        yield [], rf"{x}{y}={cyc(good)}", "真"
        o = compose(t, s)
        yield [], rf"{x}{y}={cyc(o)}", tf(o == good)
        yield [], rf"\operatorname{{sgn}}({x})", sign(s) if len(cycles(s)) == 1 else "無視"
        yield [], rf"\operatorname{{sgn}}\left({x}\right)={sign(s)}", "真"
        yield [], rf"\operatorname{{sgn}}\left({x}\right)={-sign(s)}", "偽"
        yield [], rf"\operatorname{{ord}}\left({x}\right)={perm_order(s)}", "真"
        yield [], rf"\operatorname{{ord}}\left({x}\right)={perm_order(s) + 1}", "偽"
    elif k == 6:
        good = compose(compose(s, t), inverse(s))
        yield defs, rf"{a}\circ {b}\circ {a}^{{-1}}={w(good)}", "真"
        o = compose(compose(inverse(s), t), s)
        yield defs, rf"{a}\circ {b}\circ {a}^{{-1}}={w(o)}", tf(o == good)
        yield defs, rf"\operatorname{{ord}}({a}{b})=\operatorname{{ord}}({b}{a})", "真"
    elif k == 7:
        v = sum(s[i] > s[j] for i, j in itertools.combinations(range(n), 2))
        yield defs[:1], rf"\left|\{{(i,j)\in\{{1,\ldots,{n}\}}^2\mid i<j,\ {a}(i)>{a}(j)\}}\right|", v
        yield defs[:1], rf"\prod_{{1\le i<j\le {n}}}\frac{{{a}(j)-{a}(i)}}{{j-i}}", sign(s)
        yield defs[:1], rf"\left|\{{i\in\{{1,\ldots,{n}\}}\mid {a}(i)=i\}}\right|", sum(s[i] == i for i in range(n))
    else:
        yield defs, rf"\operatorname{{sgn}}({a}\circ {b})=\operatorname{{sgn}}({a})\operatorname{{sgn}}({b})", "真"
        yield defs, rf"\operatorname{{sgn}}({a}\circ {b})=-\operatorname{{sgn}}({a})\operatorname{{sgn}}({b})", "偽"
        yield defs, rf"\operatorname{{sgn}}({a}\circ {b})", sign(s) * sign(t)


@group
def symmetric_counts():
    n = R.randint(2, 5)
    S = list(itertools.permutations(range(n)))
    k = R.randrange(8)
    e = tuple(range(n))
    count = lambda f: sum(map(bool, map(f, S)))
    if k == 0:
        m = R.randint(2, 5)
        yield [], rf"\left|\{{\sigma\in S_{n}\mid\sigma^{m}=e\}}\right|", count(lambda s: power(s, m) == e)
        yield [], rf"\left|\{{\sigma\in S_{n}\mid\operatorname{{ord}}(\sigma)={m}\}}\right|", count(lambda s: perm_order(s) == m)
    elif k == 1:
        yield [], rf"\left|\{{\sigma\in S_{n}\mid\forall i\in\{{1,\ldots,{n}\}},\ \sigma(i)\ne i\}}\right|", count(lambda s: all(s[i] != i for i in range(n)))
        i = R.randint(1, n)
        yield [], rf"\left|\{{\sigma\in S_{n}\mid\sigma({i})={i}\}}\right|", count(lambda s: s[i - 1] == i - 1)
    elif k == 2:
        yield [], rf"\left|A_{n}\right|", count(lambda s: sign(s) == 1) if n > 2 else "無視"  # A_2 は点・集合の番号と読む約束
        yield [], rf"\left|S_{n}\right|", len(S)
        yield [], rf"\left|\{{\sigma\in S_{n}\mid\operatorname{{sgn}}(\sigma)=-1\}}\right|", count(lambda s: sign(s) == -1)
    elif k == 3:
        yield [], rf"\sum_{{\sigma\in S_{n}}}\operatorname{{sgn}}(\sigma)", sum(map(sign, S))
        i, j = R.randint(1, n), R.randint(1, n)
        yield [], rf"\sum_{{\sigma\in S_{n}}}\sigma({i})\sigma({j})", sum((s[i - 1] + 1) * (s[j - 1] + 1) for s in S)
        yield [], rf"\sum_{{\sigma\in S_{n}}}\operatorname{{sgn}}(\sigma)\sigma({i})", sum(sign(s) * (s[i - 1] + 1) for s in S)
    elif k == 4:
        n = min(n, 4)
        S = list(itertools.permutations(range(n)))
        e = tuple(range(n))
        m = R.randint(2, 12)
        yield [], rf"\forall\sigma\in S_{n},\ \sigma^{{{m}}}=e", tf(all(power(s, m) == e for s in S))
        yield [], rf"\exists\sigma\in S_{n},\ \operatorname{{ord}}(\sigma)={m}", tf(any(perm_order(s) == m for s in S))
    elif k == 5:
        n = min(n, 4)
        yield [], rf"\forall\sigma,\tau\in S_{n},\ \sigma\circ\tau=\tau\circ\sigma", tf(n < 3)
        yield [], rf"\forall\sigma,\tau\in S_{n},\ \operatorname{{sgn}}(\sigma\circ\tau)=\operatorname{{sgn}}(\tau\circ\sigma)", "真"
        yield [], rf"\forall\sigma,\tau\in S_{n},\ (\sigma\circ\tau)^{{-1}}=\tau^{{-1}}\circ\sigma^{{-1}}", "真"
        yield [], rf"\forall\sigma,\tau\in S_{n},\ (\sigma\circ\tau)^{{-1}}=\sigma^{{-1}}\circ\tau^{{-1}}", tf(n < 3)
    elif k == 6:
        n = R.randint(3, 4)
        S = list(itertools.permutations(range(n)))
        t = rperm(n)
        yield [rf"\tau={cyc(t)}"], rf"\left|\{{\sigma\in S_{n}\mid\sigma\circ\tau=\tau\circ\sigma\}}\right|", sum(compose(s, t) == compose(t, s) for s in S) if max(map(max, cycles(t))) == n - 1 else "無視"
        yield [rf"\tau={two_line(t)}"], rf"\left|\{{\sigma\in S_{n}\mid\sigma\circ\tau=\tau\circ\sigma\}}\right|", sum(compose(s, t) == compose(t, s) for s in S)
        yield [rf"\tau={two_line(t)}"], rf"\left|\{{\sigma\circ\tau\circ\sigma^{{-1}}\mid\sigma\in S_{n}\}}\right|", len({compose(compose(s, t), inverse(s)) for s in S})
    else:
        yield [], rf"\frac1{{{n}!}}\sum_{{\sigma\in S_{n}}}\left|\{{i\in\{{1,\ldots,{n}\}}\mid\sigma(i)=i\}}\right|", 1
        yield [], rf"\max_{{\sigma\in S_{n}}}\operatorname{{ord}}(\sigma)", max(map(perm_order, S))


@group
def cyclic_groups():
    n = R.randint(4, 24)
    G = rf"G=\mathbb Z/{n}\mathbb Z"
    a = R.randint(1, n - 1)
    H = sorted({a * j % n for j in range(n)})
    k = R.randrange(9)
    if k == 0:
        yield [G], rf"\left|\langle {a}\rangle\right|", len(H)
        yield [G], rf"\operatorname{{ord}}({a})", len(H)
        yield [G], rf"\operatorname{{ord}}_G({a})", len(H)
    elif k == 1:
        yield [G, rf"H=\langle {a}\rangle"], "|H|", len(H)
        yield [G, rf"H=\langle {a}\rangle"], "[G:H]", n // len(H)
        yield [G, rf"H=\langle {a}\rangle"], r"\left|G/H\right|", n // len(H)
        bad = sorted({(a + 1) * j % n for j in range(n)})
        yield [G, rf"H=\langle {a}\rangle"], f"H={fin(H)}", "真"
        yield [G, rf"H=\langle {a}\rangle"], f"H={fin(bad)}", tf(bad == H)
    elif k == 2:
        S = sorted(set(H) ^ ({R.randint(1, n - 1)} if R.random() < 0.5 else set())) or [0]
        ok = 0 in S and all((x - y) % n in S for x in S for y in S)
        yield [G, f"H={fin(S)}"], r"H\le G", tf(ok)
        yield [G], rf"{fin(S)}\le G", tf(ok)
    elif k == 3:
        yield [G], rf"\left|\operatorname{{Sub}}(G)\right|", len(divisors(n))
        yield [G], rf"\left|\{{g\in G\mid\operatorname{{ord}}(g)={n}\}}\right|", phi(n)
        d = R.choice(divisors(n))
        yield [G], rf"\left|\{{g\in G\mid\operatorname{{ord}}(g)={d}\}}\right|", phi(d)
        yield [G], rf"\left|\{{g\in G\mid {d}g=0\}}\right|", d
    elif k == 4:
        c = R.randint(1, n - 1)
        co = sorted((c + h) % n for h in H)
        yield [G, rf"H=\langle {a}\rangle"], f"{c}+H={fin(co)}", "真"
        c2 = R.randint(0, n - 1)
        yield [G, rf"H=\langle {a}\rangle"], f"{c}+H={c2}+H", tf((c - c2) % n in H)
        yield [G, rf"H=\langle {a}\rangle"], rf"{c2}\in {c}+H", tf((c - c2) % n in H)
    elif k == 5:
        b = R.randint(1, n - 1)
        J = generated([a, b], lambda x, y: (x + y) % n, 0)
        yield [G], rf"\left|\langle {a},{b}\rangle\right|", len(J)
        d = math.gcd(a, b, n) % n
        yield [G], rf"\langle {a},{b}\rangle=\langle {d}\rangle", "真"
        K = {b * j % n for j in range(n)}
        yield [G], rf"\langle {a}\rangle=\langle {b}\rangle", tf(set(H) == K)
        yield [G], rf"\langle {a}\rangle\subseteq\langle {b}\rangle", tf(set(H) <= K)
        yield [G], rf"\left|\langle {a}\rangle\cap\langle {b}\rangle\right|", len(set(H) & K)
    elif k == 6:
        m = R.randint(2, 9)
        l = R.randint(2, 9)
        yield [], rf"\mathbb Z/{m}\mathbb Z\times\mathbb Z/{l}\mathbb Z\cong\mathbb Z/{m*l}\mathbb Z", tf(math.gcd(m, l) == 1)
        yield [], rf"\mathbb Z/{n}\mathbb Z\cong\mathbb Z/{m}\mathbb Z", tf(m == n)
        x, y = R.randint(0, m - 1), R.randint(0, l - 1)
        yield [rf"G=\mathbb Z/{m}\mathbb Z\times\mathbb Z/{l}\mathbb Z"], rf"\operatorname{{ord}}(({x},{y}))", math.lcm(m // math.gcd(x, m), l // math.gcd(y, l))
        yield [rf"G=\mathbb Z/{m}\mathbb Z\times\mathbb Z/{l}\mathbb Z"], rf"\left|\langle({x},{y})\rangle\right|", math.lcm(m // math.gcd(x, m), l // math.gcd(y, l))
    elif k == 7:
        yield [G], rf"\exists g\in G,\ \langle g\rangle=G", "真"
        yield [G], rf"\langle {a}\rangle=G", tf(len(H) == n)
        yield [G], rf"\forall g\in G,\ {len(H)}g=0", tf(len(H) == n)
    else:
        yield [G], rf"\left|\operatorname{{Aut}}(G)\right|", phi(n)
        yield [G], rf"G\ \text{{は巡回群}}", "真"


@group
def unit_groups():
    n = R.randint(3, 30)
    U = [x for x in range(1, n) if math.gcd(x, n) == 1]
    a = R.choice(U)
    G = rf"G=(\mathbb Z/{n}\mathbb Z)^\times"
    H = sorted({pow(a, j, n) for j in range(n)})
    k = R.randrange(5)
    if k == 0:
        yield [], rf"\left|(\mathbb Z/{n}\mathbb Z)^\times\right|", len(U)
        yield [G], "|G|", len(U)
        yield [G], rf"G={fin(U)}", "真"
        yield [G], rf"G={fin(U[:-1] + [n - 1 if n - 1 not in U else n])}", "偽"
    elif k == 1:
        yield [G], rf"\operatorname{{ord}}({a})", len(H)
        yield [G], rf"\left|\langle {a}\rangle\right|", len(H)
        yield [G], rf"\langle {a}\rangle={fin(H)}", "真"
        yield [G, rf"H=\langle {a}\rangle"], "[G:H]", len(U) // len(H)
    elif k == 2:
        c = any(len({pow(x, j, n) for j in range(n)}) == len(U) for x in U)
        yield [G], r"\exists g\in G,\ \langle g\rangle=G", tf(c)
        yield [G], rf"G\cong\mathbb Z/{len(U)}\mathbb Z", tf(c)
        yield [G], r"\forall g\in G,\ g^2=1", tf(all(x * x % n == 1 for x in U))
    elif k == 3:
        c, d = R.choice(U), R.choice(U)
        co = sorted(c * h % n for h in H)
        yield [G, rf"H=\langle {a}\rangle"], f"{c}H={fin(co)}", "真"
        yield [G, rf"H=\langle {a}\rangle"], f"{c}H={d}H", tf(c * pow(d, -1, n) % n in H)
    else:
        S = sorted(set(H) ^ ({R.choice(U)} if R.random() < 0.5 else set())) or [1]
        ok = 1 in S and all(x * pow(y, -1, n) % n in S for x in S for y in S)
        yield [G, f"H={fin(S)}"], r"H\le G", tf(ok)
        yield [G], rf"\left|\{{g\in G\mid g^2=1\}}\right|", sum(x * x % n == 1 for x in U)


@group
def homomorphisms():
    m, n = R.randint(3, 16), R.randint(3, 16)
    c = R.randint(1, 9)
    ok = c * m % n == 0
    x = R.choice(["x", "a", "t"])
    f = R.choice(["f", r"\varphi", "h"])
    defs = [rf"{f}:\mathbb Z/{m}\mathbb Z\to\mathbb Z/{n}\mathbb Z", f"{f}({x})={c if c > 1 else ''}{x}"]
    K = [a for a in range(m) if c * a % n == 0]
    I = sorted({c * a % n for a in range(m)})
    G = rf"G=\mathbb Z/{m}\mathbb Z"
    if ok:
        k = R.randrange(5)
        if k == 0:
            yield defs, rf"\left|\ker {f}\right|", len(K)
            yield defs, rf"\left|\operatorname{{im}} {f}\right|", len(I)
        elif k == 1:
            yield defs, rf"\ker {f}={fin(K)}", "真"
            w = sorted(set(K) ^ {R.randint(1, m - 1)})
            yield defs, rf"\ker {f}={fin(w)}", "偽"
            yield defs, rf"\operatorname{{im}} {f}={fin(I)}", "真"
        elif k == 2:
            yield defs, rf"\left|\ker {f}\right|\cdot\left|\operatorname{{im}} {f}\right|={m}", "真"
            yield defs, rf"\left|\ker {f}\right|\cdot\left|\operatorname{{im}} {f}\right|={m + 1}", "偽"
            yield defs, rf"\ker {f}=\{{0\}}", tf(K == [0])
        elif k == 3:
            yield defs, rf"\forall a,b\in\mathbb Z/{m}\mathbb Z,\ {f}(a+b)={f}(a)+{f}(b)", "真"
            yield defs, rf"(\mathbb Z/{m}\mathbb Z)/\ker {f}\cong\operatorname{{im}} {f}", "真"
            yield defs, rf"\operatorname{{im}} {f}\cong\mathbb Z/{len(I)}\mathbb Z", "真"
            yield defs, rf"\operatorname{{im}} {f}\cong\mathbb Z/{len(I) + 1}\mathbb Z", "偽"
        else:
            yield defs, rf"\left|{f}^{{-1}}(\{{0\}})\right|", len(K)
            t = R.randint(0, n - 1)
            yield defs, rf"\exists a\in\mathbb Z/{m}\mathbb Z,\ {f}(a)={t}", tf(t in I)
    else:
        n2 = R.randint(5, 14)
        e = R.randint(2, 5)
        U = [a for a in range(1, n2) if math.gcd(a, n2) == 1]
        d2 = [rf"G=(\mathbb Z/{n2}\mathbb Z)^\times", f"{f}:G\\to G", f"{f}({x})={x}^{e}"]
        K2 = [a for a in U if pow(a, e, n2) == 1]
        yield d2, rf"\left|\ker {f}\right|", len(K2)
        yield d2, rf"\ker {f}={fin(K2)}", "真"
        yield d2, rf"\left|\operatorname{{im}} {f}\right|", len(U) // len(K2)
        yield d2, rf"\forall a,b\in G,\ {f}(ab)={f}(a){f}(b)", "真"


# ---- 小さい非可換群 ----
def small(name, n):
    """元（置換の組）・位数・単位元"""
    if name == "S":
        E = list(itertools.permutations(range(n)))
    elif name == "A":
        E = [s for s in itertools.permutations(range(n)) if sign(s) == 1]
    elif name == "D":
        r = tuple((i + 1) % n for i in range(n))
        s = tuple(-i % n for i in range(n))
        E = list(generated([r, s], compose, tuple(range(n))))
    else:
        i = (2, 3, 1, 0, 6, 7, 5, 4)  # 1,-1,i,-i,j,-j,k,-k の左からの積
        j = (4, 5, 7, 6, 1, 0, 2, 3)
        E = list(generated([i, j], compose, tuple(range(8))))
    return E


@group
def nonabelian():
    name, n = R.choice([("S", 3), ("S", 4), ("A", 4), ("D", 4), ("D", 5), ("D", 6), ("D", 3), ("Q", 8)])
    E = small(name, n)
    tex = f"{name}_{n}"
    G = [f"G={tex}"]
    com = lambda a, b: compose(a, b) == compose(b, a)
    Z = [z for z in E if all(com(z, g) for g in E)]
    classes = {frozenset(compose(compose(g, x), inverse(g)) for g in E) for x in E}
    e = tuple(range(len(E[0])))
    der = generated([compose(compose(a, b), compose(inverse(a), inverse(b))) for a in E for b in E], compose, e)
    k = R.randrange(8)
    if k == 0:
        yield G, "|G|", len(E)
        yield G, r"\left|Z(G)\right|", len(Z)
        yield G, r"Z(G)=\{e\}", tf(len(Z) == 1)
    elif k == 1:
        yield G, r"\left|[G,G]\right|", len(der)
        yield G, r"\left|G/[G,G]\right|", len(E) // len(der)
    elif k == 2:
        yield G, r"\left|\{\{gxg^{-1}\mid g\in G\}\mid x\in G\}\right|", len(classes)
        yield G, r"\left|\{(a,b)\in G^2\mid ab=ba\}\right|", sum(com(a, b) for a in E for b in E)
    elif k == 3:
        o = R.randint(2, 4)
        yield G, rf"\left|\{{g\in G\mid\operatorname{{ord}}(g)={o}\}}\right|", sum(order_of(g, e) == o for g in E)
        yield G, rf"\left|\{{g\in G\mid g^{o}=e\}}\right|", sum(power(g, o) == e for g in E)
    elif k == 4:
        yield G, r"\forall a,b\in G,\ ab=ba", "偽"
        m = R.choice([2, 3, 4, 6, 12])
        yield G, rf"\forall g\in G,\ g^{{{m}}}=e", tf(all(power(g, m) == e for g in E))
        yield G, rf"\exists g\in G,\ \operatorname{{ord}}(g)={m}", tf(any(order_of(g, e) == m for g in E))
    elif k == 5:
        yield G, r"\left|\operatorname{Sub}(G)\right|", len(subgroups(E, e))
    elif name in "SA":
        x = R.choice([g for g in E if g != e])
        cl = {compose(compose(g, x), inverse(g)) for g in E}
        if max(map(max, cycles(x))) < n:
            yield G, rf"\left|\{{g{cyc(x)}g^{{-1}}\mid g\in G\}}\right|", len(cl)
            yield G, rf"\left|C_G({cyc(x)})\right|" if len(cycles(x)) == 1 else rf"\left|C_G\left({cyc(x)}\right)\right|", len(E) // len(cl)
            H = generated([x], compose, e)
            normal = all(compose(compose(g, h), inverse(g)) in H for g in E for h in H)
            yield G + [rf"H=\langle{cyc(x)}\rangle"], r"H\trianglelefteq G", tf(normal)
            yield G + [rf"H=\langle{cyc(x)}\rangle"], "[G:H]", len(E) // len(H)
            y = R.choice([g for g in E if g != e])
            J = generated([x, y], compose, e)
            yield G, rf"\left|\langle{cyc(x)},{cyc(y)}\rangle\right|", len(J)
            yield G + [rf"H=\langle{cyc(x)}\rangle"], r"\left|N_G(H)\right|", sum({compose(compose(g, h), inverse(g)) for h in H} == H for g in E)
            yield G + [rf"H=\langle{cyc(x)}\rangle"], rf"{cyc(y)}H=H{cyc(y)}", tf({compose(y, h) for h in H} == {compose(h, y) for h in H})
    else:
        a, b = R.choice([("S_3", "D_3"), ("D_4", "Q_8"), ("A_4", "D_6"), ("D_3", r"\mathbb Z/6\mathbb Z"), ("S_4", r"A_4\times\mathbb Z/2\mathbb Z"), ("D_6", r"S_3\times\mathbb Z/2\mathbb Z")])
        yield [], rf"{a}\cong {b}", tf((a, b) in (("S_3", "D_3"), ("D_6", r"S_3\times\mathbb Z/2\mathbb Z")))


def order_of(g, e):
    k, x = 1, g
    while x != e:
        x, k = compose(x, g), k + 1
    return k


def subgroups(E, e):
    found = {frozenset([e])}
    new = list(found)
    while new:
        H = new.pop()
        for g in E:
            if g not in H:
                J = frozenset(generated(list(H) + [g], compose, e))
                if J not in found:
                    found.add(J)
                    new.append(J)
    return found


@group
def s3_cosets():
    S = list(itertools.permutations(range(3)))
    x = R.choice([(1, 0, 2), (0, 2, 1), (2, 1, 0), (1, 2, 0)])
    H = generated([x], compose, (0, 1, 2))
    defs = ["G=S_3", rf"H=\langle{cyc(x)}\rangle"]
    g, h = rperm(3), rperm(3)
    A, B = {compose(g, y) for y in H}, {compose(y, g) for y in H}
    C = {compose(h, y) for y in H}
    yield defs, rf"{cyc(g)}H=H{cyc(g)}", tf(A == B)
    yield defs, rf"{cyc(g)}H={cyc(h)}H", tf(A == C)
    yield defs, rf"{cyc(h)}\in {cyc(g)}H", tf(h in A)
    yield defs, rf"{cyc(h)}\in H{cyc(g)}", tf(h in B)
    yield defs, rf"\forall g\in G,\ gH=Hg", tf(len(H) == 3)
    yield defs, rf"\left|\{{gH\mid g\in G\}}\right|", 6 // len(H)


@group
def actions_and_matrix_groups():
    p = R.choice([2, 3, 5, 7])
    k = R.randrange(4)
    gl = (p * p - 1) * (p * p - p)
    if k == 0:
        yield [], rf"\left|GL_2(\mathbb F_{p})\right|", gl
        yield [], rf"\left|SL_2(\mathbb F_{p})\right|", gl // (p - 1)
    elif k == 1:
        q = R.choice([2, 3])
        d = R.randint(0, q - 1)
        c = sum((a * dd - b * c - d) % q == 0 for a, b, c, dd in itertools.product(range(q), repeat=4))
        yield [], rf"\left|\{{(a,b,c,d)\in\mathbb F_{q}^4\mid ad-bc={d}\}}\right|", c
    elif k == 2:
        n = R.randint(3, 6)
        c = R.randint(2, 3)
        total = sum(c ** math.gcd(j, n) for j in range(1, n + 1))
        yield [], rf"\frac1{{{n}}}\sum_{{k=1}}^{{{n}}}{c}^{{\gcd(k,{n})}}", total // n
    else:
        n = R.randint(3, 5)
        yield [], rf"\left|S_{n}/A_{n}\right|", 2
        yield [], rf"[S_{n}:A_{n}]", 2
        yield [], rf"A_{n}\trianglelefteq S_{n}", "真"
        yield [], rf"\left|D_{{{n}}}\right|", 2 * n
