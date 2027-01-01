//! 要素の個数を条件にした、中身を決めていない有限集合の文: $\lvert A\rvert=3,\ \lvert B\rvert=4,\ A\cap B=\emptyset$ の下の
//! $\lvert A\cup B\rvert=7$・$n(A\cup B)$。
//!
//! 集合 $k$ 個の区画（$2^k$ 個）の個数を、0 以上の整数の文字にする。条件は区画の個数の 1 次の等式なので、聞かれた式の最小・最大は
//! 基底解（0 でない文字が等式の数だけの解）で決まる。最小と最大が同じなら値が 1 つに決まる。外れる整数の解があれば、それが反例。
//! 整数でない解しか見つからなければ何も言わない。
//!
//! - 条件に使えるのは、個数の等式と、$=$・$\subset$ の集合の等式・包含だけ。同じ集合のほかの条件があれば読まない
//! - 全体集合は $U$（$\Omega$）と書いたものだけ。補集合は、$U$ のある行だけ

use super::told;
use crate::textbook::Sheet;
use crate::views::set_of_sets::{bare, matching, split};

/// 区画の数（$k\le3$）
const MOST: usize = 3;
/// 条件の無い向きの端に置く、仮の大きい個数
const FAR: i128 = 1_000_000;

/// 区画の集まり（ビットごとに 1 つの区画。区画 m は、ビット j が立つとき j 番目の集合の中）
type Cells = u32;

struct Room {
    names: Vec<String>,
    /// 全体集合 U のある行か
    whole: bool,
}

impl Room {
    fn all(&self) -> Cells {
        ((1u64 << (1 << self.names.len())) - 1) as Cells
    }

    /// 集合の式の区画
    fn set(&self, text: &str) -> Option<Cells> {
        let t = bare(text.trim()).trim();
        for (mark, join) in [('∪', 0), ('△', 1), ('∖', 2), ('∩', 3)] {
            let parts = split(t, |c| c == mark);
            if parts.len() > 1 {
                // 1 つの段に違う記号を並べた A∪B∩C は、決まりが人によるので読まない
                if "∪△∖∩".chars().any(|c| c != mark && split(t, |x| x == c).len() > 1) {
                    return None;
                }
                let mut v = parts.iter().map(|p| self.set(p)).collect::<Option<Vec<_>>>()?.into_iter();
                let first = v.next()?;
                return Some(v.fold(first, |a, b| match join {
                    0 => a | b,
                    1 => a ^ b,
                    2 => a & !b,
                    _ => a & b,
                }));
            }
        }
        for mark in ["^(c)", "^c", "ᶜ"] {
            if let Some(inner) = t.strip_suffix(mark) {
                return self.whole.then(|| self.set(inner)).flatten().map(|c| self.all() & !c);
            }
        }
        for head in ["conj(", "@cl("] {
            if let Some(inner) = t.strip_prefix(head).and_then(|r| r.strip_suffix(')')) {
                return self.whole.then(|| self.set(inner)).flatten().map(|c| self.all() & !c);
            }
        }
        match t {
            "∅" => Some(0),
            "U" | "{Omega}" if self.whole => Some(self.all()),
            _ => {
                let j = self.names.iter().position(|n| n == t)?;
                Some((0..1u32 << self.names.len()).filter(|m| m >> j & 1 == 1).fold(0, |s, m| s | 1 << m))
            }
        }
    }

    /// 個数の 1 次式（区画ごとの係数と、定数）
    fn count(&self, text: &str) -> Option<(Vec<i128>, i128)> {
        let n = 1usize << self.names.len();
        let (mut row, mut rest) = (vec![0i128; n], 0i128);
        let t = text.trim();
        let mut from = 0;
        let mut sign = 1i128;
        let chars: Vec<(usize, char)> = t.char_indices().collect();
        let mut depth = 0i32;
        let mut pieces: Vec<(i128, &str)> = Vec::new();
        for (at, c) in chars {
            depth += i32::from(matches!(c, '(' | '{')) - i32::from(matches!(c, ')' | '}'));
            if depth == 0 && matches!(c, '+' | '-' | '−') {
                if !t[from..at].trim().is_empty() {
                    pieces.push((sign, t[from..at].trim()));
                }
                sign = if c == '+' { 1 } else { -1 };
                from = at + c.len_utf8();
            }
        }
        pieces.push((sign, t[from..].trim()));
        for (sign, p) in pieces {
            if let Ok(v) = p.parse::<i128>() {
                rest += sign * v;
                continue;
            }
            let (times, p) = p.split_once('*').map_or(Some((1, p)), |(a, b)| a.trim().parse::<i128>().ok().map(|a| (a, b.trim())))?;
            let cells = self.set(counted(p)?)?;
            (0..n).filter(|m| cells >> m & 1 == 1).for_each(|m| row[m] += sign * times);
        }
        Some((row, rest))
    }
}

