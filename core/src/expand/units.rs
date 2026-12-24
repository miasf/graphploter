//! 大きさを書かない行列（文書 37 の LN1）: 単位行列 $I$・零行列 $O$・成分が全部 1 のベクトル $\mathbf 1$（名前 `ones`）・行列単位 $E_{ij}$（名前 `E12`）。
//!
//! 式の中の大きさを未知数にして、積・和の決まり（内側がそろう・両方が同じ大きさ）から決める（[`sized`]）。$I-\frac13\mathbf 1\mathbf 1^{\mathsf T}$ のような、
//! 大きさの分からないものどうしの式は、そのまま残しておき、大きさの分かる行列に出会ったとき（[`super::linalg::binary`]）に決める。
//! 行の終わりまで決まらなければ、$E_{ij}$ だけの式は番号の入る一番小さい大きさで（0 の行と列を足しても、積・和・転置・トレースは変わらない）、
//! ほかは「大きさが決まりません」と言う（[`settled`]）

use super::linalg::{settled_binary, Mat};
use crate::functions::Func;
use crate::parser::{BinOp, Constant, Expr};
use crate::views::matrix_words::{free, given};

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
enum Shape {
    Scalar,
    /// 行・列の大きさの未知数の番号
    Mat(usize, usize),
}

/// 大きさの未知数の連立（同じ大きさのものをまとめる）
#[derive(Default)]
struct Sizes<'a> {
    parent: Vec<usize>,
    known: Vec<Option<usize>>,
    /// 番号が入るために要る大きさ
    least: Vec<usize>,
    atoms: Vec<(Atom, usize, usize)>,
    /// 全体の大きさ ＝ 並べたブロックの大きさの和
    sums: Vec<(usize, Vec<usize>)>,
    /// 0 の行と列を足すと値が変わる演算（逆行列・行列式・$I$・$\mathbf 1$）があった
    rigid: bool,
    of: Option<&'a mut dyn FnMut(&Expr) -> Option<(usize, usize)>>,
}

