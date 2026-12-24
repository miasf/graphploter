//! 様相・上に閉じた集合・有限の位相・区間の名前の読み。行を読む前（代数の行を読むより前）に、**教科書の定義の文そのもの**へ書き直すので、
//! 定義を書いた行と同じ道を通り、同じ答え・同じ絵になる。
//!
//! | 書き方 | 書き直した文 |
//! |---|---|
//! | `◇_(R)P` | `⦃x∣(x∈W)∧(@exists(y∈W) (x,y)∈R∧y∈P)⦄` |
//! | `□_(R)P` | `⦃x∣(x∈W)∧(@forall(y∈W) (x,y)∈R⇒y∈P)⦄` |
//! | `{Up}(W,R)`・`{Up}(R)` | `⦃U∣(U∈{cal_P} (W))∧(@forall(x∈U) @forall(y∈W) (x,y)∈R⇒y∈U)⦄` |
//! | `@relint(T) (A)`（T が集合の集合） | `(@cupof ⦃V∣(V∈T)∧(V⊆A)⦄)` |
//! | `@relcl(T) (A)`（同じ） | `((@cupof T)∖(@cupof ⦃V∣(V∈T)∧(V∩(A)=∅)⦄))` |
//! | `U∪V`（`U=(-1,0)` の行がある） | `(-1,0)∪V` |
//!
//! - 点の全体 W: R の定義が `(x,y)∈A×A` なら A、`W=…` の行があれば W、どちらも無ければ R に書いてある点の全部
//! - 添字の無い `◇P`・`□P` は、関係の行が 1 つだけのとき（か、R の行があるとき）。`□u`（ダランベール演算子）は、u が集合の名前のときだけ様相
//! - `U=(-1,0)` は点とも読める。集合の演算・`∈` の右・`⊆`・`int` の中で使った行の中だけで、区間に替える（U の行そのものと、点に使う行は変えない）

use std::collections::BTreeMap;

use crate::eval::Params;
use crate::views::set_of_sets::{bare, braced, matching, split};
use crate::views::{split_args, unwritten};

const DIAMOND: char = '◇';
const BOX: char = '□';
/// ダランベール演算子（添字の無い `\Box`）
const WAVE: &str = "@dalembert";
/// 上に閉じた集合の全部
const UP: &str = "{Up}";

/// 式の一覧の、集合・関係の行
pub(super) struct Rows<'a> {
    params: &'a Params,
    /// 引数の無い定義の右辺
    values: BTreeMap<String, String>,
    /// `x≼y⇔…`・`a H b⇔…` で決めた関係
    relations: Vec<String>,
}

/// 名前の左辺か（`A`・`A_1`・`{cal_F}`）
pub(super) fn plain_name(t: &str) -> Option<String> {
    let t = t.trim();
    let ok = !t.is_empty() && t.starts_with(|c: char| c.is_alphabetic() || c == '{') && t.chars().all(|c| c.is_alphanumeric() || "_{}".contains(c));
    ok.then(|| crate::expand::set_def_name(t))
}

impl<'a> Rows<'a> {
    pub fn read<'l>(lines: impl Iterator<Item = &'l str>, params: &'a Params) -> Rows<'a> {
        let mut out = Rows { params, values: BTreeMap::new(), relations: Vec::new() };
        for l in lines {
            if let Some((left, _)) = l.split_once('⇔') {
                let words: Vec<&str> = left.split_whitespace().collect();
                if let [_, r, _] = words[..] {
                    out.relations.extend(plain_name(r));
                } else {
                    out.relations.extend(['≼', '≽', '∼', '≺', '≻'].iter().filter(|c| left.contains(**c)).map(char::to_string));
                }
                continue;
            }
            let Some((left, right)) = l.split_once('=') else { continue };
            let Some(name) = plain_name(left).filter(|n| !params.contains_key(n)) else { continue };
            out.values.entry(name).or_insert(right.trim().to_string());
        }
        out
    }

