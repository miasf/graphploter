//! 範囲の端が開いた最小・最大と、下限・上限（文書 26 の SN13）。
//!
//! `@min(t∈(0,1)) f`・`@max(t∈[0,∞)) f`・`@inf(t∈ℝ) f`・`@sup(…) f` は、構文木では束縛の節 [下の端, 上の端, 開いた端の印] にする
//! （印は [`LO_OPEN`]・[`HI_OPEN`] の和。閉じた有限の範囲の `@min(t,0,1) f` は、今までどおり端の 2 つだけで、[`Expander::extremum`] が受ける）。
//!
//! - 中身が t だけの式: 範囲の像（[`LineSet::map`]。端の開閉まで分かる）の端が、最小・最大・下限・上限。端が開いていれば最小・最大は無いので、
//!   値を出さずに文で言う（D10）。下限・上限は、開いていてもその値
//! - 中身がほかの文字も含む: t の項とほかの項に分かれれば、t の項だけで決まる。範囲の端が無限の 2 次式は頂点。
//!   ほかは今までの等分点の式で、取られるかは断定しない
//! - 不等式の片側（$\min f < c$）は、値にせずに ∃・∀ に直す（[`condition`]）。最小が無くても、下限で読んだ集合になる

use super::{add_note, Expander};
use crate::bound::shown;
use crate::diff::{add, diff, mul, neg, sub};
use crate::eval::{Params, Program};
use crate::functions::Func;
use crate::line_set::{LineSet, Span};
use crate::parser::{BinOp, Chain, Expr, Formula, Rel, SetE};
use crate::relation::order::fmt;

const LO_OPEN: u8 = 1;
const HI_OPEN: u8 = 2;

/// 最小・最大・下限・上限の演算の名前か
pub(crate) fn is_name(name: &str) -> bool {
    matches!(name, "max" | "min" | "sup" | "inf")
}

fn is_max(name: &str) -> bool {
    matches!(name, "max" | "sup")
}

/// 下限・上限（取られなくてもよいほう）か
fn is_bound(name: &str) -> bool {
    matches!(name, "sup" | "inf")
}

/// 頭 `@min(t∈S)` の S の、節の引数 [下の端, 上の端, 印]。区間と ℝ だけ
pub(crate) fn range_args(set: SetE) -> Option<Vec<Expr>> {
    let (lo, hi, lo_open, hi_open) = match set {
        SetE::Interval { lo, hi, lo_open, hi_open } => (lo, hi, lo_open, hi_open),
        SetE::Numbers('ℝ') => (Expr::Num(f64::NEG_INFINITY), Expr::Num(f64::INFINITY), true, true),
        _ => return None,
    };
    let ends = if lo_open || lo.infinity_sign().is_some() { LO_OPEN } else { 0 } | if hi_open || hi.infinity_sign().is_some() { HI_OPEN } else { 0 };
    Some(vec![lo, hi, Expr::Num(ends as f64)])
}

/// 節の引数の範囲を、集合に戻す
fn range_set(args: &[Expr]) -> Option<SetE> {
    let [lo, hi, Expr::Num(ends)] = args else { return None };
    let ends = *ends as u8;
    Some(SetE::Interval { lo: lo.clone(), hi: hi.clone(), lo_open: ends & LO_OPEN != 0, hi_open: ends & HI_OPEN != 0 })
}

// ---------------------------------------------------------------------------
// 不等式の中
// ---------------------------------------------------------------------------

/// 端の開いた最小・最大・下限・上限 1 つ（最大・上限か・下限と上限か・文字・範囲・中身）
struct Open {
    max: bool,
    bound: bool,
    var: String,
    range: SetE,
    body: Expr,
}

