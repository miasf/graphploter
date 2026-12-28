//! 文字の範囲だけの行 $\varepsilon>0$・$0<r<1$・$\Re s>1$ と、その条件を使う行。
//!
//! - 決めていない文字の範囲だけの行は、誤りでなく宣言。スライダーのある文字の $a>0$ は、今までどおり真偽、座標の $x>0$ は領域
//! - 条件は 3 か所から集める: 一覧の範囲の行・行の後ろ $\sqrt{a^2}=a\ (a>0)$・行の頭 $a>0\Rightarrow\sqrt{a^2}=a$
//! - 使う行は、条件を範囲にした $\forall a\in(0,\infty)$ の文に書き直して、今までの判定に聞く。だから、教科書の $\forall a>0$ の行と答えが同じ
//! - $\Re s>1$ は、実数の $s>1$ で聞く。真なら、両辺が $s$ の正則な式のときだけ複素数の $s$ でも真と言う（一致の定理）。偽は、そのまま偽
//! - もう「真」と答えている行と、条件の文字を使わない行は、触らない

use super::{others, said, shown, undecided, Drawn};
use crate::eval::Params;
use crate::expand::screen_name;
use crate::functions::Func;
use crate::generic::Scan;
use crate::parser::{Constant, Expr, Tok};
use crate::views::split_outside;

/// 範囲の端の文と、端を含むか
type End = Option<(String, bool)>;

/// 文字 1 つの範囲
#[derive(Debug, Clone)]
struct Span {
    letter: String,
    lo: End,
    hi: End,
    /// $a\ne c$ の c
    hole: Option<String>,
    /// $\Re s>1$ の条件か
    real_part: bool,
    /// 画面に出す文
    text: String,
}

impl Span {
    /// 計算エンジンの集合の文
    fn set(&self) -> String {
        if let Some(c) = &self.hole {
            return format!("(-∞,{c})∪({c},∞)");
        }
        let left = self.lo.as_ref().map_or("(-∞".to_string(), |(t, c)| format!("{}{t}", if *c { '[' } else { '(' }));
        let right = self.hi.as_ref().map_or("∞)".to_string(), |(t, c)| format!("{t}{}", if *c { ']' } else { ')' }));
        format!("{left},{right}")
    }
}

/// 関係の記号で分けた並び `0<a<=1`
fn chain(text: &str) -> Option<(Vec<String>, Vec<&'static str>)> {
    let c: Vec<char> = text.chars().collect();
    let (mut depth, mut parts, mut signs, mut k) = (0i32, vec![String::new()], Vec::new(), 0);
    while k < c.len() {
        depth += i32::from(matches!(c[k], '(' | '[' | '⦃' | '⟦' | '{')) - i32::from(matches!(c[k], ')' | ']' | '⦄' | '⟧' | '}'));
        let equal = c.get(k + 1) == Some(&'=');
        let sign = match c[k] {
            '<' if depth == 0 => Some(if equal { "<=" } else { "<" }),
            '>' if depth == 0 => Some(if equal { ">=" } else { ">" }),
            '≤' if depth == 0 => Some("<="),
            '≥' if depth == 0 => Some(">="),
            '≠' if depth == 0 => Some("≠"),
            '=' | '∈' | '⇒' | '⇔' | '∨' | '¬' | '∣' | ';' | '~' | '@' | '≻' | '≽' | '≺' | '≼' | '∉' | '⊆' => return None,
            _ => None,
        };
        match sign {
            Some(s) => {
                signs.push(s);
                parts.push(String::new());
                k += usize::from(equal && matches!(c[k], '<' | '>'));
            }
            None => parts.last_mut()?.push(c[k]),
        }
        k += 1;
    }
    (!signs.is_empty() && parts.iter().all(|p| !p.trim().is_empty())).then_some((parts, signs))
}

/// 範囲の文字の書き方
enum Side {
    Letter(String),
    RealPart(String),
    /// $\lvert r\rvert$
    Size(String),
    Constant(String),
}

