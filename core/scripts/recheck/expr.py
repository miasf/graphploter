r"""計算エンジンの文を、定義に近い計算だけで数にする読み手（エンジンの段は 1 つも呼ばない）。

- 積分: 区間の分け方の違う 2 通りの求積（二重指数型と Gauss–Legendre）が合ったときだけ値とする
- 級数: 部分和と、残りを加速した値 2 通りが合ったときだけ
- 極限: 近づけた点の列が、間隔を 10 倍ずつ詰めて落ち着いたときだけ
- 微分: 差分
- 読めない書き方は Unread、値が決められないときは Unsure を投げる（「検算できた」に数えない）
"""
import re
import mpmath as mp

inf = mp.inf


class Unread(Exception):
    """この読み手が読めない書き方"""


class Unsure(Exception):
    """読めたが、数値では値を決められない（遅い収束・振動・尖った所）"""


class NoValue(Exception):
    """定義の外（0 で割る・負の数の対数など）"""


def _log(x):
    if x == 0:
        raise NoValue("ln 0")
    return mp.log(x)


def _real(f, low=None, high=None):
    """実数の関数。定義域の外は値なし"""
    def g(x):
        if mp.im(x) == 0:
            x = mp.re(x)
            if (low is not None and x < low) or (high is not None and x > high):
                raise NoValue("定義域の外")
        return f(x)
    return g


FUNCS = {
    "sin": mp.sin, "cos": mp.cos, "tan": mp.tan, "cot": mp.cot, "sec": mp.sec, "csc": mp.csc,
    "sinh": mp.sinh, "cosh": mp.cosh, "tanh": mp.tanh, "coth": mp.coth, "sech": mp.sech, "csch": mp.csch,
    "arcsin": _real(mp.asin, -1, 1), "arccos": _real(mp.acos, -1, 1), "arctan": mp.atan,
    "arsinh": mp.asinh, "arcosh": _real(mp.acosh, 1), "artanh": _real(mp.atanh, -1, 1),
    "asin": _real(mp.asin, -1, 1), "acos": _real(mp.acos, -1, 1), "atan": mp.atan,
    "exp": mp.exp, "ln": _log, "log": lambda x: _log(x) / mp.log(10), "sqrt": mp.sqrt, "abs": abs,
    "floor": mp.floor, "ceil": mp.ceil, "sign": mp.sign, "sgn": mp.sign, "Gamma": mp.gamma, "gamma": mp.gamma, "zeta": mp.zeta,
    "erf": mp.erf, "erfc": mp.erfc, "Re": mp.re, "Im": mp.im, "arg": mp.arg, "conj": mp.conj, "round": mp.nint,
}
TWO = {
    "max": lambda *a: max(a), "min": lambda *a: min(a), "nCr": lambda n, k: mp.binomial(n, k), "nPr": lambda n, k: mp.ff(n, k),
    "gcd": lambda *a: mp.mpf(_fold(_gcd, a)), "lcm": lambda *a: mp.mpf(_fold(_lcm, a)), "mod": lambda a, b: a - b * mp.floor(a / b),
    "surd": lambda x, n: mp.sign(x) * mp.root(abs(x), int(n)) if int(n) % 2 else mp.root(x, int(n)),
}
WORDS = {"pi": "pi", "theta": "theta"}
GREEK = "alpha beta gamma delta epsilon varepsilon theta lambda mu sigma phi varphi psi omega rho tau xi eta kappa nu chi zeta pi Gamma".split()


def _whole(x):
    if mp.im(x) != 0 or mp.re(x) != mp.floor(mp.re(x)):
        raise NoValue("整数でない")
    return int(mp.re(x))


def _gcd(a, b):
    a, b = abs(_whole(a)), abs(_whole(b))
    while b:
        a, b = b, a % b
    return a


def _lcm(a, b):
    g = _gcd(a, b)
    return 0 if g == 0 else abs(_whole(a) * _whole(b)) // g