    pub fn value(&self, name: &str) -> Option<&str> {
        self.values.get(&unwritten(name.trim())).map(String::as_str)
    }

    pub fn names(&self) -> impl Iterator<Item = (&String, &String)> {
        self.values.iter()
    }

    /// 書き並べた関係の組
    fn pairs(&self, name: &str) -> Option<Vec<(String, String)>> {
        let inner = braced(bare(self.value(name)?)).filter(|t| split(t, |c| c == '∣').len() == 1)?;
        split_args(inner)?
            .iter()
            .map(|p| match &split_args(p.text.trim().strip_prefix('(')?.strip_suffix(')')?)?[..] {
                [x, y] => Some((x.text.trim().to_string(), y.text.trim().to_string())),
                _ => None,
            })
            .collect()
    }

    /// 2 つの点の組の集合（関係）と読める名前か
    fn is_relation(&self, name: &str) -> bool {
        self.relations.iter().any(|r| *r == unwritten(name)) || self.pairs(name).is_some_and(|p| !p.is_empty()) || self.product(name).is_some()
    }

    /// `R=⦃(x,y)∣((x,y)∈A×A)∧…⦄` の A
    fn product(&self, name: &str) -> Option<String> {
        let value = self.value(name)?;
        let inner = braced(bare(value))?;
        let (head, cond) = inner.split_once('∣')?;
        if split_args(bare(head).strip_prefix('(')?.strip_suffix(')')?)?.len() != 2 {
            return None;
        }
        // 条件の中の `…∈A×A`・`…∈A^(2)`
        let (_, after) = cond.split_once('∈')?;
        let end = after.char_indices().find(|(k, c)| "∧∨⇒,∣".contains(*c) || *c == ')' && after[..*k].matches('(').count() == after[..*k].matches(')').count()).map_or(after.len(), |e| e.0);
        let set = after[..end].trim();
        if let Some((a, b)) = set.split_once('×') {
            return (a.trim() == b.trim() && plain_name(a).is_some()).then(|| a.trim().to_string());
        }
        set.strip_suffix("^(2)").or(set.strip_suffix("^2")).filter(|a| plain_name(a).is_some()).map(str::to_string)
    }

    /// 区間の端になる式か: 数・∞・スライダー・数の行の名前だけ（代数の行 `K=(D,≼)`・グラフ `G=(V,E)` を、区間と間違えない）
    fn numeric(&self, t: &str, depth: usize) -> bool {
        use crate::parser::Tok;
        if matches!(t.trim(), "∞" | "-∞" | "+∞") {
            return true;
        }
        let Ok(toks) = crate::parser::tokenize(t) else { return false };
        depth < 8
            && toks.len() > 1
            && toks.iter().all(|t| match &t.tok {
                Tok::Var(v) => self.params.contains_key(v) || self.values.get(v).is_some_and(|r| self.numeric(r, depth + 1)),
                Tok::Num(_) | Tok::Const(_) | Tok::Func(_) | Tok::Plus | Tok::Minus | Tok::Star | Tok::Slash | Tok::Caret | Tok::LParen | Tok::RParen | Tok::Eof => true,
                _ => false,
            })
    }

    /// 集合と読める右辺の名前か（数・点・関数でない）
    pub fn is_set(&self, name: &str) -> bool {
        self.value(name).is_some_and(|v| {
            let v = bare(v);
            v == "∅" || v.starts_with(['⦃', DIAMOND, BOX, 'ℝ', 'ℤ', 'ℕ', 'ℚ']) || split(v, |c| "∪∩∖△".contains(c)).len() > 1
        })
    }

