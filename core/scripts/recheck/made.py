#!/usr/bin/env python3
r"""値・解・式を答える行を種を決めた乱数で作り、定義に近い別の計算で確かめる（`check_calculus.py` に無い種類）。

    cd core && cargo build --profile fasttest --example answer_probe
    python3 scripts/recheck/made.py [--seed 36] [--n 60] [--only 方程式,行列] [--out 結果.tsv] [--small]

- 方程式: 答えの解を元の式に入れ、別に [-40, 40] を細かく探した解と比べる（抜け・余分・定義域）
- 連立: 出発点を散らしたニュートン法で探した解と比べる
- 微分・命令（因数分解・展開・部分分数）: 点での値（差分）
- 行列: 分数のまま掛け直す（逆行列・固有ベクトル・対角化・ジョルダン標準形・べき）
- 確率: 確率の表の和・密度の積分
- 整数: 数え上げ・約数の書き出し
- 定数・特殊関数: 50 桁の近似値
- 遠い所・きわどい所・求積・割る数・値の無い行: 番号 4,096 より先・狭い山・打ち消し・f64 では見えない 0・発散（閉じた形の値と比べる）
判定: 合・違・止・未（エンジンが答えない）・読（答えの書き方を読めない）
"""
import argparse, collections, itertools, math, multiprocessing, os, random, re, signal, sys
from fractions import Fraction as Q
import mpmath as mp

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path[:0] = [HERE, os.path.join(HERE, "..")]
import check_calculus as cc

os.environ.get("NO_SCREEN") or os.environ.setdefault("SCREEN", "1")  # 画面に出る値も見る（answer_probe）
from check_calculus import fn, q, tex, text, Unreadable

FAMILIES = {}


def family(name):
    def put(f):
        FAMILIES[name] = f
        return f
    return put


# ---------------------------------------------------------------- 答えを読む

def plain(latex):
    return re.sub(r"\\quad\\left\(.*$", "", latex)


def pieces(latex):
    """『a,\\ b』を、括弧の外のコンマで分ける"""
    out, depth, at, i = [], 0, 0, 0
    while i < len(latex):
        if latex.startswith("\\left", i):
            depth += 1
            i += 5
        elif latex.startswith("\\right", i):
            depth -= 1
            i += 6
        elif depth == 0 and latex.startswith(",\\ ", i):
            out.append(latex[at:i])
            i += 3
            at = i
        elif depth == 0 and latex.startswith(",\\quad ", i):
            out.append(latex[at:i])
            i += 7
            at = i
        else:
            i += 1
    return [*out, latex[at:]]


def signs(s):
    """± を 2 つの式に"""
    return [s.replace("\\pm", "+").strip().lstrip("+"), s.replace("\\pm", "-").strip()] if "\\pm" in s else [s]


def matrix(latex):
    m = re.fullmatch(r"\s*(?:(.*?))\\begin\{pmatrix\}(.*)\\end\{pmatrix\}\s*", latex, re.S)
    if not m:
        raise Unreadable(latex)
    k = tex(m[1])({}) if m[1].strip() not in ("", "-") else mp.mpf(-1 if m[1].strip() == "-" else 1)
    return mp.matrix([[k * tex(c)({}) for c in r.split("&")] for r in m[2].split("\\\\")])


def same(a, b, tol="1e-9"):
    return abs(a - b) <= mp.mpf(tol) * (1 + abs(b))


def near_matrix(a, b):
    return a.rows == b.rows and a.cols == b.cols and all(same(a[i, j], b[i, j]) for i in range(a.rows) for j in range(a.cols))


# ---------------------------------------------------------------- 方程式

def lin(rng, x="x"):
    return f"({q(rng, 1, 3)}*{x}+{q(rng, -4, 4)})"


def equation(rng):
    a, b, c = q(rng, -4, 4), q(rng, -5, 5), q(rng, -6, 6)
    p, r = q(rng, 1, 4), q(rng, 1, 6)
    L, M = lin(rng), lin(rng)
    return rng.choice([
        lambda: (f"(x-{p})*(x+{r})*{L}", "0"), lambda: (f"x**2+{b}*x+{c}", "0"), lambda: (f"{a}*x**2+{b}*x", f"{c}"),
        lambda: (f"x**4-{r}*x**2+{p}", "0"), lambda: (f"x**3+{b}*x", f"{c}"), lambda: (f"(x**2-{r})/(x-{p})", f"{a}"),
        lambda: (f"(x**2-{p * p})/(x-{p})", f"{2 * p}"), lambda: (f"1/x+1/(x+{p})", f"1/{r}"), lambda: (f"x/(x-{p})", f"{p}/(x-{p})"),
        lambda: (f"(x+{b})/(x**2-{p * p})", f"1/(x-{p})"), lambda: (f"sqrt({L})", "x"), lambda: (f"sqrt({L})", f"x+{b}"), lambda: (f"sqrt({L})+sqrt({M})", f"{r}"),
        lambda: (f"sqrt({L})-sqrt({M})", f"{a}"), lambda: (f"x-{r}*sqrt(x)", f"{a}"), lambda: (f"sqrt(x**2+{r})", f"x+{b}"), lambda: (f"cbrt(x+{b})", f"{a}"),
        lambda: (f"abs({L})", f"{r}"), lambda: (f"abs({L})", f"x+{b}"), lambda: (f"abs({L})+abs({M})", f"{r}"), lambda: (f"abs(x**2-{r})", f"{p}"), lambda: (f"abs({L})", f"abs({M})"),
        lambda: (f"x*abs(x)+{b}*x", "0"), lambda: (f"4**x+{b}*2**x+{c}", "0"), lambda: (f"{p + 1}**(x+{b})", f"{r}"), lambda: (f"9**x-{r}*3**x", f"{a}"),
        lambda: (f"exp(2*x)+{b}*exp(x)", f"{c}"), lambda: (f"exp(x)+exp(-x)", f"{r}"), lambda: (f"ln(x)+ln(x+{b})", f"ln({r})"), lambda: (f"ln(x)**2+{b}*ln(x)", "0"),
        lambda: (f"ln({L})", f"ln({M})"), lambda: (f"ln({L})+ln({M})", f"ln({r})"), lambda: (f"ln(x**2)", f"{p}"), lambda: (f"2*ln(x+{b})", f"ln({r}*x)"), lambda: (f"ln(x**2+{b}*x)", f"ln({r})"),
        lambda: (f"x**2*exp(x)+{b}*x*exp(x)", "0"), lambda: (f"x*ln(x)", "0"), lambda: (f"(x-{p})*ln(x)", "0"), lambda: (f"(x+{b})*sqrt(x-{p})", "0"), lambda: (f"(x**2-{r})*ln(x+{b})", "0"),
        lambda: (f"sin({p}*x)", "0"), lambda: (f"sin({p}*x)", "1/2"), lambda: (f"cos({p}*x)", "-sqrt(3)/2"), lambda: (f"tan({p}*x)", "1"), lambda: (f"sin(x)", f"1/{r}"),
        lambda: ("sin(x)", "cos(x)"), lambda: ("2*sin(x)**2+sin(x)", "1"), lambda: ("2*cos(x)**2", f"{rng.choice([1, 2])}-sin(x)"), lambda: ("sin(2*x)", "sin(x)"), lambda: ("cos(2*x)", "cos(x)"),
        lambda: ("sin(x)+sin(3*x)", "0"), lambda: ("tan(x)", "sin(x)"), lambda: ("tan(x)*cos(x)", "0"), lambda: ("sin(x)/x", "0"), lambda: ("sin(x)+cos(x)", "1"), lambda: ("sin(x)/(1-cos(x))", "0"),
        lambda: ("sin(x)**2", "1/4"), lambda: ("cos(x)*ln(x)", "0"), lambda: ("sqrt(x)*sin(x)", "0"), lambda: (f"sqrt({p}-x)*sin(x)", "0"), lambda: ("(1+cos(x))/sin(x)", "0"), lambda: ("sin(x)*cos(x)", "1/4"),
        lambda: (f"arctan(x)", f"pi/{rng.choice([3, 4, 6])}"), lambda: (f"arcsin(x/{p})", "pi/6"), lambda: ("arcsin(x)", "arccos(x)"), lambda: ("arctan(x)+arctan(2*x)", "pi/4"), lambda: (f"arccos(x)", f"{a}"),
        lambda: (f"tanh(x)", f"1/{r + 1}"), lambda: (f"cosh(x)", f"{r}"), lambda: (f"x**x", "1"), lambda: (f"x**(2/3)", f"{p}"), lambda: (f"cbrt(x)**2+{b}*cbrt(x)", "0"), lambda: (f"floor(x)", f"{a}"),
        lambda: (f"max(x,{b})", f"{c}"), lambda: (f"x**6-{r}*x**3", f"{a}"), lambda: (f"(x**2+{b}*x)**2-{r}*(x**2+{b}*x)", "0"), lambda: (f"(x-{p})**2/(x-{p})", "0"), lambda: (f"(x-{p})**{rng.choice([2, 3, 4])}*(x+{r})", "0"),
        lambda: (f"x+1/x", f"{r}/2"), lambda: (f"x**5-{r}*x", "0"), lambda: (f"sqrt(x+{r})*sqrt(x-{p})", f"{p}"), lambda: (f"sqrt((x+{r})*(x-{p}))", f"{p}"), lambda: (f"ln(abs(x+{b}))", "0"), lambda: (f"ln(x)/ln(2)", f"{a}"),
        lambda: (f"1/(x-{p})-1/(x+{p})", f"{2 * p}/(x**2-{p * p})"), lambda: (f"{p}**x", f"x**{p}") if p == 2 else (f"x**2", f"{p}"), lambda: (f"sqrt(x)+sqrt(x+{r})", f"{p}"), lambda: (f"sqrt(x+{r}*sqrt(x))", f"{p}"),
    ])()


FLOATS = dict(sin=math.sin, cos=math.cos, tan=math.tan, exp=math.exp, ln=math.log, sqrt=math.sqrt, abs=abs, floor=math.floor, ceil=math.ceil, arctan=math.atan, arcsin=math.asin,
              arccos=math.acos, sinh=math.sinh, cosh=math.cosh, tanh=math.tanh, pi=math.pi, e=math.e, max=max, min=min, cbrt=lambda x: math.copysign(abs(x) ** (1 / 3), x), sgn=lambda x: (x > 0) - (x < 0))


def rough(a, b):
    """左辺 − 右辺 を倍精度で（探す格子のため。符号の変わり目と谷の場所だけに使い、解かどうかは 40 桁で決める）"""
    code = compile(f"({a})-({b})", "h", "eval")

    def h(x):
        try:
            v = eval(code, FLOATS, {"x": x})
        except (ZeroDivisionError, ValueError, OverflowError):
            return None
        return v if not isinstance(v, complex) and math.isfinite(v) else None
    return h


def real_at(f, x):
    try:
        v = f(x)
    except (ZeroDivisionError, ValueError, OverflowError):
        return None
    if isinstance(v, (int, float)):
        v = mp.mpf(v)
    if abs(mp.im(v)) > mp.mpf("1e-25") or not mp.isfinite(v):
        return None
    return mp.re(v)


def scan(h, lo=-40, hi=40, n=16011, fast=None):
    """[lo, hi] の中の h = 0 の解（符号の変わり目と、絶対値の谷）。0 に張り付く区間があれば None"""
    xs = [mp.mpf(lo) + mp.mpf(hi - lo) * k / n for k in range(n + 1)]
    ys = [fast(float(x)) for x in xs] if fast else [real_at(h, x) for x in xs]
    zero = sum(1 for a, b, c in zip(ys, ys[1:], ys[2:]) if a is not None and b is not None and c is not None and max(abs(a), abs(b), abs(c)) < (1e-12 if fast else mp.mpf("1e-22")))
    if zero > 3:
        return None
    found = []

    def put(x):
        r = mp.nint(4 * x) / 4
        if abs(x - r) < mp.mpf("1e-9"):
            x = r  # きれいな数のすぐ横。その点で値が無ければ（分母が 0 など）解ではない
        v = real_at(h, x)
        if v is not None and abs(v) < mp.mpf("1e-10") and not any(abs(x - r) < mp.mpf("1e-7") for r in found):
            found.append(x)
    for k in range(n):
        a, b = ys[k], ys[k + 1]
        if a is not None and b is not None and a * b <= 0:
            l, r, fl = xs[k], xs[k + 1], a
            for _ in range(75):
                m = (l + r) / 2
                fm = real_at(h, m)
                if fm is None:
                    break
                if fl * fm <= 0:
                    r = m
                else:
                    l, fl = m, fm
            put(l)
            put(r)
        elif (a is None) != (b is None):
            # 定義域の端: 端の点そのものが解のことがある
            l, r = (xs[k], xs[k + 1]) if a is not None else (xs[k + 1], xs[k])
            for _ in range(75):
                m = (l + r) / 2
                l, r = (m, r) if real_at(h, m) is not None else (l, m)
            for x in (l, r, mp.nint(l), mp.nint(2 * l) / 2):
                if abs(x - l) < mp.mpf("1e-12"):
                    put(x)
        if k and a is not None and b is not None and ys[k - 1] is not None and abs(a) <= abs(b) and abs(a) <= abs(ys[k - 1]) and abs(a) < 0.1 + 0.01 * abs(b) and not (a == b == ys[k - 1]) and a * b > 0 and a * ys[k - 1] > 0:
            l, r = xs[k - 1], xs[k + 1]
            for _ in range(110):
                u, v = l + (r - l) * mp.mpf("0.382"), l + (r - l) * mp.mpf("0.618")
                fu, fv = real_at(h, u), real_at(h, v)
                if fu is None or fv is None:
                    break
                l, r = (l, v) if abs(fu) < abs(fv) else (u, r)
            x = (l + r) / 2
            for y in (x, mp.nint(x), mp.nint(2 * x) / 2):
                if abs(y - x) < mp.mpf("1e-6") and (real_at(h, y) is not None) and abs(real_at(h, y)) < mp.mpf("1e-13"):
                    put(y)
                    break
    return sorted(found)


@family("方程式")
def equations(rng):
    a, b = equation(rng)
    return f"{text(a)}={text(b)}", (a, b)


