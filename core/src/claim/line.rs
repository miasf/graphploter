//! 数直線の集合どうしの包含（文書 26 の SN12）: 両辺を点と区間の並び（[`crate::line_set`]）にして、端の開閉まで比べる。
//!
//! - 集合は「整数の所」と「整数でない所」に分けて持つ（[`Line`]）。ℤ・ℕ・$\{x \in \mathbb Z \mid \dots\}$ と区間が混ざっても、
//!   和・共通部分・補集合がそのまま計算でき、終わりの無い ℤ も正確に比べられる
//! - 数直線の全体で解けなければ（$\cos x = 0$）、表示範囲の中だけで比べて [`Reach::Seen`] と答える。それも調べ切れなければ答えない（None）
//! - 反例は、所属の判定（[`crate::belongs`]。SN6）でも確かめる。端が √2 のような丸めた数で、両側の端を同じ点とみなしたときは [`Reach::Numeric`]
//! - ℚ は区間の並びにならないので、点ごとの所属と式の形（[`closed_under`]）で決める

use crate::belongs::{is_rounded, judge, Answer};
use crate::eval::{Params, Program};
use crate::line_set::{self, LineSet, Span};
use crate::logic::{Lit, Op};
use crate::parser::{BinOp, Chain, Constant, Expr, Formula, Rel, SetE};
use num_complex::Complex64 as C;

/// 数直線の計算の変数
const VAR: &str = "#pt0";
/// 1 つの主張の計算を区切る時間 [ms] と、時間を固定したテストでの、調べる整数の数
const LIMIT_MS: f64 = 1000.0;
const LIMIT_STEPS: usize = 20_000;
/// 点 1 つと数える、端の近さ
const NEAR: f64 = 1e-12;

/// 答えがどこまで言えるか
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(super) enum Reach {
    /// 数直線の全体で、端まで正確
    Exact,
    /// 端の値を数値で比べた
    Numeric,
    /// 見えている範囲だけ
    Seen,
}

pub(super) enum Outcome {
    /// 含まれる。`empty` は、見えている範囲に左の集合の点が無かった
    Holds { reach: Reach, empty: bool },
    /// 左にあって右に無い点（分からなければ None）
    Fails(Option<f64>),
    /// 決められない（理由）
    Unsure(String),
}

/// 区切りの時計
struct Clock {
    until: f64,
    steps: usize,
}

impl Clock {
    fn new() -> Clock {
        Clock { until: crate::timing::now_ms() + LIMIT_MS, steps: 0 }
    }

    fn late(&mut self) -> bool {
        self.steps += 1;
        if crate::mesh::fixed_timing() { self.steps > LIMIT_STEPS } else { crate::timing::now_ms() > self.until }
    }
}

/// 数直線の集合 = (ℤ ∩ `whole`) ∪ ((ℝ ∖ ℤ) ∩ `rest`)
#[derive(Clone, Debug)]
pub(crate) struct Line {
    pub(crate) whole: LineSet,
    pub(crate) rest: LineSet,
}

fn all() -> Span {
    Span::new(f64::NEG_INFINITY, f64::INFINITY, true, true)
}

/// [`all`] の別の名前（同じ名前の変数のある所で使う）
fn whole_line() -> Span {
    all()
}

fn line(spans: Vec<Span>) -> LineSet {
    LineSet::of(spans, &|_| 0.0)
}

impl Line {
    fn of(set: LineSet) -> Line {
        Line { whole: set.clone(), rest: set }
    }

    fn zip(&self, o: &Line, f: impl Fn(&LineSet, &LineSet) -> LineSet) -> Line {
        Line { whole: f(&self.whole, &o.whole), rest: f(&self.rest, &o.rest) }
    }

    fn complement(&self) -> Line {
        Line { whole: self.whole.complement(all()), rest: self.rest.complement(all()) }
    }

    pub(crate) fn complete(&self) -> bool {
        self.whole.complete && self.rest.complete
    }

    /// 点だけの集合か（整数の所は、限りのある区間に入る整数だけ）
    fn finite(&self) -> bool {
        self.complete() && self.rest.spans.iter().all(Span::is_point) && self.whole.spans.iter().all(|s| s.lo.is_finite() && s.hi.is_finite())
    }
}

/// 集合を数直線の集合にする道具。`dom` は調べる範囲（None なら数直線の全体）
pub(crate) struct Reader<'a> {
    pub(crate) params: &'a Params,
    pub(crate) dom: Option<(f64, f64)>,
}

