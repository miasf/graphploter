//! 決めていない文字を文字のまま残した値と、場合分けの関数の、点の外からの極限。
//!
//! | 行 | 答え |
//! |---|---|
//! | $\lim_{h\to0}\frac{\sin(a+h)-\sin a}h$（$a$ は決めていない） | 式のまま $\cos a$ |
//! | $\frac{\partial}{\partial x_1}(x_1x_2+\sin x_1)$ | $x_2+\cos x_1$ |
//! | $\begin{pmatrix}a&1\\0&a\end{pmatrix}^3$・$\exp\begin{pmatrix}a&1\\0&a\end{pmatrix}$ | 成分の式の行列 |
//! | $\lim_{t\to0}\frac{f(ta,tb)-f(0,0)}t$（$f$ は原点だけ別に決めた場合分け） | 点の外の枝の式で計算した $a,b$ の式 |
//! | $\lim_{(x,y)\to(0,0)}f(x,y)=0$・$D_{(1,1)}f(0,0)=0$（同じ $f$） | 極限の間、点そのものは通らないので、点の外の枝の式で |
//!
//! 場合分けの条件は、等号・不等号 $=$・$\ne$ だけのとき: 両辺の差が $t$ の式として恒等的に 0 でなければ、$t\to0$ の途中（$t\ne0$）では 0 でない。
//! 文字 $a,b$ が 0 のときは差が消えて枝が変わるので、文字を 0 にした全部の組も別に計算して確かめる

use std::cell::{Cell, RefCell};
use std::collections::BTreeSet;

use super::calc::Calc;
use super::{answer, function, point, taken, with_definitions, Answer};
use crate::exact::convert::Converter;
use crate::exact::latex::{to_engine, to_latex, Style};
use crate::exact::term::Term;
use crate::exact::vanish;
use crate::generic::Scan;
use crate::parser::{BinOp, Expr, Formula, Rel, Tok};
use crate::textbook::hypercomplex::{letters_text, same, sides, tidy};
use crate::textbook::{Read, Sheet};

/// 決めていなければ、座標・媒介変数・番号として使う文字（ほかの段に任せる）
const PLACES: [&str; 14] = ["x", "y", "z", "w", "t", "u", "v", "s", "r", "n", "i", "theta", "phi", "rho"];

/// 番号つきの文字 $x_2$ か
fn numbered(v: &str) -> bool {
    crate::expand::split_subscript(v).is_some_and(|(h, _)| h != "w")
}

/// 決めていない、数と読む文字。関数の呼び出し・大文字の名前があれば None
fn undecided(s: &Scan, sheet: &Sheet) -> Option<Vec<String>> {
    let bound = s.bound(&|_| false);
    let mut out: Vec<String> = Vec::new();
    // 等式・不等式は、決めていない関数の公式の段（any_function.rs）が先に読んだ残り
    let claim = s.outside(|t| matches!(t, Tok::Rel(_)));
    for k in 0..s.len_tokens() {
        let Some(Tok::Var(v)) = s.tok(k) else { continue };
        if sheet.params.contains_key(v) || bound.contains(v) || taken(sheet, v) || function(sheet, v).is_some() || out.contains(v) {
            continue;
        }
        let small = v.chars().next().is_some_and(char::is_lowercase);
        let one = crate::expand::split_subscript(v).map_or(v.as_str(), |p| p.0).chars().count() == 1 || crate::expand::screen_name(v) != *v;
        // f(x)・f^{-1}(x) の f は、決めていなくても関数（derivatives/unknown.rs）
        let function = !claim && matches!(v.as_str(), "f" | "g" | "h" | "phi" | "psi") && (s.tok(k + 1) == Some(&Tok::LParen) || s.tok(k + 1) == Some(&Tok::Caret) && s.close(k + 2).is_some_and(|e| s.chars(s.start(k + 2), s.end(e)).replace(' ', "") == "(-1)" && s.tok(e + 1) == Some(&Tok::LParen)));
        if function || !small || !one || matches!(s.tok(k + 1), Some(Tok::Prime | Tok::Sub | Tok::LBracket)) || v == "vec_e" || v == "delta" {
            return None;
        }
        out.push(v.clone());
    }
    Some(out)
}

