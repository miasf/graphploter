"""`figure_check.py` の行を作る決まり。分野ごとの関数が、乱数（種を固定）から `Fig`（行の文と、描くはずの集合）を作る。

同じ集合を、書き方だけ変えて（両辺の入れ替え・移項・定数倍・名前の替え・集合の書き方）何通りかで出す。
"""
import numpy as np
from scipy.spatial import cKDTree
from figure_check import Atom, Fig, Join, fn, level_distance, tx, zeros_on_grid

AREAS = {}


def area(name, count):
    def put(f):
        AREAS[name] = (f, count)
        return f

    return put


def rows(seed, scale=1.0, only=None):
    out = []
    for k, (name, (f, count)) in enumerate(AREAS.items()):
        if only and only not in name:
            continue
        rng = np.random.default_rng([seed, k])
        got = []
        while len(got) < count * scale:
            got += [g for g in f(rng) if g is not None]
        for g in got:
            g.area = name
        out += got
    return out


def pick(rng, xs):
    return xs[rng.integers(len(xs))]


def num(rng, lo=1, hi=3, half=True, sign=True):
    """0 でない係数の文"""
    v = rng.integers(lo, hi + 1) + (0.5 if half and rng.random() < 0.25 else 0)
    v = -v if sign and rng.random() < 0.4 else v
    return f"{v:g}"


def par(a):
    return f"({a})" if a.startswith("-") else a


# ---- 左辺の形 ----
def level(rng):
    """(左辺, 右辺)。F = 左辺 − 右辺"""
    a, b, c = (par(num(rng)) for _ in range(3))
    p, q, r = (num(rng, sign=False) for _ in range(3))
    s, t = (par(num(rng, 0, 2)) for _ in range(2))
    return pick(rng, [
        (f"(x-{s})**2/{p}**2+(y-{t})**2/{q}**2", "1"),
        (f"(x-{s})**2+{p}*(y-{t})**2", r),
        (f"{p}*x**2-{q}*y**2", c),
        (f"x**2+{a}*x*y+y**2", r),
        (f"{a}*x+{b}*y", c),
        ("x*y", c),
        (f"y**2", f"x**3+{a}*x+{b}"),
        (f"y**2", f"x**2*(x+{p})"),
        (f"(x**2+y**2)**2", f"{p}*(x**2-y**2)"),
        (f"(x**2+y**2-1)**3", "x**2*y**3"),
        (f"x**3+y**3", f"{p}*x*y"),
        (f"x**4+y**4", f"{p}*x**2*y+{r}"),
        (f"sin({p}*x)+cos({q}*y)", f"{0.5 * rng.integers(-2, 3):g}"),
        (f"sin({p}*x)*sin({q}*y)", f"{0.25 * rng.integers(-2, 3):g}"),
        (f"sin(x*y)", f"{0.5 * rng.integers(0, 2):g}"),
        (f"cos(x**2+y**2)", f"{0.5 * rng.integers(-1, 2):g}"),
        (f"y*exp(x)", f"x+{a}"),
        (f"y", f"exp(-x**2)*{p}"),
        (f"abs(x)+{p}*abs(y)", r),
        (f"abs(x-{s})**3+abs(y)**3", r),
        (f"abs(abs(x)-{p})+abs(y)", r),
        (f"max(abs(x),{p}*abs(y))", r),
        (f"sqrt(x**2+y**2)", f"{p}+x/2"),
        (f"sqrt((x-{p})**2+y**2)+sqrt((x+{p})**2+y**2)", f"{2 * float(p) + 1:g}"),
        (f"1/x+1/y", c),
        (f"x/(x**2+y**2)", f"1/{2 * float(p):g}"),
        (f"(x**2-y)/(x+y)", c),
        (f"ln(x**2+y**2)", f"{0.5 * rng.integers(0, 4):g}"),
        (f"y*(x**2+{p})", f"{q}*x**2"),
        (f"x*sin(y)", f"y*cos({p}*x)"),
        (f"tan(x)", f"{p}*y"),
        (f"exp(x)+exp(y)", f"{float(p) + 2:g}"),
        (f"floor(x)+y", c), (f"{p}*floor(x)-y", f"floor(y)"),
        (f"sin(x)+sin(y)+sin(x+y)", f"{0.5 * rng.integers(-1, 3):g}"),
    ])


def spellings(rng, l, r, rel="="):
    """同じ条件の書き方"""
    flip = {"=": "=", "<": ">", "<=": ">=", ">": "<", ">=": "<="}[rel]
    k = num(rng, 2, 4, sign=False)
    return [
        (l, rel, r), (r, flip, l), (f"{l}-({r})", rel, "0"), ("0", flip, f"{l}-({r})"), (f"{k}*({l})", rel, f"{k}*({r})"),
        (f"-({l})", flip, f"-({r})"), (f"{l}+x", rel, f"{r}+x"), (f"({l}-({r}))/{k}", rel, "0"),
    ]


def as_set(text, dims=2, names=None):
    names = names or "xyz"[:dims]
    return f"⦃({','.join(names)})∣{text}⦄"


def rename(text, a, b):
    """式の中の 1 文字の名前を替える（関数の名前の中は替えない）"""
    import re

    return re.sub(rf"(?<![A-Za-z@]){a}(?![A-Za-z(])", b, text)


@area("陰関数の曲線", 220)
def curves(rng):
    l, r = level(rng)
    f = fn(f"({l})-({r})", "xy")
    must = zeros_on_grid(f, 4.95, 2, 420)
    if len(must) > 60000:
        return []
    dist = level_distance(f, 2)
    sp = spellings(rng, l, r)
    out = []
    for k in [0] + list(rng.choice(np.arange(1, len(sp)), 2, replace=False)):
        a, e, b = sp[k]
        text = f"{tx(a)}{e}{tx(b)}"
        if k and rng.random() < 0.3:
            text = as_set(text)
            if rng.random() < 0.5:
                text = as_set(rename(rename(f"{tx(a)}{e}{tx(b)}", "x", "a"), "y", "b"), names="ab")
        out.append(Fig("", f"%flat;;{text}", "curve", must, dist))
    return out


