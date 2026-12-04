//! 除く所（`docs/plan-locus-complex-integral.md` の L5）。
//!
//! 軌跡の方程式（L4）の図形は「媒介変数がすべての複素数を動いたとき」の図形（ザリスキ閉包）なので、範囲の制限で届かない所を含む。
//! 方程式の曲線の点を 1 つずつ数値で調べる代わりに、媒介変数の範囲を、円 ℝ ∪ {∞} の上の弧として正確に扱う:
//!
//! 1. 範囲 a ≤ t ≤ b を、u（L4 の置き換えの文字。u = t・tan(gt/2)・e^{gt}）の円の上の弧 D にする（角 τ で u = tan(τ/2)。
//!    τ = π が u = ∞）。三角関数は 1 周期を超えれば円の全部（s = tan(t/2) で抜ける t = π も、ここで τ = π として入る）。
//!    開区間・±∞ の端は、弧の端を含まない
//! 2. 写像の次数 k ≥ 2（(t², t⁴) は ±t が同じ点）なら、リューロートの定理で φ = ψ ∘ h（h は u の次数 k の有理関数、ψ は v の
//!    曲線への 1 対 1 の有理写像）に分ける。h は 2 つの点のファイバーの多項式の比 g₀(u) / g₁(u)（h の 1 次分数変換。実数の係数）、
//!    ψ は未定係数の 1 次方程式で求める。k = 1 なら h = u、ψ = φ
//! 3. 曲線の実数の点は（特異点を除いて）実数の v をちょうど 1 つ持つ（ψ が 1 対 1 で、共役の v も同じ点に行くので）。
//!    届く所は R = h(D)（D を h の臨界点で分けた単調な部分の像。角を連続に追って求める）、届かない所は E = 円 ∖ R（v の弧の和）
//! 4. E の弧で長さのあるものは「部分」（点線。ψ で描く）、長さ 0 の弧は「孤立した点」（白抜きの丸）。ψ が無限遠の所は除く。
//!    部分の閉じた端（届く所の境目で、届かない点）にも白抜きの丸。どれも、ほかの v（結び目の向こうの枝）で届く点なら除かない
//! 5. 実数の v を持たない実数の点（孤立した特異点。(t² + 1, t(t² + 1)) の原点）は、f = f_x = f_y = 0 の実数の解のうち、
//!    どの実数の v の ψ(v) にもならない点
//! 6. 文章: 届く所が、座標 1 つの範囲 J で R = 曲線 ∩ {c ∈ J} と書けるなら「ただし c ∈ J の部分」、書けなければ「点線の部分を除く」。
//!    孤立した点は「ただし点 (−1, 0) を除く」。J の端は、弧の端・ψ の臨界点・極での値から求め、分数・平方根に読む
//!
//! 空間の曲線（連立の方程式）は調べない。

use super::{null_vector, rat_latex, small_rational, CPoly, Equation, Mode, Param, RatFn};
use crate::exact::num::{self, Int, Rat};
use crate::exact::poly::{self, Poly as UPoly};
use crate::exact::Budget;
use dashu::base::{BitTest, Signed};
use std::f64::consts::PI;

const TAU: f64 = 2.0 * PI;
/// 円の上の角の許し（これより近い角は同じ点）
const EPS: f64 = 1e-9;
/// 除く所の計算の手間の上限（特異点の連立方程式と、実根の分離）
const WORK: u64 = 1_000_000;
/// ψ の値がこれより大きければ無限遠（極）とみなす
const HUGE: f64 = 1e12;

/// 角を [0, 2π) に
fn norm(a: f64) -> f64 {
    let r = a.rem_euclid(TAU);
    if r >= TAU { 0.0 } else { r }
}

/// 円の上の 2 つの角の近さ
fn adist(a: f64, b: f64) -> f64 {
    let d = norm(a - b);
    d.min(TAU - d)
}

/// 円 ℝ ∪ {∞} の上の弧（角 τ。点は tan(τ/2)）。start から正の向きに len だけ。lo・hi は始め・終わりの端を含むか
#[derive(Clone, Copy, Debug)]
struct Arc {
    start: f64,
    len: f64,
    lo: bool,
    hi: bool,
    /// 円の全部
    full: bool,
}

impl Arc {
    fn new(start: f64, len: f64, lo: bool, hi: bool) -> Arc {
        if len > TAU + EPS {
            return Arc::full();
        }
        Arc { start: norm(start), len: len.clamp(0.0, TAU), lo, hi, full: false }
    }
    fn full() -> Arc {
        Arc { start: 0.0, len: TAU, lo: true, hi: true, full: true }
    }
    fn end(&self) -> f64 {
        norm(self.start + self.len)
    }
    /// 角 a の点が弧に入るか（端は lo・hi で）
    fn contains(&self, a: f64) -> bool {
        if self.full {
            return true;
        }
        let (at_start, at_end) = (adist(a, self.start) < EPS, adist(a, self.end()) < EPS);
        if at_start || at_end {
            return (at_start && self.lo) || (at_end && self.hi);
        }
        norm(a - self.start) < self.len
    }
    /// 長さの無い弧（1 点）
    fn is_point(&self) -> bool {
        !self.full && self.len < EPS
    }
    /// 始めの角と長さ（全部なら 0 から 2π）
    fn span(&self) -> (f64, f64) {
        if self.full { (0.0, TAU) } else { (self.start, self.len) }
    }
}

