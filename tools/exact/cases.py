#!/usr/bin/env python3
"""厳密値の例題の表（`core/tests/exact_cases/*.tsv`）を作り、答えを確かめる（計画 `docs/plan-exact-core.md` の EX0）。

    python3 -m venv /tmp/venv && /tmp/venv/bin/pip install sympy==1.13.3
    /tmp/venv/bin/python tools/exact/cases.py          # 確かめて tsv を書き直す
    /tmp/venv/bin/python tools/exact/cases.py --check  # 確かめるだけ（tsv と食い違えば終了コード 1）

- 1 問ごとに「問題の値（SymPy の式）」と「期待する答え（SymPy の式）」を 30 桁で比べる。
  不定積分は、答えを微分して中身と一致することを 3 点で確かめる。極限・級数で「存在しない・発散」の行は確かめない（理由を書く）
- 期待する答えの LaTeX は、計画の 2.6 の答えの形で書く。数（有理数・根号・定数の和）は下の `fmt` が作る
- CI では動かさない（SymPy が要る）。tsv はリポジトリに入れる

答えの形の細かい決まり（2.6 に書いていない所。`fmt` の動き）:
- 数だけの和の項の順: 有理数 → 根号（中の数の小さい順）→ π → e → 対数 → γ → G → ζ。先頭が負なら、最初の正の項を先頭に出す
  （$\\sqrt5 - 1$、$1 + \\sqrt2$、$2 - \\sqrt3$、$\\sqrt6 - \\sqrt2$）
- 有理数と根号だけの和は 1 本の分数線にまとめる（$\\frac{\\sqrt6-\\sqrt2}{4}$）。定数（π など）を含む和は項ごとの分数
- 自然対数は `\\ln`（このアプリの `\\log` は常用対数なので。文書 7 の D5 の計画との違い）
- 複素数は「実部 + 虚部 i」で、虚部は項ごとに $\\frac{\\sqrt3}{2}i$
"""

import math
import re as re_mod
import sys
from pathlib import Path

from sympy import (
    Abs, Add, Catalan, E, EulerGamma, I, Integer, Matrix, Mul, Pow, Rational, S, Symbol, atan, acos, asin, binomial, cos,
    diff, exp, factorial, gcd, ilcm, igcd, integrate, limit, log, nsimplify, oo, pi, sin, sqrt, symbols, tan, zeta, N,
    Sum, Integral, real_root, cbrt, harmonic, zeros, Lambda, PurePoly, RootSum, sinh, cosh, tanh, Heaviside, DiracDelta, Piecewise,
)

x, k, n = symbols("x k n")

ROOT = Path(__file__).resolve().parents[2]
OUT = ROOT / "core" / "tests" / "exact_cases"

# ---------------------------------------------------------------- 答えの形の LaTeX

KIND_ORDER = ["rational", "sqrt", "pi", "e", "ln", "gamma", "catalan", "zeta", "other"]


def atom_latex(a):
    """係数を除いた因子（単項）の LaTeX と、並べるための種類"""
    if a == 1:
        return "", ("rational", 0)
    if a == pi:
        return r"\pi", ("pi", 1)
    if a == E:
        return "e", ("e", 1)
    if a == EulerGamma:
        return r"\gamma", ("gamma", 0)
    if a == Catalan:
        return "G", ("catalan", 0)
    if isinstance(a, Pow):
        b, ex = a.args
        if b == pi and ex.is_Integer:
            return r"\pi^{%d}" % ex, ("pi", int(ex))
        if b == pi and ex == Rational(1, 2):
            return r"\sqrt{\pi}", ("pi", 0.5)
        if b.is_Integer and ex == Rational(1, 2):
            return r"\sqrt{%d}" % b, ("sqrt", int(b))
        if b.is_Integer and ex == Rational(1, 3):
            return r"\sqrt[3]{%d}" % b, ("sqrt", int(b) + 0.5)
        if b == E or (hasattr(b, "func") and b.func == exp):
            pass
    if a.func == exp:
        ex = a.args[0]
        if ex.is_Integer:
            return "e^{%d}" % ex, ("e", int(ex))
        return "e^{%s}" % fmt(ex), ("e", 99)
    if a.func == log and a.args[0].is_Integer:
        return r"\ln %d" % a.args[0], ("ln", int(a.args[0]))
    if a.func == zeta:
        return r"\zeta(%s)" % a.args[0], ("zeta", int(a.args[0]))
    if isinstance(a, Pow) and a.args[1] == Rational(1, 2):
        return r"\sqrt{%s}" % fmt(a.args[0]), ("sqrt", 1000)
    if isinstance(a, Mul):
        parts = sorted((atom_latex(f) for f in a.args), key=lambda p: kind_key(p[1]))
        return "".join(p[0] for p in parts), max((p[1] for p in parts), key=lambda kd: KIND_ORDER.index(kd[0]))
    raise ValueError(f"形が分からない因子: {a!r}")


def kind_key(kd):
    """並べる順の鍵: 種類の順、根号は中の数の小さい順、π と e は指数の大きい順（多項式の降べきと同じ）"""
    return (KIND_ORDER.index(kd[0]), -kd[1] if kd[0] in ("pi", "e") else kd[1])


def split_rest(rest):
    """係数を除いた部分を、分子の因子と分母の因子に分ける（π^{-1} → 分母の π、e^{-1} → 分母の e）"""
    num, den = S(1), S(1)
    for f in Mul.make_args(rest):
        if isinstance(f, Pow) and f.args[1].is_Integer and f.args[1] < 0:
            den *= f.args[0] ** (-f.args[1])
        elif f.func == exp and f.args[0] == -1:
            den *= E
        else:
            num *= f
    return num, den


def split_term(t):
    c, rest = t.as_coeff_Mul()
    if not c.is_Rational:
        raise ValueError(f"係数が有理数でない: {t!r}")
    return Rational(c), rest


def coef_times(c, body):
    """整数 c × body（body は空でもよい）"""
    if body == "":
        return str(c)
    if c == 1:
        return body
    if c == -1:
        return "-" + body
    return f"{c}{body}"


def fmt_real(v):
    v = nsimplify(v) if v.is_Float else v
    terms = [split_term(t) for t in Add.make_args(v.expand())]
    infos = []
    for c, rest in terms:
        num, den = split_rest(rest)
        lx, kind = atom_latex(num)
        dx = atom_latex(den)[0] if den != 1 else ""
        infos.append((c, dx, lx, kind))
    infos.sort(key=lambda t: kind_key(t[3]))
    if infos and infos[0][0] < 0:
        pos = next((i for i, t in enumerate(infos) if t[0] > 0), None)
        if pos is not None:
            infos.insert(0, infos.pop(pos))
    algebraic = all(t[3][0] in ("rational", "sqrt") and not t[1] for t in infos)
    if algebraic and len(infos) > 1:
        den = 1
        for c, *_ in infos:
            den = ilcm(den, c.q)
        # 全部の項が負なら符号を分数線の前に（分母が無いときは項ごとの符号のまま: -3-\sqrt{33}）
        neg = den != 1 and all(c < 0 for c, *_ in infos)
        parts = []
        for i, (c, _, lx, _) in enumerate(infos):
            m = int(c * den) * (-1 if neg else 1)
            s = coef_times(m, lx)
            if i > 0 and not s.startswith("-"):
                s = "+" + s
            parts.append(s)
        num = "".join(parts)
        body = num if den == 1 else r"\frac{%s}{%d}" % (num, den)
        return ("-" + body) if neg else body
    out = []
    for i, (c, dx, lx, _) in enumerate(infos):
        if c.q == 1 and not dx:
            s = coef_times(int(c), lx)
        else:
            p = abs(int(c.p))
            top = coef_times(p, lx) if lx else str(p)
            bottom = ("" if c.q == 1 else str(c.q)) + dx
            s = ("-" if c < 0 else "") + r"\frac{%s}{%s}" % (top, bottom)
        if i > 0 and not s.startswith("-"):
            s = "+" + s
        out.append(s)
    return "".join(out)


def fmt(v):
    v = S(v)
    if v.has(I):
        re, im = v.as_real_imag()
        re, im = re.simplify(), im.simplify()
        s = "" if re == 0 else fmt_real(re)
        if im != 0:
            if im == 1:
                t = "i"
            elif im == -1:
                t = "-i"
            else:
                body = fmt_real(im)
                t = body + (" i" if re_mod.search(r"\\[a-zA-Z]+$", body) else "i")
            if s and not t.startswith("-"):
                t = "+" + t
            s += t
        return s or "0"
    if v == 0:
        return "0"
    return fmt_real(v)


def fmt_matrix(m):
    rows = [" & ".join(fmt(m[i, j]) for j in range(m.cols)) for i in range(m.rows)]
    return r"\begin{pmatrix}" + r"\\".join(rows) + r"\end{pmatrix}"


# ---------------------------------------------------------------- 例題

CASES = []  # (area, input, latex, approx(str), source, mark, note)


def num_text(v):
    v = complex(N(v, 30))
    r = repr(float(v.real))
    if abs(v.imag) > 0:
        return f"{r};{float(v.imag)!r}"
    return r


def add(area, inp, problem, answer=None, latex=None, source="自作", mark="目標"):
    """problem: 問題の値（SymPy）。answer: 期待する答え（省略なら problem をそのまま答えの形にする）"""
    ans = problem if answer is None else answer
    a, b = complex(N(problem, 40)), complex(N(ans, 40))
    if abs(a - b) > 1e-25 * max(1.0, abs(b)):
        raise AssertionError(f"{inp}: 問題 {a} と答え {b} が違う")
    CASES.append((area, inp, latex if latex is not None else fmt(ans), num_text(ans), source, mark))


def add_symbolic(area, inp, integrand, answer_latex, answer, var=x, source="自作", mark="目標"):
    """不定積分: answer を微分して integrand と 3 点で一致"""
    d = diff(answer, var) - integrand
    for p in (Rational(3, 7), Rational(11, 5), Rational(5, 2)):
        val = complex(N(d.subs(var, p), 30))
        if abs(val) > 1e-20:
            raise AssertionError(f"{inp}: 微分して戻らない（{p} で {val}）")
    CASES.append((area, inp, answer_latex, "-", source, mark))


def add_not_exist(area, inp, reason, source="自作", mark="存在しない"):
    CASES.append((area, inp, "", "-", source, mark))


# 学校: 三角関数（π/12・π/8・π/5 の倍数）
for q in (12,):
    for p in range(0, 2 * q):
        ang = Rational(p, q) * pi
        angle_in = "0" if p == 0 else (f"{p}π/{q}" if p != 1 else f"π/{q}")
        for name, f in (("sin", sin), ("cos", cos), ("tan", tan)):
            if name == "tan" and cos(ang) == 0:
                continue
            add("学校", f"{name}({angle_in})", f(ang))
for p in (1, 3, 5, 7):
    ang = Rational(p, 8) * pi
    for name, f in (("sin", sin), ("cos", cos)):
        v = f(ang)
        s = 1 if v > 0 else -1
        inner = (v * v * 4).expand()  # 2 ± √2
        latex = (r"-" if s < 0 else "") + r"\frac{\sqrt{%s}}{2}" % fmt(inner)
        add("学校", f"{name}({'' if p == 1 else p}π/8)", v, latex=latex)
    add("学校", f"tan({'' if p == 1 else p}π/8)", tan(Rational(p, 8) * pi))
for p in (1, 2, 3, 4):
    ang = Rational(p, 5) * pi
    v = cos(ang).rewrite(sqrt)
    add("学校", f"cos({'' if p == 1 else p}π/5)", cos(ang), v)
for p in (1, 2):
    ang = Rational(p, 5) * pi
    v = sin(ang)
    inner = (v * v * 16).expand()
    add("学校", f"sin({'' if p == 1 else p}π/5)", v, latex=r"\frac{\sqrt{%s}}{4}" % fmt(inner))

# 学校: 逆三角関数
for inp, f, a in [
    ("arcsin(1/2)", asin, Rational(1, 2)), ("arcsin(sqrt(2)/2)", asin, sqrt(2) / 2), ("arcsin(sqrt(3)/2)", asin, sqrt(3) / 2),
    ("arcsin(1)", asin, 1), ("arcsin(-1/2)", asin, -Rational(1, 2)), ("arcsin(0)", asin, 0),
    ("arccos(1/2)", acos, Rational(1, 2)), ("arccos(-1/2)", acos, -Rational(1, 2)), ("arccos(0)", acos, 0),
    ("arccos(-1)", acos, -1), ("arccos(sqrt(2)/2)", acos, sqrt(2) / 2), ("arccos(-sqrt(3)/2)", acos, -sqrt(3) / 2),
    ("arctan(1)", atan, 1), ("arctan(sqrt(3))", atan, sqrt(3)), ("arctan(1/sqrt(3))", atan, 1 / sqrt(3)),
    ("arctan(-1)", atan, -1), ("arctan(0)", atan, 0), ("arctan(2-sqrt(3))", atan, 2 - sqrt(3)),
]:
    add("学校", inp, f(a))

# 学校: 根号・有理化・入れ子の根号
for m in (2, 8, 12, 18, 20, 27, 32, 45, 48, 50, 72, 75, 98, 200):
    add("学校", f"sqrt({m})", sqrt(m))
for inp, v, ans in [
    ("1/(sqrt(3)-1)", 1 / (sqrt(3) - 1), (1 + sqrt(3)) / 2),
    ("1/sqrt(2)", 1 / sqrt(2), sqrt(2) / 2),
    ("3/sqrt(3)", 3 / sqrt(3), sqrt(3)),
    ("2/(sqrt(5)+sqrt(3))", 2 / (sqrt(5) + sqrt(3)), sqrt(5) - sqrt(3)),
    ("1/(2-sqrt(3))", 1 / (2 - sqrt(3)), 2 + sqrt(3)),
    ("(sqrt(6)+sqrt(2))/sqrt(2)", (sqrt(6) + sqrt(2)) / sqrt(2), 1 + sqrt(3)),
    ("sqrt(3/4)", sqrt(Rational(3, 4)), sqrt(3) / 2),
    ("sqrt(1/2)", sqrt(Rational(1, 2)), sqrt(2) / 2),
    ("1/(1+sqrt(2)+sqrt(3))", 1 / (1 + sqrt(2) + sqrt(3)), (2 + sqrt(2) - sqrt(6)) / 4),
    ("sqrt(3+2sqrt(2))", sqrt(3 + 2 * sqrt(2)), 1 + sqrt(2)),
    ("sqrt(7-4sqrt(3))", sqrt(7 - 4 * sqrt(3)), 2 - sqrt(3)),
    ("sqrt(5+2sqrt(6))", sqrt(5 + 2 * sqrt(6)), sqrt(2) + sqrt(3)),
    ("sqrt(4+2sqrt(3))", sqrt(4 + 2 * sqrt(3)), 1 + sqrt(3)),
    ("sqrt(6-2sqrt(5))", sqrt(6 - 2 * sqrt(5)), sqrt(5) - 1),
    ("(1+sqrt(2))^2", (1 + sqrt(2)) ** 2, 3 + 2 * sqrt(2)),
    ("(sqrt(3)+sqrt(2))(sqrt(3)-sqrt(2))", (sqrt(3) + sqrt(2)) * (sqrt(3) - sqrt(2)), 1),
    ("(2+sqrt(3))^3", (2 + sqrt(3)) ** 3, 26 + 15 * sqrt(3)),
    ("sqrt(2)sqrt(8)", sqrt(2) * sqrt(8), 4),
    ("sqrt(3)/sqrt(12)", sqrt(3) / sqrt(12), Rational(1, 2)),
    ("sqrt(2)^2-2", sqrt(2) ** 2 - 2, 0),
    ("sqrt(12)sqrt(3)", sqrt(12) * sqrt(3), 6),
    ("(sqrt(5)-1)/2+1", (sqrt(5) - 1) / 2 + 1, (1 + sqrt(5)) / 2),
]:
    add("学校", inp, v, ans)

# 学校: 数・分数・小数・指数と対数
for inp, v, latex in [
    ("1/3+1/6", Rational(1, 2), None), ("2/3-3/4", Rational(-1, 12), None), ("(1/2)^10", Rational(1, 1024), None),
    ("2^10", Integer(1024), None), ("2^(-3)", Rational(1, 8), None), ("8^(2/3)", Integer(4), None),
    ("27^(-1/3)", Rational(1, 3), None), ("(4/9)^(3/2)", Rational(8, 27), None), ("16^(3/4)", Integer(8), None),
    ("0.1+0.2", Rational(3, 10), "0.3"), ("0.5·0.2", Rational(1, 10), "0.1"), ("1.5^2", Rational(9, 4), "2.25"),
    ("0.1/0.3", Rational(1, 3), r"\frac{1}{3}"), ("9.81·2", Rational(981, 50), "19.62"),
    ("@logbase(2) 8", Integer(3), None), ("@logbase(4) 8", Rational(3, 2), None), ("@logbase(3) (1/9)", Integer(-2), None),
    ("log(2)+log(5)", Integer(1), None), ("log(1000)", Integer(3), None), ("ln(e^3)", Integer(3), None),
    ("e^(2ln(3))", Integer(9), None), ("ln(1)", Integer(0), None), ("e^(ln(5))", Integer(5), None),
    ("@logbase(2) 3+@logbase(2) (4/3)", Integer(2), None), ("ln(e)/2", Rational(1, 2), None),
]:
    add("学校", inp, v, latex=latex)

# 複素数
for inp, v, ans in [
    ("(1+i)^2", (1 + I) ** 2, 2 * I), ("(1+i)(1-i)", (1 + I) * (1 - I), 2), ("1/(1+i)", 1 / (1 + I), Rational(1, 2) - I / 2),
    ("(1+i)^10", (1 + I) ** 10, 32 * I), ("e^(i π/3)", exp(I * pi / 3), Rational(1, 2) + sqrt(3) / 2 * I),
    ("ln(-1)", pi * I, pi * I), ("abs(3+4i)", Integer(5), 5), ("arg(1+i)", pi / 4, pi / 4),
    ("(1+sqrt(3)i)^6", (1 + sqrt(3) * I) ** 6, 64), ("e^(i π)+1", exp(I * pi) + 1, 0), ("i^2", Integer(-1), -1),
    ("(2+3i)/(1-i)", (2 + 3 * I) / (1 - I), Rational(-1, 2) + Rational(5, 2) * I), ("i^i", exp(-pi / 2), exp(-pi / 2)),
]:
    add("複素", inp, v, ans)

# 複素関数（文書 8 の CF0）: 複素数の値・極形式の材料・1 の累乗根・留数・留数による実積分・円の経路の複素積分。
# 問題の値は SymPy で別に求める（値は SymPy の主値、留数は residue、実積分は integrate か 40 桁の数値積分、円の経路は媒介変数の数値積分）
from sympy.core.function import PoleError
from sympy import lambdify, Float
from sympy import arg as _arg, re as _re, im as _im, conjugate as _conj, residue as _residue, tanh as _tanh, Poly as _Poly

_cz = Symbol("z")
_ct = Symbol("t", real=True)

for inp, v, ans, latex in [
    ("(1-i)^8", (1 - I) ** 8, Integer(16), None),
    ("(sqrt(3)+i)^6", (sqrt(3) + I) ** 6, Integer(-64), None),
    ("((1+i)/(1-i))^5", ((1 + I) / (1 - I)) ** 5, I, None),
    ("(1+i)^(-4)", (1 + I) ** -4, Rational(-1, 4), None),
    ("(2+i)(3-i)", (2 + I) * (3 - I), 7 + I, None),
    ("1/(1+sqrt(3)i)", 1 / (1 + sqrt(3) * I), Rational(1, 4) - sqrt(3) / 4 * I, None),
    ("(1+i)/(1-sqrt(3)i)", (1 + I) / (1 - sqrt(3) * I), (1 - sqrt(3)) / 4 + (1 + sqrt(3)) / 4 * I, r"\frac{1-\sqrt{3}}{4}+\frac{1+\sqrt{3}}{4}i"),
    ("abs(1+sqrt(3)i)", Abs(1 + sqrt(3) * I), Integer(2), None),
    ("arg(-1+i)", _arg(-1 + I), 3 * pi / 4, None),
    ("arg(-sqrt(3)-i)", _arg(-sqrt(3) - I), -5 * pi / 6, None),
    ("arg(3+4i)", _arg(3 + 4 * I), atan(Rational(4, 3)), r"\arctan\left(\frac{4}{3}\right)"),
    ("conj(3+4i)", _conj(3 + 4 * I), 3 - 4 * I, None),
    ("Re((1+2i)^2)", _re((1 + 2 * I) ** 2), Integer(-3), None),
    ("Im(1/(1-i))", _im(1 / (1 - I)), Rational(1, 2), None),
    ("e^(2π i/3)", exp(2 * pi * I / 3), Rational(-1, 2) + sqrt(3) / 2 * I, None),
    ("e^(1+i π/2)", exp(1 + I * pi / 2), E * I, None),
    ("Re(e^(1+i))", _re(exp(1 + I)), E * cos(1), r"e\cos 1"),
    ("ln(i)", log(I), pi / 2 * I, None),
    ("ln(-2)", log(-2), log(2) + pi * I, None),
    ("ln(2i)", log(2 * I), log(2) + pi / 2 * I, None),
    ("ln(1-i)", log(1 - I), log(2) / 2 - pi / 4 * I, r"\frac{\ln 2}{2}-\frac{\pi}{4}i"),
    ("ln(3+4i)", log(3 + 4 * I), log(5) + I * atan(Rational(4, 3)), r"\ln 5+\arctan\left(\frac{4}{3}\right)i"),
    ("sqrt(-4)", sqrt(-4), 2 * I, None),
    ("sqrt(i)", sqrt(I), sqrt(2) / 2 + sqrt(2) / 2 * I, None),
    ("sqrt(3+4i)", sqrt(3 + 4 * I), 2 + I, None),
    ("sqrt(-3+4i)", sqrt(-3 + 4 * I), 1 + 2 * I, None),
    ("sqrt(5-12i)", sqrt(5 - 12 * I), 3 - 2 * I, None),
    ("(-1)^(1/3)", (-1) ** Rational(1, 3), Rational(1, 2) + sqrt(3) / 2 * I, None),
    ("(-8)^(1/3)", (-8) ** Rational(1, 3), 1 + sqrt(3) * I, None),
    ("sin(i)", sin(I), I * sinh(1), r"i\sinh 1"),
    ("cos(2i)", cos(2 * I), cosh(2), r"\cosh 2"),
    ("tan(i)", tan(I), I * _tanh(1), r"i\tanh 1"),
    ("cos(π+i)", cos(pi + I), -cosh(1), r"-\cosh 1"),
    ("sin(π/2-i)", sin(pi / 2 - I), cosh(1), r"\cosh 1"),
    ("sinh(i π/2)", sinh(I * pi / 2), I, None),
    ("cosh(i π/3)", cosh(I * pi / 3), Rational(1, 2), None),
]:
    add("複素", inp, v, ans, latex=latex)


def zroots_case(inp, eq, roots, latex, mark="目標"):
    """z の方程式の複素数の解: roots が全部、方程式を満たし、相異なる解の数が多項式の次数の数（重なりを除く）と同じ"""
    p = _Poly((eq.lhs - eq.rhs).expand(), _cz)
    want = p.sqf_part().degree() if p.degree() > 0 else 0
    for r in roots:
        val = complex(N(p.as_expr().subs(_cz, r), 40))
        if abs(val) > 1e-30:
            raise AssertionError(f"{inp}: {r} は解でない（{val}）")
    if len(set(complex(N(r, 30)) for r in roots)) != want:
        raise AssertionError(f"{inp}: 解の数が {want} でない")
    CASES.append(("複素", inp, latex, "-", "自作", mark))


from sympy import Eq as _Eq
for inp, eq, roots, latex in [
    ("z^3=1", _Eq(_cz**3, 1), [1, Rational(-1, 2) + sqrt(3) / 2 * I, Rational(-1, 2) - sqrt(3) / 2 * I], r"z=1,\ -\frac{1}{2}\pm \frac{\sqrt{3}}{2}i"),
    ("z^4=1", _Eq(_cz**4, 1), [1, -1, I, -I], r"z=\pm 1,\ \pm i"),
    ("z^4=-1", _Eq(_cz**4, -1), [s1 * sqrt(2) / 2 + s2 * sqrt(2) / 2 * I for s1 in (1, -1) for s2 in (1, -1)],
     r"z=\frac{\sqrt{2}}{2}\pm \frac{\sqrt{2}}{2}i,\ -\frac{\sqrt{2}}{2}\pm \frac{\sqrt{2}}{2}i"),
    ("z^6=1", _Eq(_cz**6, 1), [1, -1] + [s1 * Rational(1, 2) + s2 * sqrt(3) / 2 * I for s1 in (1, -1) for s2 in (1, -1)],
     r"z=\pm 1,\ \frac{1}{2}\pm \frac{\sqrt{3}}{2}i,\ -\frac{1}{2}\pm \frac{\sqrt{3}}{2}i"),
    ("z^5=1", _Eq(_cz**5, 1), [exp(2 * pi * I * k_ / 5).expand(complex=True) for k_ in range(5)],
     r"z=1,\ \frac{\sqrt{5}-1}{4}\pm \frac{\sqrt{10+2\sqrt{5}}}{4}i,\ -\frac{1+\sqrt{5}}{4}\pm \frac{\sqrt{10-2\sqrt{5}}}{4}i"),
    ("z^2=i", _Eq(_cz**2, I), [sqrt(2) / 2 + sqrt(2) / 2 * I, -sqrt(2) / 2 - sqrt(2) / 2 * I], r"z=\pm\left(\frac{\sqrt{2}}{2}+\frac{\sqrt{2}}{2}i\right)"),
    ("z^3=-8", _Eq(_cz**3, -8), [-2, 1 + sqrt(3) * I, 1 - sqrt(3) * I], r"z=-2,\ 1\pm \sqrt{3}i"),
    ("z^3=i", _Eq(_cz**3, I), [sqrt(3) / 2 + I / 2, -sqrt(3) / 2 + I / 2, -I], r"z=\frac{\sqrt{3}}{2}+\frac{1}{2}i,\ -\frac{\sqrt{3}}{2}+\frac{1}{2}i,\ -i"),
    ("z^2+z+1=0", _Eq(_cz**2 + _cz + 1, 0), [Rational(-1, 2) + sqrt(3) / 2 * I, Rational(-1, 2) - sqrt(3) / 2 * I], r"z=-\frac{1}{2}\pm \frac{\sqrt{3}}{2}i"),
    ("z^2-2z+2=0", _Eq(_cz**2 - 2 * _cz + 2, 0), [1 + I, 1 - I], r"z=1\pm i"),
    ("z^2+4=0", _Eq(_cz**2 + 4, 0), [2 * I, -2 * I], r"z=\pm 2i"),
    ("z^4+4=0", _Eq(_cz**4 + 4, 0), [1 + I, 1 - I, -1 + I, -1 - I], r"z=1\pm i,\ -1\pm i"),
    ("(z^2+1)(z-2)=0", _Eq((_cz**2 + 1) * (_cz - 2), 0), [2, I, -I], r"z=2,\ \pm i"),
    ("z^2+2i z-2=0", _Eq(_cz**2 + 2 * I * _cz - 2, 0), [1 - I, -1 - I], r"z=1-i,\ -1-i"),
]:
    zroots_case(inp, eq, roots, latex)

def circle_integral(f, c, r):
    """円 |z − c| = r（正の向き）の上の ∮ f dz を、媒介変数 z = c + r e^{it} の 40 桁の数値積分で"""
    g = f.subs(_cz, c + r * exp(I * _ct)) * I * r * exp(I * _ct)
    return Integral(g, (_ct, 0, 2 * pi))


def residue_value(f, a):
    """SymPy の residue。真性特異点（e^{1/z}）で使えなければ、半径 1/2 の円の数値積分 / 2πi（ほかの特異点が 1/2 より遠いものだけ）"""
    try:
        return _residue(f, _cz, a)
    except (NotImplementedError, PoleError):
        return circle_integral(f, a, Rational(1, 2)) / (2 * pi * I)


# 留数 Res_{z=a} f（`@res(z, a) f`。文書 6 の Z3 の書き方）
for inp, f, a, ans, latex in [
    ("@res(z,i) 1/(z^2+1)", 1 / (_cz**2 + 1), I, -I / 2, None),
    ("@res(z,-i) 1/(z^2+1)", 1 / (_cz**2 + 1), -I, I / 2, None),
    ("@res(z,0) e^z/z^3", exp(_cz) / _cz**3, 0, Rational(1, 2), None),
    ("@res(z,0) 1/(z(z-1))", 1 / (_cz * (_cz - 1)), 0, Integer(-1), None),
    ("@res(z,1) z/((z-1)(z-2))", _cz / ((_cz - 1) * (_cz - 2)), 1, Integer(-1), None),
    ("@res(z,0) sin(z)/z^4", sin(_cz) / _cz**4, 0, Rational(-1, 6), None),
    ("@res(z,0) cos(z)/z^3", cos(_cz) / _cz**3, 0, Rational(-1, 2), None),
    ("@res(z,0) 1/sin(z)", 1 / sin(_cz), 0, Integer(1), None),
    ("@res(z,π) 1/sin(z)", 1 / sin(_cz), pi, Integer(-1), None),
    ("@res(z,0) cot(z)", cos(_cz) / sin(_cz), 0, Integer(1), None),
    ("@res(z,0) e^(1/z)", exp(1 / _cz), 0, Integer(1), None),
    ("@res(z,0) z^2 sin(1/z)", _cz**2 * sin(1 / _cz), 0, Rational(-1, 6), None),
    ("@res(z,1) e^z/(z-1)^2", exp(_cz) / (_cz - 1) ** 2, 1, E, None),
    ("@res(z,2i) 1/(z^2+4)", 1 / (_cz**2 + 4), 2 * I, -I / 4, None),
    ("@res(z,i) 1/(z^2+1)^2", 1 / (_cz**2 + 1) ** 2, I, -I / 4, None),
    ("@res(z,1) 1/(z^3-1)", 1 / (_cz**3 - 1), 1, Rational(1, 3), None),
    ("@res(z,0) 1/(z^2(z+1))", 1 / (_cz**2 * (_cz + 1)), 0, Integer(-1), None),
    ("@res(z,-1) z^2/(z+1)^3", _cz**2 / (_cz + 1) ** 3, -1, Integer(1), None),
    ("@res(z,0) 1/(z^2 sin(z))", 1 / (_cz**2 * sin(_cz)), 0, Rational(1, 6), None),
    ("@res(z,0) 1/(e^z-1)", 1 / (exp(_cz) - 1), 0, Integer(1), None),
    ("@res(z,i π) 1/(e^z+1)", 1 / (exp(_cz) + 1), I * pi, Integer(-1), None),
    ("@res(z,e^(iπ/4)) 1/(z^4+1)", 1 / (_cz**4 + 1), exp(I * pi / 4), -sqrt(2) / 8 - sqrt(2) / 8 * I, None),
    ("@res(z,1) 1/(z^2+1)", 1 / (_cz**2 + 1), 1, Integer(0), None),
    # 今の道の数値の留数が、極のそばの桁落ち（1 − cos z）で求まらない（照らし合わせの相手が無い）
    ("@res(z,0) z/(1-cos(z))", _cz / (1 - cos(_cz)), 0, Integer(2), None),
]:
    add("複素", inp, residue_value(f, a), ans, latex=latex)

def fourier_value(f, lo, hi, omega):
    """∫ f dx（無限の区間で振動）: SymPy の integrate が閉じた形を出せなければ、mpmath の quadosc（45 桁）"""
    v = integrate(f, (x, lo, hi))
    if not v.has(Integral):
        return v
    import mpmath
    with mpmath.workdps(45):
        g = lambdify(x, f, "mpmath")
        w = mpmath.quadosc(g, [mpmath.mpf(0) if lo == 0 else -mpmath.inf, mpmath.inf], omega=omega)
    return Float(w, 40)


# 留数による実積分（ジョルダンの補題・実軸の上の正則な点の主値・z = e^{iθ}）
for inp, f, lo, hi, ans, latex in [
    ("@int(x,-∞,∞) cos(2x)/(x^2+1)", cos(2 * x) / (x**2 + 1), -oo, oo, pi * exp(-2), r"\frac{\pi}{e^{2}}"),
    ("@int(x,-∞,∞) x sin(x)/(x^2+1)", x * sin(x) / (x**2 + 1), -oo, oo, pi / E, r"\frac{\pi}{e}"),
    ("@int(x,-∞,∞) cos(x)/(x^2+4)", cos(x) / (x**2 + 4), -oo, oo, pi * exp(-2) / 2, r"\frac{\pi}{2e^{2}}"),
    ("@int(x,-∞,∞) cos(x)/(x^2+1)^2", cos(x) / (x**2 + 1) ** 2, -oo, oo, pi / E, r"\frac{\pi}{e}"),
    ("@int(x,-∞,∞) x sin(2x)/(x^2+9)", x * sin(2 * x) / (x**2 + 9), -oo, oo, pi * exp(-6), r"\frac{\pi}{e^{6}}"),
    ("@int(x,-∞,∞) cos(3x)/(x^2+2x+5)", cos(3 * x) / (x**2 + 2 * x + 5), -oo, oo, pi * cos(3) * exp(-6) / 2, r"\frac{\pi\cos 3}{2e^{6}}"),
    ("@int(x,-∞,∞) sin(x)/x", sin(x) / x, -oo, oo, pi, None),
    ("@int(x,0,∞) cos(x)/(x^2+1)", cos(x) / (x**2 + 1), 0, oo, pi / (2 * E), r"\frac{\pi}{2e}"),
    ("@int(x,0,∞) x sin(x)/(x^2+1)", x * sin(x) / (x**2 + 1), 0, oo, pi / (2 * E), r"\frac{\pi}{2e}"),
    ("@int(x,0,∞) cos(2x)/(x^2+4)", cos(2 * x) / (x**2 + 4), 0, oo, pi * exp(-4) / 4, r"\frac{\pi}{4e^{4}}"),
]:
    add("複素", inp, fourier_value(f, lo, hi, 3 if "3x" in inp else (2 if "2x" in inp else 1)), ans, latex=latex)
for inp, f, lo, hi, ans, latex in [
    ("@int(x,0,2π) 1/(5-4sin(x))", 1 / (5 - 4 * sin(x)), 0, 2 * pi, 2 * pi / 3, None),
    ("@int(x,0,2π) cos(2x)/(5-4cos(x))", cos(2 * x) / (5 - 4 * cos(x)), 0, 2 * pi, pi / 6, None),
    ("@int(x,0,2π) sin(x)^2/(5+4cos(x))", sin(x) ** 2 / (5 + 4 * cos(x)), 0, 2 * pi, pi / 4, None),
    ("@int(x,0,2π) 1/(2+sin(x))^2", 1 / (2 + sin(x)) ** 2, 0, 2 * pi, 4 * sqrt(3) * pi / 9, r"\frac{4\sqrt{3}\pi}{9}"),
    ("@int(x,0,2π) 1/(1+sin(x)^2)", 1 / (1 + sin(x) ** 2), 0, 2 * pi, sqrt(2) * pi, r"\sqrt{2}\pi"),
    ("@int(x,0,2π) 1/(3-2cos(x)+sin(x))", 1 / (3 - 2 * cos(x) + sin(x)), 0, 2 * pi, pi, None),
    ("@int(x,0,2π) cos(x)^2/(2-cos(x))", cos(x) ** 2 / (2 - cos(x)), 0, 2 * pi, 8 * sqrt(3) * pi / 3 - 4 * pi, r"\frac{8\sqrt{3}\pi}{3}-4\pi"),
    ("@int(x,0,2π) 1/(5-3sin(x))^2", 1 / (5 - 3 * sin(x)) ** 2, 0, 2 * pi, 5 * pi / 32, None),
    ("@int(x,-π,π) 1/(2-cos(x))", 1 / (2 - cos(x)), -pi, pi, 2 * sqrt(3) * pi / 3, r"\frac{2\sqrt{3}\pi}{3}"),
]:
    add("複素", inp, Integral(f, (x, lo, hi)), ans, latex=latex)


# 円の経路の複素積分（文書 6 の Z0〜Z4 の書き方。`@intset((z),abs(z − c)=r; {d_z}) f`）
for inp, f, c, r, ans, latex in [
    ("@intset((z),abs(z)=1; {d_z})(1/z)", 1 / _cz, 0, 1, 2 * pi * I, None),
    ("@intset((z),abs(z)=2; {d_z})(e^z/(z-1))", exp(_cz) / (_cz - 1), 0, 2, 2 * pi * E * I, r"2\pi ei"),
    ("@intset((z),abs(z)=2; {d_z})(1/(z^2+1))", 1 / (_cz**2 + 1), 0, 2, Integer(0), None),
    ("@intset((z),abs(z-i)=1; {d_z})(1/(z^2+1))", 1 / (_cz**2 + 1), I, 1, pi, None),
    ("@intset((z),abs(z)=4; {d_z})(1/sin(z))", 1 / sin(_cz), 0, 4, -2 * pi * I, None),
    ("@intset((z),abs(z)=1; {d_z})(e^z/z^3)", exp(_cz) / _cz**3, 0, 1, pi * I, None),
    ("@intset((z),abs(z)=3; {d_z})(z/((z-1)(z-2)))", _cz / ((_cz - 1) * (_cz - 2)), 0, 3, 2 * pi * I, None),
    ("@intset((z),abs(z)=1; {d_z})(cos(z)/z)", cos(_cz) / _cz, 0, 1, 2 * pi * I, None),
    ("@intset((z),abs(z)=2; {d_z})(1/(z^2(z-1)))", 1 / (_cz**2 * (_cz - 1)), 0, 2, Integer(0), None),
    ("@intset((z),abs(z)=1; {d_z})(e^(1/z))", exp(1 / _cz), 0, 1, 2 * pi * I, None),
]:
    add("複素", inp, circle_integral(f, c, r), ans, latex=latex)

# 離散: 整数
for m in (10, 15, 20, 25, 30):
    add("離散", f"{m}!", factorial(m))
for a, b in ((10, 3), (20, 10), (30, 15), (50, 25), (60, 30), (100, 50), (40, 7), (64, 32)):
    add("離散", f"nCr({a},{b})", binomial(a, b))
for a, b, text in ((12, 18, None), (2**60 + 1, 3**40, "gcd(2^60+1, 3^40)"), (123456789, 987654321, None), (2**40, 6**20, "gcd(2^40, 6^20)"), (1001, 7007, None)):
    add("離散", text or f"gcd({a},{b})", Integer(igcd(a, b)))
for a, b in ((12, 18), (2**20, 3**10), (21, 6)):
    add("離散", f"lcm({a},{b})", Integer(ilcm(a, b)))
for inp, v in [("2^64", 2**64), ("3^40", 3**40), ("2^100", 2**100), ("7^30", 7**30), ("2^64-1", 2**64 - 1),
               ("mod(2^61-1, 1000)", (2**61 - 1) % 1000), ("mod(3^40, 7)", 3**40 % 7), ("mod(10^20+3, 9)", (10**20 + 3) % 9)]:
    add("離散", inp, Integer(v))
# 離散: 数論と組合せの関数（文書 8 の DM0）。SymPy の関数で答えを作る
from sympy import isprime as _isprime, mod_inverse as _mod_inverse, totient as _totient
from sympy.functions.combinatorial.numbers import stirling as _stirling
for inp, v in [("totient(36)", _totient(36)), ("totient(97)", _totient(97)), ("totient(10^12)", _totient(10**12)),
               ("totient(2^61-1)", _totient(2**61 - 1)), ("totient(3^20 5^7)", _totient(3**20 * 5**7)),
               ("modinv(3,7)", _mod_inverse(3, 7)), ("modinv(17,3120)", _mod_inverse(17, 3120)),
               ("modinv(2^61, 10^18+9)", _mod_inverse(2**61, 10**18 + 9)),
               ("stirling(5,2)", _stirling(5, 2)), ("stirling(10,3)", _stirling(10, 3)), ("stirling(30,10)", _stirling(30, 10)),
               ("isprime(97)", int(_isprime(97))), ("isprime(91)", int(_isprime(91))), ("isprime(2^61-1)", int(_isprime(2**61 - 1))),
               ("isprime(2^67-1)", int(_isprime(2**67 - 1))),
               ("mod(2^100, 13)", 2**100 % 13), ("mod(7^(10^18), 13)", pow(7, 10**18, 13)), ("mod(-7, 3)", -7 % 3), ("mod(7, -3)", 7 % -3)]:
    add("離散", inp, Integer(v))
for inp, v in [("@sum(k,1,100) k^2", 338350), ("@sum(k,1,10) k^3", 3025), ("@sum(k,0,20) 2^k", 2**21 - 1),
               ("@sum(k,1,10) 1/(k(k+1))", Rational(10, 11)), ("@prod(k,1,10) k", 3628800), ("@sum(k,0,10) nCr(10,k)", 1024)]:
    add("離散", inp, S(v))


# 離散: 有限和の閉じた形（文書 8 の DM1）。答えは端の文字の式なので近似値は無い（"-"）。
# 確かめ: 端の文字に 0..15 を入れて範囲が空でないものを全部、項を 1 つずつ足した値とちょうど（有理数で）比べる。
# SymPy の記号の和（Sum(…).doit()）が閉じた形を出せば、それとの差が 0 になることも確かめる
def add_finite_sum(inp, term, lo, hi, answer, latex, var=n, source="自作", mark="必須"):
    checked = 0
    for v in range(0, 16):
        a, b = int(S(lo).subs(var, v)), int(S(hi).subs(var, v))
        if b < a:
            continue
        direct = sum((term.subs(var, v).subs(k, j) for j in range(a, b + 1)), S(0))
        if (direct - answer.subs(var, v)).simplify() != 0:
            raise AssertionError(f"{inp}: {var} = {v} で項の和 {direct} と答え {answer.subs(var, v)} が違う")
        checked += 1
    if checked < 12:
        raise AssertionError(f"{inp}: 確かめた値が少ない")
    closed = Sum(term, (k, lo, hi)).doit()
    if not closed.has(Sum) and (closed - answer).rewrite(factorial).simplify() != 0:
        raise AssertionError(f"{inp}: SymPy の記号の和 {closed} と答えが違う")
    CASES.append(("離散", inp, latex, "-", source, mark))


_m = Symbol("m")
for inp, term, lo, hi, ans, latex in [
    # 多項式（Faulhaber）
    ("@sum(k,1,n) k", k, 1, n, n * (n + 1) / 2, r"\frac{n\left(n+1\right)}{2}"),
    ("@sum(k,1,n) k^2", k**2, 1, n, n * (n + 1) * (2 * n + 1) / 6, r"\frac{n\left(n+1\right)\left(2n+1\right)}{6}"),
    ("@sum(k,1,n) k^3", k**3, 1, n, n**2 * (n + 1) ** 2 / 4, r"\frac{n^{2}\left(n+1\right)^{2}}{4}"),
    ("@sum(k,1,n) k^4", k**4, 1, n, n * (n + 1) * (2 * n + 1) * (3 * n**2 + 3 * n - 1) / 30,
     r"\frac{n\left(n+1\right)\left(2n+1\right)\left(3n^{2}+3n-1\right)}{30}"),
    ("@sum(k,1,n) k^5", k**5, 1, n, n**2 * (n + 1) ** 2 * (2 * n**2 + 2 * n - 1) / 12,
     r"\frac{n^{2}\left(2n^{2}+2n-1\right)\left(n+1\right)^{2}}{12}"),
    ("@sum(k,1,n) (2k-1)", 2 * k - 1, 1, n, n**2, r"n^{2}"),
    ("@sum(k,1,n) (3k+1)", 3 * k + 1, 1, n, n * (3 * n + 5) / 2, r"\frac{n\left(3n+5\right)}{2}"),
    ("@sum(k,1,n) (2k-1)^2", (2 * k - 1) ** 2, 1, n, n * (2 * n - 1) * (2 * n + 1) / 3, r"\frac{n\left(2n-1\right)\left(2n+1\right)}{3}"),
    ("@sum(k,1,n) k(k+1)", k * (k + 1), 1, n, n * (n + 1) * (n + 2) / 3, r"\frac{n\left(n+1\right)\left(n+2\right)}{3}"),
    ("@sum(k,1,n) k(k+1)(k+2)", k * (k + 1) * (k + 2), 1, n, n * (n + 1) * (n + 2) * (n + 3) / 4,
     r"\frac{n\left(n+1\right)\left(n+2\right)\left(n+3\right)}{4}"),
    ("@sum(k,1,n) (k^2-k)", k**2 - k, 1, n, n * (n - 1) * (n + 1) / 3, r"\frac{n\left(n-1\right)\left(n+1\right)}{3}"),
    ("@sum(k,1,n) 5", S(5), 1, n, 5 * n, r"5n"),
    ("@sum(k,0,n) 1", S(1), 0, n, n + 1, r"n+1"),
    ("@sum(k,1,2n) k", k, 1, 2 * n, n * (2 * n + 1), r"n\left(2n+1\right)"),
    ("@sum(k,1,n-1) k", k, 1, n - 1, n * (n - 1) / 2, r"\frac{n\left(n-1\right)}{2}"),
    ("@sum(k,1,n) (n-k)", n - k, 1, n, n * (n - 1) / 2, r"\frac{n\left(n-1\right)}{2}"),
    # 等比
    ("@sum(k,0,n) 2^k", 2**k, 0, n, 2 ** (n + 1) - 1, r"2^{n+1}-1"),
    ("@sum(k,0,n) 3^k", 3**k, 0, n, (3 ** (n + 1) - 1) / 2, r"\frac{3^{n+1}-1}{2}"),
    ("@sum(k,1,n) 3^k", 3**k, 1, n, (3 ** (n + 1) - 3) / 2, r"\frac{3^{n+1}-3}{2}"),
    ("@sum(k,0,n-1) (1/2)^k", Rational(1, 2) ** k, 0, n - 1, 2 - 1 / 2 ** (n - 1), r"2-\frac{1}{2^{n-1}}"),
    ("@sum(k,0,n) (2/3)^k", Rational(2, 3) ** k, 0, n, 3 - 3 * Rational(2, 3) ** (n + 1), r"3-3\left(\frac{2}{3}\right)^{n+1}"),
    # 等比 × 多項式（差分の逆を未定係数で）
    ("@sum(k,1,n) k 2^k", k * 2**k, 1, n, (n - 1) * 2 ** (n + 1) + 2, r"\left(n-1\right)2^{n+1}+2"),
    ("@sum(k,1,n) (2k-1) 2^k", (2 * k - 1) * 2**k, 1, n, (2 * n - 3) * 2 ** (n + 1) + 6, r"\left(2n-3\right)2^{n+1}+6"),
    ("@sum(k,1,n) k 4^k", k * 4**k, 1, n, ((3 * n - 1) * 4 ** (n + 1) + 4) / 9, r"\frac{\left(3n-1\right)4^{n+1}+4}{9}"),
    ("@sum(k,1,n) k/2^k", k / 2**k, 1, n, 2 - (n + 2) / 2**n, r"2-\frac{n+2}{2^{n}}"),
    ("@sum(k,1,n) k^2 3^k", k**2 * 3**k, 1, n, ((n**2 - n + 1) * 3 ** (n + 1) - 3) / 2, r"\frac{\left(n^{2}-n+1\right)3^{n+1}-3}{2}"),
    ("@sum(k,1,n) 2^k k^2", k**2 * 2**k, 1, n, (n**2 - 2 * n + 3) * 2 ** (n + 1) - 6, r"\left(n^{2}-2n+3\right)2^{n+1}-6"),
    ("@sum(k,1,n) (k+1) 3^k", (k + 1) * 3**k, 1, n, ((2 * n + 1) * 3 ** (n + 1) - 3) / 4, r"\frac{\left(2n+1\right)3^{n+1}-3}{4}"),
    ("@sum(k,1,n) (-1)^k k", (-1) ** k * k, 1, n, ((2 * n + 1) * (-1) ** n - 1) / 4, r"\frac{\left(2n+1\right)\left(-1\right)^{n}-1}{4}"),
    # 階乗・等比 × 有理関数（Gosper のアルゴリズム）
    ("@sum(k,0,n) k k!", k * factorial(k), 0, n, factorial(n + 1) - 1, r"\left(n+1\right)!-1"),
    ("@sum(k,1,n) k k!", k * factorial(k), 1, n, factorial(n + 1) - 1, r"\left(n+1\right)!-1"),
    ("@sum(k,1,n) k/(k+1)!", k / factorial(k + 1), 1, n, 1 - 1 / factorial(n + 1), r"1-\frac{1}{\left(n+1\right)!}"),
    ("@sum(k,1,n) k 2^k/((k+1)(k+2))", k * 2**k / ((k + 1) * (k + 2)), 1, n, 2 ** (n + 1) / (n + 2) - 1, r"\frac{2^{n+1}}{n+2}-1"),
    # 部分分数で望遠鏡のように消える和
    ("@sum(k,1,n) 1/(k(k+1))", 1 / (k * (k + 1)), 1, n, n / (n + 1), r"\frac{n}{n+1}"),
    ("@sum(k,1,n) 1/(k(k+2))", 1 / (k * (k + 2)), 1, n, n * (3 * n + 5) / (4 * (n + 1) * (n + 2)),
     r"\frac{n\left(3n+5\right)}{4\left(n+1\right)\left(n+2\right)}"),
    ("@sum(k,1,n) 1/(k(k+1)(k+2))", 1 / (k * (k + 1) * (k + 2)), 1, n, n * (n + 3) / (4 * (n + 1) * (n + 2)),
     r"\frac{n\left(n+3\right)}{4\left(n+1\right)\left(n+2\right)}"),
    ("@sum(k,1,n) 1/(4k^2-1)", 1 / (4 * k**2 - 1), 1, n, n / (2 * n + 1), r"\frac{n}{2n+1}"),
    ("@sum(k,1,n) 1/((2k-1)(2k+1))", 1 / ((2 * k - 1) * (2 * k + 1)), 1, n, n / (2 * n + 1), r"\frac{n}{2n+1}"),
    ("@sum(k,1,n) (2k+1)/(k^2(k+1)^2)", (2 * k + 1) / (k**2 * (k + 1) ** 2), 1, n, n * (n + 2) / (n + 1) ** 2,
     r"\frac{n\left(n+2\right)}{\left(n+1\right)^{2}}"),
    ("@sum(k,1,n) (k^2+k+1)/(k(k+1))", (k**2 + k + 1) / (k * (k + 1)), 1, n, n * (n + 2) / (n + 1), r"\frac{n\left(n+2\right)}{n+1}"),
    # 二項係数の定和（表で持つ。Zeilberger は作らない）
    ("@sum(k,0,n) nCr(n,k)", binomial(n, k), 0, n, 2**n, r"2^{n}"),
    ("@sum(k,1,n) nCr(n,k)", binomial(n, k), 1, n, 2**n - 1, r"2^{n}-1"),
    ("@sum(k,0,n) k nCr(n,k)", k * binomial(n, k), 0, n, n * 2 ** (n - 1), r"n\cdot 2^{n-1}"),
    ("@sum(k,0,n) k^2 nCr(n,k)", k**2 * binomial(n, k), 0, n, n * (n + 1) * 2 ** (n - 2), r"n\left(n+1\right)2^{n-2}"),
    ("@sum(k,0,n) (k+1) nCr(n,k)", (k + 1) * binomial(n, k), 0, n, (n + 2) * 2 ** (n - 1), r"\left(n+2\right)2^{n-1}"),
    ("@sum(k,0,n) nCr(n,k)^2", binomial(n, k) ** 2, 0, n, binomial(2 * n, n), r"\binom{2n}{n}"),
    ("@sum(k,0,n) nCr(n,k) 2^k", binomial(n, k) * 2**k, 0, n, 3**n, r"3^{n}"),
]:
    add_finite_sum(inp, term, lo, hi, ans, latex)
add_finite_sum("@sum(k,1,m) k^2", k**2, 1, _m, _m * (_m + 1) * (2 * _m + 1) / 6, r"\frac{m\left(m+1\right)\left(2m+1\right)}{6}", var=_m)

# 論理（文書 8 の DM3・文書 9 の BL0）。答えは最小の選言標準形（項の数 → 文字の数）。
# 元の式と同値なことを全部の組で、項の数と文字の数が最小なことを SymPy の simplify_logic（Quine–McCluskey）と比べて確かめる。
# 最小の形が 2 つ以上あるときは、厳密値の道の探索が先に見つける形を答えにする（表の注に書く）
def _logic_terms(e):
    from sympy.logic.boolalg import Or as _Or, And as _And
    from sympy.logic.inference import satisfiable
    if not satisfiable(e):
        return []
    if e == True:  # noqa: E712
        return [[]]
    args = e.args if isinstance(e, _Or) else [e]
    return [list(t.args) if isinstance(t, _And) else [t] for t in args]


def _logic_cost(e):
    ts = _logic_terms(e)
    return (len(ts), sum(len(t) for t in ts))


def logic_latex(e, names):
    """答えの形の LaTeX（core/src/exact/boolean.rs の texts と同じ決まり。項は文字の少ない順、同じ数なら変数の順に肯定・否定・無し）"""
    from sympy.logic.boolalg import Not as _N
    from sympy.logic.inference import satisfiable
    if not satisfiable(e):
        return r"\bot"
    if not satisfiable(~e):
        return r"\top"
    order = sorted(names, key=str)
    terms = []
    for t in _logic_terms(e):
        lits = {}
        for l in t:
            if isinstance(l, _N):
                lits[l.args[0]] = False
            else:
                lits[l] = True
        key = (len(lits), [0 if lits.get(v) is True else 1 if lits.get(v) is False else 2 for v in order])
        tex = [str(v) if lits[v] else r"\lnot " + str(v) for v in order if v in lits]
        terms.append((key, tex))
    terms.sort()
    many = len(terms) > 1
    out = []
    for _, tex in terms:
        body = r"\land ".join(tex)
        out.append(r"\left(" + body + r"\right)" if many and len(tex) > 1 else body)
    return r"\lor ".join(out)


def logic_case(inp, problem, answer, latex=None, mark="目標"):
    from itertools import product
    from sympy.logic.boolalg import simplify_logic
    syms = sorted(problem.free_symbols | answer.free_symbols, key=str)
    for vals in product([True, False], repeat=len(syms)):
        env = dict(zip(syms, vals))
        assert bool(problem.subs(env)) == bool(answer.subs(env)), (inp, env)
    best = simplify_logic(problem, "dnf", force=True)
    assert _logic_cost(answer) == _logic_cost(best), (inp, answer, best)
    CASES.append(("論理", inp, latex or logic_latex(answer, syms), "-", "自作", mark))


def logic_auto(inp, problem, answer=None, mark="目標"):
    """答えを SymPy の最小の形から作る（最小の形が 1 つだけの問題に使う）"""
    from sympy.logic.boolalg import simplify_logic
    logic_case(inp, problem, answer if answer is not None else simplify_logic(problem, "dnf", force=True), mark=mark)


def minterm_input(names, ms):
    """最小項の和の入力（エンジンの文字列と SymPy の式）。先頭の変数がいちばん上の桁"""
    from sympy import And as _And2, Or as _Or2, Not as _Not2
    n = len(names)
    texts, exprs = [], []
    for m in ms:
        bits = [(m >> (n - 1 - k)) & 1 for k in range(n)]
        texts.append("(" + "∧".join(str(v) if b else "¬" + str(v) for v, b in zip(names, bits)) + ")")
        exprs.append(_And2(*[v if b else _Not2(v) for v, b in zip(names, bits)]))
    return "∨".join(texts), _Or2(*exprs)


from sympy import And as _And, Not as _Not, Or as _Or, Xor as _Xor, Implies as _Imp, Equivalent as _Eq, true as _T, false as _F
_A, _B, _C, _D, _p, _q, _r = symbols("A B C D p q r")
for inp, problem, answer, latex in [
    ("(A∧B)∨(A∧¬B)", _Or(_And(_A, _B), _And(_A, _Not(_B))), _A, r"A"),
    ("¬(A∨B)∨(¬A∧B)", _Or(_Not(_Or(_A, _B)), _And(_Not(_A), _B)), _Not(_A), r"\lnot A"),
    ("A⇒B", _Imp(_A, _B), _Or(_Not(_A), _B), r"\lnot A\lor B"),
    ("(A⇒B)⇔(¬B⇒¬A)", _Eq(_Imp(_A, _B), _Imp(_Not(_B), _Not(_A))), _T, r"\top"),
    ("A∧¬A", _And(_A, _Not(_A)), _F, r"\bot"),
    ("¬(A∧B)", _Not(_And(_A, _B)), _Or(_Not(_A), _Not(_B)), r"\lnot A\lor \lnot B"),
    ("A∨(A∧B)", _Or(_A, _And(_A, _B)), _A, r"A"),
    ("(A∨B)∧(A∨C)", _And(_Or(_A, _B), _Or(_A, _C)), _Or(_A, _And(_B, _C)), r"A\lor \left(B\land C\right)"),
    ("A⊕B", _Xor(_A, _B), _Or(_And(_A, _Not(_B)), _And(_Not(_A), _B)), r"\left(A\land \lnot B\right)\lor \left(\lnot A\land B\right)"),
    ("p∧(p⇒q)", _And(_p, _Imp(_p, _q)), _And(_p, _q), r"p\land q"),
    ("(p⇒q)∧(q⇒r)⇒(p⇒r)", _Imp(_And(_Imp(_p, _q), _Imp(_q, _r)), _Imp(_p, _r)), _T, r"\top"),
    ("(A∧B)∨(¬A∧C)∨(B∧C)", _Or(_And(_A, _B), _And(_Not(_A), _C), _And(_B, _C)), _Or(_And(_A, _B), _And(_Not(_A), _C)),
     r"\left(A\land B\right)\lor \left(\lnot A\land C\right)"),
    ("(A∨B)∧(¬A∨C)∧(B∨C)", _And(_Or(_A, _B), _Or(_Not(_A), _C), _Or(_B, _C)), _Or(_And(_A, _C), _And(_Not(_A), _B)),
     r"\left(A\land C\right)\lor \left(\lnot A\land B\right)"),
    ("¬(A⊕B)∨(A∧C)", _Or(_Not(_Xor(_A, _B)), _And(_A, _C)), _Or(_And(_A, _B), _And(_A, _C), _And(_Not(_A), _Not(_B))),
     r"\left(A\land B\right)\lor \left(A\land C\right)\lor \left(\lnot A\land \lnot B\right)"),
    ("(A∧B∧C)∨(A∧B∧¬C)∨(A∧¬B∧C)∨(¬A∧B∧C)", _Or(_And(_A, _B, _C), _And(_A, _B, _Not(_C)), _And(_A, _Not(_B), _C), _And(_Not(_A), _B, _C)),
     _Or(_And(_A, _B), _And(_A, _C), _And(_B, _C)), r"\left(A\land B\right)\lor \left(A\land C\right)\lor \left(B\land C\right)"),
    # 最小の形が 2 通りある（項の数・文字の数が同じ）。探索が先に見つける形を答えにする
    ("(A∧¬B)∨(B∧¬C)∨(C∧¬D)∨(D∧¬A)", _Or(_And(_A, _Not(_B)), _And(_B, _Not(_C)), _And(_C, _Not(_D)), _And(_D, _Not(_A))),
     _Or(_And(_A, _Not(_C)), _And(_Not(_A), _D), _And(_B, _Not(_D)), _And(_Not(_B), _C)),
     r"\left(A\land \lnot C\right)\lor \left(\lnot A\land D\right)\lor \left(B\land \lnot D\right)\lor \left(\lnot B\land C\right)"),
]:
    logic_case(inp, problem, answer, latex)

# 教科書の型（文書 9 の BL0）。答えは SymPy の最小の形（最小の形が 1 つだけのもの）
_E, _S = symbols("E S")
for inp, problem in [
    ("¬(A∨B)", _Not(_Or(_A, _B))),
    ("¬(A∧B∧C)", _Not(_And(_A, _B, _C))),
    ("A∧(A∨B)", _And(_A, _Or(_A, _B))),
    ("A∨(¬A∧B)", _Or(_A, _And(_Not(_A), _B))),
    ("A∧(¬A∨B)", _And(_A, _Or(_Not(_A), _B))),
    ("(A∧B)∨(B∧C)∨(C∧A)", _Or(_And(_A, _B), _And(_B, _C), _And(_C, _A))),
    ("A⊕B⊕C", _Xor(_A, _B, _C)),
    ("A⇔B", _Eq(_A, _B)),
    ("A⊼B", _Not(_And(_A, _B))),
    ("A⊽B", _Not(_Or(_A, _B))),
    ("A⊼A", _Not(_A)),
    ("(A⊼B)⊼(A⊼B)", _And(_A, _B)),
    ("(A⊼A)⊼(B⊼B)", _Or(_A, _B)),
    ("(A⊽B)⊽(A⊽B)", _Or(_A, _B)),
    ("¬(A⇒B)", _And(_A, _Not(_B))),
    ("(A⇒B)∧(B⇒C)∧A", _And(_Imp(_A, _B), _Imp(_B, _C), _A)),
    ("((A⇒B)∧A)⇒B", _Imp(_And(_Imp(_A, _B), _A), _B)),
    ("((A∨B)∧¬A)⇒B", _Imp(_And(_Or(_A, _B), _Not(_A)), _B)),
    ("((A⇒B)⇒A)⇒A", _Imp(_Imp(_Imp(_A, _B), _A), _A)),
    ("(A∨B)∧¬A∧¬B", _And(_Or(_A, _B), _Not(_A), _Not(_B))),
    ("A∧(B∨C)", _And(_A, _Or(_B, _C))),
    ("(A∨B)∧(C∨D)", _And(_Or(_A, _B), _Or(_C, _D))),
    ("(¬S∧A)∨(S∧B)", _Or(_And(_Not(_S), _A), _And(_S, _B))),
    ("(A∧¬C)∨((A⇔C)∧B∧¬D)", _Or(_And(_A, _Not(_C)), _And(_Eq(_A, _C), _B, _Not(_D)))),
    ("(A⇔C)∧(B⇔D)", _And(_Eq(_A, _C), _Eq(_B, _D))),
    ("A⊕B⊕C⊕D", _Xor(_A, _B, _C, _D)),
    ("(p⇒q)⇔(¬p∨q)", _Eq(_Imp(_p, _q), _Or(_Not(_p), _q))),
    ("(p∨q)∧(p∨¬q)", _And(_Or(_p, _q), _Or(_p, _Not(_q)))),
    ("¬(p∧(q∨¬r))", _Not(_And(_p, _Or(_q, _Not(_r))))),
    ("(A∧B∧C)∨(¬A∧B∧C)∨(A∧¬B∧C)", _Or(_And(_A, _B, _C), _And(_Not(_A), _B, _C), _And(_A, _Not(_B), _C))),
]:
    logic_auto(inp, problem)
# 論理回路の記法（文書 9 の BL1。行の ⚙「ブール代数として読む」= エンジンの文字列を @boolean(…) で包む）。
# 答えは最小積和形を回路の記法で（項は文字の少ない順、同じ数なら変数の順に肯定・否定・無し。並んだ否定の間は \,）
def circuit_latex(answer, names, fname=None):
    from sympy.logic.boolalg import Not as _N
    from sympy.logic.inference import satisfiable
    if not satisfiable(answer):
        body = "0"
    elif not satisfiable(~answer):
        body = "1"
    else:
        terms = []
        for t in _logic_terms(answer):
            lits = {}
            for l in t:
                if isinstance(l, _N):
                    lits[l.args[0]] = False
                else:
                    lits[l] = True
            key = (len(lits), [0 if lits.get(v) is True else 1 if lits.get(v) is False else 2 for v in names])
            tex, prev_neg = "", False
            for v in names:
                if v not in lits:
                    continue
                if tex and prev_neg and not lits[v]:
                    tex += r"\,"
                tex += str(v) if lits[v] else r"\overline{" + str(v) + "}"
                prev_neg = not lits[v]
            terms.append((key, tex))
        terms.sort()
        body = "+".join(t for _, t in terms)
    return f"{fname} = {body}" if fname else body


def circuit_case(inp, names, on, dc=(), fname="F", mark="目標"):
    """最小項の番号で決めた関数。答えは SymPy の SOPform（ドントケア付き）。最小の形が 1 つだけの問題に使う"""
    from sympy.logic.boolalg import SOPform
    n = len(names)
    bits = lambda m: [(m >> (n - 1 - k)) & 1 for k in range(n)]
    answer = SOPform(list(names), [bits(m) for m in on], [bits(m) for m in dc])
    for m in range(2 ** n):
        if m in dc:
            continue
        env = dict(zip(names, [bool(b) for b in bits(m)]))
        assert bool(answer.subs(env)) == (m in on), (inp, m)
    CASES.append(("論理", f"@boolean({inp})", circuit_latex(answer, list(names), fname), "-", "自作", mark))


for inp, names, on, dc, fname in [
    ("F(A,B,C)=@minterms(1,3,5,7)", (_A, _B, _C), (1, 3, 5, 7), (), "F"),
    ("F(A,B,C)=@minterms(0,2,5,7)+@dontcare(1)", (_A, _B, _C), (0, 2, 5, 7), (1,), "F"),
    ("F(A,B,C,D)=@minterms(0,1,2,5,8,9,10)", (_A, _B, _C, _D), (0, 1, 2, 5, 8, 9, 10), (), "F"),
    # 7 セグメントの a（0〜9。10〜15 はドントケア）
    ("F(A,B,C,D)=@minterms(0,2,3,5,6,7,8,9)+@dontcare(10,11,12,13,14,15)", (_A, _B, _C, _D), (0, 2, 3, 5, 6, 7, 8, 9), tuple(range(10, 16)), "F"),
    # BCD の 5 以上（0〜9。10〜15 はドントケア）
    ("F(A,B,C,D)=@minterms(5,6,7,8,9)+@dontcare(10,11,12,13,14,15)", (_A, _B, _C, _D), (5, 6, 7, 8, 9), tuple(range(10, 16)), "F"),
    ("F(A,B)=@maxterms(0)", (_A, _B), (1, 2, 3), (), "F"),
    ("F(A,B,C)=@maxterms(0,1,2)", (_A, _B, _C), (3, 4, 5, 6, 7), (), "F"),
    ("F(A,B,C)=A conj(B)+conj(A)B+@dontcare(7)", (_A, _B, _C), (2, 3, 4, 5), (7,), "F"),
    # 全加算器の桁上がり（入力は A・B・C）
    ("F(A,B,C)=AB+BC+CA", (_A, _B, _C), (3, 5, 6, 7), (), "F"),
]:
    circuit_case(inp, names, on, dc, fname)
# 入力の制約（条件を満たさない組はドントケア）と連立のブール方程式（文書 9 の BL6 の一部）
_x, _y, _z, _w = symbols("x y z w")
circuit_case("f(x,y,z,w)=conj(x)*w*conj(y)+y*conj(z)+conj(x)*conj(z),x+conj(y)=1", (_x, _y, _z, _w), (0, 1, 3, 12, 13), (4, 5, 6, 7), "f")
circuit_case("F(A,B,C)=A+B+C,A=1,B*C=0", (_A, _B, _C), (4, 5, 6), (0, 1, 2, 3, 7), "F")
CASES.append(("論理", "@boolean(A+B=1,A*conj(B)=0)", r"\left(A,B\right)=\left(0,1\right),\ \left(1,1\right)", "-", "自作", "目標"))
for inp, problem in [
    ("AB+A conj(B)", _A),
    ("conj(A+B)", _And(_Not(_A), _Not(_B))),
    ("A'B+AB'", _Xor(_A, _B)),
    ("A⊙B", _Eq(_A, _B)),
    ("A+BC", _Or(_A, _And(_B, _C))),
    ("(A+B)(A+C)", _Or(_A, _And(_B, _C))),
    ("A+1", _T),
    ("A conj(A)", _F),
    ("conj(conj(A)conj(B))", _Or(_A, _B)),
]:
    from sympy.logic.boolalg import simplify_logic as _sl
    best = _sl(problem, "dnf", force=True) if problem not in (_T, _F) else problem
    names = sorted(problem.free_symbols, key=str)
    CASES.append(("論理", f"@boolean({inp})", circuit_latex(best, names), "-", "自作", "目標"))

# 最小項の和で書いた関数（先頭の変数がいちばん上の桁）
for names, ms in [
    ((_A, _B, _C), (1, 3, 5, 7)),
    ((_A, _B, _C), (0, 2, 5, 7)),
    ((_A, _B, _C), (1, 2, 4, 7)),
    ((_A, _B, _C, _D), (0, 1, 2, 5, 8, 9, 10)),
    ((_A, _B, _C, _D), (0, 4, 8, 12)),
    ((_A, _B, _C, _D), (3, 7, 11, 12, 13, 14, 15)),
    ((_A, _B, _C, _D), (0, 2, 8, 10)),
    ((_A, _B, _C, _D), (5, 7, 13, 15)),
    ((_A, _B, _C, _D, _E), (0, 2, 8, 10, 16, 18, 24, 26)),
]:
    inp, problem = minterm_input(names, ms)
    logic_auto(inp, problem)

# 線形代数
for inp, m in [
    ("@det(⟦1,2;3,4⟧)", Matrix([[1, 2], [3, 4]])), ("@det(⟦1,2,3;4,5,6;7,8,10⟧)", Matrix([[1, 2, 3], [4, 5, 6], [7, 8, 10]])),
    ("@det(⟦2,0,1;1,3,2;1,1,1⟧)", Matrix([[2, 0, 1], [1, 3, 2], [1, 1, 1]])),
    ("@det(⟦1/2,1/3;1/4,1/5⟧)", Matrix([[Rational(1, 2), Rational(1, 3)], [Rational(1, 4), Rational(1, 5)]])),
    ("@det(⟦sqrt(2),1;1,sqrt(2)⟧)", Matrix([[sqrt(2), 1], [1, sqrt(2)]])),
    ("@det(⟦1,1,1,1;1,2,4,8;1,3,9,27;1,4,16,64⟧)", Matrix([[1, 1, 1, 1], [1, 2, 4, 8], [1, 3, 9, 27], [1, 4, 16, 64]])),
    ("@det(⟦0.5,1;2,0.1⟧)", Matrix([[Rational(1, 2), 1], [2, Rational(1, 10)]])),
]:
    latex = "-1.95" if "0.5" in inp else None
    add("線形", inp, m.det(), latex=latex)
for inp, v in [("@rank(⟦1,2;2,4⟧)", 1), ("@rank(⟦1,2,3;4,5,6;7,8,9⟧)", 2), ("@rank(⟦1,0;0,1⟧)", 2), ("@tr(⟦1,2;3,4⟧)", 5)]:
    add("線形", inp, Integer(v))
for inp, m in [
    ("@inv(⟦1,2;3,4⟧)", Matrix([[1, 2], [3, 4]])), ("@inv(⟦1,2,3;4,5,6;7,8,10⟧)", Matrix([[1, 2, 3], [4, 5, 6], [7, 8, 10]])),
    ("@inv(⟦2,1;1,1⟧)", Matrix([[2, 1], [1, 1]])),
]:
    inv = m.inv()
    CASES.append(("線形", inp, fmt_matrix(inv), "-", "自作", "目標"))
CASES.append(("線形", "⟦1,2;3,4⟧⟦0,1;1,0⟧", fmt_matrix(Matrix([[1, 2], [3, 4]]) * Matrix([[0, 1], [1, 0]])), "-", "自作", "目標"))


# 固有値・対角化・ジョルダン標準形・グラム・シュミット（文書 8 の LA1）。
# 答えの形は厳密値の道（core/src/exact/eigen.rs）と同じ決まりでここで作り、値は SymPy で確かめる:
# - 固有ベクトルは A − λI の簡約された行列の核の基底（自由変数の 1 つを 1。基底は一意）を、和の項の係数が互いに素な整数になる正の数で割ったもの
# - 固有値の並びは、実数（小さい順）→ 実数でないもの（実部、虚部の順）。固有多項式はモニックの因数を、次数の低い順・根の小さい順に
# - ジョルダン鎖は、ker N^j の基底から ker N^{j-1} と既に選んだ鎖に 1 次独立なものを順に頭に選ぶ（長い鎖から）。鎖ごとに係数をそろえる
lam = Symbol("lambda")


def poly_text_lam(coeffs):
    """core/src/exact/commands.rs の poly_text（係数は高い次数から。変数は λ）"""
    deg = len(coeffs) - 1
    out = ""
    for i, c in enumerate(coeffs):
        k = deg - i
        c = Rational(c)
        if c == 0:
            continue
        neg = c < 0
        a = -c if neg else c
        if neg:
            out += "-"
        elif out:
            out += "+"
        xs = "" if k == 0 else (r"\lambda" if k == 1 else r"\lambda^{%d}" % k)
        if a == 1 and k > 0:
            out += xs
        elif a.q == 1:
            out += f"{a.p}{xs}"
        else:
            top = xs if (k > 0 and a.p == 1) else f"{a.p}{xs}"
            out += r"\frac{%s}{%d}" % (top, a.q)
    return out or "0"


def canon(vs):
    """ベクトルの並びを、同じ正の有理数倍で、和の項の係数が互いに素な整数にする"""
    from sympy import expand as sp_expand, expand_complex, radsimp
    vs = [[sp_expand(radsimp(expand_complex(c))) for c in v] for v in vs]
    coeffs = [Rational(t.as_coeff_Mul()[0]) for v in vs for c in v for t in Add.make_args(c) if c != 0]
    den = 1
    for q in coeffs:
        den = ilcm(den, q.q)
    g = 0
    for q in coeffs:
        g = igcd(g, int(q * den))
    f = Rational(den, g) if g else Rational(1)
    return [[sp_expand(c * f) for c in v] for v in vs]


def root_key(r):
    v = complex(N(r, 30))
    return (abs(v.imag) > 1e-20, v.real, v.imag)


def eigen_groups(M):
    """[(モニックの既約因数, 重なり, [根（並び）])]、全部の根の並び [(根, 因数の番号)]"""
    from sympy import factor_list, Poly as SPoly, roots as sp_roots
    cp = M.charpoly(lam).as_expr()
    _, fl = factor_list(cp, lam)
    groups = []
    for f, k in fl:
        fp = SPoly(f, lam).monic()
        rs = sorted(sp_roots(fp.as_expr(), lam).keys(), key=root_key)
        assert len(rs) == fp.degree() <= 2, (M, f)
        groups.append((fp, k, rs))
    order = sorted([(r, gi) for gi, g in enumerate(groups) for r in g[2]], key=lambda t: root_key(t[0]))
    return groups, order


def charpoly_latex(groups):
    def key(g):
        return (g[0].degree(), complex(N(g[2][0], 30)).real)
    gs = sorted(groups, key=key)
    one = len(gs) == 1 and gs[0][1] == 1
    out = ""
    for fp, k, rs in gs:
        if fp.degree() == 1:
            r = -fp.all_coeffs()[1]
            body = r"\lambda" if r == 0 else (r"\lambda-" + fmt(r) if r > 0 else r"\lambda+" + fmt(-r))
        else:
            body = poly_text_lam(fp.all_coeffs())
        paren = not one and sum(1 for c in fp.all_coeffs() if c != 0) > 1
        b = r"\left(%s\right)" % body if paren else body
        out += (b + "^{%d}" % k) if k > 1 else b
    return out


def col(v):
    return r"\begin{pmatrix}" + r"\\".join(fmt(c) for c in v) + r"\end{pmatrix}"


def eigvecs(M, r):
    from sympy import simplify, eye as sp_eye
    ns = (M - r * sp_eye(M.rows)).applyfunc(simplify).nullspace(simplify=True)
    out = []
    for v in ns:
        c = canon([[simplify(x) for x in v]])[0]
        assert (M * Matrix(c) - r * Matrix(c)).applyfunc(simplify) == zeros(M.rows, 1)
        out.append(c)
    return out


def mult_text(k):
    return r"\ \left(\text{重複度 }%d\right)" % k if k > 1 else ""


def eig_case(inp, M, latex=None):
    from sympy import zeros as _z
    groups, order = eigen_groups(M)
    # 固有値の重なりが SymPy と同じ
    ev = M.eigenvals()
    for fp, k, rs in groups:
        for r in rs:
            assert any(abs(complex(N(r - e, 30))) < 1e-25 and m == k for e, m in ev.items()), (inp, r)
    items = [r"\text{固有多項式 }" + charpoly_latex(groups)]
    for r, gi in order:
        vs = eigvecs(M, r)
        items.append(r"\lambda=%s%s:\ %s" % (fmt(r), mult_text(groups[gi][1]), r",\ ".join(col(v) for v in vs)))
    CASES.append(("固有値", inp, latex or r",\quad ".join(items), "-", "自作", "目標"))


def mat_tex(rows):
    return r"\begin{pmatrix}" + r"\\".join(" & ".join(fmt(c) for c in row) for row in rows) + r"\end{pmatrix}"


def similar_check(inp, M, P, J):
    from sympy import simplify
    P, J = Matrix(P), Matrix(J)
    assert simplify(P.det()) != 0, inp
    assert (M * P - P * J).applyfunc(simplify) == zeros(M.rows, M.cols), inp


def diag_case(inp, M):
    groups, order = eigen_groups(M)
    for r, gi in order:
        k = groups[gi][1]
        if len(eigvecs(M, r)) < k:
            assert not M.is_diagonalizable(), inp
            latex = r"\text{対角化できません（固有値 }\lambda=%s\text{ の重複度は %d、固有ベクトルは %d 本）}" % (fmt(r), k, len(eigvecs(M, r)))
            CASES.append(("固有値", inp, latex, "-", "自作", "目標"))
            return
    cols, ds = [], []
    for r, gi in order:
        for v in eigvecs(M, r):
            cols.append(v)
            ds.append(r)
    n = M.rows
    P = [[cols[j][i] for j in range(n)] for i in range(n)]
    D = [[ds[i] if i == j else 0 for j in range(n)] for i in range(n)]
    similar_check(inp, M, P, D)
    CASES.append(("固有値", inp, r"P=%s,\ D=%s\quad\left(P^{-1}AP=D\right)" % (mat_tex(P), mat_tex(D)), "-", "自作", "目標"))


def jordan_case(inp, M):
    from sympy import eye as sp_eye
    n = M.rows
    groups, order = eigen_groups(M)
    chains_of = {}
    for r, gi in order:
        k = groups[gi][1]
        Nm = M - r * sp_eye(n)
        kers = [[], Nm.nullspace()]
        Pw = Nm
        while len(kers[-1]) < k:
            Pw = Pw * Nm
            kers.append(Pw.nullspace())
        m = len(kers) - 1
        levels = [[] for _ in range(m + 1)]
        chains = []
        for j in range(m, 0, -1):
            base = list(kers[j - 1]) + levels[j]
            rk = Matrix.hstack(*base).rank() if base else 0
            for c in kers[j]:
                trial = base + [c]
                r2 = Matrix.hstack(*trial).rank()
                if r2 <= rk:
                    continue
                base, rk = trial, r2
                chain = [c]
                for _ in range(1, j):
                    chain.append(Nm * chain[-1])
                for t in range(1, j):
                    levels[j - t].append(chain[t])
                chain.reverse()
                chains.append(canon([list(v) for v in chain]))
        chains_of[r] = chains
    cols, blocks = [], []
    for r, gi in order:
        for ch in chains_of[r]:
            cols.extend(ch)
            blocks.append((r, len(ch)))
    P = [[cols[j][i] for j in range(n)] for i in range(n)]
    J = [[0] * n for _ in range(n)]
    at = 0
    for r, ln in blocks:
        for t in range(ln):
            J[at + t][at + t] = r
            if t + 1 < ln:
                J[at + t][at + t + 1] = 1
        at += ln
    similar_check(inp, M, P, J)
    # 細胞の大きさが SymPy のジョルダン標準形と同じ
    _, Js = M.jordan_form()
    def cells(Jm):
        out, i = [], 0
        while i < n:
            ln = 1
            while i + ln < n and Jm[i + ln - 1, i + ln] == 1:
                ln += 1
            out.append((str(Jm[i, i]), ln))
            i += ln
        return sorted(out)
    assert cells(Matrix(J)) == cells(Js), (inp, cells(Matrix(J)), cells(Js))
    CASES.append(("固有値", inp, r"P=%s,\ J=%s\quad\left(P^{-1}AP=J\right)" % (mat_tex(P), mat_tex(J)), "-", "自作", "目標"))


def gs_case(inp, vecs):
    from sympy import GramSchmidt, factorint, simplify
    ws, units, parts = [], [], []
    for v in vecs:
        v = [Rational(c) for c in v]
        u = list(v)
        for w in ws:
            c = Rational(sum(a * b for a, b in zip(v, w)), sum(b * b for b in w))
            u = [a - c * b for a, b in zip(u, w)]
        w = canon([u])[0]
        n2 = int(sum(c * c for c in w))
        a, b = 1, 1
        for p_, e in factorint(n2).items():
            a *= p_ ** (e // 2)
            b *= p_ ** (e % 2)
        coef = "" if (a, b) == (1, 1) else (r"\frac{1}{%d}" % a if b == 1 else (r"\frac{1}{\sqrt{%d}}" % b if a == 1 else r"\frac{1}{%d\sqrt{%d}}" % (a, b)))
        parts.append(r"\mathbf{u}_{%d}=%s%s" % (len(ws) + 1, coef, col(w)))
        ws.append(w)
        units.append([c / sqrt(n2) for c in w])
    theirs = GramSchmidt([Matrix(v) for v in vecs], True)
    for u, t in zip(units, theirs):
        assert all(simplify(a - b) == 0 for a, b in zip(u, t)), inp
    CASES.append(("固有値", inp, r",\ ".join(parts), "-", "自作", "目標"))


for inp, m in [
    ("@eig(⟦2,1;1,2⟧)", [[2, 1], [1, 2]]), ("@eig(⟦4,1;2,3⟧)", [[4, 1], [2, 3]]), ("@eig(⟦1,2;2,1⟧)", [[1, 2], [2, 1]]),
    ("@eig(⟦4,-2;1,1⟧)", [[4, -2], [1, 1]]), ("@eig(⟦5,-2;-2,2⟧)", [[5, -2], [-2, 2]]), ("@eig(⟦1,2;3,4⟧)", [[1, 2], [3, 4]]),
    ("@eig(⟦1,1;1,0⟧)", [[1, 1], [1, 0]]), ("@eig(⟦0,-1;1,0⟧)", [[0, -1], [1, 0]]), ("@eig(⟦1,-1;1,1⟧)", [[1, -1], [1, 1]]),
    ("@eig(⟦3,1;-1,1⟧)", [[3, 1], [-1, 1]]), ("@eig(⟦0,1,0;0,0,1;2,-5,4⟧)", [[0, 1, 0], [0, 0, 1], [2, -5, 4]]),
    ("@eig(⟦2,0,0;0,2,0;0,0,3⟧)", [[2, 0, 0], [0, 2, 0], [0, 0, 3]]), ("@eig(⟦2,-1,0;-1,2,-1;0,-1,2⟧)", [[2, -1, 0], [-1, 2, -1], [0, -1, 2]]),
    ("@eig(⟦0,0,1;1,0,0;0,1,0⟧)", [[0, 0, 1], [1, 0, 0], [0, 1, 0]]), ("@eig(⟦3,-2,4;-2,6,2;4,2,3⟧)", [[3, -2, 4], [-2, 6, 2], [4, 2, 3]]),
    ("@eig(⟦1,1,1;1,1,1;1,1,1⟧)", [[1, 1, 1], [1, 1, 1], [1, 1, 1]]), ("@eig(⟦1,1,0;0,1,0;0,0,2⟧)", [[1, 1, 0], [0, 1, 0], [0, 0, 2]]),
    ("@eig(⟦2,0,0,0;0,3,4,0;0,4,9,0;0,0,0,1⟧)", [[2, 0, 0, 0], [0, 3, 4, 0], [0, 4, 9, 0], [0, 0, 0, 1]]),
]:
    eig_case(inp, Matrix(m))
# 小数の入力は小数で出す（固有ベクトルの成分は整数）
eig_case("@eig(⟦0.5,0.2;0.5,0.8⟧)", Matrix([[Rational(1, 2), Rational(1, 5)], [Rational(1, 2), Rational(4, 5)]]),
         latex=r"\text{固有多項式 }\left(\lambda-0.3\right)\left(\lambda-1\right),\quad \lambda=0.3:\ \begin{pmatrix}-1\\1\end{pmatrix},\quad \lambda=1:\ \begin{pmatrix}2\\5\end{pmatrix}")
for inp, m in [
    ("@diagonalize(⟦4,1;2,3⟧)", [[4, 1], [2, 3]]), ("@diagonalize(⟦2,1;1,2⟧)", [[2, 1], [1, 2]]), ("@diagonalize(⟦1,2;2,1⟧)", [[1, 2], [2, 1]]),
    ("@diagonalize(⟦0,-1;1,0⟧)", [[0, -1], [1, 0]]), ("@diagonalize(⟦1,1;1,0⟧)", [[1, 1], [1, 0]]), ("@diagonalize(⟦3,1;-1,1⟧)", [[3, 1], [-1, 1]]),
    ("@diagonalize(⟦3,-2,4;-2,6,2;4,2,3⟧)", [[3, -2, 4], [-2, 6, 2], [4, 2, 3]]), ("@diagonalize(⟦1,1,1;1,1,1;1,1,1⟧)", [[1, 1, 1], [1, 1, 1], [1, 1, 1]]),
    ("@diagonalize(⟦0,1,0;0,0,1;2,-5,4⟧)", [[0, 1, 0], [0, 0, 1], [2, -5, 4]]), ("@diagonalize(⟦2,0,0;0,2,0;0,0,3⟧)", [[2, 0, 0], [0, 2, 0], [0, 0, 3]]),
]:
    diag_case(inp, Matrix(m))
for inp, m in [
    ("@jordan(⟦0,1,0;0,0,1;2,-5,4⟧)", [[0, 1, 0], [0, 0, 1], [2, -5, 4]]), ("@jordan(⟦3,1;-1,1⟧)", [[3, 1], [-1, 1]]),
    ("@jordan(⟦1,1;0,1⟧)", [[1, 1], [0, 1]]), ("@jordan(⟦2,-1;1,0⟧)", [[2, -1], [1, 0]]), ("@jordan(⟦1,1,0;0,1,1;0,0,1⟧)", [[1, 1, 0], [0, 1, 1], [0, 0, 1]]),
    ("@jordan(⟦2,1,0;0,2,0;0,0,3⟧)", [[2, 1, 0], [0, 2, 0], [0, 0, 3]]), ("@jordan(⟦4,1;2,3⟧)", [[4, 1], [2, 3]]),
    ("@jordan(⟦5,4,2,1;0,1,-1,-1;-1,-1,3,0;1,1,-1,2⟧)", [[5, 4, 2, 1], [0, 1, -1, -1], [-1, -1, 3, 0], [1, 1, -1, 2]]),
    ("@jordan(⟦2,1,0,0;0,2,0,0;0,0,2,1;0,0,0,2⟧)", [[2, 1, 0, 0], [0, 2, 0, 0], [0, 0, 2, 1], [0, 0, 0, 2]]),
    ("@jordan(⟦1,-1,0;-1,2,-1;0,-1,1⟧)", [[1, -1, 0], [-1, 2, -1], [0, -1, 1]]),
]:
    jordan_case(inp, Matrix(m))
for inp, vs in [
    ("@gramschmidt((1,1,0),(1,0,1),(0,1,1))", [(1, 1, 0), (1, 0, 1), (0, 1, 1)]), ("@gramschmidt((1,0),(1,1))", [(1, 0), (1, 1)]),
    ("@gramschmidt((3,4),(1,0))", [(3, 4), (1, 0)]), ("@gramschmidt((1,2,2),(2,1,-2),(1,1,1))", [(1, 2, 2), (2, 1, -2), (1, 1, 1)]),
    ("@gramschmidt((1,1,1),(0,1,1),(0,0,1))", [(1, 1, 1), (0, 1, 1), (0, 0, 1)]), ("@gramschmidt((1,0,1),(1,1,0))", [(1, 0, 1), (1, 1, 0)]),
    ("@gramschmidt((1,1,0,0),(1,0,1,0),(1,0,0,1))", [(1, 1, 0, 0), (1, 0, 1, 0), (1, 0, 0, 1)]),
]:
    gs_case(inp, vs)

# 微分係数
for inp, f, a in [
    ("@at(@diff(x) x^3 sin(x), x, π/3)", x**3 * sin(x), pi / 3), ("@at(@diff(x) sqrt(x), x, 4)", sqrt(x), 4),
    ("@at(@diff(x) ln(x), x, 2)", log(x), 2), ("@at(@diff(x) arctan(x), x, 1)", atan(x), 1),
    ("@at(@diff(x) x^x, x, 1)", x**x, 1), ("@at(@diff(x) sin(2x), x, π/6)", sin(2 * x), pi / 6),
    ("@at(@diff(x) tan(x), x, π/4)", tan(x), pi / 4), ("@at(@diff(x) 1/(1+x^2), x, 1)", 1 / (1 + x**2), 1),
    ("@at(@diff(x) e^(x^2), x, 1)", exp(x**2), 1), ("@at(@diff(x) x^2 e^x, x, 1)", x**2 * exp(x), 1),
    ("@at(@diff(x) cos(x)^2, x, π/4)", cos(x) ** 2, pi / 4), ("@at(@diff(x) (x^2+1)/(x-1), x, 2)", (x**2 + 1) / (x - 1), 2),
    ("@at(@diff(x) arcsin(x), x, 1/2)", asin(x), Rational(1, 2)), ("@at(@diff(x) sqrt(1+x^2), x, sqrt(3))", sqrt(1 + x**2), sqrt(3)),
    ("@at(@diff(x) x ln(x), x, e)", x * log(x), E), ("@at(@diff(x) sin(x)/x, x, π)", sin(x) / x, pi),
    ("@at(@diff(x) 2^x, x, 0)", 2**x, 0), ("@at(@diff(x) (2x+1)^5, x, 0)", (2 * x + 1) ** 5, 0),
]:
    add("微分", inp, diff(f, x).subs(x, a).simplify())
for inp, f, a in [("@at(@diff(x, 2) e^x cos(x), x, 0)", exp(x) * cos(x), 0), ("@at(@diff(x, 2) x^4, x, 1)", x**4, 1),
                  ("@at(@diff(x, 3) sin(x), x, π)", sin(x), pi)]:
    order = int(inp.split("@diff(x, ")[1][0])
    add("微分", inp, diff(f, x, order).subs(x, a).simplify())
add_not_exist("微分", "@at(@diff(x) abs(x), x, 0)", "左右の微分係数が −1 と 1")

# 極限
for inp, f, at, side in [
    ("@lim(x,0) sin(x)/x", sin(x) / x, 0, "+-"), ("@lim(x,0) (1-cos(x))/x^2", (1 - cos(x)) / x**2, 0, "+-"),
    ("@lim(x,0) (tan(x)-sin(x))/x^3", (tan(x) - sin(x)) / x**3, 0, "+-"), ("@lim(x,0) (e^x-1)/x", (exp(x) - 1) / x, 0, "+-"),
    ("@lim(x,0) ln(1+x)/x", log(1 + x) / x, 0, "+-"), ("@lim(x,∞) (1+1/x)^x", (1 + 1 / x) ** x, oo, "-"),
    ("@lim(x,∞) (1+2/x)^x", (1 + 2 / x) ** x, oo, "-"), ("@lim(x,∞) x^(1/x)", x ** (1 / x), oo, "-"),
    ("@lim(x,∞) (sqrt(x^2+x)-x)", sqrt(x**2 + x) - x, oo, "-"), ("@lim(x,1) (x^2-1)/(x-1)", (x**2 - 1) / (x - 1), 1, "+-"),
    ("@lim(x,∞) (2x^2+1)/(x^2-1)", (2 * x**2 + 1) / (x**2 - 1), oo, "-"), ("@lim(x,0,1) x^x", x**x, 0, "+"),
    ("@lim(x,0,1) x ln(x)", x * log(x), 0, "+"), ("@lim(x,0) (e^x-1-x)/x^2", (exp(x) - 1 - x) / x**2, 0, "+-"),
    ("@lim(x,∞) x^100/e^x", x**100 / exp(x), oo, "-"), ("@lim(x,∞) ln(ln(x))/ln(x)", log(log(x)) / log(x), oo, "-"),
    ("@lim(x,0,1) sign(x)", Integer(1), 0, "+"), ("@lim(x,0) (1-cos(2x))/x^2", (1 - cos(2 * x)) / x**2, 0, "+-"),
    ("@lim(x,0) arcsin(x)/x", asin(x) / x, 0, "+-"), ("@lim(x,0) (sqrt(1+x)-1)/x", (sqrt(1 + x) - 1) / x, 0, "+-"),
    ("@lim(x,0) (x-sin(x))/x^3", (x - sin(x)) / x**3, 0, "+-"), ("@lim(x,∞) x sin(1/x)", x * sin(1 / x), oo, "-"),
    ("@lim(x,∞) (3x+1)/(2x-5)", (3 * x + 1) / (2 * x - 5), oo, "-"), ("@lim(x,2) (x^3-8)/(x-2)", (x**3 - 8) / (x - 2), 2, "+-"),
    ("@lim(x,0) sin(3x)/sin(5x)", sin(3 * x) / sin(5 * x), 0, "+-"), ("@lim(x,∞) (1-1/x)^x", (1 - 1 / x) ** x, oo, "-"),
    ("@lim(x,0) (e^(2x)-1)/(e^x-1)", (exp(2 * x) - 1) / (exp(x) - 1), 0, "+-"), ("@lim(x,0) tan(x)/x", tan(x) / x, 0, "+-"),
    ("@lim(x,∞) x(e^(1/x)-1)", x * (exp(1 / x) - 1), oo, "-"), ("@lim(x,0) (cos(x)-1)/(x sin(x))", (cos(x) - 1) / (x * sin(x)), 0, "+-"),
]:
    v = limit(f, x, at, side if side in "+-" and len(side) == 1 else "+-")
    add("極限", inp, v)
add("極限", "@lim(n,∞) ((@sum(k,1,n) 1/k) - ln(n))", EulerGamma)
add_not_exist("極限", "@lim(x,0) sin(1/x)", "振動")
add_not_exist("極限", "@lim(x,0) abs(x)/x", "左 −1、右 1")
add_not_exist("極限", "@lim(x,0) 1/x", "左右で ±∞")

# 多変数の極限（文書 8 の LM3）。値の行は、点を通る直線 4 本と放物線 1 本に沿った極限（SymPy）が全部その値になることを確かめる
# （存在の証明は厳密値の道がする。ここでは値の取り違えを見つける）。「存在しない」の行は確かめない
_y, _z = symbols("y z")
_s = symbols("s", positive=True)


def add_mlim(inp, f, at, value, mark="必須"):
    vs = (x, _y, _z)[: len(at)]
    if len(at) == 2:
        offsets = [(_s, 0), (0, _s), (_s, 2 * _s), (-_s, _s), (_s, _s**2), (-_s, -(_s**2))]
    else:
        offsets = [(_s, 0, 0), (0, _s, 0), (0, 0, _s), (_s, _s, _s), (_s, -2 * _s, _s), (_s, _s**2, 0)]
    for o in offsets:
        g = f.subs({v: a + d for v, a, d in zip(vs, at, o)}, simultaneous=True)
        got = limit(g, _s, 0, "+")
        if abs(complex(N(got - value, 30))) > 1e-25:
            raise AssertionError(f"{inp}: 経路 {o} で {got}（期待 {value}）")
    add("極限", inp, value, mark=mark)


add_mlim("@mlim((x,y),(0,0)) x^2 y/(x^2+y^2)", x**2 * _y / (x**2 + _y**2), (0, 0), Integer(0))
add_mlim("@mlim((x,y),(0,0)) x^2 y^2/(x^2+y^2)", x**2 * _y**2 / (x**2 + _y**2), (0, 0), Integer(0))
add_mlim("@mlim((x,y),(0,0)) (x^3+y^3)/(x^2+y^2)", (x**3 + _y**3) / (x**2 + _y**2), (0, 0), Integer(0))
add_mlim("@mlim((x,y),(0,0)) (x^4-y^4)/(x^2+y^2)", (x**4 - _y**4) / (x**2 + _y**2), (0, 0), Integer(0))
add_mlim("@mlim((x,y),(0,0)) (x^2+y^2+x^3)/(x^2+y^2)", (x**2 + _y**2 + x**3) / (x**2 + _y**2), (0, 0), Integer(1))
add_mlim("@mlim((x,y),(0,0)) x^3 y^2/(x^4+x^2 y^2+y^4)", x**3 * _y**2 / (x**4 + x**2 * _y**2 + _y**4), (0, 0), Integer(0))
add_mlim("@mlim((x,y),(1,2)) (x+y)/(x^2+1)", (x + _y) / (x**2 + 1), (1, 2), Rational(3, 2))
add_mlim("@mlim((x,y),(1,2)) (x-1)^2 (y-2)/((x-1)^2+(y-2)^2)", (x - 1) ** 2 * (_y - 2) / ((x - 1) ** 2 + (_y - 2) ** 2), (1, 2), Integer(0))
add_mlim("@mlim((x,y,z),(0,0,0)) x y z/(x^2+y^2+z^2)", x * _y * _z / (x**2 + _y**2 + _z**2), (0, 0, 0), Integer(0))
for _inp, _why in [
    ("@mlim((x,y),(0,0)) x y/(x^2+y^2)", "y = mx で m/(m²+1)"),
    ("@mlim((x,y),(0,0)) x^2 y/(x^4+y^2)", "直線では 0、y = x² で 1/2"),
    ("@mlim((x,y),(1,2)) (x-1)(y-2)/((x-1)^2+(y-2)^2)", "直線の傾きで変わる"),
    ("@mlim((x,y),(0,0)) (x^2-y^2)/(x^2+y^2)", "y = 0 で 1、y = x で 0"),
    ("@mlim((x,y),(0,0)) x^3 y/(x^6+y^2)", "直線では 0、y = x³ で 1/2"),
    ("@mlim((x,y),(0,0)) x y^2/(x^2+y^4)", "直線では 0、x = y² で 1/2"),
    ("@mlim((x,y,z),(0,0,0)) (x y+y z+z x)/(x^2+y^2+z^2)", "軸で 0、x = y = z で 1"),
    ("@mlim((x,y),(0,0)) 1/(x^2+y^2)", "+∞ に発散"),
    ("@mlim((x,y),(0,0)) x/(x^2+y^2)", "y = 0 の左右で ±∞"),
    ("@mlim((x,y),(0,0)) sin(x y)/(x^2+y^2)", "y = 0 で 0、y = x で 1/2"),
]:
    add_not_exist("極限", _inp, _why)

# 無限級数（値）
for inp, term, lo, ans in [
    ("@sum(k,1,∞) 1/(k(k+1))", 1 / (k * (k + 1)), 1, 1), ("@sum(k,0,∞) k/2^k", k / 2**k, 0, 2),
    ("@sum(k,0,∞) 1/k!", 1 / factorial(k), 0, E), ("@sum(k,1,∞) 1/k^2", 1 / k**2, 1, pi**2 / 6),
    ("@sum(k,1,∞) (-1)^(k+1)/k", (-1) ** (k + 1) / k, 1, log(2)), ("@sum(k,1,∞) 1/k^4", 1 / k**4, 1, pi**4 / 90),
    ("@sum(k,1,∞) 1/(2k-1)^2", 1 / (2 * k - 1) ** 2, 1, pi**2 / 8), ("@sum(k,0,∞) (-1)^k/(2k+1)", (-1) ** k / (2 * k + 1), 0, pi / 4),
    ("@sum(k,1,∞) 1/(4k^2-1)", 1 / (4 * k**2 - 1), 1, Rational(1, 2)), ("@sum(k,0,∞) (-1)^k/(2k+1)^2", (-1) ** k / (2 * k + 1) ** 2, 0, Catalan),
    ("@sum(k,1,∞) 1/k^3", 1 / k**3, 1, zeta(3)), ("@sum(k,0,∞) k^2/3^k", k**2 / 3**k, 0, Rational(3, 2)),
    ("@sum(k,1,∞) 1/(k(k+2))", 1 / (k * (k + 2)), 1, Rational(3, 4)), ("@sum(k,1,∞) 1/2^k", 1 / 2**k, 1, 1),
    ("@sum(k,0,∞) (2/3)^k", Rational(2, 3) ** k, 0, 3), ("@sum(k,2,∞) 1/(k^2-1)", 1 / (k**2 - 1), 2, Rational(3, 4)),
    ("@sum(k,0,∞) (-1)^k/k!", (-1) ** k / factorial(k), 0, exp(-1)), ("@sum(k,1,∞) k/(k+1)!", k / factorial(k + 1), 1, 1),
    ("@sum(k,1,∞) 1/(k(k+1)(k+2))", 1 / (k * (k + 1) * (k + 2)), 1, Rational(1, 4)), ("@sum(k,1,∞) 1/k^6", 1 / k**6, 1, pi**6 / 945),
    ("@sum(k,1,∞) (-1)^(k+1)/k^2", (-1) ** (k + 1) / k**2, 1, pi**2 / 12), ("@sum(k,1,∞) 1/(2^k k)", 1 / (2**k * k), 1, log(2)),
    ("@sum(k,0,∞) 1/(2k+1)!", 1 / factorial(2 * k + 1), 0, (E - exp(-1)) / 2),
]:
    s = Sum(term, (k, lo, oo)).doit()
    add("級数", inp, s if not s.has(Sum) else ans, S(ans))
add_not_exist("級数", "@sum(k,1,∞) 1/k", "調和級数は発散")
add_not_exist("級数", "@sum(k,2,∞) 1/(k ln(k))", "積分判定法で発散")
add_not_exist("級数", "@sum(k,0,∞) (-1)^k", "項が 0 に近づかない")

# 定積分
for inp, f, a, b, latex in [
    ("@int(x,0,1) x^2", x**2, 0, 1, None), ("@int(x,0,π) sin(x)", sin(x), 0, pi, None), ("@int(x,1,e) 1/x", 1 / x, 1, E, None),
    ("@int(x,0,1) e^x", exp(x), 0, 1, None), ("@int(x,0,π/2) cos(x)", cos(x), 0, pi / 2, None),
    ("@int(x,0,1) 1/(1+x^2)", 1 / (1 + x**2), 0, 1, None), ("@int(x,0,1) x e^x", x * exp(x), 0, 1, None),
    ("@int(x,0,1) sqrt(1-x^2)", sqrt(1 - x**2), 0, 1, None), ("@int(x,0,1) 1/sqrt(1-x^2)", 1 / sqrt(1 - x**2), 0, 1, None),
    ("@int(x,0,π) x sin(x)", x * sin(x), 0, pi, None), ("@int(x,0,1) ln(x)", log(x), 0, 1, None),
    ("@int(x,0,∞) e^(-x)", exp(-x), 0, oo, None), ("@int(x,1,∞) 1/x^2", 1 / x**2, 1, oo, None),
    ("@int(x,0,∞) 1/(1+x^2)", 1 / (1 + x**2), 0, oo, None), ("@int(x,0,π) sin(x)^2", sin(x) ** 2, 0, pi, None),
    ("@int(x,1,2) ln(x)", log(x), 1, 2, r"2\ln 2-1"), ("@int(x,0,∞) e^(-x^2)", exp(-x**2), 0, oo, None),
    ("@int(x,0,∞) x^3 e^(-x)", x**3 * exp(-x), 0, oo, None), ("@int(x,-∞,∞) 1/(x^2+1)", 1 / (x**2 + 1), -oo, oo, None),
    ("@int(x,0,1) x^2(1-x)^3", x**2 * (1 - x) ** 3, 0, 1, None), ("@int(x,0,∞) 1/(1+x^4)", 1 / (1 + x**4), 0, oo, None),
    ("@int(x,0,∞) e^(-x) ln(x)", exp(-x) * log(x), 0, oo, None), ("@int(x,0,π/2) sin(x)^4 cos(x)^2", sin(x) ** 4 * cos(x) ** 2, 0, pi / 2, None),
    ("@int(x,0,1) 1/sqrt(x)", 1 / sqrt(x), 0, 1, None), ("@int(x,-∞,∞) 1/(x^2+2x+5)", 1 / (x**2 + 2 * x + 5), -oo, oo, None),
    ("@int(x,0,2π) 1/(2+cos(x))", 1 / (2 + cos(x)), 0, 2 * pi, None), ("@int(x,0,1) x/(1+x^2)", x / (1 + x**2), 0, 1, r"\frac{\ln 2}{2}"),
    ("@int(x,0,π/4) tan(x)", tan(x), 0, pi / 4, r"\frac{\ln 2}{2}"), ("@int(x,0,1) x^3", x**3, 0, 1, None),
    ("@int(x,-1,1) x^5 cos(x)", x**5 * cos(x), -1, 1, None), ("@int(x,0,2) abs(x-1)", Abs(x - 1), 0, 2, None),
    # ヘヴィサイド関数・デルタ関数（文書 8 の OD1 の続き）
    ("@int(x,0,3) heaviside(x-1)x", Heaviside(x - 1) * x, 0, 3, None), ("@int(x,-1,4) heaviside(2-x)", Heaviside(2 - x), -1, 4, None),
    ("@int(x,0,3) dirac(x-1)x^2", DiracDelta(x - 1) * x**2, 0, 3, None),
]:
    v = integrate(f.rewrite(Piecewise) if f.has(Heaviside) else f, (x, a, b))
    add("積分", inp, v, latex=latex)
add("積分", "@int(x,0,∞) sin(x)/x", pi / 2)
CASES.append(("積分", "@int(x,0,1) arctan(x)/x", "G", num_text(Catalan), "自作", "目標"))
add_not_exist("積分", "@int(x,-1,1) 1/x", "0 で発散")
add_not_exist("積分", "@int(x,1,∞) 1/x", "対数の速さで発散")

# ベクトル解析（文書 8 の IG3）: 重積分・線積分・面積分。問題の値は SymPy の累次積分で作る（領域は手で範囲に直し、
# 曲線・曲面は媒介変数の形に直して、線素 |r'|dt・面素 |r_u×r_v|du dv・向きの付いた r'dt・(r_u×r_v)du dv を手で書く）。
# 順序の交換が要る行は、交換した後の順で SymPy に解かせる（同じ値になることは add が近似値で確かめる）
# 答えの形は他の分野と同じく、和は項に分けた形（\frac{e}{2}-\frac{1}{2}）
_vx, _vy, _vz, _vt, _vu, _vv, _vr = symbols("x y z t u v r", real=True)


def _vec_line(f, r, t, a, b, vec=False):
    """曲線 r(t)（t ∈ [a, b]）の上の積分。vec なら f は成分の並びで f·r′ dt、そうでなければ f |r′| dt"""
    sub = dict(zip((_vx, _vy, _vz), r))
    dr = [diff(c, t) for c in r]
    if vec:
        g = sum(S(fc).subs(sub, simultaneous=True) * d for fc, d in zip(f, dr))
    else:
        g = f.subs(sub, simultaneous=True) * sqrt(sum(d**2 for d in dr))
    return integrate(g, (t, a, b))


def _vec_surface(f, r, u, ur, v, vr, vec=False, sign=1):
    """曲面 r(u, v) の上の積分。vec なら f·(r_u×r_v) du dv（sign で向きを決める）、そうでなければ f |r_u×r_v| du dv"""
    sub = dict(zip((_vx, _vy, _vz), r))
    ru, rv = Matrix([diff(c, u) for c in r]), Matrix([diff(c, v) for c in r])
    nrm = ru.cross(rv)
    if vec:
        g = sign * sum(S(fc).subs(sub, simultaneous=True) * nc for fc, nc in zip(f, nrm))
    else:
        from sympy import simplify as _simplify
        g = f.subs(sub, simultaneous=True) * _simplify(sqrt(sum(c**2 for c in nrm)))
    return integrate(g, (u, *ur), (v, *vr))


def vec_case(inp, value, latex=None, mark="必須", answer=None):
    add("ベクトル解析", inp, value, answer=answer, latex=latex, source="自作", mark=mark)


X, Y, Z, T, U, V, R = _vx, _vy, _vz, _vt, _vu, _vv, _vr
# 累次積分（内側から。内側の端は外側の変数の式）
vec_case("@int(x,0,1)(@int(y,0,1-x)(x y))", integrate(X * Y, (Y, 0, 1 - X), (X, 0, 1)))
vec_case("@int(x,0,1)(@int(y,0,1)(x y))", integrate(X * Y, (Y, 0, 1), (X, 0, 1)))
vec_case("@int(x,0,2)(@int(y,0,3)(x^2 y))", integrate(X**2 * Y, (Y, 0, 3), (X, 0, 2)))
vec_case("@int(x,0,1)(@int(y,0,x)(x+y))", integrate(X + Y, (Y, 0, X), (X, 0, 1)))
vec_case("@int(x,0,1)(@int(y,0,x)(@int(z,0,y)(1)))", integrate(1, (Z, 0, Y), (Y, 0, X), (X, 0, 1)))
vec_case("@int(x,0,π/2)(@int(y,0,π/2)(sin(x+y)))", integrate(sin(X + Y), (Y, 0, pi / 2), (X, 0, pi / 2)))
vec_case("@int(x,0,1)(@int(y,0,2)(x e^(x y)))", integrate(X * exp(X * Y), (Y, 0, 2), (X, 0, 1)), latex=r"\frac{e^{2}}{2}-\frac{3}{2}")
vec_case("@int(x,1,e)(@int(y,0,1/x)(1))", integrate(1, (Y, 0, 1 / X), (X, 1, E)))
vec_case("@int(x,0,2)(@int(y,0,sqrt(4-x^2))(1))", integrate(1, (Y, 0, sqrt(4 - X**2)), (X, 0, 2)))
vec_case("@int(x,-1,1)(@int(y,-sqrt(1-x^2),sqrt(1-x^2))(x^2))", integrate(X**2 * 2 * sqrt(1 - X**2), (X, -1, 1)))
vec_case("@int(x,0,1)(@int(y,0,x)(1/(1+x^2)))", integrate(X / (1 + X**2), (X, 0, 1)), latex=r"\frac{\ln 2}{2}")
vec_case("@int(x,-∞,∞)(@int(y,-∞,∞)(e^(-x^2-y^2)))", integrate(exp(-X**2), (X, -oo, oo)) ** 2)
# 順序の交換（内側の原始関数が初等関数で書けない）
vec_case("@int(y,0,1)(@int(x,y,1)(e^(x^2)))", integrate(exp(X**2), (Y, 0, X), (X, 0, 1)), latex=r"\frac{e}{2}-\frac{1}{2}")
vec_case("@int(x,0,1)(@int(y,x,1)(sin(y^2)))", integrate(sin(Y**2), (X, 0, Y), (Y, 0, 1)), latex=r"\frac{1}{2}-\frac{\cos 1}{2}")
# 範囲の上の重積分（範囲を不等式で。円・扇形は極座標、球は球座標）
vec_case("@intset((x,y),0<=x<=1,0<=y<=x; {d_A})(x y)", integrate(X * Y, (Y, 0, X), (X, 0, 1)))
vec_case("@intset((x,y),0<=x<=1,x^(3)<=y<=sqrt(x); {d_A})(1)", integrate(1, (Y, X**3, sqrt(X)), (X, 0, 1)))
vec_case("@intset((x,y),0<=y<=1,y<=x<=1; {d_A})(e^(x^(2)))", integrate(exp(X**2), (Y, 0, X), (X, 0, 1)), latex=r"\frac{e}{2}-\frac{1}{2}")
vec_case("@intset((x,y),0<=x<=pi,0<=y<=sin(x); {d_A})(y)", integrate(Y, (Y, 0, sin(X)), (X, 0, pi)))
vec_case("@intset((x,y),x^(2)+y^(2)<=1; {d_A})(1)", integrate(R, (R, 0, 1), (T, 0, 2 * pi)))
vec_case("@intset((x,y),x^(2)+y^(2)<=1; {d_A})(x^(2))", integrate(R**3 * cos(T) ** 2, (R, 0, 1), (T, 0, 2 * pi)))
vec_case("@intset((x,y),1<=x^(2)+y^(2)<=4; {d_A})(1)", integrate(R, (R, 1, 2), (T, 0, 2 * pi)))
vec_case("@intset((x,y),x^(2)+y^(2)<=1; {d_A})(sqrt(x^(2)+y^(2)))", integrate(R**2, (R, 0, 1), (T, 0, 2 * pi)))
vec_case("@intset((x,y),x^(2)+y^(2)<=1; {d_A})(e^(x^(2)+y^(2)))", integrate(R * exp(R**2), (R, 0, 1), (T, 0, 2 * pi)), latex=r"\pi e-\pi")
vec_case("@intset((x,y),x^(2)+y^(2)<=1,y>=x; {d_A})(1)", integrate(R, (R, 0, 1), (T, pi / 4, 5 * pi / 4)))
vec_case("@intset((x,y),(x-1)^(2)+y^(2)<=1; {d_A})(1)", integrate(R, (R, 0, 1), (T, 0, 2 * pi)))
vec_case("@intset((x,y),x^(2)/4+y^(2)<=1; {d_A})(1)", integrate(2 * R, (R, 0, 1), (T, 0, 2 * pi)))
vec_case("@intset((x,y),-∞<=x<=∞,-∞<=y<=∞; {d_A})(e^(-x^(2)-y^(2)))", integrate(R * exp(-R**2), (R, 0, oo), (T, 0, 2 * pi)))
vec_case("@intset((x,y),x>=0,y>=0; {d_A})(e^(-x^(2)-y^(2)))", integrate(R * exp(-R**2), (R, 0, oo), (T, 0, pi / 2)))
vec_case("@intset((x,y),abs(x)+abs(y)<=1; {d_A})(1)", 4 * integrate(1, (Y, 0, 1 - X), (X, 0, 1)), mark="目標")
_rho, _ph, _th = symbols("rho phi theta", real=True)
_sph = _rho**2 * sin(_ph)
vec_case("@intset((x,y,z),x^(2)+y^(2)+z^(2)<=1; {d_V})(1)", integrate(_sph, (_rho, 0, 1), (_ph, 0, pi), (_th, 0, 2 * pi)))
vec_case("@intset((x,y,z),x^(2)+y^(2)+z^(2)<=1; {d_V})(x^(2)+y^(2)+z^(2))", integrate(_rho**2 * _sph, (_rho, 0, 1), (_ph, 0, pi), (_th, 0, 2 * pi)))
vec_case("@intset((x,y,z),x^(2)+y^(2)+z^(2)<=4,x>=0,y>=0,z>=0; {d_V})(x y z)",
         integrate(_rho**3 * sin(_ph) ** 2 * cos(_ph) * cos(_th) * sin(_th) * _sph, (_rho, 0, 2), (_ph, 0, pi / 2), (_th, 0, pi / 2)))
vec_case("@intset((x,y,z),0<=x<=1,0<=y<=1,0<=z<=1; {d_V})(x+y+z)", integrate(X + Y + Z, (X, 0, 1), (Y, 0, 1), (Z, 0, 1)))
vec_case("@intset((x,y,z),0<=x<=1,0<=y<=1-x,0<=z<=1-x-y; {d_V})(1)", integrate(1, (Z, 0, 1 - X - Y), (Y, 0, 1 - X), (X, 0, 1)))
vec_case("@intset((x,y,z),sqrt(x^(2)+y^(2))<=z<=1; {d_V})(1)", integrate(R * (1 - R), (R, 0, 1), (T, 0, 2 * pi)))
vec_case("@intset((x,y,z),0<=z<=4-x^(2)-y^(2); {d_V})(1)", integrate(R * (4 - R**2), (R, 0, 2), (T, 0, 2 * pi)))
vec_case("@intset((x,y,z),x^(2)+y^(2)<=4,0<=z<=x+3; {d_V})(1)", integrate(R * (R * cos(T) + 3), (R, 0, 2), (T, 0, 2 * pi)))
vec_case("@intset((r sin u cos v, r sin u sin v, r cos u),0<=r<=1,0<=u<=pi,0<=v<=2 pi; {d_V})(1)",
         integrate(R**2 * sin(U), (R, 0, 1), (U, 0, pi), (V, 0, 2 * pi)))
# 線積分（媒介変数の形・陰の形。ベクトル場は {vec},{d_r}）
_c2 = (cos(T), sin(T))
vec_case("@intset(( cos t, sin t),0<=t<=2 pi; {d_s})(1)", _vec_line(S(1), _c2, T, 0, 2 * pi))
vec_case("@intset(( cos t, sin t),0<=t<=2 pi; {vec},{d_r})((-y,x))", _vec_line((-Y, X), _c2, T, 0, 2 * pi, vec=True))
vec_case("@intset((2 cos t,3 sin t),0<=t<=2 pi; {vec},{d_r})((-y,x))", _vec_line((-Y, X), (2 * cos(T), 3 * sin(T)), T, 0, 2 * pi, vec=True))
vec_case("@intset((x,y),x^(2)+y^(2)=1; {vec},{d_r})((-y,x))", _vec_line((-Y, X), _c2, T, 0, 2 * pi, vec=True))
vec_case("@intset((x,y),x^(2)/4+y^(2)/9=1; {vec},{d_r})((-y,x))", _vec_line((-Y, X), (2 * cos(T), 3 * sin(T)), T, 0, 2 * pi, vec=True))
vec_case("@intset((x,y),x^(2)+y^(2)=1; {vec},{d_r},{rev})((-y,x))", -_vec_line((-Y, X), _c2, T, 0, 2 * pi, vec=True))
vec_case("@intset((t,t),0<=t<=1; {vec},{d_r})((x^(2),y^(2)))", _vec_line((X**2, Y**2), (T, T), T, 0, 1, vec=True))
vec_case("@intset((t,t^(2)),0<=t<=1; {vec},{d_r})((y,x))", _vec_line((Y, X), (T, T**2), T, 0, 1, vec=True))
vec_case("@intset((x,y),y=x^(2),0<=x<=1; {vec},{d_r})((y,x))", _vec_line((Y, X), (T, T**2), T, 0, 1, vec=True))
vec_case("@intset((t,t^(2)),0<=t<=1; {d_s})(x)", _vec_line(X, (T, T**2), T, 0, 1))
vec_case("@intset((e^(t) cos t, e^(t) sin t),0<=t<=1; {d_s})(1)", _vec_line(S(1), (exp(T) * cos(T), exp(T) * sin(T)), T, 0, 1), answer=sqrt(2) * (E - 1))
vec_case("@intset((t,0),0<=t<=1; {d_s})(1) + @intset((1-t,t),0<=t<=1; {d_s})(1) + @intset((0,1-t),0<=t<=1; {d_s})(1)",
         _vec_line(S(1), (T, 0), T, 0, 1) + _vec_line(S(1), (1 - T, T), T, 0, 1) + _vec_line(S(1), (0, 1 - T), T, 0, 1))
vec_case("@intset((t,0,0),0<=t<=1; {d_x})(x^(2))", integrate(T**2, (T, 0, 1)))
vec_case("@intset(( cos t, sin t, t),0<=t<=2 pi; {d_s})(z)", _vec_line(Z, (cos(T), sin(T), T), T, 0, 2 * pi))
vec_case("@intset((x,y,z),x=y=z,0<=x<=1; {d_s})(x+y+z)", _vec_line(X + Y + Z, (T, T, T), T, 0, 1))
vec_case("@intset(( cos t, sin t,0),0<=t<=2 pi; {vec},{d_r})((-y,x,z))", _vec_line((-Y, X, Z), (cos(T), sin(T), 0), T, 0, 2 * pi, vec=True))
# 面積分（媒介変数の形・陰の形。流束は {vec},{d_S}。閉じた曲面は外向き、グラフは上向き）
_sp = (sin(U) * cos(V), sin(U) * sin(V), cos(U))
vec_case("@intset((x,y,z),x^(2)+y^(2)+z^(2)=4; {d_S})(1)", _vec_surface(S(1), tuple(2 * c for c in _sp), U, (0, pi), V, (0, 2 * pi)))
vec_case("@intset((x,y,z),x^(2)+y^(2)+z^(2)=1; {vec},{d_S})((x,y,z))", _vec_surface((X, Y, Z), _sp, U, (0, pi), V, (0, 2 * pi), vec=True))
vec_case("@intset((sin u cos v, sin u sin v, cos u),0<=u<=pi,0<=v<=2 pi; {vec},{d_S})((x,y,z))",
         _vec_surface((X, Y, Z), _sp, U, (0, pi), V, (0, 2 * pi), vec=True))
vec_case("@intset((x,y,z),x^(2)+y^(2)+z^(2)=1,z>=0; {vec},{d_S})(@rot((-y,x,z)))", _vec_surface((0, 0, 2), _sp, U, (0, pi / 2), V, (0, 2 * pi), vec=True))
vec_case("@intset((x,y,z),z=sqrt(x^(2)+y^(2)),x^(2)+y^(2)<=1; {d_S})(1)", _vec_surface(S(1), (R * cos(T), R * sin(T), R), R, (0, 1), T, (0, 2 * pi)))
vec_case("@intset((x,y,z),z=x^(2)+y^(2),x^(2)+y^(2)<=1; {d_S})(1)", _vec_surface(S(1), (R * cos(T), R * sin(T), R**2), R, (0, 1), T, (0, 2 * pi)),
         latex=r"\frac{5\sqrt{5}\pi}{6}-\frac{\pi}{6}")
vec_case("@intset((x,y,z),x+y+z=1,x>=0,y>=0,z>=0; {d_S})(x)", integrate(X * sqrt(3), (Y, 0, 1 - X), (X, 0, 1)))
vec_case("@intset((x,y,z),z=4-x^(2)-y^(2),z>=0; {vec},{d_S})((x,y,z))", _vec_surface((X, Y, Z), (R * cos(T), R * sin(T), 4 - R**2), R, (0, 2), T, (0, 2 * pi), vec=True))
vec_case("@intset((x,y,z),y^(2)+z^(2)=1,0<=x<=2; {d_S})(1)", _vec_surface(S(1), (U, cos(V), sin(V)), U, (0, 2), V, (0, 2 * pi)))
vec_case("@intset((x,y,z),x^(2)+z^(2)=1,0<=y<=2; {vec},{d_S})((x,0,z))", _vec_surface((X, 0, Z), (cos(V), U, sin(V)), U, (0, 2), V, (0, 2 * pi), vec=True))
vec_case("@intset((u,v,u^(2)+v^(2)),0<=u<=1,0<=v<=1; {vec},{d_S})((0,0,1))", _vec_surface((0, 0, 1), (U, V, U**2 + V**2), U, (0, 1), V, (0, 1), vec=True))
# 定理の両辺（グリーン・ガウス・ストークス）の差
vec_case("@intset((x,y),x^(2)+y^(2)=1; {vec},{d_r})((-y,x)) - @intset((x,y),x^(2)+y^(2)<=1; {d_A})(2)", S(0))
vec_case("@intset((x,y,z),x^(2)+y^(2)+z^(2)=1; {vec},{d_S})((x,y,z)) - @intset((x,y,z),x^(2)+y^(2)+z^(2)<=1; {d_V})(3)", S(0))
vec_case("@intset(( cos t, sin t,0),0<=t<=2 pi; {vec},{d_r})((-y,x,z)) - @intset((x,y,z),x^(2)+y^(2)+z^(2)=1,z>=0; {vec},{d_S})(@rot((-y,x,z)))", S(0))

# 不定積分（答えの式。微分して戻ることを確かめる）
for inp, f, latex, ans in [
    ("@int(x) x^2", x**2, r"\frac{x^{3}}{3}+C", x**3 / 3),
    ("@int(x) 1/x", 1 / x, r"\ln\left|x\right|+C", log(x)),
    ("@int(x) e^(2x)", exp(2 * x), r"\frac{e^{2x}}{2}+C", exp(2 * x) / 2),
    ("@int(x) sin(3x)", sin(3 * x), r"-\frac{\cos 3x}{3}+C", -cos(3 * x) / 3),
    ("@int(x) x^2 e^x", x**2 * exp(x), r"\left(x^{2}-2x+2\right)e^{x}+C", (x**2 - 2 * x + 2) * exp(x)),
    ("@int(x) x ln(x)", x * log(x), r"\frac{x^{2}\ln x}{2}-\frac{x^{2}}{4}+C", x**2 * log(x) / 2 - x**2 / 4),
    ("@int(x) sin(x)^3", sin(x) ** 3, r"\frac{\cos^{3}x}{3}-\cos x+C", cos(x) ** 3 / 3 - cos(x)),
    ("@int(x) e^x sin(x)", exp(x) * sin(x), r"\frac{e^{x}\left(\sin x-\cos x\right)}{2}+C", exp(x) * (sin(x) - cos(x)) / 2),
    ("@int(x) sqrt(1-x^2)", sqrt(1 - x**2), r"\frac{x\sqrt{1-x^{2}}+\arcsin x}{2}+C", (x * sqrt(1 - x**2) + asin(x)) / 2),
    ("@int(x) 1/sqrt(x^2+1)", 1 / sqrt(x**2 + 1), r"\ln\left(x+\sqrt{x^{2}+1}\right)+C", log(x + sqrt(x**2 + 1))),
    ("@int(x) x sqrt(x^2+1)", x * sqrt(x**2 + 1), r"\frac{\left(x^{2}+1\right)^{\frac{3}{2}}}{3}+C", (x**2 + 1) ** Rational(3, 2) / 3),
    ("@int(x) 1/(x ln(x))", 1 / (x * log(x)), r"\ln\left|\ln x\right|+C", log(log(x))),
    ("@int(x) 1/(1+x^2)", 1 / (1 + x**2), r"\arctan x+C", atan(x)),
    ("@int(x) x/(x^2-3x+2)", x / (x**2 - 3 * x + 2), r"2\ln\left|x-2\right|-\ln\left|x-1\right|+C", 2 * log(x - 2) - log(x - 1)),
    ("@int(x) 1/(x^2-1)", 1 / (x**2 - 1), r"\frac{1}{2}\ln\left|\frac{x-1}{x+1}\right|+C", log((x - 1) / (x + 1)) / 2),
    ("@int(x) cos(x)^2", cos(x) ** 2, r"\frac{x}{2}+\frac{\sin 2x}{4}+C", x / 2 + sin(2 * x) / 4),
    ("@int(x) tan(x)", tan(x), r"-\ln\left|\cos x\right|+C", -log(cos(x))),
    ("@int(x) x cos(x)", x * cos(x), r"x\sin x+\cos x+C", x * sin(x) + cos(x)),
    ("@int(x) ln(x)", log(x), r"x\ln x-x+C", x * log(x) - x),
    # ヘヴィサイド関数・デルタ関数（文書 8 の OD1 の続き）。段差の左右で同じ積分定数（どこでも連続な原始関数）
    ("@int(x) heaviside(x-2)x", Heaviside(x - 2) * x, r"\frac{\operatorname{H}\left(x-2\right)\left(x^{2}-4\right)}{2}+C", Heaviside(x - 2) * (x**2 - 4) / 2),
    ("@int(x) heaviside(1-x)", Heaviside(1 - x), r"-\operatorname{H}\left(x-1\right)\left(x-1\right)+x+C", x - Heaviside(x - 1) * (x - 1)),
    ("@int(x) dirac(x-1)", DiracDelta(x - 1), r"\operatorname{H}\left(x-1\right)+C", Heaviside(x - 1)),
    ("@int(x) arctan(x)", atan(x), r"x\arctan x-\frac{\ln\left(x^{2}+1\right)}{2}+C", x * atan(x) - log(x**2 + 1) / 2),
    # 文書 8 の IG0 の完了の条件: sec の積分を 1/cos で
    ("@int(x) 1/cos(x)", 1 / cos(x), r"\ln\left|\frac{1}{\cos x}+\tan x\right|+C", log(1 / cos(x) + tan(x))),
]:
    add_symbolic("不定積分", inp, f, latex, ans)

# 有理関数の不定積分（文書 8 の IG1: Hermite の簡約・Rothstein–Trager・Rioboo。留数を根号で書けなければ分母の根の和）
_w = symbols("omega")
for inp, f, latex, ans in [
    ("@int(x) x^4/(x^2-1)", x**4 / (x**2 - 1), r"\frac{x^{3}}{3}+x+\frac{1}{2}\ln\left|\frac{x-1}{x+1}\right|+C",
     x**3 / 3 + x + log((x - 1) / (x + 1)) / 2),
    ("@int(x) 1/(x^3+1)", 1 / (x**3 + 1),
     r"\frac{\sqrt{3}\arctan\left(\frac{\sqrt{3}\left(2x-1\right)}{3}\right)}{3}-\frac{\ln\left(x^{2}-x+1\right)}{6}+\frac{\ln\left|x+1\right|}{3}+C",
     sqrt(3) * atan((2 * x - 1) * sqrt(3) / 3) / 3 - log(x**2 - x + 1) / 6 + log(x + 1) / 3),
    ("@int(x) 1/(x^2+1)^2", 1 / (x**2 + 1) ** 2, r"\frac{x}{2\left(x^{2}+1\right)}+\frac{\arctan x}{2}+C", x / (2 * (x**2 + 1)) + atan(x) / 2),
    ("@int(x) 1/(x^4+1)", 1 / (x**4 + 1),
     r"\frac{\sqrt{2}\arctan\left(\sqrt{2}x-1\right)}{4}+\frac{\sqrt{2}\arctan\left(\sqrt{2}x+1\right)}{4}-\frac{\sqrt{2}\ln\left(x^{2}-\sqrt{2}x+1\right)}{8}+\frac{\sqrt{2}\ln\left(x^{2}+\sqrt{2}x+1\right)}{8}+C",
     sqrt(2) * (2 * atan(x * sqrt(2) - 1) + 2 * atan(x * sqrt(2) + 1) - log(x**2 - x * sqrt(2) + 1) + log(x**2 + x * sqrt(2) + 1)) / 8),
    ("@int(x) x/(x^4+1)", x / (x**4 + 1), r"\frac{\arctan\left(x^{2}\right)}{2}+C", atan(x**2) / 2),
    ("@int(x) (x+2)/(x-1)^3", (x + 2) / (x - 1) ** 3, r"-\frac{2x+1}{2\left(x-1\right)^{2}}+C", -(2 * x + 1) / (2 * (x - 1) ** 2)),
    ("@int(x) 1/(x^3+x+1)", 1 / (x**3 + x + 1), r"\sum_{\omega^{3}+\omega+1=0}\frac{\ln\left(x-\omega\right)}{3\omega^{2}+1}+C",
     RootSum(PurePoly(_w**3 + _w + 1, _w), Lambda(_w, log(x - _w) / (3 * _w**2 + 1)))),
]:
    add_symbolic("不定積分", inp, f, latex, ans)

# 不定積分の例題（Rubi の MathematicaSyntaxTestSuite の「Stewart Problems」: James Stewart, Calculus (1987) の問題。MIT。文書 8 の IG0）。
# 教養の範囲（初等関数で答えが書けるもの）を抜き出し、答えは教科書の形（文書 7 の D5）に書き直した。sech の行・5 乗根の和の 2 問・
# 表の確かめの点で枝の違う √((x+1)/(1-x)) は除いた。既にある行と中身が同じものも除いた
for inp, f, latex, ans in [
    ("@int(x) e^(x)", exp(x),
     r"e^{x}+C", exp(x)),
    ("@int(x) sin(x)", sin(x),
     r"-\cos x+C", -cos(x)),
    ("@int(x) cos(x)", cos(x),
     r"\sin x+C", sin(x)),
    ("@int(x) sec(x)^2", cos(x)**(S(-2)),
     r"\tan x+C", tan(x)),
    ("@int(x) csc(x)^2", sin(x)**(S(-2)),
     r"-\frac{1}{\tan x}+C", -S(1)/tan(x)),
    ("@int(x) tan(x)*sec(x)", tan(x)/cos(x),
     r"\frac{1}{\cos x}+C", S(1)/cos(x)),
    ("@int(x) cot(x)*csc(x)", cos(x)/sin(x)**S(2),
     r"-\frac{1}{\sin x}+C", -S(1)/sin(x)),
    ("@int(x) sinh(x)", sinh(x),
     r"\cosh x+C", cosh(x)),
    ("@int(x) cosh(x)", cosh(x),
     r"\sinh x+C", sinh(x)),
    ("@int(x) cot(x)", cos(x)/sin(x),
     r"\ln\left|\sin x\right|+C", log(sin(x))),
    ("@int(x) x*sin(x)", x*sin(x),
     r"-x\cos x+\sin x+C", -x*cos(x) + sin(x)),
    ("@int(x) x*e^(2*x)", x*exp(S(2)*x),
     r"\frac{\left(2x-1\right)e^{2x}}{4}+C", (S(2)*x + S(-1))*exp(S(2)*x)/S(4)),
    ("@int(x) x*sin(4*x)", x*sin(S(4)*x),
     r"-\frac{x\cos 4x}{4}+\frac{\sin 4x}{16}+C", -x*cos(S(4)*x)/S(4) + sin(S(4)*x)/S(16)),
    ("@int(x) x^2*cos(3*x)", x**S(2)*cos(S(3)*x),
     r"\frac{x^{2}\sin 3x}{3}+\frac{2x\cos 3x}{9}-\frac{2\sin 3x}{27}+C", x**S(2)*sin(S(3)*x)/S(3) + S(2)*x*cos(S(3)*x)/S(9) - S(2)*sin(S(3)*x)/S(27)),
    ("@int(x) x^2*sin(2*x)", x**S(2)*sin(S(2)*x),
     r"-\frac{x^{2}\cos 2x}{2}+\frac{x\sin 2x}{2}+\frac{\cos 2x}{4}+C", -x**S(2)*cos(S(2)*x)/S(2) + x*sin(S(2)*x)/S(2) + cos(S(2)*x)/S(4)),
    ("@int(x) ln(x)^2", log(x)**S(2),
     r"x\ln^{2} x-2x\ln x+2x+C", x*log(x)**S(2) - S(2)*x*log(x) + S(2)*x),
    ("@int(x) arcsin(x)", asin(x),
     r"x\arcsin x+\sqrt{1-x^{2}}+C", x*asin(x) + sqrt(S(1) - x**S(2))),
    ("@int(x) x*sin(x)*cos(x)", x*sin(x)*cos(x),
     r"-\frac{x\cos 2x}{4}+\frac{\sin 2x}{8}+C", -x*cos(S(2)*x)/S(4) + sin(S(2)*x)/S(8)),
    ("@int(x) x*sec(x)^2", x/cos(x)**S(2),
     r"x\tan x+\ln\left|\cos x\right|+C", x*tan(x) + log(cos(x))),
    ("@int(x) x^2*ln(x)", x**S(2)*log(x),
     r"\frac{x^{3}\ln x}{3}-\frac{x^{3}}{9}+C", x**S(3)*log(x)/S(3) - x**S(3)/S(9)),
    ("@int(x) x^3*e^(x)", x**S(3)*exp(x),
     r"\left(x^{3}-3x^{2}+6x-6\right)e^{x}+C", (x**S(3) - S(3)*x**S(2) + S(6)*x + S(-6))*exp(x)),
    ("@int(x) e^(2*x)*sin(3*x)", exp(S(2)*x)*sin(S(3)*x),
     r"\frac{e^{2x}\left(2\sin 3x-3\cos 3x\right)}{13}+C", (S(2)*sin(S(3)*x) - S(3)*cos(S(3)*x))*exp(S(2)*x)/S(13)),
    ("@int(x) e^(-x)*cos(3*x)", exp(-x)*cos(S(3)*x),
     r"\frac{e^{-x}\left(3\sin 3x-\cos 3x\right)}{10}+C", (S(3)*sin(S(3)*x) - cos(S(3)*x))*exp(-x)/S(10)),
    ("@int(x) x*sinh(x)", x*sinh(x),
     r"x\cosh x-\sinh x+C", x*cosh(x) - sinh(x)),
    ("@int(x) x*e^(-x)", x*exp(-x),
     r"-\left(x+1\right)e^{-x}+C", -(x + S(1))*exp(-x)),
    ("@int(x) sqrt(x)*ln(x)", sqrt(x)*log(x),
     r"\frac{2x^{\frac{3}{2}}\ln x}{3}-\frac{4x^{\frac{3}{2}}}{9}+C", S(2)*x**(S(3)/2)*log(x)/S(3) - S(4)*x**(S(3)/2)/S(9)),
    ("@int(x) x*cos(2*x)", x*cos(S(2)*x),
     r"\frac{x\sin 2x}{2}+\frac{\cos 2x}{4}+C", x*sin(S(2)*x)/S(2) + cos(S(2)*x)/S(4)),
    ("@int(x) x^2*e^(-x)", x**S(2)*exp(-x),
     r"-\left(x^{2}+2x+2\right)e^{-x}+C", -(x**S(2) + S(2)*x + S(2))*exp(-x)),
    ("@int(x) arccos(x)", acos(x),
     r"x\arccos x-\sqrt{1-x^{2}}+C", x*acos(x) - sqrt(S(1) - x**S(2))),
    ("@int(x) x*csc(x)^2", x/sin(x)**S(2),
     r"\ln\left|\sin x\right|-\frac{x}{\tan x}+C", -x/tan(x) + log(sin(x))),
    ("@int(x) sin(3*x)*cos(5*x)", sin(S(3)*x)*cos(S(5)*x),
     r"\frac{\cos 2x}{4}-\frac{\cos 8x}{16}+C", cos(S(2)*x)/S(4) - cos(S(8)*x)/S(16)),
    ("@int(x) sin(2*x)*sin(4*x)", sin(S(2)*x)*sin(S(4)*x),
     r"\frac{\sin 2x}{4}-\frac{\sin 6x}{12}+C", sin(S(2)*x)/S(4) - sin(S(6)*x)/S(12)),
    ("@int(x) ln(sin(x))*cos(x)", log(sin(x))*cos(x),
     r"\sin x\ln\left(\sin x\right)-\sin x+C", log(sin(x))*sin(x) - sin(x)),
    ("@int(x) x^3*e^(x^2)", x**S(3)*exp(x**S(2)),
     r"\frac{\left(x^{2}-1\right)e^{x^{2}}}{2}+C", (x**S(2) + S(-1))*exp(x**S(2))/S(2)),
    ("@int(x) (2*x + 3)*e^(x)", (S(2)*x + S(3))*exp(x),
     r"\left(2x+1\right)e^{x}+C", (S(2)*x + S(1))*exp(x)),
    ("@int(x) 5^x*x", S(5)**x*x,
     r"\frac{x\cdot 5^{x}}{\ln 5}-\frac{5^{x}}{\ln^{2} 5}+C", S(5)**x*x/log(S(5)) - S(5)**x/log(S(5))**S(2)),
    ("@int(x) cos(ln(x))", cos(log(x)),
     r"\frac{x\left(\sin\left(\ln x\right)+\cos\left(\ln x\right)\right)}{2}+C", x*(sin(log(x)) + cos(log(x)))/S(2)),
    ("@int(x) e^(sqrt(x))", exp(sqrt(x)),
     r"2\left(\sqrt{x}-1\right)e^{\sqrt{x}}+C", (S(2)*sqrt(x) + S(-2))*exp(sqrt(x))),
    ("@int(x) ln(sqrt(x))", log(sqrt(x)),
     r"x\ln\left(\sqrt{x}\right)-\frac{x}{2}+C", x*log(sqrt(x)) - x/S(2)),
    ("@int(x) sin(ln(x))", sin(log(x)),
     r"\frac{x\left(\sin\left(\ln x\right)-\cos\left(\ln x\right)\right)}{2}+C", x*(sin(log(x)) - cos(log(x)))/S(2)),
    ("@int(x) sin(sqrt(x))", sin(sqrt(x)),
     r"2\sin\left(\sqrt{x}\right)-2\sqrt{x}\cos\left(\sqrt{x}\right)+C", -S(2)*sqrt(x)*cos(sqrt(x)) + S(2)*sin(sqrt(x))),
    ("@int(x) x^5*cos(x^3)", x**S(5)*cos(x**S(3)),
     r"\frac{x^{3}\sin\left(x^{3}\right)+\cos\left(x^{3}\right)}{3}+C", x**S(3)*sin(x**S(3))/S(3) + cos(x**S(3))/S(3)),
    ("@int(x) x^5*e^(x^2)", x**S(5)*exp(x**S(2)),
     r"\frac{\left(x^{4}-2x^{2}+2\right)e^{x^{2}}}{2}+C", (x**S(4) - S(2)*x**S(2) + S(2))*exp(x**S(2))/S(2)),
    ("@int(x) x*arctan(x)", x*atan(x),
     r"\frac{\left(x^{2}+1\right)\arctan x-x}{2}+C", -x/S(2) + (x**S(2) + S(1))*atan(x)/S(2)),
    ("@int(x) x*cos(π*x)", x*cos(pi*x),
     r"\frac{x\sin\left(\pi x\right)}{\pi}+\frac{\cos\left(\pi x\right)}{\pi^{2}}+C", x*sin(pi*x)/pi + cos(pi*x)/pi**S(2)),
    ("@int(x) sin(3*x)^2", sin(S(3)*x)**S(2),
     r"\frac{x}{2}-\frac{\sin 6x}{12}+C", x/S(2) - sin(S(6)*x)/S(12)),
    ("@int(x) cos(x)^4", cos(x)**S(4),
     r"\frac{3x}{8}+\frac{\sin 2x}{4}+\frac{\sin 4x}{32}+C", S(3)*x/S(8) + sin(S(2)*x)/S(4) + sin(S(4)*x)/S(32)),
    ("@int(x) sin(x)^3*cos(x)^4", sin(x)**S(3)*cos(x)**S(4),
     r"\frac{\cos^{7} x}{7}-\frac{\cos^{5} x}{5}+C", cos(x)**S(7)/S(7) - cos(x)**S(5)/S(5)),
    ("@int(x) sin(x)^4*cos(x)^3", sin(x)**S(4)*cos(x)**S(3),
     r"\frac{\sin^{5} x}{5}-\frac{\sin^{7} x}{7}+C", -sin(x)**S(7)/S(7) + sin(x)**S(5)/S(5)),
    ("@int(x) sin(x)^4*cos(x)^2", sin(x)**S(4)*cos(x)**S(2),
     r"\frac{x}{16}-\frac{\sin^{3} 2x}{48}-\frac{\sin 4x}{64}+C", x/S(16) - sin(S(2)*x)**S(3)/S(48) - sin(S(4)*x)/S(64)),
    ("@int(x) sin(x)^2*cos(x)^2", sin(x)**S(2)*cos(x)**S(2),
     r"\frac{x}{8}-\frac{\sin 4x}{32}+C", x/S(8) - sin(S(4)*x)/S(32)),
    ("@int(x) (1 - sin(2*x))^2", (S(1) - sin(S(2)*x))**S(2),
     r"\frac{3x}{2}-\frac{\sin 4x}{8}+\cos 2x+C", S(3)*x/S(2) - sin(S(4)*x)/S(8) + cos(S(2)*x)),
    ("@int(x) sin(x + π/6)*cos(x)", sin(x + pi/S(6))*cos(x),
     r"\frac{x-\cos\left(2x+\frac{\pi}{6}\right)}{4}+C", x/S(4) - cos(S(2)*x + pi/S(6))/S(4)),
    ("@int(x) sin(x)^5*cos(x)^5", sin(x)**S(5)*cos(x)**S(5),
     r"\frac{\cos^{8} x}{4}-\frac{\cos^{6} x}{6}-\frac{\cos^{10} x}{10}+C", -cos(x)**S(10)/S(10) + cos(x)**S(8)/S(4) - cos(x)**S(6)/S(6)),
    ("@int(x) sin(x)^6", sin(x)**S(6),
     r"\frac{5x}{16}+\frac{\sin^{3} 2x}{48}-\frac{\sin 2x}{4}+\frac{3\sin 4x}{64}+C", S(5)*x/S(16) + sin(S(2)*x)**S(3)/S(48) - sin(S(2)*x)/S(4) + S(3)*sin(S(4)*x)/S(64)),
    ("@int(x) cos(x)^6", cos(x)**S(6),
     r"\frac{5x}{16}-\frac{\sin^{3} 2x}{48}+\frac{\sin 2x}{4}+\frac{3\sin 4x}{64}+C", S(5)*x/S(16) - sin(S(2)*x)**S(3)/S(48) + sin(S(2)*x)/S(4) + S(3)*sin(S(4)*x)/S(64)),
    ("@int(x) sin(2*x)^2*cos(2*x)^4", sin(S(2)*x)**S(2)*cos(S(2)*x)**S(4),
     r"\frac{x}{16}+\frac{\sin^{3} 4x}{96}-\frac{\sin 8x}{128}+C", x/S(16) + sin(S(4)*x)**S(3)/S(96) - sin(S(8)*x)/S(128)),
    ("@int(x) sin(x)^5", sin(x)**S(5),
     r"\frac{2\cos^{3} x}{3}-\frac{\cos^{5} x}{5}-\cos x+C", -cos(x)**S(5)/S(5) + S(2)*cos(x)**S(3)/S(3) - cos(x)),
    ("@int(x) sin(x)^4*cos(x)^4", sin(x)**S(4)*cos(x)**S(4),
     r"\frac{3x}{128}-\frac{\sin 4x}{128}+\frac{\sin 8x}{1024}+C", S(3)*x/S(128) - sin(S(4)*x)/S(128) + sin(S(8)*x)/S(1024)),
    ("@int(x) sin(x)^3*sqrt(cos(x))", sin(x)**S(3)*sqrt(cos(x)),
     r"\frac{2\left(\cos x\right)^{\frac{7}{2}}}{7}-\frac{2\left(\cos x\right)^{\frac{3}{2}}}{3}+C", S(2)*cos(x)**(S(7)/2)/S(7) - S(2)*cos(x)**(S(3)/2)/S(3)),
    ("@int(x) sqrt(sin(x))*cos(x)^3", sqrt(sin(x))*cos(x)**S(3),
     r"\frac{2\left(\sin x\right)^{\frac{3}{2}}}{3}-\frac{2\left(\sin x\right)^{\frac{7}{2}}}{7}+C", -S(2)*sin(x)**(S(7)/2)/S(7) + S(2)*sin(x)**(S(3)/2)/S(3)),
    ("@int(x) cos(sqrt(x))^2/sqrt(x)", cos(sqrt(x))**S(2)/sqrt(x),
     r"\sqrt{x}+\frac{\sin\left(2\sqrt{x}\right)}{2}+C", sqrt(x) + sin(S(2)*sqrt(x))/S(2)),
    ("@int(x) x*sin(x^2)^3", x*sin(x**S(2))**S(3),
     r"\frac{\cos^{3}\left(x^{2}\right)}{6}-\frac{\cos\left(x^{2}\right)}{2}+C", cos(x**S(2))**S(3)/S(6) - cos(x**S(2))/S(2)),
    ("@int(x) cos(x)^2*tan(x)^3", cos(x)**S(2)*tan(x)**S(3),
     r"\frac{\cos^{2} x}{2}-\ln\left|\cos x\right|+C", -log(cos(x)) + cos(x)**S(2)/S(2)),
    ("@int(x) sin(x)^2*cot(x)^5", cos(x)**S(5)/sin(x)**S(3),
     r"\frac{\sin^{2} x}{2}-\frac{1}{2\sin^{2} x}-2\ln\left|\sin x\right|+C", -S(2)*log(sin(x)) + sin(x)**S(2)/S(2) - S(1)/(S(2)*sin(x)**S(2))),
    ("@int(x) (1 - sin(x))/cos(x)", (S(1) - sin(x))/cos(x),
     r"\ln\left|\sin x+1\right|+C", log(sin(x) + S(1))),
    ("@int(x) 1/(1 - sin(x))", S(1)/(S(1) - sin(x)),
     r"\frac{1}{\cos x}+\tan x+C", tan(x) + S(1)/cos(x)),
    ("@int(x) tan(x)^2", tan(x)**S(2),
     r"\tan x-x+C", -x + tan(x)),
    ("@int(x) tan(x)^4", tan(x)**S(4),
     r"x+\frac{\tan^{3} x}{3}-\tan x+C", x + tan(x)**S(3)/S(3) - tan(x)),
    ("@int(x) sec(x)^4", cos(x)**(S(-4)),
     r"\frac{\tan^{3} x}{3}+\tan x+C", tan(x)**S(3)/S(3) + tan(x)),
    ("@int(x) sec(x)^6", cos(x)**(S(-6)),
     r"\frac{2\tan^{3} x}{3}+\frac{\tan^{5} x}{5}+\tan x+C", tan(x)**S(5)/S(5) + S(2)*tan(x)**S(3)/S(3) + tan(x)),
    ("@int(x) tan(x)^4*sec(x)^2", tan(x)**S(4)/cos(x)**S(2),
     r"\frac{\tan^{5} x}{5}+C", tan(x)**S(5)/S(5)),
    ("@int(x) tan(x)^2*sec(x)^4", tan(x)**S(2)/cos(x)**S(4),
     r"\frac{\tan^{3} x}{3}+\frac{\tan^{5} x}{5}+C", tan(x)**S(5)/S(5) + tan(x)**S(3)/S(3)),
    ("@int(x) tan(x)*sec(x)^3", tan(x)/cos(x)**S(3),
     r"\frac{1}{3\cos^{3} x}+C", S(1)/(S(3)*cos(x)**S(3))),
    ("@int(x) tan(x)^3*sec(x)^3", tan(x)**S(3)/cos(x)**S(3),
     r"\frac{1}{5\cos^{5} x}-\frac{1}{3\cos^{3} x}+C", -S(1)/(S(3)*cos(x)**S(3)) + S(1)/(S(5)*cos(x)**S(5))),
    ("@int(x) tan(x)^5", tan(x)**S(5),
     r"\frac{\tan^{4} x}{4}-\frac{\tan^{2} x}{2}-\ln\left|\cos x\right|+C", -log(cos(x)) + tan(x)**S(4)/S(4) - tan(x)**S(2)/S(2)),
    ("@int(x) tan(x)^6", tan(x)**S(6),
     r"\frac{\tan^{5} x}{5}-x-\frac{\tan^{3} x}{3}+\tan x+C", -x + tan(x)**S(5)/S(5) - tan(x)**S(3)/S(3) + tan(x)),
    ("@int(x) tan(x)^5*sec(x)", tan(x)**S(5)/cos(x),
     r"\frac{1}{5\cos^{5} x}-\frac{2}{3\cos^{3} x}+\frac{1}{\cos x}+C", S(1)/cos(x) - S(2)/(S(3)*cos(x)**S(3)) + S(1)/(S(5)*cos(x)**S(5))),
    ("@int(x) tan(x)^5*sec(x)^3", tan(x)**S(5)/cos(x)**S(3),
     r"\frac{1}{7\cos^{7} x}-\frac{2}{5\cos^{5} x}+\frac{1}{3\cos^{3} x}+C", S(1)/(S(3)*cos(x)**S(3)) - S(2)/(S(5)*cos(x)**S(5)) + S(1)/(S(7)*cos(x)**S(7))),
    ("@int(x) tan(x)*sec(x)^6", tan(x)/cos(x)**S(6),
     r"\frac{1}{6\cos^{6} x}+C", S(1)/(S(6)*cos(x)**S(6))),
    ("@int(x) tan(x)^3*sec(x)^6", tan(x)**S(3)/cos(x)**S(6),
     r"\frac{1}{8\cos^{8} x}-\frac{1}{6\cos^{6} x}+C", -S(1)/(S(6)*cos(x)**S(6)) + S(1)/(S(8)*cos(x)**S(8))),
    ("@int(x) sec(x)^2/cot(x)", sin(x)/cos(x)**S(3),
     r"\frac{\tan^{2} x}{2}+C", tan(x)**S(2)/S(2)),
    ("@int(x) tan(x)^2*sec(x)", tan(x)**S(2)/cos(x),
     r"\frac{\sin x}{2\cos^{2} x}-\frac{1}{2}\ln\left|\frac{1}{\cos x}+\tan x\right|+C", -log(tan(x) + S(1)/cos(x))/S(2) + sin(x)/(S(2)*cos(x)**S(2))),
    ("@int(x) cot(x)^2", cos(x)**S(2)/sin(x)**S(2),
     r"-x-\frac{1}{\tan x}+C", -x - S(1)/tan(x)),
    ("@int(x) cot(x)^3", cos(x)**S(3)/sin(x)**S(3),
     r"-\frac{1}{2\sin^{2} x}-\ln\left|\sin x\right|+C", -log(sin(x)) - S(1)/(S(2)*sin(x)**S(2))),
    ("@int(x) cot(x)^4*csc(x)^4", cos(x)**S(4)/sin(x)**S(8),
     r"-\frac{1}{7\tan^{7} x}-\frac{1}{5\tan^{5} x}+C", -S(1)/(S(5)*tan(x)**S(5)) - S(1)/(S(7)*tan(x)**S(7))),
    ("@int(x) cot(x)^3*csc(x)^4", cos(x)**S(3)/sin(x)**S(7),
     r"\frac{1}{4\sin^{4} x}-\frac{1}{6\sin^{6} x}+C", S(1)/(S(4)*sin(x)**S(4)) - S(1)/(S(6)*sin(x)**S(6))),
    ("@int(x) csc(x)", S(1)/sin(x),
     r"\ln\left|\tan\left(\frac{x}{2}\right)\right|+C", log(tan(x/S(2)))),
    ("@int(x) csc(x)^3", sin(x)**(S(-3)),
     r"\frac{1}{2}\ln\left|\tan\left(\frac{x}{2}\right)\right|-\frac{\cos x}{2\sin^{2} x}+C", log(tan(x/S(2)))/S(2) - cos(x)/(S(2)*sin(x)**S(2))),
    ("@int(x) cos(x)^2/sin(x)", cos(x)**S(2)/sin(x),
     r"\cos x+\ln\left|\tan\left(\frac{x}{2}\right)\right|+C", log(tan(x/S(2))) + cos(x)),
    ("@int(x) sin(x)^(-4)", sin(x)**(S(-4)),
     r"-\frac{1}{3\tan^{3} x}-\frac{1}{\tan x}+C", -S(1)/tan(x) - S(1)/(S(3)*tan(x)**S(3))),
    ("@int(x) sin(2*x)*sin(5*x)", sin(S(2)*x)*sin(S(5)*x),
     r"\frac{\sin 3x}{6}-\frac{\sin 7x}{14}+C", sin(S(3)*x)/S(6) - sin(S(7)*x)/S(14)),
    ("@int(x) sin(3*x)*cos(x)", sin(S(3)*x)*cos(x),
     r"-\frac{\cos 2x}{4}-\frac{\cos 4x}{8}+C", -cos(S(2)*x)/S(4) - cos(S(4)*x)/S(8)),
    ("@int(x) cos(3*x)*cos(4*x)", cos(S(3)*x)*cos(S(4)*x),
     r"\frac{\sin x}{2}+\frac{\sin 7x}{14}+C", sin(x)/S(2) + sin(S(7)*x)/S(14)),
    ("@int(x) sin(3*x)*sin(6*x)", sin(S(3)*x)*sin(S(6)*x),
     r"\frac{\sin 3x}{6}-\frac{\sin 9x}{18}+C", sin(S(3)*x)/S(6) - sin(S(9)*x)/S(18)),
    ("@int(x) sin(x)*cos(x)^5", sin(x)*cos(x)**S(5),
     r"-\frac{\cos^{6} x}{6}+C", -cos(x)**S(6)/S(6)),
    ("@int(x) cos(x)*cos(2*x)*cos(3*x)", cos(x)*cos(S(2)*x)*cos(S(3)*x),
     r"\frac{x}{4}+\frac{\sin 2x}{8}+\frac{\sin 4x}{16}+\frac{\sin 6x}{24}+C", x/S(4) + sin(S(2)*x)/S(8) + sin(S(4)*x)/S(16) + sin(S(6)*x)/S(24)),
    ("@int(x) (1 - tan(x)^2)/sec(x)^2", (S(1) - tan(x)**S(2))*cos(x)**S(2),
     r"\frac{\sin 2x}{2}+C", sin(S(2)*x)/S(2)),
    ("@int(x) (sin(x) + cos(x))/sin(2*x)", (sin(x) + cos(x))/sin(S(2)*x),
     r"\frac{1}{2}\ln\left|\tan\left(\frac{x}{2}\right)\left(\frac{1}{\cos x}+\tan x\right)\right|+C", log((tan(x) + S(1)/cos(x))*tan(x/S(2)))/S(2)),
    ("@int(x) sqrt(9 - x^2)/x^2", sqrt(S(9) - x**S(2))/x**S(2),
     r"-\frac{\sqrt{9-x^{2}}}{x}-\arcsin\left(\frac{x}{3}\right)+C", -asin(x/S(3)) - sqrt(S(9) - x**S(2))/x),
    ("@int(x) 1/(x^2*sqrt(x^2 + 4))", S(1)/(x**S(2)*sqrt(x**S(2) + S(4))),
     r"-\frac{\sqrt{x^{2}+4}}{4x}+C", -sqrt(x**S(2) + S(4))/(S(4)*x)),
    ("@int(x) x/sqrt(x^2 + 4)", x/sqrt(x**S(2) + S(4)),
     r"\sqrt{x^{2}+4}+C", sqrt(x**S(2) + S(4))),
    ("@int(x) x^3/(4*x^2 + 9)^(3/2)", x**S(3)/(S(4)*x**S(2) + S(9))**(S(3)/2),
     r"\frac{9}{16\sqrt{4x^{2}+9}}+\frac{\sqrt{4x^{2}+9}}{16}+C", sqrt(S(4)*x**S(2) + S(9))/S(16) + S(9)/(S(16)*sqrt(S(4)*x**S(2) + S(9)))),
    ("@int(x) x/sqrt(-x^2 - 2*x + 3)", x/sqrt(-x**S(2) - S(2)*x + S(3)),
     r"-\sqrt{3-2x-x^{2}}-\arcsin\left(\frac{x+1}{2}\right)+C", -sqrt(-x**S(2) - S(2)*x + S(3)) - asin(x/S(2) + S(1)/2)),
    ("@int(x) 1/(x^2*sqrt(1 - x^2))", S(1)/(x**S(2)*sqrt(S(1) - x**S(2))),
     r"-\frac{\sqrt{1-x^{2}}}{x}+C", -sqrt(S(1) - x**S(2))/x),
    ("@int(x) x^3*sqrt(4 - x^2)", x**S(3)*sqrt(S(4) - x**S(2)),
     r"\frac{\left(4-x^{2}\right)^{\frac{5}{2}}}{5}-\frac{4\left(4-x^{2}\right)^{\frac{3}{2}}}{3}+C", (S(4) - x**S(2))**(S(5)/2)/S(5) - S(4)*(S(4) - x**S(2))**(S(3)/2)/S(3)),
    ("@int(x) x/sqrt(1 - x^2)", x/sqrt(S(1) - x**S(2)),
     r"-\sqrt{1-x^{2}}+C", -sqrt(S(1) - x**S(2))),
    ("@int(x) x*sqrt(4 - x^2)", x*sqrt(S(4) - x**S(2)),
     r"-\frac{\left(4-x^{2}\right)^{\frac{3}{2}}}{3}+C", -(S(4) - x**S(2))**(S(3)/2)/S(3)),
    ("@int(x) sqrt(1 - 4*x^2)", sqrt(S(1) - S(4)*x**S(2)),
     r"\frac{x\sqrt{1-4x^{2}}}{2}+\frac{\arcsin 2x}{4}+C", x*sqrt(S(1) - S(4)*x**S(2))/S(2) + asin(S(2)*x)/S(4)),
    ("@int(x) x^3/sqrt(x^2 + 4)", x**S(3)/sqrt(x**S(2) + S(4)),
     r"\frac{\left(x^{2}+4\right)^{\frac{3}{2}}}{3}-4\sqrt{x^{2}+4}+C", (x**S(2) + S(4))**(S(3)/2)/S(3) - S(4)*sqrt(x**S(2) + S(4))),
    ("@int(x) 1/sqrt(x^2 + 9)", S(1)/sqrt(x**S(2) + S(9)),
     r"\ln\left(x+\sqrt{x^{2}+9}\right)+C", log(x + sqrt(x**S(2) + S(9)))),
    ("@int(x) sqrt(x^2 + 1)", sqrt(x**S(2) + S(1)),
     r"\frac{x\sqrt{x^{2}+1}+\ln\left(x+\sqrt{x^{2}+1}\right)}{2}+C", x*sqrt(x**S(2) + S(1))/S(2) + log(x + sqrt(x**S(2) + S(1)))/S(2)),
    ("@int(x) 1/(x^3*sqrt(x^2 - 16))", S(1)/(x**S(3)*sqrt(x**S(2) + S(-16))),
     r"\frac{\sqrt{x^{2}-16}}{32x^{2}}+\frac{1}{128}\arctan\left(\frac{\sqrt{x^{2}-16}}{4}\right)+C", atan(sqrt(x**S(2) + S(-16))/S(4))/S(128) + sqrt(x**S(2) + S(-16))/(S(32)*x**S(2))),
    ("@int(x) sqrt(9*x^2 - 4)/x", sqrt(S(9)*x**S(2) + S(-4))/x,
     r"\sqrt{9x^{2}-4}-2\arctan\left(\frac{\sqrt{9x^{2}-4}}{2}\right)+C", sqrt(S(9)*x**S(2) + S(-4)) - S(2)*atan(sqrt(S(9)*x**S(2) + S(-4))/S(2))),
    ("@int(x) 1/(x^2*sqrt(16*x^2 - 9))", S(1)/(x**S(2)*sqrt(S(16)*x**S(2) + S(-9))),
     r"\frac{\sqrt{16x^{2}-9}}{9x}+C", sqrt(S(16)*x**S(2) + S(-9))/(S(9)*x)),
    ("@int(x) x^2/sqrt(5 - x^2)", x**S(2)/sqrt(S(5) - x**S(2)),
     r"\frac{5\arcsin\left(\frac{\sqrt{5}x}{5}\right)-x\sqrt{5-x^{2}}}{2}+C", -x*sqrt(S(5) - x**S(2))/S(2) + S(5)*asin(sqrt(S(5))*x/S(5))/S(2)),
    ("@int(x) 1/(x*sqrt(x^2 + 3))", S(1)/(x*sqrt(x**S(2) + S(3))),
     r"\frac{\sqrt{3}}{6}\ln\left|\frac{\sqrt{x^{2}+3}-\sqrt{3}}{\sqrt{x^{2}+3}+\sqrt{3}}\right|+C", sqrt(S(3))*log((sqrt(x**S(2) + S(3)) - sqrt(S(3)))/(sqrt(x**S(2) + S(3)) + sqrt(S(3))))/S(6)),
    ("@int(x) x/(x^2 + 4)^(5/2)", x/(x**S(2) + S(4))**(S(5)/2),
     r"-\frac{1}{3\left(x^{2}+4\right)^{\frac{3}{2}}}+C", -S(1)/(S(3)*(x**S(2) + S(4))**(S(3)/2))),
    ("@int(x) x^3*sqrt(4 - 9*x^2)", x**S(3)*sqrt(S(4) - S(9)*x**S(2)),
     r"\frac{\left(4-9x^{2}\right)^{\frac{5}{2}}}{405}-\frac{4\left(4-9x^{2}\right)^{\frac{3}{2}}}{243}+C", (S(4) - S(9)*x**S(2))**(S(5)/2)/S(405) - S(4)*(S(4) - S(9)*x**S(2))**(S(3)/2)/S(243)),
    ("@int(x) x^2*sqrt(9 - x^2)", x**S(2)*sqrt(S(9) - x**S(2)),
     r"\frac{\left(2x^{3}-9x\right)\sqrt{9-x^{2}}}{8}+\frac{81}{8}\arcsin\left(\frac{x}{3}\right)+C", sqrt(S(9) - x**S(2))*(S(2)*x**S(3) - S(9)*x)/S(8) + S(81)*asin(x/S(3))/S(8)),
    ("@int(x) 5*x*sqrt(x^2 + 1)", S(5)*x*sqrt(x**S(2) + S(1)),
     r"\frac{5\left(x^{2}+1\right)^{\frac{3}{2}}}{3}+C", S(5)*(x**S(2) + S(1))**(S(3)/2)/S(3)),
    ("@int(x) (4*x^2 - 25)^(-3/2)", (S(4)*x**S(2) + S(-25))**(S(-3)/2),
     r"-\frac{x}{25\sqrt{4x^{2}-25}}+C", -x/(S(25)*sqrt(S(4)*x**S(2) + S(-25)))),
    ("@int(x) sqrt(-x^2 + 2*x)", sqrt(-x**S(2) + S(2)*x),
     r"\frac{\left(x-1\right)\sqrt{2x-x^{2}}}{2}+\frac{\arcsin\left(x-1\right)}{2}+C", (x + S(-1))*sqrt(-x**S(2) + S(2)*x)/S(2) + asin(x + S(-1))/S(2)),
    ("@int(x) 1/sqrt(x^2 + 4*x + 8)", S(1)/sqrt(x**S(2) + S(4)*x + S(8)),
     r"\ln\left(x+\sqrt{x^{2}+4x+8}+2\right)+C", log(x + sqrt(x**S(2) + S(4)*x + S(8)) + S(2))),
    ("@int(x) 1/sqrt(9*x^2 + 6*x - 8)", S(1)/sqrt(S(9)*x**S(2) + S(6)*x + S(-8)),
     r"\frac{\ln\left|3x+\sqrt{9x^{2}+6x-8}+1\right|}{3}+C", log(S(3)*x + sqrt(S(9)*x**S(2) + S(6)*x + S(-8)) + S(1))/S(3)),
    ("@int(x) x^2/sqrt(-x^2 + 4*x)", x**S(2)/sqrt(-x**S(2) + S(4)*x),
     r"6\arcsin\left(\frac{x}{2}-1\right)-\frac{\left(x+6\right)\sqrt{4x-x^{2}}}{2}+C", -(x + S(6))*sqrt(-x**S(2) + S(4)*x)/S(2) + S(6)*asin(x/S(2) + S(-1))),
    ("@int(x) (x^2 + 2*x + 2)^(-2)", (x**S(2) + S(2)*x + S(2))**(S(-2)),
     r"\frac{x+1}{2\left(x^{2}+2x+2\right)}+\frac{\arctan\left(x+1\right)}{2}+C", (x + S(1))/(S(2)*x**S(2) + S(4)*x + S(4)) + atan(x + S(1))/S(2)),
    ("@int(x) (-x^2 - 4*x + 5)^(-5/2)", (-x**S(2) - S(4)*x + S(5))**(S(-5)/2),
     r"\frac{38+3x-12x^{2}-2x^{3}}{243\left(5-4x-x^{2}\right)^{\frac{3}{2}}}+C", (-S(2)*x**S(3) - S(12)*x**S(2) + S(3)*x + S(38))/(S(243)*(-x**S(2) - S(4)*x + S(5))**(S(3)/2))),
    ("@int(x) sqrt(9 - e^(2*x))*e^(x)", sqrt(S(9) - exp(S(2)*x))*exp(x),
     r"\frac{e^{x}\sqrt{9-e^{2x}}+9\arcsin\left(\frac{e^{x}}{3}\right)}{2}+C", sqrt(S(9) - exp(S(2)*x))*exp(x)/S(2) + S(9)*asin(exp(x)/S(3))/S(2)),
    ("@int(x) sqrt(e^(2*x) - 9)", sqrt(exp(S(2)*x) + S(-9)),
     r"\sqrt{e^{2x}-9}-3\arctan\left(\frac{\sqrt{e^{2x}-9}}{3}\right)+C", sqrt(exp(S(2)*x) + S(-9)) - S(3)*atan(sqrt(exp(S(2)*x) + S(-9))/S(3))),
    ("@int(x) (x + 5)/(x^2 + x - 2)", (x + S(5))/(x**S(2) + x + S(-2)),
     r"2\ln\left|x-1\right|-\ln\left|x+2\right|+C", S(2)*log(x + S(-1)) - log(x + S(2))),
    ("@int(x) (x^3 + x)/(x - 1)", (x**S(3) + x)/(x + S(-1)),
     r"\frac{x^{3}}{3}+\frac{x^{2}}{2}+2x+2\ln\left|x-1\right|+C", x**S(3)/S(3) + x**S(2)/S(2) + S(2)*x + S(2)*log(x + S(-1))),
    ("@int(x) (x^2 + 2*x - 1)/(2*x^3 + 3*x^2 - 2*x)", (x**S(2) + S(2)*x + S(-1))/(S(2)*x**S(3) + S(3)*x**S(2) - S(2)*x),
     r"\frac{\ln\left|x\right|}{2}+\frac{1}{10}\ln\left|\frac{2x-1}{x+2}\right|+C", log(x)/S(2) + log((S(2)*x + S(-1))/(x + S(2)))/S(10)),
    ("@int(x) (x^4 - 2*x^2 + 4*x + 1)/(x^3 - x^2 - x + 1)", (x**S(4) - S(2)*x**S(2) + S(4)*x + S(1))/(x**S(3) - x**S(2) - x + S(1)),
     r"\frac{x^{2}}{2}+x-\frac{2}{x-1}+\ln\left|\frac{x-1}{x+1}\right|+C", x**S(2)/S(2) + x + log((x + S(-1))/(x + S(1))) - S(2)/(x + S(-1))),
    ("@int(x) (2*x^2 - x + 4)/(x^3 + 4*x)", (S(2)*x**S(2) - x + S(4))/(x**S(3) + S(4)*x),
     r"\frac{\ln\left(x^{2}+4\right)}{2}-\frac{1}{2}\arctan\left(\frac{x}{2}\right)+\ln\left|x\right|+C", log(x) + log(x**S(2) + S(4))/S(2) - atan(x/S(2))/S(2)),
    ("@int(x) (4*x^2 - 3*x + 2)/(4*x^2 - 4*x + 3)", (S(4)*x**S(2) - S(3)*x + S(2))/(S(4)*x**S(2) - S(4)*x + S(3)),
     r"x-\frac{\sqrt{2}\arctan\left(\frac{\sqrt{2}\left(2x-1\right)}{2}\right)}{8}+\frac{\ln\left(4x^{2}-4x+3\right)}{8}+C", x + log(S(4)*x**S(2) - S(4)*x + S(3))/S(8) - sqrt(S(2))*atan(sqrt(S(2))*(S(2)*x + S(-1))/S(2))/S(8)),
    ("@int(x) (x^3 + x^2 + 1)/(x*(x - 1)*(x^2 + 1)^3*(x^2 + x + 1))", (x**S(3) + x**S(2) + S(1))/(x*(x + S(-1))*(x**S(2) + S(1))**S(3)*(x**S(2) + x + S(1))),
     r"\frac{9x^{3}-6x^{2}+11x-4}{16\left(x^{2}+1\right)^{2}}-\frac{\sqrt{3}\arctan\left(\frac{\sqrt{3}\left(2x+1\right)}{3}\right)}{3}+\frac{7\arctan x}{16}-\frac{\ln\left(x^{2}+x+1\right)}{2}+\frac{15\ln\left(x^{2}+1\right)}{16}-\ln\left|x\right|+\frac{\ln\left|x-1\right|}{8}+C", -log(x) + log(x + S(-1))/S(8) + S(15)*log(x**S(2) + S(1))/S(16) - log(x**S(2) + x + S(1))/S(2) + S(7)*atan(x)/S(16) - sqrt(S(3))*atan(sqrt(S(3))*(S(2)*x + S(1))/S(3))/S(3) + (S(9)*x**S(3) - S(6)*x**S(2) + S(11)*x + S(-4))/(S(16)*(x**S(2) + S(1))**S(2))),
    ("@int(x) (-x^3 + 2*x^2 - 3*x + 1)/(x*(x^2 + 1)^2)", (-x**S(3) + S(2)*x**S(2) - S(3)*x + S(1))/(x*(x**S(2) + S(1))**S(2)),
     r"\ln\left|x\right|-\frac{2x+1}{2\left(x^{2}+1\right)}-2\arctan x-\frac{\ln\left(x^{2}+1\right)}{2}+C", -(S(2)*x + S(1))/(S(2)*x**S(2) + S(2)) + log(x) - log(x**S(2) + S(1))/S(2) - S(2)*atan(x)),
    ("@int(x) 1/((x - 1)*(x + 2))", S(1)/((x + S(-1))*(x + S(2))),
     r"\frac{1}{3}\ln\left|\frac{x-1}{x+2}\right|+C", log((x + S(-1))/(x + S(2)))/S(3)),
    ("@int(x) 7/(2*x^2 + 5*x - 12)", S(7)/(S(2)*x**S(2) + S(5)*x + S(-12)),
     r"\frac{7}{11}\ln\left|\frac{2x-3}{x+4}\right|+C", S(7)*log((S(2)*x + S(-3))/(x + S(4)))/S(11)),
    ("@int(x) (x^2 + 3*x - 4)/((2*x - 1)^2*(2*x + 3))", (x**S(2) + S(3)*x + S(-4))/((S(2)*x + S(-1))**S(2)*(S(2)*x + S(3))),
     r"\frac{9}{32\left(2x-1\right)}+\frac{41\ln\left|2x-1\right|}{128}-\frac{25\ln\left|2x+3\right|}{128}+C", S(41)*log(S(2)*x + S(-1))/S(128) - S(25)*log(S(2)*x + S(3))/S(128) + S(9)/(S(64)*x + S(-32))),
    ("@int(x) (x^3 - x^2)/((x - 6)*(5*x + 3)^3)", (x**S(3) - x**S(2))/((x + S(-6))*(S(5)*x + S(3))**S(3)),
     r"\frac{3\left(335x+157\right)}{15125\left(5x+3\right)^{2}}+\frac{20\ln\left|x-6\right|}{3993}+\frac{1493\ln\left|5x+3\right|}{499125}+C", S(20)*log(x + S(-6))/S(3993) + S(1493)*log(S(5)*x + S(3))/S(499125) + (S(1005)*x + S(471))/(S(15125)*(S(5)*x + S(3))**S(2))),
    ("@int(x) 1/(x^4 - x^3)", S(1)/(x**S(4) - x**S(3)),
     r"\frac{2x+1}{2x^{2}}+\ln\left|\frac{x-1}{x}\right|+C", log((x + S(-1))/x) + (S(2)*x + S(1))/(S(2)*x**S(2))),
    ("@int(x) (x^4 + x^3 - x^2 - x + 1)/(x^3 - x)", (x**S(4) + x**S(3) - x**S(2) - x + S(1))/(x**S(3) - x),
     r"\frac{x^{2}}{2}+x-\ln\left|x\right|+\frac{\ln\left|x^{2}-1\right|}{2}+C", x**S(2)/S(2) + x - log(x) + log(x**S(2) + S(-1))/S(2)),
    ("@int(x) (x^2 - 2)/(x*(x^2 + 2))", (x**S(2) + S(-2))/(x*(x**S(2) + S(2))),
     r"\ln\left(x^{2}+2\right)-\ln\left|x\right|+C", -log(x) + log(x**S(2) + S(2))),
    ("@int(x) (x^3 - 4*x^2 + 2)/((x^2 + 1)*(x^2 + 2))", (x**S(3) - S(4)*x**S(2) + S(2))/((x**S(2) + S(1))*(x**S(2) + S(2))),
     r"6\arctan x-5\sqrt{2}\arctan\left(\frac{\sqrt{2}x}{2}\right)-\frac{\ln\left(x^{2}+1\right)}{2}+\ln\left(x^{2}+2\right)+C", -log(x**S(2) + S(1))/S(2) + log(x**S(2) + S(2)) + S(6)*atan(x) - S(5)*sqrt(S(2))*atan(sqrt(S(2))*x/S(2))),
    ("@int(x) (x^4 + x^2 + 1)/((x^2 + 1)*(x^2 + 4)^2)", (x**S(4) + x**S(2) + S(1))/((x**S(2) + S(1))*(x**S(2) + S(4))**S(2)),
     r"\frac{\arctan x}{9}-\frac{13x}{24\left(x^{2}+4\right)}+\frac{25}{144}\arctan\left(\frac{x}{2}\right)+C", -S(13)*x/(S(24)*x**S(2) + S(96)) + S(25)*atan(x/S(2))/S(144) + atan(x)/S(9)),
    ("@int(x) (16*x + 1)/((x + 5)^2*(2*x - 3)*(x^2 + x + 1))", (S(16)*x + S(1))/((x + S(5))**S(2)*(S(2)*x + S(-3))*(x**S(2) + x + S(1))),
     r"\frac{451\sqrt{3}\arctan\left(\frac{\sqrt{3}\left(2x+1\right)}{3}\right)}{8379}-\frac{79}{273\left(x+5\right)}-\frac{481\ln\left(x^{2}+x+1\right)}{5586}+\frac{2731\ln\left|x+5\right|}{24843}+\frac{200\ln\left|2x-3\right|}{3211}+C", S(2731)*log(x + S(5))/S(24843) + S(200)*log(S(2)*x + S(-3))/S(3211) - S(481)*log(x**S(2) + x + S(1))/S(5586) + S(451)*sqrt(S(3))*atan(sqrt(S(3))*(S(2)*x + S(1))/S(3))/S(8379) - S(79)/(S(273)*x + S(1365))),
    ("@int(x) x^4/(x^2 + 9)^3", x**S(4)/(x**S(2) + S(9))**S(3),
     r"\frac{1}{8}\arctan\left(\frac{x}{3}\right)-\frac{5x^{3}+27x}{8\left(x^{2}+9\right)^{2}}+C", atan(x/S(3))/S(8) - (S(5)*x**S(3) + S(27)*x)/(S(8)*(x**S(2) + S(9))**S(2))),
    ("@int(x) 19*x/((x - 1)^3*(4*x^2 + 5*x + 3)^2)", S(19)*x/((x + S(-1))**S(3)*(S(4)*x**S(2) + S(5)*x + S(3))**S(2)),
     r"\frac{19\left(7x-10\right)}{864\left(x-1\right)^{2}}+\frac{19\left(2204x+975\right)}{39744\left(4x^{2}+5x+3\right)}+\frac{114437\sqrt{23}\arctan\left(\frac{\sqrt{23}\left(8x+5\right)}{23}\right)}{1218816}-\frac{209\ln\left(4x^{2}+5x+3\right)}{4608}+\frac{209\ln\left|x-1\right|}{2304}+C", (S(41876)*x + S(18525))/(S(158976)*x**S(2) + S(198720)*x + S(119232)) + S(209)*log(x + S(-1))/S(2304) - S(209)*log(S(4)*x**S(2) + S(5)*x + S(3))/S(4608) + S(114437)*sqrt(S(23))*atan(sqrt(S(23))*(S(8)*x + S(5))/S(23))/S(1218816) + (S(133)*x + S(-190))/(S(864)*(x + S(-1))**S(2))),
    ("@int(x) (x^3 + x^2 + 1)/(x^4 + x^3 + 2*x^2)", (x**S(3) + x**S(2) + S(1))/(x**S(4) + x**S(3) + S(2)*x**S(2)),
     r"\frac{\sqrt{7}\arctan\left(\frac{\sqrt{7}\left(2x+1\right)}{7}\right)}{28}-\frac{1}{2x}+\frac{5\ln\left(x^{2}+x+2\right)}{8}-\frac{\ln\left|x\right|}{4}+C", -log(x)/S(4) + S(5)*log(x**S(2) + x + S(2))/S(8) + sqrt(S(7))*atan(sqrt(S(7))*(S(2)*x + S(1))/S(7))/S(28) - S(1)/(S(2)*x)),
    ("@int(x) 1/(x^6 - x^3)", S(1)/(x**S(6) - x**S(3)),
     r"\frac{1}{2x^{2}}-\frac{\sqrt{3}\arctan\left(\frac{\sqrt{3}\left(2x+1\right)}{3}\right)}{3}-\frac{\ln\left(x^{2}+x+1\right)}{6}+\frac{\ln\left|x-1\right|}{3}+C", log(x + S(-1))/S(3) - log(x**S(2) + x + S(1))/S(6) - sqrt(S(3))*atan(sqrt(S(3))*(S(2)*x + S(1))/S(3))/S(3) + S(1)/(S(2)*x**S(2))),
    ("@int(x) x^2/(x + 1)", x**S(2)/(x + S(1)),
     r"\frac{x^{2}}{2}-x+\ln\left|x+1\right|+C", x**S(2)/S(2) - x + log(x + S(1))),
    ("@int(x) x/(x - 5)", x/(x + S(-5)),
     r"x+5\ln\left|x-5\right|+C", x + S(5)*log(x + S(-5))),
    ("@int(x) (4*x - 1)/((x - 1)*(x + 2))", (S(4)*x + S(-1))/((x + S(-1))*(x + S(2))),
     r"\ln\left|x-1\right|+3\ln\left|x+2\right|+C", log(x + S(-1)) + S(3)*log(x + S(2))),
    ("@int(x) 1/((x + 1)*(x + 2))", S(1)/((x + S(1))*(x + S(2))),
     r"\ln\left|\frac{x+1}{x+2}\right|+C", log((x + S(1))/(x + S(2)))),
    ("@int(x) (6*x - 5)/(2*x + 3)", (S(6)*x + S(-5))/(S(2)*x + S(3)),
     r"3x-7\ln\left|2x+3\right|+C", S(3)*x - S(7)*log(S(2)*x + S(3))),
    ("@int(x) (x^2 + 1)/(x^2 - x)", (x**S(2) + S(1))/(x**S(2) - x),
     r"x-\ln\left|x\right|+2\ln\left|x-1\right|+C", x - log(x) + S(2)*log(x + S(-1))),
    ("@int(x) (x^3 + x^2 - 12*x + 1)/(x^2 + x - 12)", (x**S(3) + x**S(2) - S(12)*x + S(1))/(x**S(2) + x + S(-12)),
     r"\frac{x^{2}}{2}+\frac{1}{7}\ln\left|\frac{x-3}{x+4}\right|+C", x**S(2)/S(2) + log((x + S(-3))/(x + S(4)))/S(7)),
    ("@int(x) (2*x + 3)/(x + 1)^2", (S(2)*x + S(3))/(x + S(1))**S(2),
     r"2\ln\left|x+1\right|-\frac{1}{x+1}+C", S(2)*log(x + S(1)) - S(1)/(x + S(1))),
    ("@int(x) 1/(x*(x + 1)*(2*x + 3))", S(1)/(x*(x + S(1))*(S(2)*x + S(3))),
     r"\frac{\ln\left|x\right|}{3}-\ln\left|x+1\right|+\frac{2\ln\left|2x+3\right|}{3}+C", log(x)/S(3) - log(x + S(1)) + S(2)*log(S(2)*x + S(3))/S(3)),
    ("@int(x) (6*x^2 + 5*x - 3)/(x^3 + 2*x^2 - 3*x)", (S(6)*x**S(2) + S(5)*x + S(-3))/(x**S(3) + S(2)*x**S(2) - S(3)*x),
     r"\ln\left|x\right|+2\ln\left|x-1\right|+3\ln\left|x+3\right|+C", log(x) + S(2)*log(x + S(-1)) + S(3)*log(x + S(3))),
    ("@int(x) x/(x^2 + 4*x + 4)", x/(x**S(2) + S(4)*x + S(4)),
     r"\frac{2}{x+2}+\ln\left|x+2\right|+C", log(x + S(2)) + S(2)/(x + S(2))),
    ("@int(x) 1/((x - 1)^2*(x + 4))", S(1)/((x + S(-1))**S(2)*(x + S(4))),
     r"\frac{1}{25}\ln\left|\frac{x+4}{x-1}\right|-\frac{1}{5\left(x-1\right)}+C", log((x + S(4))/(x + S(-1)))/S(25) - S(1)/(S(5)*x + S(-5))),
    ("@int(x) x^2/((x - 3)*(x + 2)^2)", x**S(2)/((x + S(-3))*(x + S(2))**S(2)),
     r"\frac{4}{5\left(x+2\right)}+\frac{9\ln\left|x-3\right|}{25}+\frac{16\ln\left|x+2\right|}{25}+C", S(9)*log(x + S(-3))/S(25) + S(16)*log(x + S(2))/S(25) + S(4)/(S(5)*x + S(10))),
    ("@int(x) (5*x^2 + 3*x - 2)/(x^3 + 2*x^2)", (S(5)*x**S(2) + S(3)*x + S(-2))/(x**S(3) + S(2)*x**S(2)),
     r"\frac{1}{x}+2\ln\left|x\right|+3\ln\left|x+2\right|+C", S(2)*log(x) + S(3)*log(x + S(2)) + S(1)/x),
    ("@int(x) (-4*x^2 - 2*x + 18)/(x^3 + 4*x^2 + x - 6)", (-S(4)*x**S(2) - S(2)*x + S(18))/(x**S(3) + S(4)*x**S(2) + x + S(-6)),
     r"\ln\left|x-1\right|-2\ln\left|x+2\right|-3\ln\left|x+3\right|+C", log(x + S(-1)) - S(2)*log(x + S(2)) - S(3)*log(x + S(3))),
    ("@int(x) (x^2 + 2*x)/(x^3 + 3*x^2 + 4)", (x**S(2) + S(2)*x)/(x**S(3) + S(3)*x**S(2) + S(4)),
     r"\frac{\ln\left|x^{3}+3x^{2}+4\right|}{3}+C", log(x**S(3) + S(3)*x**S(2) + S(4))/S(3)),
    ("@int(x) 1/(x^2*(x - 1)^2)", S(1)/(x**S(2)*(x + S(-1))**S(2)),
     r"2\ln\left|\frac{x}{x-1}\right|-\frac{1}{x}-\frac{1}{x-1}+C", S(2)*log(x/(x + S(-1))) - S(1)/(x + S(-1)) - S(1)/x),
    ("@int(x) x^2/(x + 1)^3", x**S(2)/(x + S(1))**S(3),
     r"\frac{4x+3}{2\left(x+1\right)^{2}}+\ln\left|x+1\right|+C", log(x + S(1)) + (S(4)*x + S(3))/(S(2)*(x + S(1))**S(2))),
    ("@int(x) 1/(x^4 - x^2)", S(1)/(x**S(4) - x**S(2)),
     r"\frac{1}{x}+\frac{1}{2}\ln\left|\frac{x-1}{x+1}\right|+C", log((x + S(-1))/(x + S(1)))/S(2) + S(1)/x),
    ("@int(x) (2*x^3 - x)/(x^4 - x^2 + 1)", (S(2)*x**S(3) - x)/(x**S(4) - x**S(2) + S(1)),
     r"\frac{\ln\left(x^{4}-x^{2}+1\right)}{2}+C", log(x**S(4) - x**S(2) + S(1))/S(2)),
    ("@int(x) x^3/(x^2 + 1)", x**S(3)/(x**S(2) + S(1)),
     r"\frac{x^{2}-\ln\left(x^{2}+1\right)}{2}+C", x**S(2)/S(2) - log(x**S(2) + S(1))/S(2)),
    ("@int(x) (x - 1)/(x^2 + 2*x + 2)", (x + S(-1))/(x**S(2) + S(2)*x + S(2)),
     r"\frac{\ln\left(x^{2}+2x+2\right)}{2}-2\arctan\left(x+1\right)+C", log(x**S(2) + S(2)*x + S(2))/S(2) - S(2)*atan(x + S(1))),
    ("@int(x) x/(x^2 + x + 1)", x/(x**S(2) + x + S(1)),
     r"\frac{\ln\left(x^{2}+x+1\right)}{2}-\frac{\sqrt{3}\arctan\left(\frac{\sqrt{3}\left(2x+1\right)}{3}\right)}{3}+C", log(x**S(2) + x + S(1))/S(2) - sqrt(S(3))*atan(sqrt(S(3))*(S(2)*x + S(1))/S(3))/S(3)),
    ("@int(x) (4*x^2 + 5*x + 7)/(4*x^2 + 4*x + 5)", (S(4)*x**S(2) + S(5)*x + S(7))/(S(4)*x**S(2) + S(4)*x + S(5)),
     r"x+\frac{3}{8}\arctan\left(x+\frac{1}{2}\right)+\frac{\ln\left(4x^{2}+4x+5\right)}{8}+C", x + log(S(4)*x**S(2) + S(4)*x + S(5))/S(8) + S(3)*atan(x + S(1)/2)/S(8)),
    ("@int(x) (3*x^2 - 4*x + 5)/((x - 1)*(x^2 + 1))", (S(3)*x**S(2) - S(4)*x + S(5))/((x + S(-1))*(x**S(2) + S(1))),
     r"\frac{\ln\left(x^{2}+1\right)}{2}-3\arctan x+2\ln\left|x-1\right|+C", S(2)*log(x + S(-1)) + log(x**S(2) + S(1))/S(2) - S(3)*atan(x)),
    ("@int(x) (2*x + 3)/(x^3 + 3*x)", (S(2)*x + S(3))/(x**S(3) + S(3)*x),
     r"\frac{2\sqrt{3}\arctan\left(\frac{\sqrt{3}x}{3}\right)}{3}-\frac{\ln\left(x^{2}+3\right)}{2}+\ln\left|x\right|+C", log(x) - log(x**S(2) + S(3))/S(2) + S(2)*sqrt(S(3))*atan(sqrt(S(3))*x/S(3))/S(3)),
    ("@int(x) 1/(x^3 - 1)", S(1)/(x**S(3) + S(-1)),
     r"\frac{\ln\left|x-1\right|}{3}-\frac{\sqrt{3}\arctan\left(\frac{\sqrt{3}\left(2x+1\right)}{3}\right)}{3}-\frac{\ln\left(x^{2}+x+1\right)}{6}+C", log(x + S(-1))/S(3) - log(x**S(2) + x + S(1))/S(6) - sqrt(S(3))*atan(sqrt(S(3))*(S(2)*x + S(1))/S(3))/S(3)),
    ("@int(x) x^3/(x^3 + 1)", x**S(3)/(x**S(3) + S(1)),
     r"x-\frac{\sqrt{3}\arctan\left(\frac{\sqrt{3}\left(2x-1\right)}{3}\right)}{3}+\frac{\ln\left(x^{2}-x+1\right)}{6}-\frac{\ln\left|x+1\right|}{3}+C", x - log(x + S(1))/S(3) + log(x**S(2) - x + S(1))/S(6) - sqrt(S(3))*atan(sqrt(S(3))*(S(2)*x + S(-1))/S(3))/S(3)),
    ("@int(x) (x^2 - 2*x - 1)/((x - 1)^2*(x^2 + 1))", (x**S(2) - S(2)*x + S(-1))/((x + S(-1))**S(2)*(x**S(2) + S(1))),
     r"\frac{1}{x-1}+\arctan x-\frac{\ln\left(x^{2}+1\right)}{2}+\ln\left|x-1\right|+C", log(x + S(-1)) - log(x**S(2) + S(1))/S(2) + atan(x) + S(1)/(x + S(-1))),
    ("@int(x) x^4/(x^4 - 1)", x**S(4)/(x**S(4) + S(-1)),
     r"x-\frac{\arctan x}{2}+\frac{1}{4}\ln\left|\frac{x-1}{x+1}\right|+C", x + log((x + S(-1))/(x + S(1)))/S(4) - atan(x)/S(2)),
    ("@int(x) (3*x^3 - x^2 + 6*x - 4)/((x^2 + 1)*(x^2 + 2))", (S(3)*x**S(3) - x**S(2) + S(6)*x + S(-4))/((x**S(2) + S(1))*(x**S(2) + S(2))),
     r"\sqrt{2}\arctan\left(\frac{\sqrt{2}x}{2}\right)-3\arctan x+\frac{3\ln\left(x^{2}+1\right)}{2}+C", S(3)*log(x**S(2) + S(1))/S(2) - S(3)*atan(x) + sqrt(S(2))*atan(sqrt(S(2))*x/S(2))),
    ("@int(x) (x^3 - 2*x^2 + x + 1)/(x^4 + 5*x^2 + 4)", (x**S(3) - S(2)*x**S(2) + x + S(1))/(x**S(4) + S(5)*x**S(2) + S(4)),
     r"\arctan x-\frac{3}{2}\arctan\left(\frac{x}{2}\right)+\frac{\ln\left(x^{2}+4\right)}{2}+C", log(x**S(2) + S(4))/S(2) - S(3)*atan(x/S(2))/S(2) + atan(x)),
    ("@int(x) (x - 3)/(x^2 + 2*x + 4)^2", (x + S(-3))/(x**S(2) + S(2)*x + S(4))**S(2),
     r"-\frac{4x+7}{6\left(x^{2}+2x+4\right)}-\frac{2\sqrt{3}\arctan\left(\frac{\sqrt{3}\left(x+1\right)}{3}\right)}{9}+C", -(S(4)*x + S(7))/(S(6)*x**S(2) + S(12)*x + S(24)) - S(2)*sqrt(S(3))*atan(sqrt(S(3))*(x + S(1))/S(3))/S(9)),
    ("@int(x) (x^4 + 1)/(x*(x^2 + 1)^2)", (x**S(4) + S(1))/(x*(x**S(2) + S(1))**S(2)),
     r"\frac{1}{x^{2}+1}+\ln\left|x\right|+C", log(x) + S(1)/(x**S(2) + S(1))),
    ("@int(x) (2*sin(x) - 3)*cos(x)/(sin(x)^2 - 3*sin(x) + 2)", (S(2)*sin(x) + S(-3))*cos(x)/(sin(x)**S(2) - S(3)*sin(x) + S(2)),
     r"\ln\left|\sin^{2} x-3\sin x+2\right|+C", log(sin(x)**S(2) - S(3)*sin(x) + S(2))),
    ("@int(x) sin(x)*cos(x)^2/(cos(x)^2 + 5)", sin(x)*cos(x)**S(2)/(cos(x)**S(2) + S(5)),
     r"\sqrt{5}\arctan\left(\frac{\sqrt{5}\cos x}{5}\right)-\cos x+C", -cos(x) + sqrt(S(5))*atan(sqrt(S(5))*cos(x)/S(5))),
    ("@int(x) 1/(x^2 + 2*x - 3)", S(1)/(x**S(2) + S(2)*x + S(-3)),
     r"\frac{1}{4}\ln\left|\frac{x-1}{x+3}\right|+C", log((x + S(-1))/(x + S(3)))/S(4)),
    ("@int(x) 1/(x^2 - 2*x)", S(1)/(x**S(2) - S(2)*x),
     r"\frac{1}{2}\ln\left|\frac{x-2}{x}\right|+C", log((x + S(-2))/x)/S(2)),
    ("@int(x) (2*x + 1)/(4*x^2 + 12*x - 7)", (S(2)*x + S(1))/(S(4)*x**S(2) + S(12)*x + S(-7)),
     r"\frac{\ln\left|2x-1\right|+3\ln\left|2x+7\right|}{8}+C", log(S(2)*x + S(-1))/S(8) + S(3)*log(S(2)*x + S(7))/S(8)),
    ("@int(x) x/(x^2 + x - 1)", x/(x**S(2) + x + S(-1)),
     r"\frac{\ln\left|x^{2}+x-1\right|}{2}-\frac{\sqrt{5}}{10}\ln\left|\frac{2x+1-\sqrt{5}}{2x+1+\sqrt{5}}\right|+C", -sqrt(S(5))*log((S(2)*x - sqrt(S(5)) + S(1))/(S(2)*x + S(1) + sqrt(S(5))))/S(10) + log(x**S(2) + x + S(-1))/S(2)),
    ("@int(x) (4*x^3 - 27*x^2 + 5*x - 32)/(30*x^5 - 13*x^4 + 50*x^3 - 286*x^2 - 299*x - 70)", (S(4)*x**S(3) - S(27)*x**S(2) + S(5)*x + S(-32))/(S(30)*x**S(5) - S(13)*x**S(4) + S(50)*x**S(3) - S(286)*x**S(2) - S(299)*x + S(-70)),
     r"\frac{3988\sqrt{19}\arctan\left(\frac{\sqrt{19}\left(2x+1\right)}{19}\right)}{260015}+\frac{11049\ln\left(x^{2}+x+5\right)}{260015}-\frac{334\ln\left|2x+1\right|}{323}-\frac{3146\ln\left|3x-7\right|}{80155}+\frac{4822\ln\left|5x+2\right|}{4879}+C", -S(334)*log(S(2)*x + S(1))/S(323) - S(3146)*log(S(3)*x + S(-7))/S(80155) + S(4822)*log(S(5)*x + S(2))/S(4879) + S(11049)*log(x**S(2) + x + S(5))/S(260015) + S(3988)*sqrt(S(19))*atan(sqrt(S(19))*(S(2)*x + S(1))/S(19))/S(260015)),
    ("@int(x) (12*x^5 - 7*x^3 - 13*x^2 + 8)/(100*x^6 - 80*x^5 + 116*x^4 - 80*x^3 + 41*x^2 - 20*x + 4)", (S(12)*x**S(5) - S(7)*x**S(3) - S(13)*x**S(2) + S(8))/(S(100)*x**S(6) - S(80)*x**S(5) + S(116)*x**S(4) - S(80)*x**S(3) + S(41)*x**S(2) - S(20)*x + S(4)),
     r"\frac{503\sqrt{2}\arctan\left(\sqrt{2}x\right)}{15972}-\frac{502x+313}{1452\left(2x^{2}+1\right)}-\frac{5828}{9075\left(5x-2\right)}+\frac{2843\ln\left(2x^{2}+1\right)}{7986}-\frac{59096\ln\left|5x-2\right|}{99825}+C", -(S(502)*x + S(313))/(S(2904)*x**S(2) + S(1452)) - S(59096)*log(S(5)*x + S(-2))/S(99825) + S(2843)*log(S(2)*x**S(2) + S(1))/S(7986) + S(503)*sqrt(S(2))*atan(sqrt(S(2))*x)/S(15972) - S(5828)/(S(45375)*x + S(-18150))),
    ("@int(x) sqrt(x + 4)/x", sqrt(x + S(4))/x,
     r"2\sqrt{x+4}-2\ln\left(\sqrt{x+4}+2\right)+2\ln\left|\sqrt{x+4}-2\right|+C", S(2)*sqrt(x + S(4)) + S(2)*log(sqrt(x + S(4)) + S(-2)) - S(2)*log(sqrt(x + S(4)) + S(2))),
    ("@int(x) 1/(3*sin(x) - 4*cos(x))", S(1)/(S(3)*sin(x) - S(4)*cos(x)),
     r"\frac{1}{5}\ln\left|\frac{2\tan\left(\frac{x}{2}\right)-1}{\tan\left(\frac{x}{2}\right)+2}\right|+C", log((S(2)*tan(x/S(2)) + S(-1))/(tan(x/S(2)) + S(2)))/S(5)),
    ("@int(x) 1/(sqrt(x) + 1)", S(1)/(sqrt(x) + S(1)),
     r"2\sqrt{x}-2\ln\left(\sqrt{x}+1\right)+C", S(2)*sqrt(x) - S(2)*log(sqrt(x) + S(1))),
    ("@int(x) 1/(1 + x^(-1/3))", S(1)/(S(1) + x**(S(-1)/3)),
     r"x+3x^{\frac{1}{3}}-\frac{3x^{\frac{2}{3}}}{2}-3\ln\left|x^{\frac{1}{3}}+1\right|+C", -S(3)*x**(S(2)/3)/S(2) + S(3)*x**(S(1)/3) + x - S(3)*log(x**(S(1)/3) + S(1))),
    ("@int(x) sqrt(x)/(x + 1)", sqrt(x)/(x + S(1)),
     r"2\sqrt{x}-2\arctan\left(\sqrt{x}\right)+C", S(2)*sqrt(x) - S(2)*atan(sqrt(x))),
    ("@int(x) 1/(x*sqrt(x + 1))", S(1)/(x*sqrt(x + S(1))),
     r"\ln\left|\sqrt{x+1}-1\right|-\ln\left(\sqrt{x+1}+1\right)+C", log(sqrt(x + S(1)) + S(-1)) - log(sqrt(x + S(1)) + S(1))),
    ("@int(x) 1/(-x^(1/3) + x)", S(1)/(-x**(S(1)/3) + x),
     r"\frac{3}{2}\ln\left|x^{\frac{2}{3}}-1\right|+C", S(3)*log(x**(S(2)/3) + S(-1))/S(2)),
    ("@int(x) 1/(x - sqrt(x + 2))", S(1)/(x - sqrt(x + S(2))),
     r"\frac{2\ln\left(\sqrt{x+2}+1\right)+4\ln\left|\sqrt{x+2}-2\right|}{3}+C", S(4)*log(sqrt(x + S(2)) + S(-2))/S(3) + S(2)*log(sqrt(x + S(2)) + S(1))/S(3)),
    ("@int(x) x^2/sqrt(x - 1)", x**S(2)/sqrt(x + S(-1)),
     r"2\sqrt{x-1}+\frac{4\left(x-1\right)^{\frac{3}{2}}}{3}+\frac{2\left(x-1\right)^{\frac{5}{2}}}{5}+C", S(2)*(x + S(-1))**(S(5)/2)/S(5) + S(4)*(x + S(-1))**(S(3)/2)/S(3) + S(2)*sqrt(x + S(-1))),
    ("@int(x) sqrt(x - 1)/(x + 1)", sqrt(x + S(-1))/(x + S(1)),
     r"2\sqrt{x-1}-2\sqrt{2}\arctan\left(\frac{\sqrt{2}\sqrt{x-1}}{2}\right)+C", S(2)*sqrt(x + S(-1)) - S(2)*sqrt(S(2))*atan(sqrt(S(2))*sqrt(x + S(-1))/S(2))),
    ("@int(x) 1/sqrt(sqrt(x) + 1)", S(1)/sqrt(sqrt(x) + S(1)),
     r"\frac{4\left(\sqrt{x}+1\right)^{\frac{3}{2}}}{3}-4\sqrt{\sqrt{x}+1}+C", S(4)*(sqrt(x) + S(1))**(S(3)/2)/S(3) - S(4)*sqrt(sqrt(x) + S(1))),
    ("@int(x) sqrt(x)/(x^2 + x)", sqrt(x)/(x**S(2) + x),
     r"2\arctan\left(\sqrt{x}\right)+C", S(2)*atan(sqrt(x))),
    ("@int(x) (sqrt(x) + 1)/(sqrt(x) - 1)", (sqrt(x) + S(1))/(sqrt(x) + S(-1)),
     r"x+4\sqrt{x}+4\ln\left|\sqrt{x}-1\right|+C", S(4)*sqrt(x) + x + S(4)*log(sqrt(x) + S(-1))),
    ("@int(x) (1 + x^(-1/3))/(-1 + x^(-1/3))", (S(1) + x**(S(-1)/3))/(S(-1) + x**(S(-1)/3)),
     r"-x-6x^{\frac{1}{3}}-3x^{\frac{2}{3}}-6\ln\left|x^{\frac{1}{3}}-1\right|+C", -S(3)*x**(S(2)/3) - S(6)*x**(S(1)/3) - x - S(6)*log(x**(S(1)/3) + S(-1))),
    ("@int(x) x^3/(x^2 + 1)^(1/3)", x**S(3)/(x**S(2) + S(1))**(S(1)/3),
     r"\frac{3\left(x^{2}+1\right)^{\frac{5}{3}}}{10}-\frac{3\left(x^{2}+1\right)^{\frac{2}{3}}}{4}+C", S(3)*(x**S(2) + S(1))**(S(5)/3)/S(10) - S(3)*(x**S(2) + S(1))**(S(2)/3)/S(4)),
    ("@int(x) 1/(sqrt(x) + x^(-1/4))", S(1)/(sqrt(x) + x**(S(-1)/4)),
     r"2\sqrt{x}-\frac{4\sqrt{3}\arctan\left(\frac{\sqrt{3}\left(2\sqrt[4]{x}-1\right)}{3}\right)}{3}-\frac{2\ln\left(\sqrt{x}-\sqrt[4]{x}+1\right)}{3}+\frac{4\ln\left|\sqrt[4]{x}+1\right|}{3}+C", S(2)*sqrt(x) + S(4)*log(x**(S(1)/4) + S(1))/S(3) - S(2)*log(-x**(S(1)/4) + sqrt(x) + S(1))/S(3) - S(4)*sqrt(S(3))*atan(sqrt(S(3))*(S(2)*x**(S(1)/4) + S(-1))/S(3))/S(3)),
    ("@int(x) 1/(x^(-1/3) + x^(-1/4))", S(1)/(x**(S(-1)/3) + x**(S(-1)/4)),
     r"12\sqrt[12]{x}-x-6\sqrt[6]{x}+4\sqrt[4]{x}-3x^{\frac{1}{3}}+\frac{12x^{\frac{5}{12}}}{5}-2\sqrt{x}+\frac{12x^{\frac{7}{12}}}{7}-\frac{3x^{\frac{2}{3}}}{2}+\frac{4x^{\frac{3}{4}}}{3}-\frac{6x^{\frac{5}{6}}}{5}+\frac{12x^{\frac{11}{12}}}{11}+\frac{12x^{\frac{13}{12}}}{13}-\frac{6x^{\frac{7}{6}}}{7}+\frac{4x^{\frac{5}{4}}}{5}-12\ln\left|\sqrt[12]{x}+1\right|+C", S(12)*x**(S(13)/12)/S(13) + S(12)*x**(S(11)/12)/S(11) + S(12)*x**(S(7)/12)/S(7) + S(12)*x**(S(5)/12)/S(5) + S(12)*x**(S(1)/12) - S(6)*x**(S(7)/6)/S(7) - S(6)*x**(S(5)/6)/S(5) - S(6)*x**(S(1)/6) + S(4)*x**(S(5)/4)/S(5) + S(4)*x**(S(3)/4)/S(3) + S(4)*x**(S(1)/4) - S(3)*x**(S(2)/3)/S(2) - S(3)*x**(S(1)/3) - S(2)*sqrt(x) - x - S(12)*log(x**(S(1)/12) + S(1))),
    ("@int(x) sqrt((1 - x)/x)", sqrt((S(1) - x)/x),
     r"\sqrt{x-x^{2}}+\arcsin\left(\sqrt{x}\right)+C", sqrt(-x**S(2) + x) + asin(sqrt(x))),
    ("@int(x) cos(x)/(sin(x)^2 + sin(x))", cos(x)/(sin(x)**S(2) + sin(x)),
     r"\ln\left|\frac{\sin x}{\sin x+1}\right|+C", log(sin(x)/(sin(x) + S(1)))),
    ("@int(x) e^(2*x)/(e^(2*x) + 3*e^(x) + 2)", exp(S(2)*x)/(exp(S(2)*x) + S(3)*exp(x) + S(2)),
     r"2\ln\left(e^{x}+2\right)-\ln\left(e^{x}+1\right)+C", -log(exp(x) + S(1)) + S(2)*log(exp(x) + S(2))),
    ("@int(x) 1/sqrt(e^(x) + 1)", S(1)/sqrt(exp(x) + S(1)),
     r"\ln\left|\sqrt{e^{x}+1}-1\right|-\ln\left(\sqrt{e^{x}+1}+1\right)+C", log(sqrt(exp(x) + S(1)) + S(-1)) - log(sqrt(exp(x) + S(1)) + S(1))),
    ("@int(x) sqrt(1 - e^(x))", sqrt(S(1) - exp(x)),
     r"2\sqrt{1-e^{x}}-\ln\left(\sqrt{1-e^{x}}+1\right)+\ln\left|\sqrt{1-e^{x}}-1\right|+C", S(2)*sqrt(S(1) - exp(x)) + log(sqrt(S(1) - exp(x)) + S(-1)) - log(sqrt(S(1) - exp(x)) + S(1))),
    ("@int(x) 1/(3 - 5*sin(x))", S(1)/(S(3) - S(5)*sin(x)),
     r"\frac{1}{4}\ln\left|\frac{\tan\left(\frac{x}{2}\right)-3}{3\tan\left(\frac{x}{2}\right)-1}\right|+C", log((tan(x/S(2)) + S(-3))/(S(3)*tan(x/S(2)) + S(-1)))/S(4)),
    ("@int(x) 1/(sin(x) + cos(x))", S(1)/(sin(x) + cos(x)),
     r"\frac{\sqrt{2}}{2}\ln\left|\tan\left(\frac{x}{2}+\frac{\pi}{8}\right)\right|+C", sqrt(S(2))*log(tan(x/S(2) + pi/S(8)))/S(2)),
    ("@int(x) 1/(sin(x) - cos(x) + 1)", S(1)/(sin(x) - cos(x) + S(1)),
     r"\ln\left|\frac{\tan\left(\frac{x}{2}\right)}{\tan\left(\frac{x}{2}\right)+1}\right|+C", log(tan(x/S(2))/(tan(x/S(2)) + S(1)))),
    ("@int(x) 1/(3*sin(x) + 4*cos(x))", S(1)/(S(3)*sin(x) + S(4)*cos(x)),
     r"\frac{1}{5}\ln\left|\frac{2\tan\left(\frac{x}{2}\right)+1}{\tan\left(\frac{x}{2}\right)-2}\right|+C", log((S(2)*tan(x/S(2)) + S(1))/(tan(x/S(2)) + S(-2)))/S(5)),
    ("@int(x) 1/(sin(x) + tan(x))", S(1)/(sin(x) + tan(x)),
     r"\frac{1}{2}\ln\left|\tan\left(\frac{x}{2}\right)\right|-\frac{1}{2\left(\cos x+1\right)}+C", log(tan(x/S(2)))/S(2) - S(1)/(S(2)*cos(x) + S(2))),
    ("@int(x) 1/(2*sin(x) + sin(2*x))", S(1)/(S(2)*sin(x) + sin(S(2)*x)),
     r"\frac{1}{4\left(\cos x+1\right)}+\frac{1}{4}\ln\left|\tan\left(\frac{x}{2}\right)\right|+C", log(tan(x/S(2)))/S(4) + S(1)/(S(4)*cos(x) + S(4))),
    ("@int(x) sec(x)/(sin(x) + 1)", S(1)/((sin(x) + S(1))*cos(x)),
     r"\frac{1}{2}\ln\left|\frac{1}{\cos x}+\tan x\right|-\frac{1}{2\left(\sin x+1\right)}+C", log(tan(x) + S(1)/cos(x))/S(2) - S(1)/(S(2)*sin(x) + S(2))),
    ("@int(x) x/(x^2 - 1)", x/(x**S(2) + S(-1)),
     r"\frac{\ln\left|x^{2}-1\right|}{2}+C", log(x**S(2) + S(-1))/S(2)),
    ("@int(x) sqrt(x)*(sqrt(x) + 1)", sqrt(x)*(sqrt(x) + S(1)),
     r"\frac{x^{2}}{2}+\frac{2x^{\frac{3}{2}}}{3}+C", S(2)*x**(S(3)/2)/S(3) + x**S(2)/S(2)),
    ("@int(x) 1/(1 - cos(x))", S(1)/(S(1) - cos(x)),
     r"-\frac{1}{\tan\left(\frac{x}{2}\right)}+C", -S(1)/tan(x/S(2))),
    ("@int(x) (x^5 + 1)/(x^3 - 3*x^2 - 10*x)", (x**S(5) + S(1))/(x**S(3) - S(3)*x**S(2) - S(10)*x),
     r"\frac{x^{3}}{3}+\frac{3x^{2}}{2}+19x-\frac{\ln\left|x\right|}{10}+\frac{3126\ln\left|x-5\right|}{35}-\frac{31\ln\left|x+2\right|}{14}+C", x**S(3)/S(3) + S(3)*x**S(2)/S(2) + S(19)*x - log(x)/S(10) + S(3126)*log(x + S(-5))/S(35) - S(31)*log(x + S(2))/S(14)),
    ("@int(x) 1/(x*sqrt(ln(x)))", S(1)/(x*sqrt(log(x))),
     r"2\sqrt{\ln x}+C", S(2)*sqrt(log(x))),
    ("@int(x) (2*x + 5)/(x - 3)", (S(2)*x + S(5))/(x + S(-3)),
     r"2x+11\ln\left|x-3\right|+C", S(2)*x + S(11)*log(x + S(-3))),
    ("@int(x) e^(x + e^(x))", exp(x + exp(x)),
     r"e^{e^{x}}+C", exp(exp(x))),
    ("@int(x) (sin(x) - cos(x))/(sin(x) + cos(x))", (sin(x) - cos(x))/(sin(x) + cos(x)),
     r"-\ln\left|\sin x+\cos x\right|+C", -log(sin(x) + cos(x))),
    ("@int(x) x^3*ln(x)", x**S(3)*log(x),
     r"\frac{x^{4}\ln x}{4}-\frac{x^{4}}{16}+C", x**S(4)*log(x)/S(4) - x**S(4)/S(16)),
    ("@int(x) sqrt(x - 2)/(x + 2)", sqrt(x + S(-2))/(x + S(2)),
     r"2\sqrt{x-2}-4\arctan\left(\frac{\sqrt{x-2}}{2}\right)+C", S(2)*sqrt(x + S(-2)) - S(4)*atan(sqrt(x + S(-2))/S(2))),
    ("@int(x) ln(x^2 + 1)", log(x**S(2) + S(1)),
     r"x\ln\left(x^{2}+1\right)-2x+2\arctan x+C", x*log(x**S(2) + S(1)) - S(2)*x + S(2)*atan(x)),
    ("@int(x) sqrt(ln(x) + 1)/(x*ln(x))", sqrt(log(x) + S(1))/(x*log(x)),
     r"2\sqrt{\ln x+1}-\ln\left(\sqrt{\ln x+1}+1\right)+\ln\left|\sqrt{\ln x+1}-1\right|+C", S(2)*sqrt(log(x) + S(1)) + log(sqrt(log(x) + S(1)) + S(-1)) - log(sqrt(log(x) + S(1)) + S(1))),
    ("@int(x) (sqrt(x) + 1)^8", (sqrt(x) + S(1))**S(8),
     r"\frac{\left(\sqrt{x}+1\right)^{10}}{5}-\frac{2\left(\sqrt{x}+1\right)^{9}}{9}+C", (sqrt(x) + S(1))**S(10)/S(5) - S(2)*(sqrt(x) + S(1))**S(9)/S(9)),
    ("@int(x) tan(x)^3*sec(x)^4", tan(x)**S(3)/cos(x)**S(4),
     r"\frac{\tan^{4} x}{4}+\frac{\tan^{6} x}{6}+C", tan(x)**S(6)/S(6) + tan(x)**S(4)/S(4)),
    ("@int(x) x/(x^2 - 2*x + 2)", x/(x**S(2) - S(2)*x + S(2)),
     r"\arctan\left(x-1\right)+\frac{\ln\left(x^{2}-2x+2\right)}{2}+C", log(x**S(2) - S(2)*x + S(2))/S(2) + atan(x + S(-1))),
    ("@int(x) x*arcsin(x)", x*asin(x),
     r"\frac{\left(2x^{2}-1\right)\arcsin x+x\sqrt{1-x^{2}}}{4}+C", x*sqrt(S(1) - x**S(2))/S(4) + (S(2)*x**S(2) + S(-1))*asin(x)/S(4)),
    ("@int(x) sqrt(9 - x^2)/x", sqrt(S(9) - x**S(2))/x,
     r"\sqrt{9-x^{2}}-\frac{3\ln\left(\sqrt{9-x^{2}}+3\right)}{2}+\frac{3\ln\left|\sqrt{9-x^{2}}-3\right|}{2}+C", sqrt(S(9) - x**S(2)) + S(3)*log(sqrt(S(9) - x**S(2)) + S(-3))/S(2) - S(3)*log(sqrt(S(9) - x**S(2)) + S(3))/S(2)),
    ("@int(x) x/(x^2 + 3*x + 2)", x/(x**S(2) + S(3)*x + S(2)),
     r"2\ln\left|x+2\right|-\ln\left|x+1\right|+C", -log(x + S(1)) + S(2)*log(x + S(2))),
    ("@int(x) x^2*cosh(x)", x**S(2)*cosh(x),
     r"x^{2}\sinh x-2x\cosh x+2\sinh x+C", x**S(2)*sinh(x) - S(2)*x*cosh(x) + S(2)*sinh(x)),
    ("@int(x) (x^3 + x + 1)/(x^4 + 2*x^2 + 4*x)", (x**S(3) + x + S(1))/(x**S(4) + S(2)*x**S(2) + S(4)*x),
     r"\frac{\ln\left|x^{4}+2x^{2}+4x\right|}{4}+C", log(x**S(4) + S(2)*x**S(2) + S(4)*x)/S(4)),
    ("@int(x) cos(x)/(sin(x)^2 + 1)", cos(x)/(sin(x)**S(2) + S(1)),
     r"\arctan\left(\sin x\right)+C", atan(sin(x))),
    ("@int(x) cos(sqrt(x))", cos(sqrt(x)),
     r"2\sqrt{x}\sin\left(\sqrt{x}\right)+2\cos\left(\sqrt{x}\right)+C", S(2)*sqrt(x)*sin(sqrt(x)) + S(2)*cos(sqrt(x))),
    ("@int(x) sin(π*x)", sin(pi*x),
     r"-\frac{\cos\left(\pi x\right)}{\pi}+C", -cos(pi*x)/pi),
    ("@int(x) e^(2*x)/(e^(x) + 1)", exp(S(2)*x)/(exp(x) + S(1)),
     r"e^{x}-\ln\left(e^{x}+1\right)+C", exp(x) - log(exp(x) + S(1))),
    ("@int(x) e^(3*x)*cos(5*x)", exp(S(3)*x)*cos(S(5)*x),
     r"\frac{e^{3x}\left(5\sin 5x+3\cos 5x\right)}{34}+C", (S(5)*sin(S(5)*x) + S(3)*cos(S(5)*x))*exp(S(3)*x)/S(34)),
    ("@int(x) cos(3*x)*cos(5*x)", cos(S(3)*x)*cos(S(5)*x),
     r"\frac{\sin 2x}{4}+\frac{\sin 8x}{16}+C", sin(S(2)*x)/S(4) + sin(S(8)*x)/S(16)),
    ("@int(x) 1/(x^3 + x^2 + x + 1)", S(1)/(x**S(3) + x**S(2) + x + S(1)),
     r"\frac{\arctan x}{2}-\frac{\ln\left(x^{2}+1\right)}{4}+\frac{\ln\left|x+1\right|}{2}+C", log(x + S(1))/S(2) - log(x**S(2) + S(1))/S(4) + atan(x)/S(2)),
    ("@int(x) x^2*ln(x + 1)", x**S(2)*log(x + S(1)),
     r"\frac{\left(x^{3}+1\right)\ln\left(x+1\right)}{3}-\frac{x^{3}}{9}+\frac{x^{2}}{6}-\frac{x}{3}+C", -x**S(3)/S(9) + x**S(2)/S(6) - x/S(3) + (x**S(3) + S(1))*log(x + S(1))/S(3)),
    ("@int(x) x^5*e^(-x^3)", x**S(5)*exp(-x**S(3)),
     r"-\frac{\left(x^{3}+1\right)e^{-x^{3}}}{3}+C", -(x**S(3) + S(1))*exp(-x**S(3))/S(3)),
    ("@int(x) tan(4*x)^2", tan(S(4)*x)**S(2),
     r"\frac{\tan 4x}{4}-x+C", -x + tan(S(4)*x)/S(4)),
    ("@int(x) 1/sqrt(9*x^2 + 12*x - 5)", S(1)/sqrt(S(9)*x**S(2) + S(12)*x + S(-5)),
     r"\frac{\ln\left|3x+\sqrt{9x^{2}+12x-5}+2\right|}{3}+C", log(S(3)*x + sqrt(S(9)*x**S(2) + S(12)*x + S(-5)) + S(2))/S(3)),
    ("@int(x) x^2*arctan(x)", x**S(2)*atan(x),
     r"\frac{x^{3}\arctan x}{3}-\frac{x^{2}}{6}+\frac{\ln\left(x^{2}+1\right)}{6}+C", x**S(3)*atan(x)/S(3) - x**S(2)/S(6) + log(x**S(2) + S(1))/S(6)),
    ("@int(x) (1 - sqrt(x))/x^(1/3)", (S(1) - sqrt(x))/x**(S(1)/3),
     r"\frac{3x^{\frac{2}{3}}}{2}-\frac{6x^{\frac{7}{6}}}{7}+C", -S(6)*x**(S(7)/6)/S(7) + S(3)*x**(S(2)/3)/S(2)),
    ("@int(x) 1/(e^(x) - e^(-x))", S(1)/(exp(x) - exp(-x)),
     r"\frac{\ln\left|e^{x}-1\right|-\ln\left(e^{x}+1\right)}{2}+C", log(exp(x) + S(-1))/S(2) - log(exp(x) + S(1))/S(2)),
    ("@int(x) x/(x^4 + 2*x^2 + 10)", x/(x**S(4) + S(2)*x**S(2) + S(10)),
     r"\frac{1}{6}\arctan\left(\frac{x^{2}+1}{3}\right)+C", atan(x**S(2)/S(3) + S(1)/3)/S(6)),
    ("@int(x) 1/(x + x^(-1/3))", S(1)/(x + x**(S(-1)/3)),
     r"\frac{3}{4}\ln\left(x^{\frac{4}{3}}+1\right)+C", S(3)*log(x**(S(4)/3) + S(1))/S(4)),
    ("@int(x) sin(x)^2*cos(x)^4", sin(x)**S(2)*cos(x)**S(4),
     r"\frac{x}{16}+\frac{\sin^{3} 2x}{48}-\frac{\sin 4x}{64}+C", x/S(16) + sin(S(2)*x)**S(3)/S(48) - sin(S(4)*x)/S(64)),
    ("@int(x) 1/sqrt(-x^2 - 4*x + 5)", S(1)/sqrt(-x**S(2) - S(4)*x + S(5)),
     r"\arcsin\left(\frac{x+2}{3}\right)+C", asin(x/S(3) + S(2)/3)),
    ("@int(x) x/(-x^2 + sqrt(1 - x^2) + 1)", x/(-x**S(2) + sqrt(S(1) - x**S(2)) + S(1)),
     r"-\ln\left(\sqrt{1-x^{2}}+1\right)+C", -log(sqrt(S(1) - x**S(2)) + S(1))),
    ("@int(x) (cos(x) + 1)*csc(x)", (cos(x) + S(1))/sin(x),
     r"\ln\left|\cos x-1\right|+C", log(cos(x) + S(-1))),
    ("@int(x) 1/(x^3 - 8)", S(1)/(x**S(3) + S(-8)),
     r"\frac{\ln\left|x-2\right|}{12}-\frac{\sqrt{3}\arctan\left(\frac{\sqrt{3}\left(x+1\right)}{3}\right)}{12}-\frac{\ln\left(x^{2}+2x+4\right)}{24}+C", log(x + S(-2))/S(12) - log(x**S(2) + S(2)*x + S(4))/S(24) - sqrt(S(3))*atan(sqrt(S(3))*(x + S(1))/S(3))/S(12)),
    ("@int(x) x^5*cosh(x)", x**S(5)*cosh(x),
     r"x^{5}\sinh x-5x^{4}\cosh x+20x^{3}\sinh x-60x^{2}\cosh x+120x\sinh x-120\cosh x+C", x**S(5)*sinh(x) - S(5)*x**S(4)*cosh(x) + S(20)*x**S(3)*sinh(x) - S(60)*x**S(2)*cosh(x) + S(120)*x*sinh(x) - S(120)*cosh(x)),
    ("@int(x) ln(tan(x))/(sin(x)*cos(x))", log(tan(x))/(sin(x)*cos(x)),
     r"\frac{\ln^{2}\left(\tan x\right)}{2}+C", log(tan(x))**S(2)/S(2)),
    ("@int(x) (x^3 + x^2 - 2*x)", x**S(3) + x**S(2) - S(2)*x,
     r"\frac{x^{4}}{4}+\frac{x^{3}}{3}-x^{2}+C", x**S(4)/S(4) + x**S(3)/S(3) - x**S(2)),
    ("@int(x) (e^(x) + 1)/(1 - e^(x))", (exp(x) + S(1))/(S(1) - exp(x)),
     r"x-2\ln\left|e^{x}-1\right|+C", x - S(2)*log(exp(x) + S(-1))),
    ("@int(x) x/((x^2 + 1)*(x^2 + 4))", x/((x**S(2) + S(1))*(x**S(2) + S(4))),
     r"\frac{\ln\left(x^{2}+1\right)-\ln\left(x^{2}+4\right)}{6}+C", log(x**S(2) + S(1))/S(6) - log(x**S(2) + S(4))/S(6)),
    ("@int(x) 1/(4 - 5*sin(x))", S(1)/(S(4) - S(5)*sin(x)),
     r"\frac{1}{3}\ln\left|\frac{\tan\left(\frac{x}{2}\right)-2}{2\tan\left(\frac{x}{2}\right)-1}\right|+C", log((tan(x/S(2)) + S(-2))/(S(2)*tan(x/S(2)) + S(-1)))/S(3)),
    ("@int(x) e^(x^(1/3))", exp(x**(S(1)/3)),
     r"3\left(x^{\frac{2}{3}}-2x^{\frac{1}{3}}+2\right)e^{x^{\frac{1}{3}}}+C", (S(3)*x**(S(2)/3) - S(6)*x**(S(1)/3) + S(6))*exp(x**(S(1)/3))),
    ("@int(x) 1/(x + sqrt(x + 1) + 4)", S(1)/(x + sqrt(x + S(1)) + S(4)),
     r"\ln\left(x+\sqrt{x+1}+4\right)-\frac{2\sqrt{11}\arctan\left(\frac{\sqrt{11}\left(2\sqrt{x+1}+1\right)}{11}\right)}{11}+C", log(x + sqrt(x + S(1)) + S(4)) - S(2)*sqrt(S(11))*atan(sqrt(S(11))*(S(2)*sqrt(x + S(1)) + S(1))/S(11))/S(11)),
    ("@int(x) (x^3 + 1)/(x^3 - x^2)", (x**S(3) + S(1))/(x**S(3) - x**S(2)),
     r"x+\frac{1}{x}-\ln\left|x\right|+2\ln\left|x-1\right|+C", x - log(x) + S(2)*log(x + S(-1)) + S(1)/x),
    ("@int(x) (x^2 + 4*x - 3)*sin(2*x)", (x**S(2) + S(4)*x + S(-3))*sin(S(2)*x),
     r"-\frac{\left(x^{2}+4x-3\right)\cos 2x}{2}+\frac{x\sin 2x}{2}+\sin 2x+\frac{\cos 2x}{4}+C", x*sin(S(2)*x)/S(2) - (x**S(2) + S(4)*x + S(-3))*cos(S(2)*x)/S(2) + sin(S(2)*x) + cos(S(2)*x)/S(4)),
    ("@int(x) sin(x)*cos(cos(x))", sin(x)*cos(cos(x)),
     r"-\sin\left(\cos x\right)+C", -sin(cos(x))),
    ("@int(x) 1/sqrt(16 - x^2)", S(1)/sqrt(S(16) - x**S(2)),
     r"\arcsin\left(\frac{x}{4}\right)+C", asin(x/S(4))),
    ("@int(x) x^3/(x + 1)^10", x**S(3)/(x + S(1))**S(10),
     r"-\frac{84x^{3}+36x^{2}+9x+1}{504\left(x+1\right)^{9}}+C", -(S(84)*x**S(3) + S(36)*x**S(2) + S(9)*x + S(1))/(S(504)*(x + S(1))**S(9))),
    ("@int(x) cot(2*x)^3*csc(2*x)^3", cos(S(2)*x)**S(3)/sin(S(2)*x)**S(6),
     r"\frac{1}{6\sin^{3} 2x}-\frac{1}{10\sin^{5} 2x}+C", S(1)/(S(6)*sin(S(2)*x)**S(3)) - S(1)/(S(10)*sin(S(2)*x)**S(5))),
    ("@int(x) (x + sin(x))^2", (x + sin(x))**S(2),
     r"\frac{x^{3}}{3}-2x\cos x+\frac{x}{2}+2\sin x-\frac{\sin 2x}{4}+C", x**S(3)/S(3) - S(2)*x*cos(x) + x/S(2) + S(2)*sin(x) - sin(S(2)*x)/S(4)),
    ("@int(x) e^(arctan(x))/(x^2 + 1)", exp(atan(x))/(x**S(2) + S(1)),
     r"e^{\arctan x}+C", exp(atan(x))),
    ("@int(x) 1/(x*(x^4 + 1))", S(1)/(x*(x**S(4) + S(1))),
     r"\ln\left|x\right|-\frac{\ln\left(x^{4}+1\right)}{4}+C", log(x) - log(x**S(4) + S(1))/S(4)),
    ("@int(x) x^3*e^(-2*x)", x**S(3)*exp(-S(2)*x),
     r"-\frac{\left(4x^{3}+6x^{2}+6x+3\right)e^{-2x}}{8}+C", -(S(4)*x**S(3) + S(6)*x**S(2) + S(6)*x + S(3))*exp(-S(2)*x)/S(8)),
    ("@int(x) sqrt(x)/(x^(1/3) + 1)", sqrt(x)/(x**(S(1)/3) + S(1)),
     r"2\sqrt{x}-6\sqrt[6]{x}-\frac{6x^{\frac{5}{6}}}{5}+\frac{6x^{\frac{7}{6}}}{7}+6\arctan\left(\sqrt[6]{x}\right)+C", S(6)*x**(S(7)/6)/S(7) - S(6)*x**(S(5)/6)/S(5) - S(6)*x**(S(1)/6) + S(2)*sqrt(x) + S(6)*atan(x**(S(1)/6))),
    ("@int(x) sin(x)*sin(2*x)*sin(3*x)", sin(x)*sin(S(2)*x)*sin(S(3)*x),
     r"\frac{\cos 6x}{24}-\frac{\cos 2x}{8}-\frac{\cos 4x}{16}+C", -cos(S(2)*x)/S(8) - cos(S(4)*x)/S(16) + cos(S(6)*x)/S(24)),
    ("@int(x) ln(x/2)", log(x/S(2)),
     r"x\ln\left(\frac{x}{2}\right)-x+C", x*log(x/S(2)) - x),
    ("@int(x) x*ln(x)/sqrt(x^2 - 1)", x*log(x)/sqrt(x**S(2) + S(-1)),
     r"\sqrt{x^{2}-1}\ln x-\sqrt{x^{2}-1}+\arctan\left(\sqrt{x^{2}-1}\right)+C", sqrt(x**S(2) + S(-1))*log(x) - sqrt(x**S(2) + S(-1)) + atan(sqrt(x**S(2) + S(-1)))),
    ("@int(x) sqrt(-x^2 + x + 1)", sqrt(-x**S(2) + x + S(1)),
     r"\frac{\left(2x-1\right)\sqrt{1+x-x^{2}}}{4}+\frac{5}{8}\arcsin\left(\frac{\sqrt{5}\left(2x-1\right)}{5}\right)+C", (S(2)*x + S(-1))*sqrt(-x**S(2) + x + S(1))/S(4) + S(5)*asin(sqrt(S(5))*(S(2)*x + S(-1))/S(5))/S(8)),
    ("@int(x) x^4/(x^10 + 16)", x**S(4)/(x**S(10) + S(16)),
     r"\frac{1}{20}\arctan\left(\frac{x^{5}}{4}\right)+C", atan(x**S(5)/S(4))/S(20)),
    ("@int(x) (x + 2)/(x^2 + x + 2)", (x + S(2))/(x**S(2) + x + S(2)),
     r"\frac{3\sqrt{7}\arctan\left(\frac{\sqrt{7}\left(2x+1\right)}{7}\right)}{7}+\frac{\ln\left(x^{2}+x+2\right)}{2}+C", log(x**S(2) + x + S(2))/S(2) + S(3)*sqrt(S(7))*atan(sqrt(S(7))*(S(2)*x + S(1))/S(7))/S(7)),
    ("@int(x) x*tan(x)*sec(x)", x*tan(x)/cos(x),
     r"\frac{x}{\cos x}-\ln\left|\frac{1}{\cos x}+\tan x\right|+C", x/cos(x) - log(tan(x) + S(1)/cos(x))),
    ("@int(x) 1/(sqrt(x) + sqrt(x + 1))", S(1)/(sqrt(x) + sqrt(x + S(1))),
     r"\frac{2\left(x+1\right)^{\frac{3}{2}}}{3}-\frac{2x^{\frac{3}{2}}}{3}+C", -S(2)*x**(S(3)/2)/S(3) + S(2)*(x + S(1))**(S(3)/2)/S(3)),
    ("@int(x) 1/(2*e^(x) + 1 - e^(-x))", S(1)/(S(2)*exp(x) + S(1) - exp(-x)),
     r"\frac{\ln\left|2e^{x}-1\right|-\ln\left(e^{x}+1\right)}{3}+C", -log(exp(x) + S(1))/S(3) + log(S(2)*exp(x) + S(-1))/S(3)),
    ("@int(x) arctan(sqrt(x))/sqrt(x)", atan(sqrt(x))/sqrt(x),
     r"2\sqrt{x}\arctan\left(\sqrt{x}\right)-\ln\left(x+1\right)+C", S(2)*sqrt(x)*atan(sqrt(x)) - log(x + S(1))),
    ("@int(x) ln(x + 1)/x^2", log(x + S(1))/x**S(2),
     r"\ln\left|x\right|-\frac{\ln\left(x+1\right)}{x}-\ln\left(x+1\right)+C", log(x) - log(x + S(1)) - log(x + S(1))/x),
    ("@int(x) 1/(e^(3*x) - e^(x))", S(1)/(exp(S(3)*x) - exp(x)),
     r"e^{-x}-\frac{\ln\left(e^{x}+1\right)}{2}+\frac{\ln\left|e^{x}-1\right|}{2}+C", log(exp(x) + S(-1))/S(2) - log(exp(x) + S(1))/S(2) + exp(-x)),
    ("@int(x) (cos(x)^2 + 1)/(1 - cos(x)^2)", (cos(x)**S(2) + S(1))/(S(1) - cos(x)**S(2)),
     r"-x-\frac{2}{\tan x}+C", -x - S(2)/tan(x)),
    ("@int(x) 1/(x*sqrt(2*x - 25))", S(1)/(x*sqrt(S(2)*x + S(-25))),
     r"\frac{2}{5}\arctan\left(\frac{\sqrt{2x-25}}{5}\right)+C", S(2)*atan(sqrt(S(2)*x + S(-25))/S(5))/S(5)),
    ("@int(x) sin(2*x)/sqrt(9 - cos(x)^4)", sin(S(2)*x)/sqrt(S(9) - cos(x)**S(4)),
     r"-\arcsin\left(\frac{\cos^{2} x}{3}\right)+C", -asin(cos(x)**S(2)/S(3))),
    ("@int(x) x^2/sqrt(5 - 4*x^2)", x**S(2)/sqrt(S(5) - S(4)*x**S(2)),
     r"\frac{5}{16}\arcsin\left(\frac{2\sqrt{5}x}{5}\right)-\frac{x\sqrt{5-4x^{2}}}{8}+C", -x*sqrt(S(5) - S(4)*x**S(2))/S(8) + S(5)*asin(S(2)*sqrt(S(5))*x/S(5))/S(16)),
    ("@int(x) x^3*sin(x)", x**S(3)*sin(x),
     r"-x^{3}\cos x+3x^{2}\sin x+6x\cos x-6\sin x+C", -x**S(3)*cos(x) + S(3)*x**S(2)*sin(x) + S(6)*x*cos(x) - S(6)*sin(x)),
    ("@int(x) x*sqrt(x^2 + 2*x + 4)", x*sqrt(x**S(2) + S(2)*x + S(4)),
     r"\frac{\left(2x^{2}+x+5\right)\sqrt{x^{2}+2x+4}}{6}-\frac{3\ln\left(x+\sqrt{x^{2}+2x+4}+1\right)}{2}+C", sqrt(x**S(2) + S(2)*x + S(4))*(S(2)*x**S(2) + x + S(5))/S(6) - S(3)*log(x + sqrt(x**S(2) + S(2)*x + S(4)) + S(1))/S(2)),
    ("@int(x) x*(x^2 + 5)^8", x*(x**S(2) + S(5))**S(8),
     r"\frac{\left(x^{2}+5\right)^{9}}{18}+C", (x**S(2) + S(5))**S(9)/S(18)),
    ("@int(x) sin(x)^5*cos(x)^2", sin(x)**S(5)*cos(x)**S(2),
     r"\frac{2\cos^{5} x}{5}-\frac{\cos^{3} x}{3}-\frac{\cos^{7} x}{7}+C", -cos(x)**S(7)/S(7) + S(2)*cos(x)**S(5)/S(5) - cos(x)**S(3)/S(3)),
    ("@int(x) e^(-3*x)*cos(4*x)", exp(-S(3)*x)*cos(S(4)*x),
     r"\frac{e^{-3x}\left(4\sin 4x-3\cos 4x\right)}{25}+C", (S(4)*sin(S(4)*x) - S(3)*cos(S(4)*x))*exp(-S(3)*x)/S(25)),
    ("@int(x) csc(x/2)^3", sin(x/S(2))**(S(-3)),
     r"\ln\left|\tan\left(\frac{x}{4}\right)\right|-\frac{\cos\left(\frac{x}{2}\right)}{\sin^{2}\left(\frac{x}{2}\right)}+C", log(tan(x/S(4))) - cos(x/S(2))/sin(x/S(2))**S(2)),
    ("@int(x) sqrt(9*x^2 - 1)/x^2", sqrt(S(9)*x**S(2) + S(-1))/x**S(2),
     r"3\ln\left|3x+\sqrt{9x^{2}-1}\right|-\frac{\sqrt{9x^{2}-1}}{x}+C", S(3)*log(S(3)*x + sqrt(S(9)*x**S(2) + S(-1))) - sqrt(S(9)*x**S(2) + S(-1))/x),
    ("@int(x) sqrt(4 - 3*x^2)/x", sqrt(S(4) - S(3)*x**S(2))/x,
     r"\sqrt{4-3x^{2}}-\ln\left(\sqrt{4-3x^{2}}+2\right)+\ln\left|\sqrt{4-3x^{2}}-2\right|+C", sqrt(S(4) - S(3)*x**S(2)) + log(sqrt(S(4) - S(3)*x**S(2)) + S(-2)) - log(sqrt(S(4) - S(3)*x**S(2)) + S(2))),
    ("@int(x) x^2*e^(3*x)", x**S(2)*exp(S(3)*x),
     r"\frac{\left(9x^{2}-6x+2\right)e^{3x}}{27}+C", (S(9)*x**S(2) - S(6)*x + S(2))*exp(S(3)*x)/S(27)),
    ("@int(x) sin(x)*cos(x)/sqrt(sin(x) + 1)", sin(x)*cos(x)/sqrt(sin(x) + S(1)),
     r"\frac{2\left(\sin x+1\right)^{\frac{3}{2}}}{3}-2\sqrt{\sin x+1}+C", S(2)*(sin(x) + S(1))**(S(3)/2)/S(3) - S(2)*sqrt(sin(x) + S(1))),
    ("@int(x) x*arcsin(x^2)", x*asin(x**S(2)),
     r"\frac{x^{2}\arcsin\left(x^{2}\right)+\sqrt{1-x^{4}}}{2}+C", x**S(2)*asin(x**S(2))/S(2) + sqrt(S(1) - x**S(4))/S(2)),
    ("@int(x) x^3*arcsin(x^2)", x**S(3)*asin(x**S(2)),
     r"\frac{\left(2x^{4}-1\right)\arcsin\left(x^{2}\right)+x^{2}\sqrt{1-x^{4}}}{8}+C", x**S(2)*sqrt(S(1) - x**S(4))/S(8) + (S(2)*x**S(4) + S(-1))*asin(x**S(2))/S(8)),
    ("@int(x) sqrt(-x^2 - 4*x + 5)", sqrt(-x**S(2) - S(4)*x + S(5)),
     r"\frac{\left(x+2\right)\sqrt{5-4x-x^{2}}}{2}+\frac{9}{2}\arcsin\left(\frac{x+2}{3}\right)+C", (x + S(2))*sqrt(-x**S(2) - S(4)*x + S(5))/S(2) + S(9)*asin(x/S(3) + S(2)/3)/S(2)),
    ("@int(x) x^5/(x^2 + sqrt(2))", x**S(5)/(x**S(2) + sqrt(S(2))),
     r"\frac{x^{4}}{4}-\frac{\sqrt{2}x^{2}}{2}+\ln\left(x^{2}+\sqrt{2}\right)+C", x**S(4)/S(4) - sqrt(S(2))*x**S(2)/S(2) + log(x**S(2) + sqrt(S(2)))),
    ("@int(x) sec(x)^5", cos(x)**(S(-5)),
     r"\frac{\sin x}{4\cos^{4} x}+\frac{3\sin x}{8\cos^{2} x}+\frac{3}{8}\ln\left|\frac{1}{\cos x}+\tan x\right|+C", S(3)*log(tan(x) + S(1)/cos(x))/S(8) + S(3)*sin(x)/(S(8)*cos(x)**S(2)) + sin(x)/(S(4)*cos(x)**S(4))),
    ("@int(x) sin(2*x)^6", sin(S(2)*x)**S(6),
     r"\frac{5x}{16}+\frac{\sin^{3} 4x}{96}-\frac{\sin 4x}{8}+\frac{3\sin 8x}{128}+C", S(5)*x/S(16) + sin(S(4)*x)**S(3)/S(96) - sin(S(4)*x)/S(8) + S(3)*sin(S(8)*x)/S(128)),
    ("@int(x) ln(sin(x))*sin(x)^2*cos(x)", log(sin(x))*sin(x)**S(2)*cos(x),
     r"\frac{\sin^{3} x\ln\left(\sin x\right)}{3}-\frac{\sin^{3} x}{9}+C", log(sin(x))*sin(x)**S(3)/S(3) - sin(x)**S(3)/S(9)),
    ("@int(x) e^(-x)/(2*e^(x) + 1)", exp(-x)/(S(2)*exp(x) + S(1)),
     r"2\ln\left(2e^{x}+1\right)-2x-e^{-x}+C", -S(2)*x + S(2)*log(S(2)*exp(x) + S(1)) - exp(-x)),
    ("@int(x) sqrt(3*cos(x) + 2)*tan(x)", sqrt(S(3)*cos(x) + S(2))*tan(x),
     r"\sqrt{2}\ln\left|\frac{\sqrt{3\cos x+2}+\sqrt{2}}{\sqrt{3\cos x+2}-\sqrt{2}}\right|-2\sqrt{3\cos x+2}+C", -S(2)*sqrt(S(3)*cos(x) + S(2)) + sqrt(S(2))*log((sqrt(S(3)*cos(x) + S(2)) + sqrt(S(2)))/(sqrt(S(3)*cos(x) + S(2)) - sqrt(S(2))))),
    ("@int(x) x/sqrt(x^2 - 4*x)", x/sqrt(x**S(2) - S(4)*x),
     r"\sqrt{x^{2}-4x}+2\ln\left|x+\sqrt{x^{2}-4x}-2\right|+C", sqrt(x**S(2) - S(4)*x) + S(2)*log(x + sqrt(x**S(2) - S(4)*x) + S(-2))),
    ("@int(x) cos(x)^5", cos(x)**S(5),
     r"\frac{\sin^{5} x}{5}-\frac{2\sin^{3} x}{3}+\sin x+C", sin(x)**S(5)/S(5) - S(2)*sin(x)**S(3)/S(3) + sin(x)),
    ("@int(x) x^4*e^(-x)", x**S(4)*exp(-x),
     r"-\left(x^{4}+4x^{3}+12x^{2}+24x+24\right)e^{-x}+C", -(x**S(4) + S(4)*x**S(3) + S(12)*x**S(2) + S(24)*x + S(24))*exp(-x)),
    ("@int(x) x^4/sqrt(x^10 - 2)", x**S(4)/sqrt(x**S(10) + S(-2)),
     r"\frac{\ln\left|x^{5}+\sqrt{x^{10}-2}\right|}{5}+C", log(x**S(5) + sqrt(x**S(10) + S(-2)))/S(5)),
    ("@int(x) e^(x)*cos(3*x + 4)", exp(x)*cos(S(3)*x + S(4)),
     r"\frac{e^{x}\left(3\sin\left(3x+4\right)+\cos\left(3x+4\right)\right)}{10}+C", (S(3)*sin(S(3)*x + S(4)) + cos(S(3)*x + S(4)))*exp(x)/S(10)),
    ("@int(x) e^(x)*ln(e^(x) + 1)", exp(x)*log(exp(x) + S(1)),
     r"\left(e^{x}+1\right)\ln\left(e^{x}+1\right)-e^{x}+C", (exp(x) + S(1))*log(exp(x) + S(1)) - exp(x)),
    ("@int(x) sqrt(e^(2*x) - 1)", sqrt(exp(S(2)*x) + S(-1)),
     r"\sqrt{e^{2x}-1}-\arctan\left(\sqrt{e^{2x}-1}\right)+C", sqrt(exp(S(2)*x) + S(-1)) - atan(sqrt(exp(S(2)*x) + S(-1)))),
    ("@int(x) e^(sin(x))*sin(2*x)", exp(sin(x))*sin(S(2)*x),
     r"2e^{\sin x}\left(\sin x-1\right)+C", S(2)*(sin(x) + S(-1))*exp(sin(x))),
    ("@int(x) x^2*sqrt(5 - x^2)", x**S(2)*sqrt(S(5) - x**S(2)),
     r"\frac{\left(2x^{3}-5x\right)\sqrt{5-x^{2}}}{8}+\frac{25}{8}\arcsin\left(\frac{\sqrt{5}x}{5}\right)+C", sqrt(S(5) - x**S(2))*(S(2)*x**S(3) - S(5)*x)/S(8) + S(25)*asin(sqrt(S(5))*x/S(5))/S(8)),
    ("@int(x) x^2*(x^3 + 1)^4", x**S(2)*(x**S(3) + S(1))**S(4),
     r"\frac{\left(x^{3}+1\right)^{5}}{15}+C", (x**S(3) + S(1))**S(5)/S(15)),
    ("@int(x) sin(x)^3*cos(x)^3", sin(x)**S(3)*cos(x)**S(3),
     r"\frac{\cos^{6} x}{6}-\frac{\cos^{4} x}{4}+C", cos(x)**S(6)/S(6) - cos(x)**S(4)/S(4)),
    ("@int(x) x*sqrt(2*x + 1)", x*sqrt(S(2)*x + S(1)),
     r"\frac{\left(2x+1\right)^{\frac{5}{2}}}{10}-\frac{\left(2x+1\right)^{\frac{3}{2}}}{6}+C", (S(2)*x + S(1))**(S(5)/2)/S(10) - (S(2)*x + S(1))**(S(3)/2)/S(6)),
    ("@int(x) sin(x)^4", sin(x)**S(4),
     r"\frac{3x}{8}-\frac{\sin 2x}{4}+\frac{\sin 4x}{32}+C", S(3)*x/S(8) - sin(S(2)*x)/S(4) + sin(S(4)*x)/S(32)),
    ("@int(x) tan(x)^3", tan(x)**S(3),
     r"\frac{\tan^{2} x}{2}+\ln\left|\cos x\right|+C", log(cos(x)) + tan(x)**S(2)/S(2)),
    ("@int(x) x^5*sqrt(x^2 + 1)", x**S(5)*sqrt(x**S(2) + S(1)),
     r"\frac{\left(x^{2}+1\right)^{\frac{3}{2}}}{3}-\frac{2\left(x^{2}+1\right)^{\frac{5}{2}}}{5}+\frac{\left(x^{2}+1\right)^{\frac{7}{2}}}{7}+C", (x**S(2) + S(1))**(S(7)/2)/S(7) - S(2)*(x**S(2) + S(1))**(S(5)/2)/S(5) + (x**S(2) + S(1))**(S(3)/2)/S(3)),
]:
    add_symbolic("不定積分", inp, f, latex, ans, source="Rubi（Stewart）")

# 不定積分の教科書の型（文書 8 の IG0。表・置換・部分積分・三角関数のべきと Bioche の置換・根号の置換・双曲線関数）
for inp, f, latex, ans in [
    ("@int(x) sec(x)^3", cos(x)**(S(-3)),
     r"\frac{\sin x}{2\cos^{2} x}+\frac{1}{2}\ln\left|\frac{1}{\cos x}+\tan x\right|+C", log(tan(x) + S(1)/cos(x))/S(2) + sin(x)/(S(2)*cos(x)**S(2))),
    ("@int(x) sin(x)^2", sin(x)**S(2),
     r"\frac{x}{2}-\frac{\sin 2x}{4}+C", x/S(2) - sin(S(2)*x)/S(4)),
    ("@int(x) sin(x)^2 cos(x)^3", sin(x)**S(2)*cos(x)**S(3),
     r"\frac{\sin^{3} x}{3}-\frac{\sin^{5} x}{5}+C", -sin(x)**S(5)/S(5) + sin(x)**S(3)/S(3)),
    ("@int(x) sin(2x) cos(3x)", sin(S(2)*x)*cos(S(3)*x),
     r"\frac{\cos x}{2}-\frac{\cos 5x}{10}+C", cos(x)/S(2) - cos(S(5)*x)/S(10)),
    ("@int(x) sin(x) cos(x)", sin(x)*cos(x),
     r"-\frac{\cos^{2} x}{2}+C", -cos(x)**S(2)/S(2)),
    ("@int(x) 1/(1+cos(x))", S(1)/(cos(x) + S(1)),
     r"\tan\left(\frac{x}{2}\right)+C", tan(x/S(2))),
    ("@int(x) 1/(2+cos(x))", S(1)/(cos(x) + S(2)),
     r"\frac{2\sqrt{3}\arctan\left(\frac{\sqrt{3}\tan\left(\frac{x}{2}\right)}{3}\right)}{3}+C", S(2)*sqrt(S(3))*atan(sqrt(S(3))*tan(x/S(2))/S(3))/S(3)),
    ("@int(x) 1/(1+sin(x))", S(1)/(sin(x) + S(1)),
     r"\tan x-\frac{1}{\cos x}+C", tan(x) - S(1)/cos(x)),
    ("@int(x) sqrt(4-x^2)", sqrt(S(4) - x**S(2)),
     r"\frac{x\sqrt{4-x^{2}}}{2}+2\arcsin\left(\frac{x}{2}\right)+C", x*sqrt(S(4) - x**S(2))/S(2) + S(2)*asin(x/S(2))),
    ("@int(x) 1/sqrt(4-x^2)", S(1)/sqrt(S(4) - x**S(2)),
     r"\arcsin\left(\frac{x}{2}\right)+C", asin(x/S(2))),
    ("@int(x) sqrt(x^2-1)", sqrt(x**S(2) + S(-1)),
     r"\frac{x\sqrt{x^{2}-1}-\ln\left|x+\sqrt{x^{2}-1}\right|}{2}+C", x*sqrt(x**S(2) + S(-1))/S(2) - log(x + sqrt(x**S(2) + S(-1)))/S(2)),
    ("@int(x) 1/sqrt(x^2-1)", S(1)/sqrt(x**S(2) + S(-1)),
     r"\ln\left|x+\sqrt{x^{2}-1}\right|+C", log(x + sqrt(x**S(2) + S(-1)))),
    ("@int(x) 1/sqrt(x^2+4)", S(1)/sqrt(x**S(2) + S(4)),
     r"\ln\left(x+\sqrt{x^{2}+4}\right)+C", log(x + sqrt(x**S(2) + S(4)))),
    ("@int(x) sqrt(x^2+4)", sqrt(x**S(2) + S(4)),
     r"\frac{x\sqrt{x^{2}+4}}{2}+2\ln\left(x+\sqrt{x^{2}+4}\right)+C", x*sqrt(x**S(2) + S(4))/S(2) + S(2)*log(x + sqrt(x**S(2) + S(4)))),
    ("@int(x) x^2/sqrt(1-x^2)", x**S(2)/sqrt(S(1) - x**S(2)),
     r"\frac{\arcsin x-x\sqrt{1-x^{2}}}{2}+C", -x*sqrt(S(1) - x**S(2))/S(2) + asin(x)/S(2)),
    ("@int(x) 1/(x^2 sqrt(x^2+1))", S(1)/(x**S(2)*sqrt(x**S(2) + S(1))),
     r"-\frac{\sqrt{x^{2}+1}}{x}+C", -sqrt(x**S(2) + S(1))/x),
    ("@int(x) sqrt(x+1)", sqrt(x + S(1)),
     r"\frac{2\left(x+1\right)^{\frac{3}{2}}}{3}+C", S(2)*(x + S(1))**(S(3)/2)/S(3)),
    ("@int(x) x sqrt(x+1)", x*sqrt(x + S(1)),
     r"\frac{2\left(x+1\right)^{\frac{5}{2}}}{5}-\frac{2\left(x+1\right)^{\frac{3}{2}}}{3}+C", S(2)*(x + S(1))**(S(5)/2)/S(5) - S(2)*(x + S(1))**(S(3)/2)/S(3)),
    ("@int(x) x/sqrt(x+1)", x/sqrt(x + S(1)),
     r"\frac{2\left(x+1\right)^{\frac{3}{2}}}{3}-2\sqrt{x+1}+C", S(2)*(x + S(1))**(S(3)/2)/S(3) - S(2)*sqrt(x + S(1))),
    ("@int(x) 1/sqrt(2x-x^2)", S(1)/sqrt(-x**S(2) + S(2)*x),
     r"\arcsin\left(x-1\right)+C", asin(x + S(-1))),
    ("@int(x) 1/(x^2+4)", S(1)/(x**S(2) + S(4)),
     r"\frac{1}{2}\arctan\left(\frac{x}{2}\right)+C", atan(x/S(2))/S(2)),
    ("@int(x) 1/(x^2+2x+5)", S(1)/(x**S(2) + S(2)*x + S(5)),
     r"\frac{1}{2}\arctan\left(\frac{x+1}{2}\right)+C", atan(x/S(2) + S(1)/2)/S(2)),
    ("@int(x) e^x/(1+e^x)", exp(x)/(exp(x) + S(1)),
     r"\ln\left(e^{x}+1\right)+C", log(exp(x) + S(1))),
    ("@int(x) e^x/(1+e^(2x))", exp(x)/(exp(S(2)*x) + S(1)),
     r"\arctan\left(e^{x}\right)+C", atan(exp(x))),
    ("@int(x) 1/(1+e^x)", S(1)/(exp(x) + S(1)),
     r"x-\ln\left(e^{x}+1\right)+C", x - log(exp(x) + S(1))),
    ("@int(x) x e^(x^2)", x*exp(x**S(2)),
     r"\frac{e^{x^{2}}}{2}+C", exp(x**S(2))/S(2)),
    ("@int(x) ln(x)/x", log(x)/x,
     r"\frac{\ln^{2} x}{2}+C", log(x)**S(2)/S(2)),
    ("@int(x) ln(x)/x^2", log(x)/x**S(2),
     r"-\frac{\ln x}{x}-\frac{1}{x}+C", -log(x)/x - S(1)/x),
    ("@int(x) e^(2x) cos(3x)", exp(S(2)*x)*cos(S(3)*x),
     r"\frac{e^{2x}\left(3\sin 3x+2\cos 3x\right)}{13}+C", (S(3)*sin(S(3)*x) + S(2)*cos(S(3)*x))*exp(S(2)*x)/S(13)),
    ("@int(x) e^(-x) sin(x)", exp(-x)*sin(x),
     r"-\frac{e^{-x}\left(\sin x+\cos x\right)}{2}+C", -(sin(x) + cos(x))*exp(-x)/S(2)),
    ("@int(x) x sin(x)^2", x*sin(x)**S(2),
     r"\frac{x^{2}}{4}-\frac{x\sin 2x}{4}-\frac{\cos 2x}{8}+C", x**S(2)/S(4) - x*sin(S(2)*x)/S(4) - cos(S(2)*x)/S(8)),
    ("@int(x) x^2 sin(x)", x**S(2)*sin(x),
     r"-x^{2}\cos x+2x\sin x+2\cos x+C", -x**S(2)*cos(x) + S(2)*x*sin(x) + S(2)*cos(x)),
    ("@int(x) x e^x sin(x)", x*exp(x)*sin(x),
     r"\frac{e^{x}\left(x\sin x-x\cos x+\cos x\right)}{2}+C", (x*sin(x) - x*cos(x) + cos(x))*exp(x)/S(2)),
    ("@int(x) sinh(x)^2", sinh(x)**S(2),
     r"\frac{\sinh 2x}{4}-\frac{x}{2}+C", -x/S(2) + sinh(S(2)*x)/S(4)),
    ("@int(x) tanh(x)", tanh(x),
     r"\ln\left(\cosh x\right)+C", log(cosh(x))),
    ("@int(x) 1/(x(x+1))", S(1)/(x*(x + S(1))),
     r"\ln\left|\frac{x}{x+1}\right|+C", log(x/(x + S(1)))),
    ("@int(x) 2^x", S(2)**x,
     r"\frac{2^{x}}{\ln 2}+C", S(2)**x/log(S(2))),
    ("@int(x) x 2^x", S(2)**x*x,
     r"\frac{x\cdot 2^{x}}{\ln 2}-\frac{2^{x}}{\ln^{2} 2}+C", S(2)**x*x/log(S(2)) - S(2)**x/log(S(2))**S(2)),
    ("@int(x) cos(x)^3", cos(x)**S(3),
     r"\sin x-\frac{\sin^{3} x}{3}+C", -sin(x)**S(3)/S(3) + sin(x)),
    ("@int(x) sin(x)^3 cos(x)^2", sin(x)**S(3)*cos(x)**S(2),
     r"\frac{\cos^{5} x}{5}-\frac{\cos^{3} x}{3}+C", cos(x)**S(5)/S(5) - cos(x)**S(3)/S(3)),
    ("@int(x) cos(x) e^(sin(x))", exp(sin(x))*cos(x),
     r"e^{\sin x}+C", exp(sin(x))),
    ("@int(x) (2x+1)/(x^2+x+1)", (S(2)*x + S(1))/(x**S(2) + x + S(1)),
     r"\ln\left(x^{2}+x+1\right)+C", log(x**S(2) + x + S(1))),
    ("@int(x) x/(x^2+1)", x/(x**S(2) + S(1)),
     r"\frac{\ln\left(x^{2}+1\right)}{2}+C", log(x**S(2) + S(1))/S(2)),
    ("@int(x) 1/(x sqrt(x^2-1))", S(1)/(x*sqrt(x**S(2) + S(-1))),
     r"\arctan\left(\sqrt{x^{2}-1}\right)+C", atan(sqrt(x**S(2) + S(-1)))),
    ("@int(x) 1/(x^2-4)", S(1)/(x**S(2) + S(-4)),
     r"\frac{1}{4}\ln\left|\frac{x-2}{x+2}\right|+C", log((x + S(-2))/(x + S(2)))/S(4)),
    ("@int(x) 1/(sin(x)cos(x))", S(1)/(sin(x)*cos(x)),
     r"\ln\left|\tan x\right|+C", log(tan(x))),
    ("@int(x) (ln(x))^3/x", log(x)**S(3)/x,
     r"\frac{\ln^{4} x}{4}+C", log(x)**S(4)/S(4)),
    ("@int(x) arctan(x)/(1+x^2)", atan(x)/(x**S(2) + S(1)),
     r"\frac{\arctan^{2} x}{2}+C", atan(x)**S(2)/S(2)),
    ("@int(x) 1/sqrt(1-x^2)", S(1)/sqrt(S(1) - x**S(2)),
     r"\arcsin x+C", asin(x)),
    ("@int(x) x (x^2+1)^5", x*(x**S(2) + S(1))**S(5),
     r"\frac{\left(x^{2}+1\right)^{6}}{12}+C", (x**S(2) + S(1))**S(6)/S(12)),
    ("@int(x) (3x+2)^7", (S(3)*x + S(2))**S(7),
     r"\frac{\left(3x+2\right)^{8}}{24}+C", (S(3)*x + S(2))**S(8)/S(24)),
    ("@int(x) 1/(3x+2)", S(1)/(S(3)*x + S(2)),
     r"\frac{\ln\left|3x+2\right|}{3}+C", log(S(3)*x + S(2))/S(3)),
    ("@int(x) sqrt(3x+2)", sqrt(S(3)*x + S(2)),
     r"\frac{2\left(3x+2\right)^{\frac{3}{2}}}{9}+C", S(2)*(S(3)*x + S(2))**(S(3)/2)/S(9)),
]:
    add_symbolic("不定積分", inp, f, latex, ans)

# 追加の例題（教科書の型の数を変えたもの）
for area, inp, v, ans, latex in [
    ("学校", "sin(π/12)cos(π/12)", sin(pi / 12) * cos(pi / 12), Rational(1, 4), None),
    ("学校", "sin(π/8)^2", sin(pi / 8) ** 2, (2 - sqrt(2)) / 4, None),
    ("学校", "cos(π/12)^2-sin(π/12)^2", cos(pi / 12) ** 2 - sin(pi / 12) ** 2, sqrt(3) / 2, None),
    ("学校", "tan(π/12)+tan(5π/12)", tan(pi / 12) + tan(5 * pi / 12), 4, None),
    ("学校", "sin(π/3)+cos(π/6)", sin(pi / 3) + cos(pi / 6), sqrt(3), None),
    ("学校", "2sin(π/4)cos(π/4)", 2 * sin(pi / 4) * cos(pi / 4), 1, None),
    ("学校", "((sqrt(5)+1)/2)^2-(sqrt(5)+1)/2", ((sqrt(5) + 1) / 2) ** 2 - (sqrt(5) + 1) / 2, 1, None),
    ("学校", "sqrt(2)+sqrt(8)+sqrt(18)", sqrt(2) + sqrt(8) + sqrt(18), 6 * sqrt(2), None),
    ("学校", "sqrt(12)-sqrt(27)+sqrt(48)", sqrt(12) - sqrt(27) + sqrt(48), 3 * sqrt(3), None),
    ("学校", "(sqrt(3)-1)^2", (sqrt(3) - 1) ** 2, 4 - 2 * sqrt(3), None),
    ("学校", "1/(sqrt(2)-1)", 1 / (sqrt(2) - 1), 1 + sqrt(2), None),
    ("学校", "(sqrt(3)+1)/(sqrt(3)-1)", (sqrt(3) + 1) / (sqrt(3) - 1), 2 + sqrt(3), None),
    ("学校", "sqrt(2)/(sqrt(2)+1)", sqrt(2) / (sqrt(2) + 1), 2 - sqrt(2), None),
    ("学校", "3^(1/2)3^(3/2)", sqrt(3) * 3 ** Rational(3, 2), 9, None),
    ("学校", "2^(1/3)4^(1/3)", 2 ** Rational(1, 3) * 4 ** Rational(1, 3), 2, None),
    ("学校", "@logbase(2) 6-@logbase(2) 3", log(6, 2) - log(3, 2), 1, None),
    ("学校", "@logbase(9) 27", log(27, 9), Rational(3, 2), None),
    ("学校", "log(0.01)", Integer(-2), -2, None),
    ("学校", "ln(sqrt(e))", Rational(1, 2), Rational(1, 2), None),
    ("学校", "e^(ln(2)+ln(3))", Integer(6), 6, None),
    ("学校", "0.25+0.125", Rational(3, 8), Rational(3, 8), "0.375"),
    ("学校", "1.2·1.5", Rational(9, 5), Rational(9, 5), "1.8"),
    ("学校", "2.5/0.5", Integer(5), 5, "5"),
    ("学校", "0.3^2", Rational(9, 100), Rational(9, 100), "0.09"),
    ("学校", "1/8+0.125", Rational(1, 4), Rational(1, 4), "0.25"),
    ("離散", "12!/(5! 7!)", Integer(792), 792, None),
    ("離散", "nCr(10,5)+nCr(10,4)", Integer(462), 462, None),
    ("離散", "gcd(462,1071)", Integer(21), 21, None),
    ("離散", "2^31-1", Integer(2**31 - 1), 2**31 - 1, None),
    ("離散", "100!/98!", Integer(9900), 9900, None),
    ("離散", "@sum(k,1,50) k", Integer(1275), 1275, None),
    ("離散", "@prod(k,1,5) (2k-1)", Integer(945), 945, None),
    ("微分", "@at(@diff(x) x^3-3x, x, 1)", Integer(0), 0, None),
    ("微分", "@at(@diff(x) cos(x), x, π/3)", -sin(pi / 3), -sqrt(3) / 2, None),
    ("微分", "@at(@diff(x) e^(-x), x, 0)", Integer(-1), -1, None),
    ("極限", "@lim(x,0) (2^x-1)/x", log(2), log(2), None),
    ("極限", "@lim(x,∞) (x^2+3x)/(2x^2-1)", Rational(1, 2), Rational(1, 2), None),
    ("極限", "@lim(x,0) sin(x)^2/x^2", Integer(1), 1, None),
    ("積分", "@int(x,0,π) cos(x)^2", integrate(cos(x) ** 2, (x, 0, pi)), pi / 2, None),
    ("積分", "@int(x,0,1) 1/(1+x)", integrate(1 / (1 + x), (x, 0, 1)), log(2), None),
    ("積分", "@int(x,0,1) x^2 e^x", integrate(x**2 * exp(x), (x, 0, 1)), E - 2, None),
    ("級数", "@sum(k,1,∞) 1/(k(k+3))", Sum(1 / (k * (k + 3)), (k, 1, oo)).doit(), Rational(11, 18), None),
    ("級数", "@sum(k,0,∞) 1/4^k", Sum(Rational(1, 4) ** k, (k, 0, oo)).doit(), Rational(4, 3), None),
]:
    add(area, inp, v, S(ans), latex=latex)

# 文字の性質（EX8）: Σ の添字は整数、n → ∞ の n は自然数、定積分の変数は区間の中の実数。
# SymPy の文字にも同じ性質を付けて、問題の値を求める
_ki = symbols("k", integer=True, positive=True)
_k0 = symbols("k", integer=True, nonnegative=True)
_ni = symbols("n", integer=True, positive=True)
_xr = symbols("x", real=True)
for area, inp, v, ans in [
    ("級数", "@sum(k,1,∞) cos(kπ)/k^2", Sum(cos(_ki * pi) / _ki**2, (_ki, 1, oo)).doit(), -pi**2 / 12),
    ("級数", "@sum(k,1,∞) cos(kπ)/k", Sum(cos(_ki * pi) / _ki, (_ki, 1, oo)).doit(), -log(2)),
    ("級数", "@sum(k,0,∞) sin((2k+1)π/2)/(2k+1)", Sum(sin((2 * _k0 + 1) * pi / 2) / (2 * _k0 + 1), (_k0, 0, oo)).doit(), pi / 4),
    ("極限", "@lim(n,∞) cos(nπ)^2", cos(_ni * pi) ** 2, 1),
    ("極限", "@seqlim(n,∞) sin(nπ)", sin(_ni * pi), 0),
    ("積分", "@int(x,0,1) sqrt(x^2)", integrate(sqrt(_xr**2), (_xr, 0, 1)), Rational(1, 2)),
    ("積分", "@int(x,-1,1) sqrt(x^2)", integrate(sqrt(_xr**2), (_xr, -1, 1)), 1),
]:
    add(area, inp, v, S(ans))


# 方程式（文書 8 の SC1）。期待する答えの LaTeX は手で書き、解の値を SymPy で確かめる。
# 近似値の列は、有限個の解の値を空白で並べたもの（連立方程式は点の座標を順に）。一般解・解なし・恒等式は「-」
y_, z_ = symbols("y z")


from sympy import im as sp_im


def numeric_roots(e, u):
    """[−30, 30] で e の符号が変わる所を 30 桁で（極は除く）"""
    import mpmath
    mpmath.mp.dps = 40
    f = lambda t: complex(N(e.subs(u, t), 40))
    pts = [Rational(-30) + Rational(60, 3001) * k + Rational(1, 7919) for k in range(3002)]
    vals = []
    for t in pts:
        try:
            v = f(t)
            vals.append(v.real if abs(v.imag) < 1e-30 else None)
        except Exception:
            vals.append(None)
    out = []
    for a, b, fa, fb in zip(pts, pts[1:], vals, vals[1:]):
        if fa is None or fb is None or (fa > 0) == (fb > 0):
            continue
        lo, hi = a, b
        for _ in range(110):
            m = (lo + hi) / 2
            fm = f(m).real
            if (fm > 0) == (fa > 0):
                lo = m
            else:
                hi = m
        r = N((lo + hi) / 2, 30)
        if abs(f(r)) < 1e-20:
            out.append(r)
    return out


def eq_check(inp, eqs, unknowns, want, latex, families=None, mark="目標"):
    """want: 実数の解の並び（1 変数は値、連立は組）。families: 一般解 [(底, 周期)]。want が "all" なら恒等式"""
    from sympy import solveset, Interval, Reals, FiniteSet, Eq, nsolve
    if len(unknowns) == 1:
        u = unknowns[0]
        e = eqs[0]
        if want == "all":
            assert solveset(e, u, Reals) == Reals, inp
            CASES.append(("方程式", inp, latex, "-", "自作", mark))
            return
        if families:
            # 族の n = −2..2 が解で、[−10, 10] の解が全部どれかの族に入る
            for b, per in families:
                for nn in range(-2, 3):
                    assert abs(N(e.subs(u, b + nn * per), 30)) < 1e-25, (inp, b, nn)
            sols = solveset(e, u, Interval(-10, 10))
            assert sols == S.EmptySet or isinstance(sols, FiniteSet), (inp, sols)
            sols = [] if sols == S.EmptySet else list(sols)
            for r in sols:
                rv = N(r, 30)
                ok = any(abs(N((rv - b) / per, 30) - round(N((rv - b) / per, 30))) < 1e-20 for b, per in families)
                assert ok, (inp, r)
            CASES.append(("方程式", inp, latex, "-", "自作", mark))
            return
        sols = solveset(e, u, Reals)
        if not (sols == S.EmptySet or isinstance(sols, FiniteSet)):
            # 形が複雑な集合（3 次の根など）: 多項式なら実根を、それ以外は [−30, 30] で符号の変わる所を数値で
            from sympy import together, Poly
            numer, den = together(e).as_numer_denom()
            try:
                sols = FiniteSet(*[r for r in Poly(numer, u).real_roots() if N(den.subs(u, r)) != 0])
            except Exception:
                sols = FiniteSet(*numeric_roots(e, u))
        assert sols == S.EmptySet or isinstance(sols, FiniteSet), (inp, sols)
        sols = [] if sols == S.EmptySet else list(sols)
        # SymPy は対数をまとめて定義域の外の解（ln x + ln(x − 1) の −2）を出すことがあるので、元の式で確かめる
        def holds(r):
            v = N(e.subs(u, r), 30)
            return v.is_real is not False and abs(v) < 1e-25 and abs(N(sp_im(v), 30)) < 1e-25
        sols = [r for r in sols if holds(r)]
        for w in want:
            assert abs(N(e.subs(u, w), 30)) < 1e-25, (inp, w)
        got = sorted(N(r, 30) for r in sols)
        exp_ = sorted(N(w, 30) for w in want)
        assert len(got) == len(exp_) and all(abs(a - b) < 1e-25 for a, b in zip(got, exp_)), (inp, got, exp_)
        approx = " ".join(repr(float(v)) for v in exp_) if exp_ else "-"
        CASES.append(("方程式", inp, latex, approx, "自作", mark))
        return
    from sympy import solve as ssolve
    sols = ssolve(eqs, unknowns, dict=True)
    real = sorted(tuple(N(sol[v], 30) for v in unknowns) for sol in sols if all(N(sol[v]).is_real for v in unknowns))
    exp_ = sorted(tuple(N(c, 30) for c in w) for w in want)
    assert len(real) == len(exp_) and all(all(abs(a - b) < 1e-25 for a, b in zip(p, q)) for p, q in zip(real, exp_)), (inp, real, exp_)
    approx = " ".join(repr(float(c)) for w in exp_ for c in w) if exp_ else "-"
    CASES.append(("方程式", inp, latex, approx, "自作", mark))


X = [x]
XY = [x, y_]
for inp, e, want, latex in [
    ("2x + 3 = 7", 2 * x + 3 - 7, [2], "x=2"),
    ("x^2 = 2", x**2 - 2, [-sqrt(2), sqrt(2)], r"x=\pm\sqrt{2}"),
    ("x^2 - 5x + 6 = 0", x**2 - 5 * x + 6, [2, 3], r"x=2,\ 3"),
    ("x^2 + x - 1 = 0", x**2 + x - 1, [(-1 - sqrt(5)) / 2, (-1 + sqrt(5)) / 2], r"x=\frac{-1\pm\sqrt{5}}{2}"),
    ("x^2 - 2x - 1 = 0", x**2 - 2 * x - 1, [1 - sqrt(2), 1 + sqrt(2)], r"x=1\pm\sqrt{2}"),
    ("x^2 + 1 = 0", x**2 + 1, [], r"\text{実数の解はありません}"),
    ("x^2 - 4x + 4 = 0", x**2 - 4 * x + 4, [2], "x=2"),
    ("3x^2 - 2x - 1 = 0", 3 * x**2 - 2 * x - 1, [Rational(-1, 3), 1], r"x=-\frac{1}{3},\ 1"),
    ("x^3 - 6x^2 + 11x - 6 = 0", x**3 - 6 * x**2 + 11 * x - 6, [1, 2, 3], r"x=1,\ 2,\ 3"),
    ("x^3 = 8", x**3 - 8, [2], "x=2"),
    ("x^3 - 2 = 0", x**3 - 2, [cbrt(2)], r"x=\sqrt[3]{2}"),
    ("x^3 - 3x + 1 = 0", x**3 - 3 * x + 1, [-2 * cos(pi / 9), 2 * cos(4 * pi / 9), 2 * cos(2 * pi / 9)],
     r"x=-2\cos\left(\frac{\pi}{9}\right),\ 2\cos\left(\frac{4\pi}{9}\right),\ 2\cos\left(\frac{2\pi}{9}\right)"),
    ("x^3 + x + 1 = 0", x**3 + x + 1, [cbrt((sqrt(93) - 9) / 18) - cbrt((9 + sqrt(93)) / 18)],
     r"x=\sqrt[3]{\frac{\sqrt{93}-9}{18}}-\sqrt[3]{\frac{9+\sqrt{93}}{18}}"),
    ("x^3 - x = 0", x**3 - x, [-1, 0, 1], r"x=0,\ \pm1"),
    ("x^4 - 10x^2 + 1 = 0", x**4 - 10 * x**2 + 1, [-sqrt(2) - sqrt(3), sqrt(2) - sqrt(3), sqrt(3) - sqrt(2), sqrt(2) + sqrt(3)],
     r"x=\pm\left(\sqrt{3}-\sqrt{2}\right),\ \pm\left(\sqrt{2}+\sqrt{3}\right)"),
    ("x^4 - 5x^2 + 4 = 0", x**4 - 5 * x**2 + 4, [-2, -1, 1, 2], r"x=\pm1,\ \pm2"),
    ("x^4 = 16", x**4 - 16, [-2, 2], r"x=\pm2"),
    ("x^4 + x + 1 = 0", x**4 + x + 1, [], r"\text{実数の解はありません}"),
    ("x^4 - 4x^2 + 2 = 0", x**4 - 4 * x**2 + 2, [-sqrt(2 + sqrt(2)), -sqrt(2 - sqrt(2)), sqrt(2 - sqrt(2)), sqrt(2 + sqrt(2))],
     r"x=\pm\sqrt{2-\sqrt{2}},\ \pm\sqrt{2+\sqrt{2}}"),
    ("x^4 - 2x^2 - 3 = 0", x**4 - 2 * x**2 - 3, [-sqrt(3), sqrt(3)], r"x=\pm\sqrt{3}"),
    ("x^4 + 4x - 1 = 0", x**4 + 4 * x - 1, [-(sqrt(2) + sqrt(4 * sqrt(2) - 2)) / 2, (sqrt(4 * sqrt(2) - 2) - sqrt(2)) / 2],
     r"x=-\frac{\sqrt{2}+\sqrt{4\sqrt{2}-2}}{2},\ \frac{\sqrt{4\sqrt{2}-2}-\sqrt{2}}{2}"),
    ("(x - 1)(x + 2)(2x - 3) = 0", (x - 1) * (x + 2) * (2 * x - 3), [-2, 1, Rational(3, 2)], r"x=-2,\ 1,\ \frac{3}{2}"),
    ("1/x + 1/(x - 1) = 2", 1 / x + 1 / (x - 1) - 2, [(2 - sqrt(2)) / 2, (2 + sqrt(2)) / 2], r"x=\frac{2\pm\sqrt{2}}{2}"),
    ("(x^2 - 1)/(x - 1) = 0", (x**2 - 1) / (x - 1), [-1], "x=-1"),
    ("x/(x - 2) = 2/(x - 2)", x / (x - 2) - 2 / (x - 2), [], r"\text{実数の解はありません}"),
    ("(x^2 - 4)/(x + 2) = 1", (x**2 - 4) / (x + 2) - 1, [3], "x=3"),
    ("sqrt(x + 2) = x", sqrt(x + 2) - x, [2], "x=2"),
    ("sqrt(2x + 3) = x", sqrt(2 * x + 3) - x, [3], "x=3"),
    ("sqrt(x) + sqrt(x - 5) = 5", sqrt(x) + sqrt(x - 5) - 5, [9], "x=9"),
    ("sqrt(x + 3) - sqrt(x) = 1", sqrt(x + 3) - sqrt(x) - 1, [1], "x=1"),
    ("sqrt(x - 1) = -2", sqrt(x - 1) + 2, [], r"\text{実数の解はありません}"),
    ("x^(1/3) = 2", cbrt(x) - 2, [8], "x=8"),
    ("abs(x - 1) = 2", Abs(x - 1) - 2, [-1, 3], r"x=-1,\ 3"),
    ("abs(2x + 1) = x + 4", Abs(2 * x + 1) - x - 4, [Rational(-5, 3), 3], r"x=-\frac{5}{3},\ 3"),
    ("2^x = 8", 2**x - 8, [3], "x=3"),
    ("2^x = 5", 2**x - 5, [log(5) / log(2)], r"x=\frac{\ln 5}{\ln 2}"),
    ("e^x = 3", exp(x) - 3, [log(3)], r"x=\ln 3"),
    ("e^(2x) - 3e^x + 2 = 0", exp(2 * x) - 3 * exp(x) + 2, [0, log(2)], r"x=0,\ \ln 2"),
    ("4^x - 3·2^x + 2 = 0", 4**x - 3 * 2**x + 2, [0, 1], r"x=0,\ 1"),
    ("9^x - 4·3^x + 3 = 0", 9**x - 4 * 3**x + 3, [0, 1], r"x=0,\ 1"),
    ("3^(2x - 1) = 27", 3 ** (2 * x - 1) - 27, [2], "x=2"),
    ("2^(x^2) = 16", 2 ** (x**2) - 16, [-2, 2], r"x=\pm2"),
    ("2^x = 3^(x - 1)", 2**x - 3 ** (x - 1), [log(3) / (log(3) - log(2))], r"x=\frac{\ln 3}{\ln 3-\ln 2}"),
    ("ln(x) = 2", log(x) - 2, [exp(2)], "x=e^{2}"),
    ("log(x) = 3", log(x, 10) - 3, [1000], "x=1000"),
    ("ln(x) + ln(x - 1) = ln(6)", log(x) + log(x - 1) - log(6), [3], "x=3"),
    ("log(x) + log(x - 3) = 1", log(x, 10) + log(x - 3, 10) - 1, [5], "x=5"),
    ("2ln(x) = ln(4)", 2 * log(x) - log(4), [2], "x=2"),
    ("ln(x^2) = 0", log(x**2), [-1, 1], r"x=\pm1"),
    ("@logbase(2) x = 5", log(x, 2) - 5, [32], "x=32"),
    ("x + 1 = x", Integer(1), [], r"\text{実数の解はありません}"),
]:
    eq_check(inp, [e], X, want, latex)
eq_check("x^2 = x^2", [x**2 - x**2], X, "all", r"x\in\mathbb{R}")

P2 = 2 * pi
for inp, e, fams, latex in [
    ("sin(x) = 1/2", sin(x) - Rational(1, 2), [(pi / 6, P2), (5 * pi / 6, P2)], r"x=\frac{\pi}{6}+2\pi n,\ \frac{5\pi}{6}+2\pi n\quad\left(n\in\mathbb{Z}\right)"),
    ("cos(x) = -1/2", cos(x) + Rational(1, 2), [(2 * pi / 3, P2), (4 * pi / 3, P2)], r"x=\frac{2\pi}{3}+2\pi n,\ \frac{4\pi}{3}+2\pi n\quad\left(n\in\mathbb{Z}\right)"),
    ("tan(x) = 1", tan(x) - 1, [(pi / 4, pi)], r"x=\frac{\pi}{4}+\pi n\quad\left(n\in\mathbb{Z}\right)"),
    ("tan(x) = sqrt(3)", tan(x) - sqrt(3), [(pi / 3, pi)], r"x=\frac{\pi}{3}+\pi n\quad\left(n\in\mathbb{Z}\right)"),
    ("sin(x) = 0", sin(x), [(0, pi)], r"x=\pi n\quad\left(n\in\mathbb{Z}\right)"),
    ("cos(2x) = 1/2", cos(2 * x) - Rational(1, 2), [(pi / 6, pi), (5 * pi / 6, pi)], r"x=\frac{\pi}{6}+\pi n,\ \frac{5\pi}{6}+\pi n\quad\left(n\in\mathbb{Z}\right)"),
    ("2cos(x)^2 - cos(x) - 1 = 0", 2 * cos(x) ** 2 - cos(x) - 1, [(0, 2 * pi / 3)], r"x=\frac{2\pi n}{3}\quad\left(n\in\mathbb{Z}\right)"),
    ("2sin(x)^2 + 3sin(x) + 1 = 0", 2 * sin(x) ** 2 + 3 * sin(x) + 1, [(7 * pi / 6, P2), (3 * pi / 2, P2), (11 * pi / 6, P2)],
     r"x=\frac{7\pi}{6}+2\pi n,\ \frac{3\pi}{2}+2\pi n,\ \frac{11\pi}{6}+2\pi n\quad\left(n\in\mathbb{Z}\right)"),
    ("cos(x)^2 + sin(x) = 1", cos(x) ** 2 + sin(x) - 1, [(0, pi), (pi / 2, P2)], r"x=\pi n,\ \frac{\pi}{2}+2\pi n\quad\left(n\in\mathbb{Z}\right)"),
    ("sin(x - π/3) = 1", sin(x - pi / 3) - 1, [(5 * pi / 6, P2)], r"x=\frac{5\pi}{6}+2\pi n\quad\left(n\in\mathbb{Z}\right)"),
    ("x sin(x) = 0", x * sin(x), [(0, pi)], r"x=\pi n\quad\left(n\in\mathbb{Z}\right)"),
    ("sin(x) = cos(x)", sin(x) - cos(x), [(pi / 4, pi)], r"x=\frac{\pi}{4}+\pi n\quad\left(n\in\mathbb{Z}\right)"),
]:
    eq_check(inp, [e], X, None, latex, families=fams)
eq_check("sin(x) = 2", [sin(x) - 2], X, [], r"\text{実数の解はありません}")

for inp, eqs, want, latex in [
    ("x^2 + y^2 = 1, y = x", [x**2 + y_**2 - 1, y_ - x], [(-sqrt(2) / 2, -sqrt(2) / 2), (sqrt(2) / 2, sqrt(2) / 2)],
     r"\left(x,y\right)=\left(-\frac{\sqrt{2}}{2},-\frac{\sqrt{2}}{2}\right),\ \left(\frac{\sqrt{2}}{2},\frac{\sqrt{2}}{2}\right)"),
    ("x + y = 3, x y = 2", [x + y_ - 3, x * y_ - 2], [(1, 2), (2, 1)], r"\left(x,y\right)=\left(1,2\right),\ \left(2,1\right)"),
    ("x^2 + y^2 = 5, x - y = 1", [x**2 + y_**2 - 5, x - y_ - 1], [(-1, -2), (2, 1)], r"\left(x,y\right)=\left(-1,-2\right),\ \left(2,1\right)"),
    ("x^2 + y^2 = 4, x^2 - y = 2", [x**2 + y_**2 - 4, x**2 - y_ - 2], [(-sqrt(3), 1), (0, -2), (sqrt(3), 1)],
     r"\left(x,y\right)=\left(-\sqrt{3},1\right),\ \left(0,-2\right),\ \left(\sqrt{3},1\right)"),
    ("y = x^2, y = 2x + 3", [y_ - x**2, y_ - 2 * x - 3], [(-1, 1), (3, 9)], r"\left(x,y\right)=\left(-1,1\right),\ \left(3,9\right)"),
]:
    eq_check(inp, eqs, XY, want, latex)
eq_check("x + y + z = 6, x - y = 1, z = 2", [x + y_ + z_ - 6, x - y_ - 1, z_ - 2], [x, y_, z_], [(Rational(5, 2), Rational(3, 2), 2)],
         r"\left(x,y,z\right)=\left(\frac{5}{2},\frac{3}{2},2\right)")


# 命令（文書 8 の SC2）。答えの LaTeX は手で書き、値が中身と同じことを SymPy で確かめる（文字の式は 3 点で）
def cmd_check(inp, inner, shaped, latex, mark="目標"):
    from sympy import expand as sp_expand
    for pt in [Rational(3, 7), Rational(-5, 3), Rational(11, 4)]:
        a, b = N(inner.subs(x, pt), 30), N(shaped.subs(x, pt), 30)
        assert abs(a - b) < 1e-25 * max(1, abs(a)), (inp, pt, a, b)
    CASES.append(("命令", inp, latex, "-" if inner.free_symbols else num_text(inner), "自作", mark))


for inp, inner, shaped, latex in [
    ("@factor(x^4 - 1)", x**4 - 1, (x - 1) * (x + 1) * (x**2 + 1), r"\left(x-1\right)\left(x+1\right)\left(x^{2}+1\right)"),
    ("@factor(x^2 - 5x + 6)", x**2 - 5 * x + 6, (x - 3) * (x - 2), r"\left(x-3\right)\left(x-2\right)"),
    ("@factor(2x^2 - 8)", 2 * x**2 - 8, 2 * (x - 2) * (x + 2), r"2\left(x-2\right)\left(x+2\right)"),
    ("@factor(x^3 - 1)", x**3 - 1, (x - 1) * (x**2 + x + 1), r"\left(x-1\right)\left(x^{2}+x+1\right)"),
    ("@factor(x^4 + 4)", x**4 + 4, (x**2 - 2 * x + 2) * (x**2 + 2 * x + 2), r"\left(x^{2}-2x+2\right)\left(x^{2}+2x+2\right)"),
    ("@factor(x^2 - 2x + 1)", x**2 - 2 * x + 1, (x - 1) ** 2, r"\left(x-1\right)^{2}"),
    ("@factor(x^3 + x)", x**3 + x, x * (x**2 + 1), r"x\left(x^{2}+1\right)"),
    ("@factor(x^2 + 1)", x**2 + 1, x**2 + 1, r"x^{2}+1"),
    ("@factor((x^2 - 1)/(x^2 + 2x + 1))", (x**2 - 1) / (x**2 + 2 * x + 1), (x - 1) / (x + 1), r"\frac{x-1}{x+1}"),
    ("@factor(2^32 + 1)", Integer(2**32 + 1), Integer(641 * 6700417), r"641\cdot 6700417"),
    ("@factor(360)", Integer(360), Integer(360), r"2^{3}\cdot 3^{2}\cdot 5"),
    ("@factor(1001/12)", Rational(1001, 12), Rational(1001, 12), r"\frac{7\cdot 11\cdot 13}{2^{2}\cdot 3}"),
    ("@expand((x + 1)^3)", (x + 1) ** 3, x**3 + 3 * x**2 + 3 * x + 1, r"x^{3}+3x^{2}+3x+1"),
    ("@expand((x - 2)(x + 3))", (x - 2) * (x + 3), x**2 + x - 6, r"x^{2}+x-6"),
    ("@expand((2x - 1)^2)", (2 * x - 1) ** 2, 4 * x**2 - 4 * x + 1, r"4x^{2}-4x+1"),
    ("@expand((x^2 + x + 1)(x - 1))", (x**2 + x + 1) * (x - 1), x**3 - 1, r"x^{3}-1"),
    ("@apart(x/(x^2 - 3x + 2))", x / (x**2 - 3 * x + 2), 2 / (x - 2) - 1 / (x - 1), r"\frac{2}{x-2}-\frac{1}{x-1}"),
    ("@apart(1/(x^2 - 1))", 1 / (x**2 - 1), 1 / (2 * (x - 1)) - 1 / (2 * (x + 1)), r"\frac{1}{2\left(x-1\right)}-\frac{1}{2\left(x+1\right)}"),
    ("@apart((x^2 + 1)/(x(x - 1)))", (x**2 + 1) / (x * (x - 1)), 1 + 2 / (x - 1) - 1 / x, r"1+\frac{2}{x-1}-\frac{1}{x}"),
    ("@apart(1/(x(x^2 + 1)))", 1 / (x * (x**2 + 1)), 1 / x - x / (x**2 + 1), r"\frac{1}{x}-\frac{x}{x^{2}+1}"),
    ("@apart(1/((x - 1)^2 (x + 1)))", 1 / ((x - 1) ** 2 * (x + 1)), Rational(1, 2) / (x - 1) ** 2 - Rational(1, 4) / (x - 1) + Rational(1, 4) / (x + 1),
     r"\frac{1}{4\left(x+1\right)}+\frac{1}{2\left(x-1\right)^{2}}-\frac{1}{4\left(x-1\right)}"),
]:
    cmd_check(inp, inner, shaped, latex)


# 微分方程式（文書 8 の OD0: 1 階）。答えの LaTeX は手で書き、SymPy で方程式に入れて確かめる:
# 陽の形 y = φ(x, C₁) は φ′ − f(x, φ) を C₁ と x の値の組（実数で定義される所）で 0、陰の形 F(x, y) = C₁ は F_x + F_y f を (x, y) の組で 0。
# 失う解（y = 0 など）も方程式を満たすこと、初期値の特殊解は初期値を通ることも確かめる
_C1, _Y, _t = symbols("C_1 y t")
_ODE_X = [Rational(3, 7), Rational(5, 8), Rational(4, 5), Rational(7, 5), Rational(11, 5), Rational(-2, 3), Rational(-9, 4)]
_ODE_C = [Rational(1, 3), Integer(2), Rational(-5, 7)]
_ODE_Y = [Rational(2, 5), Rational(7, 3), Rational(-3, 4), Rational(5, 2)]


def _ode_real(v):
    v = N(v, 30)
    if v.has(oo, -oo) or v.has(S.ComplexInfinity) or v.has(S.NaN):
        return None
    if not v.is_number or abs(N(sp_im(v), 30)) > 1e-25:
        return None
    return v


def _ode_explicit_ok(inp, f, phi, var):
    """y = phi が y' = f を満たす（C₁ を含めば 3 つの値で）。4 点以上で確かめる"""
    # 実数の文字で微分する（|x| の微分を sign(x) にするため）
    xr = Symbol("xr", real=True)
    phi, f, var = phi.subs(var, xr), f.subs(var, xr), xr
    ok = 0
    for c in (_ODE_C if phi.has(_C1) else [None]):
        p = phi if c is None else phi.subs(_C1, c)
        res = diff(p, var) - f.subs(_Y, p)
        for pt in _ODE_X:
            if _ode_real(p.subs(var, pt)) is None:
                continue
            r = N(res.subs(var, pt), 30)
            assert abs(r) < 1e-20, (inp, c, pt, r)
            ok += 1
    assert ok >= 4, (inp, "確かめられた点が少ない", ok)


def _ode_implicit_ok(inp, f, F, var):
    """F(x, y) = C₁ が y' = f の解の族（F_x + F_y f = 0）。4 点以上で確かめる"""
    xr, yr = Symbol("xr", real=True), Symbol("yr", real=True)
    F, f = F.subs({var: xr, _Y: yr}), f.subs({var: xr, _Y: yr})
    res = (diff(F, xr) + diff(F, yr) * f).subs({xr: var, yr: _Y})
    F, f = F.subs({xr: var, yr: _Y}), f.subs({xr: var, yr: _Y})
    ok = 0
    for a in _ODE_X:
        for b in _ODE_Y:
            if _ode_real(F.subs({var: a, _Y: b})) is None or _ode_real(f.subs({var: a, _Y: b})) is None:
                continue
            r = N(res.subs({var: a, _Y: b}), 30)
            assert abs(r) < 1e-20, (inp, a, b, r)
            ok += 1
    assert ok >= 4, (inp, "確かめられた点が少ない", ok)


def ode_case(inp, f, latex, general=None, implicit=None, singular=(), particular=None, init=None, var=x, source="自作", mark="目標"):
    """f: y' = f(x, y)（y は _Y）。general: 陽の一般解 φ(x, C₁)、implicit: 陰の一般解の F（F = C₁）。
    particular: 特殊解（陽の式、または ("陰", F, 値)）と init = (x₀, y₀)"""
    assert (general is None) != (implicit is None), inp
    if general is not None:
        _ode_explicit_ok(inp, f, general, var)
    else:
        _ode_implicit_ok(inp, f, implicit, var)
    for s in singular:
        _ode_explicit_ok(inp, f, s, var)
    if particular is not None:
        x0, y0 = init
        if isinstance(particular, tuple):
            _, F, val = particular
            _ode_implicit_ok(inp, f, F, var)
            assert abs(N(F.subs({var: x0, _Y: y0}) - val, 30)) < 1e-25, (inp, "初期値を通らない")
        else:
            _ode_explicit_ok(inp, f, particular, var)
            assert abs(N(particular.subs(var, x0) - y0, 30)) < 1e-25, (inp, "初期値を通らない")
    CASES.append(("微分方程式", inp, latex, "-", source, mark))


_y = _Y
_SY = "SymPy（ode）"
# 変数分離形
ode_case("y'=2x y", 2 * x * _y, r"y=C_1e^{x^{2}}", general=_C1 * exp(x**2))
ode_case("y'=y^2", _y**2, r"y=-\frac{1}{x+C_1},\ y=0", general=-1 / (x + _C1), singular=[S.Zero])
ode_case("y'+y=y^2", _y**2 - _y, r"y=\frac{1}{1+C_1e^{x}},\ y=0", general=1 / (1 + _C1 * exp(x)), singular=[S.Zero])
ode_case("y'=y", _y, r"y=C_1e^{x}", general=_C1 * exp(x), source=_SY)
ode_case("y'+y=0", -_y, r"y=C_1e^{-x}", general=_C1 * exp(-x), source=_SY)
ode_case("x y'=y", _y / x, r"y=C_1x", general=_C1 * x, source=_SY)
ode_case("y'+sin(x)=0", -sin(x), r"y=\cos x+C_1", general=cos(x) + _C1, source=_SY)
ode_case("(x^2+1)y'=y^2+1", (_y**2 + 1) / (x**2 + 1), r"y=\tan\left(\arctan x+C_1\right)", general=tan(atan(x) + _C1), source=_SY)
ode_case("y'=tan(x)(y+2)", tan(x) * (_y + 2), r"y=\frac{C_1}{\cos x}-2", general=_C1 / cos(x) - 2, source=_SY)
ode_case("y'=y tan(x)", _y * tan(x), r"y=\frac{C_1}{\cos x}", general=_C1 / cos(x), source=_SY)
ode_case("y'=-x(y+1)", -x * (_y + 1), r"y=C_1e^{-\frac{x^{2}}{2}}-1", general=_C1 * exp(-x**2 / 2) - 1, source=_SY)
ode_case("y'=x/y", x / _y, r"y^{2}=x^{2}+C_1", implicit=_y**2 - x**2)
ode_case("y'=-x/y", -x / _y, r"x^{2}+y^{2}=C_1", implicit=x**2 + _y**2)
ode_case("y'=x y^2", x * _y**2, r"y=-\frac{2}{x^{2}+C_1},\ y=0", general=-2 / (x**2 + _C1), singular=[S.Zero])
ode_case("y'=e^(x-y)", exp(x - _y), r"y=\ln\left(e^{x}+C_1\right)", general=log(exp(x) + _C1))
ode_case("y'=e^(x+y)", exp(x + _y), r"y=-\ln\left(C_1-e^{x}\right)", general=-log(_C1 - exp(x)), source=_SY)
ode_case("y'=1+y^2", 1 + _y**2, r"y=\tan\left(x+C_1\right)", general=tan(x + _C1))
ode_case("y'=y(1-y)", _y * (1 - _y), r"y=\frac{1}{1+C_1e^{-x}},\ y=0", general=1 / (1 + _C1 * exp(-x)), singular=[S.Zero])
ode_case("y'=y^2-1", _y**2 - 1, r"y=\frac{1+C_1e^{2x}}{1-C_1e^{2x}},\ y=-1", general=(1 + _C1 * exp(2 * x)) / (1 - _C1 * exp(2 * x)), singular=[-S.One])
ode_case("x y'+1-y^2=0", (_y**2 - 1) / x, r"y=\frac{1+C_1x^{2}}{1-C_1x^{2}},\ y=-1", general=(1 + _C1 * x**2) / (1 - _C1 * x**2), singular=[-S.One], source=_SY)
ode_case("y'=cos(x)/sin(y)", cos(x) / sin(_y), r"\sin x+\cos y=C_1", implicit=sin(x) + cos(_y))
ode_case("y'=2sqrt(y)", 2 * sqrt(_y), r"\sqrt{y}=x+C_1,\ y=0", implicit=sqrt(_y) - x, singular=[S.Zero])
# 1 階線形
ode_case("y'+y=x", x - _y, r"y=x-1+C_1e^{-x}", general=x - 1 + _C1 * exp(-x))
ode_case("y'-y=e^(2x)", exp(2 * x) + _y, r"y=e^{2x}+C_1e^{x}", general=exp(2 * x) + _C1 * exp(x))
ode_case("y'+2x y=x", x - 2 * x * _y, r"y=\frac{1}{2}+C_1e^{-x^{2}}", general=Rational(1, 2) + _C1 * exp(-x**2))
ode_case("x y'+y=x^2", (x**2 - _y) / x, r"y=\frac{x^{2}}{3}+\frac{C_1}{x}", general=x**2 / 3 + _C1 / x)
ode_case("y'+y tan(x)=1/cos(x)", 1 / cos(x) - _y * tan(x), r"y=\sin x+C_1\cos x", general=sin(x) + _C1 * cos(x))
ode_case("y'-2y=4", 4 + 2 * _y, r"y=C_1e^{2x}-2", general=_C1 * exp(2 * x) - 2)
ode_case("y'=x+y", x + _y, r"y=C_1e^{x}-x-1", general=_C1 * exp(x) - x - 1)
ode_case("y'+y=sin(x)", sin(x) - _y, r"y=\frac{\sin x-\cos x}{2}+C_1e^{-x}", general=(sin(x) - cos(x)) / 2 + _C1 * exp(-x))
ode_case("x y'-2y=x^3", (x**3 + 2 * _y) / x, r"y=x^{3}+C_1x^{2}", general=x**3 + _C1 * x**2)
ode_case("y'=(x+y)/x", (x + _y) / x, r"y=x\ln\left|x\right|+C_1x", general=x * log(Abs(x)) + _C1 * x)
ode_case("y'+(3+2y)/(x+3)=0", -(3 + 2 * _y) / (x + 3), r"y=\frac{C_1}{\left(x+3\right)^{2}}-\frac{3}{2}", general=_C1 / (x + 3) ** 2 - Rational(3, 2), source=_SY)
ode_case("y'=0.5y", _y / 2, r"y=C_1e^{0.5x}", general=_C1 * exp(x / 2))
# ベルヌーイ形
ode_case("y'+y/x=x y^2", x * _y**2 - _y / x, r"y=-\frac{1}{x^{2}+C_1x},\ y=0", general=-1 / (x**2 + _C1 * x), singular=[S.Zero])
ode_case("x y'+y=y^2", (_y**2 - _y) / x, r"y=\frac{1}{1+C_1x},\ y=0", general=1 / (1 + _C1 * x), singular=[S.Zero], source=_SY)
ode_case("y y'=1", 1 / _y, r"y^{2}=2x+C_1", implicit=_y**2 - 2 * x, source=_SY)
ode_case("y'=(x^2+y^2)/(x y)", (x**2 + _y**2) / (x * _y), r"y^{2}=2x^{2}\ln\left|x\right|+C_1x^{2}", implicit=(_y**2 - 2 * x**2 * log(Abs(x))) / x**2)
ode_case("2x y y'=x^2+y^2", (x**2 + _y**2) / (2 * x * _y), r"y^{2}=x^{2}+C_1x", implicit=(_y**2 - x**2) / x, source=_SY)
# 同次形
ode_case("y'=y/x+tan(y/x)", _y / x + tan(_y / x), r"y=x\arcsin\left(C_1x\right)", general=x * asin(_C1 * x))
ode_case("x y'=y+x sin(y/x)", (_y + x * sin(_y / x)) / x, r"y=2x\arctan\left(C_1x\right)", general=2 * x * atan(_C1 * x), source=_SY)
# 完全微分形
ode_case("(2x y+1)+(x^2+2y)y'=0", -(2 * x * _y + 1) / (x**2 + 2 * _y), r"x^{2}y+x+y^{2}=C_1", implicit=x**2 * _y + x + _y**2)
ode_case("2x y+(x^2+y^2)y'=0", -2 * x * _y / (x**2 + _y**2), r"3x^{2}y+y^{3}=C_1", implicit=3 * x**2 * _y + _y**3, source=_SY)
ode_case("cos(y)-(x sin(y)-y^2)y'=0", cos(_y) / (x * sin(_y) - _y**2), r"3x\cos y+y^{3}=C_1", implicit=3 * x * cos(_y) + _y**3, source=_SY)
ode_case("2x+y cos(x)+(2y+sin(x)-sin(y))y'=0", -(2 * x + _y * cos(x)) / (2 * _y + sin(x) - sin(_y)),
         r"x^{2}+y^{2}+y\sin x+\cos y=C_1", implicit=x**2 + _y**2 + _y * sin(x) + cos(_y), source=_SY)
ode_case("(3x y+y^2)+(x^2+x y)y'=0", -(3 * x * _y + _y**2) / (x**2 + x * _y), r"2x^{3}y+x^{2}y^{2}=C_1", implicit=2 * x**3 * _y + x**2 * _y**2)
# 初期値
ode_case("y'+y=x, y(0)=1", x - _y, r"y=x-1+2e^{-x}\quad\left(\text{一般解 }y=x-1+C_1e^{-x}\right)", general=x - 1 + _C1 * exp(-x),
         particular=x - 1 + 2 * exp(-x), init=(0, 1))
ode_case("y'=2x y, y(0)=3", 2 * x * _y, r"y=3e^{x^{2}}\quad\left(\text{一般解 }y=C_1e^{x^{2}}\right)", general=_C1 * exp(x**2), particular=3 * exp(x**2), init=(0, 3))
ode_case("y'=y^2, y(0)=1", _y**2, r"y=\frac{1}{1-x}\quad\left(\text{一般解 }y=-\frac{1}{x+C_1},\ y=0\right)", general=-1 / (x + _C1), singular=[S.Zero],
         particular=1 / (1 - x), init=(0, 1))
ode_case("y'=y^2, y(0)=0", _y**2, r"y=0\quad\left(\text{一般解 }y=-\frac{1}{x+C_1},\ y=0\right)", general=-1 / (x + _C1), singular=[S.Zero],
         particular=S.Zero, init=(0, 0))
ode_case("y'+y/x=1, y(1)=2", 1 - _y / x, r"y=\frac{x}{2}+\frac{3}{2x}\quad\left(\text{一般解 }y=\frac{x}{2}+\frac{C_1}{x}\right)", general=x / 2 + _C1 / x,
         particular=x / 2 + Rational(3, 2) / x, init=(1, 2))
# 特殊解の和は式の表示の順（e^{-x} + 1。一般解は C_1 の項を最後に置くので 1 + C_1e^{-x}）
ode_case("y'=y(1-y), y(0)=1/2", _y * (1 - _y), r"y=\frac{1}{e^{-x}+1}\quad\left(\text{一般解 }y=\frac{1}{1+C_1e^{-x}},\ y=0\right)",
         general=1 / (1 + _C1 * exp(-x)), singular=[S.Zero], particular=1 / (1 + exp(-x)), init=(0, Rational(1, 2)))
ode_case("(2x y+1)+(x^2+2y)y'=0, y(0)=1", -(2 * x * _y + 1) / (x**2 + 2 * _y), r"x^{2}y+x+y^{2}=1\quad\left(\text{一般解 }x^{2}y+x+y^{2}=C_1\right)",
         implicit=x**2 * _y + x + _y**2, particular=("陰", x**2 * _y + x + _y**2, 1), init=(0, 1))
ode_case("x'=-2x, x(0)=5", -2 * _y, r"x=5e^{-2t}\quad\left(\text{一般解 }x=C_1e^{-2t}\right)", general=_C1 * exp(-2 * _t), particular=5 * exp(-2 * _t), init=(0, 5), var=_t)


# 2 階以上の線形・連立（文書 8 の OD1）。答えの LaTeX は厳密値の道の形（同次解を根の順に → 特殊解。積分定数は C_1, C_2, …）。
# SymPy で確かめる: 一般解 φ(x, C_1, …) を、定数の値の組 3 つと x の値 6 つで方程式に入れて 0（30 桁）。
# 定数の数は階数（連立なら状態の数）と同じで、全部が答えに出ること。初期値・境界の条件の特殊解は、方程式と条件を満たすことも確かめる
_CS = symbols("C_1:7")
_ODE_XP = [Rational(3, 7), Rational(5, 8), Rational(4, 5), Rational(7, 5), Rational(11, 5), Rational(13, 4)]


def _eng(src, var=x):
    """厳密値の道のエンジンの文字列（`((C_1*cos(x))+(C_2*sin(x)))`）を SymPy の式に。表の答えの式は、厳密値の道の答えをそのまま SymPy で確かめる"""
    from sympy.parsing.sympy_parser import parse_expr, standard_transformations
    names = {"e": E, "pi": pi, "ln": log, "abs": Abs, "exp": exp, "sqrt": sqrt, "cos": cos, "sin": sin, "tan": tan, "cosh": cosh, "sinh": sinh,
             "arctan": atan, "arcsin": asin, "x": x, "t": _t}
    names.update({f"C_{i + 1}": c for i, c in enumerate(_CS)})
    return parse_expr(src.replace("^", "**"), local_dict=names, transformations=standard_transformations)


def _ode_n_ok(inp, op, phis, var, nconst):
    """phis（成分の式の並び）が op(成分の並び, 変数) = 残りの並び を 0 にする（定数 C_1..C_nconst は 3 組の値で）"""
    xr = Symbol("xr", positive=True)
    # |u| は √(u²) に（2 回微分しても sign の導関数が残らないように。u は実数）
    ps0 = [p.subs(var, xr).replace(Abs, lambda a: sqrt(a**2)) for p in phis]
    used = set().union(*[p.free_symbols for p in ps0]) & set(_CS)
    assert used == set(_CS[:nconst]), (inp, "定数の数が合わない", used)
    ok = 0
    for c in range(3 if nconst else 1):
        cv = {_CS[i]: Rational(i + 2 + c, 3 + 2 * c) for i in range(nconst)}
        ps = [p.subs(cv) for p in ps0]
        res = op(ps, xr)
        for pt in _ODE_XP:
            vals = [_ode_real(p.subs(xr, pt)) for p in ps]
            if any(v is None for v in vals):
                continue
            scale = max([1] + [abs(v) for v in vals])
            for r in res:
                rv = N(r.subs(xr, pt), 30)
                assert abs(rv) < 1e-20 * scale, (inp, cv, pt, rv)
            ok += 1
    assert ok >= 6, (inp, "確かめられた点が少ない", ok)


def ode_n_case(inp, op, latex, general, order, particular=None, conds=(), var=x, source="自作", mark="目標"):
    """1 本の n 階の行。op(u, 変数): 方程式の残り（u は解の候補）。general: 一般解。
    particular: 特殊解と conds = [(微分の回数, 点, 値), …]"""
    _ode_n_ok(inp, lambda ps, v: [op(ps[0], v)], [general], var, order)
    if particular is not None:
        _ode_n_ok(inp, lambda ps, v: [op(ps[0], v)], [particular], var, 0)
        for kk, at, val in conds:
            got = N(diff(particular, var, kk).subs(var, at) - val, 30) if kk else N(particular.subs(var, at) - val, 30)
            assert abs(got) < 1e-25, (inp, "条件を満たさない", kk, at, val)
    CASES.append(("微分方程式", inp, latex, "-", source, mark))


def odesys_case(inp, op, latex, general, particular=None, conds=(), var=_t, source="自作", mark="目標"):
    """連立の行。op(成分の並び, 変数): 方程式の残りの並び。general: 成分ごとの一般解（定数は状態の数だけ）。
    particular: 成分ごとの特殊解と conds = [(成分の番号, 点, 値), …]"""
    nstates = len(set().union(*[g.free_symbols for g in general]) & set(_CS))
    _ode_n_ok(inp, op, general, var, nstates)
    if particular is not None:
        _ode_n_ok(inp, op, particular, var, 0)
        for i, at, val in conds:
            got = N(particular[i].subs(var, at) - val, 30)
            assert abs(got) < 1e-25, (inp, "条件を満たさない", i, at, val)
    CASES.append(("微分方程式", inp, latex, "-", source, mark))


def _split_top(src):
    """括弧の外の , で分ける"""
    out, depth, cur = [], 0, ""
    for ch in src:
        if ch in "([{":
            depth += 1
        elif ch in ")]}":
            depth -= 1
        if ch == "," and depth == 0:
            out.append(cur.strip())
            cur = ""
        else:
            cur += ch
    out.append(cur.strip())
    return out


def _ode_read(inp):
    """行（`y''+2y'+y=0, y(0)=1, y'(0)=0`・`x'=-y, y'=x`）を SymPy で読む:
    (未知関数の並び, 独立変数, 方程式の残りの並び（i 番目の未知関数の k 階の導関数は記号 QQiKk）, 条件 [(未知関数の番号, 階, 点, 値の式の文字列)])"""
    from sympy.parsing.sympy_parser import parse_expr, standard_transformations, implicit_multiplication_application, convert_xor
    parts = _split_top(inp)
    conds = [q for q in parts if re_mod.match(r"^[a-z]'*\(", q)]
    eqs = [q for q in parts if q not in conds]
    unknowns = []
    for q in eqs:
        for u in re_mod.findall(r"(?<![a-z])([a-z])'", q):
            if u not in unknowns:
                unknowns.append(u)
    var = _t if "x" in unknowns else x
    tr = standard_transformations + (implicit_multiplication_application, convert_xor)
    names = {"e": E, "pi": pi, "ln": log, "abs": Abs, "exp": exp, "sqrt": sqrt, "cos": cos, "sin": sin, "tan": tan, "cosh": cosh, "sinh": sinh,
             "x": x, "t": _t}
    res = []
    for q in eqs:
        for u in unknowns:
            for kk in range(4, -1, -1):
                pat = r"(?<![a-z])" + u + "'" * kk + (r"(?!['a-z])" if kk == 0 else r"(?!')")
                q = re_mod.sub(pat, f" (QQ{unknowns.index(u)}K{kk}) ", q)
        lhs, rhs = q.split("=")
        local = dict(names)
        local.update({f"QQ{i}K{kk}": Symbol(f"QQ{i}K{kk}") for i in range(len(unknowns)) for kk in range(5)})
        res.append(parse_expr(lhs, local_dict=local, transformations=tr) - parse_expr(rhs, local_dict=local, transformations=tr))
    cs = []
    for q in conds:
        m = re_mod.match(r"^([a-z])('*)\((.*)\)=(.*)$", q)
        cs.append((unknowns.index(m.group(1)), len(m.group(2)), m.group(3), m.group(4)))
    return unknowns, var, res, cs


def _ode_op(unknowns, res):
    """方程式の残りを、成分の式の並びに入れる関数"""
    indep = _t if "x" in unknowns else x

    def op(ps, v):
        sub = {Symbol(f"QQ{i}K{kk}"): diff(ps[i], v, kk) for i in range(len(unknowns)) for kk in range(5)}
        return [r.xreplace({indep: v}).xreplace(sub) for r in res]
    return op


def ode_row(inp, latex, general, particular=None, source="自作", mark="目標"):
    """行を読んで確かめる（1 本でも連立でも）。general・particular は厳密値の道のエンジンの文字列（連立は成分ごとの並び）"""
    unknowns, var, res, conds = _ode_read(inp)
    op = _ode_op(unknowns, res)
    gen = [_eng(g) for g in (general if isinstance(general, list) else [general])]
    assert len(gen) == len(unknowns), (inp, "成分の数")
    if len(unknowns) == 1:
        order = max(kk for kk in range(5) for r in res if r.has(Symbol(f"QQ0K{kk}")))
        nconst = order
    else:
        nconst = sum(max(kk for kk in range(5) for r in res if r.has(Symbol(f"QQ{i}K{kk}"))) for i in range(len(unknowns)))
    _ode_n_ok(inp, op, gen, var, nconst)
    if particular is not None:
        par = [_eng(g) for g in (particular if isinstance(particular, list) else [particular])]
        _ode_n_ok(inp, op, par, var, 0)
        for i, kk, at, val in conds:
            at_v, val_v = S(at.replace("^", "**")), S(val.replace("^", "**"))
            got = N(diff(par[i], var, kk).subs(var, at_v) - val_v if kk else par[i].subs(var, at_v) - val_v, 30)
            assert abs(got) < 1e-25, (inp, "条件を満たさない", i, kk, at, val)
    CASES.append(("微分方程式", inp, latex, "-", source, mark))


def ode_n_none(inp, latex, reason, source="自作", mark="目標"):
    """厳密値の道で出ない（はずの）行。答えは手で書いて、SymPy の dsolve と照らし合わせない（理由を書く）"""
    assert reason
    CASES.append(("微分方程式", inp, latex, "-", source, mark))


# ラプラス変換（文書 8 の OD1）: $\int_0^\infty e^{-st}f(t)\,dt$ を mpmath の数値積分で 3 点（収束の境 σ の右）、答えと相対 1e-15 で比べる
_s = Symbol("s")


def laplace_case(inp, f, F, latex, sigma=0, source="自作", mark="目標", jumps=(), deltas=()):
    """f(t) と F(s)（変換でも逆変換でも、f が時間の式・F が s の式）。
    jumps: f の段差の位置（ヘヴィサイド関数。数値積分の区間をそこで分ける）。
    deltas: f のデルタ関数の項 c·δ(t − a) の (c, a)。f には含めず、F から c·e^{−as} を引いて比べる。
    SymPy の laplace_transform でも、デルタ関数の項を含めた f の変換が F と同じかを確かめる"""
    import mpmath
    from sympy import lambdify, laplace_transform, DiracDelta, Piecewise, simplify as _simplify
    mpmath.mp.dps = 30
    if jumps or deltas:
        full = f + sum((c * DiracDelta(_t - a) for c, a in deltas), S(0))
        got = laplace_transform(full, _t, _s, noconds=True)
        assert _simplify(got - F) == 0, (inp, got, F)
    rest = F - sum((c * exp(-a * _s) for c, a in deltas), S(0))
    cuts = sorted(set([0, 1, 10] + [float(a) for a in jumps]))
    for s0 in [sigma + 1, sigma + 2, Rational(2 * sigma + 7, 2)]:
        if f == 0:
            break
        fn = lambdify(_t, (f * exp(-s0 * _t)).rewrite(Piecewise), "mpmath")
        val = mpmath.quad(fn, cuts + [mpmath.inf])
        want = mpmath.mpf(str(N(rest.subs(_s, s0), 30)))
        assert abs(val - want) < mpmath.mpf("1e-15") * max(1, abs(want)), (inp, s0, val, want)
    CASES.append(("ラプラス変換", inp, latex, "-", source, mark))

from sympy import gamma as _gamma  # noqa: E402

# 2 階以上・連立の行（ode.tsv）。答えの LaTeX は厳密値の道の形。一般解・特殊解のエンジンの文字列を SymPy で方程式と条件に入れて確かめる。
# 厳密値の道で出ない・形が違う行（目標）は、教科書の形の答えを SymPy で確かめて書く
ode_row("y''+2y'+y=0", r"y=\left(C_1+C_2x\right)e^{-x}", '((C_1*(e)^(((-1)*x)))+(C_2*x*(e)^(((-1)*x))))', source="自作")
ode_row("y''+4y=sin(x)", r"y=C_1\cos 2x+C_2\sin 2x+\frac{\sin x}{3}", '((C_1*cos((2*x)))+(C_2*sin((2*x)))+((1/3)*sin(x)))', source="自作")
ode_row("y''+y=sin(x)", r"y=C_1\cos x+C_2\sin x-\frac{x\cos x}{2}", '((C_1*cos(x))+(C_2*sin(x))+((-1/2)*x*cos(x)))', source="自作")
ode_row("x^2y''-2y=0", r"y=C_1x^{2}+\frac{C_2}{x}", '((C_1*(x)^(2))+(C_2*(x)^((-1))))', source="自作")
ode_row("y''''+y=0", r"y=e^{\frac{\sqrt{2}x}{2}}\left(C_1\cos\left(\frac{\sqrt{2}x}{2}\right)+C_2\sin\left(\frac{\sqrt{2}x}{2}\right)\right)+e^{-\frac{\sqrt{2}x}{2}}\left(C_3\cos\left(\frac{\sqrt{2}x}{2}\right)+C_4\sin\left(\frac{\sqrt{2}x}{2}\right)\right)", '((C_1*(e)^(((1/2)*x*(2)^((1/2))))*cos(((1/2)*x*(2)^((1/2)))))+(C_2*(e)^(((1/2)*x*(2)^((1/2))))*sin(((1/2)*x*(2)^((1/2)))))+(C_3*(e)^(((-1/2)*x*(2)^((1/2))))*cos(((1/2)*x*(2)^((1/2)))))+(C_4*(e)^(((-1/2)*x*(2)^((1/2))))*sin(((1/2)*x*(2)^((1/2))))))', source="自作")
ode_row("y''+2y'=0", r"y=C_1+C_2e^{-2x}", '(C_1+(C_2*(e)^(((-2)*x))))', source="SymPy（ode 2 階以上）")
ode_row("y''-3y'+2y=0", r"y=C_1e^{x}+C_2e^{2x}", '((C_1*(e)^(x))+(C_2*(e)^((2*x))))', source="SymPy（ode 2 階以上）")
ode_row("y'''+y''-6y'=0", r"y=C_1+C_2e^{2x}+C_3e^{-3x}", '(C_1+(C_2*(e)^((2*x)))+(C_3*(e)^(((-3)*x))))', source="SymPy（ode 2 階以上）")
ode_row("6y''-11y'+4y=0", r"y=C_1e^{\frac{x}{2}}+C_2e^{\frac{4x}{3}}", '((C_1*(e)^(((1/2)*x)))+(C_2*(e)^(((4/3)*x))))', source="SymPy（ode 2 階以上）")
ode_row("y''+2y'-y=0", r"y=C_1e^{\left(\sqrt{2}-1\right)x}+C_2e^{\left(-1-\sqrt{2}\right)x}", '((C_1*(e)^((x*((2)^((1/2))+(-1)))))+(C_2*(e)^((x*(((-1)*(2)^((1/2)))+(-1))))))', source="SymPy（ode 2 階以上）")
ode_row("y'''+y''-10y'-6y=0", r"y=C_1e^{\left(\sqrt{2}-2\right)x}+C_2e^{\left(-2-\sqrt{2}\right)x}+C_3e^{3x}", '((C_1*(e)^((x*((2)^((1/2))+(-2)))))+(C_2*(e)^((x*(((-1)*(2)^((1/2)))+(-2)))))+(C_3*(e)^((3*x))))', source="SymPy（ode 2 階以上）")
ode_row("y''''-y'''-4y''+4y'=0", r"y=C_1+C_2e^{x}+C_3e^{2x}+C_4e^{-2x}", '(C_1+(C_2*(e)^(x))+(C_3*(e)^((2*x)))+(C_4*(e)^(((-2)*x))))', source="SymPy（ode 2 階以上）")
ode_row("y''''=0", r"y=C_1+C_2x+C_3x^{2}+C_4x^{3}", '(C_1+(C_2*x)+(C_3*(x)^(2))+(C_4*(x)^(3)))', source="SymPy（ode 2 階以上）")
ode_row("y''+4y'+4y=0", r"y=\left(C_1+C_2x\right)e^{-2x}", '((C_1*(e)^(((-2)*x)))+(C_2*x*(e)^(((-2)*x))))', source="SymPy（ode 2 階以上）")
ode_row("3y'''+5y''+y'-y=0", r"y=C_1e^{\frac{x}{3}}+\left(C_2+C_3x\right)e^{-x}", '((C_1*(e)^(((1/3)*x)))+(C_2*(e)^(((-1)*x)))+(C_3*x*(e)^(((-1)*x))))', source="SymPy（ode 2 階以上）")
ode_row("y'''-6y''+12y'-8y=0", r"y=\left(C_1+C_2x+C_3x^{2}\right)e^{2x}", '((C_1*(e)^((2*x)))+(C_2*x*(e)^((2*x)))+(C_3*(e)^((2*x))*(x)^(2)))', source="SymPy（ode 2 階以上）")
ode_row("y''''+3y'''=0", r"y=C_1+C_2x+C_3x^{2}+C_4e^{-3x}", '(C_1+(C_2*x)+(C_3*(x)^(2))+(C_4*(e)^(((-3)*x))))', source="SymPy（ode 2 階以上）")
ode_row("y''''-2y''=0", r"y=C_1+C_2x+C_3e^{\sqrt{2}x}+C_4e^{-\sqrt{2}x}", '(C_1+(C_2*x)+(C_3*(e)^((x*(2)^((1/2)))))+(C_4*(e)^(((-1)*x*(2)^((1/2))))))', source="SymPy（ode 2 階以上）")
ode_row("y''''+2y'''-11y''-12y'+36y=0", r"y=\left(C_1+C_2x\right)e^{2x}+\left(C_3+C_4x\right)e^{-3x}", '((C_1*(e)^((2*x)))+(C_2*x*(e)^((2*x)))+(C_3*(e)^(((-3)*x)))+(C_4*x*(e)^(((-3)*x))))', source="SymPy（ode 2 階以上）")
ode_row("36y''''-37y''+4y'+5y=0", r"y=C_1e^{-\frac{x}{3}}+C_2e^{\frac{x}{2}}+C_3e^{\frac{5x}{6}}+C_4e^{-x}", '((C_1*(e)^(((-1/3)*x)))+(C_2*(e)^(((1/2)*x)))+(C_3*(e)^(((5/6)*x)))+(C_4*(e)^(((-1)*x))))', source="SymPy（ode 2 階以上）")
ode_row("y''''-8y''+16y=0", r"y=\left(C_1+C_2x\right)e^{2x}+\left(C_3+C_4x\right)e^{-2x}", '((C_1*(e)^((2*x)))+(C_2*x*(e)^((2*x)))+(C_3*(e)^(((-2)*x)))+(C_4*x*(e)^(((-2)*x))))', source="SymPy（ode 2 階以上）")
ode_row("y''-2y'+5y=0", r"y=e^{x}\left(C_1\cos 2x+C_2\sin 2x\right)", '((C_1*(e)^(x)*cos((2*x)))+(C_2*(e)^(x)*sin((2*x))))', source="SymPy（ode 2 階以上）")
ode_row("y''-y'+y=0", r"y=e^{\frac{x}{2}}\left(C_1\cos\left(\frac{\sqrt{3}x}{2}\right)+C_2\sin\left(\frac{\sqrt{3}x}{2}\right)\right)", '((C_1*(e)^(((1/2)*x))*cos(((1/2)*x*(3)^((1/2)))))+(C_2*(e)^(((1/2)*x))*sin(((1/2)*x*(3)^((1/2))))))', source="SymPy（ode 2 階以上）")
ode_row("y''''+5y''+6y=0", r"y=C_1\cos\left(\sqrt{2}x\right)+C_2\sin\left(\sqrt{2}x\right)+C_3\cos\left(\sqrt{3}x\right)+C_4\sin\left(\sqrt{3}x\right)", '((C_1*cos((x*(2)^((1/2)))))+(C_2*sin((x*(2)^((1/2)))))+(C_3*cos((x*(3)^((1/2)))))+(C_4*sin((x*(3)^((1/2))))))', source="SymPy（ode 2 階以上）")
ode_row("y''-4y'+20y=0", r"y=e^{2x}\left(C_1\cos 4x+C_2\sin 4x\right)", '((C_1*(e)^((2*x))*cos((4*x)))+(C_2*(e)^((2*x))*sin((4*x))))', source="SymPy（ode 2 階以上）")
ode_row("y''''+4y''+4y=0", r"y=\left(C_1+C_2x\right)\cos\left(\sqrt{2}x\right)+\left(C_3+C_4x\right)\sin\left(\sqrt{2}x\right)", '((C_1*cos((x*(2)^((1/2)))))+(C_2*x*cos((x*(2)^((1/2)))))+(C_3*sin((x*(2)^((1/2)))))+(C_4*x*sin((x*(2)^((1/2))))))', source="SymPy（ode 2 階以上）")
ode_row("y'''+8y=0", r"y=C_1e^{-2x}+e^{x}\left(C_2\cos\left(\sqrt{3}x\right)+C_3\sin\left(\sqrt{3}x\right)\right)", '((C_1*(e)^(((-2)*x)))+(C_2*(e)^(x)*cos((x*(3)^((1/2)))))+(C_3*(e)^(x)*sin((x*(3)^((1/2))))))', source="SymPy（ode 2 階以上）")
ode_row("y''''+4y''=0", r"y=C_1+C_2x+C_3\cos 2x+C_4\sin 2x", '(C_1+(C_2*x)+(C_3*cos((2*x)))+(C_4*sin((2*x))))', source="SymPy（ode 2 階以上）")
ode_row("y''''+y''+y=0", r"y=e^{\frac{x}{2}}\left(C_1\cos\left(\frac{\sqrt{3}x}{2}\right)+C_2\sin\left(\frac{\sqrt{3}x}{2}\right)\right)+e^{-\frac{x}{2}}\left(C_3\cos\left(\frac{\sqrt{3}x}{2}\right)+C_4\sin\left(\frac{\sqrt{3}x}{2}\right)\right)", '((C_1*(e)^(((1/2)*x))*cos(((1/2)*x*(3)^((1/2)))))+(C_2*(e)^(((1/2)*x))*sin(((1/2)*x*(3)^((1/2)))))+(C_3*(e)^(((-1/2)*x))*cos(((1/2)*x*(3)^((1/2)))))+(C_4*(e)^(((-1/2)*x))*sin(((1/2)*x*(3)^((1/2))))))', source="SymPy（ode 2 階以上）")
ode_row("y''''+4y''+y=0", r"y=C_1\cos\left(\frac{\sqrt{6}-\sqrt{2}}{2}x\right)+C_2\sin\left(\frac{\sqrt{6}-\sqrt{2}}{2}x\right)+C_3\cos\left(\frac{\sqrt{2}+\sqrt{6}}{2}x\right)+C_4\sin\left(\frac{\sqrt{2}+\sqrt{6}}{2}x\right)", '((C_1*cos((x*(((-1/2)*(2)^((1/2)))+((1/2)*(6)^((1/2)))))))+(C_2*sin((x*(((-1/2)*(2)^((1/2)))+((1/2)*(6)^((1/2)))))))+(C_3*cos((x*(((1/2)*(2)^((1/2)))+((1/2)*(6)^((1/2)))))))+(C_4*sin((x*(((1/2)*(2)^((1/2)))+((1/2)*(6)^((1/2))))))))', source="SymPy（ode 2 階以上）")
ode_row("9y''+y=0", r"y=C_1\cos\left(\frac{x}{3}\right)+C_2\sin\left(\frac{x}{3}\right)", '((C_1*cos(((1/3)*x)))+(C_2*sin(((1/3)*x))))', source="SymPy（ode 2 階以上）")
ode_row("9y''=y", r"y=C_1e^{\frac{x}{3}}+C_2e^{-\frac{x}{3}}", '((C_1*(e)^(((1/3)*x)))+(C_2*(e)^(((-1/3)*x))))', source="SymPy（ode 2 階以上）")
ode_row("y''+2y'+3y=0", r"y=e^{-x}\left(C_1\cos\left(\sqrt{2}x\right)+C_2\sin\left(\sqrt{2}x\right)\right)", '((C_1*(e)^(((-1)*x))*cos((x*(2)^((1/2)))))+(C_2*(e)^(((-1)*x))*sin((x*(2)^((1/2))))))', source="SymPy（ode 2 階以上）")
ode_row("y''+3y'+2y=4", r"y=C_1e^{-x}+C_2e^{-2x}+2", '((C_1*(e)^(((-1)*x)))+(C_2*(e)^(((-2)*x)))+2)', source="SymPy（ode 2 階以上）")
ode_row("y''+3y'+2y=12e^x", r"y=C_1e^{-x}+C_2e^{-2x}+2e^{x}", '((C_1*(e)^(((-1)*x)))+(C_2*(e)^(((-2)*x)))+(2*(e)^(x)))', source="SymPy（ode 2 階以上）")
ode_row("y''+3y'+2y=sin(x)", r"y=C_1e^{-x}+C_2e^{-2x}+\frac{\sin x-3\cos x}{10}", '((C_1*(e)^(((-1)*x)))+(C_2*(e)^(((-2)*x)))+((1/10)*sin(x))+((-3/10)*cos(x)))', source="SymPy（ode 2 階以上）")
ode_row("y''+3y'+2y=cos(x)", r"y=C_1e^{-x}+C_2e^{-2x}+\frac{3\sin x+\cos x}{10}", '((C_1*(e)^(((-1)*x)))+(C_2*(e)^(((-2)*x)))+((3/10)*sin(x))+((1/10)*cos(x)))', source="SymPy（ode 2 階以上）")
ode_row("y''+3y'+2y=8+6e^x+2sin(x)", r"y=C_1e^{-x}+C_2e^{-2x}+e^{x}+\frac{\sin x}{5}-\frac{3\cos x}{5}+4", '((C_1*(e)^(((-1)*x)))+(C_2*(e)^(((-2)*x)))+(e)^(x)+((1/5)*sin(x))+((-3/5)*cos(x))+4)', source="SymPy（ode 2 階以上）")
ode_row("y''+y'+y=x^2", r"y=e^{-\frac{x}{2}}\left(C_1\cos\left(\frac{\sqrt{3}x}{2}\right)+C_2\sin\left(\frac{\sqrt{3}x}{2}\right)\right)+x^{2}-2x", '(((-2)*x)+(C_1*(e)^(((-1/2)*x))*cos(((1/2)*x*(3)^((1/2)))))+(C_2*(e)^(((-1/2)*x))*sin(((1/2)*x*(3)^((1/2)))))+(x)^(2))', source="SymPy（ode 2 階以上）")
ode_row("y''-2y'-8y=9x e^x+10e^(-x)", r"y=C_1e^{-2x}+C_2e^{4x}-xe^{x}-2e^{-x}", '((C_1*(e)^(((-2)*x)))+(C_2*(e)^((4*x)))+((-1)*x*(e)^(x))+((-2)*(e)^(((-1)*x))))', source="SymPy（ode 2 階以上）")
ode_row("y''-3y'=2e^(2x)sin(x)", r"y=C_1+C_2e^{3x}-\frac{e^{2x}\left(3\sin x+\cos x\right)}{5}", '(C_1+(C_2*(e)^((3*x)))+((-3/5)*(e)^((2*x))*sin(x))+((-1/5)*(e)^((2*x))*cos(x)))', source="SymPy（ode 2 階以上）")
ode_row("y''''-2y''+y=x-sin(x)", r"y=\left(C_1+C_2x\right)e^{x}+\left(C_3+C_4x\right)e^{-x}+x-\frac{\sin x}{4}", '(x+(C_1*(e)^(x))+(C_2*x*(e)^(x))+(C_3*(e)^(((-1)*x)))+(C_4*x*(e)^(((-1)*x)))+((-1/4)*sin(x)))', source="SymPy（ode 2 階以上）")
ode_row("y''+y'=x^2+2x", r"y=C_1+C_2e^{-x}+\frac{x^{3}}{3}", '(C_1+(C_2*(e)^(((-1)*x)))+((1/3)*(x)^(3)))', source="SymPy（ode 2 階以上）")
ode_row("y''+y'=x+sin(2x)", r"y=C_1+C_2e^{-x}+\frac{x^{2}}{2}-x-\frac{\sin 2x}{5}-\frac{\cos 2x}{10}", '(C_1+((-1)*x)+(C_2*(e)^(((-1)*x)))+((1/2)*(x)^(2))+((-1/5)*sin((2*x)))+((-1/10)*cos((2*x))))', source="SymPy（ode 2 階以上）")
ode_row("y''+y=4x sin(x)", r"y=C_1\cos x+C_2\sin x-x^{2}\cos x+x\sin x", '((C_1*cos(x))+(C_2*sin(x))+(x*sin(x))+((-1)*(x)^(2)*cos(x)))', source="SymPy（ode 2 階以上）")
ode_row("y''+4y=x sin(2x)", r"y=C_1\cos 2x+C_2\sin 2x-\frac{x^{2}\cos 2x}{8}+\frac{x\sin 2x}{16}", '((C_1*cos((2*x)))+(C_2*sin((2*x)))+((1/16)*x*sin((2*x)))+((-1/8)*(x)^(2)*cos((2*x))))', source="SymPy（ode 2 階以上）")
ode_row("y''+2y'+y=x^2e^(-x)", r"y=\left(C_1+C_2x\right)e^{-x}+\frac{x^{4}e^{-x}}{12}", '((C_1*(e)^(((-1)*x)))+(C_2*x*(e)^(((-1)*x)))+((1/12)*(e)^(((-1)*x))*(x)^(4)))', source="SymPy（ode 2 階以上）")
ode_row("y'''+3y''+3y'+y=2e^(-x)-x^2e^(-x)", r"y=\left(C_1+C_2x+C_3x^{2}\right)e^{-x}+\frac{\left(20x^{3}-x^{5}\right)e^{-x}}{60}", '((C_1*(e)^(((-1)*x)))+(C_2*x*(e)^(((-1)*x)))+(C_3*(e)^(((-1)*x))*(x)^(2))+((1/3)*(e)^(((-1)*x))*(x)^(3))+((-1/60)*(e)^(((-1)*x))*(x)^(5)))', source="SymPy（ode 2 階以上）")
ode_row("y''+3y'+2y=e^(-2x)+x^2", r"y=C_1e^{-x}+C_2e^{-2x}+\frac{x^{2}}{2}-xe^{-2x}-\frac{3x}{2}+\frac{7}{4}", '(((-3/2)*x)+(C_1*(e)^(((-1)*x)))+(C_2*(e)^(((-2)*x)))+((-1)*x*(e)^(((-2)*x)))+((1/2)*(x)^(2))+(7/4))', source="SymPy（ode 2 階以上）")
ode_row("y''-3y'+2y=x e^(-x)", r"y=C_1e^{x}+C_2e^{2x}+\frac{\left(6x+5\right)e^{-x}}{36}", '((C_1*(e)^(x))+(C_2*(e)^((2*x)))+((1/6)*x*(e)^(((-1)*x)))+((5/36)*(e)^(((-1)*x))))', source="SymPy（ode 2 階以上）")
ode_row("y''+y'-6y=x+e^(2x)", r"y=C_1e^{2x}+C_2e^{-3x}+\frac{xe^{2x}}{5}-\frac{x}{6}-\frac{1}{36}", '(((-1/6)*x)+(C_1*(e)^((2*x)))+(C_2*(e)^(((-3)*x)))+((1/5)*x*(e)^((2*x)))+(-1/36))', source="SymPy（ode 2 階以上）")
ode_row("y''+y=sin(x)+e^(-x)", r"y=C_1\cos x+C_2\sin x+\frac{-x\cos x+e^{-x}}{2}", '((C_1*cos(x))+(C_2*sin(x))+((-1/2)*x*cos(x))+((1/2)*(e)^(((-1)*x))))', source="SymPy（ode 2 階以上）")
ode_row("y'''-3y''+3y'-y=e^x", r"y=\left(C_1+C_2x+C_3x^{2}\right)e^{x}+\frac{x^{3}e^{x}}{6}", '((C_1*(e)^(x))+(C_2*x*(e)^(x))+(C_3*(e)^(x)*(x)^(2))+((1/6)*(e)^(x)*(x)^(3)))', source="SymPy（ode 2 階以上）")
ode_row("y''+y=1/2+cos(2x)/2", r"y=C_1\cos x+C_2\sin x+\frac{1}{2}-\frac{\cos 2x}{6}", '((C_1*cos(x))+(C_2*sin(x))+((-1/6)*cos((2*x)))+(1/2))', source="SymPy（ode 2 階以上）")
ode_row("y''+y=cos(x)/2-cos(3x)/2", r"y=C_1\cos x+C_2\sin x+\frac{x\sin x}{4}+\frac{\cos 3x}{16}", '((C_1*cos(x))+(C_2*sin(x))+((1/4)*x*sin(x))+((1/16)*cos((3*x))))', source="SymPy（ode 2 階以上）")
ode_row("y''-2y'+y=sin(x)", r"y=\left(C_1+C_2x\right)e^{x}+\frac{\cos x}{2}", '((C_1*(e)^(x))+(C_2*x*(e)^(x))+((1/2)*cos(x)))', source="SymPy（ode 2 階以上）")
ode_row("y''-y=e^(x-1)", r"y=C_1e^{x}+C_2e^{-x}+\frac{xe^{x-1}}{2}", '((C_1*(e)^(x))+(C_2*(e)^(((-1)*x)))+((1/2)*x*(e)^((x+(-1)))))', source="SymPy（ode 2 階以上）")
ode_row("y''+2y'+y=e^(-x)/x", r"y=\left(C_1+C_2x\right)e^{-x}+xe^{-x}\ln\left|x\right|", '((C_1*(e)^(((-1)*x)))+(C_2*x*(e)^(((-1)*x)))+(x*(e)^(((-1)*x))*ln(abs(x))))', source="SymPy（ode 2 階以上）")
ode_row("y''+y=1/(sin(x)cos(x))", r"y=C_1\cos x+C_2\sin x+\sin x\ln\left|\tan\left(\frac{x}{2}\right)\right|-\cos x\ln\left|\frac{1}{\cos x}+\tan x\right|", '((C_1*cos(x))+(C_2*sin(x))+(sin(x)*ln(abs(tan(((1/2)*x)))))+((-1)*cos(x)*ln(abs(((cos(x))^((-1))+tan(x))))))', source="SymPy（ode 2 階以上）")
ode_row("y''+y=tan(x)", r"y=C_1\cos x+C_2\sin x-\cos x\ln\left|\frac{1}{\cos x}+\tan x\right|", '((C_1*cos(x))+(C_2*sin(x))+((-1)*cos(x)*ln(abs(((cos(x))^((-1))+tan(x))))))', source="自作")
ode_row("y''-2y'+y=e^x/x", r"y=\left(C_1+C_2x\right)e^{x}+xe^{x}\ln\left|x\right|", '((C_1*(e)^(x))+(C_2*x*(e)^(x))+(x*(e)^(x)*ln(abs(x))))', source="自作")
ode_row("2x^2y''-3x y'=0", r"y=C_1+C_2x^{\frac{5}{2}}", '(C_1+(C_2*(x)^((5/2))))', source="SymPy（ode 2 階以上）")
ode_row("2x^2y''-5x y'+3y=0", r"y=C_1\sqrt{x}+C_2x^{3}", '((C_1*(x)^((1/2)))+(C_2*(x)^(3)))', source="SymPy（ode 2 階以上）")
ode_row("x^2y''+5x y'+4y=0", r"y=\left(C_1+C_2\ln\left|x\right|\right)\frac{1}{x^{2}}", '((C_1*(x)^((-2)))+(C_2*(x)^((-2))*ln(abs(x))))', source="SymPy（ode 2 階以上）")
ode_row("x^3y'''+x^2y''-6x y'+6y=0", r"y=C_1x+C_2x^{3}+\frac{C_3}{x^{2}}", '((C_1*x)+(C_2*(x)^(3))+(C_3*(x)^((-2))))', source="SymPy（ode 2 階以上）")
ode_row("x^3y'''-12x^2y''+61x y'-125y=0", r"y=\left(C_1+C_2\ln\left|x\right|+C_3\ln^{2}\left|x\right|\right)x^{5}", '((C_1*(x)^(5))+(C_2*(x)^(5)*ln(abs(x)))+(C_3*(x)^(5)*(ln(abs(x)))^(2)))', source="SymPy（ode 2 階以上）")
ode_row("x^2y''+x y'-9y=0", r"y=C_1x^{3}+\frac{C_2}{x^{3}}", '((C_1*(x)^(3))+(C_2*(x)^((-3))))', source="SymPy（ode 2 階以上）")
ode_row("x^2y''+x y'=1", r"y=C_1+C_2\ln\left|x\right|+\frac{\ln^{2}\left|x\right|}{2}", '(C_1+(C_2*ln(abs(x)))+((1/2)*(ln(abs(x)))^(2)))', source="SymPy（ode 2 階以上）")
ode_row("x^2y''-2x y'+2y=x^3", r"y=C_1x+C_2x^{2}+\frac{x^{3}}{2}", '((C_1*x)+(C_2*(x)^(2))+((1/2)*(x)^(3)))', source="SymPy（ode 2 階以上）")
ode_row("x^2y''-2x y'+2y=x^4", r"y=C_1x+C_2x^{2}+\frac{x^{4}}{6}", '((C_1*x)+(C_2*(x)^(2))+((1/6)*(x)^(4)))', source="SymPy（ode 2 階以上）")
ode_row("x^2y''+x y'+4y=1/x", r"y=C_1\cos\left(2\ln\left|x\right|\right)+C_2\sin\left(2\ln\left|x\right|\right)+\frac{1}{5x}", '((C_1*cos((2*ln(abs(x)))))+(C_2*sin((2*ln(abs(x)))))+((1/5)*(x)^((-1))))', source="SymPy（ode 2 階以上）")
ode_row("x^2y''+x y'+y=0", r"y=C_1\cos\left(\ln\left|x\right|\right)+C_2\sin\left(\ln\left|x\right|\right)", '((C_1*cos(ln(abs(x))))+(C_2*sin(ln(abs(x)))))', source="自作")
ode_row("x^2y''-3x y'+4y=0", r"y=\left(C_1+C_2\ln\left|x\right|\right)x^{2}", '((C_1*(x)^(2))+(C_2*(x)^(2)*ln(abs(x))))', source="自作")
ode_row("x^2y''+x y'-y=0", r"y=C_1x+\frac{C_2}{x}", '((C_1*x)+(C_2*(x)^((-1))))', source="自作")
ode_row("y''+y=0, y(0)=1, y'(0)=0", r"y=\cos x\quad\left(\text{一般解 }y=C_1\cos x+C_2\sin x\right)", '((C_1*cos(x))+(C_2*sin(x)))', particular='cos(x)', source="自作")
ode_row("y''+4y=sin(x), y(0)=0, y'(0)=0", r"y=-\frac{\sin 2x}{6}+\frac{\sin x}{3}\quad\left(\text{一般解 }y=C_1\cos 2x+C_2\sin 2x+\frac{\sin x}{3}\right)", '((C_1*cos((2*x)))+(C_2*sin((2*x)))+((1/3)*sin(x)))', particular='(((1/3)*sin(x))+((-1/6)*sin((2*x))))', source="自作")
ode_row("y''+2y'+y=0, y(0)=1, y'(0)=0", r"y=\left(1+x\right)e^{-x}\quad\left(\text{一般解 }y=\left(C_1+C_2x\right)e^{-x}\right)", '((C_1*(e)^(((-1)*x)))+(C_2*x*(e)^(((-1)*x))))', particular='((x*(e)^(((-1)*x)))+(e)^(((-1)*x)))', source="自作")
ode_row("y''-y=0, y(0)=1, y'(0)=0", r"y=\frac{e^{x}}{2}+\frac{e^{-x}}{2}\quad\left(\text{一般解 }y=C_1e^{x}+C_2e^{-x}\right)", '((C_1*(e)^(x))+(C_2*(e)^(((-1)*x))))', particular='(((1/2)*(e)^(x))+((1/2)*(e)^(((-1)*x))))', source="自作")
ode_row("y''+y=0, y(0)=0, y(pi/2)=1", r"y=\sin x\quad\left(\text{一般解 }y=C_1\cos x+C_2\sin x\right)", '((C_1*cos(x))+(C_2*sin(x)))', particular='sin(x)', source="自作")
ode_row("x^2y''-2y=0, y(1)=1, y'(1)=0", r"y=\frac{x^{2}}{3}+\frac{2}{3x}\quad\left(\text{一般解 }y=C_1x^{2}+\frac{C_2}{x}\right)", '((C_1*(x)^(2))+(C_2*(x)^((-1))))', particular='(((2/3)*(x)^((-1)))+((1/3)*(x)^(2)))', source="自作")
ode_row("y''+y=sin(x), y(0)=0, y'(0)=1", r"y=\frac{3\sin x}{2}-\frac{x\cos x}{2}\quad\left(\text{一般解 }y=C_1\cos x+C_2\sin x-\frac{x\cos x}{2}\right)", '((C_1*cos(x))+(C_2*sin(x))+((-1/2)*x*cos(x)))', particular='(((-1/2)*x*cos(x))+((3/2)*sin(x)))', source="自作")
ode_row("y'''-y'=0, y(0)=1, y'(0)=0, y''(0)=1", r"y=\frac{e^{x}}{2}+\frac{e^{-x}}{2}\quad\left(\text{一般解 }y=C_1+C_2e^{x}+C_3e^{-x}\right)", '(C_1+(C_2*(e)^(x))+(C_3*(e)^(((-1)*x))))', particular='(((1/2)*(e)^(x))+((1/2)*(e)^(((-1)*x))))', source="自作")
ode_row("y''+y=0, y(0)=[1,2], y'(0)=0", r"y=C_1\cos x+C_2\sin x", '((C_1*cos(x))+(C_2*sin(x)))', source="自作")
ode_row("x'=x, y'=y", r"x=C_1e^{t},\ y=C_2e^{t}", ['(C_1*(e)^(t))', '(C_2*(e)^(t))'], source="SymPy（連立）")
ode_row("x'=2x, y'=3y", r"x=C_1e^{2t},\ y=C_2e^{3t}", ['(C_1*(e)^((2*t)))', '(C_2*(e)^((3*t)))'], source="SymPy（連立）")
ode_row("x'=-y, y'=x", r"x=C_1\cos t+C_2\sin t,\ y=-C_2\cos t+C_1\sin t", ['((C_1*cos(t))+(C_2*sin(t)))', '((C_1*sin(t))+((-1)*C_2*cos(t)))'], source="SymPy（連立）")
ode_row("x'=-2y, y'=2x", r"x=C_1\cos 2t+C_2\sin 2t,\ y=-C_2\cos 2t+C_1\sin 2t", ['((C_1*cos((2*t)))+(C_2*sin((2*t))))', '((C_1*sin((2*t)))+((-1)*C_2*cos((2*t))))'], source="自作")
ode_row("x'=x+y, y'=x-y", r"x=\left(1-\sqrt{2}\right)C_1e^{-\sqrt{2}t}+\left(1+\sqrt{2}\right)C_2e^{\sqrt{2}t},\ y=C_1e^{-\sqrt{2}t}+C_2e^{\sqrt{2}t}", ['((C_1*(((-1)*(2)^((1/2)))+1)*(e)^(((-1)*t*(2)^((1/2)))))+(C_2*((2)^((1/2))+1)*(e)^((t*(2)^((1/2))))))', '((C_1*(e)^(((-1)*t*(2)^((1/2)))))+(C_2*(e)^((t*(2)^((1/2))))))'], source="SymPy（連立）")
ode_row("x'=x+y, y'=x+y", r"x=-C_1+C_2e^{2t},\ y=C_1+C_2e^{2t}", ['(((-1)*C_1)+(C_2*(e)^((2*t))))', '(C_1+(C_2*(e)^((2*t))))'], source="SymPy（連立）")
ode_row("x'=2x+y, y'=-x+2y", r"x=e^{2t}\left(C_1\cos t+C_2\sin t\right),\ y=e^{2t}\left(C_2\cos t-C_1\sin t\right)", ['((C_1*(e)^((2*t))*cos(t))+(C_2*(e)^((2*t))*sin(t)))', '(((-1)*C_1*(e)^((2*t))*sin(t))+(C_2*(e)^((2*t))*cos(t)))'], source="SymPy（連立）")
ode_row("x'=x+y+9, y'=2x+5y+23", r"x=\left(-2-\sqrt{6}\right)C_1e^{\left(3-\sqrt{6}\right)t}+\left(\sqrt{6}-2\right)C_2e^{\left(3+\sqrt{6}\right)t}-\frac{22}{3},\ y=2C_1e^{\left(3-\sqrt{6}\right)t}+2C_2e^{\left(3+\sqrt{6}\right)t}-\frac{5}{3}", ['((C_1*(((-1)*(6)^((1/2)))+(-2))*(e)^((t*(((-1)*(6)^((1/2)))+3))))+(C_2*((6)^((1/2))+(-2))*(e)^((t*((6)^((1/2))+3))))+(-22/3))', '((2*C_1*(e)^((t*(((-1)*(6)^((1/2)))+3))))+(2*C_2*(e)^((t*((6)^((1/2))+3))))+(-5/3))'], source="SymPy（連立）")
ode_row("x'=y, y'=z, z'=x", r"x=C_1e^{t}+e^{-\frac{t}{2}}\left(C_2\cos\left(\frac{\sqrt{3}t}{2}\right)+C_3\sin\left(\frac{\sqrt{3}t}{2}\right)\right),\ y=C_1e^{t}+e^{-\frac{t}{2}}\left(\frac{\left(\sqrt{3}C_3-C_2\right)\cos\left(\frac{\sqrt{3}t}{2}\right)}{2}-\frac{\left(C_3+\sqrt{3}C_2\right)\sin\left(\frac{\sqrt{3}t}{2}\right)}{2}\right),\ z=C_1e^{t}+e^{-\frac{t}{2}}\left(-\frac{\left(C_2+\sqrt{3}C_3\right)\cos\left(\frac{\sqrt{3}t}{2}\right)}{2}+\frac{\left(\sqrt{3}C_2-C_3\right)\sin\left(\frac{\sqrt{3}t}{2}\right)}{2}\right)", ['((C_1*(e)^(t))+(C_2*(e)^(((-1/2)*t))*cos(((1/2)*t*(3)^((1/2)))))+(C_3*(e)^(((-1/2)*t))*sin(((1/2)*t*(3)^((1/2))))))', '((C_1*(e)^(t))+((((-1/2)*C_2)+((1/2)*C_3*(3)^((1/2))))*(e)^(((-1/2)*t))*cos(((1/2)*t*(3)^((1/2)))))+((((-1/2)*C_3)+((-1/2)*C_2*(3)^((1/2))))*(e)^(((-1/2)*t))*sin(((1/2)*t*(3)^((1/2))))))', '((C_1*(e)^(t))+((((-1/2)*C_2)+((-1/2)*C_3*(3)^((1/2))))*(e)^(((-1/2)*t))*cos(((1/2)*t*(3)^((1/2)))))+((((-1/2)*C_3)+((1/2)*C_2*(3)^((1/2))))*(e)^(((-1/2)*t))*sin(((1/2)*t*(3)^((1/2))))))'], source="自作")
ode_row("x''=-x", r"x=C_1\cos t+C_2\sin t", '((C_1*cos(t))+(C_2*sin(t)))', source="自作")
ode_row("x''=y, y''=x", r"x=-C_1e^{-t}+C_2e^{t}+C_3\cos t+C_4\sin t,\ y=-C_1e^{-t}+C_2e^{t}-C_3\cos t-C_4\sin t", ['(((-1)*C_1*(e)^(((-1)*t)))+(C_2*(e)^(t))+(C_3*cos(t))+(C_4*sin(t)))', '(((-1)*C_1*(e)^(((-1)*t)))+(C_2*(e)^(t))+((-1)*C_3*cos(t))+((-1)*C_4*sin(t)))'], source="自作")
ode_row("x'=-y, y'=x, x(0)=1, y(0)=0", r"x=\cos t,\ y=\sin t\quad\left(\text{一般解 }x=C_1\cos t+C_2\sin t,\ y=-C_2\cos t+C_1\sin t\right)", ['((C_1*cos(t))+(C_2*sin(t)))', '((C_1*sin(t))+((-1)*C_2*cos(t)))'], particular=['cos(t)', 'sin(t)'], source="自作")
ode_row("x'=y, y'=-x+sin(2t)", r"x=C_1\cos t+C_2\sin t-\frac{\sin 2t}{3},\ y=C_2\cos t-C_1\sin t-\frac{2\cos 2t}{3}", ['((C_1*cos(t))+(C_2*sin(t))+((-1/3)*sin((2*t))))', '(((-1)*C_1*sin(t))+(C_2*cos(t))+((-2/3)*cos((2*t))))'], source="自作")
ode_row("x'=3x-4y, y'=x-y", r"x=\left(2C_1+C_2+2C_2t\right)e^{t},\ y=\left(C_1+C_2t\right)e^{t}", ['((2*C_2*t*(e)^(t))+(((2*C_1)+C_2)*(e)^(t)))', '((C_1*(e)^(t))+(C_2*t*(e)^(t)))'], source="自作")
ode_row("x'=-x+y, y'=-y, x(0)=1, y(0)=1", r"x=\left(1+t\right)e^{-t},\ y=e^{-t}\quad\left(\text{一般解 }x=\left(C_1+C_2t\right)e^{-t},\ y=C_2e^{-t}\right)", ['((C_1*(e)^(((-1)*t)))+(C_2*t*(e)^(((-1)*t))))', '(C_2*(e)^(((-1)*t)))'], particular=['((t*(e)^(((-1)*t)))+(e)^(((-1)*t)))', '(e)^(((-1)*t))'], source="自作")
ode_row("x'=x-2y, y'=3x-4y", r"x=2C_1e^{-2t}+C_2e^{-t},\ y=3C_1e^{-2t}+C_2e^{-t}", ['((2*C_1*(e)^(((-2)*t)))+(C_2*(e)^(((-1)*t))))', '((3*C_1*(e)^(((-2)*t)))+(C_2*(e)^(((-1)*t))))'], source="自作")
ode_row("x'=y+z, y'=x+z, z'=x+y", r"x=-\left(C_1+C_2\right)e^{-t}+C_3e^{2t},\ y=C_1e^{-t}+C_3e^{2t},\ z=C_2e^{-t}+C_3e^{2t}", ['((C_3*(e)^((2*t)))+((((-1)*C_1)+((-1)*C_2))*(e)^(((-1)*t))))', '((C_1*(e)^(((-1)*t)))+(C_3*(e)^((2*t))))', '((C_2*(e)^(((-1)*t)))+(C_3*(e)^((2*t))))'], source="自作")
ode_row("x'=4x-y, y'=2x+y", r"x=C_1e^{2t}+C_2e^{3t},\ y=2C_1e^{2t}+C_2e^{3t}", ['((C_1*(e)^((2*t)))+(C_2*(e)^((3*t))))', '((2*C_1*(e)^((2*t)))+(C_2*(e)^((3*t))))'], source="自作")
ode_row("x^2y''-x y'-3y=ln(x)/x", r"y=C_1x^{3}+\frac{C_2}{x}-\frac{\ln^{2}\left|x\right|}{8x}-\frac{\ln\left|x\right|}{16x}", '((C_1*(x)^(3))+(C_2*(x)^((-1)))+((-1/8)*(x)^((-1))*(ln(abs(x)))^(2))+((-1/16)*(x)^((-1))*ln(abs(x))))', source="SymPy（ode 2 階以上）")
ode_row("x^2y''+3x y'-8y=ln(x)^3-ln(x)", r"y=C_1x^{2}+\frac{C_2}{x^{4}}-\frac{3\ln^{2}\left|x\right|}{32}-\frac{\ln^{3}\left|x\right|}{8}-\frac{\ln\left|x\right|}{64}-\frac{7}{256}", '((C_1*(x)^(2))+(C_2*(x)^((-4)))+((-3/32)*(ln(abs(x)))^(2))+((-1/8)*(ln(abs(x)))^(3))+((-1/64)*ln(abs(x)))+(-7/256))', source="SymPy（ode 2 階以上）")
ode_row("x^3y'''-3x^2y''+6x y'-6y=ln(x)", r"y=C_1x+C_2x^{2}+C_3x^{3}-\frac{\ln\left|x\right|}{6}-\frac{11}{36}", '((C_1*x)+(C_2*(x)^(2))+(C_3*(x)^(3))+((-1/6)*ln(abs(x)))+(-11/36))', source="SymPy（ode 2 階以上）")
ode_row("x^2y''-2x y'+2y=ln(x)", r"y=C_1x+C_2x^{2}+\frac{\ln\left|x\right|}{2}+\frac{3}{4}", '((C_1*x)+(C_2*(x)^(2))+((1/2)*ln(abs(x)))+(3/4))', source="SymPy（ode 2 階以上）")
ode_row("y'''-y'=sinh(x)", r"y=C_1+C_2e^{x}+C_3e^{-x}+\frac{x\sinh x}{2}", '(C_1+(C_2*(e)^(x))+(C_3*(e)^(((-1)*x)))+((1/2)*x*sinh(x)))', source="SymPy（ode 2 階以上）")
ode_row("y''-49y=sinh(3x)", r"y=C_1e^{7x}+C_2e^{-7x}-\frac{\sinh 3x}{40}", '((C_1*(e)^((7*x)))+(C_2*(e)^(((-7)*x)))+((-1/40)*sinh((3*x))))', source="SymPy（ode 2 階以上）")
ode_row("y''''+y''=x", r"y=C_1+C_2x+C_3\cos x+C_4\sin x+\frac{x^{3}}{6}", '(C_1+(C_2*x)+(C_3*cos(x))+(C_4*sin(x))+((1/6)*(x)^(3)))', source="自作")
ode_row("x'=x+y, y'=y", r"x=\left(C_1+C_2t\right)e^{t},\ y=C_2e^{t}", ['((C_1*(e)^(t))+(C_2*t*(e)^(t)))', '(C_2*(e)^(t))'], source="自作")
ode_row("y''+y=x sin(x-2)", r"y=C_1\cos x+C_2\sin x+\frac{-x^{2}\cos\left(x-2\right)+x\sin\left(x-2\right)}{4}", 'C_1*cos(x)+C_2*sin(x)-x**2*cos(x-2)/4+x*sin(x-2)/4', source="SymPy（ode 2 階以上）")
ode_row("y''''=1/x", r"y=C_1+C_2x+C_3x^{2}+C_4x^{3}+\frac{x^{3}\ln\left|x\right|}{6}", 'C_1+C_2*x+C_3*x**2+C_4*x**3+x**3*ln(abs(x))/6', source="SymPy（ode 2 階以上）")
ode_row("y''+9y=1/cos(x)", r"y=C_1\cos 3x+C_2\sin 3x+\frac{-x\sin 3x-\cos 3x\ln\left|\cos x\right|+\cos x}{3}", 'C_1*cos(3*x)+C_2*sin(3*x)-x*sin(3*x)/3-cos(3*x)*ln(abs(cos(x)))/3+cos(x)/3', source="SymPy（ode 2 階以上）")
ode_row("x'=y, y'=-x+cos(t)", r"x=C_1\cos t+C_2\sin t+\frac{t\sin t}{2},\ y=C_2\cos t-C_1\sin t+\frac{t\cos t+\sin t}{2}", ['C_1*cos(t)+C_2*sin(t)+t*sin(t)/2', 'C_2*cos(t)-C_1*sin(t)+(t*cos(t)+sin(t))/2'], source="自作")

# ラプラス変換の行（laplace.tsv）: 変換は f → F、逆変換は F → f。どちらも f(t) と F(s) を数値積分で照らし合わせる
laplace_case("@laplace(t)(1)", S(1), 1/_s, r"\frac{1}{s}", sigma=0, source="自作")
laplace_case("@laplace(t)(t)", _t, 1/_s**2, r"\frac{1}{s^{2}}", sigma=0, source="自作")
laplace_case("@laplace(t)(t^2)", _t**2, 2/_s**3, r"\frac{2}{s^{3}}", sigma=0, source="自作")
laplace_case("@laplace(t)(t^3)", _t**3, 6/_s**4, r"\frac{6}{s^{4}}", sigma=0, source="自作")
laplace_case("@laplace(t)(e^(2t))", exp(2*_t), 1/(_s-2), r"\frac{1}{s-2}", sigma=2, source="自作")
laplace_case("@laplace(t)(e^(-3t))", exp(-3*_t), 1/(_s+3), r"\frac{1}{s+3}", sigma=-3, source="自作")
laplace_case("@laplace(t)(t e^t)", _t*exp(_t), 1/(_s-1)**2, r"\frac{1}{\left(s-1\right)^{2}}", sigma=1, source="自作")
laplace_case("@laplace(t)(t^2e^(-3t))", _t**2*exp(-3*_t), 2/(_s+3)**3, r"\frac{2}{\left(s+3\right)^{3}}", sigma=-3, source="自作")
laplace_case("@laplace(t)(sin(2t))", sin(2*_t), 2/(_s**2+4), r"\frac{2}{s^{2}+4}", sigma=0, source="自作")
laplace_case("@laplace(t)(cos(3t))", cos(3*_t), _s/(_s**2+9), r"\frac{s}{s^{2}+9}", sigma=0, source="自作")
laplace_case("@laplace(t)(sinh(2t))", sinh(2*_t), 2/(_s**2-4), r"\frac{2}{s^{2}-4}", sigma=2, source="自作")
laplace_case("@laplace(t)(cosh(t))", cosh(_t), _s/(_s**2-1), r"\frac{s}{s^{2}-1}", sigma=1, source="自作")
laplace_case("@laplace(t)(e^(-2t)cos(3t))", exp(-2*_t)*cos(3*_t), (_s+2)/((_s+2)**2+9), r"\frac{s+2}{\left(s+2\right)^{2}+9}", sigma=-2, source="自作")
laplace_case("@laplace(t)(e^t sin(t))", exp(_t)*sin(_t), 1/((_s-1)**2+1), r"\frac{1}{\left(s-1\right)^{2}+1}", sigma=1, source="自作")
laplace_case("@laplace(t)(t sin(t))", _t*sin(_t), 2*_s/(_s**2+1)**2, r"\frac{2s}{\left(s^{2}+1\right)^{2}}", sigma=0, source="自作")
laplace_case("@laplace(t)(t cos(2t))", _t*cos(2*_t), (_s**2-4)/(_s**2+4)**2, r"\frac{s^{2}-4}{\left(s^{2}+4\right)^{2}}", sigma=0, source="自作")
laplace_case("@laplace(t)(sqrt(t))", sqrt(_t), sqrt(pi)/(2*_s**Rational(3,2)), r"\frac{\sqrt{\pi}}{2s^{\frac{3}{2}}}", sigma=0, source="自作")
laplace_case("@laplace(t)(1/sqrt(t))", 1/sqrt(_t), sqrt(pi)/sqrt(_s), r"\frac{\sqrt{\pi}}{\sqrt{s}}", sigma=0, source="自作")
laplace_case("@laplace(t)(t^(3/2))", _t**Rational(3,2), 3*sqrt(pi)/(4*_s**Rational(5,2)), r"\frac{3\sqrt{\pi}}{4s^{\frac{5}{2}}}", sigma=0, source="自作")
laplace_case("@laplace(t)(3+2t)", 3+2*_t, 3/_s+2/_s**2, r"\frac{2}{s^{2}}+\frac{3}{s}", sigma=0, source="自作")
laplace_case("@laplace(t)(e^(-2t)(cos(3t)+sin(3t)))", exp(-2*_t)*(cos(3*_t)+sin(3*_t)), (_s+5)/((_s+2)**2+9), r"\frac{s+5}{\left(s+2\right)^{2}+9}", sigma=-2, source="自作")
laplace_case("@laplace(t)(sin(t)^2)", sin(_t)**2, 2/(_s*(_s**2+4)), r"\frac{2}{s\left(s^{2}+4\right)}", sigma=0, source="自作")
laplace_case("@laplace(t)(t e^(-t)sin(t))", _t*exp(-_t)*sin(_t), 2*(_s+1)/((_s+1)**2+1)**2, r"\frac{2\left(s+1\right)}{\left(\left(s+1\right)^{2}+1\right)^{2}}", sigma=-1, source="自作")
laplace_case("@laplace(t)(e^(3t)-e^(-t))", exp(3*_t)-exp(-_t), 1/(_s-3)-1/(_s+1), r"\frac{1}{s-3}-\frac{1}{s+1}", sigma=3, source="自作")
laplace_case("@laplace(t)(t^(1/3))", _t**Rational(1,3), _gamma(Rational(4,3))/_s**Rational(4,3), r"\frac{\Gamma\left(\frac{4}{3}\right)}{s^{\frac{4}{3}}}", sigma=0, source="自作")
laplace_case("@laplace(t)(t^3e^(2t))", _t**3*exp(2*_t), 6/(_s-2)**4, r"\frac{6}{\left(s-2\right)^{4}}", sigma=2, source="自作")
laplace_case("@laplace(t)(e^(-t)sinh(2t))", exp(-_t)*sinh(2*_t), 2/((_s+1)**2-4), r"\frac{2}{\left(s+1\right)^{2}-4}", sigma=1, source="自作")
laplace_case("@laplace(t)(t cosh(t))", _t*cosh(_t), (_s**2+1)/(_s**2-1)**2, r"\frac{s^{2}+1}{\left(s^{2}-1\right)^{2}}", sigma=1, source="自作")
laplace_case("@laplace(t)(t^2 sin(t))", _t**2*sin(_t), (6*_s**2-2)/(_s**2+1)**3, r"\frac{2\left(3s^{2}-1\right)}{\left(s^{2}+1\right)^{3}}", sigma=0, source="自作")
laplace_case("@laplace(t)(cos(t)^2)", cos(_t)**2, (_s**2+2)/(_s*(_s**2+4)), r"\frac{s^{2}+2}{s\left(s^{2}+4\right)}", sigma=0, source="自作")
laplace_case("@laplace(t)(sin(t)cos(t))", sin(_t)*cos(_t), 1/(_s**2+4), r"\frac{1}{s^{2}+4}", sigma=0, source="自作")
laplace_case("@ilaplace(s)(1/s)", S(1), 1/_s, r"1", sigma=0, source="自作")
laplace_case("@ilaplace(s)(1/s^2)", _t, 1/_s**2, r"t", sigma=0, source="自作")
laplace_case("@ilaplace(s)(2/(s+3)^3)", _t**2*exp(-3*_t), 2/(_s+3)**3, r"t^{2}e^{-3t}", sigma=-3, source="自作")
laplace_case("@ilaplace(s)(1/(s-2))", exp(2*_t), 1/(_s-2), r"e^{2t}", sigma=2, source="自作")
laplace_case("@ilaplace(s)(1/(s^2+4))", sin(2*_t)/2, 1/(_s**2+4), r"\frac{\sin 2t}{2}", sigma=0, source="自作")
laplace_case("@ilaplace(s)(s/(s^2+9))", cos(3*_t), _s/(_s**2+9), r"\cos 3t", sigma=0, source="自作")
laplace_case("@ilaplace(s)((s+1)/(s^2+4s+13))", exp(-2*_t)*(cos(3*_t)-sin(3*_t)/3), (_s+1)/(_s**2+4*_s+13), r"e^{-2t}\left(\cos 3t-\frac{\sin 3t}{3}\right)", sigma=-2, source="自作")
laplace_case("@ilaplace(s)(1/(s(s+1)))", 1-exp(-_t), 1/(_s*(_s+1)), r"1-e^{-t}", sigma=0, source="自作")
laplace_case("@ilaplace(s)(1/(s^2-1))", sinh(_t), 1/(_s**2-1), r"\sinh t", sigma=1, source="自作")
laplace_case("@ilaplace(s)(s/(s^2-4))", cosh(2*_t), _s/(_s**2-4), r"\cosh 2t", sigma=2, source="自作")
laplace_case("@ilaplace(s)(1/((s+1)(s+2)))", exp(-_t)-exp(-2*_t), 1/((_s+1)*(_s+2)), r"e^{-t}-e^{-2t}", sigma=-1, source="自作")
laplace_case("@ilaplace(s)((2s+3)/(s^2+2s+5))", exp(-_t)*(2*cos(2*_t)+sin(2*_t)/2), (2*_s+3)/(_s**2+2*_s+5), r"e^{-t}\left(2\cos 2t+\frac{\sin 2t}{2}\right)", sigma=-1, source="自作")
laplace_case("@ilaplace(s)(1/(s^2+2))", sin(sqrt(2)*_t)/sqrt(2), 1/(_s**2+2), r"\frac{\sqrt{2}\sin\left(\sqrt{2}t\right)}{2}", sigma=0, source="自作")
laplace_case("@ilaplace(s)(1/s^3)", _t**2/2, 1/_s**3, r"\frac{t^{2}}{2}", sigma=0, source="自作")
laplace_case("@ilaplace(s)(1/(s^2(s+1)))", _t-1+exp(-_t), 1/(_s**2*(_s+1)), r"-1+t+e^{-t}", sigma=0, source="自作")
laplace_case("@ilaplace(s)(1/(s^4-1))", (sinh(_t)-sin(_t))/2, 1/(_s**4-1), r"\frac{\sinh t}{2}-\frac{\sin t}{2}", sigma=1, source="自作")
laplace_case("@ilaplace(s)(5/(s^2+2s+2))", 5*exp(-_t)*sin(_t), 5/(_s**2+2*_s+2), r"5e^{-t}\sin t", sigma=-1, source="自作")
laplace_case("@ilaplace(s)(s/(s^2+1)^2)", _t*sin(_t)/2, _s/(_s**2+1)**2, r"\frac{t\sin t}{2}", sigma=0, source="自作")
laplace_case("@ilaplace(s)(1/(s^2-2s-1))", exp(_t)*sinh(sqrt(2)*_t)/sqrt(2), 1/(_s**2-2*_s-1), r"\frac{\sqrt{2}e^{t}\sinh\left(\sqrt{2}t\right)}{2}", sigma=3, source="自作")
laplace_case("@ilaplace(s)(1/(s^2-4))", sinh(2*_t)/2, 1/(_s**2-4), r"\frac{\sinh 2t}{2}", sigma=2, source="自作")
laplace_case("@ilaplace(s)((3s+1)/((s-1)(s^2+1)))", 2*exp(_t)-2*cos(_t)+sin(_t), (3*_s+1)/((_s-1)*(_s**2+1)), r"2e^{t}-2\cos t+\sin t", sigma=1, source="自作")
laplace_case("@ilaplace(s)(1/(s(s^2+4)))", (1-cos(2*_t))/4, 1/(_s*(_s**2+4)), r"\frac{1}{4}-\frac{\cos 2t}{4}", sigma=0, source="自作")
laplace_case("@ilaplace(s)(1/(s+1)^2)", _t*exp(-_t), 1/(_s+1)**2, r"te^{-t}", sigma=-1, source="自作")
laplace_case("@ilaplace(s)((s-2)/((s-2)^2+9))", exp(2*_t)*cos(3*_t), (_s-2)/((_s-2)**2+9), r"e^{2t}\cos 3t", sigma=2, source="自作")
laplace_case("@ilaplace(s)(6/s^4)", _t**3, 6/_s**4, r"t^{3}", sigma=0, source="自作")
laplace_case("@ilaplace(s)(1/(s^2(s^2+1)))", _t-sin(_t), 1/(_s**2*(_s**2+1)), r"t-\sin t", sigma=0, source="自作")
laplace_case("@ilaplace(s)((s^2+1)/(s^3-s))", -1+cosh(_t)*2, (_s**2+1)/(_s**3-_s), r"-1+2\cosh t", sigma=1, source="自作")
_H = Heaviside
# ヘヴィサイド関数・デルタ関数（文書 8 の OD1 の続き）: 第 2 移動定理・e^{−as} を含む逆変換・分子の次数が分母と同じ逆変換（デルタ関数の項）
laplace_case("@laplace(t)(heaviside(t-2))", _H(_t-2), exp(-2*_s)/_s, r"\frac{e^{-2s}}{s}", sigma=0, jumps=(2,))
laplace_case("@laplace(t)(heaviside(t-2)sin(t-2))", _H(_t-2)*sin(_t-2), exp(-2*_s)/(_s**2+1), r"\frac{e^{-2s}}{s^{2}+1}", sigma=0, jumps=(2,))
laplace_case("@laplace(t)(heaviside(t-1)(t-1)^2)", _H(_t-1)*(_t-1)**2, 2*exp(-_s)/_s**3, r"\frac{2e^{-s}}{s^{3}}", sigma=0, jumps=(1,))
laplace_case("@laplace(t)(heaviside(t-2)t)", _H(_t-2)*_t, exp(-2*_s)*(1/_s**2+2/_s), r"\left(\frac{1}{s^{2}}+\frac{2}{s}\right)e^{-2s}", sigma=0, jumps=(2,))
laplace_case("@laplace(t)(heaviside(t-1)-heaviside(t-3))", _H(_t-1)-_H(_t-3), (exp(-_s)-exp(-3*_s))/_s, r"\frac{e^{-s}}{s}-\frac{e^{-3s}}{s}", sigma=0, jumps=(1, 3))
laplace_case("@laplace(t)(heaviside(t-2)e^(-(t-2)))", _H(_t-2)*exp(-(_t-2)), exp(-2*_s)/(_s+1), r"\frac{e^{-2s}}{s+1}", sigma=0, jumps=(2,))
laplace_case("@laplace(t)(heaviside(t-1)cos(2(t-1)))", _H(_t-1)*cos(2*(_t-1)), _s*exp(-_s)/(_s**2+4), r"\frac{se^{-s}}{s^{2}+4}", sigma=0, jumps=(1,))
laplace_case("@laplace(t)(dirac(t-3))", S(0), exp(-3*_s), r"e^{-3s}", sigma=0, deltas=((1, 3),))
laplace_case("@laplace(t)(e^t dirac(t-2))", S(0), exp(2-2*_s), r"e^{2-2s}", sigma=0, deltas=((exp(2), 2),))
laplace_case("@ilaplace(s)(e^(-2s)/s)", _H(_t-2), exp(-2*_s)/_s, r"\operatorname{H}\left(t-2\right)", sigma=0, jumps=(2,))
laplace_case("@ilaplace(s)(e^(-s)/(s^2+1))", _H(_t-1)*sin(_t-1), exp(-_s)/(_s**2+1), r"\operatorname{H}\left(t-1\right)\sin\left(t-1\right)", sigma=0, jumps=(1,))
laplace_case("@ilaplace(s)(e^(-3s)/(s+1))", _H(_t-3)*exp(3-_t), exp(-3*_s)/(_s+1), r"\operatorname{H}\left(t-3\right)e^{3-t}", sigma=0, jumps=(3,))
laplace_case("@ilaplace(s)((1-e^(-s))/s)", 1-_H(_t-1), (1-exp(-_s))/_s, r"1-\operatorname{H}\left(t-1\right)", sigma=0, jumps=(1,))
laplace_case("@ilaplace(s)(e^(-s)s/(s^2+4))", _H(_t-1)*cos(2*_t-2), _s*exp(-_s)/(_s**2+4), r"\operatorname{H}\left(t-1\right)\cos\left(2t-2\right)", sigma=0, jumps=(1,))
laplace_case("@ilaplace(s)(1)", S(0), S(1), r"\delta\left(t\right)", sigma=0, deltas=((1, 0),))
laplace_case("@ilaplace(s)(e^(-2s))", S(0), exp(-2*_s), r"\delta\left(t-2\right)", sigma=0, deltas=((1, 2),))
laplace_case("@ilaplace(s)(s/(s+1))", -exp(-_t), _s/(_s+1), r"\delta\left(t\right)-e^{-t}", sigma=0, deltas=((1, 0),))
laplace_case("@ilaplace(s)(s^2/(s^2+1))", -sin(_t), _s**2/(_s**2+1), r"\delta\left(t\right)-\sin t", sigma=0, deltas=((1, 0),))
laplace_case("@ilaplace(s)((s+3)/(s+1))", 2*exp(-_t), (_s+3)/(_s+1), r"\delta\left(t\right)+2e^{-t}", sigma=0, deltas=((1, 0),))
laplace_case("@ilaplace(s)(1/(s^3+1))", exp(-_t)/3-exp(_t/2)*(cos(sqrt(3)*_t/2)-sqrt(3)*sin(sqrt(3)*_t/2))/3, 1/(_s**3+1), r"\frac{e^{-t}}{3}+e^{\frac{t}{2}}\left(-\frac{1}{3}\cos\left(\frac{\sqrt{3}t}{2}\right)+\frac{\sqrt{3}\sin\left(\frac{\sqrt{3}t}{2}\right)}{3}\right)", sigma=1, source="自作")


# 弱い所を探して足した目標（2026-12-10）。教科書の型の 162 問を厳密値の道にかけ（`core/examples/exact_probe.rs`）、
# 見つからない・推定になったものの答えを Wolfram 言語（Integrate・Limit・Sum）で求め、ここでも SymPy で 40 桁を照らし合わせる。
# 多くは ∞ で指数と多項式・対数が混ざる極限（文書 8 の LM2。Gruntz）が根で、その極限を使う広義積分も推定に落ちる
_WOLFRAM = "自作（Wolfram で確かめた）"
for inp, f, at in [
    ("@lim(x,∞) (x/(x+1))^x", (x / (x + 1)) ** x, oo), ("@lim(x,∞) ln(x)^2/sqrt(x)", log(x) ** 2 / sqrt(x), oo),
    ("@lim(x,∞) x^2 e^(-x)", x**2 * exp(-x), oo),
]:
    add("極限", inp, limit(f, x, at), source=_WOLFRAM)
add("極限", "@seqlim(n,∞) (1+1/n)^(n^2)/e^n", exp(-Rational(1, 2)), source=_WOLFRAM)
add("極限", "@seqlim(n,∞) n^(1/n)", Integer(1), source=_WOLFRAM)
add("極限", "@seqlim(n,∞) (n!)^(1/n)/n", exp(-1), source=_WOLFRAM)
add("級数", "@sum(k,0,∞) (-1)^k/(2k+1)!", Sum((-1) ** k / factorial(2 * k + 1), (k, 0, oo)).doit(), sin(1), latex=r"\sin 1", source=_WOLFRAM)
for inp, f, a, b, ans, latex in [
    ("@int(x,0,∞) sin(x)^2/x^2", sin(x) ** 2 / x**2, 0, oo, pi / 2, None),
    ("@int(x,0,1) ln(x)/(1+x)", log(x) / (1 + x), 0, 1, -(pi**2) / 12, None),
    ("@int(x,-∞,∞) cos(x)/(x^2+1)", cos(x) / (x**2 + 1), -oo, oo, pi / E, r"\frac{\pi}{e}"),
    ("@int(x,0,∞) x e^(-x^2)", x * exp(-x**2), 0, oo, Rational(1, 2), None),
    ("@int(x,0,∞) x^2 e^(-x^2)", x**2 * exp(-x**2), 0, oo, sqrt(pi) / 4, None),
    ("@int(x,0,∞) e^(-x) sin(x)", exp(-x) * sin(x), 0, oo, Rational(1, 2), None),
    ("@int(x,0,∞) e^(-2x) cos(3x)", exp(-2 * x) * cos(3 * x), 0, oo, Rational(2, 13), None),
    ("@int(x,0,∞) ln(x)/(1+x^2)", log(x) / (1 + x**2), 0, oo, Integer(0), None),
    ("@int(x,0,1) ln(1+x)/x", log(1 + x) / x, 0, 1, pi**2 / 12, None),
    ("@int(x,0,1) ln(x)^2", log(x) ** 2, 0, 1, Integer(2), None),
]:
    # SymPy 1.13.3 の integrate は ln(x)/(1+x) の 0〜1 に虚部 4.355i の付いた値を返す（間違い）。その行は数値の積分（mpmath）で照らし合わせる
    prob = Integral(f, (x, a, b)) if inp == "@int(x,0,1) ln(x)/(1+x)" else integrate(f, (x, a, b))
    add("積分", inp, prob, ans, latex=latex, source=_WOLFRAM)
# 複素数の三角関数は cosh・sinh に開く（今は式のまま返る）
add("複素", "cos(i)", cos(I), cosh(1), latex=r"\cosh 1", source=_WOLFRAM)
add("複素", "sin(π/4+i)", sin(pi / 4 + I), sqrt(2) * cosh(1) / 2 + I * sqrt(2) * sinh(1) / 2,
    latex=r"\frac{\sqrt{2}\cosh 1}{2}+\frac{\sqrt{2}\sinh 1}{2}i", source=_WOLFRAM)

# 2 回目（2026-12-10）: 126 問を厳密値の道にかけ、見つかった・推定の値を Wolfram の数値と全部比べた（値の間違いは 0）。
# 見つからない・推定・式のまま返るもの（形が弱い）を目標に足す。答えの形は Wolfram（RootReduce・ComplexExpand など）で求めた
for area, inp, prob, ans, latex in [
    ("学校", "cbrt(26+15sqrt(3))", real_root(26 + 15 * sqrt(3), 3), 2 + sqrt(3), None),
    ("学校", "cbrt(2+sqrt(5))+cbrt(2-sqrt(5))", real_root(2 + sqrt(5), 3) - real_root(sqrt(5) - 2, 3), Integer(1), None),
    ("学校", "sin(2arccos(1/3))", sin(2 * acos(Rational(1, 3))), 4 * sqrt(2) / 9, None),
    ("学校", "arctan(1/2)+arctan(1/3)", atan(Rational(1, 2)) + atan(Rational(1, 3)), pi / 4, None),
    ("学校", "arctan(2)+arctan(3)", atan(2) + atan(3), 3 * pi / 4, None),
    ("学校", "sinh(ln(2))", sinh(log(2)), Rational(3, 4), None),
    ("学校", "tanh(ln(3))", tanh(log(3)), Rational(4, 5), None),
    ("学校", "arcsinh(1)", log(1 + sqrt(2)), log(1 + sqrt(2)), r"\ln\left(1+\sqrt{2}\right)"),
    ("複素", "ln(1+i)", log(1 + I), log(2) / 2 + I * pi / 4, r"\frac{\ln 2}{2}+\frac{\pi}{4}i"),
    ("複素", "ln(-e)", log(-E), 1 + I * pi, r"1+\pi i"),
    ("離散", "lcm(12,18,30)", Integer(ilcm(12, 18, 30)), Integer(180), None),
    ("積分", "@int(x,0,3) floor(x)", Integer(0 + 1 + 2), Integer(3), None),
    ("積分", "@int(x,0,1) arctan(x)^2", Integral(atan(x) ** 2, (x, 0, 1)), pi**2 / 16 + pi * log(2) / 4 - Catalan,
     r"\frac{\pi^{2}}{16}+\frac{\pi\ln 2}{4}-G"),
    ("積分", "@int(x,-∞,∞) e^(-x^2+2x)", Integral(exp(-x**2 + 2 * x), (x, -oo, oo)), E * sqrt(pi), r"\sqrt{\pi}e"),
    ("積分", "@int(x,0,π/2) ln(sin(x))", Integral(log(sin(x)), (x, 0, pi / 2)), -pi * log(2) / 2, r"-\frac{\pi\ln 2}{2}"),
    ("積分", "@int(x,0,∞) x^5 e^(-x^2)", Integral(x**5 * exp(-x**2), (x, 0, oo)), Integer(1), None),
    ("積分", "@int(x,0,1) 1/sqrt(x(1-x))", Integral(1 / sqrt(x * (1 - x)), (x, 0, 1)), pi, None),
    ("積分", "@int(x,0,∞) 1/(e^x+e^(-x))", Integral(1 / (exp(x) + exp(-x)), (x, 0, oo)), pi / 4, None),
    ("積分", "@int(x,0,∞) x/(e^x-1)", Integral(x / (exp(x) - 1), (x, 0, oo)), pi**2 / 6, None),
    ("極限", "@lim(x,∞) ((x+1)/(x-1))^x", limit(((x + 1) / (x - 1)) ** x, x, oo), exp(2), None),
    ("極限", "@lim(x,0) x^2 sin(1/x)", limit(x**2 * sin(1 / x), x, 0), Integer(0), None),
    ("極限", "@lim(x,∞) sin(x)/x", limit(sin(x) / x, x, oo), Integer(0), None),
    ("極限", "@lim(x,∞) (cbrt(x^3+x^2)-x)", limit(real_root(x**3 + x**2, 3) - x, x, oo), Rational(1, 3), None),
    ("級数", "@sum(k,0,∞) (-1)^k/(2k)!", Sum((-1) ** k / factorial(2 * k), (k, 0, oo)), cos(1), r"\cos 1"),
    ("級数", "@sum(k,2,∞) ln(1-1/k^2)", Sum(log(1 - 1 / k**2), (k, 2, 400000)), -log(2), None),
    ("級数", "@sum(k,1,∞) 1/(k^2 2^k)", Sum(1 / (k**2 * 2**k), (k, 1, oo)), pi**2 / 12 - log(2) ** 2 / 2,
     r"\frac{\pi^{2}}{12}-\frac{\ln^{2} 2}{2}"),
    ("級数", "@sum(k,1,∞) arctan(1/(2k^2))", Sum(atan(1 / (2 * k**2)), (k, 1, oo)), pi / 4, None),
    ("級数", "@sum(k,0,∞) (-π^2)^k/(2k+1)!", Sum((-pi**2) ** k / factorial(2 * k + 1), (k, 0, oo)), Integer(0), None),
]:
    if inp == "@sum(k,2,∞) ln(1-1/k^2)":
        # 部分和は ln((n+1)/(2n)) で、40 桁では打ち切れないので、望遠鏡の閉じた形の極限で照らし合わせる
        prob = limit(log((x + 1) / (2 * x)), x, oo)
    if inp == "@sum(k,0,∞) (-π^2)^k/(2k+1)!":
        # SymPy 1.13.3 の N は、この和を項の打ち消し合いで 0.047 と間違える（本当は sin π / π = 0。Wolfram も 0）。閉じた形で照らし合わせる
        prob = sin(pi) / pi
    add(area, inp, prob, ans, latex=latex, source=_WOLFRAM)


# ∞ までの積（文書 8 の LM5。2026-12-11）。SymPy 1.13.3 の Product(…).doit() は遅い・閉じないので、問題の値は
# Wolfram 言語の Product で求めた閉じた形（ウォリスの積・望遠鏡・sin の積公式 Π(1 − z²/k²) = sin(πz)/(πz)）
for inp, value, latex in [
    ("@prod(k,1,∞) 4k^2/(4k^2-1)", pi / 2, None),
    ("@prod(k,2,∞) (1-1/k^2)", Rational(1, 2), None),
    ("@prod(k,1,∞) (1-1/(k+1)^2)", Rational(1, 2), None),
    ("@prod(k,1,∞) (1+1/(k(k+2)))", Integer(2), None),
    ("@prod(k,0,∞) (k+1)(k+3)/(k+2)^2", Rational(1, 2), None),
    ("@prod(k,2,∞) (k^3-1)/(k^3+1)", Rational(2, 3), None),
    ("@prod(k,1,∞) (1-1/(4k^2))", 2 / pi, r"\frac{2}{\pi}"),
    ("@prod(k,1,∞) (1-1/(9k^2))", 3 * sqrt(3) / (2 * pi), r"\frac{3\sqrt{3}}{2\pi}"),
    ("@prod(k,1,∞) (1-1/(16k^2))", 2 * sqrt(2) / pi, r"\frac{2\sqrt{2}}{\pi}"),
    ("@prod(k,1,∞) (k+1/3)(k+5/3)/((k+2/3)(k+4/3))", Rational(4, 5), None),
    ("@prod(k,1,∞) (1+1/k^2)", sinh(pi) / pi, r"\frac{\sinh\pi}{\pi}"),
]:
    add("級数", inp, value, latex=latex, source=_WOLFRAM)
add_not_exist("級数", "@prod(k,1,∞) (1+1/k)", "部分積は k + 1 で ∞ に発散")
add_not_exist("級数", "@prod(k,2,∞) (1-1/k)", "部分積は 1/k で 0 に発散")


REQUIRED_FILE = Path(__file__).with_name("required.txt")


def write():
    # 厳密値の道で正しい形が出るようになった行は「必須」（外れたらテストが落ちる）。一覧は core/tests/exact.rs が書き出す（EXACT_DUMP）
    required = set(REQUIRED_FILE.read_text().splitlines()) if REQUIRED_FILE.exists() else set()
    rows = []
    for area, inp, latex, approx, source, mark in CASES:
        if inp in required and mark == "目標":
            mark = "必須"
        rows.append((area, inp, latex, approx, source, mark))
    by_area = {}
    for row in rows:
        by_area.setdefault(row[0], []).append(row)
    names = {"論理": "logic", "学校": "school", "複素": "complex", "離散": "discrete", "線形": "linear", "微分": "derivative",
             "極限": "limits", "級数": "series", "積分": "integrals", "不定積分": "antiderivatives", "方程式": "equations", "命令": "commands",
             "固有値": "eigen", "微分方程式": "ode", "ラプラス変換": "laplace", "ベクトル解析": "vector"}
    files = {}
    for area, rows in by_area.items():
        lines = ["# 入力\t期待する答え（LaTeX）\t近似値\t分野\t出典\t印  （tools/exact/cases.py が作る。手で直さない）"]
        for area_, inp, latex, approx, source, mark in rows:
            lines.append("\t".join([inp, latex, approx, area_, source, mark]))
        files[OUT / f"{names[area]}.tsv"] = "\n".join(lines) + "\n"
    return files


def main():
    files = write()
    check = "--check" in sys.argv
    bad = False
    for path, text in files.items():
        if check:
            if not path.exists() or path.read_text() != text:
                print(f"食い違い: {path}")
                bad = True
        else:
            path.parent.mkdir(parents=True, exist_ok=True)
            path.write_text(text)
    print(f"{len(CASES)} 問（{len(files)} ファイル）")
    sys.exit(1 if bad else 0)


if __name__ == "__main__":
    main()
