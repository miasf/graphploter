#!/usr/bin/env python3
r"""積分・極限・級数・微分方程式の行を決まりから大量に作り、mpmath で別に出した答えと、エンジンの答えを突き合わせる。

    pip install mpmath
    cd core && cargo build --profile fasttest --example answer_probe
    python3 scripts/check_calculus.py [--seed 5] [--only 積分,極限] [--out 結果.tsv] [--rows]

- 式は Python の文で 1 回だけ書き、エンジンの文と mpmath の関数の両方をそれから作る
- 値・発散・真偽・原始関数（LaTeX を読んで微分して戻す）・微分方程式の解（代入して確かめる）を見る
- 正しい主張には、数を少しずらした間違った主張を必ず添える
- 乱数の種は固定。`--rows` は行と答えの一覧だけを出す
"""
import argparse, ast, hashlib, multiprocessing, os, pickle, queue, random, re, select, subprocess, threading
import mpmath as mp

mp.mp.dps = 30
HERE = os.path.dirname(os.path.abspath(__file__))
PROBE = os.environ.get("ANSWER_PROBE") or os.path.join(HERE, "..", "target", "fasttest", "examples", "answer_probe")
inf = mp.inf

# ---------------------------------------------------------------- 式

def cbrt(x):
    return mp.sign(x) * abs(x) ** (mp.mpf(1) / 3)

ENV = {
    "sin": mp.sin, "cos": mp.cos, "tan": mp.tan, "exp": mp.exp, "ln": mp.log, "sqrt": mp.sqrt, "abs": abs, "floor": mp.floor,
    "ceil": mp.ceil, "arctan": mp.atan, "arcsin": mp.asin, "arccos": mp.acos, "sinh": mp.sinh, "cosh": mp.cosh, "tanh": mp.tanh, "pi": mp.pi, "e": mp.e,
    "sgn": mp.sign, "max": max, "min": min, "fact": mp.factorial, "binom": mp.binomial, "cbrt": cbrt,
    "case": lambda c, a, b: a if c else b,
}
CMP = {ast.Lt: "<", ast.LtE: "<=", ast.Gt: ">", ast.GtE: ">="}


def text(src):
    """Python の式 → エンジンの文"""
    def go(n):
        if isinstance(n, ast.Expression):
            return go(n.body)
        if isinstance(n, ast.Constant):
            return str(n.value)
        if isinstance(n, ast.Name):
            return n.id
        if isinstance(n, ast.UnaryOp):
            return f"-{wrap(n.operand)}"
        if isinstance(n, ast.BinOp):
            a, b = n.left, n.right
            if isinstance(n.op, ast.Add):
                return f"{go(a)}+{wrap(b) if isinstance(b, ast.UnaryOp) else go(b)}"
            if isinstance(n.op, ast.Sub):
                return f"{go(a)}-{wrap(b)}"
            if isinstance(n.op, ast.Mult):
                return f"{wrap(a)}*{wrap(b)}"
            if isinstance(n.op, ast.Div):
                return f"(({go(a)})/({go(b)}))"
            if isinstance(n.op, ast.Pow):
                return f"{wrap(a, True)}^({go(b)})"
        if isinstance(n, ast.Compare):
            return f"{go(n.left)}{CMP[type(n.ops[0])]}{go(n.comparators[0])}"
        if isinstance(n, ast.Call):
            f, args = n.func.id, n.args
            if f == "exp":
                return f"e^({go(args[0])})"
            if f == "case":
                return f"@cases({go(args[1])},{go(args[0])};{go(args[2])})"
            if f == "fact":
                return f"({go(args[0])})!"
            if f == "cbrt":
                return f"surd({go(args[0])},3)"
            f = {"sgn": "sign", "binom": "nCr"}.get(f, f)
            return f"{f}({','.join(go(a) for a in args)})"
        raise ValueError(ast.dump(n))

    def wrap(n, power=False):
        s = go(n)
        if isinstance(n, (ast.UnaryOp,)) or (isinstance(n, ast.BinOp) and (power or isinstance(n.op, (ast.Add, ast.Sub)))):
            return f"({s})"
        if power and isinstance(n, ast.Call):
            return f"({s})"
        return s

    return go(ast.parse(src, mode="eval"))


def fn(src, *names):
    # 整数は mpf にして、2 進の丸めが混ざらないようにする
    class Lift(ast.NodeTransformer):
        def visit_Constant(self, n):
            return ast.copy_location(ast.Call(ast.Name("mpf", ast.Load()), [ast.Constant(str(n.value))], []), n)
    t = ast.fix_missing_locations(Lift().visit(ast.parse(src, mode="eval")))
    code = compile(t, src, "eval")
    env = dict(ENV, mpf=mp.mpf)
    return lambda *v: eval(code, env, dict(zip(names, v)))


# ---------------------------------------------------------------- LaTeX を読む（答えを確かめるため。エンジンとは別の読み手）

TOKEN = re.compile(r"\s+|\\left|\\right|\\[a-zA-Z]+|\\[,;:! ]|\d+\.\d+|\d+|.", re.S)
FUNCS = {
    "\\sin": mp.sin, "\\cos": mp.cos, "\\tan": mp.tan, "\\sinh": mp.sinh, "\\cosh": mp.cosh, "\\tanh": mp.tanh, "\\exp": mp.exp,
    "\\arctan": mp.atan, "\\arcsin": mp.asin, "\\arccos": mp.acos, "\\cot": mp.cot, "\\sec": mp.sec, "\\csc": mp.csc, "\\Gamma": mp.gamma, "\\zeta": mp.zeta,
}
NAMED = {
    "erf": mp.erf, "erfc": mp.erfc, "erfi": mp.erfi, "Si": mp.si, "Ci": mp.ci, "Ei": mp.ei, "li": mp.li, "arsinh": mp.asinh, "arcosh": mp.acosh, "artanh": mp.atanh,
    "sinh": mp.sinh, "cosh": mp.cosh, "tanh": mp.tanh, "sgn": mp.sign, "S": lambda x: mp.fresnels(x), "C": lambda x: mp.fresnelc(x),
}


class Unreadable(Exception):
    pass


class Tex:
    def __init__(self, s, names):
        s = re.sub(r"\\(mathrm|text)\{([a-zA-Z])\}", r"\2", s)
        s = re.sub(r"\\operatorname\{(\w+)\}", r"\\op@\1 ", s)
        raw = re.findall(r"\\op@\w+|" + TOKEN.pattern, s, re.S)
        self.t = [x for x in raw if x.strip() and x not in ("\\left", "\\right", "\\,", "\\;", "\\:", "\\!", "\\ ")]
        self.i, self.names, self.bars = 0, names, 0

    def peek(self):
        return self.t[self.i] if self.i < len(self.t) else ""

    def next(self):
        self.i += 1
        return self.t[self.i - 1] if self.i <= len(self.t) else ""

    def want(self, x):
        if self.next() != x:
            raise Unreadable(f"{x} が無い: {''.join(self.t)}")

    def all(self):
        v = self.sum()
        if self.peek():
            raise Unreadable(f"余り {self.t[self.i:]}")
        return v

    def sum(self):
        sign = 1
        if self.peek() in "+-" and self.peek():
            sign = -1 if self.next() == "-" else 1
        v = self.prod()
        f = (lambda e, v=v: -v(e)) if sign < 0 else v
        while self.peek() in ("+", "-"):
            op, w = self.next(), self.prod()
            f = (lambda e, a=f, b=w: a(e) + b(e)) if op == "+" else (lambda e, a=f, b=w: a(e) - b(e))
        return f

    def starts(self):
        p = self.peek()
        if p == "|":
            return not self.bars
        return bool(p) and p not in ("+", "-", ")", "}", "]", "=", ",", "&", "\\\\", "\\rfloor", "\\rceil", "\\quad", "<", ">", "\\le", "\\ge")

    def prod(self, arg=False):
        v = self.power()
        while True:
            p = self.peek()
            if p in ("\\cdot", "\\times"):
                self.next()
            elif p == "/":
                self.next()
                w = self.power()
                v = lambda e, a=v, b=w: a(e) / b(e)
                continue
            elif not self.starts() or (arg and (p in FUNCS or p in ("\\ln", "\\log", "\\sqrt", "(", "|", "e") or p.startswith("\\op@"))):
                return v
            w = self.power()
            v = lambda e, a=v, b=w: a(e) * b(e)

    def power(self):
        v, odd = self.atom(), None
        while self.peek() in ("^", "!"):
            if self.next() == "!":
                v = lambda e, a=v: mp.factorial(a(e))
                continue
            w = self.group()
            v = lambda e, a=v, b=w: a(e) ** b(e)
        return v

    def group(self):
        if self.peek() == "{":
            self.next()
            bars, self.bars = self.bars, 0
            v = self.sum()
            self.bars = bars
            self.want("}")
            return v
        return self.atom()

    def atom(self):
        p = self.next()
        if re.fullmatch(r"\d+(\.\d+)?", p):
            v = mp.mpf(p)
            return lambda e: v
        if p in ("(", "["):
            bars, self.bars = self.bars, 0
            v = self.sum()
            self.bars = bars
            self.want(")" if p == "(" else "]")
            return v
        if p == "{":
            self.i -= 1
            return self.group()
        if p == "|":
            self.bars += 1
            v = self.sum()
            self.bars -= 1
            self.want("|")
            return lambda e: abs(v(e))
        if p in ("\\lfloor", "\\lceil"):
            v = self.sum()
            self.next()
            f = mp.floor if p == "\\lfloor" else mp.ceil
            return lambda e: f(v(e))
        if p in ("\\frac", "\\dfrac", "\\tfrac"):
            a, b = self.group(), self.group()
            return lambda e: a(e) / b(e)
        if p == "\\sqrt":
            n = None
            if self.peek() == "[":
                self.next()
                n = self.sum()
                self.want("]")
            v = self.group()
            if n is None:
                return lambda e: mp.sqrt(v(e))
            def root(e):
                x, k = v(e), n(e)
                return -((-x) ** (1 / k)) if mp.im(x) == 0 and mp.re(x) < 0 and int(k) % 2 == 1 else x ** (1 / k)
            return root
        if p == "\\pi":
            return lambda e: mp.pi
        if p == "\\gamma" and "\\gamma" not in self.names:
            return lambda e: mp.euler
        if p == "\\infty":
            return lambda e: inf
        if p == "e" and "e" not in self.names:
            return lambda e: mp.e
        if p == "i" and "i" not in self.names:
            return lambda e: mp.mpc(0, 1)
        if p in FUNCS or p in ("\\ln", "\\log") or p.startswith("\\op@"):
            f = FUNCS.get(p) or (NAMED.get(p[4:]) if p.startswith("\\op@") else (mp.log if p == "\\ln" else mp.log10))
            if f is None:
                raise Unreadable(p)
            k = None
            if self.peek() == "^":
                self.next()
                k = self.group()
            if self.peek() in ("(", "|", "{"):
                a = self.atom()
                if self.peek() == "^":
                    self.next()
                    w = self.group()
                    b = a
                    a = lambda e: b(e) ** w(e)
            else:
                a = self.prod(arg=True)
            return (lambda e: f(a(e))) if k is None else (lambda e: f(a(e)) ** k(e))
        if self.peek() == "_":
            self.next()
            q = self.next()
            if q == "{":
                q = self.next()
                self.want("}")
            p = f"{p}_{q}"
        if p in self.names:
            return lambda e: e[p]
        raise Unreadable(f"{p} in {''.join(self.t)}")


def tex(s, names=()):
    v = Tex(s, set(names)).all()
    return v


# ---------------------------------------------------------------- 行を作る

class Rows:
    def __init__(self, seed):
        self.seed, self.list, self.seen = seed, [], set()

    def add(self, kind, row, want, **more):
        if row not in self.seen:
            self.seen.add(row)
            if want[0] == "値":
                want = ("値", mp.mpf(want[1]))  # π などの定数のままでは、別のプロセスに渡せない
            self.list.append(dict(kind=kind, row=row, want=want, **more))

    def value(self, kind, row, v, claims=True, rng=None):
        """値の行と、正しい・少し違う主張の対（closed は答えの式）"""
        self.add(kind, row, ("値", v))

    def claim(self, kind, a, b, truth):
        self.add(kind, f"{a}={b}", ("真偽", truth))


def cuts(f, a, b, n=400):
    """折れ目・跳びの候補: 細かい刻みで 2 階の差が目立つ所でなく、区切りを呼び出し側が渡す。ここは等分"""
    return [a + (b - a) * mp.mpf(k) / n for k in range(n + 1)]


def quad(f, pts):
    v = mp.quad(f, pts)
    with mp.workdps(40):
        w = mp.quad(f, pts, maxdegree=9)
    if abs(v - w) > 1e-12 * (1 + abs(w)):
        raise ArithmeticError("積分の答えが決まらない")
    return w


def ints(kind, src, a, b, var="x"):
    return f"@int({var},{a},{b})({text(src)})"


def q(rng, lo=-5, hi=5, zero=False):
    while True:
        v = rng.randint(lo, hi)
        if v or zero:
            return v


def frac(rng, lo, hi, dens=(1, 2, 3, 4)):
    d = rng.choice(dens)
    n = rng.randint(lo * d, hi * d)
    return n, d


def smooth(rng, x="x", depth=2):
    """どこでも滑らかで有界な道の、合成した初等関数"""
    a, b = q(rng, 1, 4), q(rng, -3, 3)
    lin = f"({a}*{x}+{b})"
    leaf = [f"sin({lin})", f"cos({lin})", f"exp(-{x}*{x}/{a})", f"1/({x}**2+{a})", f"arctan({lin})", f"tanh({x})", f"sqrt({x}**2+{a})", f"ln({x}**2+{a})", f"({x}**2-{a}*{x}+{b})", f"exp({x}/{a})"]
    if depth == 0:
        return rng.choice(leaf)
    f, g = smooth(rng, x, depth - 1), smooth(rng, x, 0)
    return rng.choice([f"{f}*{g}", f"{f}+{a}*{g}", f"{f}-{g}", f"sin({f})", f"exp(-({f})**2)", f"({f})/(2+cos({lin}))", f"arctan({f})", f"({f})**2"])


def definite(R, rng, n):
    for _ in range(n):
        src = smooth(rng)
        a = rng.randint(-3, 2)
        b = a + rng.randint(1, 4)
        f = fn(src, "x")
        try:
            v = quad(f, [a + mp.mpf(b - a) * k / 8 for k in range(9)])
        except ArithmeticError:
            continue
        R.add("定積分・滑らか", ints("", src, a, b), ("値", v))
        if rng.random() < 0.2:
            R.add("定積分・滑らか", ints("", src, b, a), ("値", -v))


