//! 点 $p$ に戻る元の点（$F(q)=p$）と、その重なり方。
//!
//! - **異なる点の数**は、戻る点そのものの数
//! - **重複度**は、いくつの点が 1 つに重なったと数えるか。折り目 $u^2$ で 2、ひだの角 $y^3-xy$ で 3、$z^3$ の $0$ で 3。
//!   $DF$ の階数が 1 の点では、片方の成分が 0 の曲線に沿って、もう片方の成分が 0 になる位数。階数が 0 の点では、
//!   正則（か、共役が正則）なら零点の位数、それ以外は 2 つの成分の初めの項の次数の積（初めの項に共通の零点が無いときだけ）
//! - **向きを付けた数**は、点を小さく 1 周したときに、写した先が $p$ を回る回数（局所の写像度）
//!
//! 決められないとき（戻る点が線になって並ぶ・位数が読み取れない）は、数を言わない。

use super::sheet::Sheet;
use super::{distance, P};
use crate::views::image_pane::{Bend, PlaneMap};

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Root {
    pub at: P,
    pub bend: Bend,
    /// $DF$ がつぶれる点（臨界点）か
    pub critical: bool,
    /// 重複度と、向きを付けた数
    pub multiplicity: Option<u32>,
    pub degree: Option<i32>,
    /// 領域の縁の上（近く）か
    pub edge: bool,
}

#[derive(Debug, Clone, PartialEq)]
pub enum Back {
    /// 戻る点の全部（無ければ空）
    Points(Vec<Root>),
    /// 線か面になって並ぶ
    Many,
    /// 数値では決められない
    Unknown,
}

/// 領域の縁の上と見る幅（領域の大きさとの比）
const RIM: f64 = 3e-4;
/// 小さく 1 周する円の半径（同じく）
const AROUND: f64 = 0.04;
/// 円の点の数
const TURN: usize = 720;

fn minus(a: P, b: P) -> P {
    [a[0] - b[0], a[1] - b[1]]
}

fn cross(a: P, b: P) -> f64 {
    a[0] * b[1] - a[1] * b[0]
}

fn dot(a: P, b: P) -> f64 {
    a[0] * b[0] + a[1] * b[1]
}

/// 2×2 の特異値の大きいほうと、その左・右の向き
fn main_axis(b: &Bend) -> (f64, P, P) {
    let [[p, q], [r, s]] = b.0;
    // MᵀM の、大きいほうの固有値の向き
    let angle = 0.5 * (2.0 * (p * q + r * s)).atan2(p * p + r * r - q * q - s * s);
    let right = [angle.cos(), angle.sin()];
    let to = b.apply(right);
    let size = to[0].hypot(to[1]);
    (size, if size > 0.0 { [to[0] / size, to[1] / size] } else { [1.0, 0.0] }, right)
}

/// 点が三角形の並びの中か（`slack` だけ外まで）と、入っている三角形
fn inside(sheet: &Sheet, q: P, slack: f64) -> bool {
    sheet.cells.iter().any(|c| {
        let t = c.map(|k| sheet.from[k as usize]);
        let near = |j: usize| t.iter().any(|p| p[j] <= q[j] + slack) && t.iter().any(|p| p[j] >= q[j] - slack);
        if !(near(0) && near(1)) {
            return false;
        }
        let turn = cross(minus(t[1], t[0]), minus(t[2], t[0])).signum();
        (0..3).all(|k| {
            let d = minus(t[(k + 1) % 3], t[k]);
            turn * cross(d, minus(q, t[k])) >= -slack * d[0].hypot(d[1])
        })
    })
}

