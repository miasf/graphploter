//! 「写像か」の色分け（`docs/plan-relations.md` の RL8。文書 13）: 関係のグラフに縦の線を引いて、交わる点の数（x ごとの y の個数）で帯を塗る。
//! 横の線にすると単射・全射が見える。平面の写像では、写した三角形の重なり（MP0 の数え方）から単射の反例を探す。
//!
//! - 列（か行）ごとのファイバーは [`super::fibre`]（RL5）を、**画面の中だけ**で求める（`wide` は使わない）。
//!   区間があれば無限（−1）。根は符号の変化で詰めたものと、標本の点で確かに入る孤立した点を数え、符号を変えずに触れる根（|g| の極小）も
//!   数えるが、そのときは「確かでない」（チャンネル 2 が 0）
//! - 画面の中に 1 つも無い列は、範囲の外も探す（[`super::fibre`] の `wide`）。外にあれば「画面の外にだけある」（−2。塗らない）。
//!   正しい写像のグラフが画面の上下へ出て行く所を、「y が無い」の灰色で塗らないため
//! - 定義域（行なら終域）の外の列は塗らない（NaN）
//! - 個数の変わる所は、となりの列の間を二分法で詰めて、情報の行の区間の端にする

use crate::eval::{Params, Program};
use crate::multiplicity::fibre_raster;
use crate::raster::Raster;
use crate::relation::{Declared, Relation};

use super::{carrier, fibre, fibre_back, place, side_ranges, Fibre, Grade, Indicator, Report, Tri, Verdict, INJECTIVE, RECHECK, SEPARATE, WIDE_RATIO, WIDE_REACH};
use crate::logic::Op;

/// 画面からの頼み（`lib.rs` の `relation_counts`）
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Spec {
    /// 0 出さない（数えられる行かだけ返す）・1 自動（写像の形で書いた定義で、0 個か 2 個以上の列があるときだけ）・2 x ごと・3 y ごと
    pub mode: u32,
    /// 画面の大きさ（CSS の画素。列の数を決める）
    pub px: (u32, u32),
}

/// 画面に渡すもの
#[derive(Debug, Clone, Default)]
pub struct Counted {
    /// 数えられる行か（2 つ組の関係の定義の行。⚙「写像か」を出すか）
    pub available: bool,
    /// [向き（0 x ごと・1 y ごと）, 下, 上（画面の範囲）, 列の数, 帯を出したか（0・1）, 続き（同じ個数の列のまとまり）の数 m, (始め, 終わり, 個数, 確か) × m]。
    /// 個数は 0 以上・−1 無限（区間）・−2 画面の外にだけある・−3 定義域（終域）の外か、数えられない（走査が全部境目）。
    /// 数えなければ空。自動で数えて、0 個・2 個以上の列が無かったときは、帯を出したかを 0 にして画像を返さない（画面は文を出さないが、
    /// 画面を動かした後に数え直す）
    pub info: Vec<f64>,
    /// 個数の画像（`Count`。チャンネル 1 は個数（無限 −1・塗らない所は NaN）、チャンネル 2 は確かさ）
    pub raster: Option<Raster>,
}

/// 列の数の上限
pub const MAX_COLUMNS: usize = 800;
/// 区間の端を二分法で詰める回数（列の幅の 1/4096 まで）
const BISECT: usize = 12;
/// 二分法で詰める区間の端の数の上限（ほかは列の間の真ん中）
const MAX_BOUNDARIES: usize = 32;

/// 個数の符号: 画面の外にだけある
pub const OUTSIDE: f64 = -2.0;
/// 個数の符号: 定義域（終域）の外（数えられない列も、情報の行ではこれにする）
pub const OFF_CARRIER: f64 = -3.0;

