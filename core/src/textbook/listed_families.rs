//! 番号ごとに 1 行ずつ決めた集合の族 $A_1=[0,1],\ A_2=[1,2],\ A_3=[2,3]$ の $\bigcup_{i=1}^3A_i$・$\bigcap_{i\in I}A_i$・$\sum_i\lvert A_i\rvert$・$\forall i\ A_i\subseteq B$ を、
//! 番号を 1 つずつ入れて開く。
//!
//! 番号の式で決めた族 $A_n=[0,n]$ は、今までの道が読むので、そのまま。番号のどれかに行が無ければ、足りない行を言う

use super::{Read, Sheet};
use crate::complex_rows::Page;
use crate::generic::Scan;
use crate::parser::Tok;
use crate::varieties::order_sums::{members, mentions, put, run, scope_end, term_end, whole};
use crate::views::set_of_sets::{braced, bare, matching, name_of, split};

/// 記号の頭と、つなぐ記号
const HEADS: [(&str, &str); 8] = [("@bigcup(", "∪"), ("@bigcap(", "∩"), ("@sum(", "+"), ("@prod(", "*"), ("@sumset(", "+"), ("@prodset(", "*"), ("@forall(", "∧"), ("@exists(", "∨")];

/// 番号ごとの行のある族の名前 `A_(…)` が、中身にあるか
fn numbered(body: &str, sheet: &Sheet) -> bool {
    Scan::new(body).is_some_and(|s| (0..s.len_tokens()).any(|k| matches!(s.tok(k), Some(Tok::Var(a)) if s.tok(k + 1) == Some(&Tok::Sub) && listed(a, sheet).next().is_some())))
}

/// 中身の `A_(i)` の、族の名前
fn families(body: &str, v: &str, sheet: &Sheet) -> Vec<String> {
    let Some(s) = Scan::new(body) else { return Vec::new() };
    let mut out: Vec<String> = Vec::new();
    for k in 0..s.len_tokens() {
        let Some(Tok::Var(a)) = s.tok(k) else { continue };
        let here = s.tok(k + 1) == Some(&Tok::Sub) && s.tok(k + 2) == Some(&Tok::LParen) && s.close(k + 2) == Some(k + 4) && s.chars(s.start(k + 3), s.end(k + 3)).trim() == v;
        if !here || out.contains(a) {
            continue;
        }
        // 番号の文字で決めた行 A_(n)=… があれば、族はそちら
        let own = sheet.others.iter().any(|l| l.split_once('=').is_some_and(|(h, _)| Scan::new(h).is_some_and(|h| matches!(h.tok(0), Some(Tok::Var(n)) if n == a) && h.tok(1) == Some(&Tok::Sub) && h.tok(2) == Some(&Tok::LParen))));
        if !own && listed(a, sheet).next().is_some() {
            out.push(a.clone());
        }
    }
    out
}

/// 集合の名前を付けた行 `A_1=…` の番号
fn listed<'a>(name: &'a str, sheet: &'a Sheet) -> impl Iterator<Item = i64> + 'a {
    sheet.others.iter().filter_map(move |l| {
        let (h, r) = l.split_once('=')?;
        let r = bare(r.trim());
        let set = braced(r).is_some() || r.starts_with(['⦃', '[', 'ℝ', 'ℤ', 'ℕ', 'ℚ', '∅']) || r.starts_with('(') && r.contains(',') || r.contains(['∪', '∩', '∖']);
        let k = name_of(h)?.strip_prefix(name)?.parse().ok()?;
        set.then_some(k)
    })
}

/// 点の組とも区間とも読める `(0,2)` か
fn pair(r: &str) -> bool {
    r.starts_with('(') && !r.contains(['⦃', '∪', '∩', '∖']) && matching(r) == Some(r.len() - 1) && split(&r[1..r.len() - 1], |c| c == ',').len() == 2
}

/// 開いた区間の集合の文
fn interval(r: &str) -> String {
    format!("⦃x∣x∈({r})⦄")
}

/// 中身の `A_(v)` が、集合の個数・長さ $\lvert A_v\rvert$・$\lambda(A_v)$ としてだけ使われているか
fn measured(body: &str, a: &str, v: &str, sheet: &Sheet) -> bool {
    let vectors = sheet.others.iter().filter_map(|l| l.split_once('=')).any(|(h, r)| name_of(h).and_then(|n| Some(n.strip_prefix(a)?.parse::<i64>().is_ok())) == Some(true) && pair(r.trim()));
    let tight: String = body.chars().filter(|c| !c.is_whitespace()).collect();
    let name = format!("{}_({})", crate::views::written(a).trim(), crate::views::written(v).trim());
    let norm = format!("abs({name})");
    let sized = [format!("{{lambda}}({name})"), format!("{{mu}}({name})")];
    let uses = |t: &str| tight.matches(t).count();
    uses(&name) == sized.iter().map(|t| uses(t)).sum::<usize>() + if vectors { 0 } else { uses(&norm) }
}

