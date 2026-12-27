//! 面が接するだけの所・体積の無い領域（線・点に縮んだ領域）を、線と点にする。
//!
//! 符号の変わる所を探す道では、$G\ge0$ で $G=0$ になるだけの所（$x^2+y^2\le0$ の $z$ 軸、球 2 つの接する点）が見つからない。
//! ここでは $G$ の谷へ寄せた点を集め（[`thin_region_lines`]。面どうしの接する所は [`crate::system::touching_points`]）、
//! 近い点どうしをつないだ線か、1 点にする（[`link`]）。

use crate::eval::Program;
use crate::interval::{Interval, Range};
use crate::mesh::{Domain, Mesh};
use crate::system::{cols_of, points_mesh, values_at};

type P3 = [f64; 3];

fn sub(a: P3, b: P3) -> P3 {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}

fn dot(a: P3, b: P3) -> f64 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}

/// 点を大きさ `size` の升に入れた表
struct Buckets {
    size: f64,
    cells: crate::adaptive::HashMap<[i64; 3], Vec<usize>>,
}

impl Buckets {
    fn new(size: f64) -> Buckets {
        Buckets { size, cells: Default::default() }
    }

    fn key(&self, p: P3) -> [i64; 3] {
        p.map(|v| (v / self.size).floor() as i64)
    }

    fn add(&mut self, p: P3, k: usize) {
        self.cells.entry(self.key(p)).or_default().push(k);
    }

    /// 点 `p` の升と、まわりの 26 個の升に入っている番号
    fn around(&self, p: P3) -> impl Iterator<Item = usize> + '_ {
        let k = self.key(p);
        (0..27).filter_map(move |c| self.cells.get(&[k[0] + c % 3 - 1, k[1] + c / 3 % 3 - 1, k[2] + c / 9 - 1])).flatten().copied()
    }
}

/// 線の上に散らばった点を、線（2 点と NaN の組の列）につなぐ。1 か所（差し渡し h 未満）に集まった点は 1 点にする。`h` は格子の 1 マス
///
/// 点は 0.5h 間隔に間引いてから、近い組の順に結ぶ。近い点を全部結ぶと、同じ所に線が何本も重なっていた（円の長さが 2 倍になった）
pub(crate) fn link(points: &[P3], h: f64, dom: Domain) -> Mesh {
    let mut kept: Vec<P3> = Vec::new();
    let mut near = Buckets::new(0.5 * h);
    for &p in points {
        let close = near.around(p).any(|k| dot(sub(kept[k], p), sub(kept[k], p)) < 0.25 * h * h);
        if !close {
            near.add(p, kept.len());
            kept.push(p);
        }
    }
    // 近い組から順に、どの点からも 2 本まで・向きが折り返さないように結ぶ。輪は、点が 6 つ以上そろってから閉じる
    let reach = 2.0 * h;
    let mut table = Buckets::new(reach);
    kept.iter().enumerate().for_each(|(k, &p)| table.add(p, k));
    let mut pairs: Vec<(f64, usize, usize)> = Vec::new();
    for (k, &p) in kept.iter().enumerate() {
        pairs.extend(table.around(p).filter(|&q| q > k).map(|q| (dot(sub(kept[q], p), sub(kept[q], p)), k, q)).filter(|d| d.0 <= reach * reach));
    }
    pairs.sort_by(|a, b| a.0.total_cmp(&b.0).then((a.1, a.2).cmp(&(b.1, b.2))));
    let mut next: Vec<Vec<usize>> = vec![Vec::new(); kept.len()];
    let mut up: Vec<usize> = (0..kept.len()).collect();
    let mut count = vec![1usize; kept.len()];
    let root = |up: &mut Vec<usize>, mut k: usize| {
        while up[k] != k {
            up[k] = up[up[k]];
            k = up[k];
        }
        k
    };
    let mut out: Vec<f32> = Vec::new();
    for (_, a, b) in pairs {
        let turns = |a: usize, b: usize| next[a].iter().any(|&c| dot(sub(kept[c], kept[a]), sub(kept[b], kept[a])) > 0.0);
        if next[a].len() >= 2 || next[b].len() >= 2 || turns(a, b) || turns(b, a) {
            continue;
        }
        let (ra, rb) = (root(&mut up, a), root(&mut up, b));
        if ra == rb && count[ra] < 6 {
            continue;
        }
        if ra != rb {
            up[ra] = rb;
            count[rb] += count[ra];
        }
        next[a].push(b);
        next[b].push(a);
        out.extend(crate::origin::p32(kept[a]));
        out.extend(crate::origin::p32(kept[b]));
        out.extend([f32::NAN; 3]);
    }
    // 箱の縁の手前で終わる線は、縁までまっすぐ延ばす（点は格子の頂点から寄せたものなので、縁の 1 マスほど手前で終わる）
    for (k, to) in next.iter().enumerate().filter(|n| n.1.len() == 1) {
        let (p, d) = (kept[k], sub(kept[k], kept[to[0]]));
        let reach = (0..3).filter(|&c| d[c] != 0.0).map(|c| (if d[c] > 0.0 { dom.hi[c] - p[c] } else { dom.lo[c] - p[c] }) / d[c]).fold(f64::INFINITY, f64::min);
        if reach > 0.0 && reach * dot(d, d).sqrt() <= 1.5 * h {
            out.extend(crate::origin::p32(p));
            out.extend(crate::origin::p32([0, 1, 2].map(|c| p[c] + reach * d[c])));
            out.extend([f32::NAN; 3]);
        }
    }
    let alone: Vec<P3> = (0..kept.len())
        .filter(|&k| next[k].is_empty() && !table.around(kept[k]).any(|q| !next[q].is_empty() && dot(sub(kept[q], kept[k]), sub(kept[q], kept[k])) < h * h))
        .map(|k| kept[k])
        .collect();
    // 1 か所に集まった点は、その真ん中（寄せ方の残りの誤差がならされる）
    let alone: Vec<P3> = alone
        .into_iter()
        .map(|p| {
            let group: Vec<P3> = points.iter().copied().filter(|q| dot(sub(*q, p), sub(*q, p)) < h * h).collect();
            [0, 1, 2].map(|c| group.iter().map(|q| q[c]).sum::<f64>() / group.len().max(1) as f64)
        })
        .collect();
    out.extend(points_mesh(&alone).positions);
    Mesh { positions: out, ..Default::default() }
}

