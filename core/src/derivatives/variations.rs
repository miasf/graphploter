//! 変分法の等式を、$y,y',y'',\dots$ を別々の文字と見て計算する（$F(x,y,y')$ の式を決めていなくてもよい）。
//!
//! | 書き方 | 読み |
//! |---|---|
//! | $\frac{\partial F}{\partial y'}$・$F_{y'}$・$\frac{\partial F}{\partial y}$ | $y'$・$y$ の文字での偏微分 |
//! | $\frac d{dx}(\cdots)$ | $\partial_x+y'\partial_y+y''\partial_{y'}+\cdots$ |
//! | $\frac{\delta J}{\delta y}$・$\frac\delta{\delta y}(J-\lambda I)$ | $\sum_k(-\frac d{dx})^k\frac{\partial F}{\partial y^{(k)}}$ |
//! | $\delta J$・$\delta J[y;\eta]$・$\left.\frac d{d\varepsilon}J[y+\varepsilon\eta]\right\rvert_{\varepsilon=0}$ | $\int\sum_k\frac{\partial F}{\partial y^{(k)}}\eta^{(k)}\,dx$。$\delta y$ は $\eta$ と同じ |
//! | $\frac{\delta J}{\delta y}=0\Leftrightarrow y''=0$ | 最高階の導関数について解いた式が同じか |
//! | $J[x^2]$ | $y=x^2$ を入れた定積分 |
//!
//! 積分どうしは、差の中身を部分積分で $\eta$ の倍数 $E\eta$ と端の項に分けて比べる。$E\ne0$ か、端の項が（$\eta(a)=\eta(b)=0$ の行が無くて）残れば偽。
//! 式も $F$ も決まっていて、今までの道（[`super::functional`]）で答えられる行は、そちらに任せる（[`wanted`]）

use std::cell::RefCell;

use super::{answer, Answer};
use crate::exact::assume::Assumptions;
use crate::exact::term::{add, mul, neg, pow, sub, Term};
use crate::exact::vanish::{self, Zero};
use crate::exact::{diff as plain, latex, solve};
use crate::parser::{BinOp, Expr};
use crate::textbook::{Read, Sheet};
use crate::views::set_of_sets::{matching, outside, split};

/// $y^{(k)}$・$\eta^{(k)}$ の文字
const JET: &str = "vj";
const SIDE: &str = "vh";
/// 導関数の階数の上限（$y$ と $\eta$ の文字をいくつまで見るか）
const TOP: usize = 9;

fn tight(t: &str) -> String {
    t.chars().filter(|c| !c.is_whitespace()).collect()
}

/// 積分 1 つ
#[derive(Clone)]
struct Part {
    lo: String,
    hi: String,
    body: Term,
}

/// 値: ふつうの式と、積分の和
#[derive(Clone)]
struct Value {
    plain: Term,
    parts: Vec<Part>,
}

/// 決めていない関数（$F(x,y,y')$・$V(q)$・$f(x)$）と、引数の文字
struct Formal {
    name: String,
    at: Vec<String>,
}

/// 汎関数 $J[y]=\int_a^bF\,dx$
struct Functional {
    name: String,
    lo: String,
    hi: String,
    body: String,
}

struct Stage<'a> {
    sheet: &'a Sheet<'a>,
    /// 動く文字 $x$ と、関数 $y$
    by: String,
    of: String,
    functionals: Vec<Functional>,
    /// 決めた被積分関数 $F=\dots$（名前・右辺。決めていなければ None）
    bodies: Vec<(String, Option<String>)>,
    formals: RefCell<Vec<Formal>>,
    /// 途中の値
    held: RefCell<Vec<Value>>,
    /// 向きの関数の名前（$\eta$）
    along: Option<String>,
    /// $\delta y$ を使ったか
    varied: std::cell::Cell<bool>,
}

fn zero() -> Term {
    Term::zero()
}

fn is_letter(n: &str) -> bool {
    n.len() == 1 && n.starts_with(|c: char| c.is_ascii_alphabetic())
}

/// `J[y]=@int(x,a,b)(…)` の行
fn functional(l: &str) -> Option<(Functional, String, String)> {
    let (h, r) = l.split_once('=')?;
    let h = tight(h);
    let (name, rest) = (h.get(..1)?, h.get(1..)?);
    // 引数を書かない S=∫L(q,q',t)dt は、プライムの付いた引数の関数
    let hidden = if rest.is_empty() {
        let t = tight(r);
        let (k, _) = t.match_indices("',").chain(t.match_indices("')")).next()?;
        let c = t[..k].chars().next_back()?.to_string();
        t[..k - c.len()].ends_with(',').then_some(c)
    } else {
        None
    };
    let of = match &hidden {
        Some(c) => c.as_str(),
        None => rest.strip_prefix(['[', '('])?.strip_suffix([']', ')'])?,
    };
    if !is_letter(name) || !is_letter(of) {
        return None;
    }
    let r = r.trim().strip_prefix("@int(")?;
    let end = matching(&format!("({r}"))? - 1;
    let args = split(&r[..end], |c| c == ',');
    let [by, lo, hi] = args[..] else { return None };
    let body = r[end + 1..].trim();
    (is_letter(by.trim()) && body.starts_with('(') && matching(body) == Some(body.len() - 1) && crate::generic::uses(body, of)).then(|| (Functional { name: name.into(), lo: tight(lo), hi: tight(hi), body: body.into() }, by.trim().into(), of.into()))
}

/// 被積分関数の行 `F=…`・`F(y,y')=…`・`F=F(y,y')`。右辺に $y'$ のあるものだけ
fn integrand(l: &str) -> Option<(String, Option<String>, Vec<String>, String)> {
    let (h, r) = l.split_once('=')?;
    let (h, r) = (tight(h), r.trim());
    if r.contains(['=', '<', '>', '∈', '⇔', '⇒', '@']) {
        return None;
    }
    let name = h.get(..1).filter(|n| n.starts_with(|c: char| c.is_ascii_uppercase()))?.to_string();
    let args = |t: &str| -> Option<Vec<String>> { Some(t.strip_prefix('(')?.strip_suffix(')')?.split(',').map(String::from).collect()) };
    let rest = &h[1..];
    let primed = |v: &[String]| v.iter().find(|a| a.ends_with('\'')).map(|a| a.trim_end_matches('\'').to_string()).filter(|n| is_letter(n));
    // F=F(y,y')
    if let Some(a) = tight(r).strip_prefix(&name).and_then(args) {
        let of = primed(&a)?;
        return rest.is_empty().then_some((name, None, a, of));
    }
    if !rest.is_empty() {
        let a = args(rest)?;
        let of = primed(&a)?;
        return Some((name, Some(r.into()), a, of));
    }
    // 右辺の中の、プライムの付いた文字
    let s = crate::generic::Scan::new(r)?;
    let mut of: Vec<String> = (0..s.len_tokens()).filter(|k| s.tok(k + 1) == Some(&crate::parser::Tok::Prime)).filter_map(|k| if let Some(crate::parser::Tok::Var(n)) = s.tok(k) { Some(n.clone()) } else { None }).collect();
    of.sort();
    of.dedup();
    let [of] = of.as_slice() else { return None };
    // V'(q) は、関数の微分
    (is_letter(of) && !tight(r).contains(&format!("{of}'("))).then(|| (name, Some(r.into()), Vec::new(), of.clone()))
}

