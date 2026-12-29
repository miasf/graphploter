//! 点の族を結ぶ折れ線 $\bigcup_{j=0}^{n-1}[p_j,p_{j+1}]$・有限個の点の凸包 $\operatorname{conv}\{p_1,\dots,p_n\}$ と、その合併の行を、1 つの形
//! `@hulls(((文字),(番号の条件),(点,点,…),(0)); 名前; …)` に直す段。図と文は [`crate::views::hulls`]。
//!
//! | 書き方 | 直した文 |
//! |---|---|
//! | `C=⦃x∣@bigcup(j; 0<=j<=n-1) (p_(j)<=x<=p_(j+1))⦄` | `C=@hulls(((j),(0<=j<=n-1),(p_(j),p_(j+1)),(0)))` |
//! | `K_(k)=C∪@bigcup(j; 0<=j<=k-1) {conv} (0,p_(j),p_(j+1))` | `K_(k)=@hulls(C;((j),(0<=j<=k-1),(0,p_(j),p_(j+1)),(0)))` |
//! | `{conv} ⦃p_(j)∣1<=j<=n⦄` | 平面で点が少なければ `{conv} (p_(1),…)`（今までの多角形）。ほかは、4 つ目が `(1)`（番号の全部で 1 つの凸包） |
//!
//! - **点か数かは、名前を決めた行の右辺で決める**（組 $(a,b)$ なら点）。両端が数の $\bigcup_j[a_j,b_j]$ は、今までの数直線の区間で、ここでは触らない
//! - $0$ は原点（点と並べて書いたときだけ）
//! - 平面の、番号の無い `{conv} (p,q,r)` は、今までの多角形のまま（所属・面積の道がある）

use super::{Read, Sheet};
use crate::generic::Scan;
use crate::parser::{Rel, Tok};
use crate::views::set_of_sets::{matching, split};

/// 直した右辺の命令
pub(crate) const NAME: &str = "hulls";
/// 今までの多角形に渡す点の数（これより多ければ、頂点の図だけにする）
const FEW: i64 = 64;

/// 式の値が点なら、その成分の数（名前は、決めた行の右辺をたどる）。数・分からないものは None
fn dims(text: &str, sheet: &Sheet, depth: usize) -> Option<usize> {
    let text = text.trim();
    if depth > 12 {
        return None;
    }
    if text.starts_with('(') && matching(text) == Some(text.len() - 1) {
        let parts = split(&text[1..text.len() - 1], |c| c == ',');
        return match parts.as_slice() {
            [one] => dims(one, sheet, depth + 1),
            _ if parts.contains(&"…") => None,
            _ => Some(parts.len()),
        };
    }
    let s = Scan::new(text)?;
    let mut k = 0;
    while k < s.len_tokens() {
        let group = |k: usize| (s.tok(k) == Some(&Tok::LParen)).then(|| s.close(k)).flatten();
        match s.tok(k)? {
            // 場合分けは、初めの場合
            Tok::Op(o) if o == "cases" => {
                let end = group(k + 1)?;
                let inner = s.chars(s.start(k + 2), s.start(end));
                let first = *split(split(&inner, |c| c == ';').first()?, |c| c == ',').first()?;
                return dims(first, sheet, depth + 1);
            }
            // 関数の値・ノルムは数
            Tok::Func(_) | Tok::Op(_) => k = group(k + 1).map_or(k + 1, |e| e + 1),
            Tok::LParen => {
                let end = s.close(k)?;
                if let Some(n) = dims(&s.chars(s.start(k), s.end(end)), sheet, depth + 1) {
                    return Some(n);
                }
                k = end + 1;
            }
            Tok::Var(v) => {
                let (name, sub) = (v.clone(), s.tok(k + 1) == Some(&Tok::Sub));
                if let Some(n) = named_dims(&name, sub, sheet, depth) {
                    return Some(n);
                }
                k = if sub { group(k + 2).map_or(k + 2, |e| e + 1) } else { k + 1 };
            }
            _ => k += 1,
        }
    }
    None
}

