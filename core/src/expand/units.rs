//! 大きさを書かない行列（文書 37 の LN1）: 単位行列 $I$・零行列 $O$・成分が全部 1 のベクトル $\mathbf 1$（名前 `ones`）・行列単位 $E_{ij}$（名前 `E12`）。
//!
//! 式の中の大きさを未知数にして、積・和の決まり（内側がそろう・両方が同じ大きさ）から決める（[`sized`]）。$I-\frac13\mathbf 1\mathbf 1^{\mathsf T}$ のような、
//! 大きさの分からないものどうしの式は、そのまま残しておき、大きさの分かる行列に出会ったとき（[`super::linalg::binary`]）に決める。
//! 行の終わりまで決まらなければ、$E_{ij}$ だけの式は番号の入る一番小さい大きさで（0 の行と列を足しても、積・和・転置・トレースは変わらない）、
//! ほかは「大きさが決まりません」と言う（[`settled`]）

use super::linalg::{settled_binary, Mat};
use super::block_sizes::System;
use crate::functions::Func;
use crate::parser::{BinOp, Constant, Expr};
use crate::views::matrix_words::{free, given};
use std::collections::BTreeMap;

/// 成分が全部 1 のベクトルの名前（`latex.ts` の `onesVectors` が作る）
const ONES: &str = "ones";

/// 大きさを書かない行列
#[derive(Clone, Copy, PartialEq)]
enum Atom {
    Identity(Option<usize>),
    Zero,
    Ones(Option<usize>),
    Unit(usize, usize),
}

/// 番号 2 つの文字 `12` の、行と列
fn two_digits(text: &str) -> Option<(usize, usize)> {
    let d: Vec<usize> = text.chars().map(|c| c.to_digit(10).map(|d| d as usize)).collect::<Option<_>>()?;
    match d[..] {
        [i, j] if i > 0 && j > 0 => Some((i, j)),
        _ => None,
    }
}

/// 名前の、大きさを書かない行列。同じ名前の定義・スライダーがあれば、そちら
fn atom(e: &Expr) -> Option<Atom> {
    let Expr::Var(n) = e else { return None };
    let made = match n.as_str() {
        "I" | "E" => Atom::Identity(None),
        "O" => Atom::Zero,
        ONES => Atom::Ones(None),
        _ => {
            // I_12 は、大きさの合う行列と計算するときだけ（1 文字の大きさは `matrix_words::sized`）
            if let Some(k) = n.strip_prefix('I').and_then(|k| k.parse().ok()).filter(|k| *k > 9 && free("I")) {
                Atom::Identity(Some(k))
            } else if let Some((i, j)) = n.strip_prefix('E').and_then(two_digits).filter(|_| free("E") && !given(n)) {
                Atom::Unit(i, j)
            } else {
                Atom::Ones(Some(n.strip_prefix("one")?.parse().ok().filter(|k| *k > 0)?))
            }
        }
    };
    free(n).then_some(made)
}

/// 式に $\mathbf 1$・$E_{ij}$ があるか（$I$・$O$ だけの式は、今までの道が読む）
pub(crate) fn mentions(e: &Expr) -> bool {
    let mut names = Vec::new();
    e.collect_vars(&mut names);
    names.into_iter().any(|n| matches!(atom(&Expr::Var(n)), Some(Atom::Ones(_) | Atom::Unit(..) | Atom::Identity(Some(_)))))
}

fn any_atom(e: &Expr) -> bool {
    let mut names = Vec::new();
    e.collect_vars(&mut names);
    names.into_iter().any(|n| atom(&Expr::Var(n)).is_some())
}

/// $E_{ij}$ の名前（番号の値が決まった後）
pub(crate) fn unit_name(i: i64, j: i64) -> Result<Expr, String> {
    match (i, j) {
        (1..=9, 1..=9) => Ok(Expr::Var(format!("E{i}{j}"))),
        _ => Err(format!("行列単位 E_{{ij}} の番号は 1 から 9 までにしてください（{i}, {j} です）")),
    }
}

#[derive(Clone, Copy)]
pub(crate) enum Shape {
    Scalar,
    /// 行・列の大きさの未知数の番号
    Mat(usize, usize),
}

/// ブロック行列 1 つの、行ごとの高さ・列ごとの幅の未知数と、大きさを書かない $I$・$O$ のある升（行・列・名前）
#[derive(Clone)]
pub(crate) struct Block {
    pub(crate) high: Vec<usize>,
    pub(crate) wide: Vec<usize>,
    pub(crate) spots: Vec<(usize, usize, String)>,
}

/// 式の中の大きさの未知数
#[derive(Default)]
pub(crate) struct Sizes<'a> {
    pub(crate) sys: System,
    atoms: Vec<(Atom, usize, usize)>,
    pub(crate) blocks: Vec<Block>,
    /// 0 の行と列を足すと値が変わる演算（逆行列・行列式・$I$・$\mathbf 1$）があった
    rigid: bool,
    /// ブロックの大きさが決まらない定義の名前 $M$ を、中の $I$・$O$ から読むか（同じ名前は同じ大きさ）
    inline: bool,
    /// 大きさの分かっているブロック行列も、升まで読む
    pub(crate) deep: bool,
    /// $I\otimes A$ のように、並べた区切りの和では書けない大きさがあった
    pub(crate) tangled: bool,
    named: BTreeMap<String, Option<(Shape, Expr)>>,
    /// 1 つの行に同じ書き方で 2 度出てくるブロック行列は、同じ行列（同じ名前の M と同じ）。使うなら、書き方ごとの形
    pub(crate) alike: Option<BTreeMap<String, (Shape, Expr)>>,
    /// $I_n$ の、値の無い文字 n
    pub(crate) letters: BTreeMap<String, usize>,
    of: Option<&'a mut dyn FnMut(&Expr) -> Option<(usize, usize)>>,
}

