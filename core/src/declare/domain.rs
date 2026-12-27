//! 複素数の媒介変数 $\sigma=p+iq$ の動く範囲（円板・環・帯・扇形・円周など）を、実の媒介変数の長方形から写す式にする。
//!
//! - 条件 $\lvert\sigma\rvert\le2$・$0\le\operatorname{Im}\sigma\le\pi$・$\lvert\sigma-1\rvert<\lvert\sigma+1\rvert$・$\operatorname{Arg}\sigma\le\frac\pi3$ を、
//!   $p, q$ の 2 次式の形で見分ける（[`Cut`]）。文の形では見ないので、$(\operatorname{Re}\sigma)^2+(\operatorname{Im}\sigma)^2\le4$ も円板
//! - 同じ中心の円と偏角だけなら極座標、横と縦の範囲だけなら長方形、縦の線ごとに 1 つの区間なら「下の端 + (上の端 − 下の端) s」。
//!   どれでもなければ、長方形の中の条件の成り立つ所だけに値を付ける（縁は折れ線の近似）
//! - 範囲の行の無い向きは $[-2,2]$ だけを描き、そう書く

use crate::eval::{Params, Program};
use crate::parser::Rel;
use num_complex::Complex64 as C;
use std::f64::consts::{PI, TAU};

/// 範囲の行の無い向きの、描く範囲の半分
pub(super) const REACH: f64 = 2.0;

/// 範囲の条件 1 つ
#[derive(Debug, Clone, PartialEq)]
pub(super) enum Cut {
    /// a ≤ p・p ≤ b
    Left(f64),
    Right(f64),
    /// q ≥ k p + c・q ≤ k p + c
    Above(f64, f64),
    Below(f64, f64),
    /// 中心・半径
    Inside(C, f64),
    Outside(C, f64),
    /// 偏角 ≥・≤
    From(f64),
    To(f64),
    /// 等式: 横の値・縦の値・円周・偏角
    Column(f64),
    Row(f64),
    Circle(C, f64),
    Ray(f64),
    /// ほかの形（`式 ≤ 0`。式の変数は x, y）
    Other(String),
    /// いつも成り立つ・どこでも成り立たない
    Always,
    Never,
}

/// 値の決まる点での式 `text`（変数 x, y）の値
fn sample(text: &str, params: &Params, at: &[[f64; 2]]) -> Option<Vec<f64>> {
    let f = Program::compile_with(&crate::parser::parse(text).ok()?, &["x", "y"], params).ok()?;
    let (xs, ys): (Vec<f64>, Vec<f64>) = at.iter().map(|p| (p[0], p[1])).unzip();
    let mut out = vec![C::new(0.0, 0.0); at.len()];
    f.eval_batch(&[&xs, &ys], &mut out);
    out.iter().map(|v| (v.re.is_finite() && v.im.abs() <= 1e-9 * (1.0 + v.re.abs())).then_some(v.re)).collect()
}

/// 式 `text`（変数 x, y）が 2 次式なら、[x², xy, y², x, y, 1] の係数
fn quadratic(text: &str, params: &Params) -> Option<[f64; 6]> {
    let v = sample(text, params, &[[0.0, 0.0], [1.0, 0.0], [-1.0, 0.0], [0.0, 1.0], [0.0, -1.0], [1.0, 1.0]])?;
    let (c, a, b) = (v[0], (v[1] + v[2]) / 2.0 - v[0], (v[3] + v[4]) / 2.0 - v[0]);
    let (d, e) = ((v[1] - v[2]) / 2.0, (v[3] - v[4]) / 2.0);
    let mut k = [a, v[5] - a - b - c - d - e, b, d, e, c];
    // 引き算の丸めの残り
    let size = k.iter().map(|c| c.abs()).fold(0.0, f64::max);
    k.iter_mut().filter(|c| c.abs() < 1e-13 * size).for_each(|c| *c = 0.0);
    let points: Vec<[f64; 2]> = (1..=16).map(|j| [(j as f64 * 0.618_033_988_7).fract() * 7.0 - 3.3, (j as f64 * 0.414_213_562_3).fract() * 6.0 - 2.7]).collect();
    let fits = sample(text, params, &points)?.iter().zip(&points).all(|(v, [x, y])| {
        let t = [k[0] * x * x, k[1] * x * y, k[2] * y * y, k[3] * x, k[4] * y, k[5]];
        (v - t.iter().sum::<f64>()).abs() <= 1e-9 * (1.0 + t.iter().map(|t| t.abs()).sum::<f64>())
    });
    fits.then_some(k)
}

