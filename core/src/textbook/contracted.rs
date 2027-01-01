//! 表の番号を足し合わせる式（縮約）の、教科書での省き方: 範囲を書かない $\max_kP_kQ_{kj}$・$\min_k(c_k+d_{kj})$・
//! $\bigvee_k(R_{ik}\land S_{kj})$ と、番号 $j$ が残ったままの行。
//!
//! | 書き方（$P$ は組、$Q$ などは行列の行） | 直した文 |
//! |---|---|
//! | `@choicemax(k) P_(k)Q_(k1)`・`@choicemin(k) …` | `@indexmax(k,1,2) P_(k)Q_(k1)`（番号の範囲は、表の大きさから。値は `views/opened/values.rs`） |
//! | `{argmax}_(k) P_(k)Q_(k1)` | `{argmax}_(k∈⦃1,2⦄) …` |
//! | `@bigcup(k; ⊤) (R_(ik)∧S_(kj))`（0 と 1 の表） | `min(1,1,@sum(k,1,2) (min(R_(ik),S_(kj))))`（1 が真、0 が偽。∀ は `@prod`）。項が 1 つも無ければ 0（偽） |
//! | `@sumset(k; ⊤) P_(k)Q_(kj)`（$j$ が残った行） | `(…,…)`（$j=1,2$ の順の組。番号が 2 つ残れば、行列） |
//! | `R_(j)=@sumset(k; ⊤) P_(k)Q_(kj)` | `R=(…,…)`（座標の名前 $y_j=\dots$ なら、範囲を足して `y_(j)=…,1<=j<=2`） |
//! | `@falling(AB,ij)=@sumset(k; ⊤) A_(ik)B_(kj)`・`@forall(i∈⦃1,2⦄) …` | 番号の組すべてで成り立つか（$=$ は行列どうしの等式、$\le$ などは「かつ」） |
//! | `@choicemax(k∈∅) k`・`max ∅` | 誤り（空集合に最大は無い。$\sum$ の 0 や $\prod$ の 1 に当たる値は無い） |
//!
//! - `min(1,1,…)` の 1 の重なりは、「または・かつ」を数で計算した印（[`TRUTH`]。`views/opened.rs` が読む）
//! - 番号の範囲が、使っている表の間で合わなければ、どの表が何個かを言って断る
//! - テストは `core/tests/view_opened.rs`

use super::entries::{self, Tables};
use super::{Read, Sheet};
use crate::generic::Scan;
use crate::parser::{Rel, Tok};

/// 「または・かつ」を数で計算した印
pub(crate) const TRUTH: &str = "min(1,1,";
/// 書き並べる項の数の上限の目安（これより多い番号の組は、元の文のまま）
const SPREAD: usize = 2500;

/// 空集合の最大・最小の誤り
pub(crate) fn nothing(most: bool) -> String {
    let (name, other) = if most { ("最大", "max") } else { ("最小", "min") };
    format!("空集合に{name}はありません（{other} の値なし。項が 1 つも無いとき、値があるのは Σ の 0・Π の 1・∀ の真・∃ の偽）")
}

/// 範囲を省いた頭 1 つ
#[derive(Debug, Clone, Copy, PartialEq)]
enum Head {
    /// 最大（真）・最小
    Best(bool),
    /// 最大（最小）にする番号の集合
    Where,
    /// または（真）・かつ
    Truth(bool),
    /// 範囲の無い条件 k≠1 だけの Σ・Π
    Total,
}

/// 頭: 種類・字句の始まり・文字・文字の後の条件（字句の範囲）・頭の閉じ括弧
struct Found {
    head: Head,
    at: usize,
    letter: String,
    /// 省いた範囲を埋めるか（書いてある範囲のままか）
    open: bool,
    inside: (usize, usize),
    end: usize,
}

fn found(s: &Scan, k: usize) -> Option<Found> {
    let (head, open) = match s.tok(k)? {
        Tok::Op(o) => match o.as_str() {
            "choicemax" | "choicesup" | "max" | "sup" => (Head::Best(true), k + 1),
            "choicemin" | "choiceinf" | "min" | "inf" => (Head::Best(false), k + 1),
            "bigcup" | "bigvee" | "exists" => (Head::Truth(true), k + 1),
            "bigcap" | "bigwedge" | "forall" => (Head::Truth(false), k + 1),
            "sumset" | "prodset" => (Head::Total, k + 1),
            _ => return None,
        },
        Tok::Var(v) if matches!(v.as_str(), "argmax" | "argmin") && s.tok(k + 1) == Some(&Tok::Sub) => (Head::Where, k + 2),
        _ => return None,
    };
    if s.tok(open) != Some(&Tok::LParen) {
        return None;
    }
    let end = s.close(open)?;
    let letter = entries::letter(s.tok(open + 1)).filter(|v| v.chars().count() == 1)?;
    let from = open + 2;
    let text: String = s.chars(s.start(from), s.start(end)).split_whitespace().collect();
    let free = match text.trim_start_matches(';') {
        "" | "⊤" | "∈ℤ" | "∈ℝ" => true,
        // k≠1 だけの条件: 上の端も下の端も無い
        t => head == Head::Total && !t.contains(['<', '>', '=', '≤', '≥', '∣', '∅']) && t.replace(&format!("{letter}∈ℤ"), "").contains('≠') && !t.replace(&format!("{letter}∈ℤ"), "").contains('∈'),
    };
    Some(Found { head, at: k, letter, open: free, inside: (from, end), end })
}

