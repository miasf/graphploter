//! 頂点の集合 $V$ と辺の集合 $E$ で決めたグラフ $G=(V,E)$ の言葉。
//!
//! | 言葉 | 定義 |
//! |---|---|
//! | 連結 | どの 2 つの頂点も、辺をたどって行ける |
//! | 木・森 | 連結で閉路が無い・閉路が無い |
//! | 二部グラフ | 頂点を 2 つの組に分けて、どの辺も両端が別の組にできる |
//! | 完全グラフ・$k$-正則グラフ | どの 2 つの頂点も隣り合う・どの頂点の次数も $k$ |
//!
//! 辺は $\{1,2\}$ か $(1,2)$。向きは見ない（向きのあるグラフの「連結」は、弱い意味の連結）。
//! 定義の式 $\forall S\subseteq V\ (S=\varnothing\lor S=V\lor\exists u\in S\ \exists v\in V\setminus S\ \{u,v\}\in E)$ は、部分集合を 1 つずつ入れて決める（[`subsets`]）。

use super::*;

struct Graph {
    names: Vec<String>,
    edges: Vec<(usize, usize)>,
    /// 向きのある辺（組）で書いてあるか
    ordered: bool,
}

/// 並べた集合の元
fn members(sheet: &Sheet, t: &str) -> Option<Vec<String>> {
    let text = name_of(t).and_then(|n| sheet.row(&n)).unwrap_or_else(|| bare(t).to_string());
    if text == "∅" {
        return Some(Vec::new());
    }
    // 1 つだけの波括弧 {1} は、小数部分の記号で届く
    if let Some(one) = text.strip_prefix("@fracpart(").and_then(|t| t.strip_suffix(')')) {
        return Some(vec![tight(one)]);
    }
    let inner = braced(&text)?;
    if !outside(inner, |c| c == '∣').is_empty() {
        return None;
    }
    let items: Vec<&str> = split(inner, |c| c == ',');
    // {1,2,…,5} の間の整数
    if let [a, .., dots, b] = items.as_slice() {
        if matches!(*dots, "…" | "⋯" | "..." | "@dots") {
            let (a, b): (i64, i64) = (a.parse().ok()?, b.parse().ok()?);
            return Some((a..=b).map(|k| k.to_string()).collect());
        }
    }
    Some(items.iter().map(|x| tight(x)).filter(|x| !x.is_empty()).collect())
}

fn graph(sheet: &Sheet, t: &str) -> Option<Result<Graph, String>> {
    let t = stated(t);
    let text = name_of(t).and_then(|n| sheet.page.value(&n)).unwrap_or_else(|| t.to_string());
    let text = text.trim();
    let inner = text.strip_prefix('(').filter(|_| matching(text) == Some(text.len() - 1))?.strip_suffix(')')?;
    let [v, e] = split(inner, |c| c == ',')[..] else { return None };
    let (mut names, list) = (members(sheet, v)?, members(sheet, e)?);
    names.dedup();
    let mut edges = Vec::new();
    let mut ordered = false;
    for x in &list {
        let ends = match braced(x) {
            Some(i) => split(i, |c| c == ','),
            None => {
                ordered = true;
                split(x.strip_prefix('(')?.strip_suffix(')')?, |c| c == ',')
            }
        };
        let place = |n: &str| names.iter().position(|m| m == n);
        let ends = match ends[..] {
            // {1} は、1 から 1 への辺
            [a] => (a, a),
            [a, b] => (a, b),
            _ => return None,
        };
        match (place(ends.0), place(ends.1)) {
            (Some(a), Some(b)) => edges.push((a.min(b), a.max(b))),
            _ => return Some(Err(format!("辺 {} の端に、頂点の集合に無いものがあります", show(x)))),
        }
    }
    edges.sort_unstable();
    edges.dedup();
    Some(Ok(Graph { names, edges, ordered }))
}

