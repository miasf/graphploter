//! 商の間の写像 $f([a])=[5a]$・$F([x,y])=\sin2\pi x+\cos2\pi y$・$[z]\mapsto z^2$: 値が代表の取り方によらないか、単射・全射か、何回で元に戻るか。
//!
//! - 代表の取り方: 割る側の生成元 $g$ ごとに、$f(x+g)$ と $f(x)$ が同じ類か。整数の上の多項式は、差がまた多項式なので、次数より 1 つ多い数の点で
//!   調べれば全部の整数で決まる。ほかは、式の変わり方（[`super::change`]）から示す。違うなら、同じ類の 2 つの代表で値の違うものを例に出す
//! - 単射・全射: 有限なら全部の元で、1 次式なら格子の上の行列で決める。円からの連続な写像は、巻く回数から言えることだけを言う。決められないものは黙る

use num_complex::Complex64;

use super::super::{zero, Axis, Quot, WORK};
use super::change::{self, degrees, linear, put, uses, Change, LAMBDA};
use super::space::{number, Flat, Kind, Space};
use super::{picture, plane};
use crate::exact::num::{as_int, gcd, modulo, Int, Rat};
use crate::exact::term::{add, mul, neg, sub, Atom, Term};
use crate::scene::Scene;
use crate::views::{split_args, Row};

/// 全部の元を並べて調べる、元の数の上限（計算の時間の守り。1 次式なら、いくつでも式で決まる）
const LISTED: i128 = 20_000;
/// 2 つの元の組を全部調べる、元の数の上限（準同型か）
const PAIRS: usize = 400;

/// 写像の文
#[derive(Debug, Clone)]
pub(super) struct MapText {
    pub name: String,
    pub from: Space,
    pub to: Space,
    pub vars: Vec<String>,
    pub body: String,
    /// 値を類 $[\cdot]$ で書いたか
    pub class: bool,
}

impl MapText {
    /// `f([x, y])` の見せ方
    pub fn left(&self) -> String {
        let sep = if matches!(self.from.kind, Kind::Proj(_)) { " : " } else { ", " };
        let inner = self.vars.iter().map(|v| super::super::pretty(v)).collect::<Vec<_>>().join(sep);
        let name = self.shown();
        if self.from.divided() { format!("{name}([{inner}])") } else { format!("{name}({inner})") }
    }

    /// 見せる名前（phi は φ）
    pub fn shown(&self) -> String {
        crate::expand::screen_name(&self.name)
    }

    /// 値の文に、代表の成分を入れたもの
    pub fn at(&self, args: &[String]) -> Option<String> {
        let args: Vec<String> = args.iter().map(|a| format!("({a})")).collect();
        (args.len() == self.vars.len()).then(|| crate::algebra::put(&self.body, &self.vars.iter().collect::<Vec<_>>(), &args)).flatten()
    }
}

/// 答え 1 つ
#[derive(Debug, Clone)]
pub(super) enum Truth {
    Yes,
    /// 偽と、その例
    No(String),
    Open,
}

/// 写像の値（文字の式）
pub(super) struct Rule {
    pub parts: Vec<Term>,
    /// 見せる値（$S^1$ への写像は、`parts` が角なので、書いたままの値）
    shown: Vec<Term>,
}

/// 文の式を、文字 `vars` を残した式に。`real` なら文字は実数、`integer` なら整数
pub(super) fn terms(row: &Row, text: &str, vars: &[String], real: bool, integer: bool) -> Result<Vec<Term>, String> {
    let e = crate::parser::parse_with(text, &crate::expand::names()).map_err(|e| e.to_string())?;
    super::super::super::note_sliders(text, row.params);
    let defs = crate::expand::current_defs();
    let made = crate::exact::with_work_limit(WORK, || {
        let mut c = crate::exact::convert::Converter::new(&defs, row.params);
        if real {
            c.with_letters(vars, if integer { vars } else { &[] }, &e)
        } else {
            c.term_with(vars.iter().map(|n| (n.clone(), Term::Sym(n.clone()))).collect(), &e)
        }
    })
    .0;
    match made {
        Ok(Term::Tuple(v)) => Ok(v),
        Ok(t) => Ok(vec![t]),
        Err(_) => Err(format!("値の式「{}」を、文字のまま計算できません", super::super::pretty(text))),
    }
}

/// $S^1$ への値を、角に: $(\cos u,\sin u)$ と $e^{iu}$
fn angle(parts: &[Term]) -> Option<Term> {
    use crate::functions::Func::{Cos, Sin};
    match parts {
        [Term::Fn(Cos, a), Term::Fn(Sin, b)] if a == b => a.first().cloned(),
        [Term::Pow(b, e)] if **b == Term::Atom(Atom::E) => Some(mul(vec![(**e).clone(), neg(Term::Atom(Atom::I))])),
        [Term::Fn(crate::functions::Func::Exp, e)] => Some(mul(vec![e.first()?.clone(), neg(Term::Atom(Atom::I))])),
        _ => None,
    }
}

pub(super) struct Checked {
    pub well: Truth,
    /// 値が行き先に入るか
    pub inside: Truth,
    pub injective: Truth,
    pub surjective: Truth,
    pub hom: Truth,
    /// 自分への全単射を何回続けると元に戻るか（0 は、何回でも戻らない）
    pub order: Option<u64>,
    pub notes: Vec<String>,
    /// 有限の写像の表（元の文・値の文・値の番号の並び）
    pub table: Option<Table>,
}

pub(super) struct Table {
    pub from: Vec<String>,
    pub to: Vec<String>,
    pub image: Vec<usize>,
}

fn rational_term(n: i64, d: u64) -> Term {
    Term::rat(n, d)
}

