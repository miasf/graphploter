//! 「$f$ は $(0,0)$ で極小」の行と、極小・極大の定義の式のままの行。
//!
//! | 書き方 | 読み方 |
//! |---|---|
//! | `f は (0,0) で極小`・`(0,0) は f の極大点`・`f(x,y) は (x,y)=(1,2) で極値をとらない`・`x^2+y^4 は (0,0) で狭義の極小` | [`Said`] |
//! | $\exists\delta>0\ \forall x,y\ (x^2+y^2<\delta^2\Rightarrow f(x,y)\ge f(0,0))$ と、その否定 $\forall\delta>0\ \exists x,y\ (\dots\land f(x,y)<f(0,0))$ | [`near_point`] |
//!
//! 近さの条件は、中心からの差の 2 乗の和・$\sqrt{\ }$・$\lvert\mathbf h\rvert$・成分ごとの $\lvert x-a\rvert<\delta$ のどれでもよい（どれも、点のまわりのいくらでも小さい範囲）。
//! $\forall(x,y)\in B_\delta(a)$ と書いた球も同じ（$B$ を自分で決めていなければ、中心 $a$・半径 $\delta$ の球）。どの書き方も、同じ [`super::study`] で決める

use fieldnum::trees::CollectTree as _;
use super::{explain, study, Kind};
use crate::derivatives::{answer, function, with_definitions, Answer};
use crate::eval::Params;
use crate::exact::num::Rat;
use crate::exact::term::{self, Term};
use crate::functions::Func;
use crate::generic::Scan;
use crate::parser::{Chain, Expr, Formula, Rel, SetE, Tok};
use crate::textbook::{Read, Sheet};

#[derive(Debug, Clone, Copy, PartialEq)]
enum Said {
    Min,
    Max,
    StrictMin,
    StrictMax,
    Extremum,
    Saddle,
    Critical,
}

const WORDS: &[(&str, Said)] = &[
    ("狭義の極小", Said::StrictMin),
    ("狭義極小", Said::StrictMin),
    ("狭義の極大", Said::StrictMax),
    ("狭義極大", Said::StrictMax),
    ("極小", Said::Min),
    ("極大", Said::Max),
    ("極値", Said::Extremum),
    ("鞍点", Said::Saddle),
    ("停留点", Said::Critical),
];
const YES: &[&str] = &["", "点", "値", "である", "です", "になる", "となる", "をとる", "をもつ", "値をとる", "値をもつ", "点である", "点です", "点をもつ"];
const NO: &[&str] = &["でない", "ではない", "にならない", "とならない", "をとらない", "をもたない", "値をとらない", "値をもたない", "点でない", "点ではない"];

const TRUE: &str = "成り立つ（真）。";
const FALSE: &str = "成り立たない（偽）。";
const OPEN: &str = "真か偽か決められません。";

/// 言葉の文: 関数の文・点の文・言葉・否定か
fn said(line: &str) -> Option<(String, String, Said, bool)> {
    if !["極小", "極大", "極値", "鞍点", "停留点"].iter().any(|w| line.contains(w)) {
        return None;
    }
    let (left, right) = line.split_once('は')?;
    let right = right.trim().trim_end_matches('。');
    let (middle, word) = right.rsplit_once(if right.contains(" で") || right.contains(")で") || !right.contains('の') || right.starts_with(|c: char| c == '(') { 'で' } else { 'の' })?;
    // 「〜でない」の「で」で切れたら、その前の「で」で切る
    let (middle, word) = if WORDS.iter().any(|w| word.trim().starts_with(w.0)) {
        (middle, word.trim().to_string())
    } else {
        let (m, w) = middle.rsplit_once(['で', 'の'])?;
        (m, format!("{}で{}", w.trim(), word.trim()))
    };
    // 「狭義の極小」の「の」で切れた
    let (middle, word) = match middle.trim_end().strip_suffix("狭義") {
        Some(m) => (m.trim_end().strip_suffix(['で', 'の'])?, format!("狭義の{word}")),
        None => (middle, word),
    };
    let word: String = word.chars().filter(|c| !c.is_whitespace()).collect();
    let (rest, what) = WORDS.iter().find_map(|(w, s)| Some((word.strip_prefix(w)?.to_string(), *s)))?;
    let no = NO.contains(&rest.as_str());
    (no || YES.contains(&rest.as_str())).then_some(())?;
    let of = right.trim_end().len() > middle.len() && right[middle.len()..].trim_start().starts_with('の');
    let (f, at) = if of { (middle, left) } else { (left, middle) };
    Some((f.trim().into(), at.trim().into(), what, no))
}