/// 弧の和の補集合（円の上）。端の点を区切りにして、点と、点の間の開いた弧ごとに、どれかの弧に入るかを見る
fn complement(arcs: &[Arc]) -> Vec<Arc> {
    if arcs.iter().any(|a| a.full) {
        return Vec::new();
    }
    let mut all: Vec<f64> = arcs.iter().flat_map(|a| [a.start, a.end()]).collect();
    all.sort_by(f64::total_cmp);
    let mut b: Vec<f64> = Vec::new();
    for x in all {
        if b.last().is_none_or(|&l| x - l >= EPS) {
            b.push(x);
        }
    }
    if b.len() > 1 && b[0] + TAU - b[b.len() - 1] < EPS {
        b.pop();
    }
    if b.is_empty() {
        return vec![Arc::full()];
    }
    let m = b.len();
    let next = |i: usize| if i + 1 < m { b[i + 1] } else { b[0] + TAU };
    // 要素 2i は点 b[i]、2i + 1 は開いた弧 (b[i], b[i+1])
    let covered: Vec<bool> = (0..2 * m)
        .map(|e| {
            let a = if e % 2 == 0 { b[e / 2] } else { 0.5 * (b[e / 2] + next(e / 2)) };
            arcs.iter().any(|arc| arc.contains(a))
        })
        .collect();
    let Some(first) = covered.iter().position(|&c| c) else { return vec![Arc::full()] };
    let make = |s: usize, l: usize| -> Arc {
        let start = b[s / 2];
        let lo = s % 2 == 0;
        let (hi, mut len) = (l % 2 == 0, 0.0);
        let mut e = s;
        loop {
            if e % 2 == 1 {
                len += next(e / 2) - b[e / 2];
            }
            if e == l {
                break;
            }
            e = (e + 1) % (2 * m);
        }
        Arc { start, len, lo, hi, full: false }
    };
    let mut out = Vec::new();
    let mut run: Option<(usize, usize)> = None;
    for off in 1..=2 * m {
        let e = (first + off) % (2 * m);
        if !covered[e] {
            run = Some(match run {
                Some((s, _)) => (s, e),
                None => (e, e),
            });
        } else if let Some((s, l)) = run.take() {
            out.push(make(s, l));
        }
    }
    out
}

/// 円の上の有理関数 N(v) / D(v)（v = tan(τ/2)）。係数は f64（大きければ同じ 2 の累乗で割ってある）。
/// 同じ次数 k にそろえた同次の形 Σ nᵢ sinⁱ(τ/2) cos^{k−i}(τ/2) で計算するので、v = ∞（τ = π）でも桁があふれない
#[derive(Clone, Debug)]
struct CircFn {
    num: Vec<f64>,
    den: Vec<f64>,
    k: usize,
}

/// 有理数 c / 2^shift の f64
fn scaled_rat(c: &Rat, shift: usize) -> f64 {
    if shift == 0 {
        return c.to_f64().value();
    }
    Rat::from_parts(c.numerator().clone(), c.denominator().clone() << shift).to_f64().value()
}

/// 有理数の大きさの 2 の指数の目安
fn log2_size(c: &Rat) -> i64 {
    c.numerator().bit_len() as i64 - c.denominator().bit_len() as i64
}

impl CircFn {
    fn new(num: &UPoly, den: &UPoly) -> CircFn {
        let top = num.0.iter().chain(&den.0).filter(|c| !c.is_zero()).map(log2_size).max().unwrap_or(0);
        let shift = (top - 500).max(0) as usize;
        let f = |p: &UPoly| p.0.iter().map(|c| scaled_rat(c, shift)).collect::<Vec<f64>>();
        let k = num.deg().max(den.deg()).max(0) as usize;
        CircFn { num: f(num), den: f(den), k }
    }
    fn hom(c: &[f64], k: usize, s: f64, co: f64) -> f64 {
        c.iter().enumerate().map(|(i, a)| a * s.powi(i as i32) * co.powi((k - i) as i32)).sum()
    }
    fn parts(&self, tau: f64) -> (f64, f64) {
        let (s, c) = (0.5 * tau).sin_cos();
        (Self::hom(&self.num, self.k, s, c), Self::hom(&self.den, self.k, s, c))
    }
    /// 値（極では ±∞ か大きな値）
    fn value(&self, tau: f64) -> f64 {
        let (n, d) = self.parts(tau);
        n / d
    }
    /// 値 w の角 2 atan w（w = ∞ は π）
    fn angle(&self, tau: f64) -> f64 {
        let (n, d) = self.parts(tau);
        norm(2.0 * n.atan2(d))
    }
}