/// 条件が、$=$・$\ne$ だけか
fn equalities(f: &Formula) -> bool {
    match f {
        Formula::True | Formula::False | Formula::Ne(..) => true,
        Formula::Chain(c) => c.rels.iter().all(|r| *r == Rel::Eq),
        Formula::Not(f) => equalities(f),
        Formula::And(v) | Formula::Or(v) => v.iter().all(equalities),
        _ => false,
    }
}

/// 場合分けの枝を、差が 0 かどうか（`gone`）だけで選んだ式。=・≠ のほかの条件があれば None
fn branch(e: &Expr, gone: &dyn Fn(&Expr) -> Option<bool>) -> Option<Expr> {
    let failed = Cell::new(false);
    let out = e.rewrite(&|e| {
        let Expr::Op { op, args } = e else { return None };
        if op != "cases" {
            return None;
        }
        let new = args.iter().find_map(|case| {
            let Expr::Op { args, .. } = case else { return Some(None) };
            let all: Option<Vec<bool>> = args[1..].iter().map(|c| match c {
                Expr::Cond(f) if equalities(f) => point::holds(f, &|d| gone(d).map(|z| i32::from(!z))),
                _ => None,
            }).collect();
            match all {
                None => Some(None),
                Some(v) if v.iter().all(|h| *h) => Some(branch(&args[0], gone)),
                Some(_) => None,
            }
        }).flatten();
        failed.set(failed.get() || new.is_none());
        Some(new.unwrap_or(Expr::Num(0.0)))
    });
    (!failed.get()).then_some(out)
}

/// 文の中の、場合分けの関数の呼び出しを本体に開いた式。場合分けが無ければ None
fn opened(text: &str, sheet: &Sheet) -> Option<Expr> {
    let e = point::conditions(&crate::parser::parse_with(text, &crate::expand::names()).ok()?);
    let e = e.rewrite(&|e| match e {
        Expr::Apply { name, primes: 0, args } => point::opened(sheet, name, args, 0),
        _ => None,
    });
    let found = Cell::new(false);
    e.rewrite(&|e| {
        found.set(found.get() || matches!(e, Expr::Op { op, .. } if op == "cases"));
        None
    });
    found.get().then_some(e)
}

/// 文字 `free` を残して計算した値
fn valued(text: &str, free: &[String], sheet: &Sheet) -> Option<Term> {
    settled(&crate::parser::parse_with(text, &crate::expand::names()).ok()?, free, sheet)
}

/// [`valued`] の、読んだ式から
pub(super) fn settled(e: &Expr, free: &[String], sheet: &Sheet) -> Option<Term> {
    let defs = crate::expand::current_defs();
    crate::exact::with_work_limit(crate::exact::DEFAULT_WORK, || Converter::new(&defs, sheet.params).with_letters(free, &[], e).ok()).0.filter(|t| !t.has_division_by_zero())
}

