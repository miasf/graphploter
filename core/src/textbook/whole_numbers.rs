//! 整数・剰余の行の書き方を、前からある道が読める文に直す:
//!
//! | 書き方 | 直した文 |
//! |---|---|
//! | $\{k\mid1\le k\le20,\ \gcd(k,20)=1\}$・$\{d\mid d\mid20\}$ | `(k∈ℤ)∧(…)`（最大公約数・割り切るは整数の言葉）。下の端が無ければ `k∈ℕ` |
//! | $\{k\le n\mid\gcd(k,n)=1\}$ | `(k∈ℕ)∧(…)`（$\varphi(n)$ の定義。1 から数える） |
//! | $\{x\mid\lfloor3x\rfloor=4\}$ | $4\le3x<4+1$（床・天井と整数の等式は、区間） |
//! | $\bigcup_{n=1}^\infty R^n$ | $R^+$（推移閉包） |
//! | $\left(\frac25\right)$ だけの行・$\left(\frac27\right)=1$ | ルジャンドルの記号（文は `(((2)/(5)))`。式の中の括弧の分数・分母が奇素数でないものは、分数のまま） |

use super::{Read, Sheet};
use crate::views::set_of_sets::{matching, outside, split};


pub(super) fn read(line: &str, sheet: &Sheet, notes: &mut Vec<String>) -> Read {
    let mut now = line.to_string();
    let mut hit = false;
    for step in [symbol, closure, builders] {
        if let Some(t) = step(&now, sheet, notes) {
            now = t;
            hit = true;
        }
    }
    Ok(hit.then_some(now))
}

/// $\left(\frac ap\right)$ だけの行・$\left(\frac ap\right)=\pm1,0$ の行
fn symbol(line: &str, _: &Sheet, notes: &mut Vec<String>) -> Option<String> {
    // `\left(\frac{2}{5}\right)` の文は `(((2)/(5)))`（括弧の無い `\frac25` は `((2)/(5))`）
    let alone = |t: &str| -> Option<(i64, i64)> {
        let (a, b) = t.strip_prefix("(((")?.strip_suffix(")))")?.split_once(")/(")?;
        let (a, b) = (a.trim().parse().ok()?, b.trim().parse::<i64>().ok()?);
        (b > 2 && crate::functions::is_prime(b)).then_some((a, b))
    };
    if !line.trim_start().starts_with("(((") && !line.trim_end().ends_with(")))") {
        return None;
    }
    let sides: Vec<&str> = line.split('=').map(str::trim).collect();
    let unit = |t: &str| t.parse::<i64>().ok().filter(|v| v.abs() <= 1);
    let written = |(a, b): (i64, i64)| format!("legendreSymbol ({a},{b})");
    let out = match sides.as_slice() {
        [t] => written(alone(t)?),
        [l, r] => {
            let ((a, b), v) = alone(l).zip(unit(r)).or_else(|| alone(r).zip(unit(l)))?;
            // 分数として正しい等式 (3/3) = 1 は、そのまま
            if a == v * b {
                return None;
            }
            format!("{}={v}", written((a, b)))
        }
        _ => return None,
    };
    notes.push("ルジャンドルの記号と読みました（分数なら、括弧を外してください）".into());
    Some(out)
}

/// $\bigcup_{n=1}^\infty R^n$（$R$ は一覧で集合に決めた名前）
fn closure(line: &str, sheet: &Sheet, notes: &mut Vec<String>) -> Option<String> {
    const HEAD: &str = "@bigcup(";
    let at = line.find(HEAD)?;
    let open = at + HEAD.len() - 1;
    let end = open + matching(&line[open..])?;
    let (v, range) = line[open + 1..end].split_once(';')?;
    let v = v.trim();
    let range: String = range.chars().filter(|c| !c.is_whitespace()).collect();
    let from_one = [format!("1<={v}<=∞"), format!("1<={v}<∞"), format!("1<={v}"), format!("{v}>=1"), format!("{v}∈ℕ")].contains(&range);
    let body = line[end + 1..].trim_start();
    let name: String = body.chars().take_while(|c| c.is_alphanumeric()).collect();
    let rest = body[name.len()..].strip_prefix(&format!("^({v})"))?;
    let own = |l: &String| l.split_once('=').is_some_and(|(a, b)| a.trim() == name && b.contains('⦃')) || crate::parser::relation_head(l).is_some_and(|_| l.trim_start().contains(&name));
    if !from_one || name.is_empty() || !sheet.lines.iter().any(own) {
        return None;
    }
    notes.push(format!("⋃ₙ {name}ⁿ は、推移閉包 {name}⁺"));
    Some(format!("{}{name}^(+){rest}", &line[..at]))
}