/// 頭の届く所の終わりの字句: 続く項 1 つ（括弧の外の ＋・−・関係・区切り・∨ の前まで）か、囲む括弧の終わり
fn reach(s: &Scan, from: usize) -> usize {
    let mut k = from;
    while let Some(t) = s.tok(k) {
        match t {
            Tok::LParen | Tok::LBracket | Tok::LMat | Tok::Sym('⦃') => match s.close(k) {
                Some(e) => k = e,
                None => return k,
            },
            Tok::RParen | Tok::RBracket | Tok::RMat | Tok::Rel(_) | Tok::Comma | Tok::Semi | Tok::Sym('⦄' | '∨' | '⇒' | '⇔' | '≠' | '∈' | '∣') => return k,
            Tok::Plus | Tok::Minus if k > from => return k,
            _ => {}
        }
        k += 1;
    }
    k
}

/// 行列の名前・転置 $A^{\top}$・べき・積・和だけの式の大きさ
fn whole_size(s: &Scan, a: usize, b: usize, t: &Tables) -> Option<(usize, usize)> {
    let (mut sum, mut product): (Option<(usize, usize)>, Option<(usize, usize)>) = (None, None);
    let mut k = a;
    while k < b {
        if matches!(s.tok(k), Some(Tok::Plus | Tok::Minus)) {
            let one = product.take()?;
            if sum.is_some_and(|x| x != one) {
                return None;
            }
            sum = Some(one);
            k += 1;
            continue;
        }
        let (mut size, mut next) = if s.tok(k) == Some(&Tok::LParen) {
            let e = s.close(k).filter(|e| *e < b)?;
            (whole_size(s, k + 1, e, t)?, e + 1)
        } else {
            (t.size_of(&entries::letter(s.tok(k))?)?, k + 1)
        };
        if s.tok(next) == Some(&Tok::Caret) && s.tok(next + 1) == Some(&Tok::LParen) {
            let e = s.close(next + 1).filter(|e| *e < b)?;
            if e == next + 3 && matches!(s.tok(next + 2), Some(Tok::Var(v)) if v == "T") {
                size = (size.1, size.0);
            } else if size.0 != size.1 {
                return None;
            }
            next = e + 1;
        }
        product = Some(match product {
            Some((r, c)) if c == size.0 => (r, size.1),
            Some(_) => return None,
            None => size,
        });
        k = next;
    }
    product.filter(|p| sum.is_none_or(|x| x == *p))
}

/// 字句 `k` が、表の成分 `A_(…)` か、行列の式の成分 `@falling(AB,…)` なら、番号の並びと、番号の書いてある所の字句の範囲
fn entry(s: &Scan, k: usize, t: &Tables) -> Option<(Vec<String>, Vec<usize>, (usize, usize), String)> {
    if matches!(s.tok(k), Some(Tok::Op(o)) if o == "falling") && s.tok(k + 1) == Some(&Tok::LParen) {
        let end = s.close(k + 1)?;
        let comma = (k + 2..end).find(|&j| s.tok(j) == Some(&Tok::Comma) && s.around(j).last() == Some(&(k + 1)))?;
        let list = entries::plain_indices(s, comma + 1, end)?;
        let (rows, cols) = whole_size(s, k + 2, comma, t)?;
        let sizes = vec![rows, cols];
        return (list.len() == 2).then(|| (list, sizes, (comma + 1, end), s.chars(s.start(k + 2), s.start(comma))));
    }
    if s.tok(k + 1) != Some(&Tok::Sub) || s.tok(k + 2) != Some(&Tok::LParen) {
        return None;
    }
    let name = entries::letter(s.tok(k))?;
    let end = s.close(k + 2)?;
    let list = entries::plain_indices(s, k + 3, end)?;
    let sizes = t.shape(&name, list.len())?;
    Some((list, sizes, (k + 3, end), crate::expand::pretty_name(&name)))
}

/// 文字 `v` を番号に使う表と、その番号の個数（字句 `a` から `b` の前まで）
fn sizes(s: &Scan, v: &str, a: usize, b: usize, t: &Tables) -> Vec<(String, usize)> {
    let mut out: Vec<(String, usize)> = Vec::new();
    for k in a..b {
        // 列 A_{:,k}・行 A_{k,:}
        if matches!(s.tok(k), Some(Tok::Op(o)) if o == "submat") && s.tok(k + 1) == Some(&Tok::LParen) {
            let Some(end) = s.close(k + 1) else { continue };
            let (name, args) = (entries::letter(s.tok(k + 2)), s.arguments(k + 1, end));
            if let (Some(name), [_, i, j]) = (name, args.as_slice()) {
                if let Some((r, c)) = t.size_of(&name) {
                    let n = if j.trim() == v && i.trim() == "0" { c } else if i.trim() == v && j.trim() == "0" { r } else { continue };
                    out.push((crate::expand::pretty_name(&name), n));
                }
            }
            continue;
        }
        let Some((list, sizes, _, name)) = entry(s, k, t) else { continue };
        for (at, _) in list.iter().enumerate().filter(|(_, i)| *i == v) {
            let one = (name.clone(), sizes[at]);
            if !out.contains(&one) {
                out.push(one);
            }
        }
    }
    out
}