/// `e` が、端の開いた最小・最大 1 つに、その文字を含まない式を足したもの・数を掛けたものなら、中身へ入れて 1 つにする
/// （$x+\min_t f=\min_t(x+f)$、$-\min_t f=\max_t(-f)$）
fn open_extremum(e: &Expr) -> Option<Open> {
    let shifted = |m: &Expr, rest: &Expr, f: &dyn Fn(Expr, Expr) -> Expr| {
        let m = open_extremum(m).filter(|_| open_extremum(rest).is_none())?.apart_from(rest);
        Some(Open { body: f(m.body.clone(), rest.clone()), ..m })
    };
    match e {
        Expr::Binder { op, var, args, body } if is_name(op) => {
            Some(Open { max: is_max(op), bound: is_bound(op), var: var.clone(), range: range_set(args)?, body: (**body).clone() })
        }
        Expr::Neg(a) => open_extremum(a).map(|m| Open { max: !m.max, body: neg(m.body), ..m }),
        Expr::Bin(BinOp::Add, a, b) => shifted(a, b, &add).or_else(|| shifted(b, a, &add)),
        Expr::Bin(BinOp::Sub, a, b) => shifted(a, b, &sub).or_else(|| {
            let m = open_extremum(b)?.apart_from(a);
            Some(Open { max: !m.max, body: sub((**a).clone(), m.body.clone()), ..m })
        }),
        Expr::Bin(op @ (BinOp::Mul | BinOp::Div), a, b) => {
            let (m, k) = match (open_extremum(a), open_extremum(b), op) {
                (Some(m), None, _) => (m, b),
                (None, Some(m), BinOp::Mul) => (m, a),
                _ => return None,
            };
            let k = super::numbers(std::slice::from_ref(&**k), &Params::new())?[0];
            let k = if *op == BinOp::Div { 1.0 / k } else { k };
            (k != 0.0 && k.is_finite()).then(|| Open { max: m.max != (k < 0.0), body: mul(Expr::Num(k), m.body), ..m })
        }
        _ => None,
    }
}

impl Open {
    /// 束縛の文字が `other` にも出てくるなら、利用者の書けない名前に替える
    fn apart_from(self, other: &Expr) -> Open {
        if !other.uses_var(&self.var) {
            return self;
        }
        let var = format!(" 0:{}", self.var);
        let body = self.body.substitute(&|n| (n == self.var).then(|| Expr::Var(var.clone())));
        Open { var, body, ..self }
    }
}

/// 「左 `rel` 右」の片側の最小・最大を量化に直すとき、∃ か（最小が小さい側・最大が大きい側にあれば「どれかの t で」）
fn some(m: &Open, left: bool, rel: Rel) -> bool {
    (left == matches!(rel, Rel::Lt | Rel::Le)) != m.max
}

/// 最小・最大が取られるかによらず、下限・上限で読んで同じになるか（$\min f<c$ と $\min f\ge c$）
fn by_bound(m: &Open, left: bool, rel: Rel) -> bool {
    some(m, left, rel) == matches!(rel, Rel::Lt | Rel::Gt)
}

impl Open {
    /// 下限・上限の節
    fn into_bound(self) -> Option<Expr> {
        let args = range_args(self.range)?;
        Some(Expr::Binder { op: if self.max { "sup" } else { "inf" }.into(), var: self.var, args, body: Box::new(self.body) })
    }

    /// 範囲が数だけで、中身の t の項がほかの文字を含まないか（下限・上限が、値として正確に決まる）
    fn alone(&self) -> bool {
        let SetE::Interval { lo, hi, .. } = &self.range else { return false };
        let mut names = Vec::new();
        [lo, hi, &split(&self.body, &self.var).0].into_iter().for_each(|e| e.collect_vars(&mut names));
        names.iter().all(|n| *n == self.var)
    }
}