def bumpy(R, rng, n):
    """絶対値・床・場合分け・max・sgn・余り。折れ目は全部の候補の点で区切る"""
    for _ in range(n):
        a = rng.randint(-4, 1)
        b = a + rng.randint(1, 5)
        k, c, m = rng.randint(1, 4), rng.randint(-3, 3), rng.randint(1, 3)
        g = rng.choice(["x", "x**2", "cos(x)", "exp(x/2)", "(x+1)", "sin(2*x)", "1/(x**2+1)"])
        form = rng.randrange(13)
        pts = set()
        def grid(d, off=0):
            for j in range(-400, 400):
                p = (mp.mpf(j) - off) / d
                if a < p < b:
                    pts.add(p)
        def zeros(h):
            hh = fn(h, "x")
            xs = cuts(hh, mp.mpf(a), mp.mpf(b), 997)
            for u, w in zip(xs, xs[1:]):
                if hh(u) == 0:
                    pts.add(u)
                elif hh(u) * hh(w) < 0:
                    pts.add(mp.findroot(hh, (u, w), solver="anderson"))
        if form == 0:
            src = f"abs({k}*x-{c})*{g}"; zeros(f"{k}*x-{c}")
        elif form == 1:
            src = f"abs(x**2-{k})+{c}*{g}"; zeros(f"x**2-{k}")
        elif form == 2:
            src = f"floor({k}*x)*{g}"; grid(k)
        elif form == 3:
            src = f"abs(sin({k}*x))*{g}"; zeros(f"sin({k}*x)")
        elif form == 4:
            src = f"case(x<{c},{g},{k}*x+{m})"; pts.add(mp.mpf(c)) if a < c < b else None
        elif form == 5:
            src = f"max({g},{k}/{m+1}-x)"; zeros(f"{g}-({k}/{m+1}-x)")
        elif form == 6:
            src = f"(x-floor(x))**{k}*{g}"; grid(1)
        elif form == 7:
            src = f"sgn({k}*x-{c})*{g}"; zeros(f"{k}*x-{c}")
        elif form == 8:
            src = f"abs(abs(x)-{k})*{g}"; zeros(f"abs(x)-{k}"); pts.add(mp.mpf(0)) if a < 0 < b else None
        elif form == 9:
            src = f"floor(x/{k})+x*floor(x+1/{m+1})"; grid(1, mp.mpf(1) / (m + 1)); grid(mp.mpf(1) / k)
        elif form == 10:
            src = f"(-1)**floor({k}*x)*{g}"; grid(k)
        elif form == 11:
            src = f"min(abs(x-{c}),{k})*{g}"; [pts.add(mp.mpf(p)) for p in (c, c - k, c + k) if a < p < b]
        else:
            src = f"floor(x**2)*{g}"; [pts.add(s * mp.sqrt(j)) for j in range(0, 40) for s in (1, -1) if a < s * mp.sqrt(j) < b]
        f = fn(src, "x")
        p = [mp.mpf(a)] + sorted(pts) + [mp.mpf(b)]
        try:
            v = sum(quad(f, [u, (u + w) / 2, w]) for u, w in zip(p, p[1:]) if w - u > 1e-20)
        except ArithmeticError:
            continue
        R.add("定積分・区分", ints("", src, a, b), ("値", v))
        d = rng.choice([1, -1]) * mp.mpf(rng.randint(1, 9)) / 100
        s = mp.nstr(v + d, 6)
        if rng.random() < 0.25:
            R.add("定積分・区分の主張", f"{ints('', src, a, b)}={mp.nstr(v + d, 8)}", ("真偽", False))


def rational(R, rng, n):
    for _ in range(n):
        r1, r2 = rng.randint(-4, 4), rng.randint(-4, 4)
        k = rng.randint(1, 5)
        num = rng.choice(["1", "x", f"(x+{k})", f"(x**2-{k})", f"(2*x-{k})"])
        a = rng.randint(-5, 3)
        b = a + rng.randint(1, 4)
        form = rng.randrange(4)
        if form == 0:
            src, poles = f"{num}/((x-({r1}))*(x**2+{k}))", {r1: 1}
        elif form == 1:
            src, poles = f"{num}/((x-({r1}))**2)", {r1: 2}
        elif form == 2 and r1 != r2:
            src, poles = f"{num}/((x-({r1}))*(x-({r2})))", {r1: 1, r2: 1}
        else:
            src, poles = f"{num}/(x**2+{k})**2", {}
        src = src.replace("x-(0)", "x")
        f, nf = fn(src, "x"), fn(num, "x")
        inside = [p for p in poles if a <= p <= b and nf(mp.mpf(p)) != 0]
        row = ints("", src, a, b)
        # 分子が同じ点で 0 になる極（約せる）は、答えを決めるのが別の話なので飛ばす
        if any(nf(mp.mpf(p)) == 0 for p in poles):
            continue
        if not inside:
            v = quad(f, [a, (mp.mpf(a) + b) / 2, b])
            R.add("定積分・有理", row, ("値", v))
            continue
        signs = set()
        for p in inside:
            for s in (1, -1):
                at = p + s * mp.mpf(10) ** -9
                if a < at < b:
                    signs.add(int(mp.sign(f(at))))
        R.add("定積分・有理（発散）", row, ("発散", signs.pop() if len(signs) == 1 else 0))


def improper(R, rng, n):
    for _ in range(n):
        form = rng.randrange(16)
        p, d = frac(rng, 0, 3, (2, 3, 4, 5))
        e = mp.mpf(p) / d
        es = f"{p}/{d}"
        k, m, a = rng.randint(1, 5), rng.randint(1, 4), rng.randint(1, 4)
        K = "広義積分"
        if p == 0:
            continue
        if form == 0:  # ∫_0^1 x^-p
            R.add(K, ints("", f"{k}*x**(-{es})", 0, a), ("値", k * mp.mpf(a) ** (1 - e) / (1 - e)) if e < 1 else ("発散", 1))
        elif form == 1:  # ∫_a^∞ x^-p
            R.add(K, ints("", f"-{k}*x**(-{es})", a, "∞"), ("値", -k * mp.mpf(a) ** (1 - e) / (e - 1)) if e > 1 else ("発散", -1))
        elif form == 2:  # x^p ln^m（0 で）
            s = rng.choice([1, -1])
            ee = s * e
            if ee > -1:
                R.add(K, ints("", f"x**({s*p}/{d})*ln(x)**{m}", 0, 1), ("値", (-1) ** m * mp.factorial(m) / (ee + 1) ** (m + 1)))
            else:
                R.add(K, ints("", f"x**({s*p}/{d})*ln(x)**{m}", 0, 1), ("発散", (-1) ** m))
        elif form == 3:  # 1/(x ln^q)
            R.add(K, ints("", f"1/(x*ln(x)**({es}))", "e", "∞"), ("値", 1 / (e - 1)) if e > 1 else ("発散", 1))
        elif form == 4:  # x^{s-1}/(1+x^r)
            r = rng.randint(2, 5)
            s = mp.mpf(p) / d
            ok = s < r
            R.add(K, ints("", f"x**({p-d}/{d})/(1+x**{r})", 0, "∞"), ("値", mp.pi / r / mp.sin(mp.pi * s / r)) if ok else ("発散", 1))
        elif form == 5:
            R.add(K, ints("", f"x**{m}*exp(-{k}*x)", 0, "∞"), ("値", mp.factorial(m) / mp.mpf(k) ** (m + 1)))
        elif form == 6:
            f = rng.choice(["cos", "sin"])
            R.add(K, ints("", f"exp(-{k}*x)*{f}({m}*x)", 0, "∞"), ("値", mp.mpf(k if f == "cos" else m) / (k * k + m * m)))
        elif form == 7:  # sin(mx)/x^p（0 < p < 2）
            if e < 2:
                v = mp.mpf(m) ** (e - 1) * (mp.gamma(1 - e) * mp.cos(mp.pi * e / 2) if e != 1 else mp.pi / 2)
                R.add(K, ints("", f"sin({m}*x)/x**({es})", 0, "∞"), ("値", v))
            else:
                R.add(K, ints("", f"sin({m}*x)/x**({es})", 0, "∞"), ("発散", 1))
        elif form == 8:  # cos(mx)/x^p（0 < p < 1）
            if e < 1:
                R.add(K, ints("", f"cos({m}*x)/x**({es})", 0, "∞"), ("値", mp.mpf(m) ** (e - 1) * mp.gamma(1 - e) * mp.sin(mp.pi * e / 2)))
            else:
                R.add(K, ints("", f"cos({m}*x)/x**({es})", 0, "∞"), ("発散", 1))
        elif form == 9:
            R.add(K, ints("", f"1/(x**2+{k}*x+{k*k+m})", "-∞", "∞"), ("値", mp.pi / mp.sqrt(k * k + m - mp.mpf(k * k) / 4)))
        elif form == 10:
            R.add(K, ints("", f"1/(sqrt(x)*(x+{k}))", 0, "∞"), ("値", mp.pi / mp.sqrt(k)))
        elif form == 11:
            R.add(K, ints("", f"1/sqrt({a*a}-x**2)", -a, a), ("値", mp.pi))
        elif form == 12:
            R.add(K, ints("", f"(exp(-{k}*x)-exp(-{k+m}*x))/x", 0, "∞"), ("値", mp.log(mp.mpf(k + m) / k)))
        elif form == 13:
            R.add(K, ints("", f"abs(x-{a})**(-{es})", 0, 2 * a), ("値", 2 * mp.mpf(a) ** (1 - e) / (1 - e)) if e < 1 else ("発散", 1))
        elif form == 14:  # 比べて決める発散・収束
            src = rng.choice([f"(x+{k})/(x**2+{m})", f"1/(x+sin(x)+{k})", f"arctan(x)/(x+{k})", f"(2+cos({k}*x))/x"])
            R.add(K, ints("", src, 1, "∞"), ("発散", 1))
        else:
            src = rng.choice([f"cos({k}*x)", f"sin({k}*x)", f"x*sin({k}*x)", f"sin({k}*x)+1/x**2", f"cos({k}*x)*x**(1/2)"])
            R.add(K, ints("", src, 1, "∞"), ("発散", 0))


def double(R, rng, n):
    for _ in range(n):
        k, m, a = rng.randint(1, 3), rng.randint(1, 3), rng.randint(1, 3)
        f = rng.choice(["x*y", f"x**2+{k}*y", "sin(x)*y", f"exp(-x)*(y+{m})", f"1/(x+y+{k})", f"cos(x+{k}*y)", "abs(x-y)", "x*exp(x*y)", "sqrt(x+y)"])
        top = rng.choice([f"{k}*x", "x**2", f"{a}-x", "sqrt(x)", "2"])
        g, t = fn(f, "x", "y"), fn(top, "x")
        def inner(x):
            h = t(x)
            p = [mp.mpf(0), h] if not (f == "abs(x-y)" and 0 < x < h) else [mp.mpf(0), x, h]
            return mp.quad(lambda y: g(x, y), p)
        with mp.workdps(18):
            pts = [mp.mpf(0), mp.mpf(1) / 2, mp.mpf(1), mp.mpf(a)] if a > 1 else [mp.mpf(0), mp.mpf(1) / 2, mp.mpf(1)]
            v = mp.quad(inner, [mp.mpf(0)] + sorted({p for p in pts if 0 < p <= a} | ({mp.mpf(a) / 2})))
        R.add("重積分", f"@int(x,0,{a})(@int(y,0,{text(top)})({text(f)}))", ("値", v), tol=1e-7)
        if top == f"{k}*x":
            other = f"@int(y,0,{k*a})(@int(x,((y)/({k})),{a})({text(f)}))"
            bad = f"@int(y,0,{k*a})(@int(x,0,((y)/({k})))({text(f)}))"
            R.add("順序の交換", other, ("値", v), tol=1e-7)
            one = f"@int(x,0,{a})(@int(y,0,{text(top)})({text(f)}))"
            R.add("順序の交換", f"{one}={other}", ("真偽", True))
            with mp.workdps(18):
                w = mp.quad(lambda x: mp.quad(lambda y: g(x, y), [k * x, max(k * x, min(x, k * a)), k * a]), [0, mp.mpf(a) / 2, a])
            if abs(w - v) > 1e-6:
                R.add("順序の交換", f"{one}={bad}", ("真偽", False))
        # 円板・円環・三角形の領域
        F = rng.choice(["x**2", "x**2+y**2", "abs(x)", "x**2*y**2", f"exp(-x**2-y**2)", f"1/(x**2+y**2+{k})", "sqrt(x**2+y**2)", "x+y+1", "abs(x*y)"])
        h = fn(F, "x", "y")
        r0, r1 = rng.randint(0, 1), rng.randint(2, 3)
        with mp.workdps(18):
            # 角は π/2 の倍数で折れる
            w = mp.quad(lambda r: r * mp.quad(lambda s: h(r * mp.cos(s), r * mp.sin(s)), [j * mp.pi / 2 for j in range(5)]), [r0, r1])
        cond = f"x^(2)+y^(2)<={r1*r1}" if r0 == 0 else f"{r0}<=x^(2)+y^(2)<={r1*r1}"
        R.add("領域の積分", f"@intset((x,y),{cond}; {{d_x}},{{d_y}})({text(F)})", ("値", w), tol=1e-6)


def paths(R, rng, n):
    curves = [
        ("(cos t,sin t)", "cos(t)", "sin(t)", "-sin(t)", "cos(t)"), ("(t,t^(2))", "t", "t**2", "1", "2*t"),
        ("(2cos t,sin t)", "2*cos(t)", "sin(t)", "-2*sin(t)", "cos(t)"), ("(t^(2),t^(3))", "t**2", "t**3", "2*t", "3*t**2"),
        ("(t-sin t,1-cos t)", "t-sin(t)", "1-cos(t)", "1-cos(t)", "sin(t)"),
    ]
    for _ in range(n):
        c, X, Y, DX, DY = rng.choice(curves)
        a, b = rng.randint(0, 1), rng.randint(2, 4)
        F = rng.choice(["1", "x", "y**2", "x*y", "x**2+y", "abs(x)", "exp(-y)"])
        X, Y, DX, DY = (fn(s, "t") for s in (X, Y, DX, DY))
        f = fn(F, "x", "y")
        pts = [a + mp.mpf(b - a) * j / 8 for j in range(9)] + [p for p in (mp.pi / 2,) if a < p < b]
        pts = sorted(pts)
        R.add("経路の積分", f"@intset({c},{a}<=t<={b}; {{d_s}})({text(F)})", ("値", mp.quad(lambda t: f(X(t), Y(t)) * mp.sqrt(DX(t) ** 2 + DY(t) ** 2), pts)), tol=1e-7)
        P, Q = rng.choice([("-y", "x"), ("y", "x"), ("x*y", "x+y"), ("y**2", "2*x*y"), ("exp(x)", "cos(y)"), ("abs(x)", "1")])
        p, q_ = fn(P, "x", "y"), fn(Q, "x", "y")
        R.add("経路の積分", f"@intset({c},{a}<=t<={b}; {{vec}},{{d_r}})(({text(P)},{text(Q)}))",
              ("値", mp.quad(lambda t: p(X(t), Y(t)) * DX(t) + q_(X(t), Y(t)) * DY(t), pts)), tol=1e-7)


