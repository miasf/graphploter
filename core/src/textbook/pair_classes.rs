//! 2 つ組を並べた関係 $R=\{(1,2),(2,1),\dots\}$ の類 $[a]_R$（文書 42 の ST7）。定義 $\{r\mid(a,r)\in R\}$ のとおり、並べた組から元を集めた集合にするので、
//! 等しさ・∈・∪∩∖・個数・名前・図は、有限集合の今までの道が答える。
//!
//! - $a$ が数・スライダー・文字の元で、どの組の左とも同じか違うかが分かれば、元を並べた集合 `⦃1,2⦄`（無ければ `∅`）
//! - ∀ や ∃ で動かす文字なら、$[a]_R=[b]_R$ は $\forall r\,((a,r)\in R\iff(b,r)\in R)$（$r$ は $R$ に出てくる元の全部）、$x\in[a]_R$ は $(a,x)\in R$。
//!   どちらも定義そのままで、$R$ が同値関係かによらない
//! - $R$ が対称律・推移律を満たさなければ、そのまま集合として比べて、そう書く

use super::{Read, Sheet};
use crate::parser::Tok;
use crate::views::quotient::FINITE;
use crate::views::set_of_sets::{bare, braced, matching, name_of, split};

/// 並べた関係の組（左の元, 右の元）
type Pairs = Vec<(String, String)>;

/// 法則を調べる組の数の上限
const MOST: usize = 400;

/// 組の成分
fn components(text: &str) -> Vec<&str> {
    let t = text.trim();
    if super::classes::tuple(t).is_some() { split(&t[1..t.len() - 1], |c| c == ',') } else { vec![t] }
}

/// 元 1 つを、左右に分けた組
fn pair(item: &str) -> Option<(String, String)> {
    match components(item).as_slice() {
        [a, b] => Some((a.to_string(), b.to_string())),
        [a, b, c, d] => Some((format!("({a},{b})"), format!("({c},{d})"))),
        _ => None,
    }
}

/// 組を並べて決めた関係の名前なら、その組
pub(super) fn pairs(name: &str, sheet: &Sheet) -> Option<Pairs> {
    let own = name_of(name)?;
    if sheet.params.contains_key(&own) {
        return None;
    }
    let right = sheet.lines.iter().find_map(|l| l.split_once('=').filter(|(h, _)| name_of(h).as_ref() == Some(&own)).map(|p| p.1))?;
    let inner = braced(bare(right))?;
    if inner.contains(['∣', '…']) || inner.is_empty() {
        return None;
    }
    split(inner, |c| c == ',').into_iter().map(pair).collect()
}

/// 数とスライダーだけの式の値
fn value(text: &str, sheet: &Sheet) -> Option<f64> {
    let known = crate::parser::tokenize(text).ok()?.iter().all(|t| if let Tok::Var(v) = &t.tok { sheet.params.contains_key(v) } else { !matches!(t.tok, Tok::Sym(_)) });
    known.then(|| crate::equation::eval_constant_with(text, sheet.params).ok()).flatten().map(|v| v.0)
}

/// 2 つの元が同じか（近いだけで、同じか決められなければ None）
fn same(a: &str, b: &str, sheet: &Sheet) -> Option<bool> {
    let (p, q) = (components(a), components(b));
    if p.len() != q.len() {
        return Some(false);
    }
    let mut all = Some(true);
    for (x, y) in p.iter().zip(&q) {
        let one = if x == y {
            Some(true)
        } else {
            let (u, v) = (value(x, sheet)?, value(y, sheet)?);
            if u == v { Some(true) } else if (u - v).abs() > 1e-9 * (1.0 + u.abs()) { Some(false) } else { None }
        };
        match one {
            Some(false) => return Some(false),
            None => all = None,
            _ => {}
        }
    }
    all
}

/// $p$ と関係のある元（同じ元は 1 つ）。決められない組があれば None
fn related(p: &str, r: &Pairs, sheet: &Sheet) -> Option<Vec<String>> {
    // 組が 1 つも合わない理由が「文字のまま」のときに空と言わないよう、値が決まる元だけ
    components(p).iter().all(|c| value(c, sheet).is_some()).then_some(())?;
    let mut out: Vec<String> = Vec::new();
    for (a, b) in r {
        if same(a, p, sheet)? && !out.contains(b) {
            out.push(b.clone());
        }
    }
    // 1 つの数なら、小さい順
    if let Some(mut v) = out.iter().map(|t| super::classes::tuple(t).is_none().then(|| value(t, sheet)).flatten().map(|x| (x, t.clone()))).collect::<Option<Vec<_>>>() {
        v.sort_by(|a, b| a.0.total_cmp(&b.0));
        out = v.into_iter().map(|p| p.1).collect();
    }
    Some(out)
}

