//! 漸近の記号 $O$・$\Omega$・$\Theta$・$o$ の、教科書の書き方の残り（比の極限は `views/landau.rs`）。
//!
//! | 書き方 | 決め方 |
//! |---|---|
//! | $n^2=\Omega(n\log n)$・$f(n)\in\Omega(g(n))$ | $n\log n=O(n^2)$ |
//! | $\sum_{k=1}^nk=\Theta(n^2)$・$\sum_{k=1}^n\frac1k=O(\log n)$ | 和の増え方（$\sum k^p(\log k)^q$ と同じ大きさの $n$ の式に） |
//! | $f(n)=O(g(n)),\ g(n)=O(h(n))\Rightarrow f(n)=O(h(n))$ | 決めていない関数: 真は、定義から出る規則（推移・積・和）。偽は、$1,n,n^2$ の中の反例 |
//!
//! 決めていない関数は、大きい $n$ で正の関数とする

use super::open_letters::guarded;
use super::{Read, Sheet};
use crate::derivatives::{answer, Answer};
use crate::parser::{BinOp, Expr};
use crate::views::set_of_sets::{matching, outside, split};

#[derive(Clone, Copy, PartialEq, Debug)]
enum Mark {
    Big,
    Small,
    Omega,
    Theta,
}

const MARKS: [(&str, Mark); 5] = [("O", Mark::Big), ("o", Mark::Small), ("{Omega}", Mark::Omega), ("{Theta}", Mark::Theta), ("{omega}", Mark::Omega)];

/// `O(…)` だけの文の、印と中身（ω は読まない）
fn marked(r: &str) -> Option<(Mark, &str)> {
    MARKS[..4].iter().find_map(|(w, m)| {
        let rest = r.trim().strip_prefix(w)?.trim_start();
        (rest.starts_with('(') && matching(rest)? == rest.len() - 1).then(|| (*m, rest[1..rest.len() - 1].trim()))
    })
}

/// 向き `@toward(x,a)` と、残り
fn toward(t: &str) -> Option<(&str, &str)> {
    let Some(rest) = t.strip_prefix("@toward") else { return Some(("", t)) };
    let end = "@toward".len() + matching(rest)? + 1;
    Some((&t[..end], t[end..].trim()))
}

/// `f=O(g)`・`f∈O(g)` の、左辺・印・中身
fn claim(t: &str) -> Option<(&str, Mark, &str)> {
    let cuts = outside(t, |c| "=<>≤≥≠∈,;⇒⇔∧∨".contains(c));
    let [(at, c @ ('=' | '∈'))] = cuts.as_slice() else { return None };
    let (mark, of) = marked(&t[at + c.len_utf8()..])?;
    Some((t[..*at].trim(), mark, of))
}

pub(crate) fn read(line: &str, sheet: &Sheet, notes: &mut Vec<String>) -> Read {
    let t = line.trim();
    if !["O(", "O (", "o(", "o (", "{Omega}", "{Theta}"].iter().any(|w| t.contains(w)) || t.contains(['⦃', '⟦', '∀', '∃', '[']) || ["O", "o", "Omega", "Theta"].iter().any(|n| crate::derivatives::taken(sheet, n)) {
        return Ok(None);
    }
    let fact = |l: &str| toward(l).and_then(|(_, b)| claim(b)).is_some() || l.starts_with("@lim(");
    Ok(guarded(laws(t, sheet, notes), t, sheet, &fact).or_else(|| {
        let new = single(t, sheet, notes)?;
        // $O(f(n))+O(f(n))=O(f(n))$ は、書き直した $f(n)+f(n)=O(f(n))$ をもう一度
        laws(&new, sheet, notes).or(Some(new))
    }))
}

