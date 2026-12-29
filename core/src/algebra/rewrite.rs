//! 行の文の中の、代数の書き方を読む: `x∧_(K)y`・`x<=_(K)y`・`[φ]_K`（`@class([φ],K)`）・`K⊨φ`・`φ,ψ⊨_(K)χ`・`∀a∈K`・`x⋆y`。
//!
//! - 読んだ形は [`Ast`]。元の文の字はそのまま持つので、代数の書き方の無い所は 1 字も変わらない
//! - 演算の強さは、値の ∧・∨（`value_logic::rewrite::LEVELS`）と同じ。添字つきの演算は、関係（=・≤）より強い
//! - 数の代数は、隠れた関数の呼び出しに直す（[`World::render`]）: `x∧_(K)y` → `{Kǀand}(x,y)`。部分集合の代数は集合の式 `(x)∩(y)` に。
//!   札・組・演算表の代数は、行の全体を番号の表で調べる（[`super::eval`]）

use std::cell::RefCell;
use std::collections::BTreeSet;

use super::read::{parens, Form, OpDef, Role};
use super::{hidden, Flavor, Later, Shape, Short, Source, World};
use crate::functions::Func;
use crate::parser::{tokenize, Constant, Rel, Tok, Token};
use crate::value_logic::rewrite::{brackets, LEVELS};
use crate::views::{split_args, written};

/// 関係の記号
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Sign {
    Eq,
    Ne,
    Le,
    Ge,
    Lt,
    Gt,
    In,
    NotIn,
    /// 代数の外の関係（文のまま）
    Other,
}

/// 読んだ文
#[derive(Debug, Clone, PartialEq)]
pub(crate) enum Ast {
    /// 元の文のまま
    Text(String),
    /// 文字 1 つ（名前・元の文）
    Name(String, String),
    /// 並び
    Seq(Vec<Ast>),
    /// 括弧の中（開き・中身と後ろの区切り・閉じ）
    Group(String, Vec<(Ast, String)>, String),
    /// 代数の演算
    Op(String, Role, Vec<Ast>),
    /// 代数の 0・1
    Const(String, bool),
    /// 構造の短い書き方（単位元・位数・剰余類・球など）
    Short(String, Short, Vec<Ast>),
    /// 代数の台（∈ の右などに書いた K）
    Set(String),
    /// 原子の全部 `{atoms}(K)`
    Atoms(String),
    /// 代数の順序で最大（`true`）・最小の元 `max⦃z∣…<=_(K)…⦄`・`@choicemax(K)⦃z∣…⦄`: 代数・最大か・動く文字・条件
    Best(String, bool, String, Box<Ast>),
    /// 演算の行で決めた記号（x⋆y）
    Star(char, Box<Ast>, Box<Ast>),
    /// 関係の連鎖（記号・代数の名前・元の文）
    Rel(Vec<Ast>, Vec<(Sign, Option<String>, String)>),
    Logic(char, Box<Ast>, Box<Ast>),
    Not(Box<Ast>),
    /// ∀・∃（命令の名前・頭の括弧・中身）
    Quant(String, Box<Ast>, Box<Ast>),
    /// 妥当・帰結
    Models(String, Vec<Ast>, Box<Ast>),
}

pub(super) struct Reader<'a> {
    chars: Vec<char>,
    toks: Vec<Token>,
    close: Vec<usize>,
    world: &'a World,
    /// 出てきた代数
    pub used: RefCell<BTreeSet<String>>,
    /// 代数の書き方・決めた記号があった
    pub hit: std::cell::Cell<bool>,
    /// この文が文字として使う名前 `⦃F⊆K∣…⦄`（同じ名前の代数があっても、その代数とは読まない）
    bound: Vec<String>,
    /// 個数の中の集合を、先に書き直したか（残りは数の式）
    pub counted: bool,
}

type Read<T> = Result<T, String>;

fn sym(t: &Tok) -> Option<char> {
    if let Tok::Sym(c) = t { Some(*c) } else { None }
}

/// べきで重ねる演算
fn role_of_power(s: &Source) -> Role {
    if s.shape == Shape::Two { Role::Or } else { Role::And }
}

const QUANTIFIERS: [&str; 3] = ["exists", "forall", "unique"];
/// 代数の名前をそのまま受け取る命令（BA5・BA6）
const TAKES: [&str; 8] = ["hasse", "atoms", "gen", "ideals", "filters", "ultrafilters", "transitions", "table"];

/// 個数 `{count} (⦃F⊆K∣…⦄)`・`abs(⦃…⦄)` の中の集合を、先に書き直した文と、使った代数（個数の命令 `@setcount` は、中の文を隠して運ぶため）
fn counted_sets(text: &str, world: &World) -> Option<(String, Vec<String>)> {
    let mut out = String::new();
    let mut rest = text;
    let mut used = Vec::new();
    while let Some((at, head)) = ["abs(", "{count}"].iter().filter_map(|h| Some((rest.find(h)?, *h))).min() {
        let open = at + head.len() - usize::from(head == "abs(");
        let group = rest[open..].trim_start();
        let start = rest.len() - group.len();
        let set = group.starts_with('(').then(|| crate::views::set_of_sets::matching(group)).flatten().map(|end| (group[1..end].trim(), end));
        let made = set.filter(|s| crate::views::set_of_sets::braced(s.0).is_some()).and_then(|(inner, end)| {
            let r = Reader::new(inner, world)?;
            let a = r.whole().ok()?;
            let text = r.hit.get().then(|| world.render(&a).ok()).flatten()?;
            used.extend(r.used.borrow().iter().cloned());
            Some((text, start + end))
        });
        match made {
            Some((t, end)) => {
                out.push_str(&format!("{}({t})", &rest[..start]));
                rest = &rest[end + 1..];
            }
            None => {
                out.push_str(&rest[..at + head.len()]);
                rest = &rest[at + head.len()..];
            }
        }
    }
    out.push_str(rest);
    (!used.is_empty()).then_some((out, used))
}