/// 条件 `gap ≤ 0`（等式なら `gap = 0`）。`gap` の変数は x = Re σ, y = Im σ
pub(super) fn cut(gap: &str, equal: bool, params: &Params) -> Cut {
    let other = || Cut::Other(gap.to_string());
    let Some([a, b, c, d, e, g]) = quadratic(gap, params) else { return other() };
    let size = a.abs().max(c.abs());
    if a == 0.0 && b == 0.0 && c == 0.0 {
        return match (d == 0.0, e == 0.0) {
            (true, true) => if if equal { g == 0.0 } else { g <= 0.0 } { Cut::Always } else { Cut::Never },
            (false, true) if equal => Cut::Column(-g / d),
            (false, true) if d > 0.0 => Cut::Right(-g / d),
            (false, true) => Cut::Left(-g / d),
            (true, false) if equal => Cut::Row(-g / e),
            (false, false) if equal => other(),
            _ if e > 0.0 => Cut::Below(-d / e, -g / e),
            _ => Cut::Above(-d / e, -g / e),
        };
    }
    if b.abs() > 1e-12 * size || (a - c).abs() > 1e-12 * size {
        return other();
    }
    let center = C::new(-d / (2.0 * a), -e / (2.0 * a));
    let mut square = center.norm_sqr() - g / a;
    // 半径 0 の円の丸め
    if square.abs() < 1e-14 * (1.0 + center.norm_sqr()) {
        square = 0.0;
    }
    match (square < 0.0, a > 0.0) {
        (true, true) => Cut::Never,
        (true, false) => if equal { Cut::Never } else { Cut::Always },
        _ if equal => Cut::Circle(center, square.sqrt()),
        (false, true) => Cut::Inside(center, square.sqrt()),
        (false, false) => Cut::Outside(center, square.sqrt()),
    }
}

/// 偏角の条件 $\operatorname{Arg}\sigma$ `rel` `v`
pub(super) fn angle(rel: Rel, v: f64) -> Cut {
    match rel {
        Rel::Eq if v > PI + 1e-12 || v <= -PI => Cut::Never,
        Rel::Eq => Cut::Ray(v),
        Rel::Lt | Rel::Le if v <= -PI => Cut::Never,
        Rel::Lt | Rel::Le => Cut::To(v.min(PI)),
        _ if v > PI + 1e-12 => Cut::Never,
        _ => Cut::From(v.max(-PI)),
    }
}

/// 縦の線ごとの端: 直線 k p + c か、円の下・上の半分（符号 −1・1）
#[derive(Debug, Clone, Copy, PartialEq)]
enum End {
    Line(f64, f64),
    Arc(C, f64, f64),
}

impl End {
    fn at(&self, p: f64) -> f64 {
        match self {
            End::Line(k, c) => k * p + c,
            End::Arc(o, r, s) => o.im + s * (r * r - (p - o.re).powi(2)).max(0.0).sqrt(),
        }
    }

    fn text(&self, p: &str) -> String {
        match self {
            End::Line(k, c) if *k == 0.0 => num(*c),
            End::Line(k, c) => format!("({}*{p}+{})", num(*k), num(*c)),
            End::Arc(o, r, s) => format!("({}{}sqrt(max(0,{}-({p}-{})^(2))))", num(o.im), if *s < 0.0 { "-" } else { "+" }, num(r * r), num(o.re)),
        }
    }
}

/// 数を式の文に
pub(super) fn num(v: f64) -> String {
    if v < 0.0 { format!("({v})") } else { format!("{}", v + 0.0) }
}

#[derive(Debug, Clone)]
enum Shape {
    /// 横・縦（1 つだけ動くこともある）
    Rect,
    /// 中心と、大きさ・偏角の順
    Polar(C),
    /// 縦の線ごとに、下の端（一番大きいもの）と上の端（一番小さいもの）の間
    Fiber(Vec<End>, Vec<End>),
}

/// 実の媒介変数の長方形から σ への写し方
#[derive(Debug, Clone)]
pub(super) struct Chart {
    shape: Shape,
    /// 2 つの向き（横・縦、または大きさ・偏角）の [下の端, 上の端]。等しければ、その向きには動かない
    pub range: [[f64; 2]; 2],
    /// 長方形の中で、さらに満たす条件（式 ≤ 0。変数は x, y）
    pub guard: Vec<String>,
    /// 範囲の行に無くて、自分で決めた範囲の文
    pub chosen: Vec<String>,
}

