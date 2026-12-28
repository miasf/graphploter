#!/usr/bin/env python3
"""描いた図（頂点・線・塗り）が式と合っているかを、エンジンと別の計算（numpy）で確かめる。

    cd core && cargo build --profile fasttest --example figure_dump
    python3 scripts/figure_check.py [--only 分野] [--seed 8] [--count 1.0] [--jobs 3] [--out 結果.tsv] [--bin 実行ファイル]

行は `figure_rows.py` の決まりから、種を固定した乱数で作る。行ごとに
  余り … 描いた点なのに、式を満たさない（残差 / 勾配で測った距離）
  欠け … 式を満たす点（細かい格子の符号の変わり目・乱数の点）なのに、近くに何も描かれていない
  塗り … 領域の内の点が塗られていない・外の点が塗られている
  縁   … 入る境目が破線・入らない境目が実線
  大きさ … 面積・体積・長さが、別に計算した値と違う
を数える。どの行も Python の側で 1 つの集合（`Fig`）として持ち、同じ集合の別の書き方（`same`）は同じ集合で確かめる。
要るもの: numpy・scipy
"""
import argparse
import os
import subprocess
import sys
import threading

import numpy as np
from scipy.spatial import cKDTree

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
np.seterr(all="ignore")

NAMES = {
    "sin": np.sin, "cos": np.cos, "tan": np.tan, "exp": np.exp, "ln": np.log, "sqrt": np.sqrt, "abs": np.abs, "floor": np.floor,
    "atan": np.arctan, "sinh": np.sinh, "cosh": np.cosh, "tanh": np.tanh, "pi": np.pi, "e": np.e, "max": np.maximum, "min": np.minimum,
}


def fn(text, names):
    """Python の式の文 → 配列の関数（名前は座標の順）"""
    code = compile(text, text, "eval")

    def f(*xs):
        v = eval(code, {"__builtins__": {"__import__": __import__}}, {**NAMES, **dict(zip(names, xs))})
        return np.broadcast_to(np.asarray(v, float), np.shape(xs[0])).copy()

    return f


def tx(text):
    """Python の式の文 → エンジンの文"""
    return text.replace("**", "^")


# ---- 条件の木（不等式の領域） ----
class Atom:
    """a rel b。rel は < <= > >= """

    def __init__(self, a, rel, b, names="xy"):
        self.a, self.rel, self.b, self.names = a, rel, b, names
        self.f = fn(f"({a})-({b})", names)

    def text(self):
        return f"{tx(self.a)}{self.rel}{tx(self.b)}"

    def value(self, *p):
        """≤ 0 が中"""
        v = self.f(*p)
        return v if self.rel[0] == "<" else -v

    def inside(self, *p):
        v = self.value(*p)
        return (v <= 0) if len(self.rel) == 2 else (v < 0)

    def edge(self, near, *p):
        """境目の近くの点を境目の上と見て、入るか。(入る, 境目の上)"""
        v = self.value(*p)
        on = near(self, *p)
        return np.where(on, len(self.rel) == 2, v < 0), on

    def atoms(self):
        return [self]


class Join:
    def __init__(self, op, *parts):
        self.op, self.parts = op, parts

    def text(self):
        s = {"and": "∧", "or": "∨"}[self.op]
        return s.join(f"({p.text()})" if isinstance(p, Join) else p.text() for p in self.parts)

    def inside(self, *p):
        r = [q.inside(*p) for q in self.parts]
        return np.logical_and.reduce(r) if self.op == "and" else np.logical_or.reduce(r)

    def edge(self, near, *p):
        r = [q.edge(near, *p) for q in self.parts]
        v = np.logical_and.reduce([a for a, _ in r]) if self.op == "and" else np.logical_or.reduce([a for a, _ in r])
        return v, np.logical_or.reduce([b for _, b in r])

    def atoms(self):
        return [a for p in self.parts for a in p.atoms()]


