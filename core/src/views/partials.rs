//! 偏微分の文（文書 36 の RG2）: $u(x,t)=\dots$ を決めた後の $u_t=u_{xx}$・$u_{tt}=c^2u_{xx}$・$\Delta u=0$・$u_x=v_y,\ u_y=-v_x$。
//!
//! - 添字の微分 `u_(xx)`・`@diff(x,2) u`・`@lap u` を、決めた式の微分に開き、左 − 右が恒等的に 0 かを [`crate::exact::vanish`] が決める。
//!   式のまま 0 と示せたときだけ真、値が 0 でない点が見つかったときだけ偽
//! - 添字が、その関数の引数の文字だけのときに限る。`u_1`（数の添字）・`u_n`（数列）は今までどおり
//! - 引数が座標 x, y, z だけの関数の等式 $f_x=0$ は、成り立つ点の図（今までの道）でもある。恒等式でなければ、図はそのままにして外れる点を注に書く
//! - `Δ` は、時間 t のほかの引数についての 2 階の微分の和

use super::{split_args, Row, Shaped};
use crate::exact::vanish::{self, Zero};
use crate::forms::{self, Book};
use crate::parser::{tokenize, Tok};
use crate::scene::Scene;

/// 開いた文と、出てきた関数（名前と引数）・微分の数
#[derive(Default)]
struct Opened {
    text: String,
    functions: Vec<(String, Vec<String>)>,
    /// 微分した関数の数え上げ（同じ微分は 1 回）
    derivatives: Vec<String>,
}

/// 等式の片側の文を開く。読めない書き方なら None
fn opened(text: &str, book: &Book, out: &mut Opened) -> Option<String> {
    let toks: Vec<Tok> = tokenize(text).ok()?.into_iter().map(|t| t.tok).filter(|t| *t != Tok::Eof).collect();
    let pos: Vec<usize> = tokenize(text).ok()?.into_iter().map(|t| t.pos).collect();
    let chars: Vec<char> = text.chars().collect();
    if pos.iter().take(toks.len()).any(|p| *p >= chars.len()) {
        return None;
    }
    let slice = |a: usize, b: usize| -> String { chars[pos[a]..pos.get(b).copied().unwrap_or(chars.len()).min(chars.len())].iter().collect() };
    let function = |v: &str| book.sides(v).map(|(a, _)| a).filter(|a| a.len() >= 2).map(|a| a.into_iter().map(str::to_string).collect::<Vec<_>>());
    let mut s = String::new();
    let mut k = 0;
    while k < toks.len() {
        let name = if let Tok::Var(v) = &toks[k] { Some(v.clone()) } else { None };
        if let Some((v, args)) = name.and_then(|v| function(&v).map(|a| (v, a))) {
            if !out.functions.iter().any(|f| f.0 == v) {
                out.functions.push((v.clone(), args.clone()));
            }
            let call = format!("{}({})", super::written(&v), args.join(","));
            match toks.get(k + 1) {
                Some(Tok::Sub) => {
                    // 字句は `_`・`(` の 2 つ
                    let end = (k + 3..toks.len()).find(|j| toks[*j] == Tok::RParen)?;
                    let by: Vec<String> = toks[k + 3..end].iter().map(|t| if let Tok::Var(v) = t { args.contains(v).then(|| v.clone()) } else { None }).collect::<Option<_>>()?;
                    if by.is_empty() || matches!(toks.get(end + 1), Some(Tok::LParen)) && !same_arguments(&toks, end + 1, &args) {
                        return None;
                    }
                    out.derivatives.push(format!("{v}_{}", by.join("")));
                    s.push_str(&format!("({}{call})", by.iter().rev().map(|b| format!("@diff({b}) ")).collect::<String>()));
                    k = if matches!(toks.get(end + 1), Some(Tok::LParen)) { end + 2 + 2 * args.len() } else { end + 1 };
                }
                Some(Tok::LParen) => {
                    s.push_str(&slice(k, k + 1));
                    s.push(' ');
                    k += 1;
                }
                _ => {
                    s.push_str(&call);
                    s.push(' ');
                    k += 1;
                }
            }
            continue;
        }
        // 決めていない名前の微分（時間発展の行 u_t = u_xx + f(u) の u・数列 a_n）があれば、文ではない
        let bare = |j: usize| matches!(toks.get(j), Some(Tok::Var(v)) if function(v).is_none() && !out.functions.iter().any(|f| f.1.contains(v)));
        if matches!(toks[k], Tok::Var(_)) && toks.get(k + 1) == Some(&Tok::Sub) {
            return None;
        }
        match &toks[k] {
            Tok::Op(o) if o == "lap" => {
                let Some(Tok::Var(v)) = toks.get(k + 1) else { return None };
                let args = function(v)?;
                let space: Vec<&String> = args.iter().filter(|a| *a != "t").collect();
                if !out.functions.iter().any(|f| f.0 == *v) {
                    out.functions.push((v.clone(), args.clone()));
                }
                out.derivatives.extend(space.iter().map(|a| format!("{v}_{a}{a}")));
                let call = format!("{}({})", super::written(v), args.join(","));
                s.push_str(&format!("({})", space.iter().map(|a| format!("@diff({a},2) {call}")).collect::<Vec<_>>().join("+")));
                k += 2;
                if toks.get(k) == Some(&Tok::LParen) {
                    if !same_arguments(&toks, k, &args) {
                        return None;
                    }
                    k += 1 + 2 * args.len();
                }
            }
            Tok::Op(o) if o == "diff" => {
                let end = (k + 1..toks.len()).find(|j| toks[*j] == Tok::RParen)?;
                if bare(end + 1) {
                    return None;
                }
                out.derivatives.push(slice(k, end + 1).replace(' ', ""));
                s.push_str(&slice(k, end + 1));
                s.push(' ');
                k = end + 1;
            }
            Tok::Op(_) | Tok::Sym(_) => return None,
            _ => {
                s.push_str(&slice(k, k + 1));
                s.push(' ');
                k += 1;
            }
        }
    }
    Some(s)
}