impl<'a> Stage<'a> {
    fn new(sheet: &'a Sheet<'a>, own: &str) -> Option<Stage<'a>> {
        let mut out = Stage { sheet, by: String::new(), of: String::new(), functionals: Vec::new(), bodies: Vec::new(), formals: RefCell::default(), held: RefCell::default(), along: None, varied: Default::default() };
        for l in sheet.lines.iter().filter(|l| l.trim() != own) {
            if let Some((f, by, of)) = functional(l) {
                if out.by.is_empty() {
                    (out.by, out.of) = (by, of);
                } else if out.by != by || out.of != of {
                    return None;
                }
                out.functionals.push(f);
            } else if let Some((name, body, args, of)) = integrand(l) {
                if out.of.is_empty() {
                    out.of = of;
                } else if out.of != of {
                    return None;
                }
                if body.is_none() {
                    out.formals.borrow_mut().push(Formal { name: name.clone(), at: args });
                }
                if !out.bodies.iter().any(|b| b.0 == name) {
                    out.bodies.push((name, body));
                }
            }
        }
        // 行だけで書いた F(y,y')
        if out.of.is_empty() {
            let t = tight(own);
            let k = t.find("F(").or_else(|| t.find("L("))?;
            let end = matching(&t[k + 1..])?;
            let args: Vec<String> = t[k + 2..k + 1 + end].split(',').map(String::from).collect();
            let of = args.iter().find(|a| a.ends_with('\''))?.trim_end_matches('\'').to_string();
            if !is_letter(&of) {
                return None;
            }
            out.of = of;
            out.bodies.push((t[k..=k].to_string(), None));
            out.formals.borrow_mut().push(Formal { name: t[k..=k].into(), at: args });
        }
        // 被積分関数の中だけに出てくる F(x,y,y')
        let mut more = Vec::new();
        for f in &out.functionals {
            let t = tight(&f.body);
            for (k, c) in t.char_indices().filter(|(_, c)| c.is_ascii_uppercase()) {
                let known = out.bodies.iter().any(|b| b.0 == c.to_string()) || more.iter().any(|(n, _): &(String, Vec<String>)| *n == c.to_string());
                if known || t[..k].ends_with(|c: char| c.is_alphanumeric() || c == '_' || c == '{') || !t[k + 1..].starts_with('(') {
                    continue;
                }
                let Some(end) = matching(&t[k + 1..]) else { continue };
                let args: Vec<String> = t[k + 2..k + 1 + end].split(',').map(String::from).collect();
                if args.len() > 1 && args.iter().all(|a| *a == out.by || a.trim_end_matches('\'') == out.of) {
                    more.push((c.to_string(), args));
                }
            }
        }
        for (n, at) in more {
            out.formals.borrow_mut().push(Formal { name: n.clone(), at });
            out.bodies.push((n, None));
        }
        if out.by.is_empty() {
            let t = tight(own);
            out.by = ["x", "t", "s", "theta"].into_iter().find(|v| *v != out.of && t.contains(&format!("@diff({v})"))).unwrap_or(if out.of == "x" || out.of == "q" { "t" } else { "x" }).into();
        }
        // 引数の文字を、置いた文字に
        for f in out.formals.borrow_mut().iter_mut() {
            f.at = f.at.iter().map(|a| out.slot(a)).collect::<Option<_>>()?;
        }
        out.along = ["{eta}", "{phi}", "{xi}", "h", "v"].into_iter().find(|n| {
            let t = tight(own);
            [format!("{}]", n), format!("{n})")].iter().any(|w| t.contains(w.as_str())) && (t.contains(&format!("{{varepsilon}}{n}")) || t.contains(&format!("{{epsilon}}{n}")) || t.contains(&format!("t{n}]")) || t.contains(&format!(";{n}")) || t.contains(&format!("]({n})")))
        }).map(String::from);
        Some(out)
    }

    /// `x`・`y`・`y'` の文字
    fn slot(&self, a: &str) -> Option<String> {
        if a == self.by {
            return Some(self.by.clone());
        }
        (a.trim_end_matches('\'') == self.of).then(|| format!("{JET}{}", a.len() - a.trim_end_matches('\'').len()))
    }

    fn keep(&self, v: Value) -> String {
        let mut h = self.held.borrow_mut();
        h.push(v);
        format!("({{vp{}}})", h.len() - 1)
    }

    /// 決めていない関数の、引数ごとに `order` 階の偏微分の文字
    fn formal(k: usize, order: &[usize]) -> String {
        format!("vz{k}{}", order.iter().map(|o| format!("a{o}")).collect::<String>())
    }

    /// 文字 `v` での偏微分
    fn partial(&self, t: &Term, v: &str) -> Option<Term> {
        let mut out = vec![plain::diff(t, v).ok()?];
        let mut syms = Vec::new();
        solve::collect_syms(t, &mut syms);
        for s in syms.iter().filter(|s| s.starts_with("vz")) {
            let mut parts = s[2..].split('a');
            let k: usize = parts.next()?.parse().ok()?;
            let order: Vec<usize> = parts.map(|p| p.parse().ok()).collect::<Option<_>>()?;
            let at = self.formals.borrow().get(k)?.at.clone();
            for j in (0..at.len()).filter(|j| at[*j] == v) {
                let mut order = order.clone();
                order[j] += 1;
                out.push(mul(vec![plain::diff(t, s).ok()?, Term::Sym(Stage::formal(k, &order))]));
            }
        }
        Some(add(out))
    }

    /// $\frac d{dx}$
    fn total(&self, t: &Term) -> Option<Term> {
        let mut out = vec![self.partial(t, &self.by)?];
        for head in [JET, SIDE] {
            for k in 0..TOP {
                let d = self.partial(t, &format!("{head}{k}"))?;
                if !d.is_zero() {
                    out.push(mul(vec![d, Term::Sym(format!("{head}{}", k + 1))]));
                }
            }
        }
        Some(add(out))
    }

    /// オイラー–ラグランジュの式 $\sum_k(-D)^k\partial F/\partial y^{(k)}$
    fn euler(&self, body: &Term, head: &str) -> Option<Term> {
        let mut out = Vec::new();
        for k in 0..4 {
            let mut d = self.partial(body, &format!("{head}{k}"))?;
            if d.is_zero() {
                continue;
            }
            for _ in 0..k {
                d = neg(self.total(&d)?);
            }
            out.push(d);
        }
        Some(add(out))
    }

    /// 第 1 変分の中身 $\sum_k\partial F/\partial y^{(k)}\,\eta^{(k)}$
    fn first(&self, body: &Term) -> Option<Term> {
        let all = (0..4).map(|k| Some(mul(vec![self.partial(body, &format!("{JET}{k}"))?, Term::Sym(format!("{SIDE}{k}"))]))).collect::<Option<Vec<_>>>()?;
        Some(add(all))
    }

    fn body(&self, name: &str) -> Option<Term> {
        if let Some((_, body)) = self.bodies.iter().find(|b| b.0 == name) {
            return match body {
                Some(b) => self.term(b),
                None => {
                    let k = self.formals.borrow().iter().position(|f| f.name == name)?;
                    let n = self.formals.borrow()[k].at.len();
                    Some(Term::Sym(Stage::formal(k, &vec![0; n])))
                }
            };
        }
        None
    }

    /// 汎関数の積分
    fn integral(&self, name: &str) -> Option<Part> {
        let f = self.functionals.iter().find(|f| f.name == name)?;
        Some(Part { lo: f.lo.clone(), hi: f.hi.clone(), body: self.term(&f.body)? })
    }

    fn term(&self, t: &str) -> Option<Term> {
        let v = self.value(t)?;
        v.parts.is_empty().then_some(v.plain)
    }

    fn value(&self, t: &str) -> Option<Value> {
        let text = self.opened(t)?;
        let functions = self.unknown(&tight(t));
        self.eval(&crate::parser::parse_with(&text, &functions).ok()?)
    }

    /// 変分の書き方を、置いた文字に
    fn opened(&self, t: &str) -> Option<String> {
        let mut out = String::new();
        let mut rest = t;
        let of = self.of.as_str();
        let plain = |t: Term| Value { plain: t, parts: Vec::new() };
        'next: while let Some(c) = rest.chars().next() {
            let glued = out.ends_with(|c: char| c.is_ascii_alphanumeric() || c == '_' || c == '{' || c == '@');
            // ((∂F)/(∂y'))
            if rest.starts_with("((∂") {
                let end = matching(rest)?;
                let inner = tight(&rest[1..end]);
                let (a, b) = inner.split_once(")/(∂")?;
                let (a, b) = (a.strip_prefix("(∂")?, b.strip_suffix(')')?);
                // ((∂)/(∂y'))F は読まない
                let slot = self.slot(b)?;
                let d = self.partial(&self.body(a)?, &slot)?;
                out += &self.keep(plain(d));
                rest = &rest[end + 1..];
                // 引数を書いた ∂F/∂y'(x,y,y')
                continue;
            }
            // ((δJ)/(δy))・((δ)/(δy))(J−λI)
            if rest.starts_with("(({delta}") {
                let end = matching(rest)?;
                let inner = tight(&rest[1..end]);
                let (a, b) = inner.split_once(")/({delta}")?;
                let (a, b) = (a.strip_prefix("({delta}")?, b.strip_suffix(')')?);
                let arg = |t: &str| [of.to_string(), format!("{of}({})", self.by)].contains(&t.to_string());
                arg(b).then_some(())?;
                rest = &rest[end + 1..];
                let body = if a.is_empty() {
                    let now = rest.trim_start();
                    let (inner, left) = if now.starts_with('(') {
                        let e = matching(now)?;
                        (&now[1..e], &now[e + 1..])
                    } else {
                        (now.get(..1)?, now.get(1..)?)
                    };
                    rest = left;
                    // 汎関数の 1 次結合は、中身の 1 次結合
                    let v = self.value(inner)?;
                    let first = v.parts.first()?;
                    if !v.plain.is_zero() || v.parts.iter().any(|p| (&p.lo, &p.hi) != (&first.lo, &first.hi)) {
                        return None;
                    }
                    add(v.parts.iter().map(|p| p.body.clone()).collect())
                } else {
                    let name = a.trim_end_matches(&format!("({of})")).trim_end_matches(&format!("[{of}]"));
                    self.integral(name)?.body
                };
                out += &self.keep(plain(self.euler(&body, JET)?));
                continue;
            }
            // 第 1 変分 @at(@diff(ε)J[y+εη],ε,0)
            if rest.starts_with("@at(@diff(") {
                let end = matching(&rest[3..])? + 3;
                let inner = tight(&rest[4..end]);
                let (e, left) = inner.strip_prefix("@diff(")?.split_once(')')?;
                let side = self.along.as_deref()?;
                let call = left.strip_suffix(&format!(",{e},0"))?;
                let (name, arg) = (call.get(..1)?, call.get(1..)?);
                let arg = arg.strip_prefix(['[', '('])?.strip_suffix([']', ')'])?;
                (arg == format!("{of}+{e}{side}")).then_some(())?;
                let p = self.integral(name)?;
                out += &self.keep(Value { plain: zero(), parts: vec![Part { body: self.first(&p.body)?, ..p }] });
                rest = &rest[end + 1..];
                continue;
            }
            if let Some(r) = rest.strip_prefix("{delta}") {
                let now = r.trim_start();
                // δy'・δy
                if let Some(r) = now.strip_prefix(of) {
                    let k = r.len() - r.trim_start_matches('\'').len();
                    self.varied.set(true);
                    out += &format!("({{{SIDE}{k}}})");
                    rest = &r[k..];
                    continue;
                }
                let name = now.get(..1)?;
                let p = self.integral(name)?;
                let mut left = &now[1..];
                // δJ[y;η]・δJ[y](η)・δJ[y]
                let arguments: Vec<String> = {
                    let mut all = Vec::new();
                    while left.trim_start().starts_with(['[', '(']) {
                        let now = left.trim_start();
                        let e = matching(now)?;
                        all.extend(tight(&now[1..e]).split([';', ',']).map(String::from));
                        left = &now[e + 1..];
                    }
                    all
                };
                let good = match arguments.iter().map(String::as_str).collect::<Vec<_>>()[..] {
                    [] => true,
                    [a] => a == of,
                    [a, h] => a == of && (Some(h) == self.along.as_deref() || h == format!("{{delta}}{of}")),
                    _ => false,
                };
                good.then_some(())?;
                if arguments.len() < 2 {
                    self.varied.set(true);
                }
                out += &self.keep(Value { plain: zero(), parts: vec![Part { body: self.first(&p.body)?, ..p }] });
                rest = left;
                continue;
            }
            // η'・η
            if let Some(side) = self.along.as_deref().filter(|_| !glued) {
                if let Some(r) = rest.strip_prefix(side).filter(|r| side.starts_with('{') || !r.starts_with(|c: char| c.is_ascii_alphanumeric())) {
                    let now = r.trim_start();
                    let k = now.len() - now.trim_start_matches('\'').len();
                    let mut left = if k > 0 { &now[k..] } else { r };
                    if let Some(l) = left.trim_start().strip_prefix(&format!("({})", self.by)) {
                        left = l;
                    }
                    out += &format!("({{{SIDE}{k}}})");
                    rest = left;
                    continue;
                }
            }
            if !glued && c.is_ascii_uppercase() {
                let name = c.to_string();
                let after = &rest[1..];
                if self.bodies.iter().any(|b| b.0 == name) {
                    // F_(y')・F_(y)
                    let mut d = self.body(&name)?;
                    let mut left = after;
                    if let Some(r) = after.strip_prefix("_(") {
                        let e = matching(&after[1..])?;
                        let _ = r;
                        let t = tight(&after[2..1 + e]);
                        // F_{yy'}・F_{y'y'}
                        let mut s = t.as_str();
                        while !s.is_empty() {
                            let v = s.chars().next()?.to_string();
                            let k = s[v.len()..].len() - s[v.len()..].trim_start_matches('\'').len();
                            d = self.partial(&d, &self.slot(&s[..v.len() + k])?)?;
                            s = &s[v.len() + k..];
                        }
                        left = &after[2 + e..];
                    }
                    if left.trim_start().starts_with('(') {
                        let now = left.trim_start();
                        let e = matching(now)?;
                        let args: Vec<String> = tight(&now[1..e]).split(',').map(String::from).collect();
                        // 引数の並び F(x,y,y')。ほかは積
                        if args.len() > 1 && args.iter().all(|a| self.slot(a).is_some()) {
                            left = &now[e + 1..];
                        }
                    }
                    out += &self.keep(plain(d));
                    rest = left;
                    continue;
                }
                if self.functionals.iter().any(|f| f.name == name) {
                    let now = after.trim_start();
                    let mut left = after;
                    if now.starts_with(['[', '(']) {
                        let e = matching(now)?;
                        (tight(&now[1..e]) == of).then_some(())?;
                        left = &now[e + 1..];
                    }
                    let p = self.integral(&name)?;
                    out += &self.keep(Value { plain: zero(), parts: vec![p] });
                    rest = left;
                    continue;
                }
            }
            // y^((4))
            if !glued && rest.starts_with(of) {
                if let Some(r) = rest[of.len()..].trim_start().strip_prefix("^((") {
                    if let Some((k, left)) = r.split_once("))") {
                        if let Ok(k) = k.trim().parse::<usize>() {
                            out += &format!("({{{JET}{k}}})");
                            rest = left;
                            continue 'next;
                        }
                    }
                }
            }
            out.push(c);
            rest = &rest[c.len_utf8()..];
        }
        // 全微分と偏微分の印は同じ（F の偏微分は、上で文字にした）
        self.jets(&out.replace("@diff( ", "@diff("))
    }

    /// $y'$・$y(x)$ を置いた文字に（後ろに括弧があっても、$y'(\cdots)$ は積）
    fn jets(&self, t: &str) -> Option<String> {
        let s = crate::generic::Scan::new(t)?;
        let (mut out, mut from) = (String::new(), 0);
        for k in 0..s.len_tokens() {
            if !matches!(s.tok(k), Some(crate::parser::Tok::Var(n)) if *n == self.of) || s.start(k) < from {
                continue;
            }
            // d/dy の y は、そのまま
            if k >= 2 && matches!(s.tok(k - 2), Some(crate::parser::Tok::Op(o)) if o == "diff") {
                continue;
            }
            let next = s.after_primes(k);
            let mut to = next - 1;
            if s.tok(next) == Some(&crate::parser::Tok::LParen) && s.close(next) == Some(next + 2) && matches!(s.tok(next + 1), Some(crate::parser::Tok::Var(v)) if *v == self.by) {
                to = next + 2;
            }
            out += &format!("{}({{{JET}{}}})", s.chars(from, s.start(k)), next - k - 1);
            from = s.end(to);
        }
        Some(out + &s.chars(from, s.len()))
    }

    /// 決めていない関数の名前: $V(q)$・$V'(q)$・$f(x)$
    fn unknown(&self, t: &str) -> Vec<String> {
        let mut out = Vec::new();
        for c in [&self.of, &self.by] {
            for (k, _) in t.match_indices(&format!("({c})")) {
                let head = t[..k].trim_end_matches('\'');
                if let Some(n) = head.chars().next_back().filter(char::is_ascii_alphabetic).map(String::from) {
                    let before = head[..head.len() - 1].chars().next_back();
                    if n != self.of && !before.is_some_and(|c| c.is_ascii_alphabetic() || c == '{' || c == '_' || c == '@') && !out.contains(&n) {
                        out.push(n);
                    }
                }
            }
        }
        out
    }

    fn eval(&self, e: &Expr) -> Option<Value> {
        let plain = |t: Term| Value { plain: t, parts: Vec::new() };
        let special = |e: &Expr| {
            let hit = std::cell::Cell::new(false);
            e.rewrite(&|e| {
                let own = match e {
                    Expr::Binder { op, .. } => op == "int",
                    Expr::Var(n) => n.strip_prefix("vp").and_then(|k| k.parse::<usize>().ok()).is_some_and(|k| !self.held.borrow()[k].parts.is_empty()),
                    _ => false,
                };
                if own {
                    hit.set(true);
                }
                None
            });
            hit.get()
        };
        if !special(e) {
            return Some(plain(self.leafed(e)?));
        }
        let scaled = |v: Value, by: &Term| -> Option<Value> {
            // 積分の外から入れてよいのは、動かない数だけ
            let mut syms = Vec::new();
            solve::collect_syms(by, &mut syms);
            let fixed = syms.iter().all(|s| *s != self.by && !s.starts_with(JET) && !s.starts_with(SIDE) && !s.starts_with("vz"));
            fixed.then(|| Value { plain: mul(vec![by.clone(), v.plain]), parts: v.parts.into_iter().map(|p| Part { body: mul(vec![by.clone(), p.body.clone()]), ..p }).collect() })
        };
        match e {
            Expr::Var(n) => self.held.borrow().get(n.strip_prefix("vp")?.parse::<usize>().ok()?).cloned(),
            Expr::Neg(a) => scaled(self.eval(a)?, &Term::int(-1)),
            Expr::Bin(op @ (BinOp::Add | BinOp::Sub), a, b) => {
                let (mut a, b) = (self.eval(a)?, self.eval(b)?);
                let b = if *op == BinOp::Sub { scaled(b, &Term::int(-1))? } else { b };
                a.plain = add(vec![a.plain, b.plain]);
                a.parts.extend(b.parts);
                Some(a)
            }
            Expr::Bin(BinOp::Mul, a, b) => {
                let (c, v) = if special(a) { (b, a) } else { (a, b) };
                (!special(c)).then_some(())?;
                scaled(self.eval(v)?, &self.leafed(c)?)
            }
            Expr::Bin(BinOp::Div, a, b) => {
                (!special(b)).then_some(())?;
                scaled(self.eval(a)?, &pow(self.leafed(b)?, Term::int(-1)))
            }
            Expr::Binder { op, var, args, body } if op == "int" && *var == self.by && args.len() == 2 => {
                let b = self.eval(body)?;
                b.parts.is_empty().then_some(())?;
                let end = |e: &Expr| crate::exact::vanish::expr_with(e, &Default::default(), &[String::from("a"), String::from("b"), String::from("T")]).ok().map(|t| latex::to_engine(&t.0));
                // 端は、汎関数の端と同じ書き方に
                let place = |e: &Expr| -> Option<String> {
                    let t = end(e)?;
                    let same = |s: &String| crate::parser::parse(s).ok().and_then(|e| end(&e)) == Some(t.clone());
                    self.functionals.iter().flat_map(|f| [&f.lo, &f.hi]).find(|s| same(s)).cloned().or(Some(t.clone()))
                };
                Some(Value { plain: zero(), parts: vec![Part { lo: place(&args[0])?, hi: place(&args[1])?, body: b.plain }] })
            }
            _ => None,
        }
    }

    /// 積分の無い式
    fn leafed(&self, e: &Expr) -> Option<Term> {
        let failed = std::cell::Cell::new(false);
        let held: RefCell<Vec<(String, Term)>> = RefCell::default();
        let put = |t: Term| {
            let n = format!("vq{}", held.borrow().len());
            held.borrow_mut().push((n.clone(), t));
            Some(Expr::Var(n))
        };
        let miss = || {
            failed.set(true);
            Some(Expr::Num(0.0))
        };
        let low = e.rewrite(&|e| match e {
            Expr::Var(n) if *n == self.of => Some(Expr::Var(format!("{JET}0"))),
            Expr::Prime { name, order } if *name == self.of => Some(Expr::Var(format!("{JET}{order}"))),
            // 前の文字に続けて書いた η（uv の v）
            Expr::Var(n) if self.along.as_deref().is_some_and(|h| h.trim_matches(['{', '}']) == n) => Some(Expr::Var(format!("{SIDE}0"))),
            Expr::Prime { name, order } if self.along.as_deref().is_some_and(|h| h.trim_matches(['{', '}']) == name) => Some(Expr::Var(format!("{SIDE}{order}"))),
            // 前の文字に続けて書いた汎関数・被積分関数は、ここでは開いていない
            Expr::Var(n) if self.functionals.iter().any(|f| f.name == *n) || self.bodies.iter().any(|b| b.0 == *n) => miss(),
            Expr::Apply { name, primes, args } if *name == self.of => match args.as_slice() {
                [Expr::Var(v)] if *v == self.by => Some(Expr::Var(format!("{JET}{primes}"))),
                _ => miss(),
            },
            Expr::Var(n) => {
                let k = n.strip_prefix("vp").and_then(|k| k.parse::<usize>().ok())?;
                let v = self.held.borrow().get(k).cloned();
                match v {
                    Some(v) if v.parts.is_empty() => put(v.plain),
                    _ => miss(),
                }
            }
            // 決めていない関数 V(q)・f(x)
            Expr::Apply { name, primes, args } => {
                if let Some((v, right)) = super::function(self.sheet, name) {
                    let ([v], [a], 0) = (v.as_slice(), args.as_slice(), *primes) else { return miss() };
                    let Ok(body) = crate::parser::parse(&right) else { return miss() };
                    super::use_name(name);
                    return match self.leafed(&crate::bound::put(&body, v, a)) {
                        Some(t) => put(t),
                        None => miss(),
                    };
                }
                let at = match args.as_slice() {
                    [Expr::Var(v)] if *v == self.by => self.by.clone(),
                    [Expr::Var(v)] if *v == self.of || *v == format!("{JET}0") => format!("{JET}0"),
                    _ => return miss(),
                };
                let k = self.formals.borrow().iter().position(|f| f.name == *name && f.at == [at.clone()]);
                let k = k.unwrap_or_else(|| {
                    self.formals.borrow_mut().push(Formal { name: name.clone(), at: vec![at] });
                    self.formals.borrow().len() - 1
                });
                put(Term::Sym(Stage::formal(k, &[usize::from(*primes)])))
            }
            // V'・V（引数を省いたもの）
            Expr::Prime { name, order } => {
                let k = self.formals.borrow().iter().position(|f| f.name == *name && f.at.len() == 1);
                match k {
                    Some(k) => put(Term::Sym(Stage::formal(k, &[usize::from(*order)]))),
                    None => miss(),
                }
            }
            Expr::Binder { op, var, args, body } if op == "diff" => {
                let order = match args.as_slice() {
                    [] => 1,
                    [Expr::Num(k)] if (1.0..=4.0).contains(k) => *k as usize,
                    _ => return miss(),
                };
                // ∂F/∂y（被積分関数の文字での偏微分）と、d/dx
                let inner = self.leafed(body);
                let Some(mut t) = inner else { return miss() };
                for _ in 0..order {
                    let d = if *var == self.by { self.total(&t) } else if *var == self.of { self.partial(&t, &format!("{JET}0")) } else { None };
                    let Some(d) = d else { return miss() };
                    t = d;
                }
                put(t)
            }
            Expr::Binder { .. } | Expr::Op { .. } | Expr::Index { .. } | Expr::Tuple(_) | Expr::List(..) | Expr::Matrix { .. } => miss(),
            _ => None,
        });
        if failed.get() {
            return None;
        }
        let mut names = Vec::new();
        low.collect_vars(&mut names);
        let mut t = vanish::expr_with(&low, self.sheet.params, &names).ok()?.0;
        for (n, v) in held.into_inner() {
            t = plain::subst(&t, &n, &v);
        }
        Some(t)
    }

    /// 式が恒等的に 0 か
    fn nil(&self, t: &Term) -> Option<bool> {
        if t.is_zero() {
            return Some(true);
        }
        match vanish::decide(t, &Assumptions::default(), &[], self.sheet.params) {
            Zero::Always(false) => Some(true),
            Zero::Never(..) => Some(false),
            _ => match vanish::decide(&crate::exact::commands::expand(t), &Assumptions::default(), &[], self.sheet.params) {
                Zero::Always(false) => Some(true),
                Zero::Never(..) => Some(false),
                _ => None,
            },
        }
    }

    /// 根号の入った 2 つの式が同じか: 2 乗が恒等的に同じで、正の数を入れた点で符号が合う
    fn squares(&self, a: &Term, b: &Term) -> Option<bool> {
        let two = |t: &Term| crate::exact::commands::expand(&pow(t.clone(), Term::int(2)));
        if !self.nil(&sub(two(a), two(b)))? {
            return Some(false);
        }
        let mut syms = Vec::new();
        [a, b].iter().for_each(|t| solve::collect_syms(t, &mut syms));
        let at = |t: &Term| -> Option<f64> {
            let v = syms.iter().enumerate().fold(t.clone(), |t, (k, n)| plain::subst(&t, n, &Term::rat(k as i64 + 3, 2)));
            crate::exact::ball::eval(&v, 80).ok().map(|b| b.to_f64().0)
        };
        let (x, y) = (at(a)?, at(b)?);
        (x.abs() > 1e-9).then_some((x - y).abs() < 1e-9 * x.abs().max(1.0))
    }

    /// 値が恒等的に 0 か。`fixed` は $\eta$ が両端で 0 のとき
    fn vanishes(&self, v: &Value, fixed: bool) -> Option<(bool, bool)> {
        let mut edge = false;
        let mut parts: Vec<Part> = Vec::new();
        for p in &v.parts {
            match parts.iter_mut().find(|q| (&q.lo, &q.hi) == (&p.lo, &p.hi)) {
                Some(q) => q.body = add(vec![q.body.clone(), p.body.clone()]),
                None => parts.push(p.clone()),
            }
        }
        for p in &parts {
            if self.nil(&p.body)? {
                continue;
            }
            // η の 1 次式だけを比べる
            let linear = (0..4).map(|k| self.partial(&p.body, &format!("{SIDE}{k}"))).collect::<Option<Vec<_>>>()?;
            let rest = sub(p.body.clone(), add(linear.iter().enumerate().map(|(k, c)| mul(vec![c.clone(), Term::Sym(format!("{SIDE}{k}"))])).collect()));
            if !self.nil(&rest)? {
                return Some((false, false));
            }
            if !self.nil(&self.euler(&p.body, SIDE)?)? {
                return Some((false, false));
            }
            // 端の項 c₁η + c₂η′ − c₂′η + …
            edge = true;
            let high = linear.iter().skip(2).map(|c| self.nil(c)).collect::<Option<Vec<_>>>()?;
            if !fixed || high.iter().any(|z| !z) {
                return Some((false, true));
            }
        }
        Some((self.nil(&v.plain)?, edge))
    }
}