/// 対称律と推移律を満たすか（組が多い・決められないときは None）
fn lawful(r: &Pairs, sheet: &Sheet) -> Option<bool> {
    if r.len() > MOST {
        return None;
    }
    // 元に番号を付けて、番号の組で見る
    let mut items: Vec<&String> = Vec::new();
    let mut coded: Vec<(usize, usize)> = Vec::new();
    for (a, b) in r {
        let mut code = [0; 2];
        for (k, x) in [a, b].into_iter().enumerate() {
            let mut hit = None;
            for (j, y) in items.iter().enumerate() {
                if same(x, y, sheet)? {
                    hit = Some(j);
                    break;
                }
            }
            code[k] = hit.unwrap_or_else(|| {
                items.push(x);
                items.len() - 1
            });
        }
        coded.push((code[0], code[1]));
    }
    let on: std::collections::HashSet<(usize, usize)> = coded.iter().copied().collect();
    let swaps = on.iter().all(|&(a, b)| on.contains(&(b, a)));
    Some(swaps && on.iter().all(|&(a, b)| on.iter().filter(|x| x.0 == b).all(|&(_, c)| on.contains(&(a, c)))))
}

/// `@class(p,R)` 1 つ
struct Class {
    from: usize,
    to: usize,
    point: String,
    rel: String,
    pairs: Pairs,
}

fn classes(line: &str, sheet: &Sheet) -> Vec<Class> {
    const HEAD: &str = "@class(";
    line.match_indices(HEAD)
        .filter_map(|(from, _)| {
            let open = from + HEAD.len() - 1;
            let end = open + matching(&line[open..])?;
            let (point, rel) = line[open + 1..end].rsplit_once(',')?;
            // [p]_R ∈ X/R は、商の元の道
            let member = line[end + 1..].trim_start().strip_prefix(['∈', '∉']).is_some_and(|t| t.starts_with(FINITE));
            // f̄([x]) の [x] は、商の上の写像の引数
            let before = line[..from].trim_end().strip_suffix('(').unwrap_or_default();
            let argument = before.ends_with(|c: char| c.is_alphanumeric() || c == ')' || c == '}') && !["abs", "@forall", "@exists"].iter().any(|n| before.ends_with(n)) && line[end + 1..].trim_start().starts_with(')');
            let pairs = pairs(rel, sheet).filter(|_| !member && !argument)?;
            Some(Class { from, to: end + 1, point: point.trim().into(), rel: rel.trim().into(), pairs })
        })
        .collect()
}

/// 元を並べた集合の文（前後の文によって、集合と読まれる書き方にする）
fn written(list: &[String], before: &str, after: &str, sheet: &Sheet) -> String {
    let all = list.join(",");
    match (list.is_empty(), before.trim(), after.trim()) {
        (true, ..) => "∅".into(),
        // 行の全部
        (_, "", "") => {
            let v = super::letter(sheet, &all);
            format!("⦃{v}∣{v}∈⦃{all}⦄⦄")
        }
        // 名前の定義
        (_, b, "") if b.strip_suffix('=').is_some_and(|n| name_of(n).is_some()) => format!("(⦃{all}⦄)"),
        _ => format!("⦃{all}⦄"),
    }
}

/// 文 $(p,x)\in R$
fn holds(p: &str, x: &str, rel: &str) -> String {
    let all = [components(p), components(x)].concat().join(",");
    format!("(({all})∈{rel})")
}

/// 左の項 `x∈` の始まり
pub(super) fn left_term(text: &str) -> usize {
    let mut depth = 0i32;
    for (k, c) in text.char_indices().rev() {
        match c {
            ')' | ']' | '⦄' | '}' => depth += 1,
            '(' | '[' | '⦃' | '{' if depth == 0 => return k + c.len_utf8(),
            '(' | '[' | '⦃' | '{' => {
                depth -= 1;
                // ∀(a∈X) の後ろ
                if depth == 0 && ["@forall", "@exists", "@unique"].iter().any(|q| text[..k].ends_with(q)) {
                    return k + matching(&text[k..]).map_or(c.len_utf8(), |e| e + 1);
                }
            }
            '∧' | '∨' | '¬' | '⇒' | '⇔' | ',' | '∣' if depth == 0 => return k + c.len_utf8(),
            _ => {}
        }
    }
    0
}

