//! 構造定数で決める積: 基底の元どうしの積 $e_ie_j=\sum_kC^k_{ij}e_k$ の行を読み、その積で式を計算し、法則を調べる。
//!
//! | 積の決め方 | |
//! |---|---|
//! | $e_1e_1=e_1,\ e_1e_2=e_2,\ \dots$ | 基底の組を 1 つずつ |
//! | $e_ie_j=\sum_kC^k_{ij}e_k$ と、$C^1_{11}=1,\ C^2_{12}=1,\dots$ か $C^k_{ij}=[k\equiv i+j\pmod3]$ | 3 本の番号の係数 |
//! | $e_ie_j=e_{(i+j)\bmod3}$・$e_ie_j=\delta_{ij}e_i$・$E_{ij}E_{kl}=\delta_{jk}E_{il}$ | 番号の式 |
//! | $e^2=s$・$e^2=pe+q$ | 基底 $1,e$ |
//! | $[e_1,e_2]=e_3,\ \dots$・$[e_i,e_j]=\sum_kC^k_{ij}e_k$ | 括弧積。$[y,x]=-[x,y]$ を使って残りを決め、ヤコビの恒等式を調べる |
//!
//! 決めた後は、$(e_1+2e_2)(3e_1-e_2)$ の値・$x=2e_1+e_2$ の名前・番号の付いた等式 $\sum_lC^l_{ij}C^m_{lk}=\sum_lC^m_{il}C^l_{jk}$・
//! $e_i(e_je_k)=(e_ie_j)e_k$ の真偽（壊れる最初の番号つき）を答える。どの書き方でも同じ表 [`table::Table`] になる。
//!
//! - 書いていない積・係数は**未定**で、0 ではない。ほかが 0 なら、行の終わりに「ほかは 0」と書く
//! - この積は、2 つの引数のどちらについても線形と決めて（元の和・数の倍を、基底に分けて）計算する。値を 1 つずつ書いた有限の演算
//!   $a\star b=c$（[`crate::operations`]）では何も仮定しないので、そちらの行はここでは読まない
//! - 積の決め方の行が無い一覧では、すぐ帰る（[`hint`]）。$e_1^2=1,\ e_1e_2=-e_2e_1$ のように積どうしの決まりを書いた行は、
//!   クリフォード代数（`exterior/clifford.rs`）のまま
//!
//! [`open`] は、自分の行を印 `@products(番号)` に替える。描くのは `views/products.rs`

use std::cell::RefCell;
use std::collections::BTreeMap;
use std::rc::Rc;

use crate::eval::Params;
use crate::exact::term::Term;
use crate::exact::vanish::{self, Zero};
use crate::parser::Expr;
use crate::textbook::{entries, index_rows};
use crate::views::set_of_sets::split;

mod calc;
mod deltas;
mod say;
pub(crate) mod table;
mod text;

use calc::{advance, Env, Halt, Sheet, Value};
use table::{Element, Table};
use text::{own, Ref};

/// 元の文 $2e_1-e_3$（表の升に書く）
pub(crate) fn written(t: &Table, v: &[Term]) -> String {
    say::element(t, v, false)
}

const MARK: &str = "@products(";

/// 行の答え
#[derive(Clone, Default)]
pub(crate) struct Shown {
    pub kind: String,
    pub notes: Vec<String>,
    /// この行が決める名前
    pub name: Option<String>,
    pub uses: Vec<String>,
    /// 右下に出す式（元の値）
    pub latex: Option<String>,
    pub picture: Option<Picture>,
}

#[derive(Clone)]
pub(crate) enum Picture {
    /// 積の表。囲む升（法則が壊れる組）
    Table(Rc<Table>, Vec<(usize, usize)>),
    /// 基底 $1,e$ の平面: $e^2=pe+q$ の $p,q$ と、この行の元（あれば）
    Plane([Term; 2], Option<Element>),
}

thread_local! {
    static SHOWN: RefCell<Vec<(String, Shown)>> = const { RefCell::new(Vec::new()) };
}

pub(crate) fn shown(source: &str) -> Option<Shown> {
    let s = source.trim();
    s.starts_with(MARK).then(|| SHOWN.with(|v| v.borrow().iter().find(|x| x.0 == s).map(|x| x.1.clone())))?
}

/// 積の決め方 1 行。終わりの真偽は、括弧積 $[e_i,e_j]=\dots$ か
#[derive(Debug, Clone)]
enum Rule {
    /// `e_1e_2=e_3` の並び: 左の番号・右の番号・右辺
    Listed(Vec<(Vec<i64>, Vec<i64>, String)>, bool),
    /// `e_(i)e_(j)=右辺`: 番号の文字の並び・右辺
    Lettered(Vec<String>, Vec<String>, String, bool),
    /// $e^2=$ 右辺
    Square(String),
}

/// 係数の決め方 1 行
#[derive(Debug, Clone)]
enum Coefficients {
    Listed(Vec<([i64; 3], String)>),
    Lettered([String; 3], String),
}

/// 行の終わりの「ほかは 0」を外す
fn rest_zero(line: &str) -> (String, bool) {
    let t = line.trim_end();
    let t = t.strip_suffix(')').filter(|_| t.contains("( otherwise") || t.contains("( ほか") || t.contains("( その") || t.contains("( それ")).unwrap_or(t).trim_end();
    if let Some(head) = t.strip_suffix('0').map(str::trim_end) {
        for word in ["ほかは", "その他は", "それ以外は", "ほかの積は", "otherwise", "その他", "ほか", "それ以外"] {
            if let Some(h) = head.trim_end_matches(['=', ' ']).strip_suffix(word) {
                return (h.trim_end().trim_end_matches(['(', ',', ' ', '（', '、']).trim_end().to_string(), true);
            }
        }
    }
    (line.to_string(), false)
}

