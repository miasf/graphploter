//! 近づき方に条件を付けた極限 $\lim_{h\to a,\ h\in E}$・$\lim_{(u,v)\to(a,b),\ u\ne v}$（`@limon(h,a;条件) 式`・`@mlimon((u,v),(a,b);条件) 式`）。
//!
//! 集合 E の決め方を、定義のまま文にして確かめる:
//! 1. a が E の集積点（$a\in\overline{E\setminus\{a\}}$）でなければ、極限は考えられない
//! 2. E が番号の列 $\{g(n)\mid n\in\mathbb N\}$（と有限個の点）で $g(n)\to a$ なら、$\lim_{n\to\infty}$ 式(g(n))
//! 3. a の片側だけが集積点なら片側極限、両側なら両側の極限。その極限があれば、E に沿った極限も同じ値。
//!    無くても、E に沿えばあるかもしれないので、E が区間のときのほかは「決められない」にする
//!
//! $h\in\mathbb R$ は実数の文字、$h\in\mathbb C$ は複素数の文字（[`COMPLEX`]）に替える

use super::{function, with_definitions};
use crate::exact::evaluate_term;
use crate::generic::Scan;
use crate::parser::Tok;
use crate::textbook::{Read, Sheet};

/// 複素数と決めた極限の変数の、名前の頭
pub(crate) const COMPLEX: &str = "cpx_";

pub(super) fn read(line: &str, sheet: &Sheet, notes: &mut Vec<String>) -> Read {
    let mut now: Option<String> = None;
    // 入れ子は内側から
    while let Some(t) = last(now.as_deref().unwrap_or(line), sheet, notes)? {
        now = Some(t);
    }
    Ok(now)
}

/// 括弧の外の `sep` で 2 つに分ける
fn cut(t: &str, sep: char) -> Option<(&str, &str)> {
    let mut depth = 0i32;
    for (i, c) in t.char_indices() {
        match c {
            '(' | '[' | '⦃' | '⟦' => depth += 1,
            ')' | ']' | '⦄' | '⟧' => depth -= 1,
            _ if c == sep && depth == 0 => return Some((&t[..i], &t[i + c.len_utf8()..])),
            _ => {}
        }
    }
    None
}

/// 極限の中身の終わり（字の位置）: 括弧の外の、関係の記号・カンマ・足し引き・閉じ括弧の手前
fn body_end(t: &str) -> usize {
    let mut depth = 0i32;
    let mut before = '(';
    for (i, c) in t.char_indices() {
        match c {
            '(' | '[' | '⦃' | '⟦' => depth += 1,
            ')' | ']' | '⦄' | '⟧' if depth == 0 => return i,
            ')' | ']' | '⦄' | '⟧' => depth -= 1,
            '=' | '≠' | '<' | '>' | '≤' | '≥' | ',' | ';' | '≈' | '⇔' | '⇒' | '∧' | '∨' | '∈' if depth == 0 => return i,
            '+' | '-' | '−' if depth == 0 && !matches!(before, '(' | '*' | '/' | '^') => return i,
            _ => {}
        }
        if !c.is_whitespace() {
            before = c;
        }
    }
    t.len()
}

/// 文の中の名前 `v` を `to` に替える
fn put(t: &str, v: &str, to: &str) -> String {
    let Some(s) = Scan::new(t) else { return t.into() };
    let (mut out, mut from) = (String::new(), 0);
    for k in (0..s.len_tokens()).filter(|&k| matches!(s.tok(k), Some(Tok::Var(n)) if n == v)) {
        out.push_str(&s.chars(from, s.start(k)));
        out.push_str(to);
        from = s.end(k);
    }
    out.push_str(&s.chars(from, s.len()));
    out
}

/// 文の真偽（はっきり決まるときだけ。[`with_definitions`] の中で使う）
fn holds(statement: &str, sheet: &Sheet) -> Option<bool> {
    let kind = crate::expand::isolated(|| crate::views::look(statement, sheet.params, &crate::equation::Space::standard(), [-10.0, 10.0, -10.0, 10.0, -10.0, 10.0], true, "").map(|l| l.kind)).ok()?;
    if kind.starts_with("成り立つ（真）") { Some(true) } else { kind.starts_with("成り立たない（偽）").then_some(false) }
}