/// 端を文に（丸めた数で）
pub(super) fn told(v: f64) -> String {
    for (n, name) in [(PI, "π"), (PI / 2.0, "π/2"), (PI / 3.0, "π/3"), (PI / 4.0, "π/4"), (PI / 6.0, "π/6"), (TAU, "2π")] {
        if (v.abs() - n).abs() < 1e-12 {
            return format!("{}{name}", if v < 0.0 { "−" } else { "" });
        }
    }
    crate::equation::format_number((v * 1e6).round() / 1e6).replace('-', "−")
}

impl Chart {
    /// 条件の全部を満たす σ の範囲。点が無ければ None。`face` は文字の見た目
    pub fn new(cuts: &[Cut], face: &str) -> Result<Option<Chart>, String> {
        let cuts: Vec<Cut> = cuts.iter().filter(|c| **c != Cut::Always).cloned().collect();
        if cuts.contains(&Cut::Never) {
            return Ok(None);
        }
        let equal = |c: &&Cut| matches!(c, Cut::Column(_) | Cut::Row(_) | Cut::Circle(..) | Cut::Ray(_));
        if cuts.iter().filter(equal).count() > 1 {
            return Err(format!("{face} の等式の条件が 2 つ以上あるので、{face} の動く曲線を決められません。1 つにしてください"));
        }
        if let Some(c) = Self::polar(&cuts, face) {
            return Ok(c);
        }
        if cuts.iter().any(|c| equal(&c) && !matches!(c, Cut::Column(_) | Cut::Row(_))) {
            return Err(format!("{face} の円周・半直線と、ほかの形の条件を一緒にした範囲は、まだ描けません。円周と偏角の範囲（|{face}| = 1, 0 ≤ Arg {face} ≤ π）で書いてください"));
        }
        if let Some(c) = Self::rect(&cuts, face) {
            return Ok(c);
        }
        if cuts.iter().any(|c| equal(&c)) {
            return Err(format!("{face} の直線と、横・縦の範囲のほかの条件を一緒にした範囲は、まだ描けません"));
        }
        Ok(Some(match Self::fiber(&cuts, face) {
            Some(Some(c)) => c,
            Some(None) => return Ok(None),
            None => Self::masked(&cuts, face),
        }))
    }

    /// 同じ中心の円と偏角だけの範囲。この形でなければ None、点が無ければ Some(None)
    fn polar(cuts: &[Cut], face: &str) -> Option<Option<Chart>> {
        let (mut center, mut r, mut t, mut turned) = (None, [None::<f64>, None], [-PI, PI], false);
        for c in cuts {
            let (at, lo, hi) = match c {
                Cut::Inside(o, r) => (*o, None, Some(*r)),
                Cut::Outside(o, r) => (*o, Some(*r), None),
                Cut::Circle(o, r) => (*o, Some(*r), Some(*r)),
                Cut::From(_) | Cut::To(_) | Cut::Ray(_) => {
                    turned = true;
                    match c {
                        Cut::From(a) => t[0] = t[0].max(*a),
                        Cut::To(a) => t[1] = t[1].min(*a),
                        Cut::Ray(a) => t = [t[0].max(*a), t[1].min(*a)],
                        _ => {}
                    }
                    (C::new(0.0, 0.0), None, None)
                }
                _ => return None,
            };
            if *center.get_or_insert(at) != at {
                return None;
            }
            r = narrow(r, lo, hi);
        }
        let center = center?;
        let lo = r[0].unwrap_or(0.0);
        let hi = r[1].unwrap_or(lo + REACH);
        if lo > hi || t[0] > t[1] {
            return Some(None);
        }
        let size = if center == C::new(0.0, 0.0) { format!("|{face}|") } else { format!("|{face} − ({})|", point(center)) };
        let chosen = if r[1].is_none() { vec![format!("{size} ≤ {}", told(hi))] } else { Vec::new() };
        let range = [[lo, hi], if turned { t } else { [0.0, TAU] }];
        Some(Some(Chart { shape: Shape::Polar(center), range, guard: Vec::new(), chosen }))
    }

