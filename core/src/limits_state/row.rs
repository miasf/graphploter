//! 行の入口: 積分・級数・極限だけの行と、それを比べる行の、値の状態の答え。
//!
//! 今までの道（`equation.rs` の `compile_row`）が答えを出した後に呼ばれ、**答えを出せなかった行だけ**を引き受ける
//! （誤り・「決められません」）。前に出ていた答え・絵・文は変えない。状態でも決まらなければ、今までの誤り・文のまま返す。
//!
//! 文字（スライダー）の入った積分・級数・極限 1 つの行には、文字の条件つきの答え（[`super::cases`]）を添える。スライダーの今の値の答えは、
//! 値を入れて求めたもの

use super::{cases, eval, State};
use crate::equation::Plot;
use crate::eval::Params;
use crate::parser::{Expr, Rel};
use std::cell::RefCell;

/// 記法の頭（文字の並びを見ただけで早く帰る）
const HEADS: [&str; 10] = ["@prod(", "@int(", "@pvint(", "@fpint(", "@lebint(", "@sum(", "@lim(", "@seqlim(", "@limsup(", "@liminf("];

/// 覚えておく条件つきの答えの数
const KEPT: usize = 24;

thread_local! {
    /// 条件つきの答え（式とほかのスライダーの値 → 文）。スライダーを動かすたびに求め直さない
    static CASES: RefCell<Vec<(String, Option<String>)>> = const { RefCell::new(Vec::new()) };
}

/// 式の中で束縛されていない名前
pub(crate) fn free(e: &Expr) -> Vec<String> {
    let mut all = Vec::new();
    e.collect_vars(&mut all);
    let bound = RefCell::new(vec!["dx".to_string()]);
    e.rewrite(&|x| {
        if let Expr::Binder { op, var, args, .. } = x {
            if op != "diff" {
                bound.borrow_mut().push(var.clone());
            }
            // 測度の名前 μ・λ は、値を決める文字ではない
            if let ("lebint", [_, m]) = (op.as_str(), args.as_slice()) {
                m.collect_vars(&mut bound.borrow_mut());
                // 平面の集合の上では、座標の全部が積む文字
                if crate::views::measure::set_of(&args[0]).is_some_and(|s| crate::logic::arity(s, &crate::expand::set_def).is_ok_and(|k| k > 1)) {
                    bound.borrow_mut().extend(["x", "y", "z"].map(String::from));
                }
            }
        }
        // 番号つきの関数 f_n(x) の f は、値を決める文字ではない
        if let Expr::Op { op, args } = x {
            if let (crate::parser::INDEXED, Some(Expr::Var(f))) = (op.as_str(), args.first()) {
                bound.borrow_mut().push(f.clone());
            }
            if op == "at" {
                for n in args.iter().skip(1).step_by(2) {
                    if let Expr::Var(n) = n {
                        bound.borrow_mut().push(n.clone());
                    }
                }
            }
        }
        None
    });
    let bound = bound.into_inner();
    all.retain(|n| !bound.contains(n));
    all
}

fn coordinate(n: &str, params: &Params) -> bool {
    !params.contains_key(n) && crate::equation::coord_index(n).is_some()
}

/// 値が決まらなかったという誤りの文にある言葉（書き方の誤り・決めていない名前・虚数の値などの誤りは、そのまま残す）
const UNSETTLED: [&str; 11] = ["Σ の項が実数の値になりません", "収束", "発散", "振動", "一致しません", "決められません", "確かめられません", "確認できません", "回数の上限", "0 に近づかない", "求めきれません"];

/// 今までの答えが、決まらなかったか
pub(super) fn open(old: &Result<Plot, String>) -> bool {
    match old {
        Err(e) => UNSETTLED.iter().any(|w| e.contains(w)),
        Ok(Plot::Limit { .. }) => false,
        // 文字に数を入れて調べただけの答え（`discrete::letters`）
        Ok(Plot::Scene(s)) if s.kind.starts_with("調べた") => true,
        Ok(_) => crate::expand::kind_label().is_some_and(|k| k.contains("決められません")),
    }
}

