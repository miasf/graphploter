//! $p$ 進の絶対値 $\lvert x\rvert_p$・付値 $v_p(x)$（文書 42 の ST9）を、前からある道が読める文に直す。
//!
//! `latex.ts` が、閉じた絶対値の下付き `|x|_p` を `@padicabs(p,x)` で渡す。ここでは
//!
//! - $v_2(12)$・$\nu_p(x)$・$\operatorname{ord}_p(x)$ を `@valuation(p,x)` に（$v$ を自分で決めた行・スライダーがあれば、そのまま）
//! - これらを使って決めた関数 $d(x,y)=\lvert x-y\rvert_2$ の呼び出しは、右辺に
//! - 引数が数とスライダーだけなら、厳密な分数に（$\lvert12\rvert_2=\frac14$）。1 つだけの行は、値と図の行（`views/unbounded/padic.rs`）なのでそのまま
//! - 整数を動く文字の式と数との比べは、割り切れる条件に（$\lvert x-3\rvert_2\le\frac14$ は $4\mid x-3$）。$\lvert e\rvert_p=0$ は $e=0$
//! - 番号のべき $\lvert2^n\rvert_2$ は $2^{-n}$ に（極限のため）
//!
//! 文字どうしの決まり（積の形・強い三角不等式）は、図の側（`views/unbounded/padic.rs`）が答える

use super::{Read, Sheet};
use crate::exact::num::{as_int, rat_of_literal, Int, Rat};
use crate::functions::Func;
use crate::padic;
use crate::parser::{BinOp, Expr};
use crate::views::set_of_sets::{bare, braced, matching, outside, split};

pub(crate) const NORM: &str = "@padicabs(";
pub(crate) const COUNT: &str = "@valuation(";
/// 組み込みと同じ、付値の定義の行 $v_p(x)=\max\{k\mid p^k\mid x\}$ の印
pub(crate) const DEFINED: &str = "@valuationdef(p,x)";

/// 有理数か ∞（$v_p(0)$）
#[derive(Debug, Clone, PartialEq)]
pub(crate) enum Value {
    Number(Rat),
    Endless,
}

impl Value {
    pub(crate) fn number(self) -> Option<Rat> {
        if let Value::Number(q) = self { Some(q) } else { None }
    }

    pub(crate) fn order(&self, o: &Value) -> std::cmp::Ordering {
        use std::cmp::Ordering::{Equal, Greater, Less};
        match (self, o) {
            (Value::Number(a), Value::Number(b)) => a.cmp(b),
            (Value::Endless, Value::Endless) => Equal,
            (Value::Endless, _) => Greater,
            _ => Less,
        }
    }
}