/// 条件で書いた集合 `⦃v∣条件⦄` の条件を直す（内側の集合も）
fn builders(line: &str, _: &Sheet, notes: &mut Vec<String>) -> Option<String> {
    if !line.contains('⦃') || !["gcd", "lcm", "floor(", "ceil(", "∣"].iter().any(|w| line.contains(w)) {
        return None;
    }
    let mut out = String::new();
    let mut rest = line;
    let mut hit = false;
    while let Some(k) = rest.find('⦃') {
        let open = k + '⦃'.len_utf8();
        let Some(end) = matching(&rest[k..]).map(|e| k + e) else { break };
        out.push_str(&rest[..open]);
        let inner = &rest[open..end];
        let inside = builders(inner, &empty(), notes);
        hit |= inside.is_some();
        let inner = inside.unwrap_or_else(|| inner.to_string());
        match builder(&inner, notes) {
            Some(t) => {
                hit = true;
                out.push_str(&t);
            }
            None => out.push_str(&inner),
        }
        rest = &rest[end..];
    }
    out.push_str(rest);
    hit.then_some(out)
}

/// 内側の集合を読むときの、空の一覧
fn empty() -> Sheet<'static> {
    static NONE: std::sync::OnceLock<crate::eval::Params> = std::sync::OnceLock::new();
    Sheet::new(NONE.get_or_init(Default::default), &[], &[])
}

/// 波括弧の中身 `v∣条件`
fn builder(inner: &str, notes: &mut Vec<String>) -> Option<String> {
    let (at, bar) = *outside(inner, |c| c == '∣').first()?;
    let (head, cond) = (&inner[..at], &inner[at + bar.len_utf8()..]);
    // 整数の点の集合は、格子の点を調べる道が床のまま読む（図が変わらないように）
    let opened = if cond.contains(['ℤ', 'ℕ']) { None } else { steps(cond) };
    let cond = opened.as_deref().unwrap_or(cond);
    let v = head.trim();
    let single = v.chars().count() == 1 && v.chars().all(char::is_alphabetic);
    let placed = if single && about_integers(cond, v) { place(cond, v) } else { None };
    if let Some((_, true)) = &placed {
        notes.push(format!("{v} は 1 以上の整数と読みました"));
    }
    match placed {
        Some((t, _)) => Some(format!("{head}∣{t}")),
        None => opened.as_ref().map(|t| format!("{head}∣{t}")),
    }
}

/// `v` の動く範囲を書き足した条件と、1 からにしたか。もう書いてあれば None
fn place(cond: &str, v: &str) -> Option<(String, bool)> {
    // {k ≤ n ∣ …}（latex.ts が「(k∈ℤ)∧(k<=n)∧(…)」にする）で、下の端の無いもの
    let short = format!("({v}∈ℤ)∧({v}<");
    if let Some(rest) = cond.trim_start().strip_prefix(&short) {
        let end = rest.find(')')?;
        let whole = rest[end..].starts_with(")∧(") && !below(cond, v);
        return whole.then(|| (format!("({v}∈ℕ)∧({v}<{rest}"), true));
    }
    if cond.contains(&format!("{v}∈")) || cond.contains(&format!("{v} ∈")) || cond.contains(&format!(",{v})∈")) || cond.contains(&format!("{v},")) && cond.contains('∈') {
        return None;
    }
    // 上の端があるか、約数 v ∣ n なら、1 から（{k ∣ gcd(k, 12) = 1} は、負の整数も）
    let from_one = !below(cond, v) && (divisor(cond, v) || called(cond, v) && ended(cond, v, false));
    Some((format!("({v}∈{})∧({cond})", if from_one { 'ℕ' } else { 'ℤ' }), from_one))
}