/// 今までの道の結果 `old` を受けて、決まらなかった行に値の状態の答えを付ける。文字の残る等式でまだ決まらなければ、文字のまま計算する
pub(crate) fn settle(source: &str, params: &Params, old: Result<Plot, String>) -> Result<Plot, String> {
    // 決めていない関数の値 f(0) は、数ではない
    if source.contains('=') && !crate::antiderivatives::valued_letters(source, params).is_empty() {
        return old;
    }
    let out = settle_line(source, params, old);
    let out = super::root_sums::settle(source, params, super::loops::settle(source, params, out));
    // 漸化式の極限・1 本の道・上限の文など、値を使わない決め方（[`crate::claim::proofs`]）
    let stuck = open(&out) || matches!(&out, Err(e) if e.contains("判定できません") || e.contains("範囲の端が無限で"));
    match if stuck { crate::claim::proofs::settle(source, params) } else { None } {
        Some(kind) => {
            crate::value::remember(Vec::new());
            crate::expand::clear_notes();
            crate::expand::set_kind(kind);
            Ok(Plot::Multi(Vec::new()))
        }
        // 文字に数を入れて調べただけの等式は、文字の範囲を補って
        None => match &out {
            Ok(Plot::Scene(s)) if s.kind.starts_with("調べた") => match crate::discrete::letters::ranged_row(source, params) {
                Some(kind) => Ok(Plot::Scene(Box::new(crate::scene::Scene::new(kind)))),
                None => out,
            },
            _ => out,
        },
    }
}

fn settle_line(source: &str, params: &Params, old: Result<Plot, String>) -> Result<Plot, String> {
    let old = old.map_err(crate::rings::hint);
    if let Some(p) = beyond(source, params, &old) {
        return Ok(p);
    }
    // 各点での極限の主張 ∀x∈X, lim f_n(x) = 0
    if open(&old) || matches!(&old, Err(e) if e.contains("作用域の中の等式")) {
        if let Some(kind) = super::pointwise::answer(source, params).or_else(|| super::each_letter::answer(source, params)) {
            crate::value::remember(Vec::new());
            crate::expand::clear_notes();
            crate::expand::set_kind(kind);
            return Ok(Plot::Multi(Vec::new()));
        }
    }
    // 図にできないと言われた ∀ の文も、積分の等式なら文字の式で
    if old.is_err() {
        if let Some(kind) = super::each_letter::answer(source, params) {
            crate::value::remember(Vec::new());
            crate::expand::clear_notes();
            crate::expand::set_kind(kind);
            return Ok(Plot::Multi(Vec::new()));
        }
    }
    let old = super::undefined::explain(source, params, old);
    let out = settle_state(source, params, old);
    // 決めていない文字の残る極限の等式は、文字の値で答える
    let out = crate::complex_rows::letters::settle(source, params, out);
    if !source.contains("@int(") || !(open(&out) || matches!(&out, Err(e) if e.contains("ここでは使えません"))) {
        return out;
    }
    let Ok(chains) = crate::parser::parse_system_with(source, &crate::expand::names()) else { return out };
    let [chain] = chains.as_slice() else { return out };
    let mut letters: Vec<String> = chain.exprs.iter().flat_map(free).filter(|n| !crate::expand::is_defined(n) && !params.contains_key(n)).collect();
    letters.sort();
    letters.dedup();
    if letters.is_empty() || letters.len() > 4 || letters.iter().any(|n| coordinate(n, params)) {
        return out;
    }
    let work = crate::exact::DEFAULT_WORK / 2;
    // 値だけの行 $\int_{-\infty}^\infty\cos(ax)e^{-bx^2}dx$ の、文字のままの値と条件
    if let ([e], Err(old)) = (chain.exprs.as_slice(), &out) {
        let told = if old.contains(" のとき ") { None } else { crate::exact::with_work_limit(work, || super::transforms::told(e, &letters, params)).0 };
        return match told {
            Some(t) => Err(format!("{old}。{t}")),
            None => out,
        };
    }
    let Some(kind) = crate::exact::with_work_limit(work, || super::transforms::answer(chain, &letters, params)).0 else { return out };
    crate::value::remember(Vec::new());
    crate::expand::clear_notes();
    crate::expand::set_kind(kind);
    let used: Vec<String> = chain.exprs.iter().flat_map(free).filter(|n| params.contains_key(n)).collect();
    crate::expand::note_params(&used);
    Ok(Plot::Multi(Vec::new()))
}

