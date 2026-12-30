//! 合同式と、余りの環の上の和・積（$\sum_{x\in\mathbb F_7^\times}\frac1x=0$）。分数 $\frac pq$ は、分母が法と互いに素なら $p\,q^{-1}$ と読む。
//!
//! - `mod((A)-(B),m)=0`（$A\equiv B\pmod m$）: 差が整数なら今までの道。整数でない分数のとき、前は小数の余りを比べて
//!   $\frac12\equiv3\pmod5$ を「偽」と答えた。分母が法と互いに素でなければ、合同式の意味が決まらない
//! - `@residue((L);m)`・`@residue((L);(R);m)`（web の residueRange.ts が作る）: 余りの環の中の値と等式。分数にならないもの
//!   （ガウス和）は、ふつうの和に戻す

use crate::exact::num::{self, Int, Rat};
use crate::scene::Scene;
use crate::views::{Row, Shaped};

/// 括弧の外の `at` で分ける
fn split(s: &str, at: char) -> Vec<&str> {
    let (mut depth, mut from, mut out) = (0, 0, Vec::new());
    for (k, c) in s.char_indices() {
        match c {
            '(' | '[' | '⦃' | '⟦' => depth += 1,
            ')' | ']' | '⦄' | '⟧' => depth -= 1,
            c if c == at && depth == 0 => {
                out.push(&s[from..k]);
                from = k + c.len_utf8();
            }
            _ => {}
        }
    }
    out.push(&s[from..]);
    out
}

/// 式の文の、分数としての値
fn fraction(row: &Row, text: &str) -> Option<Rat> {
    let e = crate::parser::parse_with(text, &crate::expand::names()).ok()?;
    let defs = crate::expand::current_defs();
    let t = crate::exact::with_work_limit(crate::exact::DEFAULT_WORK / 5, || crate::exact::convert::Converter::new(&defs, row.params).term(&e).ok()).0?;
    t.as_rat().cloned()
}

fn gcd(a: &Int, b: &Int) -> Int {
    let (mut a, mut b) = (a.clone(), b.clone());
    while b != Int::ZERO {
        (a, b) = (b.clone(), rest(&a, &b));
    }
    a
}

/// 0 以上の余り
fn rest(a: &Int, m: &Int) -> Int {
    let r = a.clone() % m.clone();
    if r < Int::ZERO { r + m.clone() } else { r }
}

/// 分数の、法 m の余り。分母が m と互いに素でなければ None
fn residue(v: &Rat, m: &Int) -> Option<Int> {
    let q = Int::from(v.denominator().clone());
    if gcd(&q, m) != Int::ONE {
        return None;
    }
    // 逆元（拡張した互除法）
    let (mut r0, mut r1, mut s0, mut s1) = (rest(&q, m), m.clone(), Int::ONE, Int::ZERO);
    while r1 != Int::ZERO {
        let k = r0.clone() / r1.clone();
        (r0, r1) = (r1.clone(), r0 - k.clone() * r1);
        (s0, s1) = (s1.clone(), s0 - k * s1);
    }
    Some(rest(&(v.numerator().clone() * s0), m))
}

fn told(row: &Row, kind: String) -> Shaped {
    crate::views::note_sliders(row.source, row.params);
    Shaped::Scene(Scene::new(kind))
}

/// 両辺（か値だけ）を法 m で
fn judged(row: &Row, l: &str, r: Option<&str>, m: &Int) -> Option<Shaped> {
    let (a, b) = (fraction(row, l)?, r.map_or(Some(Rat::ZERO), |r| fraction(row, r))?);
    let whole = |v: &Rat| num::as_int(v).is_some();
    let plain = whole(&a) && whole(&b);
    let (Some(p), Some(q)) = (residue(&a, m), residue(&b, m)) else {
        let v = if residue(&a, m).is_none() { &a } else { &b };
        return Some(told(row, format!("意味が決まりません（{v} の分母が、法 {m} と互いに素でないので、逆元がありません）")));
    };
    let how = if plain { String::new() } else { format!("。分数 p/q は、法 {m} の逆元で p·q⁻¹ と読む") };
    Some(match r {
        None => told(row, format!("法 {m} で {p}{how}")),
        Some(_) if p == q => told(row, format!("成り立つ（真）（両辺とも、法 {m} で {p}{how}）")),
        Some(_) => told(row, format!("成り立たない（偽）（法 {m} で、左 {p}、右 {q}{how}）")),
    })
}