impl Reader<'_> {
    pub(crate) fn set(&self, s: &SetE, depth: usize) -> Option<Line> {
        if depth > super::sets::MAX_NAMES {
            return None;
        }
        let two = |a: &SetE, b: &SetE| Some((self.set(a, depth + 1)?, self.set(b, depth + 1)?));
        Some(match s {
            SetE::Empty => Line::of(LineSet::empty()),
            SetE::Named(n) => self.set(&crate::expand::set_def(n)?, depth + 1)?,
            SetE::Numbers('ℝ') => Line::of(line(vec![all()])),
            SetE::Numbers('ℤ') => Line { whole: line(vec![all()]), rest: LineSet::empty() },
            SetE::Numbers('ℕ') => Line { whole: line(vec![Span::closed(1.0, f64::INFINITY)]), rest: LineSet::empty() },
            SetE::Numbers(_) => return None,
            SetE::Finite(_) => {
                let items = crate::relation::enumerate(s, self.params)?;
                let points = items.iter().map(|p| if let [x] = p.as_slice() { Some(Span::point(x + 0.0)) } else { None });
                Line::of(line(points.collect::<Option<_>>()?))
            }
            SetE::Interval { lo, hi, lo_open, hi_open } => {
                let ends = [lo, hi].map(|e| super::sets::expanded(e, self.params).ok());
                let [Some(lo), Some(hi)] = ends else { return None };
                let v = super::sets::numbers(&[lo, hi], self.params)?;
                Line::of(line(vec![Span::new(v[0] + 0.0, v[1] + 0.0, *lo_open, *hi_open)]))
            }
            SetE::Union(a, b) => two(a, b).map(|(a, b)| a.zip(&b, LineSet::union))?,
            SetE::Inter(a, b) => two(a, b).map(|(a, b)| a.zip(&b, LineSet::inter))?,
            SetE::Diff(a, b) => two(a, b).map(|(a, b)| a.zip(&b.complement(), LineSet::inter))?,
            SetE::SymDiff(a, b) => two(a, b).map(|(a, b)| a.zip(&b.complement(), LineSet::inter).zip(&b.zip(&a.complement(), LineSet::inter), LineSet::union))?,
            SetE::Complement(a) => self.set(a, depth + 1)?.complement(),
            _ => {
                let found = crate::logic::member(&Expr::Var(VAR.into()), s, &crate::expand::set_def).ok().and_then(|f| self.formula(&f, VAR));
                let found = match found.filter(|_| !broken_image(s)) {
                    Some(l) if l.complete() => l,
                    found => self.image(s).or(found)?,
                };
                self.settled(found, s)
            }
        })
    }

    /// 変数 1 つの条件の成り立つ所。∃・∀ は、正確に消せるときだけ
    pub(crate) fn formula(&self, f: &Formula, var: &str) -> Option<Line> {
        let sets = crate::expand::set_def;
        let [x0, x1, ..] = crate::expand::view_box();
        let ranges = self.dom.into_iter().collect();
        let opts = crate::logic::QuantOptions { samples: 16, view: (x0, x1), coords: vec![var.to_string()], ranges };
        let (f, _) = crate::logic::eliminate(f, self.params, &opts, &sets).ok().filter(|(_, notes)| notes.is_empty())?;
        let mut out = Line::of(LineSet::empty());
        for clause in crate::logic::clauses(&f, &[], &sets).ok()? {
            let mut rest = Vec::new();
            let mut whole = None;
            let mut never = false;
            let mut integer = None;
            for l in clause {
                if let Some(yes) = whole_number(&l, var) {
                    never |= whole.is_some_and(|w| w != yes);
                    whole = Some(yes);
                    integer = Some(l);
                    continue;
                }
                let side = |e: &Expr| super::sets::expanded(e, self.params).ok().filter(|e| Program::compile_with(e, &[var], self.params).is_ok());
                rest.push(Lit { l: side(&l.l)?, op: l.op, r: side(&l.r)? });
            }
            if never {
                continue;
            }
            // $(-1)^n=1$・$n^n=1$ は、間の実数では値が無いので、整数を 1 つずつ
            if let (Some(true), Some(l)) = (whole, integer.filter(|_| self.turning(&rest, var))) {
                rest.push(l);
            }
            let far = self.dom.is_some() || self.same_far_away(&rest, var);
            let mut set = self.within(line_set::solve_all(&[rest], var, self.params, self.dom));
            set.complete &= far;
            let none = LineSet::empty;
            let part = match whole {
                None => Line::of(set),
                Some(true) => Line { whole: set, rest: none() },
                Some(false) => Line { whole: none(), rest: set },
            };
            out = out.zip(&part, LineSet::union);
        }
        Some(out)
    }

    /// `var` の入った肩を持つべきで、底が負か 0 になりうるものがあるか（ほかの 1 次の条件の範囲で）
    fn turning(&self, clause: &[Lit], var: &str) -> bool {
        let bases = std::cell::RefCell::new(Vec::new());
        for e in clause.iter().flat_map(|l| [&l.l, &l.r]) {
            e.rewrite(&|x| {
                if let Expr::Bin(BinOp::Pow, a, b) = x {
                    if b.uses_var(var) {
                        bases.borrow_mut().push((**a).clone());
                    }
                }
                None
            });
        }
        bases.into_inner().into_iter().any(|a| {
            if !a.uses_var(var) {
                return !super::sets::numbers(std::slice::from_ref(&a), self.params).is_some_and(|v| v[0] > 0.0);
            }
            let straight = |e: &Expr| matches!(e, Expr::Var(_)) || !e.uses_var(var);
            let mut near: Vec<Lit> = clause.iter().filter(|l| straight(&l.l) && straight(&l.r)).cloned().collect();
            near.push(Lit { l: a, op: Op::Le, r: Expr::Num(0.0) });
            let set = line_set::solve_all(&[near], var, self.params, self.dom);
            !(set.complete && set.spans.is_empty())
        })
    }

    /// 解く範囲（±[`line_set::image::FAR`]）の外でも、条件の真偽が変わらないと言えるか。係数の大きくない多項式・分数式は根がその中にある。
    /// ほか（$\ln x = 50$・$x = 10^{20}$）は x = ±10ˢ と置いて、10⁴⁰ までを調べ、その先に変わる所が見つからないことも見る
    fn same_far_away(&self, clause: &[Lit], var: &str) -> bool {
        fn plain(e: &Expr, var: &str, params: &Params) -> bool {
            if !e.uses_var(var) {
                let v = super::sets::numbers(std::slice::from_ref(e), params);
                return v.is_some_and(|v| v[0] == 0.0 || v[0].is_infinite() || (1e-3..=1e3).contains(&v[0].abs()));
            }
            match e {
                Expr::Var(_) => true,
                Expr::Neg(a) => plain(a, var, params),
                Expr::Bin(BinOp::Pow, a, b) => plain(a, var, params) && matches!(**b, Expr::Num(k) if k.fract() == 0.0 && (0.0..=8.0).contains(&k)),
                Expr::Bin(_, a, b) => plain(a, var, params) && plain(b, var, params),
                _ => false,
            }
        }
        let (easy, hard): (Vec<&Lit>, Vec<&Lit>) = clause.iter().partition(|l| plain(&l.l, var, self.params) && plain(&l.r, var, self.params));
        // 多項式の条件（n = 6・0 ≤ x ≤ 1）だけで有界に決まれば、遠くではどれも成り立たない。ほかの条件（約数の和など、重いこともある）は見なくてよい
        if !easy.is_empty() && !hard.is_empty() {
            let near = line_set::solve_all(&[easy.into_iter().cloned().collect()], var, self.params, None);
            if near.complete && near.spans.iter().all(|s| s.lo > -line_set::image::FAR && s.hi < line_set::image::FAR) {
                return true;
            }
        }
        hard.iter().all(|l| {
            [1.0, -1.0].iter().all(|sign| {
                let ten = Expr::Bin(BinOp::Pow, Box::new(Expr::Num(10.0)), Box::new(Expr::Var(var.into())));
                let x = if *sign > 0.0 { ten } else { Expr::Neg(Box::new(ten)) };
                let put = |e: &Expr| e.substitute(&|v: &str| (v == var).then(|| x.clone()));
                let set = line_set::solve_all(&[vec![Lit { l: put(&l.l), op: l.op, r: put(&l.r) }]], var, self.params, Some((12.0, 40.0)));
                let same = set.complete && (set.spans.is_empty() || set.spans == [Span::closed(12.0, 40.0)]);
                // その先の 10³⁰⁷ までの標本に、はっきり違う所があれば（ln x ≤ 100 の x = e¹⁰⁰ ≈ 2.7 × 10⁴³）、遠くまで同じとは言えない。
                // あふれて決められない所は飛ばす
                same && {
                    let holds = !set.spans.is_empty();
                    let xs: Vec<f64> = (0..=1068).map(|k| sign * 10f64.powf(40.0 + 0.25 * f64::from(k))).collect();
                    let at = |e: &Expr| -> Option<Vec<f64>> {
                        let p = Program::compile_with(e, &[var], self.params).ok()?;
                        let mut out = vec![C::new(0.0, 0.0); xs.len()];
                        p.eval_batch(&[&xs], &mut out);
                        Some(out.into_iter().map(crate::eval::as_real).collect())
                    };
                    match (at(&l.l), at(&l.r)) {
                        (Some(a), Some(b)) => a.iter().zip(&b).all(|(a, b)| {
                            let gap = a - b;
                            let clear = gap.is_finite() && gap.abs() > 1e-9 * a.abs().max(b.abs());
                            !clear || holds == match l.op {
                                Op::Eq => false,
                                Op::Ne => true,
                                Op::Lt | Op::Le => gap < 0.0,
                            }
                        }),
                        _ => true,
                    }
                }
            })
        })
    }

    /// 解いた範囲の端を、±∞（全体のとき）か、表示範囲に切ったものに
    fn within(&self, mut set: LineSet) -> LineSet {
        if let Some((lo, hi)) = self.dom {
            return set.inter(&line(vec![Span::closed(lo, hi)]));
        }
        for s in &mut set.spans {
            *s = Span::new(
                if s.lo <= -line_set::image::FAR { f64::NEG_INFINITY } else { s.lo },
                if s.hi >= line_set::image::FAR { f64::INFINITY } else { s.hi },
                s.lo_open,
                s.hi_open,
            );
        }
        set
    }

    /// $t\to\pm\infty$ で近づく端（$\arctan t$ の $\frac\pi2$）の値を、遠くの t の値に詰め直す。像の計算は端を極限から求めて 9 桁に丸めるので、
    /// そのままでは本当の端を少しはみ出し、$\arctan t<\frac\pi2$ に反例があるように見える
    fn with_far_end(&self, mut out: LineSet, f: &Expr, sign: f64) -> LineSet {
        let Ok(p) = Program::compile_with(f, &[VAR], self.params) else { return out };
        let ts: Vec<f64> = [300, 150, 60, 30, 18].map(|k| sign * 10f64.powi(k)).to_vec();
        let mut v = vec![C::new(0.0, 0.0); ts.len()];
        p.eval_batch(&[&ts], &mut v);
        // 大きすぎて計算できない t は除き、残りが同じ値に落ち着いているとき
        let v: Vec<f64> = v.into_iter().map(crate::eval::as_real).filter(|x| x.is_finite()).collect();
        let Some(&far) = v.first().filter(|x| v.len() > 1 && v.iter().all(|y| (*x - y).abs() <= 1e-14 * (1.0 + x.abs()))) else { return out };
        let place = |e: f64| if e != far && (e - far).abs() <= 1e-9 * (1.0 + far.abs()) { far } else { e };
        for s in &mut out.spans {
            *s = Span { lo: place(s.lo), hi: place(s.hi), ..*s };
        }
        out
    }

    /// とびのある関数の像 {f(t) ∣ 条件} の閉じた端 e を、∃t（条件 かつ f(t) = e）の判定で確かめる。取らないと分かれば e を除き、
    /// 決められなければ「調べ切れていない」にする
    fn settled(&self, mut out: Line, s: &SetE) -> Line {
        let SetE::Builder { point, cond } = s else { return out };
        if matches!(point, Expr::Tuple(_) | Expr::Var(_)) || !out.complete() || !super::sets::expanded(point, self.params).is_ok_and(|f| jumps(&f)) {
            return out;
        }
        let names = crate::bound::names(point, cond, &crate::expand::is_slider);
        let [name] = names.as_slice() else { return out };
        let taken = |e: f64| -> Option<bool> {
            let equal = Formula::Chain(Chain { exprs: vec![point.clone(), Expr::Num(e)], rels: vec![Rel::Eq], pos: vec![0, 0] });
            let some = Formula::Quant { exists: true, var: name.clone(), range: None, body: Box::new(Formula::And(vec![(**cond).clone(), equal])) };
            crate::judge::holds(&some, self.params).or_else(|| crate::judge::truth(&some, self.params))
        };
        /// 調べる端の数（1 つに 1 秒ほどかかることがある）
        const ENDS: usize = 8;
        let ends = |s: &Span| [(s.lo, s.lo_open), (s.hi, s.hi_open)].into_iter().filter(|(e, open)| !open && e.is_finite() && !is_rounded(*e)).map(|e| e.0).collect::<Vec<f64>>();
        let mut all: Vec<f64> = out.whole.spans.iter().chain(&out.rest.spans).flat_map(ends).collect();
        all.sort_by(f64::total_cmp);
        all.dedup();
        if all.len() > ENDS {
            return out;
        }
        for e in all {
            match taken(e) {
                Some(true) => {}
                Some(false) => {
                    let without = Line::of(line(vec![Span::point(e)]).complement(whole_line()));
                    out = out.zip(&without, LineSet::inter);
                }
                None => out.rest.complete = false,
            }
        }
        out
    }

    /// 像 {f(t) ∣ 条件}（名前 1 つ。∃ で書いた像も。文書 36 の RG4）。t の範囲を解いてから写す
    fn image(&self, s: &SetE) -> Option<Line> {
        let SetE::Builder { point, cond } = s else { return None };
        let opened = super::images::by_formula(point, cond);
        let (point, cond) = match &opened {
            Some(SetE::Builder { point, cond }) => (point, cond),
            _ => (point, cond),
        };
        if matches!(point, Expr::Tuple(_)) {
            return None;
        }
        let names = crate::bound::names(point, cond, &crate::expand::is_slider);
        let [name] = names.as_slice() else { return None };
        let put = |v: &str| (v == name).then(|| Expr::Var(VAR.into()));
        let whole = Reader { params: self.params, dom: None };
        let t = whole.formula(&crate::logic::substitute(cond, &put), VAR)?;
        let f = super::sets::expanded(&point.substitute(&put), self.params).ok()?;
        let out = if t.whole == t.rest {
            let mut out = t.rest.map(&f, VAR, self.params);
            for sign in [1.0, -1.0] {
                if t.rest.spans.iter().any(|s| if sign > 0.0 { s.hi == f64::INFINITY } else { s.lo == f64::NEG_INFINITY }) {
                    out = self.with_far_end(out, &f, sign);
                }
            }
            out
        } else if t.rest.spans.is_empty() && t.finite() {
            let p = Program::compile_with(&f, &[VAR], self.params).ok()?;
            let mut ks = Vec::new();
            let mut clock = Clock::new();
            for s in &t.whole.spans {
                let (mut k, last) = whole_ends(s);
                while k <= last {
                    if clock.late() {
                        return None;
                    }
                    ks.push(k);
                    k += 1.0;
                }
            }
            let mut v = vec![C::new(0.0, 0.0); ks.len()];
            p.eval_batch(&[&ks], &mut v);
            line(v.iter().map(|z| crate::eval::as_real(*z)).filter(|x| x.is_finite()).map(|x| Span::point(x + 0.0)).collect())
        } else {
            return None;
        };
        Some(Line::of(match self.dom {
            Some((lo, hi)) => out.inter(&line(vec![Span::closed(lo, hi)])),
            None => out,
        }))
    }
}