fn last(line: &str, sheet: &Sheet, notes: &mut Vec<String>) -> Read {
    let Some((at, several)) = [("@limon(", false), ("@mlimon(", true)].iter().filter_map(|(w, m)| line.rfind(w).map(|i| (i, *m))).max() else { return Ok(None) };
    let open = at + if several { "@mlimon".len() } else { "@limon".len() };
    let mut depth = 0i32;
    let close = line[open..].char_indices().find_map(|(i, c)| {
        depth += i32::from(c == '(') - i32::from(c == ')');
        (depth == 0).then_some(open + i)
    });
    let bad = || "極限の下の条件が読めません（x → a, x ∈ E の形で書いてください）".to_string();
    let close = close.ok_or_else(bad)?;
    let (head, cond) = cut(&line[open + 1..close], ';').ok_or_else(bad)?;
    let (var, target) = cut(head, ',').ok_or_else(bad)?;
    let (var, target, cond) = (var.trim(), target.trim(), cond.trim());
    let rest = &line[close + 1..];
    let end = body_end(rest);
    let body = &rest[..end];
    let done = |new: String| Ok(Some(format!("{}{new}{}", &line[..at], &rest[end..])));

    if let Some((l, r)) = cut(cond, '≠') {
        // 近づく先そのものは、極限ではもともと見ない
        let bare = |t: &str| t.replace([' ', '(', ')'], "");
        let itself = !several && (bare(l) == bare(var) && bare(r) == bare(target) || bare(r) == bare(var) && bare(l) == bare(target));
        if itself || undefined_on(body, l, r) || several && super::strict::divides(body, l, r, sheet) {
            let op = if several { "mlim" } else { "lim" };
            return done(format!("@{op}({var},{target}){body}"));
        }
        return Err(format!("極限の条件 {cond} は、式の分母が 0 になる所を除くときだけ使えます"));
    }
    if several {
        return Err("多変数の極限の条件は、u ≠ v の形だけ使えます".into());
    }
    let set = match cut(cond, '∈') {
        Some((v, set)) if v.trim() == var => set.trim(),
        _ => return Err(bad()),
    };
    match set {
        "ℝ" => {
            let taken = |n: &str| line.contains(n) || super::taken(sheet, n);
            let letter = ["t", "s", "r", "p", "q", "k", "m"].into_iter().find(|n| *n == var || !taken(n)).ok_or_else(bad)?;
            return done(format!("@lim({letter},{target}){}", put(body, var, letter)));
        }
        "ℂ" => {
            let letter = format!("{{{COMPLEX}{var}}}");
            return done(format!("@lim({letter},{target}){}", put(body, var, &letter)));
        }
        _ => {}
    }
    super::remember(super::slope::names(line, sheet));
    let shown = |t: &str| t.trim().trim_matches(['(', ')']).to_string();
    let written = definition(set, sheet);
    let whole = opened(written.as_deref().unwrap_or(set));
    with_definitions(sheet, || {
        let near = |part: &str| -> Result<bool, String> {
            if holds(&format!("{part}=∅"), sheet) == Some(true) {
                return Ok(false);
            }
            holds(&format!("{target}∈ @cl({part})"), sheet).ok_or_else(|| format!("{} が {} の集積点かどうかを決められないので、この極限は求められません", shown(target), shown(set)))
        };
        if !near(&format!("({whole})∖⦃{target}⦄"))? {
            return Err(format!("{0} は {1} の集積点ではないので、{1} の中から {0} に近づけません（この極限は考えられません）", shown(target), shown(set)));
        }
        if let Some(g) = sequence(whole, sheet) {
            // 列が a に近づくときだけ（近づかない列は、部分列かもしれない）
            let n = "n";
            let to = evaluate_term(&format!("@lim({n},∞) ({g})"), sheet.params).ok().map(|t| t.0);
            let aim = evaluate_term(target, sheet.params).ok().map(|t| t.0);
            if to.is_some() && to == aim && !body.contains("@limon(") {
                notes.push(format!("{} の点の列に沿った極限として計算しました", shown(set)));
                return done(format!("@lim({n},∞) ({})", put(body, var, &format!("({g})"))));
            }
        }
        let (right, left) = (near(&format!("({whole})∩((({target}),∞))"))?, near(&format!("({whole})∩((-∞,({target})))"))?);
        let side = match (left, right) {
            (true, true) => "",
            (false, true) => ",1",
            _ => ",-1",
        };
        let new = format!("@lim({var},{target}{side}){body}");
        // 区間は、a のそばでは片側か両側の全部
        let interval = whole.starts_with(['(', '[']) && !whole.contains(['∪', '∩', '∖', '⦃']);
        if !interval && evaluate_term(&new, sheet.params).is_err() {
            // 両側がどちらも集積点で、片側ずつの極限が違えば、E の中からでも極限は無い
            let one = |s: i32| evaluate_term(&format!("@lim({var},{target},{s}){body}"), sheet.params).ok().map(|t| t.0);
            if let (true, true, Some(l), Some(r)) = (left, right, one(-1), one(1)) {
                if crate::exact::vanish::simple(&crate::exact::term::sub(l.clone(), r.clone()), &Default::default()).is_zero() {
                    return done(format!("@lim({var},{target},1){body}"));
                }
                let word = |t| super::show::term_text(t).unwrap_or_else(|| "別の値".into());
                return Err(format!("極限は存在しません（{0} の中から {1} に、左から近づけると {2}、右からは {3}）", shown(set), shown(target), word(&l), word(&r)));
            }
            return Err(format!("{} の中だけから近づけた極限は、決められません（実数の全体から近づけると、極限がありません）", shown(set)));
        }
        done(new)
    })
}