/// 読む行か。今までの道で答えられる行は読まない
fn wanted(t: &str, s: &Stage) -> bool {
    let u = tight(t);
    let of = &s.of;
    let of_partial = u.contains(&format!("(∂{of}'")) || s.bodies.iter().any(|b| u.contains(&format!("{}_({of}", b.0)));
    let of_body = s.bodies.iter().any(|b| u.contains(&format!("@diff({of}){}", b.0)) || u.contains(&format!("@diff({}){}", s.by, b.0)));
    let given = s.sheet.lines.iter().any(|l| l.trim() != t && { let l = tight(l); l.starts_with(&format!("{of}=")) });
    let functional = s.functionals.iter().any(|f| {
        let delta = u.contains(&format!("{{delta}}{})/", f.name));
        let formal = s.term(&f.body).is_some() && !s.formals.borrow().is_empty();
        let at = u.contains("@at(@diff(") && s.along.is_some() && super::function(s.sheet, s.along.as_deref().unwrap_or_default().trim_matches(['{', '}'])).is_none();
        delta && (u.contains(['⇔', '⇒']) || given || formal) || u.contains("({delta})/(") || at || u.contains(&format!("{{delta}}{}=", f.name)) || u.contains(&format!("{{delta}}{}[{of};", f.name)) || u.contains('⇔') && u.contains("@diff(")
    });
    (of_partial || of_body) && !s.bodies.is_empty() || functional
}