fn side(text: &str, params: &Params) -> Option<Side> {
    let t = text.trim();
    let s = Scan::new(t)?;
    let name = |k: usize| match s.tok(k) {
        Some(Tok::Var(v)) if undecided(v, params) => Some(v.clone()),
        _ => None,
    };
    let n = s.len_tokens();
    match (n, s.tok(0)?) {
        (1, Tok::Var(_)) => return name(0).map(Side::Letter),
        (2, Tok::Func(Func::Re)) if name(1).is_some() => return name(1).map(Side::RealPart),
        (4, Tok::Func(f @ (Func::Re | Func::Abs))) if s.tok(1) == Some(&Tok::LParen) && s.close(1) == Some(3) => {
            if let Some(v) = name(2) {
                return Some(if *f == Func::Re { Side::RealPart(v) } else { Side::Size(v) });
            }
        }
        _ => {}
    }
    // 数だけの式（決めた名前とスライダーは、数）
    let plain = s.names().iter().all(|v| params.contains_key(v) || crate::expand::is_defined(v)) && !(0..n).any(|k| matches!(s.tok(k), Some(Tok::Op(_) | Tok::LMat | Tok::Const(Constant::I))));
    plain.then(|| Side::Constant(t.to_string()))
}

/// 条件 1 つ `0<a<=1`・`Re s>1`・`abs(r)<1`・`a≠0`
fn span(text: &str, params: &Params) -> Option<Span> {
    let (parts, signs) = chain(text)?;
    let sides: Vec<Side> = parts.iter().map(|p| side(p, params)).collect::<Option<_>>()?;
    let at = sides.iter().position(|s| !matches!(s, Side::Constant(_)))?;
    if sides.len() > 3 || sides.iter().filter(|s| !matches!(s, Side::Constant(_))).count() != 1 || sides.len() == 3 && at != 1 {
        return None;
    }
    let (letter, real_part, size) = match &sides[at] {
        Side::Letter(v) => (v.clone(), false, false),
        Side::RealPart(v) => (v.clone(), true, false),
        Side::Size(v) => (v.clone(), false, true),
        Side::Constant(_) => return None,
    };
    let mut out = Span { letter, lo: None, hi: None, hole: None, real_part, text: String::new() };
    for (k, sign) in signs.iter().enumerate() {
        // k 番目の記号の、文字でない側
        let (other, below) = if k < at { (&sides[k], sign.starts_with('<')) } else { (&sides[k + 1], sign.starts_with('>')) };
        let Side::Constant(c) = other else { return None };
        let closed = sign.ends_with('=');
        match (*sign, below) {
            ("≠", _) if signs.len() == 1 && !real_part && !size => out.hole = Some(c.clone()),
            ("≠", _) => return None,
            (_, true) if out.lo.is_none() => out.lo = Some((c.clone(), closed)),
            (_, false) if out.hi.is_none() => out.hi = Some((c.clone(), closed)),
            _ => return None,
        }
    }
    let face = screen_name(&out.letter);
    let word = if real_part { format!("Re {face}") } else if size { format!("|{face}|") } else { face };
    let mut text = String::new();
    for (k, s) in sides.iter().enumerate() {
        text.push_str(&match s {
            Side::Constant(c) => shown(c),
            _ => word.clone(),
        });
        if let Some(sign) = signs.get(k) {
            text.push_str(match *sign { "<=" => " ≤ ", ">=" => " ≥ ", "<" => " < ", ">" => " > ", _ => " ≠ " });
        }
    }
    out.text = text;
    if size {
        // |r| < c は −c < r < c。|r| > c は 1 つの区間でない
        let (c, closed) = out.hi.clone().filter(|_| out.lo.is_none())?;
        out.lo = Some((format!("-({c})"), closed));
    }
    Some(out)
}

