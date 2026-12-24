//! 数列を元にする関係・集まりの行の答え（文書 34 の NS6 の D。読むのは `textbook/sequences.rs`）。
//!
//! - 床関数の入った極限: $a_n=\lfloor10^n\sqrt3\rfloor/10^n$ のように、切り捨てが一般項に 1 次で入り、その係数が 0 に近づくなら、
//!   $\lvert\lfloor u\rfloor-u\rvert\le1$ から、$\lfloor u\rfloor$ を $u$ に替えても極限は同じ（はさみうち）
//! - 有理数の列か: 式の形（有理数と番号の四則・整数乗・床関数）で示し、だめなら初めのほうの項に有理数でないものを探す
//! - 数値の近さでは決めない。決まらなければ、今までの道へ渡す

use super::super::{Row, Shaped};
use crate::belongs::Answer;
use crate::exact::Outcome;
use crate::functions::Func;
use crate::parser::{BinOp, Constant, Expr, Formula, Rel, SetE};
use crate::scene::Scene;
use crate::textbook::Role;

pub(super) fn row(row: &Row) -> Result<Shaped, String> {
    let Some(role) = crate::textbook::role(row.source) else { return Ok(Shaped::No) };
    let kind = match role {
        Role::Definition(sign) => {
            let what = format!("数列の関係。(a_n) {sign} (b_n) の形で、2 つの数列を比べます");
            crate::expand::mark_def_line(&sign, Some(what.clone()));
            what
        }
        Role::Space(set) => {
            let what = format!("{} の数列の全部の集まり。図にはできません。(a_n) ∈ {0}^ℕ の真偽は調べられます", super::pretty(&set));
            if let Some(name) = row.source.split_once('=').and_then(|(l, _)| super::super::set_of_sets::name_of(l)) {
                crate::expand::mark_def_line(&name, Some(what.clone()));
            }
            what
        }
        Role::Related => match limits(row)? {
            Some(kind) => kind,
            None => return Ok(Shaped::No),
        },
        Role::Member { term, index, set } => match member(row, &term, &index, &set)? {
            Some((true, _)) => "成り立つ（真）".into(),
            Some((false, why)) => format!("成り立たない（偽）{why}"),
            None => return Ok(Shaped::No),
        },
    };
    super::super::note_sliders(row.source, row.params);
    Ok(Shaped::Scene(Scene::new(kind)))
}

// ---------------------------------------------------------------------------
// 極限
// ---------------------------------------------------------------------------

/// 列の関係を ∧・∨・¬・⇒・⇔ でつないだ文の答え
fn limits(row: &Row) -> Result<Option<String>, String> {
    let Ok(f) = crate::parser::parse_formula(row.source, &crate::expand::names()) else { return Ok(None) };
    if matches!(f, Formula::Chain(_)) {
        return limit(row, &f);
    }
    fn truth(row: &Row, f: &Formula) -> Option<bool> {
        let both = |a: Option<bool>, b: Option<bool>, stop: bool| match (a, b) {
            (Some(x), _) | (_, Some(x)) if x == stop => Some(stop),
            (Some(_), Some(_)) => Some(!stop),
            _ => None,
        };
        match f {
            Formula::Not(a) => truth(row, a).map(|t| !t),
            Formula::And(v) => v.iter().map(|f| truth(row, f)).fold(Some(true), |a, b| both(a, b, false)),
            Formula::Or(v) => v.iter().map(|f| truth(row, f)).fold(Some(false), |a, b| both(a, b, true)),
            Formula::Implies(a, b) => both(truth(row, a).map(|t| !t), truth(row, b), true),
            Formula::Iff(a, b) => Some(truth(row, a)? == truth(row, b)?),
            f @ Formula::Chain(_) => match limit(row, f) {
                Ok(Some(t)) => Some(t.contains("（真）")),
                _ => crate::relation::class::settled(f, row.params),
            },
            f => crate::relation::class::settled(f, row.params),
        }
    }
    Ok(truth(row, &f).map(|t| if t { "成り立つ（真）" } else { "成り立たない（偽）" }.into()))
}