/// 不等式の連鎖の、端の開いた最小・最大を片側に持つ所を直した論理式（無ければ None）。
///
/// $\min_{t\in S}f<c$ は $\exists t\in S,\ f<c$、$\min_{t\in S}f>c$ は $\forall t\in S,\ f>c$（最大はその逆）。最小が取られるときは同じ意味で、
/// 取られないときは下限で読んだ集合になる: $<c$ は下限が c より小さい所、$\le c$ も端で取られないので下限が c より小さい所（SN2 の規則）。
/// 下限の値が決まる式なら、$<c$・$\ge c$ は ∃・∀ にせず下限の値で
pub(crate) fn condition(chain: &Chain) -> Option<Formula> {
    let extrema: Vec<bool> = chain.exprs.iter().map(|e| open_extremum(e).is_some_and(|m| !m.bound)).collect();
    if !extrema.contains(&true) || chain.rels.contains(&Rel::Eq) {
        return None;
    }
    let mut parts = Vec::with_capacity(chain.rels.len());
    for (k, rel) in chain.rels.iter().enumerate() {
        let (l, r) = (&chain.exprs[k], &chain.exprs[k + 1]);
        let pair = |l: Expr, r: Expr| Formula::Chain(Chain { exprs: vec![l, r], rels: vec![*rel], pos: vec![chain.pos[k], chain.pos[k + 1]] });
        if !extrema[k] && !extrema[k + 1] {
            parts.push(pair(l.clone(), r.clone()));
            continue;
        }
        // 両側にあるときは、右は値のまま（最小が無ければ、その文が誤りに出る）
        let left = extrema[k];
        let (side, other) = if left { (l, r) } else { (r, l) };
        let place = |e: Expr| if left { pair(e, other.clone()) } else { pair(other.clone(), e) };
        let m = open_extremum(side)?.apart_from(other);
        parts.push(if by_bound(&m, left, *rel) && m.alone() {
            place(m.into_bound()?)
        } else {
            Formula::Quant { exists: some(&m, left, *rel), var: m.var, range: Some(Box::new(m.range)), body: Box::new(place(m.body)) }
        });
    }
    Some(if parts.len() == 1 { parts.remove(0) } else { Formula::And(parts) })
}

/// 関係の連鎖の、取られるかが答えに関わらない最小・最大（$\min f<c$・$\min f\ge c$）を、下限・上限に替える（∃・∀ にできない、場合分けの条件と主張の行）
pub(crate) fn by_bounds(exprs: Vec<Expr>, rels: &[Rel]) -> Vec<Expr> {
    let bound = |e: &Expr, k: usize| {
        let m = open_extremum(e)?;
        let free = |left: bool, rel: Option<&Rel>| rel.is_none_or(|r| *r != Rel::Eq && by_bound(&m, left, *r));
        let both = !rels.is_empty() && free(true, rels.get(k)) && free(false, k.checked_sub(1).and_then(|k| rels.get(k)));
        both.then(|| m.into_bound()).flatten()
    };
    exprs.into_iter().enumerate().map(|(k, e)| bound(&e, k).unwrap_or(e)).collect()
}

/// 行の文から、最小・最大の範囲の頭 `@min(t∈(0,1))` の中身を除いたもの（論理・集合の記号のある行かを見る前に）
pub(crate) fn outside_heads(source: &str) -> String {
    let mut out = String::with_capacity(source.len());
    let mut rest = source;
    while let Some(at) = rest.find('@') {
        out.push_str(&rest[..=at]);
        rest = &rest[at + 1..];
        let name: String = rest.chars().take_while(char::is_ascii_alphanumeric).collect();
        if !is_name(&name) || !rest[name.len()..].starts_with('(') {
            continue;
        }
        let mut depth = 0i32;
        let end = rest.char_indices().find(|&(_, c)| {
            depth += matches!(c, '(' | '[') as i32 - matches!(c, ')' | ']') as i32;
            depth == 0 && matches!(c, ')' | ']')
        });
        let Some((end, _)) = end else { break };
        rest = &rest[end + 1..];
    }
    out + rest
}

/// 論理式として読む行か: 端の開いた最小・最大を片側に持つ不等式の行（`logic_line` が、行を論理式の道へ送るか決める）
pub(crate) fn condition_row(source: &str) -> bool {
    let head = |op: &str| source.split(op).skip(1).any(|r| r.split(')').next().is_some_and(|h| h.contains('∈')));
    (head("@min") || head("@max"))
        && source.contains(['<', '>', '≤', '≥'])
        && crate::parser::parse_system_with(source, &super::names()).is_ok_and(|chains| chains.iter().any(|c| condition(c).is_some()))
}

// ---------------------------------------------------------------------------
// 値
// ---------------------------------------------------------------------------

/// 範囲の上の、下限か上限
#[derive(Debug, Clone, Copy, PartialEq)]
struct Bound {
    value: f64,
    /// 取られるか（決められなければ None）
    taken: Option<bool>,
}

/// 呼び名: 最小値・下限・下
fn words(max: bool) -> (&'static str, &'static str, &'static str) {
    if max { ("最大値", "上限", "上") } else { ("最小値", "下限", "下") }
}

