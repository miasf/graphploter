//! 掃き出しの値になる名前（文書 37 の LN3）: `rref(A)`・`echelon(A)`・左逆 `linv(A)`・右逆 `rinv(A)`・右に並べた $[A\mid b]$・分解の部品。
//!
//! 成分が有理数（スライダーは今の値）なら分数のまま、ほかは小数（近似。0 とみなす境目は最大の成分 × [`crate::linalg::RANK_TOL`]）。
//! 計算の芯は `fieldnum::elimination`。厳密値の道は、√ などの入った成分のまま同じ芯で計算する（[`exact`]）

use fieldnum::elimination::{self as elim, Arith, Floats, Goal, Grid, Missing, NoLdl};

use crate::equation::format_number;
use crate::eval::Params;
use crate::exact::term::Term;
use crate::expand::linalg::Mat;
use crate::expand::{Expander, Val};
use crate::groebner::Rat;
use crate::linalg::Matrix;
use crate::parser::{BinOp, Expr};

/// 大きな分数の計算
#[derive(Debug, Clone, Copy)]
pub(crate) struct Fractions;

impl Arith for Fractions {
    type E = Rat;
    fn zero(&self) -> Rat {
        Rat::zero()
    }
    fn one(&self) -> Rat {
        Rat::one()
    }
    fn add(&self, a: &Rat, b: &Rat) -> Option<Rat> {
        a.add(b)
    }
    fn mul(&self, a: &Rat, b: &Rat) -> Option<Rat> {
        a.mul(b)
    }
    fn div(&self, a: &Rat, b: &Rat) -> Option<Rat> {
        a.div(b)
    }
    fn neg(&self, a: &Rat) -> Rat {
        a.neg()
    }
    fn is_zero(&self, a: &Rat) -> bool {
        a.is_zero()
    }
    /// ±1 を先に選ぶ（分数が出にくい）
    fn weight(&self, a: &Rat) -> f64 {
        if a.f().abs() == 1.0 && (*a == Rat::one() || a.neg() == Rat::one()) { 1.0 } else { 0.0 }
    }
}

/// 文と式にできる成分
pub(super) trait Shown: Arith {
    fn text(&self, a: &Self::E) -> String;
    fn expr(&self, a: &Self::E) -> Expr;
    fn value(&self, a: &Self::E) -> f64;
    /// 書いた数（`1/3`・`-2`・`0.5`）を読む
    fn read(&self, text: &str) -> Option<Self::E>;
}

/// 分子と分母（十進の字）
fn parts(a: &Rat) -> (String, String) {
    (a.0.numerator().to_string(), a.0.denominator().to_string())
}

pub(super) fn read_rat(text: &str) -> Option<Rat> {
    let t = text.trim().replace('−', "-");
    match t.split_once('/') {
        Some((n, d)) => crate::linalg::literal_rat(n.trim().parse().ok()?)?.div(&crate::linalg::literal_rat(d.trim().parse().ok()?)?),
        None => crate::linalg::literal_rat(t.parse().ok()?),
    }
}

impl Shown for Fractions {
    fn text(&self, a: &Rat) -> String {
        let (n, d) = parts(a);
        let n = n.replace('-', "−");
        if d == "1" { n } else { format!("{n}/{d}") }
    }
    fn expr(&self, a: &Rat) -> Expr {
        let (n, d) = parts(a);
        let part = |s: &str| s.parse::<f64>().ok().filter(|v| v.abs() < 9e15);
        match (part(&n), part(&d)) {
            (Some(n), Some(1.0)) => Expr::Num(n),
            (Some(n), Some(d)) => Expr::Bin(BinOp::Div, Box::new(Expr::Num(n)), Box::new(Expr::Num(d))),
            _ => Expr::Num(a.f()),
        }
    }
    fn value(&self, a: &Rat) -> f64 {
        a.f()
    }
    fn read(&self, text: &str) -> Option<Rat> {
        read_rat(text)
    }
}

impl Shown for Floats {
    fn text(&self, a: &f64) -> String {
        format_number(*a)
    }
    fn expr(&self, a: &f64) -> Expr {
        Expr::Num(*a)
    }
    fn value(&self, a: &f64) -> f64 {
        *a
    }
    fn read(&self, text: &str) -> Option<f64> {
        read_rat(text).map(|r| r.f())
    }
}

/// 数の行列: 分数のままか、近似か
#[derive(Debug, Clone)]
pub(super) enum Numbers {
    Exact(Grid<Rat>),
    Near(Grid<f64>, Floats),
}

