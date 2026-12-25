//! 管と結び目（文書 1 `docs/plan-riemann-topology.md` の U3）。
//!
//! - `@tube(γ, r)`（画面の `\operatorname{tube}\left(\gamma, r\right)`）: 曲線 γ(t) を半径 r の管（曲面）にする。
//!   管の断面の向き（枠）は、ねじれの少ない回転最小化枠（二重反射法。Wang ほか 2008）。
//!   閉じた曲線なら、1 周でずれた枠の角度を全体に均等に配って、継ぎ目のねじれを無くす（継ぎ目の点は始めの点と同じ）。
//! - `@lk(γ₁, γ₂)`: 2 本の閉じた曲線の絡み数（[`crate::topology::linking_number`]）。2 本の曲線を描き、説明に値を出す。
//!
//! 曲線は媒介変数 t の 3 次元の組 (x(t), y(t), z(t))。t の範囲は行の範囲の欄（既定 0〜2π）。

use crate::eval::{Program, ProgramSet};
use crate::mesh::NdShape;

/// 管か絡み数か
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum KnotKind {
    /// 管（半径）
    Tube { radius: f64 },
    /// 絡み数（`sets` の 2 本）
    Link,
}

/// `@tube`・`@lk` の行（[`crate::equation::Plot::Knot`]）
pub struct Knot {
    /// 曲線ごとの、全部の座標（次元の数）の成分の式。変数は `var`
    pub sets: Vec<Vec<Program>>,
    pub var: String,
    pub kind: KnotKind,
}

impl Knot {
    pub fn kind_label(&self) -> String {
        match self.kind {
            KnotKind::Tube { .. } => "管".into(),
            KnotKind::Link => "絡み数".into(),
        }
    }
}

/// 曲線を名前だけで書いた γ は、γ(t) に
pub fn at_t(e: &crate::parser::Expr) -> crate::parser::Expr {
    use crate::parser::Expr;
    match e {
        Expr::Var(n) if matches!(crate::expand::current_defs().get(n), Some(crate::expand::Def::Function { args, .. }) if args.len() == 1) => {
            Expr::Apply { name: n.clone(), primes: 0, args: vec![Expr::Var("t".into())] }
        }
        e => e.clone(),
    }
}

/// 絡み数を数える折れ線の点の数（曲線ごと）
pub const LINK_POINTS: usize = 1000;

/// 式の中の値としての絡み数 $\operatorname{lk}(\gamma_1,\gamma_2)$（文書 33）。範囲の欄は 1 行だけの行のものなので、式の中では $0\le t\le2\pi$
pub fn link_value(args: &[crate::parser::Expr], params: &crate::eval::Params) -> Result<i64, String> {
    use crate::parser::Expr;
    const USAGE: &str = "絡み数は lk(γ₁, γ₂)（γ₁・γ₂ は t の閉じた曲線 (x(t), y(t), z(t))）の形で書いてください";
    let [a, b] = args else { return Err(USAGE.into()) };
    let curve = |e: &Expr| -> Result<Vec<[f64; 3]>, String> {
        let Expr::Tuple(items) = crate::expand::expand(&at_t(e), params)? else { return Err(USAGE.into()) };
        if !(2..=3).contains(&items.len()) {
            return Err(format!("{USAGE}（曲線は 3 次元の組にしてください）"));
        }
        let progs = items.iter().map(|i| Program::compile_with(i, &["t"], params)).collect::<Result<Vec<_>, _>>()?;
        progs.iter().for_each(|p| crate::expand::note_params(p.used_params()));
        let p = first3(&sample(&progs, (0.0, std::f64::consts::TAU), LINK_POINTS)?, items.len());
        if !is_closed(&p) {
            return Err("式の中の絡み数は、t が 0 から 2π まで動いて元の点に戻る、閉じた曲線どうしで数えます".into());
        }
        Ok(p)
    };
    crate::topology::linking_number(&curve(a)?, &curve(b)?)
}

