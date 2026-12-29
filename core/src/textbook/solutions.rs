//! 微分方程式の行 $u'(t)=-au(t),\ u(0)=1$ があるとき、ほかの行の $u(2)$・$u'(0)$ を、初期条件で決まる解の式の値に直す。
//!
//! - 解の式は厳密値の道（[`crate::exact::ode`]・[`crate::exact::ode_linear`]）が出したもの。方程式に入れて確かめてあり、条件がそろって 1 つに決まるときだけ使う
//! - 文字は自由（$u$・$\theta$・$x,y$）。解く前に、1 本なら $y$ と $x$、連立なら $x,y,z$ と $t$ に替える
//! - $y'=y^2,\ y(0)=1$ のように途中で発散する解は、初期値の点からそこまで続くと示せる点の値だけを使う（[`crate::exact::ode::Solution::reaches`]）
//! - 座標と同じ文字 $y(2)$ は、括弧の中が数のときだけ値と読む（$y(1-y)$ は積のまま）

use std::cell::RefCell;

use super::{Read, Sheet};
pub(crate) mod numeric;

use crate::equation::coord_index;
use crate::exact::term::Term;
use crate::parser::{tokenize, Tok, Token};

/// 解くのに使う仕事の量
const WORK: u64 = 1_000_000;

/// 解いた行
#[derive(Clone)]
struct Solved {
    /// 未知関数の名前と、解の式・解いた文字
    list: Vec<(String, Term)>,
    var: String,
    /// どこまで続くかを調べる必要のある解
    only: Option<std::rc::Rc<crate::exact::ode::Solution>>,
    /// オイラー型の解の、条件の点。解は、0 をはさまない同じ側でだけ続く
    side: Option<f64>,
}

thread_local! {
    /// 解いた文と、スライダーの値ごとの答え
    static DONE: RefCell<Vec<(String, Option<Solved>)>> = const { RefCell::new(Vec::new()) };
}

/// 微分方程式の行の、文字を替えた形
struct Shape {
    /// 替えた文
    text: String,
    /// 元の名前と、替えた名前
    names: Vec<(String, String)>,
    /// 元の独立変数
    var: String,
    /// 行が使うスライダー
    params: Vec<String>,
}

fn chars(text: &str) -> Vec<char> {
    text.chars().collect()
}

/// 番号 `k` の `(` と組の `)` の番号
fn closing(toks: &[Token], k: usize) -> Option<usize> {
    let mut depth = 0;
    for (j, t) in toks.iter().enumerate().skip(k) {
        match t.tok {
            Tok::LParen => depth += 1,
            Tok::RParen => {
                depth -= 1;
                if depth == 0 {
                    return Some(j);
                }
            }
            _ => {}
        }
    }
    None
}

fn letter(t: &Token) -> Option<&str> {
    if let Tok::Var(v) = &t.tok { Some(v) } else { None }
}

/// 導関数の書いてある所: 名前・階数・名前の番号・使った字句の終わり（次の番号）。`u'`・`@diff(t) u`・`@diff(t,2) u`
fn derivative(toks: &[Token], k: usize) -> Option<(String, usize, usize)> {
    if let Some(v) = letter(&toks[k]) {
        let order = toks[k + 1..].iter().take_while(|t| t.tok == Tok::Prime).count();
        return (order > 0).then(|| (v.to_string(), order, k + 1 + order));
    }
    if !matches!(&toks[k].tok, Tok::Op(o) if o == "diff") || toks.get(k + 1)?.tok != Tok::LParen {
        return None;
    }
    let end = closing(toks, k + 1)?;
    let order = match &toks[k + 2..end] {
        [t] if letter(t).is_some() => 1,
        [t, c, n] if letter(t).is_some() && c.tok == Tok::Comma => match n.tok {
            Tok::Num(n) if (1.0..=4.0).contains(&n) && n.fract() == 0.0 => n as usize,
            _ => return None,
        },
        _ => return None,
    };
    Some((letter(toks.get(end + 1)?)?.to_string(), order, end + 2))
}

thread_local! {
    /// 決めた関数の微分を済ませた行（行の文・定義の行、直した文）
    static WORKED: RefCell<Vec<((String, String), Option<String>)>> = const { RefCell::new(Vec::new()) };
}

