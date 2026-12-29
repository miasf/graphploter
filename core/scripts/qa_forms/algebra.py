"""微分形式とクリフォード代数の、素直な計算（番号の組を全部並べ、入れ替えの数で符号を決める）。エンジンの式とは別の作り"""
import itertools

import sympy as sp


def sign(m):
    return (-1) ** sum(m[a] > m[b] for a in range(len(m)) for b in range(a + 1, len(m)))


class Form:
    """座標 vs の上の k 次の形式。c は 番号の増える組 → 係数"""

    def __init__(self, vs, c, k=None):
        self.vs = tuple(vs)
        self.k = k if k is not None else len(next(iter(c))) if c else 0
        self.c = {i: e for i, e in ((i, sp.expand(sp.sympify(e))) for i, e in c.items()) if e != 0}

    def zero(self):
        return all(sp.simplify(e) == 0 for e in self.c.values())

    def d(self):
        out = {}
        for i, e in self.c.items():
            for j, w in enumerate(self.vs):
                if j not in i:
                    m = (j,) + i
                    key = tuple(sorted(m))
                    out[key] = out.get(key, 0) + sign(m) * sp.diff(e, w)
        return Form(self.vs, out, self.k + 1)

    def inside(self, X):
        """先頭の場所に X を入れる"""
        out = {}
        for i, e in self.c.items():
            for a, j in enumerate(i):
                key = i[:a] + i[a + 1:]
                out[key] = out.get(key, 0) + (-1) ** a * X[j] * e
        return Form(self.vs, out, self.k - 1)

    def lie(self, X):
        """流れに沿った微分を、成分の公式（X^j ∂_j ω_I と、∂_i X^j の置き換え）から直接。カルタンの公式は使わない"""
        out = {}
        for i, e in self.c.items():
            out[i] = out.get(i, 0) + sum(X[j] * sp.diff(e, w) for j, w in enumerate(self.vs))
            for a, j in enumerate(i):
                for b, w in enumerate(self.vs):
                    m = i[:a] + (b,) + i[a + 1:]
                    if len(set(m)) == len(m):
                        key = tuple(sorted(m))
                        out[key] = out.get(key, 0) + sign(m) * e * sp.diff(X[j], w)
        return Form(self.vs, out, self.k)

    def pull(self, vs, M):
        """x_i = M_i(vs) での引き戻し（小行列式で）"""
        J = sp.Matrix(M).jacobian(list(vs))
        out = {}
        for i, e in self.c.items():
            g = e.subs(dict(zip(self.vs, M)), simultaneous=True)
            for m in itertools.combinations(range(len(vs)), self.k):
                out[m] = out.get(m, 0) + g * J[list(i), list(m)].det()
        return Form(vs, {i: sp.simplify(e) for i, e in out.items()}, self.k)

    def star(self):
        n = len(self.vs)
        out = {}
        for i, e in self.c.items():
            rest = tuple(j for j in range(n) if j not in i)
            out[rest] = sign(i + rest) * e
        return Form(self.vs, out, n - self.k)

    def inner(self, other):
        return sp.expand(sum((e * other.c.get(i, 0) for i, e in self.c.items()), sp.Integer(0)))

    def at(self, p, ws):
        s = dict(zip(self.vs, p))
        return sp.simplify(sum((e.subs(s) * sp.Matrix(self.k, self.k, lambda a, b: ws[b][i[a]]).det() for i, e in self.c.items()), sp.Integer(0)))

    def latex(self, L):
        out = ""
        for i in sorted(self.c):
            e = self.c[i]
            base = r"\wedge ".join("d" + L(self.vs[j]) for j in i)
            if not i:
                return L(e)
            many = isinstance(e, sp.Add)
            neg = not many and e.could_extract_minus_sign()
            m = L(-e if neg else e)
            m = "" if m == "1" else rf"({m})\," if many else m + r"\,"
            out += ("-" if neg else "+" if out else "") + m + base
        return out or "0"


def wedge(a, b):
    out = {}
    for (i, p), (j, q) in itertools.product(a.c.items(), b.c.items()):
        if not set(i) & set(j):
            key = tuple(sorted(i + j))
            out[key] = out.get(key, 0) + sign(i + j) * p * q
    return Form(a.vs, out, a.k + b.k)


class Clifford:
    """e_i^2 = sg[i-1]、違う番号は反交換"""

    def __init__(self, sg):
        self.sg = sg

    def blades(self, i, j):
        w, s = list(i + j), 1
        # 隣どうしを入れ替えて並べ（1 回ごとに符号）、同じ番号が並んだら消す
        k = 0
        while k + 1 < len(w):
            if w[k] == w[k + 1]:
                s *= self.sg[w[k] - 1]
                del w[k:k + 2]
                k = 0
            elif w[k] > w[k + 1]:
                w[k], w[k + 1] = w[k + 1], w[k]
                s = -s
                k = 0
            else:
                k += 1
        return tuple(w), s

    def mul(self, a, b):
        out = {}
        for (i, p), (j, q) in itertools.product(a.items(), b.items()):
            w, s = self.blades(i, j)
            out[w] = out.get(w, 0) + s * p * q
        return {k: c for k, c in out.items() if c}

    def latex(self, c):
        out = ""
        for i in sorted(c, key=lambda k: (len(k), k)):
            k = c[i]
            m = "" if abs(k) == 1 and i else str(abs(k))
            out += ("-" if k < 0 else "+" if out else "") + m + "".join(f"e_{j}" for j in i)
        return out or "0"