/// $\lim_{v\to a}$ の中身（場合分けの関数の入った式）の極限。`put` は、0 にする文字
fn approached(var: &str, args: &[String], body: &str, free: &[String], put: &[String], sheet: &Sheet) -> Option<Term> {
    let calc = Calc::new(sheet.params, BTreeSet::new());
    let to = crate::parser::parse_with(args.first()?, &crate::expand::names()).ok()?;
    to.infinity_sign().is_none().then_some(())?;
    // 動く文字は 点 + var にして、差が恒等的に 0 か
    let e = opened(body, sheet)?;
    let e = e.substitute(&|v| if put.iter().any(|p| p == v) { Some(Expr::Num(0.0)) } else if v == var { Some(Expr::Bin(BinOp::Add, Box::new(to.clone()), Box::new(Expr::Var(var.into())))) } else { None });
    let whole = Cell::new(true);
    let value = |d: &Expr| calc.term(d, &[]).ok().and_then(|t| vanish::at_sliders(&t, sheet.params)).map(|t| tidy(calc.simple(&t)));
    let e = branch(&e, &|d| {
        let t = value(d)?;
        let gone = t.is_zero() || calc.zero(&t);
        // 0 でないと言えるのは、文字の多項式で、t のいちばん低い次数の係数が、どれかの文字が 0 のときのほか 0 にならないとき
        whole.set(whole.get() && (gone || polynomial(&t) && generic(&t, var)));
        Some(gone)
    })?;
    whole.get().then_some(())?;
    let t = calc.simple(&calc.term(&e, &[]).ok()?);
    let side = args.get(1).map(|s| format!(",{s}")).unwrap_or_default();
    let left: Vec<String> = free.iter().filter(|f| !put.contains(f)).cloned().collect();
    valued(&format!("@lim({},0{side}) ({})", crate::views::written(var), to_engine(&t)), &left, sheet)
}

/// 多項式 `t` の、`var` のいちばん低い次数の係数が、単項式か、正の係数の偶数乗の積の和か
fn generic(t: &Term, var: &str) -> bool {
    let items = if let Term::Add(v) = t { v.clone() } else { vec![t.clone()] };
    // 項ごとの（var の次数・係数の符号・ほかの文字が全部偶数乗か）
    let read = |i: &Term| {
        let (c, rest) = crate::exact::term::split_coeff(i);
        let factors = if let Term::Mul(v) = rest { v } else { vec![rest] };
        let (mut order, mut even) = (0i64, true);
        for f in &factors {
            let (v, k) = match f {
                Term::Sym(v) => (v.clone(), 1),
                Term::Pow(b, e) => match (&**b, e.as_rat().and_then(crate::exact::num::as_int).and_then(|k| i64::try_from(&k).ok())) {
                    (Term::Sym(v), Some(k)) => (v.clone(), k),
                    _ => return None,
                },
                Term::Num(_) => continue,
                _ => return None,
            };
            if v == var { order += k } else { even &= k % 2 == 0 }
        }
        Some((order, c > crate::exact::num::Rat::ZERO, even))
    };
    let Some(all) = items.iter().map(read).collect::<Option<Vec<_>>>() else { return false };
    let low = all.iter().map(|a| a.0).min().unwrap_or(0);
    let first: Vec<_> = all.into_iter().filter(|a| a.0 == low).collect();
    first.len() == 1 || first.iter().all(|a| a.1 && a.2)
}

fn polynomial(t: &Term) -> bool {
    match t {
        Term::Num(_) | Term::Sym(_) => true,
        Term::Add(v) | Term::Mul(v) => v.iter().all(polynomial),
        Term::Pow(b, e) => polynomial(b) && e.as_rat().and_then(crate::exact::num::as_int).is_some_and(|k| k >= crate::exact::num::Int::ZERO),
        _ => false,
    }
}

/// 点 $p$ の近くの、$p$ 以外の点で必ず 0 でない式か: $x-p_1$ 1 つでは足りないので、正の係数の偶数乗の和（全部の文字が出てくる）だけ
fn apart(t: &Term, letters: &[String]) -> bool {
    let items = if let Term::Add(v) = t { v.clone() } else { return false };
    let mut seen = BTreeSet::new();
    let fine = items.iter().all(|i| {
        let (c, rest) = crate::exact::term::split_coeff(i);
        let Term::Pow(b, e) = &rest else { return false };
        let Term::Sym(v) = &**b else { return false };
        seen.insert(v.clone());
        let even = e.as_rat().and_then(crate::exact::num::as_int).and_then(|k| i64::try_from(&k).ok()).is_some_and(|k| k > 0 && k % 2 == 0);
        letters.contains(v) && even && c > crate::exact::num::Rat::ZERO
    });
    fine && letters.iter().all(|l| seen.contains(l))
}

