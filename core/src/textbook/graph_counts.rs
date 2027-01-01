//! 決めていないグラフ $G=(V,E)$ の、頂点・辺・面の数の公式。
//!
//! | 書き方 | 読み |
//! |---|---|
//! | $\sum_{v\in V}\deg(v)$ | $2\lvert E\rvert$（握手の補題: どの辺も、両端で 1 回ずつ数えられる） |
//! | 「$T$ は木」の下の $\lvert E\rvert$ | $\lvert V\rvert-1$ |
//! | 「$G$ は連結な平面グラフ」の下の $\lvert F\rvert$・$F$ | $\lvert E\rvert-\lvert V\rvert+2$（オイラーの公式） |
//! | $\lvert E(K_n)\rvert$・$\lvert E(K_{m,n})\rvert$ | $\binom n2$・$mn$ |
//!
//! 辺・頂点の数は、読んだ後は自然数の文字。左右が同じ式になれば真。違えば、その数のグラフが本当に作れる範囲（木・道・閉路）で反例を書く。
//! $V$・$E$ を決めた行かスライダーがあれば、読まない

use super::{Read, Sheet};
use crate::derivatives::{answer, Answer};
use crate::parser::parse_formula;

pub(crate) fn read(line: &str, sheet: &Sheet, notes: &mut Vec<String>) -> Read {
    Ok(told(line.trim(), sheet, notes))
}

/// $\sum_{v\in V}\deg(v)$ を `by` に
fn degrees(t: &str, by: &str) -> String {
    let (mut out, mut rest) = (String::new(), t);
    while let Some(at) = rest.find("@sumset(") {
        let tail = &rest[at..];
        let read = || -> Option<usize> {
            let (head, body) = tail.strip_prefix("@sumset(")?.split_once(')')?;
            let (v, range) = head.split_once(';')?;
            (range.trim() == format!("{}∈V", v.trim())).then_some(())?;
            let gap = body.len() - body.trim_start().len();
            let body = body.trim_start();
            let end = ["@deg (", "@deg(", "{deg} (", "{deg}(", "d("].iter().find_map(|w| {
                let r = body.strip_prefix(w)?;
                r.trim_start().strip_prefix(v.trim())?.trim_start().strip_prefix(')')?;
                Some(w.len() + r.find(')')? + 1)
            })?;
            Some("@sumset(".len() + head.len() + 1 + gap + end)
        };
        match read() {
            Some(end) => {
                out += &rest[..at];
                out += by;
                rest = &tail[end..];
            }
            None => {
                out += &rest[..at + 1];
                rest = &tail[1..];
            }
        }
    }
    out + rest
}

