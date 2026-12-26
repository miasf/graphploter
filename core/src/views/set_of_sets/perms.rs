//! 集合の要素としての置換: $\{\{\sigma,\sigma\circ(i\ i+1)\}\mid\sigma\in S_4,\ 1\le i<4\}$・$\{(\sigma,\tau)\in S_3^2\mid\sigma\circ\tau=\tau\circ\sigma\}$。
//!
//! 置換だけの行・置換の集合 $\{\sigma\in S_4\mid\dots\}$ は `textbook/permutations.rs` が番号の式に直す。ここは、置換を**組・集合の中の元**に
//! 使う行だけを受ける（番号の式では、組の中の置換と数を見分けられない）。
//!
//! - 積は右から順に使う（$\sigma\circ\tau$・$\sigma\tau$。`textbook/permutations.rs` と同じ）
//! - 巡回の中の番号は式でよい（$(i\ i{+}1)$・$(i\ j)$・$(i,i+1)$）。同じ番号が 2 度出たら、誤りとして断る
//! - 条件では $\sigma(1)$・$\operatorname{sgn}(\sigma)$ を数として使える（[`super::read`] の数の比べ）

use std::cell::RefCell;

use super::read::{number, Env, Number};
use super::value::{Item, Set};
use super::{bare, matching, name_of, outside, split};
use crate::generic::Scan;
use crate::parser::{Constant, Tok};
use crate::permutation as group;

/// 置換の式
#[derive(Debug)]
pub(super) enum Perm {
    Known(Vec<usize>),
    Var(String),
    Cycle(Vec<Number>),
    Product(Vec<Perm>),
    Power(Box<Perm>, i64),
}

/// 巡回・番号に書ける、いちばん大きい番号（これより大きい番号の置換は、並びを持てない）
const LARGEST: f64 = 1e6;

thread_local! {
    /// 読んでいる間だけ、置換と決まっている文字
    static MOVING: RefCell<Vec<String>> = const { RefCell::new(Vec::new()) };
}

/// `letters` を置換の文字とみなして `f` をする
pub(super) fn with<T>(letters: &[String], f: impl FnOnce() -> T) -> T {
    let before = MOVING.with(|l| l.borrow().len());
    MOVING.with(|l| l.borrow_mut().extend_from_slice(letters));
    let out = f();
    MOVING.with(|l| l.borrow_mut().truncate(before));
    out
}

fn moving(name: &str) -> bool {
    MOVING.with(|l| l.borrow().iter().any(|n| n == name))
}

/// 対称群 `S_4`・`S_(n)`・`{frak_S}_3` の文なら、n（整数でなければ誤り）。同じ名前を利用者が決めていれば None
pub(super) fn symmetric(text: &str) -> Option<Result<usize, String>> {
    let t = bare(text);
    let (head, size) = t.rsplit_once('_')?;
    let name = ["S", "{frak_S}"].into_iter().find(|n| *n == head)?;

    let size = size.trim();
    let size = if size.starts_with('(') && matching(size) == Some(size.len() - 1) { size[1..size.len() - 1].trim() } else { size };
    let letter = name_of(size);
    if size.is_empty() || !(size.chars().all(|c| c.is_ascii_digit()) || letter.is_some()) {
        return None;
    }
    let sliders = crate::expand::sliders();
    if sliders.contains_key(name) || sliders.contains_key(&format!("{name}{size}")) {
        return None;
    }
    // S_x は切り口の族など。S_n = … の行があれば、その項
    if letter.as_deref().is_some_and(|n| matches!(n, "x" | "y" | "z" | "w" | "t" | "u" | "v")) || super::rows(|rows| rows.iter().any(|l| l.split_once('=').is_some_and(|(h, _)| h.trim() == t || h.trim_start().starts_with(&format!("{name}_("))))) {
        return None;
    }
    let v = match size.parse::<f64>() {
        Ok(v) => v,
        Err(_) => match letter.as_ref().and_then(|n| sliders.get(n)) {
            Some(v) => v.re,
            None => return Some(Err(format!("対称群 S_{size} の {size} の値が決まっていません（スライダー {size} = 3 を足すか、S_3 のように数で書いてください）"))),
        },
    };
    Some(if v.fract() != 0.0 || !(1.0..=group::MAX as f64).contains(&v) {
        Err(format!("対称群 S_n の n は、1 から {} までの整数にしてください（今は {v}）", group::MAX))
    } else {
        crate::views::note_sliders(size, &sliders);
        Ok(v as usize)
    })
}