/// 例に使う代表の候補
fn samples(from: Option<&Flat>, space: &Space, letters: usize) -> Vec<Vec<Term>> {
    let i = || Term::Atom(Atom::I);
    let complex = matches!(&space.kind, Kind::Plane(p) if !p.real()) || matches!(space.kind, Kind::Proj(_)) || from.is_some_and(|f| f.complex && letters == 1);
    let one: Vec<Term> = match from {
        Some(f) if f.axes.iter().all(|a| *a == Axis::Whole) => (0..24).chain([-1, -2]).map(Term::int).collect(),
        _ if complex => vec![Term::one(), Term::int(2), i(), Term::zero(), add(vec![Term::one(), i()]), add(vec![Term::one(), mul(vec![Term::int(2), i()])]), rational_term(1, 2)],
        _ => {
            let denominators: Vec<u64> = match from.and_then(|f| f.local.as_ref()).and_then(|m| u64::try_from(m).ok()) {
                Some(m) => vec![m, m * m, m * m * m],
                None => vec![4, 3, 2, 5, 6, 7],
            };
            let mut out = vec![Term::zero()];
            out.extend(denominators.into_iter().map(|d| rational_term(1, d)));
            out.extend([Term::one(), rational_term(2, 3), Term::int(2)]);
            out
        }
    };
    let mut out: Vec<Vec<Term>> = vec![Vec::new()];
    let each = if letters == 1 { one.len() } else { 6 };
    for _ in 0..letters {
        out = out.iter().flat_map(|p| one.iter().take(each).map(move |x| p.iter().cloned().chain([x.clone()]).collect())).collect();
    }
    out
}

fn complex(t: &Term) -> Option<Complex64> {
    let (re, im) = crate::exact::ball::value(t, 64).ok()?.to_f64();
    let z = Complex64::new(re, im);
    z.is_finite().then_some(z)
}

/// 値が、行き先で同じ点か（小数で、はっきり違うときだけ偽。決められなければ None）
fn matched(flat: Option<&Flat>, plane: Option<&plane::Plane>, a: &[Term], b: &[Term]) -> Option<bool> {
    if a.iter().chain(b).any(|t| complex(t).is_none()) {
        return None;
    }
    if let Some(f) = flat {
        let d: Vec<Term> = a.iter().zip(b).map(|(x, y)| sub(x.clone(), y.clone())).collect();
        return match f.trivial(&d) {
            Some(v) => Some(v),
            None => {
                let v: Vec<Complex64> = d.iter().filter_map(complex).collect();
                (f.quot.is_none() && v.iter().any(|z| z.norm() > 1e-6)).then_some(false)
            }
        };
    }
    match (plane, a, b) {
        (Some(p), [a], [b]) => p.same(a, b).ok(),
        _ => None,
    }
}

/// 写像を調べる
pub(super) fn check(row: &Row, m: &MapText) -> Result<Checked, String> {
    let (from, mut to) = (Flat::new(row, &m.from)?, Flat::new(row, &m.to)?);
    let n = m.vars.len();
    let source_plane = if let Kind::Plane(p) = &m.from.kind { Some(plane::Plane::new(row, p)?) } else { None };
    let target_plane = if let Kind::Plane(p) = &m.to.kind { Some(plane::Plane::new(row, p)?) } else { None };
    if let Some(f) = &from {
        let want = if f.complex && n == 1 { 1 } else { f.axes.len() };
        if n != want {
            return Err(format!("{} の点の代表は、数 {want} 個で書いてください（{} は {n} 個です）", f.label, m.left()));
        }
    }
    if let Kind::Proj(k) = m.from.kind {
        if n != k + 1 {
            return Err(format!("{} の点は、斉次座標 {} 個で書いてください", m.from.label(), k + 1));
        }
    }
    let axes_whole = from.as_ref().is_some_and(|f| f.axes.iter().all(|a| *a == Axis::Whole));
    let real = from.as_ref().is_some_and(|f| !(f.complex && n == 1)) || source_plane.as_ref().is_some_and(|p| p.real);
    let mut parts = terms(row, &m.body, &m.vars, real, axes_whole)?;
    let mut notes = Vec::new();
    let shown = parts.clone();
    if matches!(m.to.kind, Kind::Circle) {
        match angle(&parts) {
            Some(u) => parts = vec![u],
            None => return Err("S^1 への写像は、値を (cos u, sin u) か e^{iu} の形で書いてください".into()),
        }
        if parts.iter().any(|p| !real_valued(p, &m.vars)) {
            return Err("S^1 への写像の角が、実数と分かりません".into());
        }
    }
    if let Some(t) = &mut to {
        // 平面の点の座標 (x, y) で書いた複素数
        if t.complex && parts.len() == 2 {
            t.complex = false;
        }
        let want = if t.complex { 1 } else { t.axes.len() };
        if parts.len() != want {
            return Err(format!("{} の値は、{} の点の成分 {want} 個で書いてください（{} 個あります）", m.left(), t.label, parts.len()));
        }
    }
    let rule = Rule { parts, shown };
    let gens: Vec<Move> = match (&from, &source_plane) {
        (Some(f), _) => f.generators(n).into_iter().map(Move::Add).collect(),
        (_, Some(p)) => p.moves(),
        _ if matches!(m.from.kind, Kind::Proj(_)) => vec![Move::Times(Term::Sym(LAMBDA.into()))],
        _ => Vec::new(),
    };
    let same = |a: &[Term], b: &[Term]| matched(to.as_ref(), target_plane.as_ref(), a, b);
    let mut well = Truth::Yes;
    for g in &gens {
        match invariant(&rule, m, axes_whole, g, to.as_ref(), target_plane.as_ref()) {
            Some(true) => {}
            shown => {
                let example = counterexample(&rule, m, from.as_ref(), g, &same);
                match (example, shown) {
                    (Some(e), _) => {
                        well = Truth::No(e);
                        break;
                    }
                    (None, _) => well = Truth::Open,
                }
            }
        }
    }
    let mut out = Checked { well, inside: Truth::Yes, injective: Truth::Open, surjective: Truth::Open, hom: Truth::Open, order: None, notes: Vec::new(), table: None };
    if let Some(t) = &to {
        out.inside = inside(&rule, m, from.as_ref(), t);
    }
    if matches!(out.well, Truth::Yes) && matches!(out.inside, Truth::Yes) {
        match (&from, &to) {
            (Some(f), Some(t)) => between(&rule, m, f, t, &mut out, &mut notes),
            (None, _) => {
                if let Some(p) = &source_plane {
                    p.fibres(&rule.parts, &m.vars, &m.to, &mut out, &mut notes);
                }
            }
            _ => {}
        }
    }
    out.notes = notes;
    Ok(out)
}

