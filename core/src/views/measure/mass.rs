//! 測度の値と、集合の大きさ $\mu(A)$ の計算（文書 28 の 2.6）。
//!
//! 測度 [`Measure`] は部分 [`Part`] の和: 密度（$g(x)\,dx$。ルベーグ測度は $g = 1$）・点の重み（1 つ・番号の列）・数える測度・分布関数で決めたもの・
//! 写した測度・積。部分ごとに大きさ [`Mass`] を出して足す。大きさは**計算できる式**（$\frac{5\pi}6 - \frac\pi6$・$\int_0^1 e^{-x}dx$・
//! $\sum_{n=1}^4 2^{-n}$）で持つので、値の欄は数値で、厳密値の欄は同じ式から厳密値の道で答える

use super::exprs::{self, add, div, mul, num, pow, sub, total, var};
use super::sets::{self, point_of, Classes, Rationals, Sets, UNKNOWN, VAR};
use super::tail::{self, Apart};
use crate::belongs::Answer;
use crate::expand::{Expander, Val};
use crate::line_set::Span;
use crate::parser::{Chain, Expr, Formula, Rel, SetE};

/// 座標の名前（密度の式の変数）
pub const COORDS: [&str; 3] = ["x", "y", "z"];
/// 直積の積分を、箱ごとの累次積分にする箱の数の上限（これより多ければ、今までの重積分の道）
const BOXES: usize = 16;
/// 1 つずつ書き並べる項の数（これより多ければ Σ の式のまま）
pub(super) const LISTED: i64 = 64;
/// 分布関数の跳びを調べる、近づき方の段
const STEPS: std::ops::RangeInclusive<i32> = 10..=36;

/// 測度の部分の種類
#[derive(Debug, Clone)]
pub enum Kind {
    /// 密度（変数は [`COORDS`]。どの次元でも同じ長さ・面積・体積なら 1）
    Density(Expr),
    /// 点の重み
    Point(Vec<Expr>),
    /// 番号の列の点の重み $\sum_n$ `weight` $\cdot\,\delta_{\text{at}}$（`to` が None なら ∞ まで）
    Points { n: String, from: i64, to: Option<i64>, weight: Expr, at: Vec<Expr> },
    /// 数える測度
    Count,
    /// 分布関数: 区間の大きさの式 `size`（変数 `ends` の 2 つが端。`open` は、その区間の左・右の端を含まないか）
    Cdf { ends: [String; 2], size: Expr, open: [bool; 2] },
    /// 関数の増分 $w\,dF$（`f` は展開した $x$ の式。測る集合が決まってから、密度と点の重みに分ける。[`super::increment`]）
    Increment { name: String, f: Expr, weight: Expr },
    /// 自己相似な測度（カントール関数の増分など）に `weight` を掛けたもの。`maps` は写し $rt+b$ と重み $p$ の組（[`super::selfsimilar`]）
    Similar { name: String, maps: Vec<super::selfsimilar::Fold>, weight: Expr },
    /// 写した測度: 写像の成分（変数は [`COORDS`]）と、もとの測度
    Image { map: Vec<Expr>, of: Box<Measure> },
    /// 積 $\mu \times \nu$（密度どうし・点どうしは、密度・点に直してある）
    Product(Box<Part>, Box<Part>),
}

/// 測度の部分 1 つ: `scale` 倍して、集合 `on` に制限したもの
#[derive(Debug, Clone)]
pub struct Part {
    pub scale: Expr,
    pub kind: Kind,
    /// 次元（0 は、測る集合に合わせる: λ・数える測度）
    pub dim: usize,
    pub on: Option<SetE>,
}

/// 測度
#[derive(Debug, Clone, Default)]
pub struct Measure {
    pub parts: Vec<Part>,
    /// 決めていない μ・λ・m を長さ・面積で読んだときの、その名前
    pub assumed: Option<String>,
}

impl Part {
    pub fn new(kind: Kind, dim: usize) -> Part {
        Part { scale: num(1.0), kind, dim, on: None }
    }

    /// 集合への制限
    pub(super) fn within(mut self, s: &SetE) -> Part {
        self.on = Some(meet(s, self.on.as_ref()));
        self
    }
}

impl Measure {
    pub fn of(kind: Kind, dim: usize) -> Measure {
        Measure { parts: vec![Part::new(kind, dim)], assumed: None }
    }

    /// 長さ・面積・体積（ルベーグ測度）
    pub fn lebesgue() -> Measure {
        Measure::of(Kind::Density(num(1.0)), 0)
    }

    /// 次元（決まっていなければ 0）
    pub fn dim(&self) -> usize {
        self.parts.iter().map(|p| p.dim).max().unwrap_or(0)
    }

    pub fn scaled(mut self, c: &Expr) -> Measure {
        for p in &mut self.parts {
            p.scale = mul(c.clone(), p.scale.clone());
        }
        self
    }

    pub fn plus(mut self, o: Measure) -> Measure {
        self.parts.extend(o.parts);
        self.assumed = self.assumed.or(o.assumed);
        self
    }

    /// 集合への制限
    pub fn on(mut self, s: &SetE) -> Measure {
        for p in &mut self.parts {
            p.on = Some(meet(s, p.on.as_ref()));
        }
        self
    }
}

fn meet(s: &SetE, on: Option<&SetE>) -> SetE {
    match on {
        Some(o) => SetE::Inter(Box::new(o.clone()), Box::new(s.clone())),
        None => s.clone(),
    }
}

/// 集合の大きさ
#[derive(Debug, Clone)]
pub struct Mass {
    /// 値の式（厳密値の道にも渡せる形）
    pub expr: Expr,
    pub value: f64,
    /// 式がちょうどの値か（偽なら、数値で求めた端・数値で切った和を使っている）
    pub exact: bool,
    /// 知らせる文
    pub notes: Vec<String>,
}

impl Mass {
    pub(super) fn zero() -> Mass {
        Mass { expr: num(0.0), value: 0.0, exact: true, notes: Vec::new() }
    }

    pub(super) fn infinite() -> Mass {
        Mass { expr: num(f64::INFINITY), value: f64::INFINITY, ..Mass::zero() }
    }

    pub(super) fn noted(mut self, note: impl Into<String>) -> Mass {
        self.notes.push(note.into());
        self
    }

    pub(super) fn plus(mut self, o: Mass) -> Mass {
        self.value += o.value;
        self.expr = if self.value.is_infinite() { num(self.value) } else { add(self.expr, o.expr) };
        self.exact &= o.exact;
        for n in o.notes {
            if !self.notes.contains(&n) {
                self.notes.push(n);
            }
        }
        self
    }

    /// 掛け算（$0 \cdot \infty = 0$）
    pub(super) fn times(self, o: Mass) -> Mass {
        if self.value == 0.0 || o.value == 0.0 {
            return Mass { notes: self.notes.into_iter().chain(o.notes).collect(), ..Mass::zero() };
        }
        let value = self.value * o.value;
        let mut notes = self.notes;
        notes.extend(o.notes.into_iter().filter(|n| !notes.contains(n)).collect::<Vec<_>>());
        Mass { expr: if value.is_infinite() { num(value) } else { mul(self.expr, o.expr) }, value, exact: self.exact && o.exact, notes }
    }
}

pub(super) const COUNTABLE: &str = "可算な集合なので、長さは 0";

/// 測度を計算する道具
pub(crate) struct Meter<'x, 'a> {
    pub x: &'x mut Expander<'a>,
}

