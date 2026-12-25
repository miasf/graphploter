//! 外積代数の式の値の型（文書 40 の D2）: 数・$\Lambda V$ の元・テンソル・商の類・線型写像・空間。
//!
//! 演算は、型と次元をそろえてから `fieldnum::exterior` を呼ぶだけ。符号の計算はここには無い。

use fieldnum::exterior::tensor::{Quotient, Tensor};
use fieldnum::exterior::{self as core, binomial, Ext, Matrix};

use fieldnum::canonical::Ring;

use super::scalar::{power, Scalars, C};
use crate::exact::num::{Int, Rat};

/// 読めなかった理由
#[derive(Debug, Clone, PartialEq)]
pub(super) enum Halt {
    /// 外積代数の行でない（今までの道へ）
    Not,
    /// 外積代数の式としては読めない理由
    Say(String),
    /// 仕事の量か、並びの数があふれた
    Big,
}

pub(super) type Got<T> = Result<T, Halt>;

pub(super) fn say<T>(text: impl Into<String>) -> Got<T> {
    Err(Halt::Say(text.into()))
}

impl Halt {
    pub fn text(&self) -> String {
        match self {
            Halt::Not => "この式は、外積の式として読めません".into(),
            Halt::Say(s) => s.clone(),
            Halt::Big => "計算が大きすぎて、正確な答えを出せません".into(),
        }
    }
}

/// $\Lambda V$ の元。`dim` は $V$ の次元（$e_1\wedge e_2$ だけの式のように、決まっていなければ None）
#[derive(Debug, Clone, PartialEq)]
pub(super) struct Elem {
    pub dim: Option<usize>,
    pub x: Ext<C>,
    /// $\Lambda V^*$ の元か（双対の基底 $e^i$ で書いた元）
    pub dual: bool,
}

/// $T(V)$ の元
#[derive(Debug, Clone, PartialEq)]
pub(super) struct Ten {
    pub dim: Option<usize>,
    pub x: Tensor<C>,
}

/// 写像の、作用する次数
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Grade {
    /// $\Lambda^kV$ に作用する。1 はもとの写像
    K(usize),
    /// $\Lambda V$ の全部
    All,
}

/// 写像の決め方
#[derive(Debug, Clone, PartialEq)]
pub(super) enum How {
    /// 行列 $T$ の誘導する $\Lambda^kT$
    Induced(Matrix<C>),
    /// 基底 $e_I$（辞書の順）についての行列
    Table(Matrix<C>),
    /// $c\cdot\mathrm{id}$（空間の大きさは相手に合わせる）
    Scalar(C),
}

/// 線型写像 $\Lambda^kV\to\Lambda^kW$
#[derive(Debug, Clone, PartialEq)]
pub(super) struct Map {
    pub grade: Grade,
    pub how: How,
}

/// 空間の種類
#[derive(Debug, Clone, PartialEq)]
pub(super) enum Kind {
    Base,
    /// $\Lambda^kV$
    Power(usize),
    /// $\Lambda V$
    Whole,
    /// 次数 lo から hi までの直和（$\Lambda V$ の全部でないもの）
    Graded(usize, usize),
    /// $V^{\otimes r}$
    Tensors(usize),
    /// $T(V)$
    Free,
    /// 外積代数でない商 $T(V)/I$（[`super::read::Reader`] の持つ商）
    Divided,
    /// クリフォード代数 $\operatorname{Cl}(V,g)$ と、計量（次元だけを聞いたときは None）
    Clifford(Option<Matrix<C>>),
}

/// 係数の体
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Field {
    Q,
    R,
    C,
    P(u64),
}

/// 空間 $\Lambda^k(K^n)$ など
#[derive(Debug, Clone, PartialEq)]
pub(super) struct Space {
    pub field: Field,
    pub n: usize,
    pub kind: Kind,
    /// もとの空間が双対 $V^*$ か
    pub dual: bool,
}