impl<'a> Reader<'a> {
    pub fn new(text: &str, world: &'a World) -> Option<Reader<'a>> {
        let inner = counted_sets(text, world);
        let (text, used) = inner.as_ref().map_or((text, Vec::new()), |i| (i.0.as_str(), i.1.clone()));
        let counted = crate::views::set_of_sets::counted(text);
        let text = counted.as_deref().unwrap_or(text);
        let toks = tokenize(text).ok()?;
        let close = brackets(&toks)?;
        let bound = toks.windows(3).filter_map(|w| match (&w[0].tok, &w[1].tok, &w[2].tok) {
            (Tok::Sym('⦃'), Tok::Var(v), Tok::Sym('⊆' | '⊂' | '∈')) => Some(v.clone()),
            _ => None,
        });
        Some(Reader { bound: bound.collect(), counted: inner.is_some(), chars: text.chars().collect(), toks, close, world, hit: std::cell::Cell::new(!used.is_empty()), used: RefCell::new(used.into_iter().collect()) })
    }

    pub fn whole(&self) -> Read<Ast> {
        self.item(0, self.toks.len() - 1, None)
    }

    /// 行の全体を、代数 `k` の中の文と読む（⊨ の右と同じ）
    pub fn inside(&self, k: &str) -> Read<Ast> {
        self.statement(0, self.toks.len() - 1, Some(k))
    }

    fn text(&self, a: usize, b: usize) -> String {
        self.chars[self.toks[a].pos..self.toks[b].pos].iter().collect()
    }

    fn tok(&self, k: usize) -> &Tok {
        &self.toks[k.min(self.toks.len() - 1)].tok
    }

    fn opens(&self, k: usize) -> bool {
        self.close[k] > k
    }

    /// 括弧の外の字句の番号
    fn outside(&self, a: usize, b: usize) -> Vec<usize> {
        let mut out = Vec::new();
        let mut k = a;
        while k < b {
            out.push(k);
            k = if self.opens(k) { self.close[k] + 1 } else { k + 1 };
        }
        out
    }

    /// 字句 `k` に付いた代数の添字 `_(K)`: 名前と、その後ろの字句。代数の名前でない添字は Err
    fn index(&self, k: usize) -> Read<Option<(String, usize)>> {
        if *self.tok(k + 1) != Tok::Sub || *self.tok(k + 2) != Tok::LParen {
            return Ok(None);
        }
        let end = self.close[k + 2];
        let (Tok::Var(n), true) = (self.tok(k + 3), end == k + 4) else {
            return Err(format!("{} の添字 {} は、代数の名前にしてください", self.text(k, k + 1).trim(), self.text(k + 3, end).trim()));
        };
        self.named(n)?;
        Ok(Some((n.clone(), end + 1)))
    }

    /// 代数の名前を使う
    fn named(&self, n: &str) -> Read<()> {
        self.hit.set(true);
        self.used.borrow_mut().insert(n.to_string());
        self.world.source(n).map(|_| ())
    }

    fn is_algebra(&self, n: &str) -> bool {
        self.world.is_name(n) && !self.bound.iter().any(|b| b == n)
    }

    /// 括弧の中身（区切りで分ける）
    fn items(&self, a: usize, b: usize, k: Option<&str>) -> Read<Vec<(Ast, String)>> {
        if self.outside(a, b).iter().any(|&j| matches!(self.tok(j), Tok::Sym('⊨' | '⊭'))) {
            return Ok(vec![(self.item(a, b, k)?, String::new())]);
        }
        let cuts: Vec<usize> = self.outside(a, b).into_iter().filter(|&j| matches!(self.tok(j), Tok::Comma | Tok::Semi | Tok::Sym('∣' | '↦'))).chain([b]).collect();
        let mut out = Vec::new();
        let mut from = a;
        for c in cuts {
            let part = if from < c { self.statement(from, c, k)? } else { Ast::Text(String::new()) };
            out.push((part, if c < b { self.text(c, c + 1) } else { String::new() }));
            from = c + 1;
        }
        Ok(out)
    }

    /// 1 つの文（妥当・帰結の行か、ふつうの文）。`k` は ⊨・[φ]_K の中で読んでいる代数
    fn item(&self, a: usize, b: usize, k: Option<&str>) -> Read<Ast> {
        let marks: Vec<usize> = self.outside(a, b).into_iter().filter(|&j| matches!(self.tok(j), Tok::Sym('⊨' | '⊭'))).collect();
        match marks[..] {
            [] => {
                let mut items = self.items(a, b, k)?;
                Ok(if items.len() == 1 { items.remove(0).0 } else { Ast::Group(String::new(), items, String::new()) })
            }
            [m] => {
                self.hit.set(true);
                let (name, from) = match self.index(m)? {
                    Some((n, next)) => (n, next),
                    None => match (self.tok(a), m == a + 1) {
                        (Tok::Var(n), true) if self.is_algebra(n) || self.world.missing(n) => {
                            self.named(n)?;
                            (n.clone(), m + 1)
                        }
                        _ => return Err("どの代数で調べるかを書いてください（K ⊨ φ か、φ ⊨_K ψ）".into()),
                    },
                };
                let given = if *self.tok(m + 1) == Tok::Sub && m > a { self.items(a, m, Some(&name))?.into_iter().map(|i| i.0).collect() } else { Vec::new() };
                if from >= b {
                    return Err("⊨ の右に、調べる式を書いてください".into());
                }
                if self.outside(from, b).iter().any(|&j| matches!(self.tok(j), Tok::Comma | Tok::Semi)) {
                    return Err("⊨ の右には、式を 1 つだけ書いてください".into());
                }
                let out = Ast::Models(name.clone(), given, Box::new(self.statement(from, b, Some(&name))?));
                Ok(if *self.tok(m) == Tok::Sym('⊭') { Ast::Not(Box::new(out)) } else { out })
            }
            _ => Err("⊨ を 2 つ以上使うときは、(K ⊨ φ) のように 1 つずつ括弧で囲んでください".into()),
        }
    }

    /// `j` が関係の記号か
    fn sign(&self, j: usize) -> Option<Sign> {
        Some(match self.tok(j) {
            Tok::Rel(Rel::Eq) => Sign::Eq,
            Tok::Rel(Rel::Le) => Sign::Le,
            Tok::Rel(Rel::Ge) => Sign::Ge,
            Tok::Rel(Rel::Lt) => Sign::Lt,
            Tok::Rel(Rel::Gt) => Sign::Gt,
            Tok::Sym('≠') => Sign::Ne,
            Tok::Sym('∈') => Sign::In,
            Tok::Sym('∉') => Sign::NotIn,
            Tok::Sym('⊂' | '⊆' | '⊊' | '⊃' | '⊇' | '⊋' | '⊄' | '⊈' | '⊅' | '⊉' | '∋' | '∼' | '≼' | '≺' | '≽' | '≻' | '≈') => Sign::Other,
            _ => return None,
        })
    }

    /// 論理の記号で組んだ文
    fn statement(&self, a: usize, b: usize, k: Option<&str>) -> Read<Ast> {
        let out = self.outside(a, b);
        let stop = out.iter().copied().find(|&j| matches!(self.tok(j), Tok::Op(n) if QUANTIFIERS.contains(&n.as_str()))).unwrap_or(b);
        for level in LEVELS {
            let cuts: Vec<usize> = out
                .iter()
                .copied()
                .filter(|&j| j < stop && sym(self.tok(j)).is_some_and(|c| level.contains(c)) && *self.tok(j + 1) != Tok::Sub)
                // ⊨ の中では、両側に関係のある記号だけが、文をつなぐ（ほかは代数の演算）
                .filter(|&j| k.is_none() || out.iter().any(|&i| i < j && self.sign(i).is_some()) && out.iter().any(|&i| i > j && self.sign(i).is_some()))
                .collect();
            if cuts.is_empty() {
                continue;
            }
            let c = |j: usize| sym(self.tok(j)).unwrap_or(' ');
            // ⇒ は右から、ほかは左から
            if level.contains('⇒') {
                let j = cuts[0];
                return Ok(Ast::Logic(c(j), Box::new(self.statement(a, j, k)?), Box::new(self.statement(j + 1, b, k)?)));
            }
            let j = cuts[cuts.len() - 1];
            return Ok(Ast::Logic(c(j), Box::new(self.statement(a, j, k)?), Box::new(self.statement(j + 1, b, k)?)));
        }
        if a >= b {
            return Err("∧・∨・¬ などの相手の式が書かれていません".into());
        }
        if stop == a {
            let Tok::Op(name) = self.tok(a) else { unreachable!() };
            if *self.tok(a + 1) != Tok::LParen {
                return Ok(Ast::Text(self.text(a, b)));
            }
            let end = self.close[a + 1];
            let head = Ast::Group(self.text(a + 1, a + 2), self.items(a + 2, end, k)?, self.text(end, end + 1));
            let body = if end + 1 < b { self.statement(end + 1, b, k)? } else { Ast::Text(String::new()) };
            return Ok(Ast::Quant(name.clone(), Box::new(head), Box::new(body)));
        }
        let related = out.iter().any(|&j| self.sign(j).is_some());
        if *self.tok(a) == Tok::Sym('¬') && *self.tok(a + 1) != Tok::Sub && k.is_none() {
            return Ok(Ast::Not(Box::new(self.statement(a + 1, b, k)?)));
        }
        if !related {
            return self.term(a, b, k);
        }
        let mut sides = Vec::new();
        let mut signs = Vec::new();
        let mut from = a;
        for j in out {
            let Some(s) = self.sign(j) else { continue };
            sides.push(self.term(from, j, k)?);
            let index = if matches!(s, Sign::Le | Sign::Ge | Sign::Lt | Sign::Gt | Sign::Eq | Sign::Ne) { self.index(j)? } else { None };
            let next = index.as_ref().map_or(j + 1, |i| i.1);
            // ⊨ の中の ≤ は、代数の順序
            let of = index.map(|i| i.0).or_else(|| k.map(String::from));
            signs.push((s, of, self.text(j, next)));
            from = next;
        }
        sides.push(self.term(from, b, k)?);
        Ok(Ast::Rel(sides, signs))
    }

    /// 代数の演算で組んだ式
    fn term(&self, a: usize, b: usize, k: Option<&str>) -> Read<Ast> {
        if a >= b {
            return Err("∧・∨・¬・≤ などの相手の式が書かれていません".into());
        }
        let out = self.outside(a, b);
        // この字句が、今の段の演算か: 代数の名前と、後ろの字句
        let operator = |j: usize| -> Read<Option<(String, usize)>> {
            if let Some(i) = self.index(j)? {
                return Ok(Some(i));
            }
            let lattice = matches!(self.tok(j), Tok::Sym('⊓' | '⊔'));
            Ok(k.filter(|_| !lattice || !self.world.stars.contains_key(&sym(self.tok(j)).unwrap_or(' '))).map(|k| (k.to_string(), j + 1)))
        };
        for level in ["⇔", "⇒⇐", "∨⊔", "⊕", "∧⊓"] {
            let mut cuts = Vec::new();
            for &j in &out {
                if let Some(c) = sym(self.tok(j)).filter(|c| level.contains(*c)) {
                    if let Some((n, next)) = operator(j)? {
                        cuts.push((j, c, Some(n), next));
                    } else if matches!(c, '⊓' | '⊔') {
                        if !self.world.stars.contains_key(&c) {
                            return Err(format!("{c} の定義の行（x {c} y = …）がありません"));
                        }
                        cuts.push((j, c, None, j + 1));
                    }
                }
            }
            let right = level.contains('⇒');
            let Some((j, c, n, next)) = (if right { cuts.first() } else { cuts.last() }).cloned() else { continue };
            let (l, r) = (self.term(a, j, k)?, self.term(next, b, k)?);
            let Some(n) = n else {
                self.hit.set(true);
                return Ok(Ast::Star(c, Box::new(l), Box::new(r)));
            };
            let op = |role, v| Ast::Op(n.clone(), role, v);
            let not = |x: Ast| Ast::Op(n.clone(), Role::Not, vec![x]);
            return Ok(match c {
                '⇔' => op(Role::And, vec![op(Role::Imp, vec![l.clone(), r.clone()]), op(Role::Imp, vec![r, l])]),
                '⇐' => op(Role::Imp, vec![r, l]),
                '⊕' => op(Role::Or, vec![op(Role::And, vec![l.clone(), not(r.clone())]), op(Role::And, vec![not(l), r])]),
                _ => op(Role::of(c).unwrap_or(Role::And), vec![l, r]),
            });
        }
        // a +_G b（ふつうの和と同じ強さ）
        let sum = out.iter().rev().filter(|&&j| *self.tok(j) == Tok::Plus && *self.tok(j + 1) == Tok::Sub).find_map(|&j| self.index(j).transpose().map(|i| (j, i)));
        if let Some((j, i)) = sum {
            let (n, next) = i?;
            return self.operated(&n, '+', self.term(a, j, k)?, self.term(next, b, k)?);
        }
        if *self.tok(a) == Tok::Sym('¬') {
            if let Some((n, next)) = operator(a)? {
                return Ok(Ast::Op(n, Role::Not, vec![self.term(next, b, k)?]));
            }
        }
        if let Some(s) = k.and_then(|k| self.world.source(k).ok()).filter(|s| matches!(s.shape, Shape::One | Shape::Two)) {
            return self.sum(a, b, &s);
        }
        self.star(a, b, k)
    }

    /// ⊨ の中の、群・環などの式の和 $x+y$・$x-y$・$-x$: どれも構造 `s` の演算で読む（数の和ではない）
    fn sum(&self, a: usize, b: usize, s: &Source) -> Read<Ast> {
        let k = s.name.as_str();
        if a >= b {
            return Err(format!("{k} ⊨ … の中の演算の、相手の式が書かれていません"));
        }
        let cut = self.outside(a, b).into_iter().rev().find(|&j| matches!(self.tok(j), Tok::Plus | Tok::Minus) && *self.tok(j + 1) != Tok::Sub && (j == a || self.ends(j - 1)));
        let Some(j) = cut else { return self.product(a, b, s) };
        let minus = *self.tok(j) == Tok::Minus;
        let own = s.shape == Shape::One && s.ops.get(&Role::And) == Some(&OpDef::Sign('-'));
        if s.shape == Shape::One && !s.additive() && !(own && minus && j > a) {
            return Err(format!("{k} の演算は {} ではないので、{k} ⊨ … の中では x ⋆ y と書いてください（逆元は x^(−1)）", if minus { "−" } else { "+" }));
        }
        let right = self.product(j + 1, b, s)?;
        let right = match (minus && !own, s.shape) {
            (false, _) => right,
            (true, Shape::One) => Ast::Short(k.into(), Short::Inverse, vec![right]),
            _ => return Err(format!("環 {k} の ⊨ の中の差は読めません（x − y = z なら x = z + y と書いてください）")),
        };
        Ok(if j == a { right } else { Ast::Op(k.into(), Role::And, vec![self.sum(a, j, s)?, right]) })
    }

    /// 字句 `j` が、式の終わりになれるか（後ろの − が、符号でなく差になる）
    fn ends(&self, j: usize) -> bool {
        matches!(self.tok(j), Tok::Num(_) | Tok::Var(_) | Tok::Const(_) | Tok::RParen)
    }

    /// ⊨ の中の、構造の積 $x\star y$・$xy$・$x^2$・$3x$
    fn product(&self, a: usize, b: usize, s: &Source) -> Read<Ast> {
        let k = s.name.as_str();
        let sign = |j: usize| match self.tok(j) {
            Tok::Star => Some('·'),
            Tok::Cross => Some('×'),
            Tok::Compose => Some('∘'),
            Tok::Sym(c) if crate::operations::is_star(*c) => Some(*c),
            _ => None,
        };
        let role = role_of_power(s);
        // 因子: 前の記号（と、添字の構造の名前）・始まり・終わり
        type By = Option<(char, Option<String>)>;
        let mut parts: Vec<(By, usize, usize)> = Vec::new();
        let mut by: By = None;
        let mut j = a;
        while j < b {
            if let Some(c) = sign(j) {
                if by.is_some() || parts.is_empty() {
                    return Err(format!("{c} の両側に式を書いてください"));
                }
                let of = self.index(j)?;
                j = of.as_ref().map_or(j + 1, |o| o.1);
                by = Some((c, of.map(|o| o.0)));
                continue;
            }
            let mut end = self.atom(j, b).ok_or_else(|| format!("{k} ⊨ … の中の {} は読めません（{k} の演算と元だけで書いてください）", self.text(j, b).trim()))?;
            if end < b && *self.tok(end) == Tok::Caret {
                end = self.atom(end + 1 + usize::from(*self.tok(end + 1) == Tok::Minus), b).ok_or("べきの指数を書いてください")?;
            }
            parts.push((by.take(), j, end));
            j = end;
        }
        if by.is_some() || parts.is_empty() {
            return Err(format!("{k} ⊨ … の中の演算の、相手の式が書かれていません"));
        }
        let mut out: Option<Ast> = None;
        // 前の因子が整数なら、その数だけ足す 3x = x + x + x
        let mut times: Option<u32> = None;
        for (by, from, to) in parts {
            let next = self.power(from, to, s)?;
            let plain = by.as_ref().is_none_or(|b| b.1.is_none() && b.0 == '·');
            if let (Some(n), true) = (times.take(), plain && (s.shape == Shape::Two || s.additive())) {
                out = Some(self.repeated(n, next, Role::And, s)?);
                continue;
            }
            let Some(left) = out.take() else {
                if let (Tok::Num(v), true) = (self.tok(from), to == from + 1) {
                    times = (v.fract() == 0.0 && (0.0..1e6).contains(v)).then_some(*v as u32);
                }
                out = Some(next);
                continue;
            };
            out = Some(match by {
                Some((c, Some(n))) => self.operated(&n, c, left, next)?,
                // ほかの行で決めた記号で、この構造の演算でないもの
                Some((c, None)) if self.world.stars.contains_key(&c) && s.sign != Some(c) && s.ops.get(&role) != Some(&OpDef::Sign(c)) => {
                    self.hit.set(true);
                    Ast::Star(c, Box::new(left), Box::new(next))
                }
                None | Some(('·' | '×', None)) if s.additive() => return Err(format!("{k} の演算は + なので、{k} ⊨ … の中では x + y と書いてください")),
                _ => Ast::Op(k.into(), role, vec![left, next]),
            });
        }
        out.ok_or_else(|| "式がありません".into())
    }

    /// 構造の式の、いちばん小さい切れ端の終わり: 数・文字（添字つき）・関数の呼び出し・括弧
    fn atom(&self, j: usize, b: usize) -> Option<usize> {
        let index = |j: usize| if *self.tok(j) != Tok::Sub { j } else if self.opens(j + 1) { self.close[j + 1] + 1 } else { j + 2 };
        let end = match self.tok(j) {
            _ if j >= b => return None,
            Tok::Sym('⊤' | '⊥') => j + 1,
            Tok::Num(_) | Tok::Const(_) => index(j + 1),
            Tok::Var(v) => {
                let end = index(j + 1);
                let call = self.world.names.contains(v) || self.short(j).is_ok_and(|s| s.is_some_and(|s| s.0 != Short::Unit));
                if call && *self.tok(end) == Tok::LParen { self.close[end] + 1 } else { end }
            }
            Tok::Func(_) if *self.tok(j + 1) == Tok::LParen => self.close[j + 1] + 1,
            Tok::LParen => self.close[j] + 1,
            _ => return None,
        };
        (end <= b).then_some(end)
    }

    /// 因子 1 つ: 元・文字・括弧と、そのべき
    fn power(&self, a: usize, b: usize, s: &Source) -> Read<Ast> {
        let k = s.name.as_str();
        let unit = || Ast::Short(k.into(), Short::Unit, Vec::new());
        let Some(j) = self.outside(a, b).into_iter().find(|&j| *self.tok(j) == Tok::Caret) else {
            let text = self.text(a, b);
            // 台に書いた元は、そのまま
            let listed = matches!(s.carrier.as_ref().map(|c| &c.form), Some(Form::Listed(v)) if v.iter().any(|e| e.trim() == text.trim()));
            return Ok(match self.tok(a) {
                Tok::Num(_) | Tok::Const(_) if b == a + 1 && listed => Ast::Text(text),
                Tok::Const(crate::parser::Constant::E) if b == a + 1 && s.shape == Shape::One => unit(),
                Tok::Num(v) if b == a + 1 && !(s.shape == Shape::Two && (*v == 0.0 && s.zero.is_some() || *v == 1.0 && s.one.is_some())) => match self.world.flavor(s) {
                    // 札の群の 1（足し算なら 0）は、単位元
                    Flavor::Table if s.shape == Shape::One && *v == f64::from(u8::from(!s.additive())) => unit(),
                    _ => Ast::Text(text),
                },
                _ => self.chunk(a, b, Some(k))?,
            });
        };
        let wrapped = self.opens(j + 1);
        let from = j + 1 + usize::from(wrapped);
        let minus = *self.tok(from) == Tok::Minus;
        let at = from + usize::from(minus);
        let n = match self.tok(at) {
            Tok::Num(v) if v.fract() == 0.0 && *v < 1e6 && at + 1 + usize::from(wrapped) == b => *v as u32,
            _ => return Err(format!("{k} ⊨ … の中のべきの指数は、整数で書いてください")),
        };
        if s.additive() {
            return Err(format!("{k} の演算は + なので、{k} ⊨ … の中では、べきでなく {n}x と書いてください"));
        }
        let mut base = self.power(a, j, s)?;
        if minus {
            if s.shape != Shape::One {
                return Err(format!("環 {k} の ⊨ の中では、逆元のべきは読めません（xy = 1 の形で書いてください）"));
            }
            base = Ast::Short(k.into(), Short::Inverse, vec![base]);
        }
        self.repeated(n, base, role_of_power(s), s)
    }

    /// $x+x+\dots$・$xx\cdots$（`n` 個。まとめる順で値が変わる演算もあるので、いつも左から）
    fn repeated(&self, n: u32, x: Ast, role: Role, s: &Source) -> Read<Ast> {
        let k = s.name.as_str();
        match n {
            0 if s.shape == Shape::Two => Ok(Ast::Const(k.into(), role == Role::Or)),
            0 => Ok(Ast::Short(k.into(), Short::Unit, Vec::new())),
            1..=64 => Ok((1..n).fold(x.clone(), |out, _| Ast::Op(k.into(), role, vec![out, x.clone()]))),
            _ => Err(format!("{k} ⊨ … の中の回数 {n} は大きすぎます（64 まで）")),
        }
    }

    /// 構造の演算 $a\star_Gb$・$a+_Rb$・$a\cdot_Rb$ と、片側が集合の剰余類 $a\star_GH$
    fn operated(&self, n: &str, c: char, l: Ast, r: Ast) -> Read<Ast> {
        let s = self.world.source(n)?;
        let role = match (s.shape, c) {
            (Shape::One | Shape::Action, _) | (Shape::Two, '+') => Role::And,
            (Shape::Two, _) => Role::Or,
            _ => return Err(format!("{n} は演算 {c} の構造ではありません（{n} = (台, 演算) の行で決めてください）")),
        };
        if s.shape != Shape::Action {
            let sets = (self.world.is_set(&l), self.world.is_set(&r));
            if sets == (false, true) || sets == (true, false) {
                if s.shape == Shape::Two && role == Role::Or {
                    return Err(format!("剰余類は、{n} の和で a +_{n} H と書いてください"));
                }
                return Ok(Ast::Short(n.into(), Short::Coset(sets.0), if sets.0 { vec![r, l] } else { vec![l, r] }));
            }
        }
        Ok(Ast::Op(n.into(), role, vec![l, r]))
    }

    /// 短い書き方の頭 `{ord_G}`・`B_(X)`・`e_(G_1)`: 種類・構造の名前・後ろの字句
    fn short(&self, j: usize) -> Read<Option<(Short, String, usize)>> {
        let v = match self.tok(j) {
            Tok::Var(v) => v.clone(),
            Tok::Const(crate::parser::Constant::E) if *self.tok(j + 1) == Tok::Sub => "e".to_string(),
            _ => return Ok(None),
        };
        let v = &v;
        let (head, name, next) = match self.tok(j + 1) {
            Tok::Sub if *self.tok(j + 2) == Tok::LParen && self.close[j + 2] == j + 4 => match self.tok(j + 3) {
                Tok::Var(n) => (v.as_str(), n.clone(), j + 5),
                _ => return Ok(None),
            },
            _ => match v.rsplit_once('_') {
                Some((h, n)) if !n.is_empty() => (h, n.to_string(), j + 1),
                _ => return Ok(None),
            },
        };
        let short = match head {
            "e" => Short::Unit,
            "inv" => Short::Inverse,
            "ord" => Short::Order,
            "pow" => Short::Power,
            "gen" => Short::Span,
            "d" => Short::Distance,
            "B" => Short::Ball(false),
            "bar_B" => Short::Ball(true),
            _ => return Ok(None),
        };
        // その名前の行がほかにあれば、そちら
        if self.world.sources.get(&name).is_none_or(|s| s.as_ref().is_ok_and(|s| !fits(short, s.shape))) || self.world.names.contains(v) && *self.tok(j + 1) != Tok::Sub {
            return Ok(None);
        }
        self.named(&name)?;
        Ok(Some((short, name, next)))
    }

    /// 決めた記号 ⋆・⊗・⊞・⊠（積と同じ強さ）
    fn star(&self, a: usize, b: usize, k: Option<&str>) -> Read<Ast> {
        let out = self.outside(a, b);
        if let Some(c) = out.iter().find_map(|&j| sym(self.tok(j)).filter(|c| matches!(c, '⊞' | '⊠') && *self.tok(j + 1) != Tok::Sub && !self.world.stars.contains_key(c))) {
            return Err(format!("{c} の定義の行（x {c} y = …）がありません"));
        }
        if let Some(k) = k.filter(|_| out.iter().any(|&j| *self.tok(j) == Tok::Sym('⋆') && *self.tok(j + 1) != Tok::Sub) && !self.world.stars.contains_key(&'⋆')) {
            return Err(format!("⋆ が何の演算か決まっていません（x ⋆ y = … の行を足すか、{k} の演算 ∧・∨ で書いてください）"));
        }
        let found = |j: &usize| -> Option<(char, Read<Option<(String, usize)>>)> {
            let c = match self.tok(*j) {
                Tok::Star => '·',
                Tok::Sym(c) if crate::operations::is_star(*c) => *c,
                Tok::Cross => '×',
                _ => return None,
            };
            let indexed = *self.tok(*j + 1) == Tok::Sub;
            (indexed || self.world.stars.contains_key(&c)).then(|| (c, if indexed { self.index(*j) } else { Ok(None) }))
        };
        let Some((j, (c, of))) = out.iter().rev().find_map(|j| Some((*j, found(j)?))) else { return self.chunk(a, b, k) };
        let of = of?;
        let after = of.as_ref().map_or(j + 1, |o| o.1);
        self.hit.set(true);
        // 和・差の中では、記号の両側の項だけ
        let sum = |j: &usize| *j > a && matches!(self.tok(*j), Tok::Plus | Tok::Minus) && !matches!(self.tok(*j - 1), Tok::Star | Tok::Slash | Tok::Caret | Tok::Sym(_) | Tok::Plus | Tok::Minus);
        let from = out.iter().rev().filter(|i| **i < j).find(|i| sum(i)).map_or(a, |i| i + 1);
        let to = out.iter().filter(|i| **i > j).find(|i| sum(i)).copied().unwrap_or(b);
        if from >= j || after >= to {
            return Err(format!("{c} の両側に式を書いてください"));
        }
        let (l, r) = (self.star(from, j, k)?, self.chunk(after, to, k)?);
        let one = match of {
            Some((n, _)) => self.operated(&n, c, l, r)?,
            None => Ast::Star(c, Box::new(l), Box::new(r)),
        };
        let mut seq = Vec::new();
        if from > a {
            seq.push(self.star(a, from - 1, k)?);
            seq.push(Ast::Text(self.text(from - 1, from)));
        }
        seq.push(one);
        if to < b {
            seq.push(self.chunk(to, b, k)?);
        }
        Ok(if seq.len() == 1 { seq.remove(0) } else { Ast::Seq(seq) })
    }

    /// 字句 `j` から始まる、代数の順序での最大・最小 `max⦃z∣…⦄`（条件に ≤_K があるときだけ）・`@choicemax(K)⦃z∣…⦄` と、その後ろの字句
    fn best(&self, j: usize) -> Read<Option<(Ast, usize)>> {
        let (up, named, open) = match self.tok(j) {
            Tok::Func(f @ (Func::Max | Func::Min)) => (*f == Func::Max, None, j + 1),
            Tok::Op(o) if matches!(o.as_str(), "choicemax" | "choicemin") => match (self.tok(j + 2), *self.tok(j + 3) == Tok::RParen) {
                (Tok::Var(k), true) if self.is_algebra(k) => (o == "choicemax", Some(k.clone()), j + 4),
                _ => return Ok(None),
            },
            _ => return Ok(None),
        };
        // max({…}) の外の括弧
        let (mut a, mut b) = (open, self.toks.len());
        while a < self.toks.len() && self.opens(a) && *self.tok(a) == Tok::LParen && self.opens(a + 1) && self.close[a + 1] == self.close[a] - 1 {
            a += 1;
        }
        if *self.tok(a) != Tok::Sym('⦃') {
            return Ok(None);
        }
        b = b.min(self.close[a]);
        let (Tok::Var(z), Tok::Sym('∣')) = (self.tok(a + 1), self.tok(a + 2)) else {
            return if named.is_some() { Err("代数の順序での最大は、max_K {z ∈ D | 条件} の形で書いてください".into()) } else { Ok(None) };
        };
        let order = (a + 3..b).filter(|&i| matches!(self.sign(i), Some(Sign::Le | Sign::Ge | Sign::Lt | Sign::Gt))).find_map(|i| self.index(i).ok().flatten()).map(|i| i.0);
        let explicit = named.is_some();
        let Some(k) = named.or(order) else { return Ok(None) };
        self.named(&k)?;
        // 台が区間なら、番号の表が無いので、数の最大のまま
        if self.world.source(&k)?.carrier.as_ref().is_none_or(|c| matches!(c.form, Form::Infinite | Form::Opens)) {
            return if explicit { Err(format!("{k} の台の元を並べられないので、{k} の順序での最大の元を探せません")) } else { Ok(None) };
        }
        Ok(Some((Ast::Best(k, up, z.clone(), Box::new(self.statement(a + 3, b, None)?)), self.close[open] + 1)))
    }

    /// 演算の無い切れ端
    fn chunk(&self, a: usize, b: usize, k: Option<&str>) -> Read<Ast> {
        let mut seq = Vec::new();
        let mut j = a;
        while j < b {
            let next = j + 1;
            if let Some((best, end)) = self.best(j)? {
                seq.push(best);
                j = end;
                continue;
            }
            match self.tok(j) {
                Tok::Var(v) if v == "atoms" && *self.tok(next) == Tok::LParen && self.close[next] == j + 3 && matches!(self.tok(j + 2), Tok::Var(k) if self.is_algebra(k)) => {
                    let Tok::Var(k) = self.tok(j + 2) else { unreachable!() };
                    self.named(k)?;
                    seq.push(Ast::Atoms(k.clone()));
                    j += 4;
                    continue;
                }
                // [φ]_K・[[φ]]_K（同値類と同じ字）
                Tok::Op(o) if o == "class" && *self.tok(next) == Tok::LParen => {
                    let end = self.close[next];
                    let cut = self.outside(next + 1, end).into_iter().rev().find(|&i| *self.tok(i) == Tok::Comma);
                    if let Some((c, Tok::Var(n))) = cut.filter(|c| c + 2 == end).map(|c| (c, self.tok(c + 1))) {
                        if self.is_algebra(n) {
                            self.named(n)?;
                            let (mut x, mut y) = (next + 1, c);
                            if *self.tok(x) == Tok::LBracket && self.close[x] == y - 1 {
                                (x, y) = (x + 1, y - 1);
                            }
                            seq.push(Ast::Group("(".into(), vec![(self.statement(x, y, Some(n))?, String::new())], ")".into()));
                            j = end + 1;
                            continue;
                        }
                    }
                    seq.push(Ast::Text(self.text(j, next)));
                }
                // 1_K・0_K
                Tok::Num(v) if *self.tok(next) == Tok::Sub && (*v == 0.0 || *v == 1.0) => {
                    if let Some((n, end)) = self.index(j)? {
                        seq.push(Ast::Const(n, *v == 1.0));
                        j = end;
                        continue;
                    }
                }
                Tok::Num(v) if b == a + 1 && (*v == 0.0 || *v == 1.0) && k.is_some() => seq.push(Ast::Const(k.unwrap_or_default().into(), *v == 1.0)),
                Tok::Sym(c @ ('⊤' | '⊥')) if k.is_some() => seq.push(Ast::Const(k.unwrap_or_default().into(), *c == '⊤')),
                Tok::Sym(c @ ('∧' | '∨' | '¬' | '⇒' | '⊓' | '⊔')) if k.is_some() || *self.tok(next) == Tok::Sub => {
                    return Err(format!("{c} の前か後ろの書き方が読めません（式を括弧で囲んでください）"));
                }
                Tok::Var(_) | Tok::Const(_) if self.short(j)?.is_some() => {
                    let Some((short, n, next)) = self.short(j)? else { unreachable!() };
                    if short == Short::Unit {
                        seq.push(Ast::Short(n, short, Vec::new()));
                        j = next;
                        continue;
                    }
                    let end = if *self.tok(next) == Tok::LParen { self.close[next] } else { next };
                    let args: Vec<Ast> = if end > next + 1 { self.items(next + 1, end, k)?.into_iter().map(|i| i.0).collect() } else { Vec::new() };
                    let want = if matches!(short, Short::Distance | Short::Ball(_) | Short::Power) { 2 } else { 1 };
                    if args.len() != want {
                        return Err(crate::structure::short::usage(short, &n));
                    }
                    seq.push(Ast::Short(n, short, args));
                    j = end + 1;
                    continue;
                }
                Tok::Var(v) if self.is_algebra(v) => {
                    let taken = j > 1 && *self.tok(j - 1) == Tok::LParen && matches!(self.tok(j - 2), Tok::Var(o) if TAKES.contains(&o.as_str()));
                    if taken || *self.tok(next) == Tok::Slash {
                        seq.push(Ast::Text(self.text(j, next)));
                    } else {
                        self.named(v)?;
                        seq.push(Ast::Set(v.clone()));
                    }
                }
                Tok::Var(v) => {
                    let text = self.text(j, next);
                    seq.push(if *self.tok(next) == Tok::LParen && self.world.names.contains(v) { Ast::Text(text) } else { Ast::Name(v.clone(), text) });
                }
                _ if self.opens(j) => {
                    let end = self.close[j];
                    // 集合を並べた波括弧の中の 0・1 は、数のまま
                    let inner = if *self.tok(j) == Tok::Sym('⦃') { None } else { k };
                    seq.push(Ast::Group(self.text(j, next), if next < end { self.items(next, end, inner)? } else { Vec::new() }, self.text(end, end + 1)));
                    j = end + 1;
                    continue;
                }
                _ => seq.push(Ast::Text(self.text(j, next))),
            }
            j = next;
        }
        Ok(if seq.len() == 1 { seq.remove(0) } else { Ast::Seq(seq) })
    }
}

impl Ast {
    /// ∀・∃ の中に並べて書いた集合 ⦃1,2⦄ を、隠れた名前に替える（部分集合の代数の行だけ）
    pub fn named_sets(&self, world: &World, inside: bool) -> Ast {
        let go = |x: &Ast| x.named_sets(world, inside);
        let two = |a: &Ast, b: &Ast| (Box::new(go(a)), Box::new(go(b)));
        match self {
            Ast::Group(o, v, _) if inside && o.trim() == "⦃" && !v.is_empty() && v.iter().all(|x| !x.1.contains('∣')) => {
                let Ok(text) = world.render(self) else { return self.clone() };
                let name = format!("{{set{}{}}}", crate::generic::MARK, crate::timing::digest(&[&text]));
                world.listed.borrow_mut().insert(format!("{name}=({})", text.trim()));
                Ast::Text(name)
            }
            Ast::Group(o, v, c) => Ast::Group(o.clone(), v.iter().map(|x| (go(&x.0), x.1.clone())).collect(), c.clone()),
            Ast::Seq(v) => Ast::Seq(v.iter().map(go).collect()),
            Ast::Op(k, r, v) => Ast::Op(k.clone(), *r, v.iter().map(go).collect()),
            Ast::Short(k, r, v) => Ast::Short(k.clone(), *r, v.iter().map(go).collect()),
            Ast::Rel(v, s) => Ast::Rel(v.iter().map(go).collect(), s.clone()),
            Ast::Star(c, a, b) => { let (a, b) = two(a, b); Ast::Star(*c, a, b) }
            Ast::Logic(c, a, b) => { let (a, b) = two(a, b); Ast::Logic(*c, a, b) }
            Ast::Not(a) => Ast::Not(Box::new(go(a))),
            // 範囲 A∈𝒫(⦃1,2⦄) はそのまま
            Ast::Quant(q, h, b) => Ast::Quant(q.clone(), h.clone(), Box::new(b.named_sets(world, true))),
            a => a.clone(),
        }
    }

