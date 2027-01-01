//! 行列を係数に持つ微分形式（文書 39 の WF7）: 成分が形式の行列と $P\,dx+Q\,dy$（$P,Q$ は行列）を同じ値 [`Mat`] にし、積の順を保って計算する。
//!
//! - 成分は [`Form`]。$(A\wedge B)_{ij}=\sum_kA_{ik}\wedge B_{kj}$ は、成分の ∧ を行列の積の順に取るだけで、入れ替えの決まり
//!   （$A\wedge A=0$・$\operatorname{tr}(AB)=\operatorname{tr}(BA)$ など）はどこにも書かない
//! - 読み方: 和 → ∧ → 積 の順に分け、行列の入った因子（[`Reader::atom`]）はここで、行列の無い所は今までの [`Book::product`] で読む
//! - 値が 1 つの形式になる部分（$\operatorname{tr}$・成分・$1\times1$ でない所の形式の名前）は、[`opened`] が今までの形式の文に書き直す。
//!   図・積分・等式・ほかの行からの利用は、今までの形式の道がそのまま受け持つ
//! - 行列の行と読むのは、行列（⟦…⟧ か番号つきの $I_n$・$E_{ij}$）と微分の両方が、行か、行の使う名前の行にあるときだけ（[`ours`]）。
//!   数だけの行列の行は、今までの道のまま
//! - $[A,B]=A\wedge B-(-1)^{pq}B\wedge A$（$p,q$ は次数）。1 次どうしなら $A\wedge B+B\wedge A$

use fieldnum::trees::CollectTree as _;
use std::cell::{Cell, RefCell};
use std::collections::BTreeMap;

use super::operate::Operator;
use super::algebra::{Coord, Form};
use super::read::{definition, step, Book, Text, DEEP};
use crate::eval::Params;
use crate::exact::term::Term;
use crate::exact::vanish;
use crate::parser::{Constant, Rel, Tok};

/// 1 つの成分の文の長さの上限。これより長くなる計算は、終わらないので止める
const LONG: usize = 60_000;
const BIG: &str = "計算が大きすぎるので、行列の形式を計算できません（行列を小さくするか、成分を簡単にしてください）";

/// 成分が微分形式の行列
#[derive(Debug, Clone)]
pub(crate) struct Mat {
    pub rows: usize,
    pub cols: usize,
    /// 成分の次数（0 の成分も含めて 1 つ）
    pub degree: usize,
    pub cells: Vec<Form>,
    /// 大きさを書かない $E_{ij}$ だけでできた行列（0 の行と列を足してよい）
    loose: bool,
}

/// 式の値
#[derive(Debug, Clone)]
pub(crate) enum Val {
    /// 1 つの形式（数・関数は 0 次）
    One(Form),
    /// 大きさの決まらない単位行列の、形式の倍
    Unit(Form),
    Mat(Mat),
}

/// 読むのをやめた理由
pub(crate) enum Halt {
    /// 行列の形式の行でない（今までの道へ）
    Not,
    Say(String),
}

impl From<String> for Halt {
    fn from(s: String) -> Halt {
        Halt::Say(s)
    }
}

impl From<&str> for Halt {
    fn from(s: &str) -> Halt {
        Halt::Say(s.into())
    }
}

type Got<T> = Result<T, Halt>;

/// 行の答え
pub(crate) enum Answer {
    /// 値。名前を決める行なら、その名前
    Value(Option<String>, Val),
    /// 左 = 右（`false` なら 左 ≠ 右）の、差（左 − 右）と、両側の成分
    Compare { same: bool, gap: Mat, sides: Vec<Form>, degrees: Option<(usize, usize)> },
}

/// 式の読み手
pub(crate) struct Reader<'b, 'a> {
    book: &'b Book<'a>,
    /// 定義の表ができている（係数を簡約してよい）
    settled: bool,
    /// 名前の行に行列があるか・微分があるか
    kinds: RefCell<BTreeMap<String, (bool, bool)>>,
    values: RefCell<BTreeMap<String, Val>>,
    /// 行の下に書く読み方
    pub said: RefCell<Vec<String>>,
    /// 逆行列の、0 であってはいけない行列式
    pub guards: RefCell<Vec<String>>,
    /// 行列の成分を読んでいる深さ
    inside: Cell<usize>,
}

fn blank(f: &Form) -> bool {
    f.terms.values().all(|c| c.trim_matches(['(', ')', '-', ' ']) == "0")
}

fn zero(degree: usize) -> Form {
    Form { degree, ..Default::default() }
}

/// 0 の成分を除いた形
fn lean(mut f: Form) -> Form {
    f.terms.retain(|_, c| c.trim_matches(['(', ')', '-', ' ']) != "0");
    f
}

fn wedge(a: &Form, b: &Form) -> Got<Form> {
    if blank(a) || blank(b) {
        return Ok(zero(a.degree + b.degree));
    }
    let out = lean(a.wedge(b)?);
    if out.terms.values().any(|c| c.len() > LONG) {
        return Err(BIG.into());
    }
    Ok(out)
}

impl Mat {
    fn new(rows: usize, cols: usize, cells: Vec<Form>) -> Got<Mat> {
        if cells.iter().any(|c| c.tensor || c.mixed) {
            return Err("行列の成分には、次数が 1 つに決まる微分形式を書いてください（⊗ の式・次数の混じった形式は使えません）".into());
        }
        let mut degrees: Vec<usize> = cells.iter().filter(|c| !blank(c)).map(|c| c.degree).collect();
        degrees.sort_unstable();
        degrees.dedup();
        if let [a, .., b] = degrees[..] {
            return Err(format!("行列の成分の次数がそろっていません（{a} 次と {b} 次）。0 でない成分は、同じ次数の形式にしてください").into());
        }
        let degree = degrees.first().copied().unwrap_or_else(|| cells.iter().map(|c| c.degree).max().unwrap_or(0));
        let cells = cells.into_iter().map(|c| if blank(&c) { zero(degree) } else { lean(c) }).collect();
        Ok(Mat { rows, cols, degree, cells, loose: false })
    }

    fn identity(n: usize, by: &Form) -> Mat {
        let cells = (0..n * n).map(|k| if k / n == k % n { by.clone() } else { zero(by.degree) }).collect();
        Mat { rows: n, cols: n, degree: by.degree, cells, loose: false }
    }

    pub fn at(&self, i: usize, j: usize) -> &Form {
        &self.cells[i * self.cols + j]
    }

    fn mapped(&self, f: impl Fn(&Form) -> Got<Form>) -> Got<Mat> {
        let cells = self.cells.iter().map(f).collect::<Got<Vec<_>>>()?;
        let degree = cells.first().map_or(self.degree, |c| c.degree);
        Ok(Mat { degree, cells, ..*self })
    }

    fn transposed(&self) -> Mat {
        let cells = (0..self.cols).flat_map(|j| (0..self.rows).map(move |i| (i, j))).map(|(i, j)| self.at(i, j).clone()).collect();
        Mat { rows: self.cols, cols: self.rows, cells, ..*self }
    }

    fn picked(&self, rows: &[usize], cols: &[usize]) -> Mat {
        let cells = rows.iter().flat_map(|i| cols.iter().map(|j| self.at(*i, *j).clone())).collect();
        Mat { rows: rows.len(), cols: cols.len(), cells, ..*self }
    }

    /// 大きさを書かない行列を、0 の行と列を足して広げる
    fn padded(&self, rows: usize, cols: usize) -> Mat {
        if !self.loose || self.rows > rows || self.cols > cols {
            return self.clone();
        }
        let cells = (0..rows * cols).map(|k| (k / cols, k % cols)).map(|(i, j)| if i < self.rows && j < self.cols { self.at(i, j).clone() } else { zero(self.degree) }).collect();
        Mat { rows, cols, cells, ..*self }
    }

    pub fn is_blank(&self) -> bool {
        self.cells.iter().all(blank)
    }

    fn size(&self) -> String {
        format!("{}×{}", self.rows, self.cols)
    }
}

impl Val {
    /// 1×1 の行列は、数と同じに扱う
    fn single(&self) -> Option<&Form> {
        match self {
            Val::One(f) => Some(f),
            Val::Mat(m) if m.rows == 1 && m.cols == 1 => m.cells.first(),
            _ => None,
        }
    }

