//! 正則の行と、調和共役。
//!
//! - 行「$u+iv$ が正則」（正則関数・holomorphic・analytic）・コーシー・リーマンの方程式の 2 行 $u_x=v_y,\ u_y=-v_x$・「$v$ は $u$ の調和共役」が
//!   あって、片方だけが決まっているとき、もう片方を求めて定義の行にする。決まっていない実数の式 $w$ が 1 つだけの $A(x,y)+Bw$ なら、書き方は自由:
//!   $\frac AB=p+iq$ と分けると、$W=w+p$ は $W_x=q_y,\ W_y=-q_x$ で決まる（定数の分 $C$ は決まらない）
//! - $u$ が調和でなければ「ありません」と、$\Delta u$ を言う
//! - どれも決まっている「$f$ は正則」は、$\partial_{\bar z}f=0$ の真偽

use super::*;
use crate::derivatives::wirtinger::{split, BAR, Z};
use crate::exact::assume::{self, Assumptions};
use crate::exact::term::{add, div, mul, neg};
use crate::exact::{diff, integrate, solve, vanish};

/// 決まっていない式の文字
const W: &str = "#w";

/// 行の全体が「X は正則」なら X。行列の正則（可逆）と同じ言葉なので、X が関数か、座標の式のときだけ [`claim`] が受ける
fn said_of(line: &str) -> Option<&str> {
    let t = line.trim();
    if let Some(inner) = t.strip_prefix("{invertible}").map(str::trim) {
        let end = crate::views::set_of_sets::matching(inner)?;
        return (inner.starts_with('(') && end == inner.len() - 1).then(|| inner[1..end].trim());
    }
    const WORDS: [&str; 10] = ["正則関数", "正則", "正則です", "正則である", "解析的", "is holomorphic", "is analytic", "isholomorphic", "isanalytic", "holomorphic"];
    let head = WORDS.iter().find_map(|w| t.strip_suffix(w))?.trim();
    let head = head.strip_suffix(['は', 'が']).unwrap_or(head).trim();
    (!head.is_empty() && !head.contains(['=', '<', '>', '⇔', '⇒'])).then_some(head)
}

/// コーシー・リーマンの方程式の両辺 `@diff(x) P=@diff(y) Q` の、(符号, x か y, 名前) の組
fn half(side: &str) -> Option<(bool, char, String)> {
    let t = tight(side);
    let (minus, t) = t.strip_prefix('-').map_or((false, t.as_str()), |r| (true, r));
    // ((∂u)/(∂x))・@diff(x)u・u_(x)
    let t = crate::views::set_of_sets::bare(t);
    if let Some(r) = t.strip_prefix("@diff(") {
        let (v, f) = r.split_once(')')?;
        let f = f.strip_suffix("(x,y)").unwrap_or(f);
        return Some((minus, v.chars().next().filter(|c| v.len() == 1 && matches!(c, 'x' | 'y'))?, crate::views::set_of_sets::name_of(crate::views::set_of_sets::bare(f))?));
    }
    let (f, v) = t.split_once("_(")?;
    let v = v.strip_suffix(')')?;
    Some((minus, v.chars().next().filter(|c| v.len() == 1 && matches!(c, 'x' | 'y'))?, crate::views::set_of_sets::name_of(f)?))
}

/// コーシー・リーマンの 2 行が言う (u, v) と、行の番号
fn riemann(page: &Page) -> Option<(String, String, Vec<usize>)> {
    let mut found: Vec<(usize, String, String, bool)> = Vec::new();
    for (k, l) in page.lines.iter().enumerate() {
        for part in crate::views::set_of_sets::split(l, |c| matches!(c, ',' | '∧')) {
            let Some((a, b)) = sides(part) else { continue };
            let (Some(a), Some(b)) = (half(a), half(b)) else { continue };
            if a.1 == b.1 || a.2 == b.2 {
                continue;
            }
            let (x, y) = if a.1 == 'x' { (&a, &b) } else { (&b, &a) };
            // u_x = v_y は (u,v)、v_x = −u_y は (u,v) の 2 本目
            if a.0 == b.0 { found.push((k, x.2.clone(), y.2.clone(), true)) } else { found.push((k, y.2.clone(), x.2.clone(), false)) }
        }
    }
    let one = found.iter().find(|f| f.3)?;
    let two = found.iter().find(|f| !f.3 && f.1 == one.1 && f.2 == one.2)?;
    Some((one.1.clone(), one.2.clone(), vec![one.0, two.0]))
}