pub(super) fn row(row: &Row) -> Option<Shaped> {
    let s = row.source.trim();
    let modulus = |t: &str| fraction(row, t).and_then(|m| num::as_int(&m)).filter(|m| *m > Int::ONE);
    if let Some(inside) = s.strip_prefix("@residue(").and_then(|s| s.strip_suffix(')')) {
        let parts = split(inside, ';');
        let (m, sides) = parts.split_last()?;
        let left = *sides.first()?;
        let r = sides.get(1).copied();
        return judged(row, left, r, &modulus(m)?).or_else(|| Some(Shaped::Rewrite(r.map_or(left.to_string(), |r| format!("{left}={r}")))));
    }
    if let Some((l, r, m)) = s.strip_prefix("mod(").and_then(|s| s.strip_suffix(")=0")).and_then(|inside| congruent(row, inside)) {
        return judged(row, l, Some(r), &m);
    }
    within(row)
}

/// 合同式の中身 `(L)-(R),m` の両辺と法。差が整数でない分数で、法が 2 以上の整数のときだけ
fn congruent<'a>(row: &Row, inside: &'a str) -> Option<(&'a str, &'a str, Int)> {
    let [d, m] = split(inside, ',')[..] else { return None };
    let sides = split(d.trim(), '-');
    let (l, r) = (sides.first()?.trim(), sides.get(1)?.trim());
    if sides.len() != 2 || !l.starts_with('(') || !r.starts_with('(') {
        return None;
    }
    // 差が整数なら、今までの道（小数の 0.5 ≡ 1.5 も）
    let v = fraction(row, d)?;
    if num::as_int(&v).is_some() {
        return None;
    }
    Some((l, r, fraction(row, m).and_then(|m| num::as_int(&m)).filter(|m| *m > Int::ONE)?))
}

/// 文の中の合同式（$\frac12\not\equiv3\pmod5$・$\frac12\equiv3\pmod5\land\cdots$・$\lnot(\cdots)$）。1 つだけの行と同じ読みになるように、
/// 分数の両辺を余りに替えてから、ふつうの文として読む（小数の余りを比べると、真偽が逆になる）
fn within(row: &Row) -> Option<Shaped> {
    const HEAD: &str = "mod(";
    let s = row.source.trim();
    let (mut out, mut rest, mut changed) = (String::new(), s, false);
    while let Some(k) = rest.find(HEAD) {
        let open = k + HEAD.len() - 1;
        let end = open + crate::views::set_of_sets::round(&rest[open..])?;
        let after = rest[end + 1..].trim_start();
        let zero = after.strip_prefix(['=', '≠']).map(str::trim_start).and_then(|t| t.strip_prefix('0'));
        let own = !rest[..k].ends_with(|c: char| c.is_alphanumeric() || c == '_') && zero.is_some_and(|t| !t.starts_with(|c: char| c.is_alphanumeric() || "._^!+-*/(".contains(c)));
        match congruent(row, &rest[open + 1..end]).filter(|_| own) {
            Some((l, r, m)) => {
                let (a, b) = (fraction(row, l)?, fraction(row, r)?);
                let (Some(p), Some(q)) = (residue(&a, &m), residue(&b, &m)) else {
                    let v = if residue(&a, &m).is_none() { a } else { b };
                    return Some(told(row, format!("意味が決まりません（{v} の分母が、法 {m} と互いに素でないので、逆元がありません）")));
                };
                out.push_str(&format!("{}{HEAD}({p})-({q}),{m})", &rest[..k]));
                rest = &rest[end + 1..];
                changed = true;
            }
            None => {
                out.push_str(&rest[..=open]);
                rest = &rest[open + 1..];
            }
        }
    }
    if !changed {
        return None;
    }
    crate::expand::add_note("分数 p/q の合同は、法の中の逆元で p·q⁻¹ と読みました");
    Some(Shaped::Rewrite(out + rest))
}