/// 最小・最大が無いときの文（D10）
fn none_text(max: bool, bound: Option<f64>) -> String {
    let (word, side, way) = words(max);
    match bound {
        Some(v) if v.is_infinite() => format!("{word}は無い（{side}は {}。{way}に限りが無い）", fmt(v)),
        Some(v) => format!("{word}は無い（{side}は {}。取られない）", fmt(v)),
        None => format!("{word}は無い（範囲の開いた端で{side}に近づくだけで、取られない）"),
    }
}

impl Expander<'_> {
    /// 範囲を集合で書いた最小・最大・下限・上限。`args` は [`range_args`] の 3 つ
    pub(super) fn open_extremum(&mut self, op: &str, var: &str, args: &[Expr], body: &Expr) -> Result<Expr, String> {
        let [lo, hi, Expr::Num(ends)] = args else { return Err("max・min は、max_{t ∈ [0, 1]} の形で範囲を書いてください".into()) };
        let (max, bound) = (is_max(op), is_bound(op));
        // 名前を並べた最小 min_{s, t}: 内側の最小がどの s でも無ければ全体の最小も無い。文に出す下限は、全体の下限
        if let (false, Expr::Binder { op: inner, .. }) = (bound, body) {
            if inner == op {
                let value = self.one_extremum(max, bound, var, (lo, hi, *ends as u8), body);
                return value.map_err(|e| {
                    let whole = none_text(max, None);
                    let head = &whole[..whole.find('（').unwrap_or(0)];
                    if !e.starts_with(head) {
                        return e;
                    }
                    let all = self.one_extremum(max, true, var, (lo, hi, *ends as u8), &as_bound(body, op));
                    all.ok().and_then(|v| if let Expr::Num(v) = v { Some(none_text(max, Some(v))) } else { None }).unwrap_or(e)
                });
            }
        }
        self.one_extremum(max, bound, var, (lo, hi, *ends as u8), body)
    }

    fn one_extremum(&mut self, max: bool, bound: bool, var: &str, (lo, hi, ends): (&Expr, &Expr, u8), body: &Expr) -> Result<Expr, String> {
        let (word, side, _) = words(max);
        let (lo, hi) = (self.scalar(lo)?, self.scalar(hi)?);
        let g = self.scalar(body)?;
        let params = self.params;
        let end = |e: &Expr| match e.infinity_sign() {
            Some(s) => Some(f64::INFINITY * s as f64),
            None => super::numbers(std::slice::from_ref(e), params).map(|v| v[0]),
        };
        let (Some(a), Some(b)) = (end(&lo), end(&hi)) else {
            if lo.infinity_sign().or(hi.infinity_sign()).is_some() {
                return Err(ENDLESS.into());
            }
            return Ok(self.undecided(max, bound, var, &lo, &hi, &g));
        };
        let span = Span::new(a, b, ends & LO_OPEN != 0, ends & HI_OPEN != 0);
        if span.is_empty() {
            return Err(format!("{} の範囲が空なので、{}はありません", shown(var), if bound { side } else { word }));
        }
        if !g.uses_var(var) {
            return Ok(g);
        }
        // t の項だけで決まるか
        let (with, rest) = split(&g, var);
        if Program::compile_with(&with, &[var], params).is_ok() {
            note_params(&with, var, params);
            let (found, doubts) = crate::claim::doubt::collect(|| self.decide(&with, var, &span, max));
            let found = found?;
            super::mark_rounded();
            let alone = rest.is_none();
            if !bound && found.taken == Some(false) {
                return Err(none_text(max, (alone || found.value.is_infinite()).then_some(found.value)));
            }
            if found.value.is_infinite() {
                add_note(&format!("{side}は {}。{}に限りが無い", fmt(found.value), words(max).2));
            } else if found.taken.is_none() {
                let width = doubts.iter().map(|d| d.width).fold(f64::INFINITY, f64::min);
                crate::claim::doubt::mark_within(crate::claim::doubt::Side::of(max), crate::claim::doubt::SEARCHED, width);
                add_note(&if bound {
                    format!("{side}は、調べた所までの値。ほかの所にもっと{}値があるかは確かめられていません", if max { "大きい" } else { "小さい" })
                } else {
                    format!("{word}として取られるかは確かめられていません。値は{side}の見積もり")
                });
            }
            return Ok(match rest {
                Some(rest) => add(Expr::Num(found.value), rest),
                None => Expr::Num(found.value),
            });
        }
        let range = SetE::Interval { lo: lo.clone(), hi: hi.clone(), lo_open: ends & LO_OPEN != 0, hi_open: ends & HI_OPEN != 0 };
        if a.is_finite() && b.is_finite() {
            return Ok(match self.exact_extremum(max, !bound, var, range, &g) {
                Some(e) => e,
                None => self.undecided(max, bound, var, &lo, &hi, &g),
            });
        }
        self.quadratic(max, bound, var, &span, &g).or_else(|e| match e == ENDLESS {
            true => self.exact_extremum(max, !bound, var, range, &g).ok_or(e),
            false => Err(e),
        })
    }

    /// ほかの文字によって変わる最小・最大（有限の範囲）: 閉じた範囲と同じ、等分点の式
    fn undecided(&mut self, max: bool, bound: bool, var: &str, lo: &Expr, hi: &Expr, g: &Expr) -> Expr {
        if !bound {
            note_open_end(max, var);
        }
        self.sampled_extremum(max, var, lo, hi, g)
    }

    /// 範囲の端が無限で、t の 2 次式（2 次の係数は数）: 頂点（範囲に有限の端があれば、そこで止める）での値
    fn quadratic(&mut self, max: bool, bound: bool, var: &str, span: &Span, g: &Expr) -> Result<Expr, String> {
        let zero = |e: &Expr| e.substitute(&|n| (n == var).then_some(Expr::Num(0.0)));
        let (Some(2), Ok(slope)) = (crate::sweep::degree(g, var), diff(g, var)) else { return Err(ENDLESS.into()) };
        let Some(curve) = diff(&slope, var).ok().and_then(|c| super::numbers(&[zero(&c)], self.params)).map(|v| v[0]) else { return Err(ENDLESS.into()) };
        if curve == 0.0 {
            return Err(ENDLESS.into());
        }
        if (curve < 0.0) != max {
            let far = if max { f64::INFINITY } else { f64::NEG_INFINITY };
            return if bound { Ok(Expr::Num(far)) } else { Err(none_text(max, Some(far))) };
        }
        let mut top = crate::diff::div(neg(zero(&slope)), Expr::Num(curve));
        for (end, open, f) in [(span.lo, span.lo_open, Func::Max), (span.hi, span.hi_open, Func::Min)] {
            if end.is_finite() {
                top = Expr::Call(f, vec![Expr::Num(end), top]);
                if open && !bound {
                    note_open_end(max, var);
                }
            }
        }
        Ok(g.substitute(&|n| (n == var).then(|| top.clone())))
    }

    /// t だけの式 `h` の、範囲の上の下限（`max` なら上限）と、取られるか。値のある点が無ければ None
    fn decide(&mut self, h: &Expr, var: &str, span: &Span, max: bool) -> Result<Bound, String> {
        let mut span = *span;
        // 周期関数は、無限の側から 1 周期を切り出せば、値は全部出てくる
        if span.lo.is_infinite() || span.hi.is_infinite() {
            if let Some(p) = period(h, var, self.params).filter(|p| p.is_finite() && *p > 0.0) {
                span = if span.lo.is_finite() {
                    Span::closed(span.lo + p, span.lo + 2.0 * p)
                } else if span.hi.is_finite() {
                    Span::closed(span.hi - 2.0 * p, span.hi - p)
                } else {
                    Span::closed(0.0, p)
                };
            }
        }
        let k = magnify(h, var, &span, self.params);
        let scaled = if k == 1.0 { h.clone() } else { mul(Expr::Num(k), h.clone()) };
        let image = LineSet { spans: vec![span], complete: true }.map(&scaled, var, self.params);
        let end = |s: &Span| if max { (s.hi / k, s.hi_open) } else { (s.lo / k, s.lo_open) };
        let found = if max { image.spans.last() } else { image.spans.first() }.map(end);
        match found {
            // 限りが無いことは、調べ残した所によらない
            Some((v, _)) if v.is_infinite() => Ok(Bound { value: v, taken: Some(false) }),
            Some((v, open)) if image.complete => Ok(Bound { value: v, taken: Some(!open) }),
            None if image.complete => Err(format!("{} の範囲に、値が実数になる点がありません", shown(var))),
            _ => {
                let closed = (span.lo.is_finite() && span.hi.is_finite()).then(|| self.closed_extremum(max, var, &Expr::Num(span.lo), &Expr::Num(span.hi), h)).flatten();
                if let Some(v) = closed {
                    reached(v, max)?;
                }
                let better = |a: f64, b: f64| if (a > b) == max { a } else { b };
                // 像の計算は時間で区切るので、重いときは 1 つも見つからないまま終わる。それを「無い」と言わず、登って見つけた値を使う
                let all = [closed, found.map(|b| b.0), climbed(h, var, &span, self.params, max)];
                match all.into_iter().flatten().reduce(better) {
                    Some(value) => Ok(Bound { value, taken: None }),
                    None => Err(format!("{} の範囲を調べ切れませんでした（値が大きすぎるか、実数になる所がほとんどありません）", shown(var))),
                }
            }
        }
    }
}