    fn degree(&self) -> usize {
        match self {
            Val::One(f) | Val::Unit(f) => f.degree,
            Val::Mat(m) => m.degree,
        }
    }

    fn map(&self, f: impl Fn(&Form) -> Got<Form>) -> Got<Val> {
        Ok(match self {
            Val::One(x) => Val::One(f(x)?),
            Val::Unit(x) => Val::Unit(f(x)?),
            Val::Mat(m) => Val::Mat(m.mapped(f)?),
        })
    }

    fn times(&self, by: &str) -> Got<Val> {
        self.map(|f| Ok(f.scaled(by)))
    }
}

/// 名前の末尾の番号 `A12` を、名前と行・列に
fn numbered(name: &str) -> Option<(&str, Vec<usize>)> {
    let stem = name.trim_end_matches(|c: char| c.is_ascii_digit());
    let digits: Vec<usize> = name[stem.len()..].bytes().map(|b| usize::from(b - b'0')).collect();
    (!stem.is_empty() && (1..=2).contains(&digits.len()) && !digits.contains(&0)).then_some((stem, digits))
}

/// 大きさを書いた単位行列 $I_n$・行列単位 $E_{ij}$（番号の無い $I$・$O$ は、行列の行と分かってから読む）
fn unit(name: &str) -> Option<Mat> {
    let one = Form::scalar("1");
    match numbered(name)? {
        ("I" | "E", n) if n.len() == 1 => Some(Mat::identity(n[0], &one)),
        ("E", at) => {
            let n = at[0].max(at[1]);
            let cells = (0..n * n).map(|k| if (k / n + 1, k % n + 1) == (at[0], at[1]) { one.clone() } else { zero(0) }).collect();
            Some(Mat { rows: n, cols: n, degree: 0, cells, loose: true })
        }
        _ => None,
    }
}

/// ここで読む命令
fn worked(op: &str) -> bool {
    matches!(op, "tr" | "det" | "submat" | "falling" | "inv" | "transpose")
}

impl<'b, 'a> Reader<'b, 'a> {
    pub(crate) fn new(book: &'b Book<'a>, settled: bool) -> Reader<'b, 'a> {
        Reader { book, settled, kinds: RefCell::default(), values: RefCell::default(), said: RefCell::default(), guards: RefCell::default(), inside: Cell::new(0) }
    }

    fn say(&self, note: &str) {
        let mut said = self.said.borrow_mut();
        if !said.iter().any(|s| s == note) {
            said.push(note.into());
        }
    }

    // ---- 行列・微分があるか ----

    /// 名前の行の右辺に、行列があるか・微分があるか（名前の先も）
    fn kind(&self, name: &str) -> (bool, bool) {
        if let Some(k) = self.kinds.borrow().get(name) {
            return *k;
        }
        if self.book.params.contains_key(name) {
            return (false, false);
        }
        let Some((args, right)) = self.book.sides(name).filter(|_| !entry(name, self.book)) else { return (unit(name).is_some() || self.part(name).is_some(), false) };
        // 自分自身を使う行で止まるように、先に覚える
        self.kinds.borrow_mut().insert(name.into(), (false, false));
        let k = Text::read(right).map_or((false, false), |t| (self.has_matrix(&t, 0, t.toks.len()), self.has_form(&t, 0, t.toks.len())));
        self.kinds.borrow_mut().insert(name.into(), k);
        // 行列の関数 g(a) の引数は、da のように動く座標
        if k.0 {
            args.iter().map(|a| crate::views::unwritten(a)).filter(|a| !self.book.params.contains_key(a)).for_each(|a| self.book.declare(&a));
        }
        k
    }