/// 体積の無い領域（全部が等号つきの不等式 G ≤ 0 で、中身の入った所が無いとき）の線・点。
///
/// 1. 不等式 1 本が縮んだもの（$x^2+y^2\le0$・$(x^2+y^2-1)^2+z^2\le0$）: 格子の上の G の谷から、勾配の向きに寄せる
///    （2 重の零点では $p-\frac{2G}{\lvert\nabla G\rvert^2}\nabla G$ がニュートン法になる）
/// 2. 2 本の面が接するもの（$x^2+y^2\le1,\ x\ge1$ の直線）: [`crate::system::touching_points`]。`surface(i)` は G_i = 0 の面
///
/// どちらも、残りの不等式で切る。見つからなければ空（空集合とは言わない）
pub(crate) fn thin_region_lines(cuts: &[Program], dom: Domain, n: usize, surface: &dyn Fn(usize) -> Mesh) -> Mesh {
    let h = crate::system::cell(dom, n);
    let clip = |mut m: Mesh, own: &[usize]| {
        for (_, g) in cuts.iter().enumerate().filter(|(j, _)| !own.contains(j)) {
            // 境目の上の点は残す（値の丸めの分だけ緩める）
            let slack = 1e-9 * (1.0 + g_size(g, dom));
            let mut value = crate::system::values_of(g);
            crate::system::clip_segments(&mut m.positions, &mut |p| value(p).into_iter().map(|v| v - slack).collect(), 40);
        }
        m
    };
    let mut parts = Vec::new();
    for (i, g) in cuts.iter().enumerate() {
        let found = valley_points(g, dom, n.clamp(8, 48));
        if !found.is_empty() {
            parts.push(clip(link(&found, h.max(crate::system::cell(dom, n.clamp(8, 48))), dom), &[i]));
        }
    }
    if parts.iter().all(|m| m.positions.is_empty()) && cuts.len() <= 6 {
        let surfaces: Vec<Mesh> = (0..cuts.len()).map(surface).collect();
        for i in 0..cuts.len() {
            for j in i + 1..cuts.len() {
                let found = crate::system::touching_points(&cuts[i], &cuts[j], &surfaces[i], dom, n);
                if !found.is_empty() {
                    parts.push(clip(link(&found, h, dom), &[i, j]));
                }
            }
        }
    }
    parts.retain(|m| !m.positions.is_empty());
    crate::mesh::merge(parts, true)
}