    /// 条件で集める集合 `⦃…∣…⦄`・個数や `=` の片側の集合の集まりがあるか（元の番号の表では調べられない行）
    pub fn gathers(&self) -> bool {
        let mut found = false;
        self.walk(&mut |x| found |= matches!(x, Ast::Group(o, v, _) if o.trim() == "⦃" && v.iter().any(|i| i.1.contains('∣'))));
        found
    }

    /// 中の節を全部見る（自分も）
    pub fn walk(&self, f: &mut dyn FnMut(&Ast)) {
        f(self);
        match self {
            Ast::Seq(v) | Ast::Op(_, _, v) | Ast::Short(_, _, v) | Ast::Rel(v, _) => v.iter().for_each(|x| x.walk(f)),
            Ast::Group(_, v, _) => v.iter().for_each(|x| x.0.walk(f)),
            Ast::Star(_, a, b) | Ast::Logic(_, a, b) | Ast::Quant(_, a, b) => {
                a.walk(f);
                b.walk(f);
            }
            Ast::Not(a) | Ast::Best(_, _, _, a) => a.walk(f),
            Ast::Models(_, g, b) => {
                g.iter().for_each(|x| x.walk(f));
                b.walk(f);
            }
            Ast::Text(_) | Ast::Name(..) | Ast::Const(..) | Ast::Set(_) | Ast::Atoms(_) => {}
        }
    }