/// とびのある関数を使うか。とびの手前の行き先（$t-\lfloor t\rfloor$ の 1）は、取らない値かもしれない
fn jumps(f: &Expr) -> bool {
    use crate::functions::Func;
    let found = std::cell::Cell::new(false);
    f.rewrite(&|x| {
        found.set(found.get() || matches!(x, Expr::Call(Func::Floor | Func::Ceil | Func::Mod | Func::Sign | Func::Piece, _)));
        None
    });
    found.get()
}

/// 論理式の ∃ を消す道（`logic.rs`）に渡せない像が中にあるか: $t-\lfloor t\rfloor$ のように、とびのある関数とほかの項の混ざった要素。
/// 消す道は、とびのある関数の傾きを 0 と見て $t-\lfloor t\rfloor$ を 1 次式と読み、像を ℝ の全部にする
pub(super) fn broken_image(s: &SetE) -> bool {
    use crate::functions::Func;
    let two = |a: &SetE, b: &SetE| broken_image(a) || broken_image(b);
    match super::sets::open(s) {
        SetE::Builder { point, .. } => {
            let mut parts: Vec<Expr> = crate::logic::components(&point).into_iter().map(|e| crate::expand::expand(&e, &Params::default()).unwrap_or(e)).collect();
            parts.retain(|e| !matches!(e, Expr::Call(Func::Floor | Func::Ceil | Func::Sign | Func::Piece, _)));
            parts.iter().any(jumps)
        }
        SetE::Union(a, b) | SetE::Inter(a, b) | SetE::Diff(a, b) | SetE::SymDiff(a, b) => two(&a, &b),
        SetE::Complement(a) => broken_image(&a),
        _ => false,
    }
}

