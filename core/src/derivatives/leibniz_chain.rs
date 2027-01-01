//! 微分の比の記号だけで書いた連鎖律: $\frac{dy}{dx}=\frac{dy}{du}\frac{du}{dx}$・$\frac{dy}{dx}=\frac{dy/dt}{dx/dt}$・$\frac{dy}{dx}=\frac1{dx/dy}$・
//! $\frac{\partial z}{\partial x}=\frac{\partial z}{\partial u}\frac{\partial u}{\partial x}+\frac{\partial z}{\partial v}\frac{\partial v}{\partial x}$。
//!
//! 前は、値の決まっていない文字の微分を 0 として比べ、$\frac{dy}{dx}=2\frac{dx}{dy}$ を「0 = 0 で真」と答えていた。
//!
//! 上に書いた文字は、それを割っている文字の関数とみる。$z$ の下に $x$ と $u$・$v$ があり、$u$・$v$ がほかの文字の関数なら、$z$ は $u$・$v$ の関数で
//! $z_x=z_uu_x+z_vv_x$。互いに割り合う文字（$dy/dx$ と $dx/dy$）があれば、どれも 1 つの助変数の関数とみて、比 $\dot y/\dot x$ に開く。
//! 上にも下にも出る文字が無い式 $\frac{dy}{dx}=2$ は微分方程式なので、今までの道で

use std::collections::{BTreeMap, BTreeSet};

use super::{answer, Answer};
use crate::generic::Scan;
use crate::parser::{Rel, Tok};
use crate::textbook::chance::poly::{self, Frac, Poly};
use crate::textbook::{Read, Sheet};

/// 比の代わりに置く仮の文字
const HELD: &str = "abcjklmnpqrst";

/// 上の文字と下の文字
type Pair = (String, String);

/// 微分の比を仮の文字に置き換えた左右の辺と、比の並び。ほかの文字があれば None
fn pairs(line: &str) -> Option<(String, String, Vec<Pair>)> {
    let s = Scan::new(line)?;
    let var = |k: usize| if let Some(Tok::Var(v)) = s.tok(k) { Some(v.clone()) } else { None };
    // dy は、1 つの名前か、d と y の並び
    let small = |k: usize| {
        let v = var(k)?;
        if v == "d" {
            return var(k + 1).map(|w| (w, k + 2));
        }
        v.strip_prefix('d').filter(|w| w.chars().count() == 1).map(|w| (w.to_string(), k + 1))
    };
    let (mut sides, mut all) = (vec![String::new()], Vec::<Pair>::new());
    let mut k = 0;
    while k < s.len_tokens() {
        let ratio = if s.tok(k) == Some(&Tok::Op("diff".into())) {
            let (Some(Tok::LParen), Some(by), Some(Tok::RParen), Some(of)) = (s.tok(k + 1), var(k + 2), s.tok(k + 3), var(k + 4)) else { return None };
            Some((of, by, k + 5))
        } else if let Some((of, next)) = small(k).filter(|(_, next)| s.tok(*next) == Some(&Tok::Slash)) {
            let (by, next) = small(next + 1)?;
            Some((of, by, next))
        } else {
            None
        };
        let side = sides.last_mut()?;
        if let Some((of, by, next)) = ratio {
            let pair = (of, by);
            let at = all.iter().position(|p| *p == pair).unwrap_or_else(|| {
                all.push(pair);
                all.len() - 1
            });
            side.push_str(&format!("({})", HELD.chars().nth(at)?));
            k = next;
            continue;
        }
        match s.tok(k)? {
            Tok::Rel(Rel::Eq) => sides.push(String::new()),
            Tok::Num(_) | Tok::Plus | Tok::Minus | Tok::Star | Tok::Slash | Tok::Caret | Tok::LParen | Tok::RParen => side.push_str(&s.chars(s.start(k), s.end(k))),
            Tok::Eof => {}
            _ => return None,
        }
        k += 1;
    }
    let [l, r] = <[String; 2]>::try_from(sides).ok()?;
    Some((l, r, all))
}

/// 下の文字の集まり
type Below = BTreeMap<String, BTreeSet<String>>;

fn letter(name: &str) -> Option<Frac> {
    Some(Frac::of(Poly::var(name)))
}

/// 中間の文字を通した微分 $\partial z/\partial x$
fn total(of: &str, by: &str, below: &Below, depth: usize) -> Option<Frac> {
    if of == by {
        return Some(Frac::of(Poly::num(crate::exact::num::Rat::ONE)));
    }
    let Some(own) = below.get(of).filter(|_| depth < 8) else { return Some(Frac::of(Poly::num(crate::exact::num::Rat::ZERO))) };
    let middle: Vec<&String> = own.iter().filter(|m| *m != by && below.contains_key(*m)).collect();
    if middle.is_empty() {
        return if own.contains(by) { letter(&format!("{of}/{by}")) } else { Some(Frac::of(Poly::num(crate::exact::num::Rat::ZERO))) };
    }
    // by が z の直接の変数（中間の文字）なら、そのままの偏微分
    if below.contains_key(by) && own.contains(by) {
        return letter(&format!("{of}/{by}"));
    }
    let mut sum = Frac::of(Poly::num(crate::exact::num::Rat::ZERO));
    for m in middle {
        sum = sum.add(&letter(&format!("{of}/{m}"))?.mul(&total(m, by, below, depth + 1)?)?)?;
    }
    Some(sum)
}

fn circular(below: &Below) -> bool {
    fn reaches(from: &str, to: &str, below: &Below, depth: usize) -> bool {
        depth < 8 && below.get(from).is_some_and(|b| b.iter().any(|m| m == to || reaches(m, to, below, depth + 1)))
    }
    below.keys().any(|k| reaches(k, k, below, 0))
}