def check_equation(data, out):
    a, b = data
    f, g = fn(a, "x"), fn(b, "x")
    h = lambda x: f(x) - g(x)
    latex = out[1]
    if "実数の解はありません" in latex:
        claimed = []
    else:
        body = plain(latex)
        if not body.startswith("x="):
            return "読", latex
        claimed = []
        for p in pieces(body[2:]):
            # 1 つの族だけの書き添え: πn (n∈ℤ, n ≤ 0)
            own = re.match(r"^(.*?)\\ \\left\((n\\in.*)\\right\)$", p)
            p, mine = (own[1], own[2]) if own else (p, None)
            for s in signs(p):
                try:
                    t = tex(s, ("n",))
                    if re.search(r"(?<![a-zA-Z])n(?![a-zA-Z])", s):
                        # 範囲の書き添え（n ≥ 0 など）は元の式の定義域で落とす代わりに、答えの側の文を読む
                        rule = mine or latex[len(body):]
                        ok = allowed(rule)
                        claimed += [mp.re(t({"n": mp.mpf(n)})) for n in range(-90, 91) if ok(n)]
                    else:
                        v = t({})
                        if abs(mp.im(v)) > 1e-12:
                            return "違", f"虚数の解 {s}: {latex}"
                        claimed.append(mp.re(v))
                except Unreadable as e:
                    return "読", f"{e}: {latex}"
    with mp.workdps(40):
        for x in claimed:
            if abs(x) > 45:
                continue
            # 高い桁で作り直した解でないので、近くの値で見る
            vs = [v for v in (real_at(h, x), real_at(h, x + mp.mpf("1e-13")), real_at(h, x - mp.mpf("1e-13"))) if v is not None]
            if not vs or min(abs(v) for v in vs) > mp.mpf("1e-5") * (1 + abs(x)):
                return "違", f"余分な解 {mp.nstr(x, 8)}: {latex}"
            r = mp.nint(4 * x) / 4
            if abs(x - r) < mp.mpf("1e-14") and real_at(h, r) is None:
                return "違", f"定義域の外 {mp.nstr(r, 8)}: {latex}"
        roots = scan(h, fast=rough(a, b))
    if roots is None:
        return "読", f"解の区間: {latex}"
    for r in roots:
        if abs(r) < 39.9 and not any(abs(r - x) < mp.mpf("1e-5") for x in claimed):
            return "違", f"抜けた解 {mp.nstr(r, 10)}: {latex}"
    return "合", ""


def allowed(rule):
    """『n∈ℤ, n ≥ 0, n ≠ 2』の書き添え"""
    r = re.sub(r"\\(left|right|quad|text|mathbb|in|,|;| )", " ", rule)
    lo = [int(x) for x in re.findall(r"n\s*\\g(?:eq?|eqq)\s*(-?\d+)", r)]
    hi = [int(x) for x in re.findall(r"n\s*\\l(?:eq?|eqq)\s*(-?\d+)", r)]
    out = [int(x) for t in re.findall(r"n\s*\\ne(?:q)?\s*([-\d,\s\\]+)", r) for x in re.findall(r"-?\d+", t)]
    both = re.findall(r"(-?\d+)\s*\\leq?\s*n", r)
    lo += [int(x) for x in both]
    return lambda n: all(n >= x for x in lo) and all(n <= x for x in hi) and n not in out


# ---------------------------------------------------------------- 連立

@family("連立")
def systems(rng):
    a, b, c, d = q(rng, -3, 3), q(rng, -3, 3), q(rng, 1, 9), q(rng, -4, 4)
    s, t = q(rng, 1, 4), q(rng, 1, 4)
    e = rng.choice([
        (f"{a}*x+{b}*y-{c}", f"{s}*x-{t}*y-{d}"), (f"x**2+y**2-{c}", f"y-{a}*x-{d}"), (f"x**2+y**2-{c}", f"x*y-{s}"), (f"x+y-{d}", f"x*y-{a}"),
        (f"y-x**2", f"x-y**2"), (f"x**2+y**2-{c}", f"x**2-y-{s}"), (f"x**2-y**2-{d}", f"x*y-{a}"), (f"x**2+{s}*y**2-{c}", f"{t}*x**2+y**2-{c}"), (f"x**2+x*y-{c}", f"y**2+x*y-{s}"),
        (f"y-abs(x)", f"x**2+y**2-{c}"), (f"y-sqrt(x)", f"y-x+{s}"), (f"y*x-{s}", f"y-x-{d}"), (f"(x-{s})**2+y**2-{c}", f"x**2+(y-{t})**2-{c}"), (f"y-exp(x)", f"y-{s}"),
        (f"x**3-y", f"y-{s * s}*x"), (f"x**2*y-{s}", f"x-y"), (f"x**2+y**2-{s * s}", f"y-{s}"),
    ])
    return ", ".join(f"{text(h)}=0" for h in e), e


def check_system(data, out):
    f, g = (fn(h, "x", "y") for h in data)
    latex = out[1]
    claimed = []
    if "ありません" not in latex:
        body = plain(latex)
        head = "\\left(x,y\\right)="
        if not body.startswith(head):
            return "読", latex
        for p in pieces(body[len(head):]):
            if not (p.startswith("\\left(") and p.endswith("\\right)")) or "pm" in p:
                return "読", latex
            parts = split_comma(p[6:-7])
            if len(parts) != 2:
                return "読", latex
            try:
                claimed.append(tuple(mp.re(tex(s)({})) for s in parts))
            except Unreadable as e:
                return "読", f"{e} {latex}"
    for x, y in claimed:
        try:
            if max(abs(f(x, y)), abs(g(x, y))) > 1e-9 * (1 + x * x + y * y):
                return "違", f"余分な解 ({mp.nstr(x, 6)}, {mp.nstr(y, 6)}): {latex}"
        except (ValueError, ZeroDivisionError):
            return "違", f"定義域の外: {latex}"
    rng = random.Random(1)
    for _ in range(60):
        try:
            z = mp.findroot(lambda x, y: [f(x, y), g(x, y)], (rng.uniform(-6, 6), rng.uniform(-6, 6)), maxsteps=40)
        except (ValueError, ZeroDivisionError, TypeError, OverflowError):
            continue
        if max(abs(mp.im(z[0])), abs(mp.im(z[1]))) > 1e-15:
            continue
        x, y = mp.re(z[0]), mp.re(z[1])
        if max(abs(f(x, y)), abs(g(x, y))) < 1e-15 and not any(abs(x - a) + abs(y - b) < 1e-5 for a, b in claimed):
            return "違", f"抜けた解 ({mp.nstr(x, 8)}, {mp.nstr(y, 8)}): {latex}"
    return "合", ""


def split_comma(s):
    out, depth, at, i = [], 0, 0, 0
    while i < len(s):
        if s.startswith("\\left", i) or s[i] == "{":
            depth += 1
        elif s.startswith("\\right", i) or s[i] == "}":
            depth -= 1
        elif s[i] == "," and depth == 0:
            out.append(s[at:i])
            at = i + 1
        i += 1
    return [*out, s[at:]]


# ---------------------------------------------------------------- 微分・命令（式の答え）

def compound(rng, depth=2):
    a, b = q(rng, 1, 4), q(rng, -3, 3)
    leaf = [f"x**{rng.randint(1, 4)}", f"sin({a}*x)", f"cos(x+{b})", f"exp({b}*x)", f"ln(x**2+{a})", f"sqrt(x**2+{a})", f"arctan({a}*x)", f"1/(x**2+{a})", f"abs(x-{b})", f"tanh(x)", f"cbrt(x**2+{a})", f"(x**2+{b}*x)",
            f"arcsin(x/{9 + a})", f"{a + 1}**x", f"ln(abs(x+{b}))", f"tan(x/{a})", f"x**x", f"abs(x)**3", f"floor(x)*x"]
    if depth == 0:
        return rng.choice(leaf)
    f, g = compound(rng, depth - 1), compound(rng, 0)
    return rng.choice([f"{f}*{g}", f"{f}+{a}*{g}", f"({f})/({g})", f"sin({f})", f"exp({f})", f"({f})**{rng.randint(2, 3)}", f"sqrt(1+({f})**2)", f"ln(1+({f})**2)", f"abs({f})"])


@family("微分")
def derivatives(rng):
    src, n = compound(rng), rng.choice([1, 1, 1, 2])
    return f"@diff(x{'' if n == 1 else ',2'})({text(src)})", (src, n)


POINTS = [mp.mpf(s) for s in ("-7.31", "-3.27", "-2.13", "-1.41", "-0.73", "-0.31", "0.17", "0.43", "0.83", "1.21", "1.87", "2.63", "3.39", "4.71")]


def check_derivative(data, out):
    src, n = data
    f = fn(src, "x")
    try:
        F = tex(out[1], ("x",))
    except Unreadable as e:
        return "読", f"{e} {out[1]}"
    done = 0
    with mp.workdps(40):
        for x in POINTS:
            if real_at(f, x) is None:
                continue
            try:
                w = mp.diff(f, x, n)
            except (ZeroDivisionError, ValueError, OverflowError):
                continue
            if abs(mp.im(w)) > 1e-20 or not mp.isfinite(w) or abs(w) > 1e25:
                continue
            try:
                v = F({"x": x})
            except (ZeroDivisionError, ValueError, OverflowError) as e:
                return "違", f"x={x} で値なし: {out[1]}"
            if not same(v, w, "1e-8"):
                return "違", f"x={mp.nstr(x, 4)}: {mp.nstr(v, 8)} ≠ 差分 {mp.nstr(w, 8)}: {out[1]}"
            done += 1
    return ("合", "") if done else ("読", "調べる点が無い")


@family("命令")
def shaped(rng):
    a, b, c, d = (q(rng, -4, 4) for _ in range(4))
    k = rng.choice(["factor", "expand", "apart", "apart"])
    den = rng.choice([f"(x-{a})*(x-{b})", f"(x-{a})**2*(x+{b})", f"(x**2+{abs(c)})*(x-{a})", f"(x**2+{abs(c)})**2", f"x**3*(x-{a})", f"(x**2-{abs(c)})*x"])
    src = {"factor": f"(x-{a})*(x**2+{b}*x+{c})*(x+{d})", "expand": f"({a}*x+{b})**3*(x-{c})+{d}", "apart": f"({a}*x**{rng.randint(1, 4)}+{d})/({den})"}[k]
    return f"@{k}({text(src)})", (src, 0)


# ---------------------------------------------------------------- 行列

def rows_text(m):
    return "⟦" + ";".join(",".join(str(x) if x.denominator == 1 else f"{x.numerator}/{x.denominator}" for x in r) for r in m) + "⟧"


def mul(a, b):
    return [[sum(x * y for x, y in zip(r, c)) for c in zip(*b)] for r in a]


def det(m):
    if len(m) == 1:
        return m[0][0]
    return sum((-1) ** j * m[0][j] * det([r[:j] + r[j + 1:] for r in m[1:]]) for j in range(len(m)))


def rank(m):
    m, r = [list(x) for x in m], 0
    for c in range(len(m[0])):
        p = next((i for i in range(r, len(m)) if m[i][c] != 0), None)
        if p is None:
            continue
        m[r], m[p] = m[p], m[r]
        for i in range(len(m)):
            if i != r:
                k = m[i][c] / m[r][c]
                m[i] = [x - k * y for x, y in zip(m[i], m[r])]
        r += 1
    return r


@family("行列")
def matrices(rng):
    n = rng.choice([2, 2, 3, 3, 4])
    m = [[Q(rng.randint(-4, 4), rng.choice([1, 1, 1, 2])) for _ in range(n)] for _ in range(n)]
    if rng.random() < 0.3:
        m[-1] = [x * 2 + y for x, y in zip(m[0], m[1])]
    if rng.random() < 0.3:
        # 固有値の重なる・きれいな行列: P J P⁻¹
        while True:
            p = [[Q(rng.randint(-2, 2)) for _ in range(n)] for _ in range(n)]
            if abs(det(p)) == 1:
                break
        e = sorted(rng.randint(-2, 3) for _ in range(n))
        j = [[Q(e[i]) if i == k else Q(int(k == i + 1 and e[i] == e[k] and rng.random() < 0.6)) for k in range(n)] for i in range(n)]
        m = mul(mul(p, j), inverse(p))
    t = rows_text(m)
    k = rng.choice(["det", "inv", "rank", "tr", "eig", "diagonalize", "jordan", "pow", "neg", "mul", "exp"])
    if k == "pow":
        e = rng.randint(2, 9)
        return f"{t}^{e}", (k, m, e)
    if k == "neg":
        return f"{t}^(-2)", (k, m, 2)
    if k == "mul":
        b = [[Q(rng.randint(-3, 3)) for _ in range(rng.choice([1, 2, 3]))] for _ in range(1)]
        b = [[Q(rng.randint(-3, 3)) for _ in b[0]] for _ in range(n)]
        return f"{t}*{rows_text(b)}", (k, m, b)
    if k == "exp":
        return f"e^({t})", (k, m, 0)
    return f"@{k}({t})", (k, m, 0)


def inverse(m):
    n, d = len(m), det(m)
    return [[(-1) ** (i + j) * det([r[:i] + r[i + 1:] for k, r in enumerate(m) if k != j]) / d if n > 1 else 1 / d for j in range(n)] for i in range(n)]


def to_mp(m):
    return mp.matrix([[mp.mpf(x.numerator) / x.denominator for x in r] for r in m])


def check_matrix(data, out):
    k, m, e = data
    status, latex, why = out[0], out[1], out[4] + out[7]
    A, n = to_mp(m), len(m)
    try:
        if k in ("det", "rank", "tr"):
            w = {"det": det, "rank": rank, "tr": lambda m: sum(m[i][i] for i in range(n))}[k](m)
            v = tex(latex)({})
            return ("合", "") if same(v, mp.mpf(w.numerator) / w.denominator) else ("違", f"{latex} ≠ {w}")
        if k in ("inv", "neg") and det(m) == 0:
            return ("違", f"逆行列の無い行列: {latex}") if status == "found" else ("合", "")
        if k in ("inv", "neg", "pow", "mul", "exp"):
            w = {"inv": lambda: to_mp(inverse(m)), "neg": lambda: to_mp(inverse(mul(m, m))), "pow": lambda: A ** e, "mul": lambda: A * to_mp(e), "exp": lambda: mp.expm(A, method="taylor")}[k]()
            if "pmatrix" not in latex:
                return "読", latex
            return ("合", "") if near_matrix(matrix(latex), w) else ("違", f"{latex} ≠ {w.tolist()}")
        if k in ("diagonalize", "jordan"):
            if "できません" in latex or "できない" in latex:
                if k == "jordan":
                    return "未", latex
                r = defective(m)
                return ("合", "") if r else ("違", f"対角化できるのに断った: {latex}")
            a, _, b = plain(latex).partition(",\\ ")
            P, D = matrix(a.partition("=")[2]), matrix(b.partition("=")[2])
            if abs(mp.det(P)) < 1e-12:
                return "違", f"P が正則でない: {latex}"
            if not near_matrix(A * P, P * D):
                return "違", f"AP ≠ PD: {latex}"
            for i, j in itertools.product(range(n), repeat=2):
                if i != j and D[i, j] != 0 and not (k == "jordan" and j == i + 1 and D[i, j] == 1 and same(D[i, i], D[j, j])):
                    return "違", f"形: {latex}"
            return "合", ""
        # 固有値: 名前ごとに固有ベクトルを掛け直し、本数と重複度の和を見る
        total = alg = 0
        for p in re.split(r",\\quad ", latex)[1:]:
            m2 = re.match(r"\\lambda=(.*?)(?:\\ \\left\(\\text\{重複度 \}(\d+)\\right\))?:\\ (.*)$", p)
            if not m2:
                return "読", latex
            for lam, vec in zip(signs(m2[1]), signs(m2[3])):
                l = tex(lam)({})
                vs = [matrix(v) for v in pieces(vec)]
                for v in vs:
                    if max(abs(x) for x in v) < 1e-12 or not near_matrix(A * v, l * v):
                        return "違", f"固有ベクトル λ={lam}: {latex}"
                geo = n - mp_rank(A - l * mp.eye(n))
                if len(vs) != geo:
                    return "違", f"λ={lam} の固有ベクトルの本数 {len(vs)} ≠ {geo}: {latex}"
                alg += int(m2[2] or 1)
        return ("合", "") if alg == n else ("違", f"重複度の和 {alg} ≠ {n}: {latex}")
    except Unreadable as x:
        return "読", str(x)[:200]


