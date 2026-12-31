//! 文字の入った集合の長さ・面積 $\forall a>0\ \mu([0,a])=a$ と、ずらす・伸ばす $\mu(A+t)=\mu(A)$・$\mu(cA)=|c|\mu(A)$。
//!
//! $\mu$・$\nu$・$\lambda$・$m$ を決めた行もスライダーも無いとき、$\mu$ は長さ（組の集合なら面積）と読む（数だけの $\mu([0,1])$ と同じ）。
//!
//! | 書き方 | 直した文 |
//! |---|---|
//! | $\forall a\ \mu([0,a])$・$\lim_n\mu([0,\frac1n])$ | 長さ `{length}([0,a])` |
//! | $\mu(A+t)$・$\mu([0,1]-3)$ | $\mu(A)$（平行移動で変わらない） |
//! | $\mu(cA)$ | $\lvert c\rvert\,\mu(A)$（$A$ は数直線の集合） |
//! | $\mu([0,a]\times[0,b])$ | $\mu([0,a])\,\mu([0,b])$ |
//!
//! 文字の動かない $\mu(A)$ は、今までの道のまま。点の重みで測る積分 $\int f\,d\delta_3$ の `{delta}_3` は、文字のときと同じ `@pointmass(3)` に

use crate::eval::Params;
use crate::views::set_of_sets::{bare, braced, matching, name_of, outside, split};

/// 決めていなければ長さと読む名前（書いた形）
const NAMES: [&str; 4] = ["mu", "nu", "{lambda}", "m"];
/// 文字を束ねる頭
const HEADS: [&str; 4] = ["@forall(", "@exists(", "@lim(", "@sum("];
pub(crate) const NOTE: &str = "を決めていないとき）";

struct Page<'a> {
    lines: Vec<&'a str>,
    /// 数を表す文字（今の行で束ねた文字と、スライダー）
    letters: Vec<String>,
}

/// 集合 `S` の次元。数直線・平面の集合と分からなければ None
fn dimension(s: &str, page: &Page) -> Option<usize> {
    let t = bare(s);
    if interval(t).is_some() || interval(s.trim()).is_some() {
        return Some(1);
    }
    if let Some(inner) = braced(t) {
        let [head, _] = split(inner, |c| c == '∣')[..] else { return None };
        let head = head.trim();
        if head.starts_with('(') && head.ends_with(')') {
            return (split(&head[1..head.len() - 1], |c| c == ',').len() == 2).then_some(2);
        }
        return (head.chars().count() == 1).then_some(1);
    }
    let parts = split(t, |c| matches!(c, '∪' | '∩' | '∖'));
    if parts.len() > 1 {
        let all = parts.iter().map(|p| dimension(p, page)).collect::<Option<Vec<_>>>()?;
        return all.windows(2).all(|w| w[0] == w[1]).then(|| all[0]);
    }
    // 名前 A は、決めた行の右辺で（1 段だけ）
    let name = name_of(t)?;
    let right = page.lines.iter().find_map(|l| l.split_once('=').filter(|(h, _)| name_of(h).as_ref() == Some(&name)).map(|p| p.1.trim()))?;
    (!right.contains(name.as_str())).then(|| dimension(right, &Page { lines: Vec::new(), letters: Vec::new() }))?
}

/// 区間 `[a,b]`・`(a,b]`・`[a,b)`・`(a,b)`
fn interval(t: &str) -> Option<(&str, &str)> {
    let inner = t.strip_prefix(['[', '('])?.strip_suffix([']', ')'])?;
    // 開き括弧と閉じ括弧が違う `[a,b)` もあるので、中の深さは自分で見る
    let mut depth = 0i32;
    let mut at = None;
    for (k, c) in inner.char_indices() {
        match c {
            '(' | '[' | '⦃' | '⟦' => depth += 1,
            ')' | ']' | '⦄' | '⟧' => depth -= 1,
            ',' if depth == 0 => {
                if at.replace(k).is_some() {
                    return None;
                }
            }
            _ => {}
        }
        if depth < 0 {
            return None;
        }
    }
    at.map(|k| (&inner[..k], &inner[k + 1..]))
}

/// 大きさの式。文字も、ずらす・伸ばすも無ければ `plain` のまま
fn measured(s: &str, page: &Page, plain: &dyn Fn(&str, usize) -> String) -> Option<(String, bool)> {
    let t = bare(s);
    let t = if t.is_empty() { s.trim() } else { t };
    if let Some(d) = dimension(s, page) {
        return Some((plain(if interval(s.trim()).is_some() { s.trim() } else { t }, d), false));
    }
    let line = |s: &str| dimension(s, page) == Some(1);
    let number = |s: &str| !s.trim().is_empty() && !s.contains(['⦃', '∪', '∩', '×', '[', '∖']) && crate::parser::parse(s).is_ok_and(|e| {
        let mut names = Vec::new();
        e.collect_vars(&mut names);
        // 量化などで束ねた文字か、スライダーだけ（写像の像 f(A)・逆像 f⁻¹(A) を、f 倍と読まない）
        names.iter().all(|n| page.letters.contains(n))
    });
    // 直積
    let sides = split(t, |c| c == '×');
    if sides.len() == 2 && sides.iter().all(|p| line(p)) {
        return Some((format!("({}*{})", plain(sides[0].trim(), 1), plain(sides[1].trim(), 1)), true));
    }
    // ずらす A+t・t+A・A−t
    if let [(k, sign @ ('+' | '-' | '−'))] = outside(t, |c| matches!(c, '+' | '-' | '−'))[..] {
        let (a, b) = (t[..k].trim(), t[k + sign.len_utf8()..].trim());
        let moved = |set: &str, by: &str| number(by).then(|| measured(set, page, plain)).flatten().map(|m| (m.0, true));
        return moved(a, b).or_else(|| (sign == '+').then(|| moved(b, a)).flatten());
    }
    // 伸ばす cA・3[0,1]
    let cut = t.char_indices().skip(1).map(|(k, _)| k).find(|&k| line(&t[k..]) && number(t[..k].trim_end_matches(['*', '·', ' '])))?;
    Some((format!("(abs({})*{})", t[..cut].trim_end_matches(['*', '·', ' ']), plain(t[cut..].trim(), 1)), true))
}