/// 有理数の係数の多項式の実根の角 τ = 2 atan u
fn real_taus(p: &UPoly, budget: &Budget) -> Vec<f64> {
    if p.deg() < 1 {
        return Vec::new();
    }
    crate::exact::roots::real_roots_f64(p, budget).unwrap_or_default().into_iter().map(|u| 2.0 * u.atan()).collect()
}

/// 媒介変数 t の範囲を、u の円の上の弧にする
fn domain_arc(mode: Mode, g: f64, range: (f64, f64), open: (bool, bool)) -> Arc {
    let (a, b) = range;
    let (lo, hi) = (!open.0 && a.is_finite(), !open.1 && b.is_finite());
    match mode {
        // u = t: τ = 2 atan t（±∞ は τ = ±π の 1 点で、含まない）
        Mode::Plain => {
            let (s, e) = (2.0 * a.atan(), 2.0 * b.atan());
            Arc::new(s, e - s, lo, hi)
        }
        // u = tan(gt/2): τ = g t。1 周期を超えれば全部
        Mode::Trig => {
            if !a.is_finite() || !b.is_finite() {
                return Arc::full();
            }
            let len = g.abs() * (b - a);
            let (start, lo, hi) = if g >= 0.0 { (g * a, lo, hi) } else { (g * b, hi, lo) };
            if len > TAU + EPS || (len > TAU - EPS && (lo || hi)) {
                return Arc::full();
            }
            Arc::new(start, len.min(TAU), lo, hi)
        }
        // u = e^{gt} > 0: τ = 2 atan e^{gt} ∈ (0, π)。t = ∓∞ は u = 0・∞ で、含まない
        Mode::Exp => {
            let ang = |t: f64| 2.0 * (g * t).exp().atan();
            let (s, e) = (ang(a), ang(b));
            if g >= 0.0 { Arc::new(s, e - s, lo, hi) } else { Arc::new(e, s - e, hi, lo) }
        }
    }
}

/// D を h の臨界点（`crit`、角）で分けた単調な部分ごとの像の弧（h(D)）。角を連続に追って、何周したかも数える
fn image(d: &Arc, h: &CircFn, crit: &[f64], k: i64) -> Vec<Arc> {
    let (s0, len) = d.span();
    let mut cuts: Vec<f64> = crit
        .iter()
        .copied()
        .chain([PI])
        .map(|c| norm(c - s0))
        .filter(|&o| o > EPS && o < len - EPS)
        .collect();
    cuts.sort_by(f64::total_cmp);
    cuts.dedup_by(|a, b| (*a - *b).abs() < EPS);
    let mut bounds = vec![0.0];
    bounds.extend(cuts);
    bounds.push(len);
    let n = (16 * k).max(64) as usize;
    let mut out = Vec::new();
    for (i, w) in bounds.windows(2).enumerate() {
        let (o0, o1) = (w[0], w[1]);
        let lo = if i == 0 { d.lo || d.full } else { true };
        let hi = if i + 2 == bounds.len() { d.hi || d.full } else { true };
        let start = h.angle(s0 + o0);
        let (mut prev, mut total) = (start, 0.0);
        for j in 1..=n {
            let a = h.angle(s0 + o0 + (o1 - o0) * j as f64 / n as f64);
            let mut step = a - prev;
            if step > PI {
                step -= TAU;
            } else if step < -PI {
                step += TAU;
            }
            total += step;
            prev = a;
        }
        if total.abs() > TAU - EPS {
            return vec![Arc::full()];
        }
        out.push(if total >= 0.0 { Arc::new(start, total, lo, hi) } else { Arc::new(start + total, -total, hi, lo) });
    }
    out
}

/// u の値 v0 のファイバーの多項式（P(u)Q(v0) − P(v0)Q(u) の成分ごとの最大公約数。モニック）
fn fiber(xs: &[RatFn], v0: &Rat) -> Option<UPoly> {
    let mut g = UPoly::zero();
    for x in xs {
        let q0 = x.den.eval(v0);
        if q0.is_zero() {
            return None;
        }
        let h = x.num.scale(&q0).sub(&x.den.scale(&x.num.eval(v0)));
        g = poly::gcd(&g, &h);
    }
    (!g.is_zero()).then(|| g.monic())
}

