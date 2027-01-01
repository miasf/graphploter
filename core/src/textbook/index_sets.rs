//! 添字の付いた集合の族の ⋃・⋂（文書 42 の ST2）を、前からある道が読める形に直す。
//!
//! - 添字が有限個（$i\in I$・$1\le i\le3$）で、2 重の添字 $\bigcap_m\bigcup_nA_{m,n}$・補集合 $\left(\bigcup A_i\right)^c$・$X\setminus\bigcup A_i$・
//!   像と逆像 $f(\bigcap A_i)$・集合どうしの関係の中にあるものは、定義のまま $A_1\cup A_2\cup\dots$ に書き並べる。$I$ の元は文のまま入れるので、数でなくてもよい。
//!   ⋃・⋂ だけの行・終わりの無い添字の 1 重の族は、前からある道（`views/families.rs`・`views/limits.rs`）のまま
//! - 添字の集合が空なら、$\bigcup=\varnothing$。$\bigcap$ は、外の集合が書いてあるとき（$X\cap\bigcap$・$X\setminus\bigcap$・$\bigcap(X\setminus A_i)$・$\bigcap A_i^c$）だけ
//!   その集合で、無ければ断る
//! - 2 重の添字で、内側に終わりが無いもの（$\bigcap_{m=1}^\infty\bigcup_{n=1}^\infty[0,\tfrac mn]$）は、内側の区間の端が $n$ の単調な分数式と示せるときだけ、
//!   端を極限にした区間に直す（[`eliminated`]）。示せなければ断る

use fieldnum::trees::CollectTree as _;
use super::{Read, Sheet};
use crate::exact::num::{Int, Rat};
use crate::parser::{BinOp, Constant, Expr, Tok};
use crate::views::set_of_sets::{bare, braced, matching, name_of, outside, split};
use std::collections::BTreeMap;

/// 書き並べる、いちばん多い数
const MOST: usize = 256;

/// ⋃・⋂ 1 つ（文の中の位置）
pub(super) struct Big<'a> {
    pub from: usize,
    pub to: usize,
    /// ⋃ か
    pub union: bool,
    pub letter: &'a str,
    pub range: &'a str,
    pub body: &'a str,
}

/// 動く範囲
enum Over {
    /// 元の文
    Listed(Vec<String>),
    /// 整数の n = 下の端から先の全部
    Endless(i64),
    Other,
}

/// 集合 1 つ分の文の長さ（`A_(i)^(c)`・`(X∖A_(i))`・`f^(-1)(A_(i))`・`⦃…⦄`・中の ⋃）
fn factor(text: &str) -> Option<usize> {
    let lead = text.len() - text.trim_start().len();
    let t = &text[lead..];
    if t.starts_with("@bigcup(") || t.starts_with("@bigcap(") {
        let open = "@bigcup".len();
        let end = open + matching(&t[open..])? + 1;
        return Some(lead + end + factor(&t[end..])?);
    }
    let first = t.chars().next()?;
    let mut end = match first {
        '(' | '[' | '⦃' | '{' => {
            let e = matching(t)?;
            e + t[e..].chars().next()?.len_utf8()
        }
        '∅' | 'ℝ' | 'ℤ' | 'ℕ' | 'ℚ' => first.len_utf8(),
        c if c.is_alphabetic() => t.char_indices().find(|(_, c)| !c.is_alphanumeric()).map_or(t.len(), |p| p.0),
        _ => return None,
    };
    // 後ろに続く添字・引数・肩
    loop {
        let rest = &t[end..];
        let skip = rest.starts_with('_') || rest.starts_with('^');
        let open = usize::from(skip);
        if (rest[open..].starts_with('(') || rest[open..].starts_with('[')) && (skip || !matches!(first, '(' | '[' | '⦃')) {
            end += open + matching(&rest[open..])? + 1;
        } else if rest.starts_with('ᶜ') || rest.starts_with('°') {
            end += rest.chars().next()?.len_utf8();
        } else {
            break;
        }
    }
    Some(lead + end)
}