impl<'a> Meter<'_, 'a> {
    fn sets(&self) -> Sets<'a> {
        Sets::new(self.x.params)
    }

    /// 集合の成分の数（空集合は 0）
    pub fn arity(&self, s: &SetE) -> Result<usize, String> {
        crate::logic::arity(&sets::opened(s, self.x.params), &crate::expand::set_def)
    }

    /// 式の値（今までの積分・和の道）。発散する積分は、0 以上の中身なら ∞
    pub(super) fn mass(&mut self, expr: Expr, exact: bool) -> Result<Mass, String> {
        if let Expr::Num(value) = expr {
            return Ok(Mass { expr, value, exact, notes: Vec::new() });
        }
        let open = match self.x.val(&expr)? {
            Val::S(e) => e,
            Val::Fn { .. } => return Err("測度の重み・密度は、数の式にしてください".into()),
        };
        if let Some(e) = crate::eval::param_error_in(&open, &[], self.x.params) {
            return Err(e);
        }
        let value = exprs::value(&open, self.x.params).ok_or_else(|| format!("{UNKNOWN}（値が実数になりません）"))?;
        Ok(Mass { expr: if value.is_infinite() { num(value) } else { expr }, value, exact, notes: Vec::new() })
    }

    /// $\mu(A)$
    pub fn measure(&mut self, m: &Measure, s: &SetE) -> Result<Mass, String> {
        let dim = self.arity(s)?;
        if dim == 0 {
            return Ok(Mass::zero());
        }
        let own = m.dim();
        if own != 0 && own != dim {
            let name = |k: usize| ["", "数直線", "平面", "空間"].get(k).copied().unwrap_or("高い次元");
            return Err(format!("この測度は{}の測度なので、{}の集合は測れません", name(own), name(dim)));
        }
        let mut out = Mass::zero();
        for p in &m.parts {
            out = out.plus(self.part(p, s, dim)?);
        }
        if out.value.is_nan() {
            return Err(format!("{UNKNOWN}（∞ − ∞ になります）"));
        }
        Ok(out)
    }

    pub(super) fn part(&mut self, p: &Part, s: &SetE, dim: usize) -> Result<Mass, String> {
        let s = meet(s, p.on.as_ref());
        let size = match &p.kind {
            Kind::Density(g) if dim == 1 => self.line(g, &s)?,
            Kind::Density(g) => self.region(g, &s, dim)?,
            Kind::Point(at) => match self.inside(at, &s)? {
                true => self.mass(num(1.0), true)?,
                false => Mass::zero(),
            },
            Kind::Points { n, from, to, weight, at } => self.points(n, *from, *to, weight, at, &s)?,
            Kind::Count => self.count(&s, dim)?,
            Kind::Cdf { ends, size, open } => self.cdf(ends, size, *open, &s)?,
            Kind::Increment { name, f, weight } => {
                let low = super::increment::parts(self, name, f, weight, &s)?;
                let mut out = self.measure(&Measure { parts: low.parts, assumed: None }, &s)?;
                out.exact &= low.exact;
                out.notes.splice(0..0, low.notes);
                out
            }
            Kind::Similar { name, maps, weight } => match super::selfsimilar::plain(maps, weight, self.x.params)? {
                Some(p) => self.part(&p, &s, dim)?,
                None => {
                    let g = crate::diff::exactly(|| self.x.scalar(weight))?;
                    super::selfsimilar::mass(self, name, maps, &g, &s)?
                }
            },
            Kind::Image { map, of } => {
                let k = of.dim().max(1);
                self.measure(of, &pulled(map, &s, k))?
            }
            Kind::Product(a, b) => self.product(a, b, &s, dim)?,
        };
        if size.value == 0.0 {
            return Ok(size);
        }
        let scale = self.mass(p.scale.clone(), true)?;
        Ok(scale.times(size))
    }

    /// 点が集合に入るか
    pub(super) fn inside(&self, at: &[Expr], s: &SetE) -> Result<bool, String> {
        let p = if let [one] = at { one.clone() } else { Expr::Tuple(at.to_vec()) };
        match crate::claim::line::belongs(&p, &sets::opened(s, self.x.params), self.x.params) {
            Some((Answer::Yes, _)) => Ok(true),
            Some((Answer::No, _)) => Ok(false),
            Some((Answer::Unsure(why), _)) => Err(format!("{UNKNOWN}（重みのある点が集合に入るかが決まりません: {why}）")),
            None => Err(self.sets().unknown(s)),
        }
    }

    // ------------------------------------------------------------ 数直線の密度

    fn line(&mut self, g: &Expr, s: &SetE) -> Result<Mass, String> {
        // 漸化式の段 C_k の長さは、覚えた区間の和（文書 26 の SN17）
        if let Some(n) = (!g.uses_var("x")).then(|| crate::views::recursion::length(s)).flatten() {
            let size = self.mass(n.expr(), true)?;
            return Ok(self.mass(g.clone(), true)?.times(size));
        }
        let sets = self.sets();
        // 可算な集合（形から分かるもの）は、中身を解かない
        if sets.countable(s) {
            let listed = crate::relation::enumerate(&sets::opened(s, self.x.params), self.x.params).is_some();
            return Ok(if listed { Mass::zero() } else { Mass::zero().noted(COUNTABLE) });
        }
        let Some(c) = sets.line(s) else {
            if let Some(a) = tail::apart(&sets::resolved(s, self.x.params), self.x.params) {
                return self.apart(g, &a);
            }
            if sets.discrete(s) {
                return Ok(Mass::zero().noted(COUNTABLE));
            }
            return Err(sets.unknown(s));
        };
        if c.countable() {
            // 有限個の点は、当たり前なので何も言わない
            let endless = c.rational.spans.iter().any(|s| s.hi > s.lo) || c.whole.spans.iter().any(|s| s.lo.is_infinite() || s.hi.is_infinite());
            return Ok(if endless { Mass::zero().noted(COUNTABLE) } else { Mass::zero() });
        }
        sets.learn(s);
        let mut out = if g.uses_var("x") {
            let mut acc = Mass::zero();
            for span in c.irrational.spans.iter().filter(|s| s.hi > s.lo) {
                let ((lo, a), (hi, b)) = (sets.end(span.lo), sets.end(span.hi));
                acc = acc.plus(self.integral(&[("x", lo, hi)], g, a && b)?);
            }
            acc
        } else {
            let l = sets.length(&c.irrational);
            let size = self.mass(l.expr, l.exact)?;
            self.mass(g.clone(), true)?.times(size)
        };
        if c.mixed() && out.value > 0.0 {
            out = out.noted("有理数の点は可算個なので、長さに関わらない");
        }
        Ok(out)
    }

    /// 累次積分 $\int \cdots \int g$（`vars` は外側から）
    pub(super) fn integral(&mut self, vars: &[(&str, Expr, Expr)], g: &Expr, exact: bool) -> Result<Mass, String> {
        let nest = |vars: &[(&str, Expr, Expr)]| {
            vars.iter().rev().fold(g.clone(), |body, (v, lo, hi)| Expr::Binder { op: "int".into(), var: (*v).into(), args: vec![lo.clone(), hi.clone()], body: Box::new(body) })
        };
        match self.mass(nest(vars), exact) {
            Ok(m) => Ok(m),
            // 密度が 0 以上（以下）なら、発散は ∞（−∞）
            Err(e) if e.contains("発散します") => match self.side(vars, g) {
                Some(s) => Ok(Mass { expr: num(s * f64::INFINITY), value: s * f64::INFINITY, ..Mass::zero() }),
                None => Err(format!("{UNKNOWN}（密度の正の部分か負の部分の大きさが ∞ です）")),
            },
            Err(e) if e.contains("収束しない") && vars.len() == 1 => {
                // 端を R にして、R を 10 倍ずつ伸ばす
                let (v, lo, hi) = &vars[0];
                let cut = |e: &Expr, r: f64| match e {
                    e if e.infinity_sign() == Some(1) => num(r),
                    e if e.infinity_sign() == Some(-1) => num(-r),
                    e => e.clone(),
                };
                let sizes: Vec<f64> = [1e2, 1e3, 1e4, 1e5].iter().map(|r| self.mass(nest(&[(v, cut(lo, *r), cut(hi, *r))]), false).map(|m| m.value)).collect::<Result<_, _>>().map_err(|_| e.clone())?;
                let gain: Vec<f64> = sizes.windows(2).map(|w| w[1] - w[0]).collect();
                if gain.windows(2).all(|w| w[1] >= 0.99 * w[0] && w[0] > 0.0) { Ok(Mass::infinite()) } else { Err(format!("{UNKNOWN}（{e}）")) }
            }
            Err(e) => Err(e),
        }
    }

    /// 箱の中の密度の符号（どちらもあるか、分からなければ None）
    fn side(&self, vars: &[(&str, Expr, Expr)], g: &Expr) -> Option<f64> {
        let names: Vec<&str> = vars.iter().map(|v| v.0).collect();
        let n = 512;
        let mut at: Vec<Vec<f64>> = Vec::new();
        for (k, (_, lo, hi)) in vars.iter().enumerate() {
            let (lo, hi) = (exprs::value(lo, self.x.params)?, exprs::value(hi, self.x.params)?);
            // 端の近くを細かく（発散は端か、遠い所にある）
            let step = |i: usize| ((i * (2 * k + 1) * 197 + 1) % n) as f64 / n as f64;
            let near = |t: f64| (10f64.powf(-9.0 * t)).min(1.0);
            at.push((0..n).map(|i| {
                let (t, left) = (step(i), i % 2 == 0);
                match (lo.is_finite(), hi.is_finite()) {
                    (true, true) => if left { lo + 0.5 * (hi - lo) * near(t) } else { hi - 0.5 * (hi - lo) * near(t) },
                    (true, false) => lo + if left { near(t) } else { 1.0 / near(t) },
                    (false, true) => hi - if left { near(t) } else { 1.0 / near(t) },
                    _ => if left { 1.0 / near(t) } else { -1.0 / near(t) },
                }
            }).collect());
        }
        let p = crate::eval::Program::compile_with(&crate::expand::expand(g, self.x.params).ok()?, &names, self.x.params).ok()?;
        let inputs: Vec<&[f64]> = at.iter().map(Vec::as_slice).collect();
        let mut v = vec![0.0; n];
        p.eval_batch_real(&inputs, &mut v);
        match (v.iter().any(|v| *v > 0.0), v.iter().any(|v| *v < 0.0)) {
            (true, false) => Some(1.0),
            (false, true) => Some(-1.0),
            _ => None,
        }
    }

    /// 重ならない区間の列 $\bigcup_n [a_n, b_n]$ の大きさ $\sum_n \int_{a_n}^{b_n} g$
    pub(super) fn apart(&mut self, g: &Expr, a: &Apart) -> Result<Mass, String> {
        if g.uses_var("x") {
            return Err(format!("{UNKNOWN}（区間が無限個あるので、端を区切ると決まることがあります）"));
        }
        // 番号を 0, 1, 2, … にそろえる
        let at = |e: &Expr| if a.step == 1 { e.clone() } else { exprs::put(e, &a.n, &add(num(a.from as f64), mul(num(a.step as f64), var(&a.n)))) };
        let from = if a.step == 1 { a.from } else { 0 };
        // 同じ区間がずっと続く長さなら ∞、縮んでいけば Σ
        let term = sub(at(&a.hi), at(&a.lo));
        let sum = Expr::Binder { op: "sum".into(), var: a.n.clone(), args: vec![num(from as f64), num(f64::INFINITY)], body: Box::new(term) };
        let size = match self.mass(sum, false) {
            Err(e) if e.contains("発散") || e.contains("0 に近づ") => Mass::infinite(),
            r => r?,
        };
        Ok(self.mass(g.clone(), true)?.times(size).noted("重ならない区間の長さの和（重ならないことは数値で確かめました）"))
    }

    // ------------------------------------------------------------ 平面・空間の密度

    /// 平面・空間の集合の上の密度の積分
    pub(super) fn region(&mut self, g: &Expr, s: &SetE, dim: usize) -> Result<Mass, String> {
        // 凸包の面積は、頂点から（文書 25 の FV12）
        if dim == 2 && !COORDS[..2].iter().any(|n| g.uses_var(n)) {
            if let Some((expr, exact)) = crate::views::data::plane::hull_area(s) {
                let size = self.mass(expr, exact)?;
                return Ok(self.mass(g.clone(), true)?.times(size));
            }
        }
        let s = sets::opened(s, self.x.params);
        if let Some(sides) = self.sides(&s, dim) {
            return self.over_box(g, &sides);
        }
        if self.sets().countable(&s) {
            return Ok(Mass::zero().noted(COUNTABLE.replace("長さ", if dim == 2 { "面積" } else { "体積" })));
        }
        let names = COORDS.get(..dim).ok_or_else(|| format!("{dim} 次元の集合の大きさは、まだ計算できません"))?;
        let f = sets::flat(&Formula::In(point_of(names), s.clone()), names, Rationals::None, self.x.params, 0)?;
        self.over_condition(g, f, names)
    }

    /// 条件 `f`（[`sets::flat`] を通したもの）の所の、密度の積分
    fn over_condition(&mut self, g: &Expr, f: Formula, names: &[&str]) -> Result<Mass, String> {
        if f == Formula::False {
            return Ok(Mass::zero());
        }
        if f == Formula::True {
            let all: Vec<(&str, Expr, Expr)> = names.iter().map(|n| (*n, num(f64::NEG_INFINITY), num(f64::INFINITY))).collect();
            return if names.iter().any(|n| g.uses_var(n)) { self.integral(&all, g, true) } else { Ok(self.mass(g.clone(), true)?.times(Mass::infinite())) };
        }
        let expr = region_expr(g, &f, names);
        let curve = |e: &str| e.contains("範囲は曲線");
        let full = |e: &str| e.contains("どこまでも") || e.contains("有限") || e.contains("広が") || e.contains("表示範囲") || e.contains("囲まれ") || e.contains("収束しない") || e.contains("値を確かめられません");
        // 終わりの無い領域: 1 辺 2R の箱で切って、R を 4 倍ずつ伸ばす
        let boxed = |me: &mut Self, r: f64| -> Result<f64, String> {
            let within = names.iter().map(|n| Formula::Chain(Chain { exprs: vec![num(-r), var(n), num(r)], rels: vec![Rel::Le, Rel::Le], pos: vec![0; 3] }));
            let cut = Formula::And(within.chain([f.clone()]).collect());
            me.mass(region_expr(g, &cut, names), false).map(|m| m.value)
        };
        match self.mass(expr, true) {
            // 限りなく広がるかもしれない領域では、とてもゆっくり増える積分（1/(x ln x)）を、有限の値と見誤ることがあるので確かめる
            Ok(m) if m.value.is_finite() && !self.escapes(&f, names) => Ok(m),
            Err(e) if curve(&e) => Err(format!("{UNKNOWN}（条件に等式があって、面積のある所を見分けられません）")),
            Err(e) if !full(&e) => Err(e),
            found => {
                let mut sizes: Vec<f64> = [8.0, 32.0, 128.0, 512.0].iter().map(|r| boxed(self, *r)).collect::<Result<_, _>>()?;
                // 大きい箱では小さな領域（x² ≤ y ≤ x）を見落として 0 になる。密度が 1 なら、箱を広げて減ることはないので、前の値を使う
                if exprs::value(g, self.x.params).is_some_and(|c| c > 0.0) {
                    (1..sizes.len()).for_each(|k| sizes[k] = sizes[k].max(sizes[k - 1]));
                }
                let gain: Vec<f64> = sizes.windows(2).map(|w| w[1] - w[0]).collect();
                if gain.windows(2).all(|w| w[0] > 0.0 && w[1] >= 0.99 * w[0]) {
                    return Ok(Mass::infinite().noted("範囲を広げても増え続ける（数値判定）"));
                }
                // 縮む割合がそろっていれば、残りを足した値が、今の道の値と合うかを見る
                if let Ok(m) = found {
                    let ratio = if gain[1] > 0.0 { gain[2] / gain[1] } else { 0.0 };
                    let rest = sizes[3] + gain[2] * ratio / (1.0 - ratio);
                    if ratio < 0.7 && m.value.is_finite() && (rest - m.value).abs() < 1e-3 * (1.0 + m.value.abs()) {
                        return Ok(m);
                    }
                }
                Err(format!("{UNKNOWN}（領域が限りなく広がっていて、大きさが ∞ か有限かを確かめられません）"))
            }
        }
    }

    /// 条件の成り立つ所が、限りなく広がるかもしれないか: 平面は、区間演算で範囲を確かめられなければ真。空間は遠い所の標本で見る
    fn escapes(&self, f: &Formula, names: &[&str]) -> bool {
        if names.len() == 2 {
            return crate::views::cells::proven_reach(f, self.x.params).is_none();
        }
        let Ok(clauses) = crate::logic::clauses(f, &[], &crate::expand::set_def) else { return false };
        let n = names.len();
        // 方向ごとの、遠い点
        let mut at: Vec<Vec<f64>> = vec![Vec::new(); n];
        for r in [1e3, 1e5] {
            for i in 0..720 {
                let t = std::f64::consts::TAU * (f64::from(i) + 0.25) / 720.0;
                let u = if n == 3 { ((f64::from(i) * 0.618_033_988_7).fract() * 2.0 - 1.0).asin() } else { 0.0 };
                let p = [r * t.cos() * u.cos(), r * t.sin() * u.cos(), r * u.sin()];
                (0..n).for_each(|k| at[k].push(p[k]));
                // 軸に沿った細い帯
                for (k, a) in at.iter_mut().enumerate() {
                    let (side, axis) = (i % 2, i / 2 % n as i32);
                    a.push(if axis != k as i32 { f64::from(i - 360) / 40.0 } else if side == 0 { r } else { -r });
                }
            }
        }
        let inputs: Vec<&[f64]> = at.iter().map(Vec::as_slice).collect();
        let m = inputs[0].len();
        clauses.iter().any(|clause| {
            let mut ok = vec![true; m];
            for l in clause {
                let Ok(d) = crate::expand::expand(&sub(l.l.clone(), l.r.clone()), self.x.params) else { return false };
                let Ok(p) = crate::eval::Program::compile_with(&d, names, self.x.params) else { return false };
                let mut out = vec![0.0; m];
                p.eval_batch_real(&inputs, &mut out);
                for (o, v) in ok.iter_mut().zip(&out) {
                    *o &= match l.op {
                        crate::logic::Op::Eq => *v == 0.0,
                        crate::logic::Op::Ne => *v != 0.0,
                        crate::logic::Op::Le => *v <= 0.0,
                        crate::logic::Op::Lt => *v < 0.0,
                    };
                }
            }
            ok.iter().any(|o| *o)
        })
    }

    /// 直積の、辺ごとの数直線の集合（どの因子も 1 次元のとき）
    pub(super) fn sides(&self, s: &SetE, dim: usize) -> Option<Vec<SetE>> {
        let s = match s {
            SetE::Named(n) => sets::opened(&crate::expand::set_def(n)?, self.x.params),
            s => s.clone(),
        };
        // 定義 A = ℤ×ℝ は {(x, y) ∣ (x, y) ∈ …} の形で来る
        let parts = match &s {
            SetE::Product(v) => v.clone(),
            SetE::Builder { point: Expr::Tuple(p), cond } => match &**cond {
                Formula::In(Expr::Tuple(q), SetE::Product(v)) if p == q => v.clone(),
                _ => return None,
            },
            _ => return None,
        };
        let one = |s: &SetE| crate::logic::arity(s, &crate::expand::set_def) == Ok(1);
        (parts.len() == dim && parts.iter().all(one)).then_some(parts)
    }

    /// 直積の上の密度の積分: 定数なら辺の長さの積、ほかは箱ごとの累次積分
    fn over_box(&mut self, g: &Expr, sides: &[SetE]) -> Result<Mass, String> {
        if !COORDS.iter().any(|n| g.uses_var(n)) {
            let mut out = self.mass(g.clone(), true)?;
            for s in sides {
                out = out.times(self.line(&num(1.0), s)?);
            }
            return Ok(out);
        }
        let mut spans: Vec<Vec<(Expr, Expr, bool)>> = Vec::new();
        for s in sides {
            let sets = self.sets();
            let c = sets.line(s).ok_or_else(|| sets.unknown(s))?;
            sets.learn(s);
            spans.push(
                c.irrational.spans.iter().filter(|s| s.hi > s.lo).map(|s| {
                    let ((lo, a), (hi, b)) = (sets.end(s.lo), sets.end(s.hi));
                    (lo, hi, a && b)
                }).collect(),
            );
        }
        let boxes: usize = spans.iter().map(Vec::len).product();
        if boxes > BOXES {
            return Err(format!("{UNKNOWN}（区間が {boxes} 組あります）"));
        }
        let mut out = Mass::zero();
        for k in 0..boxes {
            let mut rest = k;
            let mut exact = true;
            let vars: Vec<(&str, Expr, Expr)> = spans
                .iter()
                .zip(COORDS)
                .map(|(v, n)| {
                    let (lo, hi, e) = v[rest % v.len()].clone();
                    rest /= v.len();
                    exact &= e;
                    (n, lo, hi)
                })
                .collect();
            out = out.plus(self.integral(&vars, g, exact)?);
        }
        Ok(out)
    }

    // ------------------------------------------------------------ 番号の列の点の重み

    fn points(&mut self, n: &str, from: i64, to: Option<i64>, weight: &Expr, at: &[Expr], s: &SetE) -> Result<Mass, String> {
        let term = |k: i64| exprs::put(weight, n, &num(k as f64));
        let place = |k: i64| -> Vec<Expr> { at.iter().map(|e| exprs::put(e, n, &num(k as f64))).collect() };
        let sum = |a: i64, b: Option<i64>| Expr::Binder {
            op: "sum".into(),
            var: n.into(),
            args: vec![num(a as f64), b.map_or(num(f64::INFINITY), |b| num(b as f64))],
            body: Box::new(weight.clone()),
        };
        if let Some(to) = to.filter(|t| t - from < LISTED) {
            let mut terms = Vec::new();
            for k in from..=to {
                if self.inside(&place(k), s)? {
                    terms.push(term(k));
                }
            }
            return self.mass(total(terms), true);
        }
        // 入る番号の範囲を、数直線の計算で
        if let Some(ranges) = self.ranges(n, from, to, at, s) {
            let mut terms = Vec::new();
            for (first, last) in ranges {
                match last {
                    Some(last) if last - first < LISTED => terms.extend((first..=last).map(term)),
                    last => terms.push(sum(first, last)),
                }
            }
            return self.mass(total(terms), true);
        }
        // 1 つずつ確かめる。残りの重みが見えなくなれば終わり
        let whole = self.mass(sum(from, to), true)?.value;
        if !whole.is_finite() {
            return Err(self.sets().unknown(s));
        }
        let job = crate::timing::job();
        let (mut inside, mut seen) = (0.0, 0.0);
        let mut k = from;
        loop {
            let w = exprs::value(&term(k), self.x.params).ok_or("点の重みは、数にしてください")?;
            seen += w;
            if self.inside(&place(k), s)? {
                inside += w;
            }
            if to == Some(k) || (whole - seen).abs() <= 1e-15 * whole.abs() {
                return Ok(Mass { expr: num(inside), value: inside, exact: false, notes: Vec::new() });
            }
            k += 1;
            if (k - from) % 64 == 0 && job.out_of_time() {
                return Err(format!("{UNKNOWN}（番号 {k} まで調べて {} から {} の間）", super::short(inside), super::short(inside + (whole - seen).max(0.0))));
            }
        }
    }

    /// 番号の列の点が集合に入る、番号の範囲の並び（数直線の計算で。決められなければ `None`）
    pub(super) fn ranges(&self, n: &str, from: i64, to: Option<i64>, at: &[Expr], s: &SetE) -> Option<Vec<(i64, Option<i64>)>> {
        let [e] = at else { return None };
        let k = var(VAR);
        let mut range = vec![Formula::In(k.clone(), SetE::Numbers('ℤ')), chain(num(from as f64), k.clone())];
        range.extend(to.map(|t| chain(k.clone(), num(t as f64))));
        range.push(Formula::In(exprs::put(e, n, &k), sets::opened(s, self.x.params)));
        let set = SetE::Builder { point: k, cond: Box::new(Formula::And(range)) };
        let c = self.sets().line(&set)?;
        Some(c.whole.spans.iter().map(whole_range).filter(|(a, b)| a <= b).map(|(a, b)| (a as i64, b.is_finite().then_some(b as i64))).collect())
    }

    // ------------------------------------------------------------ 数える測度

    fn count(&mut self, s: &SetE, dim: usize) -> Result<Mass, String> {
        let s = sets::opened(s, self.x.params);
        // 書き並べた数: 丸めだけ違う 2 つ（(√2)² と 2）は、式から同じかを決める
        if let SetE::Finite(items) = &s {
            let v: Option<Vec<f64>> = items.iter().map(|e| exprs::value(e, self.x.params)).collect();
            if let (Some(v), 1) = (v, dim) {
                let mut kept: Vec<usize> = Vec::new();
                for k in 0..v.len() {
                    let mut twin = false;
                    for &j in &kept {
                        let near = (v[k] - v[j]).abs() <= 1e-12 * (1.0 + v[k].abs());
                        if v[k] == v[j] || (near && self.inside(std::slice::from_ref(&items[k]), &SetE::Finite(vec![items[j].clone()]))?) {
                            twin = true;
                            break;
                        }
                    }
                    if !twin {
                        kept.push(k);
                    }
                }
                return self.mass(num(kept.len() as f64), true);
            }
        }
        // 条件で絞った有限集合 {(x,y) ∈ A ∣ …} も、要素を並べて数える（文書 32 の BA1）
        if let Some(mut v) = crate::relation::enumerate(&s, self.x.params).or_else(|| crate::value_logic::finite::listed(&s, self.x.params)) {
            v.sort_by(|a, b| a.iter().zip(b).map(|(a, b)| a.total_cmp(b)).find(|o| o.is_ne()).unwrap_or(std::cmp::Ordering::Equal));
            v.dedup();
            return self.mass(num(v.len() as f64), true);
        }
        // 平方の和 = 負の数など、値の範囲だけで空
        if crate::claim::vacant(&s, self.x.params) {
            return self.mass(num(0.0), true);
        }
        // 1 次の不等式だけで決まる整数の点（多くても、端の差で数える）
        if let Some(n) = crate::views::set_of_sets::polygon_count(&s) {
            return self.mass(num(n), true);
        }
        // 要素を並べられる集合（式の像・ほかの集合との差・方程式の解）
        if let Some(n) = crate::views::set_of_sets::finite_count(&s) {
            return self.mass(num(n), true);
        }
        let sets = self.sets();
        if dim == 1 {
            return match sets.count(&s) {
                Some(n) => self.mass(num(n), true),
                None => Err(sets.unknown(&s)),
            };
        }
        // 直積の個数は積
        if let Some(sides) = self.sides(&s, dim) {
            let mut out = self.mass(num(1.0), true)?;
            for side in &sides {
                out = out.times(self.count(side, 1)?);
            }
            return Ok(out);
        }
        let mut d = s.clone();
        while let SetE::Named(n) = &d {
            d = sets::opened(&crate::expand::set_def(n).ok_or_else(|| sets.unknown(&s))?, self.x.params);
        }
        if let (SetE::Builder { point, cond }, true) = (&d, sets.countable(&d)) {
            if let Some(n) = self.lattice(point, cond, &s) {
                return self.mass(num(n), true);
            }
            return Err(sets.unknown(&s));
        }
        // 交わりの点（2 つの円・球面と接平面）は、式のまま数える
        if let Some(n) = crate::judge::regions::points(&s, dim, self.x.params) {
            return if n.is_finite() { self.mass(num(n), true) } else { Ok(Mass::infinite()) };
        }
        // 面積・体積があれば ∞
        let names = COORDS.get(..dim).ok_or_else(|| sets.unknown(&s))?;
        let f = sets::flat(&Formula::In(point_of(names), s.clone()), names, Rationals::None, self.x.params, 0)?;
        if self.over_condition(&num(1.0), f, names)?.value > 0.0 { Ok(Mass::infinite()) } else { Err(sets.unknown(&s)) }
    }

    /// 平面の整数の点の数: 範囲を区間演算で確かめて、縦の線ごとに数える
    fn lattice(&self, point: &Expr, cond: &Formula, s: &SetE) -> Option<f64> {
        let Expr::Tuple(p) = point else { return None };
        let names: Vec<String> = p.iter().map(|e| if let Expr::Var(v) = e { Some(v.clone()) } else { None }).collect::<Option<_>>()?;
        let [a, b] = names.as_slice() else { return None };
        // 「整数」の条件を外した範囲
        let mut parts = Vec::new();
        crate::relation::conjuncts(cond, &mut parts);
        parts.retain(|f| !matches!(f, Formula::In(_, SetE::Numbers('ℤ' | 'ℕ'))) && !matches!(f, Formula::In(_, SetE::Product(v)) if v.iter().all(|s| matches!(s, SetE::Numbers('ℤ' | 'ℕ')))));
        let to = |v: &str| if v == a { Some(var("x")) } else if v == b { Some(var("y")) } else { None };
        let wide = crate::logic::substitute(&Formula::And(parts), &to);
        let r = crate::views::cells::proven_reach(&wide, self.x.params)?.floor();
        let (job, sets) = (crate::timing::job(), self.sets());
        let (mut n, mut k) = (0.0, -r);
        while k <= r {
            let slice = SetE::Builder { point: var(VAR), cond: Box::new(Formula::In(Expr::Tuple(vec![num(k), var(VAR)]), s.clone())) };
            n += sets.count(&slice)?;
            k += 1.0;
            if job.out_of_time() {
                return None;
            }
        }
        Some(n)
    }

    // ------------------------------------------------------------ 分布関数

    fn cdf(&mut self, ends: &[String; 2], size: &Expr, open: [bool; 2], s: &SetE) -> Result<Mass, String> {
        let sets = self.sets();
        let c = sets.line(s).ok_or_else(|| sets.unknown(s))?;
        sets.learn(s);
        let between = |a: &Expr, b: &Expr| size.substitute(&|v: &str| if v == ends[0] { Some(a.clone()) } else if v == ends[1] { Some(b.clone()) } else { None });
        let quick = exprs::of_ends(size, ends, self.x.params);
        check_cdf(&quick)?;
        if c.mixed() {
            return Err(format!("{UNKNOWN}（分布関数で決めた測度は、有理数だけの集合を測れません）"));
        }
        let mut out = Mass::zero();
        let points = Classes::closure(&c);
        for span in &points.spans {
            let ((lo, a), (hi, b)) = (sets.end(span.lo), sets.end(span.hi));
            if span.is_point() {
                out = out.plus(self.jump(&quick, span.lo, open)?);
                continue;
            }
            // 端が ∞ なら、遠い所の値
            let mut whole = if span.lo.is_finite() && span.hi.is_finite() {
                self.mass(between(&lo, &hi), a && b)?
            } else {
                let far = |e: &Expr, v: f64, r: f64| if v.is_infinite() { num(r * v.signum()) } else { e.clone() };
                let at = [1e4, 1e6, 1e8].iter().map(|r| self.mass(between(&far(&lo, span.lo, *r), &far(&hi, span.hi, *r)), false)).collect::<Result<Vec<_>, _>>()?;
                let (d1, d2) = (at[1].value - at[0].value, at[2].value - at[1].value);
                if d2 <= 1e-9 * (1.0 + at[2].value) {
                    at[2].clone()
                } else if d2 >= 0.5 * d1 {
                    Mass::infinite()
                } else {
                    return Err(format!("{UNKNOWN}（全体の大きさが有限か、確かめられません）"));
                }
            };
            // 端の点の重みを、式の区間と測る区間の開閉の違いだけ足し引き
            for (x, was, now) in [(span.lo, open[0], span.lo_open), (span.hi, open[1], span.hi_open)] {
                if x.is_infinite() || was == now {
                    continue;
                }
                let j = self.jump(&quick, x, open)?;
                whole = whole.plus(if was { j } else { Mass { expr: Expr::Neg(Box::new(j.expr)), value: -j.value, ..j } });
            }
            out = out.plus(whole);
        }
        // 整数だけの集合（ℤ・ℕ の部分）の点
        for span in c.whole.spans.iter().filter(|w| !points.spans.iter().any(|p| p.lo <= w.lo && w.hi <= p.hi)) {
            let (a, b) = (span.lo.ceil(), span.hi.floor());
            if !(a.is_finite() && b.is_finite() && b - a < LISTED as f64) {
                return Err(format!("{UNKNOWN}（整数の点が多すぎます）"));
            }
            for k in a as i64..=b as i64 {
                if span.contains(k as f64) {
                    out = out.plus(self.jump(&quick, k as f64, open)?);
                }
            }
        }
        Ok(out)
    }

    /// 点 1 つの重み: 点をはさむ短い区間の大きさの行き先
    fn jump(&mut self, size: &dyn Fn(f64, f64) -> f64, x: f64, open: [bool; 2]) -> Result<Mass, String> {
        let scale = 1.0 + x.abs();
        let mut v = Vec::new();
        for k in STEPS.step_by(2) {
            let h = scale * 2f64.powi(-k);
            // 左の端を含まない区間なら左へ、右の端を含まない区間なら右へ少しはみ出す
            v.push(size(if open[0] { x - h } else { x }, if open[1] { x + h } else { x }));
        }
        if v.iter().any(|v| !v.is_finite()) {
            return Err("分布関数の値が実数になりません".into());
        }
        let last = v[v.len() - 1];
        // 縮む区間と一緒に 0 へ縮むなら、重みは無い
        let shrinks = v[v.len() - 6..].windows(2).all(|w| w[1].abs() <= 0.9 * w[0].abs() || w[1].abs() < 1e-13);
        if shrinks && last.abs() < 1e-3 {
            return Ok(Mass::zero());
        }
        let round = (last * 1e6).round() / 1e6;
        let exact = (last - round).abs() < 1e-8;
        self.mass(num(if exact { round } else { last }), exact)
    }

    // ------------------------------------------------------------ 積

    fn product(&mut self, a: &Part, b: &Part, s: &SetE, dim: usize) -> Result<Mass, String> {
        let s = sets::opened(s, self.x.params);
        if let Some(sides) = self.sides(&s, dim).filter(|_| dim == 2) {
            return Ok(self.part(a, &sides[0], 1)?.times(self.part(b, &sides[1], 1)?));
        }
        if dim != 2 {
            return Err(format!("{UNKNOWN}（積の測度は、平面の集合だけ測れます）"));
        }
        // 点の側で切った断面を、もう片方の測度で測る
        let slice = |at: &Expr, first: bool| {
            let p = if first { vec![at.clone(), var(VAR)] } else { vec![var(VAR), at.clone()] };
            SetE::Builder { point: var(VAR), cond: Box::new(Formula::In(Expr::Tuple(p), s.clone())) }
        };
        for (p, other, first) in [(a, b, true), (b, a, false)] {
            let points: Vec<(Expr, Expr)> = match &p.kind {
                Kind::Point(at) => vec![(num(1.0), at[0].clone())],
                Kind::Points { n, from, to: Some(to), weight, at } if to - from < LISTED => {
                    (*from..=*to).map(|k| (exprs::put(weight, n, &num(k as f64)), exprs::put(&at[0], n, &num(k as f64)))).collect()
                }
                _ => continue,
            };
            let mut out = Mass::zero();
            for (w, at) in points {
                if let Some(on) = &p.on {
                    if !self.inside(std::slice::from_ref(&at), on)? {
                        continue;
                    }
                }
                let size = self.part(other, &slice(&at, first), 1)?;
                out = out.plus(self.mass(mul(p.scale.clone(), w), true)?.times(size));
            }
            return Ok(out);
        }
        Err(format!("{UNKNOWN}（この積の測度は、長方形 A × B だけ測れます）"))
    }

    // ------------------------------------------------------------ 外容積・内容積

    /// ジョルダン外容積（`outer`）・内容積
    pub fn content(&mut self, s: &SetE, outer: bool) -> Result<Mass, String> {
        let dim = self.arity(s)?;
        let sets = self.sets();
        if dim == 0 {
            return Ok(Mass::zero());
        }
        if dim == 1 {
            let Some(c) = sets.line(s) else {
                // 重ならない区間の列は、1 点に集まる（か、限りなく広がる）ので、外も内も長さの和
                if let Some(a) = tail::apart(&sets::resolved(s, self.x.params), self.x.params) {
                    let far = exprs::values(&a.hi, &a.n, &[1e7], self.x.params).is_some_and(|v| v[0].abs() > 1e3);
                    return if outer && far { Ok(Mass::infinite().noted(UNBOUNDED)) } else { self.apart(&num(1.0), &a) };
                }
                // 番号で並べた点は、内側に区間が無い。1 点に集まるなら、有限個の短い区間で覆える
                return match sets.listed(s) {
                    Some(l) if !outer || l.gathers() => {
                        let m = Mass::zero();
                        Ok(if outer && l.endless { m.noted("1 点に集まる点の列なので、有限個の短い区間で覆えます") } else { m })
                    }
                    Some(l) if l.far.iter().any(|v| v.abs() > 1e3) && l.fraction => Ok(Mass::infinite().noted(UNBOUNDED)),
                    _ => Err(sets.unknown(s)),
                };
            };
            sets.learn(s);
            if outer && !c.bounded() {
                return Ok(Mass::infinite().noted(UNBOUNDED));
            }
            let l = sets.length(&if outer { c.closure() } else { c.interior() });
            return self.mass(l.expr, l.exact);
        }
        let s = sets::opened(s, self.x.params);
        if let Some(sides) = self.sides(&s, dim) {
            let each = sides.iter().map(|side| self.content(side, outer)).collect::<Result<Vec<_>, _>>()?;
            // 限りなく広がる側があれば、もう片方が 1 点でも、有限個の長方形では覆えない
            let empty = sides.iter().any(|s| self.sets().line(s).is_some_and(|c| c.is_empty()));
            if outer && !empty && each.iter().any(|m| m.value.is_infinite()) {
                return Ok(Mass::infinite().noted(UNBOUNDED));
            }
            let one = self.mass(num(1.0), true)?;
            return Ok(each.into_iter().fold(one, Mass::times));
        }
        // 座標ごとに、有理数の点・無理数の点のどちらでも見て、外は和、内は共通部分
        let names = COORDS.get(..dim).ok_or_else(|| sets.unknown(&s))?;
        // 曲線・点の集まりは面積の計算からは消えるので、限りなく広がらないことを別に確かめる
        if outer && !matches!(s, SetE::Finite(_)) {
            let whole = crate::logic::member(&point_of(names), &s, &crate::expand::set_def)?;
            if sets::has_thin(&whole) && (dim != 2 || crate::views::cells::proven_reach(&sets::any_number(&whole), self.x.params).is_none()) {
                return Err(format!("{UNKNOWN}（曲線か点の集まりが、限りなく広がらないかを確かめられません）"));
            }
        }
        let mut seen: Vec<Formula> = Vec::new();
        for bits in 0..1u32 << dim {
            let f = sets::flat(&Formula::In(point_of(names), s.clone()), names, Rationals::Bits(bits), self.x.params, 0)?;
            if !seen.contains(&f) {
                seen.push(f);
            }
        }
        let f = match seen.len() {
            1 => seen.remove(0),
            _ if outer => {
                seen.retain(|f| *f != Formula::False);
                if seen.len() == 1 { seen.remove(0) } else { Formula::Or(seen) }
            }
            _ if seen.contains(&Formula::False) => Formula::False,
            _ => Formula::And(seen),
        };
        self.over_condition(&num(1.0), f, names)
    }
}