    /// 決めていない名前 `A12` が、行列 A の成分なら、A と番号
    fn part<'n>(&self, name: &'n str) -> Option<(&'n str, Vec<usize>)> {
        numbered(name).filter(|(stem, _)| (self.book.sides(name).is_none() || entry(name, self.book)) && self.book.sides(stem).is_some() && self.kind(stem).0)
    }

    /// 字句 k から、行列でない形式にベクトルを入れた式・挿入の添字が始まるなら、その終わり（中のベクトルは、行列でない）
    fn inserted(&self, t: &Text, k: usize, b: usize) -> Option<usize> {
        if t.var(k).is_some_and(|v| v.starts_with("iota")) && t.tok(k + 1) == Some(&Tok::Sub) {
            return t.close(k + 2).map(|e| e + 1);
        }
        let end = self.book.applies(t, k, b, 0)?;
        let form = self.book.primary(t, k, b, 0)?;
        (!self.has_matrix(t, k, form)).then_some(end)
    }

    fn has_matrix(&self, t: &Text, a: usize, b: usize) -> bool {
        let mut k = a;
        while k < b {
            // 引き戻す写像 F の行の括弧は、行列でない
            if let Some(next) = self.book.operator_end(t, k, b) {
                k = next;
                continue;
            }
            if let Some(end) = self.inserted(t, k, b) {
                k = end;
                continue;
            }
            if t.toks[k].tok == Tok::LMat || t.var(k).is_some_and(|v| self.kind(v).0) {
                return true;
            }
            k += 1;
        }
        false
    }

    fn has_form(&self, t: &Text, a: usize, b: usize) -> bool {
        let mut k = a;
        while k < b {
            if let Some(end) = self.inserted(t, k, b) {
                k = end;
                continue;
            }
            if self.moves(t, k, b) || t.var(k).is_some_and(|v| v != "d" && self.kind(v).1) {
                return true;
            }
            k += 1;
        }
        false
    }

    /// 字句 k が微分の `d` か（後ろが座標・関数・形式か、行列）
    fn moves(&self, t: &Text, k: usize, b: usize) -> bool {
        if t.var(k) != Some("d") || k + 1 >= b || !self.book.free() {
            return false;
        }
        if self.book.differential(t, k, b, 0).is_some() {
            return true;
        }
        match t.tok(k + 1) {
            Some(Tok::LMat) => true,
            Some(Tok::Op(o)) => worked(o),
            Some(Tok::LParen) => t.close(k + 1).is_some_and(|e| e < b && t.outside(k + 2, e, |j| t.toks[j].tok == Tok::Comma).is_empty() && self.has_matrix(t, k + 2, e)),
            Some(Tok::Var(v)) if v == "d" => self.moves(t, k + 1, b),
            Some(Tok::Var(v)) => self.kind(v).0,
            _ => false,
        }
    }

    // ---- 式 ----

    /// 番号の無い $I$・$E$（単位行列）と $O$（零行列）
    fn bare(&self, name: &str) -> bool {
        matches!(name, "I" | "E" | "O") && !self.book.params.contains_key(name) && self.book.sides(name).is_none()
    }

    /// 行列の外に裸で書いた、決めていない大文字を断る: 行列か関数かで答えが変わる（成分の中なら関数、`B(x,y)` と書けば関数）
    fn settled_letters(&self, t: &Text, a: usize, b: usize) -> Got<()> {
        if self.inside.get() > 0 {
            return Ok(());
        }
        match (a..b).filter_map(|k| t.var(k).filter(|v| self.book.is_unknown(v) && t.tok(k + 1) != Some(&Tok::LParen))).next() {
            Some(v) => Err(format!("{v} が決まっていません（行列なら {v} = … の行を足し、関数なら {v}(x, y) のように書いてください）").into()),
            None => Ok(()),
        }
    }

    fn tidy(&self, f: Form) -> Form {
        if !self.settled {
            return f;
        }
        let mut out = Form { terms: BTreeMap::new(), ..f.clone() };
        for (key, c) in f.terms {
            let t = match self.book.term(&c) {
                Ok((t, a)) => super::normal::polynomial(&t).unwrap_or_else(|| if super::normal::vanishes(&t) { Term::zero() } else { vanish::simple(&t, &a) }),
                Err(_) => {
                    out.terms.insert(key, c);
                    continue;
                }
            };
            if !t.is_zero() {
                out.terms.insert(key, super::engine_text(&t).unwrap_or(c));
            }
        }
        out
    }

    fn tidied(&self, v: Val) -> Got<Val> {
        v.map(|f| Ok(self.tidy(f.clone())))
    }

    fn read(&self, text: &str, depth: usize) -> Got<Val> {
        if depth >= DEEP {
            return Err("行列の定義が、自分自身を使っています".into());
        }
        let text = self.book.indexed(text)?.unwrap_or_else(|| text.to_string());
        let t = Text::read(&text).ok_or("行列の式を読めません")?;
        self.book.scan(&t);
        self.sum(&t, 0, t.toks.len(), depth)
    }

    fn sum(&self, t: &Text, a: usize, b: usize, depth: usize) -> Got<Val> {
        if a >= b {
            return Err("行列の式が途中です".into());
        }
        let mut out: Option<Val> = None;
        for (minus, from, to) in t.terms(a, b) {
            let v = self.wedges(t, from, to, depth)?;
            let v = if minus { v.times("-1")? } else { v };
            out = Some(match out {
                None => v,
                Some(o) => self.plus(&o, &v)?,
            });
        }
        self.tidied(out.ok_or("行列の式が途中です")?)
    }

    /// ∧ の因子を左から。行列なら、行列の積の順のまま
    fn wedges(&self, t: &Text, a: usize, b: usize, depth: usize) -> Got<Val> {
        if !self.has_matrix(t, a, b) && !(a..b).any(|k| t.var(k).is_some_and(|v| self.bare(v))) {
            self.settled_letters(t, a, b)?;
            return Ok(Val::One(self.book.sum(t, a, b, depth)?));
        }
        if !t.outside(a, b, |k| t.toks[k].tok == Tok::Sym('⊗')).is_empty() {
            return Err("行列値の形式には、⊗ を使えません（∧ で書いてください）".into());
        }
        let mut out: Option<Val> = None;
        for (from, to) in t.split(a, b, &Tok::Sym('∧')) {
            let minus = t.tok(from) == Some(&Tok::Minus) && from < to;
            let v = self.product(t, from + usize::from(minus), to, depth)?;
            let v = if minus { v.times("-1")? } else { v };
            out = Some(match out {
                None => v,
                Some(o) => self.tidied(self.mul(&o, &v)?)?,
            });
        }
        Ok(out.ok_or("行列の式が途中です")?)
    }

    fn product(&self, t: &Text, a: usize, b: usize, depth: usize) -> Got<Val> {
        if a >= b {
            return Err("∧・+・− の隣に、行列か微分形式を書いてください".into());
        }
        let mut out: Option<Val> = None;
        let mut from = a;
        let mut k = a;
        let join = |out: Option<Val>, v: Val| -> Got<Option<Val>> {
            Ok(Some(match out {
                None => v,
                Some(o) => {
                    if o.degree() > 0 && v.degree() > 0 {
                        return Err("微分形式を成分に持つ行列どうしの積は、∧ で書いてください（A ∧ B）".into());
                    }
                    self.tidied(self.mul(&o, &v)?)?
                }
            }))
        };
        // 行列の無い所は、今までの形式の読み
        let plain = |from: usize, to: usize| -> Got<Option<Val>> {
            let (mut p, mut q) = (from, to);
            while p < q && t.toks[p].tok == Tok::Star {
                p += 1;
            }
            while p < q && t.toks[q - 1].tok == Tok::Star {
                q -= 1;
            }
            if p == q {
                return Ok(None);
            }
            self.settled_letters(t, p, q)?;
            // 割る数 `A/2`: 後ろの数の部分の全部で割る（今までの形式と同じ）
            if t.toks[p].tok == Tok::Slash {
                let by = self.book.product(t, p + 1, q, depth)?;
                if by.degree > 0 {
                    return Err("微分形式では割れません".into());
                }
                return Ok(Some(Val::One(Form::scalar(&format!("1/({})", constant(&by))))));
            }
            Ok(Some(Val::One(self.book.product(t, p, q, depth)?)))
        };
        while k < b {
            // 引き戻し F^*A・挿入 ι_X A は、右の積の終わりまでの行列の、成分ごとに
            if let Some((op, next)) = self.book.operator(t, k, b).filter(|o| self.has_matrix(t, o.1, b)) {
                if let Some(s) = plain(from, k)? {
                    out = join(out, s)?;
                }
                let v = self.product(t, next, b, depth)?;
                let degree = match op {
                    Operator::Insert(_) => v.degree().saturating_sub(1),
                    Operator::Pull(_) | Operator::Lie(_) => v.degree(),
                    _ => return Err("行列を係数に持つ形式には、⋆・δ・Δ をまだ使えません（成分 A_12 には使えます）".into()),
                };
                let v = v.map(|f| if blank(f) { Ok(zero(degree)) } else { Ok(lean(self.book.worked_on(&op, f)?)) })?;
                (out, from) = (join(out, self.tidied(v)?)?, b);
                break;
            }
            if let Some((v, end)) = self.atom(t, k, b, depth)? {
                if t.tok(k.wrapping_sub(1)) == Some(&Tok::Slash) && k > a {
                    return Err("行列・微分形式では割れません（逆行列は g^{-1} と書いてください）".into());
                }
                if let Some(s) = plain(from, k)? {
                    out = join(out, s)?;
                }
                out = join(out, v)?;
                (from, k) = (end, end);
                continue;
            }
            if let Some(end) = self.inserted(t, k, b) {
                k = end;
                continue;
            }
            k = match &t.toks[k].tok {
                Tok::LParen | Tok::LBracket | Tok::Sym('⦃') => {
                    let end = t.close(k).filter(|e| *e < b).ok_or("括弧が閉じていません")?;
                    if self.has_matrix(t, k + 1, end) {
                        return Err("関数・命令の中の行列値の形式は、まだ計算できません（+・−・∧・積・tr・転置・逆行列・d・[A, B] が使えます）".into());
                    }
                    end + 1
                }
                Tok::Rel(_) | Tok::Comma | Tok::Semi => return Err("行列値の形式の式に、使えない区切りがあります".into()),
                _ => k + 1,
            };
        }
        if let Some(s) = plain(from, b)? {
            out = join(out, s)?;
        }
        Ok(out.ok_or("行列の式が途中です")?)
    }

    // ---- 因子 1 つ ----

    /// 字句 k から始まる、行列の入った因子（`⟦…⟧`・名前・括弧・`d A`・`tr(…)`・`[A,B]`・成分）と、後ろの添字・指数の終わり。行列が無ければ None
    fn atom(&self, t: &Text, k: usize, b: usize, depth: usize) -> Got<Option<(Val, usize)>> {
        if depth >= DEEP {
            return Err("行列の定義が、自分自身を使っています".into());
        }
        let Some(tok) = t.tok(k).filter(|_| k < b) else { return Ok(None) };
        let close = |k: usize| t.close(k).filter(|e| *e < b).ok_or("括弧が閉じていません");
        let (v, end) = match tok {
            Tok::LMat => {
                let end = close(k)?;
                (self.literal(t, k + 1, end, depth)?, end + 1)
            }
            Tok::LBracket => {
                let end = close(k)?;
                if !self.has_matrix(t, k + 1, end) {
                    return Ok(None);
                }
                (self.bracket(t, k + 1, end, depth)?, end + 1)
            }
            Tok::LParen => {
                let end = close(k)?;
                if !self.has_matrix(t, k + 1, end) || k > 0 && self.called(t, k - 1) {
                    return Ok(None);
                }
                if !t.outside(k + 1, end, |j| t.toks[j].tok == Tok::Comma).is_empty() {
                    return Err("行列値の形式を、点・ベクトルの組の中には書けません".into());
                }
                (self.sum(t, k + 1, end, depth)?, end + 1)
            }
            Tok::Op(op) if worked(op) => {
                let Some(found) = self.command(t, k, op, b, depth)? else { return Ok(None) };
                found
            }
            Tok::Const(Constant::E) | Tok::Func(crate::functions::Func::Exp) => {
                let at = if *tok == Tok::Const(Constant::E) { k + 2 } else { k + 1 };
                if t.tok(at) != Some(&Tok::LParen) || at >= b || at == k + 2 && t.tok(k + 1) != Some(&Tok::Caret) || !self.has_matrix(t, at, close(at)?) {
                    return Ok(None);
                }
                let end = close(at)? + 1;
                (self.outside(&t.slice(k, end))?, end)
            }
            // 微分の無い行列を渡した命令・関数 ‖v‖・|v| は、今までの計算
            Tok::Op(_) | Tok::Func(_) if t.tok(k + 1) == Some(&Tok::LParen) && k + 1 < b => {
                let end = close(k + 1)?;
                if !self.has_matrix(t, k + 2, end) || self.has_form(t, k + 2, end) {
                    return Ok(None);
                }
                (self.outside(&t.slice(k, end + 1))?, end + 1)
            }
            Tok::Var(v) if v == "d" && self.moves(t, k, b) => {
                let Some((inner, end)) = self.atom(t, k + 1, b, depth)? else { return Ok(None) };
                let raised = t.var(k + 1).is_some() && t.tok(k + 2) == Some(&Tok::Caret) && end > k + 2 && !flips(t, k + 2);
                if raised {
                    let name = crate::expand::screen_name(t.var(k + 1).unwrap_or_default());
                    self.say(&format!("d{name} の後ろの指数は、先に計算する指数（d({name}^n)）と読みました"));
                }
                let v = inner.map(|f| if blank(f) { Ok(zero(f.degree + 1)) } else { Ok(lean(self.book.derivative(f)?)) })?;
                // 後ろの添字・指数は、中で読んである
                return Ok(Some((self.tidied(v)?, end)));
            }
            Tok::Var(name) => {
                let Some(found) = self.name(t, k, name, b, depth)? else { return Ok(None) };
                found
            }
            _ => return Ok(None),
        };
        self.suffix(t, v, end, b, depth).map(Some)
    }

    /// 字句 k の後ろの括弧が、引数・指数・添字の括弧か
    fn called(&self, t: &Text, k: usize) -> bool {
        matches!(t.toks[k].tok, Tok::Func(_) | Tok::Recip(..) | Tok::Op(_) | Tok::Caret | Tok::Sub) || t.var(k).is_some_and(|v| self.book.sides(v).is_some_and(|s| !s.0.is_empty()))
    }

    /// `⟦a,b;c,d⟧` の中
    fn literal(&self, t: &Text, a: usize, b: usize, depth: usize) -> Got<Val> {
        let rows: Vec<Vec<(usize, usize)>> = t.split(a, b, &Tok::Semi).into_iter().map(|(p, q)| t.split(p, q, &Tok::Comma)).collect();
        let cols = rows[0].len();
        if rows.iter().any(|r| r.len() != cols) {
            return Err("行列の、行ごとの成分の数がそろっていません".into());
        }
        let mut cells = Vec::new();
        for (p, q) in rows.iter().flatten() {
            if p >= q {
                return Err(Halt::Not);
            }
            self.inside.set(self.inside.get() + 1);
            let v = self.sum(t, *p, *q, depth);
            self.inside.set(self.inside.get() - 1);
            cells.push(v?.single().ok_or("行列の成分に行列を書いた形（ブロック行列）は、微分形式ではまだ使えません")?.clone());
        }
        Ok(Val::Mat(Mat::new(rows.len(), cols, cells)?))
    }

    /// `[A,B]`（1 つだけなら、まとまりの括弧）
    fn bracket(&self, t: &Text, a: usize, b: usize, depth: usize) -> Got<Val> {
        match t.split(a, b, &Tok::Comma)[..] {
            [(p, q)] => {
                if !t.outside(p, q, |k| t.toks[k].tok == Tok::Sym('∧')).is_empty() {
                    return Err("[A∧B] の約束は本によって違います。A∧B か [A, B]（= A∧B − (−1)^{pq} B∧A）と書いてください".into());
                }
                self.sum(t, p, q, depth)
            }
            [(p, q), (r, s)] => {
                let (x, y) = (self.sum(t, p, q, depth)?, self.sum(t, r, s, depth)?);
                let odd = x.degree() % 2 == 1 && y.degree() % 2 == 1;
                if x.degree() + y.degree() > 0 {
                    self.say(&format!("[A, B] は A∧B − (−1)^{{pq}} B∧A（p, q は次数）。ここでは A∧B {} B∧A", if odd { "+" } else { "−" }));
                }
                let back = self.mul(&y, &x)?;
                self.plus(&self.mul(&x, &y)?, &if odd { back } else { back.times("-1")? })
            }
            _ => Err("[A, B] には、行列を 2 つ書いてください".into()),
        }
    }

    fn command(&self, t: &Text, k: usize, op: &str, b: usize, depth: usize) -> Got<Option<(Val, usize)>> {
        let paren = t.tok(k + 1) == Some(&Tok::LParen) && k + 1 < b;
        let inside = if paren { Some(t.close(k + 1).filter(|e| *e < b).ok_or("括弧が閉じていません")?) } else { None };
        if matches!(op, "submat" | "falling") {
            let Some(end) = inside else { return Ok(None) };
            let parts = t.split(k + 2, end, &Tok::Comma);
            let (p, q) = parts[0];
            if !self.has_matrix(t, p, q) || parts.len() < 2 {
                return Ok(None);
            }
            let v = self.sum(t, p, q, depth)?;
            let at = parts[1..].iter().map(|(p, q)| self.places(t, *p, *q)).collect::<Got<Vec<_>>>()?;
            return Ok(Some((self.component(&v, at)?, end + 1)));
        }
        let (v, end) = match inside {
            Some(end) => {
                if !self.has_matrix(t, k + 2, end) || !t.outside(k + 2, end, |j| t.toks[j].tok == Tok::Comma).is_empty() {
                    return Ok(None);
                }
                (self.sum(t, k + 2, end, depth)?, end + 1)
            }
            None => {
                let Some((v, end)) = self.atom(t, k + 1, b, depth)? else { return Ok(None) };
                // tr A∧B は、tr(A)∧B と tr(A∧B) のどちらにも読める
                let more = self.wedged(t, end) || end < b && self.atom(t, end, b, depth)?.is_some();
                if more {
                    return Err(format!("{op} がどこまで掛かるか決まりません。{op}(A∧B) のように括弧でくくってください").into());
                }
                (v, end)
            }
        };
        let out = match op {
            "tr" => self.trace(&v)?,
            "transpose" => transposed(&v),
            "inv" => self.inverse(&v)?,
            _ => Val::One(self.determinant(&v)?),
        };
        Ok(Some((out, end)))
    }

    /// 字句 `end` から、行列の因子が ∧ で続くか（`tr(…)`・成分のような、値が 1 つの形式の因子は除く）
    fn wedged(&self, t: &Text, end: usize) -> bool {
        let n = t.toks.len();
        let mut from = end;
        while from < n && t.toks[from].tok == Tok::Sym('∧') {
            let mut to = from + 1;
            let mut depth = 0;
            while to < n {
                let tok = &t.toks[to].tok;
                depth += step(tok);
                if depth < 0 || depth == 0 && matches!(tok, Tok::Sym('∧' | '≠') | Tok::Plus | Tok::Minus | Tok::Rel(_) | Tok::Comma | Tok::Semi) {
                    break;
                }
                to += 1;
            }
            if self.has_matrix(t, from + 1, to) && !matches!(t.tok(from + 1), Some(Tok::Op(o)) if matches!(o.as_str(), "tr" | "det" | "submat" | "falling")) {
                return true;
            }
            from = to;
        }
        false
    }

    /// 名前 1 つ: 行で決めた行列（呼び出し `g(2x)` も）・大きさを書いた単位行列・成分 `A12`
    fn name(&self, t: &Text, k: usize, name: &str, b: usize, depth: usize) -> Got<Option<(Val, usize)>> {
        if self.book.params.contains_key(name) || t.var(k.wrapping_sub(1)) == Some("d") && k > 0 && !self.kind(name).0 {
            return Ok(None);
        }
        let Some((args, _)) = self.book.sides(name).filter(|_| !entry(name, self.book)) else {
            if let Some((stem, at)) = self.part(name) {
                let v = self.named(stem, depth)?;
                return Ok(Some((self.component(&v, vec![Places::Digits(at)])?, k + 1)));
            }
            return Ok(match name {
                "I" | "E" if t.tok(k + 1) != Some(&Tok::Sub) => Some((Val::Unit(Form::scalar("1")), k + 1)),
                "O" => Some((Val::One(zero(0)), k + 1)),
                _ => unit(name).map(|m| (Val::Mat(m), k + 1)),
            });
        };
        if !self.kind(name).0 {
            return Ok(None);
        }
        let v = self.named(name, depth)?;
        if args.is_empty() || t.tok(k + 1) != Some(&Tok::LParen) || k + 1 >= b {
            return Ok(Some((v, k + 1)));
        }
        // 呼び出し g(2x): 引数に、式を同時に入れる
        let end = t.close(k + 1).filter(|e| *e < b).ok_or("括弧が閉じていません")?;
        let given: Vec<String> = t.split(k + 2, end, &Tok::Comma).into_iter().map(|(p, q)| self.book.coefficient(t, p, q)).collect();
        if given.len() != args.len() {
            return Err(format!("{} の引数は {} 個です", crate::expand::screen_name(name), args.len()).into());
        }
        let names: Vec<String> = args.iter().map(|a| crate::views::unwritten(a)).collect();
        let put: BTreeMap<String, String> = names.iter().cloned().zip(given.iter().cloned()).filter(|(a, g)| crate::views::unwritten(g) != *a).collect_tree();
        if put.is_empty() {
            return Ok(Some((v, end + 1)));
        }
        if v.degree() > 0 {
            return Err(format!("微分形式の入った行列 {0} に式を入れるには、引き戻しが要ります（成分ごとに F^* を書いてください）", crate::expand::screen_name(name)).into());
        }
        let v = v.map(|f| {
            let terms = f.terms.iter().map(|(key, c)| Ok((key.clone(), self.book.substitute(c, &put)?))).collect::<Result<_, String>>()?;
            Ok(Form { terms, ..f.clone() })
        })?;
        Ok(Some((self.tidied(v)?, end + 1)))
    }

    /// 名前の行の値
    fn named(&self, name: &str, depth: usize) -> Got<Val> {
        if let Some(v) = self.values.borrow().get(name) {
            return Ok(v.clone());
        }
        let (args, right) = self.book.sides(name).ok_or("行列の名前が決まっていません")?;
        args.iter().map(|a| crate::views::unwritten(a)).filter(|a| !self.book.params.contains_key(a)).for_each(|a| self.book.declare(&a));
        let v = match self.read(right, depth + 1) {
            Ok(v) => v,
            // 数だけの行列なら、行列の式の今までの読み（A∘B・Σ・⊗ など）で
            Err(e) if self.settled && !self.kind(name).1 => self.outside(right).map_err(|_| e)?,
            Err(e) => return Err(e),
        };
        self.values.borrow_mut().insert(name.into(), v.clone());
        Ok(v)
    }

    /// 今までの行列の式の道で計算する、微分の無い行列（$e^{xJ}$ など）
    fn outside(&self, text: &str) -> Got<Val> {
        let cannot = || format!("{text} を、行列の式のまま計算できません");
        if !self.settled {
            return Err(cannot().into());
        }
        match self.book.term(text).map_err(|e| format!("{}（{e}）", cannot()))?.0 {
            Term::Matrix(rows, cols, cells) => {
                let cells = cells.iter().map(|c| super::engine_text(c).map(|c| Form::scalar(&c))).collect::<Option<Vec<_>>>().ok_or_else(cannot)?;
                Ok(Val::Mat(Mat::new(rows, cols, cells)?))
            }
            t => Ok(Val::One(Form::scalar(&super::engine_text(&t).ok_or_else(cannot)?))),
        }
    }

    /// 後ろの `^(T)`・`^(-1)`・`^(2)`・`_(1,2)`
    fn suffix(&self, t: &Text, mut v: Val, mut end: usize, b: usize, depth: usize) -> Got<(Val, usize)> {
        while end < b {
            match t.tok(end) {
                Some(Tok::Caret) => {
                    let (p, q, next) = if t.tok(end + 1) == Some(&Tok::LParen) {
                        let close = t.close(end + 1).filter(|e| *e < b).ok_or("括弧が閉じていません")?;
                        (end + 2, close, close + 1)
                    } else {
                        (end + 1, end + 2, end + 2)
                    };
                    if flips(t, end) {
                        v = transposed(&v);
                        end = next;
                        continue;
                    }
                    let power = whole(t, p, q).ok_or("行列の指数には、整数か転置の T を書いてください")?;
                    v = self.power(&v, power, depth)?;
                    end = next;
                }
                Some(Tok::Sub) if t.tok(end + 1) == Some(&Tok::LParen) => {
                    let close = t.close(end + 1).filter(|e| *e < b).ok_or("括弧が閉じていません")?;
                    let at = t.split(end + 2, close, &Tok::Comma).into_iter().map(|(p, q)| self.places(t, p, q)).collect::<Got<Vec<_>>>()?;
                    v = self.component(&v, at)?;
                    end = close + 1;
                }
                Some(Tok::Prime) => return Err("行列値の形式の微分は、′ でなく d で書いてください".into()),
                _ => break,
            }
        }
        Ok((v, end))
    }

    // ---- 計算 ----

    fn plus(&self, a: &Val, b: &Val) -> Got<Val> {
        let nothing = |v: &Val| match v {
            Val::One(f) | Val::Unit(f) => blank(f),
            Val::Mat(m) => m.is_blank(),
        };
        let degrees = || -> Got<()> {
            if a.degree() != b.degree() && !nothing(a) && !nothing(b) {
                return Err(format!("次数の違う行列は足せません（{} 次と {} 次）", a.degree(), b.degree()).into());
            }
            Ok(())
        };
        Ok(match (a, b) {
            (Val::One(x), Val::One(y)) => Val::One(x.clone().plus(y.clone())?),
            // 0 は、どの大きさの行列にも足せる
            (Val::One(x), _) if blank(x) => b.clone(),
            (_, Val::One(y)) if blank(y) => a.clone(),
            (Val::Unit(x), Val::Unit(y)) => {
                degrees()?;
                Val::Unit(x.clone().plus(y.clone())?)
            }
            (Val::Unit(x), Val::Mat(m)) | (Val::Mat(m), Val::Unit(x)) => {
                if m.rows != m.cols {
                    return Err(format!("単位行列 I は、{} の行列には足せません（正方行列だけ）", m.size()).into());
                }
                let id = Val::Mat(Mat::identity(m.rows, x));
                return if matches!(a, Val::Unit(_)) { self.plus(&id, b) } else { self.plus(a, &id) };
            }
            (Val::Mat(x), Val::Mat(y)) => {
                degrees()?;
                let (rows, cols) = (x.rows.max(y.rows), x.cols.max(y.cols));
                let (p, q) = (x.padded(rows, cols), y.padded(rows, cols));
                if (p.rows, p.cols) != (q.rows, q.cols) {
                    return Err(format!("大きさの違う行列は足せません（{} と {}）", x.size(), y.size()).into());
                }
                let cells = p.cells.iter().zip(&q.cells).map(|(a, b)| if blank(b) { Ok(a.clone()) } else if blank(a) { Ok(b.clone()) } else { a.clone().plus(b.clone()) }).collect::<Result<Vec<_>, _>>()?;
                let loose = x.loose && y.loose;
                Val::Mat(Mat { loose, ..Mat::new(rows, cols, cells)?.of(if nothing(a) { b.degree() } else { a.degree() }) })
            }
            _ => match (a.single(), b.single()) {
                (Some(x), Some(y)) => Val::One(x.clone().plus(y.clone())?),
                _ => return Err("行列に、数や行列でない形式は足せません（数の倍なら 2I のように単位行列を掛けてください）".into()),
            },
        })
    }

    /// 積。次数があれば ∧ の符号で、いつも左の成分を左に置く
    fn mul(&self, a: &Val, b: &Val) -> Got<Val> {
        let degree = a.degree() + b.degree();
        Ok(match (a, b) {
            (Val::One(x), Val::One(y)) => Val::One(wedge(x, y)?),
            (Val::Unit(x), Val::Unit(y)) | (Val::One(x), Val::Unit(y)) | (Val::Unit(x), Val::One(y)) => Val::Unit(wedge(x, y)?),
            (Val::One(x) | Val::Unit(x), Val::Mat(m)) => Val::Mat(m.mapped(|c| wedge(x, c))?),
            (Val::Mat(m), Val::One(y) | Val::Unit(y)) => Val::Mat(m.mapped(|c| wedge(c, y))?),
            (Val::Mat(x), Val::Mat(y)) => {
                let inner = x.cols.max(y.rows);
                let (p, q) = (x.padded(if x.loose { x.rows.max(inner) } else { x.rows }, inner), y.padded(inner, if y.loose { y.cols.max(inner) } else { y.cols }));
                if p.cols != q.rows {
                    if let Some(f) = a.single().or(b.single()) {
                        let one = Val::One(f.clone());
                        return if a.single().is_some() { self.mul(&one, b) } else { self.mul(a, &one) };
                    }
                    return Err(format!("{} の行列と {} の行列は、この順には掛けられません", x.size(), y.size()).into());
                }
                let mut cells = Vec::with_capacity(p.rows * q.cols);
                for i in 0..p.rows {
                    for j in 0..q.cols {
                        let mut sum = zero(degree);
                        for k in 0..p.cols {
                            let w = wedge(p.at(i, k), q.at(k, j))?;
                            if !blank(&w) {
                                sum = if blank(&sum) { w } else { sum.plus(w)? };
                            }
                        }
                        cells.push(sum);
                    }
                }
                Val::Mat(Mat { rows: p.rows, cols: q.cols, degree, cells, loose: x.loose && y.loose })
            }
        })
    }

    fn trace(&self, v: &Val) -> Got<Val> {
        let m = match v {
            Val::One(f) => return Ok(Val::One(f.clone())),
            Val::Unit(_) => return Err("単位行列 I の大きさが決まらないので、tr を計算できません（I_2 のように書いてください）".into()),
            Val::Mat(m) => m,
        };
        if m.rows != m.cols {
            return Err(format!("tr は正方行列に使ってください（{} です）", m.size()).into());
        }
        let mut sum = zero(m.degree);
        for i in 0..m.rows {
            if !blank(m.at(i, i)) {
                sum = if blank(&sum) { m.at(i, i).clone() } else { sum.plus(m.at(i, i).clone())? };
            }
        }
        Ok(Val::One(self.tidy(sum)))
    }

    /// 微分の無い正方行列の成分の文
    fn numbers(&self, v: &Val, what: &str) -> Got<(usize, Vec<String>)> {
        let Val::Mat(m) = v else { return Err(format!("{what}を計算する行列の大きさが決まりません").into()) };
        if m.loose {
            return Err(format!("E_{{ij}} の大きさが決まらないので、{what}を計算できません").into());
        }
        if m.rows != m.cols {
            return Err(format!("{what}は正方行列に使ってください（{} です）", m.size()).into());
        }
        if m.degree > 0 {
            return Err(format!("微分形式を成分に持つ行列の{what}は、積の順で値が変わるので計算しません").into());
        }
        if m.rows > 6 {
            return Err(BIG.into());
        }
        Ok((m.rows, m.cells.iter().map(constant).collect()))
    }

    fn determinant(&self, v: &Val) -> Got<Form> {
        let (n, a) = self.numbers(v, "行列式")?;
        Ok(self.tidy(Form::scalar(&cofactors(&a, n, &(0..n).collect::<Vec<_>>(), &(0..n).collect::<Vec<_>>()))))
    }

    /// $g^{-1}$: 余因子 ÷ 行列式
    fn inverse(&self, v: &Val) -> Got<Val> {
        if let Val::Unit(f) | Val::One(f) = v {
            if f.degree > 0 {
                return Err("微分形式に逆はありません".into());
            }
            let inverse = self.tidy(Form::scalar(&format!("1/({})", constant(f))));
            return Ok(if matches!(v, Val::Unit(_)) { Val::Unit(inverse) } else { Val::One(inverse) });
        }
        let (n, a) = self.numbers(v, "逆行列")?;
        let det = self.determinant(v)?;
        if blank(&det) {
            return Err("逆行列はありません（行列式が 0）".into());
        }
        let det = constant(&det);
        if !self.guards.borrow().contains(&det) {
            self.guards.borrow_mut().push(det.clone());
        }
        let cell = |k: usize| {
            let (i, j) = (k / n, k % n);
            let without = |x: usize| (0..n).filter(|y| *y != x).collect::<Vec<_>>();
            let minor = cofactors(&a, n, &without(j), &without(i));
            self.tidy(Form::scalar(&format!("{}({minor})/({det})", if (i + j) % 2 == 1 { "-" } else { "" })))
        };
        Ok(Val::Mat(Mat::new(n, n, (0..n * n).map(cell).collect())?))
    }

    fn power(&self, v: &Val, n: i64, depth: usize) -> Got<Val> {
        if n.unsigned_abs() > 64 {
            return Err(BIG.into());
        }
        if n < 0 {
            let back = self.inverse(v)?;
            return self.power(&back, -n, depth);
        }
        if n > 1 && v.degree() > 0 {
            self.say("微分形式の行列の n 乗は、∧ の積（A² = A∧A）と読みました");
        }
        if let (Val::Mat(m), 0) = (v, n) {
            if m.rows != m.cols || m.loose {
                return Err("0 乗は、大きさの決まった正方行列に使ってください".into());
            }
            return Ok(Val::Mat(Mat::identity(m.rows, &Form::scalar("1"))));
        }
        let mut out = v.clone();
        for _ in 1..n {
            out = self.tidied(self.mul(&out, v)?)?;
        }
        Ok(if n == 0 { Val::One(Form::scalar("1")) } else { out })
    }

    // ---- 成分 ----

    fn places(&self, t: &Text, a: usize, b: usize) -> Got<Places> {
        let number = |p: usize, q: usize| whole(t, p, q).and_then(|n| usize::try_from(n).ok());
        if t.tok(a) == Some(&Tok::LBracket) && t.close(a) == Some(b - 1) {
            let list = t.split(a + 1, b - 1, &Tok::Comma).into_iter().map(|(p, q)| number(p, q)).collect::<Option<Vec<_>>>();
            return Ok(Places::Some(list.ok_or("行列の成分の番号は、1 からの整数で書いてください")?));
        }
        // 添字の組 (1,2) は、`@falling(A,(1,2))` で届く
        if t.tok(a) == Some(&Tok::LParen) && t.close(a) == Some(b - 1) {
            let list = t.split(a + 1, b - 1, &Tok::Comma).into_iter().map(|(p, q)| number(p, q)).collect::<Option<Vec<_>>>();
            return Ok(Places::Digits(list.ok_or("行列の成分の番号は、1 からの整数で書いてください")?));
        }
        let n = number(a, b).ok_or("行列の成分の番号は、1 からの整数で書いてください")?;
        Ok(Places::One(n))
    }

    /// 添字 `_{12}`・`_{1,2}`・`_{:,2}`（0 は全部）の成分
    fn component(&self, v: &Val, at: Vec<Places>) -> Got<Val> {
        let Val::Mat(m) = v else { return Err("成分の番号の前には、行列を書いてください".into()) };
        let all = |n: usize| (1..=n).collect::<Vec<_>>();
        let (rows, cols) = match &at[..] {
            [Places::Digits(d)] if d.len() == 2 => (vec![d[0]], vec![d[1]]),
            [Places::One(n)] | [Places::Digits(_), Places::One(n)] if m.cols == 1 => (vec![*n], vec![1]),
            [Places::Digits(d)] if d.len() == 1 && m.cols == 1 => (vec![d[0]], vec![1]),
            [Places::One(n)] if m.rows == 1 => (vec![1], vec![*n]),
            [Places::Digits(d)] if d.len() == 1 && m.rows == 1 => (vec![1], vec![d[0]]),
            // コンマの無い 2 桁は、1 桁ずつ
            [Places::One(n)] if (11..=99).contains(n) && n % 10 > 0 => (vec![n / 10], vec![n % 10]),
            [r, c] => {
                let list = |p: &Places, n: usize| match p {
                    Places::One(0) => all(n),
                    Places::One(k) => vec![*k],
                    Places::Some(v) | Places::Digits(v) => v.clone(),
                };
                (list(r, m.rows), list(c, m.cols))
            }
            _ => return Err("行列の成分は、行と列の番号を 1,2 のようにコンマで分けて書いてください".into()),
        };
        if let Some(k) = rows.iter().find(|k| **k < 1 || **k > m.rows) {
            return Err(format!("{} の行列なので、{k} 行目はありません", m.size()).into());
        }
        if let Some(k) = cols.iter().find(|k| **k < 1 || **k > m.cols) {
            return Err(format!("{} の行列なので、{k} 列目はありません", m.size()).into());
        }
        let down = |v: Vec<usize>| v.into_iter().map(|k| k - 1).collect::<Vec<_>>();
        let part = Mat { loose: false, ..m.picked(&down(rows), &down(cols)) };
        Ok(if part.cells.len() == 1 { Val::One(part.cells[0].clone()) } else { Val::Mat(part) })
    }
}