/// 関数の文を、引数の文字と式の文に
fn body(f: &str, sheet: &Sheet) -> Option<(Vec<String>, String)> {
    let s = Scan::new(f)?;
    if let Some(Tok::Var(n)) = s.tok(0) {
        if let Some((letters, _)) = function(sheet, n) {
            let call = |v: &[String]| format!("{}({})", crate::views::written(n), v.iter().map(|l| crate::views::written(l)).collect::<Vec<_>>().join(","));
            if s.len_tokens() == 1 {
                return Some((letters.clone(), call(&letters)));
            }
            if s.tok(1) == Some(&Tok::LParen) && s.close(1) == Some(s.len_tokens() - 1) {
                let args = s.arguments(1, s.len_tokens() - 1);
                let own: Vec<String> = args.iter().map(|a| crate::views::unwritten(a.trim())).collect();
                let plain = args.len() == letters.len() && args.iter().all(|a| Scan::new(a).is_some_and(|s| s.len_tokens() == 1 && matches!(s.tok(0), Some(Tok::Var(_)))));
                return plain.then(|| (own.clone(), call(&own)));
            }
        }
    }
    let mut v: Vec<String> = s.names().into_iter().filter(|n| !crate::derivatives::taken(sheet, n)).collect();
    v.sort();
    (!v.is_empty() && v.iter().all(|n| n.chars().count() == 1 || crate::equation::coord_index(n).is_some())).then(|| (v, f.to_string()))
}

/// 点の文 `(0,0)`・`(x,y)=(0,0)`・`x=0`・`a`・`原点` の成分
fn place(at: &str, letters: &[String], params: &Params) -> Option<Vec<Term>> {
    let at = at.trim().trim_start_matches('点').trim();
    if at == "原点" {
        return Some(vec![Term::zero(); letters.len()]);
    }
    let at = match at.split_once('=') {
        Some((l, r)) => {
            let l: String = l.chars().filter(|c| !" ()".contains(*c)).collect();
            (l == letters.join(",")).then_some(r.trim())?
        }
        None => at,
    };
    let e = crate::parser::parse_with(at, &crate::expand::names()).ok()?;
    let parts = match crate::exact::term_of(&e, params)? {
        Term::Tuple(v) => v,
        t => vec![t],
    };
    (parts.len() == letters.len() && parts.iter().all(|p| p.is_number() && crate::exact::ball::eval(p, 80).is_ok_and(|b| b.is_real()))).then_some(parts)
}

fn without(params: &Params, letters: &[String]) -> Params {
    params.iter().filter(|(n, _)| !letters.contains(n)).map(|(n, v)| (n.clone(), *v)).collect_tree()
}

fn verdict(kind: &Kind, what: Said) -> Option<bool> {
    let (min, max, strict_min, strict_max) = match kind {
        Kind::Min { strict } => (true, false, *strict, false),
        Kind::Max { strict } => (false, true, false, *strict),
        Kind::Flat => (true, true, false, false),
        Kind::Slope | Kind::Neither => (false, false, false, false),
        Kind::Unknown(_) => return (what == Said::Critical).then_some(true),
    };
    Some(match what {
        Said::Min => min,
        Said::Max => max,
        Said::StrictMin => strict_min,
        Said::StrictMax => strict_max,
        Said::Extremum => min || max,
        Said::Saddle => *kind == Kind::Neither,
        Said::Critical => *kind != Kind::Slope,
    })
}

/// 分かったことの文
fn summary(kind: &Kind) -> &'static str {
    match kind {
        Kind::Slope => "停留点でないので、極値でない",
        Kind::Min { strict: true } => "狭義の極小",
        Kind::Min { strict: false } => "極小（狭義ではない）",
        Kind::Max { strict: true } => "狭義の極大",
        Kind::Max { strict: false } => "極大（狭義ではない）",
        Kind::Flat => "近くで一定なので、極小でも極大でもある",
        Kind::Neither => "停留点だが、極小でも極大でもない",
        Kind::Unknown(_) => "",
    }
}

