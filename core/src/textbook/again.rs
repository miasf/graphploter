//! もう決めた集合の名前を左に書いた行 `A=ℕ`（$A=\{1,2,3,\dots\}$ の下の行）は、2 つ目の定義でなく、等しいかを聞く文（文書 34 の NS7）。
//!
//! 画面は、同じ名前の 2 つ目の行を、ほかの行の定義に入れない（`App.svelte` の `currentDefinitions`）。だから、ほかの行に同じ名前の
//! 定義があるのは、2 つ目の行を読むときだけ。右辺が数の集合か、写像の像・逆像 $A=f^{-1}(f(A))$ か、終わりの無い列挙・作られる集合のときだけ直す（条件で書いた集合の行は、
//! 同じ名前がほかにあっても、今までどおりその行の集合を描く）

use super::{Read, Sheet};
use crate::views::set_of_sets::{name_of, outside};

/// 定義の行 `名前=右辺`（右辺に関係の記号が無いもの）
fn definition(line: &str) -> Option<(String, &str)> {
    let (left, right) = line.split_once('=')?;
    let name = name_of(left).filter(|n| crate::expand::definable(n))?;
    outside(right, |c| "=<>≤≥≠∈∉⊆⊂⊇⊃⊊⊋∧∨¬⇒⇔∼".contains(c)).is_empty().then(|| (name, right.trim()))
}

/// 数の集合だけの右辺（ℕ・ℤ・ℚ・ℝ・ℂ と、ℕ₀ = ℤ∩[0,∞) など）か
fn numbers(right: &str) -> bool {
    let t: String = right.chars().filter(|c| !c.is_whitespace()).collect();
    matches!(t.as_str(), "ℕ" | "ℤ" | "ℚ" | "ℝ" | "ℂ") || (t.starts_with("(ℤ∩") || t.starts_with("(ℝ∩") || t.starts_with("(ℚ∩")) && !t.contains(['⦃', '∪', '∖'])
}

/// 区間 `(a,b)`・`[a,b)` の形の右辺（点・数の並びと同じ字）
fn interval(right: &str) -> bool {
    let t = right.trim();
    let inside = t.strip_prefix(['(', '[']).and_then(|r| r.strip_suffix([')', ']']));
    inside.is_some_and(|r| crate::views::set_of_sets::matching(t) == Some(t.len() - 1) && outside(r, |c| c == ',').len() == 1)
}

/// 閉区間 $[a,b]$ の行の形 `⦃x∣x∈([a,b])⦄`（画面は、点の並びと区別するためにこの形で渡す）
fn spelled(right: &str) -> bool {
    let inner = right.trim().strip_prefix('⦃').and_then(|r| r.strip_suffix('⦄')).and_then(|r| r.split_once('∣'));
    inner.and_then(|(x, c)| c.trim().strip_prefix(x.trim())?.trim_start().strip_prefix('∈')).is_some_and(|r| interval(crate::views::set_of_sets::bare(r)))
}

/// 数直線の集合 `⦃x∣条件⦄`（動くのは文字 1 つ）
fn on_line(right: &str) -> bool {
    let head = right.trim().strip_prefix('⦃').and_then(|r| r.split_once('∣')).map(|p| p.0);
    head.is_some_and(|h| name_of(h).is_some_and(|n| n != "z" && n != "w")) && !right.contains(['ℂ', '×'])
}

/// 集合の記号で書いてある右辺か
fn set(right: &str) -> bool {
    right.contains(['⦃', '∅']) || numbers(right) || right.starts_with("([") || right.starts_with("@cap") || right.starts_with("@cup")
}

