"""特殊関数の精度の表の参照値を作る（docs/plan-performance.md の N10）。

関数ごとに 200 点: 実数 50 点（[-20, 20]。定義域が正の関数は (0, 40]）・複素数 150 点
（|z| <= 20 の円板に一様に 120 点、実軸・虚軸の近く |Im z| < 0.1 または |Re z| < 0.1 に 30 点）。種は固定。
パラメータを取る関数は、整数と整数でない値を交互に使う。mpmath を 40 桁で計算し、倍精度に丸めて
core/tests/data/special_n10.inc に書く。参照値が有限でない点・|f| < 1e-280 の点・計算に 3 秒を超えた点は入れない。

実行: pip install mpmath && python3 tools/special-ref/make_n10.py
"""

import math
import os
import random
import signal

import mpmath as mp

mp.mp.dps = 40


def sph_j(n, z):
    return mp.sqrt(mp.pi / (2 * z)) * mp.besselj(n + mp.mpf(1) / 2, z)


def sph_y(n, z):
    return mp.sqrt(mp.pi / (2 * z)) * mp.bessely(n + mp.mpf(1) / 2, z)


def dawson(z):
    return mp.sqrt(mp.pi) / 2 * mp.exp(-z * z) * mp.erfi(z)


# (表の名前, 式の雛形（{z} に点、{p} にパラメータ）, mpmath の関数 (p, z), パラメータの値, 定義域が正か)
# 計算エンジンの定義は mpmath と同じ（楕円積分は引数 m、フレネル積分は sin(πt²/2) の形、ガンマの正則化は P・Q）
FUNCS = [
    ("gamma", "gamma({z})", lambda p, z: mp.gamma(z), [None], False),
    ("loggamma", "loggamma({z})", lambda p, z: mp.loggamma(z), [None], False),
    ("digamma", "digamma({z})", lambda p, z: mp.digamma(z), [None], False),
    ("polygamma", "polygamma({p}, {z})", lambda p, z: mp.polygamma(p, z), [1, 3], False),
    ("gammaP", "gammaP({p}, {z})", lambda p, z: mp.gammainc(p, 0, z, regularized=True), [2, 2.5], False),
    ("gammaQ", "gammaQ({p}, {z})", lambda p, z: mp.gammainc(p, z, mp.inf, regularized=True), [2, 2.5], False),
    ("beta", "beta({z}, {p})", lambda p, z: mp.beta(z, p), [2, 2.5], False),
    ("betaRegularized", "betaRegularized({z}, {p}, 1.5)", lambda p, z: mp.betainc(p, 1.5, 0, z, regularized=True), [2, 2.5], False),
    ("zeta", "zeta({z})", lambda p, z: mp.zeta(z), [None], False),
    ("polylog", "polylog({p}, {z})", lambda p, z: mp.polylog(p, z), [2, 3], False),
    ("dirichletEta", "dirichletEta({z})", lambda p, z: mp.altzeta(z), [None], False),
    ("erf", "erf({z})", lambda p, z: mp.erf(z), [None], False),
    ("erfc", "erfc({z})", lambda p, z: mp.erfc(z), [None], False),
    ("erfi", "erfi({z})", lambda p, z: mp.erfi(z), [None], False),
    ("dawson", "dawson({z})", lambda p, z: dawson(z), [None], False),
    ("fresnelS", "fresnelS({z})", lambda p, z: mp.fresnels(z), [None], False),
    ("fresnelC", "fresnelC({z})", lambda p, z: mp.fresnelc(z), [None], False),
    ("Ei", "Ei({z})", lambda p, z: mp.ei(z), [None], False),
    ("En", "En({p}, {z})", lambda p, z: mp.expint(p, z), [1, 2.5], False),
    ("li", "li({z})", lambda p, z: mp.li(z), [None], True),
    ("Si", "Si({z})", lambda p, z: mp.si(z), [None], False),
    ("Ci", "Ci({z})", lambda p, z: mp.ci(z), [None], True),
    ("Shi", "Shi({z})", lambda p, z: mp.shi(z), [None], False),
    ("Chi", "Chi({z})", lambda p, z: mp.chi(z), [None], True),
    ("besselJ", "besselJ({p}, {z})", lambda p, z: mp.besselj(p, z), [1, 2.3], False),
    ("besselY", "besselY({p}, {z})", lambda p, z: mp.bessely(p, z), [1, 2.3], True),
    ("besselI", "besselI({p}, {z})", lambda p, z: mp.besseli(p, z), [1, 2.3], False),
    ("besselK", "besselK({p}, {z})", lambda p, z: mp.besselk(p, z), [1, 2.3], True),
    ("hankelH1", "hankelH1({p}, {z})", lambda p, z: mp.hankel1(p, z), [1, 2.3], True),
    ("hankelH2", "hankelH2({p}, {z})", lambda p, z: mp.hankel2(p, z), [1, 2.3], True),
    ("sphericalJ", "sphericalJ({p}, {z})", lambda p, z: sph_j(p, z), [0, 2], True),
    ("sphericalY", "sphericalY({p}, {z})", lambda p, z: sph_y(p, z), [0, 2], True),
    ("airyAi", "airyAi({z})", lambda p, z: mp.airyai(z), [None], False),
    ("airyBi", "airyBi({z})", lambda p, z: mp.airybi(z), [None], False),
    ("airyAiPrime", "airyAiPrime({z})", lambda p, z: mp.airyai(z, derivative=1), [None], False),
    ("airyBiPrime", "airyBiPrime({z})", lambda p, z: mp.airybi(z, derivative=1), [None], False),
    ("legendreP", "legendreP({p}, {z})", lambda p, z: mp.legendre(p, z), [3, 2.5], False),
    ("hermiteH", "hermiteH({p}, {z})", lambda p, z: mp.hermite(p, z), [5, 2.5], False),
    ("laguerreL", "laguerreL({p}, {z})", lambda p, z: mp.laguerre(p, 0, z), [4, 2.5], False),
    ("chebyshevT", "chebyshevT({p}, {z})", lambda p, z: mp.chebyt(p, z), [5, 2.5], False),
    ("chebyshevU", "chebyshevU({p}, {z})", lambda p, z: mp.chebyu(p, z), [5, 2.5], False),
    ("gegenbauerC", "gegenbauerC({p}, 1.5, {z})", lambda p, z: mp.gegenbauer(p, 1.5, z), [3, 2.5], False),
    ("jacobiP", "jacobiP({p}, 0.5, 1.5, {z})", lambda p, z: mp.jacobi(p, 0.5, 1.5, z), [3, 2.5], False),
    ("sphericalHarmonicY", "sphericalHarmonicY(3, {p}, {z}, 0.7)", lambda p, z: mp.spherharm(3, p, z, 0.7), [1, 2], False),
    ("hyp0F1", "hyp0F1({p}, {z})", lambda p, z: mp.hyp0f1(p, z), [2, 1.5], False),
    ("hyp1F1", "hyp1F1(0.5, {p}, {z})", lambda p, z: mp.hyp1f1(0.5, p, z), [2, 1.5], False),
    ("hyp2F1", "hyp2F1(0.5, 1.5, {p}, {z})", lambda p, z: mp.hyp2f1(0.5, 1.5, p, z), [3, 2.5], False),
    ("hypU", "hypU(0.5, {p}, {z})", lambda p, z: mp.hyperu(0.5, p, z), [2, 1.5], True),
    ("ellipticK", "ellipticK({z})", lambda p, z: mp.ellipk(z), [None], False),
    ("ellipticE", "ellipticE({z})", lambda p, z: mp.ellipe(z), [None], False),
    ("ellipticF", "ellipticF({z}, {p})", lambda p, z: mp.ellipf(z, p), [0.3, 0.8], False),
    ("ellipticPi", "ellipticPi({z}, {p})", lambda p, z: mp.ellippi(z, p), [0.3, 0.8], False),
    ("jacobiSN", "jacobiSN({z}, {p})", lambda p, z: mp.ellipfun("sn", z, m=p), [0.3, 0.8], False),
    ("jacobiCN", "jacobiCN({z}, {p})", lambda p, z: mp.ellipfun("cn", z, m=p), [0.3, 0.8], False),
    ("jacobiDN", "jacobiDN({z}, {p})", lambda p, z: mp.ellipfun("dn", z, m=p), [0.3, 0.8], False),
    ("lambertW", "lambertW({z})", lambda p, z: mp.lambertw(z), [None], False),
]

