//! BD2: 2D の線を型で描く（実線・破線・白丸・黒丸。文書 11 `docs/plan-set-boundary.md` の 5 章 BD2）。
//!
//! 原子ごとに候補の線（零点 `mesh::implicit_curve_2d`・極と段差 `mesh::jump_curve_2d`・定義域の縁 `mesh::domain_edge_2d`）を作り、
//! つないだ折れ線の線分の中点で 3 つ組（[`SetScene::triples`]）を調べて、含む縁・薄い部分は実線、含まない縁・切れ目は破線、
//! 境界でない所は捨てる。隣り合う線分で種類が変わる所は、二分法で変わり目を詰める。
//! 特別な点（孤立した零点・種類の変わり目・2 つの原子の候補の交点・線の上でほかの原子が符号を変えずに 0 に触れる点）は、中心とまわりの所属と、来ている線の種類から、
//! 「線と違う側の点」だけに白丸・黒丸を付ける（3 章の D4）。
//!
//! 段差・定義域の縁（[`Cand::Jump`]）の点は、飛ぶ所を挟んで二分法で詰め（64 回。浮動小数点の隣どうしまで）、
//! 挟んだ区間の中のいちばん短い小数の点に寄せる（`floor(x)` の x = 1 は 1 ちょうど、`√x` の x = 0 は 0 ちょうど）。
//! 極（[`Cand::Pole`]）は点の上で定義されないとして、計算しない（1/x の x = 10⁻¹³ は有限の大きな値になるため）。

use super::{Cand, EdgeKind, Node, SetScene};
use crate::logic::Op;
use crate::mesh::{self, Domain};

type P = [f64; 3];

/// 2D の線と印（[`outline_2d`]）
#[derive(Debug, Clone, Default)]
pub struct Outline2d {
    /// 実線（含む縁・薄い部分）。(x, y, 0) の並びで、NaN の組で折れ線を区切る
    pub solid: Vec<f32>,
    /// 破線（含まない縁・切れ目）
    pub dashed: Vec<f32>,
    /// 破線のうち切れ目（両側が V で、線の上は V でない）だけの折れ線（文書 11 の PT2。升の連結成分を切れ目で分ける）
    pub cracks: Vec<f32>,
    /// 白丸（線・塗りの側なのに V に入らない点）
    pub holes: Vec<f32>,
    /// 黒丸（破線・塗っていない側なのに V に入る点）
    pub marks: Vec<f32>,
    /// `set_info` の最初の 8 個: [開閉 (0 開かつ閉 / 1 開 / 2 閉 / 3 どちらでもない), 境界の長さ, そのうち V に入る分,
    /// 薄い部分の長さ, 切れ目の長さ, 白丸の数, 黒丸の数, 表示範囲の端で切れたか 0/1]
    pub info: [f64; 8],
    /// GPU が実線を引いてよい原子のビット（所属の式が「かつ」1 つで、その原子の `≤` の線が全部「含む縁」のときだけ。
    /// 実線が全部 GPU で引けないときは 0。呼ぶ側が原子の番号を不等式の番号に読み替える）
    pub gpu_lines: u32,
}

/// 候補の線の出どころ（白丸・黒丸の決まりで、同じ線の腕をまとめるのに使う）
#[derive(Clone, Copy)]
struct Source {
    cand: Cand,
    /// 候補の番号（原子 × 種類で一意）
    id: usize,
}

/// 特別な点の記録
struct Special {
    p: P,
    /// (候補の番号, その候補の線の、この点の両脇の種類)
    arms: Vec<(usize, EdgeKind)>,
    zero: Vec<usize>,
    undefined: Vec<usize>,
    /// ニュートン法で寄せてよい（零点の候補だけから来た点）
    refine: bool,
}

fn sub(a: P, b: P) -> P {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}

fn lerp(a: P, b: P, t: f64) -> P {
    [a[0] + (b[0] - a[0]) * t, a[1] + (b[1] - a[1]) * t, a[2] + (b[2] - a[2]) * t]
}

fn dist(a: P, b: P) -> f64 {
    let d = sub(a, b);
    (d[0] * d[0] + d[1] * d[1]).sqrt()
}

fn is_solid(k: EdgeKind) -> bool {
    matches!(k, EdgeKind::Closed | EdgeKind::Thin)
}

fn is_dashed(k: EdgeKind) -> bool {
    matches!(k, EdgeKind::Open | EdgeKind::Crack)
}

fn is_boundary(k: EdgeKind) -> bool {
    k != EdgeKind::None
}

/// 引いた線分（升に入れて、点から近い線分を探す）
struct Drawn {
    size: f64,
    cells: crate::adaptive::HashMap<(i64, i64), Vec<(P, P)>>,
}

impl Drawn {
    fn key(&self, p: P) -> (i64, i64) {
        ((p[0] / self.size).floor() as i64, (p[1] / self.size).floor() as i64)
    }

    fn add(&mut self, a: P, b: P) {
        let (k0, k1) = (self.key([a[0].min(b[0]), a[1].min(b[1]), 0.0]), self.key([a[0].max(b[0]), a[1].max(b[1]), 0.0]));
        if (k1.0 - k0.0).abs() > 4 || (k1.1 - k0.1).abs() > 4 {
            return;
        }
        for x in k0.0..=k1.0 {
            for y in k0.1..=k1.1 {
                self.cells.entry((x, y)).or_default().push((a, b));
            }
        }
    }

    /// 点 p から tol 以内に線分があるか
    fn near(&self, p: P, tol: f64) -> bool {
        let (kx, ky) = self.key(p);
        let cells = (-1..=1).flat_map(|dx| (-1..=1).map(move |dy| (kx + dx, ky + dy)));
        cells.filter_map(|c| self.cells.get(&c)).flatten().any(|&(a, b)| segment_dist(p, a, b) <= tol)
    }
}

/// 点 p と線分 ab の距離（平面）
fn segment_dist(p: P, a: P, b: P) -> f64 {
    let d = sub(b, a);
    let len2 = d[0] * d[0] + d[1] * d[1];
    let t = if len2 > 0.0 { (((p[0] - a[0]) * d[0] + (p[1] - a[1]) * d[1]) / len2).clamp(0.0, 1.0) } else { 0.0 };
    dist(p, lerp(a, b, t))
}

/// 原子 k の値（点ごと）
pub fn atom_values_at(scene: &SetScene, k: usize, pts: &[P]) -> Vec<f64> {
    let cols: [Vec<f64>; 3] = [0, 1, 2].map(|c| pts.iter().map(|p| p[c]).collect());
    scene.atom_values(k, &cols, pts.len())
}

