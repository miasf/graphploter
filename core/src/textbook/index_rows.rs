//! 番号と範囲を付けた定義の行（族）を、計算エンジンの読む 1 つの形に直す段。
//!
//! | 書き方 | 直した文 |
//! |---|---|
//! | `x_(i)=i+a,1<=i<=n`（$x_i=i+a,\ 1\le i\le n$・$i=1,\dots,n$・$i\in I$） | `x_(i)=@indexed(i;;i+a;1<=i<=n)` |
//! | `T_(ijk)=…,(i,j,k)∈I^(3)` | `T_(i,j,k)=@indexed(i,j,k;;…;i∈I;j∈I;k∈I)` |
//! | `M_(ij)(a)=…` | `M_(i,j)(a)=@indexed(i,j;a;…)` |
//! | `C_(ijk)=[i,i+1)×…`（右辺が集合） | `C_(i,j,k)=[i,i+1)×…`（読むのは `views/families.rs`。範囲は [`outside`] が見る） |
//! | `a_(i)=…`（範囲の無い、番号 1 つの数列） | 番号の文字 i を、虚数単位と紛れない文字に替える（読むのは今までの数列） |
//! | `u_(i)^((0))=…,i∈ℤ/nℤ` と `u_(i)^((k+1))=…u_(i-1)^((k))…`（段の番号 k） | `u_(k,i)=@indexed((k),i;;…;k=0;…)` と `u_(k,i)=@indexed((k),i;;…u_(k-1,i-1)…;k>=1;…)`（1 つ目が段。番号の範囲は、書いた行と同じ） |
//! | 右辺の `{vec_e}_(i)`（$e_i$）・`{one_n}`（$\mathbf 1_n$） | `@unitvec(i,n)`・`@onesvec(n)`（次元が文から決まるとき。[`vectors`]） |
//! | 使う側の `T_(ljki)`・`T_123` | `T_(l,j,k,i)`・`T_(1,2,3)` |
//! | `@sumset(k; ⊤) T_(ijk)`（$\sum_kT_{ijk}$） | 族の範囲で埋める |
//!
//! - 値は [`crate::views::index_rows`] が、使う番号だけ計算する。範囲の外の番号は誤り（0 や端の値で埋めない）
//! - 1 から始まる大きさ 6 までの、番号 2 つの数の成分は、今までどおり行列（[`super::entries`]）
//! - 条件は 1 つずつ、計算エンジンの条件の文のまま持つ（`1<=i<j<=n`・`i∈I`・`i!=j`）。$i\in\mathbb Z/n\mathbb Z$ は `@cyclic(i,n)`

use std::borrow::Cow;
use std::cell::RefCell;
use std::collections::{BTreeMap, HashMap};

use super::{entries, Read, Sheet};
use crate::generic::Scan;
use crate::parser::{Rel, Tok};
use crate::views::set_of_sets::split;

/// 番号の前に書く名前。`psi_(` は、字句ではディガンマ関数 ψ の番号になるので、波括弧つきで
fn indexed_name(name: &str) -> String {
    match crate::views::written(name) {
        t if t == "psi" => "{psi}".into(),
        t => t,
    }
}


/// 直した定義の右辺の命令
pub(crate) const NAME: &str = "@indexed(";
/// 剰余の番号の条件 `@cyclic(i,n)`
pub(crate) const CYCLIC: &str = "@cyclic(";

/// 族の行 1 つ
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct Row {
    pub name: String,
    pub letters: Vec<String>,
    pub params: Vec<String>,
    pub body: String,
    pub conditions: Vec<String>,
    /// 右辺が集合か
    pub set: bool,
    /// 1 つ目の文字が段の番号か（$u_i^{(k)}$）
    pub staged: bool,
}

/// 式の一覧の、族の行
#[derive(Debug, Clone, Default)]
pub(crate) struct Table {
    /// 名前ごとの行（段の初めの行と次の行・範囲を分けた行は 2 つ以上）
    rows: BTreeMap<String, Vec<Row>>,
    /// 書いた行から
    lines: HashMap<String, Row>,
}

thread_local! {
    /// 右辺が集合で、範囲のある族（名前・文字・条件）
    static SETS: RefCell<Vec<Row>> = const { RefCell::new(Vec::new()) };
}

/// 式の一覧を読み直す前に、覚えた範囲を消す
pub(super) fn forget() {
    SETS.with(|s| s.borrow_mut().clear());
}

/// 右辺が集合の族 `name` の範囲の行
pub(crate) fn set_row(name: &str) -> Option<Row> {
    SETS.with(|s| s.borrow().iter().find(|r| r.name == name).cloned())
}

fn coordinate(v: &str) -> bool {
    matches!(v, "x" | "y" | "z" | "w" | "t" | "u" | "v")
}

impl Row {
    /// 直した行を読む
    pub(crate) fn parse(line: &str) -> Option<Row> {
        let (head, rest) = line.split_once("=@indexed(")?;
        let s = Scan::new(head)?;
        let Tok::Var(name) = s.tok(0)? else { return None };
        let inner = rest.trim_end().strip_suffix(')')?;
        let mut parts = split(inner, |c| c == ';').into_iter();
        let list = |t: &str| t.split(',').map(str::trim).filter(|t| !t.is_empty()).map(String::from).collect::<Vec<_>>();
        let (mut letters, params) = (list(parts.next()?), list(parts.next()?));
        let stage = letters.first().and_then(|l| l.strip_prefix('(')?.strip_suffix(')')).map(String::from);
        let staged = stage.is_some();
        if let Some(l) = stage {
            letters[0] = l;
        }
        let body = parts.next()?.to_string();
        Some(Row { name: name.clone(), letters, params, body, conditions: parts.map(String::from).collect(), set: false, staged })
    }

    fn text(&self) -> String {
        let params = if self.params.is_empty() { String::new() } else { format!("({})", self.params.join(",")) };
        let head = format!("{}_({}){params}", indexed_name(&self.name), self.letters.join(","));
        if self.set {
            return format!("{head}={}", self.body);
        }
        let conditions: String = self.conditions.iter().map(|c| format!(";{c}")).collect();
        let letters: Vec<String> = self.letters.iter().enumerate().map(|(k, l)| if k == 0 && self.staged { format!("({l})") } else { l.clone() }).collect();
        format!("{head}={NAME}{};{};{}{conditions})", letters.join(","), self.params.join(","), self.body)
    }

