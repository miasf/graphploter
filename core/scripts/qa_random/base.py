"""検算（微分方程式・漸化式・確率・統計）の台本の共通の部品: 組の登録・LaTeX の書き方・正誤の対。

答えは、どれもエンジンと別の方法で出す: mpmath の高い精度の数値解・厳密な分数の総当たり・数値積分。
"""
import random
from fractions import Fraction as F

import mpmath as mp

mp.mp.dps = 25
R = random.Random()
GROUPS = {}


def group(f):
    GROUPS[f.__name__] = f
    return f


def tf(v):
    return "真" if v else "偽"


def m(q):
    q = F(q)
    return mp.mpf(q.numerator) / q.denominator


def num(q):
    q = F(q)
    if q.denominator == 1:
        return str(q.numerator)
    return ("-" if q < 0 else "") + r"\frac{%d}{%d}" % (abs(q.numerator), q.denominator)


def dec(q):
    """小数で終わる分数の小数の書き方"""
    return ("%.6f" % float(q)).rstrip("0").rstrip(".")


def coef(c, body):
    """係数つきの項（1 は書かない、0 は空）"""
    c = F(c)
    return "" if c == 0 else body if c == 1 else "-" + body if c == -1 else num(c) + (r"\cdot " if body[0].isdigit() else "") + body


def add(*terms):
    """項を + でつなぐ（負の項は - で）"""
    out = ""
    for t in terms:
        if t in ("", "0"):
            continue
        out += t if not out or t.startswith("-") else "+" + t
    return out or "0"


def val(v):
    """期待の欄: 分数はそのまま、mpmath の数は 18 桁"""
    return str(v) if isinstance(v, (int, F, str)) else mp.nstr(mp.mpf(v), 18)


def off(q):
    """少しだけ違う値"""
    q = F(q)
    # 分母の大きい値は、丸めの幅（1e-9）より離す
    d = q.denominator if q.denominator < 10_000 else 997
    return q + R.choice([F(1, d), F(-1, d), F(1, d + 1)])


def pair(defs, left, right, wrong=None):
    """値の行と、正しい等式・少しだけ違う等式（right は分数）"""
    yield defs, left, val(right)
    yield defs, f"{left}={num(right)}", "真"
    yield defs, f"{left}={num(off(right) if wrong is None else wrong)}", "偽"


def claims(defs, left, right, wrong):
    """LaTeX どうしの等式の対"""
    yield defs, f"{left}={right}", "真"
    yield defs, f"{left}={wrong}", "偽"


def between(defs, left, want):
    """無理数の値を、0.01 刻みの分数で上下から挟む不等式の対"""
    lo = F(int(mp.floor(want * 100)), 100)
    if abs(want * 100 - mp.nint(want * 100)) > 1e-6:
        yield defs, f"{left}>{num(lo)}", "真"
        yield defs, f"{left}>{num(lo + F(1, 100))}", "偽"


def small(lo=-3, hi=3, zero=False):
    return R.choice([v for v in range(lo, hi + 1) if v or zero])