    /// 式の一覧に無い文字（出てきた順）
    pub fn letters(&self, world: &World) -> Vec<String> {
        let mut out: Vec<String> = Vec::new();
        // max{z ∣ …} の z は、その中だけの文字
        let mut own: Vec<String> = Vec::new();
        self.walk(&mut |x| {
            if let Ast::Best(_, _, z, _) = x {
                own.push(z.clone());
            }
            if let Ast::Name(n, _) = x {
                if !world.names.contains(n) && !out.contains(n) && !own.contains(n) {
                    out.push(n.clone());
                }
            }
        });
        out
    }
}

/// 短い書き方が、その組で使えるか
fn fits(short: Short, shape: Shape) -> bool {
    match short {
        Short::Distance | Short::Ball(_) => shape == Shape::Distance,
        _ => shape == Shape::One,
    }
}

impl World {
    /// 短い書き方の値の表を頼む
    pub(crate) fn ask(&self, k: &str, short: Short, arg: &str) {
        self.asked.borrow_mut().insert((k.to_string(), short, arg.to_string()));
    }

    /// 集合の式か（剰余類の H）
    fn is_set(&self, a: &Ast) -> bool {
        match a {
            Ast::Set(_) | Ast::Short(_, Short::Span | Short::Coset(_) | Short::Ball(_), _) => true,
            Ast::Name(n, _) => self.sets.contains(n),
            Ast::Group(o, v, _) => o.trim() == "⦃" || o.trim() == "(" && v.len() == 1 && self.is_set(&v[0].0),
            Ast::Seq(v) => {
                let mut parts = v.iter().filter(|x| !matches!(x, Ast::Text(t) if t.trim().is_empty()));
                parts.next().is_some_and(|x| self.is_set(x)) && parts.next().is_none()
            }
            _ => false,
        }
    }

