//! 汎関数の微分の、定義のまま書いた形と、ほかの書き方（[`super::read`] が、[`super::Form`] の値をここで計算する）。
//!
//! | 書き方 | 読み |
//! |---|---|
//! | $\delta F(u;v)$・$\delta F[u;v]$・$\delta F(u,v)$・$dF(u)(v)$・$DF[u][v]$ | $DF(u)[v]$ と同じ |
//! | $\lim_{t\to0}\frac{F(u+tv)-F(u)}t$・$\left.\frac d{dt}F(u+tv)\right\rvert_{t=0}$ | 積分の中で $t$ について展開した、1 次の係数。$t\to0^\pm$ も |
//! | $\lim_{v\to0}\frac{\lvert F(u+v)-F(u)-\dots\rvert}{\lVert v\rVert}$ | フレシェ微分の定義。$v=\varepsilon h$ の 1 次の部分が、どの $h$ でも 0 なら 0、残れば極限は無い |
//! | $F[u]=\int\dots$ の行 | $F(u)=\int\dots$ と同じ（[`early`]） |
//!
//! $\lvert u\rvert$ のように折れ目のある式は、左右の片側の極限を別々に出し、違えば「存在しない」と答える

use super::*;
use crate::exact::term::{call, sub};
use crate::functions::Func;
use crate::parser::Rel;

/// 決めていなくても、関数でなく数と読む文字（$F(cu)=c^2F(u)$ の $c$）
const NUMBERS: [&str; 16] = ["a", "b", "c", "k", "m", "n", "r", "s", "t", "alpha", "beta", "lambda", "mu", "epsilon", "varepsilon", "tau"];

/// カンマ・セミコロンで分けた、括弧 `open` の中
fn parts(s: &Scan, open: usize, close: usize) -> Vec<String> {
    let mut depth = 0;
    let (mut out, mut from) = (Vec::new(), s.end(open));
    for k in open + 1..close {
        match s.tok(k) {
            Some(Tok::LParen | Tok::LBracket) => depth += 1,
            Some(Tok::RParen | Tok::RBracket) => depth -= 1,
            Some(Tok::Comma | Tok::Semi) if depth == 0 => {
                out.push(s.chars(from, s.start(k)).trim().to_string());
                from = s.end(k);
            }
            _ => {}
        }
    }
    out.push(s.chars(from, s.start(close)).trim().to_string());
    out
}

/// 字句 `k` から始まる `(…)`・`[…]`・`@gauss(…)` の中と、次の字句
fn group(s: &Scan, k: usize) -> Option<(Vec<String>, usize)> {
    let open = match s.tok(k)? {
        Tok::LParen | Tok::LBracket => k,
        Tok::Op(o) if o == "gauss" && s.tok(k + 1) == Some(&Tok::LParen) => k + 1,
        _ => return None,
    };
    let end = s.close(open)?;
    Some((parts(s, open, end), end + 1))
}