/// 区間 [a, b]（向きは問わない）の中の、いちばん短い小数（0 を含めば 0）
pub fn shortest(a: f64, b: f64) -> f64 {
    let (lo, hi) = (a.min(b), a.max(b));
    if !(lo.is_finite() && hi.is_finite()) {
        return 0.5 * (a + b);
    }
    if lo <= 0.0 && 0.0 <= hi {
        return 0.0;
    }
    if lo == hi {
        return lo;
    }
    let mid = 0.5 * (lo + hi);
    for d in 1..=17usize {
        if let Ok(r) = format!("{:.*e}", d - 1, mid).parse::<f64>() {
            if lo <= r && r <= hi {
                return r;
            }
        }
    }
    mid
}

/// 挟んだ区間 [lo, hi] の中の、簡単な数（[`snap_jumps`] の説明）。`size` は表示範囲の対角線
pub fn snap_between(lo: f64, hi: f64, size: f64) -> f64 {
    let w = 1e-12 * size;
    let (l, h) = (lo.min(hi) - w, lo.max(hi) + w);
    let mid = 0.5 * (l + h);
    if l <= 0.0 && 0.0 <= h {
        return 0.0;
    }
    for q in 1..=1000u32 {
        let r = (mid * f64::from(q)).round() / f64::from(q);
        if l <= r && r <= h {
            return r;
        }
    }
    let r = shortest(l, h);
    let digits = format!("{:e}", r).split('e').next().map_or(17, |m| m.replace(['.', '-'], "").len());
    if digits <= 6 {
        r
    } else {
        shortest(lo, hi)
    }
}

/// 飛ぶ所の線の上の種類の変わり目を、線に沿って、すぐ近くで符号が変わる原子の零点のちょうど上へ寄せる。
/// 点の上の所属は「0 から eps 以内なら 0」で決まるので、二分法で求めた変わり目は零点から eps の分だけずれる
/// （`y ≥ √x` の定義域の縁 x = 0 の上で y = −10⁻⁶ ほど。そこでは中心が V に入らず、偽の白丸になった）。
/// `window` の中で符号が変わる原子が無ければ元の点
fn onto_zero_along(scene: &SetScene, p: P, tangent: P, window: f64) -> P {
    let len = tangent[0].hypot(tangent[1]);
    if !(len > 0.0) {
        return p;
    }
    let t = [tangent[0] / len * window, tangent[1] / len * window, 0.0];
    let class = |v: f64| if !v.is_finite() { 3u8 } else if v < 0.0 { 0 } else if v == 0.0 { 1 } else { 2 };
    // 0 に近いかは見ない（点の上の所属の幅と、atoms_zero_at の幅が同じとは限らない）。幅の中で符号が変わる原子を探す
    for j in (0..scene.atoms.len()).filter(|j| !scene.relative.contains(j)) {
        let (mut a, mut b) = (sub(p, t), [p[0] + t[0], p[1] + t[1], 0.0]);
        let v = atom_values_at(scene, j, &[a, b]);
        if !(v[0].is_finite() && v[1].is_finite() && v[0] * v[1] < 0.0) {
            continue;
        }
        let ca = class(v[0]);
        for _ in 0..64 {
            let m = lerp(a, b, 0.5);
            if class(atom_values_at(scene, j, &[m])[0]) == ca {
                a = m;
            } else {
                b = m;
            }
        }
        return [snap_between(a[0], b[0], scene.size), snap_between(a[1], b[1], scene.size), 0.0];
    }
    p
}

/// 段差・定義域の縁の点を、飛ぶ所のちょうど上に寄せる（モジュールの説明）。挟めなければ元の点
pub(super) fn snap_jumps(scene: &SetScene, k: usize, pts: &[P], normals: &[P], delta: f64) -> Vec<P> {
    let n = pts.len();
    let mut a: Vec<P> = (0..n).map(|i| lerp(pts[i], sub(pts[i], normals[i]), delta)).collect();
    let mut b: Vec<P> = (0..n).map(|i| lerp(pts[i], [pts[i][0] + normals[i][0], pts[i][1] + normals[i][1], pts[i][2] + normals[i][2]], delta)).collect();
    let class = |v: f64| if !v.is_finite() { 3u8 } else if v < 0.0 { 0 } else if v == 0.0 { 1 } else { 2 };
    let va = atom_values_at(scene, k, &a);
    let vb = atom_values_at(scene, k, &b);
    let active: Vec<usize> = (0..n).filter(|&i| class(va[i]) != class(vb[i])).collect();
    if !active.is_empty() {
        for _ in 0..64 {
            let mids: Vec<P> = active.iter().map(|&i| lerp(a[i], b[i], 0.5)).collect();
            let vm = atom_values_at(scene, k, &mids);
            for (s, &i) in active.iter().enumerate() {
                if class(vm[s]) == class(va[i]) {
                    a[i] = mids[s];
                } else {
                    b[i] = mids[s];
                }
            }
        }
    }
    // 式の計算の丸めで、飛ぶ所が少しずれることがある（√x は x = −10⁻¹⁷ でも実数として計算され、⌊3x⌋ が 2 になるのは
    // x = 2/3 の 1 つ先の浮動小数点数のことがある）。対角線の 10⁻¹² 倍だけ広げた幅の中に、分母が 1000 までの分数（0・整数も）か
    // 有効数字 6 桁までの小数があれば、そこに寄せる。無ければ、挟んだ区間の中のいちばん短い小数
    let snap = |lo: f64, hi: f64| snap_between(lo, hi, scene.size);
    let mut out = pts.to_vec();
    for &i in &active {
        out[i] = [snap(a[i][0], b[i][0]), snap(a[i][1], b[i][1]), 0.0];
    }
    out
}