fn digits(list: &[String]) -> Option<Vec<i64>> {
    list.iter().map(|t| t.bytes().all(|b| b.is_ascii_digit()).then(|| t.parse().ok()).flatten()).collect()
}

impl Rule {
    fn bracket(&self) -> bool {
        matches!(self, Rule::Listed(_, true) | Rule::Lettered(.., true))
    }
}

/// 括弧積の中身 `e_1,e_2`（$[e_1,e_2]$）を、並べた積 `e_1 e_2` に
fn unbracket(left: &str) -> Option<String> {
    let inner = left.trim().strip_prefix('[')?.strip_suffix(']')?;
    let parts = split(inner, |c| c == ',');
    (parts.len() == 2).then(|| parts.join(" "))
}

/// `e_1e_2` の、2 つの元（`e_1^(2)` も）。基底の文字が違えば None
fn pair(left: &str) -> Option<(Ref, Ref)> {
    let c: Vec<char> = left.chars().collect();
    // 点の付いた $e_i\cdot e_j$ は内積なので、並べて書いた積だけ
    let blank = |a: usize, b: usize| c[a..b].iter().all(|x| *x == ' ');
    match text::refs(left).as_slice() {
        [a] if a.upper.as_deref() == Some("2") && blank(0, a.from) && blank(a.to, c.len()) => {
            let one = Ref { upper: None, ..a.clone() };
            Some((one.clone(), one))
        }
        [a, b] if a.name == b.name && a.upper.is_none() && b.upper.is_none() && blank(0, a.from) && blank(a.to, b.from) && blank(b.to, c.len()) => Some((a.clone(), b.clone())),
        _ => None,
    }
}

/// 右辺に、基底の元どうしの積があるか（あれば、積の表でなく、積どうしの決まり）
fn multiplies(right: &str, basis: &str) -> bool {
    let c: Vec<char> = right.chars().collect();
    let own: Vec<Ref> = text::refs(right).into_iter().filter(|r| r.name == basis).collect();
    own.iter().any(|r| r.upper.is_some()) || own.windows(2).any(|w| c[w[0].to..w[1].from].iter().all(|x| matches!(x, ' ' | '*' | '(' | ')')))
}

/// 等式 1 つ（括弧の外の、`<=`・`!=` でない `=` が 1 つ）の左右
fn sides(t: &str) -> Option<(&str, &str)> {
    let mut depth = 0i32;
    let mut at = Vec::new();
    for (k, c) in t.char_indices() {
        depth += i32::from(matches!(c, '(' | '[' | '⦃' | '⟦')) - i32::from(matches!(c, ')' | ']' | '⦄' | '⟧'));
        if c == '=' && depth == 0 && !t[..k].ends_with(['<', '>', '!', ':']) && !t[k + 1..].starts_with(['=', '>']) {
            at.push(k);
        }
    }
    let [k] = at.as_slice() else { return None };
    (!t.contains(['⇔', '⇒', '∧', '∨', '⦃'])).then_some((t[..*k].trim(), t[k + 1..].trim()))
}

fn index_number(r: &Ref, arity: usize) -> Option<Vec<i64>> {
    if arity == 1 {
        return Some(vec![r.single()?.parse().ok()?]);
    }
    match r.lower.as_slice() {
        [one] if one.len() == arity => digits(&one.chars().map(String::from).collect::<Vec<_>>()),
        l if l.len() == arity => digits(l),
        _ => None,
    }
}

/// 行が積の決め方なら、基底の文字・番号の個数・決め方・後ろの条件・「ほかは 0」か
fn rule(line: &str) -> Option<(String, usize, Rule, Vec<String>, bool)> {
    if line.starts_with('@') || !line.contains('=') {
        return None;
    }
    let (line, zero) = rest_zero(line);
    let parts = split(&line, |c| c == ',');
    if let Some(r) = parts.first().and_then(|p| square(p)) {
        return (parts.len() == 1).then(|| ("e".into(), 0, Rule::Square(r), Vec::new(), false));
    }
    let (left, right) = sides(parts[0])?;
    let bracket = unbracket(left);
    let (a, b) = pair(bracket.as_deref().unwrap_or(left))?;
    let bracket = bracket.is_some();
    if !a.name.chars().all(char::is_alphabetic) || matches!(a.name.as_str(), "x" | "y" | "z" | "t" | "partial" | "delta") || multiplies(right, &a.name) {
        return None;
    }
    // 番号が全部文字
    let letters = |r: &Ref| r.lower.iter().all(|t| text::is_index(t.trim_matches(['{', '}']))).then(|| r.lower.iter().map(|t| t.trim_matches(['{', '}']).to_string()).collect::<Vec<_>>());
    if let (Some(i), Some(j)) = (letters(&a), letters(&b)) {
        let all: Vec<&String> = i.iter().chain(&j).collect();
        let distinct = all.iter().enumerate().all(|(k, v)| !all[..k].contains(v));
        // 右辺が同じ基底の元か、0
        let linear = text::refs(right).iter().any(|r| r.name == a.name) || right == "0";
        if distinct && linear && i.len() == j.len() && i.len() <= 2 {
            let tail = parts[1..].iter().map(|p| p.to_string()).collect();
            return Some((a.name.clone(), i.len(), Rule::Lettered(i, j, right.into(), bracket), tail, zero));
        }
        return None;
    }
    // 番号が数の $E_{12}E_{21}=E_{11}$ は、行列単位の等式として今までの道が答える
    if a.name != "e" {
        return None;
    }
    let arity = 1;
    let mut out = Vec::new();
    for p in &parts {
        let (l, r) = sides(p)?;
        let own = unbracket(l);
        if own.is_some() != bracket {
            return None;
        }
        let (x, y) = pair(own.as_deref().unwrap_or(l)).filter(|(x, _)| x.name == a.name)?;
        if multiplies(r, &a.name) {
            return None;
        }
        out.push((index_number(&x, arity)?, index_number(&y, arity)?, r.to_string()));
    }
    // 右辺がすべて 0 でない数だけの行 $e_1^2=1$ は、クリフォードの決まり
    let linear = out.iter().any(|x| text::refs(&x.2).iter().any(|r| r.name == a.name));
    let constant = out.iter().any(|x| x.2 != "0" && text::refs(&x.2).iter().all(|r| r.name != a.name));
    (linear && !constant).then(|| (a.name.clone(), arity, Rule::Listed(out, bracket), Vec::new(), zero))
}