/// `p` に戻る点の全部を探す。`rim` は領域の縁の線
pub fn back(map: &PlaneMap, sheet: &Sheet, rim: &[Vec<P>], p: P) -> Back {
    if !(sheet.reach > 0.0) {
        return Back::Many;
    }
    let slope = sheet.reach / sheet.size;
    // 写した先が p のまわりに来る三角形から始める
    let mut start: Vec<P> = Vec::new();
    for c in &sheet.cells {
        let to = c.map(|k| sheet.to[k as usize]);
        let near = |j: usize| {
            let (a, b) = (to[0][j].min(to[1][j]).min(to[2][j]), to[0][j].max(to[1][j]).max(to[2][j]));
            let more = 0.5 * (b - a) + 1e-9 * sheet.reach;
            a - more <= p[j] && p[j] <= b + more
        };
        if to.iter().all(|t| t[0].is_finite() && t[1].is_finite()) && near(0) && near(1) {
            let f = c.map(|k| sheet.from[k as usize]);
            start.push([0, 1].map(|j| (f[0][j] + f[1][j] + f[2][j]) / 3.0));
        }
    }
    // ニュートン法。DF がつぶれかけた点でも進むよう、小さい特異値を少し持ち上げる
    let mut at = start;
    let step = 0.05 * sheet.size;
    for _ in 0..90 {
        let (to, bend) = (map.at(&at), map.bend(&at));
        for (q, (f, b)) in at.iter_mut().zip(to.iter().zip(&bend)) {
            let d = minus(p, *f);
            let [[a, c], [e, g]] = b.0;
            let (r0, r1) = (a * d[0] + e * d[1], c * d[0] + g * d[1]);
            let lift = 1e-28 * slope * slope;
            let (m00, m01, m11) = (a * a + e * e + lift, a * c + e * g, c * c + g * g + lift);
            // 行列式は det² をそのまま使う（m00 m11 − m01² は桁が落ちる）
            let det = b.det().powi(2) + lift * (a * a + c * c + e * e + g * g) + lift * lift;
            let mut s = [(m11 * r0 - m01 * r1) / det, (m00 * r1 - m01 * r0) / det];
            let n = s[0].hypot(s[1]);
            if !n.is_finite() {
                continue;
            }
            if n > step {
                s = s.map(|v| v * step / n);
            }
            *q = [q[0] + s[0], q[1] + s[1]];
        }
    }
    let to = map.at(&at);
    let bend = map.bend(&at);
    let mut found: Vec<(P, Bend, bool)> = Vec::new();
    for ((q, f), b) in at.iter().zip(&to).zip(&bend) {
        if !(distance(*f, p) <= 1e-9 * sheet.reach) || !b.finite() {
            continue;
        }
        let flat = b.axes()[1] <= 2e-4 * slope;
        // つぶれる点では、同じ点へ少しずつ違う所まで来る
        let same = |o: &(P, Bend, bool)| distance(o.0, *q) <= if flat && o.2 { 0.02 } else { 1e-7 } * sheet.size;
        match found.iter().position(same) {
            // つぶれ方の大きいほうが、本当の点に近い
            Some(k) if b.axes()[1] < found[k].1.axes()[1] => found[k] = (*q, *b, flat),
            Some(_) => {}
            None => found.push((*q, *b, flat)),
        }
    }
    let far = |q: P| rim.iter().flat_map(|r| r.windows(2)).map(|w| crate::views::image_pane::to_segment(q, w[0], w[1])).fold(f64::INFINITY, f64::min);
    let mut out: Vec<Root> = Vec::new();
    for (q, b, flat) in found {
        let edge = far(q) <= RIM * sheet.size;
        if edge || inside(sheet, q, 1e-9 * sheet.size) {
            out.push(Root { at: q, bend: b, critical: flat, multiplicity: Some(1), degree: Some(if b.det() < 0.0 { -1 } else { 1 }), edge });
        }
    }
    let places: Vec<P> = out.iter().map(|r| r.at).collect();
    for (k, r) in out.iter_mut().enumerate().filter(|(_, r)| r.critical) {
        let other = places.iter().enumerate().filter(|(j, _)| *j != k).map(|(_, o)| distance(*o, r.at)).fold(f64::INFINITY, f64::min);
        let h = (AROUND * sheet.size).min(other / 3.0);
        match local(map, r, p, h, sheet) {
            Local::Many => return Back::Many,
            Local::Counts(m, d) => (r.multiplicity, r.degree) = (m, d),
        }
    }
    // 縁の上の点には、丸ごとの 1 周が無い
    out.iter_mut().filter(|r| r.edge).for_each(|r| r.degree = None);
    out.sort_by(|a, b| a.at[0].total_cmp(&b.at[0]).then(a.at[1].total_cmp(&b.at[1])));
    // 近すぎる臨界点は、1 つの点か 2 つの点かが分からない
    if out.iter().any(|r| r.critical && r.multiplicity.is_none() && r.degree.is_none() && !r.edge) {
        return Back::Unknown;
    }
    Back::Points(out)
}

enum Local {
    Many,
    Counts(Option<u32>, Option<i32>),
}