/// 近づく点の外での、条件の真偽（文字は 点からのずれ）
fn outside(f: &Formula, letters: &[String], of: &dyn Fn(&Expr) -> Option<Term>) -> Option<bool> {
    // 1 つの文字だけの $x\ne0$ の文字
    let single = |f: &Formula, equal: bool| -> Option<String> {
        let d = match f {
            Formula::Ne(a, b) if !equal => less(a, b),
            Formula::Chain(c) if equal && c.rels == [Rel::Eq] => less(&c.exprs[0], &c.exprs[1]),
            _ => return None,
        };
        match crate::exact::term::split_coeff(&of(&d)?).1 {
            Term::Sym(v) if letters.contains(&v) => Some(v),
            _ => None,
        }
    };
    let every = |v: &[Formula], equal: bool| v.iter().map(|f| single(f, equal)).collect::<Option<BTreeSet<String>>>().is_some_and(|s| letters.iter().all(|l| s.contains(l)));
    match f {
        Formula::Or(v) if every(v, false) => Some(true),
        Formula::And(v) if every(v, true) => Some(false),
        Formula::Ne(a, b) => apart(&of(&less(a, b))?, letters).then_some(true),
        Formula::Chain(c) if c.rels == [Rel::Eq] => apart(&of(&less(&c.exprs[0], &c.exprs[1]))?, letters).then_some(false),
        Formula::Not(f) => outside(f, letters, of).map(|b| !b),
        _ => None,
    }
}

fn less(a: &Expr, b: &Expr) -> Expr {
    Expr::Bin(BinOp::Sub, Box::new(a.clone()), Box::new(b.clone()))
}

/// 多変数の極限の中身を、近づく点の外の枝の式に。`@mlim(…)` の文を返す
fn surrounded(letters: &[String], at: &[String], body: &str, sheet: &Sheet) -> Option<String> {
    let calc = Calc::new(sheet.params, BTreeSet::new());
    let e = opened(body, sheet)?;
    let names = crate::expand::names();
    let to: Vec<Expr> = at.iter().map(|a| crate::parser::parse_with(a, &names).ok()).collect::<Option<_>>()?;
    let e = e.substitute(&|v| letters.iter().position(|l| l == v).map(|k| Expr::Bin(BinOp::Add, Box::new(to[k].clone()), Box::new(Expr::Var(v.into())))));
    let of = |d: &Expr| calc.term(d, &[]).ok().map(|t| tidy(calc.simple(&t)));
    let failed = Cell::new(false);
    let e = e.rewrite(&|e| {
        let Expr::Op { op, args } = e else { return None };
        // 点での値 f(0,0) は、条件が文字を含まない
        if op != "cases" {
            return None;
        }
        let mut new = None;
        for case in args {
            let Expr::Op { args, .. } = case else { break };
            let all: Option<Vec<bool>> = args[1..].iter().map(|c| match c {
                Expr::Cond(f) if equalities(f) => outside(f, letters, &of).or_else(|| point::holds(f, &|d| {
                    let t = of(d)?;
                    if t.is_zero() || calc.zero(&t) { Some(0) } else { t.is_number().then_some(1) }
                })),
                _ => None,
            }).collect();
            match all {
                None => break,
                Some(v) if v.iter().all(|h| *h) => {
                    new = Some(args[0].clone());
                    break;
                }
                Some(_) => {}
            }
        }
        failed.set(failed.get() || new.is_none());
        Some(new.unwrap_or(Expr::Num(0.0)))
    });
    if failed.get() {
        return None;
    }
    let t = calc.simple(&calc.term(&e, &[]).ok()?);
    (!t.has_division_by_zero()).then(|| {
        let l: Vec<String> = letters.iter().map(|l| crate::views::written(l)).collect();
        format!("@mlim(({}),({})) ({})", l.join(","), vec!["0"; l.len()].join(","), to_engine(&t))
    })
}