/// 個数 `abs(A∪B)`・`{count}(A)`・`n(A)` の中の集合
fn counted(t: &str) -> Option<&str> {
    let t = t.trim();
    let open = ["abs", "{count}", "n"].iter().find_map(|h| t.strip_prefix(h))?.trim_start();
    (open.starts_with('(') && matching(open) == Some(open.len() - 1)).then(|| &open[1..open.len() - 1])
}

fn has_count(t: &str) -> bool {
    ["abs(", "abs (", "{count}", "n(", "n ("].iter().any(|h| t.contains(h))
}

/// 集合の名前。集合の式と個数のほかのものがあれば None
fn sets_of(text: &str) -> Option<Vec<String>> {
    let mut t = text.to_string();
    for w in ["abs", "{count}", "conj", "@cl", "^(c)", "^c", "{Omega}", "n(", "n ("] {
        t = t.replace(w, if w.starts_with('n') { "(" } else { " " });
    }
    let mut out = Vec::new();
    let mut before = ' ';
    for c in t.chars() {
        if c.is_ascii_uppercase() {
            // AB と続けた大文字は、点や行列の積
            if before.is_ascii_uppercase() {
                return None;
            }
            if c != 'U' && !out.contains(&c.to_string()) {
                out.push(c.to_string());
            }
        } else if !(c.is_ascii_digit() || c.is_whitespace() || "()+-−*=<>≤≥≠∪∩∖△∅ᶜ⊂⊆".contains(c)) {
            return None;
        }
        before = c;
    }
    Some(out)
}

/// 分数（分母は正）
#[derive(Clone, Copy, PartialEq)]
struct Q(i128, i128);

impl Q {
    fn new(a: i128, b: i128) -> Q {
        fn gcd(a: i128, b: i128) -> i128 {
            if b == 0 { a.abs().max(1) } else { gcd(b, a % b) }
        }
        let g = gcd(a, b) * b.signum();
        Q(a / g, b / g)
    }
    fn sub_times(self, k: Q, o: Q) -> Q {
        Q::new(self.0 * k.1 * o.1 - k.0 * o.0 * self.1, self.1 * k.1 * o.1)
    }
}

/// 等式 `rows·r = right` の基底解（0 以上）。最後の文字は、仮の端からの余り
fn corners(rows: &[(Vec<i128>, i128)], n: usize) -> Vec<Vec<Q>> {
    // 余りの文字を足した、r の和 + 余り = FAR
    let mut eq: Vec<Vec<Q>> = rows.iter().map(|(v, b)| v.iter().map(|x| Q(*x, 1)).chain([Q(0, 1), Q(*b, 1)]).collect()).collect();
    eq.push(vec![Q(1, 1); n + 1].into_iter().chain([Q(FAR, 1)]).collect());
    let solve = |chosen: &[usize]| -> Option<Vec<Q>> {
        let mut m = eq.clone();
        let mut at = 0;
        let mut pivots = Vec::new();
        for &c in chosen {
            let p = (at..m.len()).find(|&r| m[r][c].0 != 0)?;
            m.swap(at, p);
            let lead = m[at][c];
            for x in m[at].iter_mut() {
                *x = Q::new(x.0 * lead.1, x.1 * lead.0);
            }
            let row = m[at].clone();
            for (r, line) in m.iter_mut().enumerate() {
                if r != at && line[c].0 != 0 {
                    let k = line[c];
                    for (x, y) in line.iter_mut().zip(&row) {
                        *x = x.sub_times(k, *y);
                    }
                }
            }
            pivots.push(c);
            at += 1;
        }
        // 残りの式は 0 = 0
        if m[at..].iter().any(|r| r[n + 1].0 != 0) {
            return None;
        }
        let mut out = vec![Q(0, 1); n + 1];
        for (k, c) in pivots.iter().enumerate() {
            if m[k][n + 1].0 < 0 {
                return None;
            }
            out[*c] = m[k][n + 1];
        }
        Some(out)
    };
    // 独立な列の選び方の全部（列は 9 個まで）
    let mut out: Vec<Vec<Q>> = Vec::new();
    for mask in 1u32..1 << (n + 1) {
        if mask.count_ones() as usize > eq.len() {
            continue;
        }
        let chosen: Vec<usize> = (0..=n).filter(|k| mask >> k & 1 == 1).collect();
        if let Some(s) = solve(&chosen) {
            if !out.contains(&s) {
                out.push(s);
            }
        }
    }
    out
}