/// 微分方程式の右辺の、決めた関数の偏微分 $\frac{\partial H}{\partial p}$（引数はそのまま）を、微分を済ませた式にした行。無ければ None
fn partials_worked(line: &str, sheet: &Sheet) -> Option<String> {
    if !line.contains("@diff(") || !line.contains(['\'', '′']) && !line.contains("@diff(t)") {
        return None;
    }
    let toks = tokenize(line).ok()?;
    let args_of = |name: &str| sheet.lines.iter().find_map(|l| crate::parser::definition_head(l).filter(|h| h.0 == name && !h.1.is_empty()).map(|h| h.1));
    let mut found = Vec::new();
    for k in 0..toks.len() {
        if !matches!(&toks[k].tok, Tok::Op(o) if o == "diff") || toks.get(k + 1).map(|t| &t.tok) != Some(&Tok::LParen) {
            continue;
        }
        let end = closing(&toks, k + 1)?;
        let Some((name, args)) = toks.get(end + 1).and_then(letter).and_then(|n| args_of(n).map(|a| (n, a))) else { continue };
        if !toks.get(k + 2).and_then(letter).is_some_and(|v| args.iter().any(|a| a == v)) {
            continue;
        }
        let mut last = end + 1;
        if toks.get(end + 2).is_some_and(|t| t.tok == Tok::LParen) {
            last = closing(&toks, end + 2)?;
            let given: Vec<&str> = toks[end + 3..last].iter().filter(|t| t.tok != Tok::Comma).map(|t| letter(t).unwrap_or("")).collect();
            if given != args {
                continue;
            }
        }
        found.push((k, end, last, format!("{}({})", crate::generic::body::written(name), args.join(","))));
    }
    if found.is_empty() {
        return None;
    }
    let key = (line.to_string(), sheet.lines.join("\n"));
    if let Some(d) = WORKED.with(|w| w.borrow().iter().find(|x| x.0 == key).map(|x| x.1.clone())) {
        return d;
    }
    let all = chars(line);
    let place = |k: usize| toks.get(k).map_or(all.len(), |t| t.pos.min(all.len()));
    let new = (|| {
        let (mut out, mut at) = (String::new(), 0);
        for (k, end, last, call) in &found {
            let mark: String = all[place(*k)..=place(*end)].iter().collect();
            out.extend(&all[at..place(*k)]);
            out += &format!("({})", crate::derivatives::worked(&format!("{mark} {call}"), sheet)?);
            // 後ろの空白は残す
            at = (place(*last)..place(last + 1)).rev().find(|j| !all[*j].is_whitespace()).map_or(place(last + 1), |j| j + 1);
        }
        out.extend(&all[at..]);
        Some(out)
    })();
    WORKED.with(|w| {
        let mut w = w.borrow_mut();
        if w.len() >= 32 {
            w.remove(0);
        }
        w.push((key, new.clone()));
    });
    new
}

/// 別の行で決めた数 $\omega=\sqrt{k/m}$ の式（スライダーの文字だけの形）と、使うスライダー
fn constant(name: &str, sheet: &Sheet, depth: usize) -> Option<(String, Vec<String>)> {
    if depth > 8 {
        return None;
    }
    let mut lines = sheet.lines.iter().filter_map(|l| l.split_once('=').filter(|(h, _)| crate::views::unwritten(h.trim()) == name));
    let (Some((_, body)), None) = (lines.next(), lines.next()) else { return None };
    // 式 1 つの行だけ（連立・範囲・導関数は数ではない）
    if body.contains(['=', '<', '>', ',', '\'', '′', '⦃', '∈', '[', '@']) {
        return None;
    }
    let toks = tokenize(body).ok()?;
    let text = chars(body);
    let (mut out, mut at, mut used) = (String::new(), 0, Vec::new());
    for t in &toks {
        let Some(v) = letter(t) else { continue };
        if sheet.params.contains_key(v) {
            used.push(v.to_string());
            continue;
        }
        let size = v.chars().count();
        if text.get(t.pos..t.pos + size).map(|c| c.iter().collect::<String>()).as_deref() != Some(v) {
            return None;
        }
        let (value, more) = constant(v, sheet, depth + 1)?;
        out.extend(&text[at..t.pos]);
        out += &format!("({value})");
        at = t.pos + size;
        used.extend(more);
    }
    out.extend(&text[at..]);
    Some((out, used))
}