/// 分布関数が測度になるか: 足し算が合う・減らない（標本で）
pub(super) fn check_cdf(size: &dyn Fn(f64, f64) -> f64) -> Result<(), String> {
    let at: Vec<f64> = (0..=80).map(|k| f64::from(k) * 0.25 - 10.0).collect();
    let mut sum = 0.0;
    for w in at.windows(2) {
        let v = size(w[0], w[1]);
        if !v.is_finite() {
            return Ok(());
        }
        if v < -1e-9 {
            return Err(format!("区間 {} から {} の大きさが負（{}）になるので、測度になりません（F は増える関数にしてください）", w[0], w[1], super::short(v)));
        }
        sum += v;
    }
    match size(-10.0, 10.0) {
        v if v.is_finite() && (v - sum).abs() > 1e-6 * (1.0 + v.abs()) => Err("区間を 2 つに分けると大きさの和が合わないので、測度になりません（F(b) − F(a) の形にしてください）".into()),
        _ => Ok(()),
    }
}

/// 区間の中の、初めの整数と終わりの整数（無ければ、初めのほうが大きい）
pub(super) fn whole_range(s: &Span) -> (f64, f64) {
    let first = if s.lo_open && s.lo.fract() == 0.0 { s.lo + 1.0 } else { s.lo.ceil() };
    let last = if s.hi_open && s.hi.fract() == 0.0 { s.hi - 1.0 } else { s.hi.floor() };
    (first, last)
}