    /// 範囲の説明「1 ≤ i ≤ n、j ∈ I」
    pub(crate) fn shown(&self) -> String {
        let one = |c: &String| match cyclic(c) {
            Some((v, n)) => format!("{v} ∈ ℤ/{n}ℤ"),
            None => c.replace("<=", " ≤ ").replace(">=", " ≥ ").replace("!=", " ≠ ").replace('<', " < ").replace('>', " > ").replace('=', " = ").replace('∈', " ∈ ").replace('∣', " ∣ "),
        };
        self.conditions.iter().map(one).collect::<Vec<_>>().join("、")
    }
}

/// 剰余の番号の条件の、文字と法
pub(crate) fn cyclic(condition: &str) -> Option<(&str, &str)> {
    condition.strip_prefix(CYCLIC)?.strip_suffix(')')?.split_once(',')
}

/// 番号の文字 `from` を `to` に替える
pub(crate) fn renamed(text: &str, from: &str, to: &str) -> Option<String> {
    let s = Scan::new(text)?;
    let mut out = String::new();
    let mut at = 0;
    for k in (0..s.len_tokens()).filter(|&k| entries::letter(s.tok(k)).as_deref() == Some(from)) {
        out += &s.chars(at, s.start(k));
        out += to;
        at = s.end(k);
    }
    Some(out + &s.chars(at, s.len()))
}

/// 文の中の文字の字句に `v` があるか
pub(crate) fn has_letter(text: &str, v: &str) -> bool {
    Scan::new(text).is_some_and(|s| (0..s.len_tokens()).any(|k| entries::letter(s.tok(k)).as_deref() == Some(v)))
}

/// 外側の括弧 `(…)` が全体を囲んでいれば外す
fn bare(text: &str) -> &str {
    let t = text.trim();
    let whole = |t: &str| Scan::new(t).is_some_and(|s| s.tok(0) == Some(&Tok::LParen) && s.close(0) == s.len_tokens().checked_sub(1));
    if whole(t) { t[1..t.len() - 1].trim() } else { t }
}

/// 並び `i=[1,…]`・`i=[1,3,…,9]` の、文字・初めの項・終わりの項（… で終わっていれば None）
fn listed(part: &str) -> Option<(String, Vec<String>, Option<String>)> {
    let s = Scan::new(part)?;
    let last = s.len_tokens().checked_sub(1)?;
    let v = entries::letter(s.tok(0))?;
    if s.tok(1) != Some(&Tok::Rel(Rel::Eq)) || s.tok(2) != Some(&Tok::LBracket) || s.close(2) != Some(last) {
        return None;
    }
    let mut items = s.arguments(2, last);
    let dots = items.iter().position(|t| t.trim() == "…")?;
    let after = items.split_off(dots);
    let end = match after.as_slice() {
        [_] => None,
        [_, end] => Some(end.trim().to_string()),
        _ => return None,
    };
    (!items.is_empty() && items.len() <= 2).then_some((v, items.into_iter().map(|t| t.trim().to_string()).collect(), end))
}

/// 初めの項 `first` から `end` までの並びの条件
fn run(v: &str, first: &[String], end: &str) -> Vec<String> {
    let mut out = vec![format!("{}<={v}<={end}", first[0])];
    if let [a, b] = first {
        let step = match (a.parse::<i64>(), b.parse::<i64>()) {
            (Ok(a), Ok(b)) => (b - a).to_string(),
            _ => format!("(({b})-({a}))"),
        };
        if step != "1" {
            out.push(format!("({v}-({a}))%%{step}=0"));
        }
    }
    out
}

/// 条件の文 1 つを、かつ・組・直積・剰余で 1 つずつに分ける
fn split_condition(text: &str, out: &mut Vec<String>) {
    let text = bare(text);
    let parts = split(text, |c| c == '∧');
    if parts.len() > 1 {
        return parts.into_iter().for_each(|p| split_condition(p, out));
    }
    if let Some((left, right)) = text.split_once('∈') {
        let (left, right) = (left.trim(), right.trim());
        let names: Vec<&str> = split(bare(left), |c| c == ',');
        if names.len() > 1 {
            let factors: Vec<&str> = split(right, |c| c == '×');
            let power = format!("^({})", names.len());
            if factors.len() == names.len() {
                return names.iter().zip(factors).for_each(|(v, s)| split_condition(&format!("{v}∈{s}"), out));
            }
            if let Some(base) = right.strip_suffix(&power) {
                return names.iter().for_each(|v| split_condition(&format!("{v}∈{base}"), out));
            }
        }
        let modulus = right.strip_prefix("ℤ/").and_then(|r| r.trim_end_matches(')').strip_suffix('ℤ').map(|n| n.trim_start_matches('(').to_string()));
        if let Some(n) = modulus.filter(|n| names.len() == 1 && !n.is_empty()) {
            return out.push(format!("{CYCLIC}{left},{n})"));
        }
    }
    out.push(text.to_string());
}

/// `1<=i,j,k<=n`（$1\le i,j,k\le n$）を、文字ごとの `1<=i<=n` に。その形でなければ None
fn chained(parts: &[&str], letters: &[String]) -> Option<Vec<String>> {
    let sides = |p: &str| -> Option<(String, String, String)> {
        let s = Scan::new(p)?;
        let at: Vec<usize> = (0..s.len_tokens()).filter(|&j| matches!(s.tok(j), Some(Tok::Rel(Rel::Lt | Rel::Le)))).collect();
        let [at] = at.as_slice() else { return None };
        Some((s.until(*at).trim().into(), s.chars(s.start(*at), s.end(*at)), s.from(*at + 1).trim().into()))
    };
    let from = parts.iter().position(|p| sides(p).is_some_and(|(_, _, v)| letters.contains(&v)))?;
    let to = from + 1 + parts[from + 1..].iter().position(|p| !letters.iter().any(|l| l == p))?;
    let ((low, below, first), (last, under, high)) = (sides(parts[from])?, sides(parts[to])?);
    if !letters.contains(&last) || letters.iter().any(|l| has_letter(&low, l) || has_letter(&high, l)) {
        return None;
    }
    let mut out: Vec<String> = parts[..from].iter().map(|p| p.to_string()).collect();
    for v in std::iter::once(first).chain(parts[from + 1..to].iter().map(|p| p.to_string())).chain([last]) {
        out.push(format!("{low}{below}{v}{under}{high}"));
    }
    out.extend(parts[to + 1..].iter().map(|p| p.to_string()));
    Some(out)
}