def primitives(R, rng, n):
    """不定積分: 答えの LaTeX を読んで微分して戻す"""
    for _ in range(n):
        k, m, c = rng.randint(1, 5), rng.randint(1, 4), rng.randint(-4, 4)
        l = f"({k}*x+{c})" if c >= 0 else f"({k}*x-{-c})"
        forms = [
            f"x**{m}*sin({k}*x)", f"x**{m}*exp({k}*x)", f"exp({k}*x)*cos({m}*x)", f"1/{l}", f"x/{l}", f"1/({l}*(x+{m}))", f"1/{l}**{m+1}", f"x**2/{l}**2",
            f"ln({l})", f"x**{m}*ln(x)", f"ln(x)**{m}", f"1/(x*ln(x))", f"ln(x)/x**{m}", f"sqrt{l}", f"x*sqrt{l}", f"1/sqrt{l}", f"x/sqrt(x**2+{k})", f"1/sqrt(x**2+{k})", f"1/sqrt(x**2-{k})",
            f"sqrt({k}-x**2)", f"sqrt(x**2+{k})", f"sqrt(x**2-{k})", f"x**2/sqrt({k}-x**2)", f"1/(x**2+{k}*x+{m})", f"(x+{m})/(x**2+{k})", f"1/(x**3+{k**3})", f"x**3/(x**2-{k})",
            f"sin({k}*x)**{m+1}", f"cos({k}*x)**{m+1}", f"sin({k}*x)*cos({m}*x)", f"tan({k}*x)", f"tan(x)**{m}", f"1/cos({k}*x)", f"1/sin({k}*x)", f"1/(2+cos({k}*x))", f"1/({m+1}+sin(x))",
            f"1/(1+exp({k}*x))", f"exp(x)/(exp(2*x)+{k})", f"arctan({k}*x)", f"arcsin(x/{k})", f"x*arctan(x)", f"abs({l})", f"abs(x**2-{k})", f"x*abs(x-{m})", f"cbrt(x)", f"x**({k}/{m+1})",
            f"1/(x*sqrt(x+{k}))", f"1/(x*sqrt(x**2-{k}))", f"1/(x*sqrt(x**2+{k}))", f"sqrt(x)/(1+x)", f"1/(1+sqrt(x))", f"sqrt((x+{k})/x)", f"cosh({k}*x)*sinh(x)", f"tanh({k}*x)", f"1/cosh(x)",
            f"sin(ln(x))", f"exp(sqrt(x))", f"cos(sqrt(x))", f"x**{2*m+1}*exp(-x**2)", f"sin(x)/(1+cos(x)**2)", f"case(x<{c},x**{m},{k}*x)", f"max(x,{k}-x)", f"sgn(x-{c})*x", f"x**{m}/(x**4+{k})",
            f"1/(x**2-{k})**2", f"1/(exp({k}*x)-1)", f"sin(x)**2*cos(x)**{m}", f"x*sin(x)**2", f"1/(x**2*sqrt({k}-x**2))", f"x*cos({l})", f"(x**2+{k})/(x**4+1)", f"sin({k}*x)/(2+cos({k}*x))", f"1/(1+tan(x))",
            f"sqrt(1+exp({k}*x))", f"sqrt(1-cos(x))", f"1/(1-sin({k}*x))", f"abs(sin(x))", f"exp(-abs(x))", f"exp({m}*x)*sin({k}*x)**2", f"x*exp(x)*sin(x)", f"ln(x+sqrt(x**2+{k}))", f"ln(x**2+{k})",
        ]
        src = rng.choice(forms)
        R.add("原始関数", f"@int(x)({text(src)})", ("原始", src))


def limits(R, rng, n):
    for _ in range(n):
        k, m, c = rng.randint(1, 5), rng.randint(1, 5), rng.randint(-3, 3)
        form = rng.randrange(20)
        K = "極限"
        both = lambda src, p, v: R.add(K, f"@lim(x,{p})({text(src)})", v)
        side = lambda src, p, s, v: R.add(K, f"@lim(x,{p},{s})({text(src)})", v)
        A, B = mp.mpf(k), mp.mpf(m)
        if form == 0:
            both(f"(exp({k}*x)-1-{k}*x)/(x*sin({m}*x))", 0, ("値", A * A / 2 / B))
        elif form == 1:
            both(f"(1+{k}/x)**({m}*x+{c})", "∞", ("値", mp.exp(A * B)))
            both(f"(1-{k}/x**2)**({m}*x+{c})", "∞", ("値", mp.mpf(1)))
        elif form == 2:
            both(f"sqrt(x**2+{k}*x+{m})-x", "∞", ("値", A / 2))
            both(f"sqrt(x**2+{k}*x+{m})+x", "-∞", ("値", -A / 2))
        elif form == 3:
            for s in (1, -1):
                side(f"abs(x-{c})/(x-{c})*{k}+x", c, s, ("値", mp.mpf(s * k + c)))
            both(f"abs(x-{c})/(x-{c})", c, ("無い", 0))
        elif form == 4:
            for s in (1, -1):
                side(f"floor({k}*x)/{m}", c, s, ("値", mp.mpf(k * c - (s < 0)) / m))
            both(f"floor({k}*x)", c, ("無い", 0))
            both(f"floor(x+1/2)*{m}", c, ("値", mp.mpf(c * m)))
        elif form == 5:
            for s in (1, -1):
                side(f"exp({k}/(x-{c}))", c, s, ("発散", 1) if s > 0 else ("値", mp.mpf(0)))
                side(f"1/(1+exp({k}/(x-{c})))", c, s, ("値", mp.mpf(0 if s > 0 else 1)))
                side(f"arctan({k}/(x-{c}))", c, s, ("値", s * mp.pi / 2))
        elif form == 6:
            both(f"(cos({k}*x)-cos({m}*x))/x**2", 0, ("値", (B * B - A * A) / 2))
        elif form == 7:
            both(f"x**{m}*exp(-x/{k})", "∞", ("値", mp.mpf(0)))
            both(f"exp(x/{k})/x**{m}", "-∞", ("値", mp.mpf(0)))
            both(f"x**{m}*exp(-x/{k})", "-∞", ("発散", (-1) ** m))
        elif form == 8:
            both(f"ln(x)**{m}/x**(1/{k})", "∞", ("値", mp.mpf(0)))
            side(f"x**(1/{k})*ln(x)**{m}", 0, 1, ("値", mp.mpf(0)))
        elif form == 9:
            both(f"(tan({k}*x)-{k}*x)/x**3", 0, ("値", A ** 3 / 3))
            both(f"(arcsin({k}*x)-{k}*x)/x**3", 0, ("値", A ** 3 / 6))
        elif form == 10:
            both(f"x*(ln(x+{k})-ln(x+{m}))", "∞", ("値", A - B))
        elif form == 11:
            both(f"({k}**x+{m}**x)**(1/x)", "∞", ("値", max(A, B)))
            both(f"(({k}**x+{m}**x)/2)**(1/x)", 0, ("値", mp.sqrt(A * B)))
        elif form == 12:
            both(f"({k}*x**2+{m}*x)/(x**2-{k+1}*x+{k})", 1, ("無い", 0) if k != 1 else ("発散", 1))
        elif form == 13:
            both(f"(x**{m+1}-1)/(x**{k}-1)", 1, ("値", (B + 1) / A))
        elif form == 14:
            both(f"sin({k}*x)/x", "∞", ("値", mp.mpf(0)))
            both(f"x*sin({k}/x)", "∞", ("値", A))
            both(f"sin({k}/x)", 0, ("無い", 0))
            both(f"x*sin({k}/x)+{m}", 0, ("値", B))
        elif form == 15:
            both(f"cos({k}*x)**(1/x**2)", 0, ("値", mp.exp(-A * A / 2)))
            both(f"cos({k}*x)**({m}/x)", 0, ("値", mp.mpf(1)))
        elif form == 16:
            both(f"x*(pi/2-arctan({k}*x))", "∞", ("値", 1 / A))
            both(f"x*(pi/2-arctan({k}*x))", "-∞", ("発散", -1))
        elif form == 17:
            side(f"x**({k}*x)", 0, 1, ("値", mp.mpf(1)))
            side(f"x**({k}/ln(x))", 0, 1, ("値", mp.exp(A)))
            both(f"x**({k}/x)", "∞", ("値", mp.mpf(1)))
        elif form == 18:
            both(f"(x+{k}*sin(x))/({m}*x-cos(x))", "∞", ("値", 1 / B))
            both(f"(sqrt({k*k}*x**2+{m})+x)/x", "-∞", ("値", 1 - A))
            both(f"(sqrt({k*k}*x**2+{m})+x)/x", "∞", ("値", 1 + A))
        else:
            both(f"case(x<{c},x+{k},x**2+{m})", c, ("値", mp.mpf(c + k)) if c + k == c * c + m else ("無い", 0))
            both(f"{k}/(x-{c})", c, ("無い", 0))
            both(f"-{k}/(x-{c})**2", c, ("発散", -1))
        # 文字の入った極限: スライダーの値で場合が分かれる
        s = rng.choice([-2, -1, -0.5, 0, 0.5, 1, 2, 3])
        KP = "極限・スライダー"
        S = mp.mpf(s)
        R.add(KP, f"$a={s};;@lim(x,∞)(e^(a*x))", ("値", mp.mpf(0 if s < 0 else 1)) if s <= 0 else ("発散", 1))
        R.add(KP, f"$a={s};;@lim(x,0)(((sin(a*x))/({k}*x)))", ("値", S / k))
        R.add(KP, f"$a={s};;@lim(x,∞)(((a*x^(2)+{k}*x)/(x^(2)+1)))", ("値", S))
        R.add(KP, f"$a={s};;@lim(x,0,1)(x^(a))", ("値", mp.mpf(0 if s > 0 else 1)) if s >= 0 else ("発散", 1))
        R.add(KP, f"$a={s};;@seqlim(n,∞)(a^(n))",
              ("値", mp.mpf(0 if abs(s) < 1 else 1)) if abs(s) < 1 or s == 1 else ("発散", 1) if s > 1 else ("無い", 0))
        R.add(KP, f"$a={s};;@seqlim(n,∞)((1+((a)/(n)))^({k}n))", ("値", mp.exp(S * k)))


def sums(R, rng, n):
    for _ in range(n):
        k, m, p0 = rng.randint(1, 5), rng.randint(1, 4), rng.randint(2, 6)
        A = mp.mpf(k)
        form = rng.randrange(18)
        K = "級数"
        put = lambda src, a, v: R.add(K, f"@sum(n,{a},∞)({text(src)})", v)
        r = mp.mpf(k) / (k + m)
        rs = f"{k}/{k+m}"
        if form == 0:
            put(f"n**{m}*({rs})**n", 1, ("値", mp.nsum(lambda j: j ** m * r ** j, [1, inf], method="d") if m > 9 else mp.polylog(-m, r)))
        elif form == 1:
            a = rng.randint(0, 4)
            put(f"(-1)**n*({rs})**n", a, ("値", (-r) ** a / (1 + r)))
        elif form == 2:
            put(f"1/(n*(n+{k}))", 1, ("値", mp.harmonic(k) / k))
            put(f"1/(n*(n+{k}))", p0, ("値", sum(mp.mpf(1) / j for j in range(p0, p0 + k)) / k))
        elif form == 3:
            put(f"{k}**n/fact(n)", 0, ("値", mp.exp(A)))
            put(f"n**2*{k}**n/fact(n)", 0, ("値", mp.exp(A) * (A * A + A)))
            put(f"(-1)**n*{k}**(2*n)/fact(2*n)", 0, ("値", mp.cos(A)))
            put(f"(-1)**n*{k}**(2*n+1)/fact(2*n+1)", 0, ("値", mp.sin(A)))
        elif form == 4:
            a, d = frac(rng, 0, 4, (1, 2, 3))
            if a > 0:
                e = mp.mpf(a) / d
                put(f"1/n**({a}/{d})", 1, ("値", mp.zeta(e)) if e > 1 else ("発散", 1))
                put(f"(-1)**(n+1)/n**({a}/{d})", 1, ("値", mp.altzeta(e)))
        elif form == 5:
            put(f"1/(n**2+{k})", 1, ("値", (mp.pi * mp.sqrt(A) * mp.coth(mp.pi * mp.sqrt(A)) - 1) / (2 * A)))
            put(f"1/(n**2+{k})", 0, ("値", (mp.pi * mp.sqrt(A) * mp.coth(mp.pi * mp.sqrt(A)) + 1) / (2 * A)))
        elif form == 6:
            put(f"(-1)**n/({k}*n+{m})", 0, ("値", mp.nsum(lambda j: (-1) ** int(j) / (A * j + m), [0, inf])))
        elif form == 7:
            put(f"({rs})**n/n", 1, ("値", -mp.log(1 - r)))
            put(f"({rs})**n/(n+1)", 0, ("値", -mp.log(1 - r) / r))
        elif form == 8:
            put(f"n/(n**2+{k})", 1, ("発散", 1))
            put(f"1/(n*ln(n+1))", 1, ("発散", 1))
            put(f"-(n+{k})/(n**2+n)", 1, ("発散", -1))
        elif form == 9:
            put(f"(-1)**n*n/(n+{k})", 1, ("発散", 0))
            put(f"cos({k}*n)", 0, ("発散", 0))
        elif form == 10:
            put(f"1/((n+{k})*(n+{k+1})*(n+{k+2}))", 0, ("値", 1 / (2 * A * (A + 1))))
        elif form == 11:
            put(f"cos({k}*n)/n**2", 1, ("値", mp.pi ** 2 / 6 - mp.pi * A / 2 + A * A / 4))
            put(f"sin({k}*n)/n", 1, ("値", (mp.pi - A) / 2))
        elif form == 12:
            put(f"ln(1+1/n)", k, ("発散", 1))
            put(f"ln(1-1/n**2)", 2, ("値", -mp.log(2)))
            put(f"arctan(1/(n**2+n+1))", 0, ("値", mp.pi / 2))
        elif form == 13:
            put(f"fact(n)/n**n", 1, ("値", mp.nsum(lambda j: mp.factorial(j) / j ** j, [1, inf], method="d")))
            put(f"fact(n)*{k}**n/n**n", 1, ("値", mp.nsum(lambda j: mp.factorial(j) * A ** j / j ** j, [1, inf], method="d")) if k == 1 or k == 2 else ("発散", 1))
        elif form == 14:
            put(f"1/binom(2*n,n)", 0, ("値", (36 + 2 * mp.sqrt(3) * mp.pi) / 27))
            put(f"binom(2*n,n)/{4+k}**n", 0, ("値", 1 / mp.sqrt(1 - 4 / (4 + A))))
            put(f"binom(2*n,n)/4**n", 0, ("発散", 1))
        elif form == 15:
            put(f"n**{m}/{k+1}**n*(-1)**n", 1, ("値", mp.polylog(-m, -1 / (A + 1))))
        elif form == 16:
            put(f"1/(({m}*n+1)*({m}*n+{m+1}))", 0, ("値", mp.mpf(1) / m))
            put(f"(2*n+1)/(n**2*(n+1)**2)", 1, ("値", mp.mpf(1)))
        else:
            put(f"sqrt(n+{k})-sqrt(n)", 1, ("発散", 1))
            put(f"1/(n*sqrt(n+{k}))", 1, ("値", mp.nsum(lambda j: 1 / (j * mp.sqrt(j + A)), [1, inf], method="e")))
        # べき級数にスライダーの値を入れる（端の点も）
        x = rng.choice([-1.5, -1, -0.75, -0.5, 0, 0.25, 0.5, 0.9, 1, 1.25])
        X = mp.mpf(x)
        KP = "べき級数"
        out = lambda alt: ("発散", 1) if x >= 1 else ("発散", 0)
        R.add(KP, f"$a={x};;@sum(n,0,∞)(a^(n))", ("値", 1 / (1 - X)) if abs(x) < 1 else out(0))
        R.add(KP, f"$a={x};;@sum(n,1,∞)(((a^(n))/(n)))", ("値", -mp.log(1 - X)) if -1 <= x < 1 else out(0))
        R.add(KP, f"$a={x};;@sum(n,1,∞)(((a^(n))/(n^(2))))", ("値", mp.re(mp.polylog(2, X))) if abs(x) <= 1 else out(0))
        R.add(KP, f"$a={x};;@sum(n,1,∞)(n*a^(n))", ("値", X / (1 - X) ** 2) if abs(x) < 1 else out(0))
        R.add(KP, f"$a={x};;@sum(n,0,∞)((-1)^(n)*((a^(2n+1))/(2n+1)))", ("値", mp.atan(X)) if abs(x) <= 1 else ("発散", 0))
        R.add(KP, f"$a={x};;@sum(n,0,∞)(((a^({m}n))/((n)!)))", ("値", mp.exp(X ** m)))