/// リューロートの分解 φ = ψ ∘ h（k ≥ 2）。h = g₀ / g₁ と、ψ の成分（v の有理関数の分子・分母）
fn lueroth(xs: &[RatFn], k: i64, budget: &Budget, deadline: f64) -> Option<(UPoly, UPoly, Vec<(UPoly, UPoly)>)> {
    const POINTS: [(i64, i64); 8] = [(3, 7), (-5, 11), (13, 17), (2, 9), (-7, 3), (11, 5), (1, 13), (-17, 19)];
    let mut fibers: Vec<UPoly> = Vec::new();
    for (a, b) in POINTS {
        let Some(f) = fiber(xs, &Rat::from_parts_signed(Int::from(a), Int::from(b))) else { continue };
        if f.deg() != k || fibers.iter().any(|g| poly::gcd(g, &f).deg() > 0) {
            continue;
        }
        fibers.push(f);
        if fibers.len() == 2 {
            break;
        }
    }
    let [g0, g1] = <[UPoly; 2]>::try_from(fibers).ok()?;
    let mut psi = Vec::new();
    for x in xs {
        let d = x.degree();
        if d % k != 0 {
            return None;
        }
        let m = (d / k) as usize;
        if m == 0 {
            psi.push((x.num.clone(), x.den.clone()));
            continue;
        }
        // X = P/Q = Σ nⱼ g₀ʲ g₁^{m−j} / Σ dⱼ g₀ʲ g₁^{m−j}: 未知数 n₀…n_m、d₀…d_m の 1 次方程式 P Σ dⱼ(…) − Q Σ nⱼ(…) = 0
        let bases: Vec<UPoly> = (0..=m).map(|j| g0.pow(j as u32).mul(&g1.pow((m - j) as u32))).collect();
        let mut cols: Vec<UPoly> = bases.iter().map(|b| x.den.mul(b).scale(&-Rat::ONE)).collect();
        cols.extend(bases.iter().map(|b| x.num.mul(b)));
        let sol = null_vector(&cols, budget, deadline)?;
        let num = UPoly::new(sol[..=m].to_vec());
        let den = UPoly::new(sol[m + 1..].to_vec());
        if den.is_zero() {
            return None;
        }
        psi.push((num, den));
    }
    // 確かめ: ψ(h(u)) = φ(u)（数値で、いくつかの u）
    let h = CircFn::new(&g0, &g1);
    for (c, x) in xs.iter().enumerate() {
        let (pn, pd) = (&psi[c].0, &psi[c].1);
        let f = CircFn::new(pn, pd);
        let xf = CircFn::new(&x.num, &x.den);
        for tau in [0.37, 1.21, -2.03, 2.71] {
            let v = h.value(tau);
            let want = xf.value(tau);
            let got = f.value(2.0 * v.atan());
            if want.is_finite() && got.is_finite() && (want - got).abs() > 1e-7 * (1.0 + want.abs()) {
                return None;
            }
        }
    }
    Some((g0, g1, psi))
}

/// 座標 1 つ c = ψ_c(v) の、値の範囲を求める道具（臨界点と極の角）
struct Coord {
    f: CircFn,
    crit: Vec<f64>,
    poles: Vec<f64>,
}

impl Coord {
    fn new(num: &UPoly, den: &UPoly, budget: &Budget) -> Coord {
        let f = CircFn::new(num, den);
        let mut poles = real_taus(den, budget);
        if num.deg() > den.deg() {
            poles.push(PI);
        }
        let mut crit = real_taus(&num.deriv().mul(den).sub(&num.mul(&den.deriv())), budget);
        // v = ∞ の所も候補（臨界点のこともある）
        crit.push(PI);
        crit.retain(|c| !poles.iter().any(|p| adist(*p, *c) < 1e-7));
        Coord { f, crit, poles }
    }
    fn is_pole(&self, tau: f64) -> bool {
        self.poles.iter().any(|p| adist(*p, tau) < 1e-7) || !(self.f.value(tau).abs() < HUGE)
    }
    /// 弧の上の値の範囲（極で分けた部分ごと）
    fn images(&self, arc: &Arc) -> Vec<Iv> {
        if arc.is_point() {
            if self.is_pole(arc.start) {
                return Vec::new();
            }
            let v = self.f.value(arc.start);
            return vec![Iv { lo: v, hi: v, lo_in: true, hi_in: true, lo_at: vec![arc.start], hi_at: vec![arc.start] }];
        }
        let (s0, len) = arc.span();
        let mut cuts: Vec<f64> = self.poles.iter().map(|p| norm(p - s0)).filter(|&o| o > 1e-7 && o < len - 1e-7).collect();
        cuts.sort_by(f64::total_cmp);
        let mut bounds = vec![0.0];
        bounds.extend(cuts);
        bounds.push(len);
        let mut out = Vec::new();
        for w in bounds.windows(2) {
            let (o0, o1) = (w[0], w[1]);
            // (値, 含むか, 弧の端なら角)
            let mut vals: Vec<(f64, bool, Option<f64>)> = Vec::new();
            for (o, at_start) in [(o0, true), (o1, false)] {
                let tau = s0 + o;
                if self.is_pole(tau) {
                    let d = (1e-6f64).min(0.25 * (o1 - o0));
                    let v = self.f.value(if at_start { tau + d } else { tau - d });
                    vals.push((v.signum() * f64::INFINITY, false, None));
                } else {
                    let closed = if o == 0.0 {
                        arc.lo || arc.full
                    } else if o == len {
                        arc.hi || arc.full
                    } else {
                        true
                    };
                    vals.push((self.f.value(tau), closed, (!arc.full).then_some(tau)));
                }
            }
            for &c in &self.crit {
                let o = norm(c - s0);
                if o > o0 + EPS && o < o1 - EPS {
                    vals.push((self.f.value(c), true, None));
                }
            }
            let lo = vals.iter().map(|v| v.0).fold(f64::INFINITY, f64::min);
            let hi = vals.iter().map(|v| v.0).fold(f64::NEG_INFINITY, f64::max);
            let near = |a: f64, b: f64| a == b || (a - b).abs() <= 1e-9 * (1.0 + a.abs());
            // 端の値を取る所が、弧の閉じた端だけなら、その角（取る点が有限個なので、文章で「点 … を除く」と書ける）
            let only_ends = |x: f64| -> Option<Vec<f64>> {
                vals.iter().filter(|v| v.1 && near(v.0, x)).map(|v| v.2).collect::<Option<Vec<f64>>>()
            };
            let lo_in = vals.iter().any(|v| v.1 && near(v.0, lo));
            let hi_in = vals.iter().any(|v| v.1 && near(v.0, hi));
            out.push(Iv { lo, hi, lo_in, hi_in, lo_at: only_ends(lo).unwrap_or_default(), hi_at: only_ends(hi).unwrap_or_default() });
        }
        out
    }
}