/// 右辺の後ろの条件の並びを、条件 1 つずつに。条件と読めない所があれば None
pub(crate) fn conditions(parts: &[&str], letters: &[String]) -> Option<Vec<String>> {
    let mut out = Vec::new();
    // `i,j∈I`・`i,j=1,…,n` の、まだ範囲の付いていない文字
    let mut waiting: Vec<String> = Vec::new();
    let parts: Vec<String> = chained(parts, letters).unwrap_or_else(|| parts.iter().map(|p| p.to_string()).collect());
    let mut k = 0;
    while k < parts.len() {
        let p = parts[k].as_str();
        k += 1;
        if letters.iter().any(|l| l == p) {
            waiting.push(p.into());
            continue;
        }
        if let Some((v, first, end)) = listed(p) {
            let end = match end {
                Some(e) => e,
                None => {
                    k += 1;
                    parts.get(k - 1)?.to_string()
                }
            };
            for v in waiting.drain(..).chain([v]) {
                letters.contains(&v).then_some(())?;
                out.extend(run(&v, &first, &end));
            }
            continue;
        }
        let s = Scan::new(p)?;
        let relation = (0..s.len_tokens()).find(|&j| matches!(s.tok(j), Some(Tok::Rel(_) | Tok::Sym('∈' | '∉' | '≠'))))?;
        // 別の定義 `y_(i)=2`・`x_(n+1)=x_1` は条件ではない
        let subscripted = (0..relation).any(|j| s.tok(j) == Some(&Tok::Sub));
        if subscripted && s.tok(relation) == Some(&Tok::Rel(Rel::Eq)) || !letters.iter().any(|l| has_letter(p, l)) {
            return None;
        }
        // `i,(j∈ℤ)∧(1<=j<=n)`・`i,j∈I`: 前の文字にも同じ条件
        let own = letters.iter().filter(|l| has_letter(p, l)).collect::<Vec<_>>();
        if !waiting.is_empty() {
            let [v] = own.as_slice() else { return None };
            for w in waiting.drain(..) {
                split_condition(&renamed(p, v, &w)?, &mut out);
            }
        }
        split_condition(p, &mut out);
    }
    waiting.is_empty().then_some(out)
}

/// 行の頭 `T_(ijk)=`・`M_(ij)(a)=` と右辺。まだ引き受けるかは決めない
fn raw(line: &str) -> Option<Row> {
    let s = Scan::new(line)?;
    let Tok::Var(name) = s.tok(0)? else { return None };
    if s.tok(1) != Some(&Tok::Sub) || s.tok(2) != Some(&Tok::LParen) {
        return None;
    }
    let end = s.close(2)?;
    let letters = entries::plain_indices(&s, 3, end)?;
    let word = |v: &String| (v.chars().count() == 1 && v.chars().all(char::is_alphabetic)) || crate::parser::is_greek_letter(v);
    if !letters.iter().all(word) || letters.iter().enumerate().any(|(k, v)| letters[..k].contains(v) || v == name) {
        return None;
    }
    let mut k = end + 1;
    if s.tok(k) == Some(&Tok::Caret) {
        let (stage, next) = raised(&s, k)?;
        return staged(name, &letters, &stage, &s, next);
    }
    let mut params = Vec::new();
    if s.tok(k) == Some(&Tok::LParen) {
        let close = s.close(k)?;
        params = s.arguments(k, close).iter().map(|t| t.trim().to_string()).collect();
        let one = |t: &String| Scan::new(t).is_some_and(|a| a.len_tokens() == 1 && matches!(a.tok(0), Some(Tok::Var(_))));
        if !params.iter().all(one) || params.iter().any(|p| letters.contains(p)) {
            return None;
        }
        k = close + 1;
    }
    if s.tok(k) != Some(&Tok::Rel(Rel::Eq)) {
        return None;
    }
    let right = s.from(k + 1);
    let parts = split(&right, |c| c == ',');
    let body = parts.first().filter(|b| !b.is_empty())?.to_string();
    // 偏微分の式 `u_(t)=u_(xx),u(x,0)=t` の初めの値は、番号の範囲ではない
    let own = |p: &&str| Scan::new(p).is_some_and(|s| matches!(s.tok(0), Some(Tok::Var(v)) if v == name) && s.tok(1) == Some(&Tok::LParen));
    if parts[1..].iter().any(own) {
        return None;
    }
    let conditions = conditions(&parts[1..], &letters)?;
    let set = params.is_empty() && crate::views::families::set_text(&body);
    Some(Row { name: name.clone(), letters, params, body, conditions, set, staged: false })
}

/// 上付きの段 `^((k+1))`（`k` は `^`）の中身と、次の字句
fn raised(s: &Scan, k: usize) -> Option<(String, usize)> {
    if s.tok(k) != Some(&Tok::Caret) || s.tok(k + 1) != Some(&Tok::LParen) || s.tok(k + 2) != Some(&Tok::LParen) {
        return None;
    }
    let (outer, inner) = (s.close(k + 1)?, s.close(k + 2)?);
    (outer == inner + 1).then(|| (s.chars(s.start(k + 3), s.start(inner)).trim().to_string(), outer + 1))
}

/// 段の行 `u_(i)^((0))=…`・`u_(i)^((k+1))=…`。`k` は `=` の字句
fn staged(name: &str, letters: &[String], stage: &str, s: &Scan, k: usize) -> Option<Row> {
    if s.tok(k) != Some(&Tok::Rel(Rel::Eq)) {
        return None;
    }
    let right = s.from(k + 1);
    let parts = split(&right, |c| c == ',');
    let body = parts.first().filter(|b| !b.is_empty())?.to_string();
    let t = Scan::new(stage)?;
    let texts: Vec<String> = (0..t.len_tokens()).map(|j| t.chars(t.start(j), t.end(j)).trim().to_string()).collect();
    let texts: Vec<&str> = texts.iter().map(String::as_str).collect();
    let (letter, body, own) = match (texts.as_slice(), entries::letter(t.tok(0))) {
        ([n], None) if n.parse::<u32>().is_ok() => {
            let free = ["k", "m", "s", "r", "q", "h"].into_iter().find(|v| !letters.iter().any(|l| l == v) && !has_letter(&right, v))?;
            (free.to_string(), body, Some(format!("{free}={n}")))
        }
        ([_], Some(v)) => (v, body, None),
        // 左辺の段 k+1 を、改めて k と呼ぶ
        ([_, "+", n], Some(v)) if n.parse::<u32>().is_ok() => {
            let body = renamed(&body, &v, &format!("({v}-{n})"))?;
            let own = format!("{v}>={n}");
            (v, body, Some(own))
        }
        _ => return None,
    };
    if letters.contains(&letter) || letter == name {
        return None;
    }
    let mut conditions = conditions(&parts[1..], letters)?;
    conditions.splice(0..0, own);
    let letters = std::iter::once(letter).chain(letters.iter().cloned()).collect();
    Some(Row { name: name.into(), letters, params: Vec::new(), body, conditions, set: false, staged: true })
}