class Fig:
    """1 行と、その行が描くはずの集合。
    row: エンジンの文（`%…` の設定も入れたもの）
    kind: curve（線・点）・region（2D の塗り）・surface（3D の面）・solid（3D の中身のある立体。面だけを見る）・points・
          fill（must の点が塗られ、no の点が塗られていない）・inside（立体。must の点が中、no の点が外）
    must: 描かれているはずの点（n×3）
    dist: 点（n×3）→ 集合までの距離の見積もり（None なら must への距離だけで見る）
    size: (名前, 値, 許す割合)
    cond: region の条件の木
    """

    def __init__(self, area, row, kind, must=None, dist=None, size=None, cond=None, view=5.0, tol=None, step=None, empty=False, note="", vtol=0.02, no=None, light=False):
        self.area, self.row, self.kind, self.must, self.dist = area, row, kind, must, dist
        self.size, self.cond, self.view, self.empty, self.note = size, cond, view, empty, note
        self.tol = tol or (0.03 if kind in ("curve", "points", "region") else 0.12)
        self.step = step or self.tol
        self.vtol, self.no, self.light = vtol, no, light
        self.box = np.array([view] * 3) if np.isscalar(view) else np.array(view, float)


# ---- 描いたもの ----
class Drawn:
    def __init__(self, state, kind, data, ms):
        self.state, self.kind, self.ms = state, kind, ms
        f = [np.frombuffer(d, "<f4").astype(float) for d in data] if data else [np.zeros(0)] * 10
        self.pos = f[0].reshape(-1, 3)
        self.idx = np.frombuffer(data[1], "<u4").reshape(-1, 3).astype(int) if data else np.zeros((0, 3), int)
        self.solid, self.dashed, self.holes, self.marks, self.extra, self.scene, self.fill = (f[k].reshape(-1, 3) for k in range(2, 9))
        self.values = f[9]
        tris = self.pos[self.idx] if len(self.idx) else np.zeros((0, 3, 3))
        fill = self.fill.reshape(-1, 3, 3) if len(self.fill) % 3 == 0 else np.zeros((0, 3, 3))
        tris = np.concatenate([tris, fill])
        self.tris = tris[np.isfinite(tris).all((1, 2))]
        lines = [self.solid, self.extra, self.scene]
        if not len(self.idx):
            lines.append(self.pos)
        self.lines = segments(lines)
        self.dash = segments([self.dashed])

    def bare(self):
        return not len(self.tris) and not len(self.lines) and not len(self.dash) and not len(self.marks) and not len(self.holes)


def segments(parts):
    """NaN で切った折れ線の並び → 線分（点は長さ 0 の線分）"""
    out = [np.stack([p[:-1], p[1:]], 1) for p in parts if len(p) > 1]
    s = np.concatenate(out) if out else np.zeros((0, 2, 3))
    return s[np.isfinite(s).all((1, 2))]


def clip(segs, box):
    """線分を箱 ±box の中だけにする"""
    if not len(segs):
        return segs
    a, d = segs[:, 0], segs[:, 1] - segs[:, 0]
    with np.errstate(all="ignore"):
        t = np.stack([(-box - a) / d, (box - a) / d])
    still = d == 0
    lo = np.where(still, np.where(np.abs(a) <= box, -np.inf, np.inf), t.min(0)).max(1).clip(0, None)
    hi = np.where(still, np.inf, t.max(0)).min(1).clip(None, 1)
    ok = lo <= hi
    return np.stack([a + d * lo[:, None], a + d * hi[:, None]], 1)[ok]


def along(segs, step):
    """線分の上の点（間隔 step 以下）"""
    if not len(segs):
        return np.zeros((0, 3))
    n = np.maximum(1, np.ceil(np.linalg.norm(segs[:, 1] - segs[:, 0], axis=1) / step).astype(int))
    n = np.minimum(n, 4000)
    k = np.repeat(np.arange(len(segs)), n + 1)
    t = np.concatenate([np.arange(m + 1) / m for m in n])
    return segs[k, 0] + (segs[k, 1] - segs[k, 0]) * t[:, None]


