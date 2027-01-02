//! 次元の公式: 部分空間の文字 2 つの $\dim(U+V)+\dim(U\cap V)=\dim U+\dim V$ と、行列 1 つの $\operatorname{rank}A+\dim\ker A=n$（$A\in M_{m,n}$）。
//!
//! どちらも、いくつかの 0 以上の整数だけで決まる文に直す。
//!
//! - 部分空間 U・V: $a=\dim(U\cap V)$、$b=\dim U-a$、$c=\dim V-a$ はどんな 0 以上の整数にもなり、$\dim(U+V)=a+b+c$。
//!   条件 $U\cap V=\{0\}$ は $a=0$、$U\subset V$ は $b=0$、$U=V$ は $b=c=0$。全体の次元 n は、$a+b+c$ 以上のどの整数でも
//! - m 行 n 列の行列 A: 階数 r は $0\le r\le\min(m,n)$ のどの整数にもなり、$\dim\ker A=n-r$、転置の核は $m-r$ 次元
//!
//! 反例は小さい整数で探し、無ければ、0 以上の実数の文として今までの判定で示す

use fieldnum::trees::CollectTree as _;
use std::collections::BTreeMap;

use super::{Read, Sheet};
use crate::derivatives::{answer, Answer};
use crate::generic::Scan;
use crate::parser::{parse_formula, BinOp, Chain, Expr, Formula, Rel, Tok};
use crate::views::set_of_sets::{bare, split};

/// 部分空間の文字か
fn space(n: &str) -> bool {
    let head = n.split('_').next().unwrap_or(n);
    head.trim_end_matches(|c: char| c.is_ascii_digit()).len() == 1 && head.starts_with(['U', 'V', 'W', 'X', 'Y', 'S', 'M', 'N', 'L'])
}

fn squeezed(t: &str) -> String {
    t.chars().filter(|c| !c.is_whitespace()).collect()
}

/// `{0}` の届き方
const ZERO: [&str; 3] = ["⦃0⦄", "@fracpart(0)", "{0}"];

/// 条件 $U\cap V=\{0\}$・$U\subset V$ の、a, b, c の等式
fn condition(t: &str, u: &str, v: &str) -> Option<String> {
    let t = squeezed(bare(t)).replace('_', "");
    let meet = [format!("{u}∩{v}"), format!("{v}∩{u}")];
    if let Some((l, r)) = t.split_once('=') {
        if meet.iter().any(|m| m == l || m == r) && [l, r].iter().any(|x| ZERO.contains(x)) {
            return Some("a=0".into());
        }
        let both = |x: &str, y: &str| l == x && r == y || l == y && r == x;
        if both(u, v) {
            return Some("b=0∧c=0".into());
        }
        if meet.iter().any(|m| both(m, u)) {
            return Some("b=0".into());
        }
        if meet.iter().any(|m| both(m, v)) {
            return Some("c=0".into());
        }
        return None;
    }
    let (l, r) = t.split_once(['⊂', '⊆'])?;
    if l == u && r == v {
        Some("b=0".into())
    } else if l == v && r == u {
        Some("c=0".into())
    } else {
        None
    }
}

/// 和の空間に名前を付けた行 $U+W=V$・$U\oplus W=V$ の、名前と、直和か
fn named_sum(l: &str, u: &str, v: &str) -> Option<(String, bool)> {
    let t = squeezed(l).replace('_', "");
    let (x, y) = t.split_once('=')?;
    let sum = |x: &str| [(u, v), (v, u)].iter().find_map(|(p, q)| if x == format!("{p}+{q}") { Some(false) } else if x == format!("{p}⊕{q}") { Some(true) } else { None });
    let (name, direct) = sum(x).map(|d| (y, d)).or_else(|| sum(y).map(|d| (x, d)))?;
    (space(name) && name != u && name != v && name.len() <= 2).then(|| (name.to_string(), direct))
}

/// `@dim …` を、数の式に
fn counted(text: &str, of: &dyn Fn(&str) -> Option<String>) -> Option<String> {
    let mut now = text.to_string();
    while let Some(at) = now.find("@dim") {
        let rest = &now[at + 4..];
        let s = Scan::new(rest)?;
        let mut end = 0;
        // @ker A・Im A も 1 つの対象
        while matches!(s.tok(end), Some(Tok::Op(_))) || matches!(s.tok(end), Some(Tok::Var(v)) if v == "Im") || matches!(s.tok(end), Some(Tok::Func(_))) {
            end += 1;
        }
        let close = if s.tok(end) == Some(&Tok::LParen) { s.close(end)? } else { end };
        let close = if s.tok(close + 1) == Some(&Tok::Caret) { s.close(close + 2)? } else { close };
        let value = of(&squeezed(bare(s.chars(0, s.end(close)).trim())))?;
        now = format!("{}({value}){}", &now[..at], s.chars(s.end(close), s.len()));
    }
    Some(now)
}