/// 「v は u の調和共役」の (u, v)
fn paired(line: &str) -> Option<(String, String)> {
    let t = tight(line);
    let head = ["の調和共役", "の共役調和関数", "の調和共役関数"].iter().find_map(|w| t.strip_suffix(w))?;
    let (v, u) = head.split_once('は').or_else(|| head.split_once('が'))?;
    // 「v は x³−3xy² の調和共役」の、式のままの u
    let u = match crate::views::set_of_sets::name_of(u) {
        Some(n) => crate::views::written(&n),
        None if names(u).iter().all(|n| matches!(n.as_str(), "x" | "y")) && !u.contains('=') && !u.is_empty() => format!("({u})"),
        None => return None,
    };
    Some((u, crate::views::set_of_sets::name_of(v)?))
}

/// 正則と言われた式
struct Claim {
    /// 行の番号
    lines: Vec<usize>,
    text: String,
    /// 実数の座標 x, y の式か（偽なら、1 変数の関数 f(z)）
    plane: bool,
}

/// 名前 `name` を、x, y の式で決めた右辺（`u=…`・`u(x,y)=…`）
fn planar(page: &Page, name: &str) -> Option<String> {
    let body = match page.function(name) {
        Some((args, body)) if args == ["x", "y"] => body,
        Some(_) => return None,
        None => page.value(name)?,
    };
    (!body.contains('=')).then_some(body)
}

fn claims(page: &Page) -> Vec<Claim> {
    let mut out = Vec::new();
    if let Some((u, v, lines)) = riemann(page) {
        out.push(Claim { lines, text: format!("{}+i*({})", crate::views::written(&u), crate::views::written(&v)), plane: true });
    }
    for (k, l) in page.lines.iter().enumerate() {
        if let Some((u, v)) = paired(l) {
            out.push(Claim { lines: vec![k], text: format!("{u}+i*({})", crate::views::written(&v)), plane: true });
            continue;
        }
        let Some(x) = said_of(l) else { continue };
        let name = crate::views::set_of_sets::name_of(x);
        // 名前 1 つ: f(z)=… の f か、f=u+iv の f・f(x+iy)=… の f
        let split_head = name.as_ref().and_then(|n| {
            page.lines.iter().find_map(|l| {
                let (h, r) = l.split_once('=')?;
                let h = tight(h);
                ["(x+iy)", "(x+yi)"].iter().any(|a| h == format!("{}{a}", crate::views::written(n))).then(|| r.trim().to_string())
            })
        });
        if let Some(text) = split_head {
            out.push(Claim { lines: vec![k], text, plane: true });
            continue;
        }
        let text = match &name {
            Some(n) => match (page.function(n), page.value(n)) {
                (Some((args, _)), _) if args.len() == 1 && !page.params.contains_key(&args[0]) => {
                    out.push(Claim { lines: vec![k], text: format!("{}({})", crate::views::written(n), args[0]), plane: false });
                    continue;
                }
                (Some((args, body)), _) if args == ["x", "y"] => body,
                (None, Some(body)) => body,
                _ => continue,
            },
            None => match crate::parser::definition_head(&format!("{x}=0")) {
                Some((f, args)) if args.len() == 1 && page.function(&f).is_some() => {
                    out.push(Claim { lines: vec![k], text: x.to_string(), plane: false });
                    continue;
                }
                _ => x.to_string(),
            },
        };
        // 行列（成分を書いた式・大文字だけの式）は、可逆の行
        let used = names(&text);
        if text.contains('⟦') || used.iter().all(|n| n.starts_with(char::is_uppercase)) || !tokens(&text).iter().any(|t| t == "i") && !used.iter().any(|n| matches!(n.as_str(), "x" | "y" | "z")) {
            continue;
        }
        out.push(Claim { lines: vec![k], text, plane: !used.iter().any(|n| n == "z") });
    }
    out
}

/// 字句の文（虚数単位を探す）
fn tokens(t: &str) -> Vec<String> {
    let Some(s) = Scan::new(t) else { return Vec::new() };
    (0..s.len_tokens()).map(|k| s.chars(s.start(k), s.end(k)).trim().to_string()).collect()
}