def over(tris, step, most=400000):
    """三角形の上の点（間隔 step ほど）"""
    if not len(tris):
        return np.zeros((0, 3))
    edge = np.max([np.linalg.norm(tris[:, a] - tris[:, b], axis=1) for a, b in ((0, 1), (1, 2), (2, 0))], axis=0)
    out = [tris.reshape(-1, 3), tris.mean(1)]
    for m in range(2, 60):
        sel = tris[(edge > step * (m - 1)) & ((edge <= step * m) | (m == 59))]
        if len(sel):
            for i in range(m + 1):
                for j in range(m + 1 - i):
                    a, b = i / m, j / m
                    out.append(sel[:, 0] * (1 - a - b) + sel[:, 1] * a + sel[:, 2] * b)
    p = np.concatenate(out)
    return p if len(p) < most else p[np.random.default_rng(0).choice(len(p), most, replace=False)]


def covered(tris, pts):
    """平面の点が、どれかの三角形に入るか（横と奥だけ見る）"""
    hit = np.zeros(len(pts), bool)
    if not len(tris):
        return hit
    tree = cKDTree(pts[:, :2])
    c = tris[:, :, :2].mean(1)
    r = np.max(np.linalg.norm(tris[:, :, :2] - c[:, None], axis=2), axis=1)
    near = tree.query_ball_point(c, r + 1e-9)
    n = np.array([len(v) for v in near])
    if not n.sum():
        return hit
    t = np.repeat(np.arange(len(tris)), n)
    q = np.concatenate([np.asarray(v, int) for v in near if len(v)])
    a, b, d = tris[t, 0, :2], tris[t, 1, :2], tris[t, 2, :2]
    p = pts[q, :2]
    cr = lambda u, v: u[:, 0] * v[:, 1] - u[:, 1] * v[:, 0]
    s1, s2, s3 = cr(b - a, p - a), cr(d - b, p - b), cr(a - d, p - d)
    eps = 1e-9
    ok = ((s1 >= -eps) & (s2 >= -eps) & (s3 >= -eps)) | ((s1 <= eps) & (s2 <= eps) & (s3 <= eps))
    hit[q[ok]] = True
    return hit


def enclosed(tris, pts):
    """閉じた面の中の点か（少し傾けた縦の線が、点より上で面を横切る回数の偶奇）。面は表示範囲の端でふたをされていないことがあるので、
    上と下で偶奇が違えば、両方向の向き付きの数で決める"""
    shear = np.array([0.0137, 0.0071])
    t = tris.copy()
    t[:, :, :2] += t[:, :, 2:] * shear
    p = pts.copy()
    p[:, :2] += p[:, 2:] * shear
    a, b, c = t[:, 0, :2], t[:, 1, :2], t[:, 2, :2]
    cr = lambda u, v: u[:, 0] * v[:, 1] - u[:, 1] * v[:, 0]
    area2 = cr(b - a, c - a)
    keep = np.abs(area2) > 1e-14
    t, a, b, c, area2 = t[keep], a[keep], b[keep], c[keep], area2[keep]
    m = t[:, :, :2].mean(1)
    r = np.max(np.linalg.norm(t[:, :, :2] - m[:, None], axis=2), axis=1)
    near = cKDTree(p[:, :2]).query_ball_point(m, r + 1e-9)
    n = np.array([len(v) for v in near])
    up = np.zeros(len(p))
    if n.sum():
        k = np.repeat(np.arange(len(t)), n)
        q = np.concatenate([np.asarray(v, int) for v in near if len(v)])
        w0 = cr(b[k] - p[q, :2], c[k] - p[q, :2]) / area2[k]
        w1 = cr(c[k] - p[q, :2], a[k] - p[q, :2]) / area2[k]
        w2 = 1 - w0 - w1
        ok = (w0 >= 0) & (w1 >= 0) & (w2 >= 0)
        z = w0 * t[k, 0, 2] + w1 * t[k, 1, 2] + w2 * t[k, 2, 2]
        s = np.sign(area2[k])
        # 上の面なら +1、下の面なら −1 が、点の上で残る
        np.add.at(up, q[ok & (z > p[q, 2])], s[ok & (z > p[q, 2])])
        down = np.zeros(len(p))
        np.add.at(down, q[ok & (z < p[q, 2])], s[ok & (z < p[q, 2])])
        up = np.where(np.abs(up) >= np.abs(down), up, -down)
    return np.round(up) != 0