/// ファイバー 1 本の点の数と確かさ。区間があれば −1（無限）。走査が全部境目なら None（数えられない）。
/// 符号の変化で詰めた根・孤立した点・触れる根を、`sep` より近いものは 1 つとして数える。触れる根が残れば確かでない
pub fn fibre_size(f: &Fibre, sep: f64) -> Option<(f64, bool)> {
    if f.blind {
        return None;
    }
    if !f.intervals.is_empty() {
        return Some((-1.0, true));
    }
    let mut pts: Vec<(f64, f64, bool)> = f.points.iter().zip(&f.radii).map(|(&p, &r)| (p, r, true)).collect();
    pts.extend(f.isolated.iter().map(|&p| (p, 0.0, true)));
    pts.extend(f.touching.iter().map(|&p| (p, 0.0, false)));
    pts.sort_by(|a, b| a.0.total_cmp(&b.0));
    let mut kept: Vec<(f64, f64, bool)> = Vec::new();
    for p in pts {
        match kept.last_mut() {
            Some(q) if p.0 - q.0 <= sep + p.1 + q.1 => q.2 |= p.2,
            _ => kept.push(p),
        }
    }
    Some((kept.len() as f64, kept.iter().all(|p| p.2)))
}

/// 範囲 `range` の外（等比の間隔で ±10⁶ L まで。[`super::fibre`] の `wide` と同じ点）に、ファイバーの点がありそうか。
/// 確かめはしない（入るかもしれない点か、等式の符号の変化があれば真。極でも真）: 塗らない側に倒すための目安なので、
/// 証拠にしない代わりに軽くする（`wide` のファイバーは根を全部確かめるので、0 個の列ごとに求めると遅い）
fn beyond(ind: &Indicator, axis: usize, base: f64, range: (f64, f64)) -> bool {
    let len = range.1 - range.0;
    if !(len > 0.0 && len.is_finite()) {
        return false;
    }
    let m2 = 2 * ind.atoms.len();
    for dir in [1.0, -1.0] {
        let start = if dir > 0.0 { range.1 } else { range.0 };
        let mut s = vec![start];
        let mut off = len;
        while off <= WIDE_REACH * len {
            s.push(start + dir * off);
            off *= WIDE_RATIO;
        }
        let pts: Vec<f64> = s.iter().flat_map(|&x| place(axis, base, x)).collect();
        let vals = ind.values_many(&pts);
        let at = |i: usize| if m2 == 0 { &vals[0..0] } else { &vals[i * m2..(i + 1) * m2] };
        if (1..s.len()).any(|i| ind.maybe_in(at(i), &pts[2 * i..2 * i + 2])) {
            return true;
        }
        for (k, atom) in ind.atoms.iter().enumerate() {
            if atom.op != Op::Eq || !atom.uses[axis] || !atom.sure.may_be_in() {
                continue;
            }
            let g = |i: usize| vals[i * m2 + 2 * k] - vals[i * m2 + 2 * k + 1];
            // 同じかたまりのほかの不等式が、両端で確かに入らない所（終域 [0, 1] の外の y = 16 など）の符号の変化は数えない
            let out = |j: usize, i: usize| {
                let a = &ind.atoms[j];
                let (l, r) = (vals[i * m2 + 2 * j], vals[i * m2 + 2 * j + 1]);
                matches!(a.op, Op::Lt | Op::Le) && ind.inequality_exact(l, r, a.op == Op::Lt, &pts[2 * i..2 * i + 2], 1.0) == Tri::Out
            };
            let open = |i: usize| ind.clauses.iter().any(|c| c.contains(&k) && c.iter().all(|&j| j == k || !(out(j, i) && out(j, i + 1))));
            if (0..s.len() - 1).any(|i| {
                let (a, b) = (g(i), g(i + 1));
                a.is_finite() && b.is_finite() && a != 0.0 && b != 0.0 && (a > 0.0) != (b > 0.0) && open(i)
            }) {
                return true;
            }
        }
    }
    false
}

/// 自動で出す行か（D7: 写像の形で書いた定義。矢印の書き方・台つき）
pub fn auto_counted(r: &Relation) -> bool {
    r.declared == Declared::Arrow || r.left.set.is_some() || r.right.set.is_some()
}