/// 文字 `v` の番号の個数（表の間で合わなければ誤り）
fn extent(s: &Scan, v: &str, a: usize, b: usize, t: &Tables) -> Result<Option<usize>, String> {
    let all = sizes(s, v, a, b, t);
    let Some((name, n)) = all.first() else { return Ok(None) };
    match all.iter().find(|x| x.1 != *n) {
        None => Ok(Some(*n)),
        Some((other, m)) => Err(format!("{v} の動く範囲が 1 つに決まりません（{name} では {n} 個、{other} では {m} 個）。表の大きさをそろえるか、範囲を書いてください")),
    }
}

/// 中身が 0 と 1 の表の成分だけの ∧・∨・¬ か。違えば None、0・1 でない表なら誤り
struct Truth<'a> {
    s: &'a Scan,
    t: &'a Tables,
    sheet: &'a Sheet<'a>,
    k: usize,
    end: usize,
    /// 使った表
    tables: Vec<String>,
}

impl Truth<'_> {
    fn sym(&self, c: char) -> bool {
        self.k < self.end && self.s.tok(self.k) == Some(&Tok::Sym(c))
    }

    fn or(&mut self) -> Option<String> {
        let mut out = self.and()?;
        while self.sym('∨') {
            self.k += 1;
            out = format!("max({out},{})", self.and()?);
        }
        Some(out)
    }

    fn and(&mut self) -> Option<String> {
        let mut out = self.not()?;
        while self.sym('∧') {
            self.k += 1;
            out = format!("min({out},{})", self.not()?);
        }
        Some(out)
    }

    fn not(&mut self) -> Option<String> {
        if self.k >= self.end {
            return None;
        }
        if self.sym('¬') {
            self.k += 1;
            return Some(format!("(1-{})", self.not()?));
        }
        let s = self.s;
        if let Some(f) = found(s, self.k).filter(|f| matches!(f.head, Head::Truth(_))) {
            let Head::Truth(or) = f.head else { return None };
            self.k = f.end + 1;
            let from = self.k;
            let body = self.and()?;
            let (lo, hi) = if f.open {
                let n = extent(s, &f.letter, from, self.k, self.t).ok()??;
                ("1".to_string(), n.to_string())
            } else {
                range(&s.chars(s.start(f.inside.0), s.start(f.inside.1)), &f.letter)?
            };
            return Some(format!("{TRUTH}@{}({},{lo},{hi}) ({body}))", if or { "sum" } else { "prod" }, f.letter));
        }
        match s.tok(self.k)? {
            Tok::LParen => {
                let close = s.close(self.k).filter(|e| *e < self.end)?;
                let mut inner = Truth { s, t: self.t, sheet: self.sheet, k: self.k + 1, end: close, tables: Vec::new() };
                let out = inner.or().filter(|_| inner.k == close)?;
                self.tables.append(&mut inner.tables);
                self.k = close + 1;
                Some(out)
            }
            Tok::Num(v) if *v == 0.0 || *v == 1.0 => {
                self.k += 1;
                Some(format!("{v}"))
            }
            Tok::Var(_) => {
                let (_, _, (_, end), _) = entry(s, self.k, self.t)?;
                let name = entries::letter(s.tok(self.k))?;
                let out = s.chars(s.start(self.k), s.end(end));
                if !self.tables.contains(&name) {
                    self.tables.push(name);
                }
                self.k = end + 1;
                Some(out)
            }
            _ => None,
        }
    }

    /// 使った表が、0 と 1 だけか
    fn checked(&self) -> Result<(), String> {
        for name in &self.tables {
            let Some(right) = super::components::right(name, self.sheet).map(str::to_string).or_else(|| ruled(name, self.sheet)) else { continue };
            // ∧・∨ で決めた表
            if right.contains(['∧', '∨', '¬']) || right.contains(TRUTH) {
                continue;
            }
            let inner = right.trim_matches(['⟦', '⟧', '(', ')']);
            for item in inner.split([',', ';']) {
                let v = item.trim().trim_matches(['(', ')']);
                let v = v.parse::<f64>().ok().or_else(|| self.sheet.params.get(v).filter(|c| c.im == 0.0).map(|c| c.re));
                if !matches!(v, Some(v) if v == 0.0 || v == 1.0) {
                    return Err(format!("{} の成分 {} は 0・1 ではないので、∧・∨ の真偽として読めません（0 と 1 の表にするか、条件 {}_{{…}} > 0 を書いてください）", crate::expand::pretty_name(name), item.trim(), crate::expand::pretty_name(name)));
                }
            }
        }
        Ok(())
    }
}

/// 番号で決めた表 `T_(ij)=…` の右辺
fn ruled(name: &str, sheet: &Sheet) -> Option<String> {
    sheet.lines.iter().find_map(|l| {
        let s = Scan::new(l)?;
        let end = (entries::letter(s.tok(0)).as_deref() == Some(name) && s.tok(1) == Some(&Tok::Sub)).then(|| s.close(2)).flatten()?;
        (s.tok(end + 1) == Some(&Tok::Rel(Rel::Eq))).then(|| s.from(end + 2))
    })
}