def _fold(f, xs):
    v = abs(_whole(xs[0]))
    for x in xs[1:]:
        v = f(v, x)
    return v


TOKEN = re.compile(r"\s+|@[a-z]+|\d+\.\d+|\d+|[A-Za-z]+|\{[^{}]*\}|<=|>=|//|%%|.", re.S)


def tokens(s):
    """語に分ける。英字の続きは、知っている関数・ギリシャ文字の名前を長い順に切り出し、残りは 1 字ずつ"""
    names = sorted([*FUNCS, *TWO, *GREEK], key=len, reverse=True)
    out = []
    for t in TOKEN.findall(s):
        if t.isspace():
            continue
        if t.startswith("{"):
            out.append("n:" + t[1:-1].strip())
            continue
        if not t.isalpha() or not t.isascii():
            out.append(t)
            continue
        word = re.sub("|".join(names), "", t)
        if len(word) >= 4 and re.search("[aeiou]", word):
            raise Unread(f"名前 {t}")
        while t:
            w = next((n for n in names if t.startswith(n)), t[0])
            out.append(w)
            t = t[len(w):]
    return out


CLOSE = {")", "]", "⟧", ",", ";", "", "=", "<", ">", "<=", ">=", "≠", "∧", "∨", "+", "-", "⇒", "⇔", "≤", "≥"}
REL = {"=": lambda a, b: a == b, "<": lambda a, b: a < b, ">": lambda a, b: a > b, "<=": lambda a, b: a <= b, ">=": lambda a, b: a >= b, "≠": lambda a, b: a != b}