/// 有理数の計算（$p$ 進の値も）。決まらない文字・有理数でない計算があれば None、$p$ が素数でなければ Err
pub(crate) fn value(e: &Expr, of: &dyn Fn(&str) -> Option<Rat>) -> Result<Option<Value>, String> {
    let some = |q: Rat| Ok(Some(Value::Number(q)));
    let each = |v: &[Expr]| v.iter().map(|a| value(a, of)).collect::<Result<Option<Vec<Value>>, String>>();
    match e {
        Expr::Num(v) if *v == f64::INFINITY => Ok(Some(Value::Endless)),
        Expr::Num(v) => rat_of_literal(*v).map_or(Ok(None), some),
        Expr::Var(v) => of(v).map_or(Ok(None), some),
        Expr::Neg(a) => match value(a, of)? {
            Some(Value::Number(q)) => some(-q),
            _ => Ok(None),
        },
        Expr::Bin(op, a, b) => {
            let (Some(a), Some(b)) = (value(a, of)?, value(b, of)?) else { return Ok(None) };
            let (a, b) = match (a, b, op) {
                (Value::Number(a), Value::Number(b), _) => (a, b),
                // ∞ + a = ∞、p^(-∞) は書けない（−∞ が無い）ので None
                (_, _, BinOp::Add) => return Ok(Some(Value::Endless)),
                _ => return Ok(None),
            };
            match op {
                BinOp::Add => some(a + b),
                BinOp::Sub => some(a - b),
                BinOp::Mul => some(a * b),
                BinOp::Div if !b.is_zero() => some(a / b),
                BinOp::Pow => match as_int(&b).and_then(|k| i64::try_from(k).ok()).filter(|k| k.abs() <= 4096 && (*k >= 0 || !a.is_zero())) {
                    Some(k) => some(padic::power(&a, k)),
                    None => Ok(None),
                },
                _ => Ok(None),
            }
        }
        Expr::Call(f @ (Func::Max | Func::Min), v) => Ok(each(v)?.and_then(|v| {
            let better = |a: Value, b: Value| if (a.order(&b) == std::cmp::Ordering::Less) == (*f == Func::Max) { b } else { a };
            v.into_iter().reduce(better)
        })),
        Expr::Call(Func::Abs, v) => Ok(match each(v)?.as_deref() {
            Some([Value::Number(q)]) => Some(Value::Number(if *q < Rat::ZERO { -q.clone() } else { q.clone() })),
            _ => None,
        }),
        // 階乗 8! は Γ(9) と読まれている
        Expr::Call(Func::Gamma, v) if v.len() == 1 => Ok(match each(v)?.as_deref() {
            Some([Value::Number(q)]) => as_int(q).and_then(|n| u64::try_from(&n).ok()).filter(|n| (1..=100_000).contains(n)).and_then(|n| crate::exact::num::factorial(n - 1, &crate::exact::Budget::new(10_000_000)).ok()).map(|n| Value::Number(Rat::from(n))),
            _ => None,
        }),
        Expr::Op { op, args } if op == "padicabs" || op == "valuation" => {
            let [p, x] = args.as_slice() else { return Ok(None) };
            let (Some(p), Some(x)) = (value(p, of)?, value(x, of)?) else { return Ok(None) };
            match (p, x) {
                // |x|_∞ は、ふつうの絶対値
                (Value::Endless, Value::Number(x)) if op == "padicabs" => some(if x < Rat::ZERO { -x } else { x }),
                (Value::Number(p), Value::Number(x)) => {
                    let p = padic::prime(&p)?;
                    if op == "padicabs" {
                        return some(padic::norm(&x, &p));
                    }
                    Ok(Some(padic::valuation(&x, &p).map_or(Value::Endless, |v| Value::Number(Rat::from(v)))))
                }
                _ => Ok(None),
            }
        }
        _ => Ok(None),
    }
}

/// 有理数 `x` の付値か、$p$ 進の絶対値（`norm`）の厳密な値
pub(crate) fn exact(norm: bool, p: &crate::exact::term::Term, x: &crate::exact::term::Term) -> Result<crate::exact::term::Term, String> {
    use crate::exact::term::Term;
    let (Some(p), Some(x)) = (p.as_rat(), x.as_rat()) else { return Err("p 進の絶対値・付値の厳密値は、p と中身が数に決まるときだけ出します".into()) };
    let p = padic::prime(p)?;
    if norm {
        return Ok(Term::Num(padic::norm(x, &p)));
    }
    padic::valuation(x, &p).map(|v| Term::Num(Rat::from(v))).ok_or_else(|| "0 は何回でも割れるので、付値は ∞ です".into())
}

/// スライダーの値（実数）。式で書いた行 `a=1/3`・`a=sqrt(2)` は、丸めた小数でなくその式の値（有理数でなければ None）。計算の途中で丸めた小数からは、割り切れを決めない
pub(crate) fn slider(params: &crate::eval::Params, name: &str) -> Option<Rat> {
    let v = params.get(name).filter(|v| v.im == 0.0)?.re;
    if let Some(q) = crate::exact::convert::written_rational(name, params) {
        return q;
    }
    rat_of_literal(v).filter(|_| !crate::belongs::is_rounded(v))
}