/// 数で探した最大・最小。計算できない大きさになった所があれば、値を言わない
pub(super) fn reached(v: f64, max: bool) -> Result<f64, String> {
    if v.is_finite() {
        return Ok(v);
    }
    let way = if max { "大きく" } else { "小さく" };
    Err(format!("範囲の中に、値が限りなく{way}なるか、{way}なりすぎて計算できない所があります。{}を決められません", words(max).0))
}

const ENDLESS: &str = "範囲の端が無限で、中身がほかの文字によって変わる最大・最小は、範囲の文字の 2 次式だけ計算できます。[-10, 10] のような有限の範囲で書いてください";

fn note_open_end(max: bool, var: &str) {
    let (word, side, _) = words(max);
    add_note(&format!("{} の範囲の開いた端でだけ近づく所があれば、そこに{word}は無く、描いているのは{side}。どこがそうかは確かめられていません", shown(var)));
}

/// 入れ子の最小の、内側を下限に替えたもの
fn as_bound(e: &Expr, op: &str) -> Expr {
    match e {
        Expr::Binder { op: o, var, args, body } if o == op => {
            Expr::Binder { op: if op == "max" { "sup" } else { "inf" }.into(), var: var.clone(), args: args.clone(), body: Box::new(as_bound(body, op)) }
        }
        e => e.clone(),
    }
}