/// 名前 `n` と `n(x,y)` を、式 `to` に
fn put(t: &str, n: &str, to: &str) -> String {
    let Some(s) = Scan::new(t) else { return t.to_string() };
    let (mut out, mut from) = (String::new(), 0);
    for k in s.uses(n) {
        if s.start(k) < from {
            continue;
        }
        let call = (s.tok(k + 1) == Some(&Tok::LParen)).then(|| s.close(k + 1)).flatten().filter(|e| s.arguments(k + 1, *e) == ["x", "y"]);
        out.push_str(&s.chars(from, s.start(k)));
        out.push_str(&format!("({to})"));
        from = s.end(call.unwrap_or(k));
    }
    out + &s.chars(from, s.len())
}

fn real() -> Assumptions {
    Assumptions::new().with("x", Props::REAL).with("y", Props::REAL)
}

/// 共役。i の無い部分は、実数の x, y の実数の値の式
fn mirrored(t: &Term) -> Option<Term> {
    if !crate::exact::term::has_i(t) {
        return Some(t.clone());
    }
    let all = |v: &[Term]| v.iter().map(mirrored).collect::<Option<Vec<_>>>();
    match t {
        Term::Add(v) => all(v).map(add),
        Term::Mul(v) => all(v).map(mul),
        t => assume::conjugate(t, &real()),
    }
}

/// 実部と虚部（x, y は実数）
fn parts(t: &Term) -> Option<(Term, Term)> {
    // i の無い式は、値のある所で実数
    let bar = mirrored(t)?;
    let half = Term::rat(1, 2);
    let re = mul(vec![half.clone(), add(vec![t.clone(), bar.clone()])]);
    let im = mul(vec![half, neg(i()), add(vec![t.clone(), neg(bar)])]);
    Some((plain(&re), plain(&im)))
}

fn plain(t: &Term) -> Term {
    let e = crate::exact::commands::expand(t);
    let s = vanish::simple(&e, &real());
    if s.size() <= e.size() { s } else { e }
}

/// 調和共役の答え
enum Mate {
    /// 式（定数を除く）
    Found(Term),
    /// 調和でない: 実部にあたる式のラプラシアン
    Missing(Term),
}

/// $A+Bw$ が正則になる実数の $w$
fn mate(whole: &Term, params: &Params) -> Result<Mate, String> {
    let stop = |_| "この式の微分は、まだ計算できません".to_string();
    let b = diff::diff(whole, W).map_err(stop)?;
    if !b.is_number() || b.is_zero() {
        return Err("決めていない関数について 1 次の式で書いてください".into());
    }
    let a = diff::subst(whole, W, &Term::zero());
    let (p, q) = parts(&div(a, b)).ok_or("実部と虚部に分けられません")?;
    let d = |t: &Term, v: &str| diff::diff(t, v).map(|t| plain(&t)).map_err(stop);
    let (qx, qy) = (d(&q, "x")?, d(&q, "y")?);
    let lap = plain(&add(vec![d(&qx, "x")?, d(&qy, "y")?]));
    match vanish::decide(&lap, &real(), &[], params) {
        vanish::Zero::Always(_) => {}
        vanish::Zero::Never(..) => return Ok(Mate::Missing(neg(lap))),
        vanish::Zero::Unknown => return Err("調和かどうかを決められません".into()),
    }
    // W_y = −q_x を y で、残りを x で積分する（だめなら逆の順）。ln の絶対値などは x, y > 0 の形で書き、下で微分して確かめる
    let (fx, fy) = (qy, neg(qx));
    let positive = Assumptions::new().with("x", Props::POSITIVE).with("y", Props::POSITIVE);
    let whole = |f: &Term, g: &Term, x: &str, y: &str| -> Option<Term> {
        let first = integrate::antiderivative_with(f, x, &positive).ok()??;
        let rest = plain(&add(vec![g.clone(), neg(diff::diff(&first, y).ok()?)]));
        if solve::contains(&rest, x) {
            return None;
        }
        let second = integrate::antiderivative_with(&rest, y, &positive).ok()??;
        let v = plain(&add(vec![first, second]));
        // 微分して確かめる
        let back = |v: &Term, x: &str, f: &Term| diff::diff(v, x).ok().is_some_and(|d| vanish::vanishes(&plain(&add(vec![d, neg(f.clone())]))));
        (back(&v, x, f) && back(&v, y, g)).then_some(v)
    };
    let v = whole(&fy, &fx, "y", "x").or_else(|| whole(&fx, &fy, "x", "y")).ok_or("調和共役はありますが、式で書けませんでした")?;
    // 定数の項は C に入れる
    let v = plain(&add(vec![v, neg(p)]));
    let v = if let Term::Add(ts) = &v { add(ts.iter().filter(|t| !t.is_number()).cloned().collect()) } else { v };
    Ok(Mate::Found(v))
}