/// 頭の名前 `@forall(x∈…`・`@lim(n,…`・`⦃x∣…` で束縛している文字
fn bound(line: &str) -> Vec<String> {
    let mut out = Vec::new();
    let names = |t: &str| t.split(',').map(|n| n.trim().trim_matches(['(', ')']).to_string()).collect::<Vec<_>>();
    for (k, c) in line.char_indices() {
        let rest = &line[k + c.len_utf8()..];
        match c {
            '@' => {
                if let Some(open) = rest.find('(') {
                    let head = &rest[..open];
                    if ["forall", "exists", "unique"].contains(&head) {
                        let end = rest[open..].find(['∈', ')']).map_or(rest.len(), |e| open + e);
                        out.extend(names(&rest[open + 1..end]));
                    } else if ["lim", "sum", "prod", "bigcup", "bigcap", "max", "min"].contains(&head) {
                        let end = rest[open..].find([',', ';', ')']).map_or(rest.len(), |e| open + e);
                        out.extend(names(&rest[open + 1..end]));
                    }
                }
            }
            '⦃' => {
                if let Some(end) = rest.find('∣') {
                    out.extend(names(&rest[..end]));
                }
            }
            _ => {}
        }
    }
    out
}

/// 文字が、行の中で整数を動くか
fn whole(line: &str, name: &str) -> bool {
    ["ℤ", "ℕ"].iter().any(|s| line.contains(&format!("({name}∈{s})")) || line.contains(&format!("({name}∈{s} ")))
}

/// 自分で書いた定義 `v_(p)(x)=max ⦃k∣p^(k)∣x⦄`（組み込みと同じもの）か
fn standard(line: &str) -> bool {
    let t: String = line.chars().filter(|c| !c.is_whitespace()).collect();
    let Some((head, body)) = t.split_once('=') else { return false };
    let Some((p, x)) = head_of(head).filter(|h| h.1.chars().count() == 1 && h.1.chars().all(char::is_alphabetic)) else { return false };
    let Some(inner) = body.strip_prefix("max").and_then(|b| braced(bare(b))) else { return false };
    let Some((k, cond)) = inner.split_once('∣') else { return false };
    let cond = split(cond, |c| c == '∧').into_iter().map(bare).filter(|c| !c.starts_with(&format!("{k}∈"))).collect::<Vec<_>>();
    let [cond] = cond[..] else { return false };
    [format!("{p}^({k})∣{x}"), format!("{p}^{k}∣{x}")].iter().any(|w| w == cond)
}

/// `v_(p)(x)`・`v_2(x)` の頭の、$p$ と引数
fn head_of(text: &str) -> Option<(String, String)> {
    let t = text.trim();
    let rest = NAMES.iter().find_map(|n| t.strip_prefix(n))?;
    let (p, rest) = index(rest)?;
    let open = rest.trim_start();
    (open.starts_with('(') && matching(open) == Some(open.len() - 1)).then(|| (p.to_string(), open[1..open.len() - 1].trim().to_string()))
}

const NAMES: [&str; 3] = ["v_", "{nu}_", "{ord}_"];

/// 添字 `2`・`(p)` と、残り
fn index(rest: &str) -> Option<(&str, &str)> {
    if rest.starts_with('(') {
        let end = crate::views::set_of_sets::thin(rest)?;
        return Some((rest[1..end].trim(), &rest[end + 1..]));
    }
    let end = rest.find(|c: char| !c.is_ascii_digit()).unwrap_or(rest.len());
    (end > 0).then(|| (&rest[..end], &rest[end..]))
}

/// 式の一覧とこれから読む行の $v_p(\cdot)$ を、付値の印に（返すのは書き直した一覧。変わらなければ None）
pub(crate) fn names(src: &str, rows: &mut [String], params: &crate::eval::Params) -> Option<String> {
    let mentions = |l: &str| NAMES.iter().any(|n| l.contains(n));
    if !mentions(src) && !rows.iter().any(|r| mentions(r)) {
        return None;
    }
    let lines: Vec<String> = src.lines().map(|l| l.trim().to_string()).collect();
    let sheet = Sheet::new(params, &lines, rows);
    let read = |l: &str| if standard(l) { None } else { named(l, &sheet) };
    for r in rows.iter_mut() {
        if let Some(t) = read(r.trim()) {
            *r = t;
        }
    }
    let out: Vec<String> = lines.iter().map(|l| read(l).unwrap_or_else(|| l.clone())).collect();
    (out != lines).then(|| out.join("\n"))
}