/// 成分の種類ごとに同じことをする: `on!(m, f, g => 式)`
macro_rules! on {
    ($m:expr, $f:ident, $g:ident => $body:expr) => {
        match $m {
            $crate::views::elimination::values::Numbers::Exact($g) => {
                let $f = &$crate::views::elimination::values::Fractions;
                $body
            }
            $crate::views::elimination::values::Numbers::Near($g, near) => {
                let $f = near;
                $body
            }
        }
    };
}
pub(super) use on;

impl Numbers {
    /// 成分の式（展開した後）から。スライダーは今の値。座標などの決まらない文字があれば None
    pub(super) fn read(rows: usize, cols: usize, items: &[Expr], params: &Params) -> Option<Numbers> {
        crate::expand::note_names(items);
        Some(Numbers::of(&Matrix::from_items(rows, cols, items, params)?))
    }

    pub(super) fn of(m: &Matrix) -> Numbers {
        match m.rationals() {
            Some(q) => Numbers::Exact(Grid::new(m.rows, m.cols, q)),
            None => Numbers::Near(Grid::new(m.rows, m.cols, m.a.clone()), Floats::of(&m.a, crate::linalg::RANK_TOL)),
        }
    }

    pub(super) fn exact(&self) -> bool {
        matches!(self, Numbers::Exact(_))
    }
}

pub(super) const BIG: &str = "計算が大きすぎます（成分の分数の桁が多くなりすぎました）";

/// 引数 1 つを数の行列に
fn matrix(x: &mut Expander, arg: &Expr, what: &str) -> Result<Numbers, String> {
    let v = x.scalar(arg)?;
    let m = Mat::of(&v).ok_or_else(|| format!("{what} には行列を書いてください"))?;
    Numbers::read(m.rows, m.cols, &m.items, x.params).ok_or_else(|| crate::eval::only_numbers(&m.items, x.params, || format!("{what} の行列の成分は、数とスライダーだけで書いてください")))
}

fn back<F: Shown>(f: &F, g: &Grid<F::E>) -> Expr {
    Mat { rows: g.rows, cols: g.cols, items: g.a.iter().map(|e| f.expr(e)).collect() }.into_expr()
}

fn one<'a>(args: &'a [Expr], what: &str) -> Result<&'a Expr, String> {
    match args {
        [a] => Ok(a),
        _ => Err(format!("{what} の引数は、行列 1 つにしてください")),
    }
}

/// 名前と、その値の作り方
#[derive(Clone, Copy, PartialEq)]
enum What {
    Reduced,
    Echelon,
    Left,
    Right,
}

fn named(op: &str) -> Option<What> {
    Some(match op {
        "rref" => What::Reduced,
        "echelon" => What::Echelon,
        "linv" => What::Left,
        "rinv" => What::Right,
        _ => return None,
    })
}

/// 値の行列（`None` は桁あふれ）
fn made<F: Arith>(f: &F, g: &Grid<F::E>, what: What) -> Option<Result<Grid<F::E>, String>> {
    let missing = |side: &str, line: &str| Err(format!("{side}逆行列はありません（{line}が 1 次独立でない）"));
    Some(match what {
        What::Reduced => Ok(elim::reduce(f, g, g.cols, Goal::Reduced)?.grid),
        What::Echelon => Ok(elim::reduce(f, g, g.cols, Goal::Echelon)?.grid),
        What::Left => elim::left_inverse(f, g)?.map_or_else(|| missing("左", "列"), Ok),
        What::Right => elim::right_inverse(f, g)?.map_or_else(|| missing("右", "行"), Ok),
    })
}

fn call(x: &mut Expander, args: &[Expr], op: &str) -> Result<Val, String> {
    let what = named(op).ok_or("内部エラー: 掃き出しの名前")?;
    let m = matrix(x, one(args, op)?, op)?;
    on!(&m, f, g => Ok(Val::S(back(f, &made(f, g, what).ok_or(BIG)??))))
}

pub(crate) fn rref(x: &mut Expander, args: &[Expr]) -> Result<Val, String> {
    call(x, args, "rref")
}

pub(crate) fn echelon(x: &mut Expander, args: &[Expr]) -> Result<Val, String> {
    call(x, args, "echelon")
}

pub(crate) fn linv(x: &mut Expander, args: &[Expr]) -> Result<Val, String> {
    call(x, args, "linv")
}

