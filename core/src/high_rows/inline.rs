//! 1 行に並べた宣言と条件・球面への所属。宣言の行と条件の行に分け、今までの宣言の道（[`crate::declare`]・[`crate::numbered`]）に渡す。
//!
//! | 書き方 | 渡す行 |
//! |---|---|
//! | $(z,w)\in\mathbb C^2,\ \lvert z\rvert^2+\lvert w\rvert^2=1$ | 宣言の行と、条件の行 |
//! | $p\in\mathbb R^4,\ \lVert p\rVert=1$（4 次元からは、2 行に分けて書いても） | $x\in\mathbb R^4$ と $\lVert x\rVert=1$（文字を座標のベクトル x に） |
//! | $q\in\mathbb H,\ \lvert q\rvert=1$ | 四元数の 4 つの成分を座標に |
//! | $(z,w)\in S^3$・$(a,b,c,d)\in S^3$・$p\in S^3$・$S^3$ | 座標の数が合う宣言と、$\sum=1$。複素数 $m$ 個の組は $S^{2m-1}$ |
//!
//! 読めている形（座標だけの実数の組・$x\in\mathbb R^n$・1 点を選ぶ $p\in S^2$）は触らない。値の決まった文字があれば、宣言でない。

use std::cell::RefCell;

use crate::equation::coord_index;
use crate::eval::Params;
use crate::generic::{left_name, Scan};
use crate::parser::Tok;
use crate::views::{split_args, split_outside};

thread_local! {
    static NOTES: RefCell<Vec<String>> = const { RefCell::new(Vec::new()) };
}

/// 書き直した行の注を足す
pub(super) fn tell(note: String) {
    NOTES.with(|n| n.borrow_mut().push(note));
}

/// 書き直した行の注（1 回だけ）
pub(super) fn notes() -> Vec<String> {
    NOTES.take()
}

struct Page<'a> {
    lines: Vec<&'a str>,
    params: &'a Params,
}

impl Page<'_> {
    /// 値の決まっていない 1 つの文字か
    fn open(&self, name: &str) -> bool {
        !self.params.contains_key(name) && !self.lines.iter().any(|l| left_name(l).as_deref() == Some(name))
    }
}

/// 名前 1 つの文
fn letter(text: &str) -> Option<String> {
    let s = Scan::new(text.trim())?;
    match (s.len_tokens(), s.tok(0)?) {
        (1, Tok::Var(v)) => Some(v.clone()),
        _ => None,
    }
}

/// 組 `(a,b,c)` の成分
fn tuple(text: &str) -> Option<Vec<String>> {
    let t = text.trim();
    let c: Vec<char> = t.chars().collect();
    if c.first() != Some(&'(') || crate::views::matching(&c, 0) != Some(c.len() - 1) {
        return None;
    }
    let inner: String = c[1..c.len() - 1].iter().collect();
    let parts: Vec<String> = split_args(&inner)?.into_iter().map(|p| p.text).collect();
    (parts.len() > 1 && parts.iter().all(|p| !p.is_empty())).then_some(parts)
}

/// 台 ℝ^(n)・ℂ^(n)・[-∞,∞]×…・ℂ×ℝ の、複素数か（真）実数か（偽）の並び
fn base(text: &str) -> Option<Vec<bool>> {
    let t: String = text.chars().filter(|c| !c.is_whitespace()).collect();
    let mut out = Vec::new();
    for f in split_outside(&t, '×')? {
        let (set, n) = match f.text.split_once('^') {
            Some((s, k)) => (s.to_string(), k.trim_matches(['(', ')']).parse::<usize>().ok().filter(|n| (1..=100).contains(n))?),
            None => (f.text.clone(), 1),
        };
        let complex = match set.as_str() {
            "ℂ" => true,
            "ℝ" | "[-∞,∞]" => false,
            _ => return None,
        };
        out.extend(std::iter::repeat_n(complex, n));
    }
    Some(out)
}

/// 球面 `S^(k)` の k
fn sphere(text: &str) -> Option<usize> {
    let t: String = text.chars().filter(|c| !c.is_whitespace()).collect();
    let k = t.strip_prefix("S^")?;
    k.strip_prefix('(').and_then(|k| k.strip_suffix(')')).unwrap_or(k).parse().ok().filter(|k| (1..100).contains(k))
}