/// 決めた写像の像・逆像 `f(…)`・`f^(-1)(…)` だけの右辺で、集合を渡しているものか
fn image(right: &str, sheet: &Sheet) -> bool {
    let Some(open) = right.find(['(', '[']) else { return false };
    let name = right[..open].trim_end_matches('^').trim();
    let inverse = right[open..].starts_with("(-1)") && right[..open].ends_with('^');
    let from = if inverse { open + "(-1)".len() } else { open };
    let given = right[from..].strip_prefix(['(', '[']).and_then(|r| r.strip_suffix([')', ']']));
    let map = sheet.others.iter().any(|l| l.strip_prefix("@arrow").unwrap_or(l).trim().strip_prefix(name).is_some_and(|r| r.starts_with('(') || r.starts_with('=') && l.starts_with("@arrow")));
    map && !name.is_empty() && crate::views::set_of_sets::matching(&right[from..]) == Some(right.len() - from - 1) && given.is_some_and(|g| inverse || g.contains(['⦃', '[', '∪', '∩', '∖']) || name_of(g).is_some_and(|n| n.starts_with(|c: char| c.is_uppercase())))
}

/// 右辺の名前の定義をたどると `name` に戻り、`name` には、戻らない別の定義があるか
fn comes_back(name: &str, right: &str, line: &str, sheet: &Sheet) -> bool {
    let rows: Vec<(String, &str)> = sheet.others.iter().filter(|l| l.trim() != line.trim()).filter_map(|l| definition(l)).collect();
    let names = |text: &str| crate::generic::Scan::new(text).map_or_else(Vec::new, |s| s.names());
    let reaches = |text: &str| {
        let (mut seen, mut todo): (Vec<String>, Vec<String>) = (Vec::new(), names(text));
        while let Some(n) = todo.pop() {
            if n == name {
                return true;
            }
            if !seen.contains(&n) {
                rows.iter().filter(|r| r.0 == n).for_each(|r| todo.extend(names(r.1)));
                seen.push(n);
            }
        }
        false
    };
    reaches(right) && rows.iter().any(|r| r.0 == name && !reaches(r.1))
}

/// もう決めた関数の 2 つ目の式 `k(n)=n(n+1)/2`（$k(n)=\sum_{j=1}^nj$ の下の行）は、どの値でも等しいかを聞く文。
/// 座標の文字の関数 $f(x)=(x+1)^2$ は、図の描ける方程式のまま。右辺に文字の無い $f(t)=0$・$f(k)=3$ と、ほかの関数との $f(t)=g(t)$ は、
/// 解く方程式。決めた集合・行列を渡した $f(A)=B$・$p(A)=O$ は、値についての主張（別の段が読む）
fn formula(line: &str, sheet: &Sheet) -> Option<String> {
    let (name, args) = crate::parser::definition_head(line)?;
    let letters = !args.is_empty() && args.iter().enumerate().all(|(k, a)| crate::equation::coord_index(a).is_none() && a != "w" && !args[..k].contains(a));
    let plain = |l: &str| l.chars().filter(|c| !c.is_whitespace()).collect::<String>();
    let before = |l: &&String| plain(l) != plain(line) && crate::parser::definition_head(l).is_some_and(|h| h.0 == name && h.1.len() == args.len());
    // 値が数の式だけ（集合・行列・点の関数は、今までの道）
    let values = |text: &str| {
        let t = text.trim();
        let point = t.strip_prefix('(').and_then(|r| r.strip_suffix(')')).is_some_and(|r| !outside(r, |c| c == ',').is_empty());
        !point && !t.starts_with(['⦃', '⟦', '[']) && outside(t, |c| "=<>≤≥≠∈∉⊆⊂⊇⊃⊊⊋∧∨¬⇒⇔∼".contains(c)).is_empty()
    };
    // 引数の名前が、どれも決めたベクトル $u=(1,2)$ なら、その値での主張 $P(u,v)=v$
    let vector = |n: &String| {
        sheet.lines.iter().filter_map(|l| l.split_once('=')).any(|(l, r)| {
            let inside = r.trim().strip_prefix('(').and_then(|r| r.strip_suffix(')'));
            name_of(l).as_ref() == Some(n) && inside.is_some_and(|r| !outside(r, |c| c == ',').is_empty())
        })
    };
    if letters && args.iter().all(vector) && sheet.others.iter().any(|l| before(&l)) {
        return Some(format!("1{}", line.trim()));
    }
    let (_, right) = line.split_once('=')?;
    let used = crate::generic::Scan::new(right)?.names();
    let decided = |n: &String| sheet.params.contains_key(n) || sheet.lines.iter().any(|l| l.split_once('=').is_some_and(|(l, _)| name_of(l).as_ref() == Some(n)) || l.split_once('∈').is_some_and(|(l, _)| name_of(l).as_ref() == Some(n)));
    // 決めた行列・点の並びを渡した命令の値 `{sig}_12(W)={sig}_21(W)`・`{perm}(A)={perm}(B)` は、命令と同じ名前の関数の定義でなく主張
    // （右辺が集合の `{ideals} (K)=⦃…⦄` は、集合の等式として命令の側が読む）
    if (crate::views::named(&name) || crate::views::subscripted(&name).is_some()) && !set(right.trim()) && args.iter().all(decided) && !sheet.others.iter().any(|l| before(&l)) {
        return Some(format!("1{}", line.trim()));
    }
    // 積分・和で決めた関数 $\hat f(\xi)=\int\dots$ の $\hat f(\xi)=f(\xi)$ は、ほかの関数を使っていても主張
    let summed = |l: &String| before(&l) && ["@int", "@sum"].iter().any(|w| l.contains(w));
    if args.iter().any(decided) || !args.iter().any(|a| used.contains(a)) || used.iter().any(|n| *n != name && sheet.functions().contains_key(n)) && !sheet.others.iter().any(summed) {
        return None;
    }
    (letters && values(right) && sheet.others.iter().any(|l| before(&l) && l.split_once('=').is_some_and(|(_, r)| values(r)))).then(|| format!("0+{}", line.trim()))
}