/// ⋃・⋂ の頭を外した中身が、集合でなく条件か
fn condition(body: &str) -> bool {
    let mut t = body.trim();
    while let Some(rest) = t.strip_prefix("@bigcup").or_else(|| t.strip_prefix("@bigcap")) {
        let Some(end) = crate::views::set_of_sets::round(rest) else { return false };
        t = rest[end + 1..].trim();
    }
    !outside(bare(t), |c| "<>≤≥=∈∧∨".contains(c)).is_empty()
}

/// 文の中の初めの ⋃・⋂（外側のもの）
pub(super) fn first(text: &str, after: usize) -> Option<Big<'_>> {
    let from = after + [text[after..].find("@bigcup("), text[after..].find("@bigcap(")].into_iter().flatten().min()?;
    let union = text[from..].starts_with("@bigcup(");
    let open = from + "@bigcup".len();
    let close = open + matching(&text[open..])?;
    let (letter, range) = text[open + 1..close].split_once(';')?;
    let to = close + 1 + factor(&text[close + 1..])?;
    // 中身が集合でなく条件（a ≤ x ≤ b）のものは、条件の「ある・すべて」として前からある道が読む
    if condition(&text[close + 1..to]) {
        return first(text, to);
    }
    Some(Big { from, to, union, letter: letter.trim(), range: range.trim(), body: text[close + 1..to].trim() })
}

/// 数かスライダーの端
fn end(text: &str, sheet: &Sheet) -> Option<f64> {
    let t = bare(text);
    if t == "∞" {
        return Some(f64::INFINITY);
    }
    t.parse::<f64>().ok().or_else(|| sheet.params.get(&name_of(t)?).filter(|v| v.im == 0.0).map(|v| v.re))
}

/// 並べた集合の元の文（名前は、定義の行をたどる）
pub(super) fn listed(text: &str, sheet: &Sheet, depth: usize) -> Option<Vec<String>> {
    let t = bare(text);
    // 保存した行の `I=\{\}` は `()`
    if t == "∅" || t == "()" || t.is_empty() && !text.trim().is_empty() {
        return Some(Vec::new());
    }
    if let Some(inner) = braced(t) {
        if !outside(inner, |c| "∣…".contains(c)).is_empty() {
            return None;
        }
        return Some(if inner.is_empty() { Vec::new() } else { split(inner, |c| c == ',').into_iter().map(|s| s.trim().to_string()).collect() });
    }
    let name = name_of(t).filter(|n| depth < 8 && !sheet.params.contains_key(n))?;
    sheet.lines.iter().find_map(|l| l.split_once('=').filter(|(h, _)| name_of(h).as_ref() == Some(&name)).and_then(|(_, r)| listed(r, sheet, depth + 1)))
}

fn over(b: &Big, sheet: &Sheet) -> Over {
    let range = bare(b.range);
    if range == "⊤" || range.is_empty() {
        return Over::Endless(1);
    }
    if let Some((_, s)) = range.split_once('∈').filter(|(l, _)| l.trim() == b.letter) {
        return match bare(s) {
            "ℕ" => Over::Endless(1),
            s => listed(s, sheet, 0).map_or(Over::Other, Over::Listed),
        };
    }
    let parts: Vec<&str> = range.split("<=").collect();
    if let [a, l, z] = parts[..] {
        if l.trim() == b.letter {
            return match (end(a, sheet), end(z, sheet)) {
                (Some(a), Some(z)) if a.fract() == 0.0 && z.is_infinite() => Over::Endless(a as i64),
                (Some(a), Some(z)) if a.is_finite() && z - a < MOST as f64 => Over::Listed((a.ceil() as i64..=z.floor() as i64).map(|k| k.to_string()).collect()),
                _ => Over::Other,
            };
        }
    }
    Over::Other
}