/// 文の中のベクトルの文字 `from` を x に。ほかの座標・x が混ざっていれば None
fn renamed(text: &str, from: &str) -> Option<String> {
    let s = Scan::new(text)?;
    let part = |v: &str| v.strip_prefix(from).filter(|d| !d.is_empty() && d.bytes().all(|b| b.is_ascii_digit())).map(str::to_string);
    let (mut out, mut at) = (String::new(), 0);
    for k in 0..s.len_tokens() {
        let Some(Tok::Var(v)) = s.tok(k) else { continue };
        let new = if v == from {
            "x".to_string()
        } else if let Some(d) = part(v) {
            format!("x_{d} ")
        } else if coord_index(v).is_some() {
            return None;
        } else {
            continue;
        };
        out.push_str(&s.chars(at, s.start(k)));
        out.push_str(&new);
        at = s.end(k);
    }
    out.push_str(&s.chars(at, s.len()));
    Some(out)
}

fn raised(n: usize) -> String {
    crate::rings::ring::raised(n)
}

/// 書き直した後の宣言の行と、これから読む行
type Split = (Vec<String>, String);

pub(super) fn open(src: &str, rows: &mut [String], params: &Params) -> Option<String> {
    let row = rows.first()?.trim().to_string();
    if let Some(now) = compared(&row, &Page { lines: src.lines().filter(|l| l.trim() != row).collect(), params }) {
        let out = src.lines().map(|l| if l.trim() == row { now.as_str() } else { l }).collect::<Vec<_>>().join("\n");
        rows[0] = now;
        return Some(out);
    }
    let candidate = row.contains(['∈', 'S']) || src.lines().any(|l| l.contains('∈'));
    if !candidate || row.contains(['⦃', '⇒', '⇔', '∧', '∨', '¬', '∣', '@']) && !row.contains("@norm") || ["@forall", "@exists", "@declared", "@undeclared", "@within"].iter().any(|h| row.starts_with(h)) {
        return None;
    }
    let page = Page { lines: src.lines().filter(|l| l.trim() != row).collect(), params };
    let (lines, now) = sphere_row(&row, &page).or_else(|| condition(&row, &page)).or_else(|| apart(&row, &page))?;
    let mut out: Vec<String> = src.lines().filter(|l| l.trim() != row).map(str::to_string).collect();
    out.extend(lines);
    out.push(now.clone());
    rows[0] = now;
    Some(out.join("\n"))
}

/// 二乗の和が 1 の文
fn squares(names: &[String]) -> String {
    format!("{}=1", names.iter().map(|n| format!("abs({n})^(2)")).collect::<Vec<_>>().join("+"))
}

/// 球面だけの行 $S^3$ の、座標の等式の文と注・要る次元。円周・球面（$S^1$・$S^2$）は、今までの図
pub(super) fn alone(row: &str) -> Option<(String, String, usize)> {
    let k = sphere(row.trim()).filter(|k| *k > 2 && !crate::expand::is_defined("S"))?;
    let names: Vec<String> = (0..=k).map(|j| crate::views::written(&crate::equation::coord_name(j))).collect();
    Some((format!("{}=1", names.iter().map(|n| format!("{n} ^(2)")).collect::<Vec<_>>().join("+")), format!("{k} 次元の球面 S{}（ℝ{} の中の、原点からの距離が 1 の点の全体）", raised(k), raised(k + 1)), k + 1))
}

