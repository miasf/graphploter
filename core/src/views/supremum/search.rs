//! 集合の側の調べもの: 「c を超える要素の例」「どの要素も c を超えない」の確かめと、数直線の上の形。
//!
//! 見つけた例と、証明できたことを混ぜない: 例は [`Example`]、全部の要素についてのことは [`Reader::none_beyond`]・[`Reader::always`] だけが言う
//! （有限集合は全部を比べ、ほかは文の判定 [`crate::judge`] に聞く。決められなければ None）。

use crate::belongs::Answer;
use crate::eval::{Params, Program};
use crate::judge;
use crate::parser::{Chain, Expr, Formula, Rel, SetE};
use crate::relation::judge::Tri;
use crate::relation::order::{dyadic, open_points};
use crate::views::lines::{self, OnLine};
use crate::views::table::number_text;
use crate::views::Row;

/// 番号を 1 つずつ調べる数。この先は 2 の冪だけ
const TERMS: usize = 1 << 16;
const BLOCK: usize = 1 << 10;
/// 試す分数の分母・試す分数の数・端へ半分ずつ近づく回数
const DENOMINATORS: u32 = 64;
const FRACTIONS: usize = 24;
const HALVINGS: i32 = 12;
/// 図に並べる番号つきの点の数
const DRAWN: usize = 4000;

/// 見つけた要素
#[derive(Debug, Clone, PartialEq)]
pub(super) struct Example {
    pub v: f64,
    /// 「s = 5/6（n = 6）」
    pub text: String,
}

/// 番号 1 つで並べた集合 {f(n) ∣ n ∈ ℕ} の項
pub(super) struct Terms {
    name: String,
    /// 展開した式
    e: Expr,
    f: Program,
    /// ℤ なら、負の番号も
    both: bool,
    /// ほかの条件
    rest: Option<Formula>,
}

pub(super) struct Reader<'a> {
    row: &'a Row<'a>,
    set: &'a SetE,
    params: &'a Params,
    /// 大きいほうへ見るなら 1、小さいほうへなら −1
    side: f64,
    /// 有限集合の要素の全部
    list: Option<Vec<f64>>,
    terms: Option<Terms>,
}