/// `e^(2)=右辺` の右辺（右辺に $e$ の累乗があれば None）
fn square(part: &str) -> Option<String> {
    let (l, r) = sides(part)?;
    let r = r.trim();
    (l.replace(' ', "") == "e^(2)" && !r.is_empty() && !r.contains("e^") && !r.contains("e_") && !r.contains(['⟦', '@'])).then(|| r.to_string())
}

/// 行が係数の決め方なら、名前・決め方・後ろの条件・「ほかは 0」か
fn coefficients(line: &str) -> Option<(String, Coefficients, Vec<String>, bool)> {
    if line.starts_with('@') || !line.contains('^') {
        return None;
    }
    let (line, zero) = rest_zero(line);
    let parts = split(&line, |c| c == ',');
    let one = |t: &str| -> Option<(String, [String; 3], String)> {
        let (l, r) = sides(t)?;
        let refs = text::refs(l);
        let [c] = refs.as_slice() else { return None };
        (c.from == 0 && c.to == l.chars().count()).then_some(())?;
        Some((c.name.clone(), c.triple()?, r.to_string()))
    };
    let (name, at, right) = one(parts[0])?;
    if at.iter().all(|t| text::is_index(t.trim_matches(['{', '}']))) {
        let at = at.map(|t| t.trim_matches(['{', '}']).to_string());
        if at[0] == at[1] || at[1] == at[2] || at[0] == at[2] || text::refs(&right).iter().any(|r| r.name == name) {
            return None;
        }
        return Some((name, Coefficients::Lettered(at, right), parts[1..].iter().map(|p| p.to_string()).collect(), zero));
    }
    let mut out = Vec::new();
    for p in &parts {
        let (n, at, r) = one(p)?;
        if n != name {
            return None;
        }
        out.push((digits(&at)?.try_into().ok()?, r));
    }
    Some((name, Coefficients::Listed(out), Vec::new(), zero))
}

/// 積の決め方の行があるかもしれない一覧か（字の並びだけ）
fn hint(line: &str) -> bool {
    line.contains('=') && (line.contains('_') || line.contains("e^(2)"))
}

/// その行だけで、積の表と分かるか（$e_1e_2=e_3$ の片方だけなら、クリフォードの積に付けた名前とも読める）
fn decisive(r: &Rule) -> bool {
    match r {
        Rule::Listed(_, true) => true,
        Rule::Listed(v, _) => v.iter().any(|x| x.0 == x.1 || v.iter().any(|y| y.0 == x.1 && y.1 == x.0)),
        _ => true,
    }
}

/// 番号の範囲の条件から、始めと終わり
fn range(tail: &[String], letters: &[String], sheet: &Sheet) -> Result<Option<(i64, i64)>, String> {
    let parts: Vec<&str> = tail.iter().map(|t| t.trim()).filter(|t| !t.is_empty()).collect();
    if parts.is_empty() {
        return Ok(None);
    }
    let unread = || format!("番号の範囲「{}」を読めません。1 ≤ i, j ≤ 3 のように書いてください", parts.join(", "));
    let whole = |t: &str| sheet.parse(t).and_then(|e| sheet.whole(&e, &Env::new())).map_err(|_| unread());
    let mut out: Option<(i64, i64)> = None;
    for c in index_rows::conditions(&parts, letters).ok_or_else(unread)? {
        let found = if let Some((_, n)) = index_rows::cyclic(&c) {
            (0, whole(n)? - 1)
        } else if let Some((_, (lo, hi))) = entries::condition(&c) {
            (whole(&lo)?, whole(&hi)?)
        } else {
            let (_, set) = c.split_once('∈').ok_or_else(unread)?;
            let items = crate::views::set_items(set.trim(), &sheet.params).ok_or_else(unread)?;
            let v: Vec<i64> = items.iter().map(|t| t.parse().ok()).collect::<Option<_>>().ok_or_else(unread)?;
            let (a, b) = (v.iter().min().copied().ok_or_else(unread)?, v.iter().max().copied().unwrap_or(0));
            if b - a + 1 != v.len() as i64 {
                return Err("番号は、続いた整数にしてください".into());
            }
            (a, b)
        };
        if found.1 < found.0 {
            return Err("番号の範囲が空です".into());
        }
        if out.is_some_and(|o| o != found) {
            return Err("基底の番号の範囲が、文字ごとに違います".into());
        }
        out = Some(found);
    }
    Ok(out)
}

/// 積の種類: 基底の文字・番号の個数（0 は $e^2=s$）・括弧積か。1 つの一覧に、いくつあってもよい
type Key = (String, usize, bool);

fn key_of(r: &(String, usize, Rule, Vec<String>, bool)) -> Key {
    (r.0.clone(), r.1, r.2.bracket())
}

/// 読んだ一覧
struct Page {
    basis: String,
    /// 括弧積 $[e_i,e_j]$ で決めたか
    bracket: bool,
    sheet: Sheet,
    tables: Vec<String>,
    /// 積の決め方の行
    products: Vec<String>,
    /// 係数の決め方の行と、名前
    constants: Vec<(String, String)>,
    /// 元に付けた名前の行
    named: Vec<(String, String)>,
    table: Rc<Table>,
    /// 範囲の外に出た積（1 つ目の説明）
    outside: Option<String>,
    /// 決まらない積のわけ（1 つ目）
    why: Option<String>,
}