/// 文の中の文字 `letter` に、`value` を入れる（中に同じ文字を束縛する所があれば None）
pub(crate) fn put(text: &str, letter: &str, value: &str) -> Option<String> {
    let bound = ["@bigcup(", "@bigcap(", "@forall(", "@exists("].iter().any(|h| text.contains(&format!("{h}{letter};")) || text.contains(&format!("{h}{letter}∈"))) || text.contains(&format!("⦃{letter}∣"));
    if bound {
        return None;
    }
    let toks = crate::parser::tokenize(text).ok()?;
    let chars: Vec<char> = text.chars().collect();
    let hits: Vec<usize> = toks
        .iter()
        .filter(|t| match &t.tok {
            Tok::Var(v) => v == letter,
            Tok::Const(Constant::I) => letter == "i",
            Tok::Const(Constant::E) => letter == "e",
            _ => false,
        })
        .map(|t| t.pos)
        .filter(|&k| chars[k..].iter().collect::<String>().starts_with(letter))
        .collect();
    // 数 1 つ・括弧 1 組でなければ、括弧でくくる
    let plain = value.chars().all(char::is_alphanumeric) || braced(value).is_some();
    let mut out = String::new();
    let mut k = 0;
    while k < chars.len() {
        if hits.contains(&k) {
            // 2i の i に 3 を入れて 23 にならないように
            let digit = out.chars().last().is_some_and(|c| c.is_ascii_digit()) || chars.get(k + 1).is_some_and(char::is_ascii_digit);
            let index = out.ends_with("_(") || out.ends_with(',');
            out.push_str(&if plain && !digit || index && plain { value.to_string() } else { format!("({value})") });
            k += letter.chars().count();
        } else {
            out.push(chars[k]);
            k += 1;
        }
    }
    Some(out)
}

/// 空の ⋂ の、外の集合
fn universe(before: &str, after: &str, body: &str) -> Option<String> {
    let inner = bare(body);
    if let Some((k, _)) = outside(inner, |c| c == '∖').first() {
        return Some(inner[..*k].trim().to_string());
    }
    if inner.ends_with("^(c)") || inner.ends_with('ᶜ') {
        return Some("ℝ".into());
    }
    let left = before.trim_end();
    if let Some(l) = left.strip_suffix('∩').or_else(|| left.strip_suffix('∖')) {
        let cut = outside(l, |c| "=⊆⊂∪∩∖∈∧∨⇒".contains(c)).last().map_or(0, |(k, c)| k + c.len_utf8());
        // 開いた括弧の中なら、その括弧から
        let own = l[cut..].rfind('(').filter(|k| matching(&l[cut + k..]).is_none()).map_or(cut, |k| cut + k + 1);
        return Some(l[own..].trim().to_string()).filter(|t| !t.is_empty());
    }
    let right = after.trim_start().strip_prefix('∩')?;
    factor(right).map(|k| right[..k].trim().to_string())
}

/// 書き並べる所か: 2 重・補集合や差の中・関数に渡したもの・関係のある行
fn wanted(text: &str, b: &Big, sheet: &Sheet) -> bool {
    let related = !outside(text, |c| "=≠⊆⊂⊊⊇⊃⊋⊄⊈∈∉⇒⇔∧∨".contains(c)).is_empty() && !defines(text);
    let nested = nests(b.body);
    let (before, after) = (text[..b.from].trim_end(), text[b.to..].trim_start());
    // 決めた関数に渡したもの f(⋃…)・f^(-1)(⋃…) と、括弧の補集合 (⋃…)^(c)。測度 λ(⋃…) などの命令は、前からある道
    let given = before.strip_suffix(['(', '[']).is_some_and(|l| {
        let from = l.char_indices().rev().take_while(|(_, c)| c.is_alphanumeric()).last().map_or(l.len(), |p| p.0);
        let name = &l[from..];
        l.ends_with("^(-1)") || after.starts_with(")^(c)") || after.starts_with(")ᶜ") || !name.is_empty() && !l[..from].ends_with(['{', '@']) && sheet.lines.iter().any(|l| crate::parser::definition_head(l).is_some_and(|h| h.0 == name && h.1.len() == 1))
    });
    related || nested || given || before.ends_with(['∖', '∩', '∪', '△']) || after.starts_with(['^', 'ᶜ', '∩', '∪', '∖', '△'])
}