/// 実数の文字で、実数の値になる式か
fn real_valued(t: &Term, vars: &[String]) -> bool {
    match linear(t, vars) {
        Some((c, b)) => c.iter().chain([&b]).all(|x| crate::exact::term::re_im(x).is_some_and(|p| zero(&p.1))),
        None => !crate::exact::term::has_i(t),
    }
}

/// 同じ類の代表に移す動き
pub(super) enum Move {
    Add(Vec<Term>),
    Times(Term),
    /// $z\mapsto az+b$（$a\ne1$, $b\ne0$）
    Affine(Term, Term),
    Conjugate,
}

impl Move {
    fn at(&self, p: &[Term]) -> Option<Vec<Term>> {
        Some(match self {
            Move::Add(g) => p.iter().zip(g).map(|(x, g)| add(vec![x.clone(), g.clone()])).collect(),
            // λ の例は 2
            Move::Times(Term::Sym(_)) => p.iter().map(|x| mul(vec![Term::int(2), x.clone()])).collect(),
            Move::Times(a) => p.iter().map(|x| mul(vec![a.clone(), x.clone()])).collect(),
            Move::Affine(a, b) => p.iter().map(|x| add(vec![mul(vec![a.clone(), x.clone()]), b.clone()])).collect(),
            Move::Conjugate => p.iter().map(|x| crate::exact::term::re_im(x).map(|(re, im)| sub(re, mul(vec![im, Term::Atom(Atom::I)])))).collect::<Option<_>>()?,
        })
    }

    fn change(&self, k: usize) -> Change {
        match self {
            Move::Add(g) => Change::plus(g[k].clone()),
            Move::Times(a) => Change::by(a.clone()),
            Move::Conjugate => Change::mirrored(),
            Move::Affine(..) => Change::unknown(),
        }
    }
}

/// 動き `g` で、値の類が変わらないか（示せたときだけ真、変わると示せたときだけ偽）
fn invariant(rule: &Rule, m: &MapText, integers: bool, g: &Move, to: Option<&Flat>, plane: Option<&plane::Plane>) -> Option<bool> {
    let vars = &m.vars;
    // 整数の上の多項式: 差は次数の低い多項式なので、次数 + 1 個ずつの点で決まる
    if let (true, Move::Add(_), Some(t)) = (integers, g, to) {
        let deg = rule.parts.iter().map(|p| degrees(p, vars)).try_fold(vec![0; vars.len()], |a, d| Some(a.iter().zip(d?).map(|(x, y)| *x.max(&y)).collect::<Vec<u32>>()));
        if let Some(d) = deg.filter(|d| d.iter().map(|d| u64::from(*d) + 1).product::<u64>() <= 3000) {
            let mut all = true;
            for p in grid(&d) {
                let q = g.at(&p)?;
                let gap: Vec<Term> = rule.parts.iter().map(|f| sub(put(f, vars, &q), put(f, vars, &p))).collect();
                all &= t.trivial(&gap)?;
            }
            return Some(all);
        }
    }
    let moved: Vec<Change> = (0..vars.len()).map(|k| g.change(k)).collect();
    let all: Vec<Change> = rule.parts.iter().map(|p| change::of(p, vars, &moved)).collect();
    if all.iter().all(Change::is_same) {
        return Some(true);
    }
    if let (Some(t), Some(d)) = (to, all.iter().map(|c| c.shift.clone()).collect::<Option<Vec<_>>>()) {
        return t.trivial(&d);
    }
    if let (Some(p), [c]) = (plane, all.as_slice()) {
        if c.times.as_ref().is_some_and(|f| p.group(f)) || c.shift.as_ref().is_some_and(|s| p.shifts(s)) {
            return Some(true);
        }
    }
    // 式を簡単にすると 0 になる差
    if let (Some(_), [v]) = (to.filter(|t| t.quot.is_none()), vars.as_slice()) {
        let q = g.at(&[Term::Sym(v.clone())]).filter(|_| !matches!(g, Move::Conjugate | Move::Times(Term::Sym(_))))?;
        let zeroed = rule.parts.iter().all(|f| matches!(crate::exact::zero_test::is_zero(&sub(put(f, vars, &q), f.clone()), v), crate::exact::zero_test::Verdict::Zero));
        if zeroed {
            return Some(true);
        }
    }
    None
}

/// 0〜d の整数の点の全部
fn grid(d: &[u32]) -> Vec<Vec<Term>> {
    let mut out: Vec<Vec<Term>> = vec![Vec::new()];
    for d in d {
        out = out.iter().flat_map(|p| (0..=i64::from(*d)).map(move |k| p.iter().cloned().chain([Term::int(k)]).collect())).collect();
    }
    out
}

/// 点を行に書く文
pub(super) fn at_text(p: &[Term], sep: &str) -> String {
    let one = |t: &Term| crate::exact::term::re_im(t).map_or_else(|| number(t), |(x, y)| plane::complex_text(&x, &y));
    p.iter().map(one).collect::<Vec<_>>().join(sep)
}

fn counterexample(rule: &Rule, m: &MapText, from: Option<&Flat>, g: &Move, same: &dyn Fn(&[Term], &[Term]) -> Option<bool>) -> Option<String> {
    for p in samples(from, &m.from, m.vars.len()) {
        if from.is_some_and(|f| f.holds(&p) == Some(false)) || from.is_none() && p.iter().all(Term::is_zero) {
            continue;
        }
        let q = g.at(&p)?;
        if q == p {
            continue;
        }
        let at = |p: &[Term]| -> Vec<Term> { rule.parts.iter().map(|f| put(f, &m.vars, p)).collect() };
        let (a, b) = (at(&p), at(&q));
        if same(&a, &b) == Some(false) {
            let sep = if matches!(m.from.kind, Kind::Proj(_)) { " : " } else { ", " };
            let class = |v: &[Term]| {
                let t = value_text(v);
                if m.class { format!("[{t}]") } else { t }
            };
            let value = |p: &[Term]| -> Vec<Term> { rule.shown.iter().map(|f| put(f, &m.vars, p)).collect() };
            return Some(format!("[{}] = [{}] なのに、値は {} と {}", at_text(&p, sep), at_text(&q, sep), class(&value(&p)), class(&value(&q))));
        }
    }
    None
}