/// 実数の区間（端を含むか）
#[derive(Clone, Debug)]
struct Iv {
    lo: f64,
    hi: f64,
    lo_in: bool,
    hi_in: bool,
    /// 端の値を、弧の閉じた端の点だけで取るなら、その角（空なら、弧の中でも取る・取らない）
    lo_at: Vec<f64>,
    hi_at: Vec<f64>,
}

impl Iv {
    fn tol(&self, o: &Iv) -> f64 {
        let f = |v: f64| if v.is_finite() { v.abs() } else { 0.0 };
        1e-9 * (1.0 + f(self.lo) + f(self.hi) + f(o.lo) + f(o.hi))
    }
    /// self が J（o）より下にある（交わらない）
    fn below(&self, o: &Iv) -> bool {
        let t = self.tol(o);
        self.hi < o.lo - t || ((self.hi - o.lo).abs() <= t && !(self.hi_in && o.lo_in))
    }
    fn above(&self, o: &Iv) -> bool {
        let t = self.tol(o);
        self.lo > o.hi + t || ((self.lo - o.hi).abs() <= t && !(self.lo_in && o.hi_in))
    }
}

/// 除く所
#[derive(Clone, Debug)]
pub struct Excluded {
    /// ψ の座標 x, y（v の角の関数）
    psi: [CircFn; 2],
    /// 除く部分（v の弧。長さのあるもの）
    arcs: Vec<Arc>,
    /// 孤立した除く点（座標 x, y）
    pub points: Vec<[f64; 2]>,
    /// 白抜きの丸を置く点（孤立した点と、除く部分の端のうち、届く所の境目の点）
    pub holes: Vec<[f64; 2]>,
    /// 文章（`$…$` の中は LaTeX）。除く所が無ければ空
    pub text: String,
}

impl Excluded {
    /// 除く部分の点の列（座標 x, y。部分ごと・無限遠で切れた所ごと）。`tol` は直線で結んだときのずれの許容量、
    /// `far` より遠い点は描かない
    pub fn parts(&self, tol: f64, far: f64) -> Vec<Vec<[f64; 2]>> {
        let mut out = Vec::new();
        for a in &self.arcs {
            let (s0, len) = a.span();
            let eval = |taus: &[f64]| -> Vec<f64> {
                taus.iter()
                    .flat_map(|&t| {
                        let p = [self.psi[0].value(t), self.psi[1].value(t)];
                        if p.iter().all(|v| v.is_finite() && v.abs() <= far) { p } else { [f64::NAN; 2] }
                    })
                    .collect()
            };
            let (pts, _) = crate::mesh::curve_with(&eval, 2, (s0, s0 + len), 64, tol);
            let mut cur: Vec<[f64; 2]> = Vec::new();
            for c in pts.chunks_exact(2) {
                if c[0].is_finite() && c[1].is_finite() {
                    cur.push([c[0], c[1]]);
                } else if !cur.is_empty() {
                    out.push(std::mem::take(&mut cur));
                }
            }
            if !cur.is_empty() {
                out.push(cur);
            }
        }
        out.retain(|p| p.len() >= 2);
        out
    }

    /// 除く所が無い
    pub fn is_empty(&self) -> bool {
        self.arcs.is_empty() && self.points.is_empty()
    }
}

/// 軌跡の方程式 `eq` の、媒介変数の範囲 `range`（端は ±∞ でもよい。`open` は端を含まないか）で届かない所。
/// 平面の曲線（1 点でない）でなければ None
pub fn excluded(eq: &Equation, range: (f64, f64), open: (bool, bool), deadline: f64) -> Option<Result<Excluded, String>> {
    let p = eq.param.as_ref()?;
    if p.xs.len() != 2 || p.xs.iter().all(RatFn::is_constant) {
        return None;
    }
    let (range, open) = if range.0 <= range.1 { (range, open) } else { ((range.1, range.0), (open.1, open.0)) };
    Some(compute(eq, p, range, open, deadline))
}

