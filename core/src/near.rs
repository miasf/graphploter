//! 表示範囲に比べて小さすぎて見えない図形と、表示範囲から遠い図形の、場所と大きさ（「図に合わせて拡大」のボタンに渡す）。
//!
//! 半径 $10^{-5}$ の球は計算では描けているが、幅 20 の表示範囲では 1 画素に満たない。何も言わないと、空なのか小さいのか分からない。
//! 中心は、式 $F$ の値がいちばん深い所（$\nabla F=0$）をニュートン法で探す。2 次式なら 1 回で着くので、$10^9$ 離れた球にも届く。
//! そこから 26 の向きへ、符号の変わる所を探して大きさを測る。どれかの向きで符号が変わらなければ、限りの無い図形なので何も言わない。

use crate::equation::Plot;
use crate::eval::Program;
use crate::mesh::Domain;
use crate::polytope;

type P = [f64; 3];

/// 図形の全体がこの割合（表示範囲の 1 辺との比）より小さければ、見えないとみなす（1,000 画素の画面で 3 画素ほど）
const TOO_SMALL: f64 = 3e-3;

/// 図形の場所と大きさ
#[derive(Debug, Clone, PartialEq)]
pub struct Near {
    pub center: P,
    /// 中心から端までの長さ
    pub half: f64,
    /// 表示範囲の外にある（偽なら、中にあるが小さい）
    pub far: bool,
}

/// 式（全部 ≤ 0 の所が中）。等式は、中と外の境
struct Inside<'a> {
    progs: Vec<&'a Program>,
    /// 等式 F = 0 で、F > 0 の側が中なら −1
    sign: f64,
}

impl Inside<'_> {
    fn values(&self, pts: &[P]) -> Vec<f64> {
        let cols: [Vec<f64>; 3] = std::array::from_fn(|c| pts.iter().map(|p| p[c]).collect());
        let mut out = vec![f64::NEG_INFINITY; pts.len()];
        let mut vals = vec![num_complex::Complex64::new(0.0, 0.0); pts.len()];
        for p in &self.progs {
            p.eval_batch(&[&cols[0], &cols[1], &cols[2]], &mut vals);
            for (o, v) in out.iter_mut().zip(&vals) {
                let v = self.sign * crate::eval::as_real(*v);
                *o = if v.is_nan() || o.is_nan() { f64::NAN } else { o.max(v) };
            }
        }
        out
    }

    /// $\nabla F=0$ の点。差分の幅は、着く所までの長さ `reach` から始めて、動いた長さに合わせて縮める
    fn center(&self, start: P, reach: f64) -> Option<P> {
        let mut c = start;
        let mut h = 0.1 * reach;
        for _ in 0..60 {
            let mut pts = vec![c];
            let at = |c: P, d: &[(usize, f64)]| {
                let mut p = c;
                d.iter().for_each(|&(k, s)| p[k] += s * h);
                p
            };
            for k in 0..3 {
                pts.extend([at(c, &[(k, 1.0)]), at(c, &[(k, -1.0)])]);
            }
            for (a, b) in [(0, 1), (0, 2), (1, 2)] {
                pts.extend([at(c, &[(a, 1.0), (b, 1.0)]), at(c, &[(a, -1.0), (b, -1.0)]), at(c, &[(a, 1.0), (b, -1.0)]), at(c, &[(a, -1.0), (b, 1.0)])]);
            }
            let v = self.values(&pts);
            if v.iter().any(|x| !x.is_finite()) {
                return None;
            }
            // 幅 h を単位にした勾配と 2 階の差分
            let g: P = std::array::from_fn(|k| 0.5 * (v[1 + 2 * k] - v[2 + 2 * k]));
            let mut m = [[0.0; 3]; 3];
            for k in 0..3 {
                m[k][k] = v[1 + 2 * k] + v[2 + 2 * k] - 2.0 * v[0];
            }
            for (i, (a, b)) in [(0, 1), (0, 2), (1, 2)].into_iter().enumerate() {
                m[a][b] = 0.25 * (v[7 + 4 * i] + v[8 + 4 * i] - v[9 + 4 * i] - v[10 + 4 * i]);
                m[b][a] = m[a][b];
            }
            let step = solve(m, g)?;
            let len = step.iter().map(|s| s * s).sum::<f64>().sqrt();
            // 遠くへ跳びすぎない（2 次式でない式）
            let cap = (100.0 / len.max(1e-300)).min(1.0);
            c = std::array::from_fn(|k| c[k] - cap * step[k] * h);
            if !c.iter().all(|x| x.is_finite() && x.abs() < 1e15) {
                return None;
            }
            let ulp = 8.0 * f64::EPSILON * c.iter().fold(0.0f64, |m, x| m.max(x.abs()));
            let moved = len * h;
            if moved <= ulp.max(1e-15 * reach) || h <= ulp {
                return Some(c);
            }
            // 動いた長さより細かく。丸めが目立つほどは小さくしない
            h = (0.5 * moved).clamp(1e-3 * h, h).max(ulp);
        }
        Some(c)
    }

    /// 中心からの大きさ（26 の向きのうち、いちばん遠い端まで）。限りが無ければ None
    fn half(&self, c: P, limit: f64) -> Option<f64> {
        let mut most = 0.0f64;
        for k in 0..27usize {
            let d: P = [k % 3, k / 3 % 3, k / 9].map(|v| v as f64 - 1.0);
            let len = d.iter().map(|v| v * v).sum::<f64>().sqrt();
            if len == 0.0 {
                continue;
            }
            let at = |t: f64| -> P { std::array::from_fn(|i| c[i] + t * d[i] / len) };
            let small = 1e-14 * limit.min(1.0).max(1e-3 * c.iter().fold(0.0f64, |m, x| m.max(x.abs())));
            let ts: Vec<f64> = (0..).map(|j| small * 2f64.powi(j)).take_while(|t| *t <= limit).collect();
            let v = self.values(&ts.iter().map(|&t| at(t)).collect::<Vec<_>>());
            let k = v.iter().position(|v| !(*v <= 0.0))?;
            if !v[k].is_finite() {
                return None;
            }
            let (mut a, mut b) = (if k == 0 { 0.0 } else { ts[k - 1] }, ts[k]);
            for _ in 0..40 {
                let m = 0.5 * (a + b);
                if self.values(&[at(m)])[0] <= 0.0 { a = m } else { b = m }
            }
            most = most.max(b);
        }
        Some(most)
    }
}