/// 字句 k の `(` から `(x,t)` と、定義の引数がそのまま並んでいるか
fn same_arguments(toks: &[Tok], k: usize, args: &[String]) -> bool {
    args.iter().enumerate().all(|(i, a)| toks.get(k + 1 + 2 * i) == Some(&Tok::Var(a.clone())) && matches!(toks.get(k + 2 + 2 * i), Some(Tok::Comma | Tok::RParen))) && toks.get(k + 2 * args.len()) == Some(&Tok::RParen)
}

/// 決めていない関数 u の、添字で書いた 2 階の偏微分の等式（時間の無いもの）`u_(xx)+u_(yy)=0` か（`Δu=0` は、今までの道が同じことを言う）
fn undefined(source: &str, book: &Book, row: &Row) -> Option<String> {
    let toks: Vec<Tok> = tokenize(source).ok()?.into_iter().map(|t| t.tok).collect();
    let free = |v: &String| book.sides(v).is_none() && !row.params.contains_key(v) && crate::equation::coord_index(v).is_none() && crate::expand::current_defs().get(v).is_none() && crate::expand::current_defs().views.get(v).is_none();
    for k in 0..toks.len() {
        match (&toks[k], toks.get(k + 1)) {
            (Tok::Var(v), Some(Tok::Sub)) if v.chars().count() == 1 && free(v) => {
                let by: Vec<&Tok> = toks[(k + 3).min(toks.len())..].iter().take_while(|t| **t != Tok::RParen).collect();
                if by.len() >= 2 && by.iter().all(|t| matches!(t, Tok::Var(v) if matches!(v.as_str(), "x" | "y" | "z"))) {
                    return Some(v.clone());
                }
            }
            _ => {}
        }
    }
    None
}