/// 行が微分方程式なら、文字を替えた形
fn shape(line: &str, sheet: &Sheet) -> Option<Shape> {
    if !line.contains('=') || !(line.contains(['\'', '′']) || line.contains("@diff(")) {
        return None;
    }
    let worked = partials_worked(line, sheet);
    let line = worked.as_deref().unwrap_or(line);
    let toks = tokenize(line).ok()?;
    let mut unknown: Vec<String> = Vec::new();
    // 引数の無い導関数・1 つの文字を渡した導関数が、方程式の未知関数
    let (mut var, mut inside) = (None::<String>, 0);
    let mut bare = false;
    for k in 0..toks.len() {
        inside += i32::from(toks[k].tok == Tok::LParen) - i32::from(toks[k].tok == Tok::RParen);
        let Some((name, _, next)) = derivative(&toks, k) else { continue };
        let own = match toks.get(next).map(|t| &t.tok) {
            Some(Tok::LParen) => match &toks[next + 1..closing(&toks, next)?] {
                [t] => letter(t).filter(|v| !sheet.params.contains_key(*v)).map(String::from),
                _ => None,
            },
            _ => {
                bare = true;
                None
            }
        };
        if let Tok::Op(_) = toks[k].tok {
            var = var.or(letter(&toks[k + 2]).map(String::from));
        }
        let evaluated = own.is_none() && toks.get(next).is_some_and(|t| t.tok == Tok::LParen);
        var = var.or(own);
        if !evaluated && !unknown.contains(&name) {
            unknown.push(name);
        }
    }
    if unknown.is_empty() || unknown.len() > 3 || inside != 0 || unknown.iter().any(|u| sheet.params.contains_key(u)) {
        return None;
    }
    let single = unknown.len() == 1;
    // 何も書かなければ、y は x の関数、ほかは t の関数。右辺に、決めていない小文字がただ 1 つあれば（v'=s+v²）、それの関数
    let mut loose: Vec<String> = Vec::new();
    if var.is_none() && bare {
        for t in &toks {
            let Some(v) = letter(t).filter(|v| v.chars().count() == 1 && v.chars().all(|c| c.is_ascii_lowercase())) else { continue };
            if !unknown.iter().any(|u| u == v) && !sheet.params.contains_key(v) && constant(v, sheet, 0).is_none() && !loose.iter().any(|l| l == v) {
                loose.push(v.to_string());
            }
        }
    }
    let only = if let [one] = loose.as_slice() { Some(one.clone()) } else { None };
    let var = var.or(only).unwrap_or_else(|| if single && unknown[0] == "y" { "x" } else { "t" }.into());
    if unknown.contains(&var) {
        return None;
    }
    let mut names: Vec<(String, String)> = if single {
        vec![(unknown[0].clone(), "y".into())]
    } else if unknown.iter().all(|u| matches!(u.as_str(), "x" | "y" | "z")) {
        unknown.iter().map(|u| (u.clone(), u.clone())).collect()
    } else {
        unknown.iter().cloned().zip(["x", "y", "z"].map(String::from)).collect()
    };
    names.push((var.clone(), if single { "x" } else { "t" }.into()));
    let text = chars(line);
    let (mut out, mut at, mut params) = (String::new(), 0, Vec::new());
    let mut k = 0;
    while k < toks.len() {
        let (pos, step) = (toks[k].pos, derivative(&toks, k));
        let (name, order, mut next) = match (&step, letter(&toks[k])) {
            (Some(d), _) => d.clone(),
            (None, Some(v)) => (v.to_string(), 0, k + 1),
            _ => {
                k += 1;
                continue;
            }
        };
        let Some((_, new)) = names.iter().find(|n| n.0 == name) else {
            if !sheet.params.contains_key(&name) {
                // 値の決まっていない文字があれば、解く形ではない。ω=√(k/m) と決めた数は、その式
                let (value, used) = constant(&name, sheet, 0)?;
                out.extend(&text[at..pos]);
                out += &format!("({value})");
                params.extend(used);
                at = toks.get(k + 1).map_or(text.len(), |t| t.pos);
                k += 1;
                continue;
            }
            params.push(name);
            k += 1;
            continue;
        };
        // u(t) は u のこと
        if name != var && toks.get(next).is_some_and(|t| t.tok == Tok::LParen) && toks.get(next + 1).and_then(letter) == Some(&var) && toks.get(next + 2).is_some_and(|t| t.tok == Tok::RParen) {
            next += 3;
        }
        // 書いてある文が字句と同じか、{ } で包んだ名前 {p_x}・{gamma} のときだけ
        let there = |from: usize| text.get(from..from + name.chars().count()).map(|c| c.iter().collect::<String>()).as_deref() == Some(&name);
        if letter(&toks[k]).is_some() && !there(pos) && !(text.get(pos) == Some(&'{') && there(pos + 1)) {
            return None;
        }
        out.extend(&text[at..pos]);
        out.push_str(new);
        out.push_str(&"'".repeat(order));
        // 名前どうしがくっつかないように
        out.push(' ');
        at = toks.get(next).map_or(text.len(), |t| t.pos);
        k = next;
    }
    out.extend(&text[at.min(text.len())..]);
    names.pop();
    Some(Shape { text: out.replace("' (", "'(").replace("y (", "y(").replace("x (", "x(").replace("z (", "z("), names, var, params })
}