@area("重なった曲線", 60)
def doubled(rng):
    """2 乗・積・絶対値で、符号の変わらない所のある等式"""
    l, r = level(rng)
    m, s = level(rng)
    f, g = fn(f"({l})-({r})", "xy"), fn(f"({m})-({s})", "xy")
    zf, zg = zeros_on_grid(f, 4.95, 2, 300), zeros_on_grid(g, 4.95, 2, 300)
    if len(zf) + len(zg) > 30000:
        return []
    df, dg = level_distance(f, 2), level_distance(g, 2)
    # 片方が定義されない所では、積も定義されない
    zf, zg = zf[np.isfinite(g(*zf.T[:2]))], zg[np.isfinite(f(*zg.T[:2]))]
    F, G = tx(f"{l}-({r})"), tx(f"{m}-({s})")
    both = np.concatenate([zf, zg])
    out = [
        Fig("", f"%flat;;({F})^2=0", "curve", zf, df),
        Fig("", f"%flat;;abs({F})=0", "curve", zf, df),
        Fig("", f"%flat;;({F})({G})=0", "curve", both, lambda p: np.fmin(df(p), dg(p))),
        Fig("", f"%flat;;({F})^2({G})=0", "curve", both, lambda p: np.fmin(df(p), dg(p))),
        Fig("", f"%flat;;{F}=0∨{G}=0", "curve", np.concatenate([zeros_on_grid(f, 4.95, 2, 300), zeros_on_grid(g, 4.95, 2, 300)]), lambda p: np.fmin(df(p), dg(p))),
    ]
    return out


@area("条件つきの曲線", 100)
def cut(rng):
    l, r = level(rng)
    f = fn(f"({l})-({r})", "xy")
    z = zeros_on_grid(f, 4.95, 2, 420)
    c = condition(rng)
    # 端のそばは見ない
    ok = c.inside(*z.T[:2])
    for a in np.arange(8) * np.pi / 4:
        ok &= c.inside(z[:, 0] + 0.02 * np.cos(a), z[:, 1] + 0.02 * np.sin(a))
    d0 = level_distance(f, 2)

    def dist(p):
        near = np.zeros(len(p), bool)
        for a in np.arange(9) * np.pi / 4:
            k = 0.012 if a < 6.2 else 0
            near |= c.inside(p[:, 0] + k * np.cos(a), p[:, 1] + k * np.sin(a))
        return np.where(near, d0(p), 9)

    if len(z) > 60000:
        return []
    text = f"{tx(l)}={tx(r)}"
    return [
        Fig("", f"%flat;;{text}{pick(rng, [',', '∧'])}{c.text() if isinstance(c, Atom) or c.op == 'and' else '(' + c.text() + ')'}", "curve", z[ok], dist),
        Fig("", f"%flat;;{as_set(text + '∧(' + c.text() + ')')}", "curve", z[ok], dist),
    ]


def condition(rng):
    s, t = num(rng, 0, 2), num(rng, 0, 2)
    r = num(rng, 1, 3, sign=False)
    rel = pick(rng, ["<", "<=", ">", ">="])
    rel2 = pick(rng, ["<", "<=", ">", ">="])
    return pick(rng, [
        lambda: Atom("x", rel, s), lambda: Atom("y", rel, s), lambda: Atom("y", rel, f"x+{t}"), lambda: Atom("x**2+y**2", rel, f"{r}**2"),
        lambda: Join("and", Atom("x", rel, s), Atom("y", rel2, t)), lambda: Join("or", Atom("x", rel, s), Atom("y", rel2, t)),
        lambda: Atom("x*y", rel, "0"), lambda: Atom("abs(x)", rel, r),
    ])()


@area("領域", 260)
def regions(rng):
    def one():
        l, r = level(rng)
        rel = pick(rng, ["<", "<=", ">", ">="])
        return Atom(l, rel, r)

    n = pick(rng, [1, 1, 2, 2, 2, 3])
    parts = [one() if k == 0 or rng.random() < 0.4 else condition(rng) for k in range(n)]
    c = parts[0]
    for p in parts[1:]:
        c = Join(pick(rng, ["and", "and", "or"]), c, p)
    if n > 1 and all(isinstance(p, Atom) for p in parts) and rng.random() < 0.3:
        c = Join("and", *parts)
    for a in c.atoms():
        if len(zeros_on_grid(a.f, 5, 2, 200)) > 8000:
            return []
    text = c.text()
    if n > 1 and isinstance(c, Join) and c.op == "and" and all(isinstance(p, Atom) for p in c.parts) and rng.random() < 0.5:
        text = text.replace("∧", ",")
    if rng.random() < 0.4:
        text = as_set(text)
        if rng.random() < 0.5:
            text = as_set(rename(rename(c.text(), "x", "a"), "y", "b"), names="ab")
    out = [Fig("", f"%flat;;{text}", "region", cond=c)]
    # 1 つ目の条件だけ、別の書き方
    if isinstance(c, Atom):
        a, e, b = pick(rng, spellings(rng, c.a, c.b, c.rel)[1:])
        out.append(Fig("", f"%flat;;{tx(a)}{e}{tx(b)}", "region", cond=Atom(a, e, b)))
    return out


# ---- 関数のグラフ ----
def piece(rng):
    a, b = par(num(rng)), par(num(rng, 0, 3))
    p = num(rng, sign=False)
    return pick(rng, [f"{a}*x+{b}", f"x**2/{p}+{b}", f"sin({p}*x)", f"{b}", f"sqrt(x+{p})", f"1/(x-{b})", f"abs(x-{b})", f"exp(x/{p})", f"{p}/(x**2+1)", f"ln(x+{p})", f"x**3/{4 * float(p):g}", f"floor({p}*x)",
                      f"sqrt({p}-x**2)", f"tan(x/{p})", f"x*sin({p}*x)", f"abs(x)/x", f"(x**2-1)/(x-1)", f"max(x,{b})", f"x-floor(x)", f"cosh(x/{p})", f"atan({p}*x)", f"1/(x**2-{p})"])


def graph_must(f, ok=lambda x: np.ones(len(x), bool), n=30001, view=4.95):
    """グラフの点（跳び・極・細かく揺れる所のそばは除く）"""
    x = np.linspace(-view, view, n) + 1e-7
    y = f(x)
    keep = np.isfinite(y) & (np.abs(y) < view) & ok(x)
    for h in (3e-3, 1e-2):
        lo, hi = f(x - h), f(x + h)
        keep &= np.isfinite(lo) & np.isfinite(hi) & (np.abs(lo - y) < 40 * h) & (np.abs(hi - y) < 40 * h) & ok(x - h) & ok(x + h)
    return np.stack([x[keep], y[keep], 0 * y[keep]], 1)