pub(super) fn read(line: &str, sheet: &Sheet, notes: &mut Vec<String>) -> Read {
    if !line.contains("@class(") {
        return Ok(line.contains('⦃').then(|| defined(line, sheet)).flatten());
    }
    let all = classes(line, sheet);
    let Some(first) = all.first() else { return Ok(None) };
    let mut out = String::new();
    let mut from = 0;
    let mut k = 0;
    while let Some(c) = all.get(k) {
        k += 1;
        let list = related(&c.point, &c.pairs, sheet);
        if let Some(list) = list {
            out.push_str(&line[from..c.from]);
            out.push_str(&written(&list, &line[..c.from], &line[c.to..], sheet));
            from = c.to;
            continue;
        }
        let universe = || {
            let mut v: Vec<&str> = c.pairs.iter().map(|p| p.1.as_str()).collect();
            v.sort_unstable();
            v.dedup();
            format!("⦃{}⦄", v.join(","))
        };
        // 類どうしの等しさ
        let next = all.get(k).filter(|n| n.rel == c.rel && matches!(line[c.to..n.from].trim(), "=" | "≠"));
        if let Some(n) = next {
            let v = super::letter(sheet, line);
            let equal = format!("(@forall({v}∈{}) ({}⇔{}))", universe(), holds(&c.point, &v, &c.rel), holds(&n.point, &v, &c.rel));
            out.push_str(&line[from..c.from]);
            out.push_str(&if line[c.to..n.from].contains('≠') { format!("(¬{equal})") } else { equal });
            from = n.to;
            k += 1;
            continue;
        }
        // x ∈ [p]
        let before = line[..c.from].trim_end();
        if let Some((sign, before)) = ['∈', '∉'].into_iter().find_map(|s| before.strip_suffix(s).map(|b| (s, b))) {
            let start = left_term(before);
            if start >= from {
                out.push_str(&line[from..start]);
                let inside = holds(&c.point, &before[start..], &c.rel);
                out.push_str(&if sign == '∉' { format!(" (¬{inside})") } else { format!(" {inside}") });
                from = c.to;
                continue;
            }
        }
        out.push_str(&line[from..c.from]);
        let v = super::letter(sheet, line);
        out.push_str(&format!("⦃{v}∣{}⦄", holds(&c.point, &v, &c.rel)));
        from = c.to;
    }
    out.push_str(&line[from..]);
    let (p, r) = (crate::generic::atoms::shown(&first.point), crate::relation::sign_text(&first.rel));
    notes.push(match lawful(&first.pairs, sheet) {
        Some(true) => format!("[{p}] は、関係 {r} の同値類 {{r ∣ ({p}, r) ∈ {r}}} です"),
        Some(false) => format!("{r} は対称律か推移律を満たさない（同値関係でない）ので、[{p}] = {{r ∣ ({p}, r) ∈ {r}}} を、そのまま集合として読みました"),
        None => format!("[{p}] = {{r ∣ ({p}, r) ∈ {r}}} と読みました"),
    });
    let sliders: Vec<String> = sheet.params.keys().filter(|n| all.iter().any(|c| crate::generic::uses(&c.point, n) || c.pairs.iter().any(|(a, b)| crate::generic::uses(a, n) || crate::generic::uses(b, n)))).cloned().collect();
    super::depends(&out, all.iter().filter_map(|c| name_of(&c.rel)).chain(sliders).collect());
    Ok(Some(out))
}

/// 定義のままの $\{r\mid(a,r)\in R\}$ も、同じ集合に
fn defined(line: &str, sheet: &Sheet) -> Option<String> {
    if !line.contains('∣') || !line.contains('∈') {
        return None;
    }
    let mut out = String::new();
    let mut from = 0;
    let mut used = Vec::new();
    for (k, _) in line.match_indices('⦃') {
        let one = || {
            let end = k + matching(&line[k..])? + '⦄'.len_utf8();
            let inner = braced(&line[k..end])?;
            let [v, cond] = split(inner, |c| c == '∣')[..] else { return None };
            let (point, rel) = bare(cond).rsplit_once('∈')?;
            let parts = components(point);
            let (p, last) = match (parts.as_slice(), components(v).as_slice()) {
                ([p, last], [v]) if last == v => (p.to_string(), v.to_string()),
                ([a, b, c, d], [v, w]) if c == v && d == w => (format!("({a},{b})"), format!("{v},{w}")),
                _ => return None,
            };
            let r = pairs(rel, sheet)?;
            if last.split(',').any(|v| crate::generic::uses(&p, v)) {
                return None;
            }
            Some((end, related(&p, &r, sheet)?, name_of(rel)?))
        };
        if k < from {
            continue;
        }
        if let Some((end, list, rel)) = one() {
            out.push_str(&line[from..k]);
            out.push_str(&written(&list, &line[..k], &line[end..], sheet));
            used.push(rel);
            from = end;
        }
    }
    if from == 0 {
        return None;
    }
    out.push_str(&line[from..]);
    super::depends(&out, used);
    Some(out)
}