/// 名前 `p`・`p_(j)`・`p_3` が点なら、成分の数
fn named_dims(name: &str, sub: bool, sheet: &Sheet, depth: usize) -> Option<usize> {
    if sheet.params.contains_key(name) {
        return None;
    }
    let base = name.trim_end_matches(|c: char| c.is_ascii_digit());
    for l in &sheet.lines {
        let Some(s) = Scan::new(l) else { continue };
        let Some(Tok::Var(head)) = s.tok(0) else { continue };
        let family = s.tok(1) == Some(&Tok::Sub);
        let eq = if family { s.close(2)? + 1 } else { 1 };
        let own = if family {
            head == name && sub || head == base && base != name
        } else if sub {
            // 番号ごとに 1 行ずつ決めた点 p_1=…, p_2=… の p_(j)
            head.strip_prefix(name).is_some_and(|d| !d.is_empty() && d.bytes().all(|b| b.is_ascii_digit()))
        } else {
            head == name
        };
        if !own || s.tok(eq) != Some(&Tok::Rel(Rel::Eq)) {
            continue;
        }
        let right = s.from(eq + 1);
        let body = match right.trim().strip_prefix(super::index_rows::NAME).and_then(|r| r.strip_suffix(')')) {
            Some(inner) => split(inner, |c| c == ';').get(2)?.to_string(),
            None => split(&right, |c| c == ',').first()?.to_string(),
        };
        return dims(&body, sheet, depth + 1);
    }
    None
}

/// 部品の並び。`own` は、今までの道では読めない部品があるか
#[derive(Default)]
struct Pieces {
    out: Vec<String>,
    own: bool,
}

/// 番号の付いた部品の、文字と条件
#[derive(Clone, Default)]
struct Run {
    letters: Vec<String>,
    conditions: Vec<String>,
}

impl Run {
    fn piece(&self, points: &str, whole: bool) -> String {
        // 字句の i は虚数単位なので、番号の文字は別の字に
        let mut texts = [self.letters.join(","), if self.conditions.is_empty() { "⊤".into() } else { self.conditions.join("∧") }, points.to_string()];
        if self.letters.iter().any(|l| l == "i") {
            let used = |v: &str| texts.iter().any(|t| super::index_rows::has_letter(t, v));
            if let Some(to) = ["j", "k", "l", "m", "p", "q", "r", "s", "h", "g"].into_iter().find(|v| !used(v)) {
                texts = texts.map(|t| super::index_rows::renamed(&t, "i", to).unwrap_or(t));
            }
        }
        let [letters, conditions, points] = texts;
        format!("(({letters}),({conditions}),({points}),({}))", u8::from(whole))
    }
}

/// `@bigcup(文字; 条件) 中身` の、文字・条件・中身
fn union(text: &str) -> Option<(Run, &str)> {
    let rest = text.trim().strip_prefix("@bigcup")?;
    let end = matching(rest).filter(|_| rest.is_char_boundary(1))?;
    let parts = split(&rest[1..end], |c| c == ';');
    let [letters, condition] = parts.as_slice() else { return None };
    let conditions = if *condition == "⊤" { Vec::new() } else { vec![condition.to_string()] };
    Some((Run { letters: split(letters, |c| c == ',').into_iter().map(String::from).collect(), conditions }, rest[end + 1..].trim()))
}

fn both(a: &Run, b: Run) -> Run {
    Run { letters: a.letters.iter().cloned().chain(b.letters).collect(), conditions: a.conditions.iter().cloned().chain(b.conditions).collect() }
}

/// 並べた点の中に、点と分かるものがあるか（`0` は原点）
fn points(items: &[&str], sheet: &Sheet) -> Option<usize> {
    items.iter().find_map(|t| dims(t, sheet, 0))
}