/// 曲線を t ∈ [t0, t1] の等間隔の n 点で計算する（点ごとに `progs.len()` 個の座標）。どれかの点が定義されなければ誤り
pub fn sample(progs: &[Program], t: (f64, f64), n: usize) -> Result<Vec<f64>, String> {
    let n = n.max(2);
    let ts: Vec<f64> = (0..n).map(|k| t.0 + (t.1 - t.0) * k as f64 / (n - 1) as f64).collect();
    let mut out = Vec::with_capacity(n * progs.len());
    ProgramSet::new(progs).eval_points(&[&ts], n, &mut out);
    if out.iter().any(|v| !v.is_finite()) {
        return Err("曲線に、値の無い所（t の範囲の中）があります".into());
    }
    Ok(out)
}

/// n 次元の点の列の最初の 3 つの座標
pub fn first3(points: &[f64], dims: usize) -> Vec<[f64; 3]> {
    points.chunks_exact(dims).map(|p| [p[0], p.get(1).copied().unwrap_or(0.0), p.get(2).copied().unwrap_or(0.0)]).collect()
}

/// 始めと終わりの点が同じか（曲線の大きさの 10⁻⁶ まで）
pub fn is_closed(p: &[[f64; 3]]) -> bool {
    let (Some(a), Some(b)) = (p.first(), p.last()) else { return false };
    let size = extent(p);
    size > 0.0 && dist(*a, *b) <= 1e-6 * size
}

/// 点の列を囲む箱の対角線
fn extent(p: &[[f64; 3]]) -> f64 {
    let mut lo = [f64::INFINITY; 3];
    let mut hi = [f64::NEG_INFINITY; 3];
    for q in p {
        for k in 0..3 {
            lo[k] = lo[k].min(q[k]);
            hi[k] = hi[k].max(q[k]);
        }
    }
    (0..3).map(|k| (hi[k] - lo[k]).powi(2)).sum::<f64>().sqrt()
}

pub(crate) fn sub(a: [f64; 3], b: [f64; 3]) -> [f64; 3] {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}
pub(crate) fn dot(a: [f64; 3], b: [f64; 3]) -> f64 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}
pub(crate) fn cross(a: [f64; 3], b: [f64; 3]) -> [f64; 3] {
    [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]]
}
fn scale(a: [f64; 3], s: f64) -> [f64; 3] {
    [a[0] * s, a[1] * s, a[2] * s]
}
fn add(a: [f64; 3], b: [f64; 3]) -> [f64; 3] {
    [a[0] + b[0], a[1] + b[1], a[2] + b[2]]
}
fn dist(a: [f64; 3], b: [f64; 3]) -> f64 {
    dot(sub(a, b), sub(a, b)).sqrt()
}
fn unit(a: [f64; 3]) -> Option<[f64; 3]> {
    let l = dot(a, a).sqrt();
    (l > 0.0 && l.is_finite()).then(|| scale(a, 1.0 / l))
}