def claims(R, rng, n):
    """置換・部分積分・閉じた形の等式の、正しい主張と少しだけ違う主張"""
    def pair(a, good, bad, K="等式の主張"):
        R.add(K, f"{a}={good}", ("真偽", True))
        R.add(K, f"{a}={bad}", ("真偽", False))
    for _ in range(n):
        k, m, a = rng.randint(1, 5), rng.randint(1, 4), rng.randint(1, 4)
        g = rng.choice(["sin(u)", "exp(-u)", "1/(u+1)", "ln(u+1)", "sqrt(u)"])
        gu = text(g)
        gx = text(re.sub(r"\bu\b", f"({k}*x**{m+1})", g).replace("e(", "e("))
        pair(f"@int(x,0,{a})({gx}*{k*(m+1)}*x^({m}))", f"@int(u,0,{k*a**(m+1)})({gu})", f"@int(u,0,{k*a**m if a > 1 else k+1})({gu})", "置換積分")
        pair(f"@int(x,0,{a})(x*e^(-{k}x))", f"-(({a}*e^(-{k*a}))/({k}))+((1)/({k}))*@int(x,0,{a})(e^(-{k}x))", f"(({a}*e^(-{k*a}))/({k}))+((1)/({k}))*@int(x,0,{a})(e^(-{k}x))", "部分積分")
        pair(f"@int(x,0,{a})(x*cos({k}x))", f"(({a}*sin({k*a}))/({k}))-((1)/({k}))*@int(x,0,{a})(sin({k}x))", f"(({a}*sin({k*a}))/({k}))+((1)/({k}))*@int(x,0,{a})(sin({k}x))", "部分積分")
        pair(f"@int(x,0,∞)(e^(-{k}x^(2)))", f"((1)/(2))*sqrt(((pi)/({k})))", f"sqrt(((pi)/({k})))")
        pair(f"@int(x,0,{a})(abs(x-1)*x)", f"((1)/(6))+((({a})^(3)-1)/(3))-((({a})^(2)-1)/(2))", f"((1)/(6))+((({a})^(3)-1)/(3))-((({a})^(2)+1)/(2))")
        pair(f"@int(x,0,{a})(floor({k}x))", f"(({a}*({k*a}-1))/(2))", f"(({a}*({k*a}+1))/(2))")
        pair(f"@lim(x,0)(((1-cos({k}x))/(x^(2))))", f"(({k*k})/(2))", f"(({k*k+1})/(2))")
        pair(f"@lim(x,∞)((1+((1)/({k}x)))^({m}x))", f"e^((({m})/({k})))", f"e^((({m+1})/({k})))")
        pair(f"@sum(n,1,∞)(((1)/(n(n+{k}))))", f"((1)/({k}))*@sum(j,1,{k})(((1)/(j)))", f"((1)/({k}))*@sum(j,1,{k+1})(((1)/(j)))")
        pair(f"@sum(n,0,∞)((({k})/({k+m}))^(n))", f"(({k+m})/({m}))", f"(({k+m})/({m+1}))")
        pair(f"@int(x,1,∞)(((1)/(x^({m+1}))))", f"((1)/({m}))", f"((1)/({m+1}))")
        pair(f"@int(x,0,1)(((1)/(x^((({k})/({k+m}))))))", f"(({k+m})/({m}))", "∞", "収束と発散")
        pair(f"@int(x,1,∞)(((1)/(x^((({k})/({k+m}))))))", "∞", f"(({k+m})/({m}))", "収束と発散")
        pair(f"@int(x,1,∞)((({k}x+{m})/(x^(2)+{a})))", "∞", f"{k+7}", "収束と発散")
        pair(f"@sum(n,1,∞)((({k})/({m}n+{a})))", "∞", f"{k+30}", "収束と発散")
        pair(f"@int(x,0,{a})(@int(y,x,{a})(e^(-{k}y^(2))))", f"((1-e^(-{k*a*a}))/({2*k}))", f"((1-e^(-{k*a*a}))/({k}))", "順序の交換")
        pair(f"@diff(x)(@int(t,0,x^({m}))(cos({k}t)))", f"{m}*x^({m-1})*cos({k}x^({m}))" if m > 1 else f"cos({k}x)", f"{m+1}*x^({m-1})*cos({k}x^({m}))" if m > 1 else f"cos({k+1}x)", "微積分の基本定理")


def odes(R, rng, n):
    def init(order, x0=None):
        x0 = rng.choice([0, 0, 1]) if x0 is None else x0
        return x0, [rng.randint(-3, 3) for _ in range(order)]
    for _ in range(n):
        a, b, c = q(rng, -3, 3), q(rng, -3, 3), rng.randint(1, 4)
        # (右辺 y' = f(x, y), 初期の x)。0 で割る所を避ける
        f1 = [
            (f"{a}*y", None), (f"{a}*y+{b}*x", None), (f"{a}*y+exp({b}*x)", None), (f"{a}*x*y", None), (f"y**2*{a}", None), (f"{a}*y*(1-y/{c})", None), (f"{a}*y+sin({c}*x)", None),
            (f"{a}*y/x+x**{c}", 1), (f"({b}*x)/y", None), (f"exp({a}*x-y)", None), (f"{a}*(1+y**2)", None), (f"x*y**2*{a}", None), (f"{a}*y+{b}*y**2", None), (f"{a}*y+x*y**3", None),
            (f"(x+{c}*y)/x", 1), (f"(x**2+y**2)/(x*y)", 1), (f"{a}*sqrt(y)", None), (f"{a}*y*cos(x)", None), (f"{a}*y+x*exp({a}*x)", None), (f"-y/(x+{c})", 0), (f"y**2-{c}", None), (f"(y+{c})/(x**2+1)", None),
            (f"{a}*cbrt(y)", None), (f"abs(x)*y", None), (f"{a}*y*ln(y)", None), (f"-2*x*y/(1+x**2)+{b}", None), (f"y/x+tan(y/x)", 1), (f"(y/x)**2+y/x", 1), (f"{a}*y+{b}", None), (f"x**2+{b}*y/x", 1),
        ]
        f, x0 = rng.choice(f1)
        x0, y0 = init(1, x0)
        rhs = text(f)
        R.add("微分方程式・一般解", f"y'={rhs}", ("解", 1, f, None))
        g = fn(f, "x", "y")
        try:
            v = g(mp.mpf(x0), mp.mpf(y0[0]))
            ok = mp.isfinite(v) and mp.im(v) == 0
        except (ZeroDivisionError, ValueError):
            ok = False
        if ok:
            R.add("微分方程式・初期値", f"y'={rhs}, y({x0})={y0[0]}", ("解", 1, f, (x0, y0)))
        # 2 階の定係数・オイラー
        r1, r2 = rng.randint(-3, 3), rng.randint(-3, 3)
        kind = rng.randrange(3)
        p, q_ = (-(r1 + r2), r1 * r2) if kind == 0 else (-2 * r1, r1 * r1 + r2 * r2) if kind == 1 else (rng.randint(-3, 3), rng.randint(-3, 3))
        force = rng.choice(["0", "0", f"{c}", f"x**2+{b}*x", f"exp({r1}*x)", f"exp({a}*x)*x", f"sin({c}*x)", f"cos({abs(r2) or 1}*x)", f"exp({r1}*x)*sin({abs(r2) or 1}*x)", "1/cos(x)", f"exp(x)/x", "abs(x)", "ln(x)"])
        rhs2 = f"-({p})*z-({q_})*y+{force}"
        def lin(coef, s):
            return "" if coef == 0 else f"{'+' if coef > 0 else '-'}{abs(coef) if abs(coef) != 1 else ''}{s}"
        left = "y''" + lin(p, "y'") + lin(q_, "y")
        R.add("微分方程式・一般解", f"{left}={text(force)}", ("解", 2, rhs2, None))
        x0 = 1 if force in ("exp(x)/x", "ln(x)") else rng.choice([0, 0, 1])
        ic = [rng.randint(-3, 3), rng.randint(-3, 3)]
        R.add("微分方程式・初期値", f"{left}={text(force)}, y({x0})={ic[0]}, y'({x0})={ic[1]}", ("解", 2, rhs2, (x0, ic)))
        if rng.random() < 0.4:
            f3 = rng.choice(["0", "x", "ln(x)", "x**2", "1"])
            R.add("微分方程式・一般解", f"x^(2)y''{lin(p, 'x y' + chr(39))}{lin(q_, 'y')}={text(f3)}", ("解", 2, f"(-({p})*x*z-({q_})*y+{f3})/x**2", None))


def functions(R, rng, n):
    """端が文字の積分で決めた関数の値と微分"""
    for _ in range(n):
        k, m = rng.randint(1, 4), rng.randint(1, 3)
        c = rng.choice([0.3, 0.7, 1.5, 2.2, 3, -0.6, -1.4])
        C = mp.mpf(str(c))
        g = rng.choice(["sin({0}*t)*t", "exp(-t**2)", "abs(t-1)", "floor({0}*t)", "1/(1+t**2)", "t*exp(-{0}*t)", "abs(sin({0}*t))", "case(t<1,t,2-{0}*t)", "sqrt(t**2+{0})", "(t-floor(t))*t", "sgn(t-1)*t**2", "max(t,1-t)"]).format(k)
        f = fn(g, "t")
        up, du = rng.choice([("x", "1"), ("x**2", "2*x"), (f"{m}*x", f"{m}"), ("exp(x)", "exp(x)"), ("sin(x)", "cos(x)")])
        top, slope = fn(up, "x")(C), fn(du, "x")(C)
        def area(a, b):
            if a > b:
                return -area(b, a)
            pts = {p for j in range(-60, 61) for p in (mp.mpf(j) / k, mp.mpf(1) / 2, mp.mpf(j), mp.pi * j / k) if a < p < b}
            p = [a] + sorted(pts) + [b]
            return sum(mp.quad(f, [u, w]) for u, w in zip(p, p[1:]) if w - u > 1e-20)
        lo = rng.choice([0, 0, -1, 1])
        K = "積分で決めた関数"
        R.add(K, f"f(x)=@int(t,{lo},{text(up)})({text(g)});;f({c})", ("値", area(mp.mpf(lo), top)), tol=1e-6)
        R.add(K, f"f(x)=@int(t,{text(up)},{lo})({text(g)});;f({c})", ("値", -area(mp.mpf(lo), top)), tol=1e-6)
        if min(abs(top * k - mp.nint(top * k)), abs(top - 1), abs(top - mp.nint(top))) > 1e-3:
            R.add(K, f"f(x)=@int(t,{lo},{text(up)})({text(g)});;f'({c})", ("値", f(top) * slope), tol=1e-5)
        c = abs(c)
        C = abs(C)
        q_ = rng.choice([mp.mpf(1) / 2, mp.mpf(1) / 3, mp.mpf(3) / 4])
        qs = {mp.mpf(1) / 2: "1/2", mp.mpf(1) / 3: "1/3", mp.mpf(3) / 4: "3/4"}[q_]
        R.add(K, f"f(x)=@int(t,0,x)({text(f'(x-t)**(-({qs}))*t**{m}')});;f({c})", ("値", mp.beta(1 - q_, m + 1) * C ** (m + 1 - q_)), tol=1e-6)
        R.add(K, f"f(x)=@int(t,0,x)({text(f't**(-({qs}))*{k}')});;f({c})", ("値", k * C ** (1 - q_) / (1 - q_)), tol=1e-6)
        R.add(K, f"f(x)=@int(t,x,∞)({text(f't**(-1-{qs})*{k}')});;f({c})", ("値", k * C ** (-q_) / q_), tol=1e-6)
        R.add(K, f"f(x)=@int(t,x,∞)({text(f'exp(-{k}*t**2)')});;f({c})", ("値", mp.sqrt(mp.pi / k) / 2 * mp.erfc(mp.sqrt(k) * C)), tol=1e-6)
        R.add(K, f"f(x)=@int(t,0,∞)({text(f'exp(-x*t)*sin({k}*t)')});;f({c})", ("値", k / (C * C + k * k)), tol=1e-6)
        R.add(K, f"f(x)=@int(t,0,∞)({text(f't**(x-1)*exp(-{k}*t)')});;f({c})", ("値", mp.gamma(C) / mp.mpf(k) ** C), tol=1e-6)
        R.add(K, f"f(x)=@int(t,-∞,x)({text(f'exp({k}*t)')});;f({c})", ("値", mp.exp(k * C) / k), tol=1e-6)
        R.add(K, f"f(x)=@int(t,1,∞)({text(f't**(-x)')});;f({c})", ("値", 1 / (C - 1)) if c > 1 else ("発散", 1), tol=1e-6)


