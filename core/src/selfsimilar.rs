//! 自己相似な測度 $\mu=\sum_ip_i\,(S_i)_*\mu$（$S_i(t)=r_it+b_i$・$\sum p_i=1$）の計算（文書 41 の CG1）。カントール関数はこの分布関数の 1 つ:
//! $C(x)=\mu((-\infty,x])$、$S_1(t)=rt$・$S_2(t)=rt+1-r$・$p=\frac12$（ふつうは $r=\frac13$。真ん中の幅 $1-2r$ を抜く）。
//!
//! - **多項式の積分は厳密に**: $m_k=\int t^kd\mu$ は $m_k=\sum_ip_i\sum_j\binom kjr_i^jb_i^{k-j}m_j$ を $m_k$ について解いたもの（[`System::moments`]）。
//!   途中までの積分 $\int_{(-\infty,t]}$ は、$t$ を $S_i^{-1}$ で広げていった先が同じ点に戻る（分数の端なら、分母が増えない縮み方でいつかは戻る）ことを使って、
//!   1 次方程式にする（[`System::below`]）
//! - **ほかの関数は、誤差の限界つきの数値で**（[`integrate`]）: $n$ 段目の写し $S_{i_1}\cdots S_{i_n}$ ごとにテイラー展開し、残りを区間演算で挟む
//!
//! 写しの 1 つが 1 点に縮まない限り点の重みは無い。写しが重ならず $\sum\lvert r_i\rvert<1$ なら、長さ 0 の集合の上にのっている（[`System::nature`]）

use crate::eval::Program;
use crate::exact::num::{sign, Int, Rat};
use crate::interval::{Dec, Interval};

/// 写し $S(t)=rt+b$ と重み $p$
#[derive(Debug, Clone, PartialEq)]
pub struct Map {
    pub p: Rat,
    pub r: Rat,
    pub b: Rat,
}

/// 縮小する写しの組
#[derive(Debug, Clone, PartialEq)]
pub struct System {
    pub maps: Vec<Map>,
    /// 測度ののっている所を含む、いちばん短い区間
    pub hull: (Rat, Rat),
}

/// 測度の種類
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Nature {
    /// 1 点の重み（写しの止まる点が全部同じ）
    Point,
    /// 区間の上の、一様な密度
    Uniform,
    /// 長さ 0 の集合にのっている（密度も点の重みも無い）
    Null,
    /// 特異だが、のっている所は区間の全部（重みと縮み方が釣り合わない）
    Skew,
    /// 写しが重なるので、決めていない
    Overlap,
}

/// 途中までの積分を、もとの点へ戻るまで追う回数の上限（長さの上限ではなく、分母が増え続ける縮み方で止めるため）
const ORBIT: usize = 400;
/// 途中までの積分を厳密に計算する仕事の量の上限（追う回数 × 次数²）
const WORK: usize = 60_000;

fn zero() -> Rat {
    Rat::from(Int::from(0))
}

fn one() -> Rat {
    Rat::from(Int::from(1))
}

fn less(a: &Rat, b: &Rat) -> bool {
    sign(&(a - b)) < 0
}

fn float(q: &Rat) -> f64 {
    q.to_f64().value()
}

/// 二項係数の行 $\binom k0,\dots,\binom kk$
fn binomials(k: usize) -> Vec<Rat> {
    let mut row = vec![one()];
    for j in 0..k {
        let next = &row[j] * Rat::from(Int::from(k - j)) / Rat::from(Int::from(j + 1));
        row.push(next);
    }
    row
}

fn powers(q: &Rat, k: usize) -> Vec<Rat> {
    let mut out = vec![one()];
    for j in 0..k {
        let next = &out[j] * q;
        out.push(next);
    }
    out
}