/// 値が複素数で、絶対値が限りなく大きくなる極限の行（[`super::complex_ends`]）
fn beyond(source: &str, params: &Params, old: &Result<Plot, String>) -> Option<Plot> {
    if matches!(old, Err(e) if e.contains(crate::expand::EVERY_WAY)) {
        return None;
    }
    let (kind, names) = complex_answer(source, params)?;
    crate::value::remember(Vec::new());
    crate::expand::clear_notes();
    crate::expand::set_kind(kind);
    let used: Vec<String> = names.into_iter().filter(|n| params.contains_key(n)).collect();
    crate::expand::note_params(&used);
    Some(Plot::Multi(Vec::new()))
}

/// 右下の厳密値の欄の文: 値が複素数で、絶対値が限りなく大きくなる極限だけの行（種類の文と同じ判定）
pub(crate) fn complex_end(source: &str, params: &Params) -> Option<String> {
    let (kind, _) = complex_answer(source, params)?;
    kind.starts_with("値: ").then(|| "絶対値が限りなく大きくなり、複素数の ∞ に発散します".into())
}

/// [`beyond`] の文と、行の文字
fn complex_answer(source: &str, params: &Params) -> Option<(String, Vec<String>)> {
    if !source.contains("@lim(") {
        return None;
    }
    let chains = crate::parser::parse_system_with(source, &crate::expand::names()).ok()?;
    let [chain] = chains.as_slice() else { return None };
    let names: Vec<String> = chain.exprs.iter().flat_map(free).collect();
    if names.iter().any(|n| !params.contains_key(n) && !crate::expand::is_defined(n)) {
        return None;
    }
    super::complex_ends::answer(chain, params).map(|kind| (kind, names))
}

/// 自作の関数の呼び出しと、ラプラス変換 $\mathcal L[f](s)=\int_0^\infty f(t)e^{-st}dt$ を、定義の式に
fn by_definition(e: &Expr) -> Expr {
    use crate::parser::BinOp;
    let e = crate::judge::induction::opened(e);
    // 関数の定義の中身に付いている 0 + を外す（積分 1 つの式と見るため）
    let e = match e {
        Expr::Bin(BinOp::Add, zero, whole) if *zero == Expr::Num(0.0) => *whole,
        e => e,
    };
    e.rewrite(&|x| {
        let Expr::Op { op, args } = x else { return None };
        let ("at", [Expr::Binder { op: inner, var: t, body, .. }, Expr::Var(_), s]) = (op.as_str(), args.as_slice()) else { return None };
        if inner != "laplace" || s.uses_var(t) {
            return None;
        }
        let bin = |o, a: Expr, b: Expr| Expr::Bin(o, Box::new(a), Box::new(b));
        let fade = bin(BinOp::Pow, Expr::Const(crate::parser::Constant::E), Expr::Neg(Box::new(bin(BinOp::Mul, s.clone(), Expr::Var(t.clone())))));
        let args = vec![Expr::Num(0.0), Expr::Num(f64::INFINITY)];
        Some(Expr::Binder { op: "int".into(), var: t.clone(), args, body: Box::new(bin(BinOp::Mul, fade, crate::judge::induction::opened(body))) })
    })
}