    /// 集合の集合と読める名前か（有限の位相 T）
    pub fn is_family(&self, name: &str) -> bool {
        self.value(name).is_some_and(|v| {
            let v = bare(v);
            v.starts_with(UP)
                || braced(v).is_some_and(|inner| match inner.split_once('∣') {
                    Some((head, cond)) => head.contains('⊆') || cond.contains("{cal_P}"),
                    None => split_args(inner).is_some_and(|a| a.iter().any(|a| a.text.trim() == "∅" || a.text.trim().starts_with('⦃'))),
                })
        })
    }

    /// 点の全体の文
    fn world(&self, r: &str) -> String {
        if let Some(a) = self.product(r) {
            return a;
        }
        match self.pairs(r) {
            Some(p) if self.value("W").is_none() => {
                let mut points: Vec<String> = Vec::new();
                for x in p.into_iter().flat_map(|(a, b)| [a, b]) {
                    if !points.contains(&x) {
                        points.push(x);
                    }
                }
                points.sort_by(|a, b| match (a.parse::<f64>(), b.parse::<f64>()) {
                    (Ok(a), Ok(b)) => a.total_cmp(&b),
                    _ => std::cmp::Ordering::Equal,
                });
                format!("⦃{}⦄", points.join(","))
            }
            _ => "W".into(),
        }
    }

    /// $x\,R\,y$ の文
    fn related(&self, r: &str, x: &str, y: &str) -> String {
        let sign = r.trim();
        if !sign.starts_with(|c: char| c.is_alphabetic() || c == '{') {
            format!("{x}{sign}{y}")
        } else if self.relations.iter().any(|n| *n == unwritten(sign)) {
            format!("{x} {sign} {y}")
        } else {
            format!("({x},{y})∈{sign}")
        }
    }

    /// 添字の無い ◇・□ の関係
    fn only_relation(&self) -> Option<String> {
        if self.is_relation("R") {
            return Some("R".into());
        }
        let mut all = self.values.keys().filter(|n| self.is_relation(n)).map(|n| crate::views::written(n)).chain(self.relations.iter().cloned());
        let first = all.next()?;
        all.next().is_none().then_some(first)
    }

    /// 行 `line` に出てこない、決まっていない文字を `n` 個
    fn free(&self, line: &str, from: &str, n: usize) -> Vec<String> {
        let used: Vec<String> = crate::parser::tokenize(&line.replace([DIAMOND, BOX], " "))
            .map(|t| t.into_iter().filter_map(|t| if let crate::parser::Tok::Var(v) = t.tok { Some(v) } else { None }).collect())
            .unwrap_or_default();
        let taken = |c: &String| used.contains(c) || self.values.contains_key(c) || self.relations.contains(c) || self.params.contains_key(c);
        from.chars().map(String::from).filter(|c| !taken(c)).chain((0..).map(|k| format!("q{k}"))).take(n).collect()
    }
}

/// `text` の頭の、ひとまとまりの式（名前・括弧・後ろの `^(…)`・`_(…)`）の長さ（バイト）
fn operand(text: &str) -> Option<usize> {
    let start = text.len() - text.trim_start().len();
    let t = &text[start..];
    let first = t.chars().next()?;
    let mut end = if "(⦃[{".contains(first) {
        matching(t)? + t[matching(t)?..].chars().next()?.len_utf8()
    } else if first.is_alphabetic() || first == '∅' {
        t.char_indices().find(|(k, c)| *k > 0 && !c.is_alphanumeric()).map_or(t.len(), |e| e.0)
    } else {
        return None;
    };
    loop {
        let rest = &t[end..];
        let skip = match rest.chars().next() {
            Some('^' | '_') => 1,
            Some('(') if first.is_alphabetic() || first == '{' => 0,
            _ => break,
        };
        let inner = &rest[skip..];
        end += skip
            + if inner.starts_with(['(', '{']) {
                matching(inner)? + 1
            } else {
                inner.char_indices().find(|(_, c)| !c.is_alphanumeric()).map_or(inner.len(), |e| e.0)
            };
        if rest.len() == t[end..].len() {
            break;
        }
    }
    Some(start + end)
}