fn words(line: &str, sheet: &Sheet) -> Option<String> {
    let (f, at, what, no) = said(line)?;
    let (letters, text) = body(&f, sheet)?;
    with_definitions(sheet, || {
        let params = without(sheet.params, &letters);
        let at = place(&at, &letters, sheet.params)?;
        let e = crate::parser::parse_with(&text, &crate::expand::names()).ok()?;
        let looked = crate::exact::term_in(&e, &params, &letters).and_then(|t| crate::exact::with_work_limit(60_000_000, || look(&t, &letters, &at)).0);
        let Some((kind, why)) = looked else {
            // 0 以上と形で分かる式（|x|+|y|・√(x²+y²)）が、その点で 0
            if let Some(v) = floor(&e, &letters, &at, &params, what) {
                return Some(format!("{}{v}", if no { FALSE } else { TRUE }));
            }
            if let Some(t) = defined(&text, &letters, &at, what, no) {
                return Some(t);
            }
            return Some(format!("{OPEN}点のまわりで、f を多項式（と、高い次数の残り）に展開できません（折れ目・場合分け・値の無い所があるか、停留点での係数が分数になりません）"));
        };
        Some(match verdict(&kind, what) {
            None => format!("{OPEN}{}", undecided(&kind, &why)),
            Some(v) => format!("{}{}{}", if v != no { TRUE } else { FALSE }, summary(&kind), join(&why)),
        })
    })
}

/// 展開できなくても、$f-f(a)$（か、その符号を替えたもの）が 2 乗・絶対値・根号の和で、点で 0 なら極小（極大）
fn floor(e: &Expr, letters: &[String], at: &[Term], params: &Params, what: Said) -> Option<String> {
    fn above(t: &Term) -> bool {
        match t {
            Term::Num(q) => crate::exact::num::sign(q) >= 0,
            Term::Add(v) | Term::Mul(v) => v.iter().all(above),
            Term::Fn(Func::Abs | Func::Sqrt, _) => true,
            Term::Pow(b, e) => above(b) || e.as_rat().and_then(crate::exact::num::as_int).is_some_and(|k| (k % crate::exact::num::Int::from(2)).is_zero()),
            _ => false,
        }
    }
    let t = crate::exact::term_in(e, params, letters)?;
    let here = letters.iter().zip(at).try_fold(t.clone(), |t, (v, a)| crate::exact::diff::subst_checked(&t, v, a).ok())?;
    (here.is_number() && !here.has_division_by_zero()).then_some(())?;
    let gap = crate::exact::commands::expand(&term::sub(t.clone(), here.clone()));
    let (min, max) = (above(&gap) || here.is_zero() && above(&t), above(&crate::exact::commands::expand(&term::neg(gap.clone()))));
    let yes = match what {
        Said::Min => min,
        Said::Max => max,
        Said::Extremum => min || max,
        _ => false,
    };
    yes.then(|| format!("f − f{} は 2 乗・絶対値・根号の和で、どこでも{}", if at.len() == 1 { format!("({})", super::point_words(at)) } else { super::point_words(at) }, if min { " 0 以上" } else { " 0 以下" }))
}

/// 1 文字の、展開できない関数は、定義の式の行に直して今までの道へ
fn defined(text: &str, letters: &[String], at: &[Term], what: Said, no: bool) -> Option<String> {
    let ([v], [a]) = (letters, at) else { return None };
    let (rel, strict) = match what {
        Said::Min => (">=", false),
        Said::Max => ("<=", false),
        Said::StrictMin => (">", true),
        Said::StrictMax => ("<", true),
        _ => return None,
    };
    let (v, a) = (crate::views::written(v), crate::exact::latex::to_engine(a));
    let line = format!("@exists({{delta}}∈(0,∞)) @forall({v}) {}abs({v}-({a}))<{{delta}}⇒{text}{rel}@at({text},{v},{a})", if strict { "0<" } else { "" });
    Some(if no { format!("¬({line})") } else { line })
}

fn undecided(kind: &Kind, why: &[String]) -> String {
    let Kind::Unknown(w) = kind else { return String::new() };
    format!("{w}{}", join(why))
}

fn join(why: &[String]) -> String {
    let why: Vec<&String> = why.iter().filter(|w| !w.is_empty()).collect();
    if why.is_empty() { String::new() } else { format!("。{}", why.iter().map(|w| w.as_str()).collect::<Vec<_>>().join("。")) }
}

/// 点のまわりを調べる。係数が分数にならなければ、1 次と 2 次の項の符号だけで
fn look(t: &Term, letters: &[String], at: &[Term]) -> Option<(Kind, Vec<String>)> {
    match study(t, letters, at) {
        Some(s) => Some((s.kind(), explain(&s, letters, at))),
        None => super::by_hessian(t, letters, at),
    }
}

// ---------------------------------------------------------------- 定義の式のまま