/// 名前 $v_p(\cdot)$ を `@valuation(p,·)` に
fn named(line: &str, sheet: &Sheet) -> Option<String> {
    let mut out = line.to_string();
    let mut hit = false;
    for name in NAMES {
        if !line.contains(name) {
            continue;
        }
        let letter = name.trim_end_matches('_').trim_matches(['{', '}']);
        // 自分で決めた v（関数の列 v_n(x)・成分 v_2(t)・ベクトル v）があれば、その名前
        let numbered = |k: &String| k.strip_prefix(letter).is_some_and(|r| r.is_empty() || r.starts_with(|c: char| c.is_ascii_digit() || c == '_'));
        let mine = sheet.params.keys().any(numbered)
            || sheet.lines.iter().any(|l| {
                let end = l.find(['=', '⇔', '∼', '<', '>', '≤', '≥', '≠']).unwrap_or(l.len());
                let head = l[..end].trim();
                let bare = || head.strip_prefix(name.trim_end_matches('_')).or_else(|| head.strip_prefix(letter)).filter(|r| !r.starts_with(char::is_alphanumeric));
                let own = head.strip_prefix(name).or_else(bare).filter(|_| l[end..].starts_with(['=', '⇔', '∼']) && !standard(l));
                // 引数が文字だけの v_n(x)=… は決めた行。`v_2(12)=2`・`v_p(xy)=v_p(x)+v_p(y)` は、値の文
                own.is_some_and(|_| head_of(head).is_none_or(|(_, x)| x.split(',').all(|a| a.trim().chars().count() == 1 && a.trim().chars().all(char::is_alphabetic))))
            });
        if mine {
            continue;
        }
        let mut from = 0;
        while let Some(k) = out[from..].find(name).map(|k| from + k) {
            from = k + name.len();
            if out[..k].ends_with(|c: char| c.is_alphanumeric() || c == '_') {
                continue;
            }
            let Some((p, rest)) = index(&out[from..]).map(|(p, r)| (p.to_string(), r.to_string())) else { continue };
            let rest = rest.trim_start();
            // 素数でない数の添字の ord_{35}(8) は、法 35 の位数（`number_theory.rs`）
            let fixed = p.trim().parse::<f64>().ok().or_else(|| sheet.params.get(p.trim()).map(|v| v.re));
            if name == "{ord}_" && fixed.is_some_and(|n| n.fract() == 0.0 && (2.0..9e15).contains(&n) && !crate::functions::is_prime(n as i64)) {
                continue;
            }
            // ν_ac([0,2]) は測度の部分。素数の添字は、数か 1 文字
            let word = p.chars().count() > 1 && p.chars().all(char::is_alphabetic);
            if word || !rest.starts_with('(') {
                continue;
            }
            let Some(end) = matching(rest) else { continue };
            let new = format!("{COUNT}{p},{})", &rest[1..end]);
            let tail = rest[end + 1..].to_string();
            out.truncate(k);
            out.push_str(&new);
            from = k + COUNT.len();
            out.push_str(&tail);
            hit = true;
        }
    }
    hit.then_some(out)
}

/// $p$ 進の値で決めた関数 `d(x,y)=@padicabs(2,x-y)` の、名前・文字・右辺
pub(crate) fn definition(line: &str) -> Option<(String, Vec<String>, String)> {
    let (head, body) = line.split_once('=')?;
    let (head, body) = (head.trim(), body.trim());
    if !body.contains(NORM) && !body.contains(COUNT) || !outside(body, |c| "=≤≥<>∈∧∨⇒⇔".contains(c)).is_empty() {
        return None;
    }
    let open = head.find('(')?;
    let name = head[..open].trim();
    if name.is_empty() || !name.chars().all(|c| c.is_alphanumeric() || matches!(c, '{' | '}')) || matching(&head[open..]) != Some(head.len() - open - 1) {
        return None;
    }
    let args: Vec<String> = head[open + 1..head.len() - 1].split(',').map(|a| a.trim().to_string()).collect();
    args.iter().all(|a| a.chars().count() == 1 && a.chars().all(char::is_alphabetic)).then(|| (name.into(), args, body.into()))
}