/// 関係の記号で 2 つに分ける
fn sides(t: &str) -> Option<(&str, &'static str, &str)> {
    for r in ["<=", ">=", "≤", "≥", "≠", "=", "<", ">"] {
        if let Some((a, b)) = t.split_once(r) {
            if b.contains(['=', '<', '>', '≤', '≥', '≠']) {
                return None;
            }
            return Some((a, match r { "≤" => "<=", "≥" => ">=", r => r }, b));
        }
    }
    None
}

pub(super) fn read(line: &str, others: &[&str], sheet: &Sheet) -> Option<String> {
    // 補集合の上線 @cl( ) と個数 {count} のほかの命令・名前のある行は読まない
    if !has_count(line) || line.replace("@cl(", "(").replace("{count}", "").contains(['@', '⦃', '⟦', ';', '∈', '⇒', '⇔', ',', '×', '{']) {
        return None;
    }
    let mut names = sets_of(line)?;
    if names.is_empty() {
        return None;
    }
    // 補集合のある式は、全体集合の行も使う
    let outer = ['U', 'ᶜ'].iter().any(|c| line.contains(*c)) || ["@cl(", "conj(", "^(c)"].iter().any(|w| line.contains(w));
    // 同じ集合の出てくる行（つながりをたどる）
    let mut used: Vec<&str> = Vec::new();
    loop {
        let before = used.len();
        for l in others {
            if used.contains(l) || !l.chars().any(|c| names.iter().any(|n| n.starts_with(c))) && !(l.contains('U') && outer) {
                continue;
            }
            for n in sets_of(l)? {
                if !names.contains(&n) {
                    names.push(n);
                }
            }
            used.push(l);
        }
        if used.len() == before {
            break;
        }
    }
    names.sort();
    // n(A) の n が関数・値の名前なら、ほかの意味
    let called = |t: &&str| ["n(", "n ("].iter().any(|h| t.contains(h));
    if used.iter().any(called) || called(&line) {
        if sheet.params.contains_key("n") || sheet.names("n") || sheet.lines.iter().any(|l| crate::parser::definition_head(l).is_some_and(|h| h.0 == "n" && !h.1.iter().all(|a| a.chars().all(|c| c.is_ascii_uppercase())))) {
            return None;
        }
    }
    if names.len() > MOST || names.iter().any(|n| sheet.params.contains_key(n) || sheet.names(n)) || !used.iter().any(|l| has_count(l)) {
        return None;
    }
    let text = used.iter().chain([&line]).copied().collect::<Vec<_>>().join(" ");
    let room = Room { whole: text.contains('U') || text.contains("{Omega}"), names };
    let n = 1usize << room.names.len();
    let mut rows: Vec<(Vec<i128>, i128)> = Vec::new();
    // 全体集合の無い文では、外の区画は使わない
    let only = |cells: Cells| -> (Vec<i128>, i128) { ((0..n).map(|m| i128::from(cells >> m & 1 == 1)).collect(), 0) };
    if !room.whole {
        rows.push(only(1));
    }
    for l in &used {
        if has_count(l) {
            let (a, "=", b) = sides(l)? else { return None };
            let ((u, p), (v, q)) = (room.count(a)?, room.count(b)?);
            rows.push((u.iter().zip(&v).map(|(x, y)| x - y).collect(), q - p));
        } else if let Some((a, b)) = l.split_once(['⊂', '⊆']) {
            rows.push(only(room.set(a)? & !room.set(b)?));
        } else {
            let (a, "=", b) = sides(l)? else { return None };
            rows.push(only(room.set(a)? ^ room.set(b)?));
        }
    }
    let asked = sides(line);
    let (goal, shift) = match &asked {
        Some((a, _, b)) => {
            let ((u, p), (v, q)) = (room.count(a)?, room.count(b)?);
            (u.iter().zip(&v).map(|(x, y)| x - y).collect::<Vec<_>>(), p - q)
        }
        None => room.count(line)?,
    };
    let points = corners(&rows, n);
    if points.is_empty() {
        return told("上の行の個数の条件は、同時には成り立ちません（どの集合の要素の個数も 0 以上にできません）".into());
    }
    // 聞かれた式の値
    let value = |p: &[Q]| goal.iter().zip(p).fold(Q(shift, 1), |s, (k, r)| s.sub_times(Q(-k, 1), *r));
    let size = |q: &Q| q.0 as f64 / q.1 as f64;
    let low = points.iter().min_by(|a, b| size(&value(a)).total_cmp(&size(&value(b))))?;
    let high = points.iter().max_by(|a, b| size(&value(a)).total_cmp(&size(&value(b))))?;
    let whole = |p: &[Q]| p.iter().all(|q| q.1 == 1);
    // 端の余りが残る解は、条件だけで決まる端（仮の大きい数は効いていない）
    let real = |p: &[Q]| p[n].0 > 0;
    let list = |p: &[Q]| {
        room.names
            .iter()
            .enumerate()
            .map(|(j, name)| format!("|{name}| = {}", (0..n).filter(|m| m >> j & 1 == 1).map(|m| p[m].0).sum::<i128>()))
            .chain((room.names.len() == 2).then(|| format!("|{} ∩ {}| = {}", room.names[0], room.names[1], p[3].0)))
            .collect::<Vec<_>>()
            .join("、")
    };
    let Some((_, rel, _)) = asked else {
        let (a, b) = (value(low), value(high));
        if a == b && a.1 == 1 && real(low) && real(high) {
            return Some(crate::derivatives::answer(crate::derivatives::Answer { kind: format!("要素の個数は {}（上の行の個数の条件から）", a.0), latex: a.0.to_string() }));
        }
        if a.1 != 1 || b.1 != 1 || !whole(low) || !whole(high) || !real(low) {
            return None;
        }
        return told(if real(high) { format!("要素の個数は 1 つに決まりません（上の行の条件では、{} から {} まで）", a.0, b.0) } else { format!("要素の個数は 1 つに決まりません（上の行の条件では、{} 以上）", a.0) });
    };
    let holds = |q: Q| match rel {
        "=" => q.0 == 0,
        "≠" => q.0 != 0,
        "<" => q.0 < 0,
        ">" => q.0 > 0,
        "<=" => q.0 <= 0,
        _ => q.0 >= 0,
    };
    if rel == "≠" {
        // 端の間に 0 があるかは、端だけでは決まらない
        let (a, b) = (value(low), value(high));
        if a == b && real(low) && real(high) {
            return told(if a.0 != 0 { "成り立つ（真）（区画ごとの個数の式から）".into() } else { "成り立たない（偽）。上の行の条件では、いつも等しくなります".into() });
        }
        return None;
    }
    if let Some(bad) = points.iter().find(|p| whole(p) && !holds(value(p))) {
        let never = value(low) == value(high);
        return told(format!("成り立たない（偽）。{}{}", if never { "上の行の条件では、いつも違います: " } else { "反例: " }, list(bad)));
    }
    let sure = match rel {
        "=" => holds(value(low)) && holds(value(high)) && real(low) && real(high),
        "<" | "<=" => holds(value(high)) && real(high),
        _ => holds(value(low)) && real(low),
    };
    if sure { told("成り立つ（真）（上の行を条件にして、ベン図の区画ごとの個数の式から）".into()) } else { None }
}
