//! 最小・最大と、それを取る点の公式: $\operatorname{argmin}_xf(x)=\operatorname{argmax}_x(-f(x))$・$\min_xf(x)=-\max_x(-f(x))$・
//! $\operatorname{argmax}_\theta L(\theta)=\operatorname{argmax}_\theta\log L(\theta)$、決めていない文字のある 2 次式の $\operatorname{argmin}_x(x-a)^2=a$。
//!
//! 決めていない関数は、最小・最大を取るどの関数でも。中身が $af+b$（a は数）か、$f$ の増加関数（$\log$・$\exp$・$\sqrt{\ }$）のときだけ、
//! $f$ の最小・最大にそろえて比べる

use super::open_letters::{formula, compared, guarded, inlined, Verdict};
use super::{Read, Sheet};
use crate::derivatives::{answer, Answer};
use crate::exact::num::{rat_of_literal, Rat};
use crate::functions::Func;
use crate::parser::{BinOp, Constant, Expr};
use crate::views::set_of_sets::{matching, outside};

/// `{argmin}_(x∈S)本体` など
struct Side {
    /// 前の符号
    minus: bool,
    /// 取る点（値でなく）
    place: bool,
    most: bool,
    /// 動く文字と範囲の文
    over: String,
    body: String,
}

const HEADS: [(&str, bool, bool); 6] = [("{argmin}_(", true, false), ("{argmax}_(", true, true), ("@choicemin(", false, false), ("@choicemax(", false, true), ("@min(", false, false), ("@max(", false, true)];

fn side(t: &str) -> Option<Side> {
    let t = crate::views::set_of_sets::bare(t);
    let (minus, t) = t.strip_prefix('-').map_or((false, t), |r| (true, crate::views::set_of_sets::bare(r)));
    let (head, place, most) = HEADS.into_iter().find(|h| t.starts_with(h.0))?;
    let end = head.len() - 1 + matching(&t[head.len() - 1..])?;
    let body = t[end + 1..].trim();
    // $-\max_xf(x)+3$ は $(-\max_xf(x))+3$（`extremum_pairs.rs` が読む）
    if minus && outside(body, |c| matches!(c, '+' | '-')).iter().any(|x| x.0 > 0) {
        return None;
    }
    (!body.is_empty()).then(|| Side { minus, place, most, over: t[head.len()..end].chars().filter(|c| !c.is_whitespace()).collect(), body: body.into() })
}

/// 動く文字（範囲の無いものか `x∈…`）
fn moving(over: &str) -> Option<String> {
    let v = over.split(['∈', ';']).next()?;
    let v = v.trim_matches(['{', '}']);
    (!v.is_empty() && v.chars().all(char::is_alphanumeric)).then(|| v.to_string())
}

/// $af+b$（`place` なら、増加関数の中も）。f の名前・a・b と、f が正でないといけないか
fn affine(e: &Expr, v: &str, place: bool) -> Option<(String, Rat, Rat, bool)> {
    let go = |e: &Expr| affine(e, v, place);
    let number = |e: &Expr| if let Expr::Num(k) = e { rat_of_literal(*k) } else { None };
    Some(match e {
        Expr::Apply { name, primes: 0, args } if matches!(args.as_slice(), [Expr::Var(x)] if x == v) => (name.clone(), Rat::ONE, Rat::ZERO, false),
        Expr::Neg(a) => go(a).map(|(f, a, b, p)| (f, -a, -b, p))?,
        Expr::Bin(BinOp::Add | BinOp::Sub, a, b) => {
            let sign = if matches!(e, Expr::Bin(BinOp::Sub, ..)) { -Rat::ONE } else { Rat::ONE };
            if let Some(k) = number(b) {
                go(a).map(|(f, a, b, p)| (f, a, b + k * sign, p))?
            } else {
                let k = number(a)?;
                go(b).map(|(f, a, b, p)| (f, a * sign.clone(), b * sign + k, p))?
            }
        }
        Expr::Bin(BinOp::Mul, a, b) => {
            let (k, e) = number(a).map(|k| (k, b)).or_else(|| number(b).map(|k| (k, a)))?;
            (k != Rat::ZERO).then_some(())?;
            go(e).map(|(f, a, b, p)| (f, a * k.clone(), b * k, p))?
        }
        Expr::Bin(BinOp::Div, a, b) => match (&**a, &**b) {
            (Expr::Call(Func::Ln, _), Expr::Call(Func::Ln, c)) if place && matches!(c.first(), Some(Expr::Num(c)) if *c > 1.0) => go(a)?,
            (a, b) => {
                let k = number(b).filter(|k| *k != Rat::ZERO)?;
                go(a).map(|(f, a, b, p)| (f, a / k.clone(), b / k, p))?
            }
        },
        Expr::Bin(BinOp::Pow, a, b) if place && **a == Expr::Const(Constant::E) => go(b)?,
        Expr::Call(Func::Exp, a) if place => go(a.first()?)?,
        Expr::Call(Func::Ln | Func::Log10 | Func::Sqrt, a) if place => {
            // 中身は f そのもの（符号と、ずれの無いもの）だけ
            let (f, a, b, _) = go(a.first()?)?;
            (a > Rat::ZERO && b == Rat::ZERO).then_some((f, a, b, true))?
        }
        _ => return None,
    })
}

pub(crate) fn read(line: &str, sheet: &Sheet, notes: &mut Vec<String>) -> Read {
    Ok(guarded(told(line.trim(), sheet, notes), line.trim(), sheet, &|l| formula(told(l, sheet, &mut Vec::new()))))
}