impl<'a> Reader<'a> {
    pub fn new(row: &'a Row<'a>, set: &'a SetE, upward: bool) -> Reader<'a> {
        let params = row.params;
        let list = crate::relation::enumerate(&open_points(set, 0), params)
            .or_else(|| crate::value_logic::finite::listed(set, params))
            .map(|v| v.into_iter().filter_map(|p| p.first().copied()).collect());
        let terms = if list.is_none() { Terms::of(set, params) } else { None };
        Reader { row, set, params, side: if upward { 1.0 } else { -1.0 }, list, terms }
    }

    pub fn finite(&self) -> bool {
        self.list.is_some()
    }

    fn beyond(&self, v: f64, c: f64) -> bool {
        self.side * (v - c) > 0.0
    }

    /// c を超える（下の側なら c より小さい）要素の例。`end` は上限（無ければ ±∞）、`attained` は上限が要素か
    pub fn example(&self, c: f64, end: f64, attained: bool) -> Option<Example> {
        if let Some(list) = &self.list {
            let v = list.iter().copied().filter(|v| self.beyond(*v, c)).min_by(|a, b| (self.side * a).total_cmp(&(self.side * b)))?;
            return Some(Example { v, text: format!("s = {}", number(v)) });
        }
        if let Some(t) = &self.terms {
            if let Some((n, v)) = t.first(c, self.side, self.params) {
                return Some(Example { v, text: format!("s = {}（{} = {}）", number(v), crate::expand::screen_name(&t.name), number_text(n)) });
            }
        }
        // 簡単な分数から順に、集合に入るものを
        let member = |v: f64| self.belongs(v) == Tri::In;
        let hit = self.nearby(c, end).into_iter().find(|v| self.beyond(*v, c) && member(*v));
        let hit = hit.or_else(|| (attained && end.is_finite() && self.beyond(end, c)).then_some(end)).or_else(|| self.judged(c));
        hit.map(|v| Example { v, text: format!("s = {}", number(v)) })
    }

    /// 文の判定が挙げた例
    fn judged(&self, c: f64) -> Option<f64> {
        let (judge::Answer::Known(true, found), _) = judge::decide(&self.some_beyond(c), self.params)? else { return None };
        let (_, text) = found.first()?;
        let text = text.trim_start_matches(['=', '≈', ' ']);
        let v = match text.split_once('/') {
            Some((a, b)) => a.parse::<f64>().ok()? / b.parse::<f64>().ok()?,
            None => text.parse().ok()?,
        };
        self.beyond(v, c).then_some(v)
    }

    /// c と端の間の、試す数: 分母の小さい分数、端へ半分ずつ近づく数
    fn nearby(&self, c: f64, end: f64) -> Vec<f64> {
        let mut out: Vec<f64> = Vec::new();
        for d in 1..=DENOMINATORS {
            let d = f64::from(d);
            let v = self.side * ((self.side * c * d).floor() + 1.0) / d;
            if self.beyond(end, v) && self.beyond(v, c) && !out.contains(&v) {
                out.push(v);
            }
            if out.len() >= FRACTIONS {
                break;
            }
        }
        if end.is_finite() {
            out.extend((1..=HALVINGS).map(|k| end - (end - c) * 0.5f64.powi(k)));
        } else {
            out.extend((0..=HALVINGS).map(|k| c.trunc() + self.side * 2f64.powi(k)));
        }
        out
    }

    /// 数 v が集合に入るか
    pub fn belongs(&self, v: f64) -> Tri {
        if let Some(list) = &self.list {
            return if list.contains(&v) { Tri::In } else { Tri::Out };
        }
        match crate::claim::line::belongs(&written(v), self.set, self.params) {
            Some((Answer::Yes, false)) => Tri::In,
            Some((Answer::No, false)) => Tri::Out,
            _ => Tri::Edge,
        }
    }

    fn element(&self) -> Expr {
        Expr::Var("s′0".into())
    }

    /// a が b より内側（上の側なら a ≤ b か a < b）
    fn before(&self, a: Expr, rel: Rel, b: Expr) -> Formula {
        let exprs = if self.side > 0.0 { vec![a, b] } else { vec![b, a] };
        Formula::Chain(Chain { exprs, rels: vec![rel], pos: vec![0, 0] })
    }

    fn some(&self, c: Expr) -> Formula {
        let body = vec![Formula::In(self.element(), self.set.clone()), self.before(c, Rel::Lt, self.element())];
        Formula::Quant { exists: true, var: "s′0".into(), range: None, body: Box::new(Formula::And(body)) }
    }

    fn some_beyond(&self, c: f64) -> Formula {
        self.some(written(c))
    }

    /// 「どの要素も c を超えない」か（決められなければ None）
    pub fn none_beyond(&self, c: f64) -> Option<bool> {
        if let Some(list) = &self.list {
            return Some(!list.iter().any(|v| self.beyond(*v, c)));
        }
        let inside = Formula::In(self.element(), self.set.clone());
        let body = Formula::Implies(Box::new(inside), Box::new(self.before(self.element(), Rel::Le, written(c))));
        judge::holds(&Formula::Quant { exists: false, var: "s′0".into(), range: None, body: Box::new(body) }, self.params)
            .or_else(|| crate::expand::isolated(|| super::super::topology::end(self.set, self.side > 0.0)).map(|(l, _)| !self.beyond(l, c)))
            .or_else(|| crate::textbook::terms::end(self.set, self.params, self.side > 0.0).map(|l| !self.beyond(l, c)))
    }

    /// 「どの ε > 0 にも、b − ε を超える要素がある」か（決められなければ None）
    pub fn always(&self, b: f64) -> Option<bool> {
        if let Some(list) = &self.list {
            return Some(list.iter().any(|v| self.side * (v - b) >= 0.0));
        }
        // 番号 → ∞ の極限が b なら、b のいくらでも近くに要素がある
        if let Some(t) = self.terms.as_ref().filter(|t| !t.filtered()) {
            let to = |e: &Expr| crate::expand::isolated(|| crate::views::setmath::number(&crate::views::measure::limit_at_infinity(e, t.name(), self.params)?.ok()?));
            if t.tails().iter().filter_map(to).any(|l| (l.v - b).abs() <= 1e-15 * (1.0 + b.abs())) {
                return Some(true);
            }
        }
        // 詰まっている集合（ℚ の区間）は、閉包の端が b
        if crate::expand::isolated(|| super::super::topology::end(self.set, self.side > 0.0)).is_some_and(|(l, _)| (l - b).abs() <= 1e-15 * (1.0 + b.abs())) {
            return Some(true);
        }
        let eps = Expr::Var("e′0".into());
        let edge = if self.side > 0.0 { crate::diff::sub(written(b), eps.clone()) } else { crate::diff::add(written(b), eps.clone()) };
        let positive = Formula::Chain(Chain { exprs: vec![Expr::Num(0.0), eps], rels: vec![Rel::Lt], pos: vec![0, 0] });
        let body = Formula::Implies(Box::new(positive), Box::new(self.some(edge)));
        judge::holds(&Formula::Quant { exists: false, var: "e′0".into(), range: None, body: Box::new(body) }, self.params)
    }

    /// 見えている範囲 [lo, hi] の、集合の形。2 つ目は、詰まっているだけの所（ℚ の区間など）か。形にできなければ None
    pub fn shape(&self, lo: f64, hi: f64) -> Option<(OnLine, bool)> {
        if let Some(list) = &self.list {
            return Some((OnLine { points: list.iter().copied().filter(|v| (lo..=hi).contains(v)).collect(), ..OnLine::default() }, false));
        }
        if let Some(t) = &self.terms {
            return Some((OnLine { points: t.seen(lo, hi, self.params), ..OnLine::default() }, false));
        }
        // 途中の判定の注は、行に出さない
        crate::expand::isolated(|| {
            lines::on_line(self.row, self.set).map(|s| (s, false)).or_else(|| lines::on_line(self.row, &SetE::Closure(Box::new(self.set.clone()))).map(|s| (s, true)))
        })
    }
}

impl Terms {
    /// 番号 1 つ（ℕ か ℤ）で並べた集合なら、その項
    pub fn of(set: &SetE, params: &Params) -> Option<Terms> {
        let mut set = set.clone();
        for _ in 0..8 {
            match &set {
                SetE::Named(n) => set = crate::expand::set_def(n)?,
                SetE::Builder { point: Expr::Var(v), cond } => match &**cond {
                    // {x ∣ x ∈ S}
                    Formula::In(Expr::Var(w), s @ (SetE::Named(_) | SetE::Builder { .. })) if v == w => set = s.clone(),
                    _ => break,
                },
                _ => break,
            }
        }
        let SetE::Builder { point, cond } = &set else { return None };
        if matches!(point, Expr::Tuple(_)) {
            return None;
        }
        let names = crate::bound::names(point, cond, &crate::expand::is_slider);
        let [n] = names.as_slice() else { return None };
        let mut parts = Vec::new();
        crate::relation::conjuncts(cond, &mut parts);
        let kind = |f: &Formula| match f {
            Formula::In(Expr::Var(v), SetE::Numbers(c @ ('ℕ' | 'ℤ'))) if v == n => Some(*c),
            _ => None,
        };
        let c = parts.iter().find_map(kind)?;
        parts.retain(|f| kind(f).is_none());
        let f = crate::expand::isolated(|| {
            let e = crate::expand::without_param(n, || crate::expand::expand(point, params)).ok().filter(|e| !matches!(e, Expr::Tuple(_)))?;
            let f = Program::compile_with(&e, &[n], params).ok()?;
            Some((e, f))
        });
        let (e, f) = f?;
        Some(Terms { name: n.clone(), e, f, both: c == 'ℤ', rest: (!parts.is_empty()).then_some(Formula::And(parts)) })
    }