/// 点のまわりで連続と形から分かる式の、点での符号（0 か、分からなければ None）
fn sign_by_continuity(t: &Term, letters: &[String], at: &[Term]) -> Option<i32> {
    let put = |t: &Term| letters.iter().zip(at).try_fold(t.clone(), |t, (v, a)| crate::exact::diff::subst_checked(&t, v, a).ok());
    let sign = |t: &Term| crate::claim::sure_sign(&put(t)?).map(|s| s.0).filter(|s| *s != 0);
    fn smooth(t: &Term, sign: &dyn Fn(&Term) -> Option<i32>) -> bool {
        let go = |t: &Term| smooth(t, sign);
        match t {
            Term::Num(_) | Term::Atom(_) | Term::Sym(_) => true,
            Term::Add(v) | Term::Mul(v) => v.iter().all(go),
            Term::Pow(b, _) if **b == Term::Atom(term::Atom::E) => t_exponent(t).is_some_and(go),
            Term::Pow(b, e) => match e.as_rat() {
                Some(k) if crate::exact::num::as_int(k).is_some() => go(b) && (crate::exact::num::sign(k) >= 0 || sign(b).is_some()),
                Some(_) => go(b) && sign(b) == Some(1),
                None => false,
            },
            Term::Fn(Func::Abs | Func::Sin | Func::Cos | Func::Exp | Func::Atan | Func::Sinh | Func::Cosh | Func::Tanh | Func::Max | Func::Min, v) => v.iter().all(go),
            Term::Fn(Func::Sqrt | Func::Ln, v) => v.iter().all(|x| go(x) && sign(x) == Some(1)),
            _ => false,
        }
    }
    fn t_exponent(t: &Term) -> Option<&Term> {
        if let Term::Pow(_, e) = t { Some(e) } else { None }
    }
    if smooth(t, &sign) { sign(t) } else { None }
}

/// 範囲の無い（実数全体の）文字か
fn whole(range: &Option<Box<SetE>>) -> bool {
    let end = |e: &Expr, up: bool| match e {
        Expr::Num(v) => *v == if up { f64::INFINITY } else { f64::NEG_INFINITY },
        Expr::Neg(v) => !up && matches!(**v, Expr::Num(v) if v == f64::INFINITY),
        _ => false,
    };
    range.as_ref().is_none_or(|r| match &**r {
        SetE::Numbers('ℝ') => true,
        SetE::Interval { lo, hi, .. } => end(lo, false) && end(hi, true),
        _ => false,
    })
}

fn positive(range: &Option<Box<SetE>>) -> bool {
    match range.as_deref() {
        Some(SetE::Interval { lo: Expr::Num(z), hi: Expr::Num(h), lo_open: true, .. }) => *z == 0.0 && *h == f64::INFINITY,
        _ => false,
    }
}

/// 近さの条件の、中心からの差の 2 乗の和（正の数の倍）
fn squares(t: &Term) -> Term {
    let sum = |v: &[Term]| term::add(v.iter().map(squares).collect());
    match t {
        Term::Fn(Func::Abs, v) if v.len() == 1 => term::pow(v[0].clone(), Term::int(2)),
        Term::Fn(Func::Sqrt, v) if v.len() == 1 => v[0].clone(),
        Term::Fn(Func::Max, v) => sum(v),
        Term::Pow(b, e) if e.as_rat().is_some_and(|e| *e == Rat::ONE / super::small(2)) => (**b).clone(),
        Term::Pow(b, e) if **e == Term::int(2) && matches!(**b, Term::Fn(Func::Abs, _)) => squares(b),
        Term::Add(v) if v.iter().all(|x| matches!(x, Term::Fn(Func::Abs, _))) => sum(v),
        t => t.clone(),
    }
}

/// $\sum c_i(x_i-a_i)^2$（$c_i>0$）の中心
fn center(t: &Term, letters: &[String]) -> Option<Vec<Rat>> {
    let g = super::expanded(t, letters, &vec![Term::zero(); letters.len()], 2)?;
    if g.known.is_some() {
        return None;
    }
    let n = letters.len();
    let mut left = g.p.t.get(&vec![0; n]).cloned().unwrap_or(Rat::ZERO);
    let mut out = Vec::new();
    for i in 0..n {
        let unit = |k: u32| {
            let mut e = vec![0; n];
            e[i] = k;
            g.p.t.get(&e).cloned().unwrap_or(Rat::ZERO)
        };
        let (b, c) = (unit(1), unit(2));
        (crate::exact::num::sign(&c) > 0).then_some(())?;
        let a = -b / (super::small(2) * c.clone());
        left -= c * a.clone() * a.clone();
        out.push(a);
    }
    let mixed = g.p.t.keys().any(|e| e.iter().filter(|a| **a > 0).count() > 1);
    (left.is_zero() && !mixed).then_some(out)
}

fn flat<'a>(f: &'a Formula, out: &mut Vec<&'a Formula>) {
    match f {
        Formula::And(v) => v.iter().for_each(|x| flat(x, out)),
        f => out.push(f),
    }
}