/// 条件の行: $\eta(a)=\eta(b)=0$
fn fixed_ends(s: &Stage) -> bool {
    let Some(h) = s.along.as_deref() else { return false };
    let all: Vec<String> = s.sheet.lines.iter().map(|l| tight(l)).collect();
    s.functionals.iter().all(|f| {
        let (a, b) = (format!("{h}({})", f.lo), format!("{h}({})", f.hi));
        all.iter().any(|l| *l == format!("{a}={b}=0") || *l == format!("{b}={a}=0")) || [&a, &b].iter().all(|e| all.iter().any(|l| *l == format!("{e}=0")))
    })
}

/// $J[x^2]$ の $J$ を、定積分の文に
fn placed(t: &str, s: &Stage) -> Option<String> {
    let curve = s.curve(t);
    for f in &s.functionals {
        let (mut from, head) = (0, format!("{}[", f.name));
        while let Some(k) = t[from..].find(&head).map(|k| k + from) {
            from = k + 1;
            let open = k + head.len() - 1;
            let end = open + matching(&t[open..])?;
            let arg = &t[open + 1..end];
            if t[..k].ends_with(|c: char| c.is_alphanumeric() || c == '}') || tight(arg) == s.of && (curve.is_none() || t.contains("delta}") || t.contains("@diff(")) || arg.contains("varepsilon") || arg.contains("epsilon") || arg.contains([';', ',']) {
                continue;
            }
            if tight(arg) == s.of {
                let (u, _) = curve.as_ref()?;
                let text = latex::to_engine(&s.along_curve(&s.term(&f.body)?, u)?);
                super::use_name(&s.of);
                return Some(format!("{}(@int({},{},{})({text})){}", &t[..k], s.by, f.lo, f.hi, &t[end + 1..]));
            }
            // 引数は x の式
            let e = crate::parser::parse(arg).ok()?;
            let mut names = Vec::new();
            e.collect_vars(&mut names);
            if names.iter().any(|n| *n != s.by && !s.sheet.params.contains_key(n) && !(is_letter(n) && n.starts_with(|c: char| c.is_ascii_lowercase()))) || names.contains(&s.of) {
                continue;
            }
            let u = vanish::expr_with(&e, &Default::default(), &names).ok()?.0;
            let body = s.along_curve(&s.term(&f.body)?, &u)?;
            let text = latex::to_engine(&body);
            return Some(format!("{}(@int({},{},{})({text})){}", &t[..k], s.by, f.lo, f.hi, &t[end + 1..]));
        }
    }
    None
}

