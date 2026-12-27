//! 擬微分作用素: 記号 $p(\xi)$ を掛ける演算 $p(D)u=\frac1{2\pi}\int e^{ix\xi}p(\xi)\hat u(\xi)\,d\xi$ として読む
//! $|D|u$・$(-\Delta)^su$・$\sqrt{-\Delta}\,u$・$(1-\Delta)^{-1}u$・$e^{-|D|}u$、微分作用素の交換子 $[D,x]u$ と順序 $xDu$・$D(xu)$、
//! 積分の文字を $\xi$・$\omega$ などにした $\int\dots\,d\xi$。
//!
//! - 記号は $D=\frac d{dx}\mapsto i\xi$・$\Delta\mapsto-\xi^2$・$I\mapsto1$。作用素を重ねると、記号の積（$|D|(|D|u)$ は $\xi^2$ なので $-u''$）
//! - 記号が $\xi$ の多項式なら、ふつうの微分。$\cos(ax+b)$・$\sin(ax+b)$ とその和は、$p(\pm a)$ 倍（どの $x$ でも、式のまま）
//! - ほかは、フーリエ変換が式で書ける $x^ne^{-ax^2+bx+c}$・$e^{-a|x|}$ だけ、定義の積分に開く。書けなければ断る
//! - $D$・$\Delta$ を自分で決めていれば、何もしない

use std::collections::BTreeSet;

use super::calc::Calc;
use super::{answer, formula, function, taken, with_definitions, Answer};
use crate::exact::term::{add, div, mul, neg, pow, sub, Atom, Term};
use crate::functions::Func;
use crate::generic::Scan;
use crate::parser::{Constant, Rel, Tok};
use crate::textbook::{Read, Sheet};
use crate::views::written;

type R<T> = Result<T, String>;

/// 記号の文字 $\xi$
const XI: &str = "#xi";
/// 計算エンジンの文の中で使う、記号の文字の名前
const XI_TEXT: &str = "symbolxi";

/// 積分の文字を書いた印 `@int({auto},a,b)(… d {xi})` を `@int({xi},a,b)(…)` に。書かない文字はそのまま
pub(crate) fn letters(line: &str, sheet: &Sheet, _: &mut Vec<String>) -> Read {
    const MARK: &str = "{auto}";
    if !line.contains(MARK) {
        return Ok(None);
    }
    let mut now = line.to_string();
    let mut from = 0;
    while let Some(at) = now[from..].find(MARK).map(|k| k + from) {
        from = at + MARK.len();
        let Some(new) = named(&now, at, sheet) else { continue };
        now = new;
        from = at;
    }
    Ok((now != line).then_some(now))
}

fn named(text: &str, at: usize, sheet: &Sheet) -> Option<String> {
    text[..at].trim_end().ends_with("@int(").then_some(())?;
    let k = text[..at].chars().count();
    let s = Scan::new(text)?;
    let auto = (0..s.len_tokens()).find(|j| s.start(*j) == k)?;
    let head = s.close(auto - 1)?;
    (s.tok(head + 1) == Some(&Tok::LParen)).then_some(())?;
    let end = s.close(head + 1)?;
    // 中のいちばん外の d ξ は 1 つだけ。その文字を、数の名前が使っていない
    let spots: Vec<usize> = (head + 2..end).filter(|j| matches!(s.tok(*j), Some(Tok::Var(d)) if d == "d") && matches!(s.tok(j + 1), Some(Tok::Var(v)) if v.chars().count() > 1 && v.bytes().all(|b| b.is_ascii_lowercase()))).collect();
    let [d] = spots[..] else { return None };
    let Some(Tok::Var(v)) = s.tok(d + 1) else { return None };
    if taken(sheet, "d") || super::taken(sheet, v) && !sheet.params.contains_key(v) {
        return None;
    }
    // 右の端か、分数の上 (dξ)/(1+ξ²)
    let last = d + 2 == end;
    let over = s.tok(d + 2) == Some(&Tok::RParen) && s.tok(d - 1) == Some(&Tok::LParen) && s.tok(d + 3) == Some(&Tok::Slash);
    let left = if last { s.chars(s.end(head + 1), s.start(d)) } else if over { format!("{}1{}", s.chars(s.end(head + 1), s.start(d)), s.chars(s.end(d + 1), s.start(end))) } else { return None };
    let left = if left.trim().is_empty() { "1".to_string() } else { left.trim().to_string() };
    Some(format!("{}{}{}({left}){}", s.chars(0, s.start(auto)), written(v), s.chars(s.end(auto), s.end(head)), s.chars(s.end(end), s.len())))
}

/// 計算エンジンの文。`xi` のような 2 文字以上の名前は `{xi}` に（`x·i` と読ませない）
fn engine(calc: &Calc, t: &Term) -> Option<String> {
    let mut t = t.clone();
    for n in calc.letters(&t) {
        if n.chars().count() > 1 && Scan::new(&n).is_none_or(|s| s.len_tokens() != 1) {
            t = calc.put(&t, &n, &Term::Sym(format!("{{{n}}}"))).ok()?;
        }
    }
    calc.engine(&t)
}