fn note_params(e: &Expr, var: &str, params: &Params) {
    if let Ok(p) = Program::compile_with(e, &[var], params) {
        super::note_params(p.used_params());
    }
}

/// `g` を「t を含む項の和」と「含まない項の和」に分ける（含まない項が無ければ None）。数を掛けた和は配って分ける
fn split(g: &Expr, var: &str) -> (Expr, Option<Expr>) {
    fn terms(e: &Expr, k: f64, var: &str, out: &mut Vec<(f64, Expr)>) {
        match e {
            _ if !e.uses_var(var) => out.push((k, e.clone())),
            Expr::Neg(a) => terms(a, -k, var, out),
            Expr::Bin(BinOp::Add, a, b) => {
                terms(a, k, var, out);
                terms(b, k, var, out);
            }
            Expr::Bin(BinOp::Sub, a, b) => {
                terms(a, k, var, out);
                terms(b, -k, var, out);
            }
            Expr::Bin(BinOp::Mul, a, b) => match (&**a, &**b) {
                (Expr::Num(n), e) | (e, Expr::Num(n)) if n.is_finite() => terms(e, k * n, var, out),
                _ => out.push((k, e.clone())),
            },
            _ => out.push((k, e.clone())),
        }
    }
    let mut list = Vec::new();
    terms(g, 1.0, var, &mut list);
    let (with, rest): (Vec<_>, Vec<_>) = list.into_iter().partition(|(_, e)| e.uses_var(var));
    // 含まない項が数だけなら、分けずに全部を 1 つの式で調べる（文に出す下限も全部の値になる）
    if rest.iter().all(|(_, e)| Program::compile_with(e, &[], &Params::new()).is_ok()) {
        return (g.clone(), None);
    }
    let sum = |v: Vec<(f64, Expr)>| {
        let one = |(k, e): (f64, Expr)| if k == 1.0 { e } else if k == -1.0 { neg(e) } else { mul(Expr::Num(k), e) };
        v.into_iter().map(one).reduce(add)
    };
    (sum(with).unwrap_or(Expr::Num(0.0)), sum(rest))
}