impl System {
    /// 写しの組。重みが正で和が 1・縮む（$0<\lvert r\rvert<1$）ものだけ
    pub fn new(maps: Vec<Map>) -> Result<System, String> {
        if maps.is_empty() {
            return Err("写しがありません".into());
        }
        if maps.iter().any(|m| sign(&m.p) <= 0) || maps.iter().fold(zero(), |s, m| s + &m.p) != one() {
            return Err("自己相似な測度の重みは、正の数で、和が 1 になるようにしてください".into());
        }
        if maps.iter().any(|m| m.r.is_zero() || !less(&m.r, &one()) || !less(&-one(), &m.r)) {
            return Err("自己相似な測度の写しは、縮む 1 次式（傾きの大きさが 0 より大きく 1 より小さい）にしてください".into());
        }
        // 端: lo は、どれかの写しの lo か hi の行き先。浮動小数で落ち着いた選び方を、分数で解く
        let f: Vec<(f64, f64)> = maps.iter().map(|m| (float(&m.r), float(&m.b))).collect();
        let (mut lo, mut hi) = (0.0f64, 0.0f64);
        let ends = |lo: f64, hi: f64| -> Vec<(f64, f64)> { f.iter().map(|(r, b)| if *r > 0.0 { (r * lo + b, r * hi + b) } else { (r * hi + b, r * lo + b) }).collect() };
        let steepest = f.iter().map(|m| m.0.abs()).fold(0.0, f64::max);
        for _ in 0..(40.0 / -steepest.ln()).ceil().min(100_000.0) as usize {
            let e = ends(lo, hi);
            (lo, hi) = (e.iter().map(|e| e.0).fold(f64::INFINITY, f64::min), e.iter().map(|e| e.1).fold(f64::NEG_INFINITY, f64::max));
        }
        let e = ends(lo, hi);
        let i = (0..f.len()).min_by(|a, b| e[*a].0.total_cmp(&e[*b].0)).unwrap_or(0);
        let j = (0..f.len()).max_by(|a, b| e[*a].1.total_cmp(&e[*b].1)).unwrap_or(0);
        let (p, q) = (&maps[i], &maps[j]);
        let hull = match (sign(&p.r) > 0, sign(&q.r) > 0) {
            (true, true) => (&p.b / (one() - &p.r), &q.b / (one() - &q.r)),
            (true, false) => {
                let lo = &p.b / (one() - &p.r);
                let hi = &q.r * &lo + &q.b;
                (lo, hi)
            }
            (false, true) => {
                let hi = &q.b / (one() - &q.r);
                (&p.r * &hi + &p.b, hi)
            }
            // lo = r_p hi + b_p、hi = r_q lo + b_q
            (false, false) => {
                let lo = (&p.r * &q.b + &p.b) / (one() - &p.r * &q.r);
                let hi = &q.r * &lo + &q.b;
                (lo, hi)
            }
        };
        Ok(System { maps, hull })
    }

    /// 真ん中を抜くカントールの組（残す割合 $0<r\le\frac12$）
    pub fn cantor(r: Rat) -> Result<System, String> {
        let half = one() / Rat::from(Int::from(2));
        if sign(&r) <= 0 || less(&half, &r) {
            return Err("カントール関数の残す割合は、0 より大きく 1/2 以下にしてください".into());
        }
        System::new(vec![Map { p: half.clone(), r: r.clone(), b: zero() }, Map { p: half, r: r.clone(), b: one() - r }])
    }

    /// 写しの行き先の区間
    fn image(&self, m: &Map) -> (Rat, Rat) {
        let (a, b) = (&m.r * &self.hull.0 + &m.b, &m.r * &self.hull.1 + &m.b);
        if less(&b, &a) { (b, a) } else { (a, b) }
    }

    /// 写しの行き先が、端のほかは重ならないか
    pub fn apart(&self) -> bool {
        let mut all: Vec<(Rat, Rat)> = self.maps.iter().map(|m| self.image(m)).collect();
        all.sort();
        all.windows(2).all(|w| !less(&w[1].0, &w[0].1))
    }