/// 曲線の点ごとの枠（単位の接線 t と、それに垂直な単位ベクトル r）。回転最小化枠（二重反射法）で、
/// 閉じた曲線（`closed`。最後の点 = 最初の点）なら 1 周のずれを均等に配って、最後の枠を最初の枠とそろえる
pub fn frames(p: &[[f64; 3]], closed: bool) -> Result<Vec<([f64; 3], [f64; 3])>, String> {
    let n = p.len();
    if n < 3 {
        return Err("管にする曲線の点が少なすぎます".into());
    }
    // 接線: 前後の点の差（閉じていれば、最初と最後は継ぎ目をまたいだ差。最後の点 = 最初の点なので、1 つ前は n − 2）
    let raw: Vec<Option<[f64; 3]>> = (0..n)
        .map(|i| {
            let (prev, next) = match (i, closed) {
                (0, true) => (p[n - 2], p[1]),
                (i, true) if i == n - 1 => (p[n - 2], p[1]),
                (0, false) => (p[0], p[1]),
                (i, false) if i == n - 1 => (p[n - 2], p[n - 1]),
                (i, _) => (p[i - 1], p[i + 1]),
            };
            unit(sub(next, prev))
        })
        .collect();
    // 接線が決まらない点（速さ 0）は、近くの決まった接線を使う
    let Some(first) = raw.iter().flatten().next().copied() else {
        return Err("管にする曲線が 1 点です（t で動く曲線にしてください）".into());
    };
    let mut tangents = Vec::with_capacity(n);
    let mut last = first;
    for t in &raw {
        last = t.unwrap_or(last);
        tangents.push(last);
    }
    // 最初の r: 接線にいちばん垂直に近い座標軸から作る
    let t0 = tangents[0];
    let axis = (0..3).min_by(|&a, &b| t0[a].abs().total_cmp(&t0[b].abs())).unwrap_or(0);
    let mut e = [0.0; 3];
    e[axis] = 1.0;
    let mut r = unit(cross(cross(t0, e), t0)).unwrap_or([0.0, 0.0, 1.0]);
    let mut out = Vec::with_capacity(n);
    out.push((t0, r));
    for i in 0..n - 1 {
        let (ti, tn) = (tangents[i], tangents[i + 1]);
        // 二重反射: 1 回目は点 p_i と p_{i+1} の垂直二等分面で、2 回目は反射した接線を次の接線に重ねる面で
        let v1 = sub(p[i + 1], p[i]);
        let c1 = dot(v1, v1);
        let (rl, tl) = if c1 > 0.0 { (sub(r, scale(v1, 2.0 / c1 * dot(v1, r))), sub(ti, scale(v1, 2.0 / c1 * dot(v1, ti)))) } else { (r, ti) };
        let v2 = sub(tn, tl);
        let c2 = dot(v2, v2);
        let next = if c2 > 1e-300 { sub(rl, scale(v2, 2.0 / c2 * dot(v2, rl))) } else { rl };
        // 丸めの誤差で接線から外れないよう、接線に垂直な成分だけにして長さ 1 に
        r = unit(sub(next, scale(tn, dot(next, tn)))).unwrap_or(r);
        out.push((tn, r));
    }
    if closed {
        // 最後の r から最初の r への、接線の周りの角度 φ。i 番目の枠を φ·i/(n − 1) だけ回す
        let (t_end, r_end) = out[n - 1];
        let phi = dot(cross(r_end, out[0].1), t_end).atan2(dot(r_end, out[0].1));
        for (i, (t, r)) in out.iter_mut().enumerate() {
            let a = phi * i as f64 / (n - 1) as f64;
            *r = add(scale(*r, a.cos()), scale(cross(*t, *r), a.sin()));
        }
        out[n - 1] = out[0];
    }
    Ok(out)
}

/// 曲線の点の列（3 次元）を、半径 `radius` の管の点にする。点の並びは媒介変数の曲面と同じ格子
/// （断面の角度 θ_j = 2πj/(m − 1) の行 j ごとに、曲線の点 i = 0..n を並べる。番号 j·n + i）。
/// 閉じた曲線なら、最後の断面は最初の断面と同じ点。θ = 2π の行は θ = 0 の行と同じ点
pub fn tube_points(p: &[[f64; 3]], radius: f64, m: usize, closed: bool) -> Result<Vec<[f64; 3]>, String> {
    let n = p.len();
    let f = frames(p, closed)?;
    let m = m.max(3);
    let mut out = Vec::with_capacity(n * m);
    for j in 0..m {
        let th = if j == m - 1 { 0.0 } else { std::f64::consts::TAU * j as f64 / (m - 1) as f64 };
        let (c, s) = (th.cos(), th.sin());
        for (i, &(t, r)) in f.iter().enumerate() {
            let b = cross(t, r);
            out.push(add(p[i], scale(add(scale(r, c), scale(b, s)), radius)));
        }
    }
    if closed {
        for j in 0..m {
            out[j * n + n - 1] = out[j * n];
        }
    }
    Ok(out)
}

