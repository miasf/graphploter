//! ルベーグ積分の値: $f$ の正の部分と負の部分を、測度の部分ごとに積分する（文書 28 の 2.7）。
//!
//! - **密度**（数直線）: 集合の区間を $f > 0$・$f < 0$ の区間に分けて、今までの ∫ で足す。符号の変わる所が終わりなく続く区間
//!   （$\frac{\sin x}x$ の $(0,\infty)$）は、端へ向かって幅が 2 倍ずつの殻に分け、殻ごとの大きさの減り方で有限か ∞ かを決める（[`fate`]）
//! - **密度**（平面・空間）: 領域の積分。両方の符号があれば、限りなく大きくなる点と遠くを、輪に分けて同じように確かめる
//! - **点の重み・数える測度**: Σ。両方の符号がある終わりの無い和は、番号を 2 倍ずつの組に分けて確かめる
//! - **分布関数**: なめらかな所の密度と、跳びの点の重みに直す。**写した測度**: $\int g\,d(f_*\mu)=\int g\circ f\,d\mu$。**積**: 点の側で切る
//!
//! 有限か ∞ かが決まらなければ、誤り（「数値では決められません」）にする

use super::super::exprs::{self, add, mul, num, sub, total, var};
use super::super::mass::{Kind, Mass, Measure, Meter, Part, COORDS, LISTED};
use super::super::sets::{self, point_of, Rationals, Sets, UNKNOWN, VAR};
use super::super::tail;
use super::{almost, at_rationals, generic, put_coords, uses_coords};
use crate::eval::{Params, Program};
use crate::functions::Func;
use crate::line_set::Span;
use crate::parser::{Chain, Expr, Formula, Rel, SetE};

/// 端へ向かう殻の数（これより先は、丸めと振動の細かさで標本が当てにならない）
const SHELLS: i32 = 20;
/// 殻 1 つの標本の数
/// （2 のべきに近いと、$\sin\pi x$ のように標本の間隔と振動がそろうので、離れた数にする）
const PER_SHELL: usize = 81_007;
/// 番号の組の数（$2^{17}$ 番まで）
const TERM_SHELLS: u32 = 17;
/// 殻ごとの比の平均を、1 とみなす幅
const STEADY: f64 = 1e-3;
/// 1 に近い比の、標本のむらとして許すばらつき
const NOISE: f64 = 0.02;

/// 積分の、正の部分・負の部分（どちらも 0 以上）と、その差
#[derive(Debug, Clone)]
pub(crate) struct Sides {
    pub plus: Mass,
    pub minus: Mass,
    /// 差の式（両方が有限のとき、分けずに書いた形。厳密値の道に渡せる）
    pub total: Mass,
}

impl Sides {
    pub fn zero() -> Sides {
        Sides { plus: Mass::zero(), minus: Mass::zero(), total: Mass::zero() }
    }

    /// 値の符号の側へ
    fn one(m: Mass) -> Sides {
        if m.value < 0.0 { Sides { plus: Mass::zero(), minus: flipped(m.clone()), total: m } } else { Sides { plus: m.clone(), minus: Mass::zero(), total: m } }
    }

    pub fn join(self, o: Sides) -> Sides {
        Sides { plus: self.plus.plus(o.plus), minus: self.minus.plus(o.minus), total: self.total.plus(o.total) }
    }

    fn times(self, c: Mass) -> Sides {
        let (a, b) = (self.plus.times(absolute(c.clone())), self.minus.times(absolute(c.clone())));
        let (plus, minus) = if c.value < 0.0 { (b, a) } else { (a, b) };
        Sides { plus, minus, total: self.total.times(c) }
    }
}

fn flipped(m: Mass) -> Mass {
    if m.value == 0.0 {
        return m;
    }
    Mass { expr: if let Expr::Num(v) = m.expr { num(-v) } else { Expr::Neg(Box::new(m.expr)) }, value: -m.value, ..m }
}

fn absolute(m: Mass) -> Mass {
    if m.value < 0.0 { flipped(m) } else { m }
}

/// 開いた式（開けなければ None。注は残さない）
fn quiet_expand(e: &Expr, params: &Params) -> Option<Expr> {
    crate::expand::isolated(|| crate::expand::expand(e, params)).ok()
}

/// 数値で求めた大きさ
fn rough(v: f64) -> Mass {
    Mass { expr: num(v), value: v, exact: false, notes: Vec::new() }
}

fn chain(a: Expr, r: Rel, b: Expr) -> Formula {
    Formula::Chain(Chain { exprs: vec![a, b], rels: vec![r], pos: vec![0, 0] })
}

/// 集合 `s` の、`e r t` の成り立つ所（`e` は座標の式）
pub(super) fn cut(s: &SetE, e: &Expr, r: Rel, t: &Expr, dim: usize) -> SetE {
    let place = if dim == 1 {
        SetE::Builder { point: var(VAR), cond: Box::new(chain(exprs::put(e, "x", &var(VAR)), r, t.clone())) }
    } else {
        SetE::Builder { point: point_of(&COORDS[..dim]), cond: Box::new(chain(e.clone(), r, t.clone())) }
    };
    SetE::Inter(Box::new(s.clone()), Box::new(place))
}

fn fat(spans: &[Span]) -> impl Iterator<Item = &Span> {
    spans.iter().filter(|s| s.hi > s.lo)
}

/// 発散の誤りか
fn diverges(e: &str) -> bool {
    e.contains("発散") || e.contains("0 に近づ") || e.contains("∞ − ∞")
}

// ---------------------------------------------------------------------------
// 有限か ∞ か
// ---------------------------------------------------------------------------

/// 殻ごとの大きさの、合計の行き先
#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) enum Fate {
    /// 有限（残りも足した見積もり）
    Finite(f64),
    Infinite,
    Unknown,
}

/// 幅が 2 倍ずつの殻の大きさから、合計が有限かを決める。比が 1 より小さい一定の値に落ち着けば有限、1 か、それより大きければ ∞。
/// 比がゆっくり 1 へ近づく途中（$\frac1{x\ln^2x}$）は決めない
pub(super) fn fate(sizes: &[f64]) -> Fate {
    if sizes.iter().any(|s| s.is_infinite()) {
        return Fate::Infinite;
    }
    let sum: f64 = sizes.iter().sum();
    if sum == 0.0 {
        return Fate::Finite(0.0);
    }
    let n = sizes.len();
    if n < 8 {
        return Fate::Unknown;
    }
    if sizes[n - 3..].iter().all(|s| *s <= 1e-13 * sum) {
        return Fate::Finite(sum);
    }
    let last = &sizes[n - 6..];
    if last.iter().any(|s| *s <= 0.0) {
        return Fate::Unknown;
    }
    let r: Vec<f64> = last.windows(2).map(|w| w[1] / w[0]).collect();
    let (lo, hi) = r.iter().fold((f64::INFINITY, 0.0_f64), |(l, h), v| (l.min(*v), h.max(*v)));
    // 平均は、始めと終わりだけで決まる幾何平均（途中のむらが打ち消す）
    let (mean, spread) = ((last[last.len() - 1] / last[0]).powf(1.0 / r.len() as f64), hi - lo);
    if lo > 1.0 + STEADY || (mean >= 1.0 - STEADY && spread <= NOISE) {
        return Fate::Infinite;
    }
    // 比が下がっていくか、変わらない（上がり続けるなら、1 へ近づくかもしれない）
    let gap = 1.0 - mean;
    let rising = r[r.len() - 1] - r[0];
    if gap > 2.0 * STEADY && spread < 0.5 * gap && rising <= 0.1 * gap {
        return Fate::Finite(sum + sizes[n - 1] * mean / (1.0 - mean));
    }
    // 速く減る（比が 1/2 ほどまで）なら、比が動いていてもよい
    if hi < 0.6 { Fate::Finite(sum + sizes[n - 1] * mean / (1.0 - mean)) } else { Fate::Unknown }
}