/// 値の文。分数・根号で書けない値は、近い小数で
fn value_text(v: &[Term]) -> String {
    let exact = |t: &Term| crate::exact::term::re_im(t).map(|(x, y)| plane::complex_text(&x, &y)).filter(|t| t.chars().count() <= 24);
    let one = |t: &Term| {
        exact(t).unwrap_or_else(|| match complex(t) {
            Some(z) if z.im.abs() < 1e-12 => format!("約 {}", crate::views::table::number_text(z.re)),
            Some(z) => format!("約 {} + {}i", crate::views::table::number_text(z.re), crate::views::table::number_text(z.im)).replace("+ -", "− ").replace("+ −", "− "),
            None => number(t),
        })
    };
    match v {
        [t] => one(t),
        v => format!("({})", v.iter().map(one).collect::<Vec<_>>().join(", ")),
    }
}

/// 点 p で、分母が 0 になる所か（tan・sec・cot・csc の極も）
fn pole(t: &Term, vars: &[String], p: &[Term]) -> bool {
    use crate::functions::Func::{Cot, Csc, Ln, Sec, Tan};
    let at = |t: &Term| put(t, vars, p);
    let turns = |t: &Term| crate::exact::term::re_im(&crate::exact::term::div(at(t), Term::Atom(Atom::Pi))).map(|x| x.0);
    match t {
        Term::Num(_) | Term::Atom(_) | Term::Sym(_) => false,
        Term::Add(v) | Term::Mul(v) | Term::Tuple(v) | Term::List(v) | Term::Matrix(_, _, v) => v.iter().any(|x| pole(x, vars, p)),
        Term::Pow(b, e) => pole(b, vars, p) || pole(e, vars, p) || e.as_rat().is_some_and(|q| *q < Rat::ZERO) && uses(b, vars) && change::vanishes(&at(b)),
        Term::Fn(f, v) => {
            v.iter().any(|x| pole(x, vars, p))
                || match (f, v.as_slice()) {
                    (Tan | Sec, [x]) => turns(x).is_some_and(|q| super::super::whole(&sub(q, Term::rat(1, 2)))),
                    (Cot | Csc, [x]) => turns(x).is_some_and(|q| super::super::whole(&q)),
                    (Ln, [x]) => change::vanishes(&at(x)),
                    _ => false,
                }
        }
    }
}

/// 値が行き先の集合（ℤ・ℚ・$\mathbb Z[\frac1m]$・ℝ）に入るか
fn inside(rule: &Rule, m: &MapText, from: Option<&Flat>, to: &Flat) -> Truth {
    let example = || {
        samples(from, &m.from, m.vars.len()).into_iter().filter(|p| from.is_none_or(|f| f.holds(p) != Some(false))).find_map(|p| {
            let v: Vec<Term> = rule.parts.iter().map(|f| put(f, &m.vars, &p)).collect();
            (to.holds(&v) == Some(false)).then(|| format!("{} に {} を入れた値 {} が {} の点でない", m.left(), at_text(&p, ", "), value_text(&v), to.label))
        })
    };
    if let Some(e) = example() {
        return Truth::No(e);
    }
    let sep = if matches!(m.from.kind, Kind::Proj(_)) { " : " } else { ", " };
    let star = matches!(&m.from.kind, Kind::Plane(p) if p.starred());
    let broken = samples(from, &m.from, m.vars.len()).into_iter().find(|p| from.is_none_or(|f| f.holds(p) != Some(false)) && !((star || matches!(m.from.kind, Kind::Proj(_))) && p.iter().all(Term::is_zero)) && rule.parts.iter().any(|t| pole(t, &m.vars, p)));
    if let Some(p) = broken {
        let p = at_text(&p, sep);
        return Truth::No(format!("{} の値が、{} で決まらない（分母が 0）", m.left(), if m.from.divided() { format!("[{p}]") } else { p }));
    }
    if matches!(m.to.kind, Kind::Units) {
        // 0 にならないと言えるのは、指数関数と、0 でない数を掛けたもの
        let power = |t: &Term| matches!(t, Term::Pow(b, _) if !uses(b, &m.vars) && !change::vanishes(b)) || !uses(t, &m.vars) && !change::vanishes(t);
        let never = match rule.parts.as_slice() {
            [Term::Mul(v)] => v.iter().all(power),
            [t] => power(t),
            _ => false,
        };
        let zero_at = samples(from, &m.from, m.vars.len()).into_iter().find(|p| rule.parts.iter().all(|f| change::vanishes(&put(f, &m.vars, p))));
        return match (never, zero_at) {
            (true, _) => Truth::Yes,
            (_, Some(p)) => Truth::No(format!("[{}] の値が 0 で、ℂ^× の点でない", at_text(&p, ", "))),
            _ => Truth::Open,
        };
    }
    if to.axes.iter().all(|a| *a == Axis::Real) {
        return Truth::Yes;
    }
    let Some(f) = from else { return Truth::Open };
    if rule.parts.iter().all(|p| !uses(p, &m.vars)) {
        return Truth::Yes;
    }
    let deg = rule.parts.iter().map(|p| degrees(p, &m.vars)).collect::<Option<Vec<_>>>();
    if f.axes.iter().all(|a| *a == Axis::Whole) {
        // 整数で整数の値になる多項式かは、次数 + 1 個ずつの点で決まる
        if let Some(d) = deg {
            let top: Vec<u32> = (0..m.vars.len()).map(|k| d.iter().map(|d| d[k]).max().unwrap_or(0)).collect();
            if top.iter().map(|d| u64::from(*d) + 1).product::<u64>() <= 3000 {
                let all: Option<Vec<bool>> = grid(&top).iter().map(|p| to.holds(&rule.parts.iter().map(|f| put(f, &m.vars, p)).collect::<Vec<_>>())).collect();
                return match all {
                    Some(v) if v.iter().all(|x| *x) => Truth::Yes,
                    Some(_) => Truth::No(format!("{} の値が、いつも {} の点とは限らない", m.left(), to.label)),
                    None => Truth::Open,
                };
            }
        }
        return Truth::Open;
    }
    // 有理数の係数の多項式は、有理数を有理数に移す。分母の決まった元は、係数の分母も同じ素数だけのとき
    if f.axes.iter().all(|a| *a == Axis::Rational) && to.axes.iter().all(|a| *a == Axis::Rational) && deg.is_some() {
        let coefficients = rule.parts.iter().map(|p| linear(p, &m.vars).map(|(mut c, b)| { c.push(b); c })).collect::<Option<Vec<_>>>();
        let rational = |t: &Term| t.as_rat().is_some_and(|q| to.local.as_ref().is_none_or(|m| super::space::within(q, m)));
        if coefficients.is_some_and(|c| c.iter().flatten().all(rational)) && (to.local.is_none() || f.local.as_ref().is_some_and(|a| to.local.as_ref().is_some_and(|b| super::space::within(&Rat::from_parts(Int::ONE, unsigned(a)), b)))) {
            return Truth::Yes;
        }
    }
    Truth::Open
}