/// 書いてある範囲 `; 1<=k<=n`・`∈⦃1,2,3⦄`・`∈∅` の両端
fn range(text: &str, v: &str) -> Option<(String, String)> {
    let t: String = text.trim().trim_start_matches(';').split_whitespace().collect();
    if let Some(set) = t.strip_prefix('∈').or_else(|| t.strip_prefix(&format!("{v}∈"))) {
        if set == "∅" {
            return Some(("1".into(), "0".into()));
        }
        if let Some(ends) = set.strip_prefix("ℤ∩[").and_then(|r| r.strip_suffix(']')) {
            return ends.split_once(',').map(|(a, b)| (a.into(), b.into()));
        }
        let items: Vec<i64> = set.strip_prefix('⦃')?.strip_suffix('⦄')?.split(',').map(|x| x.parse().ok()).collect::<Option<_>>()?;
        return items.windows(2).all(|w| w[1] == w[0] + 1).then(|| (items[0].to_string(), items[items.len() - 1].to_string()));
    }
    entries::condition(&t).filter(|(n, _)| n == v).map(|(_, r)| r)
}

/// 0 と 1 の表の ∧・∨・¬ を、数の計算に
fn logical(line: &str, sheet: &Sheet) -> Read {
    if !line.contains(['∧', '∨', '¬', '⊤', '∅']) && !line.contains("@big") || line.contains(TRUTH) {
        return Ok(None);
    }
    // ∃k (R∧S)=1 の = は、∃ の届く中身の側。=1 は書かなくても同じ、=0 は「(R∧S)=0 となる k がある」なので、∃ の全体を 0 と比べない
    let head = line.trim_start();
    let quantified = head.starts_with("@exists") || head.starts_with("@forall");
    let line = match line.split_once('=') {
        Some((l, r)) if quantified && r.trim() == "1" => l,
        Some(_) if line.contains("@exists") || line.contains("@forall") => return Ok(None),
        _ => line,
    };
    let Some(s) = Scan::new(line) else { return Ok(None) };
    let t = sheet.entries();
    // 等号は 1 つまで（(R_{1k}=1)∧… は、今までの条件の文）
    let eq: Vec<usize> = (0..s.len_tokens()).filter(|&k| s.tok(k) == Some(&Tok::Rel(Rel::Eq))).collect();
    let cuts = match eq.as_slice() {
        [] => vec![(0, s.len_tokens())],
        [e] if s.around(*e).is_empty() => vec![(0, *e), (*e + 1, s.len_tokens())],
        _ => return Ok(None),
    };
    let mut out = String::new();
    let mut changed = false;
    for (n, &(a, b)) in cuts.iter().enumerate() {
        let part = s.chars(if n == 0 { 0 } else { s.start(a) }, if b < s.len_tokens() { s.start(b) } else { s.len() });
        let logic = part.contains(['∧', '∨', '¬']) || part.contains("@big") || part.contains("@exists") || part.contains("@forall");
        let read = if logic {
            let mut p = Truth { s: &s, t, sheet, k: a, end: b, tables: Vec::new() };
            match p.or().filter(|_| p.k == b && !p.tables.is_empty()) {
                Some(text) => {
                    p.checked()?;
                    Some(text)
                }
                None => return Ok(None),
            }
        } else {
            None
        };
        changed |= read.is_some();
        if n > 0 {
            out.push('=');
        }
        out += &read.unwrap_or(part);
    }
    // ∃・∀ で始まる文は、数でなく真偽を答える
    if changed && quantified {
        out += "=1";
    }
    Ok(changed.then_some(out))
}

/// 番号の最大・最小の頭（`views/opened/values.rs`）
fn extreme(most: bool, v: &str, lo: &str, hi: &str) -> String {
    use crate::views::opened::values::{LEAST, MOST};
    format!("@{}({v},{lo},{hi}) ", if most { MOST } else { LEAST })
}