/// 中身の決まった式 1 つの主張
fn single(t: &str, sheet: &Sheet, notes: &mut Vec<String>) -> Option<String> {
    let (to, body) = toward(t)?;
    let (left, mark, of) = claim(body)?;
    // $n^2+O(n)=O(n^2)$: $O(n)$ のどの関数でも（大きさを足した式が右辺の大きさか）
    if mark == Mark::Big && (left.contains("O(") || left.contains("O (")) {
        let terms = crate::views::set_of_sets::split(left, |c| c == '+');
        let all: Vec<String> = terms.iter().map(|p| marked(p).map_or_else(|| (!p.contains("O(") && !p.contains("O (")).then(|| (*p).to_string()), |(m, of)| (m == Mark::Big).then(|| format!("({of})")))).collect::<Option<_>>()?;
        notes.push("左辺の O(…) は、その大きさのどの関数でもと読みました".into());
        let to = if to.is_empty() { "@toward(n,∞)" } else { to };
        return Some(format!("{to}{}=O({of})", all.join("+")));
    }
    // 左辺の和
    let (mut l, mut changed) = (left.to_string(), false);
    if let Some((size, shown)) = summed(left, sheet) {
        notes.push(format!("左辺の和は Θ({shown}) の大きさです"));
        l = size;
        changed = true;
    }
    let scan = crate::generic::Scan::new(body)?;
    // ほかの行で決めた関数 f(n)=3n^2+5n
    // 自分を使う関数（漸化式）は、`recurrence_claims.rs` が読む
    let itself = |l: &str, n: &str| l.split_once('=').and_then(|(_, r)| crate::generic::Scan::new(r)).is_some_and(|s| s.names().iter().any(|m| m == n));
    let defined = |n: &str| sheet.others.iter().any(|l| l.trim() != t && crate::derivatives::decides(l, n) && !itself(l, n));
    let only_n = scan.names().iter().all(|n| n == "n" || defined(n) || matches!(n.as_str(), "O" | "o" | "Omega" | "Theta") || changed || sheet.params.contains_key(n));
    if mark == Mark::Omega {
        // $\Omega$ は体積・標本空間の名前でもあるので、番号 n の式か、向きのある行だけ
        (only_n || !to.is_empty()).then_some(())?;
        notes.push("f = Ω(g) は g = O(f) と同じ意味です".into());
        let to = if to.is_empty() { "@toward(n,∞)" } else { to };
        return Some(format!("{to}({of})=O({l})"));
    }
    if !changed {
        return None;
    }
    let to = if to.is_empty() { "@toward(n,∞)" } else { to };
    let word = MARKS.iter().find(|m| m.1 == mark)?.0;
    Some(format!("{to}{l}={word}({of})"))
}

/// $\sum_{k=1}^nk^p(\log k)^q$ と同じ大きさの $n$ の式（文と、画面の文）
fn summed(left: &str, sheet: &Sheet) -> Option<(String, String)> {
    left.trim_start().starts_with("@sum(").then_some(())?;
    let e = crate::parser::parse(left).ok()?;
    let Expr::Binder { op, var, args, body } = &e else { return None };
    let ([Expr::Num(lo), Expr::Var(n)], "sum") = (args.as_slice(), op.as_str()) else { return None };
    (n == "n" && *lo >= 0.0 && !sheet.params.contains_key(n) && !body.uses_var(n)).then_some(())?;
    // 等比の和 $\sum r^k$（r > 1）は、最後の項の大きさ
    if let Expr::Bin(BinOp::Pow, base, k) = &**body {
        if let (Expr::Num(b), true) = (&**base, **k == Expr::Var(var.clone())) {
            return (*b > 1.0).then(|| (format!("({b})^(n)"), format!("{b}^n")));
        }
    }
    let (c, p, q) = super::recurrence_claims::leading(body, var)?;
    (c > 0.0 && q >= 0).then_some(())?;
    let p = p.to_f64().value();
    let power = |k: i32| if k == 0 { String::new() } else { format!("*(ln n)^({k})") };
    let logs = |k: i32| match k {
        0 => String::new(),
        1 => " log n".to_string(),
        k => format!(" (log n)^{k}"),
    };
    Some(if p > -1.0 {
        let s = p + 1.0;
        (format!("n^({s}){}", power(q)), format!("{}{}", if s == 1.0 { "n".into() } else { format!("n^{s}") }, logs(q)))
    } else if p == -1.0 {
        (format!("1{}", power(q + 1)), logs(q + 1).trim().to_string())
    } else {
        ("1".into(), "1".into())
    })
}

/// 決めていない関数の式: 名前の積・和・定数倍
#[derive(Clone, PartialEq, Debug)]
enum Size {
    One(String),
    Product(Vec<Size>),
    Sum(Vec<Size>),
}