/// 整数の点を、0 に近いほうから `count` 個まで
pub(super) fn whole_points(c: &Classes, count: usize) -> Vec<f64> {
    let half = count as f64;
    let mut out: Vec<f64> = c.whole.spans.iter().map(whole_range).flat_map(|(a, b)| {
        let from = if a.is_finite() { a } else if b.is_finite() { b - half } else { -half };
        (0..=2 * count).map(move |k| from + k as f64).take_while(move |v| *v <= b).collect::<Vec<_>>()
    }).collect();
    out.sort_by(|a, b| a.abs().total_cmp(&b.abs()));
    out.dedup();
    out.truncate(count);
    out
}

const UNBOUNDED: &str = "限りなく広がる集合は、有限個の区間では覆えません";

fn chain(a: Expr, b: Expr) -> Formula {
    Formula::Chain(Chain { exprs: vec![a, b], rels: vec![Rel::Le], pos: vec![0, 0] })
}

/// 写像の逆像 $\{p \mid f(p) \in S\}$（`k` は、もとの次元）
pub(super) fn pulled(map: &[Expr], s: &SetE, k: usize) -> SetE {
    let names = &COORDS[..k.min(3)];
    let image = if let [one] = map { one.clone() } else { Expr::Tuple(map.to_vec()) };
    if k == 1 {
        let at = exprs::put(&image, "x", &var(VAR));
        return SetE::Builder { point: var(VAR), cond: Box::new(Formula::In(at, s.clone())) };
    }
    SetE::Builder { point: point_of(names), cond: Box::new(Formula::In(image, s.clone())) }
}