/// 範囲を省いた頭 1 つを埋める
fn filled(line: &str, sheet: &Sheet) -> Read {
    let Some(s) = Scan::new(line) else { return Ok(None) };
    let t = sheet.entries();
    for k in 0..s.len_tokens() {
        let Some(f) = found(&s, k) else { continue };
        let end = reach(&s, f.end + 1);
        let head = |new: String| format!("{}{new}{}", s.chars(0, s.start(f.at)), s.chars(s.end(f.end), s.len()));
        let known = if f.open { extent(&s, &f.letter, f.end + 1, end, t)? } else { None };
        match (f.head, known) {
            (Head::Best(most), Some(n)) => return Ok(Some(head(extreme(most, &f.letter, "1", &n.to_string())))),
            // 書いてある範囲 k∈{1,2}・1≤k≤n も、表の番号なら同じ形に
            (Head::Best(most), None) if !f.open && !sizes(&s, &f.letter, f.end + 1, end, t).is_empty() => {
                let Some((lo, hi)) = range(&s.chars(s.start(f.inside.0), s.start(f.inside.1)), &f.letter) else { continue };
                return Ok(Some(head(extreme(most, &f.letter, &lo, &hi))));
            }
            (Head::Where, Some(n)) => {
                let list: Vec<String> = (1..=n).map(|k| k.to_string()).collect();
                let Some(Tok::Var(name)) = s.tok(k) else { continue };
                let filled = head(format!("{{{name}}}_({}∈⦃{}⦄)", f.letter, list.join(",")));
                // 番号の集合と比べる {2} は、小数部分でなく集合
                return Ok(Some(match filled.split_once('=') {
                    Some((l, r)) => super::braces::as_set(r.trim()).map_or(filled.clone(), |r| format!("{l}={r}")),
                    None => filled,
                }));
            }
            (Head::Truth(_), Some(n)) if matches!(s.tok(k), Some(Tok::Op(o)) if o == "exists" || o == "forall") => {
                let list: Vec<String> = (1..=n).map(|k| k.to_string()).collect();
                let Some(Tok::Op(name)) = s.tok(k) else { continue };
                return Ok(Some(head(format!("@{name}({}∈⦃{}⦄)", f.letter, list.join(",")))));
            }
            (Head::Total, Some(n)) => {
                let Some(Tok::Op(name)) = s.tok(k) else { continue };
                let cond: String = s.chars(s.start(f.inside.0), s.start(f.inside.1)).split_whitespace().collect();
                let rest: Vec<&str> = cond.trim_start_matches(';').split(',').filter(|c| *c != "⊤" && *c != format!("{}∈ℤ", f.letter)).collect();
                if rest.is_empty() {
                    // 条件の無い Σ_k は `entries` が埋める。列・行だけに使う番号はここで
                    if !s.chars(s.end(f.end), s.len()).contains("@submat") {
                        continue;
                    }
                    return Ok(Some(head(format!("@{name}({0}; 1<={0}<={n}) ", f.letter))));
                }
                return Ok(Some(head(format!("@{name}({0}; 1<={0}<={n},{1}) ", f.letter, rest.join(",")))));
            }
            _ => {}
        }
    }
    Ok(None)
}

/// 束縛されていない番号の文字と、その個数（行列の成分に使ったものだけ。`points` なら組の成分 $2u_i=p_i$ も。出てきた順でなく、文字の順）
fn loose(s: &Scan, a: usize, b: usize, t: &Tables, sheet: &Sheet, points: bool) -> Result<Vec<(String, usize)>, String> {
    let mut bound: Vec<(String, usize, usize)> = Vec::new();
    for k in a..b {
        let Some(Tok::Op(o)) = s.tok(k) else {
            if let Some(f) = found(s, k) {
                bound.push((f.letter, k, reach(s, f.end + 1)));
            }
            continue;
        };
        if !crate::generic::body::binds(o) && !o.starts_with("choice") || s.tok(k + 1) != Some(&Tok::LParen) {
            continue;
        }
        let Some(end) = s.close(k + 1) else { continue };
        let until = reach(s, end + 1);
        // 添字の組 (i,k) も
        let letters = (k + 2..end).take_while(|&j| !matches!(s.tok(j), Some(Tok::Semi | Tok::Num(_) | Tok::Rel(_) | Tok::Sym(_)))).filter_map(|j| entries::letter(s.tok(j)));
        bound.extend(letters.map(|v| (v, k, until)));
    }
    let mut out: Vec<String> = Vec::new();
    for k in a..b {
        // 行列の成分（番号 2 つ）に使った文字
        let Some((list, _, _, _)) = entry(s, k, t).filter(|e| e.0.len() == 2 || points) else { continue };
        for v in list {
            let one = v.chars().count() == 1 && v.chars().all(char::is_alphabetic) && !matches!(v.as_str(), "x" | "y" | "z" | "t");
            if one && !out.contains(&v) && !sheet.params.contains_key(&v) && !bound.iter().any(|(n, from, to)| *n == v && (*from..*to).contains(&k)) {
                out.push(v);
            }
        }
    }
    out.sort();
    out.into_iter().map(|v| Ok(extent(s, &v, a, b, t)?.map(|n| (v, n)))).filter_map(Result::transpose).collect()
}

/// 字句 `a` から `b` の前までが、番号の付いた成分を使わない、行列か組の式か
fn arranged(s: &Scan, a: usize, b: usize, t: &Tables) -> bool {
    let entries = (a..b).any(|k| entry(s, k, t).is_some());
    let name = |k: usize| matches!(s.tok(k), Some(Tok::Var(v)) if t.size_of(v).is_some() || t.shape(v, 1).is_some());
    let tuple = s.tok(a) == Some(&Tok::LParen) && s.close(a) == Some(b - 1) && s.arguments(a, b - 1).len() > 1;
    !entries && (tuple || (a..b).any(|k| s.tok(k) == Some(&Tok::LMat) || name(k)))
}

/// 番号の組すべて（`letters` の順。後ろの文字が先に動く）の、番号を入れた文
fn spread(text: &str, letters: &[(String, usize)]) -> Option<Vec<String>> {
    letters.iter().try_fold(vec![text.trim().to_string()], |all, (v, n)| {
        if all.len() * n > SPREAD {
            return None;
        }
        all.iter().flat_map(|e| (1..=*n).map(move |k| entries::placed(e, &[(v, k.to_string())]))).collect()
    })
    .map(|all| all.into_iter().map(|e| pairs(&e)).collect())
}