/// 行の、文字を替えた文・名前の組・元の独立変数（[`super::ode_shape`]）
pub(super) fn letters(line: &str, sheet: &Sheet) -> Option<(String, Vec<(String, String)>, String)> {
    shape(line, sheet).map(|s| (s.text, s.names, s.var))
}

/// 行の解（条件がそろっていて、式で書けるときだけ）
fn solve(s: &Shape, sheet: &Sheet) -> Option<Solved> {
    let key = format!("{}|{}", s.text, s.params.iter().map(|p| format!("{p}={:?}", sheet.params.get(p))).collect::<Vec<_>>().join(","));
    if let Some(d) = DONE.with(|d| d.borrow().iter().find(|x| x.0 == key).map(|x| x.1.clone())) {
        return d;
    }
    let found = crate::expand::isolated(|| {
        use crate::exact::{ode, ode_linear};
        if let Some((var, list, side)) = ode_linear::solutions(&s.text, sheet.params, WORK) {
            return Some(Solved { list, var, only: None, side });
        }
        let one = ode::solution(&s.text, sheet.params, WORK)?;
        Some(Solved { list: vec![(one.y.clone(), one.phi.clone())], var: one.x.clone(), only: Some(std::rc::Rc::new(one)), side: None })
    });
    DONE.with(|d| {
        let mut d = d.borrow_mut();
        if d.len() >= 32 {
            d.remove(0);
        }
        d.push((key, found.clone()));
    });
    found
}

/// 式の中の文字 `var` を `(arg)` に
fn put(phi: &Term, var: &str, arg: &str) -> Option<String> {
    let text = crate::exact::latex::to_engine(phi);
    let all = chars(&text);
    let (mut out, mut at) = (String::from("("), 0);
    for t in tokenize(&text).ok()?.iter().filter(|t| letter(t) == Some(var)) {
        out.extend(&all[at..t.pos]);
        out.push_str(&format!("({arg})"));
        at = t.pos + var.chars().count();
    }
    out.extend(&all[at..]);
    out.push(')');
    Some(out)
}

pub(super) fn read(line: &str, sheet: &Sheet, notes: &mut Vec<String>) -> Read {
    // 速い見分け: 導関数の書いてある、ほかの行があるときだけ
    if !line.contains('(') || line.starts_with('@') && !["@exists", "@forall", "@lim(", "@int("].iter().any(|h| line.starts_with(h)) {
        return Ok(None);
    }
    let mut now = line.to_string();
    let mut used = Vec::new();
    let mut identity = None;
    for l in sheet.lines.iter().filter(|l| l.as_str() != line && l.contains('=') && (l.contains(['\'', '′']) || l.contains("@diff("))) {
        // 名前が行に無ければ、解かない
        let Some(s) = shape(l, sheet) else { continue };
        if shape(line, sheet).is_some() {
            return Ok(None);
        }
        let defined = |n: &str| sheet.lines.iter().filter(|l| l.as_str() != line).any(|l| crate::parser::definition_head(l).is_some_and(|h| h.0 == n && h.1.iter().all(|a| a.parse::<f64>().is_err())));
        let names: Vec<&(String, String)> = s.names.iter().filter(|n| !defined(&n.0)).collect();
        // u(t)=e^{2t}−e^t・x(t)²+y(t)²=1 は、どの t でも等しいかの文
        if identity.is_none() && !names.is_empty() {
            identity = identical(line, &names, sheet);
            if let Some(whole) = &identity {
                now = whole.clone();
            }
        }
        while let Some(next) = one(&now, &names, &s, sheet)? {
            now = next;
            used.extend(s.params.iter().cloned());
            let shown = names.iter().map(|n| n.0.as_str()).collect::<Vec<_>>().join(", ");
            let note = format!("{shown} は、微分方程式の行の、条件で 1 つに決まる解です");
            if !notes.contains(&note) {
                notes.push(note);
            }
        }
    }
    if now == line || identity.as_ref() == Some(&now) {
        return Ok(None);
    }
    super::depends(&now, used);
    Ok(Some(now))
}