/// 原子が「`var` は整数」（真）・「`var` は整数でない」（偽）か。`logic.rs` が sin(πx) = 0・≠ 0 に書き直したもの
fn whole_number(l: &Lit, var: &str) -> Option<bool> {
    let (Expr::Call(crate::functions::Func::Sin, args), Expr::Num(0.0)) = (&l.l, &l.r) else { return None };
    let [Expr::Bin(BinOp::Mul, a, b)] = args.as_slice() else { return None };
    let is = |a: &Expr, b: &Expr| *a == Expr::Const(Constant::Pi) && matches!(b, Expr::Var(v) if v == var);
    if !(is(a, b) || is(b, a)) {
        return None;
    }
    match l.op {
        Op::Eq => Some(true),
        Op::Ne => Some(false),
        _ => None,
    }
}

/// 区間に入りうる整数の初めと終わり（端は丸めの幅だけ広げる）
fn whole_ends(s: &Span) -> (f64, f64) {
    let slack = |x: f64| if x.is_finite() { NEAR * (1.0 + x.abs()) } else { 0.0 };
    ((s.lo - slack(s.lo)).ceil(), (s.hi + slack(s.hi)).floor())
}

/// 13 桁より長く書いた、丸めた値でない小数（$1.41421356237309$）。丸めた値のとても近くにあっても、違う数として書いたのかもしれない
fn spelled_out(x: f64) -> bool {
    x.fract() != 0.0 && !is_rounded(x) && format!("{x:e}").split('e').next().is_some_and(|m| m.bytes().filter(u8::is_ascii_digit).count() >= 13)
}