/// NaN で区切った点の列から、線分をつないだ折れ線と、長さの無い点（孤立した零点）を作る。`tol` より近い点は同じ点
fn chain(raw: &[f32], tol: f64) -> (Vec<Vec<P>>, Vec<P>) {
    let pts: Vec<Option<P>> = raw
        .chunks_exact(3)
        .map(|c| (c[0].is_finite() && c[1].is_finite()).then(|| [crate::origin::abs64(c[0], 0), crate::origin::abs64(c[1], 1), 0.0]))
        .collect();
    let mut dots = Vec::new();
    let mut nodes: Vec<P> = Vec::new();
    let mut grid: crate::adaptive::HashMap<(i64, i64), Vec<usize>> = Default::default();
    let key = |p: P| ((p[0] / tol).floor() as i64, (p[1] / tol).floor() as i64);
    let mut node_of = |p: P, nodes: &mut Vec<P>| -> usize {
        let (kx, ky) = key(p);
        for dx in -1..=1 {
            for dy in -1..=1 {
                if let Some(v) = grid.get(&(kx + dx, ky + dy)) {
                    if let Some(&i) = v.iter().find(|&&i| dist(nodes[i], p) <= tol) {
                        return i;
                    }
                }
            }
        }
        nodes.push(p);
        grid.entry((kx, ky)).or_default().push(nodes.len() - 1);
        nodes.len() - 1
    };
    let mut segs: Vec<(usize, usize)> = Vec::new();
    for i in 0..pts.len() {
        let Some(a) = pts[i] else { continue };
        let prev = if i > 0 { pts[i - 1] } else { None };
        match pts.get(i + 1).copied().flatten() {
            Some(b) => {
                let (na, nb) = (node_of(a, &mut nodes), node_of(b, &mut nodes));
                if na == nb {
                    dots.push(a);
                } else {
                    segs.push((na, nb));
                }
            }
            None if prev.is_none() => dots.push(a),
            None => {}
        }
    }
    // 同じ 2 点の線分は 1 本にする
    let mut seen: crate::adaptive::HashMap<(usize, usize), ()> = Default::default();
    segs.retain(|&(a, b)| seen.insert((a.min(b), a.max(b)), ()).is_none());
    let mut adj: Vec<Vec<(usize, usize)>> = vec![Vec::new(); nodes.len()];
    for (s, &(a, b)) in segs.iter().enumerate() {
        adj[a].push((s, b));
        adj[b].push((s, a));
    }
    let mut used = vec![false; segs.len()];
    let mut lines = Vec::new();
    let order: Vec<usize> = (0..nodes.len()).filter(|&v| adj[v].len() != 2).chain((0..nodes.len()).filter(|&v| adj[v].len() == 2)).collect();
    for start in order {
        while adj[start].iter().any(|&(s, _)| !used[s]) {
            let mut line = vec![nodes[start]];
            let mut cur = start;
            while let Some(&(s, next)) = adj[cur].iter().find(|&&(s, _)| !used[s]) {
                used[s] = true;
                line.push(nodes[next]);
                cur = next;
                if adj[cur].len() != 2 || cur == start {
                    break;
                }
            }
            lines.push(line);
        }
    }
    (lines, dots)
}

/// 折れ線の線分ごとの中点・単位法線
fn mids_normals(line: &[P]) -> (Vec<P>, Vec<P>) {
    let mut mids = Vec::with_capacity(line.len());
    let mut normals = Vec::with_capacity(line.len());
    for w in line.windows(2) {
        let d = sub(w[1], w[0]);
        let len = (d[0] * d[0] + d[1] * d[1]).sqrt().max(1e-300);
        mids.push(lerp(w[0], w[1], 0.5));
        normals.push([-d[1] / len, d[0] / len, 0.0]);
    }
    (mids, normals)
}

/// 点を零点の原子の上へ寄せる（2 つあれば交点へ 2 元のニュートン法、1 つなら勾配の向きへ。4 回。1 マスより動けばやめる）。
///
/// 零点の原子が 1 つだけの点（その原子の線の上の、種類の変わり目）は、ほかの原子の零点の線が 1 マスより近ければ、いちばん近いもの
/// （[`partner`]）との交点へ寄せる（#371）。変わり目は、側の点（± δ）がもう 1 本の線をまたぐ所で見つかるので、角から δ ほどずれる
/// （閉じた三角形 $x \ge 0,\ y \ge 0,\ x + y \le 1$ から開いた三角形を抜いた角 $(1/2, 0)$ で、線 $x + y = 1/2$ の上の変わり目は $(0.5006, -0.0006)$）。
/// ずれた点では、角を作るもう 1 つの原子が許し ε の外で「ちょうど 0」にならず、閉じた角に白丸が付いて「開でも閉でもない」になっていた。
/// 同じ原子が 2 回並んでも（変わり目の原子が、点の上で 0 の原子にも入る）1 つに数える（前は 2 元の式が退化して、寄せずに止まった）
fn refine(scene: &SetScene, p: P, zero: &[usize], cell: f64) -> P {
    let mut ks: Vec<usize> = Vec::with_capacity(2);
    for &j in zero {
        if !scene.relative.contains(&j) && !ks.contains(&j) && ks.len() < 2 {
            ks.push(j);
        }
    }
    if ks.is_empty() {
        return p;
    }
    if ks.len() == 1 {
        if let Some(j) = partner(scene, p, ks[0], cell) {
            let (q, ok) = newton(scene, p, &[ks[0], j], cell);
            let vals = scene.values(&[q]);
            if ok && [ks[0], j].iter().all(|&a| vals[a][0].abs() <= scene.eps[a]) {
                return q;
            }
        }
    }
    newton(scene, p, &ks, cell).0
}

/// 点 p の近くで、原子 k の線と交わる、ほかの原子（零点までの距離の見積もり |g| / |∇g| が `reach` 以下で、いちばん近いもの）
fn partner(scene: &SetScene, p: P, k: usize, reach: f64) -> Option<usize> {
    let vals = scene.values(&[p]);
    let mut best: Option<(f64, usize)> = None;
    for (j, v) in vals.iter().enumerate() {
        let v = v[0];
        if j == k || scene.relative.contains(&j) || !v.is_finite() {
            continue;
        }
        let slope = scene.slope(j, p);
        if v.abs() > reach * slope {
            continue;
        }
        let d = if v == 0.0 { 0.0 } else { v.abs() / slope };
        if best.is_none_or(|(b, _)| d < b) {
            best = Some((d, j));
        }
    }
    best.map(|(_, j)| j)
}