# 計算エンジンの点を検査用に持つ追加の点（plan-performance.md 1.2 の表 5 で悪かった所）
EXTRA = {
    "besselY": [(1, complex(8.91, 0))],
    "besselK": [(1, complex(0.42, -9.58))],
}


def num(x):
    """計算エンジンが読める小数（指数の形を使わない。4 桁に丸めた値なので repr は指数にならない）"""
    s = repr(float(x))
    assert "e" not in s, s
    return s


def arg(z):
    if z.imag == 0:
        return num(z.real) if z.real >= 0 else f"({num(z.real)})"
    sign = "+" if z.imag >= 0 else "-"
    return f"({num(z.real)}{sign}{num(abs(z.imag))}*i)"


def param(p):
    return num(p) if isinstance(p, float) else str(p)


def points(rng, positive):
    r4 = lambda v: round(v, 4)
    pts = []
    for _ in range(50):
        pts.append(complex(r4(rng.uniform(1e-4, 40.0) if positive else rng.uniform(-20.0, 20.0)), 0.0))
    for _ in range(120):
        rho, th = 20.0 * math.sqrt(rng.random()), rng.uniform(0, 2 * math.pi)
        pts.append(complex(r4(rho * math.cos(th)), r4(rho * math.sin(th))))
    for k in range(30):
        a, b = rng.uniform(-20.0, 20.0), rng.uniform(-0.1, 0.1)
        pts.append(complex(r4(a), r4(b)) if k % 2 == 0 else complex(r4(b), r4(a)))
    return pts