pub(crate) fn read(line: &str, sheet: &Sheet, notes: &mut Vec<String>) -> Read {
    Ok(spaces(line.trim(), sheet, notes).or_else(|| matrix(line.trim(), sheet)))
}

/// 部分空間 2 つの文
fn spaces(t: &str, sheet: &Sheet, notes: &mut Vec<String>) -> Option<String> {
    // $\dim U=\dim V$ の下の $U=V$ も
    let relation = || t.len() < 40 && t.contains(['=', '⊂', '⊆']) && !t.contains(['@', '^']) && sheet.lines.iter().any(|l| l.contains("@dim"));
    if !(t.contains("@dim") || relation()) || t.contains("@ker") || t.contains("@rank") || t.contains(['⟦', '∀', '∃', '|', '∣']) || t.contains("@forall") {
        return None;
    }
    let mut names: Vec<String> = Scan::new(t)?.names().into_iter().filter(|n| space(n)).collect();
    names.sort();
    names.dedup();
    // n は全体の次元
    let others: Vec<String> = Scan::new(t)?.names().into_iter().filter(|n| !space(n)).collect();
    if names.len() != 2 || others.iter().any(|n| n != "n") {
        return None;
    }
    let (u, v) = (names[0].clone(), names[1].clone());
    let set = |n: &str| sheet.params.contains_key(n) || crate::expand::is_defined(n) || sheet.lines.iter().any(|l| crate::generic::left_name(l).as_deref() == Some(n) && condition(l, &u, &v).is_none());
    if set(&u) || set(&v) || others.iter().any(|n| set(n)) {
        return None;
    }
    let end = sheet.lines.iter().position(|l| l.trim() == t).unwrap_or(sheet.lines.len());
    // 和に付けた名前 V
    let whole = sheet.lines[..end].iter().find_map(|l| Some((l.trim(), named_sum(l, &squeezed(&u), &squeezed(&v))?)));
    // W_1 の字句は W1
    let of = |x: &str| -> Option<String> {
        let x = x.replace('_', "");
        let x = x.as_str();
        let (u, v) = (squeezed(&u), squeezed(&v));
        Some(if x == u {
            "a+b".into()
        } else if x == v {
            "a+c".into()
        } else if x == format!("{u}∩{v}") || x == format!("{v}∩{u}") {
            "a".into()
        } else if x == format!("{u}+{v}") || x == format!("{v}+{u}") || whole.as_ref().is_some_and(|w| w.1 .0 == x) {
            "a+b+c".into()
        } else if x == format!("{u}⊕{v}") {
            "b+c+2a".into()
        } else if ZERO.contains(&x) {
            "0".into()
        } else {
            return None;
        })
    };
    // 条件の行。$\dim V=3$ も
    let mut given: Vec<String> = Vec::new();
    if whole.as_ref().is_some_and(|w| w.1 .1) {
        given.push("a=0".into());
    }
    let about = |l: &str| whole.as_ref().is_some_and(|w| w.0 != l && crate::generic::uses(l, &w.1 .0));
    for l in sheet.lines[..end].iter().map(|l| l.trim()).filter(|l| *l != t && whole.as_ref().is_none_or(|w| w.0 != *l) && (about(l) || crate::generic::uses(l, &names[0]) || crate::generic::uses(l, &names[1]))) {
        let numbers = || l.contains("@dim").then(|| counted(l, &of)).flatten().filter(|g| Scan::new(g).is_some_and(|s| s.names().iter().all(|n| matches!(n.as_str(), "a" | "b" | "c"))));
        given.push(condition(l, &u, &v).or_else(numbers)?);
    }
    if !given.is_empty() {
        notes.push("上の行を条件にしました".into());
    }
    if !others.is_empty() {
        given.push("n>=a+b+c".into());
    }
    let (body, sign) = match split(t, |c| matches!(c, '⇒' | '⇔')).as_slice() {
        [one] => (one.to_string(), None),
        [p, q] => (q.trim_start_matches(['⇒', '⇔']).to_string(), Some((p.to_string(), t.contains('⇔')))),
        _ => return None,
    };
    let side = |x: &str| condition(x, &u, &v).or_else(|| counted(x, &of));
    let goal = side(&body)?;
    let text = match sign {
        None => goal,
        Some((p, true)) => format!("({})⇔({goal})", side(&p)?),
        Some((p, false)) => format!("({})⇒({goal})", side(&p)?),
    };
    let free: Vec<&str> = ["a", "b", "c"].into_iter().chain(others.first().map(|_| "n")).collect();
    let (truth, at) = decided(&given, &text, &free, sheet)?;
    let (u, v) = (crate::views::choice::greek(&u), crate::views::choice::greek(&v));
    let kind = if truth {
        format!("成り立つ（真）。有限次元のどの部分空間 {u}、{v} でも")
    } else {
        let g = |n: &str| at.get(n).copied().unwrap_or(0);
        let whole = if others.is_empty() { String::new() } else { format!("、全体の次元 n = {}", g("n")) };
        format!("成り立たない（偽）。反例: dim {u} = {}、dim {v} = {}、dim({u} ∩ {v}) = {}、dim({u} + {v}) = {}{whole}", g("a") + g("b"), g("a") + g("c"), g("a"), g("a") + g("b") + g("c"))
    };
    Some(answer(Answer { kind, latex: String::new() }))
}