/// 条件だけの文 `a,b>0`・`a>0∧0<r<1`。条件でない所が 1 つでもあれば None
fn spans(text: &str, params: &Params) -> Option<Vec<Span>> {
    let t = text.trim();
    let c: Vec<char> = t.chars().collect();
    let inner = if c.first() == Some(&'(') && crate::views::matching(&c, 0) == Some(c.len() - 1) { c[1..c.len() - 1].iter().collect::<String>() } else { t.to_string() };
    let (mut out, mut waiting): (Vec<Span>, Vec<String>) = (Vec::new(), Vec::new());
    for both in split_outside(&inner, '∧')? {
        for part in split_outside(&both.text, ',')? {
            // a, b > 0 は、どちらも正
            if let Some(Side::Letter(v)) = side(&part.text, params) {
                waiting.push(v);
                continue;
            }
            let one = span(&part.text, params)?;
            for v in waiting.drain(..) {
                let face = |n: &str| screen_name(n);
                out.push(Span { text: one.text.replacen(&face(&one.letter), &face(&v), 1), letter: v, ..one.clone() });
            }
            out.push(one);
        }
    }
    (waiting.is_empty() && !out.is_empty()).then_some(out)
}

/// 主張と、行に書いてある条件に分ける: 後ろの `, a>0`・` (a>0)`、頭の `a>0⇒`
fn separated(source: &str, params: &Params) -> (String, Vec<Span>) {
    if let Some(parts) = split_outside(source, '⇒').filter(|p| p.len() == 2 && !source.contains('⇔')) {
        if let Some(given) = spans(&parts[0].text, params) {
            let (claim, more) = separated(&parts[1].text, params);
            return (claim, [given, more].concat());
        }
    }
    let c: Vec<char> = source.trim().chars().collect();
    if c.last() == Some(&')') {
        let open = (1..c.len()).rev().find(|k| c[*k] == '(' && crate::views::matching(&c, *k) == Some(c.len() - 1));
        if let Some((k, given)) = open.and_then(|k| spans(&c[k..].iter().collect::<String>(), params).map(|s| (k, s))) {
            let (claim, more) = separated(&c[..k].iter().collect::<String>(), params);
            return (claim, [more, given].concat());
        }
    }
    let Some(parts) = split_outside(source, ',') else { return (source.trim().into(), Vec::new()) };
    for k in 1..parts.len() {
        let rest = parts[k..].iter().map(|p| p.text.as_str()).collect::<Vec<_>>().join(",");
        if let Some(given) = spans(&rest, params) {
            return (parts[..k].iter().map(|p| p.text.as_str()).collect::<Vec<_>>().join(","), given);
        }
    }
    (source.trim().into(), Vec::new())
}

/// 主張の、値の決まっていない文字（束縛した文字・座標は除く）
fn free(claim: &str, params: &Params) -> Option<Vec<String>> {
    let s = Scan::new(claim)?;
    let bound = s.bound(&|_| false);
    let names: Vec<String> = s.names().into_iter().filter(|v| !bound.contains(v)).collect();
    // 座標のある行は図
    if names.iter().any(|v| !params.contains_key(v) && !crate::expand::is_defined(v) && !undecided(v, params)) {
        return None;
    }
    Some(names.into_iter().filter(|v| undecided(v, params)).collect())
}

/// 整数を表す習わしの文字
fn whole(letter: &str) -> bool {
    matches!(letter, "n" | "m" | "k" | "l" | "N" | "M")
}

/// 条件をまとめた文字ごとの集合
fn sets(letters: &[String], given: &[Span]) -> Vec<(String, String)> {
    letters
        .iter()
        .map(|v| {
            let own: Vec<String> = given.iter().filter(|g| g.letter == *v).map(Span::set).collect();
            let set = match own.as_slice() {
                [] => "ℝ".to_string(),
                [one] => one.clone(),
                many => many.iter().map(|s| format!("({s})")).collect::<Vec<_>>().join("∩"),
            };
            (v.clone(), set)
        })
        .collect()
}