class Reader:
    """文 → 文字の表を受け取って値を返す関数"""

    def __init__(self, s, funcs=()):
        self.t, self.i, self.funcs, self.bound = tokens(s), 0, set(funcs), []

    def peek(self, k=0):
        return self.t[self.i + k] if self.i + k < len(self.t) else ""

    def next(self):
        t = self.peek()
        self.i += 1
        return t

    def want(self, x):
        if self.next() != x:
            raise Unread(f"{x} が無い")

    def whole(self):
        v = self.sum()
        if self.peek():
            raise Unread(f"余り {self.peek()}")
        return v

    def cond(self):
        """条件（比較の鎖を ∧・∨・, でつなぐ）"""
        v = self.chain()
        while self.peek() in ("∧", "∨"):
            op, w = self.next(), self.chain()
            v = (lambda e, a=v, b=w: a(e) and b(e)) if op == "∧" else (lambda e, a=v, b=w: a(e) or b(e))
        return v

    def chain(self):
        xs, ops = [self.sum()], []
        while self.peek() in REL:
            ops.append(REL[self.next()])
            xs.append(self.sum())
        if not ops:
            raise Unread("条件")

        def go(e):
            v = [x(e) for x in xs]
            return all(o(a, b) for o, a, b in zip(ops, v, v[1:]))
        return go

    def sum(self):
        neg = False
        if self.peek() in ("+", "-"):
            neg = self.next() == "-"
        v = self.prod()
        f = (lambda e, a=v: -a(e)) if neg else v
        while self.peek() in ("+", "-"):
            op, w = self.next(), self.prod()
            f = (lambda e, a=f, b=w: a(e) + b(e)) if op == "+" else (lambda e, a=f, b=w: a(e) - b(e))
        return f

    def prod(self):
        v = self.unary()
        while True:
            p = self.peek()
            if p in ("*", "·", "×"):
                self.next()
                w = self.unary()
            elif p == "/":
                self.next()
                w = self.unary()
                v = lambda e, a=v, b=w: divide(a(e), b(e))
                continue
            elif p in CLOSE:
                return v
            else:
                w = self.unary()
            v = lambda e, a=v, b=w: a(e) * b(e)

    def unary(self):
        if self.peek() == "-":
            self.next()
            v = self.unary()
            return lambda e: -v(e)
        return self.power()

    def power(self):
        v = self.atom()
        while self.peek() in ("^", "!"):
            if self.next() == "!":
                v = lambda e, a=v: mp.factorial(a(e))
                continue
            if self.peek() == "(" and self.peek(1) == "T" and self.peek(2) == ")" and "T" not in self.bound:
                self.i += 3
                v = lambda e, a=v: turned(a(e))
                continue
            if self.peek() == "-":
                self.next()
                w0 = self.atom()
                w = lambda e, w0=w0: -w0(e)
            else:
                w = self.atom()
            v = lambda e, a=v, b=w: power(a(e), b(e))
        return v

    def args(self):
        """( の後ろから ) まで、コンマで区切った式"""
        out = [self.sum()]
        while self.peek() == ",":
            self.next()
            out.append(self.sum())
        self.want(")")
        return out

    def name(self):
        """番号の付いた名前"""
        p = self.next()
        if p.startswith("n:"):
            p = p[2:]
        if self.peek() == "_":
            self.next()
            q = self.next()
            if q == "(":
                q = ""
                while self.peek() not in (")", ""):
                    q += self.next()
                self.want(")")
            p = f"{p}_{q}"
        return p

    def body(self, var):
        """∫・Σ・lim の中身（積まで）"""
        self.bound.append(var)
        v = self.prod()
        self.bound.pop()
        return v

    def command(self, p):
        if p in ("@det", "@tr", "@rank", "@inv"):
            # 行列の命令は、括弧があってもなくても、次の 1 つに掛かる
            m = self.atom()
            f = {"@det": mp.det, "@tr": lambda a: mp.fsum(a[i, i] for i in range(a.rows)), "@rank": rank, "@inv": inverse}[p]

            def act(e):
                a = m(e)
                if not isinstance(a, mp.matrix):
                    raise Unread("行列でない")
                if p != "@rank" and a.rows != a.cols:
                    raise NoValue("正方行列でない")
                return f(a)
            return act
        self.want("(")
        if p == "@at":
            i = self.i
            # 先に代入する文字を読む: @at(式, x, a)
            f = None
            depth, k = 0, i
            while k < len(self.t) and not (depth == 0 and self.t[k] == ","):
                depth += {"(": 1, "⟦": 1, ")": -1, "⟧": -1}.get(self.t[k], 0)
                k += 1
            var = self.t[k + 1] if k + 1 < len(self.t) else ""
            self.bound.append(var)
            f = self.sum()
            self.bound.pop()
            self.want(",")
            self.next()
            self.want(",")
            a = self.sum()
            self.want(")")
            return lambda e: f({**e, var: a(e)})
        if p in ("@int", "@sum", "@prod", "@lim", "@diff"):
            var = self.name()
            ends = []
            while self.peek() == ",":
                self.next()
                ends.append(self.sum())
            self.want(")")
            f = self.body(var)
            if p == "@int" and not ends:
                # 不定積分: 検算では中身の値を返し、答えの側を微分して比べる（行の全体がこの形のときだけ。corpus.py）
                self.primitive = var
                return lambda e: f({**e, var: e[var]}) if var in e else (_ for _ in ()).throw(Unread(f"文字 {var}"))
            if p == "@int" and len(ends) == 2:
                return lambda e: integral(lambda x: f({**e, var: x}), ends[0](e), ends[1](e))
            if p == "@sum" and len(ends) == 2:
                return lambda e: series(lambda k: f({**e, var: k}), ends[0](e), ends[1](e))
            if p == "@prod" and len(ends) == 2:
                return lambda e: product(lambda k: f({**e, var: k}), ends[0](e), ends[1](e))
            if p == "@lim" and len(ends) in (1, 2):
                side = ends[1] if len(ends) == 2 else (lambda e: 0)
                steps = "@sum" in self.t or "@prod" in self.t
                return lambda e: limit(lambda x: f({**e, var: x}), ends[0](e), int(side(e)), var in "nmkjN", steps)
            if p == "@diff" and len(ends) <= 1:
                def d(e):
                    if var not in e:
                        raise Unread(f"文字 {var}")
                    n = _whole(ends[0](e)) if ends else 1
                    return slope(lambda x: f({**e, var: x}), e[var], n)
                return d
            raise Unread(p)
        if p == "@cases":
            parts, other = [], None
            while True:
                v = self.sum()
                if self.peek() == ",":
                    self.next()
                    parts.append((v, self.cond()))
                else:
                    other = v
                if self.peek() == ";":
                    self.next()
                    continue
                self.want(")")
                break

            def pick(e):
                for v, c in parts:
                    if c(e):
                        return v(e)
                if other is None:
                    raise NoValue("どの場合でもない")
                return other(e)
            return pick
        if p == "@logbase":
            b = self.sum()
            self.want(")")
            x = self.power()
            return lambda e: _log(x(e)) / _log(b(e))
        if p == "@fracpart":
            x = self.sum()
            self.want(")")
            return lambda e: (lambda v: v - mp.floor(v))(x(e))
        raise Unread(p)

    def atom(self):
        p = self.peek()
        if p.startswith("@"):
            self.next()
            return self.command(p)
        if p and p[0].isdigit():
            self.next()
            v = mp.mpf(p)
            return lambda e: v
        if p == "(":
            self.next()
            v = self.sum()
            self.want(")")
            return v
        if p == "⟦":
            self.next()
            rows = [[self.sum()]]
            while self.peek() in (",", ";"):
                if self.next() == ";":
                    rows.append([])
                rows[-1].append(self.sum())
            self.want("⟧")
            if len({len(r) for r in rows}) != 1:
                raise Unread("行列の形")
            return lambda e: mp.matrix([[x(e) for x in r] for r in rows])
        if p == "∞":
            self.next()
            return lambda e: inf
        if p in FUNCS or p in TWO:
            known = p in self.funcs or p in self.bound
            if not known:
                self.next()
                return self.call(p)
        if p and (p.isalpha() or p.startswith("n:")):
            n = self.name()
            primes = 0
            while self.peek() == "'":
                self.next()
                primes += 1
            if n in self.funcs and self.peek() == "(":
                self.next()
                a = self.args()
                if primes:
                    return lambda e: slope(lambda x: apply(e, n, [x]), a[0](e), primes)
                return lambda e: apply(e, n, [x(e) for x in a])
            if primes:
                raise Unread("′")
            if n in self.bound:
                return lambda e: e[n]
            const = {"pi": mp.pi, "e": mp.e, "i": mp.mpc(0, 1)}.get(n)

            def look(e):
                if n in e:
                    return e[n](e) if callable(e[n]) else e[n]
                if const is None:
                    raise Unread(f"文字 {n}")
                return +const
            return look
        raise Unread(p or "終わり")

    def call(self, p):
        k = None
        if self.peek() == "^":
            self.next()
            k = self.atom()
        if self.peek() == "(":
            self.next()
            a = self.args()
        else:
            a = [self.power()]
            while self.peek() not in CLOSE and self.peek() not in ("*", "/", "(", "·") and self.peek() not in FUNCS and not self.peek().startswith("@"):
                b, c = a[0], self.power()
                a = [lambda e, b=b, c=c: b(e) * c(e)]
        f = FUNCS.get(p) if len(a) == 1 else TWO.get(p)
        if p == "abs" and len(a) == 1:
            f = lambda x: mp.det(x) if isinstance(x, mp.matrix) else abs(x)
        if f is None and p in TWO:
            f = TWO[p]
        if f is None:
            raise Unread(p)
        if k is None:
            return lambda e: f(*[x(e) for x in a])
        return lambda e: (_ for _ in ()).throw(Unread("逆関数の書き方")) if k(e) == -1 else f(*[x(e) for x in a]) ** k(e)