fn unsigned(n: &Int) -> crate::exact::num::Nat {
    crate::exact::num::Nat::try_from(n.clone()).unwrap_or(crate::exact::num::Nat::ONE)
}

/// 整数の格子 $\mathbb Z^k/\Lambda$ の代表の全部（三角の形の基底で）
fn elements(q: &Quot) -> Vec<Vec<i128>> {
    match q.int.as_slice() {
        [a] if q.axes.len() == 1 => (0..a[0].abs()).map(|k| vec![k]).collect(),
        [a, b] => {
            // (a₁, a₂), (b₁, b₂) を、(p, r), (0, s) に
            let (mut u, mut v) = (*a, *b);
            while v[0] != 0 {
                let k = u[0].div_euclid(v[0]);
                (u, v) = (v, [u[0] - k * v[0], u[1] - k * v[1]]);
            }
            let (p, s) = (u[0].abs(), v[1].abs());
            (0..p).flat_map(|i| (0..s).map(move |j| vec![i, j])).collect()
        }
        _ => Vec::new(),
    }
}

fn int_term(v: i128) -> Term {
    Term::Num(Rat::from(Int::from(v)))
}

/// 格子で割った空間の間の写像の、単射・全射など
fn between(rule: &Rule, m: &MapText, f: &Flat, t: &Flat, out: &mut Checked, notes: &mut Vec<String>) {
    let lines: Option<Vec<(Vec<Term>, Term)>> = rule.parts.iter().map(|p| linear(p, &m.vars)).collect();
    let linear_map = lines.as_ref().map(|l| {
        let base: Vec<Term> = l.iter().map(|x| x.1.clone()).collect();
        t.trivial(&base)
    });
    if linear_map == Some(Some(true)) {
        out.hom = Truth::Yes;
    }
    if linear_map == Some(Some(false)) {
        out.hom = Truth::No(format!("単位元 {} が {} に移る", f.class_text(&vec![Term::zero(); f.axes.len()]), class_at(rule, m, t, &vec![Term::zero(); m.vars.len()])));
    }
    let size = f.quot.as_ref().map_or(0, Quot::count);
    let goal = t.quot.as_ref().map_or(0, Quot::count);
    if size > 0 && size <= LISTED && goal <= LISTED {
        return finite(rule, m, f, t, out);
    }
    let Some(lines) = lines else { return round(rule, m, f, t, out, notes) };
    if size > 0 && goal > 0 {
        // ℤ/n → ℤ/m の ka + c
        if let ([(k, _)], 1, 1) = (lines.as_slice(), f.axes.len(), t.axes.len()) {
            if let Some(k) = k[0].as_rat().and_then(as_int) {
                let (n, d) = (Int::from(size), Int::from(goal));
                let g = gcd(&modulo(&k, &d), &d);
                let image = &d / &g;
                out.injective = if image == n { Truth::Yes } else { Truth::No(format!("[0] と [{image}] の値が同じ")) };
                out.surjective = if g == Int::ONE { Truth::Yes } else { Truth::No(format!("値の類は {image} 個だけ")) };
            }
        }
        return;
    }
    if m.vars.len() > 1 && f.complex || t.axes.len() > 2 || f.axes.len() > 2 {
        return;
    }
    lattices(&lines, m, f, t, out, notes);
}

fn class_at(rule: &Rule, m: &MapText, t: &Flat, p: &[Term]) -> String {
    t.class_text(&rule.parts.iter().map(|f| put(f, &m.vars, p)).collect::<Vec<_>>())
}