    /// 計算エンジンの文に戻す
    pub(super) fn render(&self, a: &Ast) -> Read<String> {
        Ok(match a {
            Ast::Text(t) | Ast::Name(_, t) => t.clone(),
            Ast::Seq(v) => v.iter().map(|x| self.render(x)).collect::<Read<Vec<_>>>()?.concat(),
            Ast::Group(o, items, c) => {
                let mut out = o.clone();
                for (x, by) in items {
                    out += &self.render(x)?;
                    out += by;
                }
                out + c
            }
            Ast::Set(k) => self.set_name(k)?,
            Ast::Atoms(k) => self.later(Later::Atoms(k.clone())),
            Ast::Best(k, up, z, cond) => {
                let open: Vec<String> = cond.letters(self).into_iter().filter(|n| n != z && !self.sliders.contains(n)).collect();
                let text = self.render(cond)?;
                self.later(Later::Best(k.clone(), *up, z.clone(), cond.clone(), text, open))
            }
            Ast::Const(k, one) => format!("({})", self.constant(k, *one)?),
            Ast::Star(c, l, r) => format!("{}({},{})", self.stars[c], self.render(l)?.trim(), self.render(r)?.trim()),
            Ast::Short(k, short, args) => {
                let args: Vec<String> = args.iter().map(|x| Ok(self.render(x)?.trim().to_string())).collect::<Read<_>>()?;
                crate::structure::short::render(self, k, *short, &args)?
            }
            Ast::Op(k, role, args) => {
                let args: Vec<String> = args.iter().map(|x| Ok(self.render(x)?.trim().to_string())).collect::<Read<_>>()?;
                self.applied(k, *role, &args)?
            }
            Ast::Rel(sides, signs) => {
                // 集合の式の辺の、いちばん外の括弧は外す（集合の等式の読み手は、括弧で始まる辺を読めない）
                let sides: Vec<String> = sides
                    .iter()
                    .map(|x| {
                        let mut t = self.render(x)?;
                        while let Some(inner) = parens(t.trim()).filter(|i| i.contains(['∪', '∩', '∖', '△']) && split_args(i).is_some_and(|v| v.len() == 1)) {
                            t = inner.to_string();
                        }
                        Ok(t)
                    })
                    .collect::<Read<_>>()?;
                // 代数の順序が無ければ、書いたままの連鎖
                let order = |s: &(Sign, Option<String>, String)| s.1.is_some() && matches!(s.0, Sign::Le | Sign::Ge | Sign::Lt | Sign::Gt);
                if !signs.iter().any(order) {
                    let sign = |s: &(Sign, Option<String>, String)| match (&s.1, s.0) {
                        (Some(_), Sign::Eq) => "=".to_string(),
                        (Some(_), Sign::Ne) => "≠".to_string(),
                        _ => s.2.clone(),
                    };
                    return Ok(sides.iter().enumerate().map(|(j, s)| if j == 0 { s.clone() } else { sign(&signs[j - 1]) + s }).collect());
                }
                let mut out = Vec::new();
                for (j, s) in signs.iter().enumerate() {
                    let (l, r) = (sides[j].trim(), sides[j + 1].trim());
                    out.push(match (&s.1, s.0) {
                        (Some(k), Sign::Le) => self.below(k, l, r)?,
                        (Some(k), Sign::Ge) => self.below(k, r, l)?,
                        (Some(k), Sign::Lt) => format!("{}∧{l}≠{r}", self.below(k, l, r)?),
                        (Some(k), Sign::Gt) => format!("{}∧{l}≠{r}", self.below(k, r, l)?),
                        (_, Sign::Eq) => format!("{l}={r}"),
                        (_, Sign::Ne) => format!("{l}≠{r}"),
                        _ => format!("{l}{}{r}", s.2),
                    });
                }
                let joined = out.join("∧");
                if out.len() > 1 || joined.contains('∧') { format!("({joined})") } else { joined }
            }
            Ast::Logic(c, l, r) => format!("{}{c}{}", self.render(l)?, self.render(r)?),
            Ast::Not(x) => format!("¬{}", self.render(x)?),
            Ast::Quant(op, head, body) => format!("@{op}{}{}", self.render(head)?, self.render(body)?),
            Ast::Models(k, given, goal) => format!("({})", self.valid(k, given, goal)?),
        })
    }