/// 3 元の連立 1 次方程式。行列が特異に近ければ None（円柱のように、限りの無い向きがある）
fn solve(m: [[f64; 3]; 3], b: P) -> Option<P> {
    let mut a: [[f64; 4]; 3] = std::array::from_fn(|r| [m[r][0], m[r][1], m[r][2], b[r]]);
    let big = m.iter().flatten().fold(0.0f64, |s, v| s.max(v.abs()));
    for k in 0..3 {
        let p = (k..3).max_by(|&i, &j| a[i][k].abs().total_cmp(&a[j][k].abs()))?;
        a.swap(k, p);
        if !(a[k][k].abs() > 1e-9 * big) {
            return None;
        }
        for r in 0..3 {
            if r != k {
                let f = a[r][k] / a[k][k];
                (k..4).for_each(|c| a[r][c] -= f * a[k][c]);
            }
        }
    }
    Some(std::array::from_fn(|k| a[k][3] / a[k][k]))
}

/// 点の並びの真ん中と、箱の対角線の半分
pub(crate) fn ball_of(pts: impl Iterator<Item = P>) -> Option<(P, f64)> {
    let (mut lo, mut hi) = ([f64::INFINITY; 3], [f64::NEG_INFINITY; 3]);
    for p in pts.filter(|p| p.iter().all(|v| v.is_finite())) {
        for c in 0..3 {
            lo[c] = lo[c].min(p[c]);
            hi[c] = hi[c].max(p[c]);
        }
    }
    (lo[0] <= hi[0]).then(|| {
        let half = 0.5 * (0..3).map(|c| (hi[c] - lo[c]).powi(2)).sum::<f64>().sqrt();
        ([0, 1, 2].map(|c| 0.5 * (lo[c] + hi[c])), half)
    })
}

/// 1 次の不等式だけの領域の場所と大きさ
fn flat_faced(halves: &[polytope::Half], dom: Domain) -> Option<(P, f64)> {
    let around = |c: P, h: f64| Domain { lo: c.map(|v| v - h), hi: c.map(|v| v + h) };
    let (c, half) = ball_of([dom.lo, dom.hi].into_iter())?;
    for k in [0, 3, 6, 9] {
        let mut wide = around(c, half * 10f64.powi(k));
        let mut found = None;
        // 広い箱で場所を見つけてから、その大きさの箱で測り直す
        for _ in 0..4 {
            let Some((c, h)) = ball_of(polytope::solve(halves, wide).points().into_iter()).filter(|b| b.1 > 0.0) else { break };
            if (0..3).any(|a| c[a] + h >= wide.hi[a] || c[a] - h <= wide.lo[a]) {
                return None;
            }
            found = Some((c, h));
            wide = around(c, 2.0 * h);
        }
        if found.is_some() {
            return found;
        }
    }
    None
}