/// [`refine`] のニュートン法（`ks` は違う原子 1〜2 個）。寄せた点と、途中で止まらずに 4 回回ったか
fn newton(scene: &SetScene, p: P, ks: &[usize], cell: f64) -> (P, bool) {
    let h = 1e-7 * scene.size;
    let mut q = p;
    for _ in 0..4 {
        let stencil = [q, [q[0] + h, q[1], 0.0], [q[0] - h, q[1], 0.0], [q[0], q[1] + h, 0.0], [q[0], q[1] - h, 0.0]];
        let vals: Vec<Vec<f64>> = ks.iter().map(|&k| atom_values_at(scene, k, &stencil)).collect();
        let grad = |v: &[f64]| [(v[1] - v[2]) / (2.0 * h), (v[3] - v[4]) / (2.0 * h)];
        let step = if ks.len() == 2 {
            let (g0, g1) = (grad(&vals[0]), grad(&vals[1]));
            let det = g0[0] * g1[1] - g0[1] * g1[0];
            if !(det.abs() > 1e-12 * (g0[0].hypot(g0[1]) * g1[0].hypot(g1[1])) && det.is_finite()) {
                return (q, false);
            }
            let (f0, f1) = (vals[0][0], vals[1][0]);
            [(f0 * g1[1] - f1 * g0[1]) / det, (g0[0] * f1 - g1[0] * f0) / det]
        } else {
            let g = grad(&vals[0]);
            let n2 = g[0] * g[0] + g[1] * g[1];
            if !(n2 > 0.0 && n2.is_finite()) {
                return (q, false);
            }
            [vals[0][0] * g[0] / n2, vals[0][0] * g[1] / n2]
        };
        if !(step[0].is_finite() && step[1].is_finite()) {
            return (q, false);
        }
        let next = [q[0] - step[0], q[1] - step[1], 0.0];
        if dist(next, p) > cell {
            return (q, false);
        }
        q = next;
    }
    (q, true)
}

/// 候補の線（原子 `cand` の折れ線）の上で、ほかの原子 j が符号を変えずに 0 に触れる点（#373）。(点, j, (折れ線の番号, 点の載る線分の番号))。
///
/// 閉じた正方形の辺の途中の 1 点を $(x-1)^2+(y-0.3)^2 \ne 0$ で除くと、原子 j は線 x = 1 の上で符号を変えず、1 点で 0 に触れるだけなので、
/// 原子 j の線（零点の線）は無く、線どうしの交点としては見つからない。孤立した零点（[`mesh::implicit_curve_2d`] の点）は、格子の線の
/// 近くにあるときしか見つからない（表示範囲 x: −0.3〜1.3・y: −0.4〜1.2、細かさ 150 では、x = 1 が格子の線から 1.3 × 10⁻³ 離れて見つからなかった）。
/// 線の上の見本の点は、横切る原子を本当の値で計算する（[`SetScene::triples`]）ので、そこは線分の種類のまま途切れず、白丸が付かなかった。
/// 折れ線の頂点ごとに原子 j の |g| の谷を探し（両側の 16 個までの頂点に許し ε の外のものがある。3 点を通る放物線の谷が ε 以下）、黄金分割で詰めて（零点の候補なら
/// 線の上へ寄せながら）、j も候補の原子も ε の中になった点を返す
fn touches_on_lines(scene: &SetScene, cand: Cand, lines: &[Vec<P>], cell: f64) -> Vec<(P, usize, (usize, Vec<usize>))> {
    const MAX_TOUCHES: usize = 256;
    const TOUCH_WALK: usize = 16;
    let k = match cand {
        Cand::Zero(k) | Cand::Jump(k) | Cand::Pole(k) => k,
    };
    let others: Vec<usize> = (0..scene.atoms.len()).filter(|&j| j != k && !scene.relative.contains(&j)).collect();
    let verts: Vec<P> = lines.iter().flatten().copied().collect();
    if others.is_empty() || verts.is_empty() {
        return Vec::new();
    }
    let vals = scene.values(&verts);
    let onto = |p: P| if matches!(cand, Cand::Zero(_)) { newton(scene, p, &[k], cell).0 } else { p };
    let at = |j: usize, p: P| atom_values_at(scene, j, &[p])[0];
    let mut out: Vec<(P, usize, (usize, Vec<usize>))> = Vec::new();
    let mut base = 0;
    for (li, line) in lines.iter().enumerate() {
        let n = line.len();
        for &j in &others {
            let eps = scene.eps[j];
            let g = &vals[j][base..base + n];
            for v in 1..n.saturating_sub(1) {
                let (a, b, c) = (g[v - 1], g[v], g[v + 1]);
                if !(a.is_finite() && b.is_finite() && c.is_finite()) || a * b < 0.0 || b * c < 0.0 || a * c < 0.0 {
                    continue;
                }
                let (fa, fb, fc) = (a.abs(), b.abs(), c.abs());
                if !(fb <= fa && fb <= fc) {
                    continue;
                }
                // 谷の両側に ε の外の頂点がある（線に沿ってずっと ε の中なら、同じ線を別の式で書いたもの）。細かい格子では、接する原子の
                // 隣の頂点も ε の中のことがある（線に接する円の外 $y \ge 0,\ x^2+(y-1)^2 > 1$ の −0.3〜1.3 × −0.4〜1.2・細かさ 300 で、
                // 接点が頂点の上に来て両隣も ε の中。前は両隣だけを見て谷にせず、白丸が無かった。#374）
                let rises = |step: isize| {
                    let mut w = v as isize;
                    for _ in 0..TOUCH_WALK {
                        w += step;
                        let Some(&x) = usize::try_from(w).ok().and_then(|w| g.get(w)) else { return false };
                        if !x.is_finite() || x * b < 0.0 {
                            return false;
                        }
                        if x.abs() > eps {
                            return true;
                        }
                    }
                    false
                };
                if !(rises(-1) && rises(1)) {
                    continue;
                }
                let (d1, d2) = (dist(line[v - 1], line[v]), dist(line[v], line[v + 1]));
                if !(d1 > 0.0 && d2 > 0.0) {
                    continue;
                }
                // 3 点 (−d1, fa)・(0, fb)・(d2, fc) を通る放物線の谷の値（√ の V 字の谷でも 0 より小さく出る）
                let q = ((fa - fb) / d1 + (fc - fb) / d2) / (d1 + d2);
                let p = (fc - fb) / d2 - q * d2;
                if !(q > 0.0 && fb - p * p / (4.0 * q) <= eps) {
                    continue;
                }
                let path = |s: f64| if s < 0.0 { lerp(line[v], line[v - 1], -s / d1) } else { lerp(line[v], line[v + 1], s / d2) };
                let f = |s: f64| at(j, onto(path(s))).abs();
                let r = 0.5 * (5f64.sqrt() - 1.0);
                let (mut lo, mut hi) = (-d1, d2);
                let (mut x1, mut x2) = (hi - r * (hi - lo), lo + r * (hi - lo));
                let (mut f1, mut f2) = (f(x1), f(x2));
                for _ in 0..60 {
                    if f1 <= f2 {
                        hi = x2;
                        (x2, f2) = (x1, f1);
                        x1 = hi - r * (hi - lo);
                        f1 = f(x1);
                    } else {
                        lo = x1;
                        (x1, f1) = (x2, f2);
                        x2 = lo + r * (hi - lo);
                        f2 = f(x2);
                    }
                }
                let s = 0.5 * (lo + hi);
                let pt = onto(path(s));
                let on_k = !matches!(cand, Cand::Zero(_)) || at(k, pt).abs() <= scene.eps[k];
                if !(at(j, pt).abs() <= eps && on_k) || out.iter().any(|o| o.1 == j && dist(o.0, pt) <= 1e-3 * cell) {
                    continue;
                }
                let segs = if s.abs() <= 1e-6 * cell { vec![v - 1, v] } else if s < 0.0 { vec![v - 1] } else { vec![v] };
                out.push((pt, j, (li, segs)));
                if out.len() >= MAX_TOUCHES {
                    return out;
                }
            }
        }
        base += n;
    }
    out
}