def apply(e, n, xs):
    names, body = e["#" + n]
    if len(names) != len(xs):
        raise Unread("引数の数")
    return body({**e, **dict(zip(names, xs))})


def turned(a):
    if not isinstance(a, mp.matrix):
        raise Unread("行列でない")
    return a.T


def rank(a):
    s = mp.svd_c(a.apply(mp.mpc), compute_uv=False)
    return mp.mpf(sum(1 for x in s if x > mp.mpf("1e-10") * (1 + max(s))))


def inverse(a):
    if abs(mp.det(a)) < mp.mpf("1e-12"):
        raise NoValue("逆行列が無い")
    return mp.inverse(a)


def divide(a, b):
    if isinstance(b, mp.matrix):
        raise Unread("行列で割る")
    if b == 0:
        raise NoValue("0 で割る")
    return a / b


def power(a, b):
    if isinstance(a, mp.matrix):
        n = _whole(b)
        return a ** n if n >= 0 else inverse(a) ** -n
    if a == 0 and mp.re(b) <= 0:
        if b == 0:
            return mp.mpf(1)
        raise NoValue("0 の負のべき")
    return a ** b


# ---------------------------------------------------------------- 定義に近い計算

def finite(v):
    if isinstance(v, mp.matrix) or not mp.isfinite(v):
        raise Unsure("大きすぎる値")
    return v