/// スライダーと、使えるふつうの行だけの定義の表
fn plain_defs(lines: &[String], params: &Params) -> Rc<crate::expand::Defs> {
    let simple: Vec<&str> = lines.iter().map(String::as_str).filter(|l| !l.starts_with('@') && sides(l).is_some_and(|(h, _)| h.trim_matches(['{', '}']).chars().count() <= 8 && !h.contains(['_', '^', '(', ' ']))).collect();
    Rc::new(crate::expand::Defs::parse(&simple.join("\n"), params))
}

/// 1 つの名前の左辺 `x=…`
fn head_name(line: &str) -> Option<(String, String)> {
    let (l, r) = sides(line).filter(|(l, _)| !l.contains(['_', '^', '(']))?;
    let n = crate::views::unwritten(l);
    let single = n.chars().count() == 1 && n.chars().all(char::is_alphabetic) || crate::parser::is_greek_letter(&n);
    (single && !matches!(n.as_str(), "e" | "i" | "x" | "y" | "z" | "t")).then(|| (n, r.to_string()))
}

impl Page {
    /// `key` の積（基底の文字・番号の個数・括弧積か）の一覧を読む
    fn read(lines: &[String], params: &Params, key: &Key) -> Result<Option<Page>, String> {
        let refs: Vec<&str> = lines.iter().map(String::as_str).collect();
        let rules: Vec<(String, (String, usize, Rule, Vec<String>, bool))> = lines.iter().filter_map(|l| rule(l).map(|r| (l.clone(), r))).filter(|r| key_of(&r.1) == *key).collect();
        let lists: Vec<(String, (String, Coefficients, Vec<String>, bool))> = lines.iter().filter_map(|l| coefficients(l).map(|c| (l.clone(), c))).collect();
        let Some((_, (basis, arity, first, ..))) = rules.first() else { return Ok(None) };
        let (basis, arity, bracket) = (basis.clone(), *arity, first.bracket());
        // 積どうしの決まりの行があれば、クリフォード代数の一覧。e に値を決めた行があれば、文字でない
        let settled = rules.iter().filter(|r| r.1 .0 == basis).any(|r| decisive(&r.1 .2));
        if !settled && crate::exterior::clifford_page(&lines.join("\n"), &[], params) || params.contains_key(&basis) || given(lines, &basis, params) || matches!(first, Rule::Square(_)) && !letter_used(&refs) {
            return Ok(None);
        }
        // もう決まっている組の積だけを書いた行 $e_2^2=-e_1$ は、決まりでなく、確かめる等式。括弧積は、逆の順 $[e_2,e_1]=-[e_1,e_2]$ も決まっている
        let mut settled: Vec<(Vec<i64>, Vec<i64>)> = Vec::new();
        let mut whole = false;
        let mine: Vec<&(String, (String, usize, Rule, Vec<String>, bool))> = rules
            .iter()
            .filter(|r| r.1 .0 == basis && r.1 .1 == arity && r.1 .2.bracket() == bracket)
            .filter(|r| {
                let fresh = !whole
                    && match &r.1 .2 {
                        Rule::Listed(v, _) => v.iter().any(|x| !settled.iter().any(|s| s.0 == x.0 && s.1 == x.1)),
                        _ => settled.is_empty(),
                    };
                if let (true, Rule::Listed(v, _)) = (fresh, &r.1 .2) {
                    settled.extend(v.iter().map(|x| (x.0.clone(), x.1.clone())));
                    if bracket {
                        settled.extend(v.iter().map(|x| (x.1.clone(), x.0.clone())));
                    }
                }
                whole |= fresh && (r.1 .4 || !matches!(r.1 .2, Rule::Listed(..)));
                fresh
            })
            .collect();
        // 積の行が使う係数の名前。積の行が無い係数だけの一覧は、ここへ来ない
        let mut tables: Vec<String> = Vec::new();
        for (_, (_, _, r, ..)) in &mine {
            let text = match r {
                Rule::Lettered(_, _, t, _) => t.clone(),
                _ => String::new(),
            };
            for r in text::refs(&text).into_iter().filter(|r| r.triple().is_some() && r.name != "delta" && r.name != basis) {
                if !tables.contains(&r.name) {
                    tables.push(r.name);
                }
            }
        }
        let mut sheet = Sheet::empty(params, plain_defs(lines, params), (1, 0));
        sheet.names.extend(tables.iter().map(|t| text::head(t)));
        sheet.letter = (arity == 0).then(|| "e".to_string());
        sheet.names.extend(sheet.defs.names());
        // 係数も同じ: 式の行は 1 つ目だけ、並びの行は、まだ書いていない番号のあるものだけが決まり
        let mut told: BTreeMap<String, (bool, Vec<[i64; 3]>)> = BTreeMap::new();
        let lists: Vec<_> = lists
            .into_iter()
            .filter(|l| tables.contains(&l.1 .0))
            .filter(|(_, (name, c, _, zero))| {
                let t = told.entry(name.clone()).or_default();
                let fresh = !t.0
                    && match c {
                        Coefficients::Lettered(..) => t.1.is_empty(),
                        Coefficients::Listed(v) => v.iter().any(|x| !t.1.contains(&x.0)),
                    };
                if let (true, Coefficients::Listed(v)) = (fresh, c) {
                    t.1.extend(v.iter().map(|x| x.0));
                }
                t.0 |= fresh && (*zero || matches!(c, Coefficients::Lettered(..)));
                fresh
            })
            .collect();
        // 番号の範囲
        let mut found: Option<(i64, i64)> = None;
        let mut join = |r: Option<(i64, i64)>| -> Result<(), String> {
            match (found, r) {
                (Some(a), Some(b)) if a != b => Err(format!("基底の番号の範囲が、行によって違います（{} から {} までと、{} から {} まで）", a.0, a.1, b.0, b.1)),
                (None, Some(b)) => {
                    found = Some(b);
                    Ok(())
                }
                _ => Ok(()),
            }
        };
        let mut seen: Vec<i64> = Vec::new();
        for (_, (_, _, r, tail, _)) in &mine {
            match r {
                Rule::Lettered(i, j, right, _) => {
                    let mut letters: Vec<String> = i.iter().chain(j).cloned().collect();
                    letters.extend(text::index_letters(&text::normal(right, &basis, &tables)?, &|v| params.contains_key(v)).into_iter().filter(|v| !letters.contains(v)).collect::<Vec<_>>());
                    join(range(tail, &letters, &sheet)?)?;
                    join(sum_range(right, &basis, &tables, &sheet))?;
                }
                Rule::Listed(v, _) => {
                    for (a, b, right) in v {
                        seen.extend(a.iter().chain(b));
                        seen.extend(text::refs(right).iter().filter(|r| r.name == basis).filter_map(|r| index_number(r, arity)).flatten());
                    }
                }
                Rule::Square(_) => join(Some((0, 1)))?,
            }
        }
        for (_, (_, c, tail, _)) in &lists {
            match c {
                Coefficients::Lettered(at, _) => join(range(tail, at, &sheet)?)?,
                Coefficients::Listed(v) => seen.extend(v.iter().flat_map(|x| x.0)),
            }
        }
        for l in lines {
            // 範囲だけの行 `1<=i<=3,1<=j<=3`
            let parts: Vec<String> = split(l, |c| c == ',').iter().map(|t| t.to_string()).collect();
            if !l.contains('_') && parts.iter().all(|p| entries::condition(p).is_some_and(|c| text::is_index(&c.0))) {
                let letters: Vec<String> = parts.iter().filter_map(|p| entries::condition(p).map(|c| c.0)).collect();
                let wanted = mine.iter().any(|m| matches!(&m.1 .2, Rule::Lettered(i, j, ..) if i.iter().chain(j).any(|v| letters.contains(v))));
                if wanted {
                    join(range(&parts, &letters, &sheet)?)?;
                }
            }
        }
        let range = match (found, seen.iter().min(), seen.iter().max()) {
            (Some(r), Some(a), Some(b)) if *a < r.0 || *b > r.1 => return Err(format!("番号 {} は、書いてある範囲（{} から {} まで）の外です", if *a < r.0 { a } else { b }, r.0, r.1)),
            (Some(r), ..) => r,
            (None, Some(a), Some(b)) => ((*a).min(1), *b),
            _ => {
                let gone: Vec<String> = tables.iter().filter(|t| !lists.iter().any(|l| l.1 .0 == **t)).cloned().collect();
                // 番号の文字だけの等式 a_ia_j=a_{i+j} は、数列の等式とも読めるので、e・E のほかは黙って譲る
                if gone.is_empty() && !matches!(basis.as_str(), "e" | "E") {
                    return Ok(None);
                }
                return Err(match gone.first() {
                    Some(c) => format!("係数 {c} が決まっていません。{c}^1_{{11}}=1 のような行か、{c}^k_{{ij}}=… の行を足してください"),
                    None => "基底の番号の範囲が決まりません。行の終わりに 1 ≤ i, j ≤ 3 のように書いてください".into(),
                });
            }
        };
        if arity == 1 && range.0 < 0 {
            return Err("基底の番号は 0 以上にしてください".into());
        }
        sheet.range = range;
        let one: Vec<i64> = (range.0..=range.1).collect();
        sheet.labels = match arity {
            2 => one.iter().flat_map(|a| one.iter().map(move |b| vec![*a, *b])).collect(),
            _ => one.iter().map(|a| vec![*a]).collect(),
        };
        // 係数
        for (_, (name, c, _, zero)) in &lists {
            let key = text::head(name);
            match c {
                Coefficients::Lettered(at, right) => {
                    let (e, _) = compile(right, &basis, &tables, at, &sheet)?;
                    sheet.rules.insert(key.clone(), (at.clone().map(|v| own(&v)), e));
                    // 何度も使うので、全部の番号の値を先に求める（出ない番号は、使うときに理由を言う）
                    let job = crate::timing::job();
                    let mut p = [range.0; 3];
                    let mut found = BTreeMap::new();
                    loop {
                        if let Ok(t) = sheet.constant(&key, p) {
                            found.insert(p, t);
                        }
                        if job.out_of_time() || !advance(&mut p, &[range; 3]) {
                            break;
                        }
                    }
                    sheet.constants.entry(key).or_default().extend(found);
                }
                Coefficients::Listed(v) => {
                    for (at, right) in v {
                        let (e, _) = compile(right, &basis, &tables, &[], &sheet)?;
                        let t = sheet.number(&e, &Env::new()).map_err(|h| h.text())?;
                        let old = sheet.constants.entry(key.clone()).or_default().insert(*at, t.clone());
                        if old.is_some_and(|o| table::equal(&[o], std::slice::from_ref(&t)) != Some(true)) {
                            return Err(format!("{name}^{}_{{{}{}}} の値が 2 つあります。どちらかの行を直してください", at[2], at[0], at[1]));
                        }
                    }
                }
            }
            if *zero {
                let m = sheet.constants.entry(text::head(name)).or_default();
                let mut at = [range.0; 3];
                loop {
                    m.entry(at).or_insert_with(Term::zero);
                    if !advance(&mut at, &[range; 3]) {
                        break;
                    }
                }
            }
        }
        let mut page = Page { basis, bracket, sheet, tables, products: mine.iter().map(|m| m.0.clone()).collect(), constants: lists.iter().map(|l| (l.0.clone(), l.1 .0.clone())).collect(), named: Vec::new(), table: Rc::new(Table::new(Vec::new())), outside: None, why: None };
        page.build(&mine.iter().map(|m| (&m.1 .2, m.1 .4)).collect::<Vec<_>>())?;
        page.names(lines)?;
        Ok(Some(page))
    }

