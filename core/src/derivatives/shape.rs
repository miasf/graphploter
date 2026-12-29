//! 形状微分 $dJ(\Omega)[V]$ と、その部品（境界の上の $\int_{\partial\Omega}V\cdot n\,ds$・場と数の関数の積 $fV$・写像で動かした領域 $T(D)$）。
//!
//! | 書き方 | 開いた式 |
//! |---|---|
//! | $dJ(\Omega)[V]$・$DJ(\Omega)[V]$・$\delta J(\Omega)[V]$（$J(D)=\iint_Dg\,dA$ と決めたとき） | $\iint_\Omega\nabla\cdot(gV)\,dA$（領域を $x\mapsto x+tV$ で動かしたときの、$t=0$ での変わり方） |
//! | $\oint_{\partial\Omega}V\cdot n\,ds$（$n$ は決めていない文字: 外向きの単位法線） | $\iint_\Omega\nabla\cdot V\,dA$（発散定理。条件は下） |
//! | $\nabla\cdot(fV)$・$\int_{\partial\Omega}fV\cdot\mathbf n\,ds$ | 積の成分 $(fV_1,fV_2)$ の式 |
//! | $T(D)=\{\dots\}$ | $T$・$D$ を決めた行があれば、像の等式（$T(D)$ を決める行ではない） |
//! | $\operatorname{area}(T(D))$・$\lvert T(D)\rvert$（$T$ は 1 次の写像） | $\lvert\det T\rvert\operatorname{area}(D)$ |
//!
//! 発散定理で開くのは、$V$ がすべての点でなめらかと式の形で分かり、$\Omega$ が不等式だけで書いた領域のとき。ほかは、境界の上の積分のまま渡す

use super::heads::parts;
use super::ratio::{called, replaced};
use super::{function, taken, with_definitions};
use crate::exact::diff::diff;
use crate::exact::latex::to_engine;
use crate::exact::term::{mul, sub};
use crate::exact::vanish;
use crate::functions::Func;
use crate::generic::Scan;
use crate::parser::{Rel, Tok};
use crate::textbook::{Read, Sheet};

const LETTERS: [&str; 3] = ["x", "y", "z"];
const NOTES: [&str; 5] = [
    "",
    "境界の上の V·n の積分は、発散定理で、領域の上の ∇·V の積分にしました（n は外向きの単位法線）",
    "dJ(Ω)[V] は、領域を x + tV(x) で動かしたときの J の t = 0 での変わり方（形状微分）で、∇·(gV) の積分にしました（g は J の中身）",
    "T(D) の面積は、|det T| × D の面積で計算しました（T は 1 次の写像）",
    "n は、外向きの単位法線と読みました",
];

/// 読む形があるかもしれない文か（字の並びだけ）
pub(super) fn maybe(line: &str) -> bool {
    line.contains("∂(") && line.contains("@intset(") || line.contains("@div (") || line.contains("@div(") || line.contains("{area}") || line.contains("abs(") && line.contains("))") || line.contains("J(")
}

/// 文の中の文字を、別の文字に
fn renamed(text: &str, from: &[String], to: &[&str]) -> String {
    let Some(s) = Scan::new(text) else { return text.into() };
    let (mut out, mut at) = (String::new(), 0);
    for k in 0..s.len_tokens() {
        let Some(Tok::Var(v)) = s.tok(k) else { continue };
        let Some(i) = from.iter().position(|f| f == v) else { continue };
        out.push_str(&s.chars(at, s.start(k)));
        out.push_str(to[i]);
        at = s.end(k);
    }
    out + &s.chars(at, s.len())
}

/// 決めたベクトル場の、座標の文字での成分
fn field(sheet: &Sheet, name: &str) -> Option<Vec<String>> {
    let (letters, right) = function(sheet, name)?;
    let v = parts(&right).filter(|v| v.len() == letters.len() && (2..=3).contains(&v.len()))?;
    Some(v.iter().map(|g| renamed(g, &letters, &LETTERS)).collect())
}