/// 決めた測度 $\mu=\#$（か $\lambda$・#）を、決めた集合 $A=\mathbb Z\cap[-2,2]$ に当てた値の等式 $\mu(A)=5$ は、関数の定義でなく主張
fn measured(line: &str, sheet: &Sheet) -> Option<String> {
    let (left, _) = line.split_once('=')?;
    let (head, arg) = left.trim().split_once('(')?;
    let (head, arg) = (name_of(head.trim())?, name_of(arg.strip_suffix(')')?)?);
    let row = |n: &str| sheet.lines.iter().filter_map(|l| l.split_once('=')).find(|(l, _)| name_of(l).as_deref() == Some(n)).map(|x| x.1.trim());
    let measure = matches!(head.as_str(), "count" | "lambda") || row(&head).is_some_and(|r| ["{count}", "{lambda}"].iter().any(|m| r.contains(m)) && !r.contains(['⦃', '∩']));
    (measure && row(&arg).is_some_and(|r| r.contains(['∩', '∪', '∖']))).then(|| format!("0+{}", line.trim()))
}

/// もう決めた行列・ベクトルの `N=0`・`N=O` は、零行列かを聞く文 `1N=0`
fn vanishes(line: &str, sheet: &Sheet) -> Option<String> {
    let (name, _) = definition(line).filter(|d| matches!(d.1, "0" | "O" | "{O}"))?;
    let made = |r: &str| r.chars().any(|c| c.is_alphabetic() || matches!(c, '⟦' | '(')) && !matches!(r, "O" | "{O}");
    sheet.others.iter().filter_map(|l| definition(l)).any(|d| d.0 == name && made(d.1)).then(|| format!("1{}=0", line.split('=').next().unwrap_or_default().trim()))
}