/// 中に、族 `A_(m,n)` の ⋃・⋂ があるか（条件で書いた集合 ⦃…∣…⦄ の 2 重の ⋃ は、前からある道が読む）
fn nests(body: &str) -> bool {
    (body.contains("@bigcup(") || body.contains("@bigcap(")) && !body.contains('∣')
}

/// 定義の行 `B=⋃…` か（左辺が名前 1 つか、その添字）
fn defines(text: &str) -> bool {
    let marks = outside(text, |c| "=≠⊆⊂⊊⊇⊃⊋⊄⊈∈∉⇒⇔∧∨".contains(c));
    matches!(marks[..], [(k, '=')] if name_of(&text[..k]).is_some_and(|n| n.starts_with(|c: char| c.is_uppercase())))
}

pub(super) fn read(line: &str, sheet: &Sheet, notes: &mut Vec<String>) -> Read {
    if !line.contains("@bigcup(") && !line.contains("@bigcap(") {
        return Ok(None);
    }
    // どの族でも成り立つ決まり（ド・モルガンなど）は、書き並べずに答える（`views/pairwise.rs`）
    if let Some(t) = crate::views::pairwise::law(line) {
        return Ok(Some(t));
    }
    // 添字の文字が ∀ で動く文は、添字を入れてから開く（`views/pairwise.rs`）
    if line.starts_with("@forall(") || line.starts_with("@exists(") {
        return Ok(None);
    }
    let made = opened(line, sheet, notes, false, 0)?;
    if made == line {
        return Ok(None);
    }
    let made = complements(&made);
    // 空の ⋂ の代わりに残った外の集合 X=[0,1] は、数の並びでなく区間
    let made = if notes.iter().any(|n| n.starts_with("添字の集合が空なので、⋂")) { super::empty_index::sets_named(made, sheet) } else { made };
    if !defines(line) && outside(line, |c| "=⊆⊂⊇⊃≠".contains(c)).len() == 1 {
        notes.push("書いてある族についての答え（ほかの族でも同じとは限りません）".into());
    }
    Ok(Some(made))
}

/// 括弧でくくった集合の補集合 `(…)^(c)` を、解析器の読む `∁(…)` に
fn complements(text: &str) -> String {
    let mut out = text.to_string();
    while let Some(k) = out.find(")^(c)") {
        // 合う開き括弧
        let Some(open) = out[..k].char_indices().rev().map(|p| p.0).find(|&j| out[j..].starts_with('(') && matching(&out[j..]) == Some(k - j)) else { break };
        // A_(i)^(c)・F(x)^(c) は、名前の補集合のまま
        let named = out[..open].ends_with(|c: char| c.is_alphanumeric() || matches!(c, '_' | '}'));
        let inner = out[open..=k].to_string();
        // 名前の側は、同じ所を何度も見ないように印を付けておく
        out.replace_range(open..k + ")^(c)".len(), &if named { format!("{inner}\u{0}") } else { format!("∁{inner}") });
    }
    out.replace('\u{0}', "^(c)")
}

/// 行 1 つの文を、今の式の一覧で開いたもの（添字を入れた後の文を、行と同じに読むため）
pub(crate) fn settled(line: &str, params: &crate::eval::Params) -> Result<String, String> {
    if !line.contains("@bigcup(") && !line.contains("@bigcap(") {
        return Ok(line.into());
    }
    let lines: Vec<String> = crate::expand::current_defs().views.lines().iter().map(|l| l.to_string()).collect();
    let sheet = Sheet::new(params, &lines, &[]);
    opened(line, &sheet, &mut Vec::new(), false, 0).map(|t| complements(&t))
}

