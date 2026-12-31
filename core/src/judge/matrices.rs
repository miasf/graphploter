//! 行列を動く文 $\forall A\in\mathbb R^{m\times n}$・$\exists B\in M_n(\mathbb R)$（文書 35 の DT2）。
//!
//! 行列の変数は、成分の文字を並べた行列に直す（平面の点 $u\in\mathbb R^2$ を成分に直すのと同じ）。式は展開の段（[`crate::expand`]）が
//! 成分ごとの式にし、等式は成分ごとの等式になる。行列の定理は知らない。調べる順は
//!
//! 1. 簡単な行列を入れて、例（∃）・反例（∀）を探す
//! 2. 否定が成り立たないことを式の計算で言う（[`many::never`]）。否定の中の ∃ は新しい文字、∀ は「入れてみる行列」（$A^{-1}$・
//!    $A^{\mathsf T}$・$\operatorname{adj}A$・$I$ など）に替える。入れる行列は一部だけでも、否定が崩れれば確か
//! 3. 残りを、成分の量化の文として今までの判定（[`super::decide`]）に渡す
//!
//! 仮定の等式 $M=N$ には、そこから出る等式（両辺の行列式・$XY=I$ なら $YX=I$・$XY=M$ なら $\det(X)Y=\operatorname{adj}(X)M$）を添える。
//! 新しい条件ではないので、答えは変わらず、式の計算が短くなるだけ。

use std::collections::HashMap;

use super::many::{self, and, literal, or, Sign, C};
use super::{literal as digits, Answer};
use crate::equation::Plot;
use crate::eval::Params;
use crate::exact::mpoly::{Frac, MPoly};
use crate::exact::num::{Int, Rat};
use crate::expand::linalg::Mat;
use crate::functions::Func;
use crate::parser::{BinOp, Chain, Constant, Expr, Formula, Rel, SetE};

/// 行列の全体 $\mathbb R^{r\times c}$ の、集合の名前の頭（`parser.rs` が作る。`ℝ^(2×n)`）
pub(crate) const SPACE: &str = "ℝ^(";
/// 文字の数の上限
const LETTERS: usize = 60;
/// 簡単な行列を入れてみる回数（初め・式の計算で決まらなかった後）
const FIRST: usize = 400;
const MORE: usize = 6000;
/// 今までの判定に渡す文の、文字の数の上限（9 個で 3 秒かかっても決まらない文があった。3 次のアダマールの不等式）
const HANDED: usize = 8;
/// ∃ の残る中身を、行列を入れて調べる回数
const DEEP: usize = 40;

fn num(v: f64) -> Expr {
    Expr::Num(v)
}

fn var(n: &str) -> Expr {
    Expr::Var(n.into())
}

fn bin(op: BinOp, a: Expr, b: Expr) -> Expr {
    Expr::Bin(op, Box::new(a), Box::new(b))
}

fn op(name: &str, a: Expr) -> Expr {
    Expr::Op { op: name.into(), args: vec![a] }
}

/// 行列の全体の、行と列の数
pub(crate) fn space(s: &SetE, params: &Params) -> Option<Result<(usize, usize), String>> {
    let SetE::Named(n) = s else { return None };
    let (r, c) = n.strip_prefix(SPACE)?.strip_suffix(')')?.split_once('×')?;
    let size = |t: &str| -> Result<usize, String> {
        let v = t.parse::<f64>().ok().or_else(|| params.get(t).filter(|v| v.im == 0.0).map(|v| v.re));
        let v = match v {
            Some(v) => v,
            None => match crate::expand::expand(&var(t), params) {
                Ok(Expr::Num(v)) => v,
                _ => return Err(format!("行列の大きさ {t} を決めてください（{t} = 2 のように書くか、スライダーにします）")),
            },
        };
        if v.fract() != 0.0 || v < 1.0 {
            return Err(format!("行列の大きさは、1 以上の整数にしてください（{t} = {v} です）"));
        }
        let most = crate::expand::linalg::MAX_SIZE;
        if v > most as f64 {
            return Err(format!("行列は {most}×{most} までにしてください"));
        }
        Ok(v as usize)
    };
    Some(size(r).and_then(|r| Ok((r, size(c)?))))
}

/// 名前が動く所
#[derive(Clone)]
enum Domain {
    Matrix(usize, usize),
    /// 点の集合（成分の数）
    Points(usize, SetE),
    /// 数（範囲が無ければ実数全体）
    Number(Option<SetE>),
}

impl Domain {
    fn shape(&self) -> (usize, usize) {
        match self {
            Domain::Matrix(r, c) => (*r, *c),
            Domain::Points(n, _) => (*n, 1),
            Domain::Number(_) => (1, 1),
        }
    }
}

/// 成分を並べた値: 1 × 1 は数、1 列は組
pub(crate) fn built(r: usize, c: usize, items: Vec<Expr>) -> Expr {
    Mat { rows: r, cols: c, items }.into_expr()
}

fn identity(n: usize) -> Expr {
    Mat::identity(n).into_expr()
}

/// 変数に値を入れた文。成分 $A_{1,2}$・$A_{12}$・$v_1$ にも
fn fill(f: &Formula, name: &str, (r, c): (usize, usize), value: &Expr) -> Formula {
    let parts: Vec<Expr> = match value {
        Expr::Matrix { items, .. } | Expr::Tuple(items) => items.clone(),
        e => vec![e.clone()],
    };
    let at = |digits: &[usize]| -> Option<Expr> {
        let k = match (digits, c) {
            ([i], 1) => i.checked_sub(1)?,
            ([i, j], _) if (1..=r).contains(i) && (1..=c).contains(j) => (i - 1) * c + j - 1,
            _ => return None,
        };
        parts.get(k).cloned()
    };
    let whole = |e: &Expr| if let Expr::Num(v) = e { (*v >= 1.0 && v.fract() == 0.0).then_some(*v as usize) } else { None };
    let split = |k: usize| if c > 1 && k >= 10 { vec![k / 10, k % 10] } else { vec![k] };
    let f = f.rewrite_exprs(&|e| match e {
        Expr::Index { name: n, index } if n == name => match &**index {
            Expr::Tuple(ix) => at(&ix.iter().map(whole).collect::<Option<Vec<_>>>()?),
            // 和の番号 i の付いた成分 v_i は、番号の値が決まってから取り出す
            k if c == 1 && whole(k).is_none() => Some(Expr::Op { op: "falling".into(), args: vec![value.clone(), k.clone()] }),
            k => at(&split(whole(k)?)),
        },
        // 字句では 1 つの名前 A12・v1（同じ名前の定義・スライダーがあれば、そちら）
        Expr::Var(v) if v != name && r * c > 1 && !crate::expand::is_defined(v) && !crate::expand::is_slider(v) => at(&split(v.strip_prefix(name)?.trim_start_matches('_').parse().ok()?)),
        _ => None,
    });
    crate::logic::substitute(&f, &|v| (v == name).then(|| value.clone()))
}

/// 式の中の名前と、その成分に、値を入れた式
pub(crate) fn placed(e: &Expr, name: &str, shape: (usize, usize), value: &Expr) -> Expr {
    let one = Formula::Chain(Chain { exprs: vec![e.clone()], rels: Vec::new(), pos: vec![0] });
    match fill(&one, name, shape, value) {
        Formula::Chain(mut c) if c.exprs.len() == 1 => c.exprs.remove(0),
        _ => e.clone(),
    }
}

/// 行列の書き方として使う名前（決めていなければ）: 単位行列・零行列・転置の印
fn notation(n: &str, params: &Params) -> bool {
    matches!(n, "T" | "†" | "∗") || matches!(n, "I" | "E" | "O") && !params.contains_key(n) && !crate::expand::is_defined(n)
}

/// 仮定・結論を、成分の文字の条件に直す
struct Reader<'a> {
    params: &'a Params,
    /// 名前 → 文字の番号
    names: HashMap<String, usize>,
    count: usize,
    /// 値を入れられない文字（$\cos\theta$・$\pi$ など）
    fixed: Vec<usize>,
    /// それらについて、いつも成り立つこと
    facts: Vec<C>,
    /// ちょうど直す（仮定から出る等式を添えない・入れてみる行列に替えない）
    exact: bool,
    /// 直せなかった理由
    why: Option<String>,
    /// 量化が残っていた
    inner: bool,
    scope: Vec<(Expr, (usize, usize))>,
}