impl Stage<'_> {
    /// $y=u(x)$ を入れる
    fn along_curve(&self, t: &Term, u: &Term) -> Option<Term> {
        let mut out = t.clone();
        let mut d = u.clone();
        for k in 0..=TOP {
            out = plain::subst(&out, &format!("{JET}{k}"), &d);
            d = plain::diff(&d, &self.by).ok()?;
        }
        Some(out)
    }

    /// $y$ の導関数の入った等式の行（条件の微分方程式）があるか
    fn conditioned(&self, own: &str) -> bool {
        self.sheet.lines.iter().filter(|l| l.trim() != own).any(|l| {
            let u = tight(l);
            let moves = u.contains(&format!("{}'", self.of)) || u.contains(&format!("@diff({}){}", self.by, self.of));
            moves && u.contains('=') && functional(l).is_none() && integrand(l).is_none()
        })
    }

    /// 一覧の行 $y=u(x)$
    fn curve(&self, own: &str) -> Option<(Term, String)> {
        self.sheet.lines.iter().filter(|l| l.trim() != own).find_map(|l| {
            let (h, r) = l.split_once('=')?;
            let h = tight(h);
            (h == self.of || h == format!("{}({})", self.of, self.by)).then_some(())?;
            if r.contains(['=', '<', '>', '∈', ',']) {
                return None;
            }
            let e = crate::parser::parse(r).ok()?;
            let mut names = Vec::new();
            e.collect_vars(&mut names);
            (!names.contains(&self.of)).then_some(())?;
            Some((vanish::expr_with(&e, self.sheet.params, &names).ok()?.0, r.trim().to_string()))
        })
    }
}