/// 段の行どうしで、番号の範囲と、段の始まりを補う
fn completed(found: &mut [(Row, &String)]) {
    let given: Vec<Row> = found.iter().map(|f| f.0.clone()).filter(|r| r.staged).collect();
    for (r, _) in found.iter_mut().filter(|f| f.0.staged && !f.1.contains(NAME)) {
        let others: Vec<&Row> = given.iter().filter(|o| o.name == r.name && o.letters.len() == r.letters.len()).collect();
        for k in 1..r.letters.len() {
            if r.conditions.iter().any(|c| has_letter(c, &r.letters[k])) {
                continue;
            }
            let from = others.iter().find(|o| o.conditions.iter().any(|c| has_letter(c, &o.letters[k])));
            let more: Vec<String> = from.into_iter().flat_map(|o| o.conditions.iter().filter(|c| has_letter(c, &o.letters[k])).filter_map(|c| renamed(c, &o.letters[k], &r.letters[k]))).filter(|c| !r.conditions.contains(c)).collect();
            r.conditions.extend(more);
        }
        // u_i^{(k)}=…u^{(k-1)}…: 初めの段の行より後の段だけ
        if !r.conditions.iter().any(|c| has_letter(c, &r.letters[0])) {
            let first = others.iter().filter_map(|o| o.conditions.iter().find_map(|c| c.strip_prefix(&format!("{}=", o.letters[0]))?.parse::<i64>().ok())).max();
            let own = first.map(|n| format!("{}>{n}", r.letters[0]));
            r.conditions.splice(0..0, own);
        }
    }
}

/// 行列の形で読む行か: 1 から始まる、大きさ 6 までの、番号 2 つの数の成分
fn matrix(row: &Row, line: &str, sheet: &Sheet, others: &[Row]) -> bool {
    if row.letters.len() != 2 || !row.params.is_empty() || !sheet.entries().sized(line, &row.name) {
        return false;
    }
    // 範囲の無い行 D_{ij}=‖p_i−p_j‖ の番号は、右辺の族の番号
    let from_family = row.conditions.is_empty() && others.iter().any(|o| o.name != row.name && !o.conditions.is_empty() && has_letter(&row.body, &o.name) && !(o.letters.len() == 2 && sheet.entries().small(&o.name)));
    !from_family && !others.iter().any(|o| o.name == row.name && !same(o, row))
}

fn same(a: &Row, b: &Row) -> bool {
    a.letters == b.letters && a.body == b.body && a.conditions == b.conditions
}

/// 範囲の無い、番号 2 つ以上の数の族か（偏微分の添字 u_{xy}・関係の合成は違う）
fn free(row: &Row) -> bool {
    row.letters.len() > 1 && !row.letters.iter().any(|l| coordinate(l)) && (row.set || entries::numeric(&row.body))
}

impl Table {
    pub(super) fn read(sheet: &Sheet) -> Table {
        let mut found: Vec<(Row, &String)> = Vec::new();
        let all: Vec<&str> = sheet.lines.iter().map(|l| l.as_ref()).collect();
        // 決めた乱数の密度の等高線 f_(X,Y)(x,y)=0.05 は、族の定義でない
        for l in sheet.lines.iter().filter(|l| l.contains("_(") && l.contains('=') && !crate::views::random::shorthand::is_level(l, &all)) {
            if let Some(r) = Row::parse(l).or_else(|| raw(&spelled(l, sheet))) {
                found.push((r, l));
            }
        }
        completed(&mut found);
        for (r, l) in found.iter_mut() {
            limited(r, l, sheet);
        }
        let ranged: Vec<Row> = found.iter().map(|f| f.0.clone()).collect();
        let mut out = Table::default();
        for (r, l) in found {
            let own = r.staged || l.contains(NAME) || (!r.conditions.is_empty() || free(&r)) && !matrix(&r, l, sheet, &ranged);
            if !own || taken(&r, sheet).is_some() {
                continue;
            }
            let rows = out.rows.entry(r.name.clone()).or_default();
            // 2 つ目からの行は、範囲を分けた行・段の行だけ
            let more = rows.first().is_none_or(|f: &Row| f.staged == r.staged && f.letters.len() == r.letters.len() && f.params.is_empty() && r.params.is_empty() && !f.set && !r.set && !r.conditions.is_empty() && !f.conditions.is_empty());
            if more && !rows.contains(&r) {
                rows.push(r.clone());
            }
            if more {
                out.lines.insert(l.clone(), r);
            }
        }
        for l in &sheet.lines {
            if let Some(r) = out.first_value(l, sheet) {
                out.rows.entry(r.name.clone()).or_default().push(r.clone());
                out.lines.insert(l.clone(), r);
            }
        }
        out
    }

    /// 番号 2 つの数の族を、名前だけで使った所（$\det G$）に入れる行列 `@matrixof(i,1,n;j,1,n)(…)`。
    /// 範囲は、書いた範囲・右辺の族の範囲・スライダー n の順に決める。数の行列にならなければ None
    fn whole(&self, name: &str, sheet: &Sheet) -> Option<String> {
        let [row] = self.rows.get(name)?.as_slice() else { return None };
        if row.staged || row.set || row.letters.len() != 2 || !row.params.is_empty() || !entries::numeric(&row.body) {
            return None;
        }
        // 座標・スライダー・別の値の名前と同じ文字は、その意味のまま
        // 族の行より後の行 `R=2MM^(T)` は、R を決め直す行でなく、確かめる等式
        let at = sheet.lines.iter().position(|l| self.lines.get(l).is_some_and(|r| r.name == name));
        let later = |l: &String| at.is_some_and(|k| sheet.lines.iter().position(|o| o == l).is_some_and(|j| j > k)) && Scan::new(l).is_some_and(|s| s.tok(1) == Some(&Tok::Rel(Rel::Eq)));
        let other = |l: &String| !later(l) && Scan::new(l).is_some_and(|s| entries::letter(s.tok(0)).as_deref() == Some(name) && matches!(s.tok(1), Some(Tok::Rel(Rel::Eq) | Tok::LParen)));
        if crate::equation::coord_index(name).is_some() || !crate::expand::definable(name) || sheet.params.contains_key(name) || sheet.lines.iter().any(other) {
            return None;
        }
        let ranges = (0..2).map(|k| self.span(row, k, sheet)).collect::<Option<Vec<_>>>()?;
        let sides: Vec<String> = row.letters.iter().zip(&ranges).map(|(v, r)| format!("{v},{},{}", r.0, r.1)).collect();
        // 自分を使う漸化の族は、番号ごとに計算する
        if has_letter(&row.body, name) {
            return None;
        }
        let mut own = row.clone();
        own.body = self.uses(&own.body, sheet).ok()?;
        delta(&mut own, sheet);
        Some(format!("@{}({})({})", entries::NAME, sides.join(";"), own.body))
    }