fn negated(r: Rel) -> Option<Rel> {
    Some(match r {
        Rel::Lt => Rel::Ge,
        Rel::Le => Rel::Gt,
        Rel::Gt => Rel::Le,
        Rel::Ge => Rel::Lt,
        _ => return None,
    })
}

/// 球を動く量化 `@forall((x,y)∈B_({delta})(a))` を、中心からの距離の条件に（B を自分で決めていれば、そのまま）
fn in_ball(line: &str, sheet: &Sheet) -> Option<String> {
    if !line.contains("∈B_(") && !line.contains("∈U_(") {
        return None;
    }
    let s = Scan::new(line)?;
    // B _( δ ) ( a )
    let k = (1..s.len_tokens()).find(|k| s.tok(k - 1) == Some(&Tok::Sym('∈')) && matches!(s.tok(*k), Some(Tok::Var(b)) if b == "B" || b == "U") && s.tok(k + 1) == Some(&Tok::Sub) && s.tok(k + 5) == Some(&Tok::LParen))?;
    let (Tok::Var(b), Tok::Var(size)) = (s.tok(k)?, s.tok(k + 3)?) else { return None };
    if crate::derivatives::taken(sheet, b) {
        return None;
    }
    let open = k + 5;
    let end = s.close(open)?;
    let head = (0..k).rev().find(|j| matches!(s.tok(*j), Some(Tok::Op(o)) if o == "forall" || o == "exists"))?;
    let all = matches!(s.tok(head), Some(Tok::Op(o)) if o == "forall");
    (s.close(head + 1)? == end + 1).then_some(())?;
    let vars = s.chars(s.start(head + 2), s.start(k - 1));
    let center = s.arguments(open, end).join(",");
    let names: Vec<String> = vars.trim().trim_start_matches('(').trim_end_matches(')').split(',').map(|v| v.trim().to_string()).collect();
    let op = if all { "@forall" } else { "@exists" };
    let quantifiers: String = names.iter().map(|v| format!(" {op}({v})")).collect();
    let near: Vec<String> = match names.as_slice() {
        [_] => vec![format!("abs({}-({center}))", vars.trim())],
        _ => {
            let at = with_definitions(sheet, || place(if center.contains(',') { format!("({center})") } else { center.clone() }.as_str(), &names, sheet.params))?;
            let calc = |t: &Term| crate::exact::latex::to_engine(t);
            vec![format!("sqrt({})", names.iter().zip(&at).map(|(v, a)| format!("({v}-({}))^(2)", calc(a))).collect::<Vec<_>>().join("+"))]
        }
    };
    let rest = s.from(end + 2);
    let rest = rest.trim_start().trim_start_matches([',', ':']).trim();
    Some(format!("{}{quantifiers} {}<{}{}({rest})", s.until(head), near[0], crate::views::written(size), if all { "⇒" } else { "∧" }))
}

/// 点を動く量化 $\forall p\in\mathbb R^2$ を、成分の量化に（$f(p)$ は $f(p_1,p_2)$、$\lvert p-a\rvert$ は組の長さ）
fn by_components(f: &Formula) -> Formula {
    let Formula::Quant { exists, var, range, body } = f else { return f.clone() };
    let n = match range.as_deref() {
        Some(SetE::Product(v)) if v.iter().all(|s| whole(&Some(Box::new(s.clone())))) => v.len(),
        _ => 0,
    };
    if n < 2 {
        return Formula::Quant { exists: *exists, var: var.clone(), range: range.clone(), body: Box::new(by_components(body)) };
    }
    let names: Vec<String> = (1..=n).map(|k| format!("{var}ˈ{k}")).collect();
    let point = Expr::Tuple(names.iter().map(|n| Expr::Var(n.clone())).collect());
    let body = crate::judge::fill(body, var, &point).rewrite_exprs(&|e| match e {
        Expr::Apply { name, primes, args } => match args.as_slice() {
            [Expr::Tuple(v)] => Some(Expr::Apply { name: name.clone(), primes: *primes, args: v.clone() }),
            _ => None,
        },
        _ => None,
    });
    names.into_iter().rev().fold(by_components(&body), |g, n| Formula::Quant { exists: *exists, var: n, range: None, body: Box::new(g) })
}