pub(super) fn read(page: &Page, rows: &[String]) -> Result<Edit, String> {
    let mut edit = Edit::default();
    let ours = |l: &String| l.contains("{invertible}") || l.contains("正則") || l.contains("調和") || l.contains("解析的") || l.contains("holomorphic") || l.contains("analytic") || l.contains("@diff(") && l.contains('=') || l.contains("_(") && l.contains('=');
    if !page.lines.iter().any(ours) {
        return Ok(edit);
    }
    // 式を決めていない f の「f は正則」は、仮定の行（det Df など、使う行が読む）
    for (r, line) in rows.iter().enumerate() {
        let name = said_of(line).and_then(crate::views::set_of_sets::name_of).filter(|n| n.starts_with(char::is_lowercase) && !page.taken(n));
        if let Some(n) = name {
            let n = crate::expand::screen_name(&n);
            edit.rows.push((r, said(format!("{n} を正則関数とします（{n} の式は決めていません。D{n} の行列式などの行が、この仮定を使います）"), String::new()), Told::default()));
        }
    }
    if !edit.rows.is_empty() {
        return Ok(edit);
    }
    for c in claims(page) {
        let row = rows.iter().position(|r| c.lines.iter().any(|k| page.lines[*k] == r.trim()));
        if !c.plane {
            let Some(r) = row else { continue };
            let (kind, tex) = holomorphic(page, &c.text)?;
            edit.rows.push((r, said(kind, tex), Told { names: names(&c.text).into_iter().filter(|n| page.taken(n)).collect(), ..Told::default() }));
            continue;
        }
        // 決まっている名前を式に。残る名前がちょうど 1 つなら、それを求める
        let mut text = c.text.clone();
        let mut used = Vec::new();
        for _ in 0..8 {
            let Some(n) = names(&text).into_iter().find(|n| !matches!(n.as_str(), "x" | "y") && !page.params.contains_key(n) && planar(page, n).is_some()) else { break };
            text = put(&text, &n, &planar(page, &n).unwrap_or_default());
            used.push(n);
        }
        let open: Vec<String> = names(&text).into_iter().filter(|n| !matches!(n.as_str(), "x" | "y") && !page.params.contains_key(n) && !page.taken(n)).collect();
        // 言った式そのものに無い文字（v=2xy+C の C）は、決めていない実数の定数
        let said_here = names(&c.text);
        let (open, constants): (Vec<String>, Vec<String>) = open.into_iter().partition(|n| said_here.contains(n));
        match open.as_slice() {
            [] => {
                // コーシー・リーマンの行そのものは、今までの道が両辺を比べる
                let Some(r) = row.filter(|_| c.lines.len() == 1) else { continue };
                let (kind, tex) = planar_verdict(page, &text, &constants)?;
                edit.rows.push((r, said(kind, tex), Told { names: used, ..Told::default() }));
            }
            [w] => {
                let asks = |t: &String| names(t).contains(w);
                if !rows.iter().any(asks) && row.is_none() {
                    continue;
                }
                let whole = put(&text, w, "{wǀmate}");
                let mut letters = vec![("x", sym("x"), Props::REAL), ("y", sym("y"), Props::REAL), ("wǀmate", sym(W), Props::REAL)];
                letters.extend(constants.iter().map(|n| (n.as_str(), sym(n), Props::REAL)));
                let whole = page.term(&whole, &letters)?;
                let screen = crate::expand::screen_name(w);
                match page.with("0", |_| mate(&whole, page.params))? {
                    Mate::Missing(lap) => {
                        let why = format!("{} が正則になる {screen} はありません。決まっている方が調和関数でないからです（ラプラシアンが {}）", c.text.trim(), words(&lap));
                        for r in (0..rows.len()).filter(|r| asks(&rows[*r]) || Some(*r) == row) {
                            edit.rows.push((r, said(why.clone(), String::new()), Told { names: used.clone(), ..Told::default() }));
                        }
                    }
                    Mate::Found(v) => {
                        answers(page, rows, &mut edit, w, &v, &used, row);
                        // 言った行は、もう決まったので外す
                        edit.lines.extend(c.lines.iter().map(|k| (*k, String::new())));
                    }
                }
            }
            _ => {}
        }
        if !edit.rows.is_empty() || !edit.more.is_empty() {
            break;
        }
    }
    Ok(edit)
}