    /// 表ができてから中身の決まる切れ端の、仮の字
    pub(super) fn later(&self, what: Later) -> String {
        let mut v = self.later.borrow_mut();
        let k = v.iter().position(|x| *x == what).unwrap_or_else(|| {
            v.push(what);
            v.len() - 1
        });
        format!("({{late{}{k}}})", crate::generic::MARK)
    }

    /// $l \le_K r$ の定義 $l \land_K r = l$
    fn below(&self, k: &str, l: &str, r: &str) -> Read<String> {
        Ok(format!("{}={l}", self.applied(k, Role::And, &[l.to_string(), r.to_string()])?))
    }

    /// 演算 1 つの文
    pub(crate) fn applied(&self, k: &str, role: Role, args: &[String]) -> Read<String> {
        let s = self.source(k)?;
        let flavor = match self.flavor(&s) {
            Flavor::Table if super::set_like(&s) => Flavor::Sets,
            f => f,
        };
        match flavor {
            Flavor::Rule => {
                if role != Role::Imp && !s.ops.contains_key(&role) && s.order.is_none() {
                    return Err(format!("{k} に {} が決まっていません（代数の行か、演算の行で決めてください）", role.sign()));
                }
                Ok(format!("{}({})", hidden(k, role.tail()), args.join(",")))
            }
            Flavor::Sets => {
                if role == Role::Imp && !s.ops.contains_key(&role) && super::opens::is(&s) {
                    return Ok(super::opens::implication(&args[0], &args[1]));
                }
                if role == Role::Imp && !s.ops.contains_key(&role) {
                    let no = self.applied(k, Role::Not, &args[..1])?;
                    return self.applied(k, Role::Or, &[no, args[1].clone()]);
                }
                let Some(op) = s.ops.get(&role) else { return Err(format!("{k} に {} が決まっていません", role.sign())) };
                Ok(match op {
                    OpDef::Sign(c) => format!("(({}){c}({}))", args[0], args.get(1).map_or("", String::as_str)),
                    OpDef::Complement => format!("({}∖({}))", self.universe(&s)?, args[0]),
                    OpDef::Rule(params, body) => {
                        let names: Vec<&String> = params.iter().flatten().collect();
                        format!("({})", substitute(body, &names, args).ok_or_else(|| format!("{k} の演算 {body} を読めません"))?)
                    }
                    _ => return Err(format!("{k} の演算 {} は、集合の式では使えません", role.sign())),
                })
            }
            Flavor::Table => Err(format!("代数 {k} の演算は、行の全体が {k} の式か文のときだけ使えます（元が札・組か、演算が表のため）")),
        }
    }