/// ベクトルの恒等式 $\operatorname{rot}(\operatorname{grad}f)=0$・$\nabla\times F=(0,0,2)$: 成分の差が全部、式のまま 0 なら真。
/// 1 つでも残れば、今までどおり、成り立つ点の図（式のまま 0 でないと分かれば、恒等式としては偽と、外れる点を注に書く）。
/// $\operatorname{div}(\operatorname{rot}F)=0$・$\operatorname{div}(fF)=\nabla f\cdot F+f\operatorname{div}F$ のような数の等式も
fn vector_identity(source: &str, params: &crate::eval::Params) -> Option<Scene> {
    let scalar = source.contains("@div") && ["@rot", "@curl", "@grad"].iter().any(|w| source.contains(w));
    if !["@rot", "@curl"].iter().any(|w| source.contains(w)) && !scalar || source.contains(',') && !source.contains('(') {
        return None;
    }
    let (l, r) = source.split_once('=').filter(|(_, r)| !r.contains(['=', '<', '>', '≤', '≥']))?;
    let side = |s: &str| {
        let e = crate::parser::parse_with(s, &crate::expand::names()).ok()?;
        Some(match crate::expand::expand(&e, params).ok()? {
            crate::parser::Expr::Tuple(v) => v,
            e => vec![e],
        })
    };
    let (mut a, mut b) = (side(l)?, side(r)?);
    let zero = |v: &[crate::parser::Expr]| matches!(v, [crate::parser::Expr::Num(z)] if *z == 0.0);
    let n = a.len().max(b.len());
    if n < 2 && !scalar {
        return None;
    }
    for v in [&mut a, &mut b] {
        if zero(v) {
            *v = vec![crate::parser::Expr::Num(0.0); n];
        }
    }
    if (a.len(), b.len()) != (n, n) {
        return None;
    }
    // 座標のほかの決めていない文字があれば、今までの道
    let mut names = Vec::new();
    a.iter().chain(&b).for_each(|e| e.collect_vars(&mut names));
    if names.iter().any(|v| !params.contains_key(v) && !matches!(v.as_str(), "x" | "y" | "z")) {
        return None;
    }
    let found: Vec<Zero> = a.iter().zip(&b).map(|(p, q)| vanish::expr_with(&crate::diff::sub(p.clone(), q.clone()), params, &[]).map_or(Zero::Unknown, |(t, asm)| vanish::decide(&t, &asm, &[], params))).collect();
    if let Some((k, p, d)) = found.iter().enumerate().find_map(|(k, z)| if let Zero::Never(p, d) = z { Some((k, p, d)) } else { None }) {
        let place = if p.is_empty() { "どの点でも".to_string() } else { format!("{} で", vanish::point_text(p)) };
        let which = if n > 1 { format!("第 {} 成分の", k + 1) } else { String::new() };
        crate::expand::add_note(&format!("恒等式としては偽: {place} {which}左 − 右 = {}。図は、成り立つ点", crate::critical::num_text(*d)));
    }
    let same = found.iter().all(|z| matches!(z, Zero::Always(_)));
    if n == 1 {
        return same.then(|| Scene::new("成り立つ（真）。どの点でも、両辺が等しい（恒等式）"));
    }
    same.then(|| Scene::new(if n == 2 { "成り立つ（真）。どの (x, y) でも、両辺の成分が全部等しい" } else { "成り立つ（真）。どの (x, y, z) でも、両辺の成分が全部等しい" }))
}