/// `lim = 数` の答え
fn limit(row: &Row, f: &Formula) -> Result<Option<String>, String> {
    let Formula::Chain(c) = f else { return Ok(None) };
    let ([Expr::Binder { op, var, args, body }, value], [Rel::Eq]) = (c.exprs.as_slice(), c.rels.as_slice()) else { return Ok(None) };
    if op != "lim" {
        return Ok(None);
    }
    let limit = |e: Expr| Expr::Binder { op: op.clone(), var: var.clone(), args: args.clone(), body: Box::new(e) };
    // 漸化式の列は、番号が文字のままでは開けない
    let Ok(body) = crate::expand::expand(body, row.params) else { return Ok(None) };
    let mut floors = Vec::new();
    atoms(&body, &mut floors);
    let mut plain = body.clone();
    if !floors.is_empty() {
        let mut uneven = false;
        if !linear(&body) {
            return Ok(None);
        }
        let zero = put(&body, &|_| Expr::Num(0.0));
        for f in &floors {
            let one = put(&body, &|e| Expr::Num(if e == f { 1.0 } else { 0.0 }));
            uneven |= !crate::belongs::is_exact_zero(&limit(crate::diff::sub(one, zero.clone())), row.params);
        }
        if uneven {
            return Ok(None);
        }
        plain = put(&body, &|e| if let Expr::Call(_, a) = e { a[0].clone() } else { e.clone() });
    }
    let l = limit(plain);
    let gap = crate::diff::sub(l.clone(), value.clone());
    let holds = if crate::belongs::is_exact_zero(&gap, row.params) { Some(true) } else { crate::belongs::order(&l, value, row.params).map(|s| s == 0) };
    if let Some(h) = holds {
        if !floors.is_empty() {
            crate::expand::add_note("⌊u⌋ と u の差は 1 より小さく、割る数が限りなく大きくなるので、⌊u⌋ を u に替えた極限と同じ（はさみうち）");
        }
        return Ok(Some(if h { "成り立つ（真）".into() } else { "成り立たない（偽）: 極限が、ほかの数になります".into() }));
    }
    // 極限の無い列
    let left = row.source.rsplit_once('=').map_or("", |p| p.0);
    if let Outcome::NotExist(why) = crate::exact::evaluate(left, row.params).outcome {
        return Ok(Some(format!("成り立たない（偽）: 極限がありません（{why}）")));
    }
    if let Err(e) = crate::expand::expand(&c.exprs[0], row.params) {
        if let Some(rest) = e.strip_prefix("振動のため、極限値を求められません") {
            return Ok(Some(format!("成り立たない（偽）: 振動していて、極限がありません{rest}")));
        }
    }
    Ok(None)
}

/// 整数に丸める式か（元の数との差は 1 より小さい）
fn rounding(e: &Expr) -> bool {
    matches!(e, Expr::Call(Func::Floor | Func::Ceil | Func::Round, a) if a.len() == 1)
}

/// 丸める式の全部（中に別の丸めの無いもの）
fn atoms(e: &Expr, out: &mut Vec<Expr>) {
    if rounding(e) {
        if !out.contains(e) {
            out.push(e.clone());
        }
        return;
    }
    match e {
        Expr::Neg(a) => atoms(a, out),
        Expr::Bin(_, a, b) => {
            atoms(a, out);
            atoms(b, out);
        }
        Expr::Call(_, v) => v.iter().for_each(|a| atoms(a, out)),
        _ => {}
    }
}

fn free(e: &Expr) -> bool {
    let mut v = Vec::new();
    atoms(e, &mut v);
    v.is_empty()
}

/// 丸める式に、1 次で入っているか
fn linear(e: &Expr) -> bool {
    match e {
        e if rounding(e) => matches!(e, Expr::Call(_, a) if free(&a[0])),
        Expr::Neg(a) => linear(a),
        Expr::Bin(BinOp::Add | BinOp::Sub, a, b) => linear(a) && linear(b),
        Expr::Bin(BinOp::Mul, a, b) => linear(a) && free(b) || free(a) && linear(b),
        Expr::Bin(BinOp::Div, a, b) => linear(a) && free(b),
        e => free(e),
    }
}

/// 丸める式を、別の式に
fn put(e: &Expr, f: &dyn Fn(&Expr) -> Expr) -> Expr {
    e.rewrite(&|x| rounding(x).then(|| f(x)))
}

// ---------------------------------------------------------------------------
// 有理数の列
// ---------------------------------------------------------------------------

/// 番号 `n`（自然数）の式の値の種類
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
enum Range {
    /// 自然数（0 も）
    Natural,
    Whole,
    Ratio,
}