/// 集合の文を部品に。点の集まりと分からなければ None
fn pieces(text: &str, run: &Run, sheet: &Sheet, depth: usize) -> Option<Pieces> {
    let mut text = text.trim();
    while text.starts_with('(') && matching(text) == Some(text.len() - 1) {
        text = text[1..text.len() - 1].trim();
    }
    if depth > 12 {
        return None;
    }
    let parts = split(text, |c| c == '∪');
    if parts.len() > 1 {
        let mut all = Pieces::default();
        let mut lost = false;
        for p in parts {
            match pieces(p, run, sheet, depth + 1) {
                Some(x) => {
                    all.out.extend(x.out);
                    all.own |= x.own;
                }
                None => lost = true,
            }
        }
        return (!lost).then_some(all);
    }
    let moving = !run.letters.is_empty();
    let one = |points: &str, own: bool| Some(Pieces { out: vec![run.piece(points, false)], own: own || moving });
    if let Some((r, body)) = union(text) {
        return pieces(body, &both(run, r), sheet, depth + 1).map(|p| Pieces { own: true, ..p });
    }
    // 線分 [A,B]
    if let Some(inner) = text.strip_prefix('[').and_then(|t| t.strip_suffix(']')).filter(|_| matching(text) == Some(text.len() - 1)) {
        let ends = split(inner, |c| c == ',');
        return if ends.len() == 2 && points(&ends, sheet).is_some() { one(inner, depth > 0) } else { None };
    }
    if let Some(rest) = text.strip_prefix("{conv}").map(str::trim) {
        if rest.starts_with('(') && matching(rest) == Some(rest.len() - 1) {
            let inner = &rest[1..rest.len() - 1];
            let items = split(inner, |c| c == ',');
            // 名前 1 つの `conv(P)` は、点の並び・集合の名前
            let n = points(&items, sheet).filter(|_| items.len() > 1)?;
            return one(inner, n > 2);
        }
        let inner = rest.strip_prefix('⦃')?.strip_suffix('⦄')?;
        let bar = split(inner, |c| c == '∣');
        let [point, condition] = bar.as_slice() else { return None };
        dims(point, sheet, 0)?;
        let s = Scan::new(condition)?;
        let letters: Vec<String> = (0..s.len_tokens())
            .filter_map(|k| super::entries::letter(s.tok(k)))
            .filter(|v| super::index_rows::has_letter(point, v) && !sheet.params.contains_key(v) && !run.letters.contains(v))
            .fold(Vec::new(), |mut a, v| {
                if !a.contains(&v) {
                    a.push(v);
                }
                a
            });
        if letters.is_empty() || moving {
            return None;
        }
        return Some(Pieces { out: vec![Run { letters, conditions: vec![condition.to_string()] }.piece(point, true)], own: true });
    }
    // 区間の族と同じ形で来る ⦃x∣@bigcup(j; …) (p_(j)<=x<=p_(j+1))⦄
    if let Some(inner) = text.strip_prefix('⦃').and_then(|t| t.strip_suffix('⦄')) {
        let bar = split(inner, |c| c == '∣');
        let [v, body] = bar.as_slice() else { return None };
        let (r, chain) = match union(body) {
            Some((r, b)) => (r, b),
            None => (Run::default(), *body),
        };
        let chain = chain.strip_prefix('(').and_then(|c| c.strip_suffix(')')).unwrap_or(chain);
        let ends: Vec<&str> = chain.split("<=").map(str::trim).collect();
        let [a, x, b] = ends.as_slice() else { return None };
        let closed = x == v && !a.contains(['<', '>', '=']) && !b.contains(['<', '>', '=']);
        let _ = points(&[a, b], sheet).filter(|_| closed)?;
        return Some(Pieces { out: vec![both(run, r).piece(&format!("{a},{b}"), false)], own: true });
    }
    // ほかの行で決めた折れ線・凸包
    let (name, index) = match text.split_once("_(") {
        Some((n, i)) => (n, i.strip_suffix(')')),
        None => (text, None),
    };
    if moving {
        return None;
    }
    // 自分を使う定義 A=A∪A・A=B∪C, B=A は、たどるほど枝が増えて終わらない
    let _open = Following::enter(text)?;
    if !held(name, index.is_some(), sheet, depth) {
        // 多角形として決めた T=conv{p,q,r} は、その部品を
        let own = |l: &String| head(l).filter(|h| h.0 == name && h.1.is_none() && index.is_none()).and_then(|h| pieces(h.2, run, sheet, depth + 1));
        return sheet.lines.iter().find_map(own);
    }
    Some(Pieces { out: vec![text.to_string()], own: true })
}

thread_local! {
    /// 右辺をたどっている途中の名前
    static FOLLOWING: std::cell::RefCell<Vec<String>> = const { std::cell::RefCell::new(Vec::new()) };
}

/// 名前をたどっている間の印（捨てると戻る）
struct Following;

impl Following {
    /// もうたどっている途中の名前なら None
    fn enter(name: &str) -> Option<Following> {
        FOLLOWING.with(|f| {
            let mut f = f.borrow_mut();
            (!f.iter().any(|n| n == name)).then(|| {
                f.push(name.into());
                Following
            })
        })
    }
}

impl Drop for Following {
    fn drop(&mut self) {
        FOLLOWING.with(|f| f.borrow_mut().pop());
    }
}

/// 名前が、この段の行（`C=…`・`K_(k)=…`）で決めたものか
fn held(name: &str, indexed: bool, sheet: &Sheet, depth: usize) -> bool {
    let base = name.trim_end_matches(|c: char| c.is_ascii_digit() || c == '_');
    let digits = base != name;
    sheet.lines.iter().filter_map(|l| head(l)).any(|(n, letter, right)| {
        let own = if letter.is_some() { n == name && indexed || n == base && digits } else { n == name && !indexed };
        own && (right.starts_with(&format!("@{NAME}(")) || pieces(right, &Run::default(), sheet, depth + 1).is_some_and(|p| p.own))
    })
}

