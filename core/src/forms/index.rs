//! 番号の書き方をそろえる（文書 39 の WF1）: 上の添字 $dx^1\wedge dx^2$ と、途中を $\cdots$ で書いた $dx^1\wedge\cdots\wedge dx^n$・$(v_1,\dots,v_n)$。
//!
//! - 上の添字は、∧・⊗ のある式か、ベクトルを入れた $dx^i(v)$ でだけ番号と読む（計量の $ds^2=dx^2+dy^2$ はべきのまま）。
//!   その行にふつうの $x$・$dx$ が無ければ、係数の $x^2$ も番号つきの座標 $x_2$
//! - $\cdots$ は、終わりの番号が決まっていれば全部書いた形に開く。$n$ が決まっていなければ、小さい $n$ で合うことから真と言わずに、$n$ を聞く

/// 番号の式の付いた基本ベクトル `e_(j)` の e（字句では自然対数の底になり、添字が読めないので、読む間だけの名前）
const BASIS: &str = "{unitvector}";

use super::algebra::Coord;
use super::read::{glue, step, Book, Text};
use crate::parser::Tok;

impl Book<'_> {
    /// 番号の書き方をそろえた文（変わらなければ None）
    pub(super) fn indexed(&self, source: &str) -> Result<Option<String>, String> {
        if !source.contains('d') || !source.contains(['^', '…']) && !source.contains("e_(") {
            return Ok(None);
        }
        let opened = self.unfolded(source)?;
        let text = opened.as_deref().unwrap_or(source);
        Ok(self.lowered(text).or(opened))
    }

    /// 番号に読める字句 k（`2`・整数の値の n）の値
    fn whole(&self, t: &Text, k: usize) -> Option<u64> {
        let imaginary = "i".to_string();
        let value = match t.tok(k)? {
            Tok::Num(v) => *v,
            // 番号の i（スライダー・i=2 の行）
            Tok::Const(crate::parser::Constant::I) if self.params.contains_key("i") || self.sides("i").is_some() => match self.params.get("i") {
                Some(c) => c.re,
                None => self.sides(&imaginary)?.1.trim().parse().ok()?,
            },
            Tok::Var(v) => match self.params.get(v) {
                Some(c) if c.im == 0.0 => c.re,
                Some(_) => return None,
                None => self.sides(v).filter(|(a, _)| a.is_empty())?.1.trim().parse().ok()?,
            },
            _ => return None,
        };
        (value.fract() == 0.0 && (0.0..=64.0).contains(&value)).then_some(value as u64)
    }

    /// `x ^ ( 2 )` の形（字句 k が文字）なら、番号
    fn raised(&self, t: &Text, k: usize) -> Option<u64> {
        let letter = t.var(k).filter(|v| Coord::standard(v).is_some_and(|c| c.numbered().is_none()))?;
        let shape = !letter.is_empty() && t.tok(k + 1) == Some(&Tok::Caret) && t.tok(k + 2) == Some(&Tok::LParen) && t.tok(k + 4) == Some(&Tok::RParen);
        shape.then(|| self.whole(t, k + 3)).flatten()
    }

    /// 基本ベクトルの番号 `e_(j)` とクロネッカーの δ（`@cdiff(ij)`・`{delta}_21`）を、番号が決まっていれば数に
    fn settled(&self, source: &str) -> Option<String> {
        if !source.contains("e_") {
            return None;
        }
        let t = Text::read(&marked(source))?;
        let n = t.toks.len();
        let mut out = String::new();
        let mut changed = false;
        let mut k = 0;
        while k < n {
            let basis = is_basis(&t, k) && t.tok(k + 1) == Some(&Tok::Sub) && t.tok(k + 2) == Some(&Tok::LParen) && t.tok(k + 4) == Some(&Tok::RParen);
            if let Some(j) = basis.then(|| self.whole(&t, k + 3)).flatten() {
                glue(&mut out, &format!("e_{j}"));
                (k, changed) = (k + 5, true);
                continue;
            }
            if let Some((a, b, end)) = delta(&t, k) {
                let pair = (Text::read(&a).and_then(|t| self.whole(&t, 0)), Text::read(&b).and_then(|t| self.whole(&t, 0)));
                if let (Some(a), Some(b)) = pair {
                    glue(&mut out, if a == b { "1" } else { "0" });
                    (k, changed) = (end, true);
                    continue;
                }
            }
            glue(&mut out, &t.slice(k, k + 1));
            k += 1;
        }
        changed.then(|| out.trim().replace(BASIS, "e").replace("e _", "e_"))
    }

    /// 番号を決めていない双対基底の行 $dx^i(e_j)=\delta^i_j$ の答え。$e_j$ の $x_i$ 成分が $\delta^i_j$ なので、この形そのものなら、どの番号でも真。
    /// ほかの右辺は、小さい番号で外れを探す（合うだけでは真と言わない）
    pub(crate) fn dual_basis(&self, source: &str) -> Option<String> {
        if !source.contains("e_(") || !source.contains('d') || !source.contains('=') {
            return None;
        }
        let t = Text::read(&marked(source))?;
        let n = t.toks.len();
        let [cut] = t.outside(0, n, |k| matches!(t.toks[k].tok, Tok::Rel(_)))[..] else { return None };
        if t.toks[cut].tok != Tok::Rel(crate::parser::Rel::Eq) {
            return None;
        }
        // d x ^ ( i ) ( e _ ( j ) )
        let whole = |a: usize, b: usize| -> Option<(String, String)> {
            let shape = b == a + 13
                && t.var(a) == Some("d")
                && t.var(a + 1).is_some_and(|v| Coord::standard(v).is_some())
                && t.tok(a + 2) == Some(&Tok::Caret)
                && t.tok(a + 6) == Some(&Tok::LParen)
                && is_basis(&t, a + 7)
                && t.tok(a + 8) == Some(&Tok::Sub);
            shape.then(|| (t.slice(a + 4, a + 5), t.slice(a + 10, a + 11)))
        };
        let (l, r) = ((0, cut), (cut + 1, n));
        let ((i, j), other) = whole(l.0, l.1).map(|p| (p, r)).or_else(|| whole(r.0, r.1).map(|p| (p, l)))?;
        let open = |v: &str| Text::read(v).is_some_and(|t| self.whole(&t, 0).is_none());
        if !open(&i) && !open(&j) {
            return None;
        }
        if let Some((a, b, end)) = delta(&t, other.0) {
            if end == other.1 && ((&a, &b) == (&i, &j) || (&a, &b) == (&j, &i)) {
                return Some(format!("成り立つ（真）。どの番号 {i}, {j} でも、e_{j} の {i} 番目の成分は {i} = {j} のときだけ 1"));
            }
        }
        // 右辺の値が番号によらない数なら、外れる番号がある（1 にも 0 にもなるため）
        let text = t.slice(other.0, other.1);
        let value = crate::equation::eval_constant_with(&text, self.params).ok()?.0;
        let (a, b, d) = if value == 1.0 { (1, 2, 0) } else { (1, 1, 1) };
        Some(format!("成り立たない（偽）。{i} = {a}、{j} = {b} で、左 − 右 = {}", crate::critical::num_text(f64::from(d) - value)))
    }

    fn lowered(&self, source: &str) -> Option<String> {
        let settled = self.settled(source);
        let text = settled.as_deref().unwrap_or(source);
        self.underneath(text).or_else(|| settled.filter(|s| s.contains('d')))
    }

    fn underneath(&self, source: &str) -> Option<String> {
        let t = Text::read(source)?;
        let n = t.toks.len();
        let product = t.toks.iter().any(|t| matches!(t.tok, Tok::Sym('∧' | '⊗')));
        // d x ^ (k) の x の字句と番号
        let found: Vec<(usize, u64)> = (1..n)
            .filter(|k| t.var(k - 1) == Some("d"))
            .filter_map(|k| Some((k, self.raised(&t, k)?)))
            .filter(|(k, _)| product || self.taken(&t, k + 5))
            .collect();
        if found.is_empty() {
            return None;
        }
        // 番号の付かない x・dx が別にあれば、係数の x^2 はべき
        let alone = |v: &str| (0..n).all(|j| t.var(j) != Some(v) || self.raised(&t, j).is_some());
        let mut out = String::new();
        let mut k = 0;
        while k < n {
            let index = found.iter().find(|f| f.0 == k).map(|f| f.1).or_else(|| self.raised(&t, k).filter(|_| found.iter().any(|f| t.var(f.0) == t.var(k)) && t.var(k).is_some_and(alone)));
            match index {
                Some(i) => {
                    if !found.iter().any(|f| f.0 == k) {
                        crate::expand::add_note(&format!("{0}^{i} は番号つきの座標 {0}_{i} と読みました（べきなら ({0})^{i}）", t.slice(k, k + 1)));
                    }
                    glue(&mut out, &format!("{}_{i}", t.slice(k, k + 1)));
                    k += 5;
                }
                None => {
                    glue(&mut out, &t.slice(k, k + 1));
                    k += 1;
                }
            }
        }
        Some(out.trim().to_string())
    }

    /// 字句 k から、ベクトルを入れる括弧 `(v)`・`((1,2))`・`⟦1;2⟧` が続くか
    fn taken(&self, t: &Text, k: usize) -> bool {
        match t.tok(k) {
            Some(Tok::LMat) => true,
            Some(Tok::LParen) => self.application(t, k, t.toks.len()).is_some_and(|a| a.vectors.is_some()),
            _ => false,
        }
    }

    /// `dx_1∧…∧dx_(n)`・`(v_1,…,v_(n))` を、全部書いた形に。形式の並びの無い行は見ない
    fn unfolded(&self, source: &str) -> Result<Option<String>, String> {
        let Some(t) = Text::read(source) else { return Ok(None) };
        let n = t.toks.len();
        let dots: Vec<usize> = (2..n.saturating_sub(2)).filter(|k| t.toks[*k].tok == Tok::Ellipsis).collect();
        let forms = dots.iter().any(|k| t.toks[k - 1].tok == Tok::Sym('∧') && item(&t, k - 1, false).is_some_and(|a| t.var(a) == Some("d")));
        if !forms {
            return Ok(None);
        }
        let mut out = source.to_string();
        // 後ろから（前の位置が変わらない）
        for k in dots.into_iter().rev() {
            let by = &t.toks[k - 1].tok;
            if !matches!(by, Tok::Sym('∧') | Tok::Comma) || t.tok(k + 1) != Some(by) {
                continue;
            }
            let (Some(a), Some(b)) = (item(&t, k - 1, false), item(&t, k + 1, true)) else { continue };
            let (left, right) = (&t.slice(a, k - 1), &t.slice(k + 2, b));
            let (Some(from), Some(to)) = (Item::read(left), Item::read(right)) else { continue };
            if from.head != to.head {
                continue;
            }
            let number = |i: &str| Text::read(i).filter(|t| t.toks.len() == 1).and_then(|t| self.whole(&t, 0));
            let Some(start) = number(&from.index) else { continue };
            let Some(stop) = number(&to.index) else {
                return Err(format!("{0} が決まっていないので、⋯ の項を書けません。{0} を決めると計算します（スライダーか、{0} = 3 の行）", crate::expand::screen_name(&crate::views::unwritten(&to.index))));
            };
            if stop < start {
                return Err(format!("⋯ の終わりの番号 {stop} が、始めの {start} より小さくなっています"));
            }
            let sign = if *by == Tok::Comma { "," } else { "∧" };
            let list = (start..=stop).map(|i| from.with(i)).collect::<Vec<_>>().join(sign);
            // 後ろの … から開くので、この並びの終わりまでの位置は、元の文のまま
            let chars: Vec<char> = out.chars().collect();
            let end = t.toks.get(b).map_or(chars.len(), |x| x.pos);
            out = format!("{}{list}{}", chars[..t.toks[a].pos].iter().collect::<String>(), chars[end..].iter().collect::<String>());
        }
        Ok((out != source).then_some(out))
    }
}