/// 決めた関数の呼び出しを、右辺に
fn inlined(line: &str, defs: &[(String, Vec<String>, String)], used: &mut Vec<String>) -> Option<String> {
    let mut out = line.to_string();
    let mut hit = false;
    for _ in 0..64 {
        let found = defs.iter().find_map(|d| {
            let at = out.match_indices(&format!("{}(", d.0)).map(|m| m.0).find(|k| !out[..*k].ends_with(|c: char| c.is_alphanumeric() || matches!(c, '@' | '_' | '{')))?;
            Some((at, d))
        });
        let Some((at, (name, args, body))) = found else { break };
        let open = at + name.len();
        let end = open + matching(&out[open..])?;
        let given = split(&out[open + 1..end], |c| c == ',').into_iter().map(String::from).collect::<Vec<_>>();
        if given.len() != args.len() {
            return None;
        }
        // 1 度に入れ替える（d(y,x) の x と y が混ざらないように）
        let marks: Vec<String> = (0..args.len()).filter_map(|k| char::from_u32('α' as u32 + k as u32)).map(String::from).collect();
        let mut text = body.clone();
        for (a, m) in args.iter().zip(&marks) {
            text = super::index_sets::put(&text, a, m)?;
        }
        for (m, g) in marks.iter().zip(&given) {
            text = text.replace(&format!("({m})"), m).replace(m.as_str(), &format!("({g})"));
        }
        let sole = out[..at].trim().is_empty() && out[end + 1..].trim().is_empty();
        out.replace_range(at..=end, &if sole { text } else { format!("({text})") });
        used.push(name.clone());
        hit = true;
    }
    hit.then_some(out)
}

/// 文の中の、初めの $p$ 進の値（内側にもう 1 つあれば、内側）の位置と、$p$ と引数の文
pub(crate) fn call(text: &str, after: usize) -> Option<(usize, usize, bool, String, String)> {
    let from = after + [text[after..].find(NORM), text[after..].find(COUNT)].into_iter().flatten().min()?;
    let norm = text[from..].starts_with(NORM);
    let open = from + if norm { NORM.len() } else { COUNT.len() } - 1;
    let end = open + matching(&text[open..])?;
    if let Some(inner) = call(&text[..end], open + 1) {
        return Some(inner);
    }
    let (p, x) = text[open + 1..end].split_once(',')?;
    Some((from, end + 1, norm, p.trim().into(), x.trim().into()))
}

pub(crate) fn parsed(text: &str) -> Option<Expr> {
    crate::parser::parse_with(text, &[]).ok()
}

/// 分数の文
pub(crate) fn fraction(q: &Rat) -> String {
    match as_int(q) {
        Some(n) if n >= Int::ZERO => n.to_string(),
        _ => format!("(({})/({}))", q.numerator(), q.denominator()),
    }
}

/// 係数が整数の、文字の多項式か（文字は整数を動くもの）
fn integral(e: &Expr, whole: &dyn Fn(&str) -> bool) -> bool {
    match e {
        Expr::Num(v) => v.fract() == 0.0,
        Expr::Var(v) => whole(v),
        Expr::Neg(a) => integral(a, whole),
        Expr::Bin(BinOp::Add | BinOp::Sub | BinOp::Mul, a, b) => integral(a, whole) && integral(b, whole),
        Expr::Bin(BinOp::Pow, a, k) => integral(a, whole) && matches!(**k, Expr::Num(k) if k >= 0.0 && k.fract() == 0.0),
        _ => false,
    }
}