/// 成分の番号の書き方
enum Places {
    One(usize),
    Some(Vec<usize>),
    /// 名前に付いた番号 `A12` の 1 桁ずつ
    Digits(Vec<usize>),
}

impl Mat {
    /// すべて 0 のときの次数を決める
    fn of(self, degree: usize) -> Mat {
        if self.is_blank() && self.degree != degree {
            let cells = self.cells.iter().map(|_| zero(degree)).collect();
            return Mat { degree, cells, ..self };
        }
        self
    }
}

fn transposed(v: &Val) -> Val {
    match v {
        Val::Mat(m) => Val::Mat(m.transposed()),
        v => v.clone(),
    }
}

/// 字句 `at`（`^`）が、転置の指数 `^(T)`・`^T` の始まりか
fn flips(t: &Text, at: usize) -> bool {
    let mark = |k: usize| t.var(k) == Some("T") || t.tok(k) == Some(&Tok::Sym('⊤'));
    mark(at + 1) || t.tok(at + 1) == Some(&Tok::LParen) && mark(at + 2) && t.tok(at + 3) == Some(&Tok::RParen)
}

/// 字句 a..b が整数（符号つき）なら、その値
fn whole(t: &Text, a: usize, b: usize) -> Option<i64> {
    let (minus, a) = if t.tok(a) == Some(&Tok::Minus) { (true, a + 1) } else { (false, a) };
    let Some(Tok::Num(v)) = t.tok(a).filter(|_| b == a + 1) else { return None };
    (v.fract() == 0.0 && v.abs() < 1e6).then_some(if minus { -(*v as i64) } else { *v as i64 })
}