fn compute(eq: &Equation, p: &Param, range: (f64, f64), open: (bool, bool), deadline: f64) -> Result<Excluded, String> {
    let fail = || "除く所は調べられませんでした（計算が大きすぎます）".to_string();
    let budget = Budget::new(WORK);
    let d = domain_arc(p.mode, p.base, range, open);
    // 届く所 R（v の円の上）と ψ
    let (r_arcs, psi_exact): (Vec<Arc>, Vec<(UPoly, UPoly)>) = if p.degree <= 1 {
        (vec![d], p.xs.iter().map(|x| (x.num.clone(), x.den.clone())).collect())
    } else {
        let (g0, g1, psi) = lueroth(&p.xs, p.degree, &budget, deadline).ok_or_else(fail)?;
        let h = CircFn::new(&g0, &g1);
        let crit = real_taus(&g0.deriv().mul(&g1).sub(&g0.mul(&g1.deriv())), &budget);
        (image(&d, &h, &crit, p.degree), psi)
    };
    let psi = [CircFn::new(&psi_exact[0].0, &psi_exact[0].1), CircFn::new(&psi_exact[1].0, &psi_exact[1].1)];
    let coords = [Coord::new(&psi_exact[0].0, &psi_exact[0].1, &budget), Coord::new(&psi_exact[1].0, &psi_exact[1].1, &budget)];
    let e_all = complement(&r_arcs);
    let at = |tau: f64| -> Option<[f64; 2]> {
        if coords.iter().any(|c| c.is_pole(tau)) {
            return None;
        }
        Some([psi[0].value(tau), psi[1].value(tau)])
    };
    // 点 q の実数の v（角）。ψ(v) = q
    let preimages = |q: [f64; 2]| -> Vec<f64> {
        let scale = 1e-7 * (1.0 + q[0].abs() + q[1].abs());
        let close = |tau: f64| at(tau).is_some_and(|r| (r[0] - q[0]).abs() + (r[1] - q[1]).abs() <= scale);
        let mut out: Vec<f64> = Vec::new();
        for c in 0..2 {
            let f = &psi[c];
            let n = f.num.len().max(f.den.len());
            let poly: Vec<f64> = (0..n).map(|i| f.num.get(i).copied().unwrap_or(0.0) - q[c] * f.den.get(i).copied().unwrap_or(0.0)).collect();
            let size: f64 = f.num.iter().map(|a| a.abs()).sum::<f64>() + q[c].abs() * f.den.iter().map(|a| a.abs()).sum::<f64>();
            if poly.iter().all(|a| a.abs() <= 1e-12 * size) {
                continue;
            }
            for v in crate::groebner::real_roots(&poly) {
                let tau = 2.0 * v.atan();
                if close(tau) && !out.iter().any(|o| adist(*o, tau) < 1e-6) {
                    out.push(tau);
                }
            }
            break;
        }
        if close(PI) && !out.iter().any(|o| adist(*o, PI) < 1e-6) {
            out.push(PI);
        }
        out
    };
    // 別の v（結び目の向こうの枝）で届く
    let reached_elsewhere = |q: [f64; 2], own: f64| preimages(q).iter().any(|&t| adist(t, own) > 1e-6 && r_arcs.iter().any(|a| a.contains(t)));
    let mut arcs = Vec::new();
    let mut points: Vec<[f64; 2]> = Vec::new();
    let mut holes: Vec<[f64; 2]> = Vec::new();
    let push = |list: &mut Vec<[f64; 2]>, q: [f64; 2]| {
        if !list.iter().any(|o| (o[0] - q[0]).abs() + (o[1] - q[1]).abs() <= 1e-9 * (1.0 + q[0].abs() + q[1].abs())) {
            list.push(q);
        }
    };
    for a in &e_all {
        if a.is_point() {
            if let Some(q) = at(a.start) {
                if !reached_elsewhere(q, a.start) {
                    push(&mut points, q);
                    push(&mut holes, q);
                }
            }
            continue;
        }
        arcs.push(*a);
        for (closed, tau) in [(a.lo && !a.full, a.start), (a.hi && !a.full, a.end())] {
            if closed {
                if let Some(q) = at(tau) {
                    if !reached_elsewhere(q, tau) {
                        push(&mut holes, q);
                    }
                }
            }
        }
    }
    // 孤立した特異点（実数の v を持たない実数の点）。次数 2 以下には無い。次数 9 以上・解けない（時間・手間・係数の大きさの打ち切り）ときは、
    // 調べていないと文章に書く（除く部分は正しいので、全体を諦めない）
    let mut unsure = false;
    if let Some(f) = eq.polys.first() {
        let deg = f.iter().map(|t| t.0[0] + t.0[1]).max().unwrap_or(0);
        if deg > 8 || (deg >= 3 && deadline.is_finite() && crate::timing::now_ms() > deadline) {
            unsure = true;
        } else if deg >= 3 {
            let diff = |k: usize| -> CPoly {
                f.iter()
                    .filter(|t| t.0[k] > 0)
                    .map(|(m, c)| {
                        let mut m2 = *m;
                        m2[k] -= 1;
                        (m2, c.clone() * Int::from(m[k]))
                    })
                    .collect()
            };
            let sing = crate::groebner::solve_terms(&[f.clone(), diff(0), diff(1)], 2, &Budget::new(WORK), deadline);
            unsure = sing.is_none();
            for s in sing.unwrap_or_default() {
                let q = [s[0], s[1]];
                if q.iter().all(|v| v.is_finite()) && preimages(q).is_empty() {
                    push(&mut points, q);
                    push(&mut holes, q);
                }
            }
        }
    }
    let mut text = sentence(&r_arcs, &arcs, &points, &holes, &coords);
    if unsure {
        text = if text.is_empty() { UNSURE.to_string() } else { format!("{text}（{UNSURE}）") };
    }
    Ok(Excluded { psi, arcs, points, holes, text })
}