/// 添字 `_(R)`・`_1` と、その後ろ
fn subscript(text: &str) -> (Option<&str>, &str) {
    let Some(t) = text.strip_prefix('_') else { return (None, text) };
    if t.starts_with('(') {
        if let Some(end) = matching(t) {
            return (Some(t[1..end].trim()), &t[end + 1..]);
        }
    }
    let end = t.char_indices().find(|(_, c)| !c.is_alphanumeric()).map_or(t.len(), |e| e.0);
    (Some(&t[..end]), &t[end..])
}

/// ◇・□ を定義の集合に。無ければ None
pub(super) fn modal(line: &str, rows: &Rows) -> Option<String> {
    let mut text = line.to_string();
    // 添字の無い \Box は、集合に掛かるときだけ様相
    let mut from = 0;
    while let Some(k) = text[from..].find(WAVE).map(|k| k + from) {
        let rest = &text[k + WAVE.len()..];
        let of = rest.trim_start();
        let set = of.starts_with(['⦃', DIAMOND, BOX]) || of.starts_with(WAVE) || operand(of).is_some_and(|n| rows.is_set(bare(&of[..n])) || split(bare(&of[..n]), |c| "∪∩∖△".contains(c)).len() > 1);
        if set && rows.only_relation().is_some() {
            text = format!("{}{BOX}{of}", text[..k].trim_end());
        } else {
            from = k + WAVE.len();
        }
    }
    if !text.contains([DIAMOND, BOX]) {
        return None;
    }
    // 内側（右）から
    while let Some(k) = text.rfind([DIAMOND, BOX]) {
        let all = text[k..].starts_with(BOX);
        let (index, rest) = subscript(&text[k + DIAMOND.len_utf8()..]);
        let r = match index {
            Some(r) => r.to_string(),
            None => rows.only_relation().unwrap_or("R".into()),
        };
        let n = operand(rest)?;
        let p = bare(rest[..n].trim()).to_string();
        let p = if split(&p, |c| "∪∩∖△".contains(c)).len() > 1 { format!("({p})") } else { p };
        let w = rows.world(&r);
        let free = rows.free(&text, "xyzuvpqstabcdmn", 2);
        let (x, y) = (&free[0], &free[1]);
        let related = rows.related(&r, x, y);
        let made = if all { format!("⦃{x}∣({x}∈{w})∧(@forall({y}∈{w}) {related}⇒{y}∈{p})⦄") } else { format!("⦃{x}∣({x}∈{w})∧(@exists({y}∈{w}) {related}∧{y}∈{p})⦄") };
        // 個数 #□P は、括弧の付いた集合だけを数えられる
        let made = if text[..k].trim_end().ends_with("{count}") { format!("({made})") } else { made };
        text = format!("{}{made}{}", &text[..k], &rest[n..]);
    }
    Some(equal_letter(&text))
}

/// `∀P∈𝒫(W) (□P=P)`: 部分集合を動く文字だけの辺は、`P∪∅` にする（集合の等式の読み手は、文字だけの辺を集合と読めない）
fn equal_letter(text: &str) -> String {
    let mut out = text.to_string();
    for q in ["@forall(", "@exists("] {
        for (k, _) in text.match_indices(q) {
            let Some((v, range)) = text[k + q.len()..].split_once('∈') else { continue };
            if range.trim_start().starts_with("{cal_P}") && plain_name(v).is_some() {
                for (from, to) in [(format!("⦄={v}"), format!("⦄={v}∪∅")), (format!("{v}=⦃"), format!("{v}∪∅=⦃"))] {
                    out = out.replace(&from, &to);
                }
            }
        }
    }
    out
}