/// 置換の集合の文か: 対称群か、置換の集合に付けた名前 $V=S_4$・$A=\{\sigma\in S_4\mid\dots\}$
pub(super) fn is_group(text: &str) -> bool {
    symmetric(text).is_some() || named(text).is_some()
}

/// 置換の集合に付けた名前なら、n と、書き直した右辺（番号の集合の文。`textbook/permutations.rs`）
pub(super) fn named(text: &str) -> Option<(usize, String)> {
    let name = name_of(bare(text))?;
    super::rows(|rows| {
        rows.iter().find_map(|l| {
            let (h, right) = l.split_once('=')?;
            (name_of(h)? == name).then_some(())?;
            crate::textbook::permutations::set_of(l).map(|n| (n, right.trim().to_string()))
        })
    })
}

/// 名前を付けた集合の右辺が、$S_n$ の全部か（$V=S_n$。元を並べずに、1 つずつ動かせる）
pub(super) fn whole(n: usize, right: &str) -> bool {
    crate::parser::parse_set(right, &crate::expand::names()).is_ok_and(|s| crate::views::permutation::whole(&s, n))
}

/// 名前を付けた置換の集合の値
pub(super) fn collected(n: usize, right: &str) -> Result<Set, String> {
    let wrong = || "置換の集合の元を並べられません".to_string();
    let set = crate::parser::parse_set(right, &crate::expand::names()).map_err(|_| wrong())?;
    crate::views::note_sliders(right, &crate::expand::sliders());
    let ranks = crate::value_logic::finite::whole_numbers(&set, &crate::expand::sliders()).ok_or_else(wrong)?;
    ranks.iter().map(|r| group::unrank(n, u64::try_from(*r).ok()?).map(Item::perm)).collect::<Option<Vec<_>>>().map(Set::of).ok_or_else(wrong)
}

/// 名前を付けた置換 `rho=(1 2 3)` の値
fn constant(name: &str) -> Option<Vec<usize>> {
    super::rows(|rows| rows.iter().find_map(|l| crate::textbook::permutations::constant_of(l).filter(|c| c.0 == name).map(|c| c.1)))
}

/// 空白か、カンマで分けた巡回の中身（番号が 2 つ以上）
fn ring(s: &Scan, open: usize, close: usize) -> Option<Vec<String>> {
    let inner = s.chars(s.end(open), s.start(close));
    let parts = split(&inner, |c| c == ',');
    if parts.len() > 1 {
        return Some(parts.into_iter().map(String::from).collect());
    }
    let sign = |k: usize| matches!(s.tok(k), Some(Tok::Plus | Tok::Minus | Tok::Star));
    let mut out = Vec::new();
    let mut from = open + 1;
    for k in open + 2..close {
        if s.start(k) > s.end(k - 1) && !sign(k) && !sign(k - 1) && s.around(k).len() == s.around(open + 1).len() {
            out.push(s.chars(s.start(from), s.end(k - 1)));
            from = k;
        }
    }
    out.push(s.chars(s.start(from), s.end(close - 1)));
    (out.len() > 1).then_some(out)
}

/// 番号に使える字だけか（置換の文字・∘ が入っていれば、巡回でなく置換の積）
fn numeric(s: &Scan, open: usize, close: usize) -> bool {
    (open + 1..close).all(|k| !identity(s, k) && match s.tok(k) {
        Some(Tok::Var(v)) => !moving(v) && v != "id" && constant(v).is_none(),
        Some(Tok::Num(_) | Tok::Const(Constant::I) | Tok::Plus | Tok::Minus | Tok::Star | Tok::Comma | Tok::LParen | Tok::RParen) => true,
        _ => false,
    })
}