/// 求めた `w = v + C` を、定義の行と、使う行の答えに
fn answers(page: &Page, rows: &[String], edit: &mut Edit, w: &str, v: &Term, used: &[String], row: Option<usize>) {
    let screen = crate::expand::screen_name(w);
    let own = page.params.contains_key("C");
    let name = crate::views::written(w);
    let (value, tex) = (words(v), latex(v));
    // 値の無い所で切れた範囲（ln の偏角など）では、つながった範囲ごとに定数が違ってよい
    let c = match (own, crate::exact::ode::entire(v)) {
        (true, _) => "C はスライダーの値",
        (false, true) => "C は実数の定数",
        (false, false) => "C は実数の定数。式の値のある、ひと続きの範囲ごとに決まります",
    };
    let sum = if v.is_zero() { "C".to_string() } else { format!("{value}+C") };
    let sum_tex = if v.is_zero() { "C".to_string() } else { format!("{tex}+C") };
    let calls = rows.iter().any(|r| Scan::new(r).is_some_and(|s| s.uses(w).any(|k| s.tok(k + 1) == Some(&Tok::LParen))));
    let head = if calls { format!("{name}(x,y)") } else { name.clone() };
    // C を決めていなければ、C が打ち消し合う行だけが値を持つ
    let free = |r: &str| {
        let Some(s) = Scan::new(r) else { return false };
        let settled = s.uses(w).all(|k| k > 0 && (matches!(s.tok(k - 1), Some(Tok::Op(o)) if o == "lap" || o == "grad") || s.tok(k - 1) == Some(&Tok::RParen) && differentiated(&s, k - 1)));
        settled
    };
    let same = |r: &str| {
        let at = |c: i64| page.term(&put_calls(r, w, &format!("({}+{c})", text(v))), &[]).ok().filter(|t| t.is_number());
        matches!((at(0), at(1)), (Some(a), Some(b)) if vanish::vanishes(&add(vec![a.clone(), neg(b.clone())])))
    };
    let asks: Vec<usize> = (0..rows.len()).filter(|r| names(&rows[*r]).iter().any(|n| n == w) && Some(*r) != row).collect();
    let plain_c = !own && !asks.is_empty() && asks.iter().all(|r| free(&rows[*r]) || same(&rows[*r]));
    let constant = if plain_c { String::new() } else { "+C".into() };
    edit.more.push(format!("{head}={}{constant}", text(v)));
    let mut told = Told::default();
    told.uses(used.iter().cloned());
    if own {
        told.uses(["C".to_string()]);
    }
    if let Some(r) = row {
        edit.rows.push((r, said(format!("{screen} = {sum}（{c}）のとき、そのときに限り正則です"), format!("{w}={sum_tex}")), told.clone()));
    }
    for r in asks {
        let t = tight(&rows[r]);
        if !own && (t == tight(&name) || t == tight(&format!("{name}(x,y)"))) {
            edit.rows.push((r, said(format!("{screen} = {sum}（{c}。{screen} は定数の分だけ決まりません）"), sum_tex.clone()), told.clone()));
            continue;
        }
        let mut told = told.clone();
        told.note(format!("{screen} = {sum}（{c}）"));
        // 等式 v = 2xy + y + C は、定義でなく文
        if let Some((_, b)) = sides(&rows[r]).filter(|(a, _)| !own && (tight(a) == tight(&name) || tight(a) == tight(&format!("{name}(x,y)")))) {
            let letters = [("x", sym("x"), Props::REAL), ("y", sym("y"), Props::REAL), ("C", sym("C"), Props::REAL)];
            if let Ok(t) = page.term(b, &letters) {
                let d = plain(&add(vec![t.clone(), neg(v.clone())]));
                let moves = ["x", "y"].iter().any(|x| diff::diff(&d, x).map_or(true, |d| !vanish::vanishes(&plain(&d))));
                let kind = if moves {
                    format!("成り立たない（偽）。{screen} = {sum}（{c}）です")
                } else {
                    format!("調和共役の 1 つです（{screen} = {sum}。{c}）")
                };
                edit.rows.push((r, said(kind, sum_tex.clone()), told));
                continue;
            }
        }
        // 定数の残る値 v(1,1) は、C のままの式に
        if !own && !plain_c && sides(&rows[r]).is_none() {
            let at = put_calls(&rows[r], w, &format!("({}+C)", text(v)));
            if let Ok(t) = page.term(&at, &[("C", sym("C"), Props::REAL)]) {
                let mut left = Vec::new();
                solve::collect_syms(&t, &mut left);
                if left.iter().all(|n| n == "C") {
                    let t = neat(&t);
                    edit.rows.push((r, said(format!("値: {}（{c}）", words(&t)), latex(&t)), told));
                    continue;
                }
            }
        }
        edit.rows.push((r, rows[r].trim().to_string(), told));
    }
}