def for_all(R, rng, n):
    """全部の x・a・n についての等式。間違った方は係数・符号・番号が 1 だけ違う"""
    def pair(q, a, good, bad):
        R.add("全部の値での主張", f"{q} {a}={good}", ("真偽", True))
        R.add("全部の値での主張", f"{q} {a}={bad}", ("真偽", False))
    for _ in range(n):
        k, m = rng.randint(1, 6), rng.randint(2, 5)
        X, A, N = "@forall(x∈ℝ)", "@forall(a∈(0,∞))", "@forall(n∈ℕ)"
        pair(X, f"@diff(x)(@int(t,0,x^({m}))(cos({k}t)))", f"{m}*x^({m-1})*cos({k}x^({m}))", f"{m-1 or 7}*x^({m-1})*cos({k}x^({m}))")
        pair(X, f"@diff(x)(@int(t,x,{k})(e^(-t^(2))))", "-e^(-x^(2))", "e^(-x^(2))")
        pair(X, f"@int(t,0,x)({k}t*cos(t))", f"{k}(x*sin(x)+cos(x)-1)", f"{k}(x*sin(x)-cos(x)+1)")
        pair(X, f"@int(t,0,x)(abs(t))", "((x*abs(x))/(2))", "((x^(2))/(2))")
        pair(X, f"@int(t,-x,x)(t^({2*m})+t^({2*k+1}))", f"((2x^({2*m+1}))/({2*m+1}))", f"((2x^({2*m+1}))/({2*m}))")
        pair(A, f"@int(x,0,∞)({k}e^(-a*x))", f"(({k})/(a))", f"(({k})/(a^(2)))")
        pair(A, f"@int(x,0,∞)(x^({m})*e^(-a*x))", f"((({m})!)/(a^({m+1})))", f"((({m})!)/(a^({m})))")
        pair(A, f"@int(x,-∞,∞)(((1)/(x^(2)+a^(2))))", "((pi)/(a))", "((pi)/(2a))")
        pair(A, f"@int(x,0,∞)(((sin(a*x))/(x)))", "((pi)/(2))", "((pi*a)/(2))")
        pair(A, f"@int(x,-a,a)(sqrt(a^(2)-x^(2)))", "((pi*a^(2))/(2))", "((pi*a^(2))/(4))")
        pair(A, f"@lim(x,0)(((e^(a*x)-1)/({k}x)))", f"((a)/({k}))", f"((a)/({k+1}))")
        pair(A, f"@lim(x,∞)((1+((a)/(x)))^({k}x))", f"e^({k}a)", f"e^({k+1}a)")
        pair(N, f"@int(x,0,1)({k}x^(n))", f"(({k})/(n+1))", f"(({k})/(n+2))")
        pair(N, f"@int(x,0,2pi)((cos(n*x))^(2))", "pi", "2pi")
        pair(N, f"@int(x,0,1)(x^(n)*ln(x))", "-((1)/((n+1)^(2)))", "-((1)/((n+1)))")
        pair(N, f"@int(x,0,1)(x^(n)*(1-x)^({m}))", f"(((n)!*({m})!)/((n+{m+1})!))", f"(((n)!*({m})!)/((n+{m})!))")
        pair(N, f"@int(x,0,n)(floor(x))", "((n(n-1))/(2))", "((n(n+1))/(2))")
        pair(N, f"@int(x,0,pi)(abs(sin(n*x)))", "2", "2n")
        pair(N, f"@int(x,0,∞)(x^(n)*e^(-x))", "(n)!", "(n+1)!")
        pair("@forall(x∈(-1,1))", f"@sum(n,0,∞)({k}x^(n))", f"(({k})/(1-x))", f"(({k})/(1+x))")
        pair("@forall(x∈(-1,1))", f"@sum(n,1,∞)(n*x^(n))", "((x)/((1-x)^(2)))", "((1)/((1-x)^(2)))")
        pair("@forall(x∈(-1,1))", f"@sum(n,1,∞)(((x^(n))/(n)))", "-ln(1-x)", "ln(1+x)")
        pair(X, f"@sum(n,0,∞)((({k}^(n)*x^(n))/((n)!)))", f"e^({k}x)", f"e^({k+1}x)")
        pair(X, f"@sum(n,0,∞)(((x^(2n))/((2n)!)))", "cosh(x)", "cos(x)")


def sequences(R, rng, n):
    """区分求積・積分の極限・和の極限・無限積"""
    K = "数列の極限"
    for _ in range(n):
        k, m = rng.randint(1, 5), rng.randint(1, 4)
        put = lambda src, v, **o: R.add(K, f"@seqlim(n,∞)({src})", v, **o)
        g = rng.choice(["x**2", f"1/(x+{k})", f"exp(-{k}*x)", f"sin({k}*x)", "sqrt(x)", f"1/(1+x**2)", f"abs(x-1/{k+1})", f"ln(x+{k})"])
        v = mp.quad(fn(g, "x"), [0, mp.mpf(1) / (k + 1), 1])
        body = text(re.sub(r"\bx\b", "(j/n)", g))
        put(f"((1)/(n))*@sum(j,1,n)({body})", ("値", v), tol=1e-6)
        put(f"((1)/(n))*@sum(j,0,{m}n)({body})", ("値", mp.quad(fn(g, "x"), [0, mp.mpf(1) / (k + 1), 1, m])), tol=1e-6)
        put(f"@sum(j,1,{m}n)(((1)/({k}n+j)))", ("値", mp.log(mp.mpf(k + m) / k)), tol=1e-6)
        put(f"n*@int(x,0,1)(x^(n)*{text(g)})", ("値", fn(g, "x")(mp.mpf(1))), tol=1e-6)
        put(f"@int(x,0,1)(((n*x)/(1+n^(2)*x^(2))))", ("値", mp.mpf(0)), tol=1e-6)
        put(f"n*(({k})^(((1)/(n)))-1)", ("値", mp.log(k)))
        put(f"(({k}^(n)+{m}^(n)))^(((1)/(n)))", ("値", mp.mpf(max(k, m))))
        put(f"(-1)^(n)*((n+{k})/({m}n))", ("無い", 0))
        put(f"(((-1)^(n))/(n))+((n)/({k}n+{m}))", ("値", mp.mpf(1) / k))
        put(f"sin(n*pi/{k+1})", ("無い", 0))
        put(f"sin(((n*pi)/({k+1})))*((1)/(n))", ("値", mp.mpf(0)))
        put(f"(((n)!)/(n^(n)))^(((1)/(n)))", ("値", mp.exp(-1)))
        put(f"nCr({k+1}n,n)^(((1)/(n)))", ("値", mp.mpf(k + 1) ** (k + 1) / mp.mpf(k) ** k))
        put(f"n*(sqrt(n^(2)+{k})-n)", ("値", mp.mpf(k) / 2))
        put(f"@sum(j,1,n)(((1)/(j)))-ln({k}n)", ("値", mp.euler - mp.log(k)), tol=1e-6)
        put(f"@sum(j,1,n)(((1)/(j)))-{k}*ln(n)", ("値", +mp.euler) if k == 1 else ("発散", -1), tol=1e-6)
        put(f"((@sum(j,1,n)(j^({m})))/(n^({m+1})))", ("値", mp.mpf(1) / (m + 1)))
        put(f"((floor(n*sqrt({k})))/(n))", ("値", mp.sqrt(k)), tol=1e-6)
        put(f"mod(n,{k+1})", ("無い", 0))
        P = "無限積"
        R.add(P, f"@prod(n,1,∞)(1+((1)/(n(n+{k}))))" if k == 2 else f"@prod(n,{k+1},∞)(1-(({k*k})/(n^(2))))", ("値", mp.mpf(2)) if k == 2 else ("値", 1 / mp.binomial(2 * k, k)))
        R.add(P, f"@prod(n,1,∞)(1+((1)/({k*k}n^(2))))", ("値", mp.sinh(mp.pi / k) / (mp.pi / k)))
        R.add(P, f"@prod(n,1,∞)(1+(({k})/(n)))", ("発散", 1))
        R.add(P, f"@prod(n,1,∞)(cos((({k})/(2^(n)))))", ("値", mp.sin(k) / k))
        for sup, v in (("sup", 1), ("inf", -1)):
            R.add("上極限・下極限", f"@lim{sup}(n,∞)((-1)^(n)*(1+(({m})/(n)))*{k})", ("値", mp.mpf(k * v)))
            R.add("上極限・下極限", f"@lim{sup}(n,∞)({k}*cos(((2pi*n)/(3))))", ("値", mp.mpf(k) if v > 0 else -mp.mpf(k) / 2))


def singular(R, rng, n):
    """区間の中の特異点・主値・スライダーの指数"""
    for _ in range(n):
        k, m, c = rng.randint(1, 4), rng.randint(1, 4), rng.randint(-2, 2)
        K = "中の特異点"
        a, b = c - m, c + k
        A, B = mp.mpf(m), mp.mpf(k)
        x = f"(x-{c})" if c > 0 else f"(x+{-c})" if c else "x"
        put = lambda src, v, **o: R.add(K, ints("", src, a, b), v, **o)
        put(f"ln(abs({x}))", ("値", A * mp.log(A) - A + B * mp.log(B) - B))
        put(f"1/sqrt(abs({x}))", ("値", 2 * mp.sqrt(A) + 2 * mp.sqrt(B)))
        put(f"1/cbrt({x})", ("値", mp.mpf(3) / 2 * (mp.cbrt(B) ** 2 - mp.cbrt(A) ** 2)))
        put(f"1/{x}", ("発散", 0))
        put(f"1/{x}**2", ("発散", 1))
        put(f"1/abs({x})", ("発散", 1))
        put(f"x/{x}**2", ("発散", mp.sign(c)))
        put(f"sgn({x})/sqrt(abs({x}))", ("値", 2 * mp.sqrt(B) - 2 * mp.sqrt(A)))
        put(f"sin({x})/{x}", ("値", mp.si(A) + mp.si(B)))
        put(f"exp(-1/{x}**2)", ("値", mp.quad(lambda t: mp.exp(-1 / t ** 2) if t else 0, [-A, 0, B])))
        put(f"1/(1+exp(1/{x}))", ("値", mp.quad(lambda t: 1 / (1 + mp.exp(1 / t)), [-A, -A / 8, 0]) + mp.quad(lambda t: 1 / (1 + mp.exp(1 / t)), [0, B / 8, B])))
        put(f"arctan(1/{x})", ("値", mp.quad(lambda t: mp.atan(1 / t), [-A, 0]) + mp.quad(lambda t: mp.atan(1 / t), [0, B])))
        R.add("主値", f"@pvint(x,{a},{b})({text('1/' + x)})", ("値", mp.log(B / A)))
        R.add("主値", f"@pvint(x,{a},{b})({text('1/' + x + '**3')})", ("値", (1 / A ** 2 - 1 / B ** 2) / 2))
        R.add("主値", f"@pvint(x,{a},{b})({text('exp(x)/' + x)})", ("値", mp.exp(c) * (mp.ei(B) - mp.ei(-A))))
        s = rng.choice([-0.5, 0.25, 0.5, 0.75, 1, 1.25, 1.5, 2, 3])
        S = mp.mpf(s)
        KP = "広義積分・スライダー"
        R.add(KP, f"$a={s};;@int(x,1,∞)(((1)/(x^(a))))", ("値", 1 / (S - 1)) if s > 1 else ("発散", 1))
        R.add(KP, f"$a={s};;@int(x,0,1)(((1)/(x^(a))))", ("値", 1 / (1 - S)) if s < 1 else ("発散", 1))
        R.add(KP, f"$a={s};;@int(x,0,∞)(e^(-a*x))", ("値", 1 / S) if s > 0 else ("発散", 1))
        R.add(KP, f"$a={s};;@int(x,0,{k})(((1)/(x-a)))", ("値", mp.log(abs((k - S) / S))) if not 0 <= s <= k else ("発散", 0 if s < k else -1))
        R.add(KP, f"$a={s};;@int(x,0,1)(abs(x-a))", ("値", (S * S + (1 - S) ** 2) / 2 if 0 <= s <= 1 else abs(S - mp.mpf(1) / 2)))
        R.add(KP, f"$a={s};;@int(x,2,∞)(((1)/(x*(ln(x))^(a))))", ("値", mp.log(2) ** (1 - S) / (S - 1)) if s > 1 else ("発散", 1))
        R.add(KP, f"$a={s};;@sum(n,1,∞)(((1)/(n^(a))))", ("値", mp.zeta(S)) if s > 1 else ("発散", 1))
        R.add(KP, f"$a={s};;@int(x,0,∞)(((x^(a-1))/(1+x)))", ("値", mp.pi / mp.sin(mp.pi * S)) if 0 < s < 1 else ("発散", 1))


def expansions(R, rng, n):
    """0/0 の極限: 0 で値と微分の合う合成関数の差を x の累乗で割る"""
    zero = ["sin({0}*x)", "tan({0}*x)", "arctan({0}*x)", "arcsin({0}*x)", "sinh({0}*x)", "ln(1+{0}*x)", "exp({0}*x)-1", "tanh({0}*x)", "x/(1+{0}*x)", "sqrt(1+{0}*x)-1", "x*cos({0}*x)", "x*exp({0}*x)", "1-cos({0}*x)", "abs(x)*{0}", "x*ln(abs(x))*{0}"]
    for _ in range(n):
        k, m = rng.randint(1, 4), rng.randint(1, 4)
        f, g = rng.choice(zero[:13]).format(k), rng.choice(zero[:13]).format(m)
        F, G = fn(f, "x"), fn(g, "x")
        with mp.workdps(60):
            tf, tg = mp.taylor(F, 0, 5), mp.taylor(G, 0, 5)
            def lead(t):
                return next(((i, c) for i, c in enumerate(t) if abs(c) > 1e-20), (9, mp.mpf(0)))
            (i, a), (j, b) = lead(tf), lead(tg)
            R.add("極限・展開", f"@lim(x,0)((({text(f)})/({text(g)})))", ("値", a / b if i == j else mp.mpf(0)) if i >= j else ("無い", 0) if (i - j) % 2 else ("発散", int(mp.sign(a * b))))
            d = [u * tg[1] - w * tf[1] for u, w in zip(tf, tg)]
            i, c = lead(d)
            if i < 5 and tf[1] and tg[1]:
                ca, cb = int(mp.nint(tg[1] * 2)), int(mp.nint(tf[1] * 2))
                h = f"({ca})*({f})-({cb})*({g})"
                if ca < 6 and cb < 6:
                    R.add("極限・展開", f"@lim(x,0)((({text(h)})/(x^({i}))))", ("値", 2 * c))
                    R.add("極限・展開", f"@lim(x,0)((({text(h)})/(x^({i}))))={mp.nstr(2 * c + mp.mpf(1) / 1000, 12)}", ("真偽", False))
                    for s in (1, -1):
                        R.add("極限・展開", f"@lim(x,0,{s})((({text(h)})/(x^({i+1}))))", ("発散", int(mp.sign(c)) * s))
            if not tf[0] and tf[1]:
                R.add("極限・展開", f"@lim(x,0)((1+{text(f)})^(((1)/(x))))", ("値", mp.exp(tf[1])))
                R.add("極限・展開", f"@lim(x,∞)(x*({text(re.sub(r'(?<![a-z])x(?![a-z])', '(1/x)', f))}))", ("値", +tf[1]))