/// 字句 `k` から始まる、[`super::found`] にない書き方
pub(super) fn found(s: &Scan, k: usize, known: &dyn Fn(&str) -> bool) -> Option<Found> {
    match s.tok(k)? {
        Tok::Var(d) if matches!(d.as_str(), "delta" | "D" | "d") => {
            let Tok::Var(name) = s.tok(k + 1)? else { return None };
            known(name).then_some(())?;
            let (first, next) = group(s, k + 2)?;
            let (u, v, to) = match first.as_slice() {
                [u, v] if d == "delta" => (u.clone(), v.clone(), next - 1),
                // DJ[u]h（括弧の無い向き。関数の名前 1 つ）
                [u] if d == "D" && matches!(s.tok(next), Some(Tok::Var(_))) && !matches!(s.tok(next + 1), Some(Tok::LParen | Tok::Prime | Tok::Caret | Tok::Sub)) => (u.clone(), s.chars(s.start(next), s.end(next)), next),
                [u] => {
                    let (second, end) = group(s, next)?;
                    let [v] = second.as_slice() else { return None };
                    (u.clone(), v.clone(), end - 1)
                }
                _ => return None,
            };
            Some(Found { name: name.clone(), at: u, along: Some(v), more: Vec::new(), point: None, from: k, to, form: Form::Direct })
        }
        Tok::Op(o) if o == "lim" && s.tok(k + 1) == Some(&Tok::LParen) => {
            let end = s.close(k + 1)?;
            let args = s.arguments(k + 1, end);
            let side = match args.as_slice() {
                [_, z] if z == "0" => 0,
                [_, z, side] if z == "0" => if side == "-1" { -1 } else { 1 },
                _ => return None,
            };
            let var = crate::views::unwritten(&args[0]);
            (s.tok(end + 1) == Some(&Tok::LParen)).then_some(())?;
            let to = s.close(end + 1)?;
            matches!(s.tok(to + 1), None | Some(Tok::Rel(_) | Tok::Plus | Tok::Minus | Tok::RParen | Tok::Sym('≠'))).then_some(())?;
            let name = moved(s, end + 1, to, &var, known)?;
            let body = s.chars(s.end(end + 1), s.start(to)).trim().to_string();
            Some(Found { name, at: String::new(), along: Some(String::new()), more: Vec::new(), point: None, from: k, to, form: Form::Limit { var, side, body } })
        }
        Tok::Op(o) if o == "at" && s.tok(k + 1) == Some(&Tok::LParen) => {
            let to = s.close(k + 1)?;
            let args = s.arguments(k + 1, to);
            let [body, var, point] = args.as_slice() else { return None };
            let inner = Scan::new(body)?;
            (matches!(inner.tok(0), Some(Tok::Op(d)) if d == "diff") && inner.tok(1) == Some(&Tok::LParen)).then_some(())?;
            let close = inner.close(1)?;
            let var = crate::views::unwritten(var);
            let by = inner.arguments(1, close);
            ([var.clone()].as_slice() == by.iter().map(|b| crate::views::unwritten(b)).collect::<Vec<_>>().as_slice()).then_some(())?;
            // 微分の中身は、呼び出し 1 つ F(u+tv) か、括弧で囲んだ式
            let open = if inner.tok(close + 1) == Some(&Tok::LParen) { close + 1 } else { close + 2 };
            (inner.close(open)? + 1 == inner.len_tokens()).then_some(())?;
            let name = moved(&inner, close, inner.len_tokens(), &var, known)?;
            let body = inner.from(close + 1);
            Some(Found { name, at: String::new(), along: Some(String::new()), more: Vec::new(), point: None, from: k, to, form: Form::Slope { var, body, point: point.clone() } })
        }
        _ => None,
    }
}

/// 字句 `a..b` の中の、引数に `var` の入った汎関数の呼び出し $F(u+tv)$ の名前
fn moved(s: &Scan, a: usize, b: usize, var: &str, known: &dyn Fn(&str) -> bool) -> Option<String> {
    (a..b).find_map(|k| {
        let Some(Tok::Var(f)) = s.tok(k) else { return None };
        (known(f) && s.tok(k + 1) == Some(&Tok::LParen)).then_some(())?;
        let end = s.close(k + 1)?;
        // g(t) のような、数だけの引数は、ふつうの関数の極限
        let moving = (k + 2..end).any(|j| matches!(s.tok(j), Some(Tok::Var(v)) if v == var));
        let function = (k + 2..end).any(|j| matches!(s.tok(j), Some(Tok::Var(v)) if v != var && !NUMBERS.contains(&v.as_str())));
        (moving && function).then(|| f.clone())
    })
}