/// 球面との等式・包含 $\{(z,w)\in\mathbb C^2\mid\lvert z\rvert^2+\lvert w\rvert^2=1\}=S^3$・$S^3\subset\mathbb R^4$ を、点を動かす文に
fn compared(row: &str, page: &Page) -> Option<String> {
    if !row.contains("S^") || !page.open("S") {
        return None;
    }
    for sign in ['⊂', '⊆'] {
        if let Some((a, b)) = row.split_once(sign) {
            let (k, kinds) = (sphere(a)?, base(b)?);
            let n: usize = kinds.iter().map(|c| 1 + usize::from(*c)).sum();
            let why = format!("S{} の点の成分は {} 個、右の空間の点の（実の）成分は {n} 個", raised(k), k + 1);
            let kind = format!("{}（{why}）", if n == k + 1 { "成り立つ（真）" } else { "成り立たない（偽）" });
            return Some(crate::derivatives::answer(crate::derivatives::Answer { kind, latex: String::new() }));
        }
    }
    let (a, b) = row.split_once("⦄=").map(|(a, b)| (format!("{a}⦄"), b.to_string())).or_else(|| row.split_once("=⦃").map(|(a, b)| (format!("⦃{b}"), a.to_string())).filter(|x| sphere(&x.1).is_some()))?;
    let k = sphere(&b)?;
    let inner = a.trim().strip_prefix('⦃')?.strip_suffix('⦄')?;
    let (point, cond) = inner.split_once('∣')?;
    let mut parts: Vec<String> = split_outside(cond, '∧')?.into_iter().map(|p| p.text).collect();
    let bare = |t: &str| t.trim().strip_prefix('(').and_then(|t| t.strip_suffix(')')).filter(|t| t.contains('∈')).unwrap_or(t).to_string();
    let plain = |t: &str| t.chars().filter(|c| !c.is_whitespace()).collect::<String>();
    let at = parts.iter().position(|p| plain(&bare(p)).starts_with(&format!("{}∈", plain(point))));
    let set = at.map(|k| bare(&parts.remove(k))).and_then(|p| p.split_once('∈').map(|x| x.1.to_string()));
    let rest = parts.join("∧");
    if rest.is_empty() || rest.contains(['∣', '⦃']) {
        return None;
    }
    // p ∈ ℝ^n
    if let Some(v) = letter(point) {
        let kinds = base(&set?)?;
        if kinds.len() != k + 1 || kinds.contains(&true) || k < 3 {
            return None;
        }
        let v = crate::views::written(&v);
        return Some(format!("@forall({v}∈ℝ^({})) ({rest})⇔(@norm({v})=1)", k + 1));
    }
    let names: Vec<String> = tuple(point)?.iter().map(|p| letter(p).map(|v| crate::views::written(&v))).collect::<Option<_>>()?;
    let kinds = set.map_or(Some(vec![false; names.len()]), |s| base(&s))?;
    let n: usize = kinds.iter().map(|c| 1 + usize::from(*c)).sum();
    if kinds.len() != names.len() || n != k + 1 || k < 3 {
        return None;
    }
    let heads: String = names.iter().zip(&kinds).map(|(v, c)| format!("@forall({v}∈{}) ", if *c { 'ℂ' } else { 'ℝ' })).collect();
    Some(format!("{heads}({rest})⇔({})", squares(&names)))
}

/// 球面への所属・球面だけの行
fn sphere_row(row: &str, page: &Page) -> Option<Split> {
    if !page.open("S") {
        return None;
    }
    let named = |k: usize| NOTES.with(|n| n.borrow_mut().push(format!("{k} 次元の球面 S{}（ℝ{} の中の、原点からの距離が 1 の点の全体）", raised(k), raised(k + 1))));
    let Some((left, right)) = row.split_once('∈') else {
        return None;
    };
    let k = sphere(right)?;
    let Some(parts) = tuple(left) else {
        // 1 点を選ぶ p ∈ S² は、今までどおり
        let v = letter(left).filter(|v| k > 2 && page.open(v) && (v == "x" || coord_index(v).is_none()))?;
        named(k);
        if v != "x" {
            NOTES.with(|n| n.borrow_mut().push(format!("{} の成分を、座標にとりました", crate::expand::screen_name(&v))));
        }
        return Some((vec![format!("x∈ℝ^({})", k + 1)], "@norm(x)=1".into()));
    };
    let letters: Vec<Option<String>> = parts.iter().map(|p| letter(p).filter(|v| page.open(v))).collect();
    let (m, complex) = (parts.len(), 2 * parts.len() == k + 1);
    if letters.iter().any(Option::is_none) {
        // 値の決まった複素数の組: 等式が成り立つか
        return (complex && letters.iter().all(Option::is_none)).then(|| (Vec::new(), squares(&parts)));
    }
    let real_coordinates = letters.iter().flatten().all(|v| coord_index(v).is_some());
    if !complex && (m != k + 1 || real_coordinates) {
        return None;
    }
    named(k);
    let set = if complex { 'ℂ' } else { 'ℝ' };
    if complex {
        NOTES.with(|n| n.borrow_mut().push(format!("ℂ{} = ℝ{} と見ました", raised(m), raised(2 * m))));
    }
    Some((vec![format!("({})∈{set}^({m})", parts.join(","))], squares(&parts)))
}