/// 0 次の形式の文
fn constant(f: &Form) -> String {
    f.terms.get(&Vec::new()).cloned().unwrap_or_else(|| "0".into())
}

/// 選んだ行・列の小行列式の文（余因子展開。0 の成分は飛ばす）
fn cofactors(a: &[String], n: usize, rows: &[usize], cols: &[usize]) -> String {
    let Some((first, rest)) = rows.split_first() else { return "1".into() };
    let mut out = String::new();
    for (k, c) in cols.iter().enumerate() {
        let cell = &a[first * n + c];
        if cell == "0" {
            continue;
        }
        let left: Vec<usize> = cols.iter().copied().filter(|x| x != c).collect();
        let minor = cofactors(a, n, rest, &left);
        if minor == "0" {
            continue;
        }
        out.push_str(&format!("{}({cell})*({minor})", if k % 2 == 1 { "-" } else { "+" }));
    }
    match out.strip_prefix('+') {
        Some(rest) => rest.to_string(),
        None if out.is_empty() => "0".into(),
        None => out,
    }
}

// ---------------------------------------------------------------------------
// 行
// ---------------------------------------------------------------------------

/// 名前を決める行 `A=…`・`A(x,y)=…` の、名前と右辺（その名前を決めている行そのものだけ）
fn head<'l>(line: &'l str, book: &Book) -> Option<(String, &'l str)> {
    let (left, right) = line.split_once('=')?;
    let left = left.trim();
    let bare = left.split_once('(').filter(|(n, _)| !n.ends_with('_') && left.ends_with(')')).map_or(left, |(n, _)| n.trim());
    let name = crate::views::unwritten(bare);
    let simple = crate::views::written(&name) == bare && name.starts_with(char::is_alphabetic) && name.chars().all(|c| c.is_alphanumeric() || c == '_') && name != "d";
    let own = simple && !right.contains('=') && !book.params.contains_key(&name) && (!super::algebra::reserved(&name) || matches!(name.as_str(), "theta" | "phi"));
    (own && !entry(&name, book) && book.sides(&name).is_none_or(|(_, r)| r == right.trim())).then(|| (name, right.trim()))
}