/// 量化・極限・和の頭で束ねた文字
fn bound(line: &str) -> Vec<String> {
    let first = |h: &str, at: usize| {
        let inner = &line[at + h.len()..];
        let name = inner[..inner.find(['∈', ',', ')', ';'])?].trim();
        Some(name.trim_matches(['{', '}']).to_string())
    };
    HEADS.iter().flat_map(|h| line.match_indices(h).filter_map(|(at, _)| first(h, at)).collect::<Vec<_>>()).collect()
}

/// 名前が、行で決めた測度か
fn decided(name: &str, page: &Page) -> bool {
    page.lines.iter().any(|l| {
        let l = l.trim();
        let rest = l.strip_prefix("d ").unwrap_or(l);
        rest.strip_prefix(name).is_some_and(|r| {
            let r = r.trim_start();
            let of_name = r.starts_with('(') && matching(r).is_some_and(|e| {
                let inner = r[1..e].trim();
                r[e + 1..].trim_start().starts_with('=') && split(inner, |c| c == ',').iter().all(|n| name_of(n.trim()).is_some()) && dimension(inner, page).is_none()
            });
            r.starts_with('=') || r.starts_with(":=") || l.starts_with("d ") || of_name
        })
    })
}

fn rewritten(line: &str, page: &Page, params: &Params) -> Option<(String, &'static str)> {
    let moving = HEADS.iter().any(|h| line.contains(h));
    let mut now = line.to_string();
    let mut told = None;
    for name in NAMES {
        if decided(name, page) || params.contains_key(name.trim_matches(['{', '}'])) {
            continue;
        }
        let mut from = 0;
        while let Some(at) = now[from..].find(name).map(|k| k + from) {
            from = at + name.len();
            let before = now[..at].chars().next_back();
            let open = from + now[from..].len() - now[from..].trim_start().len();
            if before.is_some_and(|c| c.is_alphanumeric() || matches!(c, '_' | '{' | '@')) || !now[open..].starts_with('(') {
                continue;
            }
            let Some(end) = matching(&now[open..]).map(|e| e + open) else { continue };
            let arg = &now[open + 1..end];
            if name == "m" && !arg.trim_start().starts_with('[') {
                continue;
            }
            let own = |s: &str, d: usize| format!("{{{}}} ({s})", if d == 1 { "length" } else { "area" });
            if let Some((new, _)) = measured(arg, page, &own).filter(|m| m.1 || moving) {
                now.replace_range(at..=end, &new);
                from = at + new.len();
                told = Some(name);
            }
        }
    }
    told.map(|n| (now, n))
}

/// `@lebint(…; {delta}_3; x)` の測度を `@pointmass(3)` に
fn spike(line: &str) -> Option<String> {
    let at = line.find("@lebint(").and_then(|k| line[k..].find("; {delta}_").map(|j| k + j + 2))?;
    let digits: String = line[at + "{delta}_".len()..].chars().take_while(char::is_ascii_digit).collect();
    let end = at + "{delta}_".len() + digits.len();
    (!digits.is_empty() && line[end..].starts_with([';', ')'])).then(|| format!("{}@pointmass({digits}){}", &line[..at], &line[end..]))
}

/// 返すのは、書き直した一覧と、長さと読んだ名前
pub(crate) fn open(src: &str, rows: &mut [String], params: &Params) -> Option<(String, Option<&'static str>)> {
    let ours = |t: &str| NAMES.iter().any(|n| t.contains(&format!("{n} (")) || t.contains(&format!("{n}("))) || t.contains("; {delta}_");
    if !ours(src) && !rows.iter().any(|r| ours(r)) {
        return None;
    }
    let one = |l: &str| {
        let page = Page { lines: src.lines().collect(), letters: params.keys().cloned().chain(bound(l)).collect() };
        let spiked = spike(l);
        let l = spiked.as_deref().unwrap_or(l);
        rewritten(l, &page, params).map(|(t, n)| (t, Some(n))).or_else(|| spiked.clone().map(|t| (t, None)))
    };
    let mut told = None;
    for r in rows.iter_mut() {
        if let Some((t, n)) = one(r) {
            *r = t;
            told = told.or(n);
        }
    }
    let mut changed = false;
    let lines: Vec<String> = src.lines().map(|l| one(l).map(|x| x.0).inspect(|_| changed = true).unwrap_or_else(|| l.to_string())).collect();
    (changed || told.is_some()).then(|| (lines.join("\n"), told))
}