/// `宣言, 条件` を分ける
fn condition(row: &str, page: &Page) -> Option<Split> {
    let parts = split_args(row).filter(|p| p.len() > 1)?;
    // 宣言を前に。球面への所属 (z,w) ∈ S³ は、宣言と条件に分ける
    let mut spheres = Vec::new();
    let mut heads = Vec::new();
    let mut tail = Vec::new();
    for p in parts {
        match p.text.split_once('∈').and_then(|(l, r)| Some((l, sphere(r).filter(|_| page.open("S"))?))) {
            Some((left, k)) if tuple(left).is_some() => {
                let (lines, cond) = sphere_row(&format!("{left}∈S^({k})"), page)?;
                heads.extend(lines);
                spheres.push(cond);
            }
            _ if p.text.contains('∈') => heads.push(p.text),
            _ => tail.push(p.text),
        }
    }
    let ball = !spheres.is_empty();
    let parts: Vec<crate::views::Arg> = heads.into_iter().chain(spheres).chain(tail).map(|text| crate::views::Arg { text, at: 0 }).collect();
    let mut lines = Vec::new();
    let mut at = 0;
    let mut vector = None;
    let mut plain = true;
    while let Some((left, right)) = parts.get(at).and_then(|p| p.text.split_once('∈')) {
        if let Some(v) = letter(left).filter(|v| page.open(v)) {
            let four = right.trim() == "{vec_H}";
            let kinds = if four { vec![false; 4] } else { base(right)? };
            if kinds.len() < 2 || vector.is_some() {
                return None;
            }
            if kinds.iter().all(|c| *c) {
                lines.push(parts[at].text.clone());
                plain = false;
            } else if kinds.iter().any(|c| *c) || v != "x" && coord_index(&v).is_some() {
                return None;
            } else {
                vector = Some((v, kinds.len(), four));
            }
        } else {
            let names: Vec<String> = tuple(left)?.iter().map(|p| letter(p)).collect::<Option<_>>()?;
            let kinds = base(right)?;
            if kinds.len() != names.len() || !names.iter().all(|n| page.open(n)) {
                return None;
            }
            // 座標だけの実数の組は、今までの読みがその読み
            plain &= !kinds.iter().any(|c| *c) && names.iter().all(|n| coord_index(n).is_some());
            lines.push(parts[at].text.clone());
        }
        at += 1;
    }
    let rest: Vec<&str> = parts[at..].iter().map(|p| p.text.as_str()).collect();
    if at == 0 || rest.is_empty() || rest.iter().any(|r| r.contains('∈') || !r.contains(['=', '<', '>', '≤', '≥', '≠'])) {
        return None;
    }
    let rest = rest.join(",");
    match vector {
        // x ∈ ℝ^n, … は numbered.rs が読む
        Some((v, _, false)) if v == "x" => None,
        Some((v, n, four)) => {
            if !lines.is_empty() || !page.open("x") {
                return None;
            }
            let now = renamed(&rest, &v)?;
            let face = crate::expand::screen_name(&v);
            NOTES.with(|t| t.borrow_mut().push(if four { format!("四元数 {face} = a + bi + cj + dk の (a, b, c, d) を、座標にとりました") } else { format!("{face} の成分を、座標にとりました") }));
            Some((vec![format!("x∈ℝ^({n})")], now))
        }
        None if plain && !ball => None,
        None => Some((lines, rest)),
    }
}

/// 別の行で $p\in\mathbb R^n$（$n\ge4$）・$q\in\mathbb H$ と宣言した文字だけの条件の行
fn apart(row: &str, page: &Page) -> Option<Split> {
    if row.contains('∈') || !row.contains("@norm") && !row.contains("abs(") || !row.contains(['=', '<', '>', '≤', '≥']) || !page.open("x") {
        return None;
    }
    let s = Scan::new(row)?;
    let (v, n, four) = page.lines.iter().find_map(|l| {
        let (left, right) = l.split_once('∈')?;
        let v = letter(left).filter(|v| page.open(v) && coord_index(v).is_none() && s.uses(v).next().is_some())?;
        let four = right.trim() == "{vec_H}";
        let kinds = if four { vec![false; 4] } else { base(right)? };
        (kinds.len() >= 4 && kinds.iter().all(|c| !c)).then_some((v, kinds.len(), four))
    })?;
    // ほかの決めていない文字があれば、図にならない
    if s.names().iter().any(|m| *m != v && page.open(m)) {
        return None;
    }
    let now = renamed(row, &v)?;
    let face = crate::expand::screen_name(&v);
    NOTES.with(|t| t.borrow_mut().push(if four { format!("四元数 {face} = a + bi + cj + dk の (a, b, c, d) を、座標にとりました") } else { format!("{face} の成分を、座標にとりました") }));
    Some((vec![format!("x∈ℝ^({n})")], now))
}