fn settle_state(source: &str, params: &Params, old: Result<Plot, String>) -> Result<Plot, String> {
    // 積分で決めた関数の行 F(s)=1/(s²+1)・ĥ(0)=1 は、まだ決まっていないときだけ、定義を開いてから
    let written = HEADS.iter().any(|h| source.contains(h));
    if !written && !(open(&old) && source.contains('=')) {
        return old;
    }
    // 複素数の変数の極限は、もう決まっている（左右からの極限では無い）
    if matches!(&old, Err(e) if e.contains(crate::expand::EVERY_WAY)) {
        return old;
    }
    let Ok(chains) = crate::parser::parse_system_with(source, &crate::expand::names()) else { return old };
    let [chain] = chains.as_slice() else { return old };
    let mut chain = chain.clone();
    if !written {
        chain.exprs = chain.exprs.iter().map(by_definition).collect();
    }
    let chain = &chain;
    if !chain.exprs.iter().any(eval::endless) {
        return old;
    }
    let mut names: Vec<String> = Vec::new();
    for n in chain.exprs.iter().flat_map(free) {
        if !names.contains(&n) {
            names.push(n);
        }
    }
    if names.iter().any(|n| coordinate(n, params)) {
        return old;
    }
    let letters: Vec<String> = names.iter().filter(|n| !crate::expand::is_defined(n) && !params.contains_key(*n)).cloned().collect();
    let used: Vec<String> = names.iter().filter(|n| params.contains_key(*n)).cloned().collect();
    // 決めていない文字が 1 つなら、誤り（スライダーを足すボタンの文）に、条件つきの答えを添える
    if let Some((letter, others)) = main_letter(chain, &letters) {
        let letter = &letter;
        return match (old, chain.rels.is_empty()) {
            (Err(e), true) if others.is_empty() && e.contains("ここでは使えません") => Err(match told(&chain.exprs[0], letter, params) {
                Some(t) => format!("{e}。{t}"),
                None => e,
            }),
            (old, false) if open(&old) || matches!(&old, Err(e) if e.contains("ここでは使えません")) => match (conditioned(chain, letter, &others, params), old) {
                (Some((kind, true)), _) => {
                    crate::value::remember(Vec::new());
                    crate::expand::clear_notes();
                    crate::expand::set_kind(kind);
                    crate::expand::note_params(&used);
                    Ok(Plot::Multi(Vec::new()))
                }
                (Some((why, false)), Err(e)) if !why.is_empty() => Err(format!("{e}。{why}")),
                (_, old) => old,
            },
            (old, _) => old,
        };
    }
    if !letters.is_empty() {
        return old;
    }
    // 数値の近似どうしで「違う」と言った行も、式で「同じ」と示せれば直す（$\sum\int$ の遅い収束など）
    let doubted = !chain.rels.is_empty() && old.is_ok() && crate::expand::kind_label().is_some_and(|k| k.starts_with("成り立たない（偽）"));
    // 入れ子の数値（$\sum_n\int_0^\infty e^{-nx}dx$ の遅い発散が 18.7 になるなど）も、式で「値が無い」と示せれば直す
    let nested = matches!(old, Ok(ref p) if !matches!(p, Plot::Limit { .. })) && chain.exprs.iter().any(eval::nested);
    let settled = match open(&old) || doubted || nested {
        true => decide(chain, params, &used, if open(&old) { eval::WORK } else { eval::LIGHT_WORK })
            .filter(|(k, _, valueless)| open(&old) || doubted && k.starts_with("成り立つ") || nested && *valueless),
        false => None,
    };
    let out = match settled {
        Some(kind) => {
            crate::value::remember(Vec::new());
            crate::expand::clear_notes();
            crate::expand::set_kind(kind.0);
            kind.1.iter().for_each(|n| crate::expand::add_note(n));
            crate::expand::note_params(&used);
            Ok(Plot::Multi(Vec::new()))
        }
        None => old,
    };
    // ∞ − ∞ の行は、極限のパネルが出ていても、主値を添える
    if let (Ok(Plot::Limit { .. }), [e @ Expr::Binder { op, .. }]) = (&out, chain.exprs.as_slice()) {
        if op == "int" {
            if let (Ok(State::Cancels), notes) = eval::of_expr(e, params, eval::LIGHT_WORK) {
                notes.iter().for_each(|n| crate::expand::add_note(n));
            }
        }
    }
    if out.is_ok() && written {
        // 文字が 2 つまでなら、それぞれについて（もう 1 つは今の値）
        for letter in used.iter().take(2).filter(|_| used.len() <= 2) {
            for e in &chain.exprs {
                if let Some(t) = told(e, letter, params) {
                    crate::expand::add_note(&t);
                }
            }
        }
    }
    out
}