/// 2 つの集合の端をそろえる: 丸めた値の入った、とても近い端は同じ点。戻り値の 3 つ目は、両側の端が合わさった所に丸めた値があるか
fn aligned(a: &LineSet, b: &LineSet) -> (LineSet, LineSet, bool) {
    let ends = |s: &LineSet, left: bool| s.spans.iter().flat_map(|s| [s.lo, s.hi]).filter(|x| x.is_finite()).map(|x| (x, left)).collect::<Vec<_>>();
    let mut all = ends(a, true);
    all.extend(ends(b, false));
    all.sort_by(|p, q| p.0.total_cmp(&q.0));
    // (初め, 終わり, 代わりの値, 左の端がある, 右の端がある, 丸めた値がある)
    let mut groups: Vec<(f64, f64, f64, [bool; 2], bool)> = Vec::new();
    for (x, left) in all {
        let round = is_rounded(x);
        match groups.last_mut() {
            Some(g) if x == g.1 || (x - g.1 <= if spelled_out(x) || spelled_out(g.1) { 1e-15 } else { NEAR } * (1.0 + x.abs()) && (round || is_rounded(g.1))) => {
                g.1 = x;
                g.3[usize::from(left)] = true;
                if !round && is_rounded(g.2) {
                    g.2 = x;
                }
                g.4 |= round;
            }
            _ => groups.push((x, x, x, [!left, left], round)),
        }
    }
    let place = |x: f64| if x.is_finite() { groups[groups.partition_point(|g| g.1 < x)].2 } else { x };
    let moved = |s: &LineSet| {
        let spans = s.spans.iter().map(|s| Span { lo: place(s.lo), hi: place(s.hi), ..*s }).collect();
        LineSet { complete: s.complete, ..line(spans) }
    };
    (moved(a), moved(b), groups.iter().any(|g| g.4 && g.3 == [true, true]))
}

/// 開いた区間の中の、整数でない読みやすい数（0 に近いもの）
fn plain_number(s: &Span) -> f64 {
    let near = 0f64.clamp(s.lo, s.hi);
    for parts in [2.0, 10.0, 100.0, 1e3, 1e4, 1e5, 1e6, 1e7, 1e8, 1e9] {
        let k = (near * parts).round();
        let found = [0.0, 1.0, -1.0, 2.0, -2.0].map(|d| (k + d) / parts).into_iter().filter(|x| x.fract() != 0.0 && *x > s.lo && *x < s.hi);
        if let Some(x) = found.min_by(|a, b| a.abs().total_cmp(&b.abs())) {
            return x;
        }
    }
    0.5 * (s.lo.max(-1e300) + s.hi.min(1e300))
}