/// 2 つの方程式 $E=0$・$P=0$ が、最高階の導関数について解いて同じか
/// 同じとき、最高階の係数が 0 にならないと分かるかも返す
fn equivalent(s: &Stage, e: &Term, p: &Term) -> Option<(bool, bool)> {
    let top = |t: &Term| (0..TOP).rev().find(|k| s.partial(t, &format!("{JET}{k}")).is_some_and(|d| s.nil(&d) != Some(true)));
    let (a, b) = (top(e), top(p));
    let (Some(j), Some(k)) = (a, b) else { return None };
    if j != k {
        return Some((false, true));
    }
    let v = format!("{JET}{k}");
    let (c, d) = (s.partial(e, &v)?, s.partial(p, &v)?);
    // 最高階の導関数の 1 次式だけ
    if !s.nil(&s.partial(&c, &v)?)? || !s.nil(&s.partial(&d, &v)?)? {
        return None;
    }
    let (e0, p0) = (plain::subst(e, &v, &zero()), plain::subst(p, &v, &zero()));
    if !s.nil(&sub(mul(vec![c.clone(), p0]), mul(vec![d.clone(), e0])))? {
        return Some((false, true));
    }
    // 係数の比が 0 にも ∞ にもならないか: 平方の和と、0 でない文字の累乗の積だけ
    let steady = |t: &Term| -> bool {
        fn go(t: &Term, k: usize) -> bool {
            let low = format!("{JET}{}", k - 1);
            match t {
                Term::Num(q) => !q.is_zero(),
                Term::Mul(v) => v.iter().all(|t| go(t, k)),
                Term::Pow(b, e) => e.as_rat().is_some() && go(b, k),
                Term::Sym(n) => *n != low || k == 1,
                Term::Atom(_) => true,
                Term::Add(v) => v.iter().any(|t| t.as_rat().is_some_and(|q| *q > crate::exact::num::Rat::ZERO)) && v.iter().all(|t| t.as_rat().is_some_and(|q| *q > crate::exact::num::Rat::ZERO) || matches!(t, Term::Pow(b, e) if matches!(**b, Term::Sym(_)) && e.as_rat() == Some(&crate::exact::num::Rat::from(2)))),
                _ => false,
            }
        }
        go(t, k.max(1))
    };
    let simple = |t: &Term| vanish::simple(t, &Assumptions::default());
    Some((true, steady(&simple(&c)) && steady(&simple(&d))))
}

