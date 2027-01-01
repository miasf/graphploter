//! 数の宣言 $a,b\in\mathbb R$・$n\in\mathbb N$ の下の文
//!
//! `a∈ℝ` の行は「ℝ から 1 つ選んだ元」（`views/choice.rs`。はじめの値は 0）でもあるので、選んだ値だけを比べて
//! $(a+b)^2=a^2+b^2$ を「真」、$\forall k\in\mathbb R\ (k\ge0)$ を「真」と答えていた。
//!
//! - ∀・∃ が束縛した文字は、選んだ元の値にしない（どの集合でも）
//! - ℝ・ℚ・ℤ・ℕ の全体から選んだ文字を使う等式・不等式は、値の決まっていない文字の文として読む。それで決まらなければ、
//!   宣言の範囲を動く ∀ の文で調べる（[`asked`]）。範囲の行 $a>0$ は、その仮定
//! - 値だけの行 $c^2$・図の座標のある行 $y=ax$・区間や有限集合から選んだ元は、今までどおり選んだ値

use std::cell::RefCell;

use super::vectors::{coordinate, scalars, settles};
use crate::eval::Params;
use crate::generic::body::written;
use crate::generic::{left_name, Scan};
use crate::parser::{Rel, Tok};

thread_local! {
    /// 描く行で、選んだ元の値にしない文字
    static LOOSE: RefCell<Vec<String>> = const { RefCell::new(Vec::new()) };
    /// 描く行の文と、∀ を付けた文
    static ASKED: RefCell<Option<(String, String)>> = const { RefCell::new(None) };
}

/// 選んだ元の値にしない文字か
pub(crate) fn loose(name: &str) -> bool {
    LOOSE.with(|l| l.borrow().iter().any(|n| n == name))
}

/// 値の決まっていない文字の文として決まらなかったときに調べる、∀ の文
pub(crate) fn asked(source: &str) -> Option<String> {
    ASKED.with(|a| a.borrow().clone()).filter(|a| a.0 == source.trim()).map(|a| a.1)
}

/// 演算の頭 `@forall(k…)`・`@sum(k…)` が束縛する文字
fn bound(s: &Scan, only: impl Fn(&str) -> bool) -> Vec<String> {
    (2..s.len_tokens())
        .filter_map(|k| match (s.tok(k - 2), s.tok(k - 1), s.tok(k)) {
            (Some(Tok::Op(o)), Some(Tok::LParen), Some(Tok::Var(v))) if only(o) => Some(v.clone()),
            _ => None,
        })
        .collect()
}

/// 数の文字 `names` だけの範囲の行 $a>0$・$0<a<b$ の文
pub(super) fn ranges(lines: &[&str], own: &str, names: &[String]) -> Vec<String> {
    let range = |l: &&&str| {
        let Some(s) = Scan::new(l) else { return false };
        let used = s.names();
        !used.is_empty()
            && used.iter().all(|n| names.contains(n))
            && (0..s.len_tokens()).any(|k| matches!(s.tok(k), Some(Tok::Rel(_) | Tok::Sym('≠'))))
            && (0..s.len_tokens()).all(|k| match s.tok(k) {
                Some(Tok::Rel(r)) => *r != Rel::Eq,
                Some(Tok::Var(_) | Tok::Num(_) | Tok::Minus | Tok::Slash | Tok::LParen | Tok::RParen | Tok::Sym('≠') | Tok::Eof) => true,
                _ => false,
            })
    };
    lines.iter().filter(|l| l.trim() != own).filter(range).map(|l| l.trim().to_string()).collect()
}

/// 読む段が ∀ の文に直した後の行（$\varphi(2n)=\varphi(n)$ → `@forall(n∈ℕ) …`）が束縛する文字も、選んだ元の値にしない。
/// 直す前の文だけを見ていると、$n\in\mathbb N$ で選んだ $n=1$ だけを比べて「真」と答える
pub(crate) fn rebound(src: &str, rows: &[String]) {
    let Some(own) = rows.first().filter(|r| src.contains('∈') && r.contains('@')) else { return };
    let Some(s) = Scan::new(own.trim()) else { return };
    LOOSE.with(|l| {
        let mut l = l.borrow_mut();
        for n in bound(&s, |o| matches!(o, "forall" | "exists" | "unique")) {
            if !l.contains(&n) {
                l.push(n);
            }
        }
    });
}

/// 描く行を見て、選んだ元の値にしない文字と、∀ の文を決める
pub(crate) fn open(src: &str, rows: &[String], params: &Params) {
    // 定義だけでもう一度呼ばれたときは、覚えたまま
    let Some(own) = rows.first().map(|r| r.trim()) else { return };
    LOOSE.with(|l| l.borrow_mut().clear());
    ASKED.with(|a| a.take());
    if !src.contains('∈') {
        return;
    }
    let Some(s) = Scan::new(own) else { return };
    let quantified = bound(&s, |o| matches!(o, "forall" | "exists" | "unique"));
    LOOSE.with(|l| l.borrow_mut().extend(quantified.iter().cloned()));
    let lines: Vec<&str> = src.lines().map(str::trim).filter(|l| !l.is_empty()).collect();
    let settled = |n: &str| params.contains_key(n) || lines.iter().any(|l| settles(l, n));
    let numbers: Vec<(String, String)> = lines.iter().filter(|l| **l != own).flat_map(|l| scalars(l)).filter(|(n, _)| !settled(n) && !coordinate(n)).collect();
    let states = s.outside(|t| matches!(t, Tok::Rel(_) | Tok::Sym('≠' | '⇒' | '⇔' | '∧' | '∨' | '¬' | '∈' | '∉')));
    let defines = left_name(own).is_some_and(|n| settles(own, &n)) || !scalars(own).is_empty();
    if numbers.is_empty() || !states || defines || own.starts_with('@') && !quantified.is_empty() {
        return;
    }
    // 決めた関数・名前の右辺の文字まで
    let mut names = s.names();
    let mut k = 0;
    while k < names.len() {
        let name = names[k].clone();
        for l in lines.iter().filter(|l| **l != own && settles(l, &name)) {
            for n in Scan::new(l).map(|s| s.names()).unwrap_or_default() {
                if !names.contains(&n) && !coordinate(&n) {
                    names.push(n);
                }
            }
        }
        k += 1;
    }
    if s.names().iter().any(|n| coordinate(n) && !settled(n)) {
        return;
    }
    let used: Vec<(String, String)> = numbers.into_iter().filter(|(n, _)| names.contains(n)).collect();
    LOOSE.with(|l| l.borrow_mut().extend(used.iter().map(|u| u.0.clone())));
    let inner = bound(&s, |_| true);
    let direct: Vec<&(String, String)> = used.iter().filter(|(n, _)| s.uses(n).next().is_some() && !inner.contains(n)).collect();
    if direct.is_empty() {
        return;
    }
    let mut heads = String::new();
    for (n, set) in &direct {
        heads += &format!("@forall({}∈{set}) ", written(n));
    }
    let assumed = ranges(&lines, own, &direct.iter().map(|d| d.0.clone()).collect::<Vec<_>>());
    let text = if assumed.is_empty() { format!("{heads}({own})") } else { format!("{heads}(({})⇒({own}))", assumed.iter().map(|a| format!("({a})")).collect::<Vec<_>>().join("∧")) };
    ASKED.with(|a| *a.borrow_mut() = Some((own.to_string(), text)));
}
