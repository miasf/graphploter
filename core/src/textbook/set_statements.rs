//! 写像の像・関係・1 点の集合を使う主張の書き方を、前からある道が読める文に直す（検算 qa6 で見つかった、読めない行と違う読みの行）:
//!
//! | 書き方 | 前 | 直した文 |
//! |---|---|---|
//! | $f(A)=[4,7)$・$f^{-1}(B)=(0,1]$（$f(x)=\dots$・$A$ は決めた集合） | 「A ごとの集合」の定義と読んだ・誤り | $f(A)\cup f(A)=\{q\mid q\in[4,7)\}$（主張） |
//! | $f(A)=\{5\}$・$f(A)=\{-1\}$ | 右辺を小数部分・数の −1 と読んだ | $\{5\}$ |
//! | $(\{-1\}\cup\{0,1\})\cap A$ | 1 点の波括弧が数の括弧で届いて、誤り | $\{-1\}$ |
//! | $\sup f(A)$ | $(\sup f)\cdot A$ と読んで、誤り | $\sup(f(A))$ |
//! | $\sup f([0,3])$ | 誤り | $\sup_{t\in[0,3]}f(t)$ |
//! | $\overline{(0,1)}=(0,1]$・$(0,1)=\operatorname{int}([0,1])$・$\mathbb Z=\mathbb R\setminus A$ | 誤り・ℤ の定義と読んだ | 区間を $\{q\mid q\in(0,1]\}$ に・閉包や式を左に |
//! | $\lvert f^{-1}(B)\cap A\rvert$（有限集合） | 誤り | $\#(f^{-1}(B)\cap A)$ |
//! | $R=R^{-1}$・$R\circ R=R$ | 2 つ目の定義の図・誤り | $R\subseteq R^{-1},\ R^{-1}\subseteq R$ |
//! | $\bigcap_{i=1}^2(-1,i+3]=(-1,4]$・$\dots=\{-3\}$ | 誤り | 右辺を $\{q\mid q\in(-1,4]\}$ に |
//! | $\lvert R\circ R\rvert$・$\lvert R^{-1}\rvert$ | 誤り | $\#\{(a,c)\in X^2\mid\exists b\in X\,\dots\}$・$\lvert R\rvert$ |
//!
//! $f(P)=(2,4)$ の $P$ が点の名前なら、値についての主張のまま

use super::{braces, Read, Sheet};
use crate::views::set_of_sets::{bare, matching, name_of, outside};

/// 相手がいつも集合の記号
const SETS: &str = "∪∩∖△⊆⊂⊊⊇⊃⊋⊈⊄";

pub(super) fn read(line: &str, sheet: &Sheet, _: &mut Vec<String>) -> Read {
    let mut text = line.trim().to_string();
    let mut changed = false;
    let steps: [fn(&str, &Sheet) -> Option<String>; 9] = [|l, _| singles(l), powers, extremes, endless, counts, relations, images, |l, _| families(l), |l, _| closures(l)];
    for step in steps {
        if let Some(t) = step(&text, sheet) {
            text = t;
            changed = true;
        }
    }
    Ok(changed.then_some(text))
}

/// 数だけの式か（`-((5)/(3))`・`2.5`）
fn plain_number(t: &str) -> bool {
    t.contains(|c: char| c.is_ascii_digit()) && t.chars().all(|c| c.is_ascii_digit() || " .+-*/()".contains(c))
}

/// 集合の記号の隣の `(-1)` を `⦃-1⦄` に
fn singles(line: &str) -> Option<String> {
    if !line.contains(|c| SETS.contains(c)) {
        return None;
    }
    let mut out = line.to_string();
    let mut changed = false;
    let mut from = 0;
    while let Some(k) = out[from..].find('(').map(|k| k + from) {
        from = k + 1;
        let Some(end) = matching(&out[k..]).map(|e| e + k) else { continue };
        let own = out[k + 1..end].trim();
        // 数だけの括弧と、小数部分と同じ字で届いた 1 点の括弧 ( @fracpart(4) )
        let one = match braces::as_set(own) {
            Some(one) => one,
            // (4)∩(6) は、数の作るイデアル
            None if plain_number(own) && !own.chars().all(|c| c.is_ascii_digit()) => format!("⦃{own}⦄"),
            None => continue,
        };
        let (before, after) = (out[..k].trim_end().chars().next_back(), out[end + 1..].trim_start().chars().next());
        let beside = |c: Option<char>| c.is_some_and(|c| SETS.contains(c));
        let edge = |c: Option<char>, more: &str| c.is_none_or(|c| SETS.contains(c) || more.contains(c));
        // 前の `(` は、関数の引数の括弧 f((2)∪…) でもよい
        if (beside(before) || beside(after)) && edge(before, "(=≠∈∉,∧∨¬∣") && edge(after, ")=≠,∧∨⦄⇒⇔") {
            out.replace_range(k..=end, &one);
            from = k + one.len();
            changed = true;
        }
    }
    changed.then_some(out)
}