fn opened(line: &str, sheet: &Sheet, notes: &mut Vec<String>, inner: bool, depth: usize) -> Result<String, String> {
    let mut text = line.to_string();
    let mut at = 0;
    while let Some(b) = first(&text, at) {
        if depth > 6 {
            break;
        }
        let range = over(&b, sheet);
        let nested = nests(b.body);
        let new = match range {
            Over::Listed(v) if v.is_empty() => {
                if b.union {
                    Some("∅".to_string())
                } else {
                    let all = universe(&text[..b.from], &text[b.to..], b.body).ok_or("添字の集合が空なので、⋂ は決まりません（全部の集合に入る、という条件が無くなる）。外の集合を X∩⋂… のように書いてください")?;
                    notes.push(format!("添字の集合が空なので、⋂ は外の集合 {} の全体", crate::views::set_of_sets::quoted(&all)));
                    Some(all)
                }
            }
            Over::Listed(v) if v.len() <= MOST && (inner || wanted(&text, &b, sheet)) => {
                let parts: Option<Vec<String>> = v.iter().map(|x| put(b.body, b.letter, x)).collect();
                match parts {
                    Some(parts) => {
                        let mut all = Vec::new();
                        for p in parts {
                            all.push(opened(&p, sheet, notes, true, depth + 1)?);
                            if all.iter().map(String::len).sum::<usize>() > 60_000 {
                                return Err("計算が大きすぎます（添字の数を減らしてください）".into());
                            }
                        }
                        Some(if let [one] = all.as_slice() { one.clone() } else { format!("({})", all.join(if b.union { "∪" } else { "∩" })) })
                    }
                    None => None,
                }
            }
            // 内側に終わりが無い 2 重の添字: 内側を区間に
            Over::Endless(_) if inner && !nested => eliminated(&b, sheet, notes)?,
            Over::Endless(_) | Over::Listed(_) if nested => {
                let body = opened(b.body, sheet, notes, true, depth + 1)?;
                if body.contains("@bigcup(") || body.contains("@bigcap(") {
                    None
                } else {
                    let head = &text[b.from..b.to - text[b.from..b.to].len() + text[b.from..b.to].find(b.body).unwrap_or(0)];
                    Some(format!("{} {body}", head.trim_end()))
                }
            }
            _ => None,
        };
        match new {
            Some(t) => {
                let from = b.from;
                let to = b.to;
                at = from + t.len();
                text.replace_range(from..to, &t);
            }
            None => at = b.to,
        }
    }
    Ok(text)
}

// ---------------------------------------------------------------------------
// 端が分数式の区間
// ---------------------------------------------------------------------------

/// 有理数の係数の多項式（文字ごとの次数 → 係数）
#[derive(Debug, Clone, PartialEq, Default)]
pub(crate) struct Many(BTreeMap<BTreeMap<String, u32>, Rat>);

impl Many {
    fn number(r: Rat) -> Many {
        Many([(BTreeMap::new(), r)].into_iter().filter(|p| !p.1.is_zero()).collect_tree())
    }

    fn whole(k: i64) -> Many {
        Many::number(Rat::from(Int::from(k)))
    }

    fn letter(v: &str) -> Many {
        Many([(BTreeMap::from([(v.to_string(), 1)]), Rat::ONE)].into_iter().collect_tree())
    }

    fn add(&self, o: &Many) -> Many {
        let mut out = self.0.clone();
        for (k, c) in &o.0 {
            let s = out.remove(k).unwrap_or(Rat::ZERO) + c.clone();
            if !s.is_zero() {
                out.insert(k.clone(), s);
            }
        }
        Many(out)
    }

    fn mul(&self, o: &Many) -> Many {
        let mut out = Many::default();
        for (a, x) in &self.0 {
            for (b, y) in &o.0 {
                let mut k = a.clone();
                b.iter().for_each(|(v, n)| *k.entry(v.clone()).or_default() += n);
                out = out.add(&Many([(k, x.clone() * y.clone())].into_iter().collect_tree()));
            }
        }
        out
    }

    fn minus(&self) -> Many {
        self.mul(&Many::whole(-1))
    }

    /// 文字 v に、多項式を入れる
    fn put(&self, v: &str, by: &Many) -> Many {
        let mut out = Many::default();
        for (k, c) in &self.0 {
            let mut rest = k.clone();
            let n = rest.remove(v).unwrap_or(0);
            let mut t = Many([(rest, c.clone())].into_iter().collect_tree());
            for _ in 0..n {
                t = t.mul(by);
            }
            out = out.add(&t);
        }
        out
    }

    fn letters(&self) -> Vec<String> {
        let mut v: Vec<String> = self.0.keys().flat_map(|k| k.keys().cloned()).collect();
        v.sort();
        v.dedup();
        v
    }