/// 行の答え `old` を受けて、範囲だけの行と、範囲を使う行に答える
pub(super) fn settle(source: &str, params: &Params, old: Drawn, again: &dyn Fn(&str) -> Drawn) -> Drawn {
    let relation = |t: &str| t.contains(['<', '>', '≤', '≥', '≠']);
    let kind = || crate::expand::kind_label().unwrap_or_default();
    if source.trim_start().starts_with("@forall(") {
        let open = old.is_err() || kind().contains("決められません");
        let found = if open { quantified(source, params, again).or_else(|| over_ranges(source, params, again)) } else { None };
        return found.map_or(old, said);
    }
    if source.trim_start().starts_with("@exists(") {
        return if old.is_err() { over_ranges(source, params, again).map_or(old, said) } else { old };
    }
    if old.is_ok() && (kind().starts_with("成り立つ（真）") || kind().is_empty()) || source.contains(['⦃', '∈', '∣']) || source.contains("@forall") {
        return old;
    }
    let missing = matches!(&old, Err(e) if e.starts_with("変数 '") || e.starts_with("表示中の座標") || e.contains("括弧の外に書いてください"));
    if old.is_err() && !missing {
        return old;
    }
    // 範囲だけの行
    if missing {
        if let Some(given) = spans(source, params) {
            return said(declared(&given));
        }
    }
    let lines = others(source);
    if !relation(source) && !lines.iter().any(|l| relation(l)) {
        return old;
    }
    let (claim, mut given) = separated(source, params);
    given.extend(lines.iter().filter_map(|l| spans(l, params)).flatten());
    let Some(letters) = free(&claim, params) else { return old };
    given.retain(|g| letters.contains(&g.letter));
    if given.is_empty() || crate::generic::left_name(&claim).is_some() {
        return old;
    }
    // 途中の記録（注・種類の文）は、答えが出たときだけ替える
    let found = crate::expand::isolated(|| if claim_like(&claim) { judged(&claim, &letters, &given, again) } else { value(&claim, &letters, &given, params) });
    let Some(text) = found.or_else(|| kind_within(&kind(), &given)) else { return old };
    said(text)
}

/// 範囲の行 $\varepsilon>0$ のある文字を使う $\exists\delta>0,\ \delta<\varepsilon$: どの ε でも成り立つか
fn over_ranges(source: &str, params: &Params, again: &dyn Fn(&str) -> Drawn) -> Option<String> {
    let mut given: Vec<Span> = others(source).iter().filter_map(|l| spans(l, params)).flatten().collect();
    let letters = free(source, params)?;
    given.retain(|g| letters.contains(&g.letter) && !g.real_part);
    if given.is_empty() || letters.iter().any(|v| !given.iter().any(|g| g.letter == *v)) {
        return None;
    }
    crate::expand::isolated(|| judged(source, &letters, &given, again))
}

/// 決まらなかった $\forall r\in\mathbb R,\ \lvert r\rvert<1\Rightarrow\dots$ を、範囲を動く $\forall r\in(-1,1)$ の文に
fn quantified(source: &str, params: &Params, again: &dyn Fn(&str) -> Drawn) -> Option<String> {
    let mut rest = source.trim().to_string();
    let mut heads: Vec<(String, bool)> = Vec::new();
    while let Some(r) = rest.strip_prefix("@forall") {
        let c: Vec<char> = r.chars().collect();
        let close = crate::views::matching(&c, 0)?;
        let head: String = c[1..close].iter().filter(|c| !c.is_whitespace()).collect();
        let (v, set) = head.split_once('∈').unwrap_or((&head, "ℝ"));
        let whole = match set { "ℝ" | "[-∞,∞]" => false, "ℤ" => true, _ => return None };
        heads.push((crate::views::unwritten(v), whole));
        rest = c[close + 1..].iter().collect::<String>().trim().to_string();
    }
    let parts = split_outside(&rest, '⇒').filter(|p| p.len() == 2)?;
    let given = spans(&parts[0].text, params)?;
    if given.iter().any(|g| g.real_part || !heads.iter().any(|h| h.0 == g.letter)) {
        return None;
    }
    let letters: Vec<String> = heads.iter().map(|h| h.0.clone()).collect();
    let head: String = sets(&letters, &given).iter().zip(&heads).map(|((v, set), (_, whole))| {
        let set = match (*whole, set.as_str()) { (true, "ℝ") => "ℤ".to_string(), (true, s) => format!("ℤ∩{s}"), _ => set.clone() };
        format!("@forall({}∈{set}) ", crate::views::written(v))
    }).collect();
    let kind = crate::expand::isolated(|| again(&format!("{head}{}", parts[1].text)).ok().and_then(|_| crate::expand::kind_label()))?;
    (kind.starts_with("成り立つ（真）") || kind.starts_with("成り立たない（偽）")).then_some(kind)
}