// ---- 文章 ----

/// 孤立した点を調べられなかったときに、文章に添える
const UNSURE: &str = "孤立した点は調べられませんでした";

/// 数の LaTeX: 整数・分数（分母 10⁴ まで）・平方根（√(p/q)）。読めなければ有効数字 4 桁で切って「…」
fn num_latex(v: f64) -> String {
    if v.abs() < 1e-13 {
        return "0".into();
    }
    if let Some(q) = small_rational(v) {
        return if q.is_negative() { format!("-{}", rat_latex(&q)) } else { rat_latex(&q) };
    }
    if let Some(s) = surd_latex(v) {
        return s;
    }
    let e = v.abs().log10().floor() as i32;
    let digits = (3 - e).max(0) as usize;
    let scale = 10f64.powi(3 - e);
    let t = (v * scale).trunc() / scale;
    format!("{t:.digits$}\\ldots")
}

/// ±a√b / q（v² が分母 10⁴ までの分数のとき）
fn surd_latex(v: f64) -> Option<String> {
    let q2 = small_rational(v * v)?;
    if q2.is_negative() || q2.is_zero() {
        return None;
    }
    let n = u64::try_from(&Int::from(q2.numerator().clone())).ok()?;
    let d = u64::try_from(&Int::from(q2.denominator().clone())).ok()?;
    let nd = n.checked_mul(d)?;
    if nd > 100_000_000 {
        return None;
    }
    // √(n d) = a √b
    let (mut a, mut b) = (1u64, nd);
    let mut p = 2u64;
    while p * p <= b {
        while b % (p * p) == 0 {
            b /= p * p;
            a *= p;
        }
        p += 1;
    }
    if b == 1 {
        return None;
    }
    let g = num::gcd(&Int::from(a), &Int::from(d));
    let g = u64::try_from(&g).ok()?;
    let (a, q) = (a / g, d / g);
    let value = a as f64 * (b as f64).sqrt() / q as f64;
    if (value - v.abs()).abs() > 1e-12 * v.abs() {
        return None;
    }
    let sign = if v < 0.0 { "-" } else { "" };
    let top = if a == 1 { format!("\\sqrt{{{b}}}") } else { format!("{a}\\sqrt{{{b}}}") };
    Some(if q == 1 { format!("{sign}{top}") } else { format!("{sign}\\frac{{{top}}}{{{q}}}") })
}

fn point_latex(q: [f64; 2]) -> String {
    format!("({}, {})", num_latex(q[0]), num_latex(q[1]))
}

/// 届く所の座標 c（名前 `name`）の範囲 J で書いた不等式と、要る端の数・J の中にある孤立した点。
/// `holes` は届かない端の点（J の端に触れる除く部分の閉じた端が、別の枝で届くなら書かない）
fn describe(r_arcs: &[Arc], e_arcs: &[Arc], points: &[[f64; 2]], holes: &[[f64; 2]], c: usize, coords: &[Coord; 2], name: &str) -> Option<(String, usize, Vec<[f64; 2]>)> {
    let coord = &coords[c];
    let r: Vec<Iv> = r_arcs.iter().flat_map(|a| coord.images(a)).collect();
    if r.is_empty() {
        return None;
    }
    let lo = r.iter().map(|i| i.lo).fold(f64::INFINITY, f64::min);
    let hi = r.iter().map(|i| i.hi).fold(f64::NEG_INFINITY, f64::max);
    let near = |a: f64, b: f64| a == b || (a - b).abs() <= 1e-9 * (1.0 + a.abs());
    let j = Iv {
        lo,
        hi,
        lo_in: r.iter().any(|i| i.lo_in && near(i.lo, lo)),
        hi_in: r.iter().any(|i| i.hi_in && near(i.hi, hi)),
        lo_at: Vec::new(),
        hi_at: Vec::new(),
    };
    let same = |o: &[f64; 2], q: &[f64; 2]| (o[0] - q[0]).abs() + (o[1] - q[1]).abs() <= 1e-9 * (1.0 + q[0].abs() + q[1].abs());
    let mut inside: Vec<[f64; 2]> = Vec::new();
    // 除く部分の閉じた端の点のうち、届かない点（白抜きの丸の点）だけを「除く」に足す
    let add_ends = |inside: &mut Vec<[f64; 2]>, taus: &[f64]| {
        for &t in taus {
            let q = [coords[0].f.value(t), coords[1].f.value(t)];
            if holes.iter().any(|o| same(o, &q)) && !inside.iter().any(|o| same(o, &q)) {
                inside.push(q);
            }
        }
    };
    let (mut need_lo, mut need_hi) = (false, false);
    for i in e_arcs.iter().flat_map(|a| coord.images(a)) {
        if i.below(&j) {
            need_lo = true;
        } else if i.above(&j) {
            need_hi = true;
        } else {
            // J の端に、除く部分の閉じた端の点だけで触れる（0 ≤ t < π の半円の (1/2, 0)）: その点を「除く」と書く
            let mut open_hi = i.clone();
            open_hi.hi_in = false;
            let mut open_lo = i.clone();
            open_lo.lo_in = false;
            if open_hi.below(&j) && !i.hi_at.is_empty() {
                need_lo = true;
                add_ends(&mut inside, &i.hi_at);
            } else if open_lo.above(&j) && !i.lo_at.is_empty() {
                need_hi = true;
                add_ends(&mut inside, &i.lo_at);
            } else {
                return None;
            }
        }
    }
    for q in points {
        let v = q[c];
        let iv = Iv { lo: v, hi: v, lo_in: true, hi_in: true, lo_at: Vec::new(), hi_at: Vec::new() };
        if iv.below(&j) {
            need_lo = true;
        } else if iv.above(&j) {
            need_hi = true;
        } else if !inside.iter().any(|o| same(o, q)) {
            inside.push(*q);
        }
    }
    let (ge, le) = (if j.lo_in { "\\ge" } else { ">" }, if j.hi_in { "\\le" } else { "<" });
    let (lo_t, hi_t) = (num_latex(j.lo), num_latex(j.hi));
    let text = match (need_lo, need_hi) {
        (true, false) => format!("{name} {ge} {lo_t}"),
        (false, true) => format!("{name} {le} {hi_t}"),
        (true, true) => format!("{lo_t} {} {name} {le} {hi_t}", if j.lo_in { "\\le" } else { "<" }),
        (false, false) => return None,
    };
    Some((text, need_lo as usize + need_hi as usize, inside))
}

