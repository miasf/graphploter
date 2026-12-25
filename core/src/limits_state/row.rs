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
const HEADS: [&str; 7] = ["@int(", "@pvint(", "@fpint(", "@lebint(", "@sum(", "@lim(", "@seqlim("];

/// 覚えておく条件つきの答えの数
const KEPT: usize = 24;

thread_local! {
    /// 条件つきの答え（式とほかのスライダーの値 → 文）。スライダーを動かすたびに求め直さない
    static CASES: RefCell<Vec<(String, Option<String>)>> = const { RefCell::new(Vec::new()) };
}

/// 式の中で束縛されていない名前
fn free(e: &Expr) -> Vec<String> {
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
        if let Expr::Op { op, args } = x {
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
fn open(old: &Result<Plot, String>) -> bool {
    match old {
        Err(e) => UNSETTLED.iter().any(|w| e.contains(w)),
        Ok(Plot::Limit { .. }) => false,
        Ok(_) => crate::expand::kind_label().is_some_and(|k| k.contains("決められません")),
    }
}

/// 今までの道の結果 `old` を受けて、決まらなかった行に値の状態の答えを付ける
pub(crate) fn settle(source: &str, params: &Params, old: Result<Plot, String>) -> Result<Plot, String> {
    if !HEADS.iter().any(|h| source.contains(h)) {
        return old;
    }
    let Ok(chains) = crate::parser::parse_system_with(source, &crate::expand::names()) else { return old };
    let [chain] = chains.as_slice() else { return old };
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
    if let [letter] = letters.as_slice() {
        return match (old, chain.rels.is_empty()) {
            (Err(e), true) if e.contains("ここでは使えません") => Err(match told(&chain.exprs[0], letter, params) {
                Some(t) => format!("{e}。{t}"),
                None => e,
            }),
            (old, false) if open(&old) || matches!(&old, Err(e) if e.contains("ここでは使えません")) => match (conditioned(chain, letter, params), old) {
                (Some((kind, true)), _) => {
                    crate::value::remember(Vec::new());
                    crate::expand::clear_notes();
                    crate::expand::set_kind(kind);
                    crate::expand::note_params(&used);
                    Ok(Plot::Multi(Vec::new()))
                }
                (Some((why, false)), Err(e)) => Err(format!("{e}。{why}")),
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
    if out.is_ok() {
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

/// 決めていない文字 `letter` の入った等式 $\int_0^\infty e^{-st}\cos t\,dt=\frac s{s^2+1}$ が、どの範囲で成り立つか。答えの文と、決まったか
/// （決まらなければ、分かった所までの文を添える）。片側が積分・級数・極限 1 つで、もう片側が文字の式のときだけ
fn conditioned(chain: &crate::parser::Chain, letter: &str, params: &Params) -> Option<(String, bool)> {
    use crate::exact::{diff::subst_checked, term::{pow, sub, Term}, zero_test};
    let ([l, r], [Rel::Eq]) = (chain.exprs.as_slice(), chain.rels.as_slice()) else { return None };
    let limit = |e: &Expr| matches!(e, Expr::Binder { .. }) && eval::endless(e);
    let (whole, other, swapped) = match (limit(l), limit(r)) {
        (true, false) if !eval::endless(r) => (l, r, false),
        (false, true) if !eval::endless(l) => (r, l, true),
        _ => return None,
    };
    let list = of_letter(whole, letter, params)?;
    let defs = crate::expand::current_defs();
    let mut c = crate::exact::convert::Converter::new(&defs, params);
    let g = c.with_letters(&[letter.to_string()], &[], other).ok()?;
    let shown = |s: &str, v: [String; 2]| {
        let [a, b] = if swapped { let [a, b] = v; [b, a] } else { v };
        format!("反例: {letter} = {s}（左 {a}、右 {b}）")
    };
    let known: Vec<&cases::Range> = list.iter().filter(|r| matches!(r.state, Some(State::Value(_)))).collect();
    let mut same = !known.is_empty();
    for range in &known {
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
            continue;
        }
        same = false;
        // 範囲の中の数を入れて、両辺がはっきり違えば偽
        let ends = [&range.lo, &range.hi].map(|e| e.as_ref().map(|x| &x.0));
        for v in cases::between(ends[0], ends[1]).ok()? {
            let (Ok(a), Ok(b)) = (subst_checked(f, letter, &v), subst_checked(&g, letter, &v)) else { continue };
            if a.is_number() && b.is_number() && super::apart(&sub(a.clone(), b.clone())).is_some() {
                let place: &Term = &v;
                return Some((format!("成り立たない（偽）。{}", shown(&super::number(place), [super::number(&a), super::number(&b)])), true));
            }
        }
    }
    if !same {
        return Some((told(whole, letter, params)?, false));
    }
    let place: Vec<String> = known.iter().map(|r| r.condition(letter)).collect();
    let rest: Vec<String> = list
        .iter()
        .filter(|r| matches!(r.state, Some(State::Infinite(_) | State::Oscillates | State::Cancels)))
        .map(|r| format!("{} では、積分・和・極限が{}", r.condition(letter), r.state.as_ref().map_or_else(String::new, |s| match s { State::Infinite(true) => " +∞".into(), State::Infinite(false) => " −∞".into(), _ => "決まらない".to_string() })))
        .collect();
    let place = place.iter().filter(|p| !p.is_empty()).cloned().collect::<Vec<_>>().join("、");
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
        return Some((format!("成り立たない（偽）{place}（左 {}、右 {}）{when}", l.told(), r.told()), notes, valueless));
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
