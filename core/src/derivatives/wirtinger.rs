//! $\partial_zf=\frac12(f_x-if_y)$・$\partial_{\bar z}f=\frac12(f_x+if_y)$（$z=x+iy$。文書 41 の CG2）。
//!
//! $f(z)$ が $z$ の式のときは、$z$ と $\bar z$ を別々の文字と見て微分する（同じ値になる）: $\bar z$・$|z|=\sqrt{z\bar z}$・
//! $\operatorname{Re}z=\frac{z+\bar z}2$・$\operatorname{Im}z=\frac{z-\bar z}{2i}$。$\partial_{\bar z}f=0$ なら $f$ は正則。
//! $f(x,y)$ のときは、定義の式のまま偏微分する

use super::{function, taken, Answer};
use crate::exact::term::{add, call, mul, neg, pow, sub, Atom, Term};
use crate::exact::{diff, latex, simplify, vanish};
use crate::functions::Func;
use crate::generic::Scan;
use crate::parser::Tok;
use crate::textbook::{Read, Sheet};

/// $\bar z$ の文字（私用の字）
pub(crate) const BAR: &str = "\u{E0F0}";
/// $z$ の文字。座標の z（実数）と読まれて $|z|^2=z^2$ と簡約されないように、別の字にする
pub(crate) const Z: &str = "\u{E0F1}";

fn half() -> Term {
    Term::rat(1, 2)
}

fn i() -> Term {
    Term::Atom(Atom::I)
}

/// $z$ と $\bar z$ の式に（`bar` なら、式全体の共役）
pub(crate) fn split(t: &Term, bar: bool) -> Result<Term, String> {
    let go = |u: &Term| split(u, bar);
    let all = |v: &[Term]| v.iter().map(go).collect::<Result<Vec<_>, _>>();
    Ok(match t {
        Term::Sym(s) if s == Z => Term::Sym(if bar { BAR } else { Z }.into()),
        Term::Atom(Atom::I) if bar => neg(i()),
        Term::Num(_) | Term::Atom(_) | Term::Sym(_) => t.clone(),
        Term::Add(v) => add(all(v)?),
        Term::Mul(v) => mul(all(v)?),
        Term::Pow(b, e) => {
            let whole = e.as_rat().is_some_and(|q| crate::exact::num::as_int(q).is_some());
            if bar && !whole && !matches!(**b, Term::Atom(Atom::E)) {
                return Err("根号・対数などの枝のある関数の共役は、まだ計算できません".into());
            }
            pow(go(b)?, go(e)?)
        }
        Term::Fn(Func::Conj, a) => split(&a[0], !bar)?,
        Term::Fn(Func::Abs, a) => pow(mul(vec![split(&a[0], false)?, split(&a[0], true)?]), half()),
        Term::Fn(Func::Re, a) => mul(vec![half(), add(vec![split(&a[0], false)?, split(&a[0], true)?])]),
        Term::Fn(Func::Im, a) => mul(vec![half(), neg(i()), sub(split(&a[0], false)?, split(&a[0], true)?)]),
        // 実数の係数のべき級数の関数は、共役が中に入る
        Term::Fn(f, a) if matches!(f, Func::Sin | Func::Cos | Func::Tan | Func::Sinh | Func::Cosh | Func::Tanh | Func::Exp) => call(*f, all(a)?),
        Term::Fn(f, a) if !bar => call(*f, all(a)?),
        _ => return Err("この式の共役は、まだ計算できません".into()),
    })
}

/// 重ねた微分 $\partial_z\partial_{\bar z}f$・$\partial_{\bar z}^2f$ の、微分の並び（外から順に。$\bar z$ なら true）と、次の字句、分子の関数の名前
fn chain(s: &Scan, mut k: usize) -> Option<(usize, Vec<bool>, Option<String>)> {
    let mut bars = Vec::new();
    loop {
        // 階数つき @diff({bar_z},2)
        if matches!(s.tok(k), Some(Tok::Op(o)) if o == "diff") && s.tok(k + 3) == Some(&Tok::Comma) && s.tok(k + 5) == Some(&Tok::RParen) {
            let bar = match s.tok(k + 2) {
                Some(Tok::Var(v)) if v == "bar_z" => true,
                Some(Tok::Var(v)) if v == "z" => false,
                _ => return None,
            };
            let n: usize = s.chars(s.start(k + 4), s.end(k + 4)).trim().parse().ok().filter(|n| (1..=20).contains(n))?;
            bars.resize(bars.len() + n, bar);
            k += 6;
        } else {
            match head(s, k) {
                Some((next, bar, top)) if bars.is_empty() || top.is_none() => {
                    bars.push(bar);
                    if top.is_some() {
                        return Some((next, bars, top));
                    }
                    k = next;
                }
                _ => return (!bars.is_empty()).then_some((k, bars, None)),
            }
        }
    }
}