fn broken(name: &str, at: &str, s: &Shape) -> String {
    format!("{name}({at}) の値は決められません（{name} の解が、初期条件の点から {} = {at} まで、1 つに決まったまま続くことを示せません。途中で発散する解などです）", s.var)
}

/// 行の全体が、決まった解と文字 1 つの式の等式なら、`@forall(t∈ℝ) (…)` の文。座標の名前だけの左辺（$x(t)=\cos t$・$y(x)=\dots$）は、
/// 媒介変数の曲線・グラフとして今までどおり
fn identical(line: &str, names: &[&(String, String)], sheet: &Sheet) -> Option<String> {
    if line.contains(['@', '∀', '∃', '<', '>', '≤', '≥', '⇒', '⇔', ',', '\'']) {
        return None;
    }
    let sides = crate::views::split_outside(line, '=')?;
    let [left, right] = sides.as_slice() else { return None };
    let toks = tokenize(line).ok()?;
    let mut moving: Option<&str> = None;
    let mut called = false;
    for (k, t) in toks.iter().enumerate() {
        let Some(v) = letter(t) else { continue };
        if names.iter().any(|n| n.0 == v) && matches!(toks.get(k + 1).map(|t| &t.tok), Some(Tok::LParen)) {
            called = true;
            let end = closing(&toks, k + 1)?;
            if end != k + 3 {
                return None;
            }
            continue;
        }
        if sheet.params.contains_key(v) || matches!(v, "e" | "pi") {
            continue;
        }
        if v.chars().count() != 1 || moving.is_some_and(|m| m != v) {
            return None;
        }
        moving = Some(v);
    }
    let v = moving.filter(|_| called)?;
    let bare = |t: &str| names.iter().any(|n| coord_index(&n.0).is_some() && t.replace(' ', "") == format!("{}({v})", n.0));
    (!bare(&left.text) && !bare(&right.text)).then(|| format!("@forall({v}∈ℝ) {line}"))
}

/// 位置 `at` を囲む `@lim(v,c)`・`@int(v,a,b)` のうち、文字 `v` を動かすものの、動く先・範囲の端の値
fn span(all: &[char], at: usize, v: &str, sheet: &Sheet) -> Option<Vec<f64>> {
    let text: String = all.iter().collect();
    // 実数の全体・正の数を動く文
    for (head, ends) in [(format!("@forall({v}∈ℝ)"), [f64::NEG_INFINITY, f64::INFINITY]), (format!("@forall({v}>0)"), [0.0, f64::INFINITY]), (format!("@forall({v}>=0)"), [0.0, f64::INFINITY])] {
        if text.find(&head).is_some_and(|b| text[..b].chars().count() < at) {
            return Some(ends.to_vec());
        }
    }
    ["@lim(", "@int("].iter().find_map(|head| {
        let start = format!("{head}{v},");
        let from = text.find(&start).map(|b| text[..b].chars().count()).filter(|k| *k < at)?;
        let open = from + head.chars().count() - 1;
        let end = crate::views::matching(all, open).filter(|e| *e < at)?;
        let inner: String = all[open + 1..end].iter().collect();
        let args: Vec<String> = crate::views::split_outside(&inner, ',')?.into_iter().skip(1).map(|a| a.text).collect();
        let number = |t: &String| match t.replace(' ', "").as_str() {
            "∞" | "+∞" => Some(f64::INFINITY),
            "-∞" => Some(f64::NEG_INFINITY),
            t => crate::expand::isolated(|| crate::equation::eval_constant_complex(t, sheet.params)).ok().filter(|v| v.im == 0.0 && v.re.is_finite()).map(|v| v.re),
        };
        (args.len() == if *head == "@lim(" { 1 } else { 2 }).then(|| args.iter().map(number).collect::<Option<Vec<f64>>>())?
    })
}

