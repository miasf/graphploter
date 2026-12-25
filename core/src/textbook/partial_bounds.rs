//! 終わりが束縛の文字の $\bigcap_{n=1}^{N}U_n$・$\bigcup_{n=1}^{N}U_n$（$\forall N\in\mathbb N$ の中。文書 42 の ST9）を、端の番号の区間 1 つに。
//!
//! 区間の端が $n$ の分数式で、どの $n$ でも同じ向きに動くと係数だけで示せるとき（[`Ratio::positive`]）:
//! ⋂ は左端のいちばん大きいものと右端のいちばん小さいもの（どちらも、初めか終わりの番号）、⋃ は縮む・広がる族だけ、いちばん広い 1 つ。
//! ∅・ほかの区間との関係と所属は、端の大小の文に直す（空でないことが要る所は、係数だけで示せるときだけ）。示せなければ何もしない

use super::index_sets::{first, interval, put, Ratio};
use super::{Read, Sheet};
use crate::parser::Expr;
use crate::views::set_of_sets::{bare, matching, outside, split};

/// 端 1 つ（None は ∞）と、含まないか
type End = (Option<Ratio>, bool);

struct Span {
    lo: End,
    hi: End,
}

fn read_end(e: &(Expr, bool)) -> Option<End> {
    match e.0.infinity_sign() {
        Some(_) => Some((None, true)),
        None => Some((Some(Ratio::of(&e.0)?), e.1)),
    }
}

/// 族の 1 つ・区間（`{U_N}` は `U_(N)` の略）
fn span(text: &str, sheet: &Sheet) -> Option<Span> {
    let t = bare(text);
    let short = t.strip_prefix('{').and_then(|t| t.strip_suffix('}')).and_then(|t| t.split_once('_'));
    let t = short.map_or(t.to_string(), |(a, b)| format!("{a}_({b})"));
    let [lo, hi] = interval(&t, &sheet.lines)?;
    Some(Span { lo: read_end(&lo)?, hi: read_end(&hi)? })
}

fn always(_: &str) -> i64 {
    1
}

/// 番号が 1 つ進んだときの動き: 増える（1）・動かない（0）・減る（−1）
fn way(r: &Option<Ratio>, n: &str) -> Option<i8> {
    let Some(r) = r else { return Some(0) };
    let (up, down) = (r.next(n).sub(r), r.sub(&r.next(n)));
    if up.is_zero() {
        Some(0)
    } else if up.positive(&always, false) {
        Some(1)
    } else {
        down.positive(&always, false).then_some(-1)
    }
}

/// `n` が `low` から `last`（束縛の文字）までの ⋂・⋃
fn joined(union: bool, s: Span, n: &str, low: i64, last: &str) -> Option<Span> {
    let (a, b) = (way(&s.lo.0, n)?, way(&s.hi.0, n)?);
    if union && !(a >= 0 && b <= 0 || a <= 0 && b >= 0) {
        return None;
    }
    // ⋂: 左端は大きい方、右端は小さい方。⋃ は逆
    let pick = |e: End, at_last: bool| (e.0.map(|r| if at_last { r.renamed(n, last) } else { r.put(n, low) }), e.1);
    Some(if union { Span { lo: pick(s.lo, a < 0), hi: pick(s.hi, b > 0) } } else { Span { lo: pick(s.lo, a > 0), hi: pick(s.hi, b < 0) } })
}

impl Span {
    fn text(&self) -> String {
        let end = |e: &End, inf: &str| e.0.as_ref().map_or(inf.to_string(), Ratio::text);
        format!("⦃x∣x∈({}{},{}{})⦄", if self.lo.1 { "(" } else { "[" }, end(&self.lo, "-∞"), end(&self.hi, "∞"), if self.hi.1 { ")" } else { "]" })
    }

    /// 空でない条件
    fn filled(&self) -> String {
        match (&self.lo.0, &self.hi.0) {
            (Some(a), Some(b)) => format!("{}{}{}", a.text(), if self.lo.1 || self.hi.1 { "<" } else { "<=" }, b.text()),
            _ => "0<1".into(),
        }
    }

    /// どの番号でも空でないと、係数だけで示せるか
    fn surely(&self) -> bool {
        match (&self.lo.0, &self.hi.0) {
            (Some(a), Some(b)) => b.sub(a).positive(&always, self.lo.1 || self.hi.1),
            _ => true,
        }
    }

