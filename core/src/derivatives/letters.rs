//! 微分・極限の行に、値の決まっていない文字が残るとき（$f_x(a,b)$・$\frac{\partial}{\partial s}g(s,t)$・$\nabla f(1,1)\cdot(a,b)$・
//! $\lim_{t\to0}\frac{f(ta,tb)-f(0,0)}t$）は、文字のまま計算した式で答え、等式はその式どうしを比べる。
//!
//! 場合分けの境（$b=a$ など）は、解けるものは代入して計算し直し、そこだけ違う等式は偽、確かめられない等式は「真」と言わない。
//!
//! 今までの道が読める行（図・値）には何もしない。場合分けのある関数は、入れた引数が**一般の値のとき**の枝を使い、そう読んだことを注に書く

use std::cell::RefCell;
use std::collections::BTreeSet;

use super::calc::Calc;
use super::{formula, point, spelled::tell, taken, with_definitions};
use crate::exact::term::{add, mul, neg, pow, sub, Term};
use crate::generic::Scan;
use crate::parser::Tok;
use crate::textbook::{Read, Sheet};

const GENERIC: &str = "場合分けは、入れた文字が一般の値のときの枝で計算しました（文字が 0 など、特別な値のときは別）";

thread_local! {
    /// 定義の行の右辺を開いている間
    static DEFINING: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
}

/// 定義の行の右辺を開く。引数の文字が残るのは当たり前なので、この段は何もしない
pub(super) fn quiet<T>(f: impl FnOnce() -> T) -> T {
    let before = DEFINING.replace(true);
    let out = f();
    DEFINING.set(before);
    out
}

/// 座標でもスライダーでもない、決まっていない文字
fn undecided(s: &Scan, sheet: &Sheet) -> bool {
    // 極限・和・積分の動く文字は、決まっていなくてよい
    let bound: Vec<&String> = (0..s.len_tokens())
        .filter_map(|k| match (s.tok(k), s.tok(k + 1), s.tok(k + 2)) {
            (Some(Tok::Op(o)), Some(Tok::LParen), Some(Tok::Var(v))) if !matches!(o.as_str(), "at" | "diff" | "dirv" | "ddir") => Some(v),
            _ => None,
        })
        .collect();
    s.names().iter().any(|n| !matches!(n.as_str(), "x" | "y" | "z") && !bound.contains(&n) && !taken(sheet, n))
}

/// 極限の動く文字
fn limits(line: &str) -> Vec<String> {
    let Some(s) = Scan::new(line) else { return Vec::new() };
    (0..s.len_tokens())
        .filter_map(|k| match (s.tok(k), s.tok(k + 1), s.tok(k + 2)) {
            (Some(Tok::Op(o)), Some(Tok::LParen), Some(Tok::Var(v))) if o == "lim" => Some(v.clone()),
            _ => None,
        })
        .collect()
}

/// 決まっていない文字そのものを微分しているか（∂u/∂x・u'）。u は決めていない関数で、動かない文字ではない。
/// 引数を書かずに使った 2 変数以上の関数 $\partial u/\partial r$（$u(r,\theta)$ の行がある）も、定数と読むと 0 になる
fn differentiated(s: &Scan, sheet: &Sheet) -> bool {
    let open = |k: usize| {
        let Some(Tok::Var(v)) = s.tok(k) else { return false };
        let bare = || !matches!(s.tok(k + 1), Some(Tok::LParen | Tok::Prime | Tok::Sub)) && super::function(sheet, v).is_some_and(|f| f.0.len() > 1 && f.0.iter().any(|a| a != "t" && crate::equation::coord_index(a).is_none()));
        crate::equation::coord_index(v).is_none() && !taken(sheet, v) || bare()
    };
    (0..s.len_tokens()).any(|k| match s.tok(k) {
        Some(Tok::Op(o)) if matches!(o.as_str(), "diff" | "pdiff" | "bdiff" | "dirv" | "ddir") => s.close(k + 1).is_some_and(|e| open(e + 1)),
        Some(Tok::Op(o)) if matches!(o.as_str(), "grad" | "lap" | "div" | "curl") => open(k + 1),
        Some(Tok::Var(_)) => open(k) && s.tok(k + 1) == Some(&Tok::Prime),
        _ => false,
    })
}