    /// 横と縦の範囲だけ（条件が無いときも）
    fn rect(cuts: &[Cut], face: &str) -> Option<Option<Chart>> {
        let mut b = [[None::<f64>; 2]; 2];
        for c in cuts {
            let (k, lo, hi) = match c {
                Cut::Left(a) => (0, Some(*a), None),
                Cut::Right(a) => (0, None, Some(*a)),
                Cut::Above(k, c) if *k == 0.0 => (1, Some(*c), None),
                Cut::Below(k, c) if *k == 0.0 => (1, None, Some(*c)),
                Cut::Column(a) => (0, Some(*a), Some(*a)),
                Cut::Row(a) => (1, Some(*a), Some(*a)),
                _ => return None,
            };
            b[k] = narrow(b[k], lo, hi);
        }
        let mut chosen = Vec::new();
        let range = [0, 1].map(|k| filled(b[k], [format!("Re {face}"), format!("Im {face}")][k].as_str(), &mut chosen));
        Some(range.iter().all(|r| r[0] <= r[1]).then_some(Chart { shape: Shape::Rect, range, guard: Vec::new(), chosen }))
    }

    /// 縦の線ごとに 1 つの区間になる範囲
    fn fiber(cuts: &[Cut], face: &str) -> Option<Option<Chart>> {
        let (mut lo, mut hi, mut p) = (Vec::new(), Vec::new(), [None::<f64>; 2]);
        let mut put = |a: Option<f64>, b: Option<f64>| p = narrow(p, a, b);
        for c in cuts {
            match c {
                Cut::Left(a) => put(Some(*a), None),
                Cut::Right(a) => put(None, Some(*a)),
                Cut::Above(k, c) => lo.push(End::Line(*k, *c)),
                Cut::Below(k, c) => hi.push(End::Line(*k, *c)),
                Cut::Inside(o, r) => {
                    put(Some(o.re - r), Some(o.re + r));
                    lo.push(End::Arc(*o, *r, -1.0));
                    hi.push(End::Arc(*o, *r, 1.0));
                }
                // 円の外は、中心より上（下）だけの範囲なら、円の上（下）の半分の先
                Cut::Outside(o, r) => {
                    if cuts.iter().any(|c| matches!(c, Cut::Above(k, c) if *k == 0.0 && *c >= o.im)) {
                        lo.push(End::Arc(*o, *r, 1.0));
                    } else if cuts.iter().any(|c| matches!(c, Cut::Below(k, c) if *k == 0.0 && *c <= o.im)) {
                        hi.push(End::Arc(*o, *r, -1.0));
                    } else {
                        return None;
                    }
                }
                _ => return None,
            }
        }
        let mut chosen = Vec::new();
        let p = filled(p, &format!("Re {face}"), &mut chosen);
        if p[0] > p[1] {
            return Some(None);
        }
        const STEPS: usize = 4000;
        let at = |k: usize| p[0] + (p[1] - p[0]) * k as f64 / STEPS as f64;
        let top = |v: &[End], p: f64| v.iter().map(|e| e.at(p)).fold(f64::NEG_INFINITY, f64::max);
        let low = |v: &[End], p: f64| v.iter().map(|e| e.at(p)).fold(f64::INFINITY, f64::min);
        let im = format!("Im {face}");
        if lo.is_empty() && hi.is_empty() {
            (lo, hi) = (vec![End::Line(0.0, -REACH)], vec![End::Line(0.0, REACH)]);
            chosen.push(format!("|{im}| ≤ {}", told(REACH)));
        } else if hi.is_empty() {
            let c = (0..=STEPS).map(|k| top(&lo, at(k))).fold(f64::NEG_INFINITY, f64::max) + REACH;
            hi.push(End::Line(0.0, c));
            chosen.push(format!("{im} ≤ {}", told(c)));
        } else if lo.is_empty() {
            let c = (0..=STEPS).map(|k| low(&hi, at(k))).fold(f64::INFINITY, f64::min) - REACH;
            lo.push(End::Line(0.0, c));
            chosen.push(format!("{im} ≥ {}", told(c)));
        }
        // 下の端 ≤ 上の端 の所が 1 つの区間か
        let open = |p: f64| low(&hi, p) - top(&lo, p) >= 0.0;
        let good: Vec<usize> = (0..=STEPS).filter(|&k| open(at(k))).collect();
        let (first, last) = (*good.first()?, *good.last()?);
        if last - first + 1 != good.len() {
            return None;
        }
        let edge = |inside: usize, outside: Option<usize>| {
            let Some(o) = outside else { return at(inside) };
            let (mut a, mut b) = (at(inside), at(o));
            for _ in 0..60 {
                let m = (a + b) / 2.0;
                if open(m) { a = m } else { b = m }
            }
            a
        };
        let p = [edge(first, first.checked_sub(1)), edge(last, (last < STEPS).then_some(last + 1))];
        Some(Some(Chart { shape: Shape::Fiber(lo, hi), range: [p, [0.0, 1.0]], guard: Vec::new(), chosen }))
    }