/// 条件の所の重積分 `@intset((x, y), 条件…; {d_A})(g)`
fn region_expr(g: &Expr, f: &Formula, names: &[&str]) -> Expr {
    let mut conds = Vec::new();
    crate::relation::conjuncts(f, &mut conds);
    let mut args = vec![point_of(names)];
    args.extend(conds.into_iter().map(|c| match c {
        Formula::Chain(c) => crate::parser::rel_of_chain(c),
        f => Expr::Cond(Box::new(f)),
    }));
    args.push(Expr::Op { op: format!("mode:{}", if names.len() == 2 { "d_A" } else { "d_V" }), args: Vec::new() });
    args.push(g.clone());
    Expr::Op { op: "intset".into(), args }
}

/// 積の測度の部分（密度どうし・点どうしは 1 つの部分に）
pub(super) fn product_part(a: &Part, b: &Part) -> Part {
    let swap = |e: &Expr| exprs::put(e, "x", &var("y"));
    let scale = mul(a.scale.clone(), b.scale.clone());
    if let (None, None) = (&a.on, &b.on) {
        match (&a.kind, &b.kind) {
            (Kind::Density(f), Kind::Density(g)) => return Part { scale, kind: Kind::Density(mul(f.clone(), swap(g))), dim: 2, on: None },
            (Kind::Point(p), Kind::Point(q)) => return Part { scale, kind: Kind::Point(vec![p[0].clone(), q[0].clone()]), dim: 2, on: None },
            _ => {}
        }
    }
    Part { scale: num(1.0), kind: Kind::Product(Box::new(a.clone()), Box::new(b.clone())), dim: 2, on: None }
}