/// 格子の数マスしかない短い交わりの線（半径 0.1 の円が 6 角形になる）を、線分の真ん中を 2 つの面へ寄せて 3 回分け、なめらかにする
pub(crate) fn smooth_short(f1: &Program, f2: &Program, positions: &mut Vec<f32>, h: f64) {
    let length = crate::system::curve_length(positions);
    if !(length > 0.0 && length < 16.0 * h) {
        return;
    }
    for _ in 0..3 {
        let ends: Vec<(P3, P3)> = crate::system::segments(positions).iter().map(|s| (crate::origin::abs3(&s[..3]), crate::origin::abs3(&s[3..6]))).collect();
        let mids: Vec<P3> = ends.iter().map(|(a, b)| [0, 1, 2].map(|c| 0.5 * (a[c] + b[c]))).collect();
        let moved = crate::system::newton_onto(&[f1, f2], &mids, h);
        let mut out = Vec::with_capacity(2 * positions.len());
        for (((a, b), mid), to) in ends.into_iter().zip(mids).zip(moved) {
            let seg = |p: P3, q: P3| [crate::origin::p32(p), crate::origin::p32(q), [f32::NAN; 3]].concat();
            // 別の線へ飛んだ点は使わない
            let near = |m: &P3| 4.0 * dot(sub(*m, mid), sub(*m, mid)) < dot(sub(a, b), sub(a, b));
            match to.filter(near) {
                Some(m) => out.extend([seg(a, m), seg(m, b)].concat()),
                None => out.extend(seg(a, b)),
            }
        }
        *positions = out;
    }
}

/// 箱の中の 9³ 点での |G| の最大
fn g_size(g: &Program, dom: Domain) -> f64 {
    let k = 9;
    let pts: Vec<P3> = (0..k * k * k).map(|i| [i % k, i / k % k, i / (k * k)]).map(|i| [0, 1, 2].map(|c| dom.lo[c] + (dom.hi[c] - dom.lo[c]) * (i[c] as f64 + 0.5) / k as f64)).collect();
    values_at(g, &cols_of(&pts)).into_iter().filter(|v| v.is_finite()).fold(0.0, |m, v| m.max(v.abs()))
}