/// 有限の写像: 全部の元で
fn finite(rule: &Rule, m: &MapText, f: &Flat, t: &Flat, out: &mut Checked) {
    let (Some(a), Some(b)) = (&f.quot, &t.quot) else { return };
    let from = elements(a);
    let name = |q: &Flat, p: &[i128]| q.class_text(&p.iter().map(|x| int_term(*x)).collect::<Vec<_>>());
    let mut keys: Vec<String> = elements(b).iter().map(|p| name(t, p)).collect();
    // 行き先が無限（ℝ/ℤ・ℤ）なら、出てきた値を並べる
    let whole_target = !keys.is_empty();
    let mut index: std::collections::HashMap<String, usize> = keys.iter().cloned().enumerate().map(|(k, t)| (t, k)).collect();
    let mut image = Vec::with_capacity(from.len());
    for p in &from {
        let at: Vec<Term> = p.iter().map(|x| int_term(*x)).collect();
        let value: Vec<Term> = rule.parts.iter().map(|f| put(f, &m.vars, &at)).collect();
        if t.split(&value).is_none_or(|v| v.iter().any(|x| x.as_rat().is_none())) {
            return;
        }
        let key = t.class_text(&value);
        let next = keys.len();
        let k = *index.entry(key.clone()).or_insert(next);
        if k == next {
            keys.push(key);
        }
        image.push(k);
    }
    let mut first = vec![None; keys.len()];
    out.injective = Truth::Yes;
    for (k, v) in image.iter().enumerate() {
        match first[*v] {
            None => first[*v] = Some(k),
            Some(j) if matches!(out.injective, Truth::Yes) => out.injective = Truth::No(format!("{} と {} の値が同じ", name(f, &from[j]), name(f, &from[k]))),
            _ => {}
        }
    }
    out.surjective = match first.iter().position(Option::is_none) {
        _ if !whole_target => Truth::No(format!("値の類は {} 個だけ", keys.len())),
        None => Truth::Yes,
        Some(k) => Truth::No(format!("{} が値に出ない", keys[k])),
    };
    // 準同型か: 1 次式でなければ、全部の組で
    if matches!(out.hom, Truth::Open) && from.len() <= PAIRS {
        let texts: std::collections::HashMap<String, usize> = from.iter().enumerate().map(|(k, p)| (name(f, p), k)).collect();
        let value = |k: usize| -> Vec<Term> {
            let at: Vec<Term> = from[k].iter().map(|x| int_term(*x)).collect();
            rule.parts.iter().map(|g| put(g, &m.vars, &at)).collect()
        };
        let values: Vec<Vec<Term>> = (0..from.len()).map(value).collect();
        let mut hom = Truth::Yes;
        'all: for i in 0..from.len() {
            for j in 0..=i {
                let sum: Vec<i128> = from[i].iter().zip(&from[j]).map(|(a, b)| a + b).collect();
                let Some(&k) = texts.get(&name(f, &sum)) else { return };
                let both: Vec<Term> = values[i].iter().zip(&values[j]).map(|(a, b)| add(vec![a.clone(), b.clone()])).collect();
                if t.class_text(&both) != keys[image[k]] {
                    hom = Truth::No(format!("{0} + {1} の値は {2} で、値の和 {3} と違う", name(f, &from[i]), name(f, &from[j]), keys[image[k]], t.class_text(&both)));
                    break 'all;
                }
            }
        }
        out.hom = hom;
    }
    if m.from.label() == m.to.label() && matches!((&out.injective, &out.surjective), (Truth::Yes, Truth::Yes)) {
        out.order = cycles(&from.iter().map(|p| index[&name(f, p)]).collect::<Vec<_>>(), &image);
    }
    let texts = from.iter().map(|p| name(f, p)).collect();
    out.table = Some(Table { from: texts, to: keys, image });
}

/// 置換の、輪の長さの最小公倍数（大きすぎれば None）
fn cycles(own: &[usize], image: &[usize]) -> Option<u64> {
    let mut next = vec![0; image.len()];
    own.iter().zip(image).for_each(|(a, b)| next[*a] = *b);
    let mut seen = vec![false; next.len()];
    let mut out = 1u64;
    for k in 0..next.len() {
        let (mut at, mut len) = (k, 0u64);
        while !seen[at] {
            seen[at] = true;
            at = next[at];
            len += 1;
        }
        if len > 1 {
            let g = |mut a: u64, mut b: u64| {
                while b > 0 {
                    (a, b) = (b, a % b);
                }
                a
            };
            out = (out / g(out, len)).checked_mul(len)?;
        }
    }
    Some(out)
}

/// 1 次式: 割る側の基底を、行き先の基底で書いた行列で決める
fn lattices(lines: &[(Vec<Term>, Term)], m: &MapText, f: &Flat, t: &Flat, out: &mut Checked, notes: &mut Vec<String>) {
    let zeros = lines.iter().all(|(c, _)| c.iter().all(change::vanishes));
    let point = f.axes.len() == 1 && f.axes[0] == Axis::Real || f.axes.len() == 2 && f.axes.iter().all(|a| *a == Axis::Real);
    if zeros {
        out.injective = Truth::No("どの元の値も同じ".into());
        out.surjective = Truth::No("値の類は 1 個だけ".into());
        return;
    }
    let real_target = t.axes.iter().all(|a| *a == Axis::Real);
    // 向きの行列（行き先の軸 × 始まりの軸）
    let Some(columns) = directions(lines, m, f, t) else { return };
    let rank = match (columns.as_slice(), t.axes.len()) {
        ([a, b], 2) => if zero(&super::super::cross(a, b)) { 1 } else { 2 },
        _ => 1,
    };
    if !point || !real_target {
        return dotted(&columns, f, t, out);
    }
    let rank_from = f.quot.as_ref().map_or(0, |q| q.basis.len());
    out.surjective = if rank == t.axes.len() {
        Truth::Yes
    } else {
        // トーラスの中の直線は、閉じていても、詰まっていても、全部にはならない
        Truth::No("値は 1 本の線の上だけ".into())
    };
    if rank < f.axes.len() {
        out.injective = Truth::No("値の変わらない向きがある".into());
        return;
    }
    // 単射か: 値が格子に入るのは、始まりの格子の点だけか。基底どうしが整数の行列で移り合う
    match (&f.quot, &t.quot) {
        (_, None) => out.injective = if rank_from == 0 { Truth::Yes } else { Truth::Open },
        (None, Some(_)) => {
            // 平面・直線全体から: 行き先の格子に当たる点が 0 のほかにあるか
            if f.axes.len() == t.axes.len() {
                out.injective = Truth::No(preimage(&columns, f, t).unwrap_or_else(|| "終域の格子の点に移る、0 でない元がある".into()));
            }
        }
        (Some(a), Some(b)) if a.basis.len() == a.axes.len() && b.basis.len() == b.axes.len() => {
            let moved: Vec<Vec<Term>> = a.basis.iter().map(|g| apply(&columns, g)).collect();
            let rows: Option<Vec<Vec<i128>>> = moved.iter().map(|v| b.coords(v).0.iter().map(super::super::int).collect()).collect();
            let Some(rows) = rows else { return };
            match rows.as_slice() {
                [r] if r.len() == 1 => {
                    let k = r[0].unsigned_abs();
                    sheets(k, f, m, out, notes, r[0]);
                }
                [r, s] if r.len() == 2 => {
                    let d = r[0] * s[1] - r[1] * s[0];
                    let k = d.unsigned_abs();
                    out.injective = if k == 1 { Truth::Yes } else { Truth::No(format!("値の類 1 つに、元の類が {k} 個ずつ移る")) };
                    notes.push(format!("割る側の基底を整数の行列で移し、その行列式は {}{}", d.to_string().replace('-', "−"), if k == 1 { "（面積は変わらない）".to_string() } else { format!("（面積が {k} 倍に延びる）") }));
                }
                // 円からトーラスへ: 成分の公約数が 1 なら、自分と重ならない閉じた線
                [r] => {
                    let g = r.iter().fold(0u128, |g, x| { let (mut a, mut b) = (g, x.unsigned_abs()); while b > 0 { (a, b) = (b, a % b); } a });
                    out.injective = if g == 1 { Truth::Yes } else { Truth::No(format!("値の類 1 つに、元の類が {g} 個ずつ移る")) };
                }
                _ => {}
            }
        }
        _ => {}
    }
}