/// ほかの行が、引数でない文字として使っているか（二重数の行 ε²=0・群の元 a∈G など。意味は、その行を読む段が知っている）
///
/// 画面は、読む行そのものも一覧に入れて渡す。自分の行（ほかの段が書き直す前の文かもしれない）は、ほかの行に数えない
fn told(name: &str, line: &str, sheet: &Sheet) -> bool {
    let coordinate = crate::equation::coord_index(name).is_some();
    let itself = |l: &String| {
        let asks = l.contains('\'') || ["@diff(", "@lim(", "@mlim", "@dirv(", "@ddir(", "@grad", "@at(", "D_(", "_("].iter().any(|w| l.contains(w));
        l.trim() == line.trim() || sheet.lines[sheet.others.len()..].contains(l) || asks && super::definition(l, sheet).is_none()
    };
    !coordinate && sheet.others.iter().any(|l| {
        if itself(l) {
            return false;
        }
        let own = l.split_once('=').and_then(|(h, _)| crate::parser::definition_head(&format!("{h}=0"))).is_some_and(|(_, args)| args.iter().any(|a| a == name));
        !own && crate::generic::uses(l, name)
    })
}

/// 向きに文字の入った方向微分 `@at(@dirv((a,b)) f,x,1,y,1)` を、定義の極限に
fn directions(line: &str, sheet: &Sheet) -> Option<String> {
    let s = Scan::new(line)?;
    let (mut out, mut from) = (String::new(), 0);
    for k in (0..s.len_tokens()).filter(|&k| s.tok(k) == Some(&Tok::Op("at".into())) && s.tok(k + 2) == Some(&Tok::Op("dirv".into()))) {
        let end = s.close(k + 1)?;
        let e = s.close(k + 3)?;
        let Some(Tok::Var(f)) = s.tok(e + 1).filter(|_| s.tok(e + 2) == Some(&Tok::Comma) && s.start(k) >= from) else { continue };
        let args = s.arguments(k + 1, end);
        let at: Vec<String> = args[1..].chunks(2).filter_map(|p| p.get(1).cloned()).collect();
        let Some(v) = super::direction::listed(s.arguments(k + 3, e).first()?, at.len()) else { continue };
        out.push_str(&s.chars(from, s.start(k)));
        out.push_str(&super::spelled::along(f, &at, &v, 0, sheet));
        from = s.end(end);
    }
    (from > 0).then(|| out + &s.chars(from, s.len()))
}

/// 場合分けのある関数の呼び出しを、引数が一般の値のときの枝の式に。替えなければ None
/// 0 でないと見なした差は `assumed` に入れる
fn generic(line: &str, calc: &Calc, sheet: &Sheet, assumed: &RefCell<Vec<Term>>) -> Option<String> {
    let s = Scan::new(line)?;
    let (mut out, mut from) = (String::new(), 0);
    for k in 0..s.len_tokens() {
        let Some(Tok::Var(f)) = s.tok(k).filter(|_| s.start(k) >= from && s.tok(k + 1) == Some(&Tok::LParen)) else { continue };
        let Some((letters, body)) = point::body(sheet, f) else { continue };
        let end = s.close(k + 1)?;
        let args = s.arguments(k + 1, end);
        if args.len() != letters.len() {
            return None;
        }
        let args = args.iter().map(|a| formula::read(a, calc).ok()).collect::<Option<Vec<_>>>()?;
        let t = point::branch(&body, &args, calc, assumed)?;
        out.push_str(&s.chars(from, s.start(k)));
        out.push_str(&format!("({})", calc.engine(&t)?));
        from = s.end(end);
    }
    (from > 0).then(|| out + &s.chars(from, s.len()))
}

/// 場合分けの境での、等式の成り立ち
enum Edge {
    Holds,
    /// 成り立たない所（$b=a$）
    Breaks(String),
    /// 確かめられない所（$a-b=0$）
    Open(String),
}

