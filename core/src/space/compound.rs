//! 論理の記号でつないだ文・量化の付いた文の中の、空間の等式と、成分が整数・有理数の行列（文書 37 の LN8）。
//!
//! 1 行だけの $\ker A=\{0\}$ は、空間の行として答えと図を出す（[`super::say`]）。$\det A\ne0\iff\ker A=\{0\}$ のように文の一部になると、
//! 文の全体を 1 つの判定に渡せるよう、次の形に直す。
//!
//! | 文の中 | 直した文 |
//! |---|---|
//! | $\ker M=\{0\}$（M は行列の式） | $\dim\ker M=0$ |
//! | $\operatorname{Im}M=\mathbb R^m$ | $\operatorname{rank}M=m$（M の行の数が m でなければ、偽） |
//! | $M\in\mathbb Z^{r\times c}$・$M_n(\mathbb Z)$（$\mathbb Q$ も） | 成分ごとの $\in\mathbb Z$（大きさが違えば、偽） |
//! | $M$ は可逆 | $\det M\ne0$（正方行列でなければ、偽） |
//! | ほかの、数だけで決まる空間の文 | その真偽（$0=0$ か $0=1$） |
//!
//! M の大きさは、量化の変数の範囲 $\mathbb R^{r\times c}$ と、式の一覧の定義から決める。決まらなければ、直さない

use super::{matching, tidy, World};
use crate::parser::Expr;

const YES: &str = "0=0";
const NO: &str = "0=1";

/// 量化の変数と、行列の大きさ（行列でなければ None）
type Bound = Vec<(String, Option<(usize, usize)>)>;

/// `ℝ^(2×3)`・`M_2(ℤ)`・`M_(2,3)(ℤ)` の、数の範囲と大きさ
pub(crate) fn matrices(text: &str) -> Option<(char, usize, usize)> {
    let t: String = text.chars().filter(|c| *c != ' ').collect();
    let pair = |s: &str, by: char| -> Option<(usize, usize)> {
        let (r, c) = s.split_once(by).unwrap_or((s, s));
        Some((r.parse().ok()?, c.parse().ok()?))
    };
    if let Some(rest) = t.strip_prefix("M_") {
        let (size, field) = match rest.strip_prefix('(') {
            Some(r) => r.split_once(')')?,
            None => rest.split_at(rest.find('(')?),
        };
        let field = field.strip_prefix('(')?.strip_suffix(')')?;
        let (r, c) = pair(size, ',')?;
        let mut cs = field.chars();
        return cs.next().filter(|_| cs.next().is_none()).map(|f| (f, r, c));
    }
    let field = t.chars().next().filter(|c| "ℝℚℤℕℂ".contains(*c))?;
    let size = t[field.len_utf8()..].strip_prefix("^(")?.strip_suffix(')')?;
    size.contains('×').then(|| pair(size, '×')).flatten().map(|(r, c)| (field, r, c))
}

/// 括弧の外の `marks` の場所
fn outside(cs: &[char], marks: &[char]) -> Vec<usize> {
    let mut depth = 0i32;
    let mut out = Vec::new();
    for (k, c) in cs.iter().enumerate() {
        match c {
            '(' | '[' | '⟦' | '⦃' | '{' => depth += 1,
            ')' | ']' | '⟧' | '⦄' | '}' => depth -= 1,
            c if depth == 0 && marks.contains(c) => out.push(k),
            _ => {}
        }
    }
    out
}

const JOINS: &[char] = &['⇔', '⇒', '∧', '∨', '¬', '⊻'];

/// $\{0\}$ か
fn null(t: &str) -> bool {
    let t: String = t.chars().filter(|c| *c != ' ').collect();
    matches!(t.as_str(), "@fracpart(0)" | "@fracpart({vec_0})" | "⦃0⦄" | "⦃{vec_0}⦄" | "@fracpart((0,0))" | "@fracpart((0,0,0))" | "@fracpart(O)")
}