/// 式の値
#[derive(Debug, Clone, PartialEq)]
pub(super) enum Value {
    Num(C),
    Elem(Elem),
    Ten(Ten),
    /// 商 $T(V)/I$ の類（代表）
    Class(Ten),
    Map(Map),
    Space(Space),
    /// 次元か次数が文字の空間
    General(super::general::General),
    /// 両側イデアル（生成元の関係）
    Ideal(Box<Quotient<Rat>>),
}

/// 並べる数の上限（行列の成分・テンソルの語）
pub(super) const MANY: usize = 4096;

impl Field {
    pub fn plain(self) -> String {
        match self {
            Field::Q => "ℚ".into(),
            Field::R => "ℝ".into(),
            Field::C => "ℂ".into(),
            Field::P(p) => format!("𝔽{}", super::say::below(p as usize)),
        }
    }

    pub fn p(self) -> Option<u64> {
        if let Field::P(p) = self { Some(p) } else { None }
    }
}

impl Space {
    /// 次元（無限なら None）
    pub fn dimension(&self) -> Got<Option<Int>> {
        Ok(Some(match self.kind {
            Kind::Base => Int::from(self.n),
            Kind::Power(k) => {
                if k <= self.n && k.min(self.n - k) > 5000 {
                    return Err(Halt::Big);
                }
                super::scalar::binomial(self.n as u64, k as u64)
            }
            Kind::Graded(lo, hi) if self.n <= 2000 => (lo..=hi.min(self.n)).fold(Int::ZERO, |s, k| s + super::scalar::binomial(self.n as u64, k as u64)),
            Kind::Graded(..) => return Err(Halt::Big),
            Kind::Whole | Kind::Clifford(_) if self.n > 50_000 => return Err(Halt::Big),
            Kind::Whole | Kind::Clifford(_) => power(2, self.n),
            Kind::Tensors(r) if r > 20_000 => return Err(Halt::Big),
            Kind::Tensors(r) => power(self.n as u64, r),
            Kind::Free if self.n == 0 => Int::ONE,
            Kind::Free | Kind::Divided => return Ok(None),
        }))
    }
}

fn dims(a: Option<usize>, b: Option<usize>) -> Got<Option<usize>> {
    match (a, b) {
        (Some(m), Some(n)) if m != n => say(format!("{m} 次元の空間の元と {n} 次元の空間の元は、一緒に計算できません")),
        _ => Ok(a.or(b)),
    }
}

/// 番号が、決めた次元に収まるか
fn fits(dim: Option<usize>, top: Option<usize>) -> Got<()> {
    match (dim, top) {
        (Some(n), Some(k)) if k >= n => say(format!("e{} は、{n} 次元の空間にありません", super::say::below(k + 1))),
        _ => Ok(()),
    }
}

impl Elem {
    /// $\Lambda V$ の元
    pub fn new(dim: Option<usize>, x: Ext<C>) -> Elem {
        Elem { dim, x, dual: false }
    }

    /// 一緒に計算できるか。返すのは、答えが双対の側か（数は、どちらの側でもある）
    pub fn side(&self, o: &Elem) -> Got<bool> {
        let number = |e: &Elem| e.x.terms.keys().all(Vec::is_empty);
        match (self.dual, o.dual) {
            (a, b) if a == b || number(o) => Ok(a),
            (_, b) if number(self) => Ok(b),
            _ => say("V の元 e₁, e₂, … と、双対 V* の元 e¹, e², … は、足したり ∧ でつないだりできません（形式にベクトルを入れるなら (e^1∧e^2)(u,v) の形です）"),
        }
    }

    pub fn top(&self) -> Option<usize> {
        self.x.terms.keys().flatten().max().copied()
    }

    pub fn vector(s: &Scalars, items: &[C]) -> Elem {
        Elem::new(Some(items.len()), Ext::vector(&s.ring, items))
    }