/// 範囲の下の端が 0 以上か
fn r_positive(lo: &Option<(crate::exact::term::Term, bool)>) -> bool {
    lo.as_ref().is_some_and(|(t, _)| t.is_zero() || crate::exact::values::real_sign(t) == Some(1))
}

/// 中身を、動く文字 `var` の無い因子と、残りに分ける
fn pulled(body: &Expr, var: &str) -> (Option<Expr>, Option<Expr>) {
    use crate::parser::BinOp;
    if !body.uses_var(var) {
        return (Some(body.clone()), None);
    }
    let join = |a: Option<Expr>, b: Option<Expr>| match (a, b) {
        (Some(a), Some(b)) => Some(Expr::Bin(BinOp::Mul, Box::new(a), Box::new(b))),
        (a, b) => a.or(b),
    };
    match body {
        Expr::Bin(BinOp::Mul, a, b) => {
            let ((c, f), (d, g)) = (pulled(a, var), pulled(b, var));
            (join(c, d), join(f, g))
        }
        Expr::Bin(BinOp::Div, a, b) if !b.uses_var(var) => {
            let (c, f) = pulled(a, var);
            (Some(Expr::Bin(BinOp::Div, Box::new(c.unwrap_or(Expr::Num(1.0))), b.clone())), f)
        }
        Expr::Bin(BinOp::Div, a, b) => {
            let (c, f) = pulled(a, var);
            (c, Some(Expr::Bin(BinOp::Div, Box::new(f.unwrap_or(Expr::Num(1.0))), b.clone())))
        }
        _ => (None, Some(body.clone())),
    }
}

/// 場合を分ける文字と、ほかの文字。2 つ以上あるときは、積分・級数の中身から掛け算でくくり出せる文字（$\sum_{n=0}^\infty ar^n$ の a）を除いて 1 つになるときだけ
fn main_letter(chain: &crate::parser::Chain, letters: &[String]) -> Option<(String, Vec<String>)> {
    if let [letter] = letters {
        return Some((letter.clone(), Vec::new()));
    }
    let binder = chain.exprs.iter().find(|e| matches!(e, Expr::Binder { .. }) && eval::endless(e))?;
    let Expr::Binder { var, args, body, .. } = binder else { return None };
    let rest = pulled(body, var).1?;
    let (main, others): (Vec<String>, Vec<String>) = letters.iter().cloned().partition(|n| rest.uses_var(n) || args.iter().any(|a| a.uses_var(n)));
    match main.as_slice() {
        [m] if !others.is_empty() => Some((m.clone(), others)),
        _ => None,
    }
}