/// 範囲だけの行の種類の文
fn declared(given: &[Span]) -> String {
    let text = given.iter().map(|g| g.text.as_str()).collect::<Vec<_>>().join("、");
    let mut names: Vec<String> = given.iter().map(|g| screen_name(&g.letter)).collect();
    names.dedup();
    let names = names.join("・");
    format!("{names} の範囲の宣言（{text}）。{names} を使うほかの行の、条件として使います")
}

/// 等式・不等式の主張か（値だけの行でなく）
fn claim_like(claim: &str) -> bool {
    let Some(s) = Scan::new(claim) else { return false };
    s.outside(|t| matches!(t, Tok::Rel(_)) || matches!(t, Tok::Sym('≠' | '⇔' | '≈')))
}

/// ∀ の文に書き直して聞く
fn judged(claim: &str, letters: &[String], given: &[Span], again: &dyn Fn(&str) -> Drawn) -> Option<String> {
    let real_part: Vec<&Span> = given.iter().filter(|g| g.real_part).collect();
    let mut head = String::new();
    let mut notes = Vec::new();
    for (v, set) in sets(letters, given) {
        let written = crate::views::written(&v);
        let own: Vec<&Span> = given.iter().filter(|g| g.letter == v).collect();
        // n ≥ 1 の n は整数
        let first = match own.as_slice() {
            [Span { lo: Some((c, closed)), hi: None, .. }] if whole(&v) => c.trim().parse::<i64>().ok().map(|c| c + i64::from(!closed)),
            _ => None,
        };
        match first {
            Some(c) => {
                head.push_str(&format!("@forall({written}∈ℤ∩[{c},∞)) "));
                notes.push(format!("{} は整数と読みました", screen_name(&v)));
            }
            None => head.push_str(&format!("@forall({written}∈{set}) ")),
        }
    }
    let plot = again(&format!("{head}{claim}"));
    let kind = plot.ok().and_then(|_| crate::expand::kind_label())?;
    let covered = letters.iter().all(|v| given.iter().any(|g| g.letter == *v));
    let truth = kind.starts_with("成り立つ（真）");
    // 条件の無い文字のある偽は、値の決まらない所を反例にしたかもしれない
    if !truth && !(kind.starts_with("成り立たない（偽）") && covered) {
        return None;
    }
    if truth && !real_part.is_empty() && !real_part.iter().all(|g| analytic(claim, &g.letter)) {
        let names: Vec<String> = real_part.iter().map(|g| screen_name(&g.letter)).collect();
        return Some(format!("実数の {} では成り立ちますが、複素数の {0} でも成り立つかは決められません", names.join("・")));
    }
    let text = given.iter().map(|g| g.text.clone()).collect::<std::collections::BTreeSet<_>>().into_iter().collect::<Vec<_>>().join("、");
    if real_part.is_empty() || !truth {
        notes.insert(0, format!("条件 {text} のもとで調べました"));
    } else {
        notes.insert(0, format!("条件 {text}。実数の範囲で同じ式になり、両辺とも正則な式なので、複素数でも同じ"));
    }
    Some(format!("{kind}（{}）", notes.join("。")))
}

/// 両辺が、文字 `v` の正則な式か（$\lvert s\rvert$・$\bar s$・$\Re s$ が無い。正の数の $s$ 乗・正則な関数・Σ・∫ だけ）
fn analytic(claim: &str, v: &str) -> bool {
    let Ok(chains) = crate::parser::parse_system_with(claim, &crate::expand::names()) else { return false };
    chains.iter().flat_map(|c| &c.exprs).all(|e| holomorphic(e, v))
}