/// 所属の判定（SN6）。注記は残さない。2 つ目は、数値の近さで決めたか
pub(crate) fn belongs(p: &Expr, s: &SetE, params: &Params) -> Option<(Answer, bool)> {
    let before = crate::expand::notes();
    let [x0, x1, ..] = crate::expand::view_box();
    let opts = crate::logic::QuantOptions { samples: 16, view: (x0, x1), coords: vec!["x".into(), "y".into(), "z".into()], ranges: Vec::new() };
    let eliminate = |f: &Formula| crate::logic::eliminate(f, params, &opts, &crate::expand::set_def);
    let answer = judge(p, s, params, &eliminate);
    let numeric = crate::expand::notes().len() > before.len();
    crate::expand::clear_notes();
    before.iter().for_each(|n| crate::expand::add_note(n));
    Some((answer?.ok()?, numeric))
}

/// x が左にあって右に無いか（所属の判定で。決められない・数値の近さで決めたなら None）
fn refutes(x: f64, a: &SetE, b: &SetE, params: &Params) -> Option<bool> {
    let at = Expr::Num(x);
    // 数値の近さは、取られない端（t/√(1+t²) の 1）を入ると答えることがある
    let sure = |s: &SetE| belongs(&at, s, params).filter(|(_, numeric)| !numeric).map(|(a, _)| a);
    match (sure(a)?, sure(b)?) {
        (Answer::Yes, Answer::No) => Some(true),
        (Answer::No, _) | (_, Answer::Yes) => Some(false),
        _ => None,
    }
}

/// ∃t (t ∈ a ∧ t ∉ b) を、所属の判定の正確な道（等式の解の代入など）で
fn anything_missing(a: &SetE, b: &SetE, params: &Params) -> Option<(Answer, bool)> {
    let (zero, t) = (Expr::Var("#w0".into()), Expr::Var("#w1".into()));
    let body = Formula::And(vec![Formula::In(t.clone(), a.clone()), Formula::Not(Box::new(Formula::In(t, b.clone())))]);
    let same = Formula::Chain(Chain { exprs: vec![zero.clone(), Expr::Num(0.0)], rels: vec![Rel::Eq], pos: vec![0, 0] });
    let some = Formula::Quant { exists: true, var: "#w1".into(), range: None, body: Box::new(body) };
    belongs(&Expr::Num(0.0), &SetE::Builder { point: zero, cond: Box::new(Formula::And(vec![same, some])) }, params)
}

const UNSOLVED: &str = "集合のすべての点は調べきれません";

/// 数直線の集合の包含 a ⊆ b。数直線の計算が使えなければ None（ほかの道へ）
pub(super) fn subset(a: &SetE, b: &SetE, params: &Params) -> Option<Outcome> {
    let (na, nb) = (super::sets::open(a), super::sets::open(b));
    if let SetE::Numbers(c) = nb {
        if closed_under(&na, params).is_some_and(|k| k <= super::sets::rank(c)) {
            return Some(Outcome::Holds { reach: Reach::Exact, empty: false });
        }
    }
    let whole = Reader { params, dom: None };
    let rational = na == SetE::Numbers('ℚ');
    let left = if rational { whole.set(&SetE::Numbers('ℝ'), 0) } else { whole.set(a, 0) };
    let right = whole.set(b, 0);
    if let (Some(l), Some(r)) = (&left, &right) {
        if l.complete() && r.complete() {
            return Some(compare(l, r, a, b, params, rational, Reach::Exact));
        }
    }
    if rational {
        return None;
    }
    // 左が点だけ・右が区間の並びにならない（ℚ・分母に限りの無い分数）
    if let (Some(l), None) = (&left, &right) {
        if l.finite() {
            return Some(point_by_point(l, a, b, params));
        }
        // 調べ切れていない並び（{2ⁿ} の広い区間）からは、無理数があるとは言えない
        if nb == SetE::Numbers('ℚ') && l.complete() && l.rest.spans.iter().any(|s| !s.is_point()) {
            return Some(Outcome::Fails(None));
        }
        return None;
    }
    // 見えている範囲で
    let [x0, x1, ..] = crate::expand::view_box();
    let near = Reader { params, dom: Some((x0, x1)) };
    let cut = |l: Line| {
        let seen = line(vec![Span::closed(x0, x1)]);
        Line { whole: l.whole.inter(&seen), rest: l.rest.inter(&seen) }
    };
    let seen = |s: &SetE, found: Option<Line>| match found.filter(Line::complete) {
        Some(l) => Some(cut(l)),
        None => near.set(s, 0).map(cut).filter(Line::complete),
    };
    let inside = left.as_ref().is_some_and(|l| l.complete() && l.whole.spans.iter().chain(&l.rest.spans).all(|s| x0 < s.lo && s.hi < x1));
    // 両方の条件が同じ周期でくり返し、見えている範囲に 1 周期が入れば、残りも同じ
    let repeats = || {
        let (p, q) = (period(&na, params)?, period(&nb, params)?);
        let whole = crate::expand::extremum::common(p, q)?;
        (whole > 0.0 && 2.0 * whole <= x1 - x0).then_some(())
    };
    let reach = if inside || repeats().is_some() { Reach::Numeric } else { Reach::Seen };
    Some(compare(&seen(a, left)?, &seen(b, right)?, a, b, params, false, reach))
}

