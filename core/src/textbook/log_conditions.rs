//! 条件の中の対数を、累乗の条件に: $n\ge\log_2\frac{b-a}\varepsilon\Rightarrow\frac{b-a}{2^n}\le\varepsilon$ の条件は $\frac{b-a}\varepsilon>0$ かつ $2^n\ge\frac{b-a}\varepsilon$。
//!
//! 底が 1 より大きい数なら、対数は増加するので同じ条件（真数が正でない所では、対数の条件は成り立たない）。「ならば」の前だけを直す
//!
//! $\exists C>0\,\exists n_0\,\forall n\ge n_0\ f(n)\le Cg(n)$ は、$f=O(g)$ の定義の文。比の極限で $f=O(g)$ が真と分かれば、真と答える

use super::{Read, Sheet};
use crate::derivatives::{answer, Answer};
use crate::views::set_of_sets::{bare, matching, outside, split};

pub(crate) fn read(line: &str, sheet: &Sheet, notes: &mut Vec<String>) -> Read {
    let t = line.trim();
    Ok(powers(t).or_else(|| rounded(t)).or_else(|| bounded(t, sheet, notes)))
}

/// 頭の `@forall(…)` の並びと、残り
fn heads(t: &str) -> Option<(&str, &str)> {
    let mut at = 0;
    while t[at..].trim_start().starts_with("@forall(") {
        let open = at + t[at..].find('(')?;
        at = open + matching(&t[open..])? + 1;
    }
    Some((&t[..at], t[at..].trim()))
}

/// `@logbase(b) Y` の全体なら、b と Y
fn logarithm(s: &str) -> Option<(&str, &str)> {
    let rest = s.trim().strip_prefix("@logbase")?;
    let end = matching(rest)?;
    let (b, y) = (rest[1..end].trim(), rest[end + 1..].trim());
    let whole = y.starts_with('(') && matching(y) == Some(y.len() - 1) || !y.is_empty() && y.chars().all(|c| c.is_alphanumeric() || matches!(c, '{' | '}'));
    (b.parse::<f64>().is_ok_and(|b| b > 1.0) && whole).then_some((b, y))
}

fn powers(t: &str) -> Option<String> {
    if !t.contains("@logbase(") || !t.contains('⇒') {
        return None;
    }
    let (front, body) = heads(t)?;
    let body = bare(body);
    let parts = split(body, |c| matches!(c, '⇒' | '⇔'));
    let ([given, claim], false) = (parts.as_slice(), body.contains('⇔')) else { return None };
    let mut hit = false;
    let given: Vec<String> = split(given, |c| matches!(c, '∧' | ','))
        .into_iter()
        .map(|p| {
            let p = bare(p);
            let new = (|| {
                let cuts = outside(p, |c| "=<>≤≥".contains(c));
                let (at, end) = match cuts.as_slice() {
                    [(k, c)] => (*k, k + c.len_utf8()),
                    [(k, _), (j, '=')] if *j == k + 1 => (*k, k + 2),
                    _ => return None,
                };
                let (l, sign, r) = (p[..at].trim(), &p[at..end], p[end..].trim());
                Some(match (logarithm(l), logarithm(r)) {
                    (None, Some((b, y))) => format!("({y}>0)∧(({b})^({l}){sign}{y})"),
                    (Some((b, y)), None) => format!("({y}>0)∧({y}{sign}({b})^({r}))"),
                    _ => return None,
                })
            })();
            hit |= new.is_some();
            new.unwrap_or_else(|| format!("({p})"))
        })
        .collect();
    let new = format!("{}⇒{claim}", given.join("∧"));
    hit.then(|| if front.is_empty() { new } else { format!("{front} ({new})") })
}