/// `A_12=dx` の A12 が、ほかの行の行列 `A=⟦…⟧` の成分か（A12 を決める行でなく、成分の等式）。`ω=⟦0,-ω_12;ω_12,0⟧` のように、
/// 行列の行が A12 を使っていれば、A12 を決める行
pub(super) fn entry(name: &str, book: &Book) -> bool {
    let Some((_, right)) = numbered(name).filter(|n| n.1.len() == 2).and_then(|(stem, _)| book.sides(stem)) else { return false };
    right.contains('⟦') && right.contains('d') && !uses(right, name)
}

/// 早い帰り道: 行列の字と、d の字が、行か式の一覧にあるか
fn possible(line: &str, book: &Book) -> bool {
    let matrix = |l: &str| l.contains('⟦') || l.contains("E_") || l.contains("I_");
    let any = |f: &dyn Fn(&str) -> bool| f(line) || book.lines.iter().any(|l| f(l));
    line.chars().any(char::is_alphabetic) && any(&matrix) && any(&|l| l.contains('d'))
}

/// 行の文が、行列値の形式の式・等式・定義の形か（値はまだ計算しない）
fn shape(r: &Reader, line: &str) -> bool {
    let book = r.book;
    let Some(t) = Text::read(line) else { return false };
    let n = t.toks.len();
    // 今までの命令の中（積分・Σ など）と、条件・論理の行は受けない
    let plain = |k: usize| match &t.toks[k].tok {
        Tok::Rel(e) => *e == Rel::Eq,
        Tok::Sym(c) => matches!(c, '∧' | '≠' | '⊗' | '⊤'),
        Tok::Op(o) => worked(o) || !matches!(o.as_str(), "intset" | "int" | "forall" | "exists" | "lim" | "sum" | "prod"),
        Tok::Str(_) => false,
        _ => true,
    };
    book.free() && (0..n).all(plain) && {
        book.scan(&t);
        // 行列の関数の引数を、先に座標にする
        (0..n).filter_map(|k| t.var(k)).for_each(|v| {
            r.kind(v);
        });
        let undefined = |v: &str| v != "d" && book.coord(v).is_none() && book.sides(v).is_none() && !book.params.contains_key(v) && r.part(v).is_none() && !v.starts_with("iota");
        !(1..n).any(|k| t.var(k - 1) == Some("d") && t.var(k).is_some_and(undefined) && t.tok(k + 1) != Some(&Tok::LParen))
    } && {
        r.has_form(&t, 0, n) && r.has_matrix(&t, 0, n)
    }
}