    pub fn name(&self) -> &str {
        &self.name
    }

    /// 番号に、ほかの条件が付いているか
    pub fn filtered(&self) -> bool {
        self.rest.is_some()
    }

    /// 番号が限りなく進む先ごとの、番号 → ∞ の式
    pub fn tails(&self) -> Vec<Expr> {
        super::ends::tails(&self.e, &self.name, self.both)
    }

    /// 初めの `count` 個の項の値
    pub fn leading(&self, count: usize) -> Vec<f64> {
        self.values(&(0..count).map(|k| self.index(k)).collect::<Vec<_>>())
    }

    /// k 番目の番号（ℕ は 1, 2, 3, …、ℤ は 0, 1, −1, 2, …）
    fn index(&self, k: usize) -> f64 {
        if !self.both {
            return k as f64 + 1.0;
        }
        let half = k.div_ceil(2) as f64;
        if k % 2 == 1 { half } else { -half + 0.0 }
    }

    fn allowed(&self, n: f64, params: &Params) -> bool {
        self.rest.as_ref().is_none_or(|f| {
            let at = crate::logic::substitute(f, &|v| (v == self.name).then_some(Expr::Num(n)));
            judge::holds(&at, params) == Some(true)
        })
    }

    fn values(&self, ns: &[f64]) -> Vec<f64> {
        let mut out = vec![num_complex::Complex64::new(f64::NAN, 0.0); ns.len()];
        self.f.eval_batch(&[ns], &mut out);
        out.into_iter().map(crate::eval::as_real).collect()
    }