/// 管の形（[`NdShape`]。曲線ごとに m × m の格子: 曲線の向きに m 点・断面の周りに m 点）。
/// n 次元の曲線（4 つ目以降の座標は一定など）では、管は最初の 3 つの座標の中で作り、残りの座標は曲線の点の値のまま。
/// 戻り値の 2 つ目は、閉じていない曲線の数
pub fn tube_shape(sets: &[Vec<Program>], t: (f64, f64), radius: f64, m: usize) -> Result<(NdShape, usize), String> {
    let m = m.max(4);
    let dims = sets.first().map_or(0, |s| s.len());
    let mut points = Vec::with_capacity(sets.len() * m * m * dims);
    let mut grid = Vec::with_capacity(sets.len() * m * m * 2);
    let mut open = 0;
    for progs in sets {
        let curve = sample(progs, t, m)?;
        let p3 = first3(&curve, dims);
        let closed = is_closed(&p3);
        if !closed {
            open += 1;
        }
        let ring = tube_points(&p3, radius, m, closed)?;
        for j in 0..m {
            let th = std::f64::consts::TAU * j as f64 / (m - 1) as f64;
            for i in 0..m {
                let q = ring[j * m + i];
                points.extend_from_slice(&q);
                points.extend_from_slice(&curve[i * dims + 3.min(dims)..(i + 1) * dims]);
                grid.extend_from_slice(&[((t.1 - t.0) * i as f64 / (m - 1) as f64) as f32, th as f32]);
            }
        }
    }
    let shape = NdShape { dims, points, grid: Some((m, grid)), solid: false, complex: Vec::new(), tris: None, keep_full: false, keep_far: false, apparent: None };
    Ok((shape, open))
}

/// 結び目の図（文書 1 の U4）: 2D 表示で射影した曲線の点の列（表示の座標で 3 つずつ。NaN の点で線の切れ目）の、
/// 平面 (x, y) で交わる所ごとに、下（縦の座標 z が小さい側）を通る線を、交わる所の前後 `gap / 2` ずつ切る（NaN の点を入れる）。
/// 長さは平面 (x, y) の上の長さ。自分との交差も、同じ行のほかの曲線との交差も切る。
/// 始めと終わりの点が同じ線（閉じた曲線）は、切れ目の後ろから始めて、継ぎ目では切らない。
/// 戻り値は新しい点の列と、切れ目の数（重なった切れ目は 1 つに数える）
pub fn diagram_cut(positions: &[f32], gap: f64) -> (Vec<f32>, usize) {
    diagram_cut_rows(&[(positions, gap)]).pop().unwrap_or_default()
}