/// 場と数の関数の積 $fV$・$f(x,y)V$・$2V$ の、成分の式と、因子が 2 つ以上あるか（$\nabla\times F$ のような命令の付いた場は、積ではない）
fn product(text: &str, sheet: &Sheet) -> Option<(Vec<String>, bool)> {
    let mut s = Scan::new(text.trim())?;
    while s.tok(0) == Some(&Tok::LParen) && s.close(0) == Some(s.len_tokens() - 1) && parts(&s.chars(0, s.len())).is_none() {
        s = Scan::new(&s.chars(s.end(0), s.start(s.len_tokens() - 1)))?;
    }
    let n = s.len_tokens();
    if n == 0 || s.outside(|t| matches!(t, Tok::Plus | Tok::Minus | Tok::Slash | Tok::Rel(_) | Tok::Comma | Tok::Op(_))) {
        return None;
    }
    // 括弧の外の、ただ 1 つのベクトル
    let mut found: Option<(usize, usize, Vec<String>)> = None;
    let mut k = 0;
    while k < n {
        let vector = match s.tok(k)? {
            Tok::Var(v) => field(sheet, v).map(|c| match s.tok(k + 1) {
                Some(Tok::LParen) => s.close(k + 1).filter(|e| s.arguments(k + 1, *e).iter().map(|a| a.trim().to_string()).eq(LETTERS[..c.len()].iter().map(|l| l.to_string()))).map(|e| (e, c)),
                _ => Some((k, c)),
            }),
            Tok::LParen => {
                let e = s.close(k)?;
                parts(&s.chars(s.start(k), s.end(e))).filter(|v| (2..=3).contains(&v.len())).map(|v| Some((e, v)))
            }
            _ => None,
        };
        if let Some(v) = vector {
            let (e, c) = v?;
            if found.replace((k, e, c)).is_some() {
                return None;
            }
            k = e + 1;
            continue;
        }
        k = if s.tok(k + 1) == Some(&Tok::LParen) || s.tok(k) == Some(&Tok::LParen) { s.close(if s.tok(k) == Some(&Tok::LParen) { k } else { k + 1 })? + 1 } else { k + 1 };
    }
    let (from, to, c) = found?;
    let trim = |t: String| t.trim().trim_matches('*').trim().to_string();
    let rest: Vec<String> = [trim(s.chars(0, s.start(from))), trim(s.chars(s.end(to), s.len()))].into_iter().filter(|t| !t.is_empty()).collect();
    if rest.is_empty() {
        return Some((c, false));
    }
    let by = rest.iter().map(|t| Some(format!("({})", called(t, "x", sheet)?))).collect::<Option<Vec<_>>>()?.join("*");
    Some((c.iter().map(|g| format!("({by}*({g}))")).collect(), true))
}

fn divergence(c: &[String]) -> String {
    format!("({})", c.iter().zip(LETTERS).map(|(g, x)| format!("(@diff({x}) ({g}))")).collect::<Vec<_>>().join("+"))
}

/// すべての点でなめらかと分かる成分か
fn smooth(c: &[String], sheet: &Sheet) -> bool {
    let free: Vec<String> = LETTERS[..c.len()].iter().map(|l| l.to_string()).collect();
    with_definitions(sheet, || c.iter().all(|g| vanish::term_with(g, sheet.params, &free).is_ok_and(|(t, _)| super::planes::smooth(&t))))
}

/// 不等式だけで決めた領域の名前か
fn region(name: &str, sheet: &Sheet) -> bool {
    sheet.lines.iter().any(|l| {
        let Some((h, r)) = l.split_once('=') else { return false };
        let (own, r) = (crate::views::unwritten(h.trim()) == name, r.trim());
        // 所属は、区間の積への (x,y) ∈ [0,2]×[0,1] だけ（曲線の名前への所属は、領域でない）
        let boxes = r.split('∈').skip(1).all(|t| t.trim_start().starts_with(['[', '(']));
        own && boxes && r.starts_with('⦃') && r.ends_with('⦄') && !r.contains(|c| "∨¬≠∖△∪∣".contains(c) && c != '∣') && Scan::new(r).is_some_and(|s| !(0..s.len_tokens()).any(|k| matches!(s.tok(k), Some(Tok::Rel(Rel::Eq)))))
    })
}