impl<'a> Reader<'a> {
    fn new(params: &'a Params, exact: bool) -> Reader<'a> {
        Reader { params, names: HashMap::new(), count: 0, fixed: Vec::new(), facts: Vec::new(), exact, why: None, inner: false, scope: Vec::new() }
    }

    fn letter(&mut self, name: String) -> Option<usize> {
        if self.count >= LETTERS {
            return None;
        }
        self.names.insert(name, self.count);
        self.count += 1;
        Some(self.count - 1)
    }

    /// 新しい文字を並べた値
    fn fresh(&mut self, name: &str, (r, c): (usize, usize)) -> Option<Expr> {
        let tag = self.count;
        let items = (0..r * c)
            .map(|k| {
                let n = format!("{name}′{tag}′{k}");
                self.letter(n.clone()).map(|_| Expr::Var(n))
            })
            .collect::<Option<Vec<_>>>()?;
        Some(built(r, c, items))
    }

    fn unknown(&mut self, why: &str) -> C {
        self.why.get_or_insert_with(|| why.into());
        C::Unknown
    }

    fn domain(&mut self, name: &str, range: Option<&SetE>, body: &Formula) -> Result<Domain, String> {
        let Some(s) = range else {
            // 範囲を書かない ∃B (AB = I) の B は、式の中で行列でなければ読めないときだけ行列
            return Ok(match self.guessed(name, body) {
                Some((r, c)) => Domain::Matrix(r, c),
                None => Domain::Number(None),
            });
        };
        if let Some(size) = space(s, self.params) {
            let (r, c) = size?;
            return Ok(Domain::Matrix(r, c));
        }
        let n = crate::logic::arity(s, &crate::expand::set_def).unwrap_or(1);
        Ok(if n > 1 { Domain::Points(n, s.clone()) } else { Domain::Number(Some(s.clone())) })
    }

    /// 大文字 1 つの名前が、外の行列のどれかと同じ大きさ（か、転置の大きさ）の行列としてだけ読めるなら、その大きさ
    fn guessed(&mut self, name: &str, body: &Formula) -> Option<(usize, usize)> {
        if name.chars().count() != 1 || !name.chars().all(|c| c.is_ascii_uppercase()) {
            return None;
        }
        let mut sizes: Vec<(usize, usize)> = Vec::new();
        for (_, (r, c)) in &self.scope {
            for s in [(*c, *r), (*r, *c), (*r, *r), (*c, *c)] {
                if s.0 > 1 && s.1 > 1 && !sizes.contains(&s) {
                    sizes.push(s);
                }
            }
        }
        let reads = |shape: (usize, usize)| {
            let items = (0..shape.0 * shape.1).map(|k| Expr::Var(format!("{name}″{k}"))).collect();
            readable(&fill(body, name, shape, &built(shape.0, shape.1, items)), self.params)
        };
        let fits: Vec<(usize, usize)> = sizes.into_iter().filter(|s| reads(*s)).collect();
        let [one] = fits[..] else { return None };
        crate::expand::add_note(&format!("{name} は {}×{} の行列と読みました", one.0, one.1));
        Some(one)
    }

    // ---- 論理式 ----

    /// f（`pos` が偽なら f の否定）を、成り立つと仮定する条件に
    fn walk(&mut self, f: &Formula, pos: bool) -> C {
        let join = |v: Vec<C>, all: bool| if all { and(v) } else { or(v) };
        match f {
            Formula::True => if pos { C::True } else { C::False },
            Formula::False => if pos { C::False } else { C::True },
            Formula::Not(a) => self.walk(a, !pos),
            Formula::And(v) => {
                let v = v.iter().map(|g| self.walk(g, pos)).collect();
                join(v, pos)
            }
            Formula::Or(v) => {
                let v = v.iter().map(|g| self.walk(g, pos)).collect();
                join(v, !pos)
            }
            Formula::Nand(a, b) => self.walk(&Formula::And(vec![(**a).clone(), (**b).clone()]), !pos),
            Formula::Nor(a, b) => self.walk(&Formula::Or(vec![(**a).clone(), (**b).clone()]), !pos),
            Formula::Implies(a, b) => {
                let (a, b) = (self.walk(a, !pos), self.walk(b, pos));
                join(vec![a, b], !pos)
            }
            Formula::Iff(a, b) => {
                let (yes, no) = (self.walk(a, true), self.walk(a, false));
                let (b_yes, b_no) = (self.walk(b, true), self.walk(b, false));
                if pos { and(vec![or(vec![no, b_yes]), or(vec![yes, b_no])]) } else { or(vec![and(vec![yes, b_no]), and(vec![no, b_yes])]) }
            }
            Formula::Xor(a, b) => self.walk(&Formula::Iff(a.clone(), b.clone()), !pos),
            Formula::Chain(c) => {
                let v = c.rels.iter().enumerate().map(|(k, r)| self.relation(&c.exprs[k], *r, &c.exprs[k + 1], pos)).collect();
                join(v, pos)
            }
            Formula::Ne(a, b) => self.relation(a, Rel::Eq, b, !pos),
            Formula::In(e, s) => self.member(e, s, pos, 0),
            Formula::Quant { exists, var, range, body } => self.quant(*exists == pos, var, range.as_deref(), body, pos),
            _ => self.unknown("集合・番号つきの条件は、行列の文では調べられません"),
        }
    }

    fn quant(&mut self, some: bool, name: &str, range: Option<&SetE>, body: &Formula, pos: bool) -> C {
        if self.exact {
            self.inner = true;
            return C::Unknown;
        }
        let domain = match self.domain(name, range, body) {
            Ok(d) => d,
            Err(e) => return self.unknown(&e),
        };
        let shape = domain.shape();
        if some {
            let Some(value) = self.fresh(name, shape) else { return self.unknown("成分の文字が多すぎます") };
            let guard = self.guard(&value, &domain, true);
            self.scope.push((value.clone(), shape));
            let body = self.walk(&fill(body, name, shape, &value), pos);
            self.scope.pop();
            return and(vec![guard, body]);
        }
        let mut all = Vec::new();
        for value in self.candidates(shape) {
            let guard = self.guard(&value, &domain, false);
            let body = self.walk(&fill(body, name, shape, &value), pos);
            all.push(or(vec![guard, body]));
        }
        and(all)
    }

    /// 値が範囲に入る（`pos` が偽なら入らない）
    fn guard(&mut self, value: &Expr, d: &Domain, pos: bool) -> C {
        match d {
            Domain::Matrix(..) | Domain::Number(None) => if pos { C::True } else { C::False },
            Domain::Points(_, s) | Domain::Number(Some(s)) => self.member(value, s, pos, 0),
        }
    }

    fn member(&mut self, e: &Expr, s: &SetE, pos: bool, depth: usize) -> C {
        let join = |v: Vec<C>, all: bool| if all { and(v) } else { or(v) };
        if depth > 16 {
            return self.unknown("集合の定義が深すぎます");
        }
        if let Some(size) = space(s, self.params) {
            let shape = self.open(e).ok().map(|v| Mat::of(&v).map_or((1, 1), |m| (m.rows, m.cols)));
            return match (size, shape) {
                (Ok(a), Some(b)) => if (a == b) == pos { C::True } else { C::False },
                (Err(why), _) => self.unknown(&why),
                _ => C::Unknown,
            };
        }
        match s {
            SetE::Named(n) => match crate::expand::set_def(n) {
                Some(s) => self.member(e, &s, pos, depth + 1),
                None if order_sign(n).is_some() => self.definite(e, order_sign(n), pos),
                None => self.unknown(&format!("集合 {n} は定義されていません")),
            },
            SetE::Empty => if pos { C::False } else { C::True },
            SetE::Numbers('ℝ') => if pos { C::True } else { C::False },
            SetE::Numbers('ℤ') if pos => match self.open(e).ok().and_then(|e| self.fraction(&e)).filter(|f| f.den.as_constant().is_some()) {
                Some(f) => C::Whole(f.num),
                None => C::Unknown,
            },
            SetE::Interval { lo, hi, lo_open, hi_open } => {
                let mut v = Vec::new();
                for (end, open, low) in [(lo, lo_open, true), (hi, hi_open, false)] {
                    if end.infinity_sign().is_none() {
                        let rel = match (low, open) {
                            (true, true) => Rel::Gt,
                            (true, false) => Rel::Ge,
                            (false, true) => Rel::Lt,
                            (false, false) => Rel::Le,
                        };
                        v.push(self.relation(e, rel, end, pos));
                    }
                }
                join(v, pos)
            }
            SetE::Finite(items) => {
                let v = items.iter().map(|x| self.relation(e, Rel::Eq, x, pos)).collect();
                join(v, !pos)
            }
            SetE::Product(parts) => match e {
                Expr::Tuple(v) if v.len() == parts.len() => {
                    let v = v.iter().zip(parts).map(|(e, s)| self.member(e, s, pos, depth + 1)).collect();
                    join(v, pos)
                }
                _ => self.unknown("直積の成分の数が合いません"),
            },
            SetE::Union(a, b) => {
                let v = vec![self.member(e, a, pos, depth + 1), self.member(e, b, pos, depth + 1)];
                join(v, !pos)
            }
            SetE::Inter(a, b) => {
                let v = vec![self.member(e, a, pos, depth + 1), self.member(e, b, pos, depth + 1)];
                join(v, pos)
            }
            SetE::Diff(a, b) => {
                let v = vec![self.member(e, a, pos, depth + 1), self.member(e, b, !pos, depth + 1)];
                join(v, pos)
            }
            SetE::Complement(a) => self.member(e, a, !pos, depth + 1),
            SetE::Builder { point, cond } => match (point, e) {
                (Expr::Var(v), e) => {
                    let shape = Mat::of(e).map_or((1, 1), |m| (m.rows, m.cols));
                    self.walk(&fill(cond, v, shape, e), pos)
                }
                (Expr::Tuple(vs), Expr::Tuple(es)) if vs.len() == es.len() && vs.iter().all(|v| matches!(v, Expr::Var(_))) => {
                    let at = |n: &str| vs.iter().position(|v| matches!(v, Expr::Var(v) if v == n)).map(|k| es[k].clone());
                    self.walk(&crate::logic::substitute(cond, &at), pos)
                }
                _ => self.unknown("この集合は、行列の文では調べられません"),
            },
            _ => self.unknown("この集合は、行列の文では調べられません"),
        }
    }

    /// 行列の順序 $L\succeq R$（文書 37 の LN1）: $L-R$ が対称で、半正定値は**全部の**主小行列式が 0 以上（先頭のものだけでは足りない）、
    /// 正定値は先頭の主小行列式が正
    fn definite(&mut self, pair: &Expr, sign: Option<(bool, bool)>, pos: bool) -> C {
        let (Some((strict, swap)), Expr::Tuple(v)) = (sign, pair) else { return self.unknown("順序の両辺が読めません") };
        let [l, r] = v.as_slice() else { return self.unknown("ベクトルの順序は、行列の文では調べられません") };
        let (l, r) = if swap { (r, l) } else { (l, r) };
        let zero = |e: &Expr| matches!(e, Expr::Num(v) if *v == 0.0) || matches!(e, Expr::Var(n) if n == "O" && notation("O", self.params));
        let d = if zero(r) { l.clone() } else if zero(l) { Expr::Neg(Box::new(r.clone())) } else { bin(BinOp::Sub, l.clone(), r.clone()) };
        let m = match self.open(&d) {
            Ok(d) => Mat::of(&d),
            Err(e) => return self.unknown(&e),
        };
        let Some(m) = m.filter(|m| m.cols > 1) else { return self.unknown("正定値の順序は、行列どうしで使えます") };
        if m.rows != m.cols {
            return self.unknown("正定値の順序は、正方行列で使えます");
        }
        let n = m.rows;
        if n > 4 {
            return self.unknown("5 次以上の正定値の条件は、計算が大きすぎます");
        }
        let mut all: Vec<Formula> = Vec::new();
        let chain = |a: Expr, r: Rel, b: Expr| Formula::Chain(Chain { exprs: vec![a, b], rels: vec![r], pos: vec![0; 2] });
        for i in 0..n {
            all.extend((0..i).map(|j| chain(m.at(i, j).clone(), Rel::Eq, m.at(j, i).clone())));
        }
        let minor = |s: &[usize]| {
            let items: Vec<Expr> = s.iter().flat_map(|&i| s.iter().map(move |&j| (i, j))).map(|(i, j)| m.at(i, j).clone()).collect();
            if s.len() == 1 { items[0].clone() } else { op("det", built(s.len(), s.len(), items)) }
        };
        for k in 1..=n {
            // 正定値なら、ほかの主小行列式も正（仮定に使うときは、それも添える）
            if strict && !pos {
                all.push(chain(minor(&(0..k).collect::<Vec<_>>()), Rel::Gt, num(0.0)));
            } else {
                all.extend(chosen(n, k).iter().map(|s| chain(minor(s), if strict { Rel::Gt } else { Rel::Ge }, num(0.0))));
            }
        }
        self.walk(&Formula::And(all), pos)
    }

    /// ∀ の変数に入れてみる値（外の行列から作れるもの）
    fn candidates(&mut self, (r, c): (usize, usize)) -> Vec<Expr> {
        let scope = self.scope.clone();
        let mut out: Vec<Expr> = Vec::new();
        let t = |x: &Expr| op("transpose", x.clone());
        for (x, (a, b)) in &scope {
            if (*a, *b) == (r, c) {
                out.push(x.clone());
            }
            if (*b, *a) == (r, c) && r * c > 1 {
                out.push(t(x));
            }
            if a == b && *a > 1 {
                if (r, c) == (*a, *a) {
                    out.extend([op("inv", x.clone()), op("adj", x.clone())]);
                }
                for (y, s) in &scope {
                    if *s == (r, c) && *a == r && !std::ptr::eq(x, y) {
                        out.extend([bin(BinOp::Mul, op("inv", x.clone()), y.clone()), bin(BinOp::Mul, op("adj", x.clone()), y.clone())]);
                    }
                }
                // 余因子行列の列（$\det A=0$ なら $A$ が 0 にするベクトル）
                if (r, c) == (*a, 1) {
                    if let Ok(Expr::Matrix { items, .. }) = self.open(&op("adj", x.clone())) {
                        out.extend((0..*a).map(|j| Expr::Tuple((0..*a).map(|i| items[i * a + j].clone()).collect())));
                    }
                    // 3 次で階数が 1 のとき: 行に直交するベクトル（行と座標軸の外積）
                    if let (3, Ok(Expr::Matrix { items, .. })) = (*a, self.open(x)) {
                        for i in 0..3 {
                            let e = |j: usize| items[i * 3 + j].clone();
                            let minus = |j: usize| Expr::Neg(Box::new(e(j)));
                            out.extend([vec![num(0.0), e(2), minus(1)], vec![minus(2), num(0.0), e(0)], vec![e(1), minus(0), num(0.0)]].map(Expr::Tuple));
                        }
                    }
                }
                if (r, c) == (1, 1) {
                    if let Ok(Expr::Matrix { items, .. }) = self.open(x) {
                        out.push(items[0].clone());
                    }
                    out.extend([op("det", x.clone()), op("tr", x.clone()), bin(BinOp::Div, num(1.0), op("det", x.clone()))]);
                }
            }
        }
        out.push(built(r, c, vec![num(0.0); r * c]));
        if r == c {
            out.push(identity(r));
        } else if c == 1 {
            out.extend((0..r).map(|k| Expr::Tuple((0..r).map(|i| num(f64::from(u8::from(i == k)))).collect())));
        }
        out.truncate(20);
        // 展開した形にしておく（読めないものは入れない）
        out.into_iter().filter_map(|e| self.open(&e).ok()).collect()
    }

    // ---- 式 ----

    /// 成分ごとの式に展開する
    fn open(&mut self, e: &Expr) -> Result<Expr, String> {
        // 0・O・I だけの式は、相手の大きさで決まる
        let (out, near) = crate::expand::expand_exactly(e, self.params);
        match out {
            Ok(_) if near => Err("数値で求めた値は、文の判定には使えません".into()),
            out => out,
        }
    }

    fn relation(&mut self, l: &Expr, r: Rel, m: &Expr, pos: bool) -> C {
        if let Some(c) = self.ranks(l, r, m, pos) {
            return c;
        }
        let (a, b) = match (self.open(l), self.open(m)) {
            (Ok(a), Ok(b)) => (a, b),
            (Err(e), _) | (_, Err(e)) => return self.unknown(&e),
        };
        let (rows, cols, pairs) = match paired(&a, &b, self.params) {
            Ok(Some(v)) => v,
            Ok(None) => return self.compare(&a, r, &b, pos),
            Err(e) => return self.unknown(&e),
        };
        if r != Rel::Eq {
            return self.unknown("行列・ベクトルの大小は、成分では決まりません");
        }
        let v: Vec<C> = pairs.iter().map(|(a, b)| self.compare(a, Rel::Eq, b, pos)).collect();
        if !pos {
            return or(v);
        }
        let mut v = v;
        if !self.exact {
            v.extend(self.follows((l, m), (rows, cols), &pairs));
        }
        and(v)
    }

    /// 仮定の等式 $l=m$（成分の組 `pairs`）から出る等式
    fn follows(&mut self, (l, m): (&Expr, &Expr), (rows, cols): (usize, usize), pairs: &[(Expr, Expr)]) -> Vec<C> {
        let side = |k: usize| built(rows, cols, pairs.iter().map(|p| if k == 0 { p.0.clone() } else { p.1.clone() }).collect());
        let mut out = Vec::new();
        let mut equal = |me: &mut Self, a: Expr, b: Expr| {
            let (Ok(a), Ok(b)) = (me.open(&a), me.open(&b)) else { return };
            match paired(&a, &b, me.params) {
                Ok(Some((_, _, p))) => out.extend(p.iter().map(|(a, b)| me.compare(a, Rel::Eq, b, true))),
                Ok(None) => out.push(me.compare(&a, Rel::Eq, &b, true)),
                Err(_) => {}
            }
        };
        if rows == cols && (2..=4).contains(&rows) {
            equal(self, op("det", side(0)), op("det", side(1)));
        }
        for (e, other) in [(l, side(1)), (m, side(0))] {
            let Expr::Bin(BinOp::Mul, x, y) = e else { continue };
            let (Ok(x), Ok(y)) = (self.open(x), self.open(y)) else { continue };
            let size = |e: &Expr| Mat::of(e).map(|m| (m.rows, m.cols));
            let mul = |a: Expr, b: Expr| bin(BinOp::Mul, a, b);
            let square = |s: Option<(usize, usize)>| s.is_some_and(|(r, c)| r == c && r <= 3);
            if square(size(&x)) {
                equal(self, mul(op("det", x.clone()), y.clone()), mul(op("adj", x.clone()), other.clone()));
            }
            if square(size(&y)) {
                equal(self, mul(op("det", y.clone()), x.clone()), mul(other.clone(), op("adj", y.clone())));
                // XY = cI（c は 0 でない数）なら YX = cI
                let c = Mat::of(&other).filter(|_| square(size(&x))).and_then(|m| {
                    let c = m.at(0, 0).clone();
                    let scalar = (0..rows * rows).all(|k| *m.at(k / rows, k % rows) == if k / rows == k % rows { c.clone() } else { num(0.0) });
                    (scalar && matches!(c, Expr::Num(v) if v != 0.0)).then_some(other.clone())
                });
                if let Some(c) = c {
                    equal(self, mul(y, x), c);
                }
            }
        }
        out.retain(|c| *c != C::Unknown);
        out
    }

    /// 階数の入った関係: $\operatorname{rank}M\ge k$ は、$k$ 次の小行列式のどれかが 0 でないこと。両辺のどこに何個あってもよく
    /// （$\operatorname{rank}(AB)\le\min(\operatorname{rank}A,\operatorname{rank}B)$）、階数のとりうる値の組ごとに分ける。$\dim\ker M$ は、列の数 − 階数
    fn ranks(&mut self, l: &Expr, r: Rel, m: &Expr, pos: bool) -> Option<C> {
        let mut atoms: Vec<Expr> = Vec::new();
        for e in [l, m] {
            let found = std::cell::RefCell::new(Vec::new());
            e.rewrite(&|x| {
                rank_atom(x)?;
                found.borrow_mut().push(x.clone());
                Some(x.clone())
            });
            for x in found.into_inner() {
                if !atoms.contains(&x) {
                    atoms.push(x);
                }
            }
        }
        if atoms.is_empty() || atoms.len() > 4 {
            return None;
        }
        let ways = atoms.iter().map(|x| self.ways(x)).collect::<Option<Vec<_>>>()?;
        let mut all = Vec::new();
        let total: usize = ways.iter().map(Vec::len).product();
        for k in 0..total {
            let mut rest = k;
            let pick: Vec<usize> = ways.iter().map(|w| { let j = rest % w.len(); rest /= w.len(); j }).collect();
            let put = |e: &Expr| e.rewrite(&|x| atoms.iter().position(|a| a == x).map(|i| num(ways[i][pick[i]].0)));
            let (a, b) = (put(l), put(m));
            // 両辺とも数になれば、その場で比べる（min・max も）
            let c = match (whole_number(&a), whole_number(&b)) {
                (Some(a), Some(b)) => {
                    let yes = match r { Rel::Eq => a == b, Rel::Lt => a < b, Rel::Le => a <= b, Rel::Gt => a > b, Rel::Ge => a >= b };
                    if yes == pos { C::True } else { C::False }
                }
                _ => self.relation(&a, r, &b, pos),
            };
            if c == C::False {
                continue;
            }
            all.push(and(pick.iter().zip(&ways).map(|(j, w)| w[*j].1.clone()).chain([c]).collect()));
        }
        Some(or(all))
    }

    /// 階数・核の次元のとりうる値と、その値になる条件
    fn ways(&mut self, e: &Expr) -> Option<Vec<(f64, C)>> {
        let (inner, kernel) = rank_atom(e)?;
        let x = Mat::of(&self.open(inner).ok()?)?;
        let least = x.rows.min(x.cols);
        if least > 4 {
            return None;
        }
        let some = |me: &mut Self, k: usize, pos: bool| -> C {
            if k == 0 {
                return if pos { C::True } else { C::False };
            }
            let mut v = Vec::new();
            for i in chosen(x.rows, k) {
                for j in chosen(x.cols, k) {
                    let items: Vec<Expr> = i.iter().flat_map(|&i| j.iter().map(move |&j| (i, j))).map(|(i, j)| x.at(i, j).clone()).collect();
                    let d = if k == 1 { items[0].clone() } else { me.open(&op("det", built(k, k, items))).unwrap_or(num(f64::NAN)) };
                    v.push(me.compare(&d, Rel::Eq, &num(0.0), !pos));
                }
            }
            if pos { or(v) } else { and(v) }
        };
        Some(
            (0..=least)
                .map(|k| {
                    let above = if k == least { C::True } else { some(self, k + 1, false) };
                    ((if kernel { x.cols - k } else { k }) as f64, and(vec![some(self, k, true), above]))
                })
                .collect(),
        )
    }

    fn compare(&mut self, a: &Expr, r: Rel, b: &Expr, pos: bool) -> C {
        // 両辺が 0 以上の根号・絶対値の積なら、2 乗して比べる（|u·v| ≤ |u||v|・|u∧v| = √det。根号の文字を増やさない）
        let squares = if rooted(a) || rooted(b) { self.square(a).zip(self.square(b)) } else { None };
        let (Some(a), Some(b)) = squares.map_or_else(|| (self.fraction(a), self.fraction(b)), |(a, b)| (Some(a), Some(b))) else { return self.unknown("多項式の条件に直せない式があります") };
        let (a, b, s) = match (r, pos) {
            (Rel::Eq, true) => (a, b, Sign::Eq),
            (Rel::Eq, false) => (a, b, Sign::Ne),
            (Rel::Lt, true) | (Rel::Ge, false) => (a, b, Sign::Lt),
            (Rel::Le, true) | (Rel::Gt, false) => (a, b, Sign::Le),
            (Rel::Gt, true) | (Rel::Le, false) => (b, a, Sign::Lt),
            (Rel::Ge, true) | (Rel::Lt, false) => (b, a, Sign::Le),
        };
        let minus = Frac { num: b.num.neg(), den: b.den };
        let made = a.add(&minus).and_then(|d| literal(d.num, d.den, s));
        made.unwrap_or_else(|_| self.unknown("式が大きすぎます"))
    }

    /// いつも 0 以上と分かる式 e の 2 乗: 根号・絶対値・0 以上の数と、その積・べき・商
    fn square(&mut self, e: &Expr) -> Option<Frac> {
        match e {
            Expr::Num(v) if *v >= 0.0 => {
                let v = self.fraction(e)?;
                v.mul(&v).ok()
            }
            Expr::Call(Func::Abs, a) if a.len() == 1 => {
                let a = self.fraction(&a[0])?;
                a.mul(&a).ok()
            }
            Expr::Call(Func::Sqrt, a) if a.len() == 1 => {
                let v = self.fraction(&a[0])?;
                (sum_of_squares(&a[0]) || v.den.as_constant().is_some_and(|c| c > Rat::ZERO) && many::nonneg(&v.num)).then_some(v)
            }
            Expr::Bin(BinOp::Mul, a, b) => self.square(a)?.mul(&self.square(b)?).ok(),
            Expr::Bin(BinOp::Div, a, b) => self.square(a)?.mul(&self.square(b)?.inv()?).ok(),
            Expr::Bin(BinOp::Pow, a, k) => {
                let k = whole_number(k).filter(|k| (1.0..=16.0).contains(k))?;
                self.square(a)?.pow(k as i64).ok()?
            }
            _ => None,
        }
    }

    /// 展開した式を、文字の分数に。多項式の分数でなければ None
    fn fraction(&mut self, e: &Expr) -> Option<Frac> {
        let constant = |c: Rat| Frac::constant(LETTERS, c);
        Some(match e {
            Expr::Num(v) => constant(digits::exact(*v)?),
            Expr::Var(n) => match self.names.get(n) {
                Some(&i) => Frac::of(MPoly::var(LETTERS, i)),
                None => {
                    let v = self.params.get(n).filter(|v| v.im == 0.0)?;
                    constant(digits::exact(v.re)?)
                }
            },
            Expr::Const(c @ (Constant::Pi | Constant::E)) => {
                let i = self.atom(format!("{c:?}"), |x, _| vec![literal(x.neg(), MPoly::one(LETTERS), Sign::Lt)])?;
                Frac::of(MPoly::var(LETTERS, i))
            }
            Expr::Neg(a) => {
                let a = self.fraction(a)?;
                Frac { num: a.num.neg(), den: a.den }
            }
            Expr::Bin(BinOp::Pow, a, b) => {
                if matches!(**a, Expr::Const(Constant::E)) {
                    return self.function(Func::Exp, b);
                }
                let k = crate::exact::num::as_int(&self.fraction(b)?.num.as_constant()?).and_then(|k| i64::try_from(&k).ok()).filter(|k| k.abs() <= 64)?;
                // |u|² は、根号の文字を作らずに 2 乗の和
                if k > 0 && k % 2 == 0 && rooted(a) {
                    if let Some(v) = self.square(a) {
                        return v.pow(k / 2).ok()?;
                    }
                }
                self.fraction(a)?.pow(k).ok()??
            }
            Expr::Bin(o, a, b) => {
                let (a, b) = (self.fraction(a)?, self.fraction(b)?);
                match o {
                    BinOp::Add => a.add(&b).ok()?,
                    BinOp::Sub => a.add(&Frac { num: b.num.neg(), den: b.den }).ok()?,
                    BinOp::Mul => a.mul(&b).ok()?,
                    _ => a.mul(&b.inv()?).ok()?,
                }
            }
            Expr::Call(f, a) if a.len() == 1 => return self.function(*f, &a[0]),
            _ => return None,
        })
    }

    /// 値を入れられない文字を 1 つ（同じ鍵なら同じ文字）
    fn atom(&mut self, key: String, facts: impl FnOnce(MPoly, usize) -> Vec<Result<C, crate::exact::mpoly::Big>>) -> Option<usize> {
        if let Some(&i) = self.names.get(&key) {
            return Some(i);
        }
        let i = self.letter(key)?;
        self.fixed.push(i);
        self.facts.extend(facts(MPoly::var(LETTERS, i), i).into_iter().flatten());
        Some(i)
    }

    /// $\cos u$・$\sin u$・$e^u$・$\lvert u\rvert$・（$u\ge0$ と分かる）$\sqrt u$ を、いつも成り立つ等式を持つ文字に
    fn function(&mut self, f: Func, u: &Expr) -> Option<Frac> {
        let u = self.fraction(u)?;
        let one = || MPoly::one(LETTERS);
        let key = |f: &str| format!("{f} {:?} / {:?}", u.num.t, u.den.t);
        if u.den.as_constant().is_none() {
            return None;
        }
        let i = match f {
            Func::Cos | Func::Sin => {
                if u.num.is_zero() {
                    return Some(Frac::constant(LETTERS, if f == Func::Cos { Rat::ONE } else { Rat::ZERO }));
                }
                let c = self.atom(key("cos"), |_, _| Vec::new())?;
                let circle = |s: MPoly, _: usize| {
                    let c = MPoly::var(LETTERS, c);
                    let sum = c.mul(&c).and_then(|a| a.add(&s.mul(&s)?)).and_then(|a| a.sub(&one()));
                    vec![sum.and_then(|p| literal(p, one(), Sign::Eq))]
                };
                let s = self.atom(key("sin"), circle)?;
                if f == Func::Cos { c } else { s }
            }
            Func::Exp => {
                if u.num.is_zero() {
                    return Some(Frac::constant(LETTERS, Rat::ONE));
                }
                self.atom(key("exp"), |x, _| vec![literal(x.neg(), one(), Sign::Lt)])?
            }
            Func::Abs => {
                let square = u.num.mul(&u.num).ok()?;
                self.atom(key("abs"), |x, _| vec![literal(x.neg(), one(), Sign::Le), x.mul(&x).and_then(|p| literal(p.sub(&square)?, one(), Sign::Eq))])?
            }
            Func::Sqrt if many::nonneg(&u.num) => {
                let inner = u.num.clone();
                self.atom(key("sqrt"), |x, _| vec![literal(x.neg(), one(), Sign::Le), x.mul(&x).and_then(|p| literal(p.sub(&inner)?, one(), Sign::Eq))])?
            }
            _ => return None,
        };
        Some(Frac::of(MPoly::var(LETTERS, i)))
    }
}

/// 積の因子に、根号か絶対値があるか
fn rooted(e: &Expr) -> bool {
    match e {
        Expr::Call(Func::Sqrt | Func::Abs, _) => true,
        Expr::Bin(BinOp::Mul | BinOp::Div, a, b) => rooted(a) || rooted(b),
        Expr::Bin(BinOp::Pow, a, _) => rooted(a),
        _ => false,
    }
}

/// 式の形から、2 乗の和と分かるか
fn sum_of_squares(e: &Expr) -> bool {
    match e {
        Expr::Num(v) => *v >= 0.0,
        Expr::Bin(BinOp::Pow, _, k) => matches!(&**k, Expr::Num(k) if k.fract() == 0.0 && *k >= 0.0 && k % 2.0 == 0.0),
        Expr::Bin(BinOp::Add, a, b) => sum_of_squares(a) && sum_of_squares(b),
        Expr::Bin(BinOp::Mul, a, b) => a == b || sum_of_squares(a) && sum_of_squares(b),
        _ => false,
    }
}

/// $\operatorname{rank}M$・$\dim\ker M$ の M と、核の次元か
fn rank_atom(e: &Expr) -> Option<(&Expr, bool)> {
    let Expr::Op { op, args } = e else { return None };
    match (op.as_str(), args.as_slice()) {
        ("rank", [m]) => Some((m, false)),
        ("dim", [Expr::Op { op, args }]) if op == "ker" && args.len() == 1 => Some((&args[0], true)),
        _ => None,
    }
}

/// 整数だけの式の値（和・差・積・min・max）
fn whole_number(e: &Expr) -> Option<f64> {
    match e {
        Expr::Num(v) if v.fract() == 0.0 => Some(*v),
        Expr::Neg(a) => Some(-whole_number(a)?),
        Expr::Bin(o, a, b) => {
            let (a, b) = (whole_number(a)?, whole_number(b)?);
            match o { BinOp::Add => Some(a + b), BinOp::Sub => Some(a - b), BinOp::Mul => Some(a * b), _ => None }
        }
        Expr::Call(f @ (Func::Min | Func::Max), v) => {
            let v = v.iter().map(whole_number).collect::<Option<Vec<_>>>()?;
            v.into_iter().reduce(|a, b| if *f == Func::Min { a.min(b) } else { a.max(b) })
        }
        _ => None,
    }
}

/// 決めていない順序の記号 ≽・≻・≼・≺ の、(正定値か, 左右を入れ替えるか)
fn order_sign(name: &str) -> Option<(bool, bool)> {
    match name {
        "≽" => Some((false, false)),
        "≻" => Some((true, false)),
        "≼" => Some((false, true)),
        "≺" => Some((true, true)),
        _ => None,
    }
}

/// n 個から k 個の番号を選ぶ
fn chosen(n: usize, k: usize) -> Vec<Vec<usize>> {
    (0u32..1 << n).filter(|b| b.count_ones() as usize == k).map(|b| (0..n).filter(|i| b >> i & 1 == 1).collect()).collect()
}

/// 展開した両辺が行列・ベクトルなら、行と列の数と、成分の組。0・O は零行列、$cI$ は単位行列の c 倍。どちらも数なら None
#[allow(clippy::type_complexity)]
pub(super) fn paired(a: &Expr, b: &Expr, params: &Params) -> Result<Option<(usize, usize, Vec<(Expr, Expr)>)>, String> {
    let other = |e: &Expr, m: &Mat| -> Result<Vec<Expr>, String> {
        let zero = matches!(e, Expr::Num(v) if *v == 0.0) || matches!(e, Expr::Var(n) if n == "O" && notation(n, params));
        if zero {
            return Ok(vec![num(0.0); m.items.len()]);
        }
        let free = ["I", "E"].iter().all(|n| !e.uses_var(n) || notation(n, params));
        match crate::expand::linalg::identity_multiple(e).filter(|_| free && m.rows == m.cols) {
            Some(c) => Ok((0..m.items.len()).map(|k| if k / m.cols == k % m.cols { c.clone() } else { num(0.0) }).collect()),
            None => Err("行列と数は比べられません（数の倍の単位行列なら 3I のように書いてください）".into()),
        }
    };
    // 大きさを書かない 1・E_{ij} の残った辺（文書 37 の LN1）: 差の大きさを決めて、0 と比べる
    if crate::expand::units::mentions(a) || crate::expand::units::mentions(b) {
        use crate::expand::units;
        let d = units::joined(BinOp::Sub, a, b).ok_or("両辺の大きさが合いません")??;
        let d = Mat::of(&units::settled(d)?).ok_or("両辺の大きさが決まりません")?;
        return Ok(Some((d.rows, d.cols, d.items.into_iter().map(|e| (e, num(0.0))).collect())));
    }
    let (rows, cols, x, y) = match (Mat::of(a), Mat::of(b)) {
        (None, None) => return Ok(None),
        (Some(a), Some(b)) => {
            if (a.rows, a.cols) != (b.rows, b.cols) {
                return Err(format!("{}と {}は比べられません", a.describe(), b.describe()));
            }
            (a.rows, a.cols, a.items, b.items)
        }
        (Some(a), None) => {
            let y = other(b, &a)?;
            (a.rows, a.cols, a.items, y)
        }
        (None, Some(b)) => {
            let x = other(a, &b)?;
            (b.rows, b.cols, x, b.items)
        }
    };
    Ok(Some((rows, cols, x.into_iter().zip(y).collect())))
}

/// 中の関係が全部、大きさの合う式として読めるか（量化の変数は、範囲のとおりの文字にして読む）
fn readable(f: &Formula, params: &Params) -> bool {
    let go = |f: &Formula| readable(f, params);
    let sides = |a: &Expr, b: &Expr| {
        let open = |e: &Expr| crate::expand::isolated(|| crate::expand::expand(e, params));
        matches!((open(a), open(b)), (Ok(a), Ok(b)) if paired(&a, &b, params).is_ok())
    };
    match f {
        Formula::Not(a) => go(a),
        Formula::And(v) | Formula::Or(v) => v.iter().all(go),
        Formula::Implies(a, b) | Formula::Iff(a, b) | Formula::Xor(a, b) | Formula::Nand(a, b) | Formula::Nor(a, b) => go(a) && go(b),
        Formula::Chain(c) => c.exprs.windows(2).all(|w| sides(&w[0], &w[1])),
        Formula::Ne(a, b) => sides(a, b),
        Formula::Quant { var: v, range: Some(s), body, .. } => match space(s, params) {
            Some(Ok(shape)) => {
                let items = (0..shape.0 * shape.1).map(|k| Expr::Var(format!("{v}″{k}"))).collect();
                go(&fill(body, v, shape, &built(shape.0, shape.1, items)))
            }
            _ => go(body),
        },
        Formula::Quant { body, .. } => go(body),
        _ => true,
    }
}

// ---------------------------------------------------------------------------
// 簡単な行列を入れる
// ---------------------------------------------------------------------------

/// 入れてみる値（簡単なものから）。成分は行の順
pub(super) fn pool((r, c): (usize, usize)) -> Vec<Vec<Rat>> {
    let of = |v: Vec<i64>| -> Vec<Rat> { v.into_iter().map(Rat::from).collect() };
    let made = |f: &dyn Fn(usize, usize) -> i64| of((0..r * c).map(|k| f(k / c, k % c)).collect());
    let part = |a: i64, b: i64| Rat::from(Int::from(a)) / Rat::from(Int::from(b));
    let mut out: Vec<Vec<Rat>> = Vec::new();
    if (r, c) == (1, 1) {
        out.extend([0, 1, 2, -1, 3, -2].map(|v| of(vec![v])));
        out.push(vec![part(1, 2)]);
        return out;
    }
    if r == c {
        let n = r;
        let on = |b: bool| i64::from(b);
        out.push(made(&|i, j| on(i == j)));
        out.push(made(&|i, j| on(i == j && i == 0)));
        out.push(made(&|_, _| 0));
        // 入れ替え・順送り・対角の符号・ずらし・上だけ
        out.push(made(&|i, j| if i < 2 && j < 2 { on(i != j) } else { on(i == j) }));
        out.push(made(&|i, j| on(j == (i + 1) % n)));
        out.push(made(&|i, j| if i == j { if i == 0 { -1 } else { 1 } } else { 0 }));
        out.push(made(&|i, j| on(i == j && i > 0)));
        out.push(made(&|i, j| on(i == j || i == 0 && j == 1)));
        out.push(made(&|i, j| on(i == 0 && j == 1)));
        out.push(made(&|i, j| on(i == 1 && j == 0)));
        out.push(made(&|i, j| 2 * on(i == j)));
        out.push(made(&|i, j| -on(i == j)));
        // 90° の回転・交代行列・全部 1・ほかの対角
        out.push(made(&|i, j| if i < 2 && j < 2 { on((i, j) == (1, 0)) - on((i, j) == (0, 1)) } else { on(i == j) }));
        out.push(made(&|i, j| (j as i64 - i as i64).signum()));
        out.push(made(&|_, _| 1));
        out.push(made(&|i, j| on(i == j) * (i as i64 + 1)));
        out.push(made(&|i, j| (i * n + j + 1) as i64));
        // 3-4-5 の回転
        out.push((0..n * n).map(|k| (k / n, k % n)).map(|(i, j)| match (i, j) {
            (0, 0) | (1, 1) => part(3, 5),
            (0, 1) => part(-4, 5),
            (1, 0) => part(4, 5),
            (i, j) => Rat::from(on(i == j)),
        }).collect());
    } else {
        for k in 0..r * c {
            out.push(of((0..r * c).map(|i| i64::from(i == k)).collect()));
            if k >= 3 && c > 1 {
                break;
            }
        }
        out.push(made(&|i, j| i64::from(i == j)));
        out.push(made(&|_, _| 1));
        out.push(made(&|_, _| 0));
        out.push(made(&|i, j| (i * c + j + 1) as i64));
        out.push(made(&|i, j| if (i + j) % 2 == 0 { 1 } else { -1 }));
    }
    out
}

fn shown(v: &Rat) -> String {
    super::text(&digits::written(v)).replace('-', "−")
}

/// 値の文: 行列は [[1, 2], [3, 4]]、点は (1, 2)
pub(super) fn told((r, c): (usize, usize), v: &[Rat]) -> String {
    let line = |v: &[Rat]| v.iter().map(shown).collect::<Vec<_>>().join(", ");
    match (r, c) {
        (1, 1) => shown(&v[0]),
        (_, 1) => format!("({})", line(v)),
        _ => format!("[{}]", v.chunks(c).map(|w| format!("[{}]", line(w))).collect::<Vec<_>>().join(", ")),
    }
}

pub(super) fn valued((r, c): (usize, usize), v: &[Rat]) -> Expr {
    built(r, c, v.iter().map(digits::written).collect())
}

/// 答え
pub(crate) struct Found {
    truth: Option<bool>,
    at: Vec<(String, String)>,
    /// 決め方の注
    how: Option<String>,
    /// 直せなかった理由
    why: Option<String>,
}

/// 頭から続く同じ向きの量化と、残り
struct Heads {
    exists: bool,
    names: Vec<(String, Domain)>,
    body: Formula,
}

fn heads(f: &Formula, params: &Params) -> Result<Option<Heads>, String> {
    let Formula::Quant { exists, .. } = f else { return Ok(None) };
    let mut reader = Reader::new(params, true);
    let (mut names, mut g): (Vec<(String, Domain)>, &Formula) = (Vec::new(), f);
    while let Formula::Quant { exists: e, var, range, body } = g {
        if e != exists || names.iter().any(|(n, _)| n == var) {
            break;
        }
        names.push((var.clone(), reader.domain(var, range.as_deref(), body)?));
        g = body;
    }
    Ok(Some(Heads { exists: *exists, names, body: g.clone() }))
}

/// f（`pos` が偽なら f の否定）が成り立たないと、式の計算で言えるか
fn refuted(f: &Formula, pos: bool, params: &Params, why: &mut Option<String>) -> bool {
    let mut r = Reader::new(params, false);
    let c = r.walk(f, pos);
    if why.is_none() {
        *why = r.why;
    }
    r.facts.push(c);
    many::never(&and(r.facts))
}

/// 頭の量化の変数に値を入れて、例（∃）・反例（∀）を探す
struct Search<'a> {
    heads: &'a Heads,
    /// 頭の変数に入れて、答えになる条件（文字は、頭の変数の成分だけ）
    test: C,
    letters: usize,
    fixed: Vec<usize>,
    inner: bool,
    /// 式の値が無い（逆行列の無い行列の逆行列など）組があった
    holes: bool,
    /// 中身を全部、多項式の条件に直せた
    whole: bool,
    /// 値を入れて確かめた組の数
    tried: usize,
    /// もう調べた組の数
    done: usize,
}

