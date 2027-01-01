//! 正則な $F(z,w)$ の、実部・虚部の勾配 $\nabla\operatorname{Re}F(p)$・$\nabla\operatorname{Im}F(p)$ の行と、$\varepsilon^{-k}F(\varepsilon z,\varepsilon w)$ の極限。
//!
//! - 成分は、文字ごとに（実部で微分・虚部で微分）の順 $(\operatorname{Re}z,\operatorname{Im}z,\operatorname{Re}w,\operatorname{Im}w)$。
//!   正則なので $\nabla\operatorname{Re}F=(\operatorname{Re}F_z,-\operatorname{Im}F_z,\dots)$・$\nabla\operatorname{Im}F=(\operatorname{Im}F_z,\operatorname{Re}F_z,\dots)$。
//!   2 つはいつも直交し、長さが同じなので、$dF\ne0$ なら 2 次元の法平面を張り、$dF=0$ なら張らない
//! - $\varepsilon\to0$ の極限は、一番低い次数の部分（接錐の式）。$k$ がその次数より大きければ、極限は無い

use fieldnum::trees::CollectTree as _;
use super::pieces::{fraction, text, Pc};
use super::field::Poly;
use crate::complex_rows::{said, Page, Told};
use crate::exact::algebraic::QRad;
use crate::generic::Scan;
use crate::parser::Tok;
use crate::views::set_of_sets::{name_of, split};
use crate::views::singular::numbers::{self, Cx};

/// 多項式の関数の定義 $F(z,w)=\dots$（文字が 2 つ以上）
pub(super) fn function(page: &Page, name: &str) -> Option<(Vec<String>, Pc)> {
    let (args, body) = page.function(name)?;
    if args.len() < 2 {
        return None;
    }
    let p = page.with(&body, |t| {
        let e = crate::parser::parse_with(t, &crate::expand::names()).map_err(|e| e.to_string())?;
        Ok(crate::expand::expand(&e, page.params).ok().and_then(|e| fraction(&e, &args, page.params)?.poly()))
    }).ok()??;
    Some((args, p))
}

/// 文字が複素数か（z・w・ζ と番号つきの z₁・ℂ の宣言）。ほかの文字の関数は、実数の文字の、値が複素数の関数
pub(super) fn complex(page: &Page, args: &[String]) -> bool {
    let usual = |a: &String| matches!(a.split('_').next().unwrap_or(a), "z" | "w" | "zeta");
    args.iter().all(usual) || page.lines.iter().any(|l| l.split_once('∈').is_some_and(|(n, s)| s.contains('ℂ') && !n.contains(['⦃', '=']) && Scan::new(n).is_some_and(|s| args.iter().all(|a| s.names().contains(a)))))
}

struct Slope {
    /// 文字が複素数か
    whole: bool,
    name: String,
    imaginary: bool,
    args: Vec<String>,
    f: Pc,
    /// 点の成分の文
    at: Vec<String>,
}

/// `@grad Re F(1,0)`・`@grad ( Re F)(1,0)`・`( @grad Re F)(1,0)` の、写像と点。終わりの字句の番号も
fn slope(page: &Page, s: &Scan, k: usize) -> Option<(usize, Slope)> {
    let mut j = k;
    let mut depth = 0;
    let skip = |j: &mut usize, depth: &mut i32| while s.tok(*j) == Some(&Tok::LParen) { *j += 1; *depth += 1; };
    skip(&mut j, &mut depth);
    if !matches!(s.tok(j), Some(Tok::Op(o)) if o == "grad") {
        return None;
    }
    j += 1;
    skip(&mut j, &mut depth);
    let imaginary = match s.tok(j) {
        Some(Tok::Var(v)) if v == "Re" => false,
        Some(Tok::Var(v)) if v == "Im" => true,
        Some(Tok::Func(f)) if *f == crate::functions::Func::Re => false,
        Some(Tok::Func(f)) if *f == crate::functions::Func::Im => true,
        _ => return None,
    };
    j += 1;
    skip(&mut j, &mut depth);
    let Some(Tok::Var(name)) = s.tok(j) else { return None };
    j += 1;
    while depth > 0 && s.tok(j) == Some(&Tok::RParen) {
        j += 1;
        depth -= 1;
    }
    if s.tok(j) != Some(&Tok::LParen) {
        return None;
    }
    let mut end = s.close(j)?;
    let at = s.arguments(j, end);
    while depth > 0 {
        (s.tok(end + 1) == Some(&Tok::RParen)).then_some(())?;
        end += 1;
        depth -= 1;
    }
    let (args, f) = function(page, name)?;
    (at.len() == args.len()).then(|| (end, Slope { whole: complex(page, &args), name: name.clone(), imaginary, args, f, at }))
}