/// 2D の線と印を作る（BD2）。`scene` は `dims = 2` で [`SetScene::set_view`] を済ませたもの。`res` は格子のマスの数
pub fn outline_2d(scene: &SetScene, dom: Domain, res: usize) -> Outline2d {
    if !scene.relative.is_empty() {
        return outline_on_curve(scene, dom, res.max(8));
    }
    let res = res.max(8);
    let size = scene.size;
    let delta = 1e-4 * size;
    let cell = (0..2).map(|a| (dom.hi[a] - dom.lo[a]) / res as f64).fold(f64::INFINITY, f64::min);
    let tol = 1e-4 * cell;
    let mut out = Outline2d::default();
    let mut specials: Vec<Special> = Vec::new();
    // 交点を探すための線分: (原子, 出どころ, 種類, 端の 2 点)
    let mut segments: Vec<(usize, Source, EdgeKind, P, P)> = Vec::new();
    let mut lens = [0.0f64; 4]; // Closed, Open, Thin, Crack
    let n_atoms = scene.atoms.len();
    let mut gpu_ok = vec![true; n_atoms];
    let mut solid_zero = vec![false; n_atoms];
    let mut drawn = Drawn { size: 2.0 * cell, cells: Default::default() };
    let dup_tol = 1e-3 * cell;
    let mut solid_elsewhere = false;
    let push = |buf: &mut Vec<f32>, pts: &[P]| {
        if pts.len() < 2 {
            return;
        }
        if !buf.is_empty() {
            buf.extend_from_slice(&[f32::NAN; 3]);
        }
        for p in pts {
            buf.extend_from_slice(&crate::origin::xy32(p[0], p[1]));
        }
    };
    for k in 0..n_atoms {
        if scene.relative.contains(&k) {
            continue;
        }
        let g = &scene.atoms[k].g;
        let zero = mesh::implicit_curve_2d(g, dom, res).positions;
        let (poles, steps) = mesh::jump_curve_2d(g, dom, res);
        let edges = mesh::domain_edge_2d(g, dom, res);
        let flats = mesh::zero_region_edge_2d(g, dom, res);
        // 零点の線は最後（ちょうど 0 の帯の縁は、零点の線としても出るが、点の上の値は飛ぶ所の側の候補のほうが正しい。重なる線は先に引いたほうを使う）
        let cands = [(poles, Cand::Pole(k)), (steps, Cand::Jump(k)), (edges, Cand::Jump(k)), (flats, Cand::Jump(k)), (zero, Cand::Zero(k))];
        for (t, (raw, cand)) in cands.into_iter().enumerate() {
            if raw.is_empty() {
                continue;
            }
            let src = Source { cand, id: 5 * k + t };
            let (mut lines, dots) = chain(&raw, tol);
            if matches!(cand, Cand::Zero(_)) {
                for p in dots {
                    specials.push(Special { p, arms: Vec::new(), zero: vec![k], undefined: Vec::new(), refine: true });
                }
            }
            // 線分ごとの中点・法線（全部の折れ線をまとめて 1 回で調べる）
            let mut mids = Vec::new();
            let mut normals = Vec::new();
            let mut starts = Vec::with_capacity(lines.len());
            for line in &lines {
                starts.push(mids.len());
                let (m, n) = mids_normals(line);
                mids.extend(m);
                normals.extend(n);
            }
            let probe = |pts: &[P], ns: &[P]| -> Vec<super::Triple> {
                let pts = if matches!(cand, Cand::Jump(_)) { snap_jumps(scene, k, pts, ns, delta) } else { pts.to_vec() };
                scene.triples(cand, &pts, ns, delta)
            };
            let triples = probe(&mids, &normals);
            let mut kinds: Vec<EdgeKind> = triples.iter().map(|t| t.kind()).collect();
            // 閉じた輪は、種類が変わらない所から始める（変わり目を二分法で詰められるように）
            for (li, line) in lines.iter_mut().enumerate() {
                let ns = line.len() - 1;
                let s0 = starts[li];
                if ns < 2 || dist(line[0], line[ns]) > tol || kinds[s0] == kinds[s0 + ns - 1] {
                    continue;
                }
                if let Some(r) = (1..ns).find(|&r| kinds[s0 + r - 1] == kinds[s0 + r]) {
                    line.pop();
                    line.rotate_left(r);
                    line.push(line[0]);
                    kinds[s0..s0 + ns].rotate_left(r);
                    mids[s0..s0 + ns].rotate_left(r);
                    normals[s0..s0 + ns].rotate_left(r);
                }
            }
            // GPU の実線: 零点の線で、点の上が V なのに「含む縁」でない線分があれば、その原子は GPU で引かない
            if matches!(cand, Cand::Zero(_)) {
                gpu_ok[k] &= triples.iter().all(|t| !t.on || t.kind() == EdgeKind::Closed);
                solid_zero[k] |= kinds.iter().any(|&kd| is_solid(kd));
            } else if kinds.iter().any(|&kd| is_solid(kd)) {
                solid_elsewhere = true;
            }
            // 変わり目: (折れ線, 線分 i と i+1 の間, lo, hi, 左の種類, 右の種類)
            let mut trans: Vec<(usize, usize, f64, f64, EdgeKind, EdgeKind)> = Vec::new();
            for (li, line) in lines.iter().enumerate() {
                let s0 = starts[li];
                for i in 0..line.len().saturating_sub(2) {
                    if kinds[s0 + i] != kinds[s0 + i + 1] {
                        trans.push((li, i, 0.0, 1.0, kinds[s0 + i], kinds[s0 + i + 1]));
                    }
                }
            }
            // 中点 i → 頂点 i+1 → 中点 i+1 の道の上の点（s < 1/2 は線分 i、それ以外は線分 i+1）
            let path = |li: usize, i: usize, s: f64| -> (P, P) {
                let line = &lines[li];
                let s0 = starts[li];
                let v = line[i + 1];
                if s < 0.5 {
                    (lerp(mids[s0 + i], v, 2.0 * s), normals[s0 + i])
                } else {
                    (lerp(v, mids[s0 + i + 1], 2.0 * s - 1.0), normals[s0 + i + 1])
                }
            };
            for _ in 0..30 {
                if trans.is_empty() {
                    break;
                }
                let (pts, ns): (Vec<P>, Vec<P>) = trans.iter().map(|&(li, i, lo, hi, _, _)| path(li, i, 0.5 * (lo + hi))).unzip();
                let got = probe(&pts, &ns);
                for (tr, t) in trans.iter_mut().zip(got) {
                    let m = 0.5 * (tr.2 + tr.3);
                    if t.kind() == tr.4 {
                        tr.2 = m;
                    } else {
                        tr.3 = m;
                    }
                }
            }
            // 線分ごとの切れ目（線分の中の割合と、その後の種類）
            let mut cuts_at: Vec<Vec<(f64, EdgeKind)>> = vec![Vec::new(); mids.len()];
            for &(li, i, lo, hi, left, right) in &trans {
                let s = 0.5 * (lo + hi);
                let (p, _) = path(li, i, s);
                let s0 = starts[li];
                if s < 0.5 {
                    cuts_at[s0 + i].push((0.5 + s, right));
                } else {
                    cuts_at[s0 + i + 1].push((s - 0.5, right));
                }
                let pz = if matches!(cand, Cand::Jump(_)) {
                    let n = path(li, i, s).1;
                    let on = snap_jumps(scene, k, &[p], &[n], delta)[0];
                    onto_zero_along(scene, on, [-n[1], n[0], 0.0], 1e-3 * cell)
                } else {
                    p
                };
                let mut zero = scene.atoms_zero_at(pz);
                let mut undefined = Vec::new();
                match cand {
                    Cand::Zero(_) if !zero.contains(&k) => zero.push(k),
                    Cand::Zero(_) => {}
                    Cand::Pole(_) => {
                        zero.retain(|&j| j != k);
                        undefined.push(k);
                    }
                    Cand::Jump(_) => {}
                }
                specials.push(Special {
                    p: pz,
                    arms: vec![(src.id, left), (src.id, right)],
                    zero,
                    undefined,
                    refine: matches!(cand, Cand::Zero(_)),
                });
            }
            // 線の上で、ほかの原子が符号を変えずに 0 に触れる点（#373）
            for (p, j, seg) in touches_on_lines(scene, cand, &lines, cell) {
                let s0 = starts[seg.0];
                let mut zero = scene.atoms_zero_at(p);
                let mut undefined = Vec::new();
                for a in [k, j] {
                    if !zero.contains(&a) && (a == j || matches!(cand, Cand::Zero(_))) {
                        zero.push(a);
                    }
                }
                if matches!(cand, Cand::Pole(_)) {
                    zero.retain(|&a| a != k);
                    undefined.push(k);
                }
                let arms = seg.1.iter().map(|&i| (src.id, kinds[s0 + i])).collect();
                specials.push(Special { p, arms, zero, undefined, refine: false });
            }
            // ほかの原子の線と重なる線分（`0 ≤ x` の x = 0 と、≠ の式の段差の x = 0 など）は、先に引いた線に任せて引かない。
            // 重なるかは、線分の中点と 1/4・3/4 の点が全部、先に引いた線に近いかで見る（#375: 中点だけで見ると、先に引いた線を横切る線分も、
            // 中点がちょうど交点に来ると重なるとして丸ごと引かなかった。正方形 0 ≤ x ≤ 1, 0 ≤ y ≤ 1 の −0.3〜1.3 × −0.4〜1.2・細かさ 150 で、
            // 線 y = 0・y = 1 の、x = 1 を中点に持つ線分が消え、辺が角の手前で半マス（1.33 × 10⁻³）短く終わった）
            // 種類の続きごとに実線・破線へ
            for (li, line) in lines.iter().enumerate() {
                let s0 = starts[li];
                let ns = line.len() - 1;
                if ns == 0 {
                    continue;
                }
                let dup: Vec<bool> = (0..ns)
                    .map(|i| {
                        is_boundary(kinds[s0 + i])
                            && [0.5, 0.25, 0.75].iter().all(|&u| drawn.near(lerp(line[i], line[i + 1], u), dup_tol))
                    })
                    .collect();
                let eff = |kind: EdgeKind, i: usize| if dup[i] { EdgeKind::None } else { kind };
                let mut mine: Vec<(P, P)> = Vec::new();
                let mut kind = eff(kinds[s0], 0);
                let mut run = vec![line[0]];
                let flush = |run: &mut Vec<P>, kind: EdgeKind, out: &mut Outline2d, lens: &mut [f64; 4]| {
                    let len: f64 = run.windows(2).map(|w| dist(w[0], w[1])).sum();
                    match kind {
                        EdgeKind::Closed => lens[0] += len,
                        EdgeKind::Open => lens[1] += len,
                        EdgeKind::Thin => lens[2] += len,
                        EdgeKind::Crack => lens[3] += len,
                        EdgeKind::None => {}
                    }
                    if is_solid(kind) {
                        push(&mut out.solid, run);
                    } else if is_dashed(kind) {
                        push(&mut out.dashed, run);
                    }
                    if kind == EdgeKind::Crack {
                        push(&mut out.cracks, run);
                    }
                };
                // 線分ごとに、切れ目で分けた小片 (始め, 終わり, 種類) を順に足す
                let mut real = kinds[s0];
                for i in 0..ns {
                    let (a, b) = (line[i], line[i + 1]);
                    let mut cs = cuts_at[s0 + i].clone();
                    cs.sort_by(|x, y| x.0.total_cmp(&y.0));
                    let mut from = a;
                    let mut pieces: Vec<(P, P, EdgeKind)> = Vec::new();
                    for (u, next) in cs {
                        let p = lerp(a, b, u);
                        pieces.push((from, p, real));
                        from = p;
                        real = next;
                    }
                    pieces.push((from, b, real));
                    for (p, q, kd) in pieces {
                        let e = eff(kd, i);
                        // 長さの無い小片（線分の中点がちょうど角にあり、中点だけの種類が両側の変わり目に挟まれたもの）は、前の種類のまま続ける。
                        // 角の点の種類は特別な点が決める（#375: 前は中点が先に引いた線に近い線分を丸ごと引かなかったので隠れていた。
                        // 閉じた三角形の角 (0, 0) の線 y = 0 の上に、長さ 2.5 × 10⁻¹² の「含まない縁」が残り「開でも閉でもない」になった）
                        if e != kind && dist(p, q) <= 1e-6 * cell {
                            run.push(q);
                            continue;
                        }
                        if e != kind {
                            flush(&mut run, kind, &mut out, &mut lens);
                            run = vec![p];
                            kind = e;
                        }
                        run.push(q);
                    }
                    segments.push((k, src, kinds[s0 + i], a, b));
                    if is_boundary(kinds[s0 + i]) {
                        mine.push((a, b));
                    }
                }
                flush(&mut run, kind, &mut out, &mut lens);
                for (a, b) in mine {
                    drawn.add(a, b);
                }
            }
        }
    }
    // 2 つの原子の候補の交点（同じ升に入る線分どうし）
    let bucket = 2.0 * cell;
    let bkey = |x: f64, y: f64| (((x - dom.lo[0]) / bucket).floor() as i64, ((y - dom.lo[1]) / bucket).floor() as i64);
    let mut buckets: crate::adaptive::HashMap<(i64, i64), Vec<usize>> = Default::default();
    for (s, &(_, _, _, a, b)) in segments.iter().enumerate() {
        let (k0, k1) = (bkey(a[0].min(b[0]), a[1].min(b[1])), bkey(a[0].max(b[0]), a[1].max(b[1])));
        if (k1.0 - k0.0).abs() > 4 || (k1.1 - k0.1).abs() > 4 {
            continue;
        }
        for x in k0.0..=k1.0 {
            for y in k0.1..=k1.1 {
                buckets.entry((x, y)).or_default().push(s);
            }
        }
    }
    let mut pairs: crate::adaptive::HashMap<(usize, usize), ()> = Default::default();
    const MAX_SPECIALS: usize = 2000;
    'outer: for v in buckets.values() {
        for (x, &s) in v.iter().enumerate() {
            for &t in &v[x + 1..] {
                let (sa, sb) = (&segments[s], &segments[t]);
                if sa.0 == sb.0 || pairs.insert((s.min(t), s.max(t)), ()).is_some() {
                    continue;
                }
                let (a, b, c, d) = (sa.3, sa.4, sb.3, sb.4);
                let (r, q) = (sub(b, a), sub(d, c));
                let den = r[0] * q[1] - r[1] * q[0];
                if den.abs() <= 1e-300 {
                    continue;
                }
                let w = sub(c, a);
                let (u, v2) = ((w[0] * q[1] - w[1] * q[0]) / den, (w[0] * r[1] - w[1] * r[0]) / den);
                if !((0.0..=1.0).contains(&u) && (0.0..=1.0).contains(&v2)) {
                    continue;
                }
                let p = lerp(a, b, u);
                let mut zero = Vec::new();
                let mut undefined = Vec::new();
                for (atom, src) in [(sa.0, sa.1), (sb.0, sb.1)] {
                    match src.cand {
                        Cand::Zero(_) => zero.push(atom),
                        Cand::Pole(_) => undefined.push(atom),
                        Cand::Jump(_) => {}
                    }
                }
                let refine = zero.len() == 2;
                specials.push(Special { p, arms: vec![(sa.1.id, sa.2), (sb.1.id, sb.2)], zero, undefined, refine });
                if specials.len() >= MAX_SPECIALS {
                    break 'outer;
                }
            }
        }
    }
    // 寄せて、近い点をまとめる
    for s in &mut specials {
        if s.refine {
            s.p = refine(scene, s.p, &s.zero, cell);
        }
    }
    let merge = 0.05 * cell;
    let mut merged: Vec<Special> = Vec::new();
    for s in specials {
        match merged.iter_mut().find(|m| dist(m.p, s.p) <= merge) {
            Some(m) => {
                m.arms.extend(s.arms);
                for j in s.zero {
                    if !m.zero.contains(&j) {
                        m.zero.push(j);
                    }
                }
                for j in s.undefined {
                    if !m.undefined.contains(&j) {
                        m.undefined.push(j);
                    }
                }
            }
            None => merged.push(s),
        }
    }
    // ほかの原子の線の上にある孤立した零点（辺の途中の点を ≠ で除いた $\{|x| \le 1,\ |y| \le 1,\ (x,y) \ne (1, 0.3)\}$。文書 11 の PT5）:
    // 来ている線が無いと、まわりの半分だけが V なので印が付かなかった。そこを通る線分の種類を、来ている線として足す。
    // 零点の線は、点でその原子が 0 になり（許し ε の中）、線分が近い（弦のたわみの分、まとめる幅まで）もの。段差などの線は δ より近いもの
    for s in merged.iter_mut().filter(|s| s.arms.is_empty()) {
        let zero_here = scene.atoms_zero_at(s.p);
        for &(atom, src, kind, a, b) in &segments {
            let d = segment_dist(s.p, a, b);
            let on = match src.cand {
                Cand::Zero(_) => d <= merge && zero_here.contains(&atom),
                _ => d <= delta,
            };
            if on && is_boundary(kind) {
                s.arms.push((src.id, kind));
            }
        }
    }
    let (mut holes, mut marks) = (0usize, 0usize);
    for s in &merged {
        if !(dom.lo[0]..=dom.hi[0]).contains(&s.p[0]) || !(dom.lo[1]..=dom.hi[1]).contains(&s.p[1]) {
            continue;
        }
        let mut zero = s.zero.clone();
        for j in scene.atoms_zero_at(s.p) {
            if !zero.contains(&j) && !s.undefined.contains(&j) {
                zero.push(j);
            }
        }
        let pt = scene.point_type_at(s.p, &zero, &s.undefined, &[], delta);
        // 候補ごとに、来ている線に実線・破線があるか
        let mut ids: Vec<usize> = s.arms.iter().map(|a| a.0).collect();
        ids.sort_unstable();
        ids.dedup();
        let (mut solid_only, mut dashed_only, mut boundary) = (false, false, false);
        for id in ids {
            let kinds = s.arms.iter().filter(|a| a.0 == id).map(|a| a.1);
            let (sol, das) = kinds.fold((false, false), |(x, y), kd| (x || is_solid(kd), y || is_dashed(kd)));
            solid_only |= sol && !das;
            dashed_only |= das && !sol;
            boundary |= sol || das;
        }
        let all_in = pt.ring.iter().all(|&b| b);
        let none_in = !pt.ring.iter().any(|&b| b);
        let p = crate::origin::xy32(s.p[0], s.p[1]);
        if !pt.center && (solid_only || (!boundary && all_in)) {
            out.holes.extend_from_slice(&p);
            holes += 1;
        } else if pt.center && (dashed_only || (!boundary && none_in)) {
            out.marks.extend_from_slice(&p);
            marks += 1;
        }
    }
    // 開・閉: 含む部分（実線・黒丸）と含まない部分（破線・白丸）
    let included = lens[0] + lens[2] > 0.0 || marks > 0;
    let excluded = lens[1] + lens[3] > 0.0 || holes > 0;
    let open_closed = match (included, excluded) {
        (false, false) => 0.0,
        (false, true) => 1.0,
        (true, false) => 2.0,
        (true, true) => 3.0,
    };
    // 表示範囲の端で切れたか: 端の少し内側の点に V の点があるか
    let m = 256;
    let inset = 1e-6 * size;
    let mut border = Vec::with_capacity(4 * m);
    for i in 0..m {
        let t = (i as f64 + 0.5) / m as f64;
        let x = dom.lo[0] + (dom.hi[0] - dom.lo[0]) * t;
        let y = dom.lo[1] + (dom.hi[1] - dom.lo[1]) * t;
        border.push([x, dom.lo[1] + inset, 0.0]);
        border.push([x, dom.hi[1] - inset, 0.0]);
        border.push([dom.lo[0] + inset, y, 0.0]);
        border.push([dom.hi[0] - inset, y, 0.0]);
    }
    let cut = scene.member(&border).into_iter().any(|b| b);
    out.info = [open_closed, lens.iter().sum(), lens[0] + lens[2], lens[2], lens[3], holes as f64, marks as f64, f64::from(u8::from(cut))];
    // GPU の実線: 「かつ」1 つの式で、≤ の原子の線が全部「含む縁」、ほかの実線が無いときだけ
    if let Node::Dnf(cs) = &scene.root {
        if cs.len() == 1 && !solid_elsewhere {
            let mut bits = 0u32;
            let mut covered = n_atoms <= 32;
            for k in 0..n_atoms.min(32) {
                let lit = cs[0].iter().find(|l| l.atom == k);
                let drawable = gpu_ok[k] && lit.is_some_and(|l| l.rel == Op::Le && !l.flip);
                if drawable {
                    bits |= 1 << k;
                } else if solid_zero[k] {
                    covered = false;
                }
            }
            // 実線になった原子が GPU で引けないなら、全部メッシュの線にする
            out.gpu_lines = if covered { bits } else { 0 };
        }
    }
    out
}