/// 決めた行 `名前=右辺` の右辺（この行は除く）
fn row<'a>(name: &str, sheet: &'a Sheet) -> Option<&'a str> {
    sheet.others.iter().filter_map(|l| l.split_once('=')).find(|(l, _)| name_of(l).as_deref() == Some(name)).map(|p| p.1.trim())
}

/// 集合と分かる文か（名前は、決めた行の右辺で）
fn set(text: &str, sheet: &Sheet) -> bool {
    let t = bare(text.trim());
    let shape = |t: &str| {
        t.starts_with('⦃')
            || matches!(t, "ℝ" | "ℤ" | "ℕ" | "ℚ" | "∅")
            || !outside(t, |c| "∪∩∖△".contains(c)).is_empty()
            || interval(t).is_some_and(|both_round| !both_round)
    };
    match name_of(t) {
        Some(n) => row(&n, sheet).is_some_and(|r| shape(bare(r))),
        None => shape(t),
    }
}

/// 要素を並べた集合の名前か
fn listed(name: &str, sheet: &Sheet) -> bool {
    row(name, sheet).is_some_and(|r| bare(r).starts_with('⦃') && !r.contains('∣') && bare(r).ends_with('⦄') && outside(bare(r), |c| "∪∩∖△".contains(c)).is_empty())
}

/// 区間の形 `[a,b)` か。両側とも丸括弧なら Some(true)
fn interval(t: &str) -> Option<bool> {
    crate::generic::Scan::new(t).and_then(|s| {
        let last = s.len_tokens().checked_sub(1)?;
        use crate::parser::Tok;
        let shape = matches!(s.tok(0), Some(Tok::LParen | Tok::LBracket)) && matches!(s.tok(last), Some(Tok::RParen | Tok::RBracket)) && s.close(0) == Some(last);
        (shape && s.arguments(0, last).len() == 2).then(|| s.tok(0) == Some(&Tok::LParen) && s.tok(last) == Some(&Tok::RParen))
    })
}

/// 数を数に写す、決めた関数の名前か。個数や測度の値の行 `{count}(A)=1`・`mu(A)=5` は、関数の定義と同じ形だが違う（引数は小文字の数の文字）
fn numeric(name: &str, sheet: &Sheet) -> bool {
    sheet.functions().get(name).is_some_and(|(args, body)| {
        let b = body.trim();
        args.len() == 1 && args[0].starts_with(|c: char| c.is_ascii_lowercase()) && !b.starts_with(['⦃', '[', '⟦', '∅']) && interval(b).is_none() && outside(b, |c| "∪∩∖△∈⇔∧∨".contains(c)).is_empty()
    })
}

/// 決めた写像の像・逆像 `f(A)`・`f^(-1)(B)` だけの文か（A・B は集合）
fn image(text: &str, sheet: &Sheet) -> bool {
    let t = text.trim();
    let Some(k) = t.find(['(', '^']) else { return false };
    let Some(name) = name_of(&t[..k]) else { return false };
    let rest = t[k..].strip_prefix("^(-1)").unwrap_or(&t[k..]).trim_start();
    rest.starts_with('(') && matching(rest) == Some(rest.len() - 1) && numeric(&name, sheet) && set(&rest[1..rest.len() - 1], sheet)
}