/// 定義の行 `name` の「写像か」の帯を、頼み `spec` に従って作る。`view` は画面 [横の最小, 最大, 縦の最小, 最大]
pub fn show(name: Option<&str>, spec: Option<Spec>, params: &Params, view: [f64; 4]) -> Counted {
    let mut out = Counted::default();
    let Some(r) = name.filter(|n| !crate::space::defines(n)).and_then(crate::relation::of) else { return out };
    if r.left.vars.len() != 1 || r.right.vars.len() != 1 {
        return out;
    }
    out.available = true;
    let Some(spec) = spec else { return out };
    let by_y = match spec.mode {
        1 if auto_counted(&r) => false,
        2 => false,
        3 => true,
        _ => return out,
    };
    if !view.iter().all(|v| v.is_finite()) || !(view[1] > view[0] && view[3] > view[2]) {
        return out;
    }
    let px = if by_y { spec.px.1 } else { spec.px.0 };
    let n = ((px as usize).div_ceil(2)).clamp(8, MAX_COLUMNS);
    let Some((raster, info)) = count_relation(&r, params, view, n, by_y) else { return out };
    // 自動: 0 個・2 個以上・無限の列があるときだけ
    let odd = info[6..].chunks(4).any(|c| c[2] == 0.0 || c[2] >= 2.0 || c[2] == -1.0);
    let shown = spec.mode != 1 || odd;
    let mut info = info;
    info[4] = f64::from(u8::from(shown));
    out.info = info;
    out.raster = shown.then_some(raster);
    out
}

/// 関係 `r`（2 つ組）の個数の画像と、情報の行の並び（[`Counted::info`]。帯を出したかは 1）。`n` は列（行）の数
pub fn count_relation(r: &Relation, params: &Params, view: [f64; 4], n: usize, by_y: bool) -> Option<(Raster, Vec<f64>)> {
    let (xr, yr) = ((view[0], view[1]), (view[2], view[3]));
    let wider = if yr.1 - yr.0 > xr.1 - xr.0 { yr } else { xr };
    let mut ends = Vec::new();
    side_ranges(&r.left, params, wider, &mut ends);
    side_ranges(&r.right, params, wider, &mut ends);
    let scale = wider.1 - wider.0;
    let ind = Indicator::build(r, params, ends.clone(), wider).ok()?.with_scale(scale);
    // 列の土台の側の台（x ごとなら定義域、y ごとなら終域）
    let base = carrier(if by_y { &r.right } else { &r.left }, params, &ends, scale);
    let (along, across) = if by_y { (yr, xr) } else { (xr, yr) };
    let sep = SEPARATE * scale;
    let cell = |c: f64| -> (f64, bool) {
        if let Some(b) = &base {
            if b.test(&[c], &[]) != Tri::In {
                return (OFF_CARRIER, true);
            }
        }
        let f = if by_y { fibre_back(&ind, c, across, false) } else { fibre(&ind, c, across, false) };
        match fibre_size(&f, sep) {
            None => (f64::NAN, false),
            Some((k, sure)) if k == 0.0 => {
                // 画面の中に無い: 範囲の外にありそうなら塗らない
                if beyond(&ind, if by_y { 0 } else { 1 }, c, across) { (OUTSIDE, true) } else { (0.0, sure) }
            }
            Some(v) => v,
        }
    };
    let mut cells = Vec::with_capacity(n);
    let raster = fibre_raster(view, n, by_y, |c| {
        let v = cell(c);
        cells.push(v);
        v
    });
    // 同じ個数の列のまとまり。端は二分法で詰める
    let step = (along.1 - along.0) / n as f64;
    let center = |i: usize| along.0 + (i as f64 + 0.5) * step;
    let same = |a: (f64, bool), b: (f64, bool)| a.0 == b.0 || (a.0.is_nan() && b.0.is_nan());
    let mut runs: Vec<(usize, usize)> = Vec::new();
    for i in 0..n {
        match runs.last_mut() {
            Some(last) if same(cells[last.1], cells[i]) => last.1 = i,
            _ => runs.push((i, i)),
        }
    }
    let mut cuts: Vec<f64> = Vec::with_capacity(runs.len().saturating_sub(1));
    for (k, w) in runs.windows(2).enumerate() {
        let (i, j) = (w[0].1, w[1].0);
        let (mut lo, mut hi) = (center(i), center(j));
        if k < MAX_BOUNDARIES {
            let left = cells[i];
            for _ in 0..BISECT {
                let mid = 0.5 * (lo + hi);
                if same(cell(mid), left) {
                    lo = mid;
                } else {
                    hi = mid;
                }
            }
        }
        cuts.push(0.5 * (lo + hi));
    }
    let mut info = vec![f64::from(u8::from(by_y)), along.0, along.1, n as f64, 1.0, runs.len() as f64];
    for (k, &(i, _)) in runs.iter().enumerate() {
        let from = if k == 0 { along.0 } else { cuts[k - 1] };
        let to = if k + 1 == runs.len() { along.1 } else { cuts[k] };
        let (c, _) = cells[i];
        let sure = runs[k].0..=runs[k].1;
        let all_sure = sure.into_iter().all(|t| cells[t].1);
        info.extend([from, to, if c.is_nan() { OFF_CARRIER } else { c }, f64::from(u8::from(all_sure))]);
    }
    Some((raster, info))
}