/// 図形の場所と大きさ。ふつうに見えている図形・限りの無い図形・場所が決められない図形では None。
/// `drawn` は描いた頂点（基準点を足した座標）
pub(crate) fn look(plot: &Plot, drawn: impl Iterator<Item = P>, dom: Domain) -> Option<Near> {
    let side = (0..3).map(|c| dom.hi[c] - dom.lo[c]).fold(0.0, f64::max);
    let seen = ball_of(drawn);
    if seen.is_some_and(|s| 2.0 * s.1 > TOO_SMALL * side) {
        return None;
    }
    let (eqs, cuts): (Vec<&Program>, &[Program]) = match plot {
        Plot::Implicit { prog, .. } => (vec![prog], &[]),
        Plot::System { eqs, cuts, .. } => (eqs.iter().collect(), cuts),
        _ => return None,
    };
    if eqs.iter().copied().chain(cuts).any(|p| p.vars().len() != 3) {
        return None;
    }
    let mid = [0, 1, 2].map(|c| 0.5 * (dom.lo[c] + dom.hi[c]));
    let place = || -> Option<(P, f64)> {
        if eqs.is_empty() {
            if let Some(halves) = polytope::half_spaces(cuts, &[]) {
                return flat_faced(&halves, dom);
            }
        }
        // 等式と不等式が混ざる行・等式が 2 本以上の行は、描いた線から測る
        if eqs.len() + cuts.len() != 1 {
            return None;
        }
        let mut f = Inside { progs: eqs.iter().copied().chain(cuts).collect(), sign: 1.0 };
        let start = seen.map_or(mid, |s| s.0);
        for k in 0..=12 {
            let reach = side * 10f64.powi(k);
            f.sign = 1.0;
            let Some(c) = f.center(start, reach) else { continue };
            let away = mid.iter().zip(&c).map(|(a, b)| (a - b).powi(2)).sum::<f64>().sqrt();
            let v = f.values(&[c])[0];
            if v > 0.0 && !eqs.is_empty() {
                f.sign = -1.0;
            }
            if v == 0.0 || (v > 0.0 && eqs.is_empty()) {
                continue;
            }
            if let Some(h) = f.half(c, 100.0 * (side + away)) {
                return Some((c, h));
            }
        }
        None
    };
    // 描いた頂点から測るのは、頂点の桁（f32）が足りて、表示範囲の端で切れていないときだけ
    let whole = |c: P, h: f64| h > 1e-5 * c.iter().fold(0.0f64, |m, v| m.max(v.abs())) && (0..3).all(|k| c[k] - h > dom.lo[k] + 1e-4 * side && c[k] + h < dom.hi[k] - 1e-4 * side);
    let (center, half) = place().or(seen.filter(|s| whole(s.0, s.1)))?;
    if !(half > 0.0 && half.is_finite()) {
        return None;
    }
    let far = (0..3).any(|c| center[c] - half > dom.hi[c] || center[c] + half < dom.lo[c]);
    (far || 2.0 * half <= TOO_SMALL * side).then_some(Near { center, half, far })
}

/// 条件が 1 つの行の、表示範囲の真ん中から探した $\nabla F=0$ の点。まわりで条件が成り立たない（等式なら、まわりで符号が同じ）ときだけ。
/// 1 点に縮んだ図形は、値の丸めが外側へ外れると、面も [`look`] の大きさも出ない
pub(crate) fn still(eqs: &[&Program], cuts: &[&Program], dom: Domain) -> Option<P> {
    let ([f], equal) = (if eqs.is_empty() { cuts } else { eqs }, !eqs.is_empty()) else { return None };
    if eqs.len() + cuts.len() != 1 {
        return None;
    }
    let side = (0..3).map(|c| dom.hi[c] - dom.lo[c]).fold(0.0, f64::max);
    let f = Inside { progs: vec![f], sign: 1.0 };
    let c = f.center([0, 1, 2].map(|k| 0.5 * (dom.lo[k] + dom.hi[k])), side)?;
    let around: Vec<P> = (0..27usize).filter(|k| *k != 13).map(|k| std::array::from_fn(|a| c[a] + 1e-3 * side * ([k % 3, k / 3 % 3, k / 9][a] as f64 - 1.0))).collect();
    let v = f.values(&around);
    ((0..3).all(|a| dom.lo[a] <= c[a] && c[a] <= dom.hi[a]) && (v.iter().all(|y| *y > 0.0) || equal && v.iter().all(|y| *y < 0.0))).then_some(c)
}

/// 有効 2 桁の大きさ（`2×10⁻⁵`・`0.013`・`2`）
fn size_text(v: f64) -> String {
    let e = v.abs().log10().floor();
    if !(-3.0..5.0).contains(&e) {
        let m = (v / 10f64.powf(e) * 10.0).round() / 10.0;
        let (m, e) = if m >= 10.0 { (m / 10.0, e + 1.0) } else { (m, e) };
        let up: String = format!("{e}").chars().map(|c| match c {
            '-' => '⁻',
            '1' => '¹',
            '2' => '²',
            '3' => '³',
            c => char::from_u32('⁰' as u32 + c as u32 - '0' as u32).unwrap_or(c),
        }).collect();
        return format!("{m}×10{up}");
    }
    let unit = 10f64.powf(1.0 - e);
    crate::critical::num_text((v * unit).round() / unit)
}