impl Graph {
    /// 頂点ごとの、つながった部分の番号と、たどって付けた 2 色（隣り合う同じ色の辺があれば、その辺）
    fn parts(&self) -> (Vec<usize>, Option<(usize, usize)>) {
        let n = self.names.len();
        let (mut part, mut color) = (vec![usize::MAX; n], vec![false; n]);
        let mut count = 0;
        for start in 0..n {
            if part[start] != usize::MAX {
                continue;
            }
            part[start] = count;
            let mut stack = vec![start];
            while let Some(v) = stack.pop() {
                for (a, b) in &self.edges {
                    for (p, q) in [(*a, *b), (*b, *a)] {
                        if p == v && part[q] == usize::MAX {
                            part[q] = count;
                            color[q] = !color[v];
                            stack.push(q);
                        }
                    }
                }
            }
            count += 1;
        }
        (part, self.edges.iter().find(|(a, b)| color[*a] == color[*b]).copied())
    }

    fn degree(&self, v: usize) -> usize {
        self.edges.iter().map(|(a, b)| usize::from(*a == v) + usize::from(*b == v)).sum()
    }

    fn edge(&self, (a, b): (usize, usize)) -> String {
        format!("{{{}, {}}}", self.names[a], self.names[b])
    }

    fn list(&self, at: impl Iterator<Item = usize>) -> String {
        format!("{{{}}}", at.map(|k| self.names[k].clone()).collect::<Vec<_>>().join(", "))
    }
}

pub(super) fn read(sheet: &mut Sheet, s: &Said) -> Text {
    let word = s.word.strip_suffix("なグラフ").or_else(|| s.word.strip_suffix("グラフ")).or_else(|| s.word.strip_suffix("graph")).unwrap_or(&s.word);
    let regular = word.strip_suffix("正則").or_else(|| word.strip_suffix("regular")).map(|k| k.trim_end_matches(['-', '−', '次']).to_string());
    if !is(word, &["連結", "connected", "木", "tree", "森", "forest", "二部", "2部", "bipartite", "完全", "complete", "閉路をもつ", "cyclic"]) && regular.is_none() {
        return Ok(None);
    }
    let g = match graph(sheet, s.subject) {
        Some(g) => g?,
        None => return Ok(None),
    };
    let n = g.names.len();
    if n == 0 {
        return Err("頂点の無いグラフの性質は、本によって決め方が違うので、答えません".into());
    }
    let (part, clash) = g.parts();
    let count = part.iter().max().map_or(0, |k| k + 1);
    let split_text = || format!("{} と残りの頂点の間に辺がありません", g.list((0..n).filter(|k| part[*k] == 0)));
    // 辺の数が「頂点の数 − つながった部分の数」より多ければ、閉路がある
    let cyclic = g.edges.len() > n - count;
    if g.ordered {
        sheet.note("辺の向きは見ていません");
    }
    let (truth, why, by) = match word {
        w if is(w, &["連結", "connected"]) => (count == 1, if count == 1 { "どの頂点へも、辺をたどって行けます".to_string() } else { split_text() }, "どの 2 つの頂点も、辺をたどって行ける"),
        w if is(w, &["木", "tree"]) => {
            let why = match (count == 1, cyclic) {
                (true, false) => format!("連結で、辺の数 {} が頂点の数 {n} より 1 小さい", g.edges.len()),
                (false, _) => format!("連結でない。{}", split_text()),
                _ => format!("閉路があります（辺の数 {}、頂点の数 {n}）", g.edges.len()),
            };
            (count == 1 && !cyclic, why, "連結で、閉路が無い")
        }
        w if is(w, &["森", "forest"]) => (!cyclic, format!("頂点 {n} 個・辺 {} 本・つながった部分 {count} 個", g.edges.len()), "閉路が無い"),
        w if is(w, &["閉路をもつ", "cyclic"]) => (cyclic, format!("頂点 {n} 個・辺 {} 本・つながった部分 {count} 個", g.edges.len()), "同じ辺を 2 回通らずに、元の頂点へ戻る道がある"),
        w if is(w, &["二部", "2部", "bipartite"]) => {
            let why = match clash {
                None => "辺をたどって交互に 2 つの組へ分けられます".to_string(),
                Some(e) => format!("辺をたどって交互に 2 つの組へ分けると、辺 {} の両端が同じ組になります", g.edge(e)),
            };
            (clash.is_none(), why, "頂点を 2 つの組に分けて、どの辺も両端が別の組にできる")
        }
        w if is(w, &["完全", "complete"]) => {
            let missing = (0..n).flat_map(|a| (a + 1..n).map(move |b| (a, b))).find(|e| !g.edges.contains(e));
            (missing.is_none(), missing.map_or_else(|| format!("{n} 個の頂点の、どの 2 つの間にも辺があります"), |e| format!("辺 {} がありません", g.edge(e))), "どの 2 つの頂点も、辺で結ばれている")
        }
        _ => {
            let k = regular.unwrap_or_default();
            let want = if k.is_empty() { g.degree(0) } else { k.trim_start_matches('a').parse().map_err(|_| "次数を、3-正則グラフのように数で書いてください".to_string())? };
            let other = (0..n).find(|v| g.degree(*v) != want);
            (other.is_none(), other.map_or_else(|| format!("どの頂点の次数も {want} です"), |v| format!("頂点 {} の次数は {} です", g.names[v], g.degree(v))), "どの頂点の次数（集まる辺の数）も同じ")
        }
    };
    sheet.by(by);
    if sheet.whole {
        return sheet.verdict(truth, &why).map(Some);
    }
    // ほかの文とつないだ文の中では、数の真偽に
    Ok(Some(if truth { "0=0".into() } else { "0=1".into() }))
}