def graph_dist(f, ok=lambda x: np.ones(len(x), bool)):
    """点とグラフの距離: 横に少しずらした値の範囲に入るか"""

    def d(p):
        best = np.full(len(p), np.inf)
        for h in (0, 1e-6, -1e-6, 1e-3, -1e-3, 4e-3, -4e-3, 1e-2, -1e-2):
            v = f(p[:, 0] + h)
            v = np.where(ok(p[:, 0] + h), v, np.nan)
            best = np.fmin(best, np.hypot(h, v - p[:, 1]))
        # 急な所: 横の幅の中で値がまたぐ（跳びの所の縦の線は、またぎの中に実際の値が無い）
        xs = np.linspace(-0.006, 0.006, 25)
        v = f(p[:, 0][:, None] + xs[None])
        v = np.where(ok((p[:, 0][:, None] + xs[None]).ravel()).reshape(v.shape), v, np.nan)
        step = np.abs(np.diff(v, axis=1))
        cross = ((v[:, :-1] - p[:, 1][:, None]) * (v[:, 1:] - p[:, 1][:, None]) <= 0) & (step < 4 + 0.3 * np.abs(v[:, 1:]))
        return np.where(cross.any(1), np.fmin(best, 0.005), best)

    return d


@area("関数のグラフ", 160)
def graphs(rng):
    k = pick(rng, [1, 1, 2, 3])
    if k == 1:
        g = piece(rng)
        f = fn(g, "x")
        body, ok = tx(g), (lambda x: np.ones(np.shape(x), bool))
    else:
        cuts = sorted(rng.choice(np.arange(-6, 7), k - 1, replace=False) / 2)
        gs = [piece(rng) for _ in range(k)]
        fs = [fn(g, "x") for g in gs]
        left = rng.random(k - 1) < 0.5  # 切れ目の点が左に入る
        conds = []
        for j in range(k):
            lo = f"{cuts[j - 1]:g}{'<' if left[j - 1] else '<='}" if j else ""
            hi = f"{'<=' if left[j] else '<'}{cuts[j]:g}" if j < k - 1 else ""
            if not lo:
                conds.append(f"x{hi}")
            elif not hi:
                conds.append(pick(rng, [f"{lo}x", "x" + {"<": ">", "<=": ">="}[lo[len(f'{cuts[j - 1]:g}'):]] + f"{cuts[j - 1]:g}"]))
            else:
                conds.append(f"{lo}x{hi}")
        body = "@cases(" + ";".join(f"{tx(g)},{c}" for g, c in zip(gs, conds)) + ")"
        ok = lambda x: np.ones(np.shape(x), bool)

        def f(x):
            x = np.asarray(x, float)
            j = np.zeros(x.shape, int)
            for c, l in zip(cuts, left):
                j += (x > c) if l else (x >= c)
            v = np.full(x.shape, np.nan)
            for i, h in enumerate(fs):
                v = np.where(j == i, h(x), v)
            return v

    lo, hi = sorted(rng.choice(np.arange(-8, 9), 2, replace=False) / 2)
    row = f"y={body}"
    kind = rng.random()
    if kind < 0.25:
        row = f"y={body},{lo:g}<=x<={hi:g}"
        ok = lambda x: (x >= lo) & (x <= hi)
    elif kind < 0.4:
        row = f"f(x)={body};;y=f(x)"
    elif kind < 0.5:
        row = f"{body}=y"
    elif kind < 0.6:
        row = f"⦃(x,y)∣y={body}⦄"
    must, dist = graph_must(f, ok), graph_dist(f, ok)
    if 0.6 < kind < 0.7:  # 横と縦を入れ替える
        import re

        row = "x=" + re.sub(r"(?<![a-z])x(?![a-z])", "y", body)
        must, d0 = must[:, [1, 0, 2]], dist
        dist = lambda p: d0(p[:, [1, 0, 2]])
    return [Fig("", f"%flat;;{row}", "curve", must, dist)]


# ---- 連立 ----
def project(fs, p, dims, steps=30):
    """F₁ = … = F_k = 0 の近くの点（ガウス・ニュートン）。(点, 残差)"""
    p = p[:, :dims].copy()
    for _ in range(steps):
        v = np.stack([f(*p.T) for f in fs], 1)
        h = 1e-6
        J = np.stack([np.stack([(f(*(p + h * e).T) - f(*(p - h * e).T)) / (2 * h) for e in np.eye(dims)], 1) for f in fs], 1)
        J, v = np.nan_to_num(J, nan=0, posinf=0, neginf=0), np.nan_to_num(v, nan=1e3, posinf=1e3, neginf=-1e3)
        s = np.einsum("nij,nj->ni", np.linalg.pinv(J, rcond=1e-9), v)
        n = np.linalg.norm(s, axis=1)
        p -= s * np.minimum(1, 0.5 / np.maximum(n, 1e-300))[:, None]
    v = np.stack([f(*p.T) for f in fs], 1)
    return np.concatenate([p, np.zeros((len(p), 3 - dims))], 1) if dims < 3 else p, np.abs(v).max(1)


def attained(fs, p):
    """段差・極のちょうど上の、極限だけの点を除く（桁をそろえた点でも 0 に近いもの）"""
    q = np.round(p[:, :2], 6)
    return p[np.max([np.abs(np.nan_to_num(f(*q.T), nan=9)) for f in fs], 0) < 1e-2]


def spread(p, gap):
    """近い点を 1 つにまとめる"""
    if not len(p):
        return p
    _, i = np.unique(np.round(p / gap), axis=0, return_index=True)
    return p[np.sort(i)]


def system_dist(fs, dims, ok=None):
    def d(p):
        q, r = project(fs, p, dims, 12)
        v = np.where(r < 1e-7, np.linalg.norm(q - p, axis=1), 9)
        # 接する点・重なる解: 残差で見る（2 乗の割合）
        w = np.sqrt(np.max([np.abs(f(*p.T[:dims])) for f in fs], 0))
        v = np.fmin(v, w)
        if ok is not None:
            near = np.zeros(len(p), bool)
            rng = np.random.default_rng(2)
            for _ in range(40):
                near |= ok(*(p + rng.normal(size=p.shape) * 0.006).T[:dims])
            v = np.where(near | ok(*p.T[:dims]), v, 9)
        return v

    return d