    /// 1 次の元の成分
    pub fn components(&self, s: &Scalars, n: usize) -> Vec<C> {
        (0..n).map(|i| self.x.at(&s.ring, &[i])).collect()
    }

    /// 次数が k だけか（0 は、どの次数でもある）
    pub fn is_degree(&self, k: usize) -> bool {
        self.x.degree().is_some_and(|d| d.is_none_or(|d| d == k))
    }

    pub fn join(&self, o: &Elem) -> Got<Option<usize>> {
        let dim = dims(self.dim, o.dim)?;
        fits(dim, self.top().max(o.top()))?;
        Ok(dim)
    }
}

impl Ten {
    pub fn top(&self) -> Option<usize> {
        self.x.terms.keys().flatten().max().copied()
    }

    fn join(&self, o: &Ten) -> Got<Option<usize>> {
        let dim = dims(self.dim, o.dim)?;
        fits(dim, self.top().max(o.top()))?;
        Ok(dim)
    }

    /// ベクトルか数を、テンソルに
    pub fn of(v: &Value, s: &Scalars) -> Option<Ten> {
        match v {
            Value::Num(c) => Some(Ten { dim: None, x: Tensor::scalar(&s.ring, c.clone()) }),
            Value::Ten(t) => Some(t.clone()),
            Value::Elem(e) if !e.dual && e.x.terms.keys().all(|k| k.len() <= 1) => Some(Ten { dim: e.dim, x: Tensor { terms: e.x.terms.clone() } }),
            _ => None,
        }
    }
}

fn done<T>(v: Option<T>) -> Got<T> {
    v.ok_or(Halt::Big)
}

impl Map {
    /// 行列の写像
    pub fn plain(m: Matrix<C>) -> Map {
        Map { grade: Grade::K(1), how: How::Induced(m) }
    }

    /// もとの写像の行列
    pub fn matrix(&self) -> Option<&Matrix<C>> {
        match (&self.how, self.grade) {
            (How::Induced(m) | How::Table(m), Grade::K(1)) => Some(m),
            _ => None,
        }
    }

    /// $\Lambda^k$ を付けた写像
    pub fn raised(&self, grade: Grade) -> Got<Map> {
        match (&self.how, self.grade) {
            (How::Induced(m) | How::Table(m), Grade::K(1)) => Ok(Map { grade, how: How::Induced(m.clone()) }),
            (How::Scalar(_), _) => say("Λ を付ける写像は、行列で大きさを決めてください（id の代わりに、単位行列の名前を決めます）"),
            _ => say("Λ を付けられるのは、V から W への写像だけです"),
        }
    }

    /// 基底 $e_I$ についての行列
    pub fn table(&self, s: &Scalars) -> Got<Option<Matrix<C>>> {
        Ok(match (&self.how, self.grade) {
            (How::Scalar(_), _) => None,
            (How::Table(m), _) | (How::Induced(m), Grade::K(1)) => Some(m.clone()),
            (How::Induced(m), Grade::K(k)) => {
                let size = |n: usize| binomial(n, k).filter(|c| *c <= MANY as u128);
                let cells = size(m.rows.len()).zip(size(m.cols)).map(|(a, b)| a * b);
                if cells.is_none_or(|c| c > MANY as u128) {
                    return Err(Halt::Big);
                }
                Some(done(core::compound(&s.ring, m, k, MANY))?)
            }
            (How::Induced(_), Grade::All) => return say("Λ(T) の全部の次数の行列は、Λ²T のように次数を 1 つ書いてください"),
        })
    }

    /// もとの空間 $V$ と $W$ の次元（分かるとき）
    pub fn sizes(&self) -> Option<(usize, usize)> {
        if let How::Induced(m) = &self.how { Some((m.cols, m.rows.len())) } else { None }
    }