/// $x$ の入った等式の片側にある、$\xi$ の積分 $\int_{-\infty}^\infty e^{ix\xi}h(\xi)\,d\xi$ を式にして、どの $x$ でも等しいかを答える
/// （$h$ が $\xi^ne^{-a\xi^2+b\xi+c}$ か $\frac1{\xi^2+a^2}$ のとき）。式にできなければ None
fn identity(line: &str, sheet: &Sheet, notes: &mut Vec<String>) -> Option<String> {
    if line.matches('=').count() != 1 || line.contains(['∈', '⦃', '⇔', '⇒', '<', '>']) || !line.contains("-∞,∞") {
        return None;
    }
    let s = Scan::new(line)?;
    let n = s.len_tokens();
    let spots: Vec<(usize, usize, usize)> = (0..n).filter_map(|k| {
        (s.tok(k) == Some(&Tok::Op("int".into()))).then_some(())?;
        let e = s.close(k + 1)?;
        let a = s.arguments(k + 1, e);
        (a.len() == 3 && a[1] == "-∞" && a[2] == "∞" && s.tok(e + 1) == Some(&Tok::LParen)).then_some(())?;
        Some((k, e, s.close(e + 1)?))
    }).collect();
    let [(k, e, to)] = spots[..] else { return None };
    let v = crate::views::unwritten(&s.arguments(k + 1, e)[0]);
    // 外にも、中にも、座標 x がある
    let outside = (0..k).chain(to..n).any(|j| var(&s, j) == Some("x"));
    // y=x+∫… のような、グラフの行ではない
    let graph = (0..k).chain(to..n).any(|j| matches!(var(&s, j), Some("y" | "z" | "r" | "theta")));
    (v != "x" && outside && !graph && (e..to).any(|j| var(&s, j) == Some("x"))).then_some(())?;
    let said = with_definitions(sheet, || {
        let eval = Eval { sheet, calc: Calc::new(sheet.params, BTreeSet::new()), vars: vec![v] };
        let body = formula::read(&s.chars(s.start(e + 1), s.end(to)), &eval.calc).ok()?;
        let value = match eval.transform(&body) {
            Ok(t) => eval.calc.put(&t, XI, &Term::zero()).ok()?,
            Err(_) => eval.cauchy(&body)?,
        };
        let text = format!("{} {{closed}} {}", s.chars(0, s.start(k)), s.chars(s.end(to), s.len()));
        let sides = text.split('=').map(|t| eval.calc.put(&formula::read(t.trim(), &eval.calc).ok()?, "closed", &value).ok()).collect::<Option<Vec<_>>>()?;
        let sides: Vec<Term> = sides.iter().map(|t| eval.calc.simple(&crate::exact::commands::expand(t))).collect();
        Some(formula::verdict(&eval.calc, &sides, &["x".to_string()]))
    })?;
    if said.contains("決められません") {
        return None;
    }
    notes.push("∞ までの積分は、e^(−aξ²+bξ+c) と 1/(ξ²+a²) の公式で式にしました".into());
    let text = answer(Answer { kind: said, latex: String::new() });
    crate::textbook::depends(&text, super::reached(s.names().into_iter().filter(|n| taken(sheet, n)).collect(), sheet));
    Some(text)
}

/// 積分で決めた関数 $\hat u(\xi)=\int_{-\infty}^\infty e^{-ix\xi}u(x)\,dx$ を、もう一度 ∞ まで積むとき、先に式にする（$u$ が $x^ne^{-ax^2+bx+c}$ のとき）
pub(crate) fn closed(line: &str, sheet: &Sheet, notes: &mut Vec<String>) -> Read {
    if let Some(t) = identity(line, sheet, notes) {
        return Ok(Some(t));
    }
    if !line.contains("@int(") || !line.contains('∞') || !sheet.lines.iter().any(|l| l.trim() != line.trim() && l.contains("@int(") && l.contains("-∞,∞") && l.contains("e^(")) {
        return Ok(None);
    }
    let Some(s) = Scan::new(line) else { return Ok(None) };
    let calls: Vec<(usize, usize, String, String)> = (0..s.len_tokens()).filter_map(|k| {
        let v = var(&s, k)?;
        let (args, right) = function(sheet, v).filter(|(a, r)| a.len() == 1 && r.contains("@int(") && r.contains("-∞,∞") && s.tok(k + 1) == Some(&Tok::LParen))?;
        // この呼び出しは、∞ までの積分の中にある
        let inside = (0..k).any(|j| s.tok(j) == Some(&Tok::Op("int".into())) && s.close(j + 1).is_some_and(|e| s.chars(s.start(j), s.start(e)).contains('∞') && s.tok(e + 1) == Some(&Tok::LParen) && s.close(e + 1).is_some_and(|c| c > k)));
        inside.then(|| Some((k, s.close(k + 1)?, crate::views::unwritten(&args[0]), right)))?
    }).collect();
    if calls.is_empty() {
        return Ok(None);
    }
    let done = with_definitions(sheet, || -> Option<String> {
        let (mut out, mut from) = (String::new(), 0);
        for (k, e, letter, right) in &calls {
            let r = Scan::new(right)?;
            let j = (0..r.len_tokens()).find(|j| r.tok(*j) == Some(&Tok::Op("int".into())))?;
            let h = r.close(j + 1)?;
            let ends = r.arguments(j + 1, h);
            (ends.len() == 3 && ends[1] == "-∞" && ends[2] == "∞" && r.tok(h + 1) == Some(&Tok::LParen) && r.close(h + 1) == Some(r.len_tokens() - 1)).then_some(())?;
            let v = crate::views::unwritten(&ends[0]);
            let eval = Eval { sheet, calc: Calc::new(sheet.params, BTreeSet::new()), vars: vec![v] };
            let body = formula::read(&r.from(h + 1), &eval.calc).ok()?;
            let value = eval.calc.put(&eval.transform(&body).ok()?, XI, &Term::zero()).ok()?;
            let before = r.chars(0, r.start(j));
            let before = before.trim().trim_end_matches(['*', '·']).trim();
            let c = if before.is_empty() { Term::one() } else { formula::read(before, &eval.calc).ok()? };
            let at = formula::read(&s.chars(s.end(k + 1), s.start(*e)), &eval.calc).ok()?;
            let value = eval.calc.put(&eval.calc.simple(&mul(vec![c, value])), letter, &at).ok()?;
            out.push_str(&s.chars(from, s.start(*k)));
            out.push_str(&format!("({})", engine(&eval.calc, &value)?));
            from = s.end(*e);
        }
        Some(out + &s.chars(from, s.len()))
    });
    if let Some(t) = &done {
        notes.push("積分で決めた関数は、先に式にしてから積みました（e^(−ax²+bx+c) の積分の公式）".into());
        crate::textbook::depends(t, super::reached(s.names().into_iter().filter(|n| taken(sheet, n)).collect(), sheet));
    }
    Ok(done)
}