def agree(a, b, tol=mp.mpf("1e-9")):
    return abs(a - b) <= tol * (1 + abs(b))


def _safe(f):
    """端の点でだけ値の無い関数は、少しずらして読む"""
    def g(x):
        try:
            return f(x)
        except (NoValue, ZeroDivisionError):
            return f(x + mp.mpf(10) ** -(mp.mp.dps - 3) * (1 + abs(x)))
    return g


def integral(f, a, b):
    if a == b:
        return mp.mpf(0)
    if mp.re(a) > mp.re(b):
        return -integral(f, b, a)
    g = _safe(f)

    def cut(n, off):
        """区切り。無限の端は 2 倍ずつ広げる"""
        lo, hi = a, b
        if lo == -inf and hi == inf:
            far = [mp.mpf(2) ** k + off for k in range(-1, 7)]
            return [-inf] + [-x for x in reversed(far)] + [off / 3] + far + [inf]
        if hi == inf:
            return [lo] + [lo + mp.mpf(2) ** k + off for k in range(-3, 7)] + [inf]
        if lo == -inf:
            return [-inf] + [hi - mp.mpf(2) ** k - off for k in range(6, -4, -1)] + [hi]
        return [lo + (hi - lo) * mp.mpf(k) / n for k in range(n + 1)]
    v = mp.quad(g, cut(8, mp.mpf(0)))
    if mp.isfinite(a) and mp.isfinite(b):
        w = mp.quad(g, cut(13, mp.mpf(0)), method="gauss-legendre")
        if not agree(v, w, mp.mpf("1e-7")):
            # 端の特異点: x = a + (b − a) s(s(u))（s(u) = 3u² − 2u³）で端をならしてから、もう一度
            s, ds = (lambda u: u * u * (3 - 2 * u)), (lambda u: 6 * u * (1 - u))
            w = mp.quad(lambda u: g(a + (b - a) * s(s(u))) * (b - a) * ds(s(u)) * ds(u), [mp.mpf(k) / 13 for k in range(14)], method="gauss-legendre")
    else:
        w = mp.quad(g, cut(13, mp.mpf("0.237")))
    finite(v)
    if abs(v) < mp.mpf("1e-25") and abs(w) < mp.mpf("1e-25") and v != 0:
        raise Unsure("狭い山を見落としたおそれ")
    if not agree(v, w, mp.mpf("1e-7")):
        raise Unsure(f"2 通りの求積が合わない {mp.nstr(v, 8)} {mp.nstr(w, 8)}")
    return v