/// 括弧の中の、カンマで分けた文
fn listed(t: &str) -> Vec<String> {
    let t = t.trim();
    let s = Scan::new(t);
    match s {
        Some(s) if s.tok(0) == Some(&Tok::LParen) && s.close(0) == Some(s.len_tokens() - 1) => s.arguments(0, s.len_tokens() - 1),
        _ => vec![t.to_string()],
    }
}

/// 極限の中身の終わり（括弧 1 組か、呼び出し 1 つ）
fn body_end(s: &Scan, k: usize) -> Option<usize> {
    match s.tok(k)? {
        Tok::LParen => s.close(k),
        Tok::Var(_) if s.tok(k + 1) == Some(&Tok::LParen) => s.close(k + 1),
        _ => None,
    }.filter(|e| matches!(s.tok(e + 1), None | Some(Tok::Rel(_) | Tok::Plus | Tok::Minus | Tok::RParen | Tok::Comma | Tok::Sym('≠'))))
}

/// 等式の行の $D_vf(p)$ の、場合分けの $f$ での厳密な値（定義の極限）・終わりの字句・注（長さ 1 なら None）
fn directional(s: &Scan, k: usize, sheet: &Sheet) -> Option<(Term, usize, Option<String>)> {
    matches!(s.tok(k), Some(Tok::Op(o)) if o == "at").then_some(())?;
    let to = s.close(k + 1)?;
    let args = s.arguments(k + 1, to);
    let inner = Scan::new(args.first()?)?;
    let Tok::Op(o) = inner.tok(0)? else { return None };
    let unit = match o.as_str() { "dirv" => false, "ddir" => true, _ => return None };
    let end = inner.close(1)?;
    let v = listed(&inner.chars(inner.end(1), inner.start(end)));
    let Tok::Var(f) = inner.tok(end + 1)? else { return None };
    (inner.len_tokens() == end + 2).then_some(())?;
    let n = function(sheet, f)?.0.len();
    let at: Vec<String> = args[1..].chunks(2).filter_map(|p| p.get(1).cloned()).collect();
    (v.len() == n && at.len() == n).then_some(())?;
    let h = super::letter(sheet, &[&at.join(","), &v.join(",")]);
    let moved: Vec<String> = at.iter().zip(&v).map(|(a, c)| format!("({a})+{h}*({c})")).collect();
    // 長さ 1 の向きは、どちらの読みでも同じ
    let square = v.iter().map(|c| format!("({c})^(2)")).collect::<Vec<_>>().join("+");
    let long = super::number(&square, sheet);
    let one = long.as_ref().is_some_and(|t| t.is_one());
    let name = crate::views::written(f);
    let size = if unit { format!("*sqrt({square})") } else { String::new() };
    let body = format!("(({name}({})-{name}({}))/({h}{size}))", moved.join(","), at.join(","));
    let value = approached(&h, &["0".into()], &body, &[], &[], sheet)?;
    let size = |t: &Term| crate::exact::ball::eval(t, 80).ok().filter(|v| v.is_real()).map(|v| v.to_f64().0);
    let note = (!one).then(|| crate::expand::along(unit, long.as_ref().and_then(size), size(&value)));
    Some((value, to, note))
}