/// 平面の写像（4 つ組で、`値 = 式` の形に解けるもの）の単射の反例を、写した三角形の重なりから探す（RL8 の (5)）。
/// 定義域の格子を写して画素で数え（MP0 の [`crate::multiplicity::count_grid`]）、2 重以上の画素の中心を含む 2 つの三角形の
/// 重心座標から元の点 p・q を戻し、ニュートン法で f(q) = f(p) に詰める。詰めた 2 点が離れていて、所属（余白 10 倍）が
/// 確かに入るときだけ反例にする（画素の数え違いを反例にしない）。証拠は [f(p), p, q]（単射の並び [b, a₁, a₂]）
pub fn plane_injective(r: &Relation, params: &Params, view: [f64; 4]) -> Option<Verdict> {
    if r.left.vars.len() != 2 || r.right.vars.len() != 2 {
        return None;
    }
    let Ok(Some(crate::parser::Expr::Tuple(items))) = crate::relation::as_function(r, params) else { return None };
    if items.len() != 2 {
        return None;
    }
    let names: Vec<&str> = r.left.vars.iter().map(String::as_str).collect();
    let progs: Vec<Program> = items
        .iter()
        .map(|e| crate::expand::expand(e, params).and_then(|e| Program::compile_with(&e, &names, params)))
        .collect::<Result<_, _>>()
        .ok()?;
    let f = |xs: &[f64], ys: &[f64]| -> (Vec<f64>, Vec<f64>) {
        let mut a = vec![0.0; xs.len()];
        let mut b = vec![0.0; xs.len()];
        progs[0].eval_batch_real(&[xs, ys], &mut a);
        progs[1].eval_batch_real(&[xs, ys], &mut b);
        (a, b)
    };
    let at = |p: [f64; 2]| {
        let (a, b) = f(&[p[0]], &[p[1]]);
        [a[0], b[0]]
    };
    let (xr, yr) = ((view[0], view[1]), (view[2], view[3]));
    let ok = |p: (f64, f64)| p.0.is_finite() && p.1.is_finite() && p.1 > p.0;
    let wider = match (ok(xr), ok(yr)) {
        (true, true) => if yr.1 - yr.0 > xr.1 - xr.0 { yr } else { xr },
        (true, false) => xr,
        (false, true) => yr,
        _ => (-5.0, 5.0),
    };
    let mut ends = Vec::new();
    let left = side_ranges(&r.left, params, wider, &mut ends);
    side_ranges(&r.right, params, wider, &mut ends);
    if left.len() != 2 {
        return None;
    }
    let (ux, uy) = (left[0].0, left[1].0);
    let scale = (ux.1 - ux.0).max(uy.1 - uy.0);
    // 定義域の格子（端を少し内へ。台の端の上の点は境目になりやすい）を写す
    const N: usize = 96;
    let grid = |r: (f64, f64), k: usize| r.0 + (r.1 - r.0) * (0.003 + 0.994 * k as f64 / N as f64);
    let (mut sx, mut sy) = (Vec::with_capacity((N + 1) * (N + 1)), Vec::with_capacity((N + 1) * (N + 1)));
    for j in 0..=N {
        for i in 0..=N {
            sx.push(grid(ux, i));
            sy.push(grid(uy, j));
        }
    }
    let (mx, my) = f(&sx, &sy);
    let mut tris: Vec<u32> = Vec::with_capacity(6 * N * N);
    for j in 0..N {
        for i in 0..N {
            let k = (j * (N + 1) + i) as u32;
            let up = k + (N + 1) as u32;
            tris.extend([k, k + 1, up + 1, k, up + 1, up]);
        }
    }
    let points: Vec<f64> = mx.iter().zip(&my).flat_map(|(&a, &b)| [a, b]).collect();
    let src: Vec<f64> = sx.iter().zip(&sy).flat_map(|(&a, &b)| [a, b]).collect();
    // 写した先の箱（有限な点の範囲）
    let fin = || mx.iter().zip(&my).filter(|(a, b)| a.is_finite() && b.is_finite());
    let (x0, x1) = fin().fold((f64::INFINITY, f64::NEG_INFINITY), |(lo, hi), (a, _)| (lo.min(*a), hi.max(*a)));
    let (y0, y1) = fin().fold((f64::INFINITY, f64::NEG_INFINITY), |(lo, hi), (_, b)| (lo.min(*b), hi.max(*b)));
    if !(x1 > x0 && y1 > y0) {
        return None;
    }
    const PX: usize = 256;
    let rect = [x0, x1, y0, y1];
    let (count, _) = crate::multiplicity::count_grid(&points, &src, &tris, rect, PX, PX);
    // 2 重以上の画素。写した先の箱の真ん中に近い順（証拠の点の座標が大きくなりすぎない）
    let mid = [0.5 * (x0 + x1), 0.5 * (y0 + y1)];
    let off = |k: usize| {
        let c = crate::raster::pixel_center(rect, PX, PX, k % PX, k / PX);
        ((c.0 - mid[0]) / (x1 - x0)).hypot((c.1 - mid[1]) / (y1 - y0))
    };
    let mut doubled: Vec<usize> = (0..count.len()).filter(|&k| count[k] >= 2).collect();
    doubled.sort_by(|&a, &b| off(a).total_cmp(&off(b)));
    if doubled.is_empty() {
        return None;
    }
    let r_ind = Indicator::build(r, params, ends, wider).ok()?.with_scale(scale);
    let cell = ((ux.1 - ux.0) / N as f64).hypot((uy.1 - uy.0) / N as f64);
    // 真ん中に近い 16 個まで試す
    for &k in doubled.iter().take(16) {
        let c = crate::raster::pixel_center(rect, PX, PX, k % PX, k / PX);
        // 中心を含む三角形の、元の点（重心座標で戻す）
        let mut found: Vec<[f64; 2]> = Vec::new();
        for tri in tris.chunks_exact(3) {
            let v = [tri[0] as usize, tri[1] as usize, tri[2] as usize];
            let (a, b, d) = ([mx[v[0]], my[v[0]]], [mx[v[1]], my[v[1]]], [mx[v[2]], my[v[2]]]);
            let det = (b[0] - a[0]) * (d[1] - a[1]) - (b[1] - a[1]) * (d[0] - a[0]);
            if !det.is_finite() || det == 0.0 {
                continue;
            }
            let l1 = ((c.0 - a[0]) * (d[1] - a[1]) - (c.1 - a[1]) * (d[0] - a[0])) / det;
            let l2 = ((b[0] - a[0]) * (c.1 - a[1]) - (b[1] - a[1]) * (c.0 - a[0])) / det;
            let l0 = 1.0 - l1 - l2;
            if l0 < 0.0 || l1 < 0.0 || l2 < 0.0 {
                continue;
            }
            let p = [0, 1].map(|q| l0 * src[2 * v[0] + q] + l1 * src[2 * v[1] + q] + l2 * src[2 * v[2] + q]);
            found.push(p);
        }
        // いちばん離れた 2 点（となりの三角形の折り目の近くの 2 点は使わない）
        let mut best: Option<([f64; 2], [f64; 2], f64)> = None;
        for (i, p) in found.iter().enumerate() {
            for q in &found[i + 1..] {
                let d = (p[0] - q[0]).hypot(p[1] - q[1]);
                if d > 4.0 * cell && best.is_none_or(|b| d > b.2) {
                    best = Some((*p, *q, d));
                }
            }
        }
        let Some((p0, q0, _)) = best else { continue };
        // 証拠を読みやすく: p を範囲の 1/10・1/100 の刻みに丸めた点から試す（q はそこからニュートン法で詰める）
        let unit = 10f64.powf((scale.log10()).floor() - 1.0);
        let round = |v: [f64; 2], d: f64| v.map(|c| (c / d).round() * d + 0.0);
        for p in [round(p0, unit), round(p0, unit / 10.0), p0] {
            let target = at(p);
            let Some(q) = newton(&at, target, q0, scale) else { continue };
            let fq = at(q);
            let miss = (fq[0] - target[0]).hypot(fq[1] - target[1]);
            if !(miss < 1e-9) || (p[0] - q[0]).hypot(p[1] - q[1]) <= 4.0 * cell {
                continue;
            }
            // 所属を余白 10 倍で確かめる（p R f(p)、q R f(p)）
            if r_ind.test_with_margin(&p, &target, RECHECK) != Tri::In || r_ind.test_with_margin(&q, &target, RECHECK) != Tri::In {
                continue;
            }
            return Some(Verdict { grade: Grade::Refuted, reason: 0, witness: [target[0], target[1], p[0], p[1], q[0], q[1]] });
        }
    }
    None
}