# ---- 式の側の点 ----
def gradient(f, p, dims, h=1e-5):
    g = []
    for k in range(dims):
        d = np.zeros(p.shape[1])
        d[k] = h
        g.append((f(*(p + d).T[:dims]) - f(*(p - d).T[:dims])) / (2 * h))
    return np.sqrt(np.sum(np.square(g), 0))


def level_distance(f, dims):
    """F = 0 までの距離の見積もり（曲がりも入れて: 近くの点での値の大きさと比べる）"""

    def d(p):
        p = p[:, : max(dims, 3)]
        v = np.abs(f(*p.T[:dims]))
        g = gradient(f, p, dims)
        first = v / g
        # 尖った点・二重の点では勾配が 0: 距離 r の球の上で符号か大きさが届くかで見る
        rng = np.random.default_rng(1)
        best = first
        bad = ~(first < 0.003)
        if bad.any():
            q = p[bad]
            got = np.full(len(q), np.inf)
            s0 = np.sign(f(*q.T[:dims]))
            for r in (0.003, 0.01, 0.02, 0.04, 0.08, 0.15):
                for _ in range(24):
                    u = rng.normal(size=(len(q), p.shape[1]))
                    u[:, dims:] = 0
                    u *= r / np.linalg.norm(u, axis=1)[:, None]
                    w = f(*(q + u).T[:dims])
                    flip = (np.sign(w) != s0) & np.isfinite(w)
                    got = np.where(flip, np.minimum(got, r), got)
            best = first.copy()
            best[bad] = np.fmin(first[bad], got)
        return np.where(np.isfinite(best), best, np.inf)

    return d


def zeros_on_grid(f, view, dims, n, rng=None):
    """格子の線の上で F の符号が変わる所を二分して、F = 0 の点を集める（極は捨てる）"""
    lo, hi = (np.array([-view] * dims), np.array([view] * dims)) if np.isscalar(view) else (np.array(view[0:2 * dims:2]), np.array(view[1:2 * dims:2]))
    off = np.array([0.31, 0.47, 0.59])[:dims]
    axes = [lo[k] + (np.arange(n) + off[k]) * (hi[k] - lo[k]) / n for k in range(dims)]
    grid = np.meshgrid(*axes, indexing="ij")
    v = f(*grid)
    out = []
    for k in range(dims):
        a = [slice(None)] * dims
        b = [slice(None)] * dims
        a[k], b[k] = slice(0, -1), slice(1, None)
        va, vb = v[tuple(a)], v[tuple(b)]
        sel = np.isfinite(va) & np.isfinite(vb) & (np.sign(va) * np.sign(vb) < 0)
        p = np.stack([g[tuple(a)][sel] for g in grid], 1)
        q = np.stack([g[tuple(b)][sel] for g in grid], 1)
        s = np.sign(va[sel])
        big = np.maximum(np.abs(va[sel]), np.abs(vb[sel]))
        for _ in range(45):
            m = (p + q) / 2
            w = f(*m.T)
            left = np.sign(w) == s
            p = np.where(left[:, None], m, p)
            q = np.where(left[:, None], q, m)
        # 両側とも 0 に近づくもの（跳びで、片側の極限だけが 0 の所は解でない）
        ok = np.maximum(np.abs(f(*p.T)), np.abs(f(*q.T))) < 1e-6 * (1 + big)
        out.append(((p + q) / 2)[ok])
    r = np.concatenate(out)
    return np.concatenate([r, np.zeros((len(r), 3 - dims))], 1)