pub(crate) fn rinv(x: &mut Expander, args: &[Expr]) -> Result<Val, String> {
    call(x, args, "rinv")
}

/// 右に並べた $[A\mid b]$・$[A\mid I]$（引数は並べるもの。$I$・$E$・$O$ は、決めていなければ $A$ の行の数に合わせた単位行列・零行列）
pub(crate) fn beside(x: &mut Expander, args: &[Expr]) -> Result<Val, String> {
    let (first, rest) = args.split_first().ok_or("内部エラー: 並べる行列")?;
    let v = x.scalar(first)?;
    let mut m = Mat::of(&v).ok_or("[A ∣ b] の A は行列にしてください")?;
    for e in rest {
        let own = |n: &str| x.params.contains_key(n) || crate::expand::is_defined(n);
        let next = match e {
            Expr::Var(n) if matches!(n.as_str(), "I" | "E") && !own(n) => Mat::identity(m.rows),
            Expr::Var(n) if n == "O" && !own(n) => Mat { rows: m.rows, cols: 1, items: vec![Expr::Num(0.0); m.rows] },
            e => {
                let v = x.scalar(e)?;
                match Mat::of(&v) {
                    Some(b) => b,
                    None if m.rows == 1 => Mat { rows: 1, cols: 1, items: vec![v] },
                    None if v == Expr::Num(0.0) => Mat { rows: m.rows, cols: 1, items: vec![v; m.rows] },
                    None => return Err("[A ∣ b] の b は、ベクトルか行列にしてください".into()),
                }
            }
        };
        if next.rows != m.rows {
            return Err(format!("[A ∣ b] の行の数がそろっていません（{} 行と {} 行）", m.rows, next.rows));
        }
        let items = (0..m.rows).flat_map(|i| (0..m.cols).map(|j| m.at(i, j).clone()).chain((0..next.cols).map(|j| next.at(i, j).clone())).collect::<Vec<_>>()).collect();
        m = Mat { rows: m.rows, cols: m.cols + next.cols, items };
    }
    Ok(Val::S(m.into_expr()))
}

// ---------------------------------------------------------------------------
// 分解の部品
// ---------------------------------------------------------------------------

/// 分解の種類
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Split {
    /// $A=LU$（行を入れ替えない）
    Lu,
    /// $PA=LU$
    Plu,
    /// $A=LDL^{\mathsf T}$
    Ldl,
    /// $A=CR$
    Cr,
}

impl Split {
    const ALL: [Split; 4] = [Split::Lu, Split::Plu, Split::Ldl, Split::Cr];

    /// 部品の順番（名前を並べるときも、この順）
    pub(super) fn names(self) -> &'static [&'static str] {
        match self {
            Split::Lu => &["L", "U"],
            Split::Plu => &["P", "L", "U"],
            Split::Ldl => &["L", "D"],
            Split::Cr => &["C", "R"],
        }
    }

    /// 命令の名前
    pub(super) fn command(self) -> &'static str {
        match self {
            Split::Lu => "lu",
            Split::Plu => "plu",
            Split::Ldl => "ldl",
            Split::Cr => "cr",
        }
    }

    pub(super) fn of_command(name: &str) -> Option<Split> {
        Split::ALL.into_iter().find(|s| s.command() == name)
    }

    pub(super) fn code(self) -> usize {
        Split::ALL.iter().position(|s| *s == self).unwrap_or(0)
    }
}

/// 分解の部品の全部（[`Split::names`] の順）。無ければ理由
pub(super) fn split<F: Arith>(f: &F, g: &Grid<F::E>, how: Split) -> Option<Result<Vec<Grid<F::E>>, String>> {
    Some(Ok(match how {
        Split::Plu => {
            let d = elim::plu(f, g)?;
            vec![d.p(f), d.l, d.u]
        }
        Split::Lu => match elim::lu(f, g)? {
            Ok(d) => vec![d.l, d.u],
            Err(Missing::Never(k)) => {
                return Some(Err(format!("行を入れ替えない A = LU はありません（左上の {k}×{k} の小行列で、ピボットが足りなくなります）。行を入れ替える PA = LU ならできます")))
            }
            Err(Missing::Unknown) => return Some(Err("行を入れ替えない A = LU（L の対角が 1）は見つかりません。行を入れ替える PA = LU ならできます".into())),
        },
        Split::Ldl => {
            if g.rows != g.cols {
                return Some(Err(format!("A = LDLᵀ は対称行列で使えます（{}×{} の行列です）", g.rows, g.cols)));
            }
            match elim::ldl(f, g)? {
                Ok((l, d)) => {
                    let n = g.rows;
                    let a = (0..n * n).map(|k| if k / n == k % n { d[k / n].clone() } else { f.zero() }).collect();
                    vec![l, Grid::new(n, n, a)]
                }
                Err(NoLdl::NotSymmetric(i, j)) => {
                    return Some(Err(format!("A = LDLᵀ は対称行列で使えます（({}, {}) 成分と ({}, {}) 成分が違います）", i + 1, j + 1, j + 1, i + 1)))
                }
                Err(NoLdl::ZeroPivot(k, _)) => {
                    return Some(Err(format!("D が対角の A = LDLᵀ はありません（{} 段目の対角が 0 なのに、その下に 0 でない成分が残ります）", k + 1)))
                }
            }
        }
        Split::Cr => match elim::cr(f, g)? {
            Some((c, r)) => vec![c, r],
            None => return Some(Err("零行列なので、A = CR の C には列がありません（階数 0）".into())),
        },
    }))
}