/// 番号の動く値の並び
fn values(head: &str, inner: &str, page: &Page) -> Option<(String, Vec<String>)> {
    let letter = |t: &str| name_of(t).or_else(|| (t.trim() == "i").then(|| "i".to_string()));
    match head {
        "@sum(" | "@prod(" => {
            let [v, lo, hi] = split(inner, |c| c == ',')[..] else { return None };
            Some((letter(v)?, run(whole(page, lo)?, whole(page, hi)?)?))
        }
        "@forall(" | "@exists(" => {
            let (v, set) = inner.split_once('∈')?;
            Some((letter(v)?, members(page, set)?))
        }
        _ => {
            let (v, cond) = inner.split_once(';')?;
            let v = letter(v)?;
            if let Some((l, set)) = cond.split_once('∈') {
                return (letter(l)? == v).then(|| members(page, set)).flatten().map(|m| (v, m));
            }
            // 1 ≤ i ≤ 3
            let ends: Vec<&str> = cond.split("<=").map(str::trim).collect();
            let [lo, i, hi] = ends[..] else { return None };
            (letter(i)? == v).then_some(())?;
            Some((v, run(whole(page, lo)?, whole(page, hi)?)?))
        }
    }
}

fn one(line: &str, sheet: &Sheet) -> Result<Option<String>, String> {
    // 番号の範囲の計算では、一覧の行のこの段をもう一度掛けない（自分に戻って終わらなくなる）
    let page = Page { lines: sheet.others.iter().filter(|l| !l.contains('@')).cloned().collect(), params: sheet.params };
    for (at, _) in line.match_indices('@') {
        let Some((head, sign)) = HEADS.into_iter().find(|h| line[at..].starts_with(h.0)) else { continue };
        let open = at + head.len() - 1;
        let Some(close) = matching(&line[open..]).map(|k| open + k) else { continue };
        let rest = &line[close + 1..];
        let Some(end) = (if matches!(sign, "∧" | "∨") { Some(scope_end(rest)) } else { term_end(rest) }) else { continue };
        let body = &rest[..end];
        // 族の行のある番号つきの名前が中身に無ければ、範囲を計算しない
        if !numbered(body, sheet) {
            continue;
        }
        let Some((v, list)) = values(head, &line[open + 1..close], &page) else { continue };
        let own = families(body, &v, sheet);
        if own.is_empty() || !mentions(body, &v) {
            continue;
        }
        // 和と積の中で開くのは、集合の大きさ |A_k|・λ(A_k)。a_1=(1,2) などのベクトルの和 Σ a_k は、今までの道で
        if matches!(sign, "+" | "*") && !own.iter().all(|a| measured(body, a, &v, sheet)) {
            continue;
        }
        for a in &own {
            let have: Vec<i64> = listed(a, sheet).collect();
            if let Some(k) = list.iter().find(|k| k.parse::<i64>().map_or(true, |k| !have.contains(&k))) {
                let shown = |k: &str| crate::expand::screen_name(&format!("{a}{k}"));
                return Err(format!("{} が決まっていません。{} のように、番号ごとの集合の行をそろえるか、番号の文字で {a}_n = … と決めてください", shown(k), have.first().map_or(String::new(), |k| format!("{} = …", shown(&k.to_string())))));
            }
        }
        // 数 2 つの組 B_1=(0,2) は点の定義と同じ形なので、集合の記号の中では区間をそのまま書く
        let literal = |a: &str, k: &str| -> Option<String> {
            let name = format!("{a}{k}");
            let r = page.lines.iter().chain(&sheet.others).find_map(|l| l.split_once('=').filter(|(h, _)| name_of(h).as_deref() == Some(&*name)).map(|(_, r)| r.trim().to_string()))?;
            pair(&r).then_some(r)
        };
        let sets = matches!(sign, "∪" | "∩");
        let Some(parts) = list.iter().map(|x| {
            // 族の番号は、名前の番号に（A_(1) を A_1 に）
            let t = put(body, &v, x)?;
            Some(own.iter().fold(t, |t, a| {
                let to = if sets { literal(a, x) } else { None }.map_or_else(|| format!("{}_{x}", crate::views::written(a)), |r| interval(&r));
                t.replace(&format!("{}_({x})", crate::views::written(a)), &to)
            }))
        }).collect::<Option<Vec<_>>>() else { continue };
        // 空の番号の和・合併は、別の段（空の添字）が読む
        if parts.is_empty() {
            continue;
        }
        let logic = matches!(sign, "∧" | "∨");
        let parts: Vec<String> = parts.iter().map(|p| if logic || matches!(sign, "+" | "*") { format!("({})", p.trim()) } else { p.trim().to_string() }).collect();
        // 行の全体が ∀ で、中身が集合の関係 1 つなら、主張を並べた行に（「かつ」の記号は、数の条件をつなぐ）
        let related = body.contains(['⊆', '⊂', '⊇', '⊃']) && !body.contains(['∧', '∨', '⇒', '⇔', '¬']);
        if sign == "∧" && line[..at].trim().is_empty() && rest[end..].trim().is_empty() && related {
            return Ok(Some(parts.iter().map(|p| bare(p).to_string()).collect::<Vec<_>>().join(", ")));
        }
        let joined = if parts.len() == 1 { parts[0].clone() } else { format!("({})", parts.join(sign)) };
        let mut tail = rest[end..].to_string();
        // 相手の辺の (1,2) も区間
        if let Some(other) = tail.trim().strip_prefix('=').map(str::trim).filter(|t| sets && joined.contains("⦃x∣x∈((") && pair(t)) {
            tail = format!("={}", interval(other));
        }
        return Ok(Some(format!("{}{joined}{tail}", &line[..at])));
    }
    Ok(None)
}

pub(super) fn read(line: &str, sheet: &Sheet, _: &mut Vec<String>) -> Read {
    if !line.contains("_(") || !line.contains('@') {
        return Ok(None);
    }
    let mut now: Option<String> = None;
    while let Some(t) = one(now.as_deref().unwrap_or(line), sheet)? {
        now = Some(t);
    }
    Ok(now)
}