impl Near {
    /// 寄る先の表示範囲 [x, y, z, 半分の幅]。目盛りと範囲の欄が読める数になるように、幅を有効 2 桁、中心をその 1/1000 に丸める
    pub fn view(&self) -> [f64; 4] {
        let round = |v: f64, digits: f64| format!("{v:.*}", digits.clamp(0.0, 30.0) as usize).parse().unwrap_or(v);
        let h = 1.4 * self.half;
        let e = -h.log10().floor();
        let [x, y, z] = self.center.map(|v| round(v, e + 3.0) + 0.0);
        [x, y, z, if e < -1.0 { h } else { round(h, e + 1.0) }]
    }

    /// 式の下に出す文。座標は、今の表示範囲の幅 `side` の 1/10,000 まで
    pub fn text(&self, side: f64) -> String {
        let digits = (4.0 - side.log10().round()).clamp(0.0, 12.0) as usize;
        let at = self.center.map(|v| {
            let s = format!("{v:.digits$}");
            let s = if s.contains('.') { s.trim_end_matches('0').trim_end_matches('.') } else { &s };
            if s == "-0" { "0".to_string() } else { s.replace('-', "−") }
        });
        let (at, size) = (at.join(", "), size_text(2.0 * self.half));
        if self.far {
            format!("図は表示範囲の外の ({at}) の近くにあります（大きさ 約 {size}）")
        } else {
            format!("とても小さい図形です（大きさ 約 {size}、({at}) の近く）")
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const BOX: Domain = Domain { lo: [-5.0; 3], hi: [5.0; 3] };

    fn at(src: &str) -> Option<Near> {
        look(&crate::equation::compile(src).unwrap(), std::iter::empty(), BOX)
    }

    fn close(n: &Near, c: P, half: f64) {
        for k in 0..3 {
            assert!((n.center[k] - c[k]).abs() <= 1e-3 * half + 1e-15 * c[k].abs(), "{n:?}");
        }
        assert!((n.half / half - 1.0).abs() < 1e-3, "{n:?}");
    }

    #[test]
    fn tiny_and_far_figures_are_placed() {
        let n = at("(x-0.123)^2+(y-0.456)^2+(z-0.789)^2=10^(-10)").unwrap();
        close(&n, [0.123, 0.456, 0.789], 1e-5);
        assert_eq!(n.text(10.0), "とても小さい図形です（大きさ 約 2×10⁻⁵、(0.123, 0.456, 0.789) の近く）");
        let v = n.view();
        assert_eq!((v[0], v[1], v[2], v[3]), (0.123, 0.456, 0.789, 1.4e-5));
        close(&at("(x-1)^2+(y+2)^2+z^2<=10^(-16)").unwrap(), [1.0, -2.0, 0.0], 1e-8);
        let n = at("(x-10^9)^2+y^2+z^2=1").unwrap();
        close(&n, [1e9, 0.0, 0.0], 1.0);
        assert!(n.far);
        assert_eq!(n.view(), [1e9, 0.0, 0.0, 1.4]);
        assert_eq!(n.text(10.0), "図は表示範囲の外の (1000000000, 0, 0) の近くにあります（大きさ 約 2）");
        // 斜めの楕円面・4 次の面
        assert!(at("(x-300)^2+(x+y-300)^2/4+4z^2<=1").unwrap().far);
        close(&at("(x-40)^4+y^4+z^4=16").unwrap(), [40.0, 0.0, 0.0], 2.0 * 3f64.sqrt().powf(0.5));
        // 平らな面だけの領域
        close(&at("abs(x-0.5)<=10^(-6),abs(y)<=10^(-6),abs(z)<=10^(-6)").unwrap(), [0.5, 0.0, 0.0], 3f64.sqrt() * 1e-6);
        close(&at("abs(x-10^6)<=1,abs(y)<=1,abs(z)<=1").unwrap(), [1e6, 0.0, 0.0], 3f64.sqrt());
    }

    #[test]
    fn nothing_is_said_when_the_place_is_not_clear() {
        for src in ["x^2+y^2=10^(-10)", "x^2+y^2-z^2=1", "x=20", "x+y>=30", "x^2+y^2+z^2=-1", "x^2+y^2+z^2<=0", "x^2+y^2+z^2=1", "x^2+y^2+z^2>=400"] {
            assert_eq!(at(src), None, "{src}");
        }
    }
}