/// 汎関数の引数 $F(u+tv)$ に出てくる、関数と読む文字。`vars` は極限の文字
pub(super) fn letters(line: &str, sheet: &Sheet, vars: &[String]) -> Vec<String> {
    let Some(s) = Scan::new(line) else { return Vec::new() };
    let mut out: Vec<String> = Vec::new();
    for k in 0..s.len_tokens() {
        let Some(Tok::Var(f)) = s.tok(k) else { continue };
        if s.tok(k + 1) != Some(&Tok::LParen) || functional(sheet, f).is_none() {
            continue;
        }
        let Some(end) = s.close(k + 1) else { continue };
        for j in k + 2..end {
            let Some(Tok::Var(v)) = s.tok(j) else { continue };
            let defined = function(sheet, v).is_some_and(|(a, _)| a.len() == 1);
            // y=F(x) の x は、座標
            let free = !defined && !taken(sheet, v) && !NUMBERS.contains(&v.as_str()) && crate::equation::coord_index(v).is_none();
            if (defined || free) && !vars.contains(v) && !out.contains(v) {
                out.push(v.clone());
            }
        }
    }
    out
}

/// 汎関数が、点の値だけの式 $P(u)=u(1)^2$ か（積分が無く、$u$ はどこでも数の点で使う）
pub(super) fn pointed(right: &str, u: &str) -> bool {
    let Some(s) = Scan::new(right) else { return false };
    let mut uses = s.uses(u).peekable();
    uses.peek().is_some()
        && uses.all(|k| {
            let open = s.after_primes(k);
            s.tok(open) == Some(&Tok::LParen) && s.close(open).is_some_and(|e| (open + 1..e).all(|j| !matches!(s.tok(j), Some(Tok::Var(_)))))
        })
}

const OPEN: &str = "極限の値を、この方法では決められません";