/// 書き方 1 つの始まり: 次の字句と、$\bar z$ の微分か、関数の名前が分子にあるならその名前
fn head(s: &Scan, k: usize) -> Option<(usize, bool, Option<String>)> {
    if matches!(s.tok(k), Some(Tok::Op(o)) if o == "diff") && s.tok(k + 1) == Some(&Tok::LParen) && s.tok(k + 3) == Some(&Tok::RParen) {
        return match s.tok(k + 2)? {
            Tok::Var(v) if v == "bar_z" => Some((k + 4, true, None)),
            Tok::Var(v) if v == "z" => Some((k + 4, false, None)),
            _ => None,
        };
    }
    // ((∂f)/(∂ conj(z)))・((∂)/(∂ conj(z)))
    if s.tok(k) == Some(&Tok::LParen) && s.tok(k + 1) == Some(&Tok::LParen) && s.tok(k + 2) == Some(&Tok::Sym('∂')) {
        let end = s.close(k)?;
        let top = s.close(k + 1)?;
        let name = match (top - k, s.tok(k + 3)) {
            (3, _) => None,
            (4, Some(Tok::Var(f))) => Some(f.clone()),
            _ => return None,
        };
        let below = s.chars(s.start(top + 1), s.end(end)).replace(' ', "");
        return match below.as_str() {
            "/(∂conj(z)))" => Some((end + 1, true, name)),
            "/(∂z))" => Some((end + 1, false, name)),
            _ => None,
        };
    }
    None
}