/// 閉じ括弧 `close` が `@diff(x)` の終わりか
fn differentiated(s: &Scan, close: usize) -> bool {
    (0..close).any(|k| matches!(s.tok(k), Some(Tok::Op(o)) if o == "diff") && s.close(k + 1) == Some(close))
}

/// `w(a,b)` を、式 `v` の x, y に a, b を入れた値に
fn put_calls(t: &str, w: &str, v: &str) -> String {
    let Some(s) = Scan::new(t) else { return t.to_string() };
    let (mut out, mut from) = (String::new(), 0);
    for k in s.uses(w) {
        if s.start(k) < from || s.tok(k + 1) != Some(&Tok::LParen) {
            continue;
        }
        let Some(e) = s.close(k + 1) else { continue };
        let args = s.arguments(k + 1, e);
        let [a, b] = args.as_slice() else { continue };
        out.push_str(&s.chars(from, s.start(k)));
        out.push_str(&format!("@at({v},x,{a},y,{b})"));
        from = s.end(e);
    }
    out + &s.chars(from, s.len())
}

/// 関数 f(z) が正則か
fn holomorphic(page: &Page, f: &str) -> Result<(String, String), String> {
    let var = names(f).into_iter().find(|n| !page.taken(n)).unwrap_or_else(|| "z".into());
    let t = page.term(f, &[(&var, sym(Z), Props::NONE)])?;
    page.with("0", |_| verdict(&split(&t, false)?, page.params))
}

/// x, y の式が、z = x + iy の関数として正則か
fn planar_verdict(page: &Page, whole: &str, constants: &[String]) -> Result<(String, String), String> {
    let mut letters = vec![("x", sym("x"), Props::REAL), ("y", sym("y"), Props::REAL)];
    letters.extend(constants.iter().map(|n| (n.as_str(), sym(n), Props::REAL)));
    let t = page.term(whole, &letters)?;
    page.with("0", |_| {
        let d = |v: &str| diff::diff(&t, v).map_err(|_| "この式の微分は、まだ計算できません".to_string());
        // 2∂_z̄ = ∂_x + i∂_y
        let bar = plain(&add(vec![d("x")?, mul(vec![i(), d("y")?])]));
        let bar = plain(&mul(vec![Term::rat(1, 2), bar]));
        judged(&bar, page.params)
    })
}

/// $z,\bar z$ の式が正則か
fn verdict(t: &Term, params: &Params) -> Result<(String, String), String> {
    let bar = diff::diff(t, BAR).map_err(|_| "この式の微分は、まだ計算できません".to_string())?;
    judged(&neat(&crate::exact::commands::expand(&bar)), params)
}

fn judged(bar: &Term, params: &Params) -> Result<(String, String), String> {
    let shown = |t: &Term| latex(t).replace(BAR, r"\bar{z}").replace(Z, "z");
    if vanish::vanishes(bar) {
        return Ok(("成り立つ（真）。値のある所で ∂f/∂z̄ = 0（コーシー・リーマンの方程式）が成り立ちます".into(), String::new()));
    }
    // 0 でない点が 1 つあれば、偽
    let samples = [(1, 1), (2, -1), (1, 2), (-1, 3), (3, 1)];
    let off = samples.iter().any(|(a, b)| {
        let z = add(vec![Term::int(*a), mul(vec![Term::int(*b), i()])]);
        let c = add(vec![Term::int(*a), mul(vec![Term::int(-*b), i()])]);
        let mut t = bar.clone();
        for (n, v) in [(Z, z), (BAR, c), ("x", Term::int(*a)), ("y", Term::int(*b))] {
            let Ok(u) = diff::subst_checked(&t, n, &v) else { return false };
            t = u;
        }
        let Some(t) = vanish::at_sliders(&t, params) else { return false };
        t.is_number() && crate::exact::ball::value(&t, 160).is_ok_and(|v| !v.contains_zero())
    });
    if !off {
        return Err("正則かどうかを決められません".into());
    }
    let tex = shown(bar);
    let word = crate::derivatives::show::words(&tex.replace(r"\bar{z}", "z̄")).unwrap_or_else(|| "右下の式".into());
    Ok((format!("成り立たない（偽）。∂f/∂z̄ = {word} が 0 になりません"), format!(r"\frac{{\partial f}}{{\partial\bar z}}={tex}")))
}