/// 極限・点での微分の値
pub(super) fn value(f: &Found, sheet: &Sheet, calc: &Calc, functions: &BTreeSet<String>) -> Result<Term, String> {
    let mut names = crate::expand::names();
    names.extend(functions.iter().cloned());
    let step = || Expr::Var(STEP.into());
    let (var, side, body, from) = match &f.form {
        Form::Direct => return Err("極限の形".into()),
        Form::Limit { var, side, body } => (var, *side, body, None),
        Form::Slope { var, body, point } => (var, 0, body, Some(crate::parser::parse_with(point, &names).map_err(|e| e.to_string())?)),
    };
    let toward = functions.contains(var);
    if toward {
        names.push(var.clone());
    }
    let e = crate::parser::parse_with(body, &names).map_err(|e| e.to_string())?;
    // t を ε（傾きなら 点 + ε）に
    let put = |e: &Expr| -> Result<Expr, String> {
        if toward {
            let e = valued(e, sheet, &names, functions)?;
            let e = functions.iter().fold(e, |e, f| dressed(&e, f, None, &plain(f)));
            // v = εh
            return Ok(e.rewrite(&|e| match e {
                Expr::Apply { name, primes, args } if name == var => Some(Expr::Bin(BinOp::Mul, Box::new(step()), Box::new(Expr::Apply { name: HIDDEN.into(), primes: *primes, args: args.clone() }))),
                _ => None,
            }));
        }
        let to = match &from {
            None => step(),
            Some(p) => Expr::Bin(BinOp::Add, Box::new(p.clone()), Box::new(step())),
        };
        let e = valued(&e.substitute(&|v| (v == var).then(|| to.clone())), sheet, &names, functions)?;
        Ok(functions.iter().fold(e, |e, f| dressed(&e, f, None, &plain(f))))
    };
    let hidden;
    let calc = if toward {
        hidden = calc.also(HIDDEN);
        &hidden
    } else {
        calc
    };
    let held = |e: &Expr| -> Result<Term, String> {
        crate::exact::with_work_limit(crate::exact::DEFAULT_WORK, || {
            calc.hold(true);
            let t = calc.term(e, &[]);
            calc.hold(false);
            t
        }).0
    };
    if from.is_some() {
        return both(calc, &held(&put(&e)?)?);
    }
    let Expr::Bin(BinOp::Div, top, by) = &e else { return Err("汎関数の極限は、分数 (F(u+tv)−F(u))/t の形で書いてください".into()) };
    let is_var = |e: &Expr| matches!(e, Expr::Var(v) if v == var);
    // 分母: t・|t|・tⁿ・‖v‖
    let (m, size) = match &**by {
        e if is_var(e) && !toward => (1, false),
        Expr::Call(Func::Abs, a) if a.len() == 1 && is_var(&a[0]) && !toward => (1, true),
        Expr::Bin(BinOp::Pow, a, n) if is_var(a) && !toward => match &**n {
            Expr::Num(n) if n.fract() == 0.0 && (1.0..=8.0).contains(n) => (*n as usize, false),
            _ => return Err("分母の t の累乗は、1 乗から 8 乗までの数で書いてください".into()),
        },
        Expr::Op { op, args } if op == "norm" && args.len() == 1 && is_var(&args[0]) && toward => (1, true),
        _ => return Err("汎関数の極限の分母は、t・|t|・tⁿ か、近づける関数のノルム ‖v‖ で書いてください".into()),
    };
    // 分子の全体の | |
    let (top, outer) = match &**top {
        Expr::Call(Func::Abs, a) if a.len() == 1 => (&a[0], true),
        e => (e, false),
    };
    let n = held(&put(top)?)?;
    let bent = calc.bent(&n, STEP);
    if bent && (m > 1 || toward) {
        return Err(format!("{OPEN}（絶対値などの折れ目があります）"));
    }
    let coefficient = |s: i32| -> Result<Term, String> {
        let mut t = if bent { calc.sided(&n, STEP, s)? } else { n.clone() };
        let mut fact = 1i64;
        for k in 0..=m {
            let at = settled(calc, &t)?;
            if k == m {
                return Ok(calc.neat(&mul(vec![Term::rat(1, fact as u64), at])));
            }
            match calc.decide(&at) {
                super::super::calc::Verdict::True => {}
                super::super::calc::Verdict::False(why) => return Err(format!("極限は存在しません（分子が分母より遅く 0 に近づくか、0 に近づきません。{why}）")),
                super::super::calc::Verdict::Unknown => return Err(OPEN.into()),
            }
            calc.hold(true);
            let d = calc.diff(&t, STEP);
            calc.hold(false);
            t = d?;
            fact *= k as i64 + 1;
        }
        Err(OPEN.into())
    };
    if toward {
        if !calc.calm(&n) {
            return Err(format!("{OPEN}（根号・割り算などのある式です。どの v でも同じ速さで 0 に近づくかが、式の形からは分かりません）"));
        }
        let c = coefficient(1)?;
        return match calc.decide(&c) {
            super::super::calc::Verdict::True => Ok(Term::zero()),
            super::super::calc::Verdict::False(why) => Err(format!("極限は存在しません（v を εh として近づけると、比の大きさが向き h によって違います。{}）", why.replace(HIDDEN, "h"))),
            super::super::calc::Verdict::Unknown => Err(OPEN.into()),
        };
    }
    let one = |s: i32| -> Result<Term, String> {
        let c = coefficient(s)?;
        let c = if outer { call(Func::Abs, vec![c]) } else { c };
        Ok(if (outer != size) && m % 2 == 1 && s < 0 { neg(c) } else { c })
    };
    match side {
        0 if bent || outer || size => agree(calc, one(-1)?, one(1)?),
        0 => one(1),
        s => one(s),
    }
}

/// ε=0 での値（積分は、ここで計算する）
fn settled(calc: &Calc, t: &Term) -> Result<Term, String> {
    calc.hold(true);
    let at = calc.put(t, STEP, &Term::zero());
    calc.hold(false);
    calc.settle(&at?)
}

/// 左右の極限が同じなら、その値
fn agree(calc: &Calc, l: Term, r: Term) -> Result<Term, String> {
    match calc.decide(&sub(l.clone(), r.clone())) {
        super::super::calc::Verdict::True => Ok(r),
        super::super::calc::Verdict::False(_) => {
            let shown = |t: &Term| super::super::show::words(&calc.latex(&calc.neat(t))).unwrap_or_else(|| "…".into());
            Err(format!("極限は存在しません（左からは {}、右からは {}）", shown(&l), shown(&r)))
        }
        super::super::calc::Verdict::Unknown => Err(OPEN.into()),
    }
}