/// 番号 `n` の式を $cr^n$ に（$c$・$r$ は有理数）
pub(crate) fn exponential(e: &Expr, n: &str, of: &dyn Fn(&str) -> Option<Rat>) -> Option<(Rat, Rat)> {
    if !e.uses_var(n) {
        return Some((value(e, of).ok()??.number()?, Rat::ONE));
    }
    let two = |a: &Expr, b: &Expr| Some((exponential(a, n, of)?, exponential(b, n, of)?));
    match e {
        Expr::Neg(a) => exponential(a, n, of).map(|(c, r)| (-c, r)),
        Expr::Bin(BinOp::Mul, a, b) => two(a, b).map(|(a, b)| (a.0 * b.0, a.1 * b.1)),
        Expr::Bin(BinOp::Div, a, b) => two(a, b).filter(|(_, b)| !b.0.is_zero() && !b.1.is_zero()).map(|(a, b)| (a.0 / b.0, a.1 / b.1)),
        Expr::Bin(BinOp::Pow, b, k) => {
            let base = value(b, of).ok()??.number()?;
            // 指数は αn + β（整数）。2 点の値から求め、もう 1 点で確かめ、式の形も見る
            fn degree(e: &Expr, n: &str) -> Option<u32> {
                if !e.uses_var(n) {
                    return Some(0);
                }
                match e {
                    Expr::Var(_) => Some(1),
                    Expr::Neg(a) => degree(a, n),
                    Expr::Bin(BinOp::Add | BinOp::Sub, a, b) => Some(degree(a, n)?.max(degree(b, n)?)),
                    Expr::Bin(BinOp::Mul, a, b) => Some(degree(a, n)? + degree(b, n)?),
                    _ => None,
                }
            }
            let at = |t: i64| value(k, &|v| if v == n { Some(Rat::from(t)) } else { of(v) }).ok()??.number().and_then(|q| i64::try_from(as_int(&q)?).ok());
            let (b0, b1) = (at(0)?, at(1)?);
            (degree(k, n) == Some(1) && !base.is_zero()).then(|| (padic::power(&base, b0), padic::power(&base, b1 - b0)))
        }
        _ => None,
    }
}

/// 論理の記号で分けた、関係 1 つずつの文に `f` を当てる（集合の条件の中も）
fn atoms(text: &str, f: &dyn Fn(&str) -> Option<String>) -> String {
    let marks = outside(text, |c| "∧∨⇒⇔".contains(c));
    if !marks.is_empty() {
        let mut out = String::new();
        let mut from = 0;
        for (k, c) in marks {
            out.push_str(&atoms(&text[from..k], f));
            out.push(c);
            from = k + c.len_utf8();
        }
        return out + &atoms(&text[from..], f);
    }
    if let Some(t) = f(text) {
        return t;
    }
    // 頭の ∀x∈ℤ・¬ と、括弧・波括弧の中
    let mut out = String::new();
    let mut k = 0;
    while k < text.len() {
        let rest = &text[k..];
        let c = rest.chars().next().unwrap_or(' ');
        if rest.starts_with('@') && ["@forall(", "@exists(", "@unique("].iter().any(|q| rest.starts_with(q)) {
            let open = "@forall".len();
            if let Some(end) = matching(&rest[open..]) {
                out.push_str(&rest[..open + end + 1]);
                return out + &atoms(&rest[open + end + 1..], f);
            }
        }
        if matches!(c, '(' | '⦃') {
            if let Some(end) = matching(rest) {
                let inner = &rest[c.len_utf8()..end];
                let close = rest[end..].chars().next().unwrap_or(')');
                let related = !outside(inner, |c| "=<>≤≥≠∧∨⇒⇔".contains(c)).is_empty();
                out.push(c);
                match inner.split_once('∣').filter(|_| c == '⦃') {
                    Some((head, cond)) => out.push_str(&format!("{head}∣{}", atoms(cond, f))),
                    None if related => out.push_str(&atoms(inner, f)),
                    None => out.push_str(inner),
                }
                out.push(close);
                k += end + close.len_utf8();
                continue;
            }
        }
        out.push(c);
        k += c.len_utf8();
    }
    out
}