/// `e_(j)` の e を、字句に読める名前に
fn marked(source: &str) -> String {
    let chars: Vec<char> = source.chars().collect();
    let mut out = String::new();
    for (k, c) in chars.iter().enumerate() {
        let alone = k == 0 || !chars[k - 1].is_alphanumeric() && !matches!(chars[k - 1], '_' | '{');
        if *c == 'e' && alone && chars.get(k + 1) == Some(&'_') && chars.get(k + 2) == Some(&'(') {
            out.push_str(BASIS);
        } else {
            out.push(*c);
        }
    }
    out
}

fn is_basis(t: &Text, k: usize) -> bool {
    t.var(k) == Some(BASIS.trim_matches(['{', '}']))
}

/// 字句 k から始まるクロネッカーの δ `@cdiff(ij)`・`@cdiff(i,j)`・`{delta}_21` の 2 つの番号と、終わり
fn delta(t: &Text, k: usize) -> Option<(String, String, usize)> {
    if matches!(t.tok(k)?, Tok::Op(o) if o == "cdiff") {
        let close = t.close(k + 1)?;
        let marks: Vec<usize> = (k + 2..close).filter(|j| t.toks[*j].tok != Tok::Comma).collect();
        let [a, b] = marks[..] else { return None };
        return Some((t.slice(a, a + 1), t.slice(b, b + 1), close + 1));
    }
    let digits = t.var(k)?.strip_prefix("delta").filter(|d| d.len() == 2 && d.bytes().all(|b| b.is_ascii_digit()))?;
    Some((digits[..1].into(), digits[1..].into(), k + 1))
}