/// 行列 1 つの階数と核の次元の文 $\forall A\in M_{m,n}(\mathbb R)\ \dots$
fn matrix(t: &str, sheet: &Sheet) -> Option<String> {
    let whole = t.strip_prefix("@forall").filter(|r| r.starts_with('('))?;
    let close = crate::views::set_of_sets::matching(whole)?;
    let (head, body) = (&whole[1..close], bare(whole[close + 1..].trim()));
    let (name, size) = head.split_once('∈')?;
    let name = name.trim();
    let size = squeezed(size);
    let size = size.strip_prefix("M_(").and_then(|r| r.strip_suffix(")(ℝ)")).or_else(|| size.strip_prefix("ℝ^(").and_then(|r| r.strip_suffix(')')))?;
    let (m, n) = size.split_once([',', '×']).unwrap_or((size, size));
    let fits = |s: &str| s.parse::<u32>().is_ok_and(|v| (1..1000).contains(&v)) || s.len() == 1 && s.starts_with(|c: char| c.is_ascii_lowercase()) && !sheet.params.contains_key(s) && !crate::expand::is_defined(s);
    if !fits(m) || !fits(n) || name.len() != 1 || !body.contains("@dim") && !body.contains("@rank") || body.contains(['⟦', '∣', '⦃']) || body.contains("@forall") || body.contains("@exists") {
        return None;
    }
    let same = |x: &str| [name.to_string(), format!("{name}^(T)"), format!("{name}^(T){name}"), format!("{name}{name}^(T)")].iter().position(|y| y == bare(x));
    let of = |x: &str| -> Option<String> {
        if let Some(y) = x.strip_prefix("@ker") {
            // 核の次元は、列の数 − 階数
            return Some(format!("{}-r", if matches!(same(y)?, 0 | 2) { n } else { m }));
        }
        let y = x.strip_prefix("Im").or_else(|| x.strip_prefix("@im"))?;
        same(y).map(|_| "r".to_string())
    };
    let mut text = counted(body, &of)?;
    while let Some(at) = text.find("@rank") {
        let rest = &text[at + 5..];
        let s = Scan::new(rest)?;
        let mut end = if s.tok(0) == Some(&Tok::LParen) { s.close(0)? } else { 0 };
        if s.tok(end + 1) == Some(&Tok::Caret) {
            end = s.close(end + 2)?;
        }
        same(&squeezed(&s.chars(0, s.end(end))))?;
        text = format!("{}r{}", &text[..at], s.chars(s.end(end), s.len()));
    }
    if crate::generic::uses(&text, name) {
        return None;
    }
    let given = vec![format!("r<={m}"), format!("r<={n}")];
    let mut free = vec!["r"];
    for x in [m, n] {
        if x.parse::<u32>().is_err() && !free.contains(&x) {
            free.push(x);
        }
    }
    let extra: Vec<String> = free[1..].iter().map(|x| format!("{x}>=1")).collect();
    let (truth, at) = decided(&given.into_iter().chain(extra).collect::<Vec<_>>(), &text, &free, sheet)?;
    let said = |x: &str| x.parse::<i64>().ok().or_else(|| at.get(x).copied());
    let kind = if truth {
        format!("成り立つ（真）。どの {m} 行 {n} 列の行列 {name} でも（dim ker {name} = {n} − rank {name}）")
    } else {
        format!("成り立たない（偽）。反例: 階数が {} の {} 行 {} 列の行列", at.get("r")?, said(m)?, said(n)?)
    };
    Some(answer(Answer { kind, latex: String::new() }))
}