    /// `k` 番目の番号の両端
    fn span(&self, row: &Row, k: usize, sheet: &Sheet) -> Option<entries::Range> {
        let own = &row.letters[k];
        let one = |c: &[String]| if let [c] = c { entries::condition(c).filter(|(v, _)| v == own).map(|x| x.1) } else { None };
        let written: Vec<String> = row.conditions.iter().filter(|c| has_letter(c, own)).cloned().collect();
        if !written.is_empty() {
            let alone = !row.letters.iter().any(|l| l != own && written.iter().any(|c| has_letter(c, l)));
            return one(&written).filter(|_| alone);
        }
        let s = Scan::new(&row.body)?;
        for u in 0..s.len_tokens() {
            let Some(r) = entries::letter(s.tok(u)).and_then(|n| self.rows.get(&n)?.first()).filter(|r| !r.conditions.is_empty() && !r.staged) else { continue };
            let list = if s.tok(u + 1) == Some(&Tok::Sub) { s.close(u + 2).and_then(|e| entries::plain_indices(&s, u + 3, e)) } else { None };
            if let Some(at) = list.and_then(|l| l.iter().position(|x| x == own)).filter(|at| *at < r.letters.len()) {
                return one(&self.range(r, at, own).ok()?);
            }
        }
        sheet.params.contains_key("n").then(|| ("1".into(), "n".into()))
    }

    /// 範囲を付けた漸化式 `a_(j)=a_(j-1)+1,j>=1` の、式で書いた初めの値 `a_0=2n`・`a_0=(1,2)`: 番号 1 つだけの範囲の行 `a_(j)=2n,j=0` と同じ。
    /// 数で書いた初めの値はスライダー
    fn first_value(&self, line: &str, sheet: &Sheet) -> Option<Row> {
        let s = Scan::new(line)?;
        let Tok::Var(v) = s.tok(0)? else { return None };
        if s.tok(1) != Some(&Tok::Rel(Rel::Eq)) || sheet.params.contains_key(v) {
            return None;
        }
        let (name, digits) = crate::expand::split_subscript(v)?;
        let rows = self.rows.get(name)?;
        let own = format!("{}_(", indexed_name(name));
        let plain = |r: &Row| r.letters.len() == 1 && !r.staged && !r.set && r.params.is_empty() && !r.conditions.is_empty();
        if !rows.iter().all(plain) || !rows.iter().any(|r| r.body.contains(&own)) {
            return None;
        }
        // 範囲の中の番号の行 a_3=11 は、値についての主張
        let k: u64 = digits.parse().ok()?;
        if !rows.iter().filter_map(|r| r.conditions.iter().find_map(|c| least(c, &r.letters[0]))).min().is_some_and(|low| k < low) {
            return None;
        }
        let body = s.from(2).trim().to_string();
        let letter = ["j", "k", "m", "l", "p", "q", "r"].into_iter().find(|v| !has_letter(&body, v) && *v != name)?;
        (!body.is_empty() && !body.contains(&own) && split(&body, |c| c == ',').len() == 1).then(|| Row {
            name: name.into(),
            letters: vec![letter.into()],
            params: Vec::new(),
            body,
            conditions: vec![format!("{letter}={digits}")],
            set: false,
            staged: false,
        })
    }

    /// 番号 `k` 番目の範囲の条件（番号の文字を `v` にした文）。ほかの番号と一緒の条件があれば誤り
    fn range(&self, row: &Row, k: usize, v: &str) -> Result<Vec<String>, String> {
        let own = &row.letters[k];
        let mut out = Vec::new();
        for c in row.conditions.iter().filter(|c| has_letter(c, own)) {
            if row.letters.iter().any(|l| l != own && has_letter(c, l)) {
                return Err(format!("{} の範囲 {} は、ほかの番号と一緒に決まるので、Σ の下に {v} の範囲を書いてください", crate::expand::pretty_name(&row.name), row.shown()));
            }
            out.push(match cyclic(c) {
                Some((_, n)) => format!("0<={v}<={n}-1"),
                None => renamed(c, own, v).ok_or("範囲を読めません")?,
            });
        }
        Ok(out)
    }

    /// `@sumset(k; ⊤)` の番号の範囲を、中の族から
    fn filled(&self, s: &Scan, k: usize) -> Result<Option<(usize, String)>, String> {
        let end = s.close(k + 1).unwrap_or(0);
        if end < k + 4 || s.tok(end - 1) != Some(&Tok::Sym('⊤')) || s.tok(end - 2) != Some(&Tok::Semi) {
            return Ok(None);
        }
        let Some(letters) = entries::plain_indices(s, k + 2, end - 2) else { return Ok(None) };
        let mut all: Vec<String> = Vec::new();
        for v in &letters {
            let mut found: Option<Vec<String>> = None;
            for u in end + 1..s.len_tokens() {
                let Some(row) = entries::letter(s.tok(u)).and_then(|n| self.rows.get(&n)?.first()) else { continue };
                if s.tok(u + 1) != Some(&Tok::Sub) || s.tok(u + 2) != Some(&Tok::LParen) {
                    continue;
                }
                let Some(list) = s.close(u + 2).and_then(|e| entries::plain_indices(s, u + 3, e)) else { continue };
                for at in (0..list.len()).filter(|&at| list[at] == *v && at + usize::from(row.staged) < row.letters.len()) {
                    let r = self.range(row, at + usize::from(row.staged), v)?;
                    match &found {
                        _ if r.is_empty() => {}
                        Some(f) if *f != r => return Err(format!("{v} の動く範囲が 1 つに決まりません（{} と {}）。Σ の下に範囲を書いてください", f.join(", "), r.join(", "))),
                        _ => found = Some(r),
                    }
                }
            }
            match found {
                Some(r) => all.extend(r),
                None => return Ok(None),
            }
        }
        let head = if let [v] = letters.as_slice() { v.clone() } else { format!("({})", letters.join(",")) };
        let text = if let [c] = all.as_slice() { c.clone() } else { all.iter().map(|c| format!("({c})")).collect::<Vec<_>>().join("∧") };
        Ok(Some((end, format!("{head}; {text})"))))
    }