/// `@intset(P,P∈∂(Ω); 線素)(中身)` の、点の文・領域の名前・線素・中身の文・終わりの字句
fn boundary(s: &Scan, k: usize) -> Option<(String, String, String, String, usize)> {
    matches!(s.tok(k)?, Tok::Op(o) if o == "intset").then_some(())?;
    let e = s.close(k + 1)?;
    let head = s.chars(s.end(k + 1), s.start(e));
    let (over, element) = head.split_once(';')?;
    let (point, set) = over.split_once("∈∂(")?;
    let name = set.trim().strip_suffix(')')?.trim();
    if Scan::new(name)?.len_tokens() != 1 || s.tok(e + 1) != Some(&Tok::LParen) {
        return None;
    }
    let end = s.close(e + 1)?;
    // 点は `(x,y),(x,y)` と 2 度書いてある
    let point = point.trim();
    let own = point.get(..point.len() / 2).filter(|p| point == format!("{p},{p}"))?;
    Some((own.to_string(), name.to_string(), element.replace(' ', ""), s.chars(s.end(e + 1), s.start(end)), end))
}

/// 境界を通る流れ $\int_{\partial\Omega}V\cdot n\,ds$ を、領域の上の発散の積分に（できなければ、向きのある境界の上の積分のまま）
fn flux(point: &str, name: &str, c: &[String], sheet: &Sheet) -> Option<(String, usize)> {
    let own = format!("({})", LETTERS.get(..c.len())?.join(","));
    if point != own {
        return None;
    }
    if region(&crate::views::unwritten(name), sheet) && smooth(c, sheet) {
        let area = if c.len() == 2 { "{d_A}" } else { "{d_V}" };
        return Some((format!("@intset({own},{own}∈ {name}; {area})({})", divergence(c)), 1));
    }
    let element = if c.len() == 2 { "{d_n}" } else { "{d_S}" };
    Some((format!("@intset({own},{own}∈∂({name}); {{vec}},{element})(({}))", c.join(",")), 4))
}

fn normal(s: &Scan, k: usize, equality: bool, sheet: &Sheet) -> Option<(String, usize, usize)> {
    let (point, name, element, body, end) = boundary(s, k)?;
    if matches!(element.as_str(), "{d_s}" | "{d_S}") {
        // V·n・n·V・fV·n
        let b = Scan::new(&body)?;
        let n = b.len_tokens();
        let unit = |j: usize| matches!(b.tok(j), Some(Tok::Var(v)) if (v == "n" || v == "vec_n") && !taken(sheet, v));
        let rest = if n > 2 && unit(n - 1) && b.tok(n - 2) == Some(&Tok::Star) {
            b.chars(0, b.start(n - 2))
        } else if n > 2 && unit(0) && b.tok(1) == Some(&Tok::Star) {
            b.from(2)
        } else {
            return None;
        };
        let (c, _) = product(&rest, sheet)?;
        return flux(&point, &name, &c, sheet).map(|(t, w)| (t, end, w));
    }
    if matches!(element.as_str(), "{vec},{d_n}" | "{vec},{d_S}") {
        let (c, many) = product(&body, sheet)?;
        // 場だけの値の行は、今までの数値の積分のまま
        if many || equality {
            return flux(&point, &name, &c, sheet).map(|(t, w)| (t, end, w));
        }
    }
    None
}