/// 文の全体が置換の式なら読む: 置換の文字・`id`・巡回の書き方と、その積・べき。置換と決められない形なら None
pub(super) fn read(text: &str, scope: &[String], depth: usize) -> Option<Result<Perm, String>> {
    // 早い帰り道
    if !text.contains(['∘', '(']) && name_of(text).is_none() && !MOVING.with(|m| m.borrow().iter().any(|n| text.contains(n.as_str()))) {
        return None;
    }
    if !outside(text, |c| "∪∩∖△×∈⊆⊂=≠<>≤≥∣,;+∧∨¬⇒⇔".contains(c)).is_empty() {
        return None;
    }
    let s = Scan::new(text)?;
    let (p, end) = match product(&s, 0, s.len_tokens(), scope, depth)? {
        Ok(p) => p,
        Err(e) => return Some(Err(e)),
    };
    // それだけのカンマの並び (a, b) は、巡回でなく組
    let pair = matches!(p, Perm::Cycle(_)) && parts(text).is_some();
    (end == s.len_tokens() && !pair).then_some(Ok(p))
}

/// 字句 `k` から、続けて書いた `id` か
fn identity(s: &Scan, k: usize) -> bool {
    s.tok(k) == Some(&Tok::Const(Constant::I)) && matches!(s.tok(k + 1), Some(Tok::Var(d)) if d == "d") && s.end(k) == s.start(k + 1)
}

type Part = Option<Result<(Perm, usize), String>>;

fn product(s: &Scan, from: usize, to: usize, scope: &[String], depth: usize) -> Part {
    let mut out = Vec::new();
    let mut k = from;
    while k < to {
        if !out.is_empty() && matches!(s.tok(k), Some(Tok::Compose | Tok::Star)) {
            k += 1;
        }
        let (p, next) = match atom(s, k, scope, depth)? {
            Ok(p) => p,
            Err(e) => return Some(Err(e)),
        };
        out.push(p);
        k = next;
    }
    match out.len() {
        0 => None,
        1 => Some(Ok((out.remove(0), k))),
        _ => Some(Ok((Perm::Product(out), k))),
    }
}

fn atom(s: &Scan, k: usize, scope: &[String], depth: usize) -> Part {
    let (mut p, mut next) = match s.tok(k)? {
        Tok::Var(v) if scope.contains(v) => (moving(v).then(|| Perm::Var(v.clone()))?, k + 1),
        Tok::Var(v) if v == "id" && !crate::expand::sliders().contains_key("id") && !crate::expand::is_defined("id") => (Perm::Known(Vec::new()), k + 1),
        // 定義の無い id は、字句では i と d に分かれる
        Tok::Const(Constant::I) if identity(s, k) => (Perm::Known(Vec::new()), k + 2),
        Tok::Var(v) => {
            let p = constant(v)?;
            crate::expand::note_used(v);
            (Perm::Known(p), k + 1)
        }
        Tok::LParen => {
            let end = s.close(k)?;
            if numeric(s, k, end) {
                let parts = ring(s, k, end)?;
                let read: Result<Vec<Number>, String> = parts.iter().map(|t| number(t, scope, depth)).collect();
                match read {
                    Ok(v) => (Perm::Cycle(v), end + 1),
                    Err(e) => return Some(Err(e)),
                }
            } else {
                match product(s, k + 1, end, scope, depth)? {
                    Ok((p, _)) => (p, end + 1),
                    Err(e) => return Some(Err(e)),
                }
            }
        }
        _ => return None,
    };
    while s.tok(next) == Some(&Tok::Caret) && s.tok(next + 1) == Some(&Tok::LParen) {
        let end = s.close(next + 1)?;
        let power: i64 = s.chars(s.end(next + 1), s.start(end)).trim().replace('−', "-").parse().ok()?;
        p = Perm::Power(Box::new(p), power);
        next = end + 1;
    }
    Some(Ok((p, next)))
}

fn extended(p: &[usize], n: usize) -> Vec<usize> {
    p.iter().copied().chain(p.len() + 1..=n.max(p.len())).collect()
}

