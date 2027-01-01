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
    /// 2 本の線のちょうど上へ詰めた点（[`meet`]。まとめるとき、この点の位置を使う。#386）
    exact: bool,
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

/// 区間 [l, h]（0 < l ≤ h）に入る分数の、いちばん小さい分母（連分数。1000 を超えたら 1001 以上の数）
fn smallest_denominator(l: f64, h: f64) -> f64 {
    // いちばん簡単な分数 (分子, 分母)
    fn simplest(l: f64, h: f64, depth: u32) -> (f64, f64) {
        let a = l.floor();
        if a == l || a + 1.0 <= h {
            return (l.ceil(), 1.0);
        }
        if depth == 0 {
            return (f64::INFINITY, f64::INFINITY);
        }
        let (p, q) = simplest(1.0 / (h - a), 1.0 / (l - a), depth - 1);
        (a * p + q, p)
    }
    let q = simplest(l, h, 16).1;
    if q.is_finite() { q } else { 1001.0 }
}

/// 挟んだ区間 [lo, hi] の中の、簡単な数（[`snap_jumps`] の説明）。`size` は表示範囲の対角線
pub fn snap_between(lo: f64, hi: f64, size: f64) -> f64 {
    let w = 1e-12 * size;
    let (l, h) = (lo.min(hi) - w, lo.max(hi) + w);
    let mid = 0.5 * (l + h);
    if l <= 0.0 && 0.0 <= h {
        return 0.0;
    }
    // 分母は、区間（計算の丸めの分だけ広げる）に入る分数のうち、いちばん小さいものから試す（1 から順に試すと、分数でない座標で
    // いつも 1000 回回り、段差の線の時間の半分を占めた。#380）
    let (a, b) = (l.abs().min(h.abs()), l.abs().max(h.abs()));
    let q0 = smallest_denominator((a - 1e-3 * (b - a)).max(f64::MIN_POSITIVE), b + 1e-3 * (b - a));
    for q in (q0.min(1001.0) as u32).max(1)..=1000 {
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

/// 原子の値の種類（負・0・正・定義されない）
fn class(v: f64) -> u8 {
    if !v.is_finite() {
        3
    } else if v < 0.0 {
        0
    } else if v == 0.0 {
        1
    } else {
        2
    }
}

/// 点 p から向き `tangent` に ±`window` の中で、ほかの原子（`own` 以外）が段差で種類を変える所のうち、最も近い点（#386）。
/// 続いて変わる原子（零点の線）は見ない。線の種類の変わり目が、ほかの原子の段差の線との交点のとき、そのちょうど上へ寄せるのに使う
fn onto_step_along(scene: &SetScene, own: usize, p: P, tangent: P, window: f64) -> Option<P> {
    let len = tangent[0].hypot(tangent[1]);
    if !(len > 0.0) {
        return None;
    }
    let t = [tangent[0] / len * window, tangent[1] / len * window, 0.0];
    let ends = [sub(p, t), [p[0] + t[0], p[1] + t[1], 0.0]];
    let mut best: Option<(f64, P)> = None;
    for j in (0..scene.atoms.len()).filter(|&j| j != own && !scene.relative.contains(&j)) {
        let (mut a, mut b) = (ends[0], ends[1]);
        let v = atom_values_at(scene, j, &ends);
        let (mut va, mut vb) = (v[0], v[1]);
        if class(va) == class(vb) {
            continue;
        }
        for _ in 0..64 {
            let m = lerp(a, b, 0.5);
            let vm = atom_values_at(scene, j, &[m])[0];
            if class(vm) == class(va) {
                (a, va) = (m, vm);
            } else {
                (b, vb) = (m, vm);
            }
        }
        if va.is_finite() && vb.is_finite() && (va - vb).abs() <= scene.eps[j] {
            continue;
        }
        let d = dist(a, p);
        if best.is_none_or(|(e, _)| d < e) {
            best = Some((d, [snap_between(a[0], b[0], scene.size), snap_between(a[1], b[1], scene.size), 0.0]));
        }
    }
    best.map(|(_, q)| q)
}

/// 零点の線（NaN で区切った点の列）から、段差のある原子の、値が続いて 0 を通る線分だけを残す（#386）。
///
/// ちょうど 0 になる面積のある所（$\lfloor x\rfloor+\lfloor y\rfloor-1$ の升）の縁は、零点の線としても出る。角を斜めに切ったままなので、
/// 段差の線（[`Cand::Jump`]。[`sharpen`]）と食い違う短い線と、位置のずれた変わり目が残る。中点の値と、両側へ δ・δ/100 だけ離れた値の差を比べ、
/// 差が δ とともに小さくならない（飛んでいる・ちょうど 0 が続く）線分と点を除く（値そのものを比べると、マスほどの小さな円の、
/// 円から離れた弦も除いてしまう）
fn drop_steps_from_zero(scene: &SetScene, k: usize, raw: &[f32], delta: f64) -> Vec<f32> {
    let pt = |c: &[f32]| (c[0].is_finite() && c[1].is_finite()).then(|| [crate::origin::abs64(c[0], 0), crate::origin::abs64(c[1], 1), 0.0]);
    let raw3: Vec<&[f32]> = raw.chunks_exact(3).collect();
    let pts: Vec<Option<P>> = raw3.iter().map(|c| pt(c)).collect();
    // (始めの番号, 終わりの番号)。続きの無い点は同じ番号
    let mut segs: Vec<(usize, usize)> = Vec::new();
    for i in 0..pts.len() {
        if pts[i].is_none() {
            continue;
        }
        if i + 1 < pts.len() && pts[i + 1].is_some() {
            segs.push((i, i + 1));
        } else if i == 0 || pts[i - 1].is_none() {
            segs.push((i, i));
        }
    }
    let mut probes: Vec<P> = Vec::with_capacity(9 * segs.len());
    for &(i, j) in &segs {
        let (Some(a), Some(b)) = (pts[i], pts[j]) else { continue };
        let m = lerp(a, b, 0.5);
        let n = unit(sub(b, a)).map_or([1.0, 0.0, 0.0], |d| [-d[1], d[0], 0.0]);
        // 点なら、縦と横の両方
        let t = if i == j { [-n[1], n[0], 0.0] } else { n };
        probes.push(m);
        for w in [delta, 1e-2 * delta] {
            for (d, s) in [(n, 1.0), (n, -1.0), (t, 1.0), (t, -1.0)] {
                probes.push([m[0] + s * w * d[0], m[1] + s * w * d[1], 0.0]);
            }
        }
    }
    let v = atom_values_at(scene, k, &probes);
    let mut out = Vec::with_capacity(raw.len());
    for (s, &(i, j)) in segs.iter().enumerate() {
        let w = &v[9 * s..9 * s + 9];
        let gap = |r: std::ops::Range<usize>| w[r].iter().fold(0.0f64, |m, x| m.max((x - w[0]).abs()));
        let (far, near) = (gap(1..5), gap(5..9));
        if near > 0.0 && near < 0.5 * far {
            if !out.is_empty() {
                out.extend_from_slice(&[f32::NAN; 3]);
            }
            out.extend_from_slice(raw3[i]);
            if i != j {
                out.extend_from_slice(raw3[j]);
            }
        }
    }
    out
}

/// 2 本の線（原子 `ka` の、点 `c` から向き −`da` へ伸びる線と、原子 `kb` の、向き −`db` へ伸びる線）が出会う点を、丸めの程度まで詰める（#386）。
///
/// 出会う点の見積もり c から、線に沿って ρ・2ρ だけ戻った所で、線をまたぐ向きに二分法で線の上の点を 2 つずつ取り、それを通る 2 本の直線の交点を
/// 次の見積もりにする。ρ をマスの 0.3 倍から 10⁻⁶ 倍まで縮める（曲がった線でも、直線とのずれは ρ² で減る）。
/// 線が見つからない・2 本がほとんど同じ向き（なめらかな線の途中）なら `None`。最後の ρ（マスの 10⁻⁶ 倍）でも両方の線が見つかるので、
/// 見つかった点は本当に 2 本の線の端（か交点）。戻り値は (点, 1 本目の線が点へ来る向き, 2 本目の線が点へ来る向き)
fn meet(scene: &SetScene, a: (usize, P), b: (usize, P), c: P, cell: f64) -> Option<(P, P, P)> {
    // 曲がった線と粗い格子では、初めの見積もりのずれが大きい。線をまたぐ幅（ρ に掛ける）は、初めの 1 回だけ広げてもう 1 度試す
    [0.3, 0.55].iter().find_map(|&first| meet_from(scene, a, b, c, cell, first))
}

/// [`meet`] の 1 回分（`first` は、初めの ρ で線をまたぐ幅）
fn meet_from(scene: &SetScene, (ka, mut da): (usize, P), (kb, mut db): (usize, P), mut c: P, cell: f64, first: f64) -> Option<(P, P, P)> {
    let start = c;
    for u in [0.3, 0.05, 5e-3, 1e-4, 1e-6] {
        let rho = u * cell;
        // 浮動小数点数で線を分けられる幅まで
        if u < 0.3 && rho < 1e-11 * scene.size.max(c[0].abs()).max(c[1].abs()) {
            break;
        }
        // 線をまたぐ組（ρ・2ρ だけ戻った 2 か所の両側）。またいでいなければ、二分法の前に諦める
        let w = if u == 0.3 { first } else { 0.3 } * rho;
        let across = |k: usize, d: P| {
            let ends = [1.0, 2.0].map(|s| {
                let q = lerp(c, sub(c, d), rho * s);
                [[q[0] + d[1] * w, q[1] - d[0] * w, 0.0], [q[0] - d[1] * w, q[1] + d[0] * w, 0.0]]
            });
            let v = atom_values_at(scene, k, &[ends[0][0], ends[1][0], ends[0][1], ends[1][1]]);
            (class(v[0]) != class(v[2]) && class(v[1]) != class(v[3])).then_some((ends, [class(v[0]), class(v[1])]))
        };
        let (ea, eb) = (across(ka, da)?, across(kb, db)?);
        // 途中の ρ では、次の幅（1/100）より細かければよい
        let rounds = if u == 1e-6 { 36 } else { 16 };
        let line = |k: usize, d: &mut P, (mut ends, side): ([[P; 2]; 2], [u8; 2])| -> P {
            for _ in 0..rounds {
                let mids = [lerp(ends[0][0], ends[0][1], 0.5), lerp(ends[1][0], ends[1][1], 0.5)];
                let vm = atom_values_at(scene, k, &mids);
                for s in 0..2 {
                    ends[s][usize::from(class(vm[s]) != side[s])] = mids[s];
                }
            }
            let (p1, p2) = (lerp(ends[0][0], ends[0][1], 0.5), lerp(ends[1][0], ends[1][1], 0.5));
            *d = lerp([0.0; 3], sub(p1, p2), 1.0 / dist(p1, p2));
            p1
        };
        let (pa, pb) = (line(ka, &mut da, ea), line(kb, &mut db, eb));
        let next = cross_at(pa, da, pb, db)?;
        if !(dist(next, c) <= rho) || dist(next, start) > cell {
            return None;
        }
        c = next;
    }
    Some(([snap_between(c[0], c[0], scene.size), snap_between(c[1], c[1], scene.size), 0.0], da, db))
}

/// 2 本の直線（点と単位の向き）の交点。ほとんど同じ向きなら `None`
fn cross_at(p: P, d: P, q: P, e: P) -> Option<P> {
    let den = d[0] * e[1] - d[1] * e[0];
    if !(den.abs() > 0.05) {
        return None;
    }
    let w = sub(q, p);
    let t = (w[0] * e[1] - w[1] * e[0]) / den;
    Some([p[0] + d[0] * t, p[1] + d[1] * t, 0.0])
}

/// 単位の向き（長さが 0 なら `None`）
fn unit(d: P) -> Option<P> {
    let len = d[0].hypot(d[1]);
    (len > 0.0 && len.is_finite()).then(|| [d[0] / len, d[1] / len, 0.0])
}

/// 段差の線（原子 `k`）の折れ線に、角を足す（#386）。
///
/// 段差の線はマスごとに、マスの辺の上の飛ぶ所 2 つを線分で結んで作るので、角のあるマスでは角を斜めに切る。その線分の中点は段差の線の上に無く、
/// 種類の変わり目も角からマスの大きさほどずれて、印の位置と真偽が違っていた。向きが曲がる線分ごとに、両隣の線の向き（隣も角を切った線分なら、座標軸の向き。
/// 折れ線の端なら、そこでの勾配に直角な向き＝零点の線の向き）から角を見つけ（[`meet`]）、線分の間に頂点として入れる。
/// 戻り値は、折れ線の頂点ごとに角かどうか
fn sharpen(scene: &SetScene, k: usize, line: &mut Vec<P>, tol: f64, cell: f64) -> Vec<bool> {
    let n = line.len() - 1;
    let closed = n > 2 && dist(line[0], line[n]) <= tol;
    let dirs: Vec<Option<P>> = (0..n).map(|i| unit(sub(line[i + 1], line[i]))).collect();
    // 端の点（零点の線とつながる所）の、零点の線の向き
    let along_zero = |p: P| -> Option<P> {
        let h = 1e-4 * cell;
        let v = atom_values_at(scene, k, &[[p[0] + h, p[1], 0.0], [p[0] - h, p[1], 0.0], [p[0], p[1] + h, 0.0], [p[0], p[1] - h, 0.0]]);
        unit([-(v[2] - v[3]), v[0] - v[1], 0.0])
    };
    let mut out = vec![line[0]];
    let mut flags = vec![false];
    let mut wrapped: Option<P> = None;
    for i in 0..n {
        let (a, b) = (line[i], line[i + 1]);
        let before = if i > 0 { dirs[i - 1] } else if closed { dirs[n - 1] } else { None };
        let after = if i + 1 < n { dirs[i + 1] } else if closed { dirs[0] } else { None };
        // 角を切った線分では、両隣との曲がりの和が角の大きさなので、大きいほうは角の半分より大きい。なめらかな線の曲がり（円で 1 マス/半径）は
        // 小さいので、試さない
        let bent = |d: Option<P>| match (d, dirs[i]) {
            (Some(d), Some(e)) => (d[0] * e[1] - d[1] * e[0]).abs() > 0.12 || d[0] * e[0] + d[1] * e[1] < 0.0,
            _ => false,
        };
        let mut corner = None;
        if bent(before) || bent(after) || (!closed && (i == 0 || i + 1 == n)) {
            const AXES: [P; 2] = [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0]];
            let first = [before.or_else(|| along_zero(a)), Some(AXES[0]), Some(AXES[1])];
            let second = [after.or_else(|| along_zero(b)), Some(AXES[1]), Some(AXES[0])];
            corner = first.iter().zip(&second).find_map(|(d, e)| {
                let (d, e) = ((*d)?, (*e)?);
                let c = cross_at(a, d, b, e)?;
                if dist(c, a) > 1.5 * cell.max(dist(a, b)) || dist(c, b) > 1.5 * cell.max(dist(a, b)) {
                    return None;
                }
                // 線は a（b）の側から角へ来る。角が a の上なら、前の線分の向き
                let toward = |from: P, d: P, hint: P| {
                    let s = sub(c, from);
                    let u = d[0] * s[0] + d[1] * s[1];
                    let u = if u.abs() > 1e-6 * cell { u } else { d[0] * hint[0] + d[1] * hint[1] };
                    if u < 0.0 { [-d[0], -d[1], 0.0] } else { d }
                };
                let hint = |d: Option<P>, s: f64| d.map_or([0.0; 3], |d| [s * d[0], s * d[1], 0.0]);
                let (c, da, db) = meet(scene, (k, toward(a, d, hint(before, 1.0))), (k, toward(b, e, hint(after, -1.0))), c, cell)?;
                // a は 1 本目の線、b は 2 本目の線の上（角の少し手前の、まっすぐな線分を、角へ行って戻る形にしない）
                let along = |p: P, d: P| {
                    let s = sub(c, p);
                    let len = dist(c, p);
                    len <= tol || s[0] * d[0] + s[1] * d[1] > 0.9 * len
                };
                (along(a, da) && along(b, db)).then_some(c)
            });
        }
        if let Some(c) = corner {
            if dist(c, a) <= tol {
                *out.last_mut().unwrap_or(&mut line[0]) = c;
                if let Some(f) = flags.last_mut() {
                    *f = true;
                }
                if i == 0 && closed {
                    wrapped = Some(c);
                }
            } else {
                out.push(c);
                flags.push(true);
            }
            if dist(c, b) <= tol {
                if i + 1 == n && closed {
                    out[0] = c;
                    flags[0] = true;
                }
                continue;
            }
        }
        out.push(b);
        flags.push(false);
    }
    if let Some(c) = wrapped {
        let last = out.len() - 1;
        out[last] = c;
        flags[last] = true;
    }
    // 開いた折れ線の端の線分のうち、端の点が線の上に無いもの（ちょうど 0 の升との境は段差の線にならず、そこへ斜めに出た切れ端）は除く。
    // その境は、ちょうど 0 の所の縁の線（[`mesh::zero_region_edge_2d`]）が角まで描く
    if !closed {
        let w = 0.02 * cell;
        let off = |p: P| {
            let v = atom_values_at(scene, k, &[p, [p[0] + w, p[1], 0.0], [p[0] - w, p[1], 0.0], [p[0], p[1] + w, 0.0], [p[0], p[1] - w, 0.0]]);
            v.iter().all(|&x| class(x) == class(v[0]))
        };
        if off(line[n]) {
            out.pop();
            flags.pop();
        }
        if !out.is_empty() && off(line[0]) {
            out.remove(0);
            flags.remove(0);
        }
    }
    *line = out;
    flags
}

/// 同じ原子の段差の線が、ほかの折れ線の角 `points` を通る所に、頂点を入れる（#386。3 本の線が出会う角で、まっすぐ通る線を角で分ける。
/// 分けないと、角までの部分だけが重なる線分が、重なると見なされずに 2 重に引かれる）。頂点が近ければ、頂点を角へ寄せる
fn split_at(line: &mut Vec<P>, flags: &mut Vec<bool>, points: &[P], cell: f64) {
    let near = 1e-3 * cell;
    let (mut out, mut marks) = (vec![line[0]], vec![flags[0]]);
    for i in 0..line.len() - 1 {
        let (a, b) = (line[i], line[i + 1]);
        let mut inner: Vec<P> = points.iter().copied().filter(|&p| dist(p, a) > near && dist(p, b) > near && segment_dist(p, a, b) <= near).collect();
        inner.sort_by(|p, q| dist(*p, a).total_cmp(&dist(*q, a)));
        inner.dedup_by(|p, q| dist(*p, *q) <= near);
        marks.extend(inner.iter().map(|_| false));
        out.extend(inner);
        out.push(b);
        marks.push(flags[i + 1]);
    }
    for (v, f) in out.iter_mut().zip(&marks) {
        if let (false, Some(p)) = (*f, points.iter().find(|p| dist(**p, *v) <= near)) {
            *v = *p;
        }
    }
    (*line, *flags) = (out, marks);
}

/// 段差・定義域の縁の点を、飛ぶ所のちょうど上に寄せる（モジュールの説明）。挟めなければ元の点。
///
/// 線をまたぐ幅は δ の 10⁻³ 倍・0.03 倍・1 倍の順に広げ、初めに挟めたものを使う（#386。角のすぐ手前では、δ だけ離れた点がもう 1 本の線をまたいで、
/// そちらの線の上へ寄ってしまう）
pub(super) fn snap_jumps(scene: &SetScene, k: usize, pts: &[P], normals: &[P], delta: f64) -> Vec<P> {
    let mut out = pts.to_vec();
    let mut todo: Vec<usize> = (0..pts.len()).collect();
    for w in [1e-3 * delta, 0.03 * delta, delta] {
        let (p, n): (Vec<P>, Vec<P>) = todo.iter().map(|&i| (pts[i], normals[i])).unzip();
        let got = snap_within(scene, k, &p, &n, w);
        let mut rest = Vec::new();
        for (&i, q) in todo.iter().zip(got) {
            match q {
                Some(q) => out[i] = q,
                None => rest.push(i),
            }
        }
        todo = rest;
        if todo.is_empty() {
            break;
        }
    }
    out
}

/// [`snap_jumps`] の 1 つの幅（挟めなければ `None`）
fn snap_within(scene: &SetScene, k: usize, pts: &[P], normals: &[P], delta: f64) -> Vec<Option<P>> {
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
    let mut out = vec![None; n];
    for &i in &active {
        out[i] = Some([snap(a[i][0], b[i][0]), snap(a[i][1], b[i][1]), 0.0]);
    }
    out
}

/// NaN で区切った点の列から、線分をつないだ折れ線と、長さの無い点（孤立した零点）を作る。`tol` より近い点は同じ点
pub(crate) fn chain(raw: &[f32], tol: f64) -> (Vec<Vec<P>>, Vec<P>) {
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
                if let Some(v) = grid.get(&(kx.saturating_add(dx), ky.saturating_add(dy))) {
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
/// 零点の原子が 1 つだけの点（その原子の線の上の、種類の変わり目）は、ほかの原子の零点の線が 1 マスより近ければ、最も近いもの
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

/// 点 p の近くで、原子 k の線と交わる、ほかの原子（零点までの距離の見積もり |g| / |∇g| が `reach` 以下で、最も近いもの）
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
                // 段差のある原子の、ちょうど 0 が続く所（升の中）は、触れる点ではない（#386）
                if scene.nudged.get(j).is_some_and(Option::is_some) && [-1e-3, 1e-3].iter().any(|u| at(j, onto(path(s + u * cell))) == 0.0) {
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
    // 段差のある原子があるか
    let stepped = scene.nudged.iter().any(Option::is_some);
    // 角の 2 本の線の番号（候補の番号と重ならない）
    let mut arm_ids = 5 * n_atoms;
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
        let own_steps = scene.nudged.get(k).is_some_and(Option::is_some);
        // 漸化式の番号ごとの条件は、格子の線だけ（値の無い所・段差の線は引かない）
        let orbit = g.orbit().is_some();
        let mut zero = if orbit { crate::orbit::contour(g, dom, res) } else { mesh::implicit_curve_2d(g, dom, res).positions };
        if own_steps {
            zero = drop_steps_from_zero(scene, k, &zero, delta);
        }
        let (poles, mut steps) = if orbit { Default::default() } else { mesh::jump_curve_2d(g, dom, res) };
        let edges = if orbit { Vec::new() } else { mesh::domain_edge_2d(g, dom, res) };
        // 段差のある原子（floor など）は、g < 0 の縁と g ≤ 0 の縁の飛ぶ線（#386。[`mesh::step_edges_2d`]）。ほかは、飛ぶ線と、ちょうど 0 の所の縁
        let flats = if own_steps {
            let [below, upto] = mesh::step_edges_2d(g, dom, res, scene.eps[k]);
            steps = below;
            upto
        } else if orbit {
            Vec::new()
        } else {
            mesh::zero_region_edge_2d(g, dom, res)
        };
        // 零点の線は最後（ちょうど 0 の帯の縁は、零点の線としても出るが、点の上の値は飛ぶ所の側の候補のほうが正しい。重なる線は先に引いたほうを使う）
        let cands = [(poles, Cand::Pole(k)), (steps, Cand::Jump(k)), (edges, Cand::Jump(k)), (flats, Cand::Jump(k)), (zero, Cand::Zero(k))];
        // つないだ折れ線・孤立した点・段差と定義域の縁の線の角（頂点ごと。#386）
        let mut chained: Vec<(Vec<Vec<P>>, Vec<P>, Vec<Vec<bool>>)> = cands
            .iter()
            .map(|(raw, cand)| {
                let (mut lines, dots) = chain(raw, tol);
                let flags: Vec<Vec<bool>> = match cand {
                    Cand::Jump(_) => lines.iter_mut().map(|line| sharpen(scene, k, line, tol, cell)).collect(),
                    _ => lines.iter().map(|line| vec![false; line.len()]).collect(),
                };
                lines.retain(|line| line.len() > 1);
                (lines, dots, flags.into_iter().filter(|f| f.len() > 1).collect())
            })
            .collect();
        if own_steps {
            let mut points: Vec<P> = Vec::new();
            for (lines, _, flags) in &chained {
                points.extend(lines.iter().flatten().zip(flags.iter().flatten()).filter(|(_, f)| **f).map(|(p, _)| *p));
            }
            for (t, (lines, _, flags)) in chained.iter_mut().enumerate() {
                if matches!(cands[t].1, Cand::Jump(_)) && !points.is_empty() {
                    lines.iter_mut().zip(flags).for_each(|(line, f)| split_at(line, f, &points, cell));
                }
            }
        }
        for (t, ((raw, cand), (mut lines, dots, mut corners))) in cands.into_iter().zip(chained).enumerate() {
            if raw.is_empty() {
                continue;
            }
            let src = Source { cand, id: 5 * k + t };
            if matches!(cand, Cand::Zero(_)) {
                for p in dots {
                    specials.push(Special { p, arms: Vec::new(), zero: vec![k], undefined: Vec::new(), refine: true, exact: false });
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
                let pts = match cand {
                    Cand::Jump(_) => snap_jumps(scene, k, pts, ns, delta),
                    // ほかの原子の段差が同じ線の上にあることがある（⌈y⌉ と y ≥ −2 の y = −2）。線の点（f32）のずれで段差のどちらの値になるかが
                    // 変わらないように、零点のちょうど上へ寄せる（#386）
                    Cand::Zero(_) if orbit => pts.to_vec(),
                    Cand::Zero(_) if stepped => scene.onto_zero(k, pts),
                    Cand::Zero(_) => scene.chord_onto_zero(k, pts, 0.1 * delta, 0.5 * cell),
                    _ => pts.to_vec(),
                };
                // 段差の線の点は飛ぶ所のちょうど上なので、側の点はすぐ隣でよい（#386。角のすぐ手前でもう 1 本の線をまたがない）
                let d = if matches!(cand, Cand::Jump(_)) { 1e-3 * delta } else { delta };
                scene.triples(cand, &pts, ns, d)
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
                    let c = &mut corners[li];
                    c.pop();
                    c.rotate_left(r);
                    c.push(c[0]);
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
            // 角の印（#386）: 角の点の真偽と、来ている 2 本の線の種類で決める。直線の途中の変わり目と違い、2 本は別の線として数える
            // （実線と破線が出会う角は、入るなら黒丸・入らないなら白丸）
            for (li, line) in lines.iter().enumerate() {
                let (s0, ns) = (starts[li], line.len() - 1);
                let closed = ns > 2 && dist(line[0], line[ns]) <= tol;
                for v in (0..ns).filter(|&v| corners[li][v] && (v > 0 || closed)) {
                    let (l, r) = (kinds[s0 + if v > 0 { v - 1 } else { ns - 1 }], kinds[s0 + v]);
                    if !is_boundary(l) && !is_boundary(r) {
                        continue;
                    }
                    arm_ids += 2;
                    let zero = scene.atoms_zero_at(line[v]);
                    specials.push(Special { p: line[v], arms: vec![(arm_ids, l), (arm_ids + 1, r)], zero, undefined: Vec::new(), refine: false, exact: true });
                }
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
                // 角での変わり目は、角の印で済んでいる（#386）
                if corners[li][i + 1] && dist(p, lines[li][i + 1]) <= 1e-6 * cell {
                    continue;
                }
                let n = path(li, i, s).1;
                let tangent = [-n[1], n[0], 0.0];
                // ほかの原子の段差の線との交点（#386）なら、そのちょうど上
                let step = onto_step_along(scene, k, p, tangent, 1e-3 * cell);
                let pz = if matches!(cand, Cand::Jump(_)) {
                    let on = snap_jumps(scene, k, &[p], &[n], delta)[0];
                    match step {
                        Some(q) => snap_jumps(scene, k, &[q], &[n], delta)[0],
                        None => onto_zero_along(scene, on, tangent, 1e-3 * cell),
                    }
                } else {
                    // 零点の線の上に寄せながら
                    step.map_or(p, |q| {
                        (0..3).fold(q, |q, _| {
                            let on = newton(scene, q, &[k], cell).0;
                            onto_step_along(scene, k, on, tangent, 1e-3 * cell).unwrap_or(on)
                        })
                    })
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
                    refine: matches!(cand, Cand::Zero(_)) && step.is_none(),
                    exact: false,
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
                specials.push(Special { p, arms, zero, undefined, refine: false, exact: false });
            }
            // ほかの原子の線と重なる線分（`0 ≤ x` の x = 0 と、≠ の式の段差の x = 0 など）は、先に引いた線に任せて引かない。
            // 重なるかは、線分（の小片）の中点と 1/4・3/4 の点が全部、先に引いた線に近いかで見る（#375: 中点だけで見ると、先に引いた線を横切る線分も、
            // 中点がちょうど交点に来ると重なるとして丸ごと引かなかった。正方形 0 ≤ x ≤ 1, 0 ≤ y ≤ 1 の −0.3〜1.3 × −0.4〜1.2・細かさ 150 で、
            // 線 y = 0・y = 1 の、x = 1 を中点に持つ線分が消え、辺が角の手前で半マス（1.33 × 10⁻³）短く終わった）
            // 種類の続きごとに実線・破線へ
            for (li, line) in lines.iter().enumerate() {
                let s0 = starts[li];
                let ns = line.len() - 1;
                if ns == 0 {
                    continue;
                }
                // 重なるかは、種類の変わり目で分けた小片ごとに見る（#386。線分ごとに見ると、辺の終わりを含む線分は先の線と半分だけ重なるので、
                // 終わりまでの部分が 2 重に引かれた。カーペットの 2 段目の周 8.889 が 8.936）
                let eff = |kind: EdgeKind, p: P, q: P| {
                    let dup = is_boundary(kind) && [0.5, 0.25, 0.75].iter().all(|&u| drawn.near(lerp(p, q, u), dup_tol));
                    if dup { EdgeKind::None } else { kind }
                };
                let mut mine: Vec<(P, P)> = Vec::new();
                let mut kind = EdgeKind::None;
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
                        let e = eff(kd, p, q);
                        if is_boundary(kd) {
                            mine.push((p, q));
                        }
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
                let mut p = lerp(a, b, u);
                let mut exact = false;
                // 段差の線との交点は、2 本の線のちょうど上へ詰める（#386。線の点は f32 なので、段差のどちら側の値になるか分からない）
                if [sa.1.cand, sb.1.cand].iter().any(|c| matches!(c, Cand::Jump(_))) && ![sa.1.cand, sb.1.cand].iter().any(|c| matches!(c, Cand::Pole(_))) {
                    if let (Some(d), Some(e)) = (unit(r), unit(q)) {
                        let flip = |d: P, s: f64| [d[0] * s, d[1] * s, 0.0];
                        let found = [(1.0, 1.0), (1.0, -1.0), (-1.0, 1.0), (-1.0, -1.0)]
                            .iter()
                            .find_map(|&(s, t)| meet(scene, (sa.0, flip(d, s)), (sb.0, flip(e, t)), p, cell));
                        (p, exact) = (found.map_or(p, |f| f.0), found.is_some());
                    }
                }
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
                specials.push(Special { p, arms: vec![(sa.1.id, sa.2), (sb.1.id, sb.2)], zero, undefined, refine, exact });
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
    // 詰めた点を先に（まとめた点の位置になる）
    specials.sort_by_key(|s| !s.exact);
    let merge = 0.05 * cell;
    let mut merged: Vec<Special> = Vec::new();
    for s in specials {
        match merged.iter_mut().find(|m| dist(m.p, s.p) <= merge) {
            Some(m) => {
                m.arms.extend(s.arms);
                // 詰めた点では、0 になる原子はその点の値で決める（まとめる相手は、角から少し離れた点の値で決めたもの。#386）
                for j in s.zero.into_iter().filter(|_| !m.exact) {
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

#[cfg(test)]
mod tests {
    use super::{shortest, snap_between};

    /// 分母を 1 から順に試す、もとの決め方
    fn slow(lo: f64, hi: f64, size: f64) -> f64 {
        let w = 1e-12 * size;
        let (l, h) = (lo.min(hi) - w, lo.max(hi) + w);
        let mid = 0.5 * (l + h);
        if l <= 0.0 && 0.0 <= h {
            return 0.0;
        }
        if let Some(r) = (1..=1000u32).map(|q| (mid * f64::from(q)).round() / f64::from(q)).find(|r| l <= *r && *r <= h) {
            return r;
        }
        let r = shortest(l, h);
        let digits = format!("{r:e}").split('e').next().map_or(17, |m| m.replace(['.', '-'], "").len());
        if digits <= 6 { r } else { shortest(lo, hi) }
    }

    /// #380: 連分数で分母を決めても、答えは変わらない（分数・無理数・幅のある区間・負の数・小さい数・大きい数）
    #[test]
    fn snapping_by_continued_fractions_is_the_same() {
        let mut xs = vec![2f64.sqrt(), std::f64::consts::PI, 1e-5, 123.456, 0.123_456, 999.0 / 1000.0, 1000.0 / 999.0, 5e-7];
        for q in 1..60 {
            xs.extend((1..40).step_by(3).map(|p| f64::from(p) / f64::from(q)));
        }
        xs.extend((1..400).map(|k| (f64::from(k) * 0.618_033_988_7).fract() * 7.0));
        for size in [0.02, 1.0, 14.1, 3e4] {
            for x in xs.iter().flat_map(|&x| [x, -x]) {
                for w in [0.0, 1e-15, 3e-13, 1e-9, 1e-4] {
                    let (lo, hi) = (x - w, x + 0.7 * w);
                    assert_eq!(snap_between(lo, hi, size), slow(lo, hi, size), "{lo} {hi} {size}");
                }
            }
        }
    }
}