/// `{Up}(W,R)`・`{Up}(R)` を定義の集合に
pub(super) fn upward(line: &str, rows: &Rows) -> Option<String> {
    let k = line.find(UP)?;
    let rest = line[k + UP.len()..].trim_start();
    let end = matching(rest).filter(|_| rest.starts_with('('))?;
    let args = split_args(&rest[1..end])?;
    let (w, r) = match &args[..] {
        [w, r] => (w.text.trim().to_string(), r.text.trim().to_string()),
        [r] => (rows.world(r.text.trim()), r.text.trim().to_string()),
        _ => return None,
    };
    let free = rows.free(line, "xyzuvpqstabcdmn", 2);
    let set = rows.free(line, "UVSABCDEGH", 1);
    let (u, x, y) = (&set[0], &free[0], &free[1]);
    let made = format!("⦃{u}∣({u}∈{{cal_P}} ({w}))∧(@forall({x}∈{u}) @forall({y}∈{w}) {}⇒{y}∈{u})⦄", rows.related(&r, x, y));
    let out = format!("{}{made}{}", &line[..k], &rest[end + 1..]);
    Some(upward(&out, rows).unwrap_or(out))
}

/// 有限の位相 T の内部・閉包・境界・外部 `@relint(T) (A)` を、開集合の和の式に
pub(super) fn finite_topology(line: &str, rows: &Rows) -> Option<String> {
    let (k, op) = ["@relint(", "@relcl(", "@relbd(", "@relext("].iter().filter_map(|o| Some((line.rfind(o)?, *o))).max()?;
    let after = &line[k + op.len() - 1..];
    let close = matching(after)?;
    let t = after[1..close].trim();
    if !rows.is_family(t) {
        return None;
    }
    let rest = &after[close + 1..];
    let n = operand(rest)?;
    let a = bare(rest[..n].trim());
    let v = &rows.free(line, "VUSGHBCDE", 1)[0];
    let inside = format!("(@cupof ⦃{v}∣({v}∈{t})∧({v}⊆{a})⦄)");
    let outside = format!("(@cupof ⦃{v}∣({v}∈{t})∧({v}∩({a})=∅)⦄)");
    let closure = format!("((@cupof {t})∖{outside})");
    let made = match op {
        "@relint(" => inside,
        "@relcl(" => closure,
        "@relbd(" => format!("({closure}∖{inside})"),
        _ => outside,
    };
    let (head, tail) = (line[..k].trim_end(), &rest[n..]);
    // 行の全体・定義の右辺なら、いちばん外の括弧は要らない
    let whole = tail.trim().is_empty() && (head.is_empty() || head.ends_with('=') && plain_name(&head[..head.len() - 1]).is_some());
    let out = format!("{head}{}{tail}", if whole { made[1..made.len() - 1].to_string() } else { made });
    Some(finite_topology(&out, rows).unwrap_or(out))
}

/// 点とも区間とも読める行 `U=(-1,0)` の名前と右辺
pub(super) fn intervals(rows: &Rows) -> Vec<(String, String)> {
    rows.names()
        .filter(|(_, v)| v.starts_with('(') && matching(v) == Some(v.len() - 1) && v.ends_with(')'))
        .filter(|(_, v)| split_args(&v[1..v.len() - 1]).is_some_and(|a| a.len() == 2 && a.iter().all(|a| rows.numeric(&a.text, 0))))
        .map(|(n, v)| (n.clone(), v.clone()))
        .collect()
}

/// 集合を取る命令
const TAKES_SET: [&str; 4] = ["@interior", "@cl", "@ext", "conj"];

/// `line` の中の、名前 `n` の位置（バイトの範囲）
fn places(line: &str, n: &str) -> Vec<(usize, usize)> {
    let written = crate::views::written(n);
    let word = |c: Option<char>| c.is_some_and(|c| c.is_alphanumeric() || "_@".contains(c));
    line.match_indices(&written)
        .map(|(k, t)| (k, k + t.len()))
        .filter(|(a, b)| !word(line[..*a].chars().next_back()) && !word(line[*b..].chars().next()) && !line[*b..].trim_start().starts_with('('))
        .collect()
}

