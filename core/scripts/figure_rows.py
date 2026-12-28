"""`figure_check.py` の行を作る決まり。分野ごとの関数が、乱数（種を固定）から `Fig`（行の文と、描くはずの集合）を作る。

同じ集合を、書き方だけ変えて（両辺の入れ替え・移項・定数倍・名前の替え・集合の書き方）何通りかで出す。
"""
import numpy as np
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
                      f"sqrt({p}-x**2)", f"tan(x/{p})", f"sin(1/(x-{b}))", f"x*sin({p}*x)", f"abs(x)/x", f"(x**2-1)/(x-1)", f"max(x,{b})", f"x-floor(x)", f"cosh(x/{p})", f"atan({p}*x)", f"1/(x**2-{p})"])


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
    p = p[(e < 1e-9) & (np.abs(p) < 4.95).all(1)]
    p = spread(p, 1e-4)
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