impl Size {
    fn read(e: &Expr, names: &mut Vec<String>) -> Option<Size> {
        Some(match e {
            Expr::Num(v) if *v > 0.0 => Size::Product(Vec::new()),
            Expr::Apply { name, primes: 0, args } if matches!(args.as_slice(), [Expr::Var(n)] if n == "n" || n == "x") => {
                if !names.contains(name) {
                    names.push(name.clone());
                }
                Size::One(name.clone())
            }
            Expr::Bin(BinOp::Mul, a, b) => {
                let parts = |s: Size| if let Size::Product(v) = s { v } else { vec![s] };
                let v: Vec<Size> = parts(Size::read(a, names)?).into_iter().chain(parts(Size::read(b, names)?)).collect();
                if let [one] = v.as_slice() { one.clone() } else { Size::Product(v) }
            }
            Expr::Bin(BinOp::Add, a, b) => Size::Sum(vec![Size::read(a, names)?, Size::read(b, names)?]),
            // $\max(f,g)\le f+g\le2\max(f,g)$
            Expr::Call(crate::functions::Func::Max, v) => Size::Sum(v.iter().map(|a| Size::read(a, names)).collect::<Option<_>>()?),
            Expr::Bin(BinOp::Pow, a, k) if matches!(**k, Expr::Num(k) if k == 2.0 || k == 3.0) => {
                let Expr::Num(k) = **k else { return None };
                let a = Size::read(a, names)?;
                Size::Product((0..k as usize).map(|_| a.clone()).collect())
            }
            _ => return None,
        })
    }

    /// 名前ごとの次数を入れた次数
    fn degree(&self, at: &dyn Fn(&str) -> i32) -> i32 {
        match self {
            Size::One(n) => at(n),
            Size::Product(v) => v.iter().map(|s| s.degree(at)).sum(),
            Size::Sum(v) => v.iter().map(|s| s.degree(at)).max().unwrap_or(0),
        }
    }
}

type Fact = (Size, Mark, Size);

/// 条件から、定義の規則だけで $a=O(b)$（`strict` なら $a=o(b)$）が出るか
fn derived(a: &Size, b: &Size, strict: bool, given: &[Fact], deep: usize) -> bool {
    if a == b && !strict {
        return true;
    }
    if deep == 0 {
        return false;
    }
    let go = |a: &Size, b: &Size, strict: bool| derived(a, b, strict, given, deep - 1);
    // 条件 1 つと、推移
    let edge = |x: &Size, y: &Size| -> Option<bool> {
        // x = O(y) の向きの条件があるか（真なら o）
        given.iter().filter_map(|(p, m, q)| match m {
            Mark::Big => (p == x && q == y).then_some(false),
            Mark::Small => (p == x && q == y).then_some(true),
            Mark::Omega => (q == x && p == y).then_some(false),
            Mark::Theta => (p == x && q == y || q == x && p == y).then_some(false),
        }).max()
    };
    let nodes: Vec<&Size> = given.iter().flat_map(|(p, _, q)| [p, q]).collect();
    if nodes.iter().any(|m| edge(a, m).is_some_and(|o| go(m, b, strict && !o))) {
        return true;
    }
    // 和: どの項も
    if let Size::Sum(v) = a {
        if v.iter().all(|s| go(s, b, strict)) {
            return true;
        }
    }
    if let Size::Sum(v) = b {
        if v.iter().any(|s| go(a, s, strict)) {
            return true;
        }
    }
    // 積: 因子どうし
    if let (Size::Product(p), Size::Product(q)) = (a, b) {
        if let ([p, r], [q, s]) = (p.as_slice(), q.as_slice()) {
            for (q, s) in [(q, s), (s, q)] {
                if go(p, q, false) && go(r, s, false) && (!strict || go(p, q, true) || go(r, s, true)) {
                    return true;
                }
            }
        }
    }
    false
}

fn proved(c: &Fact, given: &[Fact]) -> bool {
    let (a, m, b) = c;
    match m {
        Mark::Big => derived(a, b, false, given, 5),
        Mark::Small => derived(a, b, true, given, 5),
        Mark::Omega => derived(b, a, false, given, 5),
        Mark::Theta => derived(a, b, false, given, 5) && derived(b, a, false, given, 5),
    }
}

fn holds(c: &Fact, at: &dyn Fn(&str) -> i32) -> bool {
    let (a, b) = (c.0.degree(at), c.2.degree(at));
    match c.1 {
        Mark::Big => a <= b,
        Mark::Small => a < b,
        Mark::Omega => a >= b,
        Mark::Theta => a == b,
    }
}