impl<'a> Sizes<'a> {
    /// 定義の中の $I$・$O$ と、$I_n$ の文字 n も未知数にして読む
    pub(crate) fn reading(of: &'a mut dyn FnMut(&Expr) -> Option<(usize, usize)>, letters: &[String]) -> Sizes<'a> {
        let mut s = Sizes { of: Some(of), inline: true, ..Sizes::default() };
        for n in letters {
            let k = s.fresh(None, 1);
            s.letters.insert(n.clone(), k);
        }
        s
    }

    fn fresh(&mut self, known: Option<usize>, least: usize) -> usize {
        self.sys.fresh(known, least)
    }

    fn size(&self, k: usize) -> Option<usize> {
        self.sys.size(k)
    }

    fn same(&mut self, a: usize, b: usize) -> Option<()> {
        self.sys.same(a, b)
    }

    fn set(&mut self, k: usize, n: usize) -> Option<()> {
        self.sys.set(k, n)
    }

    /// 並べた大きさの和
    fn total(&mut self, parts: Vec<usize>) -> usize {
        let t = self.fresh(None, parts.len());
        self.sys.sums.push((t, parts));
        t
    }

    fn slot(&mut self, a: Atom, r: usize, c: usize) -> (Shape, Expr) {
        self.atoms.push((a, r, c));
        (Shape::Mat(r, c), Expr::Var(format!("#unit{}", self.atoms.len() - 1)))
    }

    /// 行・列の大きさの未知数。数は 1 × 1
    fn lengths(&mut self, s: Shape) -> (usize, usize) {
        match s {
            Shape::Mat(r, c) => (r, c),
            Shape::Scalar => (self.fresh(Some(1), 1), self.fresh(Some(1), 1)),
        }
    }

    /// ブロック行列: 行ごとの高さと、列ごとの幅
    fn blocks(&mut self, rows: usize, cols: usize, items: &[Expr]) -> Option<(Shape, Expr)> {
        let high: Vec<usize> = (0..rows).map(|_| self.fresh(None, 1)).collect();
        let wide: Vec<usize> = (0..cols).map(|_| self.fresh(None, 1)).collect();
        // 先に番号を取る（中のブロック行列は、後の番号）
        let me = self.blocks.len();
        self.blocks.push(Block { high: high.clone(), wide: wide.clone(), spots: Vec::new() });
        let mut made = Vec::with_capacity(items.len());
        let mut sizes: Vec<(usize, usize)> = Vec::with_capacity(items.len());
        for (k, e) in items.iter().enumerate() {
            let (i, j) = (k / cols, k % cols);
            let e = if matches!(e, Expr::Num(v) if *v == 0.0) { Expr::Var("O".into()) } else { e.clone() };
            if let Some(name) = unsized_name(&e) {
                self.blocks[me].spots.push((i, j, name));
            }
            let (s, e) = if matches!(&e, Expr::Var(n) if n == "O") {
                let (r, c) = (self.fresh(None, 1), self.fresh(None, 1));
                self.slot(Atom::Zero, r, c)
            } else {
                self.pair(&e)?
            };
            let (r, c) = self.lengths(s);
            // 合わなければ、先に大きさの決まっていた升と一緒に言う
            for (what, line, slot, n, along) in [("行", i, high[i], r, 0), ("列", j, wide[j], c, 1)] {
                if let (Some(m), Some(v)) = (self.size(slot), self.size(n)) {
                    if m != v {
                        let first = (0..k).find(|q| if along == 0 { q / cols == i && self.size(sizes[*q].0) == Some(m) } else { q % cols == j && self.size(sizes[*q].1) == Some(m) });
                        self.sys.clash = Some(crate::views::matrix_words::mismatch(what, line, (m, first.unwrap_or(k)), (v, k), cols));
                        return None;
                    }
                }
                self.same(slot, n)?;
            }
            sizes.push((r, c));
            made.push(e);
        }
        let shape = Shape::Mat(self.total(high), self.total(wide));
        Some((shape, Expr::Op { op: format!("#block{me}"), args: vec![Expr::Matrix { rows, cols, items: made }] }))
    }

    /// $I_n$・$I_{2n}$・$I_{n+1}$ の、文字の残る大きさ
    fn form(&mut self, e: &Expr) -> Option<usize> {
        if let Expr::Var(n) = e {
            if let Some(k) = self.letters.get(n) {
                return Some(*k);
            }
        }
        if !self.lettered(e) {
            let n = crate::expand::numbers(std::slice::from_ref(e), &crate::expand::sliders())?[0];
            return (n.fract() == 0.0 && (1.0..1e6).contains(&n)).then(|| self.fresh(Some(n as usize), 1));
        }
        match e {
            Expr::Bin(BinOp::Add, a, b) => {
                let parts = vec![self.form(a)?, self.form(b)?];
                Some(self.total(parts))
            }
            Expr::Bin(BinOp::Sub, a, b) => {
                let (a, b) = (self.form(a)?, self.form(b)?);
                let rest = self.fresh(None, 1);
                self.sys.sums.push((a, vec![rest, b]));
                Some(rest)
            }
            Expr::Bin(BinOp::Mul, a, b) => {
                let (times, e) = if self.lettered(a) { (b, a) } else { (a, b) };
                let k = self.form(times)?;
                let k = self.size(k)?;
                let one = self.form(e)?;
                Some(self.total(vec![one; k]))
            }
            _ => None,
        }
    }

    /// 大きさの文字を使う式か
    fn lettered(&self, e: &Expr) -> bool {
        self.letters.keys().any(|n| e.uses_var(n))
    }

    /// 大きさの決まっていないものがあるか
    fn loose(&self, e: &Expr) -> bool {
        if any_atom(e) || self.lettered(e) || self.deep && has_blocks(e) {
            return true;
        }
        if !self.inline {
            return false;
        }
        let mut names = Vec::new();
        e.collect_vars(&mut names);
        names.iter().any(|n| self.named.contains_key(n) || open_definition(n).is_some())
    }

    /// ブロックの大きさが決まらない定義の名前なら、中身の形（読めなければ中の None）。同じ名前は、1 つの行の中では同じ大きさ
    fn definition(&mut self, name: &str) -> Option<Option<(Shape, Expr)>> {
        if let Some(v) = self.named.get(name) {
            return Some(v.clone());
        }
        let body = open_definition(name)?;
        // 自分自身を使う定義では、2 度目に読めない式になる
        self.named.insert(name.into(), None);
        let v = self.walk(&body);
        self.named.insert(name.into(), v.clone());
        Some(v)
    }

    /// $I_n$・$O_{m,n}$（n は値の無い文字）
    fn lettered_unit(&mut self, name: &str, index: &Expr) -> Option<(Shape, Expr)> {
        if !matches!(name, "I" | "E" | "O") || !free(name) {
            return None;
        }
        self.rigid = true;
        let (a, r, c) = match (index, name) {
            (Expr::Tuple(v), "O") if v.len() == 2 => (Atom::Zero, self.form(&v[0])?, self.form(&v[1])?),
            (Expr::Tuple(_), _) => return None,
            (n, _) => {
                let n = self.form(n)?;
                (if name == "O" { Atom::Zero } else { Atom::Identity(None) }, n, n)
            }
        };
        Some(self.slot(a, r, c))
    }

    /// 1 × 1 は数
    fn plain(&self, s: Shape) -> Shape {
        match s {
            Shape::Mat(r, c) if self.size(r) == Some(1) && self.size(c) == Some(1) => Shape::Scalar,
            s => s,
        }
    }

    fn pair(&mut self, e: &Expr) -> Option<(Shape, Expr)> {
        let (s, e) = self.walk(e)?;
        Some((self.plain(s), e))
    }

    fn walk(&mut self, e: &Expr) -> Option<(Shape, Expr)> {
        if let Some(a) = atom(e) {
            let (r, c) = match a {
                Atom::Identity(n) => {
                    self.rigid = true;
                    let n = self.fresh(n, 1);
                    (n, n)
                }
                Atom::Zero => (self.fresh(None, 1), self.fresh(None, 1)),
                Atom::Ones(n) => {
                    self.rigid = true;
                    (self.fresh(n, 1), self.fresh(Some(1), 1))
                }
                Atom::Unit(i, j) => {
                    let n = self.fresh(None, i.max(j));
                    (n, n)
                }
            };
            return Some(self.slot(a, r, c));
        }
        if let (Expr::Var(n), true) = (e, self.inline) {
            if let Some(v) = self.definition(n) {
                return v;
            }
        }
        if self.lettered(e) {
            if let Expr::Index { name, index } = e {
                return self.lettered_unit(name, index);
            }
            // 文字のほかは数だけの式 (-1)^n
            let one = e.substitute(&|n| self.letters.contains_key(n).then_some(Expr::Num(2.0)));
            if !loose_matrix(&one) && crate::expand::numbers(&[one], &crate::expand::sliders()).is_some() {
                return Some((Shape::Scalar, e.clone()));
            }
        }
        if !self.loose(e) {
            let (r, c) = self.of.as_mut()?(e)?;
            let s = if (r, c) == (1, 1) { Shape::Scalar } else { Shape::Mat(self.fresh(Some(r), 1), self.fresh(Some(c), 1)) };
            return Some((s, e.clone()));
        }
        let bin = |o: BinOp, a: Expr, b: Expr| Expr::Bin(o, Box::new(a), Box::new(b));
        Some(match e {
            Expr::Matrix { rows, cols, items } => {
                let key = self.alike.is_some().then(|| format!("{e:?}"));
                if let Some(v) = key.as_ref().and_then(|k| self.alike.as_ref()?.get(k)) {
                    return Some(v.clone());
                }
                let v = self.blocks(*rows, *cols, items)?;
                if let Some((k, known)) = key.zip(self.alike.as_mut()) {
                    known.insert(k, v.clone());
                }
                return Some(v);
            }
            Expr::Neg(a) => {
                let (s, a) = self.walk(a)?;
                (s, Expr::Neg(Box::new(a)))
            }
            Expr::Bin(o @ (BinOp::Add | BinOp::Sub), a, b) => {
                let ((s, a), (t, b)) = (self.pair(a)?, self.pair(b)?);
                let shape = match (s, t) {
                    (Shape::Mat(r, c), Shape::Mat(p, q)) => {
                        self.same(r, p)?;
                        self.same(c, q)?;
                        s
                    }
                    (Shape::Scalar, Shape::Scalar) => s,
                    // 数と足せる行列は 1 × 1 だけ
                    (Shape::Mat(r, c), _) | (_, Shape::Mat(r, c)) => {
                        self.set(r, 1)?;
                        self.set(c, 1)?;
                        Shape::Scalar
                    }
                };
                (shape, bin(*o, a, b))
            }
            Expr::Bin(BinOp::Mul, a, b) => {
                let ((s, a), (t, b)) = (self.pair(a)?, self.pair(b)?);
                (self.product(s, t)?, bin(BinOp::Mul, a, b))
            }
            Expr::Bin(BinOp::Div, a, b) => {
                let ((s, a), (Shape::Scalar, b)) = (self.pair(a)?, self.pair(b)?) else { return None };
                (s, bin(BinOp::Div, a, b))
            }
            Expr::Bin(BinOp::Pow, a, b) => match &**b {
                Expr::Var(t) if matches!(t.as_str(), "T" | "†" | "∗") => {
                    let (s, a) = self.walk(a)?;
                    let s = if let Shape::Mat(r, c) = s { Shape::Mat(c, r) } else { s };
                    (s, bin(BinOp::Pow, a, (**b).clone()))
                }
                k if !any_atom(k) => {
                    let (s, a) = self.pair(a)?;
                    // 行列のべきの指数は、大きさの文字でない整数
                    if matches!(s, Shape::Mat(..)) && self.lettered(k) {
                        return None;
                    }
                    if let Shape::Mat(r, c) = s {
                        self.same(r, c)?;
                        self.rigid |= !matches!(k, Expr::Num(v) if *v >= 1.0);
                    }
                    (s, bin(BinOp::Pow, a, k.clone()))
                }
                _ => return None,
            },
            // 行列の名前の後の括弧 A(I − E_{12}) は積
            Expr::Apply { name, primes: 0, args } if args.len() == 1 && super::is_factor_name(name) => {
                return self.walk(&bin(BinOp::Mul, Expr::Var(name.clone()), args[0].clone()));
            }
            // 片方の大きさが分かっている ⊗（全体は、もう片方の大きさを、その個数だけ足したもの）
            Expr::Op { op, args } if args.len() == 2 && op == crate::parser::KRONECKER => {
                let ((s, a), (t, b)) = (self.pair(&args[0])?, self.pair(&args[1])?);
                let ((r, c), (p, q)) = (self.lengths(s), self.lengths(t));
                let mut times = |x: usize, y: usize| match (self.size(x), self.size(y)) {
                    (Some(n), _) => Some(self.total(vec![y; n])),
                    (None, Some(n)) => {
                        self.tangled = true;
                        Some(self.total(vec![x; n]))
                    }
                    _ => None,
                };
                let (r, c) = (times(r, p)?, times(c, q)?);
                (Shape::Mat(r, c), Expr::Op { op: op.clone(), args: vec![a, b] })
            }
            // 直和・行列を対角に並べたもの
            Expr::Op { op, args } if args.len() > 1 && (op == crate::parser::DIRECT_SUM || op == "diag") => {
                let (mut high, mut wide, mut made) = (Vec::new(), Vec::new(), Vec::new());
                for a in args {
                    let (s, a) = self.pair(a)?;
                    let (r, c) = self.lengths(s);
                    high.push(r);
                    wide.push(c);
                    made.push(a);
                }
                (Shape::Mat(self.total(high), self.total(wide)), Expr::Op { op: op.clone(), args: made })
            }
            Expr::Op { op, args } if args.len() == 1 => {
                let (s, a) = self.walk(&args[0])?;
                let made = |a: Expr| Expr::Op { op: op.clone(), args: vec![a] };
                match (op.as_str(), s) {
                    ("transpose", Shape::Mat(r, c)) => (Shape::Mat(c, r), made(a)),
                    ("inv" | "adj" | "det" | "tr", Shape::Mat(r, c)) => {
                        self.same(r, c)?;
                        self.rigid |= op != "tr";
                        (if matches!(op.as_str(), "inv" | "adj") { s } else { Shape::Scalar }, made(a))
                    }
                    ("rank" | "norm", Shape::Mat(..)) => (Shape::Scalar, made(a)),
                    _ => return None,
                }
            }
            _ => return None,
        })
    }

    fn product(&mut self, s: Shape, t: Shape) -> Option<Shape> {
        let (Shape::Mat(a, b), Shape::Mat(c, d)) = (s, t) else { return Some(if let Shape::Scalar = s { t } else { s }) };
        let one = |me: &Self, k: usize| me.size(k) == Some(1);
        // 並べて書いた列ベクトルどうしは内積
        if one(self, b) && one(self, d) && !one(self, c) {
            self.same(a, c)?;
            return Some(Shape::Scalar);
        }
        // 組 × 正方行列は、組を横の並びと読む（`linalg::binary` と同じ）
        if one(self, b) && self.size(c).is_some_and(|n| n > 1 && self.size(a) == Some(n) && self.size(d) == Some(n)) {
            return Some(s);
        }
        self.same(b, c)?;
        Some(Shape::Mat(a, d))
    }

    /// 決まった大きさの行列を入れた式。`least` なら、決まらない大きさを一番小さく取る
    fn filled(&self, e: &Expr, least: bool) -> Result<Expr, String> {
        self.filled_in(&self.sys, e, least)
    }

    /// 大きさを `sys` のとおりにした式
    pub(crate) fn filled_in(&self, sys: &System, e: &Expr, least: bool) -> Result<Expr, String> {
        let size = |k: usize| sys.size(k).or_else(|| least.then(|| sys.least(k)));
        let mut made = Vec::with_capacity(self.atoms.len());
        for (a, r, c) in &self.atoms {
            let (Some(rows), Some(cols)) = (size(*r), size(*c)) else { return Err(UNDECIDED.into()) };
            super::linalg::check_numbers(rows, cols)?;
            let mut items = vec![0.0; rows * cols];
            match a {
                Atom::Identity(_) => (0..rows).for_each(|k| items[k * cols + k] = 1.0),
                Atom::Zero => {}
                Atom::Ones(_) => items.fill(1.0),
                Atom::Unit(i, j) if *i > rows || *j > cols => return Err(format!("{rows}×{cols} の行列には、行列単位 E_{{{i}{j}}} はありません")),
                Atom::Unit(i, j) => items[(i - 1) * cols + j - 1] = 1.0,
            }
            made.push(Mat { rows, cols, items: items.into_iter().map(Expr::Num).collect() }.into_expr());
        }
        Ok(self.put(sys, &made, e))
    }

    fn put(&self, sys: &System, made: &[Expr], e: &Expr) -> Expr {
        e.rewrite(&|x| match x {
            Expr::Var(n) => match n.strip_prefix("#unit") {
                Some(k) => made.get(k.parse::<usize>().ok()?).cloned(),
                None => self.letters.get(n).and_then(|k| sys.size(*k)).map(|v| Expr::Num(v as f64)),
            },
            Expr::Op { op, args } => {
                let b = &self.blocks[op.strip_prefix("#block")?.parse::<usize>().ok()?];
                let [Expr::Matrix { rows, cols, items }] = args.as_slice() else { return None };
                let one = |k: usize| sys.size(k) == Some(1);
                let items = items.iter().enumerate().map(|(k, c)| {
                    let v = self.put(sys, made, c);
                    // 1×1 と決まった升は、値が 0 でも、周りに合わせて広げない（1×1 の行列のまま渡す。`matrix_words::exact_one`）
                    if v != *c && one(b.high[k / cols]) && one(b.wide[k % cols]) {
                        Expr::Matrix { rows: 1, cols: 1, items: vec![v] }
                    } else {
                        v
                    }
                });
                Some(Expr::Matrix { rows: *rows, cols: *cols, items: items.collect() })
            }
            _ => None,
        })
    }

    /// 決まらない大きさについて、式の値（行列なら [`System::regular`] の $K$・$C_i$ の成分）が、大きさの式としてどう変わるか
    pub(crate) fn growth(&self, e: &Expr) -> Option<Growth> {
        use Growth::{Fixed, Linear, Powers};
        // 決まった大きさのものだけの式は、数・行列のまま
        let steady = |e: &Expr| {
            let mut names = Vec::new();
            e.collect_vars(&mut names);
            names.iter().all(|n| match n.strip_prefix("#unit").and_then(|k| k.parse::<usize>().ok()) {
                Some(k) => self.size(self.atoms[k].1).is_some() && self.size(self.atoms[k].2).is_some(),
                None => !self.letters.contains_key(n),
            })
        };
        if steady(e) {
            return Some(Fixed);
        }
        let widest = |v: &[Expr]| v.iter().try_fold(Fixed, |s, a| Some(s.wider(self.growth(a)?)));
        Some(match e {
            Expr::Var(n) => match n.strip_prefix("#unit").and_then(|k| k.parse::<usize>().ok()) {
                Some(k) if matches!(self.atoms[k].0, Atom::Identity(_) | Atom::Zero) => Fixed,
                Some(_) => return None,
                None => Linear,
            },
            Expr::Neg(a) => self.growth(a)?,
            Expr::Bin(BinOp::Add | BinOp::Sub, a, b) => match (self.growth(a)?, self.growth(b)?) {
                (a, b) if matches!(a, Powers(_)) || matches!(b, Powers(_)) => Powers(a.terms() + b.terms()),
                (a, b) => a.wider(b),
            },
            Expr::Bin(BinOp::Mul, a, b) => match (self.growth(a)?, self.growth(b)?) {
                (Fixed, g) | (g, Fixed) => g,
                (a, b) => Powers(a.terms() * b.terms()),
            },
            Expr::Bin(BinOp::Div, a, b) if self.growth(b)? == Fixed => self.growth(a)?,
            Expr::Bin(BinOp::Pow, a, k) => match (self.growth(a)?, &**k) {
                (g, Expr::Var(t)) if matches!(t.as_str(), "T" | "†" | "∗") => g,
                (Fixed, k) if steady(k) => Fixed,
                (g, Expr::Num(k)) if (1.0..=6.0).contains(k) && k.fract() == 0.0 => Powers(g.terms().pow(*k as u32)),
                // 0 でない数のべき c^n
                (Fixed, k) if self.growth(k)? == Linear && crate::expand::numbers(std::slice::from_ref(&**a), &crate::expand::sliders()).is_some_and(|v| v[0] != 0.0) => Powers(1),
                _ => return None,
            },
            Expr::Op { op, args } => match (op.as_str(), args.as_slice()) {
                ("transpose", [a]) => self.growth(a)?,
                ("inv", [a]) if self.growth(a)? == Fixed => Fixed,
                // det(K ⊕ C⊗I_s) = det K · (det C)^s、tr・階数は s の 1 次式
                ("det", [a]) if self.growth(a)? == Fixed => Powers(1),
                // 大きさの決まらないのが O だけなら、増えるのは 0 の行と列なので、変わらない
                ("tr" | "rank", [a]) if self.growth(a)? == Fixed && !self.grows_identity(a) => Fixed,
                ("tr" | "rank", [a]) if self.growth(a)? == Fixed => Linear,
                (crate::parser::KRONECKER, [a, b]) if self.growth(a)? == Fixed && self.growth(b)? == Fixed => Fixed,
                (o, v) if o.starts_with("#block") || o == crate::parser::DIRECT_SUM || o == "diag" => widest(v)?,
                _ => return None,
            },
            Expr::Matrix { items, .. } => widest(items)?,
            _ => return None,
        })
    }

    /// 大きさの決まらない単位行列（か、大きさの文字）があるか
    fn grows_identity(&self, e: &Expr) -> bool {
        let mut names = Vec::new();
        e.collect_vars(&mut names);
        names.iter().any(|n| match n.strip_prefix("#unit").and_then(|k| k.parse::<usize>().ok()) {
            Some(k) => self.atoms[k].0 != Atom::Zero && self.size(self.atoms[k].1).is_none(),
            None => self.letters.contains_key(n),
        })
    }

    /// 式の形と、大きさの未知数を入れた式。大きさの合わない式・読めない式は None
    pub(crate) fn read(&mut self, e: &Expr) -> Option<(Shape, Expr)> {
        self.walk(e)
    }

    /// 等式の両辺の大きさは同じ
    pub(crate) fn equal(&mut self, a: Shape, b: Shape) -> Option<()> {
        let ((r, c), (p, q)) = (self.lengths(a), self.lengths(b));
        for (what, x, y) in [("行", r, p), ("列", c, q)] {
            if let (Some(m), Some(n)) = (self.size(x), self.size(y)) {
                if m != n {
                    self.sys.clash = Some(format!("左辺は {m} {what}、右辺は {n} {what}です"));
                    return None;
                }
            }
            self.same(x, y)?;
        }
        Some(())
    }
}

/// 式の値の、決まらない大きさ s への依り方（[`Sizes::growth`]）
#[derive(Clone, Copy, PartialEq, Debug)]
pub(crate) enum Growth {
    /// 変わらない
    Fixed,
    /// 1 次式 $a+bs$
    Linear,
    /// $c^s$・$s\,c^s$ の形の項の和。項の数は、これ以下
    Powers(usize),
}

impl Growth {
    /// 続いた何個の大きさで 0 なら、いつでも 0 か（定数係数の線型の漸化式の階数）
    pub(crate) fn terms(self) -> usize {
        match self {
            Growth::Fixed => 1,
            Growth::Linear => 2,
            Growth::Powers(k) => k,
        }
    }