fn both(a: Fate, b: Fate) -> Fate {
    match (a, b) {
        (Fate::Infinite, _) | (_, Fate::Infinite) => Fate::Infinite,
        (Fate::Finite(a), Fate::Finite(b)) => Fate::Finite(a + b),
        _ => Fate::Unknown,
    }
}

/// 区間の中の式の、正の部分と負の部分の行き先（端へ向かう殻の標本で）と、正の値・負の値があったか
fn sampled(prog: &Program, lo: f64, hi: f64) -> ((Fate, Fate), [bool; 2]) {
    let mid = match (lo.is_finite(), hi.is_finite()) {
        (true, true) => 0.5 * (lo + hi),
        (true, false) => lo + 1.0,
        (false, true) => hi - 1.0,
        _ => 0.0,
    };
    let mut out = (Fate::Finite(0.0), Fate::Finite(0.0));
    let mut seen = [false, false];
    for end in [lo, hi] {
        let (mut plus, mut minus) = (Vec::new(), Vec::new());
        for k in 0..SHELLS {
            // 殻の中は、振動の細かさがそろう変数（遠くなら x、端の近くなら 1/(端からの距離)）を等間隔に
            let (a, b) = (2f64.powi(k), 2f64.powi(k + 1));
            let far = end.is_infinite();
            let wide = if far { 1.0 } else { (end - mid).abs() };
            let mut xs = Vec::with_capacity(PER_SHELL);
            let mut ws = Vec::with_capacity(PER_SHELL);
            let h = (b - a) / PER_SHELL as f64;
            for i in 0..PER_SHELL {
                let u = a + (b - a) * ((i as f64 + 0.5) / PER_SHELL as f64);
                if far {
                    xs.push(mid + (u - 1.0) * end.signum());
                    ws.push(h);
                } else {
                    xs.push(end + (mid - end) / u);
                    ws.push(h * wide / (u * u));
                }
            }
            let mut v = vec![f64::NAN; xs.len()];
            prog.eval_batch_real(&[&xs], &mut v);
            if v.iter().any(|v| v.is_nan()) {
                break;
            }
            let (mut p, mut m) = (0.0, 0.0);
            for (v, w) in v.iter().zip(&ws) {
                if *v > 0.0 { p += v * w } else { m -= v * w }
            }
            seen = [seen[0] || p > 0.0, seen[1] || m > 0.0];
            plus.push(p);
            minus.push(m);
        }
        out = (both(out.0, fate(&plus)), both(out.1, fate(&minus)));
    }
    (out, seen)
}

/// 計算の途中の知らせを取っておいて、値が有限のときだけ出す（発散する積分の「誤差の見積もり」などを出さないため）
fn quiet(f: impl FnOnce() -> Result<Mass, String>) -> Result<Mass, String> {
    let (found, notes) = crate::expand::isolated(|| (f(), crate::expand::notes()));
    if found.as_ref().is_ok_and(|m| m.value.is_finite()) {
        notes.iter().for_each(|n| crate::expand::add_note(n));
    }
    found
}

/// 番号 `from` から先の項の、正の部分と負の部分の行き先と、正の項・負の項があったか
fn summed(t: &Expr, n: &str, from: i64, params: &Params) -> Option<((Fate, Fate), [bool; 2])> {
    let (mut plus, mut minus) = (Vec::new(), Vec::new());
    let mut seen = [false, false];
    let mut a = 0u64;
    for k in 0..TERM_SHELLS {
        let b = (1u64 << (k + 1)) - 1;
        let ks: Vec<f64> = (a..b).map(|j| (from + j as i64) as f64).collect();
        a = b;
        let v = exprs::values(t, n, &ks, params)?;
        if v.iter().any(|v| v.is_nan()) {
            break;
        }
        let (p, m) = v.iter().fold((0.0, 0.0), |(p, m), v| if *v > 0.0 { (p + v, m) } else { (p, m - v) });
        seen = [seen[0] || p > 0.0, seen[1] || m > 0.0];
        plus.push(p);
        minus.push(m);
    }
    Some(((fate(&plus), fate(&minus)), seen))
}

const UNSURE: &str = "正の部分・負の部分が有限かを確かめられません";

fn unsure() -> String {
    format!("{UNKNOWN}（{UNSURE}）")
}

/// 有限か ∞ かの行き先と、差の値（有限のとき）から、両側の大きさを作る
fn from_fates(fates: (Fate, Fate), whole: impl FnOnce() -> Result<Mass, String>) -> Result<Sides, String> {
    let side = |f: Fate| match f {
        Fate::Infinite => Mass::infinite(),
        Fate::Finite(v) => rough(v),
        Fate::Unknown => rough(f64::NAN),
    };
    let (plus, minus) = (side(fates.0), side(fates.1));
    if plus.value.is_nan() || minus.value.is_nan() {
        return Err(unsure());
    }
    let total = if plus.value.is_infinite() || minus.value.is_infinite() {
        rough(plus.value - minus.value)
    } else {
        let t = whole()?;
        // 標本の見積もりと大きく食い違う値は、答えにしない
        if (t.value - (plus.value - minus.value)).abs() > 0.02 * (1.0 + plus.value + minus.value) {
            return Err(format!("{UNKNOWN}（積分の値が、標本の見積もりと合いません）"));
        }
        t
    };
    // 片側が無ければ、差がその側の大きさ
    Ok(match (plus.value, minus.value) {
        (_, 0.0) if total.value.is_finite() => Sides { plus: total.clone(), minus, total },
        (0.0, _) if total.value.is_finite() => Sides { plus, minus: flipped(total.clone()), total },
        _ => Sides { plus, minus, total },
    })
}

// ---------------------------------------------------------------------------
// 測度の部分ごとの積分
// ---------------------------------------------------------------------------