@area("連立の点", 90)
def points2(rng):
    l, r = level(rng)
    m, s = level(rng)
    f, g = fn(f"({l})-({r})", "xy"), fn(f"({m})-({s})", "xy")
    p, e = project([f, g], rng.uniform(-5, 5, (6000, 2)), 2, 40)
    p = p[(e < 1e-11) & (np.abs(p) < 4.95).all(1)]
    p = spread(attained([f, g], p), 1e-4)
    p = spread(p, 1e-2)
    if len(p) > 60:
        return []
    a, b = tx(f"{l}={r}"), tx(f"{m}={s}")
    dist = system_dist([f, g], 2)
    c = condition(rng)
    ok = c.inside(*p.T[:2])
    edge = np.min([np.abs(q.f(*p.T[:2])) for q in c.atoms()], 0) < 1e-3 if len(p) else ok
    out = [Fig("", f"%flat;;{x}", "points", p, dist, empty=not len(p)) for x in (f"{a},{b}", pick(rng, [f"{b}∧{a}", as_set(f"{b},{a}"), f"⦃(x,y)∣{a}⦄∩⦃(x,y)∣{b}⦄"]))]
    if not edge.any():
        out.append(Fig("", f"%flat;;{as_set(f'{a}∧{b}∧({c.text()})')}", "points", p[ok], system_dist([f, g], 2, c.inside), empty=not ok.any()))
    return out


@area("連立の因数", 50)
def factors2(rng):
    """積の等式と、もう 1 本"""
    (l, r), (m, s), (u, v) = level(rng), level(rng), level(rng)
    f = fn(f"(({l})-({r}))*(({m})-({s}))", "xy")
    g = fn(f"({u})-({v})", "xy")
    p, e = project([f, g], rng.uniform(-5, 5, (6000, 2)), 2, 40)
    p = spread(spread(attained([f, g], p[(e < 1e-11) & (np.abs(p) < 4.95).all(1)]), 1e-4), 1e-2)
    if len(p) > 60:
        return []
    return [Fig("", f"%flat;;({tx(l)}-({tx(r)}))({tx(m)}-({tx(s)}))=0,{tx(u)}={tx(v)}", "points", p, system_dist([f, g], 2), empty=not len(p))]


def level3(rng):
    a, b, c = (par(num(rng)) for _ in range(3))
    p, q, r = (num(rng, sign=False) for _ in range(3))
    s, t = (par(num(rng, 0, 2)) for _ in range(2))
    return pick(rng, [
        (f"(x-{s})**2+(y-{t})**2+z**2", f"{p}**2"),
        (f"x**2/{p}**2+y**2/{q}**2+z**2/{r}**2", "1"),
        (f"x**2+y**2-z**2", c),
        (f"x**2-{p}*y**2", "z"),
        ("z", f"sin({p}*x)*cos(y)"),
        (f"{a}*x+{b}*y+z", c),
        (f"(sqrt(x**2+y**2)-3)**2+z**2", f"{min(float(p), 1.5):g}**2/2"),
        (f"x**2+y**2", f"{p}**2"),
        (f"y**2+z**2", f"{q}"),
        ("x*y*z", c),
        (f"cos(x)+cos(y)+cos(z)", f"{0.5 * rng.integers(-1, 2):g}"),
        (f"sin(x)*cos(y)+sin(y)*cos(z)+sin(z)*cos(x)", "0"),
        (f"x**4+y**4+z**4", f"{2 * float(p) + 3:g}"),
        (f"x**2+y**2+z**2+{0.5 * rng.integers(1, 4):g}*x*y*z", "4"),
        (f"abs(x)+abs(y)+abs(z)", f"{p}"),
        (f"max(abs(x),abs(y),abs(z))".replace("max(abs(x),abs(y),abs(z))", "max(max(abs(x),abs(y)),abs(z))"), f"{p}"),
        (f"z*(x**2+y**2+1)", f"{p}"),
        (f"z**2", f"x**2+y**2"),
        (f"exp(-x**2-y**2)*{p}", "z"),
        (f"x*z", f"y+{s}"),
        (f"sqrt(x**2+y**2+z**2)", f"{p}+z/3"),
        (f"x*cos(z)", "y*sin(z)"),
        (f"x**3+y**3+z**3", c),
        (f"y", f"x**2+{a}*z"),
        (f"(x**2+y**2+z**2-1)**2", f"{0.25 * rng.integers(1, 9):g}*(x**2+y**2)"),
    ])


@area("連立の空間曲線", 90)
def curves3(rng):
    l, r = level3(rng)
    m, s = level3(rng)
    f, g = fn(f"({l})-({r})", "xyz"), fn(f"({m})-({s})", "xyz")
    if (l, r) == (m, s):
        return []
    p, e = project([f, g], rng.uniform(-5, 5, (9000, 3)), 3, 40)
    ok = (e < 1e-9) & (np.abs(p) < 4.9).all(1)
    p = spread(p[ok], 0.02)
    # 2 枚の面が接する所・重なる所は、別に見る（向きのそろった所は除く）
    if len(p):
        n = [np.stack([(q(*(p + 1e-5 * e).T) - q(*(p - 1e-5 * e).T)) for e in np.eye(3)], 1) for q in (f, g)]
        c = np.linalg.norm(np.cross(*n), axis=1) / (np.linalg.norm(n[0], axis=1) * np.linalg.norm(n[1], axis=1))
        if (c < 0.02).mean() > 0.3:
            return []
        p = p[c > 0.03]
    a, b = tx(f"{l}={r}"), tx(f"{m}={s}")
    return [Fig("", x, "curve", p, system_dist([f, g], 3), tol=0.08, empty=not len(p)) for x in (f"{a},{b}", pick(rng, [f"{b}∧{a}", as_set(f"{b},{a}", 3), f"⦃(x,y,z)∣{a}⦄∩⦃(x,y,z)∣{b}⦄"]))]


@area("陰関数の曲面", 110)
def surfaces(rng):
    l, r = level3(rng)
    f = fn(f"({l})-({r})", "xyz")
    must = zeros_on_grid(f, 4.9, 3, 60)
    if len(must) > 20000:
        must = must[rng.choice(len(must), 20000, replace=False)]
    a, e, b = pick(rng, spellings(rng, l, r)[1:])
    out = [Fig("", f"{tx(x)}={tx(y)}", "surface", must, level_distance(f, 3), tol=0.13) for x, y in ((l, r), (a, b))]
    if rng.random() < 0.4:
        c = pick(rng, [("z", ">", "0"), ("x", "<=", "y"), ("x**2+y**2", "<", "4"), ("x+y+z", ">=", "0")])
        c = Atom(*c, names="xyz")
        ok = lambda k, p: np.logical_and.reduce([c.inside(*(p + k * v).T) for v in np.concatenate([np.eye(3), -np.eye(3)])])
        some = lambda k, p: np.logical_or.reduce([c.inside(*(p + k * v).T) for v in np.concatenate([np.eye(3), -np.eye(3)])])
        d0 = level_distance(f, 3)
        out.append(Fig("", f"{tx(l)}={tx(r)},{c.text()}", "surface", must[ok(0.1, must)], lambda p: np.where(some(0.03, p), d0(p), 9), tol=0.13))
    return out