/// 勾配の成分（点の値を入れたもの）
fn value(page: &Page, g: &Slope) -> Option<Vec<QRad>> {
    let p: Vec<Cx> = g.at.iter().map(|t| page.with(t, |t| {
        let e = crate::parser::parse_with(t, &crate::expand::names()).map_err(|e| e.to_string())?;
        Ok(crate::expand::expand(&e, page.params).ok().and_then(|e| fraction(&e, &[], page.params)?.poly()?.as_constant()))
    }).ok().flatten()).collect::<Option<_>>()?;
    Some((0..g.f.n).flat_map(|k| {
        let c = g.f.slope(k).at(&p);
        match (g.whole, g.imaginary) {
            (true, true) => vec![c.im, c.re],
            (true, false) => vec![c.re, c.im.neg()],
            // 実数の文字では、実部・虚部を取ってから微分しても同じ
            (false, true) => vec![c.im],
            (false, false) => vec![c.re],
        }
    }).collect())
}

fn real(q: &QRad) -> Cx {
    Cx { re: q.clone(), im: QRad::rational(crate::exact::num::Rat::ZERO) }
}

fn engine(q: &QRad) -> String {
    format!("({})", crate::exact::latex::to_engine(&q.to_term()))
}

fn dot(a: &[QRad], b: &[QRad]) -> QRad {
    a.iter().zip(b).fold(QRad::rational(crate::exact::num::Rat::ZERO), |s, (x, y)| s.add(&x.mul(y)))
}

/// 勾配のある行
fn gradients(page: &Page, line: &str) -> Option<(String, Told)> {
    if !line.contains("@grad") {
        return None;
    }
    let s = Scan::new(line)?;
    let n = s.len_tokens();
    let mut told = Told::default();
    let mut found: Vec<(usize, usize, Slope, Vec<QRad>)> = Vec::new();
    let mut k = 0;
    while k < n {
        match slope(page, &s, k) {
            Some((end, g)) => {
                let v = value(page, &g)?;
                found.push((k, end, g, v));
                k = end + 1;
            }
            None => k += 1,
        }
    }
    let first = found.first()?;
    let faces: Vec<String> = first.2.args.iter().map(|n| crate::expand::screen_name(n)).collect();
    let name = crate::expand::screen_name(&first.2.name);
    let whole = first.2.whole;
    if !whole && !found.iter().all(|f| f.2.at.iter().all(|_| !f.2.whole)) {
        return None;
    }
    if !whole {
        told.note(format!("{} は実数の文字として微分しました", faces.join(", ")));
    }
    let faces: Vec<String> = if whole { faces } else { Vec::new() };
    if whole { told.note(format!("勾配の成分は ({}) の順です", faces.iter().map(|f| format!("Re {f}, Im {f}")).collect::<Vec<_>>().join(", "))); }
    let flat = found.iter().all(|f| f.3.iter().all(QRad::is_zero));
    let at = first.2.at.iter().map(|t| t.trim()).collect::<Vec<_>>().join(", ");
    if whole { told.note(if flat {
        format!("({at}) では d{name} = 0 なので、∇Re {name} と ∇Im {name} は法平面を張りません（{name} = 0 の特異点の候補）")
    } else {
        format!("({at}) では d{name} ≠ 0 で、∇Re {name} と ∇Im {name} は直交して長さが等しく、法平面（2 次元）を張ります。接平面は、その直交補空間です")
    }); }
    told.uses(found.iter().map(|f| f.2.name.clone()));
    let tuple = |v: &[QRad]| format!("({})", v.iter().map(|q| numbers::number(&real(q))).collect::<Vec<_>>().join(", "));
    // 勾配 1 つだけの行
    if let [(0, end, _, v)] = &found[..] {
        if end + 1 == n {
            let latex = format!("\\left({}\\right)", v.iter().map(|q| crate::complex_rows::latex(&q.to_term())).collect::<Vec<_>>().join(","));
            return Some((said(format!("勾配 {}", tuple(v)), latex), told));
        }
    }
    // 行の中の内積 a·b・@dot(a,b) を値に、残りは成分の組に
    let (mut out, mut from, mut j) = (String::new(), 0, 0);
    while j < found.len() {
        let (a, b, _, v) = &found[j];
        let pair = found.get(j + 1).filter(|x| x.0 == b + 2 && matches!(s.tok(b + 1), Some(Tok::Star | Tok::Comma)));
        let head = *a >= 2 && matches!(s.tok(a - 2), Some(Tok::Op(o)) if o == "dot") && s.tok(a - 1) == Some(&Tok::LParen);
        match pair {
            Some((_, c, _, w)) if head || s.tok(b + 1) == Some(&Tok::Star) => {
                let start = if head { a - 2 } else { *a };
                let end = if head { c + 1 } else { *c };
                out.push_str(&s.chars(from, s.start(start)));
                out.push_str(&engine(&dot(v, w)));
                from = s.end(end);
                j += 2;
            }
            _ => {
                // 1 つだけ残る勾配の内積・外積は、今までの道が組として読む
                out.push_str(&s.chars(from, s.start(*a)));
                out.push_str(&format!("({})", v.iter().map(engine).collect::<Vec<_>>().join(",")));
                from = s.end(*b);
                j += 1;
            }
        }
    }
    out.push_str(&s.chars(from, s.len()));
    Some((out, told))
}