/// 集合と決まる所で使っているか。`conj(U)` を包むなら、その範囲も返す
fn as_set(line: &str, at: (usize, usize)) -> bool {
    let (mut a, mut b) = at;
    let mut barred = false;
    loop {
        let (before, after) = (line[..a].trim_end(), line[b..].trim_start());
        let (last, next) = (before.chars().next_back(), after.chars().next());
        if last.is_some_and(|c| "∪∩∖△⊆⊂⊊⊇⊃⊋⊄⊈∈∉".contains(c)) || next.is_some_and(|c| "∪∩∖△⊆⊂⊊⊇⊃⊋⊄⊈".contains(c)) {
            return true;
        }
        if last == Some('(') && next == Some(')') {
            let head = before[..before.len() - 1].trim_end();
            match TAKES_SET.iter().find(|t| head.ends_with(**t)) {
                Some(&"conj") if !barred => barred = true,
                Some(_) => return true,
                None if head.ends_with(|c: char| c.is_alphanumeric() || c == '}') => return false,
                None => {}
            }
            a = if barred && head.ends_with("conj") { head.len() - "conj".len() } else { before.len() - 1 };
            b = line.len() - after.len() + 1;
            continue;
        }
        return false;
    }
}

/// 等式の辺が、名前でなくても集合と分かるか（位相の演算・開集合の代数の演算・集合の演算で書いた式）
fn set_side(t: &str, rows: &Rows) -> bool {
    let t = t.trim();
    ["@interior", "@cl(", "@cl ", "@ext", "(@cupof", "((@cupof"].iter().any(|h| t.starts_with(h))
        || ["∧_(", "∨_(", "¬_(", "⇒_("].iter().any(|o| t.split(o).skip(1).any(|r| r.split(')').next().is_some_and(|k| open_algebra(k, rows))))
        || split(t, |c| "∪∩∖△".contains(c)).len() > 1
}

/// `¬_(K)U=V` の V（相手の辺が集合の式の、名前だけの辺）か
fn beside_set(line: &str, n: &str, rows: &Rows) -> bool {
    let Some((l, r)) = line.split_once(['=', '≠']) else { return false };
    let own = |t: &str| plain_name(t).as_deref() == Some(n);
    own(r) && set_side(l, rows) || own(l) && set_side(r, rows) && l.trim().len() < line.len() && rows.value(n) != Some(r.trim())
}

/// 台が開集合の代数の名前か（`¬_(K)U` の U は集合）
fn open_algebra(k: &str, rows: &Rows) -> bool {
    rows.value(k).is_some_and(|v| {
        let v = v.trim_start_matches('(').trim_start();
        v.starts_with("{cal_O}") || v.starts_with("{scr_O}") || v.starts_with('⦃') && v.split('∣').next().is_some_and(|h| h.contains("⊆ℝ")) || v.starts_with('⦃') && v.contains("{cal_P} (ℝ)")
    })
}

/// 代数の演算 `∧_(K)`・`¬_(K)`（K は開集合の代数）の相手か
fn by_operation(line: &str, at: (usize, usize), rows: &Rows) -> bool {
    let (before, after) = (line[..at.0].trim_end().trim_end_matches('(').trim_end(), line[at.1..].trim_start().trim_start_matches(')').trim_start());
    let left = before.strip_suffix(')').and_then(|b| b.rsplit_once("_(")).is_some_and(|(o, k)| o.ends_with(['∧', '∨', '¬', '⇒', '=']) && open_algebra(k, rows));
    left || after.starts_with(['∧', '∨', '⇒', '<']) && after.split_once("_(").and_then(|(o, r)| (o.chars().count() <= 2).then(|| r.split(')').next())?).is_some_and(|k| open_algebra(k, rows))
}