impl<'a> Meter<'_, 'a> {
    /// $\int_s e\,d\mu$ の、正の部分と負の部分（`e` は座標の式。展開する前）
    pub(crate) fn sides_of(&mut self, m: &Measure, s: &SetE, e: &Expr, dim: usize) -> Result<Sides, String> {
        let mut out = Sides::zero();
        for p in &m.parts {
            let on = match &p.on {
                Some(o) => SetE::Inter(Box::new(o.clone()), Box::new(s.clone())),
                None => s.clone(),
            };
            let own = self.weighed(p, &on, e, dim)?;
            let c = self.mass(p.scale.clone(), true)?;
            out = out.join(own.times(c));
        }
        Ok(out)
    }

    fn weighed(&mut self, p: &Part, s: &SetE, e: &Expr, dim: usize) -> Result<Sides, String> {
        match &p.kind {
            Kind::Density(g) => {
                let e = almost(self.x, e, dim)?;
                if dim == 1 { self.on_line(&e, g, s) } else { self.on_region(&mul(e, g.clone()), s, dim) }
            }
            Kind::Point(at) => {
                if !self.inside(at, s)? {
                    return Ok(Sides::zero());
                }
                self.value_at(e, at).map(Sides::one)
            }
            Kind::Points { n, from, to, weight, at } => {
                let ranges = self.ranges(n, *from, *to, at, s).ok_or_else(|| Sets::new(self.x.params).unknown(s))?;
                self.listed_terms(e, n, weight, at, &ranges)
            }
            Kind::Count => self.counted(e, s, dim),
            Kind::Cdf { ends, size, .. } => {
                let parts = super::steps::of_cdf(self, ends, size, s)?;
                self.sides_of(&Measure { parts, assumed: None }, s, e, 1)
            }
            Kind::Increment { name, f, weight } => {
                let low = super::super::increment::parts(self, name, f, weight, s)?;
                let mut out = self.sides_of(&Measure { parts: low.parts, assumed: None }, s, e, 1)?;
                for m in [&mut out.plus, &mut out.minus, &mut out.total] {
                    m.exact &= low.exact;
                }
                out.total.notes.splice(0..0, low.notes);
                Ok(out)
            }
            Kind::Similar { name, maps, weight } => match super::super::selfsimilar::plain(maps, weight, self.x.params)? {
                Some(p) => self.sides_of(&Measure { parts: vec![p], assumed: None }, s, e, 1),
                None => {
                    let g = crate::diff::exactly(|| Ok::<_, String>(self.x.scalar(&mul(almost(self.x, e, 1)?, weight.clone()))?))?;
                    super::super::selfsimilar::mass(self, name, maps, &g, s).map(Sides::one)
                }
            },
            Kind::Image { map, of } => {
                let k = of.dim().max(1);
                let moved = put_coords(e, map);
                self.sides_of(of, &super::super::mass::pulled(map, s, k), &moved, k)
            }
            Kind::Product(a, b) => self.producted(a, b, s, e),
        }
    }

    /// 点での値
    pub(in crate::views::measure) fn value_at(&mut self, e: &Expr, at: &[Expr]) -> Result<Mass, String> {
        let here = put_coords(e, at);
        let open = super::settled(&self.x.scalar(&here)?, self.x.params);
        let place = || {
            let v: Vec<String> = at.iter().map(|a| exprs::value(a, self.x.params).map_or("?".into(), super::super::short)).collect();
            if v.len() == 1 { format!("x = {}", v[0]) } else { format!("({})", v.join(", ")) }
        };
        match exprs::value(&open, self.x.params) {
            Some(v) if v.is_finite() => {
                // 1/2 を計算して 0.5 になった値は、分数のまま（小数を書いた式なら、小数のまま）
                let own = |e: &Expr| {
                    let found = std::cell::Cell::new(false);
                    e.rewrite(&|n| {
                        found.set(found.get() || matches!(n, Expr::Num(v) if v.fract() != 0.0));
                        None
                    });
                    found.get()
                };
                let whole = matches!(open, Expr::Num(v) if v.fract() != 0.0) && !own(e) && !at.iter().any(own);
                self.mass(if whole { super::exactly(v) } else { open }, true)
            }
            _ => {
                if let Some(why) = crate::eval::param_error_in(&open, &[], self.x.params) {
                    return Err(why);
                }
                Err(format!("重みのある点 {} で、関数の値がありません", place()))
            }
        }
    }

    // ------------------------------------------------------------ 数直線の密度

    fn on_line(&mut self, f: &Expr, g: &Expr, s: &SetE) -> Result<Sides, String> {
        let sets = Sets::new(self.x.params);
        if sets.countable(s) {
            let listed = crate::relation::enumerate(&sets::opened(s, self.x.params), self.x.params).is_some();
            let zero = if listed { Mass::zero() } else { Mass::zero().noted("可算な集合なので、長さでの積分は 0") };
            return Ok(Sides { total: zero, ..Sides::zero() });
        }
        let h = mul(f.clone(), g.clone());
        let Some(c) = sets.line(s) else {
            if let Some(a) = tail::apart(&sets::resolved(s, self.x.params), self.x.params) {
                return self.apart(&h, &a).map(Sides::one);
            }
            return Err(sets.unknown(s));
        };
        sets.learn(s);
        let mut out = Sides::zero();
        for span in fat(&c.irrational.spans) {
            let ((lo, a), (hi, b)) = (sets.end(span.lo), sets.end(span.hi));
            if !h.uses_var("x") {
                let size = Mass { expr: if span.lo.is_infinite() || span.hi.is_infinite() { num(f64::INFINITY) } else { sub(hi, lo) }, value: span.hi - span.lo, exact: a && b, notes: Vec::new() };
                let height = self.mass(h.clone(), true)?;
                out = out.join(Sides::one(height.times(size)));
                continue;
            }
            let own = self.over_span(&sets, f, g, &h, *span, (lo, hi), a && b)?;
            out = out.join(own);
        }
        if c.mixed() && out.total.value != 0.0 {
            out.total = out.total.noted("有理数の点は可算個なので、積分に関わらない");
        }
        Ok(out)
    }

    /// 開区間 1 つの上の $\int h\,dx$（$h = fg$）の両側
    #[allow(clippy::too_many_arguments)]
    fn over_span(&mut self, sets: &Sets, f: &Expr, g: &Expr, h: &Expr, span: Span, (lo, hi): (Expr, Expr), exact: bool) -> Result<Sides, String> {
        // 段・折れ目で割った区間ごとの多項式なら、割って正確に足す
        if exact {
            let open = quiet_expand(h, self.x.params);
            if let Some((p, m)) = open.and_then(|e| crate::piecewise::between(&e, "x", &lo, &hi, self.x.params)) {
                if let (Some(a), Some(b), Some(c)) = (p.expr(), m.expr(), p.sub(m).and_then(|t| t.expr().map(|e| (e, t.value())))) {
                    let mass = |expr: Expr, value: f64| Mass { expr, value, exact: true, notes: Vec::new() };
                    return Ok(Sides { plus: mass(a, p.value()), minus: mass(b, m.value()), total: mass(c.0, c.1) });
                }
            }
        }
        let here = SetE::Interval { lo: lo.clone(), hi: hi.clone(), lo_open: true, hi_open: true };
        let line = |e: &Expr, r: Rel| sets.line(&cut(&here, e, r, &num(0.0), 1)).map(|c| fat(&c.irrational.spans).copied().collect::<Vec<Span>>());
        // 密度が正なら、符号は f だけで決まる（端の式を解きやすい）
        let steady = !g.uses_var("x") && exprs::value(g, self.x.params).is_some_and(|v| v > 0.0) || g.uses_var("x") && line(g, Rel::Le).is_some_and(|v| v.is_empty());
        let e = if steady { f } else { h };
        let parts = if e.uses_var("x") { line(e, Rel::Gt).zip(line(e, Rel::Lt)) } else { None };
        let constant = steady && !f.uses_var("x");
        let (up, down) = match parts {
            Some(p) => p,
            None if constant => {
                let v = exprs::value(f, self.x.params).unwrap_or(f64::NAN);
                if v == 0.0 {
                    return Ok(Sides::zero());
                }
                if v > 0.0 { (vec![span], Vec::new()) } else { (Vec::new(), vec![span]) }
            }
            None => return self.over_shells(h, span, (lo, hi), exact),
        };
        // 値の無い所があれば、正・負・0 のどれでもない
        self.defined(h, span)?;
        if up.is_empty() && down.is_empty() {
            return Ok(Sides::zero());
        }
        if up.is_empty() || down.is_empty() {
            // 0 の続く所があれば、値のある区間だけで積分する（ℝ の上の 𝟏_{[10,11]} を、広い範囲の積分が見落とさないように）
            let kept = if down.is_empty() { &up } else { &down };
            let hole = kept.first().is_none_or(|s| s.lo > span.lo) || kept.last().is_none_or(|s| s.hi < span.hi) || kept.windows(2).any(|w| w[1].lo > w[0].hi);
            if hole {
                sets.learn(&cut(&here, e, if down.is_empty() { Rel::Gt } else { Rel::Lt }, &num(0.0), 1));
                let sign = if down.is_empty() { 1.0 } else { -1.0 };
                let mut acc = Sides::zero();
                for s in kept.clone() {
                    let ((p, a), (q, b)) = (sets.end(s.lo), sets.end(s.hi));
                    acc = acc.join(Sides::one(self.one_sign(h, s, (p, q), exact && a && b, sign)?));
                }
                return Ok(acc);
            }
            // 符号は 1 つ
            return self.one_sign(h, span, (lo, hi), exact, if down.is_empty() { 1.0 } else { -1.0 }).map(Sides::one);
        }
        sets.learn(&cut(&here, e, Rel::Gt, &num(0.0), 1));
        let mut side = |spans: &[Span], sign: f64| -> Result<Mass, String> {
            let mut acc = Mass::zero();
            for s in spans {
                let ((p, a), (q, b)) = (sets.end(s.lo), sets.end(s.hi));
                acc = acc.plus(absolute(self.one_sign(h, *s, (p, q), exact && a && b, sign)?));
            }
            Ok(acc)
        };
        let (plus, minus) = (side(&up, 1.0)?, side(&down, -1.0)?);
        if plus.value.is_infinite() || minus.value.is_infinite() {
            let total = rough(plus.value - minus.value);
            return Ok(Sides { plus, minus, total });
        }
        // 分けずに積分した形（短い）。両側の差と合わなければ、差のほう
        let apart = add(plus.expr.clone(), flipped(minus.clone()).expr);
        let v = plus.value - minus.value;
        let size = 1.0 + plus.value + minus.value;
        let total = match quiet(|| self.integral(&[("x", lo, hi)], h, exact)) {
            Ok(m) if (m.value - v).abs() <= 1e-8 * size => m,
            _ => Mass { expr: apart, value: v, exact: plus.exact && minus.exact, notes: Vec::new() },
        };
        Ok(Sides { plus, minus, total })
    }

    /// 符号が 1 つの開区間の積分。遠くまで続くか、端で限りなく大きくなるなら、有限か ∞ かを、原始関数の端の極限（厳密値の道）か殻で確かめる
    /// （今までの積分は、$\frac1{x\ln^2x}$ のようにとてもゆっくり落ち着くものを、発散と言うことがある）
    fn one_sign(&mut self, h: &Expr, span: Span, (lo, hi): (Expr, Expr), exact: bool, sign: f64) -> Result<Mass, String> {
        let endless = rough(sign * f64::INFINITY);
        let found = quiet(|| self.integral(&[("x", lo.clone(), hi.clone())], h, exact));
        // 区間の中・端の極（1/x² の 0）は、式の形から分かっている
        let pole = |e: &String| e.contains("の近くで");
        let wild = match &found {
            Ok(m) if m.value.is_infinite() => true,
            Ok(_) => !(span.lo.is_finite() && span.hi.is_finite()) || self.tall(h, span),
            Err(e) if diverges(e) || e.contains("収束するか") => {
                if pole(e) && diverges(e) && !e.contains("収束するか") {
                    return Ok(endless);
                }
                true
            }
            Err(_) => return found,
        };
        if !wild {
            return found;
        }
        let whole = Expr::Binder { op: "int".into(), var: "x".into(), args: vec![lo, hi], body: Box::new(h.clone()) };
        // 端が数値で求めた数（π/2 の小数）なら、厳密値の道は「端の手前まで」の有限の値を答えてしまう
        let proof = if exact { exprs::proof(&whole, self.x.params) } else { exprs::Proof::Unknown };
        match proof {
            exprs::Proof::Value(e) => return if matches!(&found, Ok(m) if m.value.is_finite()) { found } else { self.mass(e, exact) },
            exprs::Proof::Endless => return Ok(endless),
            exprs::Proof::Unknown => {}
        }
        if let Some(m) = self.stretched(h, span, exact) {
            return match found {
                // 今までの積分の値が有限で合っていれば、その式のほうが短い
                Ok(f) if (f.value - m.value).abs() <= 1e-6 * (1.0 + m.value.abs()) => Ok(f),
                _ => Ok(if m.value.is_infinite() { endless } else { m }),
            };
        }
        let open = crate::expand::expand(h, self.x.params)?;
        let prog = Program::compile_with(&open, &["x"], self.x.params)?;
        let (fates, _) = sampled(&prog, span.lo, span.hi);
        match (if sign > 0.0 { fates.0 } else { fates.1 }, found) {
            (Fate::Infinite, Ok(m)) if m.value.is_finite() => Err(unsure()),
            (Fate::Infinite, _) => Ok(endless),
            (_, Ok(m)) if m.value.is_finite() => Ok(m),
            _ => Err(unsure()),
        }
    }

    /// 符号が 1 つの区間を、遠く・端の近くだけ $x=e^u$・$x=a+e^{-u}$ に置き換えて足した値（$\frac1{x\ln^2x}$ は $\frac1{u^2}$ になり、
    /// 行き先が決まる）。決まらなければ `None`
    fn stretched(&mut self, h: &Expr, span: Span, exact: bool) -> Option<Mass> {
        let mid = match (span.lo.is_finite(), span.hi.is_finite()) {
            (true, true) => 0.5 * (span.lo + span.hi),
            (true, false) => span.lo.max(0.0) + 1.0,
            (false, true) => span.hi.min(0.0) - 1.0,
            _ => 1.0,
        };
        let w = (span.hi - span.lo).min(2.0);
        let near = |me: &Self, at: f64| exprs::values(h, "x", &[at, mid], me.x.params).is_none_or(|v| !(v[0].abs() <= 1e3 * v[1].abs().max(1e-12)));
        let u = var("u");
        let mut out = Mass::zero();
        for (end, up) in [(span.lo, false), (span.hi, true)] {
            let inner = if up { 1e-9 } else { -1e-9 };
            if end.is_finite() && !near(self, end - inner * w) {
                let (a, b) = if up { (mid, end) } else { (end, mid) };
                out = out.plus(quiet(|| self.integral(&[("x", num(a), num(b))], h, exact)).ok()?);
                continue;
            }
            let e = |t: Expr| exprs::pow(Expr::Const(crate::parser::Constant::E), t);
            let grown = if end.is_infinite() { e(u.clone()) } else { e(Expr::Neg(Box::new(u.clone()))) };
            let at = match (end.is_infinite(), up) {
                (true, true) => grown.clone(),
                (true, false) => Expr::Neg(Box::new(grown.clone())),
                (false, true) => sub(num(end), grown.clone()),
                (false, false) => add(num(end), grown.clone()),
            };
            let from = if end.is_infinite() { mid.abs().ln() } else { -(mid - end).abs().ln() };
            // 原点をまたぐ [−1, 1] の間は、そのまま
            if end.is_infinite() && (mid > 0.0) != up {
                let edge = end.signum();
                out = out.plus(quiet(|| self.integral(&[("x", num(edge.min(mid)), num(edge.max(mid)))], h, exact)).ok()?);
            }
            let from = if end.is_infinite() && (mid > 0.0) != up { 0.0 } else { from };
            let g = mul(exprs::put(h, "x", &at), grown);
            // 0 でない端のそばは、端からの距離が丸めに埋もれる手前まで（等間隔の殻。べきの大きさなら比は一定）
            let close = end.is_finite() && end != 0.0;
            let edge = |k: i32| from + if close { 2.6 * f64::from(k) } else { 2f64.powi(k) - 1.0 };
            let shells: Vec<f64> = (0..if close { 10 } else { 9 })
                .map_while(|k| {
                    let (a, b) = (edge(k), edge(k + 1));
                    let n = 4096;
                    let us: Vec<f64> = (0..n).map(|i| a + (b - a) * (f64::from(i) + 0.5) / f64::from(n)).collect();
                    let v = exprs::values(&g, "u", &us, self.x.params)?;
                    let s = v.iter().map(|v| v.abs()).sum::<f64>() * (b - a) / f64::from(n);
                    (!s.is_nan()).then_some(s)
                })
                .collect();
            match fate(&shells) {
                Fate::Infinite => return Some(Mass::infinite()),
                Fate::Unknown => return None,
                Fate::Finite(v) => {
                    let m = if close {
                        let (a, b) = if up { (mid, end) } else { (end, mid) };
                        quiet(|| self.integral(&[("x", num(a), num(b))], h, exact)).ok()?
                    } else {
                        quiet(|| self.integral(&[("u", num(from), num(f64::INFINITY))], &g, exact)).ok()?
                    };
                    if (m.value.abs() - v).abs() > 0.02 * (1.0 + v) {
                        return None;
                    }
                    out = out.plus(m);
                }
            }
        }
        // 途中の点 mid・置き換えの端は、丸めた数のことがある
        Some(Mass { exact: false, ..out })
    }

    /// 有界な区間の端の近くで、限りなく大きくなりそうか
    fn tall(&self, h: &Expr, span: Span) -> bool {
        let w = span.hi - span.lo;
        let xs = [span.lo + 1e-9 * w, span.lo + 0.3 * w, span.lo + 0.5 * w, span.lo + 0.7 * w, span.hi - 1e-9 * w];
        let Some(v) = exprs::values(h, "x", &xs, self.x.params) else { return true };
        let usual = v[1..4].iter().map(|v| v.abs()).fold(0.0, f64::max);
        [v[0], v[4]].iter().any(|v| !(v.abs() <= 1e3 * usual.max(1e-12)))
    }

    /// 区間の全部で値があるか（標本で）
    fn defined(&self, h: &Expr, span: Span) -> Result<(), String> {
        let at = |t: f64| match (span.lo.is_finite(), span.hi.is_finite()) {
            (true, true) => span.lo + (span.hi - span.lo) * t,
            (true, false) => span.lo + t / (1.0 - t),
            (false, true) => span.hi - (1.0 - t) / t,
            _ => (2.0 * t - 1.0) / (t * (1.0 - t)),
        };
        let xs: Vec<f64> = (0..256).map(|k| at((f64::from(k) + 0.381_966) / 256.0)).collect();
        let v = exprs::values(h, "x", &xs, self.x.params).ok_or_else(|| self.stray(h, &["x"]))?;
        // 1 点だけの値の無い所（1/x の 0）は、標本に当たらない
        match v.iter().position(|v| v.is_nan()) {
            Some(k) if v.iter().filter(|v| v.is_nan()).count() > 1 => Err(format!("関数の値の無い所があります（x = {} の近く）", super::super::short(xs[k]))),
            _ => Ok(()),
        }
    }

    /// 式が計算できない理由（決まっていない文字など）
    fn stray(&self, e: &Expr, names: &[&str]) -> String {
        let open = crate::expand::expand(e, self.x.params);
        match open {
            Err(e) => e,
            Ok(e) => crate::eval::param_error_in(&e, names, self.x.params).or_else(|| Program::compile_with(&e, names, self.x.params).err()).unwrap_or_else(unsure),
        }
    }

    /// 符号の変わる所が並び切らない区間: 殻の標本で
    fn over_shells(&mut self, h: &Expr, span: Span, (lo, hi): (Expr, Expr), exact: bool) -> Result<Sides, String> {
        let open = crate::expand::expand(h, self.x.params)?;
        let prog = Program::compile_with(&open, &["x"], self.x.params).map_err(|_| self.stray(h, &["x"]))?;
        crate::expand::note_params(prog.used_params());
        self.defined(h, span)?;
        let (fates, seen) = sampled(&prog, span.lo, span.hi);
        if seen[0] != seen[1] {
            return self.one_sign(h, span, (lo, hi), exact, if seen[0] { 1.0 } else { -1.0 }).map(Sides::one);
        }
        from_fates(fates, || quiet(|| self.integral(&[("x", lo, hi)], h, exact)))
    }

    // ------------------------------------------------------------ 平面・空間の密度

    fn on_region(&mut self, h: &Expr, s: &SetE, dim: usize) -> Result<Sides, String> {
        let names = COORDS.get(..dim).ok_or_else(|| format!("{dim} 次元の集合の上の積分は、まだ計算できません"))?;
        if *h == num(0.0) || Sets::new(self.x.params).countable(s) {
            return Ok(Sides::zero());
        }
        if !uses_coords(h, dim) {
            return self.region(h, s, dim).map(Sides::one);
        }
        let set = sets::opened(s, self.x.params);
        let f = sets::flat(&Formula::In(point_of(names), set), names, Rationals::None, self.x.params, 0)?;
        if f == Formula::False {
            return Ok(Sides::zero());
        }
        let open = crate::expand::expand(h, self.x.params)?;
        let prog = Program::compile_with(&open, names, self.x.params).map_err(|_| self.stray(h, names))?;
        let cloud = super::cloud::Cloud::new(&f, names, self.x.params).ok_or_else(|| Sets::new(self.x.params).unknown(s))?;
        let look = cloud.look(&prog);
        if look.missing {
            return Err("関数の値の無い所があります".into());
        }
        let infinite = |e: &str| diverges(e) || e.contains("大きさが ∞ です");
        if !look.plus || !look.minus {
            let sign = if look.plus { 1.0 } else { -1.0 };
            // 限りなく大きくなる所があれば、輪で確かめてから（累次積分は、発散する所を有限の数で通り抜けることがある）
            let fates = cloud.fates(&prog, &look);
            let own = if look.plus { fates.0 } else { fates.1 };
            return match quiet(|| self.region(h, s, dim)) {
                Err(e) if infinite(&e) => Ok(Sides::one(rough(sign * f64::INFINITY))),
                Err(e) if own == Fate::Infinite && (e.contains(UNKNOWN) || e.contains("収束しない")) => Ok(Sides::one(rough(sign * f64::INFINITY))),
                Ok(m) if m.value.is_finite() && own == Fate::Infinite => Err(unsure()),
                m => m.map(Sides::one),
            };
        }
        // 符号が両方ある
        let fates = cloud.fates(&prog, &look);
        if fates.0 == Fate::Infinite || fates.1 == Fate::Infinite || fates.0 == Fate::Unknown || fates.1 == Fate::Unknown {
            return from_fates(fates, || Err(unsure()));
        }
        let total = quiet(|| self.region(h, s, dim))?;
        // 正の部分は、f > 0 の所だけで。その形で積分できなければ max(f, 0) で
        let plus = crate::expand::isolated(|| {
            self.region(h, &cut(s, h, Rel::Gt, &num(0.0), dim), dim).or_else(|_| self.region(&Expr::Call(Func::Max, vec![h.clone(), num(0.0)]), s, dim))
        })
            .ok()
            .filter(|m| m.value.is_finite() && m.value >= total.value - 1e-9 * (1.0 + total.value.abs()));
        let (plus, minus) = match plus {
            Some(p) => {
                let m = (p.value - total.value).max(0.0);
                (p, rough(m))
            }
            // 大きさの数だけが分からない（有限なのは確かめた）
            None => (rough(f64::NAN), rough(f64::NAN)),
        };
        Ok(Sides { plus, minus, total })
    }

    // ------------------------------------------------------------ 和

    /// $\sum_n w(n)\,f(a(n))$（`ranges` は、集合に入る番号の範囲）
    fn listed_terms(&mut self, e: &Expr, n: &str, weight: &Expr, at: &[Expr], ranges: &[(i64, Option<i64>)]) -> Result<Sides, String> {
        let short: i64 = ranges.iter().map(|(a, b)| b.map_or(i64::MAX, |b| b - a + 1)).fold(0, i64::saturating_add);
        if short < LISTED {
            let mut out = Sides::zero();
            for k in ranges.iter().flat_map(|(a, b)| *a..=b.unwrap_or(*a)) {
                let k = num(k as f64);
                let place: Vec<Expr> = at.iter().map(|a| exprs::put(a, n, &k)).collect();
                let w = self.mass(exprs::put(weight, n, &k), true)?;
                out = out.join(Sides::one(self.value_at(e, &place)?).times(w));
            }
            return Ok(out);
        }
        // 番号の式の点での値。有理数かどうかは、点の式の形から
        let here = if !super::asks_rational(self.x, e, at.len())? {
            put_coords(&generic(self.x, e, at.len())?, at)
        } else if at.iter().all(|a| super::rational_terms(a, n)) {
            put_coords(&at_rationals(self.x, e, at.len())?, at)
        } else {
            return Err(format!("{UNKNOWN}（重みのある点が有理数かどうかが決まりません）"));
        };
        let t = mul(weight.clone(), super::settled(&self.x.scalar(&here)?, self.x.params));
        let mut out = Sides::zero();
        for (a, b) in ranges {
            out = out.join(self.terms(&t, n, *a, *b)?);
        }
        Ok(out)
    }

    /// $\sum_{n=a}^b t(n)$ の両側
    fn terms(&mut self, t: &Expr, n: &str, a: i64, b: Option<i64>) -> Result<Sides, String> {
        let sum = |b: f64| Expr::Binder { op: "sum".into(), var: n.into(), args: vec![num(a as f64), num(b)], body: Box::new(t.clone()) };
        if let Some(b) = b {
            let whole = self.mass(sum(b as f64), true)?;
            let abs = Expr::Binder { op: "sum".into(), var: n.into(), args: vec![num(a as f64), num(b as f64)], body: Box::new(exprs::call(Func::Abs, t.clone())) };
            let size = self.mass(abs, true)?.value;
            let (p, m) = (0.5 * (size + whole.value), 0.5 * (size - whole.value));
            let gone = |v: f64| v <= 1e-12 * size;
            return Ok(if gone(m) || gone(p) { Sides::one(whole) } else { Sides { plus: rough(p), minus: rough(m), total: whole } });
        }
        let (fates, seen) = summed(t, n, a, self.x.params).ok_or_else(|| self.stray(t, &[n]))?;
        let whole = |me: &mut Self| quiet(|| me.mass(sum(f64::INFINITY), true));
        if seen[0] != seen[1] {
            let sign = if seen[0] { 1.0 } else { -1.0 };
            let own = if seen[0] { fates.0 } else { fates.1 };
            return match whole(self) {
                Ok(m) if m.value.is_finite() && own != Fate::Infinite => Ok(Sides::one(m)),
                Ok(_) => Err(unsure()),
                Err(_) if own == Fate::Infinite => Ok(Sides::one(rough(sign * f64::INFINITY))),
                Err(e) if diverges(&e) => Err(unsure()),
                Err(e) => Err(e),
            };
        }
        if seen == [false, false] {
            return Ok(Sides::zero());
        }
        from_fates(fates, || whole(self))
    }

    /// 数える測度: $\sum_{p\in s}f(p)$
    fn counted(&mut self, e: &Expr, s: &SetE, dim: usize) -> Result<Sides, String> {
        let s = sets::opened(s, self.x.params);
        let sets = Sets::new(self.x.params);
        // 有限集合（書き並べたものは、書いた式のまま）
        let written = if let SetE::Finite(items) = &s { Some(items.clone()) } else { None };
        if let Some(mut points) = crate::relation::enumerate(&s, self.x.params) {
            let items: Vec<Vec<Expr>> = match written.filter(|_| dim == 1) {
                Some(v) => {
                    let mut kept: Vec<(f64, Expr)> = Vec::new();
                    for e in v {
                        let at = exprs::value(&e, self.x.params).ok_or_else(|| sets.unknown(&s))?;
                        if !kept.iter().any(|k| (k.0 - at).abs() <= 1e-12 * (1.0 + at.abs())) {
                            kept.push((at, e));
                        }
                    }
                    kept.into_iter().map(|k| vec![k.1]).collect()
                }
                None => {
                    points.sort_by(|a, b| a.iter().zip(b).map(|(a, b)| a.total_cmp(b)).find(|o| o.is_ne()).unwrap_or(std::cmp::Ordering::Equal));
                    points.dedup();
                    points.iter().map(|p| p.iter().map(|v| super::exactly(*v)).collect()).collect()
                }
            };
            let mut out = Sides::zero();
            for p in items {
                out = out.join(Sides::one(self.value_at(e, &p)?));
            }
            return Ok(out);
        }
        if dim == 2 {
            // ℕ×ℕ など: 符号が 1 つなら、順に足してよい
            if let Some(sides) = self.sides(&s, 2) {
                return self.double_sum(e, &sides);
            }
        }
        if dim != 1 {
            return Err(sets.unknown(&s));
        }
        // 番号で並べた点 {1/n ∣ n ∈ ℕ}（同じ値が 2 度出ないとき）
        if let Some((n, from, step, at)) = super::numbered_points(&s, &sets, self.x.params) {
            let k = super::letters(e, self.x.params)[0];
            // 番号が 1 つずつ増えるなら、書いた番号のまま（値の式が短い）
            let (at, first) = if step == 1 { (exprs::put(&at, &n, &var(k)), from) } else { (exprs::put(&at, &n, &add(num(from as f64), mul(num(step as f64), var(k)))), 0) };
            return self.listed_terms(e, k, &num(1.0), &[at], &[(first, None)]);
        }
        let c = sets.line(&s).ok_or_else(|| sets.unknown(&s))?;
        let dense = fat(&c.rational.spans).chain(fat(&c.irrational.spans)).next().is_some();
        if !dense {
            // 整数の並びと、離れた点
            let mut out = Sides::zero();
            let mut others: Vec<f64> = c.rational.spans.iter().chain(&c.irrational.spans).map(|s| s.lo).filter(|v| v.fract() != 0.0).collect();
            others.sort_by(f64::total_cmp);
            others.dedup();
            sets.learn(&s);
            for v in others {
                let (at, _) = sets.end(v);
                out = out.join(Sides::one(self.value_at(e, &[at])?));
            }
            let mut ranges = Vec::new();
            for s in &c.whole.spans {
                let (a, b) = super::super::mass::whole_range(s);
                if a > b {
                    continue;
                }
                match (a.is_finite(), b.is_finite()) {
                    (true, true) => ranges.push((false, a as i64, Some(b as i64))),
                    (true, false) => ranges.push((false, a as i64, None)),
                    // 左へ終わりなく続く分は、向きを逆にして足す
                    (false, true) => ranges.push((true, -(b as i64), None)),
                    _ => ranges.extend([(false, 0, None), (true, 1, None)]),
                }
            }
            let n = super::letters(e, self.x.params)[0];
            for (back, a, b) in ranges {
                let at = if back { Expr::Neg(Box::new(var(n))) } else { var(n) };
                out = out.join(self.listed_terms(e, n, &num(1.0), &[at], &[(a, b)])?);
            }
            return Ok(out);
        }
        // 点の詰まった集合: 0 でない所に区間があれば、その側は ∞
        let (rational, irrational) = (at_rationals(self.x, e, 1)?, generic(self.x, e, 1)?);
        let mut far = [false, false];
        let mut few: Vec<f64> = Vec::new();
        for (k, r) in [Rel::Gt, Rel::Lt].into_iter().enumerate() {
            let class = |e: &Expr| if e.uses_var("x") || exprs::value(e, self.x.params) != Some(0.0) { sets.line(&cut(&s, e, r, &num(0.0), 1)) } else { Some(sets::Classes::empty()) };
            let (Some(q), Some(i)) = (class(&rational), class(&irrational)) else { return Err(sets.unknown(&s)) };
            far[k] = fat(&q.rational.spans).chain(fat(&i.irrational.spans)).next().is_some();
            if !far[k] {
                if q.whole.spans.iter().any(|s| s.hi > s.lo) {
                    return Err(sets.unknown(&s));
                }
                few.extend(q.whole.spans.iter().chain(&q.rational.spans).chain(&i.irrational.spans).map(|s| s.lo));
            }
        }
        few.sort_by(f64::total_cmp);
        few.dedup();
        let mut out = Sides::zero();
        for v in few {
            out = out.join(Sides::one(self.value_at(e, &[super::exactly(v)])?));
        }
        for (side, _) in [f64::INFINITY, f64::NEG_INFINITY].into_iter().zip(far).filter(|(_, f)| *f) {
            out = out.join(Sides::one(rough(side)));
        }
        Ok(out)
    }

    /// 整数の範囲 2 つの積の上の和（どの項も同じ符号のときだけ）
    fn double_sum(&mut self, e: &Expr, sides: &[SetE]) -> Result<Sides, String> {
        let sets = Sets::new(self.x.params);
        let mut ranges = Vec::new();
        for s in sides {
            let c = sets.line(s).ok_or_else(|| sets.unknown(s))?;
            let [one] = c.whole.spans.as_slice() else { return Err(sets.unknown(s)) };
            let (a, b) = super::super::mass::whole_range(one);
            if !a.is_finite() || c.rational.spans.iter().any(|s| s.lo.fract() != 0.0 || s.hi > s.lo) {
                return Err(sets.unknown(s));
            }
            ranges.push((a, b));
        }
        let names = [0, 1].map(|k| super::letters(e, self.x.params)[k]);
        let t = self.x.scalar(&put_coords(&at_rationals(self.x, e, 2)?, &names.map(var)))?;
        let prog = Program::compile_with(&t, &names, self.x.params)?;
        let (mut xs, mut ys) = (Vec::new(), Vec::new());
        for i in 0..64 {
            for j in 0..64 {
                xs.push((ranges[0].0 + f64::from(i)).min(ranges[0].1));
                ys.push((ranges[1].0 + f64::from(j)).min(ranges[1].1));
            }
        }
        let mut v = vec![f64::NAN; xs.len()];
        prog.eval_batch_real(&[&xs, &ys], &mut v);
        if v.iter().any(|v| v.is_nan()) || v.iter().any(|v| *v > 0.0) && v.iter().any(|v| *v < 0.0) {
            return Err(format!("{UNKNOWN}（項の符号がそろわない 2 重の和）"));
        }
        let sign = if v.iter().any(|v| *v < 0.0) { -1.0 } else { 1.0 };
        let sum = |name: &str, (a, b): (f64, f64), body: Expr| Expr::Binder { op: "sum".into(), var: name.into(), args: vec![num(a), num(b)], body: Box::new(body) };
        let nested = sum(names[0], ranges[0], sum(names[1], ranges[1], t));
        match self.mass(nested, true) {
            Err(e) if diverges(&e) => Ok(Sides::one(rough(sign * f64::INFINITY))),
            m => m.map(Sides::one),
        }
    }

    // ------------------------------------------------------------ 積

    fn producted(&mut self, a: &Part, b: &Part, s: &SetE, e: &Expr) -> Result<Sides, String> {
        let s = sets::opened(s, self.x.params);
        let swap = |e: &Expr| exprs::put(e, "x", &var("y"));
        if let (Kind::Density(f), Kind::Density(g)) = (&a.kind, &b.kind) {
            // 台の付いた密度どうし: 台の積の上の密度に
            let all = |on: &Option<SetE>| on.clone().unwrap_or(SetE::Numbers('ℝ'));
            let meet = |a: SetE, b: &SetE| SetE::Inter(Box::new(a), Box::new(b.clone()));
            let place = match self.sides(&s, 2) {
                Some(v) => SetE::Product(vec![meet(all(&a.on), &v[0]), meet(all(&b.on), &v[1])]),
                None => meet(SetE::Product(vec![all(&a.on), all(&b.on)]), &s),
            };
            let part = Part { scale: mul(a.scale.clone(), b.scale.clone()), kind: Kind::Density(mul(f.clone(), swap(g))), dim: 2, on: None };
            return self.sides_of(&Measure { parts: vec![part], assumed: None }, &place, e, 2);
        }
        for (p, other, first) in [(a, b, true), (b, a, false)] {
            let points: Vec<(Expr, Expr)> = match &p.kind {
                Kind::Point(at) => vec![(num(1.0), at[0].clone())],
                Kind::Points { n, from, to: Some(to), weight, at } if to - from < LISTED => {
                    (*from..=*to).map(|k| (exprs::put(weight, n, &num(k as f64)), exprs::put(&at[0], n, &num(k as f64)))).collect()
                }
                _ => continue,
            };
            let mut out = Sides::zero();
            for (w, at) in points {
                if let Some(on) = &p.on {
                    if !self.inside(std::slice::from_ref(&at), on)? {
                        continue;
                    }
                }
                // 点で切った断面（残りの座標を x に）
                let place = if first { [at.clone(), var(VAR)] } else { [var(VAR), at.clone()] };
                let slice = SetE::Builder { point: var(VAR), cond: Box::new(Formula::In(Expr::Tuple(place.to_vec()), s.clone())) };
                let rest = if first { put_coords(e, &[at, var("x")]) } else { put_coords(e, &[var("x"), at]) };
                let one = Measure { parts: vec![other.clone()], assumed: None };
                let c = self.mass(mul(p.scale.clone(), w), true)?;
                out = out.join(self.sides_of(&one, &slice, &rest, 1)?.times(c));
            }
            return Ok(out);
        }
        Err(format!("{UNKNOWN}（この積の測度の上の積分は、まだ計算できません）"))
    }

    /// 測度 `m` で、集合 `s` の `e r t` の成り立つ所の大きさ
    pub(crate) fn level(&mut self, m: &Measure, s: &SetE, e: &Expr, r: Rel, t: &Expr, dim: usize) -> Result<Mass, String> {
        let mut out = Mass::zero();
        let holds = |v: f64, t: f64| match r {
            Rel::Gt => v > t,
            Rel::Ge => v >= t,
            Rel::Lt => v < t,
            Rel::Le => v <= t,
            Rel::Eq => v == t,
        };
        for p in &m.parts {
            let on = match &p.on {
                Some(o) => SetE::Inter(Box::new(o.clone()), Box::new(s.clone())),
                None => s.clone(),
            };
            let free = Part { on: None, scale: num(1.0), ..p.clone() };
            let own = match &p.kind {
                Kind::Density(_) => {
                    let e = almost(self.x, e, dim)?;
                    if uses_coords(&e, dim) {
                        self.part(&free, &cut(&on, &e, r, t, dim), dim)?
                    } else {
                        let v = exprs::value(&e, self.x.params).ok_or_else(unsure)?;
                        let t = exprs::value(t, self.x.params).ok_or_else(unsure)?;
                        if holds(v, t) { self.part(&free, &on, dim)? } else { Mass::zero() }
                    }
                }
                Kind::Point(at) => {
                    let t = exprs::value(t, self.x.params).ok_or_else(unsure)?;
                    if self.inside(at, &on)? && holds(self.value_at(e, at)?.value, t) { self.mass(num(1.0), true)? } else { Mass::zero() }
                }
                Kind::Points { n, from, to: Some(to), weight, at } if to - from < LISTED => {
                    let t = exprs::value(t, self.x.params).ok_or_else(unsure)?;
                    let mut terms = Vec::new();
                    for k in *from..=*to {
                        let place: Vec<Expr> = at.iter().map(|a| exprs::put(a, n, &num(k as f64))).collect();
                        if self.inside(&place, &on)? && holds(self.value_at(e, &place)?.value, t) {
                            terms.push(exprs::put(weight, n, &num(k as f64)));
                        }
                    }
                    self.mass(total(terms), true)?
                }
                Kind::Image { map, of } => {
                    let k = of.dim().max(1);
                    let moved = put_coords(e, map);
                    self.level(of, &super::super::mass::pulled(map, &on, k), &moved, r, t, k)?
                }
                _ => {
                    if super::asks_rational(self.x, e, dim)? {
                        return Err(format!("{UNKNOWN}（有理数かどうかで値の変わる関数の、この測度での大きさ）"));
                    }
                    self.part(&free, &cut(&on, &generic(self.x, e, dim)?, r, t, dim), dim)?
                }
            };
            let c = self.mass(p.scale.clone(), true)?;
            out = out.plus(own.times(c));
        }
        Ok(out)
    }
}

#[cfg(test)]
mod tests {
    use super::{fate, Fate};

    #[test]
    fn shells_tell_the_end() {
        let of = |f: &dyn Fn(f64) -> f64| (1..16).map(|k| f(f64::from(k))).collect::<Vec<f64>>();
        // 1/x^p の殻は 2^{(1−p)k}、1/(x ln x) は 1/k、1/(x ln²x) は 1/k²
        assert!(matches!(fate(&of(&|k| 0.5f64.powf(k))), Fate::Finite(_)));
        assert!(matches!(fate(&of(&|k| 2f64.powf(-0.01 * k))), Fate::Finite(_)));
        assert_eq!(fate(&of(&|_| 0.7)), Fate::Infinite);
        assert_eq!(fate(&of(&|k| 2f64.powf(0.5 * k))), Fate::Infinite);
        assert_eq!([fate(&of(&|k| 1.0 / k)), fate(&of(&|k| 1.0 / (k * k)))], [Fate::Unknown; 2]);
        assert_eq!(fate(&of(&|_| 0.0)), Fate::Finite(0.0));
    }
}