    /// 写像の値
    pub fn apply(&self, s: &Scalars, v: &Elem) -> Got<Elem> {
        if v.dual {
            return say("この写像は V の元に使います（双対の側 V* の元は、引き戻しで動きます）");
        }
        if let Grade::K(k) = self.grade {
            if !v.is_degree(k) {
                let given = v.x.degree().flatten().map_or("次数の混じった元".into(), |d| format!("{d} 次の元"));
                return say(match k {
                    1 => format!("この写像はベクトルに使います（{given}には、Λ²T のように次数を付けた写像を使ってください）"),
                    _ => format!("Λ{} の写像は {k} 次の元に使います（{given}です）", super::say::raised(k)),
                });
            }
        }
        match &self.how {
            How::Scalar(c) => Ok(Elem::new(v.dim, v.x.scale(&s.ring, c))),
            How::Induced(m) => {
                fits_map(v, m.cols)?;
                Ok(Elem::new(Some(m.rows.len()), done(core::induced(&s.ring, m, &v.x))?))
            }
            How::Table(m) => {
                let Grade::K(k) = self.grade else { return Err(Halt::Not) };
                // 表の行・列の数から、もとの空間の次元を戻す
                let (from, to) = (base_of(m.cols, k, v.dim)?, base_of(m.rows.len(), k, v.dim)?);
                fits_map(v, from)?;
                let (cols, rows) = (done(core::keys(from, k, MANY))?, done(core::keys(to, k, MANY))?);
                let mut out = Ext::zero();
                for (j, key) in cols.iter().enumerate() {
                    let Some(c) = v.x.terms.get(key) else { continue };
                    rows.iter().zip(m.column(j)).for_each(|(i, a)| out.put(&s.ring, i.clone(), s.ring.mul(&a, c)));
                }
                Ok(Elem::new(Some(to), out))
            }
        }
    }

    /// 合成 $S\circ T$（`self` が S）。2 次以上は、誘導した行列どうしの積で計算する（$\Lambda^k(ST)$ とは別の道）
    pub fn after(&self, s: &Scalars, t: &Map) -> Got<Map> {
        match (&self.how, &t.how) {
            (How::Scalar(c), _) => return t.scaled(s, c),
            (_, How::Scalar(c)) => return self.scaled(s, c),
            _ => {}
        }
        if self.grade != t.grade {
            return say("次数の違う写像どうしは、合成できません");
        }
        if let (Grade::All, How::Induced(a), How::Induced(b)) = (self.grade, &self.how, &t.how) {
            return Ok(Map { grade: Grade::All, how: How::Induced(product(s, a, b)?) });
        }
        let (Some(a), Some(b)) = (self.table(s)?, t.table(s)?) else { return Err(Halt::Not) };
        Ok(Map { grade: self.grade, how: How::Table(product(s, &a, &b)?) })
    }

    pub fn scaled(&self, s: &Scalars, c: &C) -> Got<Map> {
        if let How::Scalar(d) = &self.how {
            return Ok(Map { grade: self.grade, how: How::Scalar(s.ring.mul(c, d)) });
        }
        let Some(m) = self.table(s)? else { return Err(Halt::Not) };
        let rows = m.rows.iter().map(|r| r.iter().map(|x| s.ring.mul(c, x)).collect()).collect();
        Ok(Map { grade: self.grade, how: How::Table(Matrix::new(rows, m.cols)) })
    }