    /// 文字がどれも下の端 `low` から先の整数のとき、いつも 0 以上（`strict` なら正）と係数だけで言えるか
    fn positive(&self, low: &dyn Fn(&str) -> i64, strict: bool) -> bool {
        let mut p = self.clone();
        for v in self.letters() {
            p = p.put(&v, &Many::letter(&v).add(&Many::whole(low(&v))));
        }
        p.0.values().all(|c| *c > Rat::ZERO) && (!strict || p.0.contains_key(&BTreeMap::new()))
    }

    /// 文字 v の次数と、その係数の多項式
    fn top(&self, v: &str) -> (u32, Many) {
        let d = self.0.keys().map(|k| k.get(v).copied().unwrap_or(0)).max().unwrap_or(0);
        let c = self.0.iter().filter(|(k, _)| k.get(v).copied().unwrap_or(0) == d).map(|(k, c)| {
            let mut k = k.clone();
            k.remove(v);
            (k, c.clone())
        });
        (d, Many(c.collect_tree()))
    }

    fn text(&self) -> String {
        if self.0.is_empty() {
            return "0".into();
        }
        let one = |(k, c): (&BTreeMap<String, u32>, &Rat)| {
            let number = format!("(({})/({}))", c.numerator(), c.denominator());
            std::iter::once(number).chain(k.iter().map(|(v, n)| format!("{v}^({n})"))).collect::<Vec<_>>().join("*")
        };
        self.0.iter().map(one).collect::<Vec<_>>().join("+")
    }
}

/// 分数式（分母は、文字の範囲でいつも正と分かるもの）
#[derive(Debug, Clone)]
pub(crate) struct Ratio {
    top: Many,
    under: Many,
}

impl Ratio {
    pub(crate) fn of(e: &Expr) -> Option<Ratio> {
        let whole = |m: Many| Ratio { top: m, under: Many::whole(1) };
        Some(match e {
            Expr::Num(v) => whole(Many::number(crate::exact::num::rat_of_literal(*v)?)),
            Expr::Var(v) => whole(Many::letter(v)),
            // 番号の文字 i・e
            Expr::Const(Constant::I) => whole(Many::letter("i")),
            Expr::Neg(a) => {
                let a = Ratio::of(a)?;
                Ratio { top: a.top.minus(), under: a.under }
            }
            Expr::Bin(BinOp::Pow, a, k) => {
                let Expr::Num(k) = **k else { return None };
                if !(0.0..=8.0).contains(&k) || k.fract() != 0.0 {
                    return None;
                }
                let a = Ratio::of(a)?;
                (0..k as u32).fold(whole(Many::whole(1)), |p, _| Ratio { top: p.top.mul(&a.top), under: p.under.mul(&a.under) })
            }
            Expr::Bin(op, a, b) => {
                let (a, b) = (Ratio::of(a)?, Ratio::of(b)?);
                match op {
                    BinOp::Add => Ratio { top: a.top.mul(&b.under).add(&b.top.mul(&a.under)), under: a.under.mul(&b.under) },
                    BinOp::Sub => Ratio { top: a.top.mul(&b.under).add(&b.top.mul(&a.under).minus()), under: a.under.mul(&b.under) },
                    BinOp::Mul => Ratio { top: a.top.mul(&b.top), under: a.under.mul(&b.under) },
                    BinOp::Div => Ratio { top: a.top.mul(&b.under), under: a.under.mul(&b.top) },
                    _ => return None,
                }
            }
            _ => return None,
        })
    }

    pub(crate) fn sub(&self, o: &Ratio) -> Ratio {
        Ratio { top: self.top.mul(&o.under).add(&o.top.mul(&self.under).minus()), under: self.under.mul(&o.under) }
    }

    /// 文字 v を 1 つ先に
    pub(crate) fn next(&self, v: &str) -> Ratio {
        let by = Many::letter(v).add(&Many::whole(1));
        Ratio { top: self.top.put(v, &by), under: self.under.put(v, &by) }
    }