# ---- 答え合わせ ----
def check(fig, d):
    """食い違いの文の並び（空なら合っている）"""
    if d.state != "ok":
        return [f"{d.state}: {d.kind}"]
    bad = []
    if fig.empty:
        return [] if d.bare() else ["余り: 空のはずなのに描いている"]
    if d.bare():
        if fig.must is not None and len(fig.must):
            return ["空: 何も描かれていない"]
        return []
    tol = fig.tol
    if fig.kind == "region":
        return region(fig, d)
    if fig.kind in ("fill", "inside"):
        hit = (covered if fig.kind == "fill" else enclosed)(d.tris, np.concatenate([fig.must, fig.no]))
        miss, extra = ~hit[: len(fig.must)], hit[len(fig.must) :]
        for name, m, p in (("塗られていない", miss, fig.must), ("外なのに塗っている", extra, fig.no)):
            if m.sum() > max(2, 0.002 * len(m)):
                bad.append(f"塗り: {name} {m.sum()}/{len(m)} 点 at {np.round(p[np.argmax(m)], 4).tolist()}")
        return bad
    d.lines, d.dash = clip(d.lines, fig.box * 1.001), clip(d.dash, fig.box * 1.001)
    pts = np.concatenate([along(d.lines, fig.step), along(d.dash, fig.step), over(d.tris, fig.step), d.marks])
    # 頂点と、線分・三角形の真ん中（真ん中は、線の折れの分だけゆるく見る）
    vert = np.concatenate([d.lines.reshape(-1, 3), d.tris.reshape(-1, 3)])
    mid = np.concatenate([d.lines.mean(1), d.tris.mean(1)])
    vert, mid = (v[(np.abs(v) <= fig.box * 1.0005).all(1)] for v in (vert, mid))
    if fig.must is not None and len(fig.must):
        r, _ = cKDTree(pts).query(fig.must)
        # 白丸の近くは描かなくてよい
        if len(d.holes):
            r = np.where(cKDTree(d.holes).query(fig.must)[0] < 2 * tol, 0, r)
        lost = r > tol
        few = max(0, int(0.0005 * len(r)))
        if lost.sum() > few:
            bad.append(f"欠け: {lost.sum()}/{len(r)} 点。いちばん遠い {r.max():.3g} at {np.round(fig.must[np.argmax(r)], 4).tolist()}")
    for name, v, most in (("余り", vert, fig.vtol), ("余り（線・面の途中）", mid, max(fig.tol, 2 * fig.vtol))):
        if not len(v):
            continue
        most_points = 4000 if fig.light else 40000
        v = v if len(v) < most_points else v[np.random.default_rng(0).choice(len(v), most_points, replace=False)]
        r = fig.dist(v) if fig.dist else cKDTree(fig.must).query(v)[0]
        out = r > (most if fig.dist else 1.5 * fig.tol)
        if out.sum() > 0.0005 * len(v):
            k = int(np.argmax(np.where(np.isfinite(r), r, 1e9)))
            bad.append(f"{name}: {out.sum()}/{len(v)} 点。{r[k]:.3g} at {np.round(v[k], 4).tolist()}")
            break
    if fig.size:
        name, want, rate = fig.size
        got = {"長さ": lambda: np.linalg.norm(d.lines[:, 1] - d.lines[:, 0], axis=1).sum(), "面積": lambda: area(d.tris), "体積": lambda: volume(d.tris)}[name]()
        if abs(got - want) > rate * abs(want):
            bad.append(f"大きさ: {name} {got:.5g}、式から {want:.5g}")
    return bad


def area(t):
    return 0.5 * np.linalg.norm(np.cross(t[:, 1] - t[:, 0], t[:, 2] - t[:, 0]), axis=1).sum()


def volume(t):
    return abs(np.einsum("ij,ij->i", t[:, 0], np.cross(t[:, 1], t[:, 2])).sum() / 6)