/// 式の形から分かる、値の種類。割る数が 0 になるかもしれない式は None
fn range(e: &Expr, n: &str) -> Option<Range> {
    use Range::{Natural, Ratio, Whole};
    match e {
        // 根号や π を計算した、丸めた数かもしれない
        Expr::Num(v) if crate::belongs::is_rounded(*v) => None,
        Expr::Num(v) if v.is_finite() => Some(if v.fract() != 0.0 { Ratio } else if *v >= 0.0 { Natural } else { Whole }),
        Expr::Var(v) if v == n => Some(Natural),
        Expr::Neg(a) => Some(range(a, n)?.max(Whole)),
        Expr::Bin(BinOp::Add | BinOp::Mul, a, b) => Some(range(a, n)?.max(range(b, n)?)),
        Expr::Bin(BinOp::Sub, a, b) => Some(range(a, n)?.max(range(b, n)?).max(Whole)),
        Expr::Bin(BinOp::Div, a, b) => (positive(b, n)).then_some(()).and(range(a, n)).and(range(b, n)).map(|_| Ratio),
        Expr::Bin(BinOp::Pow, a, b) => {
            let (base, up) = (range(a, n)?, range(b, n)?);
            match up {
                Natural => Some(base),
                Whole if positive(a, n) => Some(Ratio),
                _ => None,
            }
        }
        // 実数の値のある式の切り捨ては整数
        Expr::Call(Func::Floor | Func::Ceil | Func::Round, a) => real(&a[0], n).then_some(Whole),
        Expr::Call(Func::Abs, a) => range(&a[0], n).map(|r| if r == Whole { Natural } else { r }),
        _ => None,
    }
}

/// いつも正の数か
fn positive(e: &Expr, n: &str) -> bool {
    match e {
        Expr::Num(v) => *v > 0.0,
        Expr::Var(v) => v == n,
        Expr::Const(Constant::Pi | Constant::E) => true,
        Expr::Bin(BinOp::Add, a, b) => positive(a, n) && range(b, n) == Some(Range::Natural) || positive(b, n) && range(a, n) == Some(Range::Natural) || positive(a, n) && positive(b, n),
        Expr::Bin(BinOp::Mul | BinOp::Div, a, b) => positive(a, n) && positive(b, n),
        Expr::Bin(BinOp::Pow, a, b) => positive(a, n) && real(b, n),
        Expr::Call(Func::Sqrt | Func::Exp, a) => positive(&a[0], n),
        _ => false,
    }
}

/// いつも実数の値があるか
fn real(e: &Expr, n: &str) -> bool {
    positive(e, n) || range(e, n).is_some() || match e {
        Expr::Neg(a) => real(a, n),
        Expr::Bin(BinOp::Add | BinOp::Sub | BinOp::Mul, a, b) => real(a, n) && real(b, n),
        Expr::Bin(BinOp::Div, a, b) => real(a, n) && positive(b, n),
        Expr::Bin(BinOp::Pow, a, b) => real(a, n) && range(b, n) == Some(Range::Natural),
        Expr::Call(Func::Sin | Func::Cos | Func::Exp | Func::Atan, a) => real(&a[0], n),
        _ => false,
    }
}

/// 列 $(\text{term})$ が $S^{\mathbb N}$ に入るか（偽なら、入らない項の文）
fn member(row: &Row, term: &str, index: &str, set: &str) -> Result<Option<(bool, String)>, String> {
    let names = crate::expand::names();
    let e = crate::parser::parse_with(term, &names).map_err(|e| format!("数列の一般項を読めません: {e}"))?;
    let s = crate::parser::parse_set(set, &names).map_err(|e| format!("集合「{}」を読めません: {e}", super::pretty(set)))?;
    let not = row.source.starts_with('¬');
    let answer = |inside: bool, why: String| Ok(Some(if not { (!inside, String::new()) } else { (inside, why) }));
    let open = crate::expand::expand(&e, row.params);
    let sure = match (&open, &s) {
        (Ok(e), SetE::Numbers('ℚ')) => range(e, index).is_some(),
        (Ok(e), SetE::Numbers('ℤ')) => range(e, index).is_some_and(|r| r <= Range::Whole),
        (Ok(e), SetE::Numbers('ℝ')) => real(e, index),
        _ => false,
    };
    if sure {
        return answer(true, String::new());
    }
    // 初めのほうの項（ℕ は 1 から）
    let eliminate = |_: &Formula| Err(String::new());
    for k in 1..=12 {
        let at = e.substitute(&|v: &str| (v == index).then(|| Expr::Num(k as f64)));
        if let Some(Ok(Answer::No)) = crate::belongs::judge(&at, &s, row.params, &eliminate) {
            return answer(false, format!(": {} = {k} の項が {} に入りません", crate::expand::screen_name(index), super::pretty(set)));
        }
    }
    Ok(None)
}