@area("立体の体積", 70)
def solids(rng):
    """範囲の中で閉じた立体。体積は細かい格子で"""
    p, q, r = (float(num(rng, sign=False)) for _ in range(3))
    s = float(num(rng, 0, 1))
    body = pick(rng, [
        [(f"x**2/{p:g}**2+y**2/{q:g}**2+z**2/{r:g}**2", "<=", "1")],
        [("x**2+y**2+z**2", "<=", "9"), ("z", ">=", f"{s:g}")],
        [("x**2+y**2", "<=", f"{p:g}"), ("z", ">=", "0"), ("z", "<=", f"{q:g}")],
        [("x**2+y**2", "<=", "z"), ("z", "<=", f"{r:g}")],
        [("abs(x)+abs(y)+abs(z)", "<=", f"{p:g}")],
        [("x**2+y**2+z**2", "<=", "9"), ("x**2+y**2", ">=", "1")],
        [("(sqrt(x**2+y**2)-3)**2+z**2", "<=", "1")],
        [("x", ">=", "0"), ("y", ">=", "0"), ("z", ">=", "0"), (f"x+{p:g}*y+z", "<=", f"{q:g}")],
        [("abs(x)", "<=", f"{p:g}"), ("abs(y)", "<=", f"{q:g}"), ("abs(z)", "<=", f"{r:g}")],
        [("x**2+z**2", "<=", f"{p:g}"), ("y**2+z**2", "<=", f"{p:g}")],
        [("x**2+y**2+z**2", "<=", "4"), ("(x-1)**2+y**2+z**2", ">=", "2")],
        [("x**2+y**2", "<=", "4"), ("z", ">=", "x"), ("z", "<=", "4+y/2")],
    ])
    cs = [Atom(*c, names="xyz") for c in body]
    n = 200
    g = (np.arange(n) + 0.5) / n * 10 - 5
    x, y, z = np.meshgrid(g, g, g, indexing="ij")
    vol = np.logical_and.reduce([c.inside(x, y, z) for c in cs]).sum() * (10 / n) ** 3
    strict = rng.random() < 0.5
    text = ",".join(c.text().replace("=", "") if strict else c.text() for c in cs)
    return [Fig("", t, "solid", None, lambda p: np.min([level_distance(c.f, 3)(p) for c in cs], 0), size=("体積", vol, 0.012)) for t in (text, as_set(text.replace(",", "∧"), 3))]


# ---- 媒介変数 ----
def param_expr(rng, v="t"):
    p, q = num(rng, sign=False), num(rng, sign=False)
    a = par(num(rng))
    return pick(rng, [
        (f"{p}*cos({v})", f"{q}*sin({v})"), (f"{v}", f"{v}**2/{p}"), (f"{a}*{v}", f"{v}**3/4"), (f"{v}**2-1", f"{v}*({v}**2-1)"),
        (f"sin({p}*{v})", f"sin({v})"), (f"cos({v})**3", f"{q}*sin({v})**3"), (f"{v}*cos({v})/2", f"{v}*sin({v})/2"), (f"abs({v})", f"{v}/{p}"),
        (f"{v}-sin({v})", f"1-cos({v})"), (f"exp({v}/3)", f"{v}"), (f"sqrt({v}+4)", f"{v}/2"), (f"max({v},0)", f"min({v},1)"),
        (f"1/({v}**2+1)", f"{v}/({v}**2+1)"), (f"floor({v})", f"{v}/2"), (f"{v}*{v}*{v}", f"{a}"), (f"cos({v})", f"cos({v})**2"),
        (f"1/{v}", f"{v}"), (f"tan({v}/2)", f"{v}/2"),
    ])


LETTERS = ["t", "s", "u", "k", "a", "p", "m", "t_1", "s_2", "{alpha}"]


def named(text, v, new):
    import re

    return re.sub(rf"(?<![A-Za-z@]){v}(?![A-Za-z(])", new, tx(text))


def ends(rng, lo=-3, hi=3):
    a, b = sorted(rng.choice(np.arange(2 * lo, 2 * hi + 1), 2, replace=False) / 2)
    return float(a), float(b), rng.random() < 0.5, rng.random() < 0.5


def span(v, a, b, oa, ob):
    return f"{a:g}{'<' if oa else '<='}{v}{'<' if ob else '<='}{b:g}"


def cloud(fs, a, b, n=20001):
    """曲線の点と、跳ぶ所のそばを除いた点"""
    t = np.linspace(a, b, n)
    p = np.stack([f(t) for f in fs], 1)
    p = np.concatenate([p, np.zeros((n, 3 - len(fs)))], 1)
    ok = np.isfinite(p).all(1) & (np.abs(p) < 4.95).all(1)
    d = np.linalg.norm(np.diff(p, axis=0), axis=1)
    big = np.nan_to_num(d, nan=9) > 200 * 10 / n
    ok[1:] &= ~big
    ok[:-1] &= ~big
    return p, ok


@area("媒介変数の曲線", 170)
def paths(rng):
    e = param_expr(rng)
    three = rng.random() < 0.35
    if three:
        e = e + (pick(rng, ["t/2", "sin(2*t)", "t**2/4", "1"]),)
    fs = [fn(x, "t") for x in e]
    a, b, oa, ob = ends(rng)
    p, ok = cloud(fs, a, b)
    must = p[ok][::4]
    if not len(must):
        return []
    # 集合への距離: 細かい点の雲への距離
    fine, fok = cloud(fs, a, b, 200001)
    tree = cKDTree(fine[fok | np.isfinite(fine).all(1)])
    dist = lambda q: tree.query(q)[0]
    flat = "" if three else "%flat;;"
    v = pick(rng, LETTERS)
    body = ",".join(named(x, "t", v) for x in e)
    rows = [f"{flat}⦃({body})∣{span(v, a, b, oa, ob)}⦄"]
    rows.append(f"{flat}%span=t:{a:g},{b:g};;({','.join(tx(x) for x in e)})")
    w = "t" if v != "t" else "s"
    if v in "tsukapm" and rng.random() < 0.6:
        rows.append(f"{flat}⦃({','.join(named(x, 't', w) for x in e)})∣{w}∈{'(' if oa else '['}{a:g},{b:g}{')' if ob else ']'}⦄")
    if rng.random() < 0.5:
        xs = "xyz"[: len(e)]
        eqs = "∧".join(f"{c}={named(x, 't', 's')}" for c, x in zip(xs, e))
        rows.append(f"{flat}⦃({','.join(xs)})∣@exists(s,{a:g},{b:g}) ({eqs})⦄")
    return [Fig("", r, "curve", must, dist, tol=0.05 if three else 0.03) for r in rows]