    /// 使う側の番号を、カンマで分けた形に。使った族の名前も返す
    fn uses(&self, text: &str, sheet: &Sheet) -> Result<String, String> {
        let Some(s) = Scan::new(text) else { return Ok(text.into()) };
        let formal = arguments(&s);
        let mut out = String::new();
        let mut at = 0;
        let mut k = 0;
        // 1 つだけの値を決める行 x_0=5 の左辺は、そのまま（番号が 2 つ以上の T_123=1・段のある族は、値についての主張）
        let single = |h: &str| self.rows.get(h).and_then(|r| r.first()).is_some_and(|r| r.letters.len() == 1);
        if s.tok(1) == Some(&Tok::Rel(Rel::Eq)) && matches!(s.tok(0), Some(Tok::Var(v)) if crate::expand::split_subscript(v).is_some_and(|(h, _)| single(h))) {
            k = 1;
        }
        while k < s.len_tokens() {
            let mut put = |from: usize, to: usize, new: String| {
                out += &s.chars(at, from);
                out += &new;
                at = to;
            };
            match s.tok(k) {
                Some(Tok::Op(o)) if matches!(o.as_str(), "sumset" | "prodset") && s.tok(k + 1) == Some(&Tok::LParen) => {
                    if let Some((end, new)) = self.filled(&s, k)? {
                        put(s.start(k + 2), s.end(end), new);
                        k = end;
                    }
                }
                Some(Tok::Var(v)) => {
                    let written = |row: &Row, list: &[String]| format!("{}_({})", indexed_name(&row.name), list.join(","));
                    if let Some(row) = self.rows.get(v).and_then(|r| r.first()).filter(|_| s.tok(k + 1) == Some(&Tok::Sub) && s.tok(k + 2) == Some(&Tok::LParen)) {
                        let end = s.close(k + 2).unwrap_or(k + 2);
                        let commas: Vec<usize> = (k + 3..end).filter(|&j| s.tok(j) == Some(&Tok::Comma) && s.around(j).last() == Some(&(k + 2))).collect();
                        if row.staged {
                            // 段の番号を 1 つ目に: u_(i-1)^((k)) → u_(k,i-1)
                            let (stage, next) = raised(&s, end + 1).ok_or_else(|| no_stage(row))?;
                            let index = s.chars(s.start(k + 3), s.start(end));
                            let index: Vec<String> = if row.letters.len() > 2 && commas.is_empty() { entries::plain_indices(&s, k + 3, end).unwrap_or(vec![index]) } else { split(&index, |c| c == ',').into_iter().map(String::from).collect() };
                            if index.len() + 1 != row.letters.len() {
                                return Err(count_error(row, index.len(), &index.join(",")));
                            }
                            let mut all = vec![self.uses(&stage, sheet)?];
                            for t in &index {
                                all.push(self.uses(t, sheet)?);
                            }
                            put(s.start(k), if next < s.len_tokens() { s.start(next) } else { s.len() }, written(row, &all));
                            k = next - 1;
                        } else if row.letters.len() > 1 && commas.is_empty() {
                            match entries::plain_indices(&s, k + 3, end) {
                                Some(list) if list.len() == row.letters.len() => {
                                    put(s.start(k + 3), s.start(end), list.join(","));
                                    k = end;
                                }
                                Some(list) => return Err(count_error(row, list.len(), &list.concat())),
                                None => {}
                            }
                        }
                    } else if let Some((row, digits)) = crate::expand::split_subscript(v).and_then(|(h, d)| Some((self.rows.get(h)?.first()?, d))) {
                        let n = row.letters.len() - usize::from(row.staged);
                        if n != 1 && digits.len() != n {
                            return Err(count_error(row, digits.len(), digits));
                        }
                        let mut list: Vec<String> = if n == 1 { vec![digits.into()] } else { digits.chars().map(String::from).collect() };
                        let mut next = k + 1;
                        if row.staged {
                            let (stage, after) = raised(&s, k + 1).ok_or_else(|| no_stage(row))?;
                            list.insert(0, self.uses(&stage, sheet)?);
                            next = after;
                        }
                        put(s.start(k), if next < s.len_tokens() { if next == k + 1 { s.end(k) } else { s.start(next) } } else { s.len() }, written(row, &list));
                        k = next - 1;
                    } else if self.rows.contains_key(v) && !matches!(s.tok(k + 1), Some(Tok::Sub | Tok::LParen)) && !formal.contains(v) {
                        if let Some(m) = self.whole(v, sheet) {
                            put(s.start(k), s.end(k), m);
                        }
                    }
                }
                _ => {}
            }
            k += 1;
        }
        Ok(out + &s.chars(at, s.len()))
    }
}

/// 範囲の条件 `1<=j<=n`・`j>=1`・`j=0` の、数で書いた下の端
fn least(condition: &str, letter: &str) -> Option<u64> {
    let text: String = condition.chars().filter(|c| !c.is_whitespace()).collect();
    let after = |head: &str| text.strip_prefix(letter)?.strip_prefix(head)?.parse::<u64>().ok();
    let before = |tail: &str| text.split_once(&format!("{tail}{letter}")).filter(|(_, rest)| rest.is_empty() || rest.starts_with('<')).and_then(|(low, _)| low.parse::<u64>().ok());
    after(">=").or_else(|| after("=")).or_else(|| after(">").map(|v| v + 1)).or_else(|| before("<=")).or_else(|| before("<").map(|v| v + 1))
}

fn no_stage(row: &Row) -> String {
    let name = crate::expand::pretty_name(&row.name);
    format!("{name} は段のある族です。{name}_{{{}}}^{{({})}} のように、上付きの括弧で段の番号も書いてください", row.letters[1..].join(","), row.letters[0])
}

/// 番号の個数が合わないときの誤り
pub(crate) fn count_error(row: &Row, got: usize, written: &str) -> String {
    let name = crate::expand::pretty_name(&row.name);
    let n = row.letters.len() - usize::from(row.staged);
    let hint = if n > 1 { format!("。2 桁の番号は {name}_{{{}}} のように、カンマで区切ってください", (1..=n).map(|k| if k == n { "12".into() } else { k.to_string() }).collect::<Vec<_>>().join(",")) } else { String::new() };
    format!("{name} の番号は {n} 個です（{name}_{{{written}}} は {got} 個）{hint}")
}