fn var(s: &Scan, k: usize) -> Option<&str> {
    if let Some(Tok::Var(v)) = s.tok(k) { Some(v) } else { None }
}

fn free(sheet: &Sheet) -> bool {
    !taken(sheet, "D") && !taken(sheet, "Delta")
}

/// 字句 a..b が、作用素だけの式（記号に直せる）か
fn symbolic(s: &Scan, a: usize, b: usize, sheet: &Sheet) -> bool {
    let own = |k: usize| matches!(var(s, k), Some("D" | "Delta"));
    a < b && (a..b).any(own) && (a..b).all(|k| match s.tok(k) {
        // 作用素のすぐ右に、掛かる相手は無い
        Some(Tok::Var(v)) => (own(k) || v == "I" && !taken(sheet, "I") || sheet.params.contains_key(v) || v == "t") && !(k > a && own(k - 1)),
        Some(Tok::Num(_) | Tok::Plus | Tok::Minus | Tok::Star | Tok::Slash | Tok::Caret | Tok::RParen) => true,
        Some(Tok::LParen) => !(k > a && own(k - 1)),
        Some(Tok::Const(c)) => matches!(c, Constant::Pi | Constant::E),
        Some(Tok::Func(f)) => matches!(f, Func::Abs | Func::Sqrt | Func::Exp),
        _ => false,
    })
}

/// 字句 `k` から始まる作用素の、終わりの次の字句と、微分の多項式でないか
fn operator(s: &Scan, k: usize, b: usize, sheet: &Sheet) -> Option<(usize, bool)> {
    let group = |j: usize| (s.tok(j) == Some(&Tok::LParen)).then(|| s.close(j)).flatten().filter(|e| *e < b && symbolic(s, j + 1, *e, sheet));
    let (mut next, mut odd) = match s.tok(k)? {
        Tok::Func(Func::Abs | Func::Sqrt | Func::Exp) => (group(k + 1)? + 1, true),
        Tok::Const(Constant::E) if s.tok(k + 1) == Some(&Tok::Caret) => return group(k + 2).map(|e| (e + 1, true)),
        Tok::LParen => (group(k)? + 1, false),
        _ => return None,
    };
    if s.tok(next) == Some(&Tok::Caret) && next < b {
        let whole = |j: usize| matches!(s.tok(j), Some(Tok::Num(n)) if n.fract() == 0.0);
        if s.tok(next + 1) == Some(&Tok::LParen) {
            let e = s.close(next + 1).filter(|e| *e < b)?;
            odd |= !(e == next + 3 && whole(next + 2));
            next = e + 1;
        } else {
            odd |= !whole(next + 1);
            next += 2;
        }
    }
    Some((next, odd))
}

/// 掛かる相手（決めた関数・$\cos$ などの式・括弧・別の作用素）が、字句 `k` から始まるか
fn operand(s: &Scan, k: usize, b: usize, sheet: &Sheet) -> bool {
    k < b && match s.tok(k) {
        Some(Tok::Var(v)) => function(sheet, v).is_some_and(|f| f.0.len() <= 3) || v == "D",
        Some(Tok::Func(_) | Tok::LParen | Tok::Const(Constant::E)) => true,
        _ => false,
    }
}

fn claims(s: &Scan, sheet: &Sheet) -> bool {
    let n = s.len_tokens();
    let named = |k: usize| var(s, k).is_some_and(|v| function(sheet, v).is_some_and(|f| f.0.len() == 1));
    (0..n).any(|k| {
        if operator(s, k, n, sheet).is_some_and(|(e, odd)| odd && operand(s, e, n, sheet)) {
            return true;
        }
        // [D,x]u
        if s.tok(k) == Some(&Tok::LBracket) {
            return s.close(k).is_some_and(|e| s.tok(e) == Some(&Tok::RBracket) && named(e + 1) && s.arguments(k, e).len() == 2 && (k + 1..e).any(|j| matches!(var(s, j), Some("D" | "Delta"))));
        }
        // xDu
        k > 0 && var(s, k) == Some("D") && named(k + 1) && s.tok(k + 2) != Some(&Tok::LParen) && var(s, k - 1) == Some("x")
    })
}

/// 記号 × 関数 の和
type Parts = Vec<(Term, Term)>;

/// 答えの側 1 つ: 式のままの値か、定義の積分を書いた文
enum Side {
    Exact(Term),
    Text(String),
}

struct Eval<'a> {
    sheet: &'a Sheet<'a>,
    calc: Calc<'a>,
    /// 微分する文字
    vars: Vec<String>,
}

pub(super) fn read(line: &str, sheet: &Sheet, notes: &mut Vec<String>) -> Read {
    if !line.contains('D') || line.contains(['∈', '⦃', '⇔', '⇒', '<', '>', '≤', '≥', '⟦']) || line.contains("@forall") || line.contains("a.e") || !free(sheet) {
        return Ok(None);
    }
    let Some(s) = Scan::new(line).filter(|s| claims(s, sheet)) else { return Ok(None) };
    let own: Vec<String> = s.names();
    let done = with_definitions(sheet, || {
        let calc = Calc::new(sheet.params, BTreeSet::new());
        // 動く文字: 決めた関数の引数か、式の中の x・t
        let mut vars: Vec<String> = own.iter().find_map(|v| function(sheet, v).map(|f| f.0)).unwrap_or_default();
        if vars.is_empty() {
            let of = |v: &str| own.iter().any(|o| o == v) && !sheet.params.contains_key(v);
            vars = ["x", "y", "z"].into_iter().filter(|v| of(v)).map(|v| v.to_string()).collect();
            if vars.is_empty() {
                vars = ["t"].into_iter().filter(|v| of(v)).map(|v| v.to_string()).collect();
            }
        }
        if vars.is_empty() {
            return Err("何の関数に作用するかが決まりません（u(x) = … のように、x の関数にしてください）".to_string());
        }
        let e = Eval { sheet, calc, vars };
        e.row(&s)
    });
    let text = done?;
    if s.names().iter().any(|v| matches!(v.as_str(), "D" | "Delta")) {
        notes.push("D = d/dx・Δ の式は、フーリエの記号（D ↦ iξ、Δ ↦ −ξ²）を掛ける作用素と読みました".into());
    }
    crate::textbook::depends(&text, super::reached(own.into_iter().filter(|n| taken(sheet, n)).collect(), sheet));
    Ok(Some(text))
}