/// 文字で動かす族 $g_a(x)=e^{-ax}$ の値の等式 `g_(1/2)(2)=…`・`g_(a)(1)=…` は、定義でなく主張。
/// 番号が整数の行 $f_2(0)=1$（段の始まりにもなる）は、段の列の読みのまま
fn member(line: &str, sheet: &Sheet) -> Option<String> {
    use crate::parser::{Rel, Tok};
    let line = line.trim();
    if !line.contains("_(") {
        return None;
    }
    // 名前・下付きの式・引数。左辺がこの形だけのとき
    let head = |l: &str| -> Option<(String, String, Vec<String>)> {
        let s = crate::generic::Scan::new(l)?;
        let (Some(Tok::Var(name)), Some(Tok::Sub)) = (s.tok(0), s.tok(1)) else { return None };
        let end = s.close(2)?;
        let close = s.close(end + 1).filter(|_| s.tok(end + 1) == Some(&Tok::LParen))?;
        (s.tok(close + 1) == Some(&Tok::Rel(Rel::Eq))).then(|| (name.clone(), s.chars(s.start(3), s.start(end)).trim().to_string(), s.arguments(end + 1, close)))
    };
    let letter = |t: &str| name_of(t).is_some_and(|n| !n.chars().next().is_some_and(|c| c.is_ascii_digit()));
    let (name, index, args) = head(line)?;
    if index.parse::<i64>().is_ok() || letter(&index) && args.iter().all(|a| letter(a)) {
        return None;
    }
    let family = |l: &String| l.trim() != line && head(l).is_some_and(|h| h.0 == name && letter(&h.1) && h.2.len() == args.len() && h.2.iter().all(|a| letter(a)));
    (sheet.others.iter().any(|l| family(l))).then(|| format!("0+{line}"))
}

pub(super) fn read(line: &str, sheet: &Sheet, _: &mut Vec<String>) -> Read {
    if let Some(new) = formula(line, sheet).or_else(|| measured(line, sheet)).or_else(|| vanishes(line, sheet)).or_else(|| member(line, sheet)) {
        return Ok(Some(new));
    }
    // 自分の名前を右辺に使う `E=conj(E)`・`A=A∪B` は、定義でなく主張
    if let Some((name, right)) = definition(line) {
        let own = crate::generic::Scan::new(right).is_some_and(|s| s.names().contains(&name));
        let told = right.contains("conj(") || right.contains("@cl") || right.contains(['∪', '∩', '∖']);
        if own && told && sheet.others.iter().filter_map(|l| definition(l)).any(|d| d.0 == name && d.1 != right && set(d.1)) {
            let left = line.split('=').next().unwrap_or_default().trim();
            return Ok(Some(format!("{left}∪{left}={right}")));
        }
        // 自分から作った集合で書いた Y=U∪V（U=Y∩(−2,0)・V=Y∩(0,2)）も
        if !own && right.contains(['∪', '∩', '∖']) && comes_back(&name, right, line, sheet) {
            let left = line.split('=').next().unwrap_or_default().trim();
            return Ok(Some(format!("{left}∪{left}={right}")));
        }
    }
    let Some((name, right)) = definition(line).filter(|d| numbers(d.1) || interval(d.1) || spelled(d.1) || image(d.1, sheet) || super::rewritten(line)) else { return Ok(None) };
    let first = sheet.others.iter().find_map(|l| definition(l).filter(|d| d.0 == name).map(|d| (l, d.1)));
    let Some((_, before)) = first.filter(|(l, right)| *l != line && set(right)) else { return Ok(None) };
    // $A=\{x\in\mathbb R\mid x^2\le4\}$ の下の $A=(-2,2)$ は、点でなく区間
    if (interval(right) || spelled(right)) && (!on_line(before) || spelled(before)) {
        return Ok(None);
    }
    // 点の並び {1, 2} の定義は、式の中ではベクトルなので、そのまま
    if before.starts_with('⦃') && !before.contains('∣') && !before.contains('∅') {
        return Ok(None);
    }
    let left = line.split('=').next().unwrap_or_default().trim();
    // 左辺が名前だけだと定義に見えるので、同じ集合の A∪A と書く
    Ok(Some(format!("{left}∪{left}={right}")))
}