def series(f, a, b):
    if a == -inf and b == inf:
        return series(f, mp.mpf(0), inf) + series(lambda k: f(-k), mp.mpf(1), inf)
    a = _whole(a)
    if b != inf:
        b = _whole(b)
        if b - a > 20000:
            raise Unsure("項が多い")
        v = mp.mpf(0)
        for k in range(a, b + 1):
            v += f(mp.mpf(k))
        return v
    v, last, s = None, None, mp.mpf(0)
    marks = []
    for k in range(a, a + 1025):
        t = f(mp.mpf(k))
        s += t
        if k - a + 1 in (128, 256, 512, 1024):
            marks.append(s)
            if len(marks) > 1 and agree(marks[-1], marks[-2], mp.mpf("1e-14")):
                return s
    # 遅い級数: n を 2 倍ずつにした部分和を Richardson で加速（残りが n のべきで減るとき）。比で残りの次数を見る
    d = [y - x for x, y in zip(marks, marks[1:])]
    if d[-1] == 0 or abs(d[-1]) >= abs(d[-2]) * mp.mpf("0.95"):
        raise Unsure("部分和が落ち着かない")
    v = mp.nsum(lambda k: f(k), [a, inf])
    r = d[-1] / d[-2]
    rough = s + d[-1] * r / (1 - r)
    if abs(v - rough) > mp.mpf("0.05") * abs(s - rough) + mp.mpf("1e-9") * (1 + abs(v)):
        raise Unsure("残りの見積りが合わない")
    return v


def product(f, a, b):
    a = _whole(a)
    top = a + 4096 if b == inf else _whole(b)
    if b != inf and top - a > 20000:
        raise Unsure("項が多い")
    v, half = mp.mpf(1), None
    for k in range(a, top + 1):
        v *= f(mp.mpf(k))
        if k == a + 2048:
            half = v
    if b != inf:
        return v
    if agree(v, half, mp.mpf("1e-14")):
        return v
    w = mp.nprod(lambda k: f(k), [a, inf])
    if abs(w - v) > 3 * abs(v - half):
        raise Unsure("積が落ち着かない")
    return w


def doubled(f):
    """f(n)（n = 8, 16, …, 2048）を、残りが 1/n か 1/√n のべきで減るとして加速する。2 通りの次数で合ったときだけ"""
    xs = [f(mp.mpf(2) ** k) for k in range(3, 12)]
    got = []
    for first, step in ((mp.mpf(1), mp.mpf(1)), (mp.mpf("0.5"), mp.mpf("0.5"))):
        t, p = xs, first
        while len(t) > 2:
            r = 2 ** p
            t = [(r * b - a) / (r - 1) for a, b in zip(t, t[1:])]
            p += step
        got.append(t)
    best = min(got, key=lambda t: abs(t[1] - t[0]))
    if abs(best[1] - best[0]) > mp.mpf("1e-8") * (1 + abs(best[1])) or abs(best[1] - xs[-1]) > mp.mpf("0.2") * (1 + abs(best[1])):
        raise Unsure("列が落ち着かない")
    return best[1]


def limit(f, a, side=0, whole=False, steps=False):
    """間隔を 10 倍ずつ詰めた列。左右の両方から近づけ、落ち着かなければ Unsure"""
    if steps:
        if a != inf:
            raise Unsure("Σ の入った極限")
        return doubled(f)
    with mp.workdps(80):
        if a in (inf, -inf):
            ways = [(lambda h: mp.nint(mp.sign(a) / h)) if whole else (lambda h: mp.sign(a) / h)]
        else:
            ways = [lambda h, s=s: a + s * h for s in ([side] if side else [1, -1])]
        got = []
        for w in ways:
            # 整数の列の番号でも読めるように、無限遠は整数の点。半端な点も混ぜて振動を見る
            hs = [mp.mpf(10) ** -k for k in range(2, 11)]
            xs = [f(w(h)) for h in hs]
            # 3 通りの間隔で、周期に乗らないようにする
            ys = [f(w(h / c)) for h, c in zip(hs[-3:], (3, 7, 13))]
            tail = xs[-3:] + ys
            if any(mp.isinf(v) for v in tail) or min(abs(v) for v in tail[-3:]) > mp.mpf(10) ** 15:
                raise Unsure("発散")
            d = [abs(y - x) for x, y in zip(xs, xs[1:])]
            end = xs[-1]
            if d[-1] > mp.mpf("1e-7") * (1 + abs(end)):
                raise Unsure("極限の列が落ち着かない")
            if max(abs(y - end) for y in ys) > mp.mpf("1e-6") * (1 + abs(end)):
                raise Unsure("極限の列が振れる")
            got.append(end)
        if len(got) == 2 and not agree(got[0], got[1], mp.mpf("1e-6")):
            raise NoValue("左右の極限が違う")
        return +got[0]