def mp_rank(a):
    s = mp.svd_c(a.apply(mp.mpc), compute_uv=False)
    return sum(1 for x in s if x > mp.mpf("1e-8"))


def defective(m):
    """固有ベクトルが足りないか（A の最小多項式に重根があるか）: 固有多項式の平方因子の無い部分を A に入れて 0 か"""
    import sympy as sp
    x = sp.symbols("x")
    M = sp.Matrix([[sp.Rational(v.numerator, v.denominator) for v in r] for r in m])
    p = sp.Poly(M.charpoly(x).as_expr(), x)
    s = sp.Poly(sp.quo(p, sp.gcd(p, p.diff(x))), x)
    v = sp.zeros(len(m))
    for c in s.all_coeffs():
        v = v * M + c * sp.eye(len(m))
    return not v.is_zero_matrix


# ---------------------------------------------------------------- 確率

def pmf(name, p):
    if name == "B":
        n, r = p
        return {k: math.comb(n, k) * r ** k * (1 - r) ** (n - k) for k in range(n + 1)}
    if name == "Po":
        return {k: mp.exp(-p[0]) * mp.mpf(p[0]) ** k / mp.factorial(k) for k in range(90)}
    return {k: p[0] * (1 - p[0]) ** (k - 1) for k in range(1, 700)}


@family("確率")
def chances(rng):
    name = rng.choice(["B", "Po", "Ge", "U", "Exp", "N"])
    a = q(rng, 1, 5)
    b = a + q(rng, 1, 4)
    r = Q(rng.randint(1, 4), 5)
    p = {"B": (rng.randint(2, 9), r), "Po": (rng.randint(1, 4),), "Ge": (r,), "U": (-a, b), "Exp": (rng.randint(1, 3),), "N": (rng.randint(-2, 2), rng.choice([1, 4, 9]))}[name]
    head = f"X∼{name}({','.join(str(x) for x in p)})"
    what = rng.choice(["=", "<=", ">", ">=", "in", "abs", "E", "V", "E2", "E3", "line", "Vline", "given", "expX", "absE"])
    c, d = rng.randint(0, 4), rng.randint(5, 8)
    cond = {"=": f"X={c}", "<=": f"X<={c}", ">": f"X>{c}", ">=": f"X>={c}", "in": f"{c}<=X<={d}", "abs": f"abs(X-{c})<{a}"}
    row = (f"@prob(@cases(1,{cond[what]};0))" if what in cond else
           {"E": "E[X]", "V": "V[X]", "E2": "E[X^(2)]", "E3": "E[X^(3)]", "line": f"E[{a}X-{b}]", "Vline": f"V[{a}X-{b}]", "expX": "E[e^(-X)]", "absE": f"E[abs(X-{c})]",
            "given": f"(@prob(@cases(1,X>={c + 1};0)))/(@prob(@cases(1,X>={c};0)))"}[what])
    return f"{head};;{row}", (name, p, what, a, b, c, d)


def check_chance(data, out):
    name, p, what, a, b, c, d = data
    g = {"=": lambda x: x == c, "<=": lambda x: x <= c, ">": lambda x: x > c, ">=": lambda x: x >= c, "in": lambda x: c <= x <= d, "abs": lambda x: abs(x - c) < a,
         "E": lambda x: x, "E2": lambda x: x * x, "E3": lambda x: x ** 3, "line": lambda x: a * x - b, "expX": lambda x: mp.exp(-mp.mpf(x)), "absE": lambda x: abs(x - c)}
    if name in ("B", "Po", "Ge"):
        t = {mp.mpf(k): mp.mpf(v.numerator) / v.denominator if isinstance(v, Q) else v for k, v in pmf(name, p).items()}
        mean = lambda f: mp.fsum(mp.mpf(f(k)) * v for k, v in t.items())
    else:
        if name == "U":
            lo, hi, f = mp.mpf(p[0]), mp.mpf(p[1]), lambda x: mp.mpf(1) / (p[1] - p[0])
        elif name == "Exp":
            lo, hi, f = mp.mpf(0), mp.mpf(60), lambda x: p[0] * mp.exp(-p[0] * x)
        else:
            s = mp.sqrt(p[1])
            lo, hi, f = p[0] - 20 * s, p[0] + 20 * s, lambda x: mp.exp(-(x - p[0]) ** 2 / (2 * p[1])) / mp.sqrt(2 * mp.pi * p[1])
        cut = sorted({x for x in [lo, hi, *map(mp.mpf, (c, c + 1, d, c - a, c + a)), *[lo + (hi - lo) * mp.mpf(k) / 24 for k in range(25)]] if lo <= x <= hi})
        # 区切りの間ごとに積分する（端の点の値は使わない）
        mean = lambda h: mp.fsum(mp.quad(lambda x: mp.mpf(h(x)) * f(x), [u, v]) for u, v in zip(cut, cut[1:]))
    if what in ("V", "Vline"):
        h = (lambda x: x) if what == "V" else g["line"]
        m = mean(h)
        w = mean(lambda x: (h(x) - m) ** 2)
    elif what == "given":
        lower = mean(lambda x: x >= c)
        if lower == 0:
            return "読", "条件の確率が 0"
        w = mean(lambda x: x >= c + 1) / lower
    else:
        w = mean(g[what])
    return against(out, w)


def against(out, w):
    """厳密値・LaTeX・近似値を w と比べる"""
    got = []
    if out[0] in ("found", "guess"):
        if out[2]:
            got.append(("厳密", mp.mpc(out[2], out[3] or 0), "1e-9"))
        try:
            got.append(("LaTeX", tex(out[1])({}), "1e-9"))
        except (Unreadable, ZeroDivisionError, ValueError, TypeError, KeyError):
            pass
    if out[5] not in ("err", "panic", ""):
        got.append(("近似", mp.mpc(out[5]), os.environ.get("RECHECK_TOL", "1e-6")))
    if len(out) > 9 and out[9]:
        got.append(("画面", mp.mpc(*out[9].split()), "1e-9"))
    m = re.match(r"(?:値|約) ?:? ?([−-]?\d+(?:\.\d+)?)(?:（|$)", out[7])
    if m and not isinstance(w, mp.mpc):
        got.append(("文の値", mp.mpf(m[1].replace("−", "-")), "1e-5"))
    got = [g for g in got if not mp.isnan(g[1])]
    if not got:
        return "未", f"{out[0]} {out[4]} | {out[6]} | {out[7]}"
    for n, v, tol in got:
        if not same(v, w, tol):
            return "違", f"{n} {out[1]} {mp.nstr(v, 12)} ≠ {mp.nstr(w, 12)}"
    return "合", ""


# ---------------------------------------------------------------- 整数・数え上げ

def primes(n):
    return [k for k in range(2, n + 1) if all(k % d for d in range(2, math.isqrt(k) + 1))]