def region(fig, d):
    bad = []
    rng = np.random.default_rng(3)
    view = fig.view
    p = rng.uniform(-view, view, (40000, 3))
    p[:, 2] = 0
    inn = fig.cond.inside(*p.T[:2])
    # 境目から tol 以上離れた点だけ見る
    keep = np.ones(len(p), bool)
    for a in np.arange(16) * np.pi / 8:
        for r in (fig.tol, fig.tol / 2):
            keep &= fig.cond.inside(p[:, 0] + r * np.cos(a), p[:, 1] + r * np.sin(a)) == inn
    hit = covered(d.tris, p)
    miss, extra = keep & inn & ~hit, keep & ~inn & hit
    for name, m in (("塗られていない", miss), ("外なのに塗っている", extra)):
        if m.sum() > 2:
            bad.append(f"塗り: {name} {m.sum()} 点 at {np.round(p[np.argmax(m)][:2], 4).tolist()}")
    # 境目の線
    g = {}

    def near(atom, *q):
        if id(atom) not in g:
            g[id(atom)] = level_distance(atom.f, 2)
        return g[id(atom)](np.stack([*q, np.zeros(len(q[0]))], 1)) < 0.015

    def jumps(atom, *q):
        """F が 0 を通らずに飛ぶ所（極・段差）か"""
        v = [atom.f(q[0] + 1e-4 * np.cos(a), q[1] + 1e-4 * np.sin(a)) for a in np.arange(8) * np.pi / 4]
        size = np.nanmin(np.abs(v), 0)
        # 片側の極限だけが 0 の段差も
        return ~(size < 0.02) | ~np.isfinite(v).all(0) | (np.ptp(np.array(v), 0) > 0.1)

    inner = lambda s: s[(np.abs(s[:, :2]) < view * 0.995).all(1)]
    for name, segs, want in (("実線", d.lines, True), ("破線", d.dash, False)):
        q = inner(segs.mean(1)) if len(segs) else np.zeros((0, 3))
        if not len(q):
            continue
        v, on = fig.cond.edge(near, *q.T[:2])
        off = ~on
        many = np.sum([near(a, *q.T[:2]) for a in fig.cond.atoms()], 0) > 1
        leap = np.logical_or.reduce([near(a, *q.T[:2]) & jumps(a, *q.T[:2]) for a in fig.cond.atoms()])
        wrong = on & ~many & ~leap & (v != want)
        # 段差・極の線: 線のちょうど上の値で見る（段差は切りのよい所にあるので、桁をそろえてから）
        if leap.any():
            p2 = np.round(q[leap & ~many], 4)
            exact = fig.cond.inside(*p2.T[:2])
            # 極の上（値が無いか、とても大きい）は見ない
            tame = np.logical_and.reduce([np.abs(a.f(*p2.T[:2])) < 100 for a in fig.cond.atoms()])
            # 段差の線の交わる角のそばは、桁をそろえても角の点にならない
            corner = (np.abs(p2 * 2 - np.round(p2 * 2)) < 0.02)[:, :2].all(1)
            # 線の上に乗っている（すぐ両側で内と外が変わる）点だけ
            wrong[np.flatnonzero(leap & ~many)[(exact != want) & tame & ~corner & (np.abs(p2 * 8 - np.round(p2 * 8)) < 1e-9)[:, :2].any(1)]] = True
        # 角のそばは、境目の 2 本が両方とも近くにある
        if off.sum() > 0.01 * len(q) + 2:
            bad.append(f"縁: {name}が境目に無い {off.sum()}/{len(q)} at {np.round(q[np.argmax(off)][:2], 4).tolist()}")
        if wrong.sum() > 0.01 * len(q) + 6:
            bad.append(f"縁: {name}の種類 {wrong.sum()}/{len(q)} at {np.round(q[np.argmax(wrong)][:2], 4).tolist()}")
    # 境目なのに線が無い
    lines = np.concatenate([along(d.lines, 0.02), along(d.dash, 0.02)])
    for a in fig.cond.atoms():
        z = zeros_on_grid(a.f, view * 0.98, 2, 90)
        if not len(z):
            continue
        # その両側で、内と外が変わる所だけ
        side = np.zeros((2, len(z)), bool)
        for t in np.arange(12) * np.pi / 6:
            i = fig.cond.inside(z[:, 0] + 0.01 * np.cos(t), z[:, 1] + 0.01 * np.sin(t))
            side[0] |= i
            side[1] |= ~i
        z = z[side.all(0)]
        if not len(z):
            continue
        r = cKDTree(lines).query(z)[0] if len(lines) else np.full(len(z), 9.0)
        if (r > fig.tol).sum() > 2:
            bad.append(f"縁: 境目の線が無い {(r > fig.tol).sum()}/{len(z)} at {np.round(z[np.argmax(r)][:2], 4).tolist()}")
            break
    return bad