/// 名前 `n` を、行の中で動く文字に使っているか（`U↦…`・`⦃U∣…`・`⦃U⊆W∣…`・`@forall(U∈…)`。その U は、区間の行の U ではない）
fn binds(line: &str, n: &str) -> bool {
    let w = crate::views::written(n);
    places(line, n).iter().any(|(a, b)| {
        let (before, after) = (line[..*a].trim_end(), line[*b..].trim_start());
        after.starts_with('↦') || before.ends_with('⦃') && after.starts_with(['∣', '⊆', '⊂']) || ["@forall(", "@exists(", "@unique(", "@bigcup(", "@bigcap("].iter().any(|q| before.ends_with(q))
    }) || line.contains(&format!("({w},")) && line.contains('↦')
}

/// 1 つだけの波括弧 `@fracpart(2)`（画面では小数部分と同じ字）を、集合の等式の辺・∪ などの相手なら `⦃2⦄` に
pub(super) fn single_sets(line: &str) -> String {
    let mut out = line.to_string();
    let mut from = 0;
    while let Some(k) = out[from..].find("@fracpart").map(|k| k + from) {
        let rest = &out[k + "@fracpart".len()..];
        let Some(end) = matching(rest.trim_start()).filter(|_| rest.trim_start().starts_with('(')) else { break };
        let lead = rest.len() - rest.trim_start().len();
        let last = out[..k].trim_end().chars().next_back();
        let next = rest[lead + end + 1..].trim_start().chars().next();
        let set = |c: Option<char>| c.is_some_and(|c| "∪∩∖△⊆⊂⊊⊇⊃⊋=≠".contains(c));
        if set(last) || set(next) {
            let inner = rest[lead + 1..lead + end].to_string();
            out = format!("{}⦃{inner}⦄{}", &out[..k], &rest[lead + end + 1..]);
        }
        from = k + 1;
        while !out.is_char_boundary(from) {
            from += 1;
        }
    }
    out
}

/// 区間の名前を、集合と決まる所のある行で区間に替える。替えた名前も返す
pub(super) fn opened(line: &str, intervals: &[(String, String)], rows: &Rows) -> Option<(String, Vec<String>)> {
    let own = line.split_once('=').and_then(|(l, _)| plain_name(l));
    let mut out = line.to_string();
    let mut used = Vec::new();
    let hits: Vec<&(String, String)> = intervals.iter().filter(|(n, _)| own.as_ref() != Some(n) && !binds(line, n)).filter(|(n, _)| places(line, n).iter().any(|p| as_set(line, *p) || by_operation(line, *p, rows)) || beside_set(line, n, rows)).collect();
    for (n, v) in hits {
        for (a, b) in places(&out, n).into_iter().rev() {
            // U ∈ A の U は点
            if !out[b..].trim_start().starts_with(['∈', '∉']) {
                out.replace_range(a..b, v);
            }
        }
        // \overline U は閉包
        out = out.replace(&format!("conj({v})"), &format!("@cl({v})"));
        used.push(n.clone());
    }
    (!used.is_empty()).then_some((out, used))
}

/// 行 `(-1,1)=U`・`@interior (conj(U))=(-1,0)`: 相手の辺が集合なら、区間の辺も集合と読む（点の組にしない）
pub(super) fn equal_interval(line: &str, rows: &Rows) -> Option<String> {
    let (left, right) = line.split_once(['=', '≠'])?;
    let sign = &line[left.len()..line.len() - right.len()];
    let interval = |t: &str| {
        let t = t.trim();
        t.starts_with('(') && matching(t) == Some(t.len() - 1) && split_args(&t[1..t.len() - 1]).is_some_and(|a| a.len() == 2)
    };
    let set = |t: &str| set_side(t, rows) && split(t, |c| "∪∩∖△".contains(c)).len() == 1;
    if interval(left) && (set(right) || plain_name(right).is_some() && rows.is_set(right)) {
        return Some(format!("{}∪∅{sign}{right}", left.trim()));
    }
    (interval(right) && set(left)).then(|| format!("{left}{sign}{}∪∅", right.trim()))
}