/// 等式 `line` の、0 でないと見なした差 `assumed` がちょうど 0 になる所を、文字を 1 つ解いて代入し、計算し直す。
/// `bound` は極限の動く文字（近づくだけなので、その文字だけの差は 0 にならない）
fn edges(line: &str, assumed: Vec<Term>, bound: &[String], calc: &Calc, sheet: &Sheet, depth: usize) -> Edge {
    let mut open = None;
    for d in assumed {
        let d = calc.simple(&d);
        let free: Vec<String> = calc.letters(&d).into_iter().filter(|v| !bound.contains(v)).collect();
        if free.is_empty() {
            continue;
        }
        let shown = |t: &Term| super::show::words(&calc.latex(&calc.neat(t)));
        let place = shown(&d).map_or_else(|| "場合分けの境".to_string(), |d| format!("{d} = 0"));
        // d = c·v + r で、c が動く文字だけの式なら、0 になるのは v = −r/c のときだけ
        let solved = free.iter().find_map(|v| {
            let at = |k: i64| calc.put(&d, v, &Term::int(k)).ok().map(|t| calc.simple(&t));
            let r = at(0)?;
            let c = calc.simple(&sub(at(1)?, r.clone()));
            let line_in_v = calc.zero(&sub(d.clone(), add(vec![mul(vec![c.clone(), Term::Sym(v.clone())]), r.clone()])));
            if !line_in_v || calc.zero(&c) || calc.letters(&c).iter().any(|l| !bound.contains(l)) {
                return None;
            }
            let root = calc.neat(&mul(vec![neg(r), pow(c, neg(Term::int(1)))]));
            (!root.has_division_by_zero()).then_some((v.clone(), root))
        });
        let Some((v, root)) = solved else {
            open.get_or_insert(place);
            continue;
        };
        // 動く文字の残る根（b = t）には、とどまれない。近づく途中で通るかは、ここでは決めない
        if calc.letters(&root).iter().any(|l| bound.contains(l)) {
            open.get_or_insert(place);
            continue;
        }
        let place = shown(&root).map_or(place, |r| format!("{} = {r}", crate::expand::screen_name(&v)));
        let judged = (|| {
            let text = with(line, &v, &calc.engine(&root)?)?;
            let next = RefCell::new(Vec::new());
            let text = generic(&text, calc, sheet, &next).unwrap_or(text);
            let sides = text.split('=').map(|t| formula::read(t.trim(), calc).ok()).collect::<Option<Vec<Term>>>()?;
            if sides.iter().any(Term::has_division_by_zero) {
                return None;
            }
            let said = formula::verdict(calc, &sides, &[]);
            Some(if said.starts_with("成り立たない") {
                Edge::Breaks(place.clone())
            } else if !said.starts_with("成り立つ") || depth == 0 && !next.borrow().is_empty() {
                Edge::Open(place.clone())
            } else {
                match edges(&with(line, &v, &calc.engine(&root)?)?, next.into_inner(), bound, calc, sheet, depth - 1) {
                    Edge::Holds => Edge::Holds,
                    Edge::Breaks(more) => Edge::Breaks(format!("{place}, {more}")),
                    Edge::Open(more) => Edge::Open(format!("{place}, {more}")),
                }
            })
        })();
        match judged {
            Some(Edge::Holds) => {}
            Some(Edge::Breaks(p)) => return Edge::Breaks(p),
            Some(Edge::Open(p)) => {
                open.get_or_insert(p);
            }
            None => {
                open.get_or_insert(place);
            }
        }
    }
    open.map_or(Edge::Holds, Edge::Open)
}

/// 文の中の文字 `v` を、式 `to` に替えた文
fn with(line: &str, v: &str, to: &str) -> Option<String> {
    let s = Scan::new(line)?;
    let (mut out, mut from) = (String::new(), 0);
    for k in s.uses(v).collect::<Vec<_>>() {
        if matches!(s.tok(k + 1), Some(Tok::LParen | Tok::Prime)) && s.start(k + 1) == s.end(k) {
            // 掛け算 a(x+1) のほか、呼び出しの形は替えない
            return None;
        }
        out.push_str(&s.chars(from, s.start(k)));
        out.push_str(&format!("({to})"));
        from = s.end(k);
    }
    Some(out + &s.chars(from, s.len()))
}