/// $\forall S\subseteq V$・$\exists S\subseteq V$ の中に ∀・∃ のある文: 並べた集合 $V$ の部分集合を 1 つずつ入れた文に
pub(super) fn subsets(sheet: &mut Sheet, name: &str, base: &str, some: bool, body: &str) -> Text {
    let Some(v) = members(sheet, base) else { return Ok(None) };
    let mut left = Vec::new();
    // 空の集合・全体から先に。長さは、時間で区切る
    let total = 1u128.checked_shl(v.len() as u32).unwrap_or(u128::MAX);
    let mut mask = 0u128;
    while mask < total {
        if crate::timing::overtime() || mask > 1 << 20 {
            return Err(format!("{} の部分集合が多すぎて、時間の中に全部は調べられませんでした", show(base)));
        }
        let own: Vec<&str> = v.iter().enumerate().filter(|(k, _)| mask >> k & 1 == 1).map(|x| x.1.as_str()).collect();
        let set = if own.is_empty() { "∅".to_string() } else { format!("⦃{}⦄", own.join(",")) };
        let rest: Vec<&str> = v.iter().enumerate().filter(|(k, _)| mask >> k & 1 == 0).map(|x| x.1.as_str()).collect();
        let Some(truth) = value(sheet, body, name, &set, base, &rest) else { return Ok(None) };
        if truth == some {
            let word = if some { "例" } else { "反例" };
            let shown = if own.is_empty() { "∅".to_string() } else { format!("{{{}}}", own.join(", ")) };
            left.push(format!("{word}: {} = {shown}", crate::expand::screen_name(name)));
            break;
        }
        mask += 1;
    }
    let truth = some != left.is_empty();
    let why = left.pop().unwrap_or_else(|| format!("{} の部分集合 {total} 個を、すべて調べました", show(base)));
    sheet.verdict(truth, &why).map(Some)
}