pub(super) fn read(line: &str, sheet: &Sheet, notes: &mut Vec<String>) -> Read {
    let line = line.trim();
    if !["@lim(", "@mlim(", "@diff(", "⟦", "@dirv(", "@ddir("].iter().any(|w| line.contains(w)) || line.contains(['⦃', '∈', '∀', '∃', '⇒', '⇔', '∧', '∨', '→', '↦', ';']) && !line.contains('⟦') {
        return Ok(None);
    }
    if super::definition(line, sheet).is_some() {
        return Ok(None);
    }
    let Some(s) = Scan::new(line) else { return Ok(None) };
    let split = s.names().iter().any(|n| function(sheet, n).is_some()) && sheet.lines.iter().any(|l| l.contains("@cases("));
    let equation = line.contains('=');
    if split {
        if let Some(t) = with_definitions(sheet, || replaced(&s, sheet, notes)) {
            super::remember(super::slope::names(line, sheet));
            return Ok(Some(t));
        }
    }
    let Some(free) = undecided(&s, sheet).filter(|f| !f.is_empty()) else { return Ok(None) };
    if line.contains("@mlim(") && super::strict::called(line, sheet) {
        return Ok(None);
    }
    if split {
        if let Some((kind, latex)) = with_definitions(sheet, || lettered(line, &free, sheet)) {
            notes.push(format!("{} は、決めていない実数の文字のまま計算しました", letters_text(&free)));
            super::remember(super::slope::names(line, sheet));
            // どの文字でも同じ数
            if kind.is_empty() {
                return Ok(Some(latex));
            }
            return Ok(Some(answer(Answer { kind, latex })));
        }
    }
    // 式だけの行
    let own = |v: &String| !PLACES.contains(&v.as_str());
    // 決めた関数を使わない、文字だけの式 ∂/∂a sin(ab)（決めた関数の ∂f/∂p は、ほかの段の図・答え）
    let plain = !equation && !line.contains("@falling(") && free.iter().all(own) && !s.names().iter().any(|n| function(sheet, n).is_some());
    let marked = if line.contains("@diff(") && !plain { free.iter().any(|v| numbered(v)) && free.iter().all(|v| numbered(v) || own(v)) } else { free.iter().all(own) };
    // 番号つきの文字の偏微分の等式 ∂/∂x_1(x_1x_2)=x_2
    if equation && marked && line.contains("@diff(") {
        let Some((parts, signs)) = sides(line).filter(|p| p.1.iter().all(|c| *c == '=')) else { return Ok(None) };
        let mut all: Vec<String> = free.clone();
        all.extend(s.names().into_iter().filter(|v| numbered(v) && !free.contains(v) && !sheet.params.contains_key(v) && !taken(sheet, v)));
        let Some(v) = with_definitions(sheet, || parts.iter().map(|p| valued(p, &all, sheet)).collect::<Option<Vec<Term>>>()) else { return Ok(None) };
        debug_assert_eq!(signs.len() + 1, v.len());
        let mut example = Vec::new();
        let found: Vec<Option<bool>> = v.windows(2).map(|p| same(&p[0], &p[1], &all, &mut example)).collect();
        let kind = if found.contains(&Some(false)) {
            format!("成り立たない（偽）。反例: {}", example.iter().map(|(n, v)| format!("{} = {v}", crate::expand::screen_name(n))).collect::<Vec<_>>().join("、"))
        } else if found.contains(&None) {
            "真か偽か、この方法では決められません".into()
        } else {
            format!("成り立つ（真）。両辺が決まるどの実数 {} でも", letters_text(&all))
        };
        super::remember(super::slope::names(line, sheet));
        return Ok(Some(answer(Answer { kind, latex: String::new() })));
    }
    if equation || !marked || line.contains(['[', '_']) && !free.iter().any(|v| numbered(v)) || line.contains("⟦") && line.contains(['×', '⊗']) {
        return Ok(None);
    }
    let Some(t) = with_definitions(sheet, || valued(line, &free, sheet)) else { return Ok(None) };
    let t = match t {
        Term::Matrix(m, n, v) => Term::Matrix(m, n, v.into_iter().map(neat).collect()),
        t => neat(t),
    };
    if t.is_number() || matches!(t, Term::Tuple(_)) {
        return Ok(None);
    }
    let mut latex = to_latex(&t, &Style { decimal: false, input: false });
    // x2 は x_{2} と書く（長い番号から）
    let all = s.names();
    let mut by_length: Vec<&String> = all.iter().filter(|v| numbered(v)).collect();
    by_length.sort_by_key(|v| std::cmp::Reverse(v.len()));
    by_length.iter().for_each(|v| latex = latex.replace(v.as_str(), &super::show::name_latex(v)));
    notes.push(format!("{} は、決めていない実数の文字のまま計算しました（値を入れるなら {} = 2 のような行を足してください）", letters_text(&free), crate::expand::screen_name(&free[0])));
    super::remember(super::slope::names(line, sheet));
    let kind = format!("式のまま計算すると: {}", super::show::words(&latex).unwrap_or_else(|| "右下の式".into()));
    Ok(Some(answer(Answer { kind, latex })))
}