/// 行をまたぐ結び目の図（#369）: 行ごとの点の列と切れ目の長さ `(positions, gap)` を全部まとめて、[`diagram_cut`] と同じく切る。
/// 同じ行の中の交わりは今までどおり（その行の `gap`）。別の行の線との交わりも、下を通る側を切る（切れ目の長さは 2 つの行の大きいほう。
/// 太い線の下を細い線がくぐっても、太い線の幅より短くならないように）。
/// 別の行の線どうしで、交わる所の高さの差が全体の大きさの [`SAME_CURVE`] 倍以下のものは切らない
/// （同じ曲線を別の行で描いた所。サンプルの絡み数の行は、管の行と同じ曲線を細い線で描く。点の取り方が違うと、ほとんど平行な線が
/// 高さのほぼ同じ所で何度も交わる）。`gap` が 0 以下の行は切らずにそのまま返し、ほかの行も切らない。
/// 戻り値は行ごとの新しい点の列と切れ目の数（行が 1 つなら [`diagram_cut`] と同じ）
pub fn diagram_cut_rows(rows: &[(&[f32], f64)]) -> Vec<(Vec<f32>, usize)> {
    // NaN で区切られた線ごとの点と、その線の行
    let mut pieces: Vec<Vec<[f64; 3]>> = Vec::new();
    let mut row_of: Vec<usize> = Vec::new();
    for (r, &(positions, gap)) in rows.iter().enumerate() {
        if !(gap > 0.0) {
            continue;
        }
        let mut run: Vec<[f64; 3]> = Vec::new();
        for p in positions.chunks_exact(3) {
            if p.iter().all(|v| v.is_finite()) {
                run.push(crate::origin::abs3(p));
            } else if !run.is_empty() {
                pieces.push(std::mem::take(&mut run));
                row_of.push(r);
            }
        }
        if !run.is_empty() {
            pieces.push(run);
            row_of.push(r);
        }
    }
    let unchanged = || rows.iter().map(|&(p, _)| (p.to_vec(), 0)).collect::<Vec<_>>();
    if pieces.is_empty() {
        return unchanged();
    }
    let refs: Vec<&[[f64; 3]]> = pieces.iter().map(|p| p.as_slice()).collect();
    let Ok(found) = crate::topology::crossings(&refs, [0.0, 0.0, 1.0], false, true, false) else {
        return unchanged();
    };
    // 全体の大きさ（箱の対角線）。別の行の同じ曲線を見分ける
    let (mut lo, mut hi) = ([f64::INFINITY; 3], [f64::NEG_INFINITY; 3]);
    for q in pieces.iter().flatten() {
        for k in 0..3 {
            lo[k] = lo[k].min(q[k]);
            hi[k] = hi[k].max(q[k]);
        }
    }
    let extent = (0..3).map(|k| (hi[k] - lo[k]).powi(2)).sum::<f64>().sqrt();
    let height = |(c, k, t): (usize, usize, f64)| {
        let (a, b) = (pieces[c][k][2], pieces[c][k + 1][2]);
        a + (b - a) * t
    };
    // 線ごとの切る所（平面の上の位置は後で）: (線分の番号, 線分の中の位置, 切れ目の長さ)
    let mut under: Vec<Vec<(usize, f64, f64)>> = vec![Vec::new(); pieces.len()];
    for x in &found {
        let (ru, ro) = (row_of[x.under.0], row_of[x.over.0]);
        if ru != ro && height(x.over) - height(x.under) <= SAME_CURVE * extent {
            continue;
        }
        under[x.under.0].push((x.under.1, x.under.2, rows[ru].1.max(rows[ro].1)));
    }
    let flat_len = |a: [f64; 3], b: [f64; 3]| ((b[0] - a[0]).powi(2) + (b[1] - a[1]).powi(2)).sqrt();
    let mut outs: Vec<(Vec<f32>, usize)> = rows.iter().map(|&(p, gap)| if gap > 0.0 { (Vec::with_capacity(p.len() + 6 * found.len()), 0) } else { (p.to_vec(), 0) }).collect();
    for (c, p) in pieces.iter().enumerate() {
        let (out, gaps) = &mut outs[row_of[c]];
        // 平面の上の長さ（点 k までの）
        let mut at = vec![0.0; p.len()];
        for k in 1..p.len() {
            at[k] = at[k - 1] + flat_len(p[k - 1], p[k]);
        }
        let total = at[p.len() - 1];
        let size = p.iter().flat_map(|q| [q[0].abs(), q[1].abs()]).fold(0.0f64, f64::max).max(1e-300);
        let closed = p.len() > 2 && flat_len(p[0], p[p.len() - 1]) <= 1e-5 * size && total > 0.0;
        // 切る区間（閉じた曲線は 0〜total に折り返す）
        let mut cuts: Vec<(f64, f64)> = Vec::new();
        for &(k, t, gap) in &under[c] {
            let s = at[k] + (at[k + 1] - at[k]) * t;
            let (a, b) = (s - gap / 2.0, s + gap / 2.0);
            if closed && gap >= total {
                cuts.push((0.0, total));
            } else if closed && a < 0.0 {
                cuts.extend([(a + total, total), (0.0, b)]);
            } else if closed && b > total {
                cuts.extend([(a, total), (0.0, b - total)]);
            } else {
                cuts.push((a.max(0.0), b.min(total)));
            }
        }
        cuts.sort_by(|x, y| x.0.total_cmp(&y.0));
        let mut merged: Vec<(f64, f64)> = Vec::new();
        for (a, b) in cuts {
            match merged.last_mut() {
                Some(m) if a <= m.1 => m.1 = m.1.max(b),
                _ => merged.push((a, b)),
            }
        }
        // 残す区間
        let mut keep: Vec<(f64, f64)> = Vec::new();
        let mut from = 0.0;
        for &(a, b) in &merged {
            if a > from {
                keep.push((from, a));
            }
            from = from.max(b);
        }
        if from < total {
            keep.push((from, total));
        }
        let wraps = closed && keep.len() >= 2 && keep[0].0 == 0.0 && keep[keep.len() - 1].1 == total;
        *gaps += merged.len() - usize::from(closed && merged.len() >= 2 && merged[0].0 <= 0.0 && merged[merged.len() - 1].1 >= total);
        // 点 s（平面の上の長さ）の位置
        let point = |s: f64| -> [f64; 3] {
            let k = at.partition_point(|&v| v <= s).clamp(1, p.len() - 1);
            let (a, b) = (p[k - 1], p[k]);
            let w = if at[k] > at[k - 1] { ((s - at[k - 1]) / (at[k] - at[k - 1])).clamp(0.0, 1.0) } else { 0.0 };
            [a[0] + (b[0] - a[0]) * w, a[1] + (b[1] - a[1]) * w, a[2] + (b[2] - a[2]) * w]
        };
        let push_run = |out: &mut Vec<f32>, a: f64, b: f64, first: bool| {
            if first {
                out.extend(crate::origin::p32(point(a)));
            }
            for k in 0..p.len() {
                if at[k] > a && at[k] < b {
                    out.extend(crate::origin::p32(p[k]));
                }
            }
            out.extend(crate::origin::p32(point(b)));
        };
        if !out.is_empty() {
            out.extend([f32::NAN; 3]);
        }
        if merged.is_empty() {
            out.extend(p.iter().flat_map(|&q| crate::origin::p32(q)));
            continue;
        }
        // 閉じた曲線で継ぎ目をまたいで残す区間は、最後の区間から最初の区間へ続けて 1 本の線にする
        let runs = if wraps { &keep[1..keep.len() - 1] } else { &keep[..] };
        for (i, &(a, b)) in runs.iter().enumerate() {
            if i > 0 {
                out.extend([f32::NAN; 3]);
            }
            push_run(out, a, b, true);
        }
        if wraps {
            if !runs.is_empty() {
                out.extend([f32::NAN; 3]);
            }
            let (last, first) = (keep[keep.len() - 1], keep[0]);
            push_run(out, last.0, last.1, true);
            push_run(out, first.0, first.1, false);
        }
    }
    outs
}