/// 条件の 1 つずつの文
fn atoms(cond: &str) -> Vec<String> {
    let mut out = Vec::new();
    for p in split(cond, |c| matches!(c, ',' | '∧' | '∨')) {
        let bare = crate::views::set_of_sets::bare(p);
        let inner = p.starts_with('(') && matching(p) == Some(p.len() - 1);
        if inner && (bare != p || split(&p[1..p.len() - 1], |c| c == ',').len() > 1) {
            out.extend(atoms(&p[1..p.len() - 1]));
        } else {
            out.push(p.trim().to_string());
        }
    }
    out
}

/// 条件に `v` の下の端（値を決める等式も）が書いてあるか
fn below(cond: &str, v: &str) -> bool {
    ended(cond, v, true)
}

/// 条件に `v` の下（`lower`）か上の端が書いてあるか
fn ended(cond: &str, v: &str, lower: bool) -> bool {
    atoms(cond).iter().any(|a| {
        let signs = outside(a, |c| matches!(c, '<' | '>' | '=' | '≤' | '≥'));
        // `<=`・`>=` は 1 つの記号
        let mut parts: Vec<(String, char)> = Vec::new();
        let mut from = 0;
        for (k, c) in &signs {
            if *k < from {
                continue;
            }
            let wide = a[*k..].starts_with("<=") || a[*k..].starts_with(">=");
            parts.push((a[from..*k].trim().to_string(), *c));
            from = k + if wide { 2 } else { c.len_utf8() };
        }
        let last = a[from.min(a.len())..].trim().to_string();
        let sides: Vec<&str> = parts.iter().map(|p| p.0.as_str()).chain([last.as_str()]).collect();
        parts.iter().enumerate().any(|(i, (_, c))| match c {
            '<' | '≤' => sides[i + usize::from(lower)] == v,
            '>' | '≥' => sides[i + usize::from(!lower)] == v,
            _ => sides[i] == v || sides[i + 1] == v,
        })
    })
}

/// 条件が、`v` の最大公約数・最小公倍数か、割り切る・割り切られるを使うか
fn about_integers(cond: &str, v: &str) -> bool {
    called(cond, v) || divisor(cond, v) || divides(cond, |_, b| b == v)
}

/// 条件に、`v` の最大公約数・最小公倍数があるか
fn called(cond: &str, v: &str) -> bool {
    let mentions = |t: &str| crate::generic::uses(t, v);
    ["gcd", "lcm"].iter().any(|f| {
        cond.match_indices(f).any(|(k, _)| {
            let rest = cond[k + f.len()..].trim_start();
            rest.starts_with('(') && matching(rest).is_some_and(|e| mentions(&rest[1..e]))
        })
    })
}

/// 条件に、約数 $v\mid n$ があるか
fn divisor(cond: &str, v: &str) -> bool {
    divides(cond, |a, _| a == v)
}

/// 条件の 1 つずつの中に、`fits(a, b)` の $a\mid b$ があるか
fn divides(cond: &str, fits: impl Fn(&str, &str) -> bool) -> bool {
    atoms(cond).iter().any(|a| {
        let bars = outside(a, |c| c == '∣');
        let plain = !a.contains(['∈', '⦃', '<', '>', '=', '@', '⇒', '⇔', '¬']);
        matches!(bars.as_slice(), [(k, _)] if plain && fits(a[..*k].trim(), a[k + '∣'.len_utf8()..].trim()))
    })
}

/// $\lfloor u\rfloor=n$・$\lceil u\rceil=n$（n は整数の数）を不等式に。無ければ None
fn steps(cond: &str) -> Option<String> {
    let mut out = String::new();
    let mut from = 0;
    let mut k = 0;
    while k < cond.len() {
        let rest = &cond[k..];
        let up = rest.starts_with("ceil(");
        let start = cond[..k].trim_end().chars().next_back().is_none_or(|c| matches!(c, '(' | ',' | '∧' | '∨' | '∣'));
        let found = (up || rest.starts_with("floor(")).then_some(()).filter(|_| start).and_then(|_| {
            let open = if up { 4 } else { 5 };
            let end = open + matching(&rest[open..])?;
            let right = rest[end + 1..].trim_start().strip_prefix('=')?;
            let lead = rest.len() - right.len();
            let right_trim = right.trim_start();
            let digits: String = right_trim.char_indices().take_while(|(i, c)| c.is_ascii_digit() || *i == 0 && *c == '-').map(|p| p.1).collect();
            let n: i64 = digits.parse().ok()?;
            let stop = lead + (right.len() - right_trim.len()) + digits.len();
            // 括弧の終わりか、次の条件の前
            let next = rest[stop..].trim_start();
            (next.is_empty() || next.starts_with([',', ')', '∧', '∨', '⦄'])).then(|| (rest[open + 1..end].to_string(), n, stop))
        });
        match found {
            Some((u, n, stop)) => {
                out.push_str(&cond[from..k]);
                out.push_str(&if up { format!("{}<{u}<={n}", n - 1) } else { format!("{n}<={u}<{}", n + 1) });
                k += stop;
                from = k;
            }
            None => k += rest.chars().next().map_or(1, char::len_utf8),
        }
    }
    (from > 0).then(|| out + &cond[from..])
}