/// $\nabla\cdot(fV)$
fn of_product(s: &Scan, k: usize, sheet: &Sheet) -> Option<(String, usize, usize)> {
    matches!(s.tok(k)?, Tok::Op(o) if o == "div").then_some(())?;
    let e = (s.tok(k + 1) == Some(&Tok::LParen)).then(|| s.close(k + 1))??;
    let (c, many) = product(&s.chars(s.end(k + 1), s.start(e)), sheet)?;
    many.then(|| (divergence(&c), e, 0))
}

/// $dJ(\Omega)[V]$
fn derivative(s: &Scan, k: usize, sheet: &Sheet) -> Option<Result<(String, usize, usize), String>> {
    matches!(s.tok(k)?, Tok::Var(d) if matches!(d.as_str(), "d" | "D" | "delta") && !taken(sheet, d)).then_some(())?;
    let Tok::Var(j) = s.tok(k + 1)? else { return None };
    let e = (s.tok(k + 2) == Some(&Tok::LParen) && matches!(s.tok(k + 3), Some(Tok::Var(_)))).then(|| s.close(k + 2))?.filter(|e| *e == k + 4)?;
    let Some(Tok::Var(omega)) = s.tok(k + 3) else { return None };
    let (dirs, end) = super::direction::slots(s, e + 1)?;
    let [v] = dirs.as_slice() else { return None };
    let (letters, right) = function(sheet, j).filter(|(l, _)| l.len() == 1)?;
    let shown = |n: &str| crate::expand::screen_name(n);
    if right.contains("@int(") || right.contains('\'') {
        return None;
    }
    // J(D) = ∬_D g dA
    let read = || -> Option<(String, String, String)> {
        let b = Scan::new(&right)?;
        matches!(b.tok(0)?, Tok::Op(o) if o == "intset").then_some(())?;
        let e = b.close(1)?;
        (b.tok(e + 1) == Some(&Tok::LParen) && b.close(e + 1) == Some(b.len_tokens() - 1)).then_some(())?;
        let head = b.chars(b.end(1), b.start(e));
        let (over, element) = head.split_once(';')?;
        let (point, set) = over.split_once('∈')?;
        let fits = crate::views::unwritten(set.trim()) == letters[0] && matches!(element.trim(), "{d_A}" | "{d_V}" | "d_A" | "d_V");
        fits.then(|| (point.trim().to_string(), element.trim().to_string(), b.chars(b.end(e + 1), b.start(b.len_tokens() - 1))))
    };
    let known = taken(sheet, omega);
    let Some((point, element, g)) = read() else {
        // 領域でないものの関数 J(a) = πa² は、汎関数・ふつうの微分の段へ
        return (!known && letters[0] != *omega && omega.starts_with(char::is_uppercase)).then(|| {
            Err(format!("形状微分 d{0}({1})[{2}] には、領域の上の積分で決めた {0}(D) = ∬_D g dA と、領域 {1} = {{(x, y) | …}}、動かす向きの場 {2}(x, y) = (…) の行が要ります（{0} は {3} の関数で、領域 {1} が決まっていません）", shown(j), shown(omega), v.trim(), shown(&letters[0])))
        });
    };
    if !known {
        return Some(Err(format!("領域 {0} が決まっていません。{0} = {{(x, y) | …}} の行を足してください", shown(omega))));
    }
    let Some((c, _)) = product(v, sheet) else {
        return Some(Err(format!("形状微分の [ ] には、領域を動かす向きの場 V(x, y) = (…) を入れてください（{} は、領域と同じ数の成分の場ではありません）", v.trim())));
    };
    let own = format!("({})", LETTERS[..c.len()].join(","));
    if point != format!("{own},{own}") {
        return None;
    }
    let name = crate::views::written(omega);
    let c: Vec<String> = c.iter().map(|v| format!("(({g})*({v}))")).collect();
    Some(Ok((format!("@intset({own},{own}∈ {name}; {element})({})", divergence(&c)), end, 2)))
}