/// 別の行の線どうしの交わりを「同じ曲線」とみなす高さの差（全体の大きさに対する割合。[`diagram_cut_rows`]）
pub const SAME_CURVE: f64 = 1e-3;

#[cfg(test)]
mod tests {
    use super::*;

    fn circle(n: usize) -> Vec<[f64; 3]> {
        (0..n).map(|k| std::f64::consts::TAU * k as f64 / (n - 1) as f64).map(|t| [t.cos(), t.sin(), 0.0]).collect()
    }

    #[test]
    fn frames_are_orthonormal_and_close_up() {
        // 三葉結び目: 枠は単位で接線に垂直、継ぎ目で最初の枠と同じ
        let n = 200;
        let p: Vec<[f64; 3]> = (0..n)
            .map(|k| std::f64::consts::TAU * k as f64 / (n - 1) as f64)
            .map(|t| [t.sin() + 2.0 * (2.0 * t).sin(), t.cos() - 2.0 * (2.0 * t).cos(), -(3.0 * t).sin()])
            .collect();
        let f = frames(&p, true).unwrap();
        for &(t, r) in &f {
            assert!((dot(t, t) - 1.0).abs() < 1e-12 && (dot(r, r) - 1.0).abs() < 1e-12 && dot(t, r).abs() < 1e-12);
        }
        assert_eq!(f[0], f[n - 1]);
        // 隣どうしの枠はほとんど回らない（回転最小化。角度の変化は点の間隔ほど）
        for w in f.windows(2) {
            assert!(dot(w[0].1, w[1].1) > 0.95, "枠が急に回った");
        }
    }

    #[test]
    fn plane_circle_frame_has_no_twist() {
        // 平面の円: 回転最小化枠は 1 周でずれない（ずれ φ = 0。どの枠も r が平面に垂直か平面の中のまま）
        let f = frames(&circle(101), true).unwrap();
        let z: Vec<f64> = f.iter().map(|(_, r)| r[2].abs()).collect();
        assert!(z.iter().all(|&v| (v - z[0]).abs() < 1e-9), "{z:?}");
    }

    #[test]
    fn tube_of_an_open_curve_and_a_point() {
        let seg: Vec<[f64; 3]> = (0..10).map(|k| [k as f64, 0.0, 0.0]).collect();
        assert!(!is_closed(&seg));
        let pts = tube_points(&seg, 0.5, 8, false).unwrap();
        // どの点も軸から 0.5
        assert!(pts.iter().all(|q| ((q[1] * q[1] + q[2] * q[2]).sqrt() - 0.5).abs() < 1e-12));
        assert!(frames(&[[1.0, 2.0, 3.0]; 5], true).is_err());
    }
}