    /// いつも 0 以上（`strict` なら正）と示せるか
    pub(crate) fn positive(&self, low: &dyn Fn(&str) -> i64, strict: bool) -> bool {
        self.under.positive(low, true) && self.top.positive(low, strict)
    }

    pub(crate) fn is_zero(&self) -> bool {
        self.top.0.is_empty()
    }

    pub(crate) fn times(&self, o: &Ratio) -> Ratio {
        Ratio { top: self.top.mul(&o.top), under: self.under.mul(&o.under) }
    }

    /// 割り算（0 で割るなら None）
    pub(crate) fn over(&self, o: &Ratio) -> Option<Ratio> {
        (!o.is_zero()).then(|| Ratio { top: self.top.mul(&o.under), under: self.under.mul(&o.top) })
    }

    /// 分母がいつも正と示せるか
    pub(crate) fn divisor_positive(&self, low: &dyn Fn(&str) -> i64) -> bool {
        self.under.positive(low, true)
    }

    /// 分母の、文字 v の最高次の係数がいつも正と示せるか
    pub(crate) fn leading_positive(&self, v: &str, low: &dyn Fn(&str) -> i64) -> bool {
        self.under.top(v).1.positive(low, true)
    }

    /// 文字の無い分数式の値
    pub(crate) fn number(&self) -> Option<Rat> {
        let one = |m: &Many| match m.0.iter().collect::<Vec<_>>().as_slice() {
            [] => Some(Rat::ZERO),
            [(k, c)] if k.values().all(|n| *n == 0) => Some((*c).clone()),
            _ => None,
        };
        let (a, b) = (one(&self.top)?, one(&self.under)?);
        (!b.is_zero()).then(|| a / b)
    }

    /// 文字 v を文字 w に
    pub(crate) fn renamed(&self, v: &str, w: &str) -> Ratio {
        Ratio { top: self.top.put(v, &Many::letter(w)), under: self.under.put(v, &Many::letter(w)) }
    }

    pub(crate) fn put(&self, v: &str, k: i64) -> Ratio {
        Ratio { top: self.top.put(v, &Many::whole(k)), under: self.under.put(v, &Many::whole(k)) }
    }

    /// v → ∞ の極限（±∞ は None の文）
    pub(crate) fn limit(&self, v: &str) -> Option<Ratio> {
        let ((p, a), (q, b)) = (self.top.top(v), self.under.top(v));
        match p.cmp(&q) {
            std::cmp::Ordering::Less => Some(Ratio { top: Many::default(), under: Many::whole(1) }),
            std::cmp::Ordering::Equal => Some(Ratio { top: a, under: b }),
            std::cmp::Ordering::Greater => None,
        }
    }

    pub(crate) fn text(&self) -> String {
        format!("(({})/({}))", self.top.text(), self.under.text())
    }
}

/// 族の 1 つ・区間の文の、両端の式と、含まないか
pub(crate) fn interval(text: &str, lines: &[String]) -> Option<[(Expr, bool); 2]> {
    let mut t = bare(text).to_string();
    // A_(m,n)・F(n) は、定義の行の右辺に
    if let Some(open) = t.find('(').filter(|k| *k > 0 && matching(&t[*k..]) == Some(t.len() - k - 1)) {
        let args: Vec<String> = split(&t[open + 1..t.len() - 1], |c| c == ',').into_iter().map(|a| a.trim().to_string()).collect();
        let head = t[..open].trim().to_string();
        let (letters, right) = lines.iter().find_map(|l| {
            let (h, r) = l.split_once('=')?;
            let h = h.trim();
            let k = h.find('(')?;
            (h[..k].trim() == head && h.ends_with(')')).then(|| (split(&h[k + 1..h.len() - 1], |c| c == ',').into_iter().map(|a| a.trim().to_string()).collect::<Vec<_>>(), r.trim().to_string()))
        })?;
        if letters.len() != args.len() {
            return None;
        }
        // 同時に入れ替える（文字が入れ替わる A_{n,m} でも）
        let marks: Vec<String> = (0..letters.len()).map(|k| char::from_u32('α' as u32 + k as u32).map(String::from)).collect::<Option<_>>()?;
        let mut right = right;
        for (l, m) in letters.iter().zip(&marks) {
            right = put(&right, l, m)?;
        }
        for (m, a) in marks.iter().zip(&args) {
            right = right.replace(m.as_str(), &format!("({a})"));
        }
        t = bare(&right).to_string();
    }
    let (first, last) = (t.chars().next()?, t.chars().last()?);
    if !matches!(first, '[' | '(') || !matches!(last, ']' | ')') || matching(&t) != Some(t.len() - 1) {
        return None;
    }
    let [a, b] = split(&t[1..t.len() - 1], |c| c == ',')[..] else { return None };
    let read = |t: &str| crate::parser::parse_with(t, &[]).ok();
    Some([(read(a)?, first == '('), (read(b)?, last == ')')])
}