    /// 基底の元の書き方
    fn written(&self) -> Vec<[String; 2]> {
        if self.sheet.letter.is_some() {
            return vec![["1".into(), "1".into()], ["e".into(), "e".into()]];
        }
        let b = &self.basis;
        let latex = crate::axioms::latex_name(b);
        let two = |l: &[i64]| l.iter().map(i64::to_string).collect::<Vec<_>>().join(if l.iter().any(|v| *v > 9) { "," } else { "" });
        self.sheet.labels.iter().map(|l| [crate::expand::screen_name(&format!("{b}_{}", two(l))), format!("{latex}_{{{}}}", two(l))]).collect()
    }

    /// 積の表を作る
    fn build(&mut self, rules: &[(&Rule, bool)]) -> Result<(), String> {
        let mut t = Table::new(self.written());
        let n = t.dim();
        let place = |l: &[i64], s: &Sheet| s.labels.iter().position(|x| x == l);
        let job = crate::timing::job();
        let set = |t: &mut Table, i: usize, j: usize, v: &[Term]| -> Result<(), String> {
            for (k, c) in v.iter().enumerate() {
                if t.at(i, j, k).is_some_and(|o| table::equal(std::slice::from_ref(o), std::slice::from_ref(c)) != Some(true)) {
                    return Err(format!("{}{} の値が 2 つあります。どちらかの行を直してください", t.names[i][0], t.names[j][0]));
                }
                t.set(i, j, k, c.clone());
            }
            Ok(())
        };
        for (r, _) in rules {
            match r {
                Rule::Square(right) => {
                    let (e, _) = compile(right, &self.basis, &self.tables, &[], &self.sheet)?;
                    let v = self.element(&e, &Env::new()).map_err(|h| h.text())?;
                    let unit = [Term::one(), Term::zero()];
                    set(&mut t, 0, 0, &unit)?;
                    set(&mut t, 0, 1, &[Term::zero(), Term::one()])?;
                    set(&mut t, 1, 0, &[Term::zero(), Term::one()])?;
                    set(&mut t, 1, 1, &v)?;
                }
                Rule::Listed(v, _) => {
                    for (a, b, right) in v {
                        let (e, _) = compile(right, &self.basis, &self.tables, &[], &self.sheet)?;
                        let (Some(i), Some(j)) = (place(a, &self.sheet), place(b, &self.sheet)) else { continue };
                        let v = self.element(&e, &Env::new()).map_err(|h| h.text())?;
                        set(&mut t, i, j, &v)?;
                    }
                }
                Rule::Lettered(i, j, right, _) => {
                    let letters: Vec<String> = i.iter().chain(j).cloned().collect();
                    let (e, _) = compile(right, &self.basis, &self.tables, &letters, &self.sheet)?;
                    // 決める文字のほかに、番号の文字が余っていないか
                    let free = free_letters(&e, &self.sheet).into_iter().find(|v| !letters.iter().any(|l| own(l) == *v));
                    if let Some(v) = free {
                        return Err(format!("右辺の番号 {} が、左辺にも Σ の下にもありません", text::restored(&v)));
                    }
                    for p in 0..n * n {
                        if job.out_of_time() {
                            return Err(Halt::Late.text());
                        }
                        let (a, b) = (p / n, p % n);
                        let at: Vec<i64> = self.sheet.labels[a].iter().chain(&self.sheet.labels[b]).copied().collect();
                        let env: Env = letters.iter().map(|v| own(v)).zip(at).collect();
                        match self.element(&e, &env) {
                            Ok(v) => set(&mut t, a, b, &v)?,
                            Err(Halt::Late) => return Err(Halt::Late.text()),
                            Err(h) => {
                                let slot = if matches!(h, Halt::Outside(_)) { &mut self.outside } else { &mut self.why };
                                slot.get_or_insert(format!("{}{}: {}", t.names[a][0], t.names[b][0], h.text()));
                            }
                        }
                    }
                }
            }
        }
        if rules.iter().any(|r| r.1) {
            for (i, j) in t.missing() {
                (0..n).for_each(|k| t.set(i, j, k, Term::zero()));
            }
        }
        if self.bracket {
            // 書いていない側は、[y, x] = −[x, y] と [x, x] = 0 から
            for (i, j) in t.missing() {
                let v = if i == j { Some(vec![Term::zero(); n]) } else { t.product(j, i).map(|v| v.into_iter().map(crate::exact::term::neg).collect()) };
                v.into_iter().flatten().enumerate().for_each(|(k, c)| t.set(i, j, k, c));
            }
        }
        self.table = Rc::new(t);
        self.sheet.bracket = self.bracket;
        self.sheet.table = Some(self.table.clone());
        Ok(())
    }