/// 値の幅が、像の計算の「同じ値とみなす幅」に比べて小さいとき（10⁻¹² t）、掛けて広げる 2 の累乗（要らなければ 1）
fn magnify(h: &Expr, var: &str, span: &Span, params: &Params) -> f64 {
    let Ok(prog) = Program::compile_with(h, &[var], params) else { return 1.0 };
    let (lo, hi) = (span.lo.max(-10.0_f64.max(-2.0 * span.hi)), span.hi.min(10.0_f64.max(2.0 * span.lo)));
    let ts: Vec<f64> = (1..64).map(|k| lo + (hi - lo) * k as f64 / 64.0).collect();
    let mut out = vec![num_complex::Complex64::new(0.0, 0.0); ts.len()];
    prog.eval_batch(&[&ts], &mut out);
    let (l, h) = out.iter().map(|v| crate::eval::as_real(*v)).filter(|v| v.is_finite()).fold((f64::INFINITY, f64::NEG_INFINITY), |(l, h), v| (l.min(v), h.max(v)));
    let size = ts.iter().fold(10.0_f64, |m, t| m.max(2.0 * t.abs()));
    let width = h - l;
    if !(width > 0.0 && width < 1e-3 * size) {
        return 1.0;
    }
    let k = (size / width).log2().round().min(1000.0).exp2();
    if k.is_finite() { k } else { 1.0 }
}

/// 調べ切れなかった式の、いちばん大きい（`max` でなければ小さい）値: 端からの距離を何桁にもわたって等比に並べた点から選び、黄金分割で詰める。
/// 山が高く遠い x¹⁰⁰ e^(−x)（x = 100 で 3.7 × 10¹⁵⁶）で、途中の標本の値 1.3 × 10¹³¹ を上限としていた
fn climbed(h: &Expr, var: &str, span: &Span, params: &Params, max: bool) -> Option<f64> {
    const N: i32 = 2048;
    let prog = Program::compile_with(h, &[var], params).ok()?;
    let sign = if max { 1.0 } else { -1.0 };
    let at = |ts: &[f64]| -> Vec<f64> {
        let mut out = vec![num_complex::Complex64::new(0.0, 0.0); ts.len()];
        prog.eval_batch(&[ts], &mut out);
        out.iter().map(|v| sign * crate::eval::as_real(*v)).collect()
    };
    // 10⁻⁶ から 10⁶ まで
    let steps: Vec<f64> = (0..=N).map(|k| 10f64.powf(-6.0 + 12.0 * k as f64 / N as f64)).collect();
    let base = [span.lo, span.hi, 0.0].into_iter().filter(|e| e.is_finite());
    let mut ts: Vec<f64> = base.flat_map(|e| steps.iter().flat_map(move |d| [e - d, e + d])).filter(|t| *t > span.lo && *t < span.hi).collect();
    ts.sort_by(f64::total_cmp);
    ts.dedup();
    let vs = at(&ts);
    // あふれた値があれば、本当の値は分からない
    if vs.iter().any(|v| *v == f64::INFINITY) {
        return None;
    }
    let k = (0..ts.len()).filter(|&k| vs[k].is_finite()).max_by(|&i, &j| vs[i].total_cmp(&vs[j]))?;
    let g = 0.5 * (5f64.sqrt() - 1.0);
    let (mut a, mut b) = (ts[k.saturating_sub(1)], ts[(k + 1).min(ts.len() - 1)]);
    let mut best = vs[k];
    for _ in 0..80 {
        let (p, q) = (b - g * (b - a), a + g * (b - a));
        let v = at(&[p, q]);
        best = v.iter().copied().filter(|v| v.is_finite()).fold(best, f64::max);
        if v[0] >= v[1] { b = q } else { a = p }
    }
    Some(sign * best)
}