/// 内包の条件の周期（条件の式がどれも、同じ周期の公倍数でくり返すとき）
fn period(s: &SetE, params: &Params) -> Option<f64> {
    fn of(f: &Formula, x: &str, params: &Params) -> Option<f64> {
        let all = |v: &[Formula]| v.iter().try_fold(0.0, |p, f| crate::expand::extremum::common(p, of(f, x, params)?));
        match f {
            Formula::Chain(c) => c.exprs.iter().try_fold(0.0, |p, e| {
                let e = crate::expand::expand(e, params).ok()?;
                crate::expand::extremum::common(p, crate::expand::extremum::period(&e, x, params)?)
            }),
            Formula::And(v) | Formula::Or(v) => all(v),
            Formula::Not(f) => of(f, x, params),
            Formula::In(Expr::Var(v), SetE::Numbers('ℝ')) if v == x => Some(0.0),
            _ => None,
        }
    }
    let SetE::Builder { point: Expr::Var(x), cond } = s else { return None };
    crate::expand::isolated(|| of(cond, x, params))
}

fn point_by_point(l: &Line, a: &SetE, b: &SetE, params: &Params) -> Outcome {
    match anything_missing(a, b, params) {
        Some((Answer::No, numeric)) => return Outcome::Holds { reach: if numeric { Reach::Numeric } else { Reach::Exact }, empty: false },
        Some((Answer::Yes, _)) => {
            let mut points: Vec<f64> = l.rest.spans.iter().map(|s| s.lo).collect();
            points.sort_by(|x, y| x.abs().total_cmp(&y.abs()).then(y.total_cmp(x)));
            // 丸めた数が 1 つだけの大きさなら、それが反例
            let sure = points.iter().copied().find(|&x| !is_rounded(x) && refutes(x, a, b, params) == Some(true));
            let same = points.iter().all(|x| is_rounded(*x));
            return Outcome::Fails(sure.or_else(|| points.first().copied().filter(|_| same)));
        }
        _ => {}
    }
    let mut unsure = None;
    for s in &l.rest.spans {
        match belongs(&Expr::Num(s.lo), b, params) {
            Some((Answer::Yes, _)) => {}
            Some((Answer::No, _)) if !is_rounded(s.lo) => return Outcome::Fails(Some(s.lo)),
            Some((Answer::Unsure(why), _)) => unsure = Some(why),
            _ => unsure = Some(UNSOLVED.to_string()),
        }
    }
    Outcome::Unsure(unsure.unwrap_or_else(|| UNSOLVED.to_string()))
}

/// 左から右を引いた残りに点があるか。`rational` は、左を ℝ として計算した ℚ
fn compare(l: &Line, r: &Line, a: &SetE, b: &SetE, params: &Params, rational: bool, reach: Reach) -> Outcome {
    let missing = |x: &LineSet, y: &LineSet| {
        let (x, y, numeric) = aligned(x, y);
        (x.inter(&y.complement(all())), y, numeric)
    };
    let (whole, _, n1) = missing(&l.whole, &r.whole);
    let (rest, other, n2) = missing(&l.rest, &r.rest);
    // 丸めた値が、右の端と違うがとても近い（重根の誤差かもしれない）: 違うとは言い切れない
    let doubtful = |x: f64| is_rounded(x) && other.spans.iter().flat_map(|s| [s.lo, s.hi]).any(|e| e != x && (e - x).abs() <= 1e-11 * (1.0 + x.abs()));
    let mut clock = Clock::new();
    let mut unsure = false;
    // 整数の反例（0 に近いもの）
    let mut best: Option<f64> = None;
    for s in &whole.spans {
        let (first, last) = whole_ends(s);
        if first > last {
            continue;
        }
        let start = 0f64.clamp(first, last);
        let (mut up, mut down) = (start, start - 1.0);
        while up <= last || down >= first {
            let k = if up <= last && (down < first || up.abs() <= down.abs()) { up } else { down };
            if k == up { up += 1.0 } else { down -= 1.0 }
            if best.is_some_and(|b| (b.abs(), -b) <= (k.abs(), -k)) {
                break;
            }
            // 端から離れた整数は、数直線の計算だけで決まる
            let inside = s.contains(k) && [s.lo, s.hi].iter().all(|e| *e == k || (e - k).abs() > 1e-9 * (1.0 + k.abs()));
            let found = refutes(k, a, b, params);
            if found == Some(true) || (found.is_none() && inside) {
                best = Some(k);
                break;
            }
            unsure |= found.is_none();
            if clock.late() {
                unsure = true;
                break;
            }
        }
    }
    if best.is_some() {
        return Outcome::Fails(best);
    }
    // 整数でない反例
    let mut points: Vec<f64> = Vec::new();
    for s in &rest.spans {
        if s.is_point() {
            // 整数にとても近い丸めた数は、上の整数の側で決めてある
            if s.lo.fract() == 0.0 || (is_rounded(s.lo) && (s.lo - s.lo.round()).abs() <= NEAR * (1.0 + s.lo.abs())) {
                continue;
            }
            match refutes(s.lo, a, b, params) {
                _ if is_rounded(s.lo) && (rational || doubtful(s.lo)) => unsure = true,
                // 丸めた数の所属は決められないので、数直線の計算を信じる
                _ if is_rounded(s.lo) => points.push(s.lo),
                Some(false) => unsure = true,
                _ => points.push(s.lo),
            }
        } else if s.hi - s.lo <= 1e-11 * (1.0 + s.lo.abs()) && (is_rounded(s.lo) || is_rounded(s.hi)) {
            unsure = true;
        } else {
            points.push(plain_number(s));
        }
    }
    points.sort_by(|x, y| x.abs().total_cmp(&y.abs()).then(y.total_cmp(x)));
    if let Some(x) = points.first() {
        return Outcome::Fails(Some(*x));
    }
    if unsure {
        return Outcome::Unsure(UNSOLVED.into());
    }
    let empty = reach == Reach::Seen && l.rest.spans.is_empty() && l.whole.spans.iter().all(|s| whole_ends(s).0 > whole_ends(s).1);
    Outcome::Holds { reach: if reach == Reach::Exact && (n1 || n2) { Reach::Numeric } else { reach }, empty }
}