fn holomorphic(e: &Expr, v: &str) -> bool {
    if !e.uses_var(v) {
        return true;
    }
    match e {
        Expr::Var(_) => true,
        Expr::Neg(a) => holomorphic(a, v),
        Expr::Bin(crate::parser::BinOp::Pow, a, b) => {
            let whole = matches!(&**b, Expr::Num(n) if n.fract() == 0.0) || matches!(&**b, Expr::Neg(n) if matches!(&**n, Expr::Num(n) if n.fract() == 0.0));
            // 底が文字を含むなら、整数乗だけ
            (whole || !a.uses_var(v)) && holomorphic(a, v) && holomorphic(b, v)
        }
        Expr::Bin(_, a, b) => holomorphic(a, v) && holomorphic(b, v),
        Expr::Call(Func::Exp | Func::Sin | Func::Cos | Func::Sinh | Func::Cosh | Func::Gamma | Func::Zeta, a) => a.iter().all(|a| holomorphic(a, v)),
        Expr::Binder { op, args, body, .. } if matches!(op.as_str(), "sum" | "int") => args.iter().all(|a| !a.uses_var(v)) && holomorphic(body, v),
        _ => false,
    }
}

/// 今までの答え「s > 1 のとき成り立つ（真）。…」の範囲が、書いた条件を含むなら「成り立つ（真）」
fn kind_within(kind: &str, given: &[Span]) -> Option<String> {
    let (place, rest) = kind.split_once(" のとき成り立つ（真）")?;
    let [g] = given else { return None };
    let own = if g.real_part { g.text.strip_prefix("Re ")? } else { &g.text };
    let outside = rest.strip_prefix('。').map_or_else(|| rest.to_string(), |r| format!("。条件を外すと、{r}"));
    (place == own).then(|| format!("成り立つ（真）（条件 {} のもとで調べました）{outside}", g.text))
}

/// 値だけの行 $\int_0^\infty e^{-ax}dx$: 文字の範囲ごとの値のうち、条件の範囲を含むもの
fn value(claim: &str, letters: &[String], given: &[Span], params: &Params) -> Option<String> {
    use crate::exact::definite::cmp_points;
    use crate::exact::limit::Point;
    use std::cmp::Ordering;
    let ([letter], [g]) = (letters, given) else { return None };
    if g.hole.is_some() {
        return None;
    }
    let e = crate::parser::parse_with(claim, &crate::expand::names()).ok()?;
    let end = |x: &End| -> Option<Option<(Point, bool)>> {
        match x {
            None => Some(None),
            Some((t, c)) => {
                let e = crate::parser::parse_with(t, &crate::expand::names()).ok()?;
                Some(Some((Point::Finite(crate::exact::term_of(&e, params)?), *c)))
            }
        }
    };
    let (lo, hi) = (end(&g.lo)?, end(&g.hi)?);
    let list = crate::limits_state::row::of_letter(&e, letter, params)?;
    let holds = |r: &crate::limits_state::cases::Range| {
        let low = match (&r.lo, &lo) {
            (None, _) => true,
            (Some(_), None) => false,
            (Some((a, c)), Some((b, d))) => match cmp_points(&Point::Finite(a.clone()), b) {
                Some(Ordering::Less) => true,
                Some(Ordering::Equal) => *c || !d,
                _ => false,
            },
        };
        let high = match (&r.hi, &hi) {
            (None, _) => true,
            (Some(_), None) => false,
            (Some((a, c)), Some((b, d))) => match cmp_points(&Point::Finite(a.clone()), b) {
                Some(Ordering::Greater) => true,
                Some(Ordering::Equal) => *c || !d,
                _ => false,
            },
        };
        low && high
    };
    let state = list.iter().find(|r| holds(r))?.state.as_ref()?;
    let real = if g.real_part { format!("。実数の {} で計算しました", screen_name(letter)) } else { String::new() };
    Some(format!("値 {}（{} のとき{real}）", state.told(), g.text))
}