    /// 空でない self が o に入る条件
    fn within(&self, o: &Span) -> String {
        let side = |a: &End, b: &End, low: bool| match (&a.0, &b.0) {
            (_, None) => "0<1".to_string(),
            (None, Some(_)) => "0>1".to_string(),
            (Some(p), Some(q)) => {
                let (small, large) = if low { (q, p) } else { (p, q) };
                format!("{}{}{}", small.text(), if b.1 && !a.1 { "<" } else { "<=" }, large.text())
            }
        };
        format!("({}∧{})", side(&self.lo, &o.lo, true), side(&self.hi, &o.hi, false))
    }

    /// 点が入る条件
    fn has(&self, p: &str) -> String {
        let lo = self.lo.0.as_ref().map(|r| format!("{}{}({p})", r.text(), if self.lo.1 { "<" } else { "<=" }));
        let hi = self.hi.0.as_ref().map(|r| format!("({p}){}{}", if self.hi.1 { "<" } else { "<=" }, r.text()));
        let v: Vec<String> = lo.into_iter().chain(hi).collect();
        if v.is_empty() { "0<1".into() } else { format!("({})", v.join("∧")) }
    }
}

/// 関係 1 つの文を、端の大小に
fn related(text: &str, big: &Span, at: (usize, usize), sheet: &Sheet) -> Option<String> {
    let marks = outside(text, |c| "=≠⊆⊂⊇⊃⊈⊄∈∉∧∨⇒⇔<>≤≥".contains(c));
    let [(k, sign)] = marks[..] else { return None };
    let (l, r) = (&text[..k], &text[k + sign.len_utf8()..]);
    let own_left = at.1 <= k;
    let (own, other) = if own_left { (l, r) } else { (r, l) };
    let written = &text[at.0..at.1];
    if bare(own).trim() != bare(written).trim() {
        return None;
    }
    let not = |t: String| format!("¬({t})");
    if matches!(sign, '∈' | '∉') {
        let t = (!own_left).then(|| big.has(other.trim()))?;
        return Some(if sign == '∈' { t } else { not(t) });
    }
    if bare(other) == "∅" {
        return match sign {
            '=' => Some(not(big.filled())),
            '≠' => Some(big.filled()),
            _ => None,
        };
    }
    let o = span(other, sheet).filter(|o| o.surely() && big.surely())?;
    let (a, b) = if own_left { (big, &o) } else { (&o, big) };
    let same = || format!("({}∧{})", a.within(b), b.within(a));
    match sign {
        '=' => Some(same()),
        '≠' => Some(not(same())),
        '⊆' | '⊂' => Some(a.within(b)),
        '⊇' | '⊃' => Some(b.within(a)),
        '⊈' | '⊄' => Some(not(a.within(b))),
        _ => None,
    }
}

pub(super) fn read(line: &str, sheet: &Sheet, notes: &mut Vec<String>) -> Read {
    if !(line.starts_with("@forall(") || line.starts_with("@exists(")) || !line.contains("@big") {
        return Ok(None);
    }
    // 頭の ∀N∈ℕ
    let open = "@forall".len();
    let Some(end) = matching(&line[open..]).map(|e| open + e) else { return Ok(None) };
    let Some((names, "ℕ")) = line[open + 1..end].split_once('∈').map(|(a, b)| (a, b.trim())) else { return Ok(None) };
    let names: Vec<&str> = split(names, |c| c == ',');
    let body = line[end + 1..].trim();
    let Some(b) = first(body, 0) else { return Ok(None) };
    let parts: Vec<&str> = b.range.split("<=").map(str::trim).collect();
    let [low, letter, last] = parts[..] else { return Ok(None) };
    let (true, Some(last)) = (letter == b.letter, names.iter().find(|n| **n == last)) else { return Ok(None) };
    // 番号の範囲が空になる N があるなら、⋂ は決まらない
    let Some(low) = low.parse::<i64>().ok().filter(|k| *k == 1) else { return Ok(None) };
    let Some(all) = span(b.body, sheet).and_then(|s| joined(b.union, s, b.letter, low, last)) else {
        return Err(format!("{last} までの{}は、区間の端が {} の分数式で、いつも同じ向きに動くと示せるときだけ計算できます", if b.union { "⋃" } else { "⋂" }, b.letter));
    };
    let new = related(body, &all, (b.from, b.to), sheet).unwrap_or_else(|| format!("{}{}{}", &body[..b.from], all.text(), &body[b.to..]));
    if put(&new, b.letter, "1").is_none() {
        return Ok(None);
    }
    notes.push(format!("{last} までの{}は、端の番号（{low} か {last}）だけで決まる区間", if b.union { "⋃" } else { "⋂" }));
    Ok(Some(format!("{} {new}", &line[..end + 1])))
}