impl Sizes<'_> {
    fn fresh(&mut self, known: Option<usize>, least: usize) -> usize {
        self.parent.push(self.parent.len());
        self.known.push(known);
        self.least.push(least);
        self.parent.len() - 1
    }

    fn root(&self, mut k: usize) -> usize {
        while self.parent[k] != k {
            k = self.parent[k];
        }
        k
    }

    fn size(&self, k: usize) -> Option<usize> {
        self.known[self.root(k)]
    }

    /// 2 つの大きさが同じ。違うと分かっていれば None
    fn same(&mut self, a: usize, b: usize) -> Option<()> {
        let (a, b) = (self.root(a), self.root(b));
        if a == b {
            return Some(());
        }
        let known = match (self.known[a], self.known[b]) {
            (Some(x), Some(y)) if x != y => return None,
            (x, y) => x.or(y),
        };
        self.parent[b] = a;
        self.known[a] = known;
        self.least[a] = self.least[a].max(self.least[b]);
        Some(())
    }

    fn set(&mut self, k: usize, n: usize) -> Option<()> {
        let one = self.fresh(Some(n), n);
        self.same(k, one)
    }

    /// ブロックの大きさの和から決まるものを、増えなくなるまで決める。合わなければ None
    fn add_up(&mut self) -> Option<()> {
        loop {
            let mut moved = false;
            for k in 0..self.sums.len() {
                let (total, parts) = self.sums[k].clone();
                let known: usize = parts.iter().filter_map(|p| self.size(*p)).sum();
                let open: Vec<usize> = parts.iter().copied().filter(|p| self.size(*p).is_none()).collect();
                match (self.size(total), open.as_slice()) {
                    (Some(n), []) if n != known => return None,
                    (Some(_), []) => continue,
                    (None, []) => self.set(total, known)?,
                    (Some(n), [one]) => self.set(*one, n.checked_sub(known).filter(|n| *n > 0)?)?,
                    _ => continue,
                }
                moved = true;
            }
            if !moved {
                // 同じ大きさを、同じ数のブロックに分けた 2 つ（積の内側・等式の両辺）は、同じ所で分ける
                let pair = (0..self.sums.len()).flat_map(|a| (0..a).map(move |b| (a, b))).find(|(a, b)| {
                    let (x, y) = (&self.sums[*a], &self.sums[*b]);
                    self.root(x.0) == self.root(y.0) && x.1.len() == y.1.len() && x.1.iter().zip(&y.1).any(|(p, q)| self.root(*p) != self.root(*q))
                });
                let Some((a, b)) = pair else { return Some(()) };
                let pairs: Vec<(usize, usize)> = self.sums[a].1.iter().copied().zip(self.sums[b].1.iter().copied()).collect();
                for (p, q) in pairs {
                    self.same(p, q)?;
                }
            }
        }
    }

    /// ブロック行列: 行ごとの高さと、列ごとの幅
    fn blocks(&mut self, rows: usize, cols: usize, items: &[Expr]) -> Option<(Shape, Expr)> {
        let high: Vec<usize> = (0..rows).map(|_| self.fresh(None, 1)).collect();
        let wide: Vec<usize> = (0..cols).map(|_| self.fresh(None, 1)).collect();
        let mut made = Vec::with_capacity(items.len());
        for (k, e) in items.iter().enumerate() {
            let e = if matches!(e, Expr::Num(v) if *v == 0.0) { Expr::Var("O".into()) } else { e.clone() };
            let (s, e) = if matches!(&e, Expr::Var(n) if n == "O") {
                let (r, c) = (self.fresh(None, 1), self.fresh(None, 1));
                self.atoms.push((Atom::Zero, r, c));
                (Shape::Mat(r, c), Expr::Var(format!("#unit{}", self.atoms.len() - 1)))
            } else {
                self.pair(&e)?
            };
            match s {
                Shape::Mat(r, c) => {
                    self.same(high[k / cols], r)?;
                    self.same(wide[k % cols], c)?;
                }
                Shape::Scalar => {
                    self.set(high[k / cols], 1)?;
                    self.set(wide[k % cols], 1)?;
                }
            }
            made.push(e);
        }
        let (total, across) = (self.fresh(None, rows), self.fresh(None, cols));
        self.sums.push((total, high));
        self.sums.push((across, wide));
        Some((Shape::Mat(total, across), Expr::Matrix { rows, cols, items: made }))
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
            self.atoms.push((a, r, c));
            return Some((Shape::Mat(r, c), Expr::Var(format!("#unit{}", self.atoms.len() - 1))));
        }
        if !any_atom(e) {
            let (r, c) = self.of.as_mut()?(e)?;
            let s = if (r, c) == (1, 1) { Shape::Scalar } else { Shape::Mat(self.fresh(Some(r), 1), self.fresh(Some(c), 1)) };
            return Some((s, e.clone()));
        }
        let bin = |o: BinOp, a: Expr, b: Expr| Expr::Bin(o, Box::new(a), Box::new(b));
        Some(match e {
            Expr::Matrix { rows, cols, items } => return self.blocks(*rows, *cols, items),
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
        let mut made = Vec::with_capacity(self.atoms.len());
        for (a, r, c) in &self.atoms {
            let size = |k: usize| self.size(k).or_else(|| least.then(|| self.least[self.root(k)]));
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
        Ok(e.substitute(&|n| made.get(n.strip_prefix("#unit")?.parse::<usize>().ok()?).cloned()))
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
    let mut of = |e: &Expr| {
        if matches!(e, Expr::Const(Constant::E | Constant::Pi | Constant::I) | Expr::Num(_)) {
            return Some((1, 1));
        }
        super::isolated(|| super::expand(e, params)).ok().and_then(|v| literal(&v))
    };
    let mut s = Sizes { of: Some(&mut of), ..Sizes::default() };
    let (_, made) = s.walk(e)?;
    s.add_up()?;
    let rigid = s.rigid;
    s.filled(&made, !rigid && s.sums.is_empty()).ok()
}

/// 大きさを書かない $I$・$O$ を並べたブロック行列があるか（文書 37 の LN9。大きさは、掛ける相手・等式の向こう側からも決まる）
pub(crate) fn open_blocks(e: &Expr) -> bool {
    let found = std::cell::Cell::new(false);
    let _ = e.rewrite(&|x| {
        if let Expr::Matrix { items, .. } = x {
            found.set(found.get() || items.len() > 1 && items.iter().any(|c| matches!(atom(c), Some(Atom::Identity(_) | Atom::Zero)) || !matches!(c, Expr::Var(_)) && any_atom(c)));
        }
        None
    });
    found.get()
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