@area("媒介変数の曲面", 90)
def sheets(rng):
    p, q = num(rng, sign=False), num(rng, sign=False)
    e = pick(rng, [
        ("u*cos(v)", "u*sin(v)", "u**2/4"), ("u", "v", f"u*v/{p}"), (f"(2+cos(u))*cos(v)", "(2+cos(u))*sin(v)", "sin(u)"),
        ("2*sin(u)*cos(v)", "2*sin(u)*sin(v)", "2*cos(u)"), ("u*cos(v)", "u*sin(v)", "v"), ("u", "u*v", "v"), ("u+v", "u-v", "u*v/2"),
        ("cos(u)", "sin(u)", "v"), ("u**2-v**2", "u*v", f"u/{q}"), ("abs(u)", "v", "u+v"), ("u", "v", "max(u,v)"), ("exp(u/3)", "v", "u*v/3"),
    ])
    fs = [fn(x, "uv") for x in e]
    (a, b, oa, ob), (c, d, oc, od) = ends(rng), ends(rng)
    # 端が別の媒介変数の範囲（三角形の領域）も
    tri = rng.random() < 0.3
    n = 900
    u, v = np.meshgrid(np.linspace(a, b, n), np.linspace(0, 1, n))
    lo, hi = (np.minimum(u, 0) * 0 + c, u * 0 + d) if not tri else (u * 0 + a, u)
    v = lo + (hi - lo) * v
    pts = np.stack([f(u, v) for f in fs], -1).reshape(-1, 3)
    pts = pts[np.isfinite(pts).all(1)]
    tree = cKDTree(pts)
    must = pts[(np.abs(pts) < 4.9).all(1)]
    if not len(must):
        return []
    must = must[rng.choice(len(must), min(9000, len(must)), replace=False)]
    dist = lambda x: tree.query(x)[0]
    out = []
    n1, n2 = pick(rng, [("u", "v"), ("s", "t"), ("t_1", "t_2"), ("a", "b"), ("p", "q")])
    names = lambda x: named(named(x, "u", "§"), "v", n2).replace("§", n1)
    r1 = span(n1, a, b, oa, ob)
    r2 = span(n2, c, d, oc, od) if not tri else f"{a:g}<={n2}<={n1}"
    out.append(f"⦃({','.join(names(x) for x in e)})∣{r1},{r2}⦄")
    if not tri:
        out.append(f"%span=u:{a:g},{b:g};;%span=v:{c:g},{d:g};;({','.join(tx(x) for x in e)})")
        if rng.random() < 0.5:
            out.append(f"%span=v:{a:g},{b:g};;%span=t:{c:g},{d:g};;({','.join(named(named(x, 'v', 't'), 'u', 'v') for x in e)})")
    return [Fig("", r, "surface", must, dist, tol=0.12, vtol=0.03) for r in out]


@area("媒介変数の領域", 70)
def sweeps(rng):
    """2 つの媒介変数で塗る平面の領域: 面積を、像の点の雲の升で"""
    p = num(rng, sign=False)
    e = pick(rng, [("u*cos(v)", "u*sin(v)"), ("u", f"u*v/{p}"), ("u+v", "u-v"), ("u**2-v**2", "u*v"), ("u", "v"), ("u*v", "v"), ("u+cos(v)", "sin(v)"), ("u", "v**2/2"), ("u**2/2", "v+u")])
    fs = [fn(x, "uv") for x in e]
    (a, b, oa, ob), (c, d, oc, od) = ends(rng), ends(rng)
    n = 2500
    u, v = np.meshgrid(np.linspace(a, b, n), np.linspace(c, d, n))
    pts = np.stack([f(u, v) for f in fs], -1).reshape(-1, 2)
    keep = (np.abs(pts) < 5).all(1)
    m = 200
    h = 10 / m
    k = np.unique(((pts[keep] + 5) / h).astype(int) @ [1, m])
    grid = np.zeros(m * m, bool)
    grid[k[k < m * m]] = True
    grid = grid.reshape(m, m)
    if grid.sum() < 60:
        return []
    from scipy.ndimage import binary_erosion

    inn, out_ = binary_erosion(grid, iterations=2), binary_erosion(~grid, iterations=2, border_value=1)
    q = rng.uniform(-4.8, 4.8, (6000, 3))
    q[:, 2] = 0
    at = ((q[:, :2] + 5) / h).astype(int)
    yes, no = q[inn[at[:, 1], at[:, 0]]], q[out_[at[:, 1], at[:, 0]]]
    n1, n2 = pick(rng, [("u", "v"), ("s", "t"), ("t_1", "t_2"), ("a", "b")])
    names = lambda x: named(named(x, "u", "§"), "v", n2).replace("§", n1)
    return [Fig("", f"%flat;;⦃({','.join(names(x) for x in e)})∣{span(n1, a, b, oa, ob)},{span(n2, c, d, oc, od)}⦄", "fill", must=yes, no=no)]


# ---- 極座標・球座標 ----
POLAR = "%flat;;%coord=(x cos(y),x sin(y),z)|r,theta,z;;%box={lo},7.2,0,6.283185307179586,-5,5"
SPHERE = "%coord=(x sin(z) cos(y), x sin(z) sin(y), x cos(z))|{r},theta,phi;;%box=0,8.7,0,6.283185307179586,0,3.141592653589793"