def products(R, rng, n):
    """作った関数を微分したものの原始関数（必ず初等関数で書ける）"""
    import sympy as sp
    x = sp.Symbol("x", real=True)
    for _ in range(n):
        k, m, c = rng.randint(1, 3), rng.randint(1, 3), q(rng, -3, 3)
        atoms = [x ** m, sp.sin(k * x), sp.cos(m * x), sp.exp(k * x), sp.log(x), sp.atan(k * x), sp.sqrt(x ** 2 + k), 1 / (x + k), sp.exp(-x ** 2), sp.log(x ** 2 + k), sp.tan(x), sp.sqrt(x), sp.asin(x / (k + 1)), 1 / (x ** 2 + k)]
        F = rng.choice(atoms) * rng.choice(atoms) if rng.random() < 0.7 else rng.choice([lambda a, b: a / (b + 4), lambda a, b: sp.sqrt(a ** 2 + b ** 2 + 1), lambda a, b: a * b + c * a, lambda a, b: sp.log(a ** 2 + 1) * b])(rng.choice(atoms), rng.choice(atoms))
        f = sp.diff(F, x)
        for g in (f, sp.simplify(f)):
            src = str(g).replace("log(", "ln(").replace("atan(", "arctan(").replace("asin(", "arcsin(")
            try:
                R.add("原始関数・微分から", f"@int(x)({text(src)})", ("原始", src))
            except ValueError:
                pass


def systems(R, rng, n):
    """連立の線形方程式と 3 階"""
    for _ in range(n):
        a, b, c, d = (rng.randint(-3, 3) for _ in range(4))
        u, v = rng.randint(-2, 2), rng.randint(-2, 2)
        def side(p, r):
            return f"({p})x+({r})y"
        F = rng.choice(["0", "t", "exp(t)", "sin(t)", "1"])
        R.add("連立の微分方程式", f"x'={side(a, b)}+{text(F)}, y'={side(c, d)}", ("系", (a, b, c, d, F), None))
        R.add("連立の微分方程式", f"x'={side(a, b)}+{text(F)}, y'={side(c, d)}, x(0)={u}, y(0)={v}", ("系", (a, b, c, d, F), (u, v)))


def hard_integrals(R, rng, n):
    """無理数の所の極・狭い山・速い振動・途中で実数でなくなる中身・条件収束"""
    for _ in range(n):
        k, m, j = rng.randint(1, 5), rng.randint(1, 4), rng.randint(2, 9)
        K = "積分・難しい形"
        put = lambda src, a, b, v, **o: R.add(K, ints("", src, a, b), v, **o)
        r = mp.sqrt(j)
        inside = 0 < r < 3
        put(f"1/(x**2-{j})", 0, 3, ("発散", 0) if inside else ("発散", -1) if j == 9 else ("値", mp.quad(lambda x: 1 / (x * x - j), [0, 3])))
        put(f"1/(x**2-{j})**2", 0, 3, ("発散", 1) if j <= 9 else ("値", mp.quad(lambda x: 1 / (x * x - j) ** 2, [0, 3])))
        put(f"1/sqrt(abs(x**2-{j}))", 0, 4, ("値", mp.pi / 2 + mp.acosh(4 / r)))
        put(f"ln(abs(x**2-{j}))", 0, 4, ("値", (4 + r) * mp.log(4 + r) + (4 - r) * mp.log(4 - r) - 8))
        put(f"tan({k}*x)", 0, 1, ("値", -mp.log(mp.cos(k)) / k) if k == 1 else ("発散", 0))
        put(f"1/cos({k}*x)**2", 0, 1, ("値", mp.tan(1)) if k == 1 else ("発散", 1))
        put(f"1/({m+1}-cos({k}*x))", 0, "2*pi", ("値", 2 * mp.pi / mp.sqrt((m + 1) ** 2 - 1)))
        put(f"1/(sin(x)-1/{m+1})", 0, "pi", ("発散", 0))
        put("sqrt(x)", -1, 1, ("無い", 0))
        put(f"ln(x-{k})", 0, k + 1, ("無い", 0))
        tiny = rng.randint(2, 6)
        e = mp.mpf(10) ** -tiny
        c = mp.mpf(rng.randint(10, 90)) / 97
        cs = str(int(c * 97 + mp.mpf(1) / 2)) + "/97"
        put(f"1/({k}/10**{tiny}+(x-{cs})**2)", 0, 1, ("値", (mp.atan((1 - c) / mp.sqrt(k * e)) + mp.atan(c / mp.sqrt(k * e))) / mp.sqrt(k * e)), tol=1e-6)
        put(f"exp(-(x-{100*k+3})**2)", 0, 1000, ("値", mp.sqrt(mp.pi)))
        put(f"exp(-(x-{100*k+3})**2)", "-∞", "∞", ("値", mp.sqrt(mp.pi)))
        put(f"cos({100*k+m}*x)", 0, 1, ("値", mp.sin(100 * k + m) / (100 * k + m)))
        put(f"cos({100*k+m}*x)*x**2", 0, 1, ("値", (lambda w: mp.sin(w) / w + 2 * mp.cos(w) / w ** 2 - 2 * mp.sin(w) / w ** 3)(mp.mpf(100 * k + m))))
        put(f"abs(sin({k}*x))", 0, f"{10*m}*pi", ("値", mp.mpf(20 * m)))
        put(f"floor(x/{k})", 0, 100 * k, ("値", mp.mpf(4950 * k)))
        put(f"(-1)**floor(x)*x", 0, 2 * j * 5, ("値", mp.mpf(-5 * j)))
        put(f"{k}*x**{j}/10**12", 0, 10, ("値", mp.mpf(k) * 10 ** (j + 1) / (j + 1) / mp.mpf(10) ** 12))
        put(f"sin({k}*x**2)", 0, "∞", ("値", mp.sqrt(mp.pi / (8 * k))))
        put(f"cos({k}*x**2)", "-∞", "∞", ("値", mp.sqrt(mp.pi / (2 * k))))
        put(f"x*sin({k}*x**3)", 0, "∞", ("値", mp.gamma(mp.mpf(2) / 3) * mp.sin(mp.pi / 3) / 3 / mp.mpf(k) ** (mp.mpf(2) / 3)))
        put(f"cos(x**3)", 0, "∞", ("値", mp.gamma(mp.mpf(1) / 3) * mp.cos(mp.pi / 6) / 3))
        put(f"sin({k}*x)**2/x**2", 0, "∞", ("値", mp.pi * k / 2))
        put(f"sin({k}*x)**2/x", 1, "∞", ("発散", 1))
        put(f"abs(sin({k}*x))/x", 1, "∞", ("発散", 1))
        put(f"sin({k}*x)**3/x", 0, "∞", ("値", mp.pi / 4))
        put(f"sin({k}*x)*sin({k+m}*x)/x**2", 0, "∞", ("値", mp.pi * k / 2))
        put(f"(1-cos({k}*x))/x**2", 0, "∞", ("値", mp.pi * k / 2))
        put(f"exp(-x/{100*k})*sin(x)", 0, "∞", ("値", 1 / (1 + 1 / mp.mpf(100 * k) ** 2)))
        put(f"sin(x)*cos({k+1}*x)/x", 0, "∞", ("値", mp.mpf(0)))
        put(f"cos({k}*x)/(x**2+{m*m})", 0, "∞", ("値", mp.pi / (2 * m) * mp.exp(-k * m)))
        put(f"x*sin({k}*x)/(x**2+{m*m})", 0, "∞", ("値", mp.pi / 2 * mp.exp(-k * m)))
        put(f"1/(1+x**2*sin(x)**2)", 0, "∞", ("発散", 1))
        put(f"sin(1/x)*{k}", 0, 1, ("値", k * (mp.sin(1) - mp.ci(1))))
        put(f"sin(1/x)/x**2", 0, 1, ("発散", 0))
        put(f"x**{k}/(exp(x)-1)", 0, "∞", ("値", mp.gamma(k + 1) * mp.zeta(k + 1)))
        put(f"ln(x)/(x**2+{k*k})", 0, "∞", ("値", mp.pi * mp.log(k) / (2 * k)))
        put(f"ln(sin(x))", 0, "pi/2", ("値", -mp.pi * mp.log(2) / 2))
        put(f"sqrt(x)*ln(x)/(1+x)**2", 0, "∞", ("値", mp.pi))
        put(f"1/(x**{m+1}*sqrt(x**2-1))", 1, "∞", ("値", mp.sqrt(mp.pi) / 2 * mp.gamma(mp.mpf(m + 1) / 2) / mp.gamma(mp.mpf(m + 2) / 2)))
        put(f"(1/x-1/(x+{k}))", 1, "∞", ("値", mp.log(k + 1)))
        put(f"(x/(x**2+1)-{k}/(2*x+1))", 0, "∞", ("値", -mp.log(2)) if k == 2 else ("発散", 1 if k < 2 else -1))
        # 累次と領域: 順序で値が変わる・発散する
        D = "重積分・難しい形"
        f = "((x^(2)-y^(2))/((x^(2)+y^(2))^(2)))"
        R.add(D, f"@int(x,0,1)(@int(y,0,1)({f}))", ("値", mp.pi / 4), tol=1e-6)
        R.add(D, f"@int(y,0,1)(@int(x,0,1)({f}))", ("値", -mp.pi / 4), tol=1e-6)
        R.add(D, f"@int(x,0,1)(@int(y,0,1)({f}))=@int(y,0,1)(@int(x,0,1)({f}))", ("真偽", False))
        R.add(D, f"@intset((x,y),x^(2)+y^(2)<={k}; {{d_x}},{{d_y}})(((1)/(sqrt(x^(2)+y^(2)))))", ("値", 2 * mp.pi * mp.sqrt(k)), tol=1e-6)
        R.add(D, f"@intset((x,y),x^(2)+y^(2)<={k}; {{d_x}},{{d_y}})(((1)/(x^(2)+y^(2))))", ("発散", 1))
        R.add(D, f"@intset((x,y),x^(2)+y^(2)>={k}; {{d_x}},{{d_y}})(((1)/((x^(2)+y^(2))^(2))))", ("値", mp.pi / k), tol=1e-6)
        R.add(D, f"@intset((x,y),x>=0,y>=0; {{d_x}},{{d_y}})(e^(-x-{k}y))", ("値", mp.mpf(1) / k), tol=1e-6)
        R.add(D, f"@int(x,0,1)(@int(y,x,1)(((sin({k}y))/(y))))", ("値", (1 - mp.cos(k)) / k), tol=1e-6)
        R.add(D, f"@int(x,0,∞)(@int(y,0,x)(e^(-{k}x)))", ("値", mp.mpf(1) / k ** 2), tol=1e-6)
        R.add(D, f"@int(x,0,1)(@int(y,0,1)(((1)/(x+y))^({k})))", {1: ("値", 2 * mp.log(2))}.get(k, ("発散", 1)), tol=1e-6)
        R.add(D, f"@int(x,0,1)(@int(y,0,1)(floor({k+1}x*y)))", ("値", mp.nsum(lambda i: 1 - i / (k + 1) + i / (k + 1) * mp.log(i / mp.mpf(k + 1)), [1, k + 1])), tol=1e-6)
        R.add(D, f"@intset((x,y,z),x^(2)+y^(2)+z^(2)<={k*k}; {{d_x}},{{d_y}},{{d_z}})(z^(2))", ("値", 4 * mp.pi * mp.mpf(k) ** 5 / 15), tol=1e-6)


def hard_series(R, rng, n):
    """比べる判定のすぐ際・符号の並びの落とし穴"""
    for _ in range(n):
        k, m = rng.randint(1, 5), rng.randint(1, 4)
        K = "級数・難しい形"
        put = lambda src, a, v, **o: R.add(K, f"@sum(n,{a},∞)({text(src)})", v, **o)
        put(f"(-1)**n/(sqrt(n)+(-1)**n)", 2, ("発散", -1))
        put(f"(-1)**n/(n+(-1)**n)", 2, ("値", mp.nsum(lambda i: 1 / (2 * i + 1) - 1 / (2 * i), [1, inf])))
        put(f"{k}/(n*ln(n)**2)", 2, ("値", k * mp.mpf("2.10974280123689197447925719761")))
        put(f"{k}/(n*ln(n))", 2, ("発散", 1))
        put(f"n**(-1-1/n)", 1, ("発散", 1))
        put(f"(1-1/n)**(n**2)", 1, ("値", sum((1 - mp.mpf(1) / i) ** (i * i) for i in range(2, 120))))
        put(f"n**(1/n)-1", 1, ("発散", 1))
        put(f"e-(1+1/n)**n", 1, ("発散", 1))
        put(f"1-cos({k}/n)", 1, ("値", mp.nsum(lambda i: 2 * mp.sin(k / (2 * i)) ** 2, [1, inf])))
        put(f"tan(1/(n+{k}))", 1, ("発散", 1))
        put(f"abs(sin(n))/n", 1, ("発散", 1))
        put(f"sin(n)**2/n", 1, ("発散", 1))
        put(f"cos(n*pi)/n", 1, ("値", -mp.log(2)))
        put(f"sin(n*pi/2)/n", 1, ("値", mp.pi / 4))
        put(f"cos(n*pi/3)/n", 1, ("値", mp.mpf(0)))
        put(f"cos({k}*n)/n", 1, ("値", -mp.log(2 * mp.sin(mp.mpf(k) / 2))))
        put(f"sin({k}*n)/n**2", 1, ("値", mp.clsin(2, k)))
        put(f"ln(n)/n**2", 1, ("値", -mp.zeta(2, derivative=1)))
        put(f"(-1)**n*ln(n)/n", 1, ("値", mp.euler * mp.log(2) - mp.log(2) ** 2 / 2))
        put(f"(ln(n+1)-ln(n))/n", 1, ("値", mp.nsum(lambda i: mp.log(1 + 1 / i) / i, [1, inf])))
        put(f"1/n-ln(1+1/n)", 1, ("値", +mp.euler))
        put(f"(sqrt(n+1)-sqrt(n))/n", 1, ("値", mp.nsum(lambda i: (mp.sqrt(i + 1) - mp.sqrt(i)) / i, [1, inf], method="e")))
        put(f"(-1)**(n*(n+1)/2)/n", 1, ("値", -mp.pi / 4 - mp.log(2) / 2))
        put(f"1/(floor(n/2)+1)**2", 0, ("値", mp.pi ** 2 / 3))
        put(f"(n+{k})/fact(n)", 0, ("値", mp.e * (1 + k)))
        put(f"fact(n)/({k}**n)", 0, ("発散", 1))
        put(f"n**{m}*exp(-{k}*n)", 1, ("値", mp.polylog(-m, mp.exp(-k))))
        put(f"exp(-sqrt(n))", 1, ("値", mp.nsum(lambda i: mp.exp(-mp.sqrt(i)), [1, inf], method="e")))
        put(f"1/(n**{m}*(n+{k})**{m})" if m > 1 else f"1/(n**2*(n+{k}))", 1, ("値", mp.nsum(lambda i: 1 / (i ** m * (i + k) ** m) if m > 1 else 1 / (i * i * (i + k)), [1, inf])))
        put(f"1/(4*n**2-1)", 1, ("値", mp.mpf(1) / 2))
        put(f"n/(n**4+4)", 1, ("値", mp.mpf(3) / 8))
        put(f"1/((n+{k})*sqrt(n)+n*sqrt(n+{k}))", 1, ("値", sum(1 / mp.sqrt(i) for i in range(1, k + 1)) / k))
        put(f"arctan({2}/n**2)", 1, ("値", 3 * mp.pi / 4))
        put(f"binom(n+{k},{k})/2**n", 0, ("値", mp.mpf(2) ** (k + 1)))
        put(f"(-1)**n*binom(2*n,n)/4**n", 0, ("値", 1 / mp.sqrt(2)))
        D = "二重級数"
        R.add(D, f"@sum(n,1,∞)(@sum(j,1,n)(((1)/({k+1}^(n)))))", ("値", mp.mpf(k + 1) / k ** 2))
        R.add(D, f"@sum(n,1,∞)(@sum(j,1,∞)(((1)/((n+j)^({k+2})))))", ("値", mp.zeta(k + 1) - mp.zeta(k + 2)), tol=1e-6)
        R.add(D, f"@sum(n,1,∞)(((@sum(j,1,n)(((1)/(j))))/(n*2^(n))))", ("値", mp.pi ** 2 / 12))
        R.add(D, f"@sum(n,1,∞)(((@sum(j,1,n)(((1)/(j))))/(n^(2))))", ("値", 2 * mp.zeta(3)))
        for a, b in (("@sum(n,0,∞)((-1)^(n))", "((1)/(2))"), ("@sum(n,1,∞)(n)", "-((1)/(12))"), ("@int(x,-1,1)(((1)/(x)))", "0"), ("@int(x,0,∞)(cos(x))", "0"), ("@int(x,-∞,∞)(((2x)/(1+x^(2))))", "0"), ("@sum(n,1,∞)(((1)/(n)))", f"{k+9}")):
            R.add("値の無いものの主張", f"{a}={b}", ("真偽", False))