impl<'a> Search<'a> {
    fn new(heads: &'a Heads, params: &Params, why: &mut Option<String>) -> Option<Search<'a>> {
        let mut r = Reader::new(params, true);
        let (mut body, mut all) = (heads.body.clone(), Vec::new());
        let values = heads.names.iter().map(|(n, d)| r.fresh(n, d.shape())).collect::<Option<Vec<_>>>()?;
        let letters = r.count;
        for ((name, d), value) in heads.names.iter().zip(&values) {
            all.push(r.guard(value, d, true));
            body = fill(&body, name, d.shape(), value);
        }
        all.push(r.walk(&body, heads.exists));
        if why.is_none() && r.why.is_some() {
            *why = r.why.clone();
        }
        Some(Search { heads, test: and(all), letters, fixed: r.fixed, inner: r.inner, holes: false, whole: r.why.is_none(), tried: 0, done: 0 })
    }

    fn split(&self, at: &[Rat]) -> Vec<Vec<Rat>> {
        let mut from = 0;
        self.heads
            .names
            .iter()
            .map(|(_, d)| {
                let (r, c) = d.shape();
                from += r * c;
                at[from - r * c..from].to_vec()
            })
            .collect()
    }

    fn found(&self, at: &[Rat]) -> Vec<(String, String)> {
        self.split(at).iter().zip(&self.heads.names).map(|(v, (n, d))| (n.clone(), format!("= {}", told(d.shape(), v)))).collect()
    }

    /// 入れてみる組: 簡単なものの組を順に、その後は小さい整数の組
    fn tuples(&self, limit: usize) -> Vec<Vec<Rat>> {
        let pools: Vec<Vec<Vec<Rat>>> = self.heads.names.iter().map(|(_, d)| pool(d.shape())).collect();
        let mut out: Vec<Vec<Rat>> = Vec::new();
        let most: usize = pools.iter().map(|p| p.len() - 1).sum();
        // 番号の和が total になる組
        fn go(pools: &[Vec<Vec<Rat>>], total: usize, now: &mut Vec<Rat>, out: &mut Vec<Vec<Rat>>, limit: usize) {
            let Some((first, rest)) = pools.split_first() else {
                if total == 0 {
                    out.push(now.clone());
                }
                return;
            };
            for (k, v) in first.iter().enumerate().take(total + 1) {
                if out.len() >= limit {
                    return;
                }
                let len = now.len();
                now.extend(v.iter().cloned());
                go(rest, total - k, now, out, limit);
                now.truncate(len);
            }
        }
        for total in 0..=most {
            if out.len() >= limit * 3 / 4 {
                break;
            }
            go(&pools, total, &mut Vec::new(), &mut out, limit * 3 / 4);
        }
        let mut seed = many::Seed::new();
        let len: usize = self.heads.names.iter().map(|(_, d)| d.shape().0 * d.shape().1).sum();
        for k in 0..limit / 4 {
            out.push((0..len).map(|_| Rat::from(seed.small(1 + (k % 3) as i64))).collect());
        }
        out
    }

    fn look(&mut self, limit: usize) -> Option<Vec<Rat>> {
        if self.test == C::False {
            return None;
        }
        let tuples = self.tuples(limit);
        for at in tuples.into_iter().skip(self.done) {
            let point: Vec<Option<Rat>> = at.iter().cloned().map(Some).chain(std::iter::repeat_n(None, LETTERS - at.len())).collect();
            match many::holds(&self.test, &point) {
                Some(true) => return Some(at),
                Some(false) => self.tried += 1,
                None => self.holes = true,
            }
        }
        // 後ろの 1/4 は小さい整数の組で、前の 3/4 だけが、次に広げたときの頭と同じ
        self.done = limit * 3 / 4;
        None
    }

    /// 等式を文字について解いて、点を探す
    fn solve(&self) -> Option<Vec<Rat>> {
        let at = many::somewhere(&self.test, LETTERS, &self.fixed)?;
        at[..self.letters].iter().cloned().collect()
    }

    /// 中身に量化が残るとき: 値を入れた文を、式の計算で調べる
    fn deep(&self, params: &Params) -> Option<Vec<Rat>> {
        let mut why = None;
        self.tuples(DEEP).into_iter().find(|at| {
            let mut f = self.heads.body.clone();
            let mut inside = true;
            for (v, (n, d)) in self.split(at).iter().zip(&self.heads.names) {
                let value = valued(d.shape(), v);
                let mut r = Reader::new(params, true);
                let guard = r.guard(&value, d, true);
                inside &= many::holds(&guard, &vec![None; LETTERS]) == Some(true);
                f = fill(&f, n, d.shape(), &value);
            }
            inside && refuted(&f, !self.heads.exists, params, &mut why)
        })
    }
}

/// 文の答え
fn decide(f: &Formula, params: &Params) -> Result<Found, String> {
    // ∃! の行列: 1 次方程式の解の個数・2 つの解
    if let Some((truth, at, how)) = super::linear_unknowns::unique(f, params) {
        return Ok(Found { truth: Some(truth), at, how: Some(how), why: None });
    }
    let f = &super::linear_unknowns::by_units(f, params);
    let heads = heads(f, params)?;
    let mut why = None;
    let mut found = Found { truth: None, at: Vec::new(), how: None, why: None };
    let mut search = heads.as_ref().and_then(|h| Search::new(h, params, &mut why));
    if let Some(s) = &mut search {
        if let Some(at) = s.look(FIRST) {
            return Ok(Found { truth: Some(s.heads.exists), at: s.found(&at), ..found });
        }
    }
    let count: usize = heads.iter().flat_map(|h| &h.names).map(|(_, d)| d.shape().0 * d.shape().1).sum();
    let by = |truth: bool| {
        let how = if count > 1 { format!("成分の文字 {count} 個の式の計算で決まった") } else { String::new() };
        Found { truth: Some(truth), at: Vec::new(), how: Some(how).filter(|h| !h.is_empty()), why: None }
    };
    if refuted(f, false, params, &mut why) {
        // 真の ∃ は、例も言えれば言う
        return Ok(by(true));
    }
    if refuted(f, true, params, &mut why) {
        return Ok(by(false));
    }
    if let Some(s) = &mut search {
        let at = s.solve().or_else(|| s.look(MORE)).or_else(|| if s.inner { s.deep(params) } else { None });
        if let Some(at) = at {
            return Ok(Found { truth: Some(s.heads.exists), at: s.found(&at), ..found });
        }
    }
    // 成分の量化の文にして、今までの判定へ
    if let Some(g) = lowered(f, params) {
        if let Some((Answer::Known(t, w), _)) = super::decide(&g, params) {
            let at = heads.as_ref().filter(|h| h.exists == t).map_or(Vec::new(), |h| merged(h, &w));
            return Ok(Found { truth: Some(t), at, ..found });
        }
    }
    found.why = why;
    if let Some(s) = search.filter(|s| !s.heads.exists && !s.inner && s.tried > 0) {
        found.how = Some(if s.holes && s.whole && s.fixed.is_empty() {
            "式の値が無い行列（逆行列の無い行列など）があるので、すべてで成り立つとは言えません".into()
        } else {
            format!("行列を {} 組入れて反例を探しましたが、見つかりません", s.tried)
        });
    }
    Ok(found)
}

/// 成分ごとの量化にした文
fn lowered(f: &Formula, params: &Params) -> Option<Formula> {
    let mut left = HANDED;
    fn go(f: &Formula, params: &Params, left: &mut usize) -> Option<Formula> {
        let bx = |f: &Formula, left: &mut usize| go(f, params, left).map(Box::new);
        let pair = |a: &Expr, b: &Expr| -> Option<Vec<Formula>> {
            let open = |e: &Expr| crate::expand::expand(e, params).ok();
            let (x, y) = (open(a)?, open(b)?);
            let (_, _, p) = paired(&x, &y, params).ok()??;
            Some(p.into_iter().map(|(a, b)| Formula::Chain(Chain { exprs: vec![a, b], rels: vec![Rel::Eq], pos: vec![0; 2] })).collect())
        };
        Some(match f {
            Formula::Not(a) => Formula::Not(bx(a, left)?),
            Formula::And(v) => Formula::And(v.iter().map(|g| go(g, params, left)).collect::<Option<_>>()?),
            Formula::Or(v) => Formula::Or(v.iter().map(|g| go(g, params, left)).collect::<Option<_>>()?),
            Formula::Implies(a, b) => Formula::Implies(bx(a, left)?, bx(b, left)?),
            Formula::Iff(a, b) => Formula::Iff(bx(a, left)?, bx(b, left)?),
            Formula::Xor(a, b) => Formula::Xor(bx(a, left)?, bx(b, left)?),
            Formula::Chain(c) if c.rels == [Rel::Eq] => pair(&c.exprs[0], &c.exprs[1]).map_or_else(|| f.clone(), Formula::And),
            Formula::Ne(a, b) => pair(a, b).map_or_else(|| f.clone(), |v| Formula::Not(Box::new(Formula::And(v)))),
            Formula::Quant { exists, var: name, range, body } => {
                // 範囲の無い大文字は、行列かもしれない（数として渡すと、違う文になる）
                if range.is_none() && name.chars().all(|c| c.is_ascii_uppercase()) {
                    return None;
                }
                let shape = match range.as_deref().map(|s| (space(s, params), s)) {
                    Some((Some(s), _)) => s.ok()?,
                    Some((None, s)) => (crate::logic::arity(s, &crate::expand::set_def).unwrap_or(1), 1),
                    None => (1, 1),
                };
                let count = shape.0 * shape.1;
                *left = left.checked_sub(count)?;
                if shape == (1, 1) {
                    return Some(Formula::Quant { exists: *exists, var: name.clone(), range: range.clone(), body: bx(body, left)? });
                }
                let names: Vec<String> = (0..count).map(|k| format!("{name}′{k}")).collect();
                let value = built(shape.0, shape.1, names.iter().map(|n| var(n)).collect());
                // ベクトルも成分に直す（数のままだと、行列との積が別の意味になる）
                let mut body = go(&fill(body, name, shape, &value), params, left)?;
                if let Some(s) = range.as_deref().filter(|s| space(s, params).is_none()) {
                    let inside = Formula::In(value, s.clone());
                    body = if *exists { Formula::And(vec![inside, body]) } else { Formula::Implies(Box::new(inside), Box::new(body)) };
                }
                names.into_iter().rev().fold(body, |b, n| Formula::Quant { exists: *exists, var: n, range: None, body: Box::new(b) })
            }
            f => f.clone(),
        })
    }
    go(f, params, &mut left)
}

/// 成分ごとの例を、行列に戻す（途中までなら、そこまで）
fn merged(h: &Heads, w: &[(String, String)]) -> Vec<(String, String)> {
    let value = |n: &str| w.iter().find(|(m, _)| m == n).map(|(_, v)| v.trim_start_matches(['=', '≈', ' ']).to_string());
    let mut out = Vec::new();
    for (name, d) in &h.names {
        let (r, c) = d.shape();
        let text = match d {
            Domain::Matrix(..) => {
                let Some(v) = (0..r * c).map(|k| value(&format!("{name}′{k}"))).collect::<Option<Vec<_>>>() else { break };
                format!("[{}]", v.chunks(c).map(|w| format!("[{}]", w.join(", "))).collect::<Vec<_>>().join(", "))
            }
            Domain::Points(..) => {
                let Some(v) = (0..r).map(|k| value(&format!("{name}′{k}"))).collect::<Option<Vec<_>>>() else { break };
                format!("({})", v.join(", "))
            }
            Domain::Number(_) => match value(name) {
                Some(v) => v,
                None => break,
            },
        };
        out.push((name.clone(), format!("= {text}")));
    }
    out
}

/// 文に、行列の全体を動く量化があるか
fn over_matrices(f: &Formula) -> bool {
    match f {
        Formula::Quant { range, body, .. } => range.as_deref().is_some_and(|s| matches!(s, SetE::Named(n) if n.starts_with(SPACE))) || over_matrices(body),
        Formula::Not(a) => over_matrices(a),
        Formula::And(v) | Formula::Or(v) => v.iter().any(over_matrices),
        Formula::Xor(a, b) | Formula::Iff(a, b) | Formula::Implies(a, b) | Formula::Nand(a, b) | Formula::Nor(a, b) => over_matrices(a) || over_matrices(b),
        _ => false,
    }
}

/// 文に、成分が 2 つ以上のベクトル $u\in\mathbb R^n$ を動く量化があるか（$\lvert u\cdot v\rvert\le\lvert u\rvert\lvert v\rvert$）
fn over_points(f: &Formula) -> bool {
    match f {
        Formula::Quant { range, body, .. } => range.as_deref().is_some_and(|s| crate::logic::arity(s, &crate::expand::set_def).is_ok_and(|n| n > 1)) || over_points(body),
        Formula::Not(a) => over_points(a),
        Formula::And(v) | Formula::Or(v) => v.iter().any(over_points),
        Formula::Xor(a, b) | Formula::Iff(a, b) | Formula::Implies(a, b) | Formula::Nand(a, b) | Formula::Nor(a, b) => over_points(a) || over_points(b),
        _ => false,
    }
}

/// 動くベクトルの、根号か平行体の大きさ $\lvert u\wedge v\rvert$ のある文か
pub(super) fn lengths(source: &str) -> bool {
    let blade = format!("@{}(", crate::areas::blade::NAME);
    (source.contains("sqrt(") || source.contains(&blade)) && crate::parser::parse_formula(source, &crate::expand::names()).is_ok_and(|f| moving_points(&f) > 0)
}

/// 頭から続く同じ向きの量化が、どれもベクトルを動かすなら、その数
pub(super) fn moving_points(f: &Formula) -> usize {
    let Formula::Quant { exists, .. } = f else { return 0 };
    let (mut count, mut g) = (0, f);
    while let Formula::Quant { exists: e, range, body, .. } = g {
        if e != exists || !range.as_deref().is_some_and(|s| crate::logic::arity(s, &crate::expand::set_def).is_ok_and(|n| n > 1)) {
            break;
        }
        count += 1;
        g = body;
    }
    count
}

/// 論理の記号でつないだ文か（`det A ≠ 0 ⇔ rank A = 2`）
fn joined(f: &Formula) -> bool {
    match f {
        Formula::Iff(..) | Formula::Implies(..) | Formula::Xor(..) => true,
        Formula::Not(a) => joined(a),
        Formula::And(v) | Formula::Or(v) => !v.is_empty(),
        _ => false,
    }
}

/// 論理式の中の式を全部見る
fn any_expr(f: &Formula, hit: &dyn Fn(&Expr) -> bool) -> bool {
    let found = std::cell::Cell::new(false);
    f.rewrite_exprs(&|e| {
        if hit(e) {
            found.set(true);
        }
        None
    });
    found.get()
}

/// 行列の値の演算・行列を使うか
fn about_matrices(f: &Formula) -> bool {
    any_expr(f, &|e| shows_matrix(e, 3))
}

/// 式の節が、行列か行列の値の演算か。$R(t)=e^{tN}$ のような関数は、定義の中も `depth` 段まで見る（$R(s)R(t)=R(s+t)$ の字面に行列は無い）
fn shows_matrix(e: &Expr, depth: usize) -> bool {
    match e {
        Expr::Matrix { .. } => true,
        Expr::Op { op, .. } => matches!(op.as_str(), "det" | "tr" | "rank" | "ker" | "inv" | "transpose" | "adj" | "diag" | "submat" | "falling" | "hadamardpow" | "vec"),
        Expr::Bin(BinOp::Pow, _, t) => matches!(&**t, Expr::Var(t) if t == "T"),
        Expr::Var(n) => matches!(crate::expand::current_defs().get(n), Some(crate::expand::Def::Value(Expr::Matrix { .. }))) || crate::expand::units::mentions(e),
        Expr::Apply { name, .. } if depth > 0 => {
            let defs = crate::expand::current_defs();
            let Some(crate::expand::Def::Function { body, .. }) = defs.get(name) else { return false };
            let found = std::cell::Cell::new(false);
            body.rewrite(&|e| {
                found.set(found.get() || shows_matrix(e, depth - 1));
                None
            });
            found.get()
        }
        _ => false,
    }
}

/// 行列の文の行。`first` なら行列の全体を動く量化のある文だけ、そうでなければ、今までの判定が答えられなかった行列の文。ほかの行は None
pub(crate) fn row(source: &str, params: &Params, first: bool) -> Option<Result<Plot, String>> {
    // 範囲を書かない ∃B・∀B
    let bare = ["@exists(", "@forall(", "@unique("].iter().any(|q| source.match_indices(q).any(|(k, _)| matches!(source[k + q.len()..].as_bytes(), [b'A'..=b'Z', b')', ..])));
    if first && !bare && !source.contains(SPACE) && !source.contains("M_") {
        return None;
    }
    let f = crate::parser::parse_formula(source, &crate::expand::names()).ok()?;
    let f = match if bare { typed(&f, params) } else { Ok(None) } {
        Ok(t) => t.unwrap_or(f),
        Err(e) => return Some(Err(e)),
    };
    let over = over_matrices(&f);
    if first != over || !first && !((super::quantified(&f) || joined(&f)) && about_matrices(&f) || over_points(&f)) {
        return None;
    }
    let f = digits::restored(source, &f);
    if over {
        if let Some(p) = super::words::row(source, &f, params, false) {
            return Some(p);
        }
    }
    let f = if over { super::matrix_entries::unrolled(&f) } else { f };
    if let Some(done) = asked(&f, over, params) {
        return done;
    }
    crate::views::note_sliders(source, params);
    let out = formula_row(&f, params);
    // 成分の式では決まらない文は、語の計算で
    if over && crate::expand::kind_label().is_some_and(|k| k.starts_with("真か偽か")) {
        if let Some(p) = super::words::row(source, &f, params, true) {
            return Some(p);
        }
    }
    out
}

/// 大きさ n を数にした文の真偽（大きさを決めない文を、小さい n で調べる）
pub(crate) fn sized(f: &Formula, n: &str, value: usize, params: &Params) -> Option<(bool, Vec<(String, String)>)> {
    let mut own = params.clone();
    own.insert(n.into(), num_complex::Complex64::new(value as f64, 0.0));
    truth(&super::matrix_entries::unrolled(f), &own)
}

/// 決めていない名前のある文なら、その答え（行列を動く文なら誤り、ほかは受けない）
pub(crate) fn asked(f: &Formula, over: bool, params: &Params) -> Option<Option<Result<Plot, String>>> {
    let mut free = Vec::new();
    f.collect_vars(&mut free);
    let known = |v: &String| crate::expand::units::mentions(&var(v)) || params.contains_key(v) || notation(v, params) || super::settled(v, params) || element(f, v);
    free.iter().find(|v| !known(v)).map(|v| over.then(|| Err(format!("変数 '{}' はここでは使えません（パラメータとして定義してください）", crate::expand::screen_name(v)))))
}

/// 文の答え（真か偽か、反例）。決められなければ None
pub(crate) fn truth(f: &Formula, params: &Params) -> Option<(bool, Vec<(String, String)>)> {
    let found = crate::expand::isolated(|| decide(f, params)).ok()?;
    Some((found.truth?, found.at))
}

/// 範囲を書かない $\exists B\,(AB=I)$・$\forall B\,(AB=BA)$ の B は、一覧で決めた行列 A と掛けるか、行列の等式にしか合わないときは、
/// 大きさの合う行列の全体を動く（数と読むと、別の文になる）。変える所が無ければ `None`、大きさが 1 つに決まらなければ誤り
fn typed(f: &Formula, params: &Params) -> Result<Option<Formula>, String> {
    let letters = |f: &Formula| {
        let mut out: Vec<String> = Vec::new();
        parts(f, &mut |g| {
            if let Formula::Quant { var, range: None, .. } = g {
                if var.trim_end_matches('′').len() == 1 && var.starts_with(|c: char| c.is_ascii_uppercase()) && !out.contains(var) {
                    out.push(var.clone());
                }
            }
        });
        out
    };
    let names = letters(f);
    if names.is_empty() {
        return Ok(None);
    }
    let mut free = Vec::new();
    f.collect_vars(&mut free);
    // 一覧で決めた行列の大きさ
    let shape = |e: &Expr| crate::expand::units::shape_of(e, params).filter(|(r, c)| *r > 1 && *c > 1);
    let mut sizes: Vec<(usize, usize)> = Vec::new();
    for (r, c) in free.iter().filter(|n| !names.contains(n) && !notation(n, params)).filter_map(|n| shape(&var(n))) {
        for s in [(c, r), (r, c), (r, r), (c, c)] {
            if !sizes.contains(&s) {
                sizes.push(s);
            }
        }
    }
    if sizes.is_empty() {
        return Ok(None);
    }
    // 名前を、同じ名前の定義と混ざらない文字 1 つか、行列に
    let put = |f: &Formula, name: &str, (r, c): (usize, usize)| fill(f, name, (r, c), &built(r, c, (0..r * c).map(|k| var(&format!("{name}″{k}"))).collect()));
    let bare = |f: &Formula, names: &[String], s: (usize, usize)| {
        let mut out = f.clone();
        parts_mut(&mut out, &mut |g| {
            if let Formula::Quant { var: v, range: None, body, .. } = g {
                if names.contains(v) {
                    *body = Box::new(put(body, v, s));
                }
            }
        });
        out
    };
    let as_numbers = bare(f, &names, (1, 1));
    let alone = !readable(&as_numbers, params);
    let mut matrices = Vec::new();
    for n in &names {
        let own = |e: &Expr| {
            let mut e = e;
            loop {
                match e {
                    Expr::Var(v) => return *v == format!("{n}″0"),
                    Expr::Bin(BinOp::Pow, a, _) => e = a,
                    _ => return false,
                }
            }
        };
        let unit = |e: &Expr| matches!(e, Expr::Var(v) if notation(v, params));
        let found = std::cell::Cell::new(false);
        let _ = as_numbers.rewrite_exprs(&|e| {
            if let Expr::Bin(BinOp::Mul, a, b) = e {
                found.set(found.get() || own(a) && !unit(b) && shape(b).is_some() || own(b) && !unit(a) && shape(a).is_some());
            }
            None
        });
        if found.get() || alone {
            matrices.push(n.clone());
        }
    }
    if matrices.is_empty() {
        return Ok(None);
    }
    let fits: Vec<(usize, usize)> = sizes.into_iter().filter(|s| readable(&bare(f, &matrices, *s), params)).collect();
    let (r, c) = match fits[..] {
        [one] => one,
        // 数としても行列としても読めない文の誤りは、ほかの所で言う
        _ if alone => return Ok(None),
        _ => return Err(format!("{0} の範囲を書いてください（{0}∈M_2(ℝ) のように、行列の大きさを付けます）", matrices[0])),
    };
    crate::expand::add_note(&format!("{} は {r}×{c} の行列と読みました", matrices.join("・")));
    let mut out = f.clone();
    parts_mut(&mut out, &mut |g| {
        if let Formula::Quant { var, range, .. } = g {
            if range.is_none() && matrices.contains(var) {
                *range = Some(Box::new(SetE::Named(format!("{SPACE}{r}×{c})"))));
            }
        }
    });
    Ok(Some(out))
}

/// 文の中の文を、外から順に見る
fn parts(f: &Formula, see: &mut dyn FnMut(&Formula)) {
    see(f);
    match f {
        Formula::Quant { body, .. } => parts(body, see),
        Formula::Not(a) => parts(a, see),
        Formula::And(v) | Formula::Or(v) => v.iter().for_each(|g| parts(g, see)),
        Formula::Xor(a, b) | Formula::Iff(a, b) | Formula::Implies(a, b) | Formula::Nand(a, b) | Formula::Nor(a, b) => {
            parts(a, see);
            parts(b, see);
        }
        _ => {}
    }
}

/// [`parts`] の、書き直すもの（中から順に）
fn parts_mut(f: &mut Formula, put: &mut dyn FnMut(&mut Formula)) {
    match f {
        Formula::Quant { body, .. } => parts_mut(body, put),
        Formula::Not(a) => parts_mut(a, put),
        Formula::And(v) | Formula::Or(v) => v.iter_mut().for_each(|g| parts_mut(g, put)),
        Formula::Xor(a, b) | Formula::Iff(a, b) | Formula::Implies(a, b) | Formula::Nand(a, b) | Formula::Nor(a, b) => {
            parts_mut(a, put);
            parts_mut(b, put);
        }
        _ => {}
    }
    put(f);
}

/// 名前の決まった文 f の行
pub(crate) fn formula_row(f: &Formula, params: &Params) -> Option<Result<Plot, String>> {
    let typed = match typed(f, params) {
        Ok(t) => t,
        Err(e) => return Some(Err(e)),
    };
    let f = typed.as_ref().unwrap_or(f);
    let over = over_matrices(f);
    let f = &if over { super::matrix_entries::unrolled(f) } else { f.clone() };
    if let Some(done) = asked(f, over, params) {
        return done;
    }
    let mut free = Vec::new();
    f.collect_vars(&mut free);
    // 行列の定義の中のスライダーも（A の成分の a）
    let mut used: Vec<String> = Vec::new();
    sizes(f).into_iter().chain(free).filter(|n| params.contains_key(n)).chain(crate::expand::reached_by(f, params)).for_each(|n| if !used.contains(&n) { used.push(n) });
    crate::expand::note_params(&used);
    let found = match decide(f, params) {
        Ok(v) => v,
        Err(e) => return over.then_some(Err(e)),
    };
    match found.truth {
        Some(t) => {
            if let Some(how) = &found.how {
                crate::expand::add_note(how);
            }
            super::report(Answer::Known(t, found.at), &used, params)
        }
        None if !over => None,
        None => {
            // 大きさの合わない式は、文の誤り
            if let Some(e) = found.why.filter(|w| w.contains("掛けられません") || w.contains("比べられません") || w.contains("足し算") || w.contains("正方行列で")) {
                return Some(Err(e));
            }
            if let Some(how) = &found.how {
                crate::expand::add_note(how);
            }
            super::report(Answer::Open { tried: 0 }, &used, params)
        }
    }
}

fn free_letter(v: &str, params: &Params) -> bool {
    !params.contains_key(v) && !crate::expand::is_defined(v) && !v.starts_with('#')
}

/// 名前を決めた行列を、成分を書いた行列に替えた式。成分の決めていない文字を `letters` に足す
pub(crate) fn entries_written(e: &Expr, params: &Params, letters: &std::cell::RefCell<Vec<String>>) -> Expr {
    e.rewrite(&|x| {
        let Expr::Var(n) = x else { return None };
        if !crate::expand::is_defined(n) {
            return None;
        }
        let v = crate::expand::isolated(|| crate::expand::expand(x, params)).ok().filter(|v| matches!(v, Expr::Matrix { .. }))?;
        let mut names = Vec::new();
        v.collect_vars(&mut names);
        names.retain(|n| free_letter(n, params));
        letters.borrow_mut().extend(names);
        Some(v)
    })
}

/// 成分に決めていない文字のある行列（$X=\begin{pmatrix}a&b\\c&d\end{pmatrix}$）の文が、その文字のどの実数でも成り立つか。
/// 答え・文字・反例。文字が行列の定義の中に無い文・座標の入った文・決められない文は None（文書 37 の LN8）
#[allow(clippy::type_complexity)]
pub(crate) fn general(source: &str, params: &Params) -> Option<(bool, Vec<String>, Vec<(String, String)>)> {
    // 読めなかった言葉「は良い行列」を、文字の積と読まない
    if source.contains(|c: char| matches!(c, '\u{3040}'..='\u{309f}')) {
        return None;
    }
    let f = crate::parser::parse_formula(source, &crate::expand::names()).ok()?;
    if matches!(&f, Formula::Chain(c) if c.rels.is_empty() || matches!(c.exprs[0], Expr::Var(_))) || matches!(f, Formula::Set(_)) || !about_matrices(&f) {
        return None;
    }
    let letters = std::cell::RefCell::new(Vec::<String>::new());
    let free = |v: &String| free_letter(v, params);
    let f = digits::restored(source, &f).rewrite_exprs(&|e| Some(entries_written(e, params, &letters)));
    let mut letters = letters.into_inner();
    letters.sort();
    letters.dedup();
    let mut own = Vec::new();
    f.collect_vars(&mut own);
    let coordinate = letters.iter().any(|n| crate::equation::coord_index(n).is_some());
    if letters.is_empty() || coordinate || own.iter().any(|v| free(v) && !letters.contains(v) && !notation(v, params) && !crate::expand::units::mentions(&var(v)) && !element(&f, v)) {
        return None;
    }
    let all = letters.iter().rev().fold(f, |b, n| Formula::Quant { exists: false, var: n.clone(), range: Some(Box::new(SetE::Numbers('ℝ'))), body: Box::new(b) });
    let found = decide(&all, params).ok()?;
    Some((found.truth?, letters, found.at))
}

/// 大きさに使った文字
fn sizes(f: &Formula) -> Vec<String> {
    let mut out = Vec::new();
    fn go(f: &Formula, out: &mut Vec<String>) {
        match f {
            Formula::Quant { range, body, .. } => {
                if let Some(SetE::Named(n)) = range.as_deref() {
                    if let Some((r, c)) = n.strip_prefix(SPACE).and_then(|n| n.strip_suffix(')')).and_then(|n| n.split_once('×')) {
                        out.extend([r.to_string(), c.to_string()]);
                    }
                }
                go(body, out);
            }
            Formula::Not(a) => go(a, out),
            Formula::And(v) | Formula::Or(v) => v.iter().for_each(|g| go(g, out)),
            Formula::Xor(a, b) | Formula::Iff(a, b) | Formula::Implies(a, b) | Formula::Nand(a, b) | Formula::Nor(a, b) => {
                go(a, out);
                go(b, out);
            }
            _ => {}
        }
    }
    go(f, &mut out);
    out.dedup();
    out
}

/// 量化の変数の成分の名前 A12・v1 か
fn element(f: &Formula, name: &str) -> bool {
    match f {
        Formula::Quant { var, range, body, .. } => {
            range.is_some() && name.strip_prefix(var.as_str()).is_some_and(|k| k.trim_start_matches('_').parse::<usize>().is_ok()) || element(body, name)
        }
        Formula::Not(a) => element(a, name),
        Formula::And(v) | Formula::Or(v) => v.iter().any(|g| element(g, name)),
        Formula::Xor(a, b) | Formula::Iff(a, b) | Formula::Implies(a, b) | Formula::Nand(a, b) | Formula::Nor(a, b) => element(a, name) || element(b, name),
        _ => false,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn truth(text: &str) -> Option<bool> {
        let f = crate::parser::parse_formula(text, &[]).unwrap_or_else(|e| panic!("{text}: {e}"));
        decide(&f, &Params::new()).unwrap_or_else(|e| panic!("{text}: {e}")).truth
    }

    /// 無作為に作った文で、答えどうしが食い違わないか: 否定の答えは逆、∀ が真（∃ が偽）なら、どの行列を入れても同じ答え
    #[test]
    fn answers_never_contradict_each_other() {
        let mut state = 20_261_224u64;
        let mut pick = |n: usize| {
            state = state.wrapping_mul(6_364_136_223_846_793_005).wrapping_add(1_442_695_040_888_963_407);
            (state >> 33) as usize % n
        };
        let numbers = ["@det(AB)", "@det A", "@det B", "@tr A", "0", "1", "@det(A+B)", "@tr(AB)", "@det A@det B", "@tr(A^(T)A)", "@rank A", "@det(A{adj}(B))"];
        let matrices = ["AB=BA", "AB=I", "A=O", "A^(T)=A", "A^(T)=-A", "A^(2)=A", "A^(2)=O", "B=I", "AB=O", "A^(T)A=I", "BA=B", "A+B=I", "A{adj}(A)=O"];
        let values = ["⟦0,0;0,0⟧", "⟦1,0;0,1⟧", "⟦1,0;0,0⟧", "⟦0,1;1,0⟧", "⟦0,1;0,0⟧", "⟦0,-1;1,0⟧", "⟦1,2;3,4⟧", "⟦-1,0;0,1⟧", "⟦2,1;1,1⟧"];
        let (mut decided, mut compared) = (0, 0);
        for _ in 0..160 {
            let mut atom = || {
                if pick(3) == 0 {
                    format!("{}{}{}", numbers[pick(numbers.len())], ["=", "≠", "<", ">="][pick(4)], numbers[pick(numbers.len())])
                } else {
                    matrices[pick(matrices.len())].to_string()
                }
            };
            let (a, b, c) = (atom(), atom(), atom());
            let body = match pick(5) {
                0 => format!("({a})⇒({b})"),
                1 => format!("({a})∧({b})"),
                2 => format!("({a})∨({b})"),
                3 => format!("({a})⇔({b})"),
                _ => format!("(({a})∧({b}))⇒({c})"),
            };
            let (first, second) = (["@forall", "@exists"][pick(2)], ["@forall", "@exists"][pick(2)]);
            let text = format!("{first}(A∈ℝ^(2×2)) {second}(B∈ℝ^(2×2)) ({body})");
            let Some(got) = truth(&text) else { continue };
            decided += 1;
            assert_ne!(truth(&format!("¬({text})")), Some(got), "否定と同じ答え: {text}");
            if got == (first == "@exists") {
                continue;
            }
            for v in values {
                let put = body.replace('A', &format!("({v})"));
                let one = truth(&format!("{second}(B∈ℝ^(2×2)) ({put})"));
                compared += usize::from(one.is_some());
                assert!(one.is_none_or(|t| t == got), "{text} は {got}、A = {v} では {one:?}");
                if second == first {
                    for w in values {
                        let ground = put.replace('B', &format!("({w})"));
                        assert_ne!(truth(&ground), Some(!got), "{text} は {got}、A = {v}、B = {w} では逆");
                        compared += 1;
                    }
                }
            }
        }
        // 何も比べないテストになっていないか
        assert!(decided > 100 && compared > 400, "決まった文 {decided}・比べた数 {compared}");
    }
}