@area("極座標", 90)
def polar(rng):
    p, q = num(rng, half=False, sign=False), num(rng, half=False, sign=False)
    a = par(num(rng))
    g = pick(rng, [f"{p}+{a}*cos(t)", f"{p}*cos({q}*t)", f"{p}*sin({q}*t)", f"{p}", f"{p}/(1+0.5*cos(t))", f"{p}/(1-cos(t))", f"abs({p}*cos(t))+1", f"t/3", f"sqrt(abs({p}*cos(2*t)))", f"{p}/cos(t)"])
    f = fn(g, "t")
    text = named(g, "t", "theta")
    if rng.random() < 0.55:
        t = np.linspace(0, 2 * np.pi, 40001)
        r = f(t)
        pts = np.stack([r * np.cos(t), r * np.sin(t), 0 * t], 1)
        ok = np.isfinite(pts).all(1) & (np.abs(pts) < 4.95).all(1) & (np.abs(r) < 7)
        t2 = np.linspace(0, 2 * np.pi, 400001)
        r2 = f(t2)
        all_ = np.stack([r2 * np.cos(t2), r2 * np.sin(t2), 0 * t2], 1)
        tree = cKDTree(all_[np.isfinite(all_).all(1)])
        k = num(rng, 2, 4, sign=False)
        rows = [f"r={text}", pick(rng, [f"{text}=r", f"r-({text})=0", f"{k}r={k}({text})", f"r^2=r({text})"])]
        out = []
        for row in rows:
            m = pts[ok][::3]
            d = (lambda x: tree.query(x)[0])
            if row.startswith("r^2"):
                m = np.concatenate([m, [[0, 0, 0]]])
                d = lambda x: np.minimum(tree.query(x)[0], np.linalg.norm(x, axis=1))
            out.append(Fig("", POLAR.format(lo=-7.2) + ";;" + row, "curve", m, d))
        return out
    rel = pick(rng, ["<", "<=", ">", ">="])
    x = rng.uniform(-4.9, 4.9, (9000, 3))
    x[:, 2] = 0
    r, t = np.hypot(x[:, 0], x[:, 1]), np.arctan2(x[:, 1], x[:, 0]) % (2 * np.pi)
    side = lambda x: (lambda r, t: (r < f(t)) if rel[0] == "<" else (r > f(t)))(np.hypot(x[:, 0], x[:, 1]), np.arctan2(x[:, 1], x[:, 0]) % (2 * np.pi))
    s = side(x)
    keep = np.ones(len(x), bool)
    for c in np.arange(12) * np.pi / 6:
        keep &= side(x + 0.03 * np.array([np.cos(c), np.sin(c), 0])) == s
    row = POLAR.format(lo=0) + ";;" + pick(rng, [f"r{rel}{text}", f"{text}{dict(zip(['<', '<=', '>', '>='], ['>', '>=', '<', '<=']))[rel]}r"])
    return [Fig("", row, "fill", must=x[keep & s], no=x[keep & ~s], empty=not s.any())]


@area("球座標", 40)
def spheres(rng):
    p, a = num(rng, sign=False), par(num(rng, 1, 1))
    g = pick(rng, [f"{p}", f"{p}+{a}*cos(q)", f"{p}+sin({p}*t)*sin(q)/2", f"2*{p}*cos(q)", f"{p}*sin(q)", f"1+{p}*cos(q)**2", f"{p}+cos(3*t)*sin(q)**3/2"])
    f = fn(g, "tq")
    t, q = np.meshgrid(np.linspace(0, 2 * np.pi, 900), np.linspace(0, np.pi, 500))
    r = f(t, q)
    pts = np.stack([r * np.sin(q) * np.cos(t), r * np.sin(q) * np.sin(t), r * np.cos(q)], -1).reshape(-1, 3)
    pts = pts[(r.ravel() >= 0) & np.isfinite(pts).all(1)]
    tree = cKDTree(pts)
    must = pts[(np.abs(pts) < 4.9).all(1)]
    must = must[rng.choice(len(must), min(6000, len(must)), replace=False)]
    text = named(named(g, "t", "theta"), "q", "phi")
    n = pick(rng, ["r", "rho"])
    return [Fig("", SPHERE.format(r=n) + ";;" + row, "surface", must, lambda x: tree.query(x)[0], tol=0.13, vtol=0.04) for row in (f"{n}={text}", f"{n}-({text})=0")]


# ---- 4〜6 次元 ----
def many(rng):
    """(左辺, 右辺, 使う座標)。座標は x, y, z, w, v, u の順に a..f と書いてから直す"""
    c = [num(rng, sign=False) for _ in range(6)]
    s = [par(num(rng, half=False)) for _ in range(6)]
    return pick(rng, [
        ("x**2+y**2+z**2+W**2", f"{c[0]}**2"), (f"x**2+y**2", f"z**2+{c[1]}*W**2+1"), (f"{s[0]}*x+{s[1]}*y+z+{s[2]}*W", c[3]), ("x*y", f"z+{s[0]}*W"),
        ("(sqrt(x**2+y**2)-2)**2+z**2+W**2", "1"), (f"abs(x)+abs(y)+abs(z)+abs(W)", f"{c[0]}+1"), ("z", f"x**2-y**2+{s[0]}*W"), ("x*W", f"y+z*{c[1]}"),
        (f"x**2+y**2+z**2", f"4+W*{c[2]}"), ("sin(x)+cos(y)+z", f"W/{c[0]}"),
    ])


@area("4 次元の断面", 80)
def sections(rng):
    l, r = many(rng)
    w = float(rng.integers(-3, 4)) / 2
    f4 = fn(f"({l})-({r})", "xyzW")
    deg = rng.random() < 0.4 and float(rng.integers(1, 9)) * 10
    axis = pick(rng, ["xw", "zw", "yw"])
    t = np.radians(deg or 0)

    def f(x, y, z):
        p = dict(x=x, y=y, z=z, w=np.full(np.shape(x), w))
        a = axis[0]
        # 図を a→w の向きに t だけ回す: 元の点は逆に回したもの
        p[a], p["w"] = np.cos(t) * p[a] + np.sin(t) * p["w"], -np.sin(t) * p[a] + np.cos(t) * p["w"]
        return f4(p["x"], p["y"], p["z"], p["w"])

    must = zeros_on_grid(f, 4.9, 3, 56)
    if len(must) > 9000:
        must = must[rng.choice(len(must), 9000, replace=False)]
    rot = f"%rot={axis}:{deg:g};;" if deg else ""
    a, e, b = pick(rng, spellings(rng, l, r)[:7])
    rows = [f"%dims=4;;%slice=0,0,0,{w:g};;{rot}{tx(x)}={tx(y)}".replace("W", "w") for x, y in ((l, r), (a, b))]
    if not deg:  # 値を式に入れた 3 次元の行・平面との交わり
        rows.append((tx(l) + "=" + tx(r)).replace("W", f"({w:g})"))
    return [Fig("", x, "surface", must, level_distance(f, 3), tol=0.13, vtol=0.03) for x in rows]


@area("次元の断面（5・6 次元）", 40)
def deep(rng):
    l, r = many(rng)
    dims = pick(rng, [5, 6])
    at = [float(v) / 2 for v in rng.integers(-2, 3, dims - 3)]
    c = par(num(rng, half=False))
    more = f"w_2**2/4+{c}*w_2" + ("-w_3/2" if dims == 6 else "")
    extra = at[1] ** 2 / 4 + float(c.strip("()")) * at[1] - (at[2] / 2 if dims == 6 else 0)
    f4 = fn(f"({l})-({r})", "xyzW")
    f = lambda x, y, z: f4(x, y, z, np.full(np.shape(x), at[0])) + extra
    must = zeros_on_grid(f, 4.9, 3, 50)
    must = must[rng.choice(len(must), min(6000, len(must)), replace=False)]
    row = f"%dims={dims};;%slice=0,0,0,{','.join(f'{v:g}' for v in at)};;"
    text = f"{tx(l)}+{tx(more)}={tx(r)}", f"{tx(r)}={tx(more)}+{tx(l)}"
    return [Fig("", row + t.replace("W", "w"), "surface", must, level_distance(f, 3), tol=0.13, vtol=0.03) for t in text]