#[cfg(test)]
mod tests {
    use super::*;

    fn opened(line: &str) -> String {
        read(line, &empty(), &mut Vec::new()).unwrap().unwrap_or_else(|| line.into())
    }

    #[test]
    fn letters_of_divisibility_are_integers() {
        assert_eq!(opened("⦃k∣1<=k<=20, gcd (k,20)=1⦄"), "⦃k∣(k∈ℤ)∧(1<=k<=20, gcd (k,20)=1)⦄");
        assert_eq!(opened("⦃k∣(k∈ℤ)∧(k<=n)∧(gcd (k,n)=1)⦄"), "⦃k∣(k∈ℕ)∧(k<=n)∧(gcd (k,n)=1)⦄");
        assert_eq!(opened("⦃d∣d∣20⦄"), "⦃d∣(d∈ℕ)∧(d∣20)⦄");
        // 倍数は、負の整数も
        assert_eq!(opened("⦃d∣4∣d⦄"), "⦃d∣(d∈ℤ)∧(4∣d)⦄");
        assert_eq!(opened("⦃n∣4∣n, n<20⦄"), "⦃n∣(n∈ℤ)∧(4∣n, n<20)⦄");
        assert_eq!(opened("⦃n∣n∣12, 4∣n⦄"), "⦃n∣(n∈ℕ)∧(n∣12, 4∣n)⦄");
        // もう範囲の書いてあるもの・整数の言葉の無いもの
        for l in ["⦃k∣(k∈ℤ)∧(k<=20, gcd (k,20)=1)⦄", "⦃k∣(k∈ℤ)∧(1<=k)∧(gcd (k,20)=1)⦄", "⦃k∣(k∈ℤ)∧(k<=20)∧(k^(2)<9)⦄", "⦃x∣x^(2)<4⦄", "⦃x∣abs(x)<1⦄"] {
            assert_eq!(opened(l), l);
        }
    }

    #[test]
    fn lone_fractions_are_symbols() {
        assert_eq!(opened("(((2)/(5)))"), "legendreSymbol (2,5)");
        assert_eq!(opened("(((2)/(7)))=-1"), "legendreSymbol (2,7)=-1");
        assert_eq!(opened("0=(((10)/(5)))"), "legendreSymbol (10,5)=0");
        // 分母が奇素数でない・分数として正しい・式の中・括弧の無い分数
        for l in ["(((1)/(2)))", "(((2)/(15)))", "(((3)/(3)))=1", "(((2)/(5)))+1", "((2)/(5))", "(((2)/(5)))=x", "y=(((2)/(5)))"] {
            assert_eq!(opened(l), l);
        }
    }

    #[test]
    fn floors_are_intervals() {
        assert_eq!(opened("⦃x∣(x∈ℝ)∧(floor(x)=1, floor(3x)=4)⦄"), "⦃x∣(x∈ℝ)∧(1<=x<2, 4<=3x<5)⦄");
        assert_eq!(opened("⦃x∣ceil(x/2)=-1⦄"), "⦃x∣-2<x/2<=-1⦄");
        // 整数の点の集合は、そのまま
        assert_eq!(opened("⦃(x,y)∣((x,y)∈ℤ×ℤ)∧(floor(x/2)=4)⦄"), "⦃(x,y)∣((x,y)∈ℤ×ℤ)∧(floor(x/2)=4)⦄");
        // 整数の数との等式だけ
        for l in ["⦃x∣floor(x)=x⦄", "⦃x∣floor(x)=1.5⦄", "⦃x∣2floor(x)=4⦄", "⦃x∣floor(x)=2x⦄", "floor(x)=1"] {
            assert_eq!(opened(l), l);
        }
    }
}