/// 表の成分の番号 `Q_(kj)` を、カンマで分けた `Q_(k,j)` に（j に 1 を入れた `k(1)` が、k の関数と読まれないように）
fn commas(line: &str, t: &Tables) -> String {
    let Some(s) = Scan::new(line) else { return line.into() };
    let mut out = String::new();
    let mut from = 0;
    for k in 0..s.len_tokens() {
        let Some((list, _, (a, b), _)) = entry(&s, k, t).filter(|e| e.0.len() == 2 && s.tok(k + 1) == Some(&Tok::Sub) && e.2 .0 < e.2 .1) else { continue };
        out += &s.chars(from, s.start(a));
        out += &list.join(",");
        from = s.start(b);
    }
    out + &s.chars(from, s.len())
}

/// 番号を入れた後の `@falling(AB, 1 2)` の添字を、組 `(1,2)` に
fn pairs(text: &str) -> String {
    let Some(s) = Scan::new(text) else { return text.into() };
    for k in 0..s.len_tokens() {
        if !matches!(s.tok(k), Some(Tok::Op(o)) if o == "falling") {
            continue;
        }
        let Some(end) = s.close(k + 1) else { continue };
        let Some(comma) = (k + 2..end).find(|&j| s.tok(j) == Some(&Tok::Comma) && s.around(j).last() == Some(&(k + 1))) else { continue };
        // もう組になっている
        if s.tok(comma + 1) == Some(&Tok::LParen) && s.close(comma + 1) == Some(end - 1) && s.arguments(comma + 1, end - 1).len() == 2 {
            continue;
        }
        if let Some([a, b]) = entries::plain_indices(&s, comma + 1, end).as_deref() {
            return pairs(&format!("{}({a},{b}){}", s.chars(0, s.end(comma)), s.chars(s.start(end), s.len())));
        }
    }
    text.into()
}

/// 番号ごとの式の並びを、組・行列の文に（1 つだけの向きは、その向きに並べない）
fn table(items: &[String], letters: &[(String, usize)]) -> String {
    match letters {
        [_] if items.len() > 1 => format!("({})", items.join(",")),
        [_, (_, cols)] if items.len() > 1 => format!("⟦{}⟧", items.chunks(*cols).map(|r| r.join(",")).collect::<Vec<_>>().join(";")),
        _ => items[0].clone(),
    }
}

/// 番号の並びの文 `1, 2`・`1, …, 5`
fn upto(n: usize) -> String {
    if n <= 3 { (1..=n).map(|k| k.to_string()).collect::<Vec<_>>().join(", ") } else { format!("1, …, {n}") }
}

fn order(letters: &[(String, usize)]) -> String {
    match letters {
        [(v, n)] => format!("{v} = {} の順に並べました", upto(*n)),
        [(a, m), (b, n)] => format!("行を {a} = {}、列を {b} = {} に並べました", upto(*m), upto(*n)),
        _ => String::new(),
    }
}

/// 名前 `name` を、`line` より先の行が決めているか（後の行 `C=AB` は、成分で決めた C を確かめる等式）
fn elsewhere(name: &str, line: &str, sheet: &Sheet) -> bool {
    sheet.lines.iter().take_while(|l| l.trim() != line.trim()).filter_map(|l| Scan::new(l)).any(|s| {
        // 番号が数の `T_(12)=1` は、値の主張
        let end = match s.tok(1) {
            Some(Tok::Sub) => s.close(2).filter(|e| (3..*e).all(|k| !matches!(s.tok(k), Some(Tok::Num(_))))).map(|e| e + 1),
            _ => Some(1),
        };
        entries::letter(s.tok(0)).as_deref() == Some(name) && end.is_some_and(|e| s.tok(e) == Some(&Tok::Rel(Rel::Eq)))
    })
}

/// 表 2 枚の成分をつないで最大・最小を取る定義 $C_{ij}=\max_kP_{ik}Q_{kj}$ か（関係の合成として、`views/fuzzy/notation.rs` が読む）
fn composition(line: &str, t: &Tables) -> bool {
    let Some(s) = Scan::new(line) else { return false };
    let head = (s.tok(1) == Some(&Tok::Sub) && s.tok(2) == Some(&Tok::LParen)).then(|| s.close(2)).flatten().filter(|e| s.tok(e + 1) == Some(&Tok::Rel(Rel::Eq)));
    let Some((end, f)) = head.and_then(|e| Some((e, found(&s, e + 2).filter(|f| matches!(f.head, Head::Best(_)))?))) else { return false };
    let used: Vec<Vec<String>> = (f.end + 1..s.len_tokens()).filter_map(|k| entry(&s, k, t)).map(|e| e.0).collect();
    match (entries::plain_indices(&s, 3, end).as_deref(), used.as_slice()) {
        (Some([i, j]), [a, b]) => {
            // 書く順は、どちらが先でもよい
            let pair = |a: &[String], b: &[String]| *a == [i.clone(), f.letter.clone()] && *b == [f.letter.clone(), j.clone()];
            pair(a, b) || pair(b, a)
        }
        _ => false,
    }
}