/// 部分集合を入れた文の真偽。使う形は、∀・∃ で並べた集合を動く文と、∈・∉・=・≠ だけ
fn value(sheet: &Sheet, text: &str, s: &str, set: &str, base: &str, rest: &[&str]) -> Option<bool> {
    let t = text.trim();
    if t.starts_with('(') && matching(t) == Some(t.len() - 1) {
        return value(sheet, &t[1..t.len() - 1], s, set, base, rest);
    }
    if let Some(r) = t.strip_prefix('¬') {
        return value(sheet, r, s, set, base, rest).map(|b| !b);
    }
    for (head, some) in [("@forall(", false), ("@exists(", true)] {
        if !t.starts_with(head) {
            continue;
        }
        let end = matching(&t[head.len() - 1..])? + head.len() - 1;
        let (v, range) = t[head.len()..end].split_once('∈')?;
        let v = name_of(v)?;
        for x in elements(sheet, range, s, set, base, rest)? {
            let body = crate::algebra::substitute(&t[end + 1..], &[&v], &[x])?;
            if value(sheet, &body, s, set, base, rest)? == some {
                return Some(some);
            }
        }
        return Some(!some);
    }
    for by in ['⇔', '⇒', '∨', '∧'] {
        let k = outside(t, |c| c == by);
        let Some((k, _)) = k.first().copied() else { continue };
        let (a, b) = (&t[..k], &t[k + by.len_utf8()..]);
        let a = value(sheet, a, s, set, base, rest)?;
        return match (by, a) {
            ('⇒', false) | ('∨', true) => Some(true),
            ('∧', false) => Some(false),
            _ => value(sheet, b, s, set, base, rest).map(|b| if by == '⇔' { a == b } else { b }),
        };
    }
    let (k, sign) = outside(t, |c| matches!(c, '∈' | '∉' | '=' | '≠')).first().copied()?;
    let (l, r) = (&t[..k], &t[k + sign.len_utf8()..]);
    let same = if matches!(sign, '∈' | '∉') {
        let x = normal(l);
        elements(sheet, r, s, set, base, rest)?.iter().any(|y| normal(y) == x)
    } else if let (Some(a), Some(b)) = (elements(sheet, l, s, set, base, rest), elements(sheet, r, s, set, base, rest)) {
        let sorted = |v: Vec<String>| {
            let mut v: Vec<String> = v.iter().map(|x| normal(x)).collect();
            v.sort();
            v.dedup();
            v
        };
        sorted(a) == sorted(b)
    } else if let (Ok(a), Ok(b)) = (bare(l).trim().parse::<f64>(), bare(r).trim().parse::<f64>()) {
        a == b
    } else {
        return None;
    };
    Some(same == matches!(sign, '∈' | '='))
}

/// 集合の文の元（`S`・`V`・`V∖S`・`E`・並べた集合）
fn elements(sheet: &Sheet, t: &str, s: &str, set: &str, base: &str, rest: &[&str]) -> Option<Vec<String>> {
    let t = bare(t);
    if let Some((a, b)) = t.split_once('∖') {
        if name_of(b).as_deref() == Some(s) && tight(a) == tight(base) {
            return Some(rest.iter().map(|x| x.to_string()).collect());
        }
        let out = elements(sheet, b, s, set, base, rest)?;
        return Some(elements(sheet, a, s, set, base, rest)?.into_iter().filter(|x| !out.contains(x)).collect());
    }
    if name_of(t).as_deref() == Some(s) {
        return members(sheet, set);
    }
    members(sheet, t)
}

/// 元の文を、比べられる形に（{2,1} は {1,2}）
fn normal(t: &str) -> String {
    let t = tight(t);
    let mut t = t.as_str();
    while t.starts_with('(') && matching(t) == Some(t.len() - 1) && split(&t[1..t.len() - 1], |c| c == ',').len() == 1 {
        t = &t[1..t.len() - 1];
    }
    if let Some(i) = braced(t) {
        let mut v: Vec<String> = split(i, |c| c == ',').iter().map(|x| normal(x)).collect();
        v.sort();
        v.dedup();
        return format!("⦃{}⦄", v.join(","));
    }
    if t.starts_with('(') && t.ends_with(')') {
        return format!("({})", split(&t[1..t.len() - 1], |c| c == ',').iter().map(|x| normal(x)).collect::<Vec<_>>().join(","));
    }
    t.to_string()
}