/// 像との等号の相手を、集合と決まる書き方に（もう決まっていれば None）
fn as_set(text: &str) -> Option<String> {
    let t = text.trim();
    if let Some(one) = braces::as_set(t) {
        return Some(one);
    }
    // 1 点の集合は括弧で届く。括弧の無い数は、値についての主張
    if t.starts_with('(') && plain_number(t) {
        return Some(format!("⦃{}⦄", bare(t)));
    }
    interval(t).map(|_| format!("⦃q∣q∈({t})⦄"))
}

/// $f(A)=[4,7)$ は、f の新しい定義でなく、像についての主張
fn images(line: &str, sheet: &Sheet) -> Option<String> {
    let marks = outside(line, |c| "=≠⊆⊂⊇⊃<>≤≥∈∉∧∨⇒⇔,".contains(c));
    let [(k, sign @ ('=' | '≠' | '⊆' | '⊂' | '⊇' | '⊃'))] = marks.as_slice() else { return None };
    let (left, right) = (line[..*k].trim(), line[k + sign.len_utf8()..].trim());
    let (l, r) = (image(left, sheet), image(right, sheet));
    if !l && !r {
        return None;
    }
    let other = as_set(if l { right } else { left })?;
    // 左辺が f(A) だけだと定義に見えるので、同じ集合の f(A)∪f(A) と書く
    Some(if l { format!("{left}∪{left}{sign}{other}") } else { format!("{other}{sign}{right}") })
}

/// $\mathcal P(A)=\mathcal P(B)\Rightarrow A=B$ の $A=B$ は、値を決める式と読まれるので、両向きの包含に
fn powers(line: &str, sheet: &Sheet) -> Option<String> {
    if !line.contains("{cal_P}") || !line.contains(['⇒', '⇔']) {
        return None;
    }
    let c: Vec<char> = line.chars().collect();
    let (mut out, mut k, mut changed) = (String::new(), 0, false);
    while k < c.len() {
        // 名前だけの辺（A∪B=B の B=B は、左辺の一部なので分けない）
        let apart = |j: Option<&char>| j.is_none_or(|c| !c.is_alphanumeric() && !"_{}^∪∩∖△×+-−ᶜ".contains(*c));
        let before = |k: usize| c[..k].iter().rev().find(|c| **c != ' ');
        let after = |k: usize| c.get(k..).and_then(|r| r.iter().find(|c| **c != ' '));
        let name = |j: usize| c.get(j).filter(|c| c.is_ascii_uppercase() && row(&c.to_string(), sheet).is_none());
        if let (Some(a), Some('='), Some(b), true, true) = (name(k), c.get(k + 1), name(k + 2), apart(before(k)), apart(after(k + 3))) {
            out.push_str(&format!("({a}⊆{b}∧{b}⊆{a})"));
            (k, changed) = (k + 3, true);
        } else {
            out.push(c[k]);
            k += 1;
        }
    }
    changed.then_some(out)
}

/// $\sup S=\infty$ は「どの $M$ よりも大きい元がある」
fn endless(line: &str, sheet: &Sheet) -> Option<String> {
    let marks = outside(line, |c| "=≠⊆⊂⊇⊃<>≤≥∈∉∧∨⇒⇔,".contains(c));
    let [(k, '=')] = marks.as_slice() else { return None };
    let (left, right) = (line[..*k].trim(), line[k + 1..].trim());
    let up = match right {
        "∞" | "+∞" => true,
        "-∞" => false,
        _ => return None,
    };
    let mut free = ["M", "K", "N", "L"].into_iter().filter(|n| !sheet.params.contains_key(*n) && row(n, sheet).is_none() && !crate::generic::uses(line, n));
    let m = free.next()?;
    let s = ["s", "t", "u", "v"].into_iter().find(|n| !sheet.params.contains_key(*n) && row(n, sheet).is_none() && !crate::generic::uses(line, n))?;
    let sign = if up { ">" } else { "<" };
    let head = if up { "@supof(" } else { "@infof(" };
    let inner = left.strip_prefix(head)?;
    let end = matching(&left[head.len() - 1..])? + head.len() - 1;
    (end + 1 == left.len()).then_some(())?;
    let own = inner[..inner.len() - 1].trim();
    own.starts_with('⦃').then(|| format!("@forall({m}) @exists({s}∈{own}) {s}{sign}{m}"))
}