    /// 条件を囲む長方形と、条件そのもの
    fn masked(cuts: &[Cut], face: &str) -> Chart {
        let mut b = [[None::<f64>; 2]; 2];
        let mut put = |k: usize, lo: Option<f64>, hi: Option<f64>| b[k] = narrow(b[k], lo, hi);
        let mut guard = Vec::new();
        for c in cuts {
            match c {
                Cut::Left(a) => put(0, Some(*a), None),
                Cut::Right(a) => put(0, None, Some(*a)),
                Cut::Above(k, c) if *k == 0.0 => put(1, Some(*c), None),
                Cut::Below(k, c) if *k == 0.0 => put(1, None, Some(*c)),
                Cut::Above(k, c) => guard.push(format!("{}*x+{}-y", num(*k), num(*c))),
                Cut::Below(k, c) => guard.push(format!("y-{}*x-{}", num(*k), num(*c))),
                Cut::Inside(o, r) => {
                    put(0, Some(o.re - r), Some(o.re + r));
                    put(1, Some(o.im - r), Some(o.im + r));
                    guard.push(format!("(x-{})^(2)+(y-{})^(2)-{}", num(o.re), num(o.im), num(r * r)));
                }
                Cut::Outside(o, r) => guard.push(format!("{}-(x-{})^(2)-(y-{})^(2)", num(r * r), num(o.re), num(o.im))),
                Cut::From(a) => guard.push(format!("{}-arg(x+i*y)", num(*a))),
                Cut::To(a) => guard.push(format!("arg(x+i*y)-{}", num(*a))),
                Cut::Other(g) => guard.push(g.clone()),
                _ => {}
            }
        }
        let mut chosen = Vec::new();
        let range = [0, 1].map(|k| filled(b[k], [format!("Re {face}"), format!("Im {face}")][k].as_str(), &mut chosen));
        // 向きが逆なら点が無い（条件どうしが食い違う）。式の値で空になる
        let range = range.map(|[a, b]| [a.min(b), a.max(b)]);
        Chart { shape: Shape::Rect, range, guard, chosen }
    }

    /// 2 つの向きのうち、動くもの
    pub fn moving(&self) -> Vec<usize> {
        (0..2).filter(|&k| self.range[k][0] < self.range[k][1]).collect()
    }

    /// σ の実部と虚部の文。`names` は 2 つの向きの媒介変数の名前（動かない向きは、その値の文）
    pub fn text(&self, names: [&str; 2]) -> [String; 2] {
        let [a, b] = names;
        match &self.shape {
            Shape::Rect => [a.into(), b.into()],
            Shape::Polar(o) => {
                let add = |c: f64, f: &str| if c == 0.0 { format!("({a}*{f}({b}))") } else { format!("({}+{a}*{f}({b}))", num(c)) };
                [add(o.re, "cos"), add(o.im, "sin")]
            }
            Shape::Fiber(lo, hi) => {
                let all = |v: &[End], f: &str| if let [e] = v { e.text(a) } else { format!("{f}({})", v.iter().map(|e| e.text(a)).collect::<Vec<_>>().join(",")) };
                let (lo, hi) = (all(lo, "max"), all(hi, "min"));
                [a.into(), format!("({lo}+({hi}-{lo})*{b})")]
            }
        }
    }

    fn ends(lo: &[End], hi: &[End], p: f64) -> (f64, f64) {
        (lo.iter().map(|e| e.at(p)).fold(f64::NEG_INFINITY, f64::max), hi.iter().map(|e| e.at(p)).fold(f64::INFINITY, f64::min))
    }

    /// 2 つの向きの値での σ
    pub fn at(&self, a: f64, b: f64) -> C {
        match &self.shape {
            Shape::Rect => C::new(a, b),
            Shape::Polar(o) => o + C::from_polar(a, b),
            Shape::Fiber(lo, hi) => {
                let (l, h) = Self::ends(lo, hi, a);
                C::new(a, l + (h - l) * b)
            }
        }
    }