def hard_limits(R, rng, n):
    """数列と関数で違う極限・大きい定数・ゆっくりした収束・平らな関数"""
    for _ in range(n):
        k, m, j = rng.randint(1, 5), rng.randint(1, 4), rng.randint(3, 8)
        A, B = mp.mpf(k), mp.mpf(m)
        K = "極限・難しい形"
        put = lambda src, p, v, **o: R.add(K, f"@lim(x,{p})({text(src)})", v, **o)
        seq = lambda src, v, **o: R.add(K, f"@seqlim(n,∞)({text(src)})", v, **o)
        big = 10 ** j
        zero, one, none = ("値", mp.mpf(0)), ("値", mp.mpf(1)), ("無い", 0)
        put(f"{k}*x/(x+{big})", "∞", ("値", A))
        put(f"sin({big}*x)/x", 0, ("値", mp.mpf(big)))
        put(f"(exp(x/{big})-1)/x", 0, ("値", 1 / mp.mpf(big)))
        put(f"tanh(x/{big})", "∞", one)
        put(f"x/(sqrt(x**2+{big}))", "∞", one)
        put(f"exp(-1/x**2)/x**{k}", 0, zero)
        put(f"x*sin(x)/(x**2+{k})", "∞", zero)
        put(f"x**2*sin({k}/x)/sin(x)", 0, zero)
        put(f"(1+{k}*sin(x))**({m}/x)", 0, ("値", mp.exp(A * B)))
        put(f"floor(x)/({k}*x)", "∞", ("値", 1 / A))
        put(f"x-floor(x)", "∞", none)
        put(f"x*floor({k}/x)", 0, ("値", A))
        put(f"sin(pi*x)", "∞", none)
        seq(f"sin(pi*n)", zero)
        seq(f"sin(pi*sqrt(n**2+{k}))", zero)
        seq(f"sin(pi*sqrt(n**2+n))", none)
        seq(f"cos(2*pi*n/{k+1})", none)
        seq(f"cos(2*pi*n)+{k}/n", one)
        seq(f"(2+sin(n))**(1/n)", one)
        seq(f"n**({k}/n)", one)
        seq(f"n**({k}/ln(n))", ("値", mp.exp(A)))
        seq(f"(1+{k}/n)**(n**2)*exp(-{k}*n)", ("値", mp.exp(-A * A / 2)))
        seq(f"fact(n)/(n**n*exp(-n)*sqrt(n))", ("値", mp.sqrt(2 * mp.pi)))
        seq(f"n*(1-{k}/n)**n", ("発散", 1))
        seq(f"{k}**n/fact(n)", zero)
        seq(f"(1+1/n**2)**n", one)
        seq(f"n**2*(1-cos({k}/n))", ("値", A * A / 2))
        seq(f"(n+{k})**(1/3)-n**(1/3)", zero)
        seq(f"(n+{k})**(2/3)-n**(2/3)", zero)
        seq(f"n**(1/3)*((n+{k})**(2/3)-n**(2/3))", ("値", 2 * A / 3))
        seq(f"(-1)**n*sin({k}/n)", zero)
        seq(f"((-1)**n+{k})/2", none)
        seq(f"sin(n)/ln(n+1)", zero, tol=1e-6)
        seq(f"ln(n)/ln(n+{big})", one)
        seq(f"ln(ln(n))/ln(n)", zero)
        R.add(K, "@lim(x,0,1)(x^(x^(x)))", zero)
        R.add(K, "@lim(x,0,1)((x^(x))^(x))", one)
        R.add(K, "@lim(x,((pi)/(4)))((tan(x))^(tan(2x)))", ("値", mp.exp(-1)))
        R.add(K, "@lim(x,1,-1)(((arccos(x))/(sqrt(1-x))))", ("値", mp.sqrt(2)))
        put(f"ln(1+exp({k}*x))/x", "∞", ("値", A))
        put(f"ln(1+exp({k}*x))/x", "-∞", zero)
        put(f"x**(1/x)", "∞", one)
        put(f"(x+{k})**(1+1/x)-x**(1+1/(x+{k}))", "∞", ("値", A))
        put(f"ln(x)-ln(x+sin(x))", "∞", zero)
        put(f"(3*x+sin(x))/(x+cos(x))", "∞", ("値", mp.mpf(3)))
        put(f"exp(sin(x))/x", "∞", zero)
        put(f"x*(2+sin(x))", "∞", ("発散", 1))
        put(f"x*(1+sin(x))", "∞", none)
        put(f"x+{k}*cos(x)", "-∞", ("発散", -1))
        put(f"(1/sin(x)**2-1/x**2)*{k}", 0, ("値", A / 3))
        put(f"(sin(tan(x))-tan(sin(x)))/x**7", 0, ("値", mp.mpf(-1) / 30))
        put(f"(cos(sin(x))-cos(x))/x**4", 0, ("値", mp.mpf(1) / 6))
        put(f"(exp(x)-exp(sin(x)))/x**3", 0, ("値", mp.mpf(1) / 6))
        put(f"((1+x)**(1/x)-e)/x", 0, ("値", -mp.e / 2))
        put(f"(abs({k}+x)-abs({k}-x))/x", 0, ("値", mp.mpf(2)))
        put(f"x**2*(exp(1/x)-exp(1/(x+{k})))", "∞", ("値", A))
        put(f"cos(1/x)*x**2", "∞", ("発散", 1))
        put(f"sqrt(x**2+{k}*x)-sqrt(x**2-{m}*x)", "∞", ("値", (A + B) / 2))
        put(f"sqrt(x**2+{k}*x)-sqrt(x**2-{m}*x)", "-∞", ("値", -(A + B) / 2))
        # 積分・和を中に持つ極限
        I = "積分・和の極限"
        R.add(I, f"@lim(x,0)(((@int(t,0,x)(sin({k}t^(2))))/(x^(3))))", ("値", A / 3), tol=1e-6)
        R.add(I, f"@lim(x,∞)(((@int(t,0,x)(e^(t^(2))))/(((e^(x^(2)))/(x)))))", ("値", mp.mpf(1) / 2), tol=1e-6)
        R.add(I, f"@lim(x,∞)(((@int(t,0,x)(abs(sin(t))))/(x)))", ("値", 2 / mp.pi), tol=1e-6)
        R.add(I, f"@lim(h,0)(((@int(t,{k},{k}+h)(e^(t)))/(h)))", ("値", mp.exp(k)), tol=1e-6)
        R.add(I, f"@seqlim(n,∞)(@int(x,0,{k})(((sin(n*x))/(x))))", ("値", mp.pi / 2), tol=1e-6)
        R.add(I, f"@seqlim(n,∞)(@int(x,0,1)(n^(2)*x*e^(-n*x)))", one, tol=1e-6)
        R.add(I, f"@seqlim(n,∞)(@int(x,0,pi)((sin(n*x))^(2)))", ("値", mp.pi / 2), tol=1e-6)
        R.add(I, f"@seqlim(n,∞)(@int(x,0,n)((1-((x)/(n)))^(n)*e^(((x)/({k+1})))))", ("値", mp.mpf(k + 1) / k), tol=1e-6)
        R.add(I, f"@seqlim(n,∞)(@sum(j,1,n)(((1)/(sqrt(n^(2)+{k}j)))))", one, tol=1e-6)
        R.add(I, f"@seqlim(n,∞)(@sum(j,1,n)(((n)/(n^(2)+j^(2)))))", ("値", mp.pi / 4), tol=1e-6)
        R.add(I, f"@seqlim(n,∞)(((@sum(j,1,n)(sqrt(j)))/(n*sqrt(n))))", ("値", mp.mpf(2) / 3), tol=1e-6)
        R.add(I, f"@seqlim(n,∞)(((@sum(j,1,n)(ln(j)))/(n*ln(n))))", one, tol=1e-6)


def singular_regions(R, rng, n):
    """1 点・縁・直線で大きくなる中身の、領域の積分。半径・中心・指数を変える"""
    K = "領域の積分・大きくなる中身"
    pi = mp.pi
    for _ in range(n):
        r, a, b = rng.randint(1, 3), rng.randint(-2, 2), rng.randint(-2, 2)
        num, den = rng.choice([(1, 4), (1, 2), (3, 4), (9, 10), (1, 1), (5, 4), (2, 1)])
        p = mp.mpf(num) / den
        x = f"(x-({a}))" if a else "x"
        y = f"(y-({b}))" if b else "y"
        s = f"({x}^(2)+{y}^(2))"
        disc = f"@intset((x,y),{x}^(2)+{y}^(2)<={r*r}; {{d_x}},{{d_y}})"
        half = f"@intset((x,y),{x}^(2)+{y}^(2)<={r*r},{y}>=0; {{d_x}},{{d_y}})"
        put = lambda row, v: R.add(K, row, v, tol=1e-6)
        ok = p < 1
        whole = pi * mp.mpf(r) ** (2 - 2 * p) / (1 - p) if ok else 0
        put(f"{disc}(((1)/({s}^((({num})/({den}))))))", ("値", whole) if ok else ("発散", 1))
        put(f"{half}(((1)/({s}^((({num})/({den}))))))", ("値", whole / 2) if ok else ("発散", 1))
        put(f"{disc}(((-1)/(({r*r}-{s})^((({num})/({den}))))))", ("値", -whole) if ok else ("発散", -1))
        put(f"{disc}(ln{s})", ("値", 2 * pi * (mp.mpf(r) ** 2 * mp.log(r) - mp.mpf(r) ** 2 / 2)))
        put(f"{disc}((({x})/({s})))", ("値", mp.mpf(0)))
        put(f"{disc}(((abs({x}))/({s})))", ("値", mp.mpf(4 * r)))
        # |x − c|^{-p}: ∫ |u|^{-p} 2√(r² − u²) du
        put(f"{disc}(((1)/(abs({x})^((({num})/({den}))))))", ("値", 2 * mp.mpf(r) ** (2 - p) * mp.beta((1 - p) / 2, 1.5)) if ok else ("発散", 1))
        box = f"@intset((x,y),{a}<=x<={a+1},{b}<=y<={b+1}; {{d_x}},{{d_y}})"
        put(f"{box}(((1)/(sqrt{s})))", ("値", 2 * mp.log(1 + mp.sqrt(2))))
        put(f"{box}(((1)/({s})))", ("発散", 1))
        put(f"{box}(((1)/({x}+{y})))", ("値", 2 * mp.log(2)))
        ball = f"@intset((x,y,z),x^(2)+y^(2)+z^(2)<={r*r}; {{d_x}},{{d_y}},{{d_z}})"
        t = "(x^(2)+y^(2)+z^(2))"
        put(f"{ball}(((1)/({t}^((({num})/({den}))))))", ("値", 4 * pi * mp.mpf(r) ** (3 - 2 * p) / (3 - 2 * p)) if 2 * p < 3 else ("発散", 1))
        put(f"{ball}(((1)/(sqrt({r*r}-{t}))))", ("値", pi ** 2 * r * r))
        far = f"@intset((x,y),x^(2)+y^(2)>={r*r}; {{d_x}},{{d_y}})"
        e = 1 + mp.mpf(num) / den
        put(f"{far}(((1)/((x^(2)+y^(2))^((({num+den})/({den}))))))", ("値", pi * mp.mpf(r) ** (2 - 2 * e) / (e - 1)))
        put(f"{far}(((1)/((x^(2)+y^(2))^((({num})/({den}))))))", ("値", pi * mp.mpf(r) ** (2 - 2 * p) / (p - 1)) if p > 1 else ("発散", 1))


PLAN = {
    "definite": 150, "bumpy": 220, "rational": 160, "improper": 260, "double": 60, "paths": 45, "primitives": 420, "limits": 110, "sums": 110, "claims": 40, "odes": 150, "functions": 40, "for_all": 8, "sequences": 28, "singular": 32, "expansions": 90, "products": 110, "systems": 40, "hard_integrals": 12, "hard_series": 12, "hard_limits": 16, "singular_regions": 12,
}


def family(job):
    seed, name, part, n = job
    R = Rows(seed)
    globals()[name](R, random.Random(f"{seed}-{name}-{part}"), n)
    return R.list