/// `@elimpart(番号, A)`: 分解の部品 1 つ（番号は 分解 × 10 ＋ 部品）。定義の行 `PA=LU` を書き直した文に出る
pub(crate) fn part(x: &mut Expander, args: &[Expr]) -> Result<Val, String> {
    let (how, k, arg) = part_args(args).ok_or("内部エラー: 分解の部品")?;
    let m = matrix(x, arg, "分解")?;
    on!(&m, f, g => Ok(Val::S(back(f, &split(f, g, how).ok_or(BIG)??[k]))))
}

fn part_args(args: &[Expr]) -> Option<(Split, usize, &Expr)> {
    let [Expr::Num(code), arg] = args else { return None };
    let how = *Split::ALL.get(*code as usize / 10)?;
    let k = *code as usize % 10;
    (k < how.names().len()).then_some((how, k, arg))
}

// ---------------------------------------------------------------------------
// 厳密値の道
// ---------------------------------------------------------------------------

/// 厳密な成分（√2 など）の計算。0 かは値の区間で決める
struct Terms;

impl Arith for Terms {
    type E = Term;
    fn zero(&self) -> Term {
        Term::zero()
    }
    fn one(&self) -> Term {
        Term::one()
    }
    fn add(&self, a: &Term, b: &Term) -> Option<Term> {
        Some(crate::exact::term::add(vec![a.clone(), b.clone()]))
    }
    fn mul(&self, a: &Term, b: &Term) -> Option<Term> {
        Some(crate::exact::term::mul(vec![a.clone(), b.clone()]))
    }
    fn div(&self, a: &Term, b: &Term) -> Option<Term> {
        Some(crate::exact::term::mul(vec![a.clone(), crate::exact::term::pow(b.clone(), Term::int(-1))]))
    }
    fn neg(&self, a: &Term) -> Term {
        crate::exact::term::neg(a.clone())
    }
    fn is_zero(&self, a: &Term) -> bool {
        crate::exact::matrix::is_zero(a)
    }
    fn weight(&self, a: &Term) -> f64 {
        if *a == Term::one() || *a == Term::int(-1) { 1.0 } else { 0.0 }
    }
}

/// 厳密値の道で使う名前か
pub(crate) fn is_name(op: &str) -> bool {
    named(op).is_some() || op == "elimpart"
}

/// 厳密値の道の値（`args` は構文木、`value` は最後の引数の厳密な値）
pub(crate) fn exact(op: &str, args: &[Expr], value: &Term) -> Result<Term, String> {
    use crate::exact::matrix::EMat;
    let m = EMat::of_term(value).ok_or_else(|| format!("{op} には行列を書いてください"))?;
    // 文字が残っていると、割った文字が 0 の場合を落とす
    if !m.a.iter().all(Term::is_number) {
        return Err("文字の残った行列の掃き出しは、文字の値で場合が分かれます（⚙ の「掃き出し」に場合の表が出ます）".into());
    }
    let g = Grid::new(m.rows, m.cols, m.a);
    let out = match (named(op), part_args(args)) {
        (Some(what), _) => made(&Terms, &g, what).ok_or(BIG)??,
        (None, Some((how, k, _))) => split(&Terms, &g, how).ok_or(BIG)??.swap_remove(k),
        _ => return Err("内部エラー: 掃き出しの名前".into()),
    };
    Ok(EMat { rows: out.rows, cols: out.cols, a: out.a }.into_term())
}