/// 内包 {式 ∣ 条件} の値が、式の形だけで入ると分かるいちばん狭い数の集合（[`super::sets::rank`]。ℕ = 0・ℤ = 1・ℚ = 2）:
/// ℤ は和・差・積で、ℚ は割り算でも閉じている
fn closed_under(s: &SetE, params: &Params) -> Option<usize> {
    let SetE::Builder { point, cond } = s else { return None };
    let mut names: Vec<(String, usize)> = Vec::new();
    fn declared(f: &Formula, out: &mut Vec<(String, usize)>) {
        match f {
            Formula::And(v) => v.iter().for_each(|g| declared(g, out)),
            Formula::In(Expr::Var(n), SetE::Numbers(c)) => out.push((n.clone(), super::sets::rank(*c))),
            _ => {}
        }
    }
    declared(cond, &mut names);
    fn of_number(v: f64) -> Option<usize> {
        match v {
            v if !v.is_finite() || is_rounded(v) => None,
            v if v.fract() != 0.0 => Some(2),
            v => Some(if v >= 1.0 { 0 } else { 1 }),
        }
    }
    fn rank(e: &Expr, names: &[(String, usize)], params: &Params) -> Option<usize> {
        let go = |e: &Expr| rank(e, names, params);
        Some(match e {
            Expr::Num(v) => of_number(*v)?,
            Expr::Var(n) => match names.iter().filter(|(m, _)| m == n).map(|(_, k)| *k).min() {
                Some(k) if k <= 2 => k,
                Some(_) => return None,
                None => params.get(n).filter(|z| z.im == 0.0).and_then(|z| of_number(z.re))?,
            },
            Expr::Neg(a) => go(a)?.max(1),
            Expr::Bin(BinOp::Add | BinOp::Mul, a, b) => go(a)?.max(go(b)?),
            Expr::Bin(BinOp::Sub, a, b) => go(a)?.max(go(b)?).max(1),
            Expr::Bin(BinOp::Div, a, b) => go(a)?.max(go(b)?).max(2),
            Expr::Bin(BinOp::Pow, a, b) => match **b {
                Expr::Num(k) if k >= 1.0 && k.fract() == 0.0 => go(a)?,
                // 2ⁿ: 0 でない数の整数乗
                _ => match (go(b)?, crate::belongs::exact_rational(a, params)) {
                    (0, Some(_)) => go(a)?,
                    (1, Some(q)) if !q.is_zero() => 2,
                    _ => return None,
                },
            },
            _ => return None,
        })
    }
    rank(point, &names, params)
}

/// 変数 1 つの条件の成り立つ所の標本: 点は全部、区間は端（閉じているもの）と等分点、整数の条件なら整数。
/// 終わりの無い所は、表示範囲と ±10 の広いほうまで。条件が解けなければ None
pub(super) fn values(f: &Formula, var: &str, params: &Params, count: usize) -> Option<Vec<f64>> {
    let [x0, x1, ..] = crate::expand::view_box();
    let far = 10f64.max(x0.abs()).max(x1.abs());
    let l = Reader { params, dom: None }.formula(f, var)?;
    let ends = |s: &Span| (s.lo.max(-far.max(s.hi.min(0.0).abs() + far)), s.hi.min(far.max(s.lo.max(0.0) + far)));
    let mut out = Vec::new();
    if l.rest.spans.is_empty() {
        for s in &l.whole.spans {
            let (lo, hi) = ends(s);
            let (mut k, last) = whole_ends(&Span { lo, hi, ..*s });
            while k <= last && out.len() < 4 * count {
                out.push(k);
                k += 1.0;
            }
        }
        return Some(out);
    }
    for s in &l.rest.spans {
        let (lo, hi) = ends(s);
        if s.is_point() {
            out.push(s.lo);
            continue;
        }
        let n = count.max(2) - 1;
        out.extend((0..=n).map(|k| lo + (hi - lo) * k as f64 / n as f64).filter(|x| s.contains(*x)));
    }
    Some(out)
}