    pub fn nature(&self) -> Nature {
        if self.hull.0 == self.hull.1 {
            return Nature::Point;
        }
        if !self.apart() {
            return Nature::Overlap;
        }
        let size = |r: &Rat| if sign(r) < 0 { -r.clone() } else { r.clone() };
        if self.maps.iter().all(|m| m.p == size(&m.r)) {
            Nature::Uniform
        } else if less(&self.maps.iter().fold(zero(), |s, m| s + size(&m.r)), &one()) {
            Nature::Null
        } else {
            Nature::Skew
        }
    }

    /// $m_0,\dots,m_n$（$m_k=\int t^kd\mu$）
    pub fn moments(&self, n: usize) -> Vec<Rat> {
        let mut out = vec![one()];
        for k in 1..=n {
            let c = binomials(k);
            let (mut rest, mut own) = (zero(), zero());
            for m in &self.maps {
                let (r, b) = (powers(&m.r, k), powers(&m.b, k));
                let sum = (0..k).fold(zero(), |s, j| s + &c[j] * &r[j] * &b[k - j] * &out[j]);
                rest += &m.p * sum;
                own += &m.p * &r[k];
            }
            out.push(rest / (one() - own));
        }
        out
    }

    /// 1 つの写しで積分を移す: $\int_{S(E)}x^kd\mu=p\sum_j\binom kjr^jb^{k-j}\int_Et^jd\mu$
    fn carried(m: &Map, v: &[Rat]) -> Vec<Rat> {
        (0..v.len())
            .map(|k| {
                let c = binomials(k);
                let (r, b) = (powers(&m.r, k), powers(&m.b, k));
                &m.p * (0..=k).fold(zero(), |s, j| s + &c[j] * &r[j] * &b[k - j] * &v[j])
            })
            .collect()
    }

    /// $\int_{(-\infty,t]}x^kd\mu$（$k=0,\dots,n$）。写しが重なるもの・端が戻ってこないものは `None`
    pub fn below(&self, t: &Rat, n: usize) -> Option<Vec<Rat>> {
        let full = self.moments(n);
        let none = vec![zero(); n + 1];
        if !less(&self.hull.0, t) {
            return Some(none);
        }
        if !less(t, &self.hull.1) {
            return Some(full);
        }
        if !self.apart() {
            return None;
        }
        // 段ごとの (足す分, 写し, 向き)。V(t) = 足す分 ± A V(t′)
        let mut steps: Vec<(Vec<Rat>, Map, bool)> = Vec::new();
        let mut seen = vec![t.clone()];
        let mut end = None;
        while end.is_none() {
            if steps.len() >= ORBIT || steps.len() * (n + 1) * (n + 1) > WORK {
                return None;
            }
            let t = seen[seen.len() - 1].clone();
            let mut sum = none.clone();
            let mut inside = None;
            for m in &self.maps {
                let (a, b) = self.image(m);
                if !less(&t, &b) {
                    sum = plus(&sum, &Self::carried(m, &full), false);
                } else if less(&a, &t) {
                    inside = Some(m.clone());
                }
            }
            let Some(m) = inside else {
                end = Some(sum);
                break;
            };
            let next = (&t - &m.b) / &m.r;
            let up = sign(&m.r) > 0;
            // 裏返る写しでは、残りの側 M − V(t′)
            let sum = if up { sum } else { plus(&sum, &Self::carried(&m, &full), false) };
            steps.push((sum, m, up));
            if let Some(k) = seen.iter().position(|s| *s == next) {
                // V = c + B V を、低い次数から解く（B は下三角）
                let turn = |v: &[Rat]| steps[k..].iter().rev().fold(v.to_vec(), |v, (c, m, up)| plus(c, &Self::carried(m, &v), !up));
                let mut v = none.clone();
                for d in 0..=n {
                    let base = turn(&v)[d].clone();
                    let mut unit = v.clone();
                    unit[d] = one();
                    let slope = &turn(&unit)[d] - &base;
                    v[d] = base / (one() - slope);
                }
                steps.truncate(k);
                end = Some(v);
            } else {
                seen.push(next);
            }
        }
        let v = end?;
        Some(steps.iter().rev().fold(v, |v, (c, m, up)| plus(c, &Self::carried(m, &v), !up)))
    }