/// 整数 $m$ と丸めた数の比べ方: $m\le\lfloor x\rfloor\iff m\le x$・$\lceil x\rceil\le m\iff x\le m$（整数の文字の多項式だけ）
fn rounded(t: &str) -> Option<String> {
    if !t.starts_with("@forall(") || !t.contains("floor(") && !t.contains("ceil(") || t.contains(['⇒', '⇔', '∧', '∨', ';']) {
        return None;
    }
    let (front, body) = heads(t)?;
    // 動く文字は、どれも整数
    let squeezed: String = front.chars().filter(|c| !c.is_whitespace()).collect();
    (squeezed.matches("@forall(").count() == squeezed.matches("∈ℕ").count() + squeezed.matches("∈ℤ").count()).then_some(())?;
    let body = bare(body);
    let cuts = outside(body, |c| "=<>≤≥,".contains(c));
    let (at, end, less, strict) = match cuts.as_slice() {
        [(k, c @ ('<' | '>'))] => (*k, k + 1, *c == '<', true),
        [(k, c @ ('<' | '>')), (j, '=')] if *j == k + 1 => (*k, k + 2, *c == '<', false),
        [(k, c @ ('≤' | '≥'))] => (*k, k + c.len_utf8(), *c == '≤', false),
        _ => return None,
    };
    let (l, r) = (body[..at].trim(), body[end..].trim());
    let inside = |s: &str, w: &str| -> Option<String> {
        let rest = s.strip_prefix(w)?.trim_start();
        (rest.starts_with('(') && matching(rest) == Some(rest.len() - 1)).then(|| rest.to_string())
    };
    let whole = |s: &str| {
        fn plain(e: &crate::parser::Expr) -> bool {
            use crate::parser::{BinOp, Expr};
            match e {
                Expr::Num(v) => v.fract() == 0.0,
                Expr::Var(_) => true,
                Expr::Neg(a) => plain(a),
                Expr::Bin(BinOp::Add | BinOp::Sub | BinOp::Mul, a, b) => plain(a) && plain(b),
                Expr::Bin(BinOp::Pow, a, k) => plain(a) && matches!(**k, Expr::Num(k) if k >= 0.0 && k.fract() == 0.0),
                _ => false,
            }
        }
        crate::parser::parse(s).is_ok_and(|e| {
            let mut v = Vec::new();
            e.collect_vars(&mut v);
            plain(&e) && v.iter().all(|n| squeezed.contains(&format!("({}∈", crate::generic::written(n))))
        })
    };
    // 小さい側・大きい側
    let (small, big) = if less { (l, r) } else { (r, l) };
    let (a, b) = if let Some(x) = inside(big, "floor").filter(|_| !strict && whole(small)) {
        (small.to_string(), x)
    } else if let Some(x) = inside(big, "ceil").filter(|_| strict && whole(small)) {
        (small.to_string(), x)
    } else if let Some(x) = inside(small, "ceil").filter(|_| !strict && whole(big)) {
        (x, big.to_string())
    } else if let Some(x) = inside(small, "floor").filter(|_| strict && whole(big)) {
        (x, big.to_string())
    } else {
        return None;
    };
    Some(format!("{front} {a}{}{b}", if strict { "<" } else { "<=" }))
}

/// $\exists C>0\,\exists N\,\forall n\ge N\ f\le Cg$
fn bounded(t: &str, sheet: &Sheet, notes: &mut Vec<String>) -> Option<String> {
    let s: String = t.chars().filter(|c| !c.is_whitespace()).collect();
    let rest = s.strip_prefix("@exists(")?;
    let (c, rest) = rest.split_once("∈(0,∞))@exists(")?;
    let (n0, rest) = rest.split_once("∈ℕ)@forall(")?;
    let (n, rest) = rest.split_once("∈ℤ∩[")?;
    let _ = rest.strip_prefix(&format!("{n0},∞))"))?;
    // 空白を残した本体
    let at = t.rfind("@forall")? + "@forall".len();
    let body = bare(t[at + matching(&t[at..])? + 1..].trim());
    (n == "n" && c.chars().count() == 1).then_some(())?;
    let cuts = outside(body, |c| "=<>≤≥≠∧∨⇒⇔,".contains(c));
    let (k, end) = match cuts.as_slice() {
        [(k, '<' | '>'), (j, '=')] if *j == k + 1 => (*k, k + 2),
        [(k, c @ ('≤' | '≥'))] => (*k, k + c.len_utf8()),
        _ => return None,
    };
    // $f\ge cg$ は $g=O(f)$
    let below = body[k..].starts_with(['>', '≥']);
    let (f, g) = (body[..k].trim(), body[end..].trim());
    let (e, h) = (crate::parser::parse(f).ok()?, crate::parser::parse(g).ok()?);
    // 右辺は C について 1 次で、C を 1 にした式が g
    (!e.uses_var(c) && h.uses_var(c)).then_some(())?;
    let slope = crate::diff::diff(&h, c).ok()?;
    let zero = h.substitute(&|v| (v == c).then_some(crate::parser::Expr::Num(0.0)));
    let none = crate::eval::Params::new();
    let value = |e: &crate::parser::Expr, n: f64| crate::discrete::complex_letters::value(&e.substitute(&|v| (v == "n").then_some(crate::parser::Expr::Num(n))), &none).map(|v| v.0.re);
    (!slope.uses_var(c) && [3.0, 50.0].iter().all(|n| value(&zero, *n) == Some(0.0) && value(&slope, *n).is_some_and(|v| v > 0.0))).then_some(())?;
    let one = crate::generic::Scan::new(g)?;
    let mut size = String::new();
    let mut last = 0;
    for k in 0..one.len_tokens() {
        if matches!(one.tok(k), Some(crate::parser::Tok::Var(v)) if v == c) {
            size += &one.chars(last, one.start(k));
            size += "1 ";
            last = one.end(k);
        }
    }
    size += &one.chars(last, one.len());
    let text = if below { format!("@toward(n,∞)({size})=O({f})") } else { format!("@toward(n,∞)({f})=O({size})") };
    let kind = crate::expand::isolated(|| crate::views::look(&text, sheet.params, &crate::equation::Space::standard(), [-10.0, 10.0, -10.0, 10.0, -10.0, 10.0], true, "").map(|l| l.kind)).ok()?;
    kind.starts_with("成り立つ（真）").then_some(())?;
    // 下からの評価は、左辺が正のとき
    (!below || [50.0, 1e4].iter().all(|n| value(&e, *n).is_some_and(|v| v > 0.0))).then_some(())?;
    notes.push(format!("左辺 = {}(右辺) の定義の文です", if below { "Ω" } else { "O" }));
    Some(answer(Answer { kind: kind.replacen("成り立つ（真）", "成り立つ（真）。比が大きい n で有界なので、C と番号をとれます", 1), latex: String::new() }))
}