impl Eval<'_> {
    fn x(&self) -> Term {
        Term::Sym(self.vars[0].clone())
    }

    fn row(&self, s: &Scan) -> R<String> {
        let n = s.len_tokens();
        let cuts: Vec<usize> = (0..n).filter(|k| s.tok(*k) == Some(&Tok::Rel(Rel::Eq))).collect();
        let mut from = 0;
        let mut sides = Vec::new();
        for c in cuts.into_iter().chain([n]) {
            sides.push(self.side(s, from, c)?);
            from = c + 1;
        }
        let exact: Option<Vec<Term>> = sides.iter().map(|x| if let Side::Exact(t) = x { Some(t.clone()) } else { None }).collect();
        if let Some(t) = exact.filter(|t| t.len() > 1) {
            let mut letters: Vec<String> = t.iter().flat_map(|t| self.calc.letters(t)).filter(|l| !self.sheet.params.contains_key(l)).collect();
            letters.sort();
            letters.dedup();
            let kind = formula::verdict(&self.calc, &t, &letters.iter().map(|l| crate::expand::screen_name(l)).collect::<Vec<_>>());
            return Ok(answer(Answer { kind, latex: String::new() }));
        }
        let texts = sides.iter().map(|x| match x {
            Side::Exact(t) => self.calc.engine(&self.calc.neat(t)).ok_or_else(|| "値を式で書けません".to_string()),
            Side::Text(t) => Ok(t.clone()),
        }).collect::<R<Vec<_>>>()?;
        if texts.len() > 1 && self.vars.iter().any(|v| texts.iter().any(|t| crate::generic::uses(t, v))) {
            return Err(format!("どの {0} でも等しいかは、積分のままでは決められません。(…)(0) のように、{0} の値を決めて書いてください", self.vars[0]));
        }
        Ok(texts.join("="))
    }

    /// 等式の片側
    fn side(&self, s: &Scan, a: usize, b: usize) -> R<Side> {
        let mut exact = Vec::new();
        let mut texts: Vec<String> = Vec::new();
        for (minus, p, q) in terms(s, a, b) {
            // 点での値 (|D|u)(0)・|D|u(0)
            let (parts, at) = self.pointed(s, p, q)?;
            for part in parts {
                let sign = |t: Term| if minus { neg(t) } else { t };
                match self.real(&part)? {
                    Side::Exact(t) => {
                        let t = match &at { Some(x) => self.calc.put(&t, &self.vars[0], x)?, None => t };
                        exact.push(sign(t));
                    }
                    Side::Text(_) => {
                        let f = self.fourier(&part, at.as_ref())?;
                        match f {
                            Side::Exact(t) => exact.push(sign(t)),
                            Side::Text(t) => texts.push(format!("{}({t})", if minus { "-" } else { "+" })),
                        }
                    }
                }
            }
        }
        let rest = self.calc.simple(&add(exact));
        if texts.is_empty() {
            return Ok(Side::Exact(rest));
        }
        let rest = self.calc.engine(&rest).ok_or("値を式で書けません")?;
        Ok(Side::Text(format!("({rest}){}", texts.join(""))))
    }

    /// 項を、後ろの点と分ける
    fn pointed(&self, s: &Scan, a: usize, b: usize) -> R<(Parts, Option<Term>)> {
        if s.tok(b - 1) == Some(&Tok::RParen) && self.vars.len() == 1 {
            let open = (a..b).find(|k| s.tok(*k) == Some(&Tok::LParen) && s.close(*k) == Some(b - 1));
            if let Some(o) = open.filter(|o| *o > a) {
                let group = s.tok(o - 1) == Some(&Tok::RParen) && (a..o).any(|k| s.close(k) == Some(o - 1) && s.tok(k) == Some(&Tok::LParen) && self.acts(s, k + 1, o - 1) && operator(s, k, b, self.sheet).is_none());
                let call = var(s, o - 1).is_some_and(|v| function(self.sheet, v).is_some()) && self.acts(s, a, o);
                if group || call {
                    let t = formula::read(&s.chars(s.end(o), s.start(b - 1)), &self.calc)?;
                    if t != self.x() {
                        if self.calc.moves(&t, &self.vars[0]) {
                            return Err("作用素を掛けた関数の点は、数にしてください".into());
                        }
                        return Ok((self.term(s, a, o)?, Some(t)));
                    }
                    return Ok((self.term(s, a, o)?, None));
                }
            }
        }
        Ok((self.term(s, a, b)?, None))
    }

    /// 作用素（か D・交換子）が、字句 a..b にあるか
    fn acts(&self, s: &Scan, a: usize, b: usize) -> bool {
        (a..b).any(|k| operator(s, k, b, self.sheet).is_some() || matches!(var(s, k), Some("D" | "Delta")))
    }

    fn sum(&self, s: &Scan, a: usize, b: usize) -> R<Parts> {
        let mut out = Vec::new();
        for (minus, p, q) in terms(s, a, b) {
            out.extend(self.term(s, p, q)?.into_iter().map(|(p, u)| (p, if minus { neg(u) } else { u })));
        }
        Ok(out)
    }

    fn term(&self, s: &Scan, a: usize, b: usize) -> R<Parts> {
        if a >= b {
            return Err("式が途中で終わっています".into());
        }
        if !self.acts(s, a, b) {
            return Ok(vec![(Term::one(), self.plain(s, a, b)?)]);
        }
        // 作用素の前の係数
        let first = (a..b).find(|k| {
            let inside = (a..*k).any(|j| s.tok(j) == Some(&Tok::LParen) && s.close(j).is_some_and(|e| e > *k));
            !inside && (operator(s, *k, b, self.sheet).is_some_and(|(e, _)| e < b && s.tok(e) != Some(&Tok::Slash)) || matches!(var(s, *k), Some("D" | "Delta")) || s.tok(*k) == Some(&Tok::LBracket) || s.tok(*k) == Some(&Tok::LParen) && s.close(*k).is_some_and(|e| self.acts(s, k + 1, e)))
        }).ok_or("この作用素の式は、まだ読めません")?;
        if first > a {
            let mut to = first;
            while to > a && s.tok(to - 1) == Some(&Tok::Star) {
                to -= 1;
            }
            if s.tok(to - 1) == Some(&Tok::Slash) {
                return Err("作用素で割る式は読めません（(1 − Δ)^(−1) のように書いてください）".into());
            }
            let c = self.plain(s, a, to)?;
            return self.multiplied(&c, self.term(s, first, b)?);
        }
        if let Some((e, _)) = operator(s, a, b, self.sheet).filter(|(e, _)| *e < b) {
            let p = self.symbol(s, a, e)?;
            return Ok(self.term(s, e, b)?.into_iter().map(|(q, u)| (mul(vec![p.clone(), q]), u)).collect());
        }
        if let Some(d) = var(s, a).filter(|d| matches!(*d, "D" | "Delta")) {
            let (n, k) = match (s.tok(a + 1), s.tok(a + 2), s.tok(a + 3), s.tok(a + 4)) {
                (Some(Tok::Caret), Some(Tok::LParen), Some(Tok::Num(n)), Some(Tok::RParen)) if n.fract() == 0.0 && *n > 0.0 => (*n as i64, a + 5),
                (Some(Tok::Caret), ..) => return Err("D の指数は、|D|^s か D^2 のように書いてください".into()),
                _ => (1, a + 1),
            };
            let p = pow(symbol_of(d), Term::int(n));
            return Ok(self.term(s, k, b)?.into_iter().map(|(q, u)| (mul(vec![p.clone(), q]), u)).collect());
        }
        if s.tok(a) == Some(&Tok::LBracket) {
            let e = s.close(a).filter(|e| *e < b).ok_or("括弧が閉じていません")?;
            let cut = (a + 1..e).find(|k| s.tok(*k) == Some(&Tok::Comma)).ok_or("交換子は [A, B]u と書いてください")?;
            let u = self.term(s, e + 1, b)?;
            let one = self.word(s, a + 1, cut, self.word(s, cut + 1, e, u.clone())?)?;
            let two = self.word(s, cut + 1, e, self.word(s, a + 1, cut, u)?)?;
            return Ok(one.into_iter().chain(two.into_iter().map(|(p, u)| (p, neg(u)))).collect());
        }
        // (|D|u) と、その後ろの因子
        let e = s.close(a).filter(|e| *e < b).ok_or("括弧が閉じていません")?;
        let inner = self.sum(s, a + 1, e)?;
        if e + 1 == b {
            return Ok(inner);
        }
        let from = if s.tok(e + 1) == Some(&Tok::Star) { e + 2 } else { e + 1 };
        if self.acts(s, from, b) || s.tok(e + 1) == Some(&Tok::Slash) && !matches!(s.tok(e + 2), Some(Tok::Num(_) | Tok::LParen)) {
            return Err("この作用素の式は、まだ読めません".into());
        }
        let c = if s.tok(e + 1) == Some(&Tok::Slash) { pow(self.plain(s, e + 2, b)?, Term::int(-1)) } else { self.plain(s, from, b)? };
        self.multiplied(&c, inner)
    }

    /// 交換子の片方を掛ける
    fn word(&self, s: &Scan, a: usize, b: usize, u: Parts) -> R<Parts> {
        if a < b && symbolic(s, a, b, self.sheet) {
            let p = self.symbol(s, a, b)?;
            return Ok(u.into_iter().map(|(q, u)| (mul(vec![p.clone(), q]), u)).collect());
        }
        if self.acts(s, a, b) {
            return Err("交換子の中は、作用素か、掛ける関数のどちらかにしてください".into());
        }
        self.multiplied(&self.plain(s, a, b)?, u)
    }

    /// 関数 `c` を掛ける
    fn multiplied(&self, c: &Term, parts: Parts) -> R<Parts> {
        let constant = !self.vars.iter().any(|v| self.calc.moves(c, v));
        parts.into_iter().map(|(p, u)| {
            if constant {
                return Ok((p, mul(vec![c.clone(), u])));
            }
            match self.real(&(p, u))? {
                Side::Exact(t) => Ok((Term::one(), mul(vec![c.clone(), t]))),
                Side::Text(_) => Err("積分のままの値に、関数を掛けることはできません".into()),
            }
        }).collect()
    }

    /// 作用素の無い式。引数を書かない関数の名前 u・u'' は u(x)・u''(x)
    fn plain(&self, s: &Scan, a: usize, b: usize) -> R<Term> {
        let mut out = String::new();
        let mut from = s.start(a);
        for k in a..b {
            let Some((args, _)) = var(s, k).and_then(|v| function(self.sheet, v)) else { continue };
            let next = s.after_primes(k);
            if s.tok(next) == Some(&Tok::LParen) && next < b && s.close(next).is_some_and(|e| s.arguments(next, e).len() == args.len()) {
                continue;
            }
            out.push_str(&s.chars(from, s.end(next - 1)));
            out.push_str(&format!("({})", args.iter().map(|a| written(&crate::views::unwritten(a))).collect::<Vec<_>>().join(",")));
            from = s.end(next - 1);
        }
        out.push_str(&s.chars(from, s.end(b - 1)));
        formula::read(&out, &self.calc)
    }

    /// 作用素の式 a..b の記号
    fn symbol(&self, s: &Scan, a: usize, b: usize) -> R<Term> {
        let mut out = String::new();
        let mut env: Vec<(String, Term)> = Vec::new();
        let mut from = s.start(a);
        let mut k = a;
        while k < b {
            let put = match s.tok(k) {
                Some(Tok::Var(v)) if v == "D" => Some((format!("(i*{{{XI_TEXT}}})"), k)),
                Some(Tok::Var(v)) if v == "Delta" => Some((format!("(-{{{XI_TEXT}}}^(2))"), k)),
                Some(Tok::Var(v)) if v == "I" => Some(("1".to_string(), k)),
                Some(Tok::Func(Func::Abs)) => {
                    let e = s.close(k + 1).ok_or("括弧が閉じていません")?;
                    let q = self.symbol(s, k + 2, e)?;
                    // |iξ| = √ξ²、実数の q は √q²
                    let square = self.calc.simple(&mul(vec![q.clone(), q]));
                    let square = if crate::exact::term::has_i(&square) { return Err("この作用素の絶対値は読めません".into()) } else { square };
                    let at_one = self.calc.simple(&self.calc.put(&square, XI, &Term::one())?);
                    let square = if at_one.is_number() && !crate::exact::term::is_positive_number(&at_one) { neg(square) } else { square };
                    let n = format!("symbolabs{}", (b'a' + env.len() as u8) as char);
                    env.push((n.clone(), pow(self.calc.simple(&square), Term::rat(1, 2))));
                    Some((format!("{{{n}}}"), e))
                }
                _ => None,
            };
            let Some((text, to)) = put else {
                k += 1;
                continue;
            };
            out.push_str(&s.chars(from, s.start(k)));
            out.push_str(&format!(" {text} "));
            from = s.end(to);
            k = to + 1;
        }
        out.push_str(&s.chars(from, s.end(b - 1)));
        let mut t = formula::read(&out, &self.calc)?;
        t = self.calc.put(&t, XI_TEXT, &Term::Sym(XI.into()))?;
        for (n, v) in &env {
            t = self.calc.put(&t, n, v)?;
        }
        Ok(t)
    }

    /// 記号が ξ の多項式なら、その係数（次数の低い順）
    fn polynomial(&self, p: &Term) -> R<Option<Vec<Term>>> {
        let p = self.calc.simple(p);
        if !self.calc.moves(&p, XI) {
            return Ok(Some(vec![p]));
        }
        let mut c = Vec::new();
        let (mut d, mut fact) = (p.clone(), 1i64);
        for k in 0..=8i64 {
            let Ok(at) = self.calc.put(&d, XI, &Term::zero()) else { return Ok(None) };
            c.push(mul(vec![Term::rat(1, fact as u64), at]));
            d = self.calc.diff(&d, XI)?;
            if d.is_zero() {
                let back = add(c.iter().enumerate().map(|(k, c)| mul(vec![c.clone(), pow(Term::Sym(XI.into()), Term::int(k as i64))])).collect());
                return Ok(self.calc.zero(&sub(back, p)).then_some(c));
            }
            fact *= k + 1;
        }
        Ok(None)
    }

    fn even(&self, p: &Term) -> R<bool> {
        let back = self.calc.put(p, XI, &neg(Term::Sym(XI.into())))?;
        Ok(self.calc.zero(&sub(back, p.clone())))
    }

    /// p(D)u を、式のまま。書けなければ `Text`（積分にする）
    fn real(&self, (p, u): &(Term, Term)) -> R<Side> {
        if let Some(c) = self.polynomial(p)? {
            let many = self.vars.len() > 1;
            if many && c.iter().skip(1).step_by(2).any(|c| !c.is_zero()) {
                return Err("2 変数以上の関数には、Δ の式の作用素だけを掛けられます".into());
            }
            let mut out = Vec::new();
            let mut d = u.clone();
            for (k, c) in c.iter().enumerate() {
                if many {
                    if k % 2 == 0 {
                        out.push(mul(vec![Term::int(if k % 4 == 0 { 1 } else { -1 }), c.clone(), d.clone()]));
                        d = add(self.vars.iter().map(|v| self.calc.diff_n(&d, v, 2)).collect::<R<Vec<_>>>()?);
                    }
                    continue;
                }
                // ξ^k は (−i)^k D^k
                out.push(mul(vec![pow(neg(Term::Atom(Atom::I)), Term::int(k as i64)), c.clone(), d.clone()]));
                d = self.calc.diff(&d, &self.vars[0])?;
            }
            return Ok(Side::Exact(self.calc.simple(&add(out))));
        }
        Ok(self.waves(p, u)?.map_or(Side::Text(String::new()), Side::Exact))
    }

    /// $\cos$・$\sin$ の和への作用
    fn waves(&self, p: &Term, u: &Term) -> R<Option<Term>> {
        let u = crate::exact::commands::expand(u);
        let items = if let Term::Add(v) = &u { v.clone() } else { vec![u.clone()] };
        let mut out = Vec::new();
        for t in items {
            let moving = |t: &Term| self.vars.iter().any(|v| self.calc.moves(t, v));
            let factors = if let Term::Mul(v) = &t { v.clone() } else { vec![t.clone()] };
            let (moves, still): (Vec<Term>, Vec<Term>) = factors.into_iter().partition(|f| moving(f));
            let at = |k: &Term| -> R<Term> {
                let v = self.calc.put(p, XI, k).map_err(|_| "この作用素は、この関数に掛けられません（記号が、この振動数で有限の値になりません）".to_string())?;
                let v = self.calc.simple(&v);
                if v.has_division_by_zero() { Err("この作用素は、この関数に掛けられません（記号が、この振動数で有限の値になりません）".into()) } else { Ok(v) }
            };
            match &moves[..] {
                [] => out.push(mul(vec![at(&Term::zero())?, t.clone()])),
                [Term::Fn(f @ (Func::Sin | Func::Cos), a)] => {
                    let slopes = self.vars.iter().map(|v| self.calc.diff(&a[0], v)).collect::<R<Vec<_>>>()?;
                    if slopes.iter().any(&moving) {
                        return Ok(None);
                    }
                    let k = if self.vars.len() == 1 { slopes[0].clone() } else {
                        if !self.even(p)? {
                            return Err("2 変数以上の関数には、Δ の式の作用素だけを掛けられます".into());
                        }
                        pow(add(slopes.iter().map(|s| pow(s.clone(), Term::int(2))).collect()), Term::rat(1, 2))
                    };
                    let (up, down) = (at(&k)?, at(&neg(k))?);
                    let half = Term::rat(1, 2);
                    let mean = mul(vec![half.clone(), add(vec![up.clone(), down.clone()])]);
                    let odd = mul(vec![half, Term::Atom(Atom::I), sub(up, down)]);
                    let other = Term::Fn(if *f == Func::Sin { Func::Cos } else { Func::Sin }, a.clone());
                    let odd = if *f == Func::Sin { neg(odd) } else { odd };
                    out.push(mul(still.iter().cloned().chain([add(vec![mul(vec![mean, moves[0].clone()]), mul(vec![odd, other])])]).collect()));
                }
                _ => return Ok(None),
            }
        }
        Ok(Some(self.calc.simple(&add(out))))
    }

    /// 定義の積分 $\frac1{2\pi}\int e^{ix\xi}p(\xi)\hat u(\xi)\,d\xi$
    fn fourier(&self, (p, u): &(Term, Term), at: Option<&Term>) -> R<Side> {
        if self.vars.len() > 1 {
            return Err("2 変数以上の関数への、この作用素の値は、まだ計算できません（cos・sin の和なら計算できます）".into());
        }
        let hat = self.transform(u)?;
        let xi = Term::Sym(XI.into());
        let x = at.cloned().unwrap_or_else(|| self.x());
        let body = self.calc.simple(&mul(vec![p.clone(), hat]));
        let two_pi = mul(vec![Term::int(2), Term::Atom(Atom::Pi)]);
        // 偶関数なら、0 から ∞ までの cos の積分
        let even = self.even(&body)? && !crate::exact::term::has_i(&body);
        let phase = mul(vec![xi, x]);
        let (f, lo) = if even {
            (div(mul(vec![Term::int(2), body, crate::exact::term::call(Func::Cos, vec![phase])]), two_pi), Some(Term::zero()))
        } else {
            (div(mul(vec![body, pow(Term::Atom(Atom::E), mul(vec![Term::Atom(Atom::I), phase]))]), two_pi), None)
        };
        let f = self.calc.simple(&f);
        if even && at.is_some() {
            // √ξ² は、0 から ∞ では ξ
            let half = self.calc.put(&f, XI, &pow(Term::Sym("#half".into()), Term::rat(1, 2))).ok().map(|t| self.calc.simple(&t));
            let plain = half.filter(|t| !self.calc.moves(t, XI)).and_then(|t| self.calc.put(&t, "#half", &pow(Term::Sym(XI.into()), Term::int(2))).ok());
            if let Some(Ok(t)) = plain.map(|t| self.calc.over(&positive(&t), XI, lo.clone(), None)) {
                return Ok(Side::Exact(t));
            }
        }
        let name = ["k", "s", "q", "m"].into_iter().find(|n| !self.sheet.params.contains_key(*n) && !taken(self.sheet, n)).unwrap_or("{freq}");
        let f = self.calc.put(&f, XI, &Term::Sym(crate::views::unwritten(name)))?;
        let text = self.calc.engine(&f).ok_or("値を式で書けません")?;
        Ok(Side::Text(format!("@int({name},{},∞)({text})", if even { "0" } else { "-∞" })))
    }

    /// $\int_{-\infty}^\infty\frac{e^{i\kappa v}}{v^2+a^2}\,dv=\frac\pi ae^{-a|\kappa|}$（$\kappa$ は実数の式）
    fn cauchy(&self, u: &Term) -> Option<Term> {
        let v = self.vars[0].as_str();
        let factors = if let Term::Mul(f) = u { f.clone() } else { vec![u.clone()] };
        let (mut c, mut a2, mut phase) = (Vec::new(), None, Term::zero());
        for f in factors {
            match &f {
                f if !self.calc.moves(f, v) => c.push(f.clone()),
                Term::Pow(b, e) if matches!(**b, Term::Atom(Atom::E)) => phase = add(vec![phase, (**e).clone()]),
                Term::Pow(b, e) if e.as_rat().is_some_and(|q| Term::Num(q.clone()) == Term::int(-1)) && a2.is_none() => {
                    // m(v²+a²)
                    let zero = self.calc.put(b, v, &Term::zero()).ok()?;
                    let m = mul(vec![Term::rat(1, 2), self.calc.diff_n(b, v, 2).ok()?]);
                    let back = add(vec![mul(vec![m.clone(), pow(Term::Sym(v.into()), Term::int(2))]), zero.clone()]);
                    (self.calc.zero(&sub(back, (**b).clone())) && m.is_number()).then_some(())?;
                    c.push(pow(m.clone(), Term::int(-1)));
                    a2 = Some(self.calc.simple(&div(zero, m)));
                }
                _ => return None,
            }
        }
        let a2 = a2.filter(crate::exact::term::is_positive_number)?;
        let k = self.calc.simple(&self.calc.diff(&phase, v).ok()?);
        let still = self.calc.put(&phase, v, &Term::zero()).ok()?;
        let kappa = self.calc.simple(&mul(vec![neg(Term::Atom(Atom::I)), k]));
        (!self.calc.moves(&kappa, v) && !crate::exact::term::has_i(&kappa) && still.is_zero()).then_some(())?;
        let a = pow(a2, Term::rat(1, 2));
        c.extend([Term::Atom(Atom::Pi), pow(a.clone(), Term::int(-1)), pow(Term::Atom(Atom::E), neg(mul(vec![a, crate::exact::term::call(Func::Abs, vec![kappa])])))]);
        Some(self.calc.simple(&mul(c)))
    }

    /// $\hat u(\xi)=\int e^{-ix\xi}u(x)\,dx$（$x^ne^{-ax^2+bx+c}$ と $e^{-a|x|}$ の和）
    fn transform(&self, u: &Term) -> R<Term> {
        const NO: &str = "この関数のフーリエ変換を式で書けないので、作用素の値を計算できません（cos・sin の和、多項式 × e^(−ax²+bx+c)、e^(−a|x|) なら計算できます）";
        let v = self.vars[0].as_str();
        let u = crate::exact::commands::expand(u);
        let items = if let Term::Add(v) = &u { v.clone() } else { vec![u.clone()] };
        let xi = Term::Sym(XI.into());
        let i = Term::Atom(Atom::I);
        let mut out = Vec::new();
        for t in items {
            let factors = if let Term::Mul(v) = &t { v.clone() } else { vec![t.clone()] };
            let (mut still, mut power, mut exponent) = (Vec::new(), 0usize, None);
            for f in factors {
                if !self.calc.moves(&f, v) {
                    still.push(f);
                    continue;
                }
                match &f {
                    Term::Sym(_) => power += 1,
                    Term::Pow(b, e) if **b == Term::Sym(v.into()) => {
                        let n: i64 = e.as_rat().and_then(crate::exact::num::as_int).and_then(|k| i64::try_from(k).ok()).filter(|k| (0..=8).contains(k)).ok_or(NO)?;
                        power += n as usize;
                    }
                    Term::Pow(b, e) if matches!(**b, Term::Atom(Atom::E)) => exponent = Some(add(exponent.into_iter().chain([(**e).clone()]).collect())),
                    Term::Fn(Func::Exp, e) => exponent = Some(add(exponent.into_iter().chain([e[0].clone()]).collect())),
                    _ => return Err(NO.into()),
                }
            }
            let q = exponent.ok_or(NO)?;
            let positive = |t: &Term| crate::exact::ball::eval(&crate::exact::vanish::at_sliders(t, self.sheet.params).unwrap_or_else(|| t.clone()), 80).is_ok_and(|v| v.is_real() && v.to_f64().0 > 0.0);
            let slope = self.calc.diff(&q, v);
            let gaussian = slope.and_then(|d| Ok((self.calc.put(&q, v, &Term::zero())?, self.calc.put(&d, v, &Term::zero())?, self.calc.simple(&self.calc.diff(&d, v)?))));
            let mut hat = match gaussian {
                Ok((c, b, d2)) if !self.calc.moves(&d2, v) && !d2.is_zero() => {
                    let a = self.calc.simple(&mul(vec![Term::rat(-1, 2), d2]));
                    if !positive(&a) {
                        return Err(NO.into());
                    }
                    let w = sub(b, mul(vec![i.clone(), xi.clone()]));
                    let e = add(vec![c, div(pow(w, Term::int(2)), mul(vec![Term::int(4), a.clone()]))]);
                    mul(vec![pow(Term::Atom(Atom::Pi), Term::rat(1, 2)), pow(a, Term::rat(-1, 2)), pow(Term::Atom(Atom::E), crate::exact::commands::expand(&e))])
                }
                _ => {
                    // −a|x|
                    let factors = if let Term::Mul(v) = &q { v.clone() } else { vec![q.clone()] };
                    let (abs, rest): (Vec<Term>, Vec<Term>) = factors.into_iter().partition(|f| matches!(f, Term::Fn(Func::Abs, a) if a[0] == Term::Sym(v.into())));
                    let a = neg(mul(rest));
                    if abs.len() != 1 || self.calc.moves(&a, v) || !positive(&a) || power > 0 {
                        return Err(NO.into());
                    }
                    div(mul(vec![Term::int(2), a.clone()]), add(vec![pow(a, Term::int(2)), pow(xi.clone(), Term::int(2))]))
                }
            };
            // x^n は (i d/dξ)^n
            for _ in 0..power {
                hat = mul(vec![i.clone(), self.calc.diff(&hat, XI)?]);
            }
            out.push(mul(still.into_iter().chain([hat]).collect()));
        }
        Ok(self.calc.simple(&add(out)))
    }
}