    /// 並べた成分のどちらにも足りるほう
    fn wider(self, other: Growth) -> Growth {
        match (self, other) {
            (Growth::Fixed, g) | (g, Growth::Fixed) => g,
            (Growth::Linear, Growth::Linear) => Growth::Linear,
            (a, b) => Growth::Powers(a.terms().max(b.terms())),
        }
    }
}

/// 大きさが決まらないときの文
const UNDECIDED: &str = "単位行列 I・1 のベクトル・行列単位の大きさが、式からは決まりません（I_3 のように大きさを書くか、大きさの分かる行列と計算してください）";

/// 大きさを決めて、行列に置き換えた式。`of` は、大きさの書いてある部分の (行, 列)（数は (1, 1)）。大きさの合わない式・読めない式は None
pub(crate) fn sized(e: &Expr, of: &mut dyn FnMut(&Expr) -> Option<(usize, usize)>) -> Option<Result<Expr, String>> {
    let mut s = Sizes { of: Some(of), ..Sizes::default() };
    let (_, made) = s.walk(e)?;
    Some(s.filled(&made, false))
}

/// 展開した式の大きさ
fn literal(e: &Expr) -> Option<(usize, usize)> {
    Some(Mat::of(e).map_or((1, 1), |m| (m.rows, m.cols)))
}

/// 展開した a・b の 2 項の演算。どちらかに $\mathbf 1$・$E_{ij}$ が残っているか、今までの読み方で読めないときの道。使えなければ None
pub(crate) fn joined(op: BinOp, a: &Expr, b: &Expr) -> Option<Result<Expr, String>> {
    let whole = Expr::Bin(op, Box::new(a.clone()), Box::new(b.clone()));
    match sized(&whole, &mut literal)? {
        Ok(e) => Some(value(&e)),
        // もう片方が決まってから
        Err(why) if why == UNDECIDED => Some(Ok(whole)),
        Err(why) => Some(Err(why)),
    }
}

/// 展開が終わっても大きさの決まらない式の値: $E_{ij}$ だけなら一番小さい大きさで。$\mathbf 1$・$E_{ij}$ の無い式は、そのまま
pub(crate) fn settled(e: Expr) -> Result<Expr, String> {
    if Mat::of(&e).is_some() || !mentions(&e) {
        return Ok(e);
    }
    let mut of = literal;
    let mut s = Sizes { of: Some(&mut of), ..Sizes::default() };
    let Some((_, made)) = s.walk(&e) else { return Err(UNDECIDED.into()) };
    let rigid = s.rigid;
    value(&s.filled(&made, !rigid)?)
}

/// 右辺が、大きさか番号を書いた $I_2$・$O_2$・$E_{12}$・$O_{2\times3}$ か、$\mathbf 1$ を使うか（行 $J=E_{21}-E_{12}$ を、行列の定義と読むため。
/// 定義の表を作る途中なので、決めた名前は `taken` に聞く）
pub(crate) fn written(e: &Expr, taken: &dyn Fn(&str) -> bool) -> bool {
    let mut names = Vec::new();
    e.collect_vars(&mut names);
    let sized = |n: &String| {
        let Some((head, rest)) = n.split_at_checked(1) else { return false };
        let word = match head {
            "I" | "O" => matches!(rest.as_bytes(), [b'2'..=b'9']),
            "E" => two_digits(rest).is_some(),
            _ => false,
        };
        word && !taken(head) && !taken(n)
    };
    let zeros = std::cell::Cell::new(false);
    e.rewrite(&|x| {
        if matches!(x, Expr::Index { name, index } if name == "O" && !matches!(**index, Expr::Num(_)) && !taken("O")) {
            zeros.set(true);
        }
        None
    });
    zeros.get() || names.iter().any(|n| n == ONES || sized(n))
}

/// 文字が $E_{ij}$・$\mathbf 1$（と $I$・$O$・転置の印）だけの式か
pub(crate) fn only_units(e: &Expr) -> bool {
    let mut names = Vec::new();
    e.collect_vars(&mut names);
    let unit = |n: &String| atom(&Expr::Var(n.clone())).is_some() || matches!(n.as_str(), "T" | "†" | "∗");
    names.iter().any(|n| matches!(atom(&Expr::Var(n.clone())), Some(Atom::Unit(..) | Atom::Ones(None)))) && names.iter().all(unit)
}

/// 行の全体が $E_{ij}$・$I$・$\mathbf 1$ だけの式（$E_{12}-E_{21}$）なら、その値。ほかの文字があれば、そのまま
pub(crate) fn alone(e: Expr) -> Result<Expr, String> {
    if only_units(&e) {
        return settled(e);
    }
    Ok(e)
}

/// 大きさの決まった行列だけの式の値
fn value(e: &Expr) -> Result<Expr, String> {
    Ok(match e {
        Expr::Neg(a) => {
            let a = value(a)?;
            Mat::of(&a).map_or_else(|| crate::diff::neg(a.clone()), |m| m.negated().into_expr())
        }
        Expr::Bin(BinOp::Pow, a, k) => {
            let a = value(a)?;
            let Some(m) = Mat::of(&a) else { return Ok(Expr::Bin(BinOp::Pow, Box::new(a), k.clone())) };
            match &**k {
                Expr::Var(t) if t == "T" => m.transpose().into_expr(),
                Expr::Var(_) => m.dagger().into_expr(),
                Expr::Num(v) if v.fract() == 0.0 && v.abs() < 1e9 => m.power(*v as i64, super::MAX_NODES)?.into_expr(),
                _ => return Err("行列のべきは、整数にしてください".into()),
            }
        }
        Expr::Bin(op, a, b) => {
            let (a, b) = (value(a)?, value(b)?);
            match settled_binary(*op, &a, &b)? {
                Some(v) => v,
                None => Expr::Bin(*op, Box::new(a), Box::new(b)),
            }
        }
        e => e.clone(),
    })
}

/// 展開する前の式に、大きさを決めた行列を入れる（厳密値の道）。$\mathbf 1$・$E_{ij}$ が無ければ None
pub(crate) fn opened(e: &Expr, params: &crate::eval::Params) -> Option<Expr> {
    // 番号をコンマで書いた E_{1,2} も、名前 E12 に
    let e = &e.rewrite(&|x| match x {
        Expr::Index { name, index } if name == "E" && free("E") => match &**index {
            Expr::Tuple(v) => match v[..] {
                [Expr::Num(i), Expr::Num(j)] => unit_name(i as i64, j as i64).ok(),
                _ => None,
            },
            _ => None,
        },
        _ => None,
    });
    if !mentions(e) && !open_blocks(e) {
        return None;
    }
    let mut of = |e: &Expr| shape_of(e, params);
    // ⊗ の中の I は、同じ位置の行列と同じ大きさ
    let placed = super::kron_sizes::filled(&[e], &mut of).map(|mut v| v.remove(0));
    let e = placed.as_ref().unwrap_or(e);
    let mut s = Sizes { of: Some(&mut of), inline: true, ..Sizes::default() };
    let made = s.walk(e).and_then(|(_, made)| {
        s.sys.aligned()?;
        s.filled(&made, !s.rigid && s.sys.sums.is_empty()).ok()
    });
    made.or(placed)
}

/// ブロック行列・⊗ の中の、大きさを書かない $I$・$O$ を、式の中で決めた式。無いか、決まらなければ None
pub(crate) fn sized_inside(e: &Expr, params: &crate::eval::Params) -> Option<Expr> {
    if open_blocks(e) { opened(e, params) } else { None }
}

/// 大きさの書いてある式の (行, 列)。数は (1, 1)
pub(crate) fn shape_of(e: &Expr, params: &crate::eval::Params) -> Option<(usize, usize)> {
    if matches!(e, Expr::Const(Constant::E | Constant::Pi | Constant::I) | Expr::Num(_)) {
        return Some((1, 1));
    }
    super::isolated(|| super::expand(e, params)).ok().and_then(|v| literal(&v))
}

/// 大きさを書かない $I$・$O$ を並べたブロック行列があるか（文書 37 の LN9。大きさは、掛ける相手・等式の向こう側からも決まる）。
/// ⊗・⊕ の中の $I$ と、大きさの決まらない定義の名前も
pub(crate) fn open_blocks(e: &Expr) -> bool {
    let found = std::cell::Cell::new(false);
    let _ = e.rewrite(&|x| {
        if found.get() {
            return Some(Expr::Num(0.0));
        }
        found.set(match x {
            Expr::Matrix { items, .. } => items.len() > 1 && items.iter().any(|c| matches!(atom(c), Some(Atom::Identity(_) | Atom::Zero)) || !matches!(c, Expr::Var(_)) && any_atom(c)),
            Expr::Op { op, args } if op == crate::parser::KRONECKER || op == crate::parser::DIRECT_SUM => args.iter().any(any_atom),
            Expr::Var(n) => open_definition(n).is_some(),
            _ => false,
        });
        None
    });
    found.get()
}

/// 定義の名前ごとの答えの覚え（[`open_definition`]）
#[derive(Default)]
struct Opened {
    defs: Option<std::rc::Rc<super::Defs>>,
    open: std::collections::HashMap<String, Option<Expr>>,
}

thread_local! {
    static OPENED: std::cell::RefCell<Opened> = std::cell::RefCell::default();
}

/// 名前の定義の右辺に、右辺だけでは大きさの決まらない $I$・$O$（か、値の無い文字の $I_n$）があれば、その右辺
pub(crate) fn open_definition(name: &str) -> Option<Expr> {
    if !name.starts_with(|c: char| c.is_uppercase()) {
        return None;
    }
    let defs = super::current_defs();
    let Some(super::Def::Value(body)) = defs.get(name) else { return None };
    if matches!(body, Expr::Num(_)) {
        return None;
    }
    let known = OPENED.with(|o| {
        let mut o = o.borrow_mut();
        if !o.defs.as_ref().is_some_and(|d| std::rc::Rc::ptr_eq(d, &defs)) {
            *o = Opened { defs: Some(defs.clone()), open: Default::default() };
        }
        // 自分自身を使う定義で止まるように、調べている間は「無い」
        o.open.get(name).cloned().or_else(|| {
            o.open.insert(name.into(), None);
            None
        })
    });
    known.unwrap_or_else(|| {
        let open = pending(body);
        OPENED.with(|o| o.borrow_mut().open.insert(name.into(), open.clone()));
        open
    })
}

/// 式だけからは、ブロックの大きさが（必ず成り立つ条件では）決まらなければ、その式（⊗ の中の $I$ は決めてから）
fn pending(e: &Expr) -> Option<Expr> {
    let letters = size_letters(e);
    if letters.is_empty() && !open_blocks(e) {
        return None;
    }
    let params = super::sliders();
    let mut of = |e: &Expr| shape_of(e, &params);
    let e = super::kron_sizes::filled(&[e], &mut of).map_or_else(|| e.clone(), |mut v| v.remove(0));
    let mut s = Sizes::reading(&mut of, &letters);
    s.walk(&e)?;
    s.sys.strong()?;
    (!s.sys.open().is_empty()).then_some(e)
}

/// 行列の升に、行列（決めた行列・ベクトルの名前、単位行列・零行列、書いた行列）があるか
pub(crate) fn holds_blocks(items: &[Expr]) -> bool {
    let found = std::cell::Cell::new(false);
    let defs = super::current_defs();
    for e in items {
        e.rewrite(&|x| {
            found.set(found.get() || match x {
                Expr::Matrix { .. } => true,
                Expr::Var(n) => super::is_matrix_name(n) || unsized_unit(x).is_some() || matches!(defs.get(n), Some(super::Def::Value(Expr::Matrix { .. } | Expr::Tuple(_)))),
                _ => false,
            });
            None
        });
    }
    found.get()
}

/// 名前を並べた行列があるか
fn has_blocks(e: &Expr) -> bool {
    let found = std::cell::Cell::new(false);
    e.rewrite(&|x| {
        found.set(found.get() || matches!(x, Expr::Matrix { items, .. } if items.iter().any(|c| matches!(c, Expr::Var(_)))));
        None
    });
    found.get()
}

/// 升の中の、大きさを書かない $I$・$O$ の名前（$-2I$ は I）
fn unsized_name(e: &Expr) -> Option<String> {
    let mut names = Vec::new();
    e.collect_vars(&mut names);
    names.into_iter().find(|n| unsized_unit(&Expr::Var(n.clone())).is_some())
}

/// 大きさを書かない $I$（true）・$O$（false）
pub(crate) fn unsized_unit(e: &Expr) -> Option<bool> {
    match atom(e)? {
        Atom::Identity(None) => Some(true),
        Atom::Zero => Some(false),
        _ => None,
    }
}

/// 式に、行列か、行列かもしれないものがあるか
fn loose_matrix(e: &Expr) -> bool {
    let found = std::cell::Cell::new(any_atom(e));
    e.rewrite(&|x| {
        found.set(found.get() || matches!(x, Expr::Matrix { .. } | Expr::Index { .. } | Expr::Op { .. } | Expr::Apply { .. }));
        None
    });
    found.get()
}

/// $I_n$・$O_{m,n}$ の、値の無い文字（1 文字の小文字）。大きさの決まらない定義の中のものも
pub(crate) fn size_letters(e: &Expr) -> Vec<String> {
    let found = std::cell::RefCell::new(Vec::new());
    e.rewrite(&|x| {
        match x {
            Expr::Index { name, index } if matches!(name.as_str(), "I" | "E" | "O") && free(name) => index.collect_vars(&mut found.borrow_mut()),
            Expr::Var(n) => {
                if let Some(body) = open_definition(n) {
                    found.borrow_mut().extend(size_letters(&body));
                }
            }
            _ => {}
        }
        None
    });
    let mut v = found.into_inner();
    v.sort();
    v.dedup();
    v.retain(|n| n.len() == 1 && matches!(n.as_bytes()[0], b'a'..=b'd' | b'f'..=b'h' | b'j'..=b's') && free(n));
    v
}

/// 大きさの決まらない行列に、数の関数を使おうとしたか
pub(crate) fn unsized_value(e: &Expr) -> Result<(), String> {
    if mentions(e) { Err(UNDECIDED.into()) } else { Ok(()) }
}

/// $e^A$ の成分の、0 との積を 0 に（$tN$ の、べき零の形が見えるように）
pub(crate) fn folded(e: &Expr) -> Expr {
    match e {
        Expr::Neg(a) => crate::diff::neg(folded(a)),
        Expr::Bin(BinOp::Mul, a, b) => crate::diff::mul(folded(a), folded(b)),
        Expr::Bin(BinOp::Add, a, b) => crate::diff::add(folded(a), folded(b)),
        Expr::Bin(BinOp::Sub, a, b) => crate::diff::sub(folded(a), folded(b)),
        Expr::Bin(BinOp::Div, a, b) => crate::diff::div(folded(a), folded(b)),
        Expr::Call(Func::Conj, a) if matches!(a[..], [Expr::Num(_)]) => a[0].clone(),
        e => e.clone(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn var(n: &str) -> Expr {
        Expr::Var(n.into())
    }
    fn bin(o: BinOp, a: Expr, b: Expr) -> Expr {
        Expr::Bin(o, Box::new(a), Box::new(b))
    }
    fn matrix(rows: usize, cols: usize, v: &[f64]) -> Expr {
        Expr::Matrix { rows, cols, items: v.iter().map(|x| Expr::Num(*x)).collect() }
    }
    fn numbers(e: &Expr) -> Vec<f64> {
        crate::expand::numbers(&Mat::of(e).unwrap().items, &crate::eval::Params::new()).unwrap()
    }

    #[test]
    fn sizes_come_from_the_neighbours() {
        let t = |e| bin(BinOp::Pow, e, var("T"));
        let ones = || var("ones");
        // 長方形 A（2×3）の 1·1ᵀ: 左は 2、右は 3
        let a = matrix(2, 3, &[1.0, 2.0, 3.0, 4.0, 5.0, 6.0]);
        let e = joined(BinOp::Sub, &a, &bin(BinOp::Mul, ones(), t(ones()))).unwrap().unwrap();
        assert_eq!(numbers(&e), [0.0, 1.0, 2.0, 3.0, 4.0, 5.0]);
        // E₁₂E₂₁ = E₁₁
        let d = bin(BinOp::Sub, bin(BinOp::Mul, var("E12"), var("E21")), var("E11"));
        assert_eq!(numbers(&settled(d).unwrap()), [0.0; 4]);
        // 1ᵀ1 と I + E₁₂ は、大きさで変わる
        assert!(settled(bin(BinOp::Mul, t(ones()), ones())).is_err());
        assert!(settled(bin(BinOp::Add, var("I"), var("E12"))).is_err());
        // 2×2 の行列に E₁₃ は無い
        let b = matrix(2, 2, &[1.0, 0.0, 0.0, 1.0]);
        assert!(joined(BinOp::Add, &b, &var("E13")).unwrap().is_err());
        // 大きさの合わない積
        assert!(joined(BinOp::Add, &a, &var("E12")).is_none());
    }
}