/// 閉包・内部・境界と、書いた区間・数の集合の等号。左に区間や ℤ を書いた等式は、式を左に
fn closures(line: &str) -> Option<String> {
    let marks = outside(line, |c| "=≠⊆⊂⊇⊃<>≤≥∈∉∧∨⇒⇔,".contains(c));
    let [(k, '=')] = marks.as_slice() else { return None };
    let (left, right) = (line[..*k].trim(), line[k + 1..].trim());
    let closed = |t: &str| ["@cl(", "@cl (", "@interior", "@ext", "∂"].iter().any(|h| t.starts_with(h));
    // ℤ = ℝ∖… は、ℤ の定義ではない（直に書いた集合 ℤ={…} は、記号の定義のまま）
    if matches!(left, "ℤ" | "ℝ" | "ℚ") {
        return (right.starts_with("ℝ∖") || right.starts_with("@big")).then(|| format!("{right}={left}"));
    }
    let span = |t: &str| interval(t).is_some() || braces::as_set(t).is_some();
    if closed(right) && !closed(left) && (span(left) || left.starts_with('⦃')) {
        return Some(format!("{right}={}", as_set(left).unwrap_or_else(|| left.into())));
    }
    // 丸括弧で始まって角括弧で終わる区間と、∩・∪ を閉じた集合の相手
    let mixed = right.starts_with('(') && right.ends_with(']') || interval(right).is_some() && left.contains(['∩', '∪', '∖', '⦃']);
    (closed(left) && mixed).then(|| as_set(right)).flatten().map(|r| format!("{left}={r}"))
}

/// 番号で並べた区間の和・共通部分と、丸括弧で始まる区間・1 点との等号
fn families(line: &str) -> Option<String> {
    if !line.starts_with("@bigcup(") && !line.starts_with("@bigcap(") {
        return None;
    }
    let marks = outside(line, |c| "=≠⊆⊂⊇⊃<>≤≥∈∉∧∨⇒⇔".contains(c));
    let [(k, sign)] = marks.as_slice() else { return None };
    let right = line[k + sign.len_utf8()..].trim();
    (right.starts_with('(') || right.starts_with("@fracpart")).then(|| as_set(right)).flatten().map(|r| format!("{}{sign}{r}", line[..*k].trim()))
}

/// $\sup f(A)$ は、集合 $f(A)$ の上限
fn extremes(line: &str, sheet: &Sheet) -> Option<String> {
    let mut out = line.to_string();
    let mut changed = false;
    for op in ["@supof(", "@infof(", "@maxof(", "@minof("] {
        let mut from = 0;
        while let Some(k) = out[from..].find(op).map(|k| k + from) {
            from = k + op.len();
            let Some(end) = matching(&out[from - 1..]).map(|e| e + from - 1) else { continue };
            let Some(name) = name_of(&out[from..end]).filter(|n| numeric(n, sheet)) else { continue };
            let rest = &out[end + 1..];
            let lead = rest.len() - rest.trim_start().len();
            let inverse = if rest[lead..].starts_with("^(-1)") { "^(-1)".len() } else { 0 };
            let open = lead + inverse;
            let Some(close) = rest[open..].starts_with('(').then(|| matching(&rest[open..])).flatten() else { continue };
            // 書いた区間の像は、区間を動く値
            if inverse == 0 && interval(rest[open + 1..open + close].trim()).is_some() {
                let letter = ["t", "s", "u", "v"].into_iter().find(|n| !sheet.params.contains_key(*n) && !crate::generic::uses(line, n));
                if let Some(t) = letter {
                    let head = op.replace("of(", "(");
                    let new = format!("{head}{t}∈{}) {}({t})", rest[open + 1..open + close].trim(), crate::views::written(&name));
                    out.replace_range(k..=end + 1 + open + close, &new);
                    from = k + new.len();
                    changed = true;
                    continue;
                }
            }
            if !set(&rest[open + 1..open + close], sheet) {
                continue;
            }
            let own = format!("{name}{}", rest[lead..=open + close].trim());
            let stop = end + 1 + open + close;
            out.replace_range(from..=stop, &format!("{own})"));
            changed = true;
        }
    }
    changed.then_some(out)
}