/// 円から円へ k 重に巻く
fn sheets(k: u128, f: &Flat, m: &MapText, out: &mut Checked, notes: &mut Vec<String>, signed: i128) {
    if k == 1 {
        out.injective = Truth::Yes;
        let shifted = matches!(out.hom, Truth::No(_));
        if m.from.label() == m.to.label() && !shifted {
            out.order = Some(if signed == 1 { 1 } else { 2 });
        }
    } else {
        let other = f.quot.as_ref().map(|q| f.class_text(&[mul(vec![q.basis[0][0].clone(), Term::Num(Rat::from_parts(Int::ONE, k.into()))])]));
        out.injective = Truth::No(format!("[0] と {} の値が同じ", other.unwrap_or_default()));
    }
    notes.push(format!("円が円に {} 回巻き付きます{}", k, if signed < 0 { "（逆向き）" } else { "" }));
}

fn preimage(columns: &[Vec<Term>], f: &Flat, t: &Flat) -> Option<String> {
    let q = t.quot.as_ref()?;
    if columns.len() != 1 || f.axes.len() != 1 {
        return None;
    }
    let x = crate::exact::term::div(q.basis[0][0].clone(), columns[0][0].clone());
    Some(format!("0 と {} の値が同じ", number(&x)))
}

fn apply(columns: &[Vec<Term>], v: &[Term]) -> Vec<Term> {
    super::super::combine(&v.iter().zip(columns).map(|(c, col)| (c.clone(), col.as_slice())).collect::<Vec<_>>())
}

/// 始まりの軸ごとに、値の動く向き（行き先の軸の成分）
fn directions(lines: &[(Vec<Term>, Term)], m: &MapText, f: &Flat, t: &Flat) -> Option<Vec<Vec<Term>>> {
    let column = |k: usize, by: Term| t.split(&lines.iter().map(|(c, _)| mul(vec![c[k].clone(), by.clone()])).collect::<Vec<_>>());
    if f.complex && m.vars.len() == 1 {
        return Some(vec![column(0, Term::one())?, column(0, Term::Atom(Atom::I))?]);
    }
    (0..m.vars.len()).map(|k| column(k, Term::one())).collect()
}

/// 整数・有理数の軸から、または整数・有理数の軸へ（1 次元だけ）
fn dotted(columns: &[Vec<Term>], f: &Flat, t: &Flat, out: &mut Checked) {
    let ([c], 1) = (columns, t.axes.len()) else { return };
    let k = &c[0];
    let (a, b) = (f.axes[0], t.axes[0]);
    let period = |x: &Flat| x.quot.as_ref().map(|q| q.basis[0][0].clone());
    match (a, period(f), b, period(t)) {
        // ℤ → ℤ/n・ℝ/ℤ・ℤ・ℝ
        (Axis::Whole, None, _, None) => {
            out.injective = Truth::Yes;
            out.surjective = match b {
                Axis::Whole if change::equal(k, &Term::one()) || change::equal(k, &Term::int(-1)) => Truth::Yes,
                Axis::Whole => Truth::No(format!("値は、どれも {} の倍数だけ離れている", number(k))),
                _ => Truth::No("値は、とびとびの点だけ".into()),
            };
        }
        (Axis::Whole, None, _, Some(l)) => {
            let q = crate::exact::term::div(k.clone(), l.clone());
            match super::super::rational(&q) {
                Ok(Some(r)) => {
                    let n = Int::from(r.denominator().clone());
                    out.injective = Truth::No(format!("0 と {n} の値が同じ"));
                    out.surjective = if b == Axis::Whole && change::equal(&Term::Num(Rat::from(n.clone())), &abs(&l)) { Truth::Yes } else { Truth::No(format!("値の類は {n} 個だけ")) };
                }
                Ok(None) => {
                    out.injective = Truth::Yes;
                    out.surjective = Truth::No("値の類は、番号の付く数だけ".into());
                }
                Err(()) => {}
            }
        }
        // ℚ/ℤ・ℤ[1/m]/ℤ の自分への k 倍
        (Axis::Rational, Some(l), Axis::Rational, Some(r)) if change::equal(&l, &r) => {
            let Some(q) = k.as_rat().and_then(as_int) else { return };
            let size = if q < Int::ZERO { -q.clone() } else { q.clone() };
            let common = f.local.as_ref().map_or_else(|| size.clone(), |m| part(&size, m));
            out.injective = if common == Int::ONE { Truth::Yes } else { Truth::No(format!("[0] と [1/{common}] の値が同じ")) };
            let same_primes = match (&f.local, &t.local) {
                (None, _) => true,
                (Some(a), Some(b)) => super::space::within(&Rat::from_parts(Int::ONE, unsigned(b)), a),
                (Some(_), None) => false,
            };
            // 割り算ができる群なので、0 でない整数倍はいつも全射
            out.surjective = if same_primes { Truth::Yes } else { Truth::No("値の分母は、決まった素数の積だけ".into()) };
        }
        _ => {}
    }
}

fn abs(t: &Term) -> Term {
    if super::super::negative(t) { neg(t.clone()) } else { t.clone() }
}

/// n の、m と共通の素因数だけの部分
fn part(n: &Int, m: &Int) -> Int {
    let (mut rest, mut out) = (n.clone(), Int::ONE);
    loop {
        let g = gcd(&rest, m);
        if g == Int::ONE {
            return out;
        }
        rest /= g.clone();
        out *= g;
    }
}