    /// 差（等しいかを調べる・足し算）。片方が $c\cdot\mathrm{id}$ なら、相手の大きさの単位行列
    pub fn plus(&self, s: &Scalars, o: &Map, minus: bool) -> Got<Map> {
        let sign = |c: &C| if minus { s.ring.neg(c) } else { c.clone() };
        if let (How::Scalar(a), How::Scalar(b)) = (&self.how, &o.how) {
            return Ok(Map { grade: self.grade, how: How::Scalar(s.ring.add(a, &sign(b))) });
        }
        // 写像どうしを比べるときは、全部の次数で同じこと = もとの写像の次数ごとの表が同じこと
        if self.grade != o.grade && !matches!(self.how, How::Scalar(_)) && !matches!(o.how, How::Scalar(_)) {
            return say("次数の違う写像どうしは、足したり比べたりできません");
        }
        let (a, b) = (self.table(s)?, o.table(s)?);
        let unit = |c: &C, like: &Matrix<C>| -> Got<Matrix<C>> {
            if like.rows.len() != like.cols {
                return say("行き先の空間が違う写像は、id の定数倍と比べられません");
            }
            Ok(Matrix::new((0..like.cols).map(|i| (0..like.cols).map(|j| if i == j { c.clone() } else { s.ring.zero() }).collect()).collect(), like.cols))
        };
        let (a, b) = match (a, b, &self.how, &o.how) {
            (Some(a), Some(b), ..) => (a, b),
            (Some(a), None, _, How::Scalar(c)) => { let b = unit(c, &a)?; (a, b) }
            (None, Some(b), How::Scalar(c), _) => (unit(c, &b)?, b),
            _ => return Err(Halt::Not),
        };
        if (a.rows.len(), a.cols) != (b.rows.len(), b.cols) {
            return say(format!("大きさの違う写像（{}×{} と {}×{}）は、足したり比べたりできません", a.rows.len(), a.cols, b.rows.len(), b.cols));
        }
        let rows = a.rows.iter().zip(&b.rows).map(|(p, q)| p.iter().zip(q).map(|(x, y)| s.ring.add(x, &sign(y))).collect()).collect();
        let grade = if matches!(self.how, How::Scalar(_)) { o.grade } else { self.grade };
        Ok(Map { grade, how: How::Table(Matrix::new(rows, a.cols)) })
    }
}

fn fits_map(v: &Elem, from: usize) -> Got<()> {
    if v.dim.is_some_and(|n| n != from) {
        return say(format!("{from} 次元の空間からの写像に、{} 次元の空間の元は渡せません", v.dim.unwrap_or(0)));
    }
    fits(Some(from), v.top())
}

/// $\binom nk=$ `count` になる n（表の大きさから、もとの空間の次元）。小さい表で決まらないときは、渡した元の次元
fn base_of(count: usize, k: usize, given: Option<usize>) -> Got<usize> {
    let fit = |n: &usize| binomial(*n, k) == Some(count as u128);
    given.filter(fit).or_else(|| (k..=k + count).find(fit)).map_or_else(|| say("写像の行列の大きさが、Λ の次元と合いません"), Ok)
}

pub(super) fn product(s: &Scalars, a: &Matrix<C>, b: &Matrix<C>) -> Got<Matrix<C>> {
    if a.cols != b.rows.len() {
        return say(format!("{}×{} の行列と {}×{} の行列は掛けられません", a.rows.len(), a.cols, b.rows.len(), b.cols));
    }
    let dot = |r: &Vec<C>, j: usize| r.iter().zip(&b.rows).filter(|(x, _)| !s.ring.is_zero(x)).fold(s.ring.zero(), |sum, (x, row)| s.ring.add(&sum, &s.ring.mul(x, &row[j])));
    let rows = a.rows.iter().map(|r| (0..b.cols).map(|j| dot(r, j)).collect()).collect();
    if s.stopped() { Err(Halt::Big) } else { Ok(Matrix::new(rows, b.cols)) }
}

impl Value {
    /// $\Lambda V$ の元として（数は 0 次の元）
    pub fn element(&self, s: &Scalars) -> Option<Elem> {
        match self {
            Value::Num(c) => Some(Elem::new(None, Ext::scalar(&s.ring, c.clone()))),
            Value::Elem(e) => Some(e.clone()),
            _ => None,
        }
    }