    /// 部分集合の代数の、全体の集合（隠れた名前）
    fn universe(&self, s: &super::Source) -> Read<String> {
        match s.carrier.as_ref().map(|c| &c.form) {
            Some(Form::Power(_)) => Ok(hidden(&s.name, "top")),
            Some(Form::Opens) => Ok("ℝ".into()),
            _ => Err(format!("{} の補集合の、全体の集合が決まっていません", s.name)),
        }
    }

    /// 0・1 の文
    pub(super) fn constant(&self, k: &str, one: bool) -> Read<String> {
        let s = self.source(k)?;
        let found = if one { s.one.clone() } else { s.zero.clone() };
        if s.order.is_some() {
            return Ok(self.later(Later::Bound(k.to_string(), one)));
        }
        if one && (self.flavor(&s) == Flavor::Sets || super::set_like(&s)) && found.is_some() {
            return self.universe(&s);
        }
        found.or_else(|| self.found_bounds(k, one)).ok_or_else(|| format!("{k} の {} が決まっていません（代数の行の終わりに 0 と 1 を書いてください）", u8::from(one)))
    }

    /// 台の文
    pub(crate) fn set_name(&self, k: &str) -> Read<String> {
        let s = self.source(k)?;
        if let Some(d) = &s.derived {
            return Err(format!("{} の元は、{k} ⊨ … や、{k} の式だけの行で使ってください", d.text()));
        }
        let c = s.carrier.as_ref().ok_or_else(|| format!("{k} の台（元の集合）が決まっていません（{k} = {{…}} の行を書いてください）"))?;
        Ok(match c.form {
            _ if c.named => c.text.clone(),
            // 冪集合は、書いた形のまま（範囲 A∈𝒫(…) を見分ける所が、この字を見る）
            Form::Power(_) => c.text.clone(),
            Form::Opens => return Err(format!("{k} の元（開集合）は無限個あるので、∀・∃ では調べられません（{k} ⊨ … の形なら、反例を探します）")),
            _ => hidden(k, "set"),
        })
    }