/// 数の空間 $\mathbb R^m$ の m
fn numbers(t: &str) -> Option<usize> {
    let t: String = t.chars().filter(|c| *c != ' ').collect();
    if t == "ℝ" {
        return Some(1);
    }
    if !t.is_empty() && t.split('×').all(|p| p == "[-∞,∞]") {
        return Some(t.split('×').count());
    }
    t.strip_prefix("ℝ^(").and_then(|t| t.strip_suffix(')')).or_else(|| t.strip_prefix("ℝ^")).and_then(|n| n.parse().ok())
}

impl World<'_> {
    /// 直した文。直す所が無ければ None
    pub(super) fn compound(&self, line: &str) -> Option<String> {
        let joined = line.contains(JOINS) || line.contains("@forall(") || line.contains("@exists(");
        let ours = ["@ker", "Im", "@span", "{polys}"].iter().any(|w| line.contains(w)) || integral(line) || line.contains("{invertible}");
        if !joined || !ours || line.contains(":⇔") || line.contains("⊕_(") || super::definition(line).is_some() {
            return None;
        }
        let mut changed = false;
        let out = self.pieces(line, &mut Vec::new(), &mut changed);
        changed.then_some(out)
    }

    fn pieces(&self, text: &str, bound: &mut Bound, changed: &mut bool) -> String {
        let cs: Vec<char> = text.chars().collect();
        let part = |a: usize, b: usize| cs[a..b].iter().collect::<String>();
        let first = cs.iter().position(|c| *c != ' ').unwrap_or(cs.len());
        // 量化は、右の終わりまで掛かる
        for q in ["@forall(", "@exists("] {
            if !part(first, cs.len()).starts_with(q) {
                continue;
            }
            let open = first + q.chars().count() - 1;
            let Some(end) = matching(&cs, open) else { return text.into() };
            let head = part(open + 1, end);
            let name = head.split(['∈', ',']).next().unwrap_or("").trim().to_string();
            bound.push((crate::views::unwritten(&name), head.split_once('∈').and_then(|(_, s)| matrices(s)).map(|(_, r, c)| (r, c))));
            let rest = self.pieces(&part(end + 1, cs.len()), bound, changed);
            bound.pop();
            return format!("{}{rest}", part(0, end + 1));
        }
        // つなぐ記号で切る。量化の後ろは、その量化のもの
        let mut out = String::new();
        let mut from = 0;
        for at in outside(&cs, JOINS) {
            let here = part(from, at);
            if here.trim_start().starts_with("@forall(") || here.trim_start().starts_with("@exists(") {
                return format!("{out}{}", self.pieces(&part(from, cs.len()), bound, changed));
            }
            out.push_str(&self.piece(&here, bound, changed));
            out.push(cs[at]);
            from = at + 1;
        }
        let last = part(from, cs.len());
        let quantified = last.trim_start().starts_with("@forall(") || last.trim_start().starts_with("@exists(");
        out.push_str(&if quantified { self.pieces(&last, bound, changed) } else { self.piece(&last, bound, changed) });
        out
    }

    /// つなぐ記号の無い 1 つの文（全体を囲む括弧の中は、また切る）
    fn piece(&self, text: &str, bound: &mut Bound, changed: &mut bool) -> String {
        let t = text.trim();
        let cs: Vec<char> = t.chars().collect();
        if cs.first() == Some(&'(') && matching(&cs, 0) == Some(cs.len() - 1) {
            let inner: String = cs[1..cs.len() - 1].iter().collect();
            return format!("({})", self.pieces(&inner, bound, changed));
        }
        match self.atom(t, bound) {
            Some(new) => {
                *changed = true;
                format!(" {new} ")
            }
            None => text.into(),
        }
    }

    /// 行列の式の大きさ
    fn shape(&self, text: &str, bound: &Bound) -> Option<(usize, usize)> {
        let e = self.parse(text, &Default::default())?;
        let zero = |r: usize, c: usize| Expr::Matrix { rows: r, cols: c, items: (0..r * c).map(|k| Expr::Num(f64::from(u8::from(k / c == k % c)))).collect() };
        let e = e.rewrite(&|x| match x {
            Expr::Var(n) => bound.iter().rev().find(|b| b.0 == *n).and_then(|b| b.1).map(|(r, c)| zero(r, c)),
            _ => None,
        });
        crate::expand::isolated(|| {
            let _defs = crate::expand::install(crate::expand::Defs::parse(&self.lines.join("\n"), self.params));
            crate::expand::matrix_value(&e, self.params).ok()?.map(|(r, c, _)| (r, c))
        })
    }

    fn atom(&self, t: &str, bound: &Bound) -> Option<String> {
        let cs: Vec<char> = t.chars().collect();
        // 「A は可逆」は、正方行列で det A ≠ 0
        if let Some(m) = t.strip_prefix("{invertible}") {
            let m = m.trim();
            let whole = m.starts_with('(') && matching(&m.chars().collect::<Vec<_>>(), 0) == Some(m.chars().count() - 1);
            let (r, c) = self.shape(m, bound).filter(|_| whole)?;
            return Some(if r == c { format!("(@det{m}≠0)") } else { NO.into() });
        }
        let marks = outside(&cs, &['=', '≠', '∈', '∉', '⊆', '⊂', '⊊', '⊇', '<', '>', '≤', '≥']);
        let &[at] = marks.as_slice() else { return None };
        let side = |a: usize, b: usize| tidy(&cs[a..b].iter().collect::<String>());
        let (l, r) = (side(0, at), side(at + 1, cs.len()));
        // 整数・有理数の行列
        if let ('∈' | '∉', Some((field @ ('ℤ' | 'ℚ'), rows, cols))) = (cs[at], matrices(&r)) {
            let size = self.shape(&l, bound)?;
            let inside = if size != (rows, cols) {
                NO.to_string()
            } else {
                let one = |i: usize, j: usize| format!("(@submat(({l}),{},{})∈{field})", i + 1, j + 1);
                (0..rows * cols).map(|k| one(k / cols, k % cols)).collect::<Vec<_>>().join("∧")
            };
            return Some(if cs[at] == '∈' { format!("({inside})") } else { format!("(¬({inside}))") });
        }
        if let '=' | '≠' = cs[at] {
            for (a, b) in [(&l, &r), (&r, &l)] {
                if let Some(m) = a.strip_prefix("@ker").filter(|_| null(b)) {
                    // 写像 T の核は、下で空間として
                    if self.uses_map(m) {
                        break;
                    }
                    self.shape(m, bound)?;
                    return Some(format!("@dim(@ker({})){}0", m.trim(), cs[at]));
                }
                if let Some((m, n)) = a.strip_prefix("Im").zip(numbers(b)) {
                    if self.uses_map(m) {
                        break;
                    }
                    let (rows, _) = self.shape(m, bound)?;
                    return Some(if rows == n { format!("@rank({}){}{n}", m.trim(), cs[at]) } else if cs[at] == '=' { NO.into() } else { YES.into() });
                }
            }
        }
        // ほかの空間の文: 量化の変数が無ければ、真偽が決まる
        let used = super::words(t);
        if bound.iter().any(|b| used.contains(&b.0)) || !(self.strict(t) || l.starts_with("Im") || r.starts_with("Im")) {
            return None;
        }
        let kind = self.row(t).ok()??.kind;
        if kind.contains("（真）") { Some(YES.into()) } else if kind.contains("（偽）") { Some(NO.into()) } else { None }
    }
}

/// 成分が整数・有理数の行列の全体への所属があるか
pub(crate) fn integral(line: &str) -> bool {
    ["∈", "∉"].iter().any(|m| {
        line.split(m).skip(1).any(|r| {
            let r = r.trim_start();
            r.starts_with("ℤ^(") || r.starts_with("ℚ^(") || r.starts_with("M_") && r.split(['∧', '∨', '⇒', '⇔', ' ']).next().is_some_and(|t| t.contains("(ℤ)") || t.contains("(ℚ)"))
        })
    })
}