fn told(t: &str, sheet: &Sheet, notes: &mut Vec<String>) -> Option<String> {
    if !HEADS.iter().any(|h| t.contains(h.0)) || t.contains(['⇒', '⇔', '⟦', '∧', '∨']) {
        return None;
    }
    let cuts = outside(t, |c| "=<>≤≥≠,".contains(c));
    let (at, end, sign) = match cuts.as_slice() {
        [(k, '=')] => (*k, k + 1, '='),
        [(k, '≤')] => (*k, k + '≤'.len_utf8(), '≤'),
        [(k, '<'), (j, '=')] if *j == k + 1 => (*k, k + 2, '≤'),
        _ => return None,
    };
    let (left, right) = (t[..at].trim(), t[end..].trim());
    let done = |kind: String| Some(answer(Answer { kind, latex: String::new() }));
    if let (Some(l), Some(r)) = (side(left), side(right)) {
        let v = moving(&l.over)?;
        (l.over == r.over && l.place == r.place && !(l.place && (l.minus || r.minus)) && (sign == '=' || !l.place)).then_some(())?;
        let usual: Vec<String> = ["f", "g", "h", "F", "G", "L", "J", "u", "phi"].iter().map(|s| (*s).to_string()).filter(|n| *n != v && !crate::derivatives::taken(sheet, n)).collect();
        let parts = |s: &Side| -> Option<(String, Rat, Rat, bool)> { affine(&crate::parser::parse_with(&s.body, &usual).ok()?, &v, s.place) };
        let ((f, a, b, p), (g, c, d, q)) = (parts(&l)?, parts(&r)?);
        (f == g).then_some(())?;
        let name = crate::expand::screen_name(&f);
        notes.push(format!("{name} は、最小・最大を取る{}どの関数でもと読みました", if p || q { "、値が正の" } else { "" }));
        // f の最大（真）か最小か
        let (up, down) = (l.most == (a > Rat::ZERO), r.most == (c > Rat::ZERO));
        if l.place {
            return done(if up == down {
                format!("成り立つ（真）。どちらも {name} が最{}になる点です", if up { "大" } else { "小" })
            } else {
                let example = if p || q { "1 + x²" } else { "x²" };
                format!("成り立たない（偽）。左辺は {name} が最{}、右辺は最{}になる点です（{name} = {example} なら、最小になる点は 0 だけで、0 で最大になりません）", if up { "大" } else { "小" }, if down { "大" } else { "小" })
            });
        }
        let signed = |s: &Side, x: Rat| if s.minus { -x } else { x };
        let (a, b, c, d) = (signed(&l, a), signed(&l, b), signed(&r, c), signed(&r, d));
        if a == c && b == d && (up == down || sign == '≤' && (up != (a > Rat::ZERO)) && (down == (a > Rat::ZERO))) {
            return done(format!("成り立つ（真）。{}", if up == down { format!("両辺とも {name} の最{}の同じ式です", if up { "大値" } else { "小値" }) } else { "最小値は最大値以下です".into() }));
        }
        for (low, high) in [(0i64, 1i64), (-1, 1), (1, 3), (-2, 3)] {
            let pick = |m: bool| Rat::from(if m { high } else { low });
            let (x, y) = (a.clone() * pick(up) + b.clone(), c.clone() * pick(down) + d.clone());
            if sign == '=' && x != y || sign == '≤' && x > y {
                return done(format!("成り立たない（偽）。反例: {name} の最小値が {low}、最大値が {high} のとき、左辺 {x}・右辺 {y}"));
            }
        }
        return None;
    }
    // 2 次式の最小・最大を取る点が、文字の式
    let l = side(left)?;
    (l.place && sign == '=').then_some(())?;
    let v = moving(&l.over)?;
    (l.over == v || l.over == format!("{v}∈ℝ")).then_some(())?;
    let names: Vec<String> = sheet.functions().keys().cloned().collect();
    let body = inlined(&crate::parser::parse_with(&l.body, &names).ok()?, sheet, None)?;
    let point = crate::parser::parse(right.trim_start_matches('⦃').trim_end_matches('⦄')).ok()?;
    let mut free = Vec::new();
    body.collect_vars(&mut free);
    free.retain(|n| *n != v && !sheet.params.contains_key(n));
    (!free.is_empty() && free.len() <= 4 && !point.uses_var(&v)).then_some(())?;
    let d = crate::diff::diff(&body, &v).ok()?;
    let dd = crate::diff::diff(&d, &v).ok()?;
    let bend = crate::discrete::complex_letters::value(&dd, sheet.params).map(|v| v.0)?;
    (bend.im == 0.0 && bend.re.abs() > 1e-9 && (bend.re > 0.0) != l.most).then_some(())?;
    let slope = d.substitute(&|n| (n == v).then(|| point.clone()));
    let list = free.iter().map(|n| crate::expand::screen_name(n)).collect::<Vec<_>>().join("、");
    match compared(&slope, &Expr::Num(0.0), sheet)? {
        Verdict::True => done(format!("成り立つ（真）。どの {list} でも（{v} の 2 次式で、導関数が 0 になるただ 1 つの値です）")),
        // 右辺が数だけの行は、文字を決める条件
        Verdict::False(why) => {
            let mut used = Vec::new();
            point.collect_vars(&mut used);
            used.retain(|n| free.contains(n));
            (!used.is_empty()).then_some(())?;
            let with = why.split(" のとき").next().unwrap_or_default().to_string();
            done(format!("成り立たない（偽）。反例: {with} のとき、導関数が右辺の値で 0 になりません"))
        }
    }
}