/// `(ξ²)^s` を `ξ^(2s)` に（ξ ≥ 0 の積分の中で使う）
fn positive(t: &Term) -> Term {
    match t {
        Term::Pow(b, e) => {
            let (b, e) = (positive(b), positive(e));
            if let Term::Pow(c, k) = &b {
                if matches!(&**c, Term::Sym(x) if x == XI) {
                    return pow((**c).clone(), mul(vec![(**k).clone(), e]));
                }
            }
            pow(b, e)
        }
        Term::Add(v) => add(v.iter().map(positive).collect()),
        Term::Mul(v) => mul(v.iter().map(positive).collect()),
        Term::Fn(f, v) => Term::Fn(*f, v.iter().map(positive).collect()),
        _ => t.clone(),
    }
}

/// $D\mapsto i\xi$・$\Delta\mapsto-\xi^2$
fn symbol_of(name: &str) -> Term {
    let xi = Term::Sym(XI.into());
    if name == "D" { mul(vec![Term::Atom(Atom::I), xi]) } else { neg(pow(xi, Term::int(2))) }
}

/// 字句 a..b の、いちばん外の + − で切った項
fn terms(s: &Scan, a: usize, b: usize) -> Vec<(bool, usize, usize)> {
    super::covariant::terms(s, a, b)
}