/// 平面の点の集合に決めた関係の名前と、その台（$R\subseteq X^2$ の X）
fn relation(name: &str, sheet: &Sheet) -> Option<String> {
    let r = row(name, sheet)?;
    let inner = bare(r).strip_prefix('⦃')?;
    let (head, cond) = inner.split_once('∣')?;
    let two = head.trim().strip_prefix('(').and_then(|h| h.strip_suffix(')')).is_some_and(|h| outside(h, |c| c == ',').len() == 1);
    let base = cond.split_once('∈')?.1.trim_start();
    let end = base.find("^(2)")?;
    two.then(|| base[..end].trim().to_string()).filter(|b| name_of(b).is_some() || b.starts_with('⦃') && b.ends_with('⦄'))
}

/// 関係の式 `R∘S^(-1)` の、関係の名前と逆か（左から）。関係の式でなければ None
fn chain(text: &str, sheet: &Sheet) -> Option<Vec<(String, bool)>> {
    bare(text.trim())
        .split('∘')
        .map(|p| {
            let p = bare(p.trim());
            let (name, inverse) = p.strip_suffix("^(-1)").map_or((p, false), |n| (n, true));
            let name = name_of(name)?;
            relation(&name, sheet)?;
            Some((name, inverse))
        })
        .collect()
}

/// $R=R^{-1}$・$R\circ R=R$ は、両向きの包含
fn relations(line: &str, sheet: &Sheet) -> Option<String> {
    let marks = outside(line, |c| "=≠⊆⊂⊇⊃<>≤≥∈∉∧∨⇒⇔,".contains(c));
    let [(k, '=')] = marks.as_slice() else { return None };
    let (left, right) = (line[..*k].trim(), line[k + 1..].trim());
    // 新しい名前の定義 S=R∘R は、定義のまま
    let known = |t: &str| chain(t, sheet);
    let (l, r) = (known(left)?, known(right)?);
    let worked = |c: &[(String, bool)]| c.len() > 1 || c[0].1;
    (worked(&l) || worked(&r)).then(|| format!("{left}⊆{right}, {right}⊆{left}"))
}

/// 要素の数: 逆像と有限集合の共通部分・関係の合成と逆
fn counts(line: &str, sheet: &Sheet) -> Option<String> {
    let mut out = line.to_string();
    let mut changed = false;
    for op in ["abs(", "{count} (", "{count}("] {
        let mut from = 0;
        while let Some(k) = out[from..].find(op).map(|k| k + from) {
            let open = k + op.len() - 1;
            from = open + 1;
            // `cabs(` のような名前の終わりは違う
            if out[..k].ends_with(|c: char| c.is_alphanumeric()) {
                continue;
            }
            let Some(end) = matching(&out[open..]).map(|e| e + open) else { continue };
            let own = out[open + 1..end].trim().to_string();
            if let Some(c) = chain(&own, sheet).filter(|c| c.len() <= 2 && (c.len() > 1 || c[0].1)) {
                let new = match c.as_slice() {
                    [(r, _)] => format!("abs({r})"),
                    [(s, si), (r, ri)] => {
                        let Some(base) = relation(r, sheet).filter(|b| relation(s, sheet).as_ref() == Some(b)) else { continue };
                        let pair = |i: bool, a: &str, b: &str| if i { format!("({b},{a})") } else { format!("({a},{b})") };
                        // S∘R は、R で行ってから S で行く
                        format!("abs(⦃(a,c)∣((a,c)∈{base}^(2))∧(@exists(b∈{base}) ({}∈{r}∧{}∈{s}))⦄)", pair(*ri, "a", "b"), pair(*si, "b", "c"))
                    }
                    _ => continue,
                };
                out.replace_range(k..=end, &new);
                from = k + 1;
                changed = true;
                continue;
            }
            let finite = || crate::generic::Scan::new(&own).is_some_and(|s| s.names().iter().any(|n| listed(n, sheet)));
            if op == "abs(" && own.contains("^(-1)(") && !outside(&own, |c| "∪∩∖".contains(c)).is_empty() && finite() {
                out.replace_range(k..open, "{count} ");
                changed = true;
            }
        }
    }
    changed.then_some(out)
}