/// 行列値の形式の行か（`∧` を「かつ」・束の演算と読ませないため）
pub(crate) fn ours(line: &str, lines: &[&str], params: &Params) -> bool {
    let book = Book::new(lines.to_vec(), params);
    possible(line, &book) && shape(&Reader::new(&book, false), body(line, &book))
}

/// 定義の行なら右辺、ほかは行の全体
fn body<'l>(line: &'l str, book: &Book) -> &'l str {
    head(line, book).map_or(line, |h| h.1)
}

/// 行列値の形式を決める行の名前（数・関数の定義として読ませない。[`crate::views::CLAIMS`]）
pub(crate) fn claimed(line: &str, lines: &[&str], params: &Params) -> Option<String> {
    let book = Book::new(lines.to_vec(), params);
    let (name, right) = head(line, &book).filter(|_| possible(line, &book))?;
    shape(&Reader::new(&book, false), right).then_some(name)
}

/// 行の答え。行列値の形式の行でなければ Ok(None)
pub(crate) fn answer(line: &str, r: &Reader) -> Result<Option<Answer>, String> {
    let book = r.book;
    if !possible(line, book) {
        return Ok(None);
    }
    let named = head(line, book);
    let text = named.as_ref().map_or(line, |h| h.1);
    if !shape(r, text) {
        return Ok(None);
    }
    book.survey(text);
    // 単位行列・零行列の字は、決めていない関数でない
    book.unknown.borrow_mut().retain(|n, _| !matches!(n.as_str(), "I" | "E" | "O"));
    match read_row(text, named.map(|n| n.0), r) {
        Ok(a) => Ok(Some(a)),
        Err(Halt::Not) => Ok(None),
        // 行列の名前が形式の係数の中だけにある行など、今までの形式の道が読めるなら、そちらで
        Err(Halt::Say(_)) if ordinary(r, text) => Ok(None),
        Err(Halt::Say(e)) => Err(e),
    }
}