/// 0 以上の整数の文字 `free` の文が、条件の下でいつも成り立つか。反例があればその値
fn decided(given: &[String], goal: &str, free: &[&str], sheet: &Sheet) -> Option<(bool, BTreeMap<String, i64>)> {
    let text = if given.is_empty() { goal.to_string() } else { format!("({})⇒({goal})", given.iter().map(|g| format!("({g})")).collect::<Vec<_>>().join("∧")) };
    let f = parse_formula(&text, &[]).ok()?;
    let mut names = Vec::new();
    f.collect_vars(&mut names);
    if names.iter().any(|n| !free.contains(&n.as_str())) {
        return None;
    }
    // 小さい整数と、文の中の数のまわりで
    let mut most = 4i64;
    let _ = f.rewrite_exprs(&|e| {
        if let Expr::Num(v) = e {
            MOST.with(|m| m.set(m.get().max(*v as i64 + 1)));
        }
        None
    });
    most = most.max(MOST.with(|m| m.replace(0)).min(12));
    let mut at = vec![0i64; free.len()];
    loop {
        let value = |n: &str| free.iter().position(|m| *m == n).map(|k| at[k] as f64);
        if truth(&f, &value)? == false {
            return Some((false, free.iter().map(|n| n.to_string()).zip(at.iter().copied()).collect_tree()));
        }
        let Some(k) = (0..at.len()).find(|&k| at[k] < most) else { break };
        at[k] += 1;
        at[..k].iter_mut().for_each(|x| *x = 0);
    }
    let whole = format!("{}({text})", free.iter().map(|n| format!("@forall({n}∈[0,∞)) ")).collect::<String>());
    let kind = crate::expand::isolated(|| crate::judge::statement_row(&whole, sheet.params)?.ok().map(|p| crate::expand::kind_label().unwrap_or_else(|| p.kind_label())))?;
    kind.starts_with("成り立つ（真）").then(|| (true, BTreeMap::new()))
}

thread_local! {
    static MOST: std::cell::Cell<i64> = const { std::cell::Cell::new(0) };
}

fn value(e: &Expr, at: &dyn Fn(&str) -> Option<f64>) -> Option<f64> {
    use crate::functions::Func;
    Some(match e {
        Expr::Num(v) => *v,
        Expr::Var(n) => at(n)?,
        Expr::Neg(a) => -value(a, at)?,
        Expr::Bin(op, a, b) => {
            let (a, b) = (value(a, at)?, value(b, at)?);
            match op {
                BinOp::Add => a + b,
                BinOp::Sub => a - b,
                BinOp::Mul => a * b,
                _ => return None,
            }
        }
        Expr::Call(Func::Min, v) => v.iter().map(|x| value(x, at)).collect::<Option<Vec<_>>>()?.into_iter().fold(f64::INFINITY, f64::min),
        Expr::Call(Func::Max, v) => v.iter().map(|x| value(x, at)).collect::<Option<Vec<_>>>()?.into_iter().fold(f64::NEG_INFINITY, f64::max),
        _ => return None,
    })
}

fn truth(f: &Formula, at: &dyn Fn(&str) -> Option<f64>) -> Option<bool> {
    Some(match f {
        Formula::Chain(Chain { exprs, rels, .. }) => {
            let v: Vec<f64> = exprs.iter().map(|e| value(e, at)).collect::<Option<_>>()?;
            rels.iter().zip(v.windows(2)).all(|(r, w)| match r {
                Rel::Eq => w[0] == w[1],
                Rel::Le => w[0] <= w[1],
                Rel::Ge => w[0] >= w[1],
                Rel::Lt => w[0] < w[1],
                Rel::Gt => w[0] > w[1],
            })
        }
        Formula::Ne(a, b) => value(a, at)? != value(b, at)?,
        Formula::Not(a) => !truth(a, at)?,
        Formula::And(v) => v.iter().map(|g| truth(g, at)).collect::<Option<Vec<_>>>()?.into_iter().all(|t| t),
        Formula::Or(v) => v.iter().map(|g| truth(g, at)).collect::<Option<Vec<_>>>()?.into_iter().any(|t| t),
        Formula::Implies(a, b) => !truth(a, at)? || truth(b, at)?,
        Formula::Iff(a, b) => truth(a, at)? == truth(b, at)?,
        _ => return None,
    })
}