/// t の周期（t によらなければ 0、周期が分からなければ None）。sin・cos・tan の中の 1 次式から、部分の周期の公倍数を取る
pub(crate) fn period(e: &Expr, var: &str, params: &Params) -> Option<f64> {
    if !e.uses_var(var) {
        return Some(0.0);
    }
    match e {
        Expr::Neg(a) => period(a, var, params),
        Expr::Bin(_, a, b) => common(period(a, var, params)?, period(b, var, params)?),
        Expr::Call(f, args) => {
            if let (Func::Sin | Func::Cos | Func::Tan, [u]) = (f, args.as_slice()) {
                if crate::sweep::degree(u, var) == Some(1) {
                    let k = super::numbers(&[diff(u, var).ok()?], params)?[0].abs();
                    return (k > 0.0).then(|| if *f == Func::Tan { std::f64::consts::PI } else { std::f64::consts::TAU } / k);
                }
            }
            args.iter().try_fold(0.0, |p, a| common(p, period(a, var, params)?))
        }
        _ => None,
    }
}

/// 2 つの周期の公倍数（比が、分母の小さい分数でなければ None）
pub(crate) fn common(a: f64, b: f64) -> Option<f64> {
    if a == 0.0 || b == 0.0 {
        return Some(a.max(b));
    }
    (1..=64).map(|q| q as f64).find(|q| {
        let p = a * q / b;
        p >= 0.5 && (p - p.round()).abs() <= 1e-12 * p
    }).map(|q| a * q)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn expr(src: &str) -> Expr {
        let f = crate::parser::parse_formula(&format!("{src}=0"), &[]).unwrap();
        let Formula::Chain(c) = f else { panic!("{src}") };
        c.exprs[0].clone()
    }

    /// 像の計算が時間切れで何も見つけないとき（混んでいる機械）に頼る標本が、1 つで値を出すか。
    /// 頼らずに「値が実数になる点がありません」としていた（x¹⁰⁰ e^(−x) の上限で 180 回のうち 34 回）
    #[test]
    fn samples_alone_give_a_value() {
        let of = |s: &str, lo: f64, hi: f64, max: bool| climbed(&expr(s), "t", &Span::new(lo, hi, true, true), &Params::new(), max);
        let near = |got: Option<f64>, want: f64| assert!(got.is_some_and(|v| (v - want).abs() <= 1e-9 * want.abs()), "{got:?} と {want}");
        near(of("t^100 e^(-t)", 0.0, f64::INFINITY, true), 3.720075976020836e156);
        near(of("t e^t", f64::NEG_INFINITY, f64::INFINITY, false), -(-1f64).exp());
        // 実数の値がどこにも無ければ、何も言わない
        assert_eq!(of("sqrt(-1-t^2)", f64::NEG_INFINITY, f64::INFINITY, true), None);
    }

    #[test]
    fn periods() {
        let p = |s: &str| period(&expr(s), "t", &Params::new());
        let close = |s: &str, want: f64| assert!((p(s).unwrap() - want).abs() < 1e-12, "{s}: {:?}", p(s));
        let tau = std::f64::consts::TAU;
        close("sin(t)", tau);
        close("sin(t)+sin(2t)", tau);
        close("cos(2t/3)+sin(t/2)", 6.0 * tau);
        close("abs(sin(3t+1))", tau / 3.0);
        close("7", 0.0);
        for s in ["t", "t+sin(t)", "sin(t^2)", "sin(t)+sin(2^(1/2) t)", "sin(1/t)"] {
            assert_eq!(p(s), None, "{s}");
        }
    }

    #[test]
    fn heads() {
        assert_eq!(outside_heads("@min(t∈(0,1]) (t+x)<@sum(k,1,3) k ∧ @max(t∈ℝ) t"), "@ (t+x)<@sum(k,1,3) k ∧ @ t");
        assert_eq!(outside_heads("x∈A"), "x∈A");
    }

    #[test]
    fn splitting() {
        let (with, rest) = split(&expr("2(x-t^2)+y"), "t");
        assert!(!with.uses_var("x") && !with.uses_var("y"));
        assert!(rest.is_some_and(|r| r.uses_var("x") && r.uses_var("y") && !r.uses_var("t")));
        assert!(split(&expr("t+1"), "t").1.is_none());
        assert!(split(&expr("x t"), "t").0.uses_var("x"));
    }
}