def slope(f, x, n=1):
    with mp.workdps(mp.mp.dps + 15):
        v = mp.diff(f, x, n)
    return v


def program(rows):
    """前の行の定義と、調べる行 → (定義の表, 式)。定義にならない行があれば Unread"""
    *defs, row = rows
    heads, env, funcs = [], {}, []
    for d in defs:
        if d.startswith("$"):
            n, _, v = d[1:].partition("=")
            env[n.strip()] = mp.mpf(v)
            continue
        m = re.match(r"^\s*([A-Za-z]|\{[^{}]+\}|[A-Za-z]_\(?\w+\)?)\s*(?:\(([A-Za-z](?:,[A-Za-z])*)\))?\s*=(.*)$", d)
        if not m:
            continue
        n = re.sub(r"[{}()\s]", "", m[1])
        heads.append((n, m[2], m[3]))
        if m[2]:
            funcs.append(n)
    for n, names, body in heads:
        r = Reader(body, funcs)
        names = names.split(",") if names else []
        r.bound = list(names)
        try:
            v = r.whole()
        except Unread:
            # 読めない定義: この名前を使う行だけが読めない
            funcs = [f for f in funcs if f != n]
            env.pop("#" + n, None)
            continue
        if names:
            env["#" + n] = (names, v)
        else:
            env[n] = v
    return env, row, funcs


def value(rows):
    """行の値。決めていない文字があれば Unread("文字 …")"""
    env, row, funcs = program(rows)
    return Reader(row, funcs).whole()(env)


def formula(rows, points):
    """決めていない文字を含む行: (使った文字, 不定積分の文字か None, [(文字の値, 行の値), …])"""
    env, row, funcs = program(rows)
    told = {c for d in rows[:-1] for c in re.findall(r"[A-Za-z]", d)}
    called = set(re.findall(r"(?<![A-Za-z])([A-Za-z])(?='|\^?\(|\^\(\()", row)) - set("xyzabcnmkt")
    r = Reader(row, funcs)
    f = r.whole()
    var = getattr(r, "primitive", None)
    if var and not re.match(r"^\s*@int\(", row):
        raise Unread("不定積分の入った式")
    out, free = [], []
    # 実部・虚部・共役・偏角のある式の z・w は複素数（実数だけを入れると、conj(z) = z・Im z = 0 の間違いが見えない）
    wide = re.search(r"(?<![A-Za-z])(conj|Re|Im|arg|Arg)(?![A-Za-z])", ";".join(rows))
    put = lambda c, k: mp.mpc(base[k], base[k - 1] / 2 + 1) if wide and c in "zw" else base[k]
    for base in points:
        at = {c: put(c, k) for k, c in enumerate(free)}
        while True:
            try:
                out.append((dict(at), f({**env, **at})))
                break
            except Unread as e:
                m = re.fullmatch(r"文字 ([a-zA-Z])", str(e))
                if not m or m[1] in at or m[1] in called or m[1].isupper() or m[1] in "d" or (m[1] in told and m[1] not in "xyznmkt") or len(at) >= len(base):
                    raise
                free.append(m[1])
                # 番号らしい文字は整数
                at[m[1]] = mp.mpf(4 + len(out)) if m[1] in "nmkjN" else put(m[1], len(free) - 1)
            except (NoValue, ZeroDivisionError):
                break
    return free, var, out