/// 「∃δ>0 ∀x (x が点の近く ⇒ 左 R 右)」の真偽と、わけ
fn near_point(line: &str, sheet: &Sheet) -> Option<String> {
    let ball = in_ball(line, sheet);
    let line = ball.as_deref().unwrap_or(line);
    let (e, a) = (line.find("@exists(")?, line.find("@forall(")?);
    if e.min(a) > 1 || !line.contains(['⇒', '∧']) {
        return None;
    }
    with_definitions(sheet, || {
        let f = by_components(&crate::parser::parse_formula(line.trim(), &crate::expand::names()).ok()?);
        let Formula::Quant { exists: first, var: d, range, body: rest } = &f else { return None };
        let mut rest: &Formula = rest;
        // δ>0 を条件に書いた形
        if !positive(range) {
            whole(range).then_some(())?;
            let small = |g: &Formula| matches!(g, Formula::Chain(Chain { exprs, rels, .. }) if matches!((exprs.as_slice(), rels.as_slice()), ([Expr::Var(v), Expr::Num(z)], [Rel::Gt]) if v == d && *z == 0.0) || matches!((exprs.as_slice(), rels.as_slice()), ([Expr::Num(z), Expr::Var(v)], [Rel::Lt]) if v == d && *z == 0.0));
            rest = match rest {
                Formula::And(v) if *first && v.len() == 2 && small(&v[0]) => &v[1],
                Formula::Implies(c, g) if !*first && small(c) => g,
                _ => return None,
            };
        }
        let mut letters = Vec::new();
        while let Formula::Quant { exists, var, range, body } = rest {
            (exists != first && whole(range)).then_some(())?;
            letters.push(var.clone());
            rest = body;
        }
        (!letters.is_empty() && !letters.contains(d)).then_some(())?;
        // 条件と、比べる関係（否定の形は、関係を裏返して同じ形に）
        let mut parts = Vec::new();
        let mut claims: Vec<&Formula> = Vec::new();
        match rest {
            Formula::Implies(c, g) if *first => {
                flat(c, &mut parts);
                flat(g, &mut claims);
            }
            Formula::And(_) if !*first => flat(rest, &mut parts),
            _ => return None,
        }
        let uses = |e: &Expr, v: &str| e.uses_var(v);
        let has_d = |f: &Formula| {
            let mut v = Vec::new();
            f.collect_vars(&mut v);
            v.contains(d)
        };
        let params = without(sheet.params, &letters);
        let free: Vec<String> = letters.iter().cloned().chain([d.clone()]).collect();
        let of = |e: &Expr| crate::exact::term_in(e, &params, &free);
        let mut near: Vec<Term> = Vec::new();
        let mut open = false;
        let mut away: Vec<Vec<Term>> = Vec::new();
        for p in parts {
            match p {
                Formula::Chain(c) if has_d(p) => {
                    let mut c = c.clone();
                    if c.rels.iter().all(|r| matches!(r, Rel::Gt | Rel::Ge)) {
                        c.exprs.reverse();
                        c.rels = c.rels.iter().rev().map(|r| if *r == Rel::Gt { Rel::Lt } else { Rel::Le }).collect();
                    }
                    c.rels.iter().all(|r| matches!(r, Rel::Lt | Rel::Le)).then_some(())?;
                    let (size, edge) = match c.exprs.as_slice() {
                        [e, g] => (e, g),
                        [Expr::Num(z), e, g] if *z == 0.0 => {
                            open |= c.rels[0] == Rel::Lt;
                            (e, g)
                        }
                        // −δ < x − a < δ
                        [Expr::Neg(m), e, g] if **m == *g => (e, g),
                        _ => return None,
                    };
                    let two = matches!(c.exprs[0], Expr::Neg(_));
                    (!uses(size, d) && !letters.iter().any(|l| uses(edge, l))).then_some(())?;
                    // δ・δ²・2δ・δ/2
                    let g = of(edge)?;
                    let scale = match &g {
                        Term::Sym(_) => true,
                        Term::Pow(b, e) => matches!(**b, Term::Sym(_)) && e.as_rat().is_some_and(|e| crate::exact::num::sign(e) > 0),
                        Term::Mul(v) => v.len() == 2 && v[0].as_rat().is_some_and(|c| crate::exact::num::sign(c) > 0) && matches!(&v[1], Term::Sym(_) | Term::Pow(..)),
                        _ => false,
                    };
                    scale.then_some(())?;
                    let t = of(size)?;
                    near.push(if two { term::pow(t, Term::int(2)) } else { squares(&t) });
                }
                Formula::Ne(a, b) => {
                    let gap = |a: &Expr, b: &Expr| match (a, b) {
                        (Expr::Tuple(a), Expr::Tuple(b)) if a.len() == b.len() => a.iter().zip(b).map(|(a, b)| Some(term::sub(of(a)?, of(b)?))).collect::<Option<Vec<_>>>(),
                        _ => Some(vec![term::sub(of(a)?, of(b)?)]),
                    };
                    away.push(gap(a, b)?);
                }
                _ if !*first => claims.push(p),
                _ => return None,
            }
        }
        (!near.is_empty() && !claims.is_empty()).then_some(())?;
        let at = center(&term::add(near), &letters)?;
        let here: Vec<Term> = at.iter().map(|a| Term::Num(a.clone())).collect();
        // (x,y)≠(0,0) は、中心を除く条件のときだけ
        for g in &away {
            let sum = term::add(g.iter().map(|x| term::pow(x.clone(), Term::int(2))).collect());
            (center(&sum, &letters)? == at).then_some(())?;
            open = true;
        }
        let mut all = Some(true);
        let mut why = Vec::new();
        for c in claims {
            let Formula::Chain(Chain { exprs, rels, .. }) = c else { return None };
            let ([l, r], [rel]) = (exprs.as_slice(), rels.as_slice()) else { return None };
            // 否定の形では、結論が 2 つ以上なら「または」になるので読まない
            let rel = if *first { *rel } else { (all == Some(true) && why.is_empty()).then(|| negated(*rel)).flatten()? };
            let (t, strict) = match rel {
                Rel::Ge | Rel::Gt => (term::sub(of(l)?, of(r)?), rel == Rel::Gt),
                Rel::Le | Rel::Lt => (term::sub(of(r)?, of(l)?), rel == Rel::Lt),
                _ => return None,
            };
            let studied = crate::exact::with_work_limit(60_000_000, || study(&t, &letters, &here)).0;
            let vague = studied.as_ref().is_none_or(|s| matches!(s.kind(), Kind::Unknown(_)));
            if let (true, [x], [a], false) = (vague, letters.as_slice(), here.as_slice(), strict || open) {
                if let Some((k, up, value)) = by_slopes(&t, x, a) {
                    let left = if matches!(rel, Rel::Ge | Rel::Gt) { "左辺 − 右辺" } else { "右辺 − 左辺" };
                    why.push(format!("{left} は {} で 0。0 でない最初の微分係数は {k} 階の {}", super::point_words(&here), crate::critical::num_text(value)));
                    all = if up { all } else { Some(false) };
                    continue;
                }
            }
            let Some(s) = studied else {
                // 展開できなくても、点で連続で 0 でなければ、近くでも同じ符号
                let v = sign_by_continuity(&t, &letters, &here)?;
                let left = if matches!(rel, Rel::Ge | Rel::Gt) { "左辺 − 右辺" } else { "右辺 − 左辺" };
                why.push(format!("{left} は {} で{}", super::point_words(&here), if v > 0 { "正（連続なので、近くでも正）" } else { "負" }));
                all = if v < 0 { Some(false) } else { all };
                continue;
            };
            let v = crate::exact::num::sign(&s.value);
            let one = match (v, s.kind()) {
                (1, _) => Some(true),
                (-1, _) => Some(false),
                (_, Kind::Unknown(_)) => match (&s.down, strict) {
                    (super::Low::Below(_), _) => Some(false),
                    (_, true) if !open => Some(false),
                    _ => None,
                },
                (_, k) => Some(match k {
                    Kind::Min { strict: s } => !strict || open && s,
                    Kind::Flat => !strict,
                    _ => false,
                }),
            };
            let point = super::point_words(&here);
            let left = if rel == Rel::Ge || rel == Rel::Gt { "左辺 − 右辺" } else { "右辺 − 左辺" };
            why.push(match (v, one) {
                (1, _) => format!("{left} は {point} で正（連続なので、近くでも正）"),
                (-1, _) => format!("{left} は {point} で負"),
                (_, Some(false)) if strict && !open => format!("{left} は {point} でちょうど 0"),
                _ => {
                    let k = s.kind();
                    let head = match &k {
                        Kind::Unknown(w) if one.is_none() => w.clone(),
                        k => format!("{left} は {point} で{}", summary(k)),
                    };
                    format!("{head}{}", join(&explain(&s, &letters, &here)).replace(" f ", &format!(" {left} ")))
                }
            });
            all = match (all, one) {
                (Some(false), _) | (_, Some(false)) => Some(false),
                (Some(true), Some(true)) => Some(true),
                _ => None,
            };
        }
        let head = match all {
            None => OPEN,
            Some(v) if v == *first => TRUE,
            Some(_) => FALSE,
        };
        Some(format!("{head}{}", why.join("。")))
    })
}