/// 族の名前を、ほかの行が別のもの（行列・ベクトル・関数・値）に決めているなら、その行
fn taken<'a>(row: &Row, sheet: &'a Sheet) -> Option<&'a String> {
    sheet.lines.iter().find(|l| {
        let Some(s) = Scan::new(l) else { return false };
        let plain = entries::letter(s.tok(0)).as_deref() == Some(row.name.as_str()) && s.tok(1) == Some(&Tok::Rel(Rel::Eq));
        // T=(T_{ij})_{1≤i,j≤n} は、族を並べた行列
        plain && !s.uses(&row.name).any(|u| u > 1 && s.tok(u + 1) == Some(&Tok::Sub)) && (l.contains('⟦') || s.tok(2) == Some(&Tok::LParen) && s.close(2) == s.len_tokens().checked_sub(1) || l.contains("matrix"))
    })
}

/// 関数の定義の行 `f(A)=…` の、引数の文字
fn arguments(s: &Scan) -> Vec<String> {
    let end = if s.tok(1) == Some(&Tok::LParen) { s.close(1) } else { None };
    end.filter(|e| s.tok(e + 1) == Some(&Tok::Rel(Rel::Eq))).map(|e| s.arguments(1, e)).unwrap_or_default()
}

/// 範囲の無い番号 2 つの族 $G_{ij}=\int r_ir_j$ に、番号の範囲を場合分けに書いた関数 $r_j(t)=\dots\ (1\le j\le n)$ の範囲を付ける
/// （外の番号の関数には値が無い）
fn limited(row: &mut Row, line: &str, sheet: &Sheet) {
    if !row.conditions.is_empty() || row.letters.len() != 2 || row.set || row.staged || !row.params.is_empty() || line.contains(NAME) {
        return;
    }
    let Some(s) = Scan::new(&row.body) else { return };
    let mut found = Vec::new();
    for own in &row.letters {
        let used = |u: usize| s.tok(u + 1) == Some(&Tok::Sub) && s.tok(u + 2) == Some(&Tok::LParen) && s.close(u + 2) == Some(u + 4) && entries::letter(s.tok(u + 3)).as_deref() == Some(own);
        let range = (0..s.len_tokens()).filter(|u| used(*u)).filter_map(|u| entries::letter(s.tok(u))).find_map(|n| sheet.lines.iter().find_map(|l| bounded(l, &n)));
        let Some((lo, hi)) = range else { return };
        found.push(format!("{lo}<={own}<={hi}"));
    }
    row.conditions = found;
}

/// `r_(j)(t)=@cases(式,条件,…,1<=j<=n)`（場合が 1 つ）の、番号の両端
fn bounded(line: &str, name: &str) -> Option<entries::Range> {
    let s = Scan::new(line).filter(|s| entries::letter(s.tok(0)).as_deref() == Some(name) && s.tok(1) == Some(&Tok::Sub) && s.tok(2) == Some(&Tok::LParen))?;
    let index = entries::letter(s.tok(3)).filter(|_| s.close(2) == Some(4))?;
    let eq = s.find_outside(|t| matches!(t, Tok::Rel(Rel::Eq)))?;
    if !matches!(s.tok(eq + 1), Some(Tok::Op(o)) if o == "cases") {
        return None;
    }
    let inner = s.chars(s.start(eq + 3), s.start(s.close(eq + 2).filter(|e| e + 1 == s.len_tokens())?));
    let [one] = split(&inner, |c| c == ';')[..] else { return None };
    split(one, |c| c == ',').into_iter().skip(1).find_map(|p| entries::condition(p).filter(|(v, _)| *v == index).map(|x| x.1))
}

/// 番号 1 つの数列の行 `a_(i)=…`・`a_(i+1)=…` の番号の文字 i を、行に無い文字に替える
fn sequence(line: &str, sheet: &Sheet) -> Option<String> {
    let s = Scan::new(line)?;
    let Tok::Var(_) = s.tok(0)? else { return None };
    if s.tok(1) != Some(&Tok::Sub) || s.tok(2) != Some(&Tok::LParen) {
        return None;
    }
    let end = s.close(2)?;
    let index: Vec<String> = (3..end).map(|k| s.chars(s.start(k), s.end(k))).collect();
    let plain = match index.iter().map(|t| t.trim()).collect::<Vec<_>>().as_slice() {
        ["i"] => true,
        ["i", "+" | "-", n] => n.parse::<u32>().is_ok(),
        _ => false,
    };
    if !plain || s.tok(end + 1) != Some(&Tok::Rel(Rel::Eq)) || split(&s.from(end + 2), |c| c == ',').len() != 1 {
        return None;
    }
    let used = |v: &str| has_letter(line, v) || sheet.params.contains_key(v) || sheet.lines.iter().any(|l| Scan::new(l).is_some_and(|s| matches!(s.tok(0), Some(Tok::Var(n)) if n == v)));
    let to = ["k", "m", "j", "l", "p", "q", "r", "n", "h", "g"].into_iter().find(|v| !used(v))?;
    renamed(line, "i", to)
}

/// 族の行の右辺の δ_{ij}（字の並びでは中心差分 δ の作用と同じ）を、番号が等しいときだけ 1 の値に
fn delta(row: &mut Row, sheet: &Sheet) {
    if !row.body.contains("@cdiff") || sheet.lines.iter().any(|l| l.starts_with("{delta}")) {
        return;
    }
    let Some(s) = Scan::new(&row.body) else { return };
    let mut out = String::new();
    let mut at = 0;
    for k in 0..s.len_tokens() {
        if !matches!(s.tok(k), Some(Tok::Op(o)) if o == "cdiff") || s.tok(k + 1) != Some(&Tok::LParen) {
            continue;
        }
        let Some(end) = s.close(k + 1) else { continue };
        if let Some([a, b]) = entries::plain_indices(&s, k + 2, end).as_deref() {
            out += &s.chars(at, s.start(k));
            out += &format!("@indicator(@cases(1,{a}={b};0))");
            at = s.end(end);
        }
    }
    row.body = out + &s.chars(at, s.len());
}