@area("宣言した複素数の等式", 50)
def declared(rng):
    """z ∈ ℂ の 1 本の等式（平面の曲線・点）と、(z, w) ∈ ℂ² の等式を Im w = 一定で切った空間曲線"""
    p, q = num(rng, half=False, sign=False), par(num(rng, half=False))
    r = f"{0.5 * rng.integers(1, 6):g}"
    if rng.random() < 0.4:
        text, value = pick(rng, [(f"abs(z-{q})={r}", f"abs(Z-{q})-{r}"), (f"Re(z^2)={r}", f"(Z**2).real-{r}"), (f"abs(z-i)=abs(z+{q})", "abs(Z-1j)-abs(Z+%s)" % q), (f"abs(z^2-1)={r}", f"abs(Z**2-1)-{r}")])
        f = lambda x, y: np.asarray(eval(value, {"abs": np.abs}, {"Z": x + 1j * y}), float)
        n = pick(rng, ["z", "w", "{zeta}"])
        return [Fig("", f"{n}∈ℂ;;%flat;;{named(text, 'z', n)}", "curve", zeros_on_grid(f, 4.95, 2, 400), level_distance(f, 2))]
    text, value = pick(rng, [
        ("w=z^2", "W-Z**2"), (f"w=z^2+{p}", f"W-Z**2-{p}"), (f"z w={p}", f"Z*W-{p}"), (f"w^2=z^2-{p}", f"W**2-Z**2+{p}"), (f"w=z^3/{p}", f"W-Z**3/{p}"), (f"w={q}z+i", f"W-{q}*Z-1j"),
        ("w=conj(z)+z^2/2", "W-Z.conj()-Z**2/2"), ("w=e^z", "W-EXP(Z)"),
    ])
    c = float(rng.integers(-2, 3)) / 2 + 0.25
    v = lambda x, y, z: eval(value, {"EXP": np.exp}, {"Z": x + 1j * y, "W": z + 1j * c})
    fs = [lambda x, y, z: np.real(v(x, y, z)), lambda x, y, z: np.imag(v(x, y, z))]
    must, e = project(fs, rng.uniform(-5, 5, (6000, 3)), 3, 40)
    must = spread(must[(e < 1e-10) & (np.abs(must) < 4.9).all(1)], 0.02)
    a, b = pick(rng, [("z", "w"), ("{zeta}", "{eta}"), ("z_1", "z_2")])
    return [Fig("", f"({a},{b})∈ℂ^(2);;%dims=4;;%slice=0,0,0,{c:g};;{named(named(text, 'w', '§'), 'z', a).replace('§', b)}", "curve", must, system_dist(fs, 3), tol=0.08, empty=not len(must))]


@area("範囲で動かした影", 60)
def shadows(rng):
    """w を範囲で動かしたとき、(x, y, z) のどれかの w で成り立つ点の全体。2D では z = 0 の面"""
    l, r = many(rng)
    f = fn(f"({l})-({r})", "xyzW")
    a, b, _, _ = ends(rng, -2, 2)
    ws = np.linspace(a, b, 121)

    def g(x, y, z):
        """影の中なら ≤ 0: F が w の範囲で取る値の幅 [下, 上] に 0 が入るか"""
        shape = np.shape(x)
        x, y, z = (np.ravel(np.broadcast_to(c, shape)) for c in (x, y, z))
        lo, hi = np.full(len(x), np.inf), np.full(len(x), -np.inf)
        for w in ws:
            v = f(x, y, z, np.full(len(x), w))
            lo, hi = np.fmin(lo, v), np.fmax(hi, v)
        return np.maximum(lo, -hi).reshape(shape)

    must = zeros_on_grid(g, 4.8, 3, 26)

    def dist(p):
        """影の縁までの距離（細かい点でなく、値と傾きから。縁の角のそばは、まわりで内と外が変わるか）"""
        v = g(*p.T)
        near = np.zeros(len(p), bool)
        for d in np.concatenate([np.eye(3), -np.eye(3)]):
            near |= np.sign(g(*(p + 0.05 * d).T)) != np.sign(v)
        return np.where(near, 0, 1)

    row = f"%dims=4;;%range=3:{a:g},{b:g};;{tx(l)}={tx(r)}".replace("W", "w")
    return [Fig("", row, "surface", must=must, dist=dist, tol=0.2, vtol=0.1, empty=not len(must), light=True)]


# ---- 複素数 ----
@area("複素数の等式", 60)
def complexes(rng):
    p, q = num(rng, half=False, sign=False), par(num(rng, half=False))
    r = f"{0.5 * rng.integers(1, 6):g}"
    z = "(x+1j*y)"
    text, value = pick(rng, [
        (f"abs(z-{q})={r}", f"abs({z}-{q})-{r}"), (f"abs(z-i)=abs(z+{q})", f"abs({z}-1j)-abs({z}+{q})"), (f"Re(z^2)={r}", f"({z}**2).real-{r}"),
        (f"Im(z^2)={q}", f"({z}**2).imag-({q})"), (f"abs(z-1)+abs(z+1)={float(r) + 2:g}", f"abs({z}-1)+abs({z}+1)-{float(r) + 2:g}"),
        (f"abs(z^2-1)={r}", f"abs({z}**2-1)-{r}"), (f"Re(1/z)={r}", f"(1/{z}).real-{r}"), (f"z conj(z)+{p}Re(z)={r}", f"abs({z})**2+{p}*{z}.real-{r}"),
        (f"Im((z-1)/(z+1))={r}", f"(({z}-1)/({z}+1)).imag-{r}"), (f"abs((z-1)/(z+{p}))=2", f"abs(({z}-1)/({z}+{p}))-2"),
    ])
    f = lambda x, y: np.asarray(eval(value, {"abs": np.abs}, {"x": x, "y": y}), float)
    must = zeros_on_grid(f, 4.95, 2, 400)
    dist = level_distance(f, 2)
    n = pick(rng, ["z", "w", "{zeta}"])
    t = named(text, "z", n)
    return [Fig("", f"%flat;;⦃{n}∣{n}∈ℂ∧{t}⦄", "curve", must, dist), Fig("", f"%flat;;{named(text, 'z', '(x+i y)')}", "curve", must, dist)]