/// 曲線の中の相対位相（2.6・D6。文書 11 の BD3）: 全部のかたまりが同じ等式（曲線）を持つ集合の、曲線の上の端の点。
/// 候補は、曲線に沿って、ほかの原子の符号（・定義されるか）が変わる点。そこで中心と曲線に沿った両隣の所属（[`SetScene::point_type_at`]）を調べ、
/// 線の無い点の決まり（D4）で白丸・黒丸にする（∂S は端の点が全部 ∂S に入るので黒丸）。曲線そのものの線は作らない（塗りの道が曲線として描く）
fn outline_on_curve(scene: &SetScene, dom: Domain, res: usize) -> Outline2d {
    let mut out = Outline2d::default();
    let size = scene.size;
    let delta = 1e-4 * size;
    let cell = (0..2).map(|a| (dom.hi[a] - dom.lo[a]) / res as f64).fold(f64::INFINITY, f64::min);
    let r = scene.relative[0];
    let raw = mesh::implicit_curve_2d(&scene.atoms[r].g, dom, res).positions;
    let (lines, _) = chain(&raw, 1e-4 * cell);
    let class = |v: f64| if !v.is_finite() { 3u8 } else if v < 0.0 { 0 } else if v == 0.0 { 1 } else { 2 };
    let mut found: Vec<P> = Vec::new();
    for k in (0..scene.atoms.len()).filter(|k| !scene.relative.contains(k)) {
        for line in &lines {
            let vals = atom_values_at(scene, k, line);
            for i in 0..line.len().saturating_sub(1) {
                let (ca, cb) = (class(vals[i]), class(vals[i + 1]));
                if ca == cb {
                    continue;
                }
                // 曲線の上へ寄せながら、線分の上で二分法（64 回）
                let (mut a, mut b) = (line[i], line[i + 1]);
                let mut p = lerp(a, b, 0.5);
                for _ in 0..64 {
                    let mut m = [lerp(a, b, 0.5)];
                    scene.onto(&mut m);
                    p = m[0];
                    if class(atom_values_at(scene, k, &[p])[0]) == ca {
                        a = lerp(a, b, 0.5);
                    } else {
                        b = lerp(a, b, 0.5);
                    }
                }
                let snapped = [shortest(p[0] - 1e-12 * size, p[0] + 1e-12 * size), shortest(p[1] - 1e-12 * size, p[1] + 1e-12 * size), 0.0];
                if !found.iter().any(|q| dist(*q, snapped) <= 0.05 * cell) {
                    found.push(snapped);
                }
            }
        }
    }
    let (mut holes, mut marks) = (0usize, 0usize);
    for p in found {
        if !(dom.lo[0]..=dom.hi[0]).contains(&p[0]) || !(dom.lo[1]..=dom.hi[1]).contains(&p[1]) {
            continue;
        }
        let zero = scene.atoms_zero_at(p);
        let pt = scene.point_type_at(p, &zero, &[], &[], delta);
        let xyz = crate::origin::xy32(p[0], p[1]);
        if !pt.center && pt.ring.iter().all(|&b| b) {
            out.holes.extend_from_slice(&xyz);
            holes += 1;
        } else if pt.center && !pt.ring.iter().any(|&b| b) {
            out.marks.extend_from_slice(&xyz);
            marks += 1;
        }
    }
    let open_closed = match (marks > 0, holes > 0) {
        (false, false) => 0.0,
        (false, true) => 1.0,
        (true, false) => 2.0,
        (true, true) => 3.0,
    };
    out.info = [open_closed, 0.0, 0.0, 0.0, 0.0, holes as f64, marks as f64, 0.0];
    out
}