pub(super) fn read(line: &str, sheet: &Sheet, _: &mut Vec<String>) -> Read {
    if !line.contains("@diff(") && !line.contains("/d") || line.contains(['∀', '⇒', '⇔', '∧', '∨', ',', '<', '>', '≤', '≥', '≠']) {
        return Ok(None);
    }
    claim(line, sheet)
}

fn claim(line: &str, sheet: &Sheet) -> Read {
    let Some((left, right, all)) = pairs(line) else { return Ok(None) };
    let mut below = Below::new();
    for (of, by) in &all {
        below.entry(of.clone()).or_default().insert(by.clone());
    }
    let middle = all.iter().any(|(_, by)| below.contains_key(by));
    let defined = |n: &str| sheet.params.contains_key(n) || crate::expand::is_defined(n) || super::taken(sheet, n);
    if all.len() < 2 || all.iter().any(|(a, b)| a == b || defined(a) || defined(b)) {
        return Ok(None);
    }
    let round = circular(&below);
    // $\frac{dy}{dt}=3\frac{dx}{dt}$: 止めた座標の微分 0 どうしを比べて「真」と言わない
    let alone = !middle;
    if alone && !all.iter().all(|(a, _)| matches!(a.as_str(), "x" | "y" | "z")) {
        return Ok(None);
    }
    // 両辺に同じ dz/dt がある $\frac{dz}{dt}=\frac{\partial z}{\partial t}+\dots$ は、全微分と偏微分の区別が要る
    let same = all.iter().enumerate().any(|(k, _)| {
        let name = format!("({})", HELD.chars().nth(k).unwrap_or('a'));
        left.contains(&name) && right.contains(&name)
    });
    if same && !round {
        return Ok(None);
    }
    let value = |text: &str| -> Option<Frac> {
        let e = crate::parser::parse(text).ok()?;
        poly::read(&e, &|n| {
            let (of, by) = all.get(HELD.find(n)?)?;
            if round { letter(of)?.div(&letter(by)?) } else { total(of, by, &below, 0) }
        })
    };
    let (Some(l), Some(r)) = (value(&left), value(&right)) else { return Ok(None) };
    let screen = |n: &String| crate::expand::screen_name(n);
    if alone && l.same(&r) != Some(true) {
        let names: BTreeSet<String> = below.keys().map(screen).collect();
        if let (1, Some((of, by))) = (names.len(), below.iter().next()) {
            return Err(format!("関数 {0} が決まっていません（{0}({1}) = … の行を足してください）", screen(of), by.iter().map(screen).collect::<Vec<_>>().join(", ")));
        }
        return Err(format!("{} の間の関係が決まっていないので、この等式は真とも偽とも言えません。微分方程式として解くときは、文字の数だけ式を並べてください", names.into_iter().collect::<Vec<_>>().join("・")));
    }
    // 互いに割り合う組が無い輪 $\frac{\partial x}{\partial y}\frac{\partial y}{\partial z}\frac{\partial z}{\partial x}=-1$: 1 つの式 F(x,y,z)=0 の下の偏微分
    let mutual = all.iter().any(|(a, b)| all.contains(&(b.clone(), a.clone())));
    if round && !mutual && all.len() == 3 && l.same(&r) != Some(true) {
        let held = |text: &str| -> Option<Frac> {
            let e = crate::parser::parse(text).ok()?;
            poly::read(&e, &|n| {
                let at = HELD.find(n)?;
                if at < 2 {
                    return letter(HELD.get(at..=at)?);
                }
                Frac::of(Poly::num(-crate::exact::num::Rat::ONE)).div(&letter("a")?.mul(&letter("b")?)?)
            })
        };
        if let (Some(l), Some(r)) = (held(&left), held(&right)) {
            if l.same(&r) == Some(true) {
                let names: Vec<String> = below.keys().map(screen).collect();
                return Ok(Some(answer(Answer { kind: format!("成り立つ（真）。{} が 1 つの式 F({}) = 0 で結ばれ、残りの文字を止めた偏微分とみました", names.join("・"), names.join(", ")), latex: String::new() })));
            }
        }
        return Err("互いの関数になっている文字の、微分の関係が決まっていません。どの文字がどの文字の関数かを、y = … の行で決めてください".into());
    }
    if l.same(&r) != Some(true) && round {
        let (a, b) = all.iter().find(|(a, b)| all.contains(&(b.clone(), a.clone()))).unwrap_or(&all[0]);
        let (a, b) = (screen(a), screen(b));
        return Err(format!("d{b}/d{a} は d{a}/d{b} の逆数なので、この等式はいつも成り立つ式ではありません。微分方程式として解くときは、d{b}/d{a} を 1/{a}' に直してください"));
    }
    let who = if round {
        "どの文字も 1 つの変数の関数とみて、微分の比で比べました".to_string()
    } else {
        let own: Vec<String> = below
            .iter()
            .map(|(of, by)| {
                let direct: Vec<&String> = by.iter().filter(|m| below.contains_key(*m)).collect();
                let by: Vec<String> = if direct.is_empty() { by.iter().map(screen).collect() } else { direct.into_iter().map(screen).collect() };
                format!("{} は {} の関数", screen(of), by.join("、"))
            })
            .collect();
        own.join("、")
    };
    let divided = if right.contains('/') || left.contains('/') { "。分母が 0 でない所で" } else { "" };
    Ok(Some(answer(Answer {
        kind: if l.same(&r) == Some(true) { format!("成り立つ（真）。連鎖律（{who}{divided}）") } else { format!("成り立たない（偽）。連鎖律の式と合いません（{who}）") },
        latex: String::new(),
    })))
}