/// $f(1)=-2\land\exists\delta>0\ \forall x\ (\dots)$: 近くの点の文だけを先に決める。成り立てば残りの文、成り立たなければ全部が偽
fn with_values(line: &str, sheet: &Sheet, notes: &mut Vec<String>) -> Option<String> {
    use crate::views::set_of_sets::{bare, outside, split};
    if !line.contains('∧') || !line.contains("@exists(") || !line.contains("@forall(") || !line.contains("abs(") && !line.contains("sqrt(") && !line.contains("^(2)") {
        return None;
    }
    let mut parts: Vec<String> = Vec::new();
    for p in split(line, |c| c == '∧') {
        // 括弧の無い量化は、行の終わりまで掛かる
        match parts.last_mut() {
            Some(q) if q.starts_with('@') && (q.starts_with("@exists(") || q.starts_with("@forall(")) => *q = format!("{q}∧{p}"),
            _ => parts.push(p.to_string()),
        }
    }
    let quantified = |p: &str| p.starts_with("@exists(") || p.starts_with("@forall(");
    if parts.len() < 2 || parts.iter().any(|p| !quantified(p) && !outside(p, |c| matches!(c, '⇒' | '⇔' | '∨')).is_empty()) {
        return None;
    }
    let (mut left, mut why) = (Vec::new(), Vec::new());
    for p in &parts {
        match near_point(bare(p), sheet) {
            Some(k) if k.starts_with(FALSE) => return Some(k),
            Some(k) if k.starts_with(TRUE) => why.push(k[TRUE.len()..].to_string()),
            Some(_) => return None,
            None => left.push(bare(p).to_string()),
        }
    }
    if why.is_empty() {
        return None;
    }
    if left.is_empty() {
        return Some(format!("{TRUE}{}", why.join("。")));
    }
    notes.push(why.join("。"));
    Some(if left.len() == 1 { left.remove(0) } else { left.iter().map(|p| format!("({p})")).collect::<Vec<_>>().join("∧") })
}