/// 区切り `at` の前（`after` なら後ろ）の項: 前なら始まり、後ろなら終わりの字句
fn item(t: &Text, at: usize, after: bool) -> Option<usize> {
    let stop = |x: &Tok| matches!(x, Tok::Sym('∧' | '⊗') | Tok::Comma | Tok::Plus | Tok::Minus | Tok::Rel(_));
    let mut depth = 0;
    if after {
        let mut k = at + 1;
        while k < t.toks.len() {
            let x = &t.toks[k].tok;
            depth += step(x);
            if depth < 0 || depth == 0 && stop(x) {
                break;
            }
            k += 1;
        }
        return (k > at + 1).then_some(k);
    }
    let mut k = at;
    while k > 0 {
        let x = &t.toks[k - 1].tok;
        depth -= step(x);
        if depth < 0 || depth == 0 && stop(x) {
            break;
        }
        k -= 1;
    }
    (k < at).then_some(k)
}

/// 番号の付いた項 `dx^(1)`・`dx_1`・`v_(n)`: 番号の前の文・番号・上の添字か
struct Item {
    head: String,
    index: String,
    raised: bool,
}

impl Item {
    fn read(text: &str) -> Option<Item> {
        let text: String = text.chars().filter(|c| !c.is_whitespace()).collect();
        let at = text.rfind(['_', '^'])?;
        let raised = text[at..].starts_with('^');
        let index = text[at + 1..].trim_start_matches('(').trim_end_matches(')').to_string();
        (!index.is_empty() && at > 0).then(|| Item { head: text[..at].to_string(), index, raised })
    }

    fn with(&self, i: u64) -> String {
        if self.raised { format!("{}^({i})", self.head) } else { format!("{}_{i}", self.head) }
    }
}