impl Perm {
    pub(super) fn value(&self, env: &mut Env) -> Result<Vec<usize>, String> {
        Ok(match self {
            Perm::Known(p) => p.clone(),
            Perm::Var(n) => match env.iter().rev().find(|e| e.0 == *n).map(|e| &e.1) {
                Some(Item::Perm(p)) => p.to_vec(),
                Some(i) => return Err(format!("{} は {} なので、置換としては使えません", crate::expand::screen_name(n), i.text())),
                None => return Err(format!("{n} の値が決まっていません")),
            },
            Perm::Cycle(v) => {
                let mut ring = Vec::with_capacity(v.len());
                for n in v {
                    let k = n.value(env)?;
                    if k.fract() != 0.0 || !(1.0..=LARGEST).contains(&k) {
                        return Err(format!("巡回置換の番号は、1 以上の整数にしてください（{} になっています）", crate::equation::format_number(k)));
                    }
                    ring.push(k as usize);
                }
                if let Some(k) = (0..ring.len()).find(|k| ring[..*k].contains(&ring[*k])) {
                    return Err(format!("巡回置換 ({}) に、番号 {} が 2 度出てきます", ring.iter().map(ToString::to_string).collect::<Vec<_>>().join(" "), ring[k]));
                }
                let mut out: Vec<usize> = (1..=ring.iter().copied().max().unwrap_or(0)).collect();
                (0..ring.len()).for_each(|k| out[ring[k] - 1] = ring[(k + 1) % ring.len()]);
                out
            }
            Perm::Product(v) => {
                let mut out: Vec<usize> = Vec::new();
                for p in v {
                    let p = p.value(env)?;
                    let n = out.len().max(p.len());
                    out = group::compose(&extended(&out, n), &extended(&p, n));
                }
                out
            }
            Perm::Power(p, k) => group::power(&p.value(env)?, *k),
        })
    }
}

/// `σ` の `k` での値
pub(super) fn apply(p: &[usize], k: f64) -> Result<f64, String> {
    if k.fract() != 0.0 || !(1.0..=LARGEST).contains(&k) {
        return Err(format!("置換に入れる番号は、1 以上の整数にしてください（{} になっています）", crate::equation::format_number(k)));
    }
    Ok(p.get(k as usize - 1).copied().unwrap_or(k as usize) as f64)
}

pub(super) fn sign(p: &[usize]) -> f64 {
    if group::inversions(p) % 2 == 0 { 1.0 } else { -1.0 }
}

/// 数の式の中の、置換の値 `sigma (1)`・`sigma ^(-1)(2)`・`sign (sigma)` の、始まりと終わり（字の位置）・置換の文・入れる番号の文
pub(super) fn called(text: &str) -> Option<(usize, usize, String, Option<String>)> {
    if MOVING.with(|m| m.borrow().is_empty()) {
        return None;
    }
    let s = Scan::new(text)?;
    for k in 0..s.len_tokens() {
        if s.tok(k) == Some(&Tok::Func(crate::functions::Func::Sign)) {
            let wrapped = s.tok(k + 1) == Some(&Tok::LParen);
            let end = if wrapped { s.close(k + 1)? } else { k + 1 };
            let inner = if wrapped { s.chars(s.end(k + 1), s.start(end)) } else { s.chars(s.start(end), s.end(end)) };
            // 数の符号 sign(a−b) は、そのまま
            if (k + 1..=end).any(|j| matches!(s.tok(j), Some(Tok::Var(v)) if moving(v))) && !inner.contains(['+', '-']) {
                return Some((s.start(k), s.end(end), inner, None));
            }
            continue;
        }
        let Some(Tok::Var(v)) = s.tok(k) else { continue };
        if !moving(v) {
            continue;
        }
        let mut open = k + 1;
        while s.tok(open) == Some(&Tok::Caret) && s.tok(open + 1) == Some(&Tok::LParen) {
            open = s.close(open + 1)? + 1;
        }
        if s.tok(open) != Some(&Tok::LParen) {
            continue;
        }
        let end = s.close(open)?;
        // σ (i i+1)・σ (1 2) は、値でなく巡回との積
        if ring(&s, open, end).is_some() || !numeric(&s, open, end) {
            continue;
        }
        return Some((s.start(k), s.end(end), s.chars(s.start(k), s.end(open - 1)), Some(s.chars(s.end(open), s.start(end)))));
    }
    None
}

/// 空白で区切った番号の巡回 `(1 2)` か、`id` か（ほかの書き方と紛れない、置換だけの文）
pub(super) fn written(text: &str) -> bool {
    let t = text.trim();
    let ring = |t: &str| {
        let body = t.strip_prefix('(').and_then(|t| t.strip_suffix(')')).unwrap_or("");
        let parts: Vec<&str> = body.split_whitespace().collect();
        parts.len() > 1 && parts.iter().all(|p| p.chars().all(|c| c.is_ascii_digit()))
    };
    t == "id" && !crate::expand::sliders().contains_key("id") && !crate::expand::is_defined("id") || t.contains('(') && t.split_inclusive(')').all(|p| ring(p.trim_start_matches([' ', '∘'])))
}