/// 決めていない文字 `letter` の入った等式 $\int_0^\infty e^{-st}\cos t\,dt=\frac s{s^2+1}$ が、どの範囲で成り立つか。答えの文と、決まったか
/// （決まらなければ、分かった所までの文を添える）。片側が積分・級数・極限 1 つで、もう片側が文字の式のときだけ
fn conditioned(chain: &crate::parser::Chain, letter: &str, others: &[String], params: &Params) -> Option<(String, bool)> {
    use crate::exact::{diff::subst_checked, term::{pow, sub, Term}, zero_test};
    let ([l, r], [Rel::Eq]) = (chain.exprs.as_slice(), chain.rels.as_slice()) else { return None };
    let limit = |e: &Expr| matches!(e, Expr::Binder { .. }) && eval::endless(e);
    let (whole, other, swapped) = match (limit(l), limit(r)) {
        (true, false) if !eval::endless(r) => (l, r, false),
        (false, true) if !eval::endless(l) => (r, l, true),
        _ => return None,
    };
    let defs = crate::expand::current_defs();
    let mut c = crate::exact::convert::Converter::new(&defs, params);
    let all: Vec<String> = std::iter::once(letter.to_string()).chain(others.iter().cloned()).collect();
    let mut g = c.with_letters(&all, &[], other).ok()?;
    let list = if others.is_empty() {
        of_letter(whole, letter, params)?
    } else {
        // ほかの文字は、中身から掛け算でくくり出して、右辺を割る
        let Expr::Binder { op, var, args, body } = whole else { return None };
        let (Some(k), Some(rest)) = pulled(body, var) else { return None };
        if others.iter().any(|o| rest.uses_var(o)) {
            return None;
        }
        let k = c.with_letters(&all, &[], &k).ok()?;
        g = crate::exact::commands::expand(&crate::exact::term::mul(vec![g, pow(k, Term::int(-1))]));
        if others.iter().any(|o| crate::exact::circle::uses(&g, o)) {
            return None;
        }
        of_letter(&Expr::Binder { op: op.clone(), var: var.clone(), args: args.clone(), body: Box::new(rest) }, letter, params)?
    };
    let shown = |s: &str, v: [String; 2]| {
        let [a, b] = if swapped { let [a, b] = v; [b, a] } else { v };
        format!("反例: {letter} = {s}（左 {a}、右 {b}）")
    };
    let known: Vec<&cases::Range> = list.iter().filter(|r| matches!(r.state, Some(State::Value(_)))).collect();
    let mut same = Vec::new();
    // 値はあるが、両辺が違う範囲と、反例
    let mut wrong: Vec<(&cases::Range, String)> = Vec::new();
    for range in known.iter().copied() {
        let Some(State::Value(f)) = &range.state else { continue };
        let d = sub(f.clone(), g.clone());
        // 文字が正の範囲なら、s = r²（r > 0）と置いて根号を開いてからも
        let opened = || {
            let r = "#r";
            let positive = r_positive(&range.lo);
            let asm = crate::exact::assume::Assumptions::new().with(r, crate::exact::assume::Props::POSITIVE);
            let u = subst_checked(&d, letter, &pow(Term::Sym(r.into()), Term::int(2))).ok().filter(|_| positive)?;
            let u = crate::exact::commands::expand(&crate::exact::assume::refine(&u, &asm));
            (u.is_zero() || zero_test::is_zero(&u, r) == zero_test::Verdict::Zero).then_some(())
        };
        if d.is_zero() || zero_test::is_zero(&d, letter) == zero_test::Verdict::Zero || opened().is_some() {
            same.push(range);
            continue;
        }
        // 範囲の中の数を入れて、両辺がはっきり違えば、そこでは偽
        let tries = match (range.point(), [&range.lo, &range.hi].map(|e| e.as_ref().map(|x| &x.0))) {
            (Some(v), _) => vec![v.clone()],
            (None, [lo, hi]) => cases::between(lo, hi).ok()?.to_vec(),
        };
        let found = tries.iter().find_map(|v| {
            let (a, b) = (subst_checked(f, letter, v).ok()?, subst_checked(&g, letter, v).ok()?);
            (a.is_number() && b.is_number() && super::apart(&sub(a.clone(), b.clone())).is_some()).then(|| shown(&super::number(v), [super::number(&a), super::number(&b)]))
        });
        match found {
            Some(text) => wrong.push((range, text)),
            None if others.is_empty() => return Some((told(whole, letter, params)?, false)),
            None => return Some((String::new(), false)),
        }
    }
    if same.is_empty() {
        return match wrong.first() {
            Some((_, text)) if others.is_empty() => Some((format!("成り立たない（偽）。{text}"), true)),
            Some(_) => None,
            None if others.is_empty() => Some((told(whole, letter, params)?, false)),
            None => None,
        };
    }
    let place: Vec<String> = same.iter().map(|r| r.condition(letter)).collect();
    let rest: Vec<String> = list
        .iter()
        .filter(|r| matches!(r.state, Some(State::Infinite(_) | State::Oscillates | State::Cancels)))
        .map(|r| format!("{} では、積分・和・極限が{}", r.condition(letter), r.state.as_ref().map_or_else(String::new, |s| match s { _ if !others.is_empty() => "決まらない".to_string(), State::Infinite(true) => " +∞".into(), State::Infinite(false) => " −∞".into(), _ => "決まらない".to_string() })))
        .collect();
    let place = place.iter().filter(|p| !p.is_empty()).cloned().collect::<Vec<_>>().join("、");
    let rest: Vec<String> = wrong.iter().map(|(r, t)| format!("{} では成り立たない（{t}）", r.condition(letter))).chain(rest).collect();
    let head = if place.is_empty() { format!("成り立つ（真）。どの実数 {letter} でも") } else { format!("{place} のとき成り立つ（真）") };
    Some((std::iter::once(head).chain((!rest.is_empty()).then(|| rest.join("、"))).collect::<Vec<_>>().join("。"), true))
}