/// 1 次式でない、円・トーラスからの連続な写像: 巻く回数から言えること
fn round(rule: &Rule, m: &MapText, f: &Flat, t: &Flat, out: &mut Checked, notes: &mut Vec<String>) {
    let Some(a) = &f.quot else { return };
    let compact = f.axes.iter().all(|x| *x == Axis::Real) && a.basis.len() == f.axes.len();
    if !compact || !t.axes.iter().all(|x| *x == Axis::Real) || !rule.parts.iter().all(continuous) {
        return;
    }
    if t.quot.is_none() {
        // 円やトーラスの連続な像は、閉じていて有界
        out.surjective = Truth::No(format!("連続な値は、{} の限られた範囲に収まる", t.label));
        if t.axes.len() == 1 {
            out.injective = Truth::No("円をぐるっと回って元の値に戻るには、同じ値を 2 回通る".into());
        }
        return;
    }
    let ([l], [_], Some(b)) = (a.basis.as_slice(), t.axes.as_slice(), &t.quot) else { return };
    let moved = [Change::plus(l[0].clone())];
    let Some(shift) = change::of(&rule.parts[0], &m.vars, &moved).shift else { return };
    let Some(k) = super::super::int(&crate::exact::term::div(shift, b.basis[0][0].clone())) else { return };
    notes.push(format!("円を 1 周する間に、値は円を {} 回まわります（写像度 {0}）", k.to_string().replace('-', "−")));
    if k != 0 {
        out.surjective = Truth::Yes;
    }
    if k.abs() == 1 {
        notes.push("単射か（同じ値を 2 回通らないか）は、1 次式でないので決めていません".into());
    }
    if k.abs() != 1 {
        out.injective = Truth::No(if k == 0 { "写像度が 0 なので、同じ値を 2 回通る".into() } else { "2 回以上まわるので、同じ値を何度も通る".into() });
    }
}

/// 実数全体でつながった値の式か（分母・floor・log が無い）
fn continuous(t: &Term) -> bool {
    use crate::functions::Func::{Abs, Atan, Conj, Cos, Cosh, Exp, Im, Re, Sin, Sinh, Tanh};
    match t {
        Term::Num(_) | Term::Atom(_) | Term::Sym(_) => true,
        Term::Add(v) | Term::Mul(v) | Term::Tuple(v) => v.iter().all(continuous),
        Term::Pow(b, e) => {
            let power = e.as_rat().and_then(as_int).is_some_and(|k| k >= Int::ZERO);
            continuous(b) && power || b.is_number() && crate::exact::term::is_positive_number(b) && continuous(e)
        }
        Term::Fn(Sin | Cos | Abs | Exp | Atan | Sinh | Cosh | Tanh | Re | Im | Conj, v) => v.iter().all(continuous),
        _ => false,
    }
}

/// 写像の行の答え
pub(super) fn row(row: &Row, m: &MapText) -> Result<Scene, String> {
    let c = check(row, m)?;
    let left = m.left();
    let head = format!("{}: {} → {}", m.shown(), m.from.label(), m.to.label());
    let mut s = match (&c.well, &c.inside) {
        (_, Truth::No(e)) => Scene::new(format!("成り立たない（偽）: {head} の写像になりません（{e}）")),
        (Truth::No(e), _) => Scene::new(format!("成り立たない（偽）: {left} の値は、代表の取り方で変わるので、写像になりません（{e}）")),
        (Truth::Open, _) => return Err(format!("{left} の値が代表の取り方によらないかを、式から決められません")),
        (Truth::Yes, inside) => {
            let shape = match (&c.injective, &c.surjective) {
                (Truth::Yes, Truth::Yes) => "全単射".to_string(),
                (a, b) => {
                    let one = |t: &Truth, word: &str| match t {
                        Truth::Yes => Some(word.to_string()),
                        Truth::No(why) => Some(format!("{word}でない（{why}）")),
                        Truth::Open => None,
                    };
                    [one(a, "単射"), one(b, "全射")].into_iter().flatten().collect::<Vec<_>>().join("・")
                }
            };
            let hom = match &c.hom {
                Truth::Yes => "足し算を保つ（準同型）".to_string(),
                Truth::No(why) => format!("準同型でない（{why}）"),
                Truth::Open => String::new(),
            };
            let order = match c.order {
                Some(1) => "どの元も動かさない".to_string(),
                Some(k) if k > 1 => format!("{k} 回続けると、すべての元が最初の位置に戻る（位数 {k}）"),
                _ => String::new(),
            };
            let words: Vec<String> = [shape, hom, order].into_iter().filter(|t| !t.is_empty()).collect();
            let known = if m.from.divided() { format!("{left} の値は、代表の取り方で変わりません") } else { "どの点の値も決まります".into() };
            let mut s = Scene::new(format!("成り立つ（真）: {known}（{head}）{}{}", if words.is_empty() { "" } else { "。" }, words.join("。")));
            if matches!(inside, Truth::Open) {
                s.note(format!("値がいつも {} に入るかは、式から決められません", m.to.label()));
            }
            s
        }
    };
    c.notes.iter().for_each(|n| s.note(n.clone()));
    if matches!(c.well, Truth::No(_)) && c.notes.is_empty() {
        s.note("代表を取りかえると値の類が変わるので、類ごとに 1 つの値が決まりません");
    }
    if row.draw {
        picture::map(row, m, &c, &mut s);
    }
    Ok(s)
}

/// 使う行の `f([3])` のために: 代表の取り方によらないか
pub(super) fn usable(row: &Row, m: &MapText) -> Result<(), String> {
    let c = check(row, m)?;
    let left = m.left();
    match (c.well, c.inside) {
        (Truth::No(e), _) => Err(format!("{left} は代表の取り方で値が変わるので、商の上の写像になりません（{e}）")),
        (_, Truth::No(e)) => Err(format!("{} は {} への写像になりません（{e}）", m.shown(), m.to.label())),
        (Truth::Open, _) => Err(format!("{left} が代表の取り方によらないことを確かめられないので、値を決められません")),
        _ => Ok(()),
    }
}

/// `f([1/3])` の引数を、代表の成分に
pub(super) fn arguments(inner: &str) -> Vec<String> {
    let t = inner.trim();
    let t = t.strip_prefix('(').and_then(|x| x.strip_suffix(')')).filter(|x| split_args(x).is_some_and(|p| p.len() > 1)).unwrap_or(t);
    let by = if crate::views::set_of_sets::split(t, |c| c == ':').len() > 1 { ':' } else { ',' };
    crate::views::set_of_sets::split(t, |c| c == by).into_iter().map(|p| p.trim().to_string()).collect()
}