/// 終わりの無い内側の ⋃・⋂ を、端の極限で書いた区間に。示せなければ断る
fn eliminated(b: &Big, sheet: &Sheet, notes: &mut Vec<String>) -> Result<Option<String>, String> {
    let Over::Endless(low) = over(b, sheet) else { return Ok(None) };
    let own = b.letter;
    let refuse = || format!("内側の{}は、区間の端が {own} の単調な分数式と示せるときだけ計算できます", if b.union { "⋃" } else { "⋂" });
    let Some([(a, a_open), (z, z_open)]) = interval(b.body, &sheet.lines) else { return Err(refuse()) };
    let (Some(a), Some(z)) = (Ratio::of(&a), Ratio::of(&z)) else { return Err(refuse()) };
    // ほかの文字（外側の添字）は 1 から
    let from = |v: &str| if v == own { low } else { 1 };
    /// 動き: 増える・減る・動かない
    #[derive(PartialEq, Clone, Copy)]
    enum Way {
        Up,
        Down,
        Still,
    }
    let way = |r: &Ratio| {
        let d = r.next(own).sub(r);
        let e = r.sub(&r.next(own));
        if d.is_zero() {
            Some(Way::Still)
        } else if d.positive(&from, true) {
            Some(Way::Up)
        } else {
            e.positive(&from, true).then_some(Way::Down)
        }
    };
    let (Some(wa), Some(wz)) = (way(&a), way(&z)) else { return Err(refuse()) };
    let first = || format!("⦃x∣x∈({}{},{}{})⦄", if a_open { "(" } else { "[" }, a.put(own, low).text(), z.put(own, low).text(), if z_open { ")" } else { "]" });
    // 縮む族（A_n ⊇ A_{n+1}）・広がる族
    let shrinks = wa != Way::Down && wz != Way::Up;
    let grows = wa != Way::Up && wz != Way::Down;
    if b.union && shrinks || !b.union && grows {
        notes.push(format!("内側は {own} について{}ので、{own} = {low} の集合", if shrinks { "縮んでいく" } else { "広がっていく" }));
        return Ok(Some(first()));
    }
    if !(shrinks || grows) {
        return Err(refuse());
    }
    // 端は極限へ。広がる族の動く端は含まない。縮む族の動く端は、どの集合にも入るので含む
    let side = |r: &Ratio, w: Way, open: bool, low_end: bool| -> Result<(String, bool), String> {
        if w == Way::Still {
            return Ok((r.text(), open));
        }
        match r.limit(own) {
            Some(l) => Ok((l.text(), b.union)),
            None if b.union => Ok((if low_end { "-∞" } else { "∞" }.into(), true)),
            // 縮む族の端が無限大へ行けば、空集合
            None => Err(String::new()),
        }
    };
    let (Ok(l), Ok(r)) = (side(&a, wa, a_open, true), side(&z, wz, z_open, false)) else { return Ok(Some("∅".into())) };
    notes.push(format!("内側は {own} について{}ので、端は {own} → ∞ の極限", if b.union { "広がっていく" } else { "縮んでいく" }));
    Ok(Some(format!("⦃x∣x∈({}{},{}{})⦄", if l.1 { "(" } else { "[" }, l.0, r.0, if r.1 { ")" } else { "]" })))
}