/// 番号の文字が残った行を、番号の全部に開く
/// `own` は、書き直す前の行の文
fn opened(line: &str, own: &str, sheet: &Sheet, notes: &mut Vec<String>) -> Read {
    // 集合の中の番号・$(\dots)_{1\le i,j\le n}$・置換の番号は、その書き方が束縛する。$\operatorname{rank}A_{p,q}$ の $A_{p,q}$ は、成分でなく行列の名前
    if line.contains(['⦃', '∣']) && !line.contains("@forall") || ["@matrixof", "@permute", "@diff", "@int", "@rank", "@det", "@tr"].iter().any(|n| line.contains(n)) {
        return Ok(None);
    }
    let t = sheet.entries();
    let line = &commas(line, t);
    let Some(mut s) = Scan::new(line) else { return Ok(None) };
    // 頭の ∀i∈{1,…,n}（範囲が表の番号の全部のとき）は、番号の文字が残った文と同じ
    let mut every = false;
    while let Some(f) = found(&s, 0).filter(|f| f.head == Head::Truth(false)) {
        if !matches!(s.tok(0), Some(Tok::Op(o)) if o == "forall") {
            break;
        }
        let whole = match extent(&s, &f.letter, f.end + 1, s.len_tokens(), t)? {
            Some(n) => f.open || range(&s.chars(s.start(f.inside.0), s.start(f.inside.1)), &f.letter) == Some(("1".into(), n.to_string())),
            None => false,
        };
        if !whole {
            return Ok(None);
        }
        let Some(next) = Scan::new(&s.from(f.end + 1)) else { return Ok(None) };
        s = next;
        every = true;
    }
    let rels: Vec<usize> = (0..s.len_tokens()).filter(|&k| s.around(k).is_empty() && matches!(s.tok(k), Some(Tok::Rel(_) | Tok::Sym('≠')))).collect();
    let other = (0..s.len_tokens()).any(|k| s.around(k).is_empty() && matches!(s.tok(k), Some(Tok::Comma | Tok::Semi | Tok::Sym('∈' | '⊆' | '∣' | '⇒' | '⇔' | '∧' | '∨' | '¬' | '∼') | Tok::Op(_)) if matches!(s.tok(k), Some(Tok::Op(o)) if matches!(o.as_str(), "forall" | "exists" | "unique")) || !matches!(s.tok(k), Some(Tok::Op(_)))));
    if other || rels.len() > 1 {
        return Ok(None);
    }
    let end = s.len_tokens();
    let part = |a: usize, b: usize| s.chars(if a == 0 { 0 } else { s.start(a) }, if b < end { s.start(b) } else { s.len() }).trim().to_string();
    // 定義の行 R_(j)=…・T_(ij)=…
    if let ([e], false, Some(name)) = (rels.as_slice(), every, entries::letter(s.tok(0))) {
        let head = (s.tok(*e) == Some(&Tok::Rel(Rel::Eq)) && s.tok(1) == Some(&Tok::Sub) && s.tok(2) == Some(&Tok::LParen) && s.close(2) == Some(e - 1)).then(|| entries::plain_indices(&s, 3, e - 1)).flatten();
        if let Some(own) = head.filter(|_| !elsewhere(&name, own, sheet)) {
            let letters = loose(&s, e + 1, end, t, sheet, false)?;
            let body = part(e + 1, end);
            // 右辺が今までの行列の決まり（`entries`）で読めるものは、そのまま
            let chosen = !entries::numeric(&body) || body.contains(TRUTH);
            return Ok(match (own.as_slice(), letters.as_slice()) {
                ([j], [(v, n)]) if j == v => {
                    // 座標・媒介変数と同じ字の t・u・v も、番号が付いていればベクトル（[`entries`] と同じ）
                    if (crate::expand::definable(&name) || matches!(name.as_str(), "t" | "u" | "v")) && *n > 1 {
                        let items = spread(&body, &letters);
                        items.map(|i| format!("{}={}", crate::generic::body::written(&name), table(&i, &letters)))
                    } else {
                        Some(format!("{line},1<={v}<={n}"))
                    }
                }
                ([i, j], [(a, m), (b, n)]) if chosen && crate::expand::definable(&name) && (i, j) == (a, b) && m * n > 1 => spread(&body, &letters).map(|x| format!("{}={}", crate::generic::body::written(&name), table(&x, &letters))),
                ([i, j], [(b, n), (a, m)]) if chosen && crate::expand::definable(&name) && (i, j) == (a, b) && m * n > 1 => {
                    let turned = [(a.clone(), *m), (b.clone(), *n)];
                    spread(&body, &turned).map(|x| format!("{}={}", crate::generic::body::written(&name), table(&x, &turned)))
                }
                _ => None,
            });
        }
        // 名前だけの左辺 X=…（番号が残っていれば、何番目の値か分からない）は、今までどおり
        if *e == 1 {
            return Ok(None);
        }
    }
    // 関数の定義 f(i)=Σ_k A_{ik} の i は、引数
    let formal: Vec<String> = match (s.tok(0), s.tok(1), s.close(1)) {
        (Some(Tok::Var(_)), Some(Tok::LParen), Some(close)) if s.tok(close + 1) == Some(&Tok::Rel(Rel::Eq)) => (2..close).filter_map(|k| entries::letter(s.tok(k))).collect(),
        _ => Vec::new(),
    };
    // 組の成分だけの等式 2u_i=p_i も、番号の全部で
    let points = !every && matches!(rels.as_slice(), [e] if s.tok(*e) == Some(&Tok::Rel(Rel::Eq)));
    let mut letters = loose(&s, 0, end, t, sheet, points)?;
    letters.retain(|v| !formal.contains(&v.0));
    if letters.is_empty() || letters.len() > 2 {
        return Ok(None);
    }
    match rels.as_slice() {
        [] if !every => {
            let Some(items) = spread(&part(0, end), &letters) else { return Ok(None) };
            notes.push(order(&letters));
            Ok(Some(table(&items, &letters)))
        }
        [e] => {
            let all = spread(&part(0, end), &letters);
            let (l, r) = (spread(&part(0, *e), &letters), spread(&part(e + 1, end), &letters));
            let (Some(all), Some(l), Some(r)) = (all, l, r) else { return Ok(None) };
            notes.push(format!("番号 {} の組すべてで調べました", letters.iter().map(|(v, n)| format!("{v} = {}", upto(*n))).collect::<Vec<_>>().join("、")));
            Ok(Some(if s.tok(*e) == Some(&Tok::Rel(Rel::Eq)) && all.len() > 1 {
                // 番号の無い側が、書いた行列・組・行列の名前の積なら、そのまま比べる
                let side = |a: usize, b: usize, list: &[String]| if arranged(&s, a, b, t) { part(a, b) } else { table(list, &letters) };
                format!("{}={}", side(0, *e, &l), side(e + 1, end, &r))
            } else {
                all.iter().map(|x| format!("({x})")).collect::<Vec<_>>().join("∧")
            }))
        }
        _ => Ok(None),
    }
}