/// 行 `C=右辺`・`K_(k)=右辺` の、名前・番号の文字・右辺
fn head(line: &str) -> Option<(&str, Option<&str>, &str)> {
    let (left, right) = line.split_once('=')?;
    let left = left.trim();
    let word = |t: &str| !t.is_empty() && t.trim_start_matches('{').trim_end_matches('}').chars().all(|c| c.is_alphanumeric() || c == '_');
    let (name, letter) = match left.split_once("_(") {
        Some((n, l)) => (n, Some(l.strip_suffix(')')?)),
        None => (left, None),
    };
    (word(name) && letter.is_none_or(|l| l.chars().count() == 1 && word(l))).then_some((name, letter, right.trim()))
}

/// $\operatorname{conv}\{p_i\}_{i=1}^n$（`{conv} @nodes(p_(i),i,1,n)` で来る）を、条件で書いた形に
fn ranged(line: &str, sheet: &Sheet) -> Option<String> {
    const MARK: &str = "{conv} @nodes(";
    let at = line.find(MARK)?;
    let open = at + MARK.len() - 1;
    let end = open + matching(&line[open..])?;
    let parts = split(&line[open + 1..end], |c| c == ',');
    let [point, letter, lo, hi] = parts.as_slice() else { return None };
    dims(point, sheet, 0)?;
    Some(format!("{}{{conv}} ⦃{point}∣{lo}<={letter}<={hi}⦄{}", &line[..at], &line[end + 1..]))
}

/// 平面の `{conv} ⦃E∣a<=j<=b⦄` で点が少ないものを、点を書き並べた形に（今までの多角形）
fn listed(line: &str, sheet: &Sheet, used: &mut Vec<String>) -> Option<String> {
    const MARK: &str = "{conv} ⦃";
    let at = line.find(MARK)?;
    let open = at + MARK.len() - '⦃'.len_utf8();
    let end = open + matching(&line[open..])?;
    let bar = split(&line[open + '⦃'.len_utf8()..end], |c| c == '∣');
    let [point, condition] = bar.as_slice() else { return None };
    let (v, (lo, hi)) = super::entries::condition(condition)?;
    if dims(point, sheet, 0)? > 2 {
        return None;
    }
    let mut mine = Vec::new();
    let (lo, hi) = (super::fills::whole(&lo, sheet, &mut mine)?, super::fills::whole(&hi, sheet, &mut mine)?);
    if hi < lo || hi - lo >= FEW {
        return None;
    }
    used.append(&mut mine);
    let items = (lo..=hi).map(|k| super::entries::placed(point, &[(&v, k.to_string())])).collect::<Option<Vec<_>>>()?;
    // 1 点だけの `(p_(1))` は点の並びでないので、同じ点をもう 1 つ
    let items = if items.len() == 1 { vec![items[0].clone(), items[0].clone()] } else { items };
    Some(format!("{}{{conv}} ({}){}", &line[..at], items.join(","), &line[end + '⦄'.len_utf8()..]))
}

pub(super) fn read(line: &str, sheet: &Sheet, _notes: &mut Vec<String>) -> Read {
    let mark = format!("@{NAME}(");
    if line.contains(&mark) || !sheet.lines.iter().any(|l| l.contains('∪') || l.contains("@bigcup(") || l.contains("{conv}") || l.contains(&mark)) {
        return Ok(None);
    }
    let mut used = Vec::new();
    let mut now = line.trim().to_string();
    while let Some(t) = ranged(&now, sheet) {
        now = t;
    }
    // 折れ線などと一緒でない `{conv} ⦃…⦄` だけ
    let text = |now: &str| head(now).map_or((String::new(), now.to_string()), |(_, _, r)| (now[..now.len() - r.len()].to_string(), r.to_string()));
    let mixed = pieces(&text(&now).1, &Run::default(), sheet, 0).is_some_and(|p| p.out.len() > 1);
    while let Some(t) = if mixed { None } else { listed(&now, sheet, &mut used) } {
        now = t;
    }
    let (left, right) = text(&now);
    if let Some(p) = pieces(&right, &Run::default(), sheet, 0).filter(|p| p.own) {
        return Ok(Some(format!("{left}@{NAME}({})", p.out.join(";"))));
    }
    if now == line.trim() {
        return Ok(None);
    }
    super::depends(&now, used);
    Ok(Some(now))
}