fn told(row: &str, sheet: &Sheet, notes: &mut Vec<String>) -> Option<String> {
    if !row.contains(['=', '<', '>', '≤', '≥', '∣']) || !row.contains(['V', 'E', 'F', 'K']) || row.contains(['⦃', '⟦', '∩', '∪', '⇒']) {
        return None;
    }
    let own = |n: &str| sheet.params.contains_key(n) || crate::expand::is_defined(n) || sheet.lines.iter().filter(|l| l.trim() != row).any(|l| l.trim().strip_prefix(n).is_some_and(|r| r.trim_start().starts_with('=')));
    if ["V", "E", "F"].iter().any(|n| own(n)) {
        return None;
    }
    let squeezed: String = row.chars().filter(|c| !c.is_whitespace()).collect();
    // 完全グラフの辺の数
    for (head, two) in [("abs(E(K_(", false), ("abs(E(K_{", false)] {
        let Some(at) = squeezed.find(head) else { continue };
        let inner = &squeezed[at + head.len()..];
        let (n, rest) = inner.split_once(")))")?;
        let parts: Vec<&str> = n.split(',').collect();
        let (text, letters) = match parts.as_slice() {
            [n] => (format!("nCr({n},2)"), vec![*n]),
            [m, n] => (format!("(({m})*({n}))"), vec![*m, *n]),
            _ => return None,
        };
        let _ = two;
        let free: Vec<&str> = letters.into_iter().filter(|n| n.len() == 1 && n.starts_with(|c: char| c.is_ascii_lowercase())).collect();
        let heads: String = free.iter().map(|n| format!("@forall({n}∈ℕ) ")).collect();
        notes.push("K は完全グラフ（番号が 2 つなら完全 2 部グラフ）と読みました".into());
        return Some(format!("{heads}({}{text}{rest})", &squeezed[..at]));
    }
    let end = sheet.lines.iter().position(|l| l.trim() == row).unwrap_or(sheet.lines.len());
    let kind = sheet.lines[..end].iter().find_map(|l| l.trim().split_once('は').map(|(_, w)| w.trim().to_string()));
    let (tree, plane) = match kind.as_deref() {
        Some("木") => (true, false),
        Some("連結な平面グラフ" | "連結平面グラフ" | "連結な平面的グラフ") => (false, true),
        _ => (false, false),
    };
    let summed = degrees(row, "(2e)");
    if summed == row && !tree && !plane {
        return None;
    }
    // e・v・f は、辺・頂点・面の数。e は指数関数の底と紛れるので q に
    let counted = |l: &str| -> Option<String> {
        let mut t: String = l.replace("(2e)", "(2q)").chars().filter(|c| !c.is_whitespace()).collect();
        t = t.replace("abs(E)", "q").replace("abs(V)", "p").replace("abs(F)", "r");
        if tree || plane {
            t = t.replace('E', "q").replace('V', "p").replace('F', "r");
        }
        (!t.contains(['V', 'E', 'F', '@'])).then_some(t)
    };
    let mut t = counted(&summed)?;
    // 上の行の、頂点・辺・面の数の条件 |V|=5
    let relation = |l: &str| l.contains(['=', '<', '>', '≤', '≥', '≠']) && !l.contains(['は', '⦃', '⟦', '⇒', '⇔', '∈']);
    let mut given: Vec<String> = Vec::new();
    for l in sheet.lines[..end].iter().map(|l| l.trim()).filter(|l| *l != row && relation(l) && ["abs(V)", "abs(E)", "abs(F)"].iter().any(|w| l.replace(' ', "").contains(w))) {
        given.push(counted(&degrees(l, "(2e)"))?);
    }
    // 条件の等式で、1 つの文字を消す
    let (heads, why) = if tree {
        t = t.replace('q', "(p-1)");
        given.iter_mut().for_each(|g| *g = g.replace('q', "(p-1)"));
        ("@forall(p∈ℕ) ", "木の辺の数は |V| − 1")
    } else if plane {
        if !t.contains('r') && !given.iter().any(|g| g.contains('r')) {
            return None;
        }
        t = t.replace('r', "(q-p+2)");
        given.iter_mut().for_each(|g| *g = g.replace('r', "(q-p+2)"));
        // 連結なグラフでは q ≥ p − 1
        given.insert(0, "q>=p-1".into());
        ("@forall(p∈ℕ) @forall(q∈ℕ) ", "連結な平面グラフの面の数は |E| − |V| + 2（オイラーの公式）")
    } else {
        ("@forall(p∈ℕ) @forall(q∈ℕ) ", "次数の和は、どの辺も両端で 1 回ずつ数えるので 2|E|（握手の補題）")
    };
    let judged = |claim: &str| -> Option<(bool, Vec<(String, String)>)> {
        let claim = if given.is_empty() { format!("({claim})") } else { format!("({}⇒({claim}))", given.iter().map(|g| format!("({g})")).collect::<Vec<_>>().join("∧")) };
        let f = parse_formula(&format!("{heads}{claim}"), &[]).ok()?;
        crate::expand::isolated(|| crate::judge::known(&f, sheet.params))
    };
    let (truth, at) = judged(&t)?;
    // 満たす数の無い条件からは、何でも出てしまう
    let rows = given.len() - usize::from(plane);
    if truth && rows > 0 && judged("0=1")?.0 {
        return None;
    }
    notes.push(format!("V・E はグラフの頂点・辺の集合と読みました。{why}{}", if rows == 0 { String::new() } else { format!("。上の {rows} 行を条件にしました") }));
    let shown: Vec<String> = at.iter().filter_map(|(n, v)| Some(format!("{} {v}", match n.as_str() { "p" => "|V|", "q" => "|E|", _ => return None }))).collect();
    let kind = if truth { "成り立つ（真）".to_string() } else { format!("成り立たない（偽）{}", if shown.is_empty() { String::new() } else { format!("。反例: {}", shown.join("、")) }) };
    Some(answer(Answer { kind, latex: String::new() }))
}