    /// c を超える初めの項（番号と値）。見つからなければ、番号を 2 倍ずつ
    fn first(&self, c: f64, side: f64, params: &Params) -> Option<(f64, f64)> {
        // 丸めで超えて見えるだけの項（1 − 1/5 と 0.8）は数えない
        let past = |v: f64| v.is_finite() && side * (v - c) > 1e-12 * (1.0 + c.abs());
        let find = |ns: &[f64]| ns.iter().copied().zip(self.values(ns)).filter(|(_, v)| past(*v)).take(BLOCK).find(|(n, _)| self.allowed(*n, params));
        let near = (0..TERMS / BLOCK).find_map(|b| find(&(b * BLOCK..(b + 1) * BLOCK).map(|k| self.index(k)).collect::<Vec<_>>()));
        near.or_else(|| {
            let far = (TERMS.ilog2()..=50).map(|k| 2f64.powi(k as i32));
            find(&far.flat_map(|n| if self.both { vec![n, -n] } else { vec![n] }).collect::<Vec<_>>())
        })
    }

    /// c をはっきり超える項があるか（大きな番号の、引き算の丸めは数えない）
    pub fn exceeds(&self, c: f64, side: f64, params: &Params) -> bool {
        let far = (TERMS.ilog2()..=30).flat_map(|k| [2f64.powi(k as i32), if self.both { -2f64.powi(k as i32) } else { f64::NAN }]).filter(|n| n.is_finite());
        let ns: Vec<f64> = (0..TERMS).map(|k| self.index(k)).chain(far).collect();
        let past = |v: f64| v.is_finite() && side * (v - c) > 1e-6 * (1.0 + c.abs());
        ns.iter().copied().zip(self.values(&ns)).filter(|(_, v)| past(*v)).take(BLOCK).any(|(n, _)| self.allowed(n, params))
    }

    /// 範囲の中の点
    fn seen(&self, lo: f64, hi: f64, params: &Params) -> Vec<f64> {
        let ns: Vec<f64> = (0..DRAWN).map(|k| self.index(k)).collect();
        let mut out: Vec<f64> = ns.iter().copied().zip(self.values(&ns)).filter(|(n, v)| (lo..=hi).contains(v) && self.allowed(*n, params)).map(|p| p.1).collect();
        out.sort_by(f64::total_cmp);
        out.dedup();
        out
    }
}

/// 数を、判定に渡す式に: 分母の小さい分数ならその分数、ほかは 2 進の値どおりの分数
fn written(v: f64) -> Expr {
    for d in 1..=1000u32 {
        let n = (v * f64::from(d)).round();
        if n.abs() < 1e12 && n / f64::from(d) == v {
            return if d == 1 { Expr::Num(n) } else { crate::diff::div(Expr::Num(n), Expr::Num(f64::from(d))) };
        }
    }
    dyadic(v)
}

/// 要素の値の文: 分母の小さい分数なら分数で（0.5 のような短い小数はそのまま）
pub(super) fn number(v: f64) -> String {
    if format!("{}", v.abs()).len() <= 6 {
        return format!("{v}").replace('-', "−");
    }
    // 1.3 − 1 = 0.30000000000000004 のような丸めは、小数 4 桁の数に
    let short = (v * 1e4).round() / 1e4;
    if v.abs() < 1e11 && short != 0.0 && (short - v).abs() <= 4.0 * f64::EPSILON * (1.0 + v.abs()) {
        return format!("{short}").replace('-', "−");
    }
    for d in 3..=1000u32 {
        let n = (v * f64::from(d)).round();
        // 1 − 1/3 のように、丸めの 1 つ分だけずれた分数も
        if n != 0.0 && (n / f64::from(d) - v).abs() <= 4.0 * f64::EPSILON * v.abs() {
            return format!("{}/{d}", n as i64).replace('-', "−");
        }
    }
    crate::relation::order::fmt(v)
}