class Slow(Exception):
    pass


def alarm(_sig, _frame):
    raise Slow()


def main():
    signal.signal(signal.SIGALRM, alarm)
    rows = []
    for name, tmpl, f, params, positive in FUNCS:
        rng = random.Random(f"n10-{name}")
        cases = [(params[k % len(params)], z) for k, z in enumerate(points(rng, positive))]
        cases += EXTRA.get(name, [])
        kept = 0
        for p, z in cases:
            src = tmpl.format(z=arg(z), p=param(p) if p is not None else "")
            zz = mp.mpc(z.real, z.imag) if z.imag != 0 else mp.mpf(z.real)
            signal.alarm(3)
            try:
                v = mp.mpc(f(p, zz))
            except (Slow, ValueError, ZeroDivisionError, mp.libmp.NoConvergence):
                continue
            finally:
                signal.alarm(0)
            re, im = float(v.real), float(v.imag)
            if not (math.isfinite(re) and math.isfinite(im)) or abs(v) < mp.mpf("1e-280"):
                continue
            rows.append((name, src, re, im))
            kept += 1
        print(f"{name}: {kept} 点")
    out = os.path.join(os.path.dirname(__file__), "..", "..", "core", "tests", "data", "special_n10.inc")
    os.makedirs(os.path.dirname(out), exist_ok=True)
    with open(out, "w") as fh:
        fh.write("// 特殊関数の精度の表の参照値（tools/special-ref/make_n10.py が作る。mpmath 40 桁を倍精度に丸めた値）。special_n10.rs が読む\n&[\n")
        for name, src, re, im in rows:
            fh.write(f'    ("{name}", "{src}", {re!r}, {im!r}),\n')
        fh.write("]\n")
    print(f"{len(rows)} 行 → {os.path.normpath(out)}")


if __name__ == "__main__":
    main()