/// 積分・級数・極限を比べる、座標の無い行か（真偽は種類の文が言うので、厳密値の欄で「存在しません」と言わない）
pub(crate) fn compares(source: &str, params: &Params) -> bool {
    if !HEADS.iter().any(|h| source.contains(h)) {
        return false;
    }
    let Ok(chains) = crate::parser::parse_system_with(source, &crate::expand::names()) else { return false };
    matches!(chains.as_slice(), [c] if !c.rels.is_empty() && c.exprs.iter().any(eval::endless) && !c.exprs.iter().flat_map(free).any(|n| coordinate(&n, params)))
}

/// 厳密値の道が値を見つけられなかった式の、状態（数の値か、値の無い理由の文）。積分・級数・極限の式でなければ None
pub(crate) fn exact(source: &str, params: &Params) -> Option<Result<crate::exact::term::Term, String>> {
    if !HEADS.iter().any(|h| source.contains(h)) {
        return None;
    }
    let e = crate::parser::parse_with(source, &crate::expand::names()).ok()?;
    if !eval::endless(&e) || free(&e).iter().any(|n| !params.contains_key(n) && !crate::expand::is_defined(n)) {
        return None;
    }
    let (s, notes) = eval::of_expr(&e, params, eval::WORK);
    match s.ok()? {
        State::Value(t) => t.is_number().then_some(Ok(t)),
        State::Finite => None,
        s => Some(Err(std::iter::once(s.reason()).chain(notes).collect::<Vec<_>>().join("。"))),
    }
}

/// 記法 1 つの式の、文字 `letter` の条件つきの答えの文。場合が分かれなければ None
fn told(e: &Expr, letter: &str, params: &Params) -> Option<String> {
    if !matches!(e, Expr::Binder { .. }) || !eval::endless(e) || !e.uses_var(letter) {
        return None;
    }
    let others: Vec<String> = params.iter().filter(|(n, _)| *n != letter && e.uses_var(n)).map(|(n, v)| format!("{n}={v}")).collect();
    let key = format!("{letter}\u{1}{e:?}\u{1}{}", others.join(","));
    if let Some(t) = CASES.with(|c| c.borrow().iter().find(|(k, _)| *k == key).map(|(_, t)| t.clone())) {
        return t;
    }
    let found = of_letter(e, letter, params).filter(|l| l.len() > 1 || matches!(l.as_slice(), [r] if r.lo.is_some() || matches!(r.state, Some(State::Infinite(_) | State::Oscillates)))).map(|l| cases::text(&l, letter));
    CASES.with(|c| {
        let mut c = c.borrow_mut();
        if c.len() >= KEPT {
            c.remove(0);
        }
        c.push((key, found.clone()));
    });
    found
}

/// 条件つきの答えに使ってよい仕事の量
const CASES_WORK: u64 = 500_000;

/// 文字 `letter` の条件つきの答え
pub(crate) fn of_letter(e: &Expr, letter: &str, params: &Params) -> Option<Vec<cases::Range>> {
    let defs = crate::expand::current_defs();
    crate::exact::with_work_limit(CASES_WORK, || {
        let mut r = eval::Reader::new(&defs, params);
        let l = cases::of_binder(&mut r, e, letter).ok().or_else(|| cases::transform(&mut r, e, letter))?;
        (!crate::exact::exhausted()).then_some(l)
    })
    .0
}