pub(super) fn read(line: &str, sheet: &Sheet, notes: &mut Vec<String>) -> Read {
    if !line.contains("bar_z") && !line.contains("conj") && !line.contains("@diff(z)") && !line.contains("∂z") {
        return Ok(None);
    }
    // dz・dz̄ のある行（∂̄f = (∂f/∂z̄) dz̄）と形式の積分は、微分形式の道（core/src/forms/complex.rs）が読む
    let lines: Vec<&str> = sheet.lines.iter().map(String::as_str).collect();
    let book = crate::forms::Book::new(lines, sheet.params);
    // ∂f/∂x・∂f/∂y と並ぶ行（∂f/∂z̄ = ½(∂f/∂x + i ∂f/∂y)）も、実の座標で両辺を開く向こうの道
    let real = ["@diff(x)", "@diff(y)"].iter().any(|d| line.contains(d));
    if line.contains("{form}") || real && book.wirtinger_row(line).is_some() || book.is_form(line) || line.contains('=') && book.equation(line).is_some() {
        return Ok(None);
    }
    let Some(s) = Scan::new(line) else { return Ok(None) };
    let mut spots = Vec::new();
    let mut k = 0;
    while k < s.len_tokens() {
        let Some((next, bars, top)) = chain(&s, k) else {
            k += 1;
            continue;
        };
        let bar = bars[0];
        // 相手: 分子の名前・括弧の無い名前・括弧の式。後ろの (1+i) は点
        let (body, end) = match top {
            Some(f) => (Some(f), next - 1),
            None => match s.tok(next) {
                Some(Tok::Var(f)) => (Some(f.clone()), next),
                Some(Tok::LParen) => {
                    let Some(e) = s.close(next) else { return Ok(None) };
                    (None, e)
                }
                _ => return Ok(None),
            },
        };
        let text = match &body {
            Some(f) => match function(sheet, f) {
                Some((a, r)) if a == ["z"] => r,
                Some((a, _)) if a == ["x", "y"] => {
                    let c = format!("{}(x,y)", crate::views::written(f));
                    if bars.len() > 1 || !bar && !line.contains("bar_z") && !line.contains("conj") {
                        return Ok(None);
                    }
                    spots.push((k, end, Err(format!("((1/2)*((@diff(x) {c}){}i*(@diff(y) {c})))", if bar { "+" } else { "-" })), None));
                    k = end + 1;
                    continue;
                }
                None if bar && !taken(sheet, f) => return Err(format!("関数 {0} が決まっていません。{0}(z) = … の行を足してください", crate::expand::screen_name(f))),
                _ => return Ok(None),
            },
            None => s.chars(s.start(next), s.end(end)),
        };
        if body.is_none() && !text.contains("conj") && !bar {
            return Ok(None);
        }
        let (at, end) = match (body.is_some() && s.tok(end + 1) == Some(&Tok::LParen)).then(|| s.close(end + 1)).flatten() {
            Some(e) => {
                let a = s.arguments(end + 1, e).join(",");
                (Some(a).filter(|a| a != "z"), e)
            }
            None => (None, end),
        };
        // 点の無い重ねた微分は、今までの道（z̄ を文字と見る）
        if bars.len() > 1 && at.is_none() {
            return Ok(None);
        }
        spots.push((k, end, Ok((text, bars)), at));
        k = end + 1;
    }
    // ∂_z だけの行で、ほかに座標 x, y のある行は、今までの偏微分
    if spots.is_empty() || !line.contains("bar_z") && !line.contains("conj") && ["x", "y"].iter().any(|v| s.uses(v).next().is_some()) {
        return Ok(None);
    }
    super::remember(super::slope::names(line, sheet));
    super::with_definitions(sheet, || {
        let calc = super::calc::Calc::new(sheet.params, Default::default());
        let value = |text: &str| {
            let e = crate::parser::parse_with(text, &crate::expand::names()).map_err(|e| e.to_string())?;
            split(&calc.term(&e, &[("z".into(), Term::Sym(Z.into()))])?, false)
        };
        let mut out = String::new();
        let mut from = 0;
        for (a, b, what, at) in &spots {
            let new = match what {
                Err(t) => t.clone(),
                Ok((text, bars)) => {
                    let mut d = value(text)?;
                    for bar in bars.iter().rev() {
                        d = diff::diff(&d, if *bar { BAR } else { Z }).map_err(|_| "この式の微分は、まだ計算できません".to_string())?;
                    }
                    let d = simplify::simplify(&d, &Default::default(), simplify::Prefer::Any, &crate::exact::Budget::new(200_000));
                    let point = at.as_deref().unwrap_or("z");
                    // エンジンの文にして、z̄ と z に入れる
                    let t = latex::to_engine(&d);
                    format!("({})", t.replace(BAR, &format!("conj({point})")).replace(Z, &format!("({point})")))
                }
            };
            out.push_str(&s.chars(from, s.start(*a)));
            out.push_str(&new);
            from = s.end(*b);
        }
        out.push_str(&s.chars(from, s.len()));
        notes.push("∂_z = (∂_x − i∂_y)/2、∂_z̄ = (∂_x + i∂_y)/2 で計算しました".into());
        let free = Scan::new(&out).is_some_and(|s| s.uses("z").next().is_some());
        if !free {
            return Ok(Some(out));
        }
        // z の残る行: 式か、等式の真偽
        let shown = |t: &Term| latex::to_latex(t, &latex::Style { decimal: false, input: false }).replace(BAR, r"\bar{z}").replace(Z, "z");
        let sides = out.split('=').map(|t| value(t.trim())).collect::<Result<Vec<_>, _>>()?;
        let first = shown(&vanish::simple(&sides[0], &Default::default()));
        let words = |l: &str| super::show::words(&l.replace(r"\bar{z}", "z̄")).unwrap_or_else(|| "右下の式".into());
        if sides.len() == 1 {
            return Ok(Some(super::answer(Answer { kind: format!("式のまま計算すると: {}", words(&first)), latex: first })));
        }
        for p in sides.windows(2) {
            let d = sub(p[0].clone(), p[1].clone());
            // z = x + iy、z̄ = x − iy を入れた、実数の x, y の式で
            let (x, y) = (Term::Sym("x".into()), Term::Sym("y".into()));
            let whole = d.clone();
            let d = diff::subst(&diff::subst(&d, Z, &add(vec![x.clone(), mul(vec![i(), y.clone()])])), BAR, &sub(x, mul(vec![i(), y])));
            let d = crate::exact::commands::expand(&d);
            match vanish::decide(&d, &Default::default(), &[], sheet.params) {
                vanish::Zero::Always(_) => {}
                _ => {
                    // 複素数の点を入れて、0 でない値の出る点を探す
                    let points = [(1, 0), (1, 1), (0, 1), (2, -1), (1, 2), (-1, 3)].map(|(a, b)| (add(vec![Term::int(a), mul(vec![Term::int(b), i()])]), add(vec![Term::int(a), mul(vec![Term::int(-b), i()])])));
                    let off = points.into_iter().find(|(z, bar)| {
                        let Ok(t) = diff::subst_checked(&whole, Z, z).and_then(|t| diff::subst_checked(&t, BAR, bar)) else { return false };
                        t.is_number() && crate::exact::ball::eval(&t, 160).is_ok_and(|v| !v.contains_zero())
                    });
                    let Some((z, _)) = off else {
                        return Ok(Some(super::answer(Answer { kind: "真か偽か、この方法では決められません".into(), latex: String::new() })));
                    };
                    let at = super::show::term_text(&z).unwrap_or_default();
                    return Ok(Some(super::answer(Answer { kind: format!("成り立たない（偽）。z = {at} で左右が違います（左辺を計算すると {}）", words(&first)), latex: String::new() })));
                }
            }
        }
        Ok(Some(super::answer(Answer { kind: format!("成り立つ（真）。どの z でも等しい（左辺を計算すると {}）", words(&first)), latex: String::new() })))
    })
}