    /// σ になる 2 つの向きの値の全部（範囲の中。端の丸めは許す）
    pub fn back(&self, s: C) -> Vec<[f64; 2]> {
        let near = |k: usize, v: f64| {
            let [a, b] = self.range[k];
            let e = 1e-9 * (1.0 + a.abs().max(b.abs()));
            v >= a - e && v <= b + e
        };
        let all: Vec<[f64; 2]> = match &self.shape {
            Shape::Rect => vec![[s.re, s.im]],
            Shape::Polar(o) => {
                let d = s - o;
                if d.norm() < 1e-14 { vec![[0.0, self.range[1][0]]] } else { (-1..=1).map(|k| [d.norm(), d.arg() + TAU * k as f64]).collect() }
            }
            Shape::Fiber(lo, hi) => {
                let (l, h) = Self::ends(lo, hi, s.re);
                vec![[s.re, if h > l { (s.im - l) / (h - l) } else if (s.im - l).abs() < 1e-9 { 0.0 } else { f64::NAN }]]
            }
        };
        all.into_iter().filter(|v| near(0, v[0]) && near(1, v[1])).collect()
    }

    /// σ がこの範囲の点か（`params` は、条件の中のスライダー）
    pub fn has(&self, s: C, params: &Params) -> bool {
        !self.back(s).is_empty() && self.guard.iter().all(|g| sample(g, params, &[[s.re, s.im]]).is_some_and(|v| v[0] <= 1e-9))
    }

    /// 範囲を囲む長方形 [横の下, 上, 縦の下, 上]
    pub fn bounds(&self) -> [f64; 4] {
        match &self.shape {
            Shape::Rect => [self.range[0][0], self.range[0][1], self.range[1][0], self.range[1][1]],
            Shape::Polar(o) => {
                let r = self.range[0][1];
                [o.re - r, o.re + r, o.im - r, o.im + r]
            }
            Shape::Fiber(lo, hi) => {
                let [a, b] = self.range[0];
                let ends = (0..=400).map(|k| Self::ends(lo, hi, a + (b - a) * k as f64 / 400.0));
                let (l, h) = ends.fold((f64::INFINITY, f64::NEG_INFINITY), |(l, h), (x, y)| (l.min(x), h.max(y)));
                [a, b, l - 1e-3 * (h - l), h + 1e-3 * (h - l)]
            }
        }
    }

    /// 0 を中心に回しても変わらない範囲か（円板・環）
    pub fn round(&self) -> bool {
        matches!(&self.shape, Shape::Polar(o) if o.norm() == 0.0) && self.range[1] == [0.0, TAU]
    }

    /// 0 について対称な範囲か（回して変わらない範囲と、真ん中が 0 の長方形）
    pub fn even(&self) -> bool {
        self.guard.is_empty() && (self.round() || matches!(self.shape, Shape::Rect) && self.range.iter().all(|r| r[0] == -r[1]))
    }
}

/// 区間の端を、内側へ寄せる
fn narrow(r: [Option<f64>; 2], lo: Option<f64>, hi: Option<f64>) -> [Option<f64>; 2] {
    let pick = |a: Option<f64>, b: Option<f64>, f: fn(f64, f64) -> f64| match (a, b) {
        (Some(a), Some(b)) => Some(f(a, b)),
        (a, b) => a.or(b),
    };
    [pick(r[0], lo, f64::max), pick(r[1], hi, f64::min)]
}

/// 決まっていない端を、描く範囲で埋める
fn filled(b: [Option<f64>; 2], face: &str, chosen: &mut Vec<String>) -> [f64; 2] {
    match b {
        [Some(a), Some(b)] => [a, b],
        [Some(a), None] => {
            let b = REACH.max(a + REACH);
            chosen.push(format!("{face} ≤ {}", told(b)));
            [a, b]
        }
        [None, Some(b)] => {
            let a = (-REACH).min(b - REACH);
            chosen.push(format!("{face} ≥ {}", told(a)));
            [a, b]
        }
        _ => {
            chosen.push(format!("|{face}| ≤ {}", told(REACH)));
            [-REACH, REACH]
        }
    }
}