/// e_i を標準の単位ベクトルと読むか。後ろの条件の (j∈ℤ)∧(0<=j<=n) の ∧ は外積ではないので、いちばん外のカンマの前だけを見る
fn standard(sheet: &Sheet) -> bool {
    let lines: Vec<String> = sheet.lines.iter().map(|l| crate::basis::uniform(split(l, |c| c == ',')[0])).collect();
    // e_i = … の行があれば、その e
    let own = lines.iter().any(|l| l.starts_with("{vec_e}_(") && l.contains('='));
    !own && crate::basis::standard(&lines.iter().map(String::as_str).collect::<Vec<_>>(), sheet.params)
}

/// 行の `e_(i)`（字句では数 e の後の添字で、読めない）を、名前 `{vec_e}_(i)` に
fn spelled<'a>(line: &'a str, sheet: &Sheet) -> Cow<'a, str> {
    if line.contains("e_(") && standard(sheet) { Cow::Owned(crate::basis::uniform(line)) } else { Cow::Borrowed(line) }
}

/// 標準の単位ベクトル $e_i$（番号が式のもの。`{vec_e}_(i)`）と、全部 1 のベクトル $\mathbf 1_n$ を、次元 n の決まった命令に。
/// 次元は書いてあることだけから決める: n 個の引数の $\det(e_i,e_j,e_k)$・$\mathbf 1_n$・$e_{1+(j\bmod n)}$ の法・番号の範囲 $1\le i\le n$ の上の端
fn vectors(text: &str, letters: &[String], conditions: &[String], sheet: &Sheet) -> Result<String, String> {
    if !text.contains("e_(") && !text.contains("e}_(") && !text.contains("{one_") {
        return Ok(text.into());
    }
    let standard = standard(sheet);
    let text = &if standard { crate::basis::uniform(text) } else { text.to_string() };
    let Some(s) = Scan::new(text) else { return Ok(text.clone()) };
    let ones = |k: usize| if let Some(Tok::Var(v)) = s.tok(k) { v.strip_prefix("one_").map(String::from) } else { None };
    let size = (0..s.len_tokens()).find_map(ones);
    let mut out = String::new();
    let mut at = 0;
    for k in 0..s.len_tokens() {
        if let Some(n) = ones(k) {
            out += &s.chars(at, s.start(k));
            out += &format!("@onesvec({n})");
            at = s.end(k);
            continue;
        }
        if !standard || s.tok(k) != Some(&Tok::Var("vec_e".into())) || s.tok(k + 1) != Some(&Tok::Sub) || s.tok(k + 2) != Some(&Tok::LParen) {
            continue;
        }
        let Some(end) = s.close(k + 2) else { continue };
        let index = s.chars(s.start(k + 3), s.start(end)).trim().to_string();
        let columns = s.around(k).into_iter().rev().find(|&o| o > 0 && matches!(s.tok(o - 1), Some(Tok::Op(f)) if f == "det")).and_then(|o| Some(s.arguments(o, s.close(o)?).len())).filter(|n| *n > 1);
        // e_{1+(j mod n)}
        let modulus = || {
            let squeezed: String = index.chars().filter(|c| !c.is_whitespace()).collect();
            let inner = squeezed.strip_prefix("1+").or_else(|| squeezed.strip_suffix("+1"))?.to_string();
            let (_, n) = bare(&inner).split_once("%%")?;
            Scan::new(n).filter(|m| m.len_tokens() == 1 || m.tok(0) == Some(&Tok::LParen) && m.close(0) == m.len_tokens().checked_sub(1)).map(|_| n.to_string())
        };
        let ranged = || letters.contains(&index).then(|| conditions.iter().find_map(|c| c.replace(' ', "").strip_prefix(&format!("1<={index}<=")).map(String::from))).flatten();
        let n = columns.map(|n| n.to_string()).or_else(|| size.clone()).or_else(modulus).or_else(ranged).ok_or_else(|| {
            let shown = index.replace("%%", " mod ");
            format!("単位ベクトル e_{{{shown}}} の次元が決まりません。番号の範囲を 1 ≤ i ≤ n のように書くか、e_{{1+(i mod n)}} のように n を書いてください")
        })?;
        out += &s.chars(at, s.start(k));
        out += &format!("@unitvec({index},{n})");
        at = s.end(end);
    }
    Ok(out + &s.chars(at, s.len()))
}

/// 数列の行 `x_(j)={vec_e}_(…)` の右辺の [`vectors`]
fn sequence_vectors(line: &str, sheet: &Sheet) -> Result<Option<String>, String> {
    if !line.contains("e_(") && !line.contains("e}_(") && !line.contains("{one_") {
        return Ok(None);
    }
    let Some(s) = Scan::new(line) else { return Ok(None) };
    let Some(end) = matches!((s.tok(0), s.tok(1)), (Some(Tok::Var(v)), Some(Tok::Sub)) if v != "vec_e").then(|| s.close(2)).flatten().filter(|e| s.tok(e + 1) == Some(&Tok::Rel(Rel::Eq))) else { return Ok(None) };
    let letters = entries::plain_indices(&s, 3, end).unwrap_or_default();
    let out = format!("{}{}", s.until(end + 2), vectors(&s.from(end + 2), &letters, &[], sheet)?);
    Ok((out != line).then_some(out))
}

pub(super) fn read(line: &str, sheet: &Sheet, _notes: &mut Vec<String>) -> Read {
    let t = sheet.families();
    if line.contains(NAME) || t.rows.is_empty() && !line.contains("_(i") && !line.contains("{vec_e}_(") && !line.contains("e_(") && !line.contains("{one_") {
        return Ok(None);
    }
    let read_as = spelled(line, sheet);
    if let Some(row) = raw(&read_as) {
        if let Some(other) = (!row.conditions.is_empty()).then(|| taken(&row, sheet)).flatten() {
            return Err(format!("{0} は、ほかの行 {other} でも決めています。どちらかの名前を変えてください", crate::expand::pretty_name(&row.name)));
        }
    }
    if let Some(mut row) = t.lines.get(line).cloned() {
        row.body = t.uses(&row.body, sheet)?;
        delta(&mut row, sheet);
        row.body = vectors(&row.body, &row.letters, &row.conditions, sheet)?;
        if row.set {
            SETS.with(|s| s.borrow_mut().push(row.clone()));
        }
        let out = row.text();
        return Ok((out != line).then_some(out));
    }
    let out = t.uses(&read_as, sheet)?;
    let out = sequence_vectors(&out, sheet)?.unwrap_or(out);
    let out = sequence(&out, sheet).unwrap_or(out);
    // e の書き方だけの違いは、行のまま（単位ベクトルの段が読む）
    Ok((out != line && out != read_as).then_some(out))
}