/// 正規分布などの密度の式（$x$ の式）。`random.rs` の分布の番号と母数から
pub(super) fn law(name: &str, a: &Expr, b: &Expr) -> Option<Part> {
    use crate::functions::Func;
    let x = || var("x");
    let ray = |lo: f64, hi: f64, open: bool| Some(SetE::Interval { lo: num(lo), hi: num(hi), lo_open: open, hi_open: open });
    let e = |t: Expr| pow(Expr::Const(crate::parser::Constant::E), t);
    let neg = |t: Expr| Expr::Neg(Box::new(t));
    let (g, on) = match name {
        "N" => {
            let d = sub(x(), a.clone());
            let two = |t: Expr| mul(num(2.0), t);
            let below = mul(exprs::call(Func::Sqrt, two(b.clone())), exprs::call(Func::Sqrt, Expr::Const(crate::parser::Constant::Pi)));
            (div(e(neg(div(pow(d, num(2.0)), two(b.clone())))), below), None)
        }
        "U" => (div(num(1.0), sub(b.clone(), a.clone())), Some(SetE::closed(a.clone(), b.clone()))),
        "Exp" => (mul(a.clone(), e(neg(mul(a.clone(), x())))), ray(0.0, f64::INFINITY, false)),
        "Beta" => {
            let one = |t: Expr| sub(t, num(1.0));
            let g = mul(pow(x(), one(a.clone())), pow(sub(num(1.0), x()), one(b.clone())));
            (div(g, Expr::Call(Func::Beta, vec![a.clone(), b.clone()])), ray(0.0, 1.0, true))
        }
        "Gamma" => {
            let g = mul(pow(x(), sub(a.clone(), num(1.0))), e(neg(div(x(), b.clone()))));
            (div(g, mul(exprs::call(Func::Gamma, a.clone()), pow(b.clone(), a.clone()))), ray(0.0, f64::INFINITY, true))
        }
        // 名前のある分布のうち、ほかの分布の母数を決めたもの
        "Ber" => return law("Bin", &num(1.0), a),
        "χ²" => return law("Gamma", &div(a.clone(), num(2.0)), &num(2.0)),
        "t" => {
            let half = |t: Expr| div(t, num(2.0));
            let gamma = |t: Expr| exprs::call(Func::Gamma, t);
            let more = add(a.clone(), num(1.0));
            let below = mul(exprs::call(Func::Sqrt, mul(a.clone(), Expr::Const(crate::parser::Constant::Pi))), gamma(half(a.clone())));
            let g = pow(add(num(1.0), div(pow(x(), num(2.0)), a.clone())), neg(half(more.clone())));
            (mul(div(gamma(half(more)), below), g), None)
        }
        "F" => {
            let half = |t: &Expr| div(t.clone(), num(2.0));
            let r = div(a.clone(), b.clone());
            let g = div(mul(pow(r.clone(), half(a)), pow(x(), sub(half(a), num(1.0)))), pow(add(num(1.0), mul(r, x())), half(&add(a.clone(), b.clone()))));
            (div(g, Expr::Call(Func::Beta, vec![half(a), half(b)])), ray(0.0, f64::INFINITY, true))
        }
        "Cauchy" => {
            let z = div(sub(x(), a.clone()), b.clone());
            (div(num(1.0), mul(mul(Expr::Const(crate::parser::Constant::Pi), b.clone()), add(num(1.0), pow(z, num(2.0))))), None)
        }
        "LogNormal" => {
            let two = |t: Expr| mul(num(2.0), t);
            let d = sub(exprs::call(Func::Ln, x()), a.clone());
            let below = mul(x(), exprs::call(Func::Sqrt, mul(two(Expr::Const(crate::parser::Constant::Pi)), b.clone())));
            (div(e(neg(div(pow(d, num(2.0)), two(b.clone())))), below), ray(0.0, f64::INFINITY, true))
        }
        "Weibull" => {
            let z = || div(x(), b.clone());
            (mul(mul(div(a.clone(), b.clone()), pow(z(), sub(a.clone(), num(1.0)))), e(neg(pow(z(), a.clone())))), ray(0.0, f64::INFINITY, true))
        }
        "Geom" => return law("NB", &num(1.0), a),
        "NB" => {
            let k = || var("k");
            let r = exprs::value(a, &crate::expand::sliders())?;
            let less = |t: Expr| sub(t, num(1.0));
            let weight = mul(Expr::Call(Func::NCr, vec![less(k()), less(a.clone())]), mul(pow(b.clone(), a.clone()), pow(sub(num(1.0), b.clone()), sub(k(), a.clone()))));
            return Some(Part::new(Kind::Points { n: "k".into(), from: r.round() as i64, to: None, weight, at: vec![k()] }, 1));
        }
        "HG" => {
            let k = || var("k");
            let params = crate::expand::sliders();
            let fieldnum::dist::Dist::Hypergeometric { total, marked, drawn } = crate::views::random::laws::dist(crate::views::random::laws::find("HG")?.0, exprs::value(a, &params)?, exprs::value(b, &params)?)? else { return None };
            let choose = |n: f64, k: Expr| Expr::Call(Func::NCr, vec![num(n), k]);
            let weight = div(mul(choose(marked, k()), choose(total - marked, sub(num(drawn), k()))), choose(total, num(drawn)));
            return Some(Part::new(Kind::Points { n: "k".into(), from: (drawn - (total - marked)).max(0.0) as i64, to: Some(drawn.min(marked) as i64), weight, at: vec![k()] }, 1));
        }
        "Bin" | "Poisson" => {
            let k = || var("k");
            let fact = |t: Expr| exprs::call(Func::Gamma, add(t, num(1.0)));
            let (weight, to) = if name == "Bin" {
                let n = exprs::value(a, &crate::expand::sliders())?;
                let miss = sub(num(1.0), b.clone());
                (mul(Expr::Call(Func::NCr, vec![a.clone(), k()]), mul(pow(b.clone(), k()), pow(miss, sub(a.clone(), k())))), Some(n.round() as i64))
            } else {
                (div(mul(e(neg(a.clone())), pow(a.clone(), k())), fact(k())), None)
            };
            return Some(Part::new(Kind::Points { n: "k".into(), from: 0, to, weight, at: vec![k()] }, 1));
        }
        _ => return None,
    };
    Some(Part { scale: num(1.0), kind: Kind::Density(g), dim: 1, on })
}

/// 集合の、見えている範囲の区間（絵に使う。有理数だけの所も線にする）
pub(super) fn seen(s: &SetE, params: &crate::eval::Params, lo: f64, hi: f64) -> Option<Vec<Span>> {
    // 番号で並べた点の列は、値をそのまま（画素より近い点は同じ所）
    if let Some(l) = Sets::new(params).listed(s) {
        let mut v: Vec<f64> = l.values.into_iter().chain(l.far).filter(|v| (lo..=hi).contains(v)).collect();
        v.sort_by(f64::total_cmp);
        v.dedup();
        return Some(v.into_iter().map(Span::point).collect());
    }
    let seen = SetE::Inter(Box::new(SetE::closed(num(lo), num(hi))), Box::new(s.clone()));
    let c = Sets::new(params).line(&seen)?;
    let mut out = c.closure().spans;
    out.extend(c.whole.spans.iter().flat_map(|w| {
        let (a, b) = (w.lo.ceil() as i64, w.hi.floor() as i64);
        (a..=b).map(|k| k as f64).filter(|k| w.contains(*k)).map(Span::point).collect::<Vec<_>>()
    }).filter(|p| !c.closure().contains(p.lo)));
    Some(out)
}