    pub fn what(&self) -> &'static str {
        match self {
            Value::Num(_) => "数",
            Value::Elem(e) if e.dual => "双対の側の元",
            Value::Elem(e) if e.is_degree(1) => "ベクトル",
            Value::Elem(_) => "外積代数の元",
            Value::Ten(_) => "テンソル",
            Value::Class(_) => "商の類",
            Value::Map(_) => "写像",
            Value::Space(_) | Value::General(_) => "空間",
            Value::Ideal(_) => "イデアル",
        }
    }

    pub fn plus(&self, s: &Scalars, o: &Value, minus: bool) -> Got<Value> {
        let sign = |c: &C| if minus { s.ring.neg(c) } else { c.clone() };
        match (self, o) {
            (Value::Num(a), Value::Num(b)) => Ok(Value::Num(s.ring.add(a, &sign(b)))),
            (Value::Map(a), Value::Map(b)) => a.plus(s, b, minus).map(Value::Map),
            (Value::Class(a), Value::Class(b)) => Ok(Value::Class(Ten { dim: a.join(b)?, x: a.x.add(&s.ring, &b.x.scale(&s.ring, &sign(&s.ring.one()))) })),
            // 類に、代表の形の 0・テンソルを足すことはできない
            (Value::Class(a), Value::Num(b)) | (Value::Num(b), Value::Class(a)) if s.ring.is_zero(b) => {
                let turned = minus && matches!(self, Value::Num(_));
                Ok(Value::Class(if turned { Ten { dim: a.dim, x: a.x.scale(&s.ring, &s.int(-1)) } } else { a.clone() }))
            }
            (Value::Ten(_), _) | (_, Value::Ten(_)) => {
                let (Some(a), Some(b)) = (Ten::of(self, s), Ten::of(o, s)) else {
                    return say(format!("{}と{}は足せません", self.what(), o.what()));
                };
                Ok(Value::Ten(Ten { dim: a.join(&b)?, x: a.x.add(&s.ring, &b.x.scale(&s.ring, &sign(&s.ring.one()))) }))
            }
            _ => {
                let (Some(a), Some(b)) = (self.element(s), o.element(s)) else {
                    return say(format!("{}と{}は足せません", self.what(), o.what()));
                };
                let x = if minus { a.x.sub(&s.ring, &b.x) } else { a.x.add(&s.ring, &b.x) };
                Ok(Value::Elem(Elem { dim: a.join(&b)?, x, dual: a.side(&b)? }))
            }
        }
    }

    pub fn scaled(&self, s: &Scalars, c: &C) -> Got<Value> {
        Ok(match self {
            Value::Num(a) => Value::Num(s.ring.mul(c, a)),
            Value::Elem(e) => Value::Elem(Elem { dim: e.dim, x: e.x.scale(&s.ring, c), dual: e.dual }),
            Value::Ten(t) => Value::Ten(Ten { dim: t.dim, x: t.x.scale(&s.ring, c) }),
            Value::Class(t) => Value::Class(Ten { dim: t.dim, x: t.x.scale(&s.ring, c) }),
            Value::Map(m) => Value::Map(m.scaled(s, c)?),
            Value::Space(_) | Value::General(_) | Value::Ideal(_) => return say(format!("{}には、数を掛けられません", self.what())),
        })
    }

    pub fn wedge(&self, s: &Scalars, o: &Value) -> Got<Value> {
        let (Some(a), Some(b)) = (self.element(s), o.element(s)) else {
            return say(format!("{}と{}の外積はありません", self.what(), o.what()));
        };
        let dim = a.join(&b)?;
        Ok(Value::Elem(Elem { dim, dual: a.side(&b)?, x: done(a.x.wedge(&s.ring, &b.x))? }))
    }

    pub fn tensor(&self, s: &Scalars, o: &Value) -> Got<Value> {
        let (Some(a), Some(b)) = (Ten::of(self, s), Ten::of(o, s)) else {
            return say(format!("{}と{}の ⊗ は、まだ使えません", self.what(), o.what()));
        };
        let dim = a.join(&b)?;
        if a.x.terms.len().saturating_mul(b.x.terms.len()) > 40 * MANY {
            return Err(Halt::Big);
        }
        Ok(Value::Ten(Ten { dim, x: done(a.x.product(&s.ring, &b.x))? }))
    }
}