    /// 分布関数の値 $\mu((-\infty,t])$
    pub fn cdf(&self, t: &Rat) -> Option<Rat> {
        self.below(t, 0).map(|v| v[0].clone())
    }

    /// 浮動小数の写し（重み, 傾き, ずらし）
    pub fn floats(&self) -> Vec<[f64; 3]> {
        self.maps.iter().map(|m| [float(&m.p), float(&m.r), float(&m.b)]).collect()
    }

    pub fn span(&self) -> (f64, f64) {
        (float(&self.hull.0), float(&self.hull.1))
    }
}

fn plus(a: &[Rat], b: &[Rat], minus: bool) -> Vec<Rat> {
    a.iter().zip(b).map(|(a, b)| if minus { a - b } else { a + b }).collect()
}

/// カントール関数の値（残す割合 r。$0<r\le\frac12$ でなければ NaN）
pub fn cantor(x: f64, r: f64) -> f64 {
    if !(r > 0.0 && r <= 0.5) || x.is_nan() {
        return f64::NAN;
    }
    if r == 0.5 {
        return x.clamp(0.0, 1.0);
    }
    let (mut t, mut sum, mut w) = (x, 0.0, 1.0);
    while w > 1e-18 {
        if t <= 0.0 {
            return sum;
        }
        if t >= 1.0 {
            return sum + w;
        }
        w *= 0.5;
        if t <= r {
            t /= r;
        } else if t < 1.0 - r {
            return sum + w;
        } else {
            sum += w;
            t = 1.0 - (1.0 - t) / r;
        }
    }
    sum
}

// ---------------------------------------------------------------------------
// 数値の積分
// ---------------------------------------------------------------------------

/// 値と、誤差の限界
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Bounded {
    pub value: f64,
    pub error: f64,
}

/// 写しの数の上限（1 回の積分。これで足りなければ、足りないまま誤差の限界を返す）
const CELLS: usize = 20_000;