/// ε の式の、ε=0 での微分（積分は、まだ計算しない）。折れ目があれば、左右を別々に
pub(super) fn both(calc: &Calc, t: &Term) -> Result<Term, String> {
    let slope = |t: &Term| {
        calc.hold(true);
        let r = calc.diff(t, STEP).and_then(|d| calc.put(&d, STEP, &Term::zero()));
        calc.hold(false);
        r
    };
    if !calc.bent(t, STEP) {
        return slope(t);
    }
    let one = |s: i32| calc.settle(&slope(&calc.sided(t, STEP, s)?)?);
    agree(calc, one(-1)?, one(1)?)
}

/// 残りの向きも、1 つずつ微分して 0 を入れる（$D^kJ(u)[h_1,\dots,h_k]$。順を替えても同じ値）
pub(super) fn slopes<'a>(calc: &Calc, t: &Term, steps: impl Iterator<Item = &'a str>) -> Result<Term, String> {
    let mut t = t.clone();
    for e in steps {
        if calc.bent(&t, e) {
            return Err("絶対値などの折れ目のある汎関数の、2 階からの微分は計算できません".into());
        }
        calc.hold(true);
        let d = calc.diff(&t, e).and_then(|d| calc.put(&d, e, &Term::zero()));
        calc.hold(false);
        t = d?;
    }
    Ok(t)
}

/// 新しい名前に替えた一覧と行
struct Renamed {
    lines: Vec<String>,
    line: String,
}

/// $F[u]=\dots$ と決めた名前の `[ ]` を `( )` に（$F[u+tv]$・$\delta F[u](v)$ も）
fn unbracketed(line: &str, names: &[String]) -> String {
    let Some(s) = Scan::new(line) else { return line.into() };
    let (mut out, mut from) = (String::new(), 0);
    for k in 0..s.len_tokens() {
        if !matches!(s.tok(k), Some(Tok::Var(f)) if names.contains(f)) || s.start(k) < from {
            continue;
        }
        let open = match s.tok(k + 1) {
            Some(Tok::LBracket) => k + 1,
            Some(Tok::Op(o)) if o == "gauss" && s.tok(k + 2) == Some(&Tok::LParen) => k + 2,
            _ => continue,
        };
        let Some(end) = s.close(open) else { continue };
        out.push_str(&s.chars(from, s.start(k + 1)));
        out.push_str(&format!("({})", unbracketed(&s.chars(s.end(open), s.start(end)), names)));
        from = s.end(end);
    }
    out + &s.chars(from, s.len())
}

/// `F[u]=…` の行の F
fn bracketed(line: &str) -> Option<String> {
    let (head, body) = line.split_once('=')?;
    (body.contains("@int(") || body.contains("@intset(")).then_some(())?;
    let s = Scan::new(head)?;
    let Tok::Var(f) = s.tok(0)? else { return None };
    let (args, next) = group(&s, 1)?;
    let [u] = args.as_slice() else { return None };
    let plain = Scan::new(u).is_some_and(|a| a.len_tokens() == 1 && matches!(a.tok(0), Some(Tok::Var(_))));
    (plain && next == s.len_tokens() && s.tok(1) != Some(&Tok::LParen)).then(|| f.clone())
}

/// 座標と同じ名前の関数 $y(t)=\sin t$ を、ふつうの名前に（$K(y)=\int y'(t)^2dt$ の $y$ も）
fn uncoordinated(lines: &[String], line: &str) -> Renamed {
    let mut now = Renamed { lines: lines.to_vec(), line: line.into() };
    for c in ["x", "y", "z", "w"] {
        let head = |l: &String| l.split_once('=').and_then(|(h, _)| crate::parser::definition_head(&format!("{h}=0"))).is_some_and(|(n, a)| n == c && a.len() == 1);
        if !lines.iter().any(head) {
            continue;
        }
        let all = || now.lines.iter().chain([&now.line]);
        let Some(new) = [c.to_uppercase(), format!("{c}9")].into_iter().find(|n| !all().any(|l| crate::generic::uses(l, n))) else { continue };
        let new = crate::views::written(&new);
        let to = |l: &String| super::super::direction::renamed(l, c, &new);
        now = Renamed { lines: now.lines.iter().map(to).collect(), line: to(&now.line) };
    }
    now
}