    fn element(&self, e: &Expr, env: &Env) -> Result<Element, Halt> {
        match self.sheet.value(e, env)? {
            Value::Element(v) => Ok(v),
            v => match self.sheet.paired(v, Value::Element(vec![Term::zero(); self.sheet.labels.len()]))? {
                (Value::Element(v), _) => Ok(v),
                _ => calc::say("内部エラー: 値の種類"),
            },
        }
    }

    /// 元に名前を付けた行 $x=2e_1+e_2$（増えなくなるまで）
    fn names(&mut self, lines: &[String]) -> Result<(), String> {
        loop {
            let before = self.named.len();
            for l in lines {
                let Some((n, right)) = head_name(l).filter(|(n, _)| !self.sheet.params.contains_key(n) && !self.named.iter().any(|x| x.1 == *n)) else { continue };
                if self.owns(&right) {
                    let (e, _) = compile(&right, &self.basis, &self.tables, &[], &self.sheet)?;
                    self.sheet.elements.insert(n.clone(), e);
                    self.named.push((l.clone(), n));
                }
            }
            if self.named.len() == before {
                return Ok(());
            }
        }
    }

    /// 式が、この積の元か係数を使っているか
    fn owns(&self, t: &str) -> bool {
        if text::refs(t).iter().any(|r| r.name == self.basis && self.sheet.letter.is_none() || self.tables.contains(&r.name) && r.triple().is_some()) {
            return true;
        }
        let Some(s) = crate::generic::Scan::new(t) else { return false };
        let uses = |n: &str| s.uses(n).next().is_some();
        self.sheet.elements.keys().any(|n| uses(n)) || self.sheet.letter.is_some() && uses_letter(t)
    }
}