pub(crate) fn read(line: &str, sheet: &Sheet, notes: &mut Vec<String>) -> Read {
    let t = line.trim();
    let u = t;
    let hint = u.contains("delta}") || u.contains('∂') || u.contains("@diff(") || u.contains("_(") || sheet.lines.iter().any(|l| l.trim() != t && l.contains("@int(") && l.contains('[')) && u.contains('[');
    if !hint || !t.contains('=') || t.contains(['∀', '∃', '⦃', '∈', '∧', '∨']) || functional(t).is_some() || integrand(t).is_some() {
        return Ok(None);
    }
    if let Some(found) = region(t, sheet, notes)? {
        return Ok(Some(found));
    }
    if let Some(a) = parametric(t, sheet, notes) {
        return Ok(Some(a));
    }
    Ok(crate::derivatives::with_definitions(&Sheet::new(sheet.params, &[], &[]), || told(t, sheet, notes)))
}

/// 範囲 $D$ を決めていない 2 重積分 $J[u]=\iint_D(u_x^2+u_y^2)\,dxdy$: $\delta J/\delta u$ は範囲に依らないので、円板を入れて今までの道で
fn region(t: &str, sheet: &Sheet, notes: &mut Vec<String>) -> Read {
    const PLACE: &str = "@intset((x,y),(x,y)∈";
    if !t.contains("({delta}") || !sheet.lines.iter().any(|l| l.contains(PLACE)) {
        return Ok(None);
    }
    let mut name = String::new();
    let lines: Vec<String> = sheet.lines.iter().filter(|l| l.trim() != t).map(|l| {
        let Some((h, r)) = l.split_once('=').filter(|(_, r)| r.trim_start().starts_with(PLACE)) else { return l.clone() };
        let d = r.trim_start()[PLACE.len()..].split(';').next().unwrap_or_default().trim().to_string();
        let open = matches!(d.as_str(), "D" | "{Omega}" | "R" | "G") && !sheet.lines.iter().any(|l| l.split_once('=').is_some_and(|(h, _)| h.trim() == d));
        if !open {
            return l.clone();
        }
        name = h.trim().chars().take(1).collect();
        format!("{}={}", h.trim().replace('[', "(").replace(']', ")"), r.trim_start().replacen(&format!("(x,y)∈{d}"), "x^(2)+y^(2)<=1", 1))
    }).collect();
    if name.is_empty() {
        return Ok(None);
    }
    let rows = [t.to_string()];
    let out = super::functional::read(t, &Sheet::new(sheet.params, &lines, &rows), notes)?;
    if out.is_some() {
        super::use_name(&name);
    }
    Ok(out)
}