/// 空集合の最大・最小
fn empty(line: &str) -> Result<(), String> {
    let t: String = line.split_whitespace().collect();
    for (head, most) in [("max", true), ("min", false)] {
        for (k, _) in t.match_indices(head) {
            let rest = &t[k + head.len()..];
            // argmax・名前の続きは別
            if t[..k].ends_with(|c: char| c.is_alphanumeric()) && !t[..k].ends_with("@choice") {
                continue;
            }
            let bound = |r: &str| r.strip_prefix('(').and_then(|r| r.split_once("∈∅)")).is_some_and(|(v, _)| v.chars().count() == 1);
            if ["∅", "()", "(∅)", "⦃⦄", "(⦃⦄)"].iter().any(|e| rest.starts_with(e)) || bound(rest) {
                return Err(nothing(most));
            }
        }
    }
    Ok(())
}

/// 番号 1 つの行 `R_(j)=…` を並べた組 R の、1 つの成分についての文 `R_1=1/3`（2 つ目の定義でなく、値の主張）
fn one_value(line: &str, sheet: &Sheet) -> Option<String> {
    let (left, right) = line.split_once('=')?;
    let left = left.trim();
    let name = left.split_once('_').filter(|(_, d)| !d.is_empty() && d.bytes().all(|b| b.is_ascii_digit())).map(|p| p.0)?;
    let head = format!("{name}_(");
    let rule = sheet.lines.iter().find(|l| l.starts_with(&head) && l.contains('='))?;
    let made = opened(filled(rule, sheet).ok()?.as_deref().unwrap_or(rule), rule, sheet, &mut Vec::new()).ok()??;
    (made.starts_with(&format!("{name}=(")) && !Scan::new(right)?.outside(|t| matches!(t, Tok::Rel(_) | Tok::Comma))).then(|| format!("({})={left}", right.trim()))
}

/// 行列・ベクトルだけの和・最大・最小・残った番号の行を、ここで読めるか（`lines` は、この行も入った式の一覧）
pub(crate) fn reads(line: &str, lines: &[String], params: &crate::eval::Params) -> bool {
    let sheet = Sheet { params, lines: lines.to_vec(), others: Vec::new(), permutations: Default::default(), entries: Default::default(), families: Default::default(), functions: Default::default(), returning: Default::default() };
    matches!(read(line, &sheet, &mut Vec::new()), Ok(Some(_)))
}

pub(super) fn read(line: &str, sheet: &Sheet, notes: &mut Vec<String>) -> Read {
    empty(line)?;
    // 要素の無い波括弧の番号 k∈{}
    if line.contains("∈⦃⦄") {
        return Ok(Some(line.replace("∈⦃⦄", "∈∅")));
    }
    if !line.contains('_') && !line.contains("@submat") || line.contains(super::index_rows::NAME) {
        return Ok(None);
    }
    if !sheet.entries().known() || composition(line, sheet.entries()) {
        return Ok(None);
    }
    if let Some(claim) = one_value(line, sheet) {
        return Ok(Some(claim));
    }
    let mut now: Option<String> = None;
    loop {
        let text = now.as_deref().unwrap_or(line);
        // 真偽の表の ∨・∧ が先（∃k の範囲を集合で埋める前に）
        let next = match logical(text, sheet)? {
            None => filled(text, sheet)?,
            t => t,
        };
        match next.filter(|t| t != text) {
            Some(t) => now = Some(t),
            None => break,
        }
    }
    let out = opened(now.as_deref().unwrap_or(line), line, sheet, notes)?.or(now);
    Ok(out)
}