/// 文が $e$ を、累乗の底（整数の指数のほか）でなく、1 つの元として使っているか
fn uses_letter(t: &str) -> bool {
    use crate::parser::{Constant, Tok};
    let Some(s) = crate::generic::Scan::new(t) else { return false };
    let at: Vec<usize> = (0..s.len_tokens()).filter(|&k| s.tok(k) == Some(&Tok::Const(Constant::E))).collect();
    // 指数関数 e^x・座標の入った式は、今までどおりの数 e
    let power = |k: usize| s.tok(k + 1) == Some(&Tok::Caret) && !matches!((s.tok(k + 2), s.tok(k + 3), s.tok(k + 4)), (Some(Tok::LParen), Some(Tok::Num(_)), Some(Tok::RParen)) | (Some(Tok::Num(_)), ..));
    let plane = s.names().iter().any(|n| matches!(n.as_str(), "x" | "y" | "z" | "t"));
    !at.is_empty() && !plane && !at.iter().any(|&k| power(k))
}

/// $e^2=s$ の $e$ を文字と読むか: ほかの行か右辺が $e$ を元として使い、指数関数 $e^x$ を使う行が無いとき（$e^2=1$ だけの行は、数の等式のまま）
fn letter_used(lines: &[&str]) -> bool {
    use crate::parser::{Constant, Tok};
    let powers = lines.iter().any(|l| {
        let Some(s) = crate::generic::Scan::new(l) else { return l.contains("exp(") };
        (0..s.len_tokens()).any(|k| s.tok(k) == Some(&Tok::Const(Constant::E)) && s.tok(k + 1) == Some(&Tok::Caret) && !matches!((s.tok(k + 2), s.tok(k + 3), s.tok(k + 4)), (Some(Tok::LParen), Some(Tok::Num(_)), Some(Tok::RParen)) | (Some(Tok::Num(_)), ..)))
    });
    !powers && lines.iter().any(|l| square(l).map_or_else(|| uses_letter(l), |r| uses_letter(&r)))
}

/// 基底の文字に、ほかの行が値を決めているか（数列 $a_n=\dots$・ベクトル $e_1=(1,0)$・行列 $\sigma_1$）
fn given(lines: &[String], basis: &str, params: &Params) -> bool {
    let whole = |l: &str| {
        let Some((left, _)) = sides(split(l, |c| c == ',')[0]) else { return false };
        matches!(text::refs(left).as_slice(), [r] if r.name == basis && r.upper.is_none() && r.from == 0 && r.to == left.chars().count()) || !left.contains(['_', '^']) && crate::views::unwritten(left) == basis
    };
    params.keys().any(|k| k.strip_prefix(basis).is_some_and(|d| !d.is_empty() && d.bytes().all(|b| b.is_ascii_digit()))) || lines.iter().any(|l| whole(l))
}

/// 右辺の Σ に書いた範囲（`@sum(k,1,3)`）
fn sum_range(right: &str, basis: &str, tables: &[String], sheet: &Sheet) -> Option<(i64, i64)> {
    let t = text::normal(right, basis, tables).ok()?;
    let e = sheet.parse(&text::sealed(&t, &text::index_letters(&t, &|v| sheet.params.contains_key(v)))?).ok()?;
    let found = std::cell::Cell::new(None);
    e.rewrite(&|n| {
        if let Expr::Binder { op, args, .. } = n {
            if let ("sum", [a, b]) = (op.as_str(), args.as_slice()) {
                found.set(found.get().or(sheet.whole(a, &Env::new()).ok().zip(sheet.whole(b, &Env::new()).ok())));
            }
        }
        None
    });
    found.get()
}

/// 式を読む。`letters` は、文から分かる番号の文字に足すもの
fn compile(t: &str, basis: &str, tables: &[String], letters: &[String], sheet: &Sheet) -> Result<(Expr, Vec<String>), String> {
    let t = text::normal(t, basis, tables)?;
    let mut all = letters.to_vec();
    all.extend(text::index_letters(&t, &|v| sheet.params.contains_key(v)).into_iter().filter(|v| !letters.contains(v)));
    let t = text::sealed(&t, &all).ok_or("この行の字を読めません")?;
    sheet.parse(&t).map(|e| (e, all)).map_err(|h| h.text())
}