/// 1 次の写像 $T$ の $|\det T|$
fn scale(t: &str, sheet: &Sheet) -> Option<String> {
    let c = field(sheet, t).filter(|c| c.len() == 2)?;
    let free = ["x".to_string(), "y".to_string()];
    with_definitions(sheet, || {
        let g = c.iter().map(|g| Some(vanish::term_with(g, sheet.params, &free).ok()?.0)).collect::<Option<Vec<_>>>()?;
        let d = |k: usize, v: &str| diff(&g[k], v).ok().filter(|t| !free.iter().any(|v| crate::exact::solve::contains(t, v)));
        let det = sub(mul(vec![d(0, "x")?, d(1, "y")?]), mul(vec![d(0, "y")?, d(1, "x")?]));
        let det = vanish::simple(&det, &Default::default());
        (!det.is_zero()).then(|| to_engine(&det))
    })
}

/// 集合と決めた名前か
fn set(name: &str, sheet: &Sheet) -> bool {
    sheet.lines.iter().any(|l| l.split_once('=').is_some_and(|(h, r)| crate::views::unwritten(h.trim()) == name && (r.contains('⦃') || r.trim_start().starts_with('['))))
}

/// $\operatorname{area}(T(D))$・$|T(D)|$
fn image_size(s: &Scan, k: usize, sheet: &Sheet) -> Option<(String, usize, usize)> {
    let sized = matches!(s.tok(k)?, Tok::Func(Func::Abs)) || matches!(s.tok(k)?, Tok::Var(v) if v == "area" && !taken(sheet, "area"));
    let (Some(Tok::Var(t)), Some(Tok::Var(d)), true) = (s.tok(k + 2), s.tok(k + 4), sized && s.close(k + 1) == Some(k + 6) && s.tok(k + 3) == Some(&Tok::LParen) && s.tok(k + 5) == Some(&Tok::RParen)) else { return None };
    let by = set(d, sheet).then(|| scale(t, sheet))??;
    Some((format!("(abs({by})*{{area}} ({}))", crate::views::written(d)), k + 6, 3))
}

/// $T(D)=\{\dots\}$ で、$T$ が写像、$D$ が集合とほかの行で決めてあれば、左右を入れ替えた等式（左が決める名前に見えないように）
pub(super) fn image(line: &str, sheet: &Sheet) -> Option<String> {
    let (l, r) = line.split_once('=').filter(|(l, _)| l.trim_end().ends_with(')'))?;
    let s = Scan::new(l)?;
    let (Some(Tok::Var(t)), Some(Tok::LParen), Some(Tok::Var(d)), Some(Tok::RParen), None) = (s.tok(0), s.tok(1), s.tok(2), s.tok(3), s.tok(4)) else { return None };
    let map = sheet.lines.iter().any(|m| m.trim() != line.trim() && crate::parser::definition_head(m).is_some_and(|(n, a)| n == *t && a.iter().all(|a| a != d)) && m.split_once('=').is_some_and(|(_, r)| parts(r).is_some()));
    (map && set(d, sheet) && r.trim_start().starts_with('⦃')).then(|| format!("{}={}", r.trim(), l.trim()))
}

pub(super) fn read(line: &str, sheet: &Sheet, notes: &mut Vec<String>) -> Read {
    if !maybe(line) {
        return Ok(None);
    }
    let equality = Scan::new(line).is_some_and(|s| s.outside(|t| *t == Tok::Rel(Rel::Eq)));
    let mut wrong = None;
    let new = replaced(line, notes, |w| NOTES[w], |s, k| {
        if let Some(r) = derivative(s, k, sheet) {
            return r.map_err(|e| wrong = Some(e)).ok();
        }
        normal(s, k, equality, sheet).or_else(|| of_product(s, k, sheet)).or_else(|| image_size(s, k, sheet))
    });
    if let Some(e) = wrong {
        return Err(e);
    }
    if new.is_some() {
        super::remember(super::slope::names(line, sheet));
    }
    Ok(new)
}