def build(seed):
    """種類ごとに 4 つに分けて並べて作る。答えの計算が重いので、同じ種と台本なら前の結果を使う"""
    with open(__file__, "rb") as f:
        key = hashlib.sha256(f.read().split(b"# ---- judge")[0]).hexdigest()[:16]
    cache = os.path.join(HERE, "..", "target", f"check_calculus-{seed}-{key}.pickle")
    if os.path.exists(cache):
        with open(cache, "rb") as f:
            return pickle.load(f)
    jobs = [(seed, name, part, -(-n // 4)) for part in range(4) for name, n in PLAN.items()]
    with multiprocessing.Pool() as pool:
        lists = pool.map(family, jobs, chunksize=1)
    R = Rows(seed)
    for c in sorted((c for l in lists for c in l), key=lambda c: c["kind"]):
        R.add(**c)
    with open(cache, "wb") as f:
        pickle.dump(R.list, f)
    return R.list


# ---- judge
# ---------------------------------------------------------------- 答え合わせ

def number(s):
    try:
        return mp.mpf(s)
    except (ValueError, TypeError):
        return None


def close(v, w, tol):
    if mp.isinf(w):
        return v == w
    return mp.isfinite(v) and abs(v - w) <= tol * (1 + abs(w))


def judge_number(case, out):
    """（結果, 詳しく）。結果: 合・違・未・誤"""
    status, latex, re_, im_, why, v, vi, kind, note = out
    want = case["want"]
    tol = case.get("tol", 1e-8)
    got = []
    if status in ("found", "guess"):
        got.append(("厳密", number(re_), number(im_) or 0))
        try:
            w = tex(latex)({})
            got.append(("LaTeX", mp.re(w), mp.im(w)))
        except (Unreadable, ZeroDivisionError, ValueError, TypeError, KeyError):
            pass
    if v not in ("err", "panic") and number(v) is not None:
        got.append(("値", number(v), number(vi)))
    if status == "panic" or v == "panic" or kind == "panic":
        return "止", "panic"
    if want[0] == "値":
        w = want[1]
        for n, r, i in got:
            if r is None:
                continue
            t = 1e-9 if n != "値" else max(tol, 1e-6)
            if mp.isnan(r):
                continue
            if not close(r, w, t) or abs(i) > t * (1 + abs(r)):
                return "違", f"{n} {mp.nstr(r, 12)} ≠ {mp.nstr(w, 12)}"
        if status == "notexist":
            return "違", f"存在しない（{why}） ≠ {mp.nstr(w, 12)}"
        if ("発散して値なし" in kind or "存在しない" in kind) and not mp.isinf(w):
            return "違", f"{kind} ≠ {mp.nstr(w, 12)}"
        if any(r is not None and not mp.isnan(r) for _, r, _ in got):
            return "合", ""
        return "未", f"{status} {why} | {kind}"
    # 発散・極限が無い
    if want[0] == "無い" and all(i for _, _, i in got):
        return "合", ""
    for n, r, i in got:
        if r is None or mp.isnan(r):
            continue
        if not mp.isinf(r) or want[1] == 0 or mp.sign(r) != want[1]:
            return "違", f"{n} {latex} {mp.nstr(r, 12)} ≠ 発散 {want[1]}"
    if status == "found" and not (want[1] and latex == ("\\infty" if want[1] > 0 else "-\\infty")):
        return "違", f"{latex} ≠ 発散 {want[1]}"
    head = kind + why
    for bad, s in (("+∞", 1), ("−∞", -1), ("-∞", -1)):
        if f"{bad} に発散" in head and want[1] not in (s,) and case["kind"] != "極限":
            return "違", f"{head} ≠ 発散 {want[1]}"
    return ("合", "") if "発散" in head or "存在" in head or "振動" in head or "∞" in head or status == "found" else ("未", f"{status} {why} | {kind}")


def judge_claim(case, out):
    kind = out[7]
    if kind == "panic":
        return "止", "panic"
    truth = case["want"][1]
    if kind.startswith("成り立つ（真）"):
        return ("合", "") if truth else ("違", kind)
    if kind.startswith("成り立たない（偽）"):
        return ("違", kind) if truth else ("合", "")
    # 座標を使う等式は、恒等式かどうかの文で答える
    if "恒等式としては偽" in kind:
        return ("違", kind) if truth else ("合", "")
    if "恒等式" in kind:
        return ("合", "") if truth else ("違", kind)
    return "未", kind


def judge_primitive(case, out):
    status, latex = out[0], out[1]
    if status == "panic":
        return "止", "panic"
    if status not in ("found", "guess"):
        return "未", f"{status} {out[4]}"
    f = fn(case["want"][1], "x")
    try:
        F = tex(latex.replace("+C", ""), ("x",))
    except Unreadable as e:
        return "読", str(e)
    done = 0
    for x in [mp.mpf(s) for s in ("-7.31", "-3.27", "-2.13", "-1.41", "-0.73", "-0.31", "0.17", "0.43", "0.83", "1.21", "1.87", "2.63", "3.39", "4.71", "5.53", "7.9", "11.3")]:
        try:
            w = f(x)
            if mp.im(w) != 0 or not mp.isfinite(w):
                continue
        except (ZeroDivisionError, ValueError):
            continue
        try:
            d = mp.diff(lambda t: F({"x": t}), x, h=mp.mpf(10) ** -10)
        except (ZeroDivisionError, ValueError) as e:
            return "違", f"x={x} で定義されない: {latex}"
        if abs(d - w) > 1e-7 * (1 + abs(w)):
            return "違", f"x={x}: 微分 {mp.nstr(d, 8)} ≠ {mp.nstr(w, 8)}: {latex}"
        done += 1
    # 折れ目で跳ばないか（区間の上の原始関数なら連続）
    return ("合", "") if done else ("未", "調べる点が無い")


def solutions(latex):
    """『y=…,\\ y=…』と、括弧の一般解を分ける"""
    head = latex.split("\\quad\\left(\\text{一般解")[0]
    return [s for s in re.split(r",\\ (?=[xy])", head)]


def judge_ode(case, out):
    status, latex = out[0], out[1]
    _, order, f, ic = case["want"]
    if status == "panic":
        return "止", "panic"
    if status not in ("found", "guess"):
        return "未", f"{status} {out[4]}"
    g = fn(f, "x", "y", "z") if order == 2 else fn(f, "x", "y")
    names = ("x", "y", "C_1", "C_2")
    checked = 0
    if ic and "一般解" not in latex and "C_1" in latex:
        return "未", f"一般解だけ: {latex}"
    for s in solutions(latex):
        s = re.sub(r"\\ *\\left\(.*?\\text\{.*$", "", s)
        lhs, eq, rhs = s.partition("=")
        if not eq:
            return "読", s
        try:
            L, G = tex(lhs, names), tex(rhs, names)
        except Unreadable as e:
            return "読", str(e)
        many = "pm" in s
        if lhs.strip() == "y" and "y" not in re.sub(r"\\[a-zA-Z]+", "", rhs):
            Y = lambda x, C: G({"x": x, "C_1": C[0], "C_2": C[1]})
            if ic:
                x0, y0 = ic
                try:
                    vals = [Y(mp.mpf(x0), (0, 0))] + ([mp.diff(lambda t: Y(t, (0, 0)), x0)] if order == 2 else [])
                except (ZeroDivisionError, ValueError):
                    try:
                        vals = [Y(mp.mpf(x0) + mp.mpf(10) ** -12, (0, 0))]
                    except (ZeroDivisionError, ValueError):
                        return "違", f"初期の点で定義されない: {latex}"
                for u, w in zip(vals, y0):
                    if abs(u - w) > 1e-6 * (1 + abs(w)):
                        return "違", f"初期値 {mp.nstr(u, 8)} ≠ {w}: {latex}"
            for C in [(mp.mpf("0.7"), mp.mpf("-1.3")), (mp.mpf("-0.6"), mp.mpf("0.4")), (mp.mpf("2.1"), mp.mpf("0.9"))]:
                near = [mp.mpf(ic[0]) + mp.mpf(d) for d in ("0.05", "0.11", "-0.07", "0.4", "1.1", "-0.6")] if ic else [mp.mpf(t) for t in ("-2.3", "-1.1", "-0.4", "0.3", "0.9", "1.7", "2.6")]
                for x in near:
                    try:
                        y = Y(x, C)
                        d1 = mp.diff(lambda t: Y(t, C), x, h=mp.mpf(10) ** -9)
                        d2 = mp.diff(lambda t: Y(t, C), x, 2, h=mp.mpf(10) ** -7) if order == 2 else d1
                        if max(abs(mp.im(v)) for v in (y, d1, d2)) > 1e-12 or not mp.isfinite(y):
                            continue
                        w = g(x, y, d1) if order == 2 else g(x, y)
                        if mp.im(w) != 0:
                            continue
                    except (ZeroDivisionError, ValueError, OverflowError):
                        continue
                    if abs(d2 - w) > 1e-6 * (1 + abs(w) + abs(d1) + abs(y)):
                        return "違", f"x={mp.nstr(x, 5)} C={mp.nstr(C[0], 3)},{mp.nstr(C[1], 3)}: {mp.nstr(d2, 8)} ≠ {mp.nstr(w, 8)}: {latex}"
                    checked += 1
        elif order == 1:
            H = lambda x, y, C: L({"x": x, "y": y, "C_1": C}) - G({"x": x, "y": y, "C_1": C})
            if ic:
                try:
                    if abs(H(mp.mpf(ic[0]), mp.mpf(ic[1][0]), 0)) > 1e-8:
                        return "違", f"初期値が合わない: {latex}"
                except (ZeroDivisionError, ValueError):
                    pass
            if ic:
                x0, y0 = mp.mpf(ic[0]), mp.mpf(ic[1][0])
                for d in ("0.03", "-0.02", "0.06"):
                    try:
                        x = x0 + mp.mpf(d)
                        y = mp.findroot(lambda t: H(x, t, 0), y0 + mp.mpf(d) * g(x0, y0))
                        fx, fy = mp.diff(lambda t: H(t, y, 0), x), mp.diff(lambda t: H(x, t, 0), y)
                        w = g(x, y)
                        if mp.im(y) != 0:
                            continue
                    except (ZeroDivisionError, ValueError):
                        continue
                    if abs(fx + fy * w) > 1e-7 * (1 + abs(fx) + abs(fy)):
                        return "違", f"({x},{y}): {latex}"
                    checked += 1
                continue
            for x, y in [(mp.mpf(a), mp.mpf(b)) for a in ("-1.3", "0.4", "0.8", "1.9") for b in ("-1.7", "-0.6", "0.35", "0.75", "1.6")]:
                try:
                    c0, c1 = H(x, y, mp.mpf(0)), H(x, y, mp.mpf(1))
                    C = c0 / (c0 - c1)
                    if abs(H(x, y, C)) > 1e-15 or mp.im(C) != 0:
                        continue
                    fx, fy = mp.diff(lambda t: H(t, y, C), x), mp.diff(lambda t: H(x, t, C), y)
                    w = g(x, y)
                    if mp.im(w) != 0 or mp.im(fx) != 0 or mp.im(fy) != 0:
                        continue
                except (ZeroDivisionError, ValueError):
                    continue
                if abs(fx + fy * w) > 1e-7 * (1 + abs(fx) + abs(fy)):
                    return "違", f"({x},{y}): {latex}"
                checked += 1
    return ("合", "") if checked else ("読", f"確かめる点が無い: {latex}")


def judge_system(case, out):
    status, latex = out[0], out[1]
    _, (a, b, c, d, F), ic = case["want"]
    if status == "panic":
        return "止", "panic"
    if status not in ("found", "guess"):
        return "未", f"{status} {out[4]}"
    if ic and "C_1" in latex.split("\\quad\\left(\\text{一般解")[0]:
        return "未", f"一般解だけ: {latex}"
    parts = solutions(latex)
    if len(parts) != 2:
        return "読", latex
    try:
        X, Y = (tex(p.partition("=")[2], ("t", "C_1", "C_2")) for p in parts)
    except Unreadable as e:
        return "読", str(e)
    f = fn(F, "t")
    for c1, c2 in ((mp.mpf("0.7"), mp.mpf("-1.3")), (mp.mpf("-0.4"), mp.mpf("0.6"))):
        x, y = (lambda t, g=g: g({"t": t, "C_1": c1, "C_2": c2}) for g in (X, Y))
        if ic and max(abs(x(mp.mpf(0)) - ic[0]), abs(y(mp.mpf(0)) - ic[1])) > 1e-9:
            return "違", f"初期値: {latex}"
        for t in (mp.mpf("0.31"), mp.mpf("-0.77"), mp.mpf("1.3")):
            e1 = mp.diff(x, t) - (a * x(t) + b * y(t) + f(t))
            e2 = mp.diff(y, t) - (c * x(t) + d * y(t))
            if max(abs(e1), abs(e2)) > 1e-7 * (1 + abs(x(t)) + abs(y(t))):
                return "違", f"t={t}: {latex}"
    return "合", ""


def judge(case, out):
    if out[0] == "TIMEOUT":
        return "遅", ""
    if out[0] == "CRASH":
        return "止", "プロセスが落ちた"
    return {"値": judge_number, "発散": judge_number, "無い": judge_number, "真偽": judge_claim, "原始": judge_primitive, "解": judge_ode, "系": judge_system}[case["want"][0]](case, out)


# ---------------------------------------------------------------- エンジンに流す

def run(rows, limit=float(os.environ.get("ANSWER_LIMIT", 20)), workers=int(os.environ.get("ANSWER_WORKERS", 4))):
    todo, out = queue.Queue(), [None] * len(rows)
    for i, r in enumerate(rows):
        todo.put((i, r))
    def work():
        p = None
        while True:
            try:
                i, r = todo.get_nowait()
            except queue.Empty:
                break
            if p is None:
                p = subprocess.Popen([PROBE], stdin=subprocess.PIPE, stdout=subprocess.PIPE, stderr=subprocess.DEVNULL)
            try:
                p.stdin.write((r + "\n").encode())
                p.stdin.flush()
                ready, _, _ = select.select([p.stdout], [], [], limit)
                line = p.stdout.readline().decode() if ready else None
            except BrokenPipeError:
                line = ""
            if line:
                out[i] = line.rstrip("\n").split("\t")
            else:
                out[i] = ["TIMEOUT" if line is None else "CRASH"] + [""] * 8
                p.kill()
                p.wait()
                p = None
        if p:
            p.stdin.close()
            p.wait()
    ts = [threading.Thread(target=work) for _ in range(workers)]
    [t.start() for t in ts]
    [t.join() for t in ts]
    return out


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("--seed", type=int, default=5)
    ap.add_argument("--only", default="")
    ap.add_argument("--out", default="")
    ap.add_argument("--rows", action="store_true")
    o = ap.parse_args()
    cases = [c for c in build(o.seed) if not o.only or any(k in c["kind"] for k in o.only.split(","))]
    if o.rows:
        for c in cases:
            print(c["kind"], c["row"], c["want"], sep="\t")
        return
    outs = run([c["row"] for c in cases])
    table, lines = {}, []
    with multiprocessing.Pool() as pool:
        judged = pool.starmap(judge, zip(cases, outs), chunksize=20)
    for c, (got, why) in zip(cases, judged):
        table.setdefault(c["kind"], {}).setdefault(got, 0)
        table[c["kind"]][got] += 1
        lines.append("\t".join([got, c["kind"], c["row"], why.replace("\n", " ")]))
    if o.out:
        with open(o.out, "w") as f:
            f.write("\n".join(lines) + "\n")
    marks = "合違止遅未読"
    print("種類", *marks, sep="\t")
    total = dict.fromkeys(marks, 0)
    for k, t in table.items():
        print(k, *(t.get(m, 0) for m in marks), sep="\t")
        for m in marks:
            total[m] += t.get(m, 0)
    print("全部", *total.values(), sep="\t")


if __name__ == "__main__":
    main()