/// 行列が、数になる係数の中にだけある、今までの形式の式か（$\lvert v\rvert\,dx$ など。行列に d の掛かる式・行列の残る式は違う）
fn ordinary(r: &Reader, text: &str) -> bool {
    let book = r.book;
    let Some(t) = Text::read(text) else { return false };
    let n = t.toks.len();
    let moved = (0..n).any(|k| t.var(k) == Some("d") && match t.tok(k + 1) {
        Some(Tok::LMat | Tok::Op(_)) => true,
        Some(Tok::LParen) => t.close(k + 1).is_some_and(|e| r.has_matrix(&t, k + 2, e)),
        Some(Tok::Var(v)) => r.kind(v).0,
        _ => false,
    });
    let number = |c: &String| book.term(c).is_ok_and(|(t, _)| !matches!(t, Term::Matrix(..)));
    !moved && book.is_form(text) && book.read(text).is_ok_and(|f| f.terms.values().all(number))
}

fn read_row(text: &str, name: Option<String>, r: &Reader) -> Got<Answer> {
    let t = Text::read(text).ok_or(Halt::Not)?;
    let n = t.toks.len();
    let cuts = t.outside(0, n, |k| matches!(t.toks[k].tok, Tok::Rel(Rel::Eq) | Tok::Sym('≠')));
    let [k] = cuts[..] else {
        return if cuts.is_empty() {
            let v = r.read(text, 0)?;
            let known = |v: &str| v == "T" || r.bare(v) || unit(v).is_some() || r.part(v).is_some();
            // 決めていない文字は、今までの道と同じ誤り（スライダーを足すボタンが出る）
            match r.book.constants(text).into_iter().find(|v| !known(v)) {
                Some(v) => Err(format!("変数 '{v}' はここでは使えません（パラメータとして定義してください）").into()),
                None => Ok(Answer::Value(name, v)),
            }
        } else { Err("行列値の形式の等式は、1 行に等号を 1 つだけ書いてください".into()) };
    };
    if k == 0 || k + 1 == n {
        return Err(Halt::Not);
    }
    let (a, b) = (r.read(&t.slice(0, k), 0)?, r.read(&t.slice(k + 1, n), 0)?);
    let same = t.toks[k].tok != Tok::Sym('≠');
    let sides = [&a, &b].iter().flat_map(|v| match v {
        Val::One(f) | Val::Unit(f) => vec![f.clone()],
        Val::Mat(m) => m.cells.clone(),
    }).collect();
    let nothing = |v: &Val| match v {
        Val::One(f) | Val::Unit(f) => blank(f),
        Val::Mat(m) => m.is_blank(),
    };
    if a.degree() != b.degree() && !nothing(&a) && !nothing(&b) {
        let gap = Mat { rows: 1, cols: 1, degree: 0, cells: vec![zero(0)], loose: false };
        return Ok(Answer::Compare { same, gap, sides, degrees: Some((a.degree(), b.degree())) });
    }
    let gap = match r.plus(&a, &b.times("-1")?)? {
        Val::Mat(m) => m,
        Val::One(f) | Val::Unit(f) => Mat { rows: 1, cols: 1, degree: f.degree, cells: vec![f], loose: false },
    };
    Ok(Answer::Compare { same, gap, sides, degrees: None })
}

/// 値が 1 つの形式になる部分（$\operatorname{tr}(A\wedge B)$・$A_{12}$・そういう名前）を、今までの形式の文に書き直す。
/// 書き直した後に行列が残る行・行列値の形式を決める行は None（[`answer`] が受け持つ）
pub(super) fn opened(line: &str, book: &Book, settled: bool) -> Option<String> {
    if !possible(line, book) {
        return None;
    }
    let r = Reader::new(book, settled);
    let start = head(line, book).map_or(0, |h| line.chars().count() - h.1.chars().count());
    let t = Text::read(line)?;
    let n = t.toks.len();
    if !book.free() || start > 0 && shape(&r, body(line, book)) {
        return None;
    }
    book.scan(&t);
    if !r.has_form(&t, 0, n) || !r.has_matrix(&t, 0, n) {
        return None;
    }
    book.survey(line);
    let mut out = String::new();
    let mut from = 0;
    let mut k = 0;
    // 開いている括弧の終わりを越えて読まない
    let mut ends = vec![n];
    while k < n {
        while ends.len() > 1 && k >= ends[ends.len() - 1] {
            ends.pop();
        }
        let b = ends[ends.len() - 1];
        let tried = t.toks[k].pos >= start && matches!(&t.toks[k].tok, Tok::Op(_) | Tok::Var(_) | Tok::LParen) && !(t.toks[k].tok == Tok::LParen && k > 0 && r.called(&t, k - 1));
        if let Some((Val::One(f), end)) = if tried { r.atom(&t, k, b, 0).ok().flatten() } else { None } {
            let text = written(&f, book)?;
            out.extend(&t.chars[from..t.toks[k].pos]);
            out.push_str(&text);
            from = t.toks.get(end).map_or(t.chars.len(), |x| x.pos);
            k = end;
            continue;
        }
        if step(&t.toks[k].tok) > 0 {
            ends.push(t.close(k)?);
        }
        k += 1;
    }
    if from == 0 {
        return None;
    }
    out.extend(&t.chars[from..]);
    let rest = Text::read(&out)?;
    if r.has_matrix(&rest, 0, rest.toks.len()) {
        return None;
    }
    r.said.borrow().iter().for_each(|s| crate::expand::add_note(s));
    Some(out)
}

/// 行列値の形式の積分なら、断る文
pub(super) fn integrated(line: &str, book: &Book) -> Option<String> {
    let at = line.find("{form}").filter(|_| possible(line, book))?;
    let inner = line[at..].split_once(")(").and_then(|(_, r)| r.rsplit_once(')')).map(|(b, _)| b)?;
    let r = Reader::new(book, false);
    let t = Text::read(inner)?;
    (r.has_matrix(&t, 0, t.toks.len()) && r.has_form(&t, 0, t.toks.len())).then(|| "行列値の形式の積分は、成分ごとに書いてください（∫_C A_{12} や ∫_C tr(A) のように）".into())
}

/// 形式を、読み戻せる文に。名前も ∧ も無い 1 次の等式は微分方程式と読まれるので、いつも ∧ を付ける
fn written(f: &Form, book: &Book) -> Option<String> {
    // 決めていない関数の偏微分の文字は、書き直した文から読み戻せない
    if f.tensor || f.mixed || f.terms.values().any(|c| c.contains("jet_")) || !f.terms.is_empty() && !book.unknown.borrow().is_empty() && book.unknowns().iter().any(|u| f.terms.values().any(|c| uses(c, u))) {
        return None;
    }
    let base = |key: &[Coord]| match key {
        [c] => format!("1∧d {}", c.written()),
        key => key.iter().map(|c| format!("d {}", c.written())).collect::<Vec<_>>().join("∧"),
    };
    if f.degree == 0 {
        return Some(format!("({})", constant(f)));
    }
    if f.terms.is_empty() {
        let names: Vec<Coord> = if f.degree <= 4 { ["x", "y", "z", "w"][..f.degree].iter().map(|n| Coord::named(n)).collect() } else { (1..=f.degree).map(|k| Coord::named(&format!("x{k}"))).collect() };
        return Some(format!("(0 {})", base(&names)));
    }
    Some(format!("({})", f.terms.iter().map(|(k, c)| format!("({c}) {}", base(k))).collect::<Vec<_>>().join("+")))
}

fn uses(text: &str, name: &str) -> bool {
    Text::read(text).is_some_and(|t| (0..t.toks.len()).any(|k| t.var(k) == Some(name)))
}

/// 1 つの形式を決める行（`α = tr(A∧A)`）の、今までの形式の文
pub(crate) fn as_form(f: &Form, book: &Book) -> Option<String> {
    let text = written(f, book)?;
    definition(&format!("alpha={text}"), book).map(|_| text)
}