    /// 指定値の集合の文
    pub(super) fn designated(&self, k: &str) -> Read<String> {
        let s = self.source(k)?;
        match &s.designated {
            Some(e) => Ok(if e.starts_with('⦃') { e.clone() } else { format!("({e})") }),
            None => Ok(format!("⦃{}⦄", self.constant(k, true).map_err(|_| format!("{k} の指定値が決まっていません（代数の行の終わりに 0 と 1、または ; {{…}} を書いてください）"))?)),
        }
    }

    /// 妥当・帰結の定義の文 $\forall x\in B\ ([\![\varphi]\!]\in E)$
    pub(super) fn valid(&self, k: &str, given: &[Ast], goal: &Ast) -> Read<String> {
        let mut letters: Vec<String> = Vec::new();
        for a in given.iter().chain([goal]) {
            letters.extend(a.letters(self).into_iter().filter(|n| !letters.contains(n)).collect::<Vec<_>>());
        }
        // 文字が無ければ、台の元の数によらない 1 つの文
        if letters.is_empty() {
            letters.push("x".into());
        }
        let set = self.set_name(k)?;
        let head: String = letters.iter().map(|n| format!("@forall({}∈{set}) ", written(n))).collect();
        let mut body = self.holds(k, goal)?;
        if !given.is_empty() {
            let given: Vec<String> = given.iter().map(|g| Ok(format!("({})", self.holds(k, g)?))).collect::<Read<_>>()?;
            body = format!("({})⇒({body})", given.join("∧"));
        }
        Ok(format!("{head}{body}"))
    }

    /// ⊨ の片側の文: 関係のある文はそのまま、値なら「指定値に入る」
    fn holds(&self, k: &str, a: &Ast) -> Read<String> {
        Ok(match a {
            Ast::Logic(c, l, r) => format!("({}){c}({})", self.holds(k, l)?, self.holds(k, r)?),
            Ast::Rel(..) | Ast::Quant(..) | Ast::Models(..) => self.render(a)?,
            Ast::Group(o, v, _) if o.trim() == "(" && v.len() == 1 => self.holds(k, &v[0].0)?,
            a => format!("{}∈{}", self.render(a)?.trim(), self.designated(k)?),
        })
    }
}

/// 括弧の無い関数の引数 `sin 2 pi x`（続けて書いた数・π・文字の積）の、字句の始まりと終わり。文字 `names` の入った、2 つ以上の因子の積だけ
/// （括弧で囲った値を入れると、`sin 2 pi (1/4)` = sin(2π)·(1/4) と、引数が途中で切れるため）
fn bare_products(toks: &[Token], names: &[&String]) -> Vec<(usize, usize)> {
    // 開き括弧の次から、閉じ括弧の次まで
    let after = |from: usize| {
        let mut depth = 0;
        (from..toks.len()).find(|&k| {
            depth += match toks[k].tok {
                Tok::LParen | Tok::Sub => 1,
                Tok::RParen => -1,
                _ => 0,
            };
            depth == 0
        }).map_or(toks.len(), |k| k + 1)
    };
    let power = |k: usize| if toks.get(k).is_some_and(|t| t.tok == Tok::Caret) && toks.get(k + 1).is_some_and(|t| t.tok == Tok::LParen) { after(k + 1) } else { k };
    let mut out = Vec::new();
    for (k, t) in toks.iter().enumerate() {
        if !matches!(t.tok, Tok::Func(_) | Tok::Recip(..)) {
            continue;
        }
        let from = power(k + 1);
        let (mut at, mut factors, mut hit) = (from, 0, false);
        while let Some(t) = toks.get(at) {
            match &t.tok {
                Tok::Num(_) if factors == 0 => {}
                Tok::Const(Constant::Pi | Constant::I) => {}
                Tok::Var(v) if toks.get(at + 1).is_none_or(|t| t.tok != Tok::LParen) => hit |= names.contains(&v),
                _ => break,
            }
            factors += 1;
            at = power(at + 1);
        }
        if hit && factors > 1 {
            out.push((from, at));
        }
    }
    out
}

/// 式の文字を、括弧で囲った文に入れ替える
pub(crate) fn substitute(body: &str, names: &[&String], args: &[String]) -> Option<String> {
    let toks = tokenize(body).ok()?;
    let chars: Vec<char> = body.chars().collect();
    let products = bare_products(&toks, names);
    let mut out = String::new();
    for (k, w) in toks.windows(2).enumerate() {
        let text: String = chars[w[0].pos..w[1].pos].iter().collect();
        products.iter().filter(|p| p.1 == k).for_each(|_| out.push(')'));
        products.iter().filter(|p| p.0 == k).for_each(|_| out.push('('));
        match &w[0].tok {
            Tok::Var(v) if names.contains(&v) => {
                let at = names.iter().position(|n| *n == v)?;
                let arg = &args[at];
                out += &if parens(arg).is_some() { arg.clone() } else { format!("({arg})") };
            }
            _ => out += &text,
        }
    }
    products.iter().filter(|p| p.1 + 1 >= toks.len()).for_each(|_| out.push(')'));
    Some(out)
}