/// 名前 `set` の定義の右辺（名前でなければ、そのまま）
fn definition(set: &str, sheet: &Sheet) -> Option<String> {
    sheet.lines.iter().find_map(|l| l.split_once('=').filter(|(h, r)| h.trim() == set && !r.contains(":=")).map(|(_, r)| r.trim().to_string()))
}

/// 全体を包む括弧と、⦃x∣x∈([0,2])⦄ の包みを外す
fn opened(t: &str) -> &str {
    let t = t.trim();
    let inside = |t: &'_ str| {
        let s = t.strip_prefix('(')?.strip_suffix(')')?;
        (body_end(s) == s.len()).then_some(())
    };
    if inside(t).is_some() && cut(&t[1..t.len() - 1], ',').is_none() {
        return opened(&t[1..t.len() - 1]);
    }
    let wrapped = t.strip_prefix('⦃').and_then(|r| r.strip_suffix('⦄')).and_then(|i| cut(i, '∣'));
    if let Some((v, rest)) = wrapped {
        if let Some(set) = rest.trim().strip_prefix(v.trim()).and_then(|r| r.trim().strip_prefix('∈')).filter(|r| cut(r, ',').is_none() && cut(r, '∧').is_none()) {
            return opened(set);
        }
    }
    t
}

/// 集合が、番号の列 $\{g(n)\mid n\in\mathbb N,\dots\}$ 1 つと有限個の点なら、g(n)（番号の文字は n）
fn sequence(whole: &str, sheet: &Sheet) -> Option<String> {
    let mut parts = Vec::new();
    let mut rest = whole;
    while let Some((a, b)) = cut(rest, '∪') {
        parts.push(a.trim());
        rest = b;
    }
    parts.push(rest.trim());
    let mut found = None;
    for p in parts {
        let inner = p.strip_prefix('⦃')?.strip_suffix('⦄')?;
        let Some((g, cond)) = cut(inner, '∣') else {
            continue;
        };
        let conds: Vec<String> = cond.split([',', '∧']).map(|c| c.replace(' ', "")).collect();
        let index = conds.iter().find_map(|c| c.strip_suffix("∈ℕ").or_else(|| c.strip_suffix("∈ℕ_0")).or_else(|| c.strip_suffix("∈ℕ^(+)")))?.to_string();
        // ほかの条件は、番号の下の端だけ（上の端・偶数だけ などは、列の全部でない）
        let lower = |c: &String| *c == format!("{index}∈ℕ") || c.starts_with(&format!("{index}∈ℕ")) || c.starts_with(&format!("{index}>")) || c.starts_with(&format!("{index}≥"));
        if found.is_some() || !conds.iter().all(lower) || function(sheet, &index).is_some() {
            return None;
        }
        found = Some(put(g.trim(), &index, "n"));
    }
    found
}

/// l = r の所で、式の分母が 0 になるか（分母がちょうど l − r か r − l）
fn undefined_on(body: &str, l: &str, r: &str) -> bool {
    let bare = |t: &str| t.replace([' ', '(', ')'], "");
    let body: String = body.chars().filter(|c| !c.is_whitespace()).collect();
    let (l, r) = (bare(l), bare(r));
    [format!("/({l}-{r})"), format!("/({r}-{l})")].iter().any(|d| body.contains(d))
}