/// 組 `(a,b)`・並べた集合 `⦃a,b⦄` の成分の文（成分が 2 つ以上）
pub(super) fn parts(text: &str) -> Option<Vec<&str>> {
    let t = text.trim();
    let inner = super::braced(t).or_else(|| (t.starts_with('(') && matching(t) == Some(t.len() - 1)).then(|| &t[1..t.len() - 1]))?;
    if !outside(inner, |c| c == '∣').is_empty() {
        return None;
    }
    let parts = split(inner, |c| c == ',');
    (parts.len() > 1).then_some(parts)
}

/// `cond` の条件で、`over` に当たる集合を動く文字: `sigma , tau∈S_3`・`(sigma,tau)∈S_3×S_3`
pub(super) fn letters_over(conds: &[&str], over: &dyn Fn(&str) -> bool) -> Vec<String> {
    let mut out = Vec::new();
    let mut waiting: Vec<String> = Vec::new();
    for c in conds.iter().flat_map(|c| super::read::conjuncts(c)) {
        let at = outside(c, |c| super::RELATIONS.contains(&c) || "<>≤≥".contains(c));
        match (at.as_slice(), name_of(c)) {
            ([], Some(n)) => waiting.push(n),
            ([(k, '∈')], _) => {
                let left = &c[..*k];
                let right = super::read::factors(&c[k + '∈'.len_utf8()..]);
                let names: Option<Vec<String>> = match parts(left) {
                    Some(v) => v.into_iter().map(name_of).collect(),
                    None => name_of(left).map(|n| waiting.drain(..).chain([n]).collect()),
                };
                let Some(names) = names else { continue };
                for (i, n) in names.into_iter().enumerate() {
                    if right.get(if right.len() == 1 { 0 } else { i }).is_some_and(|r| over(r)) {
                        out.push(n);
                    }
                }
                waiting.clear();
            }
            _ => waiting.clear(),
        }
    }
    out
}

/// 頭が、置換を成分に持つ組・並べた集合か（`letters` は置換の文字）
fn composed(head: &str, letters: &[String]) -> bool {
    parts(head).is_some_and(|v| with(letters, || v.iter().any(|p| name_of(p).is_some_and(|n| letters.contains(&n)) || read(p, letters, 0).is_some_and(|r| !matches!(r, Ok(Perm::Known(_)))))))
}

/// 内包 `{頭 ∣ 条件}` の頭が、置換を成分に持つ組・並べた集合か
pub(super) fn heads(head: &str, cond: &str, group: &dyn Fn(&str) -> bool) -> bool {
    // {(σ,τ) ∈ S_3² ∣ …} の頭の条件
    let bound = outside(head, |c| c == '∈');
    let own = bound.first().map_or(head, |b| &head[..b.0]);
    let conds: Vec<&str> = if bound.is_empty() { vec![cond] } else { vec![head, cond] };
    composed(own, &letters_over(&conds, group))
}

/// 組か集合の中に置換を書いた行か（`textbook/permutations.rs` が、番号の式に直さずに残す）:
/// $\{(\sigma,\tau)\mid\sigma,\tau\in S_3,\dots\}$・$(\mathrm{id},(1\ 2))\in E$。`group` は、文が置換の集合か
pub(crate) fn inside(line: &str, group: &dyn Fn(&str) -> bool) -> bool {
    let mut rest = line;
    while let Some(k) = rest.find('⦃') {
        let t = &rest[k..];
        let Some(end) = matching(t) else { return false };
        if let [head, cond] = split(&t['⦃'.len_utf8()..end], |c| c == '∣').as_slice() {
            if heads(head, cond, group) {
                return true;
            }
        }
        rest = &t['⦃'.len_utf8()..];
    }
    // 主張 (id, (1 2)) ∈ E・{id, (1 2)} ∈ E
    let at = outside(line, |c| super::RELATIONS.contains(&c));
    matches!(at.as_slice(), [(_, '∈' | '∉')]) && parts(&line[..at[0].0]).is_some_and(|v| v.iter().all(|p| written(p)))
}