/// 式の中の、Σ が動かさない番号の文字（出てきた順）
fn free_letters(e: &Expr, sheet: &Sheet) -> Vec<String> {
    fn walk(e: &Expr, bound: &mut Vec<String>, out: &mut Vec<String>) {
        let vars = |e: &Expr| {
            let mut v = Vec::new();
            e.collect_vars(&mut v);
            v
        };
        match e {
            Expr::Binder { var, args, body, .. } => {
                args.iter().for_each(|a| walk(a, bound, out));
                bound.push(var.clone());
                walk(body, bound, out);
                bound.pop();
            }
            Expr::Op { op, args } if op == "sumset" && args.len() == 3 => {
                let own = vars(&args[0]);
                let n = bound.len();
                bound.extend(own);
                walk(&args[1], bound, out);
                walk(&args[2], bound, out);
                bound.truncate(n);
            }
            Expr::Neg(a) => walk(a, bound, out),
            Expr::Bin(_, a, b) => {
                walk(a, bound, out);
                walk(b, bound, out);
            }
            Expr::Index { index, .. } => walk(index, bound, out),
            Expr::Tuple(v) => v.iter().for_each(|a| walk(a, bound, out)),
            Expr::Op { args, .. } | Expr::Call(_, args) => args.iter().for_each(|a| walk(a, bound, out)),
            e => {
                for v in vars(e) {
                    if text::is_own(&v) && !bound.contains(&v) && !out.contains(&v) {
                        out.push(v);
                    }
                }
            }
        }
    }
    let _ = sheet;
    let mut out = Vec::new();
    walk(e, &mut Vec::new(), &mut out);
    out
}

/// 括弧の無い 3 つ以上の元の並び $e_1e_2e_3$ があるか
fn unbracketed(t: &str, basis: &str) -> bool {
    let c: Vec<char> = t.chars().collect();
    let own: Vec<Ref> = text::refs(t).into_iter().filter(|r| r.name == basis).collect();
    own.windows(3).any(|w| (0..2).all(|k| c[w[k].to..w[k + 1].from].iter().all(|x| *x == ' ')))
}

/// 行を読む前に、自分の行を印に替え、一覧から外す。積の決め方の行が無ければ None
pub(crate) fn open(src: &str, rows: &mut [String], params: &Params) -> Result<Option<String>, String> {
    SHOWN.with(|s| s.borrow_mut().clear());
    // A = Σ_P c_P P, c_P = 2^{-n} tr(P*A)（views/symmetry/pauli.rs）
    for r in rows.iter_mut() {
        if let Some(t) = crate::views::symmetry::open(r) {
            *r = t;
        }
    }
    // 番号が 3 つ以上の δ（deltas.rs）
    let spread = deltas::open(src, rows, params)?;
    Ok(tabled(spread.as_deref().unwrap_or(src), rows, params)?.or(spread))
}

/// 答えを覚えて、印の行にする
fn kept(s: Shown) -> String {
    SHOWN.with(|v| {
        let mut v = v.borrow_mut();
        let mark = format!("{MARK}{})", v.len());
        v.push((mark.clone(), s));
        mark
    })
}

/// [`open`] の、積の表の行
fn tabled(src: &str, rows: &mut [String], params: &Params) -> Result<Option<String>, String> {
    if !src.lines().chain(rows.iter().map(String::as_str)).any(hint) {
        return Ok(None);
    }
    let mut lines: Vec<String> = Vec::new();
    for l in src.lines().map(str::trim).chain(rows.iter().map(|r| r.trim())).filter(|l| !l.is_empty()) {
        if !lines.iter().any(|x| x == l) {
            lines.push(l.to_string());
        }
    }
    let mut keys: Vec<Key> = Vec::new();
    for k in lines.iter().filter_map(|l| rule(l).map(|r| key_of(&r))) {
        if !keys.contains(&k) {
            keys.push(k);
        }
    }
    let mut src = src.to_string();
    let mut changed = false;
    for key in &keys {
        if let Some(rest) = one(&src, &lines, rows, params, key)? {
            src = rest;
            changed = true;
        }
    }
    Ok(changed.then_some(src))
}

/// 積 1 種類の行を印に替える
fn one(src: &str, lines: &[String], rows: &mut [String], params: &Params, key: &Key) -> Result<Option<String>, String> {
    let page = match Page::read(lines, params, key) {
        Ok(None) => return Ok(None),
        Ok(Some(p)) => p,
        Err(why) => {
            // 誤りは、積・係数を使う行だけに出す
            let owned = |l: &str| rule(l).is_some_and(|r| key_of(&r) == *key) || key.1 > 0 && (coefficients(l).is_some() || rule(l).is_none() && text::refs(l).iter().any(|r| r.name == key.0));
            if rows.iter().any(|r| owned(r.trim())) {
                return Err(why);
            }
            return Ok(Some(src.lines().filter(|l| !owned(l.trim())).collect::<Vec<_>>().join("\n")));
        }
    };
    let mine = |l: &str| page.products.iter().any(|p| p == l) || page.constants.iter().any(|c| c.0 == l) || page.named.iter().any(|n| n.0 == l);
    // ほかの積の決まりの行は、その積の番で読む
    let other = |l: &str| rule(l).is_some_and(|r| key_of(&r) != *key);
    for r in rows.iter_mut().filter(|r| !r.starts_with(MARK)) {
        let line = r.trim().to_string();
        let found = if mine(&line) { say::defined(&page, &line)? } else if page.owns(&line) && !other(&line) { say::used(&page, &line)? } else { continue };
        *r = kept(found);
    }
    Ok(Some(src.lines().filter(|l| !mine(l.trim()) && (other(l.trim()) || !page.owns(l.trim()))).collect::<Vec<_>>().join("\n")))
}

/// 差が恒等的に 0 か、スライダーの今の値で 0 か
enum Verdict {
    Always,
    Now,
    Fails(Vec<(String, Term)>),
    Unknown,
}

fn verdict(d: &[Term], params: &Params) -> Verdict {
    let mut out = Verdict::Always;
    for t in d.iter().filter(|t| !t.is_zero()) {
        match vanish::decide(t, &Default::default(), &[], params) {
            Zero::Always(false) => {}
            Zero::Always(true) => out = if matches!(out, Verdict::Unknown) { out } else { Verdict::Now },
            Zero::Never(p, _) => return Verdict::Fails(p),
            Zero::Unknown => out = Verdict::Unknown,
        }
    }
    out
}