fn told(t: &str, sheet: &Sheet, notes: &mut Vec<String>) -> Option<String> {
    let s = Stage::new(sheet, t)?;
    if let Some(text) = placed(t, &s) {
        notes.push(format!("{} は、{} にその関数を入れた定積分です", s.functionals.first()?.name, s.of));
        s.functionals.iter().for_each(|f| super::use_name(&f.name));
        return Some(text);
    }
    if !wanted(t, &s) {
        return None;
    }
    let words = || {
        let mut w = format!("{} を {} の関数とみて、{0}・{0}′・{0}″ を別々の文字として計算しました", s.of, crate::expand::screen_name(&s.by));
        if !s.formals.borrow().is_empty() {
            w += "。式の決まっていない関数は、何回でも微分できるものとしています";
        }
        w
    };
    let used = || {
        s.functionals.iter().for_each(|f| super::use_name(&f.name));
        s.bodies.iter().for_each(|b| super::use_name(&b.0));
    };
    // 運動方程式 mx''=−kx のような条件の行があれば、その下でだけ成り立つ式かもしれない
    let bound = s.conditioned(t);
    let done = |truth: bool, why: String, notes: &mut Vec<String>| {
        if !truth && bound {
            return None;
        }
        used();
        notes.push(words());
        Some(answer(Answer { kind: format!("{}。{why}", if truth { "成り立つ（真）" } else { "成り立たない（偽）" }), latex: String::new() }))
    };
    // E=0 ⇔ P=0
    let arrows = outside(t, |c| "⇔⇒".contains(c));
    if let [(at, sign)] = arrows[..] {
        let side = |t: &str| -> Option<Term> {
            let [l, r] = split(t, |c| c == '=')[..] else { return None };
            Some(sub(s.term(l)?, s.term(r)?))
        };
        let (e, p) = (side(&t[..at])?, side(&t[at + sign.len_utf8()..])?);
        let (same, steady) = equivalent(&s, &e, &p)?;
        if !same && sign == '⇒' {
            return None;
        }
        return done(same, format!("最も高い階の導関数について解くと、2 つの方程式は{}", if !same { "違う式です" } else if steady { "同じ式です" } else { "同じ式です（最も高い階の導関数の係数が 0 でない所で）" }), notes);
    }
    if !arrows.is_empty() {
        return None;
    }
    let sides = split(t, |c| c == '=').iter().map(|t| s.value(t)).collect::<Option<Vec<Value>>>()?;
    if sides.len() < 2 {
        return None;
    }
    let curve = s.curve(t);
    let fixed = fixed_ends(&s) || s.varied.get();
    let (mut all, mut edges) = (true, false);
    for w in sides.windows(2) {
        let mut v = Value { plain: sub(w[0].plain.clone(), w[1].plain.clone()), parts: w[0].parts.clone() };
        v.parts.extend(w[1].parts.iter().map(|p| Part { body: neg(p.body.clone()), ..p.clone() }));
        if let Some((u, _)) = curve.as_ref().filter(|_| v.parts.is_empty()) {
            v.plain = s.along_curve(&v.plain, u)?;
        }
        let (holds, edge) = match s.vanishes(&v, fixed) {
            Some(found) => found,
            None if v.parts.is_empty() => (s.squares(&w[0].plain, &w[1].plain)?, false),
            None => return None,
        };
        all &= holds;
        edges |= edge;
    }
    // δJ/δy=0 だけの行は、y の方程式
    if !all && curve.is_none() && sides.iter().any(|v| v.parts.is_empty() && v.plain.is_zero()) {
        return None;
    }
    let why = match (all, edges, curve) {
        (true, _, Some((_, r))) => {
            super::use_name(&s.of);
            format!("{} = {} を入れて、両辺は同じ式になりました", s.of, super::shown_text(&r).unwrap_or(r))
        }
        (false, _, Some((_, r))) => {
            super::use_name(&s.of);
            format!("{} = {} を入れると、両辺は違う式になります", s.of, super::shown_text(&r).unwrap_or(r))
        }
        (true, true, _) => "両端で 0 になる変分なので、部分積分の端の項は 0 です".into(),
        (true, ..) => "両辺を同じ形に直しました".into(),
        (false, true, _) => "部分積分の端の項が残ります（変分が両端で 0 になる条件の行があれば、成り立ちます）".into(),
        (false, ..) => "両辺は、一般には違う式です".into(),
    };
    done(all, why, notes)
}

/// 媒介変数の曲線 $x=f(\theta),\ y=g(\theta)$ の上の、$\frac{dy}{dx}$ の等式（サイクロイドの $y(1+y'^2)=2r$）
fn parametric(t: &str, sheet: &Sheet, notes: &mut Vec<String>) -> Option<String> {
    if !(t.contains("@diff(x) y") || t.contains("@diff( x) y") || t.contains("y'")) || t.contains(['⇔', '⇒']) {
        return None;
    }
    let row = |n: &str| sheet.lines.iter().filter(|l| l.trim() != t).find_map(|l| l.split_once('=').filter(|(h, r)| h.trim() == n && !r.contains(['=', ',', '<', '>'])).map(|p| p.1.trim().to_string()));
    let (x, y) = (row("x")?, row("y")?);
    let read = |t: &str| -> Option<(Term, Vec<String>)> {
        let e = crate::parser::parse(t).ok()?;
        let mut names = Vec::new();
        e.collect_vars(&mut names);
        Some((vanish::expr_with(&e, sheet.params, &names).ok()?.0, names))
    };
    let ((x, a), (y, b)) = (read(&x)?, read(&y)?);
    let by = ["theta", "t", "phi", "u", "s", "tau"].into_iter().find(|v| a.iter().any(|n| n == v) && b.iter().any(|n| n == v))?;
    if a.iter().chain(&b).any(|n| n == "x" || n == "y") {
        return None;
    }
    let over = |t: &Term| -> Option<Term> { Some(mul(vec![plain::diff(t, by).ok()?, pow(plain::diff(&x, by).ok()?, Term::int(-1))])) };
    let one = over(&y)?;
    let two = over(&one)?;
    let text = t.replace("@diff( x)", "@diff(x)").replace("@diff(x) y", "({vj1})").replace("y''", "({vj2})").replace("y'", "({vj1})");
    let sides = split(&text, |c| c == '=');
    let [l, r] = sides[..] else { return None };
    let side = |t: &str| -> Option<Term> {
        let (mut v, names) = read(t)?;
        // 止めていない文字は、曲線の定数だけ
        if names.iter().any(|n| !["x", "y", "vj1", "vj2"].contains(&n.as_str()) && !a.contains(n) && !b.contains(n)) {
            return None;
        }
        for (n, by) in [("vj2", &two), ("vj1", &one), ("x", &x), ("y", &y)] {
            v = plain::subst(&v, n, by);
        }
        Some(v)
    };
    let gap = sub(side(l)?, side(r)?);
    let truth = match vanish::decide(&gap, &Assumptions::default(), &[], sheet.params) {
        Zero::Always(false) => true,
        Zero::Never(..) => false,
        _ => return None,
    };
    notes.push(format!("x・y を {} の式にして、dy/dx = (dy/d{0})/(dx/d{0}) で計算しました", crate::expand::screen_name(by)));
    ["x", "y"].iter().for_each(|n| super::use_name(n));
    Some(answer(Answer { kind: if truth { "成り立つ（真）。曲線の上のどの点でも、両辺は同じ値です".into() } else { "成り立たない（偽）。曲線の上の点で、両辺の値が違います".into() }, latex: String::new() }))
}