pub(super) fn read(line: &str, sheet: &Sheet, notes: &mut Vec<String>) -> Read {
    let used = ["@diff(", "@lim(", "@dirv(", "@ddir(", "@grad", "@at("].iter().any(|w| line.contains(w)) || line.contains('\'');
    if DEFINING.get() || !used || line.contains(|c| "∈∉⦃⇔⇒∧∨¬∀∃≠<>≤≥;⟦".contains(c)) || line.matches('=').count() > 1 {
        return Ok(None);
    }
    // 座標で書いた左辺は、図の行
    let left = line.split_once('=').map(|p| p.0.trim());
    if matches!(left, Some("x" | "y" | "z" | "r")) {
        return Ok(None);
    }
    let Some(s) = Scan::new(line) else { return Ok(None) };
    // $x(b)=e^{2b}$ の下の $x(b)y(b)$ は、座標 x と b の積ではない
    if s.names().iter().any(|n| matches!(n.as_str(), "x" | "y" | "z") && super::function(sheet, n).is_some_and(|f| f.0 != ["t"]) && s.uses(n).any(|k| s.tok(s.after_primes(k)) == Some(&Tok::LParen))) {
        return Ok(None);
    }
    let known = s.names().iter().any(|n| super::function(sheet, n).is_some());
    // 場合分けのある関数の、極限の極限（外の極限の文字は、内の極限では 0 でない一般の値）
    let nested = line.matches("@lim(").count() > 1 && s.names().iter().any(|n| super::function(sheet, n).is_some_and(|f| f.1.contains("@cases")));
    if !known || !(nested || undecided(&s, sheet)) || s.outside(|t| *t == Tok::Comma) {
        return Ok(None);
    }
    if differentiated(&s, sheet) || s.names().iter().any(|n| !taken(sheet, n) && told(n, line, sheet)) {
        return Ok(None);
    }
    let answer = with_definitions(sheet, || {
        let read = crate::expand::isolated(|| crate::views::look(line, sheet.params, &crate::equation::Space::standard(), [-5.0, 5.0, -5.0, 5.0, -5.0, 5.0], true, ""));
        // 数値で調べただけの等式は、式のまま比べる
        let open = left.is_some() && read.as_ref().is_ok_and(|l| l.kind.contains("決められません"));
        if read.is_ok() && !nested && !open {
            return None;
        }
        let calc = Calc::new(sheet.params, BTreeSet::new());
        let line = directions(line, sheet).unwrap_or_else(|| line.to_string());
        let assumed = RefCell::new(Vec::new());
        let picked = generic(&line, &calc, sheet, &assumed);
        if nested && picked.is_none() {
            return None;
        }
        let text = picked.clone().unwrap_or_else(|| line.clone());
        let sides = text.split('=').map(|t| formula::read(t.trim(), &calc).ok()).collect::<Option<Vec<Term>>>()?;
        if sides.iter().any(Term::has_division_by_zero) {
            return None;
        }
        let edge = (picked.is_some() && !nested && sides.len() == 2).then(|| {
            let bound = limits(&line);
            edges(&line, assumed.into_inner(), &bound, &calc, sheet, 2)
        });
        Some((text, picked.is_some(), edge, sides.iter().map(|t| calc.neat(t)).collect::<Vec<_>>(), sides.iter().map(|t| calc.engine(&calc.neat(t))).collect::<Vec<_>>()))
    });
    let Some((text, picked, edge, sides, engine)) = answer else { return Ok(None) };
    super::remember(super::slope::names(line, sheet));
    // 文字が残らなければ、数の行
    if let ([t], [Some(e)]) = (sides.as_slice(), engine.as_slice()) {
        if t.is_number() {
            if picked && !nested {
                tell(notes, GENERIC.into());
            }
            return Ok(Some(e.clone()));
        }
    }
    let mut row = formula::row(&text, BTreeSet::new(), sheet, "式のまま計算すると", notes)?;
    // 一般の値で成り立っても、場合分けの境で違えば、どの値でも成り立つ等式ではない
    let holds = edge.is_some() && with_definitions(sheet, || formula::verdict(&Calc::new(sheet.params, BTreeSet::new()), &sides, &[])).starts_with("成り立つ");
    let mut whole = false;
    if holds {
        let kind = match edge {
            Some(Edge::Breaks(at)) => Some(format!("成り立たない（偽）。{at} のとき、両辺が違います（ほかの一般の値では等しい）")),
            Some(Edge::Open(at)) => Some(format!("一般の値では等しい。{at} のときは、確かめられません")),
            _ => {
                whole = true;
                None
            }
        };
        if let Some(kind) = kind {
            row = super::answer(super::Answer { kind, latex: String::new() });
            whole = true;
        }
    }
    let free: Vec<String> = s.names().into_iter().filter(|n| crate::equation::coord_index(n).is_none() && n != "t" && !taken(sheet, n) && engine.iter().flatten().any(|e| crate::generic::uses(e, n))).map(|n| crate::expand::screen_name(&n)).collect();
    if let Some(first) = free.first() {
        tell(notes, format!("{} は、値の決まっていない文字のまま計算しました（{first} = 1 のような行を足すと、その値で計算します）", free.join(", ")));
    }
    if picked && !nested && !whole {
        tell(notes, GENERIC.into());
    }
    if engine.iter().flatten().any(|e| e.contains('/') || e.contains("^(-") || e.contains("^((-")) {
        tell(notes, "分母が 0 になる値は除きます".into());
    }
    Ok(Some(row))
}