/// 展開した形のほうが短ければ、そちら
pub(super) fn neat(t: Term) -> Term {
    let (a, b) = (vanish::simple(&t, &crate::exact::assume::Assumptions::new()), tidy(t));
    if b.size() < a.size() { b } else { a }
}

/// 文字を残さずに読める所（多変数の極限・点での方向微分）を、場合分けの無い式に
fn replaced(s: &Scan, sheet: &Sheet, notes: &mut Vec<String>) -> Option<String> {
    let (mut out, mut from, mut k) = (String::new(), 0, 0);
    while k < s.len_tokens() {
        let hit = match s.tok(k) {
            Some(Tok::Op(o)) if o == "mlim" => (|| {
                let end = s.close(k + 1)?;
                let args = s.arguments(k + 1, end);
                let [l, a] = args.as_slice() else { return None };
                let (l, a) = (listed(l), listed(a));
                (l.len() == a.len()).then_some(())?;
                let to = body_end(s, end + 1)?;
                let l: Vec<String> = l.iter().map(|v| crate::views::unwritten(v)).collect();
                Some((surrounded(&l, &a, &s.chars(s.start(end + 1), s.end(to)), sheet)?, to))
            })(),
            Some(Tok::Op(o)) if o == "at" => directional(s, k, sheet).filter(|d| d.0.is_number()).map(|(t, to, note)| {
                notes.extend(note.filter(|n| !notes.contains(n)));
                (format!("({})", to_engine(&t)), to)
            }),
            _ => None,
        };
        let Some((text, to)) = hit else {
            k += 1;
            continue;
        };
        out.push_str(&s.chars(from, s.start(k)));
        out.push_str(&text);
        from = s.end(to);
        k = to + 1;
    }
    (from > 0).then(|| out + &s.chars(from, s.len()))
}