/// $\int_E f\,d\mu$ を、写しごとのテイラー展開で。`derivatives` は $f,f',\dots,f^{(m)}$ の命令（変数 1 つ）、`spans` は $E$ の区間（端は点の重みが無いので問わない）。
/// 有界と言えない $f$ は `None`
pub fn integrate(sys: &System, derivatives: &[Program], spans: &[(f64, f64)]) -> Option<Bounded> {
    let maps = sys.floats();
    let (lo, hi) = sys.span();
    let (mid, half) = (0.5 * (lo + hi), 0.5 * (hi - lo));
    let top = derivatives.len() - 1;
    // 中心と幅をそろえた座標 u ∈ [−1, 1] のモーメント
    let mut e = vec![1.0f64];
    for k in 1..=top {
        let (mut rest, mut own) = (0.0, 0.0);
        for [p, r, b] in &maps {
            let c = (r * mid + b - mid) / half;
            let mut choose = 1.0;
            for (j, m) in e.iter().enumerate() {
                rest += p * choose * r.powi(j as i32) * c.powi((k - j) as i32) * m;
                choose *= (k - j) as f64 / (j + 1) as f64;
            }
            own += p * r.powi(k as i32);
        }
        e.push(rest / (1.0 - own));
    }
    let mut stack = vec![(1.0f64, 1.0f64, 0.0f64)];
    let mut out = Bounded { value: 0.0, error: 0.0 };
    let mut size = 0.0f64;
    let mut count = 0;
    while let Some((p, r, b)) = stack.pop() {
        count += 1;
        let (x, h) = (r * mid + b, r * half);
        let w = h.abs() * (1.0 + 1e-15) + 1e-300;
        let cell = Interval::new(x - w, x + w);
        if !spans.iter().any(|(a, b)| *a < cell.hi && *b > cell.lo) {
            continue;
        }
        let whole = spans.iter().any(|(a, b)| *a <= x - h.abs() && x + h.abs() <= *b);
        if whole {
            // どの階も連続と言える所だけ、展開を使う
            let bounds: Vec<_> = derivatives.iter().map(|d| d.eval_interval_dec(&[cell])).collect();
            if top > 0 && bounds.iter().all(|b| b.dec >= Dec::Dac && b.bounded()) {
                let (mut sum, mut scale, mut t) = (0.0, 0.0, 1.0);
                for (j, d) in derivatives[..top].iter().enumerate() {
                    let mut v = [f64::NAN];
                    d.eval_batch_real(&[&[x]], &mut v);
                    sum += v[0] * t * e[j];
                    scale += (v[0] * t).abs();
                    t *= h / (j + 1) as f64;
                }
                let last = bounds[top].lo.abs().max(bounds[top].hi.abs()) * t.abs();
                if sum.is_finite() && (last <= 1e-15 * scale.max(size) || last == 0.0) {
                    out.value += p * sum;
                    out.error += p * (last + 4.0 * f64::EPSILON * scale);
                    size = size.max(scale);
                    continue;
                }
            }
        }
        // 細かくできる間は分ける。残りは、値の範囲で挟む
        if p > 1e-16 && count < CELLS {
            stack.extend(maps.iter().map(|m| (p * m[0], r * m[1], r * m[2] + b)));
            continue;
        }
        let f = derivatives[0].eval_interval_dec(&[cell]);
        if !f.bounded() || f.dec == Dec::Trv {
            return None;
        }
        let (a, b) = if whole { (f.lo, f.hi) } else { (f.lo.min(0.0), f.hi.max(0.0)) };
        out.value += p * 0.5 * (a + b);
        out.error += p * 0.5 * (b - a) + p * f64::EPSILON * a.abs().max(b.abs());
    }
    Some(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn q(a: i64, b: i64) -> Rat {
        Rat::from(Int::from(a)) / Rat::from(Int::from(b))
    }

    fn programs(f: &str, n: usize) -> Vec<Program> {
        let params = crate::eval::Params::new();
        let mut e = crate::expand::expand(&crate::parser::parse(f).unwrap(), &params).unwrap();
        let mut out = Vec::new();
        for _ in 0..=n {
            out.push(Program::compile_with(&e, &["x"], &params).unwrap());
            e = crate::diff::diff(&e, "x").unwrap();
        }
        out
    }

    #[test]
    fn moments_of_the_cantor_measure() {
        let c = System::cantor(q(1, 3)).unwrap();
        // E x = 1/2、E x² = 3/8（m₂ = (1/2)(m₂/9 + m₂/9 + 2·(1/3)(2/3)/2 + 4/9)）
        assert_eq!(c.moments(3), [q(1, 1), q(1, 2), q(3, 8), q(5, 16)]);
        assert_eq!(c.nature(), Nature::Null);
        // r = 1/2 なら長さ: ∫ x² = 1/3
        let l = System::cantor(q(1, 2)).unwrap();
        assert_eq!((l.moments(2)[2].clone(), l.nature()), (q(1, 3), Nature::Uniform));
        // 1/4 を残す: m₂ = (m₂/16 + (2·(1/4)(3/4)/2 + 9/16)/2) → 分散 = (1−r)/(4(1+r)) = 3/20、m₂ = 1/4 + 3/20
        assert_eq!(System::cantor(q(1, 4)).unwrap().moments(2)[2], q(2, 5));
        assert!(System::cantor(q(2, 3)).is_err());
    }

    #[test]
    fn values_of_the_cantor_function() {
        let c = System::cantor(q(1, 3)).unwrap();
        for (x, v) in [(q(0, 1), q(0, 1)), (q(1, 3), q(1, 2)), (q(1, 2), q(1, 2)), (q(2, 3), q(1, 2)), (q(1, 4), q(1, 3)), (q(3, 4), q(2, 3)), (q(1, 13), q(1, 7)), (q(5, 1), q(1, 1)), (q(1, 9), q(1, 4))] {
            assert_eq!(c.cdf(&x), Some(v.clone()), "{x}");
            assert!((cantor(float(&x), 1.0 / 3.0) - float(&v)).abs() < 1e-10, "{x}");
        }
    }

    #[test]
    fn part_of_a_polynomial() {
        let c = System::cantor(q(1, 3)).unwrap();
        // 左半分 [0, 1/3]: x = t/3 なので、∫ x = (1/2)(1/3)(1/2) = 1/12、∫ x² = (1/2)(1/9)(3/8) = 1/48
        assert_eq!(c.below(&q(1, 3), 2).unwrap(), [q(1, 2), q(1, 12), q(1, 48)]);
        // 端が戻る点 1/4: 1/4 → 3/4 → 1/4。V(1/4) = A₁V(3/4)、V(3/4) = 左半分 + A₂V(1/4)
        let v = c.below(&q(1, 4), 1).unwrap();
        let w = c.below(&q(3, 4), 1).unwrap();
        assert_eq!(v[1], &w[1] / Rat::from(Int::from(6)));
        assert_eq!(w[1], q(1, 12) + &v[1] / Rat::from(Int::from(6)) + &v[0] / Rat::from(Int::from(3)));
        // 裏返る写しの対称な組は、同じ測度
        let m = |r: Rat, b: Rat| Map { p: q(1, 2), r, b };
        let f = System::new(vec![m(q(1, 3), q(0, 1)), m(q(-1, 3), q(1, 1))]).unwrap();
        assert_eq!((f.moments(4), f.below(&q(1, 4), 3)), (c.moments(4), c.below(&q(1, 4), 3)));
        assert_eq!(f.hull, (q(0, 1), q(1, 1)));
    }

    #[test]
    fn natures() {
        let m = |p: Rat, r: Rat, b: Rat| Map { p, r, b };
        assert_eq!(System::new(vec![m(q(1, 3), q(1, 2), q(0, 1)), m(q(2, 3), q(1, 2), q(1, 2))]).unwrap().nature(), Nature::Skew);
        assert_eq!(System::new(vec![m(q(1, 2), q(1, 3), q(0, 1)), m(q(1, 2), q(1, 5), q(0, 1))]).unwrap().nature(), Nature::Point);
        assert_eq!(System::new(vec![m(q(1, 2), q(2, 3), q(0, 1)), m(q(1, 2), q(2, 3), q(1, 3))]).unwrap().nature(), Nature::Overlap);
        assert!(System::new(vec![m(q(1, 2), q(1, 3), q(0, 1))]).is_err());
        assert!(System::new(vec![m(q(1, 1), q(3, 2), q(0, 1))]).is_err());
    }

    #[test]
    fn other_functions_with_a_bound() {
        let c = System::cantor(q(1, 3)).unwrap();
        let near = |f: &str, spans: &[(f64, f64)], want: f64| {
            let v = integrate(&c, &programs(f, 8), spans).unwrap();
            assert!((v.value - want).abs() <= v.error + 1e-14 && v.error < 1e-11, "{f}: {v:?} ≠ {want}");
        };
        near("x^2", &[(0.0, 1.0)], 0.375);
        near("x^2", &[(-3.0, 1.0 / 3.0)], 1.0 / 48.0);
        // フーリエ変換 ∫ cos(2πx) dC = cos π ∏ cos(2π/3^k)（k ≥ 1）
        let t = 2.0 * std::f64::consts::PI;
        near("cos(2 pi x)", &[(0.0, 1.0)], -(1..60).map(|k| (t / 3f64.powi(k)).cos()).product::<f64>());
        // 折れ目のある関数: |x − 1/2| は左右対称で、∫ = 2∫_{[0,1/3]}(1/2 − x) = 2(1/4 − 1/12)
        near("abs(x-1/2)", &[(0.0, 1.0)], 1.0 / 3.0);
        near("abs(x-1/3)", &[(0.0, 1.0)], 1.0 / 6.0 - 1.0 / 12.0 + 5.0 / 12.0 - 1.0 / 6.0);
        assert!(integrate(&c, &programs("1/x", 4), &[(0.0, 1.0)]).is_none());
    }
}