/// 式の下に出す文章
fn sentence(r_arcs: &[Arc], e_arcs: &[Arc], points: &[[f64; 2]], holes: &[[f64; 2]], coords: &[Coord; 2]) -> String {
    let list = |ps: &[[f64; 2]]| ps.iter().map(|q| format!("${}$", point_latex(*q))).collect::<Vec<_>>().join("・");
    if e_arcs.is_empty() {
        return if points.is_empty() { String::new() } else { format!("ただし点 {} を除く", list(points)) };
    }
    let best = [(0usize, "x"), (1usize, "y")]
        .iter()
        .filter_map(|&(c, name)| describe(r_arcs, e_arcs, points, holes, c, coords, name))
        .min_by_key(|d| (d.1, d.2.len()));
    match best {
        Some((ineq, _, inside)) if inside.is_empty() => format!("ただし ${ineq}$ の部分"),
        Some((ineq, _, inside)) => format!("ただし ${ineq}$ の部分（点 {} を除く）", list(&inside)),
        None if points.is_empty() => "ただし点線の部分を除く".into(),
        None => format!("ただし点線の部分と、点 {} を除く", list(points)),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn arc(start: f64, len: f64, lo: bool, hi: bool) -> Arc {
        Arc::new(start, len, lo, hi)
    }

    #[test]
    fn complement_of_arcs() {
        // 円から 1 点を除いた弧（両端が開いて同じ点）の補集合は、その 1 点
        let e = complement(&[arc(-PI, TAU, false, false)]);
        assert_eq!(e.len(), 1);
        assert!(e[0].is_point() && adist(e[0].start, PI) < 1e-12 && e[0].lo, "{e:?}");
        // 開いた半円 (0, π) の補集合は、閉じた半円 [π, 2π]
        let e = complement(&[arc(0.0, PI, false, false)]);
        assert_eq!(e.len(), 1);
        assert!(adist(e[0].start, PI) < 1e-12 && (e[0].len - PI).abs() < 1e-12 && e[0].lo && e[0].hi, "{e:?}");
        // 閉じた半円の補集合は、開いた半円
        let e = complement(&[arc(0.0, PI, true, true)]);
        assert!(e.len() == 1 && !e[0].lo && !e[0].hi);
        // 重なる 2 つの弧と、全部
        assert!(complement(&[arc(0.0, 4.0, true, true), arc(3.0, 4.0, true, true)]).is_empty());
        assert!(complement(&[Arc::full()]).is_empty());
        assert!(complement(&[]).first().is_some_and(|a| a.full));
    }

    #[test]
    fn numbers_in_latex() {
        assert_eq!(num_latex(0.0), "0");
        assert_eq!(num_latex(-1.0), "-1");
        assert_eq!(num_latex(2.25), "\\frac{9}{4}");
        assert_eq!(num_latex(-3599.0 / 3601.0), "-\\frac{3599}{3601}");
        assert_eq!(num_latex(3f64.sqrt() / 2.0), "\\frac{\\sqrt{3}}{2}");
        assert_eq!(num_latex(-2f64.sqrt()), "-\\sqrt{2}");
        assert_eq!(num_latex(1f64.cos()), "0.5403\\ldots");
    }
}