/// どこでも G ≥ 0 の式の、G = 0 になる所の点（互いに 0.25 マスより離れたもの）。G < 0 の格子点が 1 つでもあれば、体積があるので空
fn valley_points(g: &Program, dom: Domain, n: usize) -> Vec<P3> {
    let m = n + 1;
    let step = [0, 1, 2].map(|a| (dom.hi[a] - dom.lo[a]) / n as f64);
    let at = |i: usize, j: usize, k: usize| [dom.lo[0] + step[0] * i as f64, dom.lo[1] + step[1] * j as f64, dom.lo[2] + step[2] * k as f64];
    let mut cols: [Vec<f64>; 3] = Default::default();
    for q in 0..m * m * m {
        let p = at(q % m, q / m % m, q / (m * m));
        (0..3).for_each(|c| cols[c].push(p[c]));
    }
    let v = values_at(g, &cols);
    if v.iter().any(|v| *v < 0.0) {
        return Vec::new();
    }
    let scale = v.iter().filter(|v| v.is_finite()).fold(0.0f64, |s, v| s.max(*v));
    if scale == 0.0 {
        return Vec::new();
    }
    // 谷の格子点: 3 つの向きのどれかで、両隣より小さい（端の格子点は、内側の隣より小さい）
    let stride = [1, m, m * m];
    let mut cur: Vec<P3> = Vec::new();
    for q in 0..m * m * m {
        let idx = [q % m, q / m % m, q / (m * m)];
        let low = (0..3)
            .filter(|&a| {
                let below = idx[a] == 0 || v[q] <= v[q - stride[a]];
                let above = idx[a] == n || v[q] <= v[q + stride[a]];
                let strict = idx[a] > 0 && v[q] < v[q - stride[a]] || idx[a] < n && v[q] < v[q + stride[a]];
                below && above && strict
            })
            .count();
        if v[q].is_finite() && low >= 2 && v[q] <= 0.25 * scale {
            cur.push([cols[0][q], cols[1][q], cols[2][q]]);
        }
    }
    let h = crate::system::cell(dom, n);
    let start = cur.clone();
    for round in 0..40 {
        // 2 重の零点の近くでは、差分の幅を残りの距離に合わせて縮める
        let d = h * 0.5f64.powi(round / 2 + 3).max(1e-7);
        let grads = crate::system::gradients(g, &cur, d);
        let vals = values_at(g, &cols_of(&cur));
        let mut steps: Vec<(usize, [P3; 2])> = Vec::new();
        for (k, p) in cur.iter().enumerate() {
            let len2 = dot(grads[k], grads[k]);
            if !(vals[k] > 0.0 && len2 > 0.0 && len2.is_finite()) {
                continue;
            }
            steps.push((k, [1.0, 2.0].map(|times| {
                let s = grads[k].map(|c| c * times * vals[k] / len2);
                let len = dot(s, s).sqrt();
                sub(*p, if len > h { s.map(|c| c * h / len) } else { s })
            })));
        }
        // |x| + |y| のような 1 重の零点は 1 倍、2 乗の和は 2 倍が正しい歩幅。値の小さくなるほうへ
        let tried: Vec<P3> = steps.iter().flat_map(|s| s.1).collect();
        for ((k, to), v) in steps.into_iter().zip(values_at(g, &cols_of(&tried)).chunks_exact(2)) {
            let best = if v[0] < v[1] { 0 } else { 1 };
            if v[best] < vals[k] {
                cur[k] = to[best];
            }
        }
    }
    let vals = values_at(g, &cols_of(&cur));
    let rad = 1e-5 * h;
    let mut out: Vec<P3> = Vec::new();
    let mut near = Buckets::new(0.25 * h);
    for (k, p) in cur.into_iter().enumerate() {
        let moved = sub(p, start[k]);
        if !(vals[k] <= 1e-11 * scale) || dot(moved, moved) > 9.0 * h * h || (0..3).any(|c| p[c] < dom.lo[c] - 1e-9 * h || p[c] > dom.hi[c] + 1e-9 * h) {
            continue;
        }
        let boxes = p.map(|c| Interval::new(c - rad, c + rad));
        let may = match g.eval_interval(&boxes) {
            Range::Known(i) => i.lo <= 0.0,
            Range::Unknown => true,
        };
        if may && !near.around(p).any(|q| dot(sub(out[q], p), sub(out[q], p)) < 0.0625 * h * h) {
            near.add(p, out.len());
            out.push(p);
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    const DOM: Domain = Domain { lo: [-3.0; 3], hi: [3.0; 3] };

    fn thin(rows: &[&str]) -> (f64, Vec<[f32; 3]>) {
        let cuts: Vec<Program> = rows.iter().map(|r| Program::compile(&crate::parser::parse(r).unwrap(), &["x", "y", "z"]).unwrap()).collect();
        let m = thin_region_lines(&cuts, DOM, 60, &|i| crate::mesh::implicit_solid(&cuts[i], DOM, 60, &[], 0));
        let dots = m.positions.chunks_exact(9).filter(|s| s[..3] == s[3..6]).map(|s| [s[0], s[1], s[2]]).collect();
        (crate::system::curve_length(&m.positions), dots)
    }

    #[test]
    fn collapsed_regions_are_lines_and_points() {
        let near = |a: f64, b: f64| assert!((a - b).abs() < 0.01 * b.max(1.0), "長さ {a}、正しくは {b}");
        near(thin(&["x^2+y^2", "z-1", "-1-z"]).0, 2.0);
        near(thin(&["(x-1)^2+(y+2)^2"]).0, 6.0);
        near(thin(&["x^2+y^2-2x+1"]).0, 6.0);
        near(thin(&["(x-y)^2+(z-1/3)^2"]).0, 6.0 * 2f64.sqrt());
        near(thin(&["(x^2+y^2-4)^2+z^2"]).0, 4.0 * std::f64::consts::PI);
        near(thin(&["abs(x)+abs(y)"]).0, 6.0);
        // 2 本が接する
        near(thin(&["x^2+y^2-1", "1-x"]).0, 6.0);
        let (l, dots) = thin(&["x^2+y^2+z^2-4", "(x-3)^2+y^2+z^2-1"]);
        assert_eq!((l, dots.len()), (0.0, 1));
        assert!((dots[0][0] - 2.0).abs() < 1e-3);
    }

    #[test]
    fn nothing_when_apart_or_solid() {
        for rows in [&["x^2+y^2+0.0001"][..], &["x^2+y^2-0.0001"], &["x^2+y^2", "4-z"], &["x^2+y^2+z^2-4", "(x-3.01)^2+y^2+z^2-1"]] {
            assert_eq!(thin(rows), (0.0, Vec::new()), "{rows:?}");
        }
    }
}