/// `@lim(eps,0) …` の、文字と中身
fn limit(line: &str) -> Option<(String, &str)> {
    let t = line.trim().strip_prefix("@lim")?.trim_start();
    let end = crate::views::set_of_sets::thin(t)?;
    let v = split(&t[1..end], |c| c == ',');
    let [e, to] = v[..] else { return None };
    (to.trim() == "0").then_some((name_of(e)?, t[end + 1..].trim()))
}

/// $\lim_{\varepsilon\to0}\varepsilon^{-k}F(\varepsilon z,\varepsilon w)$: 一番低い次数の部分と、その次数
fn cone(page: &Page, line: &str) -> Option<(String, Told)> {
    let (eps, body) = limit(line)?;
    // = の右があれば、主張
    let sides = split(body, |c| c == '=');
    if sides.len() > 1 || page.params.contains_key(&eps) {
        return None;
    }
    let (names, top, low) = page.with(body, |t| {
        let e = crate::parser::parse_with(t, &crate::expand::names()).map_err(|e| e.to_string())?;
        let Ok(e) = crate::expand::expand(&e, page.params) else { return Ok(None) };
        let mut names = Vec::new();
        e.collect_vars(&mut names);
        names.retain(|v| *v != eps && !page.params.contains_key(v));
        if names.len() < 2 || names.len() > 4 {
            return Ok(None);
        }
        names.sort_by_key(|n| "zwuvst".find(n.as_str()).unwrap_or(9));
        names.push(eps.clone());
        Ok(fraction(&e, &names, page.params).map(|f| (names, f.top, f.under)))
    }).ok()??;
    // 分母は ε のべきだけ
    let m = names.len() - 1;
    let only = |e: &Vec<u32>| e[..m].iter().all(|k| *k == 0);
    if low.t.len() != 1 || !low.t.keys().all(only) || top.is_zero() {
        return None;
    }
    let (down, c) = low.t.iter().next()?;
    let up = top.t.keys().map(|e| e[m]).min()?;
    if up >= down[m] {
        return None;
    }
    // ε^{up − down} × (低い項): 0 でない所では、いくらでも大きくなる
    let lead = Poly { n: m, t: top.t.iter().filter(|(e, _)| e[m] == up).map(|(e, v)| (e[..m].to_vec(), v.mul(&super::field::Field::inverse(c).unwrap_or_else(Cx::one)))).collect_tree() };
    let shown: Vec<String> = names[..m].iter().map(|n| crate::expand::screen_name(n)).collect();
    let g = text(&lead, &shown);
    let mut told = Told::default();
    told.note(format!("一番低い次数の部分は {g} です。割る ε のべきを {} だけ小さくすると、極限はこの式になります", down[m] - up));
    told.uses(Scan::new(line).map_or(Vec::new(), |s| s.names()).into_iter().filter(|n| page.taken(n)));
    Some((said(format!("極限はありません（{g} ≠ 0 の所で、大きさがいくらでも大きくなります）"), String::new()), told))
}

pub(super) fn answer(page: &Page, line: &str) -> Option<(String, Told)> {
    gradients(page, line).or_else(|| cone(page, line))
}