/// `F[u]=…` の一覧の行を `F(u)=…` に。変わらなければ None
pub(crate) fn plain_heads(src: &str, rows: &mut [String]) -> Option<String> {
    let integral = |l: &str| l.contains("@int(") || l.contains("@intset(");
    if !integral(src) && !rows.iter().any(|r| integral(r)) {
        return None;
    }
    let names: Vec<String> = src.lines().chain(rows.iter().map(String::as_str)).filter_map(|l| bracketed(l.trim())).collect();
    if names.is_empty() {
        return None;
    }
    rows.iter_mut().for_each(|r| *r = unbracketed(r, &names));
    Some(src.lines().map(|l| unbracketed(l, &names)).collect::<Vec<_>>().join("\n"))
}

/// ほかの段より先に読む行（$F(u+tv)$ の極限など。後の段は、引数の $u+tv$ を数の式と読む）
pub(crate) fn early(line: &str, sheet: &Sheet, notes: &mut Vec<String>) -> Read {
    if !line.contains(['(', '[']) || !sheet.lines.iter().any(|l| l.contains('=') && l.contains('(') && l.split_once('(').is_some_and(|(h, _)| h.trim_end().chars().count() <= 12)) {
        return Ok(None);
    }
    if super::super::definition(line, sheet).is_some_and(|(h, _)| crate::parser::definition_head(&format!("{h}=0")).is_some()) {
        return Ok(None);
    }
    let own: Vec<String> = sheet.lines.iter().filter(|l| l.trim() != line.trim()).cloned().collect();
    let now = uncoordinated(&own, line);
    let own = Sheet::new(sheet.params, &now.lines, std::slice::from_ref(&now.line));
    let Some(s) = Scan::new(&now.line) else { return Ok(None) };
    let known = |n: &str| functional(&own, n).is_some();
    if !s.names().iter().any(|n| known(n)) {
        return Ok(None);
    }
    let renamed = now.line != line;
    let fresh = (0..s.len_tokens()).any(|k| super::found(&s, k).is_none_or(|f| functional(&own, &f.name).is_some_and(|(_, r)| !r.contains("@int("))) && found(&s, k, &known).is_some());
    let spelled = renamed && (0..s.len_tokens()).any(|k| super::found(&s, k).is_some());
    // 決めていない関数どうしの等式 F(u+v)−F(u)−… = …
    let equation = (0..s.len_tokens()).any(|k| s.tok(k) == Some(&Tok::Rel(Rel::Eq))) && !line.contains(['⦃', '∈', '∀', '∃', '⇒', '⇔', '∧', '∨', ';']) && {
        // 引数を関数として呼ぶ u(x)・u'(x) 定義だけ（F(k)=∫f(t)cos(kt)dt の k は数）
        // J(p)=∫_0^x p(t)dt は、値が x の関数（作用素。ほかの段が読む）
        let called = |n: &String| functional(&own, n).is_some_and(|(u, r)| Scan::new(&r).is_some_and(|s| {
            let bound = s.bound(&|_| false);
            let number = s.names().iter().all(|v| *v == u || bound.contains(v) || crate::equation::coord_index(v).is_none());
            number && s.uses(&u).any(|k| s.tok(s.after_primes(k)) == Some(&Tok::LParen))
        }));
        let all = if s.names().iter().any(called) { letters(&now.line, &own, &[]) } else { Vec::new() };
        !all.is_empty() && all.iter().any(|v| function(&own, v).is_none())
    };
    if !fresh && !spelled && !equation {
        return Ok(None);
    }
    super::with(&now.line, &own, notes, true)
}