pub fn row(row: &Row) -> Result<Shaped, String> {
    if let Some(scene) = vector_identity(row.source, row.params) {
        return Ok(Shaped::Scene(scene));
    }
    let source = row.source;
    if !source.contains('=') || !["_(", "@diff(", "@lap"].iter().any(|k| source.contains(k)) || source.contains(['∣', '⦃', '⇔', '<', '>', '≠', '∈']) {
        return Ok(Shaped::No);
    }
    let defs = crate::expand::current_defs();
    let book = Book::new(defs.views.lines(), row.params);
    let Some(parts) = split_args(source) else { return Ok(Shaped::No) };
    let mut out = Opened::default();
    let mut sides = Vec::new();
    for p in &parts {
        let halves: Vec<&str> = p.text.split('=').collect();
        let [l, r] = halves[..] else { return Ok(Shaped::No) };
        // 関数を決める行 `P(x,y)=∂f/∂x` は、文ではなく定義
        let head = super::unwritten(l.split('(').next().unwrap_or_default());
        if l.trim_end().ends_with(')') && book.sides(&head).is_some_and(|(a, right)| !a.is_empty() && right == r.trim()) {
            return Ok(Shaped::No);
        }
        let before = out.derivatives.len();
        let (Some(a), Some(b)) = (opened(l, &book, &mut out), opened(r, &book, &mut out)) else {
            return match undefined(source, &book, row).filter(|_| !source.contains("_(t") && !source.contains("@diff(t")) {
                Some(u) => Err(ask(&u)),
                None => Ok(Shaped::No),
            };
        };
        if out.derivatives.len() == before {
            return match undefined(source, &book, row).filter(|_| !source.contains("_(t") && !source.contains("@diff(t")) {
                Some(u) => Err(ask(&u)),
                None => Ok(Shaped::No),
            };
        }
        sides.push(format!("({a})-({b})"));
        out.text.push_str(&p.text);
    }
    if out.functions.is_empty() {
        return Ok(Shaped::No);
    }
    // 微分の相手は、決めた 2 変数以上の関数だけ
    let letters: Vec<String> = out.functions.iter().flat_map(|f| f.1.clone()).collect();
    let mut params = row.params.clone();
    params.retain(|n, _| !letters.contains(n));
    // 引数の文字がスライダーで、微分を分数・Δ だけで書いた等式は、前からその値での図
    if letters.iter().any(|l| row.params.contains_key(l)) && !source.contains("_(") {
        return Ok(Shaped::No);
    }
    let plane = letters.iter().all(|l| matches!(l.as_str(), "x" | "y" | "z"));
    let guard = out.functions.iter().map(|(n, a)| vanish::term(&format!("{}({})", super::written(n), a.join(",")), &params).map(|t| t.0)).collect::<Result<Vec<_>, _>>();
    let mut verdicts = Vec::new();
    for s in &sides {
        verdicts.push(match (vanish::term(s, &params), &guard) {
            (Ok((t, a)), Ok(g)) => vanish::decide(&t, &a, g, &params),
            _ => Zero::Unknown,
        });
    }
    let which = |k: usize| if parts.len() > 1 { format!("{} つ目の式は、", k + 1) } else { String::new() };
    let out_of = verdicts.iter().enumerate().find_map(|(k, v)| {
        let Zero::Never(p, d) = v else { return None };
        // 引数の順に並べる
        let mut p = p.clone();
        p.sort_by_key(|(n, _)| letters.iter().position(|l| l == n));
        let at = if p.is_empty() { "どの点でも、".to_string() } else { format!("{} で ", vanish::point_text(&p)) };
        Some(format!("{}{at}左 − 右 = {}", which(k), crate::critical::num_text(*d)))
    });
    let holds = verdicts.iter().all(|v| matches!(v, Zero::Always(_)));
    // 図で見る等式は、恒等式でなければ今までの図のまま
    if plane && !holds {
        // 1 階の微分 1 つだけの f_x = 0 は、曲線を描く行（文を確かめる行ではない）
        out.derivatives.sort();
        out.derivatives.dedup();
        let one = out.derivatives.len() == 1 && out.derivatives[0].rsplit_once('_').is_none_or(|(_, by)| by.chars().count() == 1);
        if let Some(d) = out_of.filter(|_| !one) {
            crate::expand::add_note(&format!("恒等式としては偽: {d}。図は、成り立つ点"));
        }
        return Ok(Shaped::No);
    }
    forms::note_names(source, &defs.views.lines(), row.params);
    let now = verdicts.iter().any(|v| matches!(v, Zero::Always(true)));
    let args = &out.functions[0].1;
    let point = args.iter().map(|a| crate::expand::screen_name(a)).collect::<Vec<_>>().join(", ");
    Ok(Shaped::Scene(Scene::new(match out_of {
        Some(d) => format!("成り立たない（偽）。{d}"),
        None if holds && now => format!("成り立つ（真）。スライダーの今の値で、どの ({point}) でも等しい"),
        None if holds => format!("成り立つ（真）。どの ({point}) でも等しい（恒等式）"),
        None => "真か偽か、この方法では決められません".into(),
    })))
}

fn ask(u: &str) -> String {
    let u = crate::expand::screen_name(u);
    format!("関数 {u} が決まっていません。{u} の式を決めてください（{u}(x, y) = … の行を足すと、この等式が成り立つかを調べます）")
}