/// 関係の並び `a<=b<c` を、辺と関係に
pub(crate) fn relations(text: &str) -> Option<(Vec<String>, Vec<&'static str>)> {
    const SIGNS: [(&str, &str); 8] = [("<=", "<="), (">=", ">="), ("≤", "<="), ("≥", ">="), ("<", "<"), (">", ">"), ("≠", "≠"), ("=", "=")];
    let (mut sides, mut rels) = (vec![String::new()], Vec::new());
    let mut depth = 0;
    let mut k = 0;
    while k < text.len() {
        let rest = &text[k..];
        let c = rest.chars().next()?;
        depth += i32::from("([⦃⟦{".contains(c)) - i32::from(")]⦄⟧}".contains(c));
        if let Some((s, r)) = SIGNS.iter().find(|s| depth == 0 && rest.starts_with(s.0)) {
            rels.push(*r);
            sides.push(String::new());
            k += s.len();
            continue;
        }
        sides.last_mut()?.push(c);
        k += c.len_utf8();
    }
    (!rels.is_empty() && sides.iter().all(|s| !s.trim().is_empty())).then(|| (sides.iter().map(|s| s.trim().to_string()).collect(), rels))
}

/// 値 1 つと数の比べを、割り切れる条件に
fn divisible(sides: (&str, &str), rel: &str, constant: &dyn Fn(&str) -> Option<Value>, whole: &dyn Fn(&str) -> bool) -> Option<String> {
    let single = |t: &str| call(bare(t), 0).filter(|c| c.0 == 0 && c.1 == bare(t).len());
    let flip = |r: &str| match r {
        "<=" => ">=",
        ">=" => "<=",
        "<" => ">",
        ">" => "<",
        r if r == "=" => "=",
        _ => "≠",
    };
    let ((_, _, norm, p, e), c, rel) = match (single(sides.0), single(sides.1)) {
        (Some(a), None) => (a, constant(sides.1)?, rel.to_string()),
        (None, Some(b)) => (b, constant(sides.0)?, flip(rel).to_string()),
        _ => return None,
    };
    let zero = |yes: bool| format!("({e}){}0", if yes { "=" } else { "≠" });
    // |e| = 0・v(e) = ∞ は、どの数でも e = 0
    let none = if norm { c == Value::Number(Rat::ZERO) } else { c == Value::Endless };
    match (none, rel.as_str()) {
        (true, "=") => return Some(zero(true)),
        (true, "≠") => return Some(zero(false)),
        _ => {}
    }
    let q = padic::prime(&constant(&p)?.number()?).ok()?;
    if !integral(&parsed(&e)?, whole) {
        return None;
    }
    let c = c.number()?;
    let at_least = |k: Result<Option<i64>, ()>| match k {
        Err(()) => "0=1".to_string(),
        Ok(None) => zero(true),
        Ok(Some(k)) if k <= 0 => "0=0".into(),
        Ok(Some(k)) => format!("mod({e},{})=0", q.pow(k as usize)),
    };
    let not = |t: String| format!("¬({t})");
    // v(e) ≥ c・v(e) > c の、整数の下の端
    let from = |strict: bool| i64::try_from(if strict { c.floor() + Int::ONE } else { c.ceil() }).ok().map(|k| Ok(Some(k)));
    let (weak, tight) = if norm { (padic::least_power(&c, &q, false), padic::least_power(&c, &q, true)) } else { (from(false)?, from(true)?) };
    // weak: |e| ≤ c・v(e) ≥ c、tight: |e| < c・v(e) > c
    let (small, less) = if norm { ("<=", "<") } else { (">=", ">") };
    Some(match rel.as_str() {
        r if r == small => at_least(weak),
        r if r == less => at_least(tight),
        "=" => format!("({}∧{})", at_least(weak), not(at_least(tight))),
        "≠" => not(format!("{}∧{}", at_least(weak), not(at_least(tight)))),
        r if r == flip(small) => not(at_least(tight)),
        _ => not(at_least(weak)),
    })
}

/// 値だけの行・決まりの行（`views/unbounded/padic.rs`）か
fn alone(line: &str) -> bool {
    call(line.trim(), 0).is_some_and(|c| c.0 == 0 && c.1 == line.trim().len())
}