/// 状態で決まれば、種類の文と注と、値の無い（±∞・振動・$\infty-\infty$）辺があるか
fn decide(chain: &crate::parser::Chain, params: &Params, used: &[String], work: u64) -> Option<(String, Vec<String>, bool)> {
    let mut states = Vec::new();
    let mut notes: Vec<String> = Vec::new();
    for e in &chain.exprs {
        let (s, n) = eval::of_expr(e, params, work);
        states.push(match s {
            Ok(s) => s,
            Err(_) => return None,
        });
        n.into_iter().for_each(|n| if !notes.contains(&n) { notes.push(n) });
    }
    let when = crate::claim::when_text(used, params);
    // ∞ と書いた辺は数えない
    let valueless = states.iter().zip(&chain.exprs).any(|(s, e)| eval::endless(e) && !matches!(s, State::Value(_) | State::Finite));
    if let ([], [s]) = (chain.rels.as_slice(), states.as_slice()) {
        // 値だけの行の数は、今までの道の値を使う
        return (!matches!(s, State::Value(_) | State::Finite)).then(|| (format!("値: {}{when}", if let State::Infinite(up) = s { if *up { "+∞ に発散" } else { "−∞ に発散" }.to_string() } else { s.told() }), notes, valueless));
    }
    let total = chain.rels.len();
    for (k, rel) in chain.rels.iter().enumerate() {
        let (l, r) = (&states[k], &states[k + 1]);
        if holds(rel, l, r)? {
            continue;
        }
        let place = if total == 1 { String::new() } else { format!(": {} つ目の関係が成り立ちません", k + 1) };
        // 近い値（$\sum\frac1{n^2}=1.644934066$）は、違いの見える桁まで
        let size = |s: &State| match s {
            State::Value(t) if t.is_number() => super::ball::value(t, 64).ok().filter(|b| b.is_real()).map(|b| b.to_f64().0),
            _ => None,
        };
        let values = size(l).zip(size(r)).and_then(|(a, b)| crate::claim::close_pair(a, b)).unwrap_or_else(|| format!("左 {}、右 {}", l.told(), r.told()));
        return Some((format!("成り立たない（偽）{place}（{values}）{when}"), notes, valueless));
    }
    // どちらも ±∞ で等しい行は、そう言う（数どうしの等号と分ける）
    let both = match states.as_slice() {
        [State::Infinite(up), State::Infinite(_)] if chain.rels == [Rel::Eq] => format!("（どちらも {}）", if *up { "+∞" } else { "−∞" }),
        _ => String::new(),
    };
    Some((format!("成り立つ（真）{both}{when}"), Vec::new(), valueless))
}

/// 関係が成り立つか（決まらなければ None）
fn holds(rel: &Rel, l: &State, r: &State) -> Option<bool> {
    use State::*;
    if *rel == Rel::Eq {
        return super::same(l, r);
    }
    if !l.ordered() || !r.ordered() {
        return Some(false);
    }
    let order = match (l, r) {
        (Infinite(a), Infinite(b)) => a.cmp(b),
        (Infinite(a), _) => if *a { std::cmp::Ordering::Greater } else { std::cmp::Ordering::Less },
        (_, Infinite(b)) => if *b { std::cmp::Ordering::Less } else { std::cmp::Ordering::Greater },
        (Value(a), Value(b)) => match super::same_value(a, b) {
            Some(true) => std::cmp::Ordering::Equal,
            _ => if super::apart(&crate::exact::term::sub(a.clone(), b.clone()))? { std::cmp::Ordering::Greater } else { std::cmp::Ordering::Less },
        },
        _ => return None,
    };
    Some(match rel {
        Rel::Lt => order.is_lt(),
        Rel::Le => order.is_le(),
        Rel::Gt => order.is_gt(),
        Rel::Ge => order.is_ge(),
        Rel::Eq => order.is_eq(),
    })
}