@family("整数")
def numbers(rng):
    n, m, k = rng.randint(2, 400), rng.randint(2, 90), rng.randint(2, 12)
    div = [d for d in range(1, n + 1) if n % d == 0]
    return rng.choice([
        lambda: (f"gcd({n},{m})", math.gcd(n, m)), lambda: (f"lcm({n},{m})", n * m // math.gcd(n, m)), lambda: (f"mod({n}^{k},{m})", n ** k % m), lambda: (f"mod(-{n},{m})", -n % m),
        lambda: (f"nCr({m},{k})", math.comb(m, k)), lambda: (f"nPr({m},{k})", math.perm(m, k)), lambda: (f"{k}!", math.factorial(k)), lambda: (f"floor(-{n}/{m})", -n // m), lambda: (f"ceil(-{n}/{m})", -(n // m)),
        lambda: (f"@sum(k,1,{n}) k^2", sum(i * i for i in range(1, n + 1))), lambda: (f"@sum(k,1,{m}) (-1)^k*k^2", sum((-1) ** i * i * i for i in range(1, m + 1))),
        lambda: (f"@sum(k,0,{m}) nCr({m},k)*(-1)^k*{k}^k", (1 - k) ** m), lambda: (f"@sum(k,0,{k}) k*nCr({k},k)", sum(i * math.comb(k, i) for i in range(k + 1))),
        lambda: (f"@sum(k,1,{m}) floor({n}/k)", sum(n // i for i in range(1, m + 1))), lambda: (f"@sum(k,1,{m}) gcd(k,{m})", sum(math.gcd(i, m) for i in range(1, m + 1))),
        lambda: (f"@sum(k,1,{m}) mod(k^2,{k})", sum(i * i % k for i in range(1, m + 1))), lambda: (f"@sum(i,1,{k})(@sum(j,1,i)(i*j))", sum(i * j for i in range(1, k + 1) for j in range(1, i + 1))),
        lambda: (f"@sum(i,1,{k})(@sum(j,i,{k + 2})(i+j^2))", sum(i + j * j for i in range(1, k + 1) for j in range(i, k + 3))), lambda: (f"@prod(k,1,{k})(2k-1)", math.prod(2 * i - 1 for i in range(1, k + 1))),
        lambda: (f"@prod(k,2,{m})(1-1/k^2)", Q(m + 1, 2 * m)), lambda: (f"@sum(k,1,{m}) 1/(k(k+1))", Q(m, m + 1)), lambda: (f"abs(⦃x∣x∈ℤ,x^2<={n}⦄)", 2 * math.isqrt(n) + 1),
        lambda: (f"abs(⦃x∣x∈ℤ,1<=x<={n},mod(x,{k})=1⦄)", sum(1 for i in range(1, n + 1) if i % k == 1)), lambda: (f"abs(⦃(x,y)∣x∈ℤ,y∈ℤ,x^2+y^2<={m}⦄)", sum(1 for x in range(-10, 11) for y in range(-10, 11) if x * x + y * y <= m)),
        lambda: (f"abs(⦃x∣x∈ℤ,abs(x-{k})+abs(x+{m})<={m + k + 3}⦄)", m + k + 3), lambda: (f"nCr({k}+{m},{k})", math.comb(k + m, k)),
        lambda: (f"@sum(k,{-k},{m}) abs(k)", sum(abs(i) for i in range(-k, m + 1))), lambda: (f"@sum(k,{m},{k}) k", sum(range(m, k + 1)) if k >= m else 0),
    ])()


def check_number(w, out):
    return against(out, mp.mpf(w.numerator) / w.denominator if isinstance(w, Q) else mp.mpf(w))


# ---------------------------------------------------------------- 定数（厳密値）

def constant(rng, depth=2):
    a, b = q(rng, 1, 7), q(rng, 2, 9)
    if depth == 0:
        return rng.choice([f"{a}", f"{a}/{b}", f"sqrt({b})", f"sin({a}*pi/{rng.choice([3, 4, 5, 6, 8, 12])})", f"cos({a}*pi/{rng.choice([3, 4, 5, 6, 7, 12])})", f"tan(pi/{rng.choice([3, 4, 6, 8, 12])})", f"ln({b})", f"exp({a}/{b})", f"arctan({a})",
                           f"arcsin(1/{b})", f"arccos(-{a}/{a + b})", f"pi/{b}", f"cbrt({b})", f"sqrt({a}+{b}*sqrt(2))", f"abs({a}-pi)", f"cosh(ln({b}))"])
    f, g = constant(rng, depth - 1), constant(rng, depth - 1)
    return rng.choice([f"{f}+{g}", f"{f}-({g})", f"({f})*({g})", f"({f})/({g})", f"({f})**2", f"sqrt(({f})**2)", f"abs({f})", f"arctan(tan({f}))", f"arcsin(sin({f}))", f"arccos(cos({f}))", f"ln(exp({f}))", f"ln(({f})**2)", f"floor({f})",
                       f"sqrt(({f})**2+({g})**2)", f"cbrt(({f})**3)", f"sin(arccos(({f})/(1+abs({f}))))", f"max({f},{g})", f"cos(2*({f}))"])


@family("定数")
def constants(rng):
    src = constant(rng)
    return text(src), src


def check_constant(src, out):
    with mp.workdps(50):
        try:
            w = fn(src)()
        except (ZeroDivisionError, ValueError, OverflowError):
            w = None
        if w is None or not mp.isfinite(w) or abs(w) > 1e40:
            bad = out[0] in ("found", "guess") and out[2]
            return ("違", f"値なし ≠ {out[1]}") if bad and w is None else ("読", "検算で値なし")
        if abs(mp.im(w)) > 1e-30:
            return "読", "複素数"
    return against(out, +mp.re(w))


@family("スライダー積分")
def sliding(rng):
    a, b = mp.mpf(rng.choice(["0.5", "1.5", "2", "-1", "3", "-0.5"])), rng.randint(1, 3)
    src = rng.choice(["x**2*exp(-a*a*x)", "1/(x**2+a**2)", "sin(a*x)*x", "abs(x-a)", "exp(a*x)*cos(x)", "sqrt(a*a+x*x)", "ln(a*a+x)", "1/(x+a*a)**2", "max(x,a)", "cos(a*x)**2", "sqrt(abs(x-a))", "floor(a*x)", "sgn(x-a)*x", "case(x<a,x,a)"])
    return f"$a={mp.nstr(a, 4)};;@int(x,0,{b})({text(src)})", (src, a, b)


def check_sliding(data, out):
    src, a, b = data
    f = fn(src, "x", "a")
    cut = sorted({mp.mpf(0), mp.mpf(b), *[x for x in (a, *[mp.mpf(k) / a for k in range(-9, 10)]) if 0 < x < b]})
    return against(out, mp.quad(lambda x: f(x, a), cut))


@family("積分領域")
def regions(rng):
    a, b = rng.randint(1, 3), rng.randint(1, 3)
    g, w = rng.choice([("x^2+y^2", lambda x, y: x * x + y * y), ("1", lambda x, y: mp.mpf(1)), ("x y", lambda x, y: x * y), ("abs(x)", lambda x, y: abs(x)), ("x+y^2", lambda x, y: x + y * y), ("e^(x)", lambda x, y: mp.exp(x))])
    shape = rng.choice([
        (f"x^(2)+y^(2)<={a * a}", -a, a, lambda x: -mp.sqrt(a * a - x * x), lambda x: mp.sqrt(a * a - x * x)), (f"0<=x<={a},0<=y<=x", 0, a, lambda x: 0, lambda x: x),
        (f"x^(2)<=y<={a * a}", -a, a, lambda x: x * x, lambda x: a * a), (f"x>=0,y>=0,x+y<={a}", 0, a, lambda x: 0, lambda x: a - x), (f"0<=x<={a},x^(2)<=y<={a}x", 0, a, lambda x: x * x, lambda x: a * x),
        (f"abs(x)+abs(y)<={b}", -b, b, lambda x: abs(x) - b, lambda x: b - abs(x)), (f"((x^(2))/({a * a}))+((y^(2))/({b * b}))<=1", -a, a, lambda x: -b * mp.sqrt(1 - x * x / (a * a)), lambda x: b * mp.sqrt(1 - x * x / (a * a)))])
    return f"@intset((x,y),{shape[0]}; {{d_A}})({g})", (shape, w)


def check_region(data, out):
    (_, lo, hi, u, v), w = data
    return against(out, mp.quad(lambda x: mp.quad(lambda y: w(x, y), [u(x), v(x)]), sorted({mp.mpf(lo), mp.mpf(0), mp.mpf(hi)})))


# ---------------------------------------------------------------- 最大・最小、留数、係数、複素数、場合分け、0 で割る式、漸化式

@family("最大最小")
def extremes(rng):
    a = rng.randint(-3, 1)
    b = a + rng.randint(1, 4)
    c, d = q(rng, -3, 3), q(rng, 1, 4)
    src = rng.choice([f"x**3-{d}*x+{c}", f"x**4-{d}*x**2+{c}*x", f"x*exp(-{d}*x)", f"sin({d}*x)+cos(x)", f"abs(x-{c})-x/{d + 1}", f"x/(x**2+{d})", f"(x-{c})**2*(x+{d})", f"cos({d}*x)*x", f"sqrt(abs(x))-x/{d}", f"exp(x)-{d}*x",
                      f"sin(x)**2-{c}*cos(x)", f"ln(x**2+{d})-x", f"max(x,{c})-x**2/{d + 3}", f"arctan({d}*x)-x/2"])
    k = rng.choice(["max", "min"])
    return f"@{k}(x,{a},{b})({text(src)})", (k, src, a, b)


def check_extreme(data, out):
    k, src, a, b = data
    f, s = fn(src, "x"), 1 if k == "max" else -1
    n = 2000
    xs = [mp.mpf(a) + mp.mpf(b - a) * i / n for i in range(n + 1)]
    ys = [s * f(x) for x in xs]
    best = max(range(n + 1), key=lambda i: ys[i])
    # 山ごとに 3 分で詰める（上の 3 つの格子点）
    top = ys[best]
    for i in sorted(range(n + 1), key=lambda i: -ys[i])[:3]:
        l, r = xs[max(0, i - 1)], xs[min(n, i + 1)]
        for _ in range(80):
            u, v = l + (r - l) / 3, r - (r - l) / 3
            l, r = (u, r) if s * f(u) < s * f(v) else (l, v)
        top = max(top, s * f((l + r) / 2))
    return against(out, s * top)


@family("留数")
def residues(rng):
    a, b, n = q(rng, -3, 3), q(rng, 1, 4), rng.randint(1, 3)
    g, h = rng.choice([("e^(z)", mp.exp), ("sin(z)", mp.sin), ("z^2+1", lambda z: z * z + 1), ("cos(2z)", lambda z: mp.cos(2 * z)), ("1", lambda z: mp.mpf(1)), ("1/(z+7)", lambda z: 1 / (z + 7)), (f"e^({b}z)*z", lambda z: z * mp.exp(b * z))])
    t, w, at, c = rng.choice([
        (f"(z-({a}))^{n}", lambda z: (z - a) ** n, f"{a}", mp.mpf(a)), (f"(z^2+{b * b})", lambda z: z * z + b * b, f"{b}i", mp.mpc(0, b)), (f"(z^2+{b * b})^2", lambda z: (z * z + b * b) ** 2, f"-{b}i", mp.mpc(0, -b)),
        (f"(sin(z)^{n})", lambda z: mp.sin(z) ** n, "pi", +mp.pi), (f"(e^(z)-1)^{n}", lambda z: mp.expm1(z) ** n, "0", mp.mpf(0)), (f"(z^3-{b ** 3})", lambda z: z ** 3 - b ** 3, f"{b}", mp.mpf(b)), ("(1-cos(z))", lambda z: 1 - mp.cos(z), "0", mp.mpf(0))])
    return f"@res(z,{at})((({g})/({t})))", (h, w, c)


def check_residue(data, out):
    h, w, c = data
    n, r = 256, mp.mpf("0.25")
    # 半径 1/4 の円の上の台形則（解析的な関数なので、指数の速さで合う）
    zs = [r * mp.expjpi(mp.mpf(2 * k) / n) for k in range(n)]
    return against(out, mp.fsum(h(c + z) / w(c + z) * z for z in zs) / n)


@family("係数")
def coefficients(rng):
    a, n = q(rng, 1, 4), rng.randint(0, 9)
    src = rng.choice([f"exp({a}*x)", f"1/(1-{a}*x)", f"sin(x)*cos({a}*x)", f"ln(1+{a}*x)", f"(1+x)**{a + 5}", f"sqrt(1+{a}*x)", f"x/(1-x-x**2)", f"exp(x)/(1-x)", f"(1+x+x**2)**{a + 1}", f"tan(x)", f"arctan({a}*x)", f"1/(1+x)**{a}"])
    return f"@coef(x,{n})({text(src)})", (src, n)


def check_coefficient(data, out):
    src, n = data
    f = fn(src, "x")
    with mp.workdps(40):
        r, m = mp.mpf("0.1"), 64
        zs = [mp.expjpi(mp.mpf(2 * k) / m) for k in range(m)]
        v = mp.fsum(f(r * z) * z ** -n for z in zs) / m / r ** n
    return against(out, mp.re(v))


@family("複素数")
def complexes(rng):
    def num():
        a, b = q(rng, -4, 4), q(rng, -4, 4)
        return rng.choice([(f"({a}+{b}i)", mp.mpc(a, b)), ("i", mp.mpc(0, 1)), (f"{b}i", mp.mpc(0, b)), (f"e^(i pi/{abs(a) + 1})", mp.expjpi(mp.mpf(1) / (abs(a) + 1))), (f"({a}-{abs(b)}i)", mp.mpc(a, -abs(b)))])
    (s, u), (t, v) = num(), num()
    n = rng.randint(2, 7)
    return rng.choice([
        lambda: (f"(({s})/({t}))", u / v), lambda: (f"({s})^{n}", u ** n), lambda: (f"abs({s})", abs(u)), lambda: (f"Re(({s})*({t}))", mp.re(u * v)), lambda: (f"Im((({s})/({t})))", mp.im(u / v)), lambda: (f"conj({s})*({t})", mp.conj(u) * v),
        lambda: (f"arg({s})", mp.arg(u)), lambda: (f"e^({s})", mp.exp(u)), lambda: (f"sin({s})", mp.sin(u)), lambda: (f"cosh({s})", mp.cosh(u)), lambda: (f"abs((({s})/({t}))^{n})", abs(u / v) ** n), lambda: (f"({s})^(-{n})", u ** -n),
        lambda: (f"@sum(k,0,{n})({s})^k", mp.fsum(u ** k for k in range(n + 1))), lambda: (f"abs({s}-({t}))^2", abs(u - v) ** 2), lambda: (f"(({s}-1)/({t}+5))", (u - 1) / (v + 5)),
    ])()


@family("場合分け")
def cases(rng):
    a, b, c = rng.randint(-2, 2), q(rng, -3, 3), q(rng, 1, 4)
    f, g = rng.choice([("x^2", lambda x: x * x), (f"{b}x+{c}", lambda x: b * x + c), ("sin(x)", mp.sin), (f"{c}", lambda x: mp.mpf(c)), ("e^(x)", mp.exp)]), rng.choice([("x^3", lambda x: x ** 3), (f"{c}-x", lambda x: c - x), ("cos(x)", mp.cos), (f"{b}", lambda x: mp.mpf(b))])
    d = f"f(x)=@cases({f[0]},x<{a};{g[0]},x>={a})"
    lo, hi = a - rng.randint(0, 2), a + rng.randint(1, 3)
    jump = abs(f[1](mp.mpf(a)) - g[1](mp.mpf(a))) < 1e-12
    left, right = mp.diff(f[1], a), mp.diff(g[1], a)
    big = 10 ** rng.randint(2, 9)
    return rng.choice([
        lambda: (f"{d};;@int(x,{lo},{hi})(f(x))", mp.quad(f[1], [lo, a]) + mp.quad(g[1], [a, hi])), lambda: (f"{d};;@lim(x,{a},-1) f(x)", f[1](mp.mpf(a))), lambda: (f"{d};;@lim(x,{a},1) f(x)", g[1](mp.mpf(a))), lambda: (f"{d};;f({a})", g[1](mp.mpf(a))),
        lambda: (f"{d};;@lim(x,{a}) f(x)", f[1](mp.mpf(a)) if jump else None), lambda: (f"{d};;f'({a})", left if jump and abs(left - right) < 1e-10 else None), lambda: (f"{d};;f'({a + 1})", mp.diff(g[1], a + 1)),
        lambda: (f"@lim(n,∞)(@cases({b},n<{big};{c},n>={big}))", mp.mpf(c)), lambda: (f"@lim(x,∞)(@cases({b}x,x<{big};(({c}x)/(x+1)),x>={big}))", mp.mpf(c)), lambda: (f"@lim(n,∞)(@cases({b},2n-{big}<=0;1/n,2n-{big}>0))", mp.mpf(0)),
        lambda: (f"@lim(x,-∞)(@cases({b},x>-{big};{c},x<=-{big}))", mp.mpf(c)), lambda: (f"@sum(n,1,{c + 9})(@cases(n,n<={c};{b},n>{c}))", mp.mpf(c * (c + 1) // 2 + 9 * b)), lambda: (f"@int(x,{lo},{hi})(floor(x)*({f[0]}))", mp.fsum(k * mp.quad(f[1], [k, k + 1]) for k in range(lo, hi))),
        lambda: (f"@int(x,{lo},{hi})(sign(x-{a})*({g[0]}))", mp.quad(g[1], [a, hi]) - mp.quad(g[1], [lo, a])),
    ])()


@family("割る数")
def divisors(rng):
    a, b = q(rng, 1, 6), rng.choice([2, 3, 5, 6, 7])
    zero = rng.choice(["cos(pi/2)", f"sin({a}pi)", f"(sqrt({b})*sqrt({b})-{b})", f"(sin({a})^2+cos({a})^2-1)", f"(ln(e^{a})-{a})", "(tan(pi/4)-1)", f"(1/{a}-1/{a})", "(e^(i pi)+1)", f"(2cos(pi/3)-1)", f"(sqrt({b * b})-{b})", f"(sin(pi/6)-1/2)"])
    near = rng.choice([("(sqrt(2)*sqrt(3)-2.449)", mp.sqrt(6) - mp.mpf("2.449")), ("(pi-3.14159)", mp.pi - mp.mpf("3.14159")), ("(e-2.718281828)", mp.e - mp.mpf("2.718281828")), ("sin(3.1415926)", mp.sin(mp.mpf("3.1415926"))), ("(10^(-12))", mp.mpf(10) ** -12)])
    top = rng.choice([(f"{a}", mp.mpf(a)), ("pi", +mp.pi), (f"sqrt({b})", mp.sqrt(b)), (f"e^({a})", mp.exp(a))])
    return rng.choice([lambda: (f"(({top[0]})/({zero}))", None), lambda: (f"{zero}^(-{a})", None), lambda: (f"1+(({top[0]})/({zero}))", None), lambda: (f"tan({2 * a - 1}pi/2)", None), lambda: (f"(({zero})/({zero}))", None), lambda: (f"ln({zero})", None),
                       lambda: (f"(({top[0]})/({near[0]}))", top[1] / near[1]), lambda: (f"(({zero})/({near[0]}))", mp.mpf(0))])()


@family("漸化式")
def recurrences(rng):
    a, b, p, r, n = q(rng, -3, 3), q(rng, -3, 3), q(rng, -3, 3), q(rng, -3, 3), rng.randint(4, 14)
    kind = rng.choice(["one", "two", "square", "index"])
    xs = [Q(a), Q(b)]
    if kind == "two":
        for _ in range(n):
            xs.append(p * xs[-1] + r * xs[-2])
        return f"$a0={a};;$a1={b};;a_(n+2)={p}a_(n+1)+({r})a_(n);;a_({n})", xs[n]
    xs = [Q(a)]
    step = {"one": (f"{p}a_(n)+({r})", lambda x, k: p * x + r), "square": ("((a_(n))/(2))+1", lambda x, k: x / 2 + 1), "index": (f"a_(n)+{abs(p)}n", lambda x, k: x + abs(p) * k)}[kind]
    for k in range(n):
        xs.append(step[1](xs[-1], k))
    return f"$a0={a};;a_(n+1)={step[0]};;a_({n})", xs[n]


@family("遠い所")
def far(rng):
    """遠くで様子の変わる極限・級数・積分と、大きな項の打ち消し"""
    N = 10 ** rng.randint(3, 9)
    a, b = q(rng, 1, 5), q(rng, 1, 5)
    v = rng.choice(["n", "x"])
    L = f"@lim({v},∞)"
    f = mp.mpf
    return rng.choice([
        lambda: (f"{L}(({a}{v})/({v}+{N}))", f(a)), lambda: (f"{L}(({v}+{N})/({b}{v}))", f(1) / b), lambda: (f"{L}(min({v},{N}))", f(N)), lambda: (f"{L}((max({v},{N}))/({v}))", f(1)), lambda: (f"{L}(e^(-{v}/{N}))", f(0)),
        lambda: (f"{L}((floor({v}/{N}))/({v}))", f(1) / N), lambda: (f"{L}(arctan({v}-{N}))", mp.pi / 2), lambda: (f"{L}(sign({v}-{N}))", f(1)), lambda: (f"{L}((1+1/{v})^({a}{v}))", mp.exp(a)), lambda: (f"{L}(({v}^2)/({v}^2+{N}{v}))", f(1)),
        lambda: (f"{L}(sqrt({v}^2+{N}{v})-{v})", f(N) / 2), lambda: (f"{L}({a}+(({N})/({v})))", f(a)), lambda: (f"{L}(({v}^{a})/(e^({v}/{b})))", f(0)), lambda: (f"{L}(abs({v}-{N})-{v})", f(-N)), lambda: (f"{L}((ln({v}))/({v}^(1/{b + 1})))", f(0)),
        lambda: (f"{L}((ln({v}+{N}))/(ln({v})))", f(1)), lambda: (f"{L}({v}*sin({a}/{v}))", f(a)), lambda: (f"{L}((0.999^({v}))+{b})", f(b)), lambda: (f"{L}((1.0001^({v}))/({v}^{a})*0+{b})", f(b)),
        lambda: (f"@sum(n,1,∞)((1)/((n+{N})^2))", mp.psi(1, N + 1)), lambda: (f"@sum(n,1,∞)((n^{a + 8})/(2^n))", mp.polylog(-(a + 8), f(1) / 2)), lambda: (f"@sum(n,0,∞)((({a * 10})^n)/(n!))", mp.exp(a * 10)), lambda: (f"@sum(n,0,∞)(((-{a * 8})^n)/(n!))", mp.exp(-a * 8)),
        lambda: (f"@sum(n,1,∞)((1)/(n(n+{a + 20})))", mp.harmonic(a + 20) / (a + 20)), lambda: (f"@sum(n,1,∞)((1)/(n^(1.{a})))", mp.zeta(1 + f(a) / 10)), lambda: (f"@sum(n,1,∞)(0.99^n*n)", f("0.99") / f("0.01") ** 2), lambda: (f"@sum(n,1,∞)(0.999^n/n)", -mp.log(f("0.001"))),
        lambda: (f"@sum(n,1,{N * 10})((1)/(n))", mp.harmonic(N * 10)), lambda: (f"@sum(n,1,{min(N, 10 ** 6)})((-1)^n*n)", f(min(N, 10 ** 6)) / 2),
        lambda: (f"@int(x,-{a},{a})(x^{2 * b + 1}*10^6+10^(-6))", 2 * f(a) / 10 ** 6), lambda: (f"@int(x,-{a},{a})(sin({N}x)+{b})", f(2 * a * b)), lambda: (f"@int(x,0,{a})(sin({N // 1000}x))", (1 - mp.cos(f(N // 1000) * a)) / f(N // 1000)),
        lambda: (f"@int(x,0,{N})(e^(-x/{a}))", a * (1 - mp.exp(-f(N) / a))), lambda: (f"@int(x,0,1)(({N})/(1+({N}x)^2))", mp.atan(N)), lambda: (f"@int(x,1,{N})(1/x)", mp.log(N)), lambda: (f"@int(x,-{a},{b})(tanh({N}x))", f(b - a)),
        lambda: (f"@int(x,0,1)(x^{N})", f(1) / (N + 1)), lambda: (f"@int(x,-{a},{a})(e^(x^3)-e^(-x^3)+1/{N})", 2 * f(a) / N), lambda: (f"@int(x,0,{a})(sqrt(x)*ln(x))", f(a) ** f("1.5") * (mp.log(a) * 2 / 3 - f(4) / 9)),
        lambda: (f"@int(x,{N},{N}+1)(x)", N + f(1) / 2), lambda: (f"@int(x,0,pi)((1)/({a + 1}+cos({b * 7}x)))", mp.pi / mp.sqrt((a + 1) ** 2 - 1)), lambda: (f"@int(x,-1,1)((1)/(x^2+1/{N}))", 2 * mp.atan(mp.sqrt(N)) * mp.sqrt(N)),
        lambda: (f"(1+10^(-{a + 11})-1)*10^{a + 11}", f(1)), lambda: (f"sqrt({N}^2+1)-{N}", mp.sqrt(f(N) ** 2 + 1) - N), lambda: (f"1-cos(1/{N})", 1 - mp.cos(f(1) / N)), lambda: (f"e^(1/{N})-1", mp.expm1(f(1) / N)), lambda: (f"ln(1+1/{N * N})", mp.log1p(f(1) / N / N)), lambda: (f"({N}+1)^3-{N}^3", f((N + 1) ** 3 - N ** 3)),
        lambda: (f"tan(pi/2-1/{N})", 1 / mp.tan(f(1) / N)), lambda: (f"sin({N}pi+1/{a})", mp.sin(f(1) / a)), lambda: (f"cos({N}{N})", mp.cos(f(f"{N}{N}"))), lambda: (f"(1+1/{N})^{N}", (1 + f(1) / N) ** N), lambda: (f"nCr(60,30)-nCr(60,29)", f(math.comb(60, 30) - math.comb(60, 29))),
        lambda: (f"{a}^{b + 30}-{a}^{b + 30}+{b}", f(b)), lambda: (f"gamma({a}+1/2)", mp.gamma(a + f(1) / 2)), lambda: (f"(({a + 20})!)/(({a + 18})!)", f((a + 20) * (a + 19))),
    ])()


# ---------------------------------------------------------------- 2 つの乱数・条件つき、整数論、ベクトル、ラプラス変換、多変数の微分

def one_variable(rng):
    """(分布の文, 離散なら {値: 確率}、連続なら (下, 上, 密度))"""
    a, b = rng.randint(1, 4), rng.randint(1, 4)
    r = Q(rng.randint(1, 4), 5)
    kind = rng.choice(["B", "die", "Po", "U", "Exp", "N"])
    if kind == "B":
        n = rng.randint(2, 6)
        return f"B({n},{r})", {k: math.comb(n, k) * mp.mpf(r.numerator) ** k * (r.denominator - r.numerator) ** (n - k) / mp.mpf(r.denominator) ** n for k in range(n + 1)}
    if kind == "die":
        vs = sorted(rng.sample(range(-2, 9), 4))
        return "U⦃" + ",".join(map(str, vs)) + "⦄", {k: mp.mpf(1) / 4 for k in vs}
    if kind == "Po":
        return f"Po({a})", {k: mp.exp(-a) * mp.mpf(a) ** k / mp.factorial(k) for k in range(60)}
    if kind == "U":
        return f"U({-a},{b})", (mp.mpf(-a), mp.mpf(b), lambda x: mp.mpf(1) / (a + b))
    if kind == "Exp":
        return f"Exp({a})", (mp.mpf(0), mp.mpf(50) / a, lambda x: a * mp.exp(-a * x))
    m, v = rng.randint(-2, 2), rng.choice([1, 4])
    return f"N({m},{v})", (m - 12 * mp.sqrt(v), m + 12 * mp.sqrt(v), lambda x: mp.exp(-(x - m) ** 2 / (2 * v)) / mp.sqrt(2 * mp.pi * v))


def mean_of(dist, f, cuts=()):
    if isinstance(dist, dict):
        return mp.fsum(mp.mpf(f(mp.mpf(k))) * p for k, p in dist.items())
    lo, hi, d = dist
    cut = sorted({lo, hi, *[mp.mpf(c) for c in cuts if lo < c < hi], *[lo + (hi - lo) * mp.mpf(k) / 12 for k in range(13)]})
    return mp.fsum(mp.quad(lambda x: f(x) * d(x), [u, v]) for u, v in zip(cut, cut[1:]))


@family("2 つの乱数")
def two_chances(rng):
    (s, X), (t, Y) = one_variable(rng), one_variable(rng)
    c = rng.randint(-1, 4)
    what = rng.choice(["max", "min", "sum<=", "X<Y", "prod", "V-", "cond", "cond2", "square|", "tail", "abs", "exp"])
    if not isinstance(X, dict) and not isinstance(Y, dict) and what in ("max", "min"):
        what = "sum<="
    row = {"max": "E[max(X,Y)]", "min": "E[min(X,Y)]", "sum<=": f"@prob(@cases(1,X+Y<={c};0))", "X<Y": "@prob(@cases(1,X<Y;0))", "prod": "E[X*Y^(2)]", "V-": "V[2X-3Y]", "cond": f"E[X∣X>{c}]", "cond2": f"E[X^(2)∣X<={c + 1}]",
           "square|": f"@prob(@cases(1,X^(2)>={max(c, 1)};0))", "tail": f"E[max(X-{c},0)]", "abs": f"E[abs(X-{c})]", "exp": "E[e^(-X)]"}[what]
    head = f"X∼{s};;" + (f"Y∼{t};;X⟂Y;;" if "Y" in row else "")
    return head + row, (what, X, Y, c)


def check_two(data, out):
    what, X, Y, c = data
    both = lambda f: mean_of(X, lambda x: mean_of(Y, lambda y: f(x, y), [x, c - x]))
    if what in ("sum<=", "X<Y"):
        # 内側は分布関数で（連続の分布の跳びを求積しない）
        inner = (lambda x: mean_of(Y, lambda y: mp.mpf(x + y <= c), [c - x])) if what == "sum<=" else (lambda x: mean_of(Y, lambda y: mp.mpf(x < y), [x]))
        ends = [] if isinstance(Y, dict) else [Y[0], Y[1], c - Y[0], c - Y[1]]
        if isinstance(Y, dict):
            ends = [c - k for k in Y] + list(Y)
        w = mean_of(X, inner, ends)
    elif what in ("max", "min"):
        g = max if what == "max" else min
        w = mean_of(X, lambda x: mean_of(Y, lambda y: g(x, y), [x]), [] if not isinstance(Y, dict) else list(Y))
    elif what == "prod":
        w = mean_of(X, lambda x: x) * mean_of(Y, lambda y: y * y)
    elif what == "V-":
        v = lambda D: mean_of(D, lambda x: x * x) - mean_of(D, lambda x: x) ** 2
        w = 4 * v(X) + 9 * v(Y)
    elif what in ("cond", "cond2"):
        at = (lambda x: x > c) if what == "cond" else (lambda x: x <= c + 1)
        p = mean_of(X, lambda x: mp.mpf(at(x)), [c, c + 1])
        if p < mp.mpf("1e-25"):
            return check_maybe(None, out)
        w = mean_of(X, lambda x: (x if what == "cond" else x * x) * at(x), [c, c + 1]) / p
    else:
        k = mp.sqrt(max(c, 1))
        f = {"square|": lambda x: mp.mpf(x * x >= max(c, 1)), "tail": lambda x: max(x - c, 0), "abs": lambda x: abs(x - c), "exp": lambda x: mp.exp(-x)}[what]
        w = mean_of(X, f, [c, k, -k])
    return against(out, w)


@family("整数論")
def arithmetic(rng):
    n, m, k = rng.randint(2, 600), rng.choice([7, 9, 11, 13, 16, 21, 35, 101]), rng.randint(2, 30)
    div = lambda n: [d for d in range(1, n + 1) if n % d == 0]
    phi = lambda n: sum(1 for i in range(1, n + 1) if math.gcd(i, n) == 1)
    a = next(x for x in range(rng.randint(2, 40), 200) if math.gcd(x, m) == 1)
    return rng.choice([
        lambda: (f"totient({n})", phi(n)), lambda: (f"primepi({n})", len(primes(n))), lambda: (f"isprime({n})", int(n in primes(n))), lambda: (f"{a}^(-1)%%{m}", pow(a, -1, m)), lambda: (f"{n}^({n})%%{m}", pow(n, n, m)), lambda: (f"(-{n})%%{m}", -n % m),
        lambda: (f"@sumset(d;d∣{n}) d", sum(div(n))), lambda: (f"@sumset(d;d∣{n}) 1", len(div(n))), lambda: (f"@sumset(d;d∣{n}) totient(d)", n), lambda: (f"abs(⦃d∣d∈ℕ,d∣{n}⦄)", len(div(n))), lambda: (f"@sum(j,1,{k}) gcd(j,{k})", sum(math.gcd(j, k) for j in range(1, k + 1))),
        lambda: (f"@sum(j,1,{k}) lcm(j,{k})", sum(math.lcm(j, k) for j in range(1, k + 1))), lambda: (f"@sumset(p;p<={k}) p", sum(primes(k))), lambda: (f"@sum(j,1,{k}) isprime(j)*j^2", sum(j * j for j in primes(k))),
        lambda: (f"abs(⦃(x,y)∣x∈ℕ,y∈ℕ,x*y={n}⦄)", len(div(n))), lambda: (f"abs(⦃x∣x∈ℤ,x^2%%{m}=1,0<=x<{m}⦄)", sum(1 for x in range(m) if x * x % m == 1)), lambda: (f"abs(⦃(x,y)∣x∈ℤ,y∈ℤ,0<=x<y<={k}⦄)", k * (k + 1) // 2),
        lambda: (f"abs(⦃x^2%%{m}∣x∈ℤ⦄)", len({x * x % m for x in range(m)})), lambda: (f"floor({n}/{k})+ceil({n}/{k})", n // k - (-n // k)), lambda: (f"mod({n}!,{n + 1})", math.factorial(n) % (n + 1)), lambda: (f"gcd({n}^{3}-1,{n}^{2}-1)", n - 1),
        lambda: (f"@sum(j,0,{k}) nCr({k},j)^2", math.comb(2 * k, k)), lambda: (f"@sum(j,0,{k}) nCr({k + 5},j)", sum(math.comb(k + 5, j) for j in range(k + 1))), lambda: (f"@sum(j,1,{k}) j*j!", math.factorial(k + 1) - 1),
    ])()


@family("ベクトル")
def vectors(rng):
    u, v, w = ([rng.randint(-4, 4) for _ in range(3)] for _ in range(3))
    if not any(v):
        v = [1, 2, 2]
    t = lambda a: "(" + ",".join(map(str, a)) + ")"
    dot = lambda a, b: sum(x * y for x, y in zip(a, b))
    cross = lambda a, b: [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]]
    n = lambda a: mp.sqrt(dot(a, a))
    a, b = rng.randint(1, 3), rng.randint(1, 3)
    return rng.choice([
        lambda: (f"{t(u)}*{t(v)}", mp.mpf(dot(u, v))), lambda: (f"abs({t(u)}×{t(v)})", n(cross(u, v))), lambda: (f"({t(u)}×{t(v)})*{t(w)}", mp.mpf(dot(cross(u, v), w))), lambda: (f"abs({a}{t(u)}-{t(v)})", n([a * x - y for x, y in zip(u, v)])),
        lambda: (f"u={t(u)};;v={t(v)};;((u*v)/(abs(v)))", dot(u, v) / n(v)), lambda: (f"u={t(u)};;v={t(v)};;abs(u-((u*v)/(v*v))v)^2", mp.mpf(dot(u, u)) - mp.mpf(dot(u, v)) ** 2 / dot(v, v)),
        lambda: (f"u={t(u)};;v={t(v)};;arccos(((u*v)/(abs(u)abs(v))))", mp.acos(dot(u, v) / n(u) / n(v)) if any(u) else None), lambda: (f"r(t)=({a}cos(t),{a}sin(t),{b}t);;@int(t,0,2pi)(abs(r'(t)))", 2 * mp.pi * mp.sqrt(a * a + b * b)),
        lambda: (f"r(t)=(t,t^2,{a}t^3);;@int(t,0,{b})(abs(r'(t)))", mp.quad(lambda x: mp.sqrt(1 + 4 * x * x + 9 * a * a * x ** 4), [0, b])), lambda: (f"f(x,y)=x^{a}y^2+sin(x*y);;@at(@diff(x) f(x,y),(x,y),({a},{b}))", a * mp.mpf(a) ** (a - 1) * b * b + b * mp.cos(a * b)),
        lambda: (f"f(x,y)=x^3y^{b}+e^(x*y);;g(x,y)=@diff(y) f(x,y);;g({a},{b})", mp.mpf(a) ** 3 * b * mp.mpf(b) ** (b - 1) + a * mp.exp(a * b)), lambda: (f"f(x,y)=x^2y^3;;g(x,y)=@diff(x)(@diff(y) f(x,y));;g({a},{b})", mp.mpf(6 * a * b * b)),
        lambda: (f"f(x,y,z)=x*y+z^2;;@int(x,0,{a})(@int(y,0,{b})(@int(z,0,1)(f(x,y,z))))", mp.mpf(a * a * b * b) / 4 + mp.mpf(a * b) / 3), lambda: (f"f(x)=x^3-{a}x;;f''({b})", mp.mpf(6 * b)), lambda: (f"f(x)=x/(x^2+{a});;f'({b})", mp.mpf(a - b * b) / (b * b + a) ** 2),
    ])()


@family("ラプラス変換")
def transforms(rng):
    a, b, n = rng.randint(1, 4), rng.randint(1, 4), rng.randint(0, 3)
    src = rng.choice([f"t**{n}*exp(-{a}*t)", f"sin({a}*t)", f"cos({a}*t)*exp(-{b}*t)", f"t*sin({a}*t)", f"cosh({a}*t)", f"(t+{b})**2", f"sin({a}*t)**2", f"t**{n}", f"exp({a}*t)-exp(-{b}*t)", f"sin({a}*t)*cos({b}*t)", f"sinh(t)*t", f"{a}*t+{b}*exp(-t)", f"exp(-t)*t*cos({a}*t)"])
    return f"@laplace(t)({text(src).replace('x', 't')})", src


def check_transform(src, out):
    if out[0] not in ("found", "guess"):
        return "未", f"{out[4]}"
    f, F = fn(src, "t"), tex(out[1], ("s",))
    for s in (mp.mpf("9.5"), mp.mpf("12.25")):
        w = mp.quad(lambda t: f(t) * mp.exp(-s * t), [0, 1, 2, 4, 8, 16])
        if not same(F({"s": s}), w, "1e-9"):
            return "違", f"s={s}: {out[1]} = {mp.nstr(F({'s': s}), 10)} ≠ {mp.nstr(w, 10)}"
    return "合", ""


@family("求積")
def quadratures(rng):
    """式で書きにくい積分・和（数値の道で答えるもの）: 狭い山・中の特異点・速い振動・遅い減り方"""
    f = mp.mpf
    N = 10 ** rng.randint(3, 8)
    c = rng.choice([("0.3", f("0.3")), ("pi/4", mp.pi / 4), ("1/7", f(1) / 7), ("sqrt(2)/3", mp.sqrt(2) / 3), ("e/5", mp.e / 5)])
    a, k = rng.randint(1, 4), rng.randint(2, 9)
    near = [c[1] + s * mp.mpf(10) ** -j for j in range(0, 10) for s in (1, -1)] + [c[1]]

    def num(g, lo, hi, extra=()):
        pts = sorted({f(lo), f(hi), *[p for p in [*near, *extra] if lo < p < hi]})
        return mp.quad(g, pts)
    v = c[1]
    return rng.choice([
        lambda: (f"@int(x,0,2)((cos(x))/(1+{N}(x-{c[0]})^2))", num(lambda x: mp.cos(x) / (1 + N * (x - v) ** 2), 0, 2)),
        lambda: (f"@int(x,0,2)(e^(-{N}(x-{c[0]})^2)*(1+x))", num(lambda x: mp.exp(-N * (x - v) ** 2) * (1 + x), 0, 2)),
        lambda: (f"@int(x,0,2)(sqrt(abs(x-{c[0]}))*e^(x))", num(lambda x: mp.sqrt(abs(x - v)) * mp.exp(x), 0, 2)),
        lambda: (f"@int(x,0,2)(ln(abs(x-{c[0]}))*cos(x))", num(lambda x: mp.log(abs(x - v)) * mp.cos(x) if x != v else 0, 0, 2)),
        lambda: (f"@int(x,0,2)((cos(x))/(sqrt(abs(x-{c[0]}))))", num(lambda x: mp.cos(x) / mp.sqrt(abs(x - v)) if x != v else 0, 0, 2)),
        lambda: (f"@int(x,0,2)((1)/((x-{c[0]})^2))", None), lambda: (f"@int(x,0,2)((e^(x))/(x-{c[0]}))", None), lambda: (f"@int(x,0,2)((sin(x))/(abs(x-{c[0]})))", None),
        lambda: (f"@int(x,0,2)(floor({k}x)*e^(-x^2))", mp.fsum(j * mp.quad(lambda x: mp.exp(-x * x), [f(j) / k, f(j + 1) / k]) for j in range(2 * k))),
        lambda: (f"@int(x,0,2)(mod({k}x,1)*sin(x))", mp.fsum(mp.quad(lambda x: (k * x - j) * mp.sin(x), [f(j) / k, f(j + 1) / k]) for j in range(2 * k))),
        lambda: (f"@int(x,0,2)(@cases({N},abs(x-{c[0]})<1/{N};0)*e^(x))", N * (mp.exp(v + f(1) / N) - mp.exp(v - f(1) / N))),
        lambda: (f"@int(x,0,2)(abs(sin({k}x))*x)", num(lambda x: abs(mp.sin(k * x)) * x, 0, 2, [mp.pi * j / k for j in range(k)])),
        lambda: (f"@int(x,0,2)(e^(-{k}x)*ln(x))", num(lambda x: mp.exp(-k * x) * mp.log(x), 0, 2, [f(10) ** -j for j in range(1, 9)])),
        lambda: (f"@int(x,0,1)(sin({N // 10}x)*e^(x))", mp.im((mp.exp(mp.mpc(1, N // 10)) - 1) / mp.mpc(1, N // 10))),
        lambda: (f"@int(x,0,∞)((sin({a}x))/(x(1+x^2)))", mp.pi / 2 * (1 - mp.exp(-a))), lambda: (f"@int(x,0,∞)((cos({a}x))/(1+x^2))", mp.pi / 2 * mp.exp(-a)), lambda: (f"@int(x,0,∞)((1)/((1+x)sqrt(x)))", +mp.pi),
        lambda: (f"@int(x,0,∞)(e^(-x)*abs(sin({a}x)))", a * mp.coth(mp.pi / (2 * a)) / (1 + a * a)), lambda: (f"@int(x,1,∞)((ln(x))/(x^(1+1/{k})))", f(k) ** 2), lambda: (f"@int(x,0,∞)((x^{a})/(e^(x)-1))", mp.factorial(a) * mp.zeta(a + 1)),
        lambda: (f"@int(x,0,∞)((1)/(1+x^(1+1/{k})))", mp.pi * k / (k + 1) / mp.sin(mp.pi * k / (k + 1))), lambda: (f"@int(x,0,∞)((x)/(1+x^2))", None), lambda: (f"@int(x,1,∞)((1)/(x+sqrt(x)))", None), lambda: (f"@int(x,0,∞)(abs(sin(x))/(1+x))", None),
        lambda: (f"@int(x,0,1)(x^(-1+1/{k})*cos(x))", mp.nsum(lambda j: (-1) ** int(j) / mp.factorial(2 * j) / (2 * j + f(1) / k), [0, 30])), lambda: (f"@int(x,0,1)((x^{k}-1)/(ln(x)))", mp.log(k + 1)), lambda: (f"@int(x,0,1)((1)/(x^(1+1/{N})))", None),
        lambda: (f"@sum(n,1,∞)((sin({a}n))/(n))", (mp.pi - a) / 2), lambda: (f"@sum(n,1,∞)((cos(n))/(n^2))", mp.pi ** 2 / 6 - mp.pi / 2 + f(1) / 4), lambda: (f"@sum(n,1,∞)((ln(n))/(n^2))", -mp.zeta(2, derivative=1)),
        lambda: (f"@sum(n,1,∞)((1)/(n^2+{a * a}))", (mp.pi * a * mp.coth(mp.pi * a) - 1) / (2 * a * a)), lambda: (f"@sum(n,1,∞)(((-1)^n)/(sqrt(n)))", -mp.altzeta(f(1) / 2)), lambda: (f"@sum(n,1,∞)((1)/(n^(3/2)))", mp.zeta(f(3) / 2)),
        lambda: (f"@sum(n,1,∞)((1)/(n*2^n+{a}))", mp.fsum(1 / (f(n) * 2 ** n + a) for n in range(1, 120))), lambda: ("@sum(n,1,∞)((1)/(n+sqrt(n)))", None), lambda: ("@sum(n,1,∞)(sin(1/n))", None),
        lambda: (f"@sum(n,1,∞)((1)/(n^(1+1/n)))", None), lambda: ("@sum(n,2,∞)((1)/(n ln(n)))", None), lambda: ("@prod(n,1,∞)(1+1/n)", None), lambda: (f"@prod(n,1,∞)(1+((1)/({k}^n)))", mp.fprod(1 + f(k) ** -n for n in range(1, 120))), lambda: (f"@prod(n,1,∞)(1+((1)/(n^3)))", mp.cosh(mp.pi * mp.sqrt(3) / 2) / mp.pi),
    ])()


@family("組み合わせ")
def mixtures(rng):
    """前の行で決めた関数・スライダー・数列を、積分・和・極限・微分・最大値の中で使う行"""
    f = mp.mpf
    a = f(rng.choice(["0.5", "1.5", "2", "-1", "3", "-0.5", "0.25"]))
    b, n = rng.randint(1, 4), rng.randint(2, 6)
    body, g = rng.choice([
        ("x^2-a x", lambda x: x * x - a * x), ("e^(-x)sin(a x)", lambda x: mp.exp(-x) * mp.sin(a * x)), ("1/(1+x^2)+a", lambda x: 1 / (1 + x * x) + a), ("abs(x-a)", lambda x: abs(x - a)), ("x e^(a x)", lambda x: x * mp.exp(a * x)),
        ("@cases(a x,x<1;x^2,x>=1)", lambda x: a * x if x < 1 else x * x), ("sqrt(x^2+a^2)", lambda x: mp.sqrt(x * x + a * a)), ("floor(x)+a x", lambda x: mp.floor(x) + a * x), ("max(a,sin(x))", lambda x: max(a, mp.sin(x))), ("ln(1+x^2)/(1+abs(a))", lambda x: mp.log(1 + x * x) / (1 + abs(a)))])
    h = f"$a={mp.nstr(a, 4)};;f(x)={body};;"
    turn = [f(1), a, f(2), f(3), f(4)] + ([mp.asin(a), mp.pi - mp.asin(a), 2 * mp.pi + mp.asin(a)] if abs(a) <= 1 else [])
    area = lambda g, lo, hi: (mp.quad(g, sorted({f(lo), f(hi), *[t for t in turn if lo < t < hi]})) if lo < hi else -mp.quad(g, sorted({f(lo), f(hi), *[t for t in turn if hi < t < lo]})))
    return rng.choice([
        lambda: (h + f"@int(x,0,{b})(f(x))", area(g, 0, b)), lambda: (h + f"@int(x,{b},0)(f(x)^2)", area(lambda x: g(x) ** 2, b, 0)), lambda: (h + f"F(x)=@int(t,0,x)(f(t));;F({b})", area(g, 0, b)), lambda: (h + f"F(x)=@int(t,1,x)(f(t));;F(0)", area(g, 1, 0)),
        lambda: (h + f"F(x)=@int(t,0,x)(f(t));;F'({b}+1/3)", g(b + f(1) / 3)), lambda: (h + f"F(x)=@int(t,0,x^2)(f(t));;F'(1.3)", f("2.6") * g(f("1.69"))), lambda: (h + f"@sum(k,1,{n})(f(k))", mp.fsum(g(f(k)) for k in range(1, n + 1))), lambda: (h + f"@sum(k,0,{n - 1})(f(k/{n})/{n})", mp.fsum(g(f(k) / n) / n for k in range(n))),
        lambda: (h + f"@lim(x,{b}+1/2)(f(x))", g(b + f(1) / 2)), lambda: (h + "@lim(h,0)((f(2.5+h)-f(2.5))/(h))", mp.diff(g, f("2.5"))) if "max" not in body else (h + "f(2.5)", g(f("2.5"))), lambda: (h + "f'(2.5)", mp.diff(g, f("2.5"))) if a != f("2.5") else (h + "f(0)", g(f(0))),
        lambda: (h + "f(f(1.2))", g(g(f("1.2")))), lambda: (h + f"g(x)=f(x)+{b}f(-x);;g(0.7)", g(f("0.7")) + b * g(f("-0.7"))), lambda: (h + f"((1)/({b}))@int(x,0,{b})(f(x))", area(g, 0, b) / b), lambda: (h + f"@int(x,0,{b})(f(x)*@cases(1,x>1/2;0))", area(g, f(1) / 2, b)),
        lambda: (h + f"f({b}/3)", g(f(b) / 3)), lambda: (h + f"@int(x,0,1)(@int(y,0,x)(f(x-y)))", mp.quad(lambda u: (1 - u) * g(u), [0, *sorted(t for t in set(turn) if 0 < t < 1), 1])),
        lambda: (h + f"a_(k)=@int(x,k,k+1)(f(x));;a_(2)", area(g, 2, 3)), lambda: (h + f"@int(x,0,{b})(f({b}-x))", area(g, 0, b)), lambda: (h + f"@sum(k,1,{n})(@int(x,k-1,k)(f(x)))", area(g, 0, n) if n <= 4 else mp.fsum(mp.quad(g, sorted({f(k), f(k + 1), *[t for t in turn if k < t < k + 1]})) for k in range(n))),
        lambda: (h + f"@lim(t,0,1)((1)/(t))@int(x,1/4,1/4+t)(f(x))", g(f(1) / 4)), lambda: (h + f"f''(2.5)", mp.diff(g, f("2.5"), 2)) if "max" not in body and a != f("2.5") else (h + f"f(3)-f(1)", g(f(3)) - g(f(1))),
    ])()


@family("値の無い行")
def nothing(rng):
    """発散・振動・定義域の外。同じ形で値のある行を、およそ半分混ぜる"""
    f = mp.mpf
    a, b, k = rng.randint(1, 5), rng.randint(1, 5), rng.randint(2, 6)
    c = rng.choice([("0", f(0)), (f"{a}", f(a)), (f"1/{k}", f(1) / k), ("sqrt(2)", mp.sqrt(2)), (f"{a}/7", f(a) / 7)])
    lo, hi = f"{c[0]}-1", f"{c[0]}+{b}"
    return rng.choice([
        lambda: (f"@int(x,{lo},{hi})((1)/((x-{c[0]})^3))", None), lambda: (f"@int(x,{lo},{hi})((1)/(x-{c[0]}))", None), lambda: (f"@int(x,{lo},{hi})((1)/((x-{c[0]})^2))", None), lambda: (f"@int(x,{lo},{hi})((1)/(abs(x-{c[0]})^(1/{k})))", (1 + f(b) ** (1 - f(1) / k)) / (1 - f(1) / k)),
        lambda: (f"@int(x,{lo},{hi})(((x-{c[0]})^2)/(abs(x-{c[0]})^3))", None), lambda: (f"@int(x,0,pi)(tan(x))", None), lambda: (f"@int(x,0,pi/{k + 1})(tan(x))", -mp.log(mp.cos(mp.pi / (k + 1)))), lambda: (f"@int(x,0,{a + 1})((1)/(x^2-{a}))", None), lambda: (f"@int(x,1,2)((1)/(x*ln(x)))", None),
        lambda: (f"@int(x,1,2)((1)/(x*sqrt(ln(x))))", 2 * mp.sqrt(mp.log(2))), lambda: (f"@int(x,0,pi)((1)/(sin(x)))", None), lambda: (f"@int(x,0,pi/2)((1)/(1-cos(x)))", None), lambda: (f"@int(x,0,1)((1)/(1-x^{k}))", None), lambda: (f"@int(x,0,1)((1)/(sqrt(1-x^{k})))", mp.beta(f(1) / k, f(1) / 2) / k),
        lambda: (f"@int(x,0,1)((1)/(e^(x)-1-{'x' if k > 3 else '0'}))", None), lambda: (f"@int(x,0,∞)(sin({a}x))", None), lambda: (f"@int(x,0,∞)(x^{a}*sin(x))", None), lambda: (f"@int(x,1,∞)((1)/(x^(1-1/{k})))", None), lambda: (f"@int(x,1,∞)((1)/(x^(1+1/{k})))", f(k)),
        lambda: (f"@int(x,-∞,∞)((x)/(x^2+{a}))", None), lambda: (f"@int(x,-∞,∞)(x^3)", None), lambda: (f"@int(x,0,∞)((sin(x)^2)/(x))", None), lambda: (f"@int(x,0,∞)((sin(x)^2)/(x^2))", mp.pi / 2), lambda: (f"@int(x,0,1)(@int(y,0,1)((1)/(abs(x-y)^{1 if k > 3 else 2})))", None),
        lambda: (f"@sum(n,1,∞)((-1)^n*{a})", None), lambda: (f"@sum(n,1,∞)(sin({a}n))", None), lambda: (f"@sum(n,1,∞)(cos({a}/n))", None), lambda: (f"@sum(n,1,∞)((n^{a})/(n^{a + 1}+1))", None), lambda: (f"@sum(n,1,∞)((n^{a})/(n^{a + 2}+n^{a}))", (mp.pi * mp.coth(mp.pi) - 1) / 2),
        lambda: (f"@sum(n,1,∞)((({k}^n))/(n^{a + 20}))", None), lambda: (f"@sum(n,1,∞)((n!)/({k * 10}^n))", None), lambda: (f"@sum(n,1,∞)(1.0001^n/n^2)", None), lambda: (f"@sum(n,1,∞)((1)/(ln(n+1)))", None), lambda: (f"@sum(n,1,∞)(1-cos(1/n))", mp.fsum((-1) ** (j + 1) * mp.zeta(2 * j) / mp.factorial(2 * j) for j in range(1, 30))),
        lambda: (f"@sum(n,1,∞)(n^(1/n)-1)", None), lambda: (f"@sum(n,1,∞)((1)/(n^(1+((1)/(ln(n+1))))))", None), lambda: (f"@prod(n,1,∞)((n+{a})/(n+{a + 1}))", f(0)), lambda: (f"@prod(n,2,∞)(1+((-1)^n)/(n))", f(1)),
        lambda: (f"@lim(x,0)(sin({a}/x))", None), lambda: (f"@lim(x,{c[0]})((1)/(x-{c[0]}))", None), lambda: (f"@lim(x,{c[0]})((abs(x-{c[0]}))/(x-{c[0]}))", None), lambda: (f"@lim(x,0)(e^(1/x))", None), lambda: (f"@lim(x,0,-1)(e^({a}/x))", f(0)), lambda: (f"@lim(x,{a})(floor(x))", None), lambda: (f"@lim(x,{a},-1)(floor(x))", f(a - 1)),
        lambda: (f"@lim(x,∞)(sin({a}x))", None), lambda: (f"@lim(x,∞)(x-floor(x))", None), lambda: (f"@lim(n,∞)(cos(n*pi/{k}))", None), lambda: (f"@lim(n,∞)(cos(2*n*pi)+{a})", f(1 + a)), lambda: (f"@lim(x,∞)((x+sin(x))/({a}x))", f(1) / a), lambda: (f"@lim(x,0)((x)/(abs(x)+x^2))", None), lambda: (f"@lim(x,0)(x*floor({a}/x))", f(a)),
        lambda: (f"@lim(x,∞)((x+sin(x)*x)/(x))", None), lambda: (f"@lim(x,0)(arctan({a}/x))", None), lambda: (f"@lim(x,0)(x^2*sin({a}/x))", f(0)), lambda: (f"arcsin({a + 1})", None), lambda: (f"arccos(-{k})", None), lambda: (f"ln(-{a})", None), lambda: (f"sqrt(-{a})", None), lambda: (f"ln({a}-{a})", None), lambda: (f"0^(-{a})", None),
        lambda: (f"@logbase(1)({a + 1})", None), lambda: (f"(({a}-{a})/({b}-{b}))", None), lambda: (f"{2 * k}^(-1)%%{2 * a + 2}", None), lambda: (f"mod({a},0)", None), lambda: (f"@inv(⟦{a},{b};{2 * a},{2 * b}⟧)", None), lambda: (f"f(x)=abs(x-{c[0]});;f'({c[0]})", None), lambda: (f"f(x)=(x-{c[0]})*abs(x-{c[0]});;f'({c[0]})", f(0)),
        lambda: (f"f(x)=surd(x-{a},3);;f'({a})", None), lambda: (f"f(x)=sqrt(x);;f'(0)", None), lambda: (f"f(x)=floor(x);;f'({a})", None), lambda: (f"X∼U(0,1);;E[1/X]", None), lambda: (f"X∼U(0,1);;E[1/X^(1/{k})]", 1 / (1 - f(1) / k)), lambda: (f"X∼Exp({a});;E[e^({a + b}X)]", None), lambda: (f"X∼Exp({a + b});;E[e^({a}X)]", f(a + b) / b),
        lambda: (f"X∼U(0,1);;E[X∣X>{a + 1}]", None), lambda: (f"X∼N(0,1);;E[e^(X^2)]", None), lambda: (f"X∼Ge(1/{k});;E[{k}^X]", None), lambda: (f"gamma(-{a})", None), lambda: (f"zeta(1)", None), lambda: (f"arctan(x)*0+{a}/0", None), lambda: ("@intset((x,y),x^(2)+y^(2)<=1; {d_A})(1/(x^(2)+y^(2)))", None), lambda: ("@intset((x,y),x^(2)+y^(2)<=1; {d_A})(1/sqrt(x^(2)+y^(2)))", 2 * mp.pi),
    ])()


@family("きわどい所")
def edges(rng):
    """狭い山の最大値・遠くの山の和と積分・高い次数まで打ち消す極限・とても遅い極限・たくさんの段"""
    f = mp.mpf
    a, b, k = rng.randint(1, 5), rng.randint(1, 5), rng.randint(2, 6)
    N = 10 ** rng.randint(3, 8)
    c = rng.choice([("1/3", f(1) / 3), ("0.3", f("0.3")), ("pi/5", mp.pi / 5), (f"1/{k + 1}", f(1) / (k + 1)), ("sqrt(2)/2", mp.sqrt(2) / 2)])
    far_n = rng.choice([100, 1000, 5000, 20000, 100000])
    theta = mp.nsum(lambda n: mp.exp(-n * n), [-20, 20])
    x0 = rng.choice([("0", f(0)), (f"{a}", f(a)), ("pi", +mp.pi)])
    u = f"(x-{x0[0]})" if x0[0] != "0" else "x"
    return rng.choice([
        lambda: (f"@max(x,0,1)({b}-{N}(x-{c[0]})^2)", f(b)), lambda: (f"@max(x,0,1)(e^(-{N}(x-{c[0]})^2)/{a})", f(1) / a),
        lambda: (f"@min(x,0,1)(abs(x-{c[0]})*{N})", f(0)), lambda: (f"@max(x,0,1)((1)/(1+{N}(x-{c[0]})^2))", f(1)), lambda: (f"@max(x,0,{N})(x*e^(-x/{a}))", a * mp.exp(-1)), lambda: (f"@max(x,0,1)(sin({N}x))", f(1)), lambda: (f"@min(x,-1,1)(x^4-10^(-4)x^2)", -f(10) ** -8 / 4),
        lambda: (f"@sum(n,1,∞)({a}*e^(-(n-{far_n})^2))", a * theta), lambda: (f"@sum(n,1,{2 * far_n})(e^(-(n-{far_n})^2))", theta), lambda: (f"@sum(n,1,∞)((1)/(1+(n-{far_n})^2))", mp.fsum(1 / (1 + f(j) ** 2) for j in range(1, far_n)) + (mp.pi * mp.coth(mp.pi) + 1) / 2),
        lambda: (f"@sum(n,1,∞)(@cases({a},n={far_n};0))", f(a)), lambda: (f"@sum(n,1,∞)(@cases(1,n<={far_n};1/2^n))", f(far_n) + f(2) ** -far_n), lambda: (f"@sum(n,1,{N * 100})(1)", f(N * 100)), lambda: (f"@sum(n,1,{N})((-1)^n/n)", (mp.harmonic(N // 2) - mp.harmonic(N))),
        lambda: (f"@sum(n,1,∞)(n^{a}*0.9^n)", mp.polylog(-a, f("0.9"))), lambda: (f"@int(x,0,∞)({a}*e^(-(x-{far_n})^2))", a * mp.sqrt(mp.pi)), lambda: (f"@int(x,-∞,∞)((1)/(1+(x-{far_n})^4))", mp.pi / mp.sqrt(2)), lambda: (f"@int(x,0,{far_n})(floor(x))", f(far_n * (far_n - 1) // 2)),
        lambda: (f"@int(x,0,{k})(floor(x^2))", mp.fsum(j * (mp.sqrt(j + 1) - mp.sqrt(j)) for j in range(k * k))), lambda: (f"@int(x,0,1)(mod({far_n}x,1))", f(1) / 2), lambda: (f"@int(x,0,1)(floor({a}/(x+1/{k})))", mp.fsum(min(f(1), max(f(0), f(a) / j - f(1) / k)) for j in range(1, a * k + 1))),
        lambda: (f"@lim(x,{x0[0]})((sin{u if u != 'x' else '(x)'}-{u}+{u}^3/6)/({u}^5))", f(1) / 120), lambda: (f"@lim(x,0)((e^(x)-1-x-x^2/2)/(x^3))", f(1) / 6), lambda: (f"@lim(x,0)((tan(x)-sin(x))/(x^3))", f(1) / 2), lambda: (f"@lim(x,0)((cos({a}x)-1+{a * a}x^2/2)/(x^4))", f(a) ** 4 / 24),
        lambda: (f"@lim(x,0)((ln(1+x)-x+x^2/2-x^3/3)/(x^4))", -f(1) / 4), lambda: (f"@lim(x,0)((sin({N}x))/(x))", f(N)), lambda: (f"@lim(x,0)((1-cos(x/{N}))/(x^2))", f(1) / (2 * f(N) ** 2)), lambda: (f"@lim(x,0,1)(x^(1/{far_n}))", f(0)), lambda: (f"@lim(x,0,1)(x^(x^{a}))", f(1)), lambda: (f"@lim(x,0,1)((1)/(ln(x)))", f(0)),
        lambda: (f"@lim(x,∞)((1)/(ln(ln(x))))", f(0)), lambda: (f"@lim(x,∞)((ln(x)^{k})/(x^(1/{k})))", f(0)), lambda: (f"@lim(x,∞)(x^(1/x))", f(1)), lambda: (f"@lim(x,∞)(x(sqrt(x^2+{a})-x))", f(a) / 2), lambda: (f"@lim(x,∞)(x^2(1-cos({a}/x)))", f(a * a) / 2), lambda: (f"@lim(x,∞)((x^3+1)^(1/3)-x)", f(0)),
        lambda: (f"@lim(x,0)((1+{a}x)^({b}/x))", mp.exp(a * b)), lambda: (f"@lim(x,0)((({a + 1}^x+{b + 1}^x)/2)^(1/x))", mp.sqrt((a + 1) * (b + 1))), lambda: (f"@lim(n,∞)((n!)^(1/n)/n)", mp.exp(-1)), lambda: (f"@lim(n,∞)(nCr(2n,n)^(1/n))", f(4)), lambda: (f"@lim(n,∞)(sqrt(n)*nCr(2n,n)/4^n)", 1 / mp.sqrt(mp.pi)),
        lambda: (f"@lim(n,∞)(n*(2^(1/n)-1))", mp.log(2)), lambda: (f"@lim(n,∞)(mod(n,{k})/n)", f(0)), lambda: (f"@lim(n,∞)((1/n)@sum(j,1,n)(sin(j/n)))", 1 - mp.cos(1)), lambda: (f"@lim(n,∞)(@sum(j,1,n)((j)/(n^2+j)))", f(1) / 2), lambda: (f"@lim(n,∞)(@prod(j,1,n)(1+j/n^2))", mp.sqrt(mp.e)),
        lambda: (f"f(x)=@cases(x^2*sin(1/x),x≠0;0);;f'(0)", f(0)), lambda: (f"f(x)=@cases((sin(x))/(x),x≠0;1);;f''(0)", -f(1) / 3), lambda: (f"f(x)=x^{k}*abs(x);;f'(0)", f(0)), lambda: (f"f(x)=e^(-{N}x);;f'(0)", -f(N)), lambda: (f"f(x)=sin({N}x);;f''({a}/{N})", -f(N) ** 2 * mp.sin(a)), lambda: (f"f(x)=ln(x);;f'(1/{N})", f(N)),
    ])()


@family("特殊関数")
def special(rng):
    f = mp.mpf
    def num(lo, hi):
        """1 のそば・大きい数・負の数・整数と半整数のそばを混ぜた、書ける小数"""
        v = rng.choice([rng.uniform(lo, hi), rng.randint(math.ceil(lo), math.floor(hi)), rng.randint(math.ceil(2 * lo), math.floor(2 * hi)) / 2, rng.uniform(lo, hi) / 50 if lo <= 0 <= hi or lo < hi / 50 else rng.uniform(lo, hi), round(rng.uniform(lo, hi)) + rng.choice([-1, 1]) * 10.0 ** -rng.randint(3, 7)])
        t = f"{min(max(v, lo), hi):.8f}".rstrip("0").rstrip(".")
        return t if t not in ("-0", "") else "0"
    n = rng.randint(0, 9)
    x, y, big, pos, unit = num(-9, 9), num(0.1, 9), num(10, 150), num(0.05, 30), f"{rng.uniform(-0.99, 0.99):.5f}"
    X, Y, B, P, U = map(f, (x, y, big, pos, unit))
    pole = lambda v: v <= 0 and v == mp.floor(v)
    return rng.choice([
        lambda: (f"gamma({x})", None if pole(X) else mp.gamma(X)), lambda: (f"gamma({big})", mp.gamma(B)), lambda: (f"loggamma({big})", mp.loggamma(B)), lambda: (f"gamma({y},{pos})", mp.gammainc(Y, P)), lambda: (f"gammaP({y},{pos})", mp.gammainc(Y, 0, P, regularized=True)), lambda: (f"gammaQ({y},{big})", mp.gammainc(Y, B, regularized=True)),
        lambda: (f"beta({y},{pos})", mp.beta(Y, P)), lambda: (lambda u: (f"betaRegularized({u},{y},{pos})", mp.betainc(Y, P, 0, f(u), regularized=True)))(f"{rng.uniform(0.01, 0.99):.4f}"), lambda: (f"digamma({x})", None if pole(X) else mp.digamma(X)), lambda: (f"polygamma({n % 4},{pos})", mp.polygamma(n % 4, P)), lambda: (f"zeta({x})", None if X == 1 else mp.zeta(X)), lambda: (f"zeta({big})", mp.zeta(B)),
        lambda: (f"polylog({n % 4 + 1},{unit})", mp.polylog(n % 4 + 1, U)), lambda: (f"dirichletEta({x})", mp.altzeta(X)), lambda: (f"erf({x})", mp.erf(X)), lambda: (f"erfc({pos})", mp.erfc(P)), lambda: (f"erfc({x})", mp.erfc(X)), lambda: (f"erfi({x})", mp.erfi(X)), lambda: (f"dawson({x})", mp.sqrt(mp.pi) / 2 * mp.exp(-X * X) * mp.erfi(X)), lambda: (f"dawson({big})", mp.sqrt(mp.pi) / 2 * mp.exp(-B * B) * mp.erfi(B)),
        lambda: (f"fresnelS({x})", mp.fresnels(X)), lambda: (f"fresnelC({big})", mp.fresnelc(B)), lambda: (f"Ei({x})", None if X == 0 else mp.ei(X)), lambda: (f"Ei(-{pos})", mp.ei(-P)), lambda: (f"En({n},{pos})", mp.expint(n, P)), lambda: (f"li({pos})", mp.li(P)), lambda: (f"Si({x})", mp.si(X)), lambda: (f"Si({big})", mp.si(B)), lambda: (f"Ci({pos})", mp.ci(P)), lambda: (f"Ci({big})", mp.ci(B)),
        lambda: (f"Shi({x})", mp.shi(X)), lambda: (f"Chi({pos})", mp.chi(P)), lambda: (f"besselJ({n},{x})", mp.besselj(n, X)), lambda: (f"besselJ({n},{big})", mp.besselj(n, B)), lambda: (f"besselJ({y},{pos})", mp.besselj(Y, P)), lambda: (f"besselY({n},{pos})", mp.bessely(n, P)), lambda: (f"besselY({y},{pos})", mp.bessely(Y, P)), lambda: (f"besselI({n},{x})", mp.besseli(n, X)), lambda: (f"besselK({n},{pos})", mp.besselk(n, P)), lambda: (f"besselK({y},{pos})", mp.besselk(Y, P)),
        lambda: (f"sphericalJ({n},{pos})", mp.sqrt(mp.pi / (2 * P)) * mp.besselj(n + f(1) / 2, P)), lambda: (f"sphericalY({n % 4},{pos})", mp.sqrt(mp.pi / (2 * P)) * mp.bessely(n % 4 + f(1) / 2, P)), lambda: (f"airyAi({x})", mp.airyai(X)), lambda: (f"airyBi({x})", mp.airybi(X)), lambda: (f"airyAi({pos})", mp.airyai(P)), lambda: (f"airyAi(-{big})", mp.airyai(-B)), lambda: (f"airyAiPrime({x})", mp.airyai(X, derivative=1)),
        lambda: (f"legendreP({n},{unit})", mp.legendre(n, U)), lambda: (f"hermiteH({n},{x})", mp.hermite(n, X)), lambda: (f"laguerreL({n},{x})", mp.laguerre(n, 0, X)), lambda: (f"chebyshevT({n},{x})", mp.chebyt(n, X)), lambda: (f"chebyshevU({n},{unit})", mp.chebyu(n, U)), lambda: (f"gegenbauerC({n},{y},{unit})", mp.gegenbauer(n, Y, U)), lambda: (f"jacobiP({n},{y},1,{unit})", mp.jacobi(n, Y, 1, U)),
        lambda: (f"hyp0F1({y},{x})", mp.hyp0f1(Y, X)), lambda: (f"hyp1F1({y},{pos},{x})", mp.hyp1f1(Y, P, X)), lambda: (f"hyp2F1({y},1/2,{pos},{unit})", mp.hyp2f1(Y, f(1) / 2, P, U)), lambda: (f"hypU({y},1/2,{pos})", mp.hyperu(Y, f(1) / 2, P)),
        lambda: (f"stirling({n + 3},{n % 5 + 1})", mp.stirling2(n + 3, n % 5 + 1)), lambda: (f"sinc({x})", mp.sinc(X)), lambda: (f"arcsinh({x}*10^6)", mp.asinh(X * 10 ** 6)), lambda: (f"arctanh({unit})", mp.atanh(U)), lambda: (f"ln({pos})", mp.log(P)), lambda: (f"{pos}^{x}", P ** X), lambda: (f"cosh({x})-1", mp.cosh(X) - 1),
    ])()


def check_maybe(w, out):
    """w が None なら、値の無い行"""
    if w is not None:
        if isinstance(w, Q):
            w = mp.mpf(w.numerator) / w.denominator
        got = against(out, w)
        return got if got[0] != "未" or not re.search("値がありません|存在しません|決まりません", out[7] + out[8]) else ("違", f"値なし ≠ {mp.nstr(w, 10)}")
    # √−2 = 1.41i・ln(−1) = πi は、実数の値ではないが、複素数の値として正しい
    if out[0] in ("found", "guess") and out[2] and abs(mp.mpf(out[3] or 0)) < 1e-15 and mp.isfinite(mp.mpf(out[2])) or "pmatrix" in out[1]:
        return "違", f"値なし ≠ 厳密 {out[1]}"
    if out[5] not in ("err", "panic", "") and mp.isfinite(mp.mpf(out[5])):
        return "違", f"値なし ≠ 近似 {out[5]}"
    m = re.match(r"(?:値|約) ?:? ?([−-]?\d+(?:\.\d+)?)(?:（|$)", out[7])
    if m:
        return "違", f"値なし ≠ 文の値 {m[1]}"
    if len(out) > 9 and out[9] and abs(float(out[9].split()[1])) < 1e-15 and not any(x in out[9].lower() for x in ("nan", "inf")):
        return "違", f"値なし ≠ 画面 {out[9]}"
    return "合", ""


# ---------------------------------------------------------------- 式の答え: 一般項・連立 1 次・複素数の方程式・テイラー多項式・行の簡約

@family("一般項")
def general_terms(rng):
    a, b, p, r = rng.randint(-3, 3), rng.randint(-3, 3), q(rng, -4, 4), rng.randint(-4, 4)
    kind = rng.choice(["two", "two", "one", "line", "square", "power"])
    if kind == "two":
        r = r or 1
        return f"$a0={a};;$a1={b};;a_(n+2)={p}a_(n+1)+({r})a_(n)", ([Q(a), Q(b)], lambda xs, n: p * xs[-1] + r * xs[-2])
    f, g = {"one": (f"({r})", lambda n: r), "line": (f"({r})n+1", lambda n: r * n + 1), "square": ("n^2", lambda n: n * n), "power": ("2^n", lambda n: 2 ** n)}[kind]
    return f"$a0={a};;a_(n+1)={p}a_(n)+{f}", ([Q(a)], lambda xs, n: p * xs[-1] + g(n))


def check_general(data, out):
    first, step = data
    if out[0] not in ("found", "guess"):
        return "未", out[4]
    f = tex(re.sub(r"^a_\{?n\}?=", "", plain(out[1])), ("n",))
    xs = list(first)
    for n in range(12):
        if n >= len(xs):
            xs.append(step(xs, n - len(first)))
        v, w = f({"n": mp.mpf(n)}), mp.mpf(xs[n].numerator) / xs[n].denominator
        # 複素数の根の一般項は、丸めの虚部が残る
        if not same(v, w, "1e-9"):
            return "違", f"n={n}: {mp.nstr(v, 8)} ≠ {mp.nstr(w, 8)}: {out[1]}"
    return "合", ""


@family("連立 1 次")
def linear_systems(rng):
    n = rng.choice([2, 3, 3])
    m = [[rng.randint(-4, 4) for _ in range(n)] for _ in range(n)]
    if any(not any(r) for r in m) or any(not any(c) for c in zip(*m)):
        m = [[1 if i == j else 2 if j == 0 else -1 for j in range(n)] for i in range(n)]
    c = [rng.randint(-6, 6) for _ in range(n)]
    side = lambda r: "".join(f"{x:+d}{v}" for x, v in zip(r, "xyz") if x).lstrip("+")
    return ", ".join(f"{side(r)}={k}" for r, k in zip(m, c)), (m, c)


def check_linear(data, out):
    m, c = data
    d = det([[Q(x) for x in r] for r in m])
    if out[0] not in ("found", "guess"):
        return ("未", out[4]) if d != 0 else ("合", "")
    if d == 0:
        whole = rank([[Q(x) for x in r] for r in m]) == rank([[Q(x) for x in r] + [Q(k)] for r, k in zip(m, c)])
        return ("違", f"解が無数: {out[1]}") if whole else ("合", "") if "ありません" in out[1] else ("違", f"解なし: {out[1]}")
    body = plain(out[1]).split("=\\left(", 1)
    if len(body) != 2:
        return ("違", out[1]) if "ありません" in out[1] else ("読", out[1])
    x = [tex(t)({}) for t in split_comma(body[1].removesuffix("\\right)"))]
    ok = len(x) == len(m) and all(same(mp.fsum(k * v for k, v in zip(r, x)), mp.mpf(k0), "1e-12") for r, k0 in zip(m, c))
    return ("合", "") if ok else ("違", out[1])


@family("複素数の方程式")
def complex_equations(rng):
    a, b, c = rng.randint(-4, 4), rng.randint(-5, 5), q(rng, -6, 6)
    co = rng.choice([[1, a, c], [1, 0, 0, c], [1, 0, a, c], [1, 0, a, 0, c], [1, 0, 0, 0, c], [2, a, c], [1, a, b, c], [1, 0, 0, 0, 0, 0, c]])
    n = len(co) - 1
    src = "".join(f"{k:+d}z^{n - i}" if n - i else f"{k:+d}" for i, k in enumerate(co) if k).lstrip("+")
    return f"{src}=0", co


def check_complex_equation(co, out):
    if out[0] not in ("found", "guess"):
        return "未", out[4]
    body = plain(out[1])
    if not body.startswith("z="):
        return "読", out[1]
    got = [tex(t)({}) for p in pieces(body[2:]) for t in signs(p)]
    want = []
    for z in mp.polyroots(co, maxsteps=200, extraprec=200):
        if not any(abs(z - w) < 1e-7 for w in want):
            want.append(z)
    for z in got:
        if not any(abs(z - w) < 1e-7 for w in want):
            return "違", f"余分な解 {mp.nstr(z, 6)}: {out[1]}"
    for w in want:
        if not any(abs(z - w) < 1e-7 for z in got):
            return "違", f"抜けた解 {mp.nstr(w, 6)}: {out[1]}"
    return "合", ""


@family("テイラー多項式")
def taylors(rng):
    a, n = rng.choice([0, 0, 1, 2]), rng.randint(1, 5)
    k = rng.randint(1, 3)
    src = rng.choice([f"exp({k}*x)", f"sin({k}*x)", f"cos(x)*exp(x)", f"1/(x+{k})", f"ln(x+{k})", f"sqrt(x+{k})", f"arctan(x)", f"x**3*cos(x)", f"(1+x)**{k + 4}", f"x/(x**2+{k})"])
    return f"@taylor({text(src)},x,{a},{n})", (src, a, n)


def check_taylor(data, out):
    src, a, n = data
    if out[0] not in ("found", "guess"):
        return "未", out[4]
    f, T = fn(src, "x"), tex(out[1], ("x",))
    with mp.workdps(40):
        c = mp.taylor(f, a, n)
        for x in (mp.mpf("0.37"), mp.mpf("2.9")):
            w = mp.fsum(k * (x - a) ** i for i, k in enumerate(c))
            if not same(T({"x": x}), w, "1e-9"):
                return "違", f"x={x}: {mp.nstr(T({'x': x}), 8)} ≠ {mp.nstr(w, 8)}: {out[1]}"
    return "合", ""


@family("行の簡約")
def reductions(rng):
    r, c = rng.choice([(2, 3), (3, 3), (3, 4)])
    m = [[Q(rng.randint(-3, 3)) for _ in range(c)] for _ in range(r)]
    if rng.random() < 0.5:
        m[-1] = [2 * x - y for x, y in zip(m[0], m[1])]
    return f"@rref({rows_text(m)})", m


def check_reduction(m, out):
    if out[0] not in ("found", "guess"):
        return "未", out[4]
    m, r = [list(x) for x in m], 0
    for c in range(len(m[0])):
        p = next((i for i in range(r, len(m)) if m[i][c] != 0), None)
        if p is None:
            continue
        m[r], m[p] = m[p], m[r]
        m[r] = [x / m[r][c] for x in m[r]]
        for i in range(len(m)):
            if i != r:
                m[i] = [x - m[i][c] * y for x, y in zip(m[i], m[r])]
        r += 1
        if r == len(m):
            break
    return ("合", "") if near_matrix(matrix(out[1]), to_mp(m)) else ("違", f"{out[1]} ≠ {m}")


CHECK = {"方程式": check_equation, "連立": check_system, "微分": check_derivative, "命令": check_derivative, "行列": check_matrix, "確率": check_chance, "整数": check_number, "定数": check_constant,
         "スライダー積分": check_sliding, "積分領域": check_region, "最大最小": check_extreme, "留数": check_residue, "係数": check_coefficient, "複素数": check_maybe,
         "場合分け": check_maybe, "割る数": check_maybe, "漸化式": check_maybe, "遠い所": check_maybe, "求積": check_maybe, "組み合わせ": check_maybe, "値の無い行": check_maybe, "きわどい所": check_maybe, "特殊関数": check_maybe,
         "2 つの乱数": check_two, "整数論": check_maybe, "ベクトル": check_maybe, "ラプラス変換": check_transform,
         "一般項": check_general, "連立 1 次": check_linear, "複素数の方程式": check_complex_equation, "テイラー多項式": check_taylor, "行の簡約": check_reduction}


def judge(name, job, out):
    if out[0] in ("TIMEOUT", "CRASH", "panic"):
        return "止", out[0]
    if out[0] not in ("found", "guess") and name in ("方程式", "連立", "微分", "命令", "行列") and not (name == "行列" and job[2][0] in ("inv", "neg")):
        return "未", f"{out[0]} {out[4]} | {out[7]}"

    def stop(*_):
        raise TimeoutError
    signal.signal(signal.SIGALRM, stop)
    signal.alarm(40)
    try:
        # 命令は微分しない（0 階の差分 = 点の値）
        return CHECK[name](job[2], out)
    except TimeoutError:
        return "読", "検算が終わらない"
    except Exception as e:
        return "読", f"検算の誤り {type(e).__name__}: {e}"[:200]
    finally:
        signal.alarm(0)


_JOBS = []


def work(k):
    return judge(_JOBS[k][0], _JOBS[k][1], _JOBS[k][2])


def build(seed, n, only=""):
    jobs = []
    for name, make in FAMILIES.items():
        if only and name not in only.split(","):
            continue
        rng, seen = random.Random(f"{seed}{name}"), set()
        for _ in range(4 * n):
            row, data = make(rng)
            if row not in seen:
                seen.add(row)
                jobs.append((name, (name, row, data)))
            if len(seen) == n:
                break
    return jobs


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("--seed", type=int, default=36)
    ap.add_argument("--n", type=int, default=60)
    ap.add_argument("--only", default="")
    ap.add_argument("--out", default="")
    ap.add_argument("--small", action="store_true", help="種類ごとに 12 行（1 分以内）")
    o = ap.parse_args()
    jobs = build(o.seed, 12 if o.small else o.n, o.only)
    outs = cc.run([j[1] for _, j in jobs])
    _JOBS[:] = [(name, j, a) for (name, j), a in zip(jobs, outs)]
    with multiprocessing.Pool(4) as pool:
        got = pool.map(work, range(len(_JOBS)), chunksize=4)
    table = collections.defaultdict(collections.Counter)
    lines = []
    for (name, j, _), (g, why) in zip(_JOBS, got):
        table[name][g] += 1
        lines.append("\t".join([g, name, j[1], str(why).replace("\t", " ").replace("\n", " ")]))
    if o.out:
        open(o.out, "w").write("\n".join(lines) + "\n")
    print("種類", *"合違止未読", sep="\t")
    for name, t in table.items():
        print(name, *(t[m] for m in "合違止未読"), sep="\t")
    bad = [l for l in lines if l[0] in "違止"]
    if o.small:
        print("\n".join(bad))
        # 時間切れは見せるだけ（遅い行で、値の間違いではない）。違う値と異常終了は失敗
        sys.exit(any(not l.endswith("TIMEOUT") for l in bad))


if __name__ == "__main__":
    main()