/// 臨界点 1 つのまわりを、半径 h の円で調べる
fn local(map: &PlaneMap, r: &Root, p: P, h: f64, sheet: &Sheet) -> Local {
    let around = |h: f64| -> Vec<P> {
        let ring: Vec<P> = (0..TURN).map(|k| (std::f64::consts::TAU * (k as f64 + 0.5) / TURN as f64).sin_cos()).map(|(s, c)| [r.at[0] + h * c, r.at[1] + h * s]).collect();
        map.at(&ring).into_iter().map(|q| minus(q, p)).collect()
    };
    let ring = around(h);
    let sizes: Vec<f64> = ring.iter().map(|v| v[0].hypot(v[1])).collect();
    if sizes.iter().any(|v| !v.is_finite()) {
        return Local::Counts(None, None);
    }
    let top = sizes.iter().copied().fold(0.0, f64::max);
    if top <= 1e-12 * sheet.reach {
        return Local::Many;
    }
    // 円の上で p に戻る点があれば、戻る点は点ではなく線（半径を変えても続く）
    let hits = |h: f64| -> bool {
        let mut low = f64::INFINITY;
        let (_, _, dir) = main_axis(&r.bend);
        let flat = [-dir[1], dir[0]];
        let from = flat[1].atan2(flat[0]);
        for base in [from, from + std::f64::consts::PI] {
            // つぶれる向きのまわりを、だんだん狭く
            let (mut mid, mut wide) = (base, 0.8);
            for _ in 0..40 {
                let list: Vec<f64> = (0..=16).map(|k| mid + wide * (k as f64 / 8.0 - 1.0)).collect();
                let at: Vec<P> = list.iter().map(|a| [r.at[0] + h * a.cos(), r.at[1] + h * a.sin()]).collect();
                let v: Vec<f64> = map.at(&at).iter().map(|q| distance(*q, p)).collect();
                let k = (0..v.len()).filter(|&k| v[k].is_finite()).min_by(|&a, &b| v[a].total_cmp(&v[b]));
                let Some(k) = k else { return false };
                low = low.min(v[k]);
                (mid, wide) = (list[k], wide * 0.3);
            }
        }
        low <= 1e-11 * sheet.reach
    };
    if hits(h) && hits(0.61 * h) {
        return Local::Many;
    }
    let turned: f64 = (0..TURN).map(|k| (ring[k], ring[(k + 1) % TURN])).map(|(a, b)| cross(a, b).atan2(dot(a, b))).sum::<f64>() / std::f64::consts::TAU;
    let steady = (0..TURN).all(|k| cross(ring[k], ring[(k + 1) % TURN]).atan2(dot(ring[k], ring[(k + 1) % TURN])).abs() < 2.5);
    let degree = (steady && (turned - turned.round()).abs() < 1e-6).then(|| turned.round() as i32);
    let slope = sheet.reach / sheet.size;
    let multiplicity = if r.bend.axes()[0] > 1e-3 * slope { along(map, r, p, h) } else { bottom(map, r, h, &around, degree) };
    Local::Counts(multiplicity, degree)
}

/// 位数: 半分の近さで値が $2^{-m}$ 倍になる整数 m
fn order(big: f64, small: f64) -> Option<u32> {
    let m = (big / small).log2();
    let n = m.round();
    (m.is_finite() && n >= 1.0 && (m - n).abs() < 0.12).then_some(n as u32)
}

/// 階数 1 の点の重複度
fn along(map: &PlaneMap, r: &Root, p: P, h: f64) -> Option<u32> {
    let (_, left, right) = main_axis(&r.bend);
    let (flat, other) = ([-right[1], right[0]], [-left[1], left[0]]);
    // つぶれる向きに s だけ進み、大きいほうの成分が 0 になる所まで横へずらす
    let value = |s: f64| -> Option<f64> {
        let mut t = 0.0;
        let place = |t: f64| [0, 1].map(|j| r.at[j] + s * flat[j] + t * right[j]);
        for _ in 0..30 {
            let q = place(t);
            let gap = dot(minus(map.at(&[q])[0], p), left);
            let turn = dot(map.bend(&[q])[0].apply(right), left);
            t -= gap / turn;
            if !(t.is_finite() && t.abs() < 4.0 * h) {
                return None;
            }
        }
        Some(dot(minus(map.at(&[place(t)])[0], p), other))
    };
    // 点の場所のずれは、両側の平均と、いくつかの半径でならす
    let one = |h: f64| -> Option<u32> {
        let size = |h: f64| Some(value(h)?.abs() + value(-h)?.abs());
        order(size(h)?, size(h / 2.0)?)
    };
    let list = [one(h)?, one(h / 2.0)?];
    (list[0] == list[1]).then_some(list[0]).or_else(|| one(h / 4.0).filter(|m| *m == list[1]))
}

/// 階数 0 の点の重複度
fn bottom(map: &PlaneMap, r: &Root, h: f64, around: &dyn Fn(f64) -> Vec<P>, degree: Option<i32>) -> Option<u32> {
    // 正則（か、共役が正則）なら、零点の位数 = 回った回数
    let at: Vec<P> = (0..24).map(|k| (std::f64::consts::TAU * k as f64 / 24.0).sin_cos()).map(|(s, c)| [r.at[0] + h * c, r.at[1] + h * s]).collect();
    let parts: Vec<(f64, f64)> = map.bend(&at).iter().map(|b| super::wirtinger(b)).map(|(z, bar)| (z[0].hypot(z[1]), bar[0].hypot(bar[1]))).collect();
    if parts.iter().all(|(z, bar)| *bar <= 1e-9 * z) || parts.iter().all(|(z, bar)| *z <= 1e-9 * bar) {
        return degree.map(i32::unsigned_abs).filter(|m| *m > 0);
    }
    let (big, small) = (around(h / 2.0), around(h / 4.0));
    let top = |list: &[P], j: usize| list.iter().map(|v| v[j].abs()).fold(0.0, f64::max);
    let m = [order(top(&big, 0), top(&small, 0))?, order(top(&big, 1), top(&small, 1))?];
    // 初めの項に共通の零点（向き）があれば、積にはならない
    let far = around(h / 16.0);
    let tops = [top(&far, 0), top(&far, 1)];
    let apart = far.iter().map(|v| (v[0].abs() / tops[0]).max(v[1].abs() / tops[1])).fold(f64::INFINITY, f64::min);
    (apart > 0.05).then_some(m[0] * m[1])
}