/// 複素数を文に（1 + 2i）
pub(super) fn point(c: C) -> String {
    let tidy = |v: f64| if v.abs() < 1e-12 { 0.0 } else { v };
    let (re, im) = (tidy(c.re), tidy(c.im));
    let i = |v: f64| if v == 1.0 { "i".to_string() } else { format!("{}i", told(v)) };
    match (re == 0.0, im == 0.0) {
        (_, true) => told(re),
        (true, false) if im < 0.0 => format!("−{}", i(-im)),
        (true, false) => i(im),
        _ if im < 0.0 => format!("{} − {}", told(re), i(-im)),
        _ => format!("{} + {}", told(re), i(im)),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn read(gap: &str) -> Cut {
        cut(gap, false, &Params::new())
    }

    fn chart(gaps: &[&str]) -> Option<Chart> {
        Chart::new(&gaps.iter().map(|g| read(g)).collect::<Vec<_>>(), "σ").unwrap()
    }

    #[test]
    fn cuts_are_read_from_the_values() {
        assert_eq!(read("x^(2)+y^(2)-4"), Cut::Inside(C::new(0.0, 0.0), 2.0));
        assert_eq!(read("1-x^(2)-y^(2)"), Cut::Outside(C::new(0.0, 0.0), 1.0));
        assert_eq!(read("(x-1)^(2)+y^(2)-(x+1)^(2)-y^(2)"), Cut::Left(0.0));
        assert_eq!(read("-y"), Cut::Above(0.0, 0.0));
        assert_eq!(read("x+y-1"), Cut::Below(-1.0, 1.0));
        assert_eq!(read("x^(2)+y^(2)+1"), Cut::Never);
        assert_eq!(read("-1-x^(2)-y^(2)"), Cut::Always);
        assert_eq!(read("x^(2)-y^(2)"), Cut::Other("x^(2)-y^(2)".into()));
    }

    #[test]
    fn a_half_disc_is_exact_and_the_ring_keeps_its_hole() {
        // |σ| ≤ 2, Im σ ≥ 0: 面積 2π
        let half = chart(&["x^(2)+y^(2)-4", "-y"]).unwrap();
        assert!(half.guard.is_empty());
        for k in 0..=20 {
            let (a, b) = (half.at(-2.0 + 0.2 * f64::from(k), 0.0), half.at(-2.0 + 0.2 * f64::from(k), 1.0));
            assert!(a.im.abs() < 1e-9 && (b.norm() - 2.0).abs() < 1e-9, "{a} {b}");
        }
        let ring = chart(&["x^(2)+y^(2)-4", "1-x^(2)-y^(2)"]).unwrap();
        assert_eq!(ring.range, [[1.0, 2.0], [0.0, TAU]]);
        assert!(!ring.has(C::new(0.5, 0.0), &Params::new()) && ring.has(C::new(0.0, -1.5), &Params::new()));
        assert!(chart(&["x^(2)+y^(2)-1", "4-x^(2)-y^(2)"]).is_none());
    }

    #[test]
    fn the_modular_domain_starts_on_the_circle() {
        // |τ| ≥ 1, |Re τ| ≤ 1/2, Im τ > 0
        let c = chart(&["1-x^(2)-y^(2)", "x-0.5", "-x-0.5", "-y"]).unwrap();
        assert!(c.guard.is_empty());
        assert!((c.at(0.0, 0.0) - C::new(0.0, 1.0)).norm() < 1e-9);
        assert!((c.at(0.5, 0.0) - C::new(0.5, 0.75_f64.sqrt())).norm() < 1e-9);
        assert_eq!(c.chosen.len(), 1);
    }

    #[test]
    fn a_shape_with_two_pieces_on_a_line_is_masked() {
        // 1 ≤ |σ| と |σ − 1| ≤ 2: 中心の違う円
        let c = chart(&["1-x^(2)-y^(2)", "(x-1)^(2)+y^(2)-4"]).unwrap();
        assert_eq!(c.guard.len(), 2);
        assert!(!c.has(C::new(0.0, 0.0), &Params::new()) && c.has(C::new(2.5, 0.0), &Params::new()));
    }

    #[test]
    fn back_finds_both_ends_of_the_turn() {
        let c = chart(&["x^(2)+y^(2)-4"]).unwrap();
        assert_eq!(c.back(C::new(1.0, 0.0)).len(), 2);
        assert_eq!(c.back(C::new(0.0, 1.0)).len(), 1);
        assert!(c.back(C::new(2.0, 2.0)).is_empty());
    }
}