/// f(q) = target をニュートン法で解く（ヤコビ行列は差分）。収まらなければ None
fn newton(f: &dyn Fn([f64; 2]) -> [f64; 2], target: [f64; 2], mut q: [f64; 2], scale: f64) -> Option<[f64; 2]> {
    for _ in 0..40 {
        let v = f(q);
        let r = [v[0] - target[0], v[1] - target[1]];
        if !(r[0].is_finite() && r[1].is_finite()) {
            return None;
        }
        if r[0].hypot(r[1]) <= 1e-14 * (1.0 + target[0].abs() + target[1].abs()) {
            return Some(q);
        }
        let h = 1e-7 * (scale + q[0].abs().max(q[1].abs()));
        let (fx, fy) = (f([q[0] + h, q[1]]), f([q[0], q[1] + h]));
        let j = [[(fx[0] - v[0]) / h, (fy[0] - v[0]) / h], [(fx[1] - v[1]) / h, (fy[1] - v[1]) / h]];
        let det = j[0][0] * j[1][1] - j[0][1] * j[1][0];
        if !det.is_finite() || det == 0.0 {
            return None;
        }
        let dx = (r[0] * j[1][1] - r[1] * j[0][1]) / det;
        let dy = (j[0][0] * r[1] - j[1][0] * r[0]) / det;
        q = [q[0] - dx, q[1] - dy];
    }
    let v = f(q);
    ((v[0] - target[0]).hypot(v[1] - target[1]) < 1e-9).then_some(q)
}

/// 判定に、平面の写像の単射の反例を重ねる（標本・式の形で ✗ が無いときだけ）
pub fn merge_plane_injective(r: &Relation, params: &Params, view: [f64; 4], report: &mut Report) {
    if report.carrier != 1 || matches!(report.verdicts[INJECTIVE].grade, Grade::Refuted | Grade::Proved) {
        return;
    }
    if let Some(v) = plane_injective(r, params, view) {
        report.verdicts[INJECTIVE] = v;
    }
}