/// 決めていない関数の主張
fn laws(t: &str, sheet: &Sheet, notes: &mut Vec<String>) -> Option<String> {
    let usual: Vec<String> = ["f", "g", "h", "F", "G", "H", "T", "f_1", "f_2", "g_1", "g_2"].iter().map(|s| s.replace('_', "")).filter(|n| {
        let fact = |l: &str| toward(l).and_then(|(_, b)| claim(b)).is_some();
        !sheet.params.contains_key(n) && !sheet.others.iter().any(|l| l.trim() != t && !fact(l.trim()) && crate::derivatives::decides(l, n))
    }).collect();
    let mut names = Vec::new();
    let fact = |t: &str, names: &mut Vec<String>| -> Option<Fact> {
        let (_, body) = toward(t.trim())?;
        let body = crate::views::set_of_sets::bare(body);
        // $\lim_{n\to\infty}\frac{f(n)}{g(n)}=0$ は $f=o(g)$
        if let Some(rest) = body.strip_prefix("@lim(n,∞)") {
            let ratio = crate::views::set_of_sets::bare(rest.trim().strip_suffix("=0")?);
            let Expr::Bin(BinOp::Div, a, b) = crate::parser::parse_with(ratio, &usual).ok()? else { return None };
            return Some((Size::read(&a, names)?, Mark::Small, Size::read(&b, names)?));
        }
        let (l, m, r) = claim(body)?;
        let side = |x: &str, names: &mut Vec<String>| Size::read(&crate::parser::parse_with(x, &usual).ok()?, names);
        let out = (side(l, names)?, m, side(r, names)?);
        Some(out)
    };
    let arrows = outside(t, |c| matches!(c, '⇒' | '⇔'));
    let list = |x: &str, names: &mut Vec<String>| -> Option<Vec<Fact>> { split(crate::views::set_of_sets::bare(x), |c| matches!(c, ',' | '∧')).into_iter().map(|p| fact(p, names)).collect() };
    let (mut given, claims, both) = match arrows.as_slice() {
        [] => (Vec::new(), list(t, &mut names)?, false),
        [(at, c)] => (list(&t[..*at], &mut names)?, list(&t[at + c.len_utf8()..], &mut names)?, *c == '⇔'),
        _ => return None,
    };
    (!names.is_empty() && names.len() <= 5).then_some(())?;
    let own = given.len();
    let mut upper = 0;
    for l in sheet.others.iter().map(|l| l.trim()).filter(|l| *l != t) {
        if let Some(f) = fact(l, &mut Vec::new()) {
            given.push(f);
            upper += 1;
        }
    }
    // 条件の無い $f(n)=O(g(n))$ だけの行は、次の行の条件
    if given.is_empty() && claims.iter().any(|(a, _, b)| matches!((a, b), (Size::One(_), Size::One(_)))) {
        let kind = "条件（下の行の漸近の主張が使います）";
        return Some(answer(Answer { kind: kind.into(), latex: String::new() }));
    }
    let run = |given: &[Fact], claims: &[Fact]| -> Result<(), Option<String>> {
        if claims.iter().all(|c| proved(c, given)) {
            return Ok(());
        }
        let total = 4usize.pow(names.len() as u32);
        for code in 0..total {
            let at = |n: &str| names.iter().position(|m| m == n).map_or(0, |k| (code / 4usize.pow(k as u32) % 4) as i32);
            if given.iter().all(|g| holds(g, &at)) && claims.iter().any(|c| !holds(c, &at)) {
                let power = |k: i32| match k {
                    0 => "1".to_string(),
                    1 => "n".to_string(),
                    k => format!("n^{k}"),
                };
                return Err(Some(names.iter().map(|n| format!("{}(n) = {}", crate::expand::screen_name(n), power(at(n)))).collect::<Vec<_>>().join("、")));
            }
        }
        Err(None)
    };
    let mut out = run(&given, &claims);
    if both && out.is_ok() {
        let back: Vec<Fact> = claims.iter().chain(&given[own..]).cloned().collect();
        out = run(&back, &given[..own]);
    }
    notes.push(format!("{} は、大きい n で正のどの関数でもと読みました{}", names.iter().map(|n| crate::expand::screen_name(n)).collect::<Vec<_>>().join("・"), if upper > 0 { "（上の行を条件にしました）" } else { "" }));
    let kind = match out {
        Ok(()) => "成り立つ（真）（漸近の記号の定義から）".to_string(),
        Err(Some(why)) => format!("成り立たない（偽）。反例: {why}"),
        Err(None) => "真か偽か、この方法では決められません".into(),
    };
    Some(answer(Answer { kind, latex: String::new() }))
}