/// 決めていない文字と、場合分けの関数の極限のある行の、種類の文と LaTeX
fn lettered(line: &str, free: &[String], sheet: &Sheet) -> Option<(String, String)> {
    (free.len() <= 3).then_some(())?;
    let (parts, signs) = if line.contains('=') { sides(line)? } else { (vec![line.to_string()], Vec::new()) };
    signs.iter().all(|c| *c == '=').then_some(())?;
    let one = |text: &str, put: &[String]| -> Option<Term> {
        let s = Scan::new(text)?;
        let whole = matches!(s.tok(0), Some(Tok::Op(o)) if o == "lim").then(|| s.close(1)).flatten().filter(|e| body_end(&s, e + 1) == Some(s.len_tokens() - 1));
        if let Some(e) = whole {
            let args = s.arguments(1, e);
            return approached(&crate::views::unwritten(&args[0]), &args[1..], &s.from(e + 1), free, put, sheet).map(neat);
        }
        // 極限でない辺
        let left: Vec<String> = free.iter().filter(|f| !put.contains(f)).cloned().collect();
        let e = crate::parser::parse_with(text, &crate::expand::names()).ok()?.substitute(&|v| put.iter().any(|p| p == v).then_some(Expr::Num(0.0)));
        let defs = crate::expand::current_defs();
        crate::exact::with_work_limit(crate::exact::DEFAULT_WORK, || Converter::new(&defs, sheet.params).with_letters(&left, &[], &e).ok()).0
    };
    let values = parts.iter().map(|p| one(p, &[]).filter(|t| !t.has_division_by_zero())).collect::<Option<Vec<Term>>>()?;
    // 文字を 0 にした組
    let subsets: Vec<Vec<String>> = (1..1usize << free.len()).map(|m| free.iter().enumerate().filter(|(k, _)| m >> k & 1 == 1).map(|p| p.1.clone()).collect()).collect();
    let shown = |t: &Term| {
        let latex = to_latex(t, &Style { decimal: false, input: false });
        (super::show::words(&latex).unwrap_or_else(|| "右下の式".into()), latex)
    };
    let zeros = |put: &[String]| put.iter().map(|p| format!("{} = 0", crate::expand::screen_name(p))).collect::<Vec<_>>().join("、");
    if signs.is_empty() {
        let mut apart = Vec::new();
        for put in &subsets {
            let now = one(&parts[0], put)?;
            let same_form = put.iter().try_fold(values[0].clone(), |t, p| crate::exact::diff::subst_checked(&t, p, &Term::zero()).ok()).filter(|t| !t.has_division_by_zero());
            if !same_form.is_some_and(|t| tidy(crate::exact::term::sub(t, now.clone())).is_zero()) {
                apart.push(format!("{} では {}", zeros(put), shown(&now).0));
            }
        }
        if apart.is_empty() && values[0].is_number() {
            return Some((String::new(), format!("({})", to_engine(&values[0]))));
        }
        let (words, latex) = shown(&values[0]);
        let also = if apart.is_empty() { String::new() } else { format!("（{}）", apart.join("、")) };
        return Some((format!("式のまま計算すると: {words}{also}"), latex));
    }
    let mut open = false;
    let example = RefCell::new(Vec::new());
    let mut check = |values: &[Term], left: &[String]| -> bool {
        values.windows(2).any(|p| match same(&p[0], &p[1], left, &mut example.borrow_mut()) {
            Some(true) => false,
            Some(false) => true,
            None => {
                open = true;
                false
            }
        })
    };
    let mut wrong = check(&values, free).then(|| (example.borrow().iter().map(|(n, v)| format!("{} = {v}", crate::expand::screen_name(n))).collect::<Vec<_>>().join("、"), values.clone()));
    for put in &subsets {
        if wrong.is_some() {
            break;
        }
        let left: Vec<String> = free.iter().filter(|f| !put.contains(f)).cloned().collect();
        let limit = |p: &String| p.contains("@lim(");
        // 決まらない辺（0 で割る形）のある組は、主張の外
        let now: Vec<Option<Term>> = parts.iter().map(|p| one(p, put)).collect();
        if now.iter().zip(&parts).any(|(t, p)| t.is_none() && limit(p)) {
            return None;
        }
        let Some(now) = now.into_iter().map(|t| t.filter(|t| !t.has_division_by_zero())).collect::<Option<Vec<Term>>>() else { continue };
        if check(&now, &left) {
            wrong = Some((zeros(put), now));
        }
    }
    let left = shown(&values[0]).0;
    Some((match wrong {
        Some((at, v)) => format!("成り立たない（偽）{}（左辺を計算すると {}、右辺は {}）", if at.is_empty() { String::new() } else { format!("。反例: {at}") }, shown(&v[0]).0, shown(&v[v.len() - 1]).0),
        None if open => "真か偽か、この方法では決められません".into(),
        None => format!("成り立つ（真）。両辺が決まるどの実数 {} でも（左辺を計算すると {left}）", letters_text(free)),
    }, String::new()))
}