pub(super) fn read(line: &str, sheet: &Sheet, notes: &mut Vec<String>) -> Read {
    // ふつうの級数の行 Σ2^n=−1 に、p 進なら成り立つことを添える
    if line.contains("@sum(") && line.contains('∞') {
        if let Some(note) = crate::views::unbounded::padic::series_note(line, sheet.params) {
            super::tell(line, &note);
        }
    }
    let mentions = |l: &str| l.contains(NORM) || l.contains(COUNT) || NAMES.iter().any(|n| l.contains(n));
    if !sheet.lines.iter().any(|l| mentions(l)) || line.starts_with("@padicin(") {
        return Ok(None);
    }
    if standard(line) {
        return Ok(Some(DEFINED.into()));
    }
    let mut text = named(line, sheet).unwrap_or_else(|| line.to_string());
    let mut used = Vec::new();
    // 決めた関数
    let defs: Vec<_> = sheet.lines.iter().filter(|l| mentions(l)).filter_map(|l| definition(&named(l, sheet).unwrap_or_else(|| l.clone()))).collect();
    let own = definition(&text);
    if own.is_none() && !defs.is_empty() {
        if let Some(t) = inlined(&text, &defs, &mut used) {
            text = t;
        }
    }
    if !text.contains(NORM) && !text.contains(COUNT) {
        return Ok(None);
    }
    if own.is_none() && !alone(&text) {
        let bound = bound(&text);
        let sliders = std::cell::RefCell::new(Vec::new());
        let of = |n: &str| {
            let q = slider(sheet.params, n).filter(|_| !bound.iter().any(|b| b == n))?;
            sliders.borrow_mut().push(n.to_string());
            Some(q)
        };
        let constant = |t: &str| value(&parsed(t)?, &of).ok()?;
        // 数だけの値
        let mut at = 0;
        let mut told = false;
        while let Some((from, to, _, _, _)) = call(&text, at) {
            let Some(e) = parsed(&text[from..to]) else { break };
            match value(&e, &of)? {
                Some(v) => {
                    let t = match v {
                        Value::Number(q) => fraction(&q),
                        Value::Endless => "∞".into(),
                    };
                    text.replace_range(from..to, &t);
                    told = true;
                }
                // 番号のべき |2^n|_2 = 2^(−n)
                None => {
                    let Expr::Op { op, args } = &e else { break };
                    // 素数か中身の書き落とし `@padicabs(x)`
                    let [_, _] = args.as_slice() else { break };
                    let power = bound.iter().find_map(|n| {
                        let (c, r) = exponential(&args[1], n, &of).filter(|x| x.1 != Rat::ONE)?;
                        let p = padic::prime(&value(&args[0], &of).ok()??.number()?).ok()?;
                        (op == "padicabs").then(|| format!("({}*({})^({n}))", fraction(&padic::norm(&c, &p)), fraction(&padic::norm(&r, &p))))
                    });
                    match power.filter(|_| text.contains("@lim(")) {
                        Some(t) => {
                            text.replace_range(from..to, &t);
                            told = true;
                        }
                        None => at = to,
                    }
                }
            }
        }
        let all = text.clone();
        let whole = |v: &str| whole(&all, v);
        let turned = atoms(&text, &|t: &str| {
            let (sides, rels) = relations(t)?;
            let parts: Vec<String> = rels.iter().enumerate().map(|(k, r)| divisible((&sides[k], &sides[k + 1]), r, &constant, &whole)).collect::<Option<_>>()?;
            Some(if let [one] = parts.as_slice() { format!("({one})") } else { format!("({})", parts.join("∧")) })
        });
        if turned != text {
            text = turned;
            told = true;
        }
        used.extend(sliders.into_inner());
        if told {
            notes.push("|x|_p・v_p(x) は、p 進の絶対値と付値（p で割れる回数）と読みました".into());
        }
    }
    if text == line {
        return Ok(None);
    }
    used.dedup();
    super::depends(&text, used);
    Ok(Some(text))
}