/// 点 `a` での値が 0 の式の、0 でない最初の微分係数（何階か・近くで 0 以上か・近似値）
fn by_slopes(t: &Term, x: &str, a: &Term) -> Option<(u32, bool, f64)> {
    let at = |t: &Term| {
        let v = crate::exact::diff::subst_checked(t, x, a).ok()?;
        (v.is_number() && !v.has_division_by_zero()).then_some(v)
    };
    let zero = |v: &Term| crate::exact::ball::is_zero(v, &mut Vec::new());
    zero(&at(t)?)?.then_some(())?;
    let mut d = t.clone();
    for k in 1..=8 {
        d = crate::exact::diff::diff(&d, x).ok()?;
        let v = at(&d)?;
        if zero(&v)? {
            continue;
        }
        let (re, im) = crate::exact::ball::value(&v, 64).ok()?.to_f64();
        (im.abs() < 1e-12 * re.abs()).then_some(())?;
        // 奇数階なら、片側で負になる
        return Some((k, k % 2 == 0 && re > 0.0, re));
    }
    None
}

/// 停留点の言葉の行と、極小・極大の定義の式の行（[`crate::derivatives::ahead`] の段）
pub(crate) fn read(line: &str, sheet: &Sheet, notes: &mut Vec<String>) -> Read {
    let Some(kind) = words(line, sheet).or_else(|| near_point(line, sheet)).or_else(|| with_values(line, sheet, notes)) else { return Ok(None) };
    // 残りの文（値の主張）は、今までの道で
    if !kind.starts_with(TRUE) && !kind.starts_with(FALSE) && !kind.starts_with(OPEN) && !kind.contains("@exists(") {
        return Ok(Some(kind));
    }
    if kind.contains("@exists(") {
        return Ok(Some(kind));
    }
    crate::derivatives::remember(Scan::new(line).map(|s| s.names()).unwrap_or_default().into_iter().filter(|n| crate::derivatives::taken(sheet, n)).collect());
    Ok(Some(answer(Answer { kind, latex: String::new() })))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn words_of_a_row() {
        let is = |l: &str, f: &str, at: &str, w: Said, no: bool| assert_eq!(said(l), Some((f.into(), at.into(), w, no)), "{l}");
        is("f は (0,0) で極小", "f", "(0,0)", Said::Min, false);
        is("f は (0,0) で極小でない", "f", "(0,0)", Said::Min, true);
        is("f は (0,0) で極値をとらない", "f", "(0,0)", Said::Extremum, true);
        is("f(x,y) は (x,y)=(1,2) で狭義の極大", "f(x,y)", "(x,y)=(1,2)", Said::StrictMax, false);
        is("(0,0) は f の鞍点", "f", "(0,0)", Said::Saddle, false);
        is("(0,0) は f の極小点でない", "f", "(0,0)", Said::Min, true);
        is("(0,0) は f の狭義の極小点", "f", "(0,0)", Said::StrictMin, false);
        is("f は 原点 で狭義の極小である", "f", "原点", Said::StrictMin, false);
        assert_eq!(said("f は (0,0) で連続"), None);
    }
}