# ---- エンジンを動かす ----
class Engine:
    def __init__(self, path):
        self.path, self.p = path, None

    def ask(self, row, limit=120):
        if self.p is None or self.p.poll() is not None:
            self.p = subprocess.Popen([self.path], stdin=subprocess.PIPE, stdout=subprocess.PIPE, stderr=subprocess.DEVNULL)
        timer = threading.Timer(limit, self.p.kill)
        timer.start()
        try:
            self.p.stdin.write((row + "\n").encode())
            self.p.stdin.flush()
            head = self.p.stdout.readline().decode()
            if not head:
                self.p.wait()
                return Drawn("止まった", f"プロセスが終わった（{'時間切れ' if not timer.is_alive() else self.p.returncode}）", [], 0)
            state, kind, sizes, ms = head.rstrip("\n").split("\t")
            data = [self.p.stdout.read(4 * int(n)) for n in sizes.split(",")] if sizes else []
            return Drawn(state, kind, data, int(ms))
        except BrokenPipeError:
            self.p.wait()
            return Drawn("止まった", "プロセスが終わった", [], 0)
        finally:
            timer.cancel()


def main():
    import figure_rows

    ap = argparse.ArgumentParser()
    ap.add_argument("--only")
    ap.add_argument("--seed", type=int, default=8)
    ap.add_argument("--count", type=float, default=1.0)
    ap.add_argument("--jobs", type=int, default=3)
    ap.add_argument("--out")
    ap.add_argument("--grep")
    ap.add_argument("--bin", default=os.path.join(HERE, "../target/fasttest/examples/figure_dump"))
    a = ap.parse_args()
    figs = [f for f in figure_rows.rows(a.seed, a.count, a.only) if not a.grep or a.grep in f.row]
    results = [None] * len(figs)
    lock, at = threading.Lock(), [0]

    def work():
        eng = Engine(a.bin)
        while True:
            with lock:
                k = at[0]
                at[0] += 1
            if k >= len(figs):
                break
            d = eng.ask(figs[k].row)
            try:
                results[k] = (d, check(figs[k], d))
            except Exception as e:  # 検算の側の誤り
                results[k] = (d, [f"検算の誤り: {type(e).__name__} {e}"])
        if eng.p:
            eng.p.kill()

    ts = [threading.Thread(target=work) for _ in range(a.jobs)]
    [t.start() for t in ts]
    [t.join() for t in ts]
    tally = {}
    out = open(a.out, "w") if a.out else sys.stdout
    for f, (d, bad) in zip(figs, results):
        t = tally.setdefault(f.area, [0, 0, {}])
        t[0] += 1
        if bad:
            t[1] += 1
            for b in bad:
                key = b.split(":")[0]
                t[2][key] = t[2].get(key, 0) + 1
            print(f"{f.area}\t{f.row}\t{' ｜ '.join(bad)}\t{d.kind[:160]}\t{d.ms}ms", file=out)
    print(f"{'分野':<14}\t行\t食い違い\t内訳", file=sys.stderr)
    for k, (n, m, w) in tally.items():
        print(f"{k:<14}\t{n}\t{m}\t{w}", file=sys.stderr)
    print(f"合計 {len(figs)} 行・食い違い {sum(t[1] for t in tally.values())} 行", file=sys.stderr)


if __name__ == "__main__":
    main()