/// 文の中の、初めの `u(式)`・`u'(式)` を、値の式に
fn one(text: &str, names: &[&(String, String)], s: &Shape, sheet: &Sheet) -> Read {
    let Ok(toks) = tokenize(text) else { return Ok(None) };
    let all = chars(text);
    for k in 0..toks.len() {
        let Some((_, new)) = letter(&toks[k]).and_then(|v| names.iter().find(|n| n.0 == v)) else { continue };
        let name = letter(&toks[k]).unwrap_or_default();
        let order = toks[k + 1..].iter().take_while(|t| t.tok == Tok::Prime).count();
        let open = k + 1 + order;
        if toks.get(open).map(|t| &t.tok) != Some(&Tok::LParen) {
            continue;
        }
        let Some(end) = closing(&toks, open) else { return Ok(None) };
        let inner = &toks[open + 1..end];
        let free = |v: &str| !sheet.params.contains_key(v);
        // 座標の文字は、括弧の中が数のときだけ
        // 外の lim・∫ が動かす文字 1 つ $\lim_{x\to\infty}y(x)$・$\int_0^1y(x)\,dx$ と、その範囲
        let moving = match inner {
            [t] => letter(t).filter(|v| free(v)).and_then(|v| span(&all, toks[k].pos, v, sheet)),
            _ => None,
        };
        if inner.is_empty() || inner.iter().any(|t| t.tok == Tok::Comma) || moving.is_none() && coord_index(name).is_some() && inner.iter().filter_map(letter).any(free) || inner.iter().filter_map(letter).any(|v| v == name) {
            continue;
        }
        let Some(found) = solve(s, sheet) else {
            // 式で書けない解は、数値で解いた値（点が数のとき）
            let arg: String = all[toks[open].pos + 1..toks[end].pos].iter().collect();
            let Some(at) = crate::expand::isolated(|| crate::equation::eval_constant_complex(&arg, sheet.params)).ok().filter(|v| v.im == 0.0 && v.re.is_finite()).map(|v| v.re) else { return Ok(None) };
            let value = match numeric::value(&s.text, new, order, at, sheet.params) {
                None => return Ok(None),
                Some(numeric::Value::Broken) => return Err(broken(name, arg.trim(), s)),
                Some(numeric::Value::Found(v, error)) => numeric::written(v, error),
            };
            let after = toks.get(end).map_or(all.len(), |t| t.pos + 1);
            return Ok(Some(all[..toks[k].pos].iter().collect::<String>() + &value + &all[after..].iter().collect::<String>()));
        };
        let Some(phi) = found.list.iter().find(|p| p.0 == *new).map(|p| p.1.clone()) else { return Ok(None) };
        let arg: String = all[toks[open].pos + 1..toks[end].pos].iter().collect();
        let value = crate::expand::isolated(|| crate::equation::eval_constant_complex(&arg, sheet.params)).ok().filter(|v| v.im == 0.0 && v.re.is_finite()).map(|v| v.re);
        let reaches = |o: &std::rc::Rc<crate::exact::ode::Solution>| match &moving {
            Some(ends) => ends.iter().all(|e| if e.is_finite() { o.reaches(Some(*e)) } else { o.endless(*e > 0.0) }),
            None => o.reaches(value),
        };
        let beside = |c: f64| match &moving {
            Some(ends) => ends.iter().all(|e| e * c > 0.0),
            None => value.is_none_or(|v| v * c > 0.0),
        };
        if found.only.as_ref().is_some_and(|o| !reaches(o)) || found.side.is_some_and(|c| !beside(c)) {
            return Err(broken(name, arg.trim(), s));
        }
        let mut phi = phi;
        for _ in 0..order {
            let Ok(d) = crate::exact::diff::diff(&phi, &found.var) else { return Ok(None) };
            phi = d;
        }
        let Some(value) = put(&phi, &found.var, &arg) else { return Ok(None) };
        let after = toks.get(end).map_or(all.len(), |t| t.pos + 1);
        return Ok(Some(all[..toks[k].pos].iter().collect::<String>() + &value + &all[after..].iter().collect::<String>()));
    }
    Ok(None)
}

/// 解の式の無い方程式 `text`（未知関数は y）の、実数の点 `at` での値を、数値で決められるか
pub(crate) fn stepped(text: &str, at: f64, params: &crate::eval::Params) -> bool {
    matches!(numeric::value(text, "y", 0, at, params), Some(numeric::Value::Found(..)))
}
