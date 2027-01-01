//! 論理式を、量化を消せる形 [`F`] にする（文書 31 の LF2）。
//!
//! 数の式は「場合ごとの分数」（[`Fr`]。分母は因数のまま）に直す。直し方で、正確なものと、そうでないものがある:
//!
//! - **正確**: 四則・整数乗・$\lvert\ \rvert$・$\min$・$\max$・$\operatorname{sign}$（場合に分ける）、$\sqrt[n]{\ }$（$t\ge0,\ t^n=u$ の新しい変数 $t$）
//! - **囲む**: $\sin$・$\cos$・$e^u$・$\ln$・$\lfloor\ \rfloor$・$x^n$（$n$ が変数）など。新しい変数 $t$ に、いつも成り立つ不等式
//!   （$-1\le\sin u\le1$、$\lvert\sin u-\sin v\rvert\le\lvert u-v\rvert$、$e^u\ge1+u$、ベルヌーイの不等式など）だけを持たせる
//!
//! 囲んだ変数は、[`super::eval`] が「どの値でも成り立つ（強める）」「どれかの値で成り立つ（弱める）」の 2 通りに読む。
//! 値が定義されない所（分母 0・負の数の根号）の扱いも、同じ 2 通りで決める。

mod identities;
mod terms;

use super::algebra::{atom, and, or, product, power, Cond, Sign, Stop};
use crate::exact::mpoly::MPoly;
use crate::exact::num::{self, Int, Rat};
use crate::exact::Budget;
use crate::eval::Params;
use crate::functions::Func;
use crate::logic::lattice::Lattice;
use crate::parser::{BinOp, Constant, Expr, Formula, Rel, SetE};

/// 変数の数（多項式の指数の長さ）。後ろの [`SPARE`] 個は、量化を消す途中で使う
pub(crate) const N: usize = 18;
pub(crate) const SPARE: usize = 4;
/// 場合の数の上限
const MAX_CASES: usize = 48;
/// 有限の範囲を書き並べる数の上限
const MAX_LIST: usize = 1200;
/// 𝒫(S) を表す [`SetE::Image`] の名前
pub(crate) const POWER_SET: &str = "𝒫";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Kind {
    Real,
    Int,
    Rat,
}

/// 囲む関数
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Fun {
    Root(u32),
    Sin,
    Cos,
    Exp,
    Ln,
    Floor,
    Atan,
    Tanh,
    Sinh,
    Cosh,
    /// $b^e$
    Pow,
    /// 余り $\operatorname{mod}(a, m)$
    Mod,
    /// 長さ $\sqrt{u_1^2+\dots+u_n^2}$（三角不等式だけを使う）
    Norm,
    /// 多項式 $\sum c_kv^k=0$ の、ただ 1 つあると分かっている根（引数は $c_0,\dots,c_n$、下の端・上の端。端は、ビットが立っているときだけ使う）
    Only(u8),
    /// 数（囲みだけ分かっている）
    Number,
}

/// 関数の値を表す変数
#[derive(Debug, Clone)]
pub(crate) struct Aux {
    pub var: usize,
    pub fun: Fun,
    pub args: Vec<Fr>,
    /// 値についていつも成り立つこと
    pub facts: Cond,
    /// `facts` のうち、先に試す軽いもの（同じ関数の値が 2 つあれば、その間の不等式だけ）
    pub light: Cond,
    paired: bool,
    /// いちばん内側の、値を動かす量化の変数（無ければ定数）
    owner: Option<usize>,
}

impl Aux {
    /// `facts` が値をちょうど 1 つに決めるか
    pub fn exact(&self) -> bool {
        matches!(self.fun, Fun::Root(_) | Fun::Only(_))
    }
}

/// 調べられる形の文
#[derive(Debug, Clone)]
pub(crate) enum F {
    True,
    False,
    /// 条件と、それが意味を持つ所。`way` は、量化の変数ごとの、成り立ちやすい向き（大きいほどなら `true`。分かったものだけ）
    Lit { main: Cond, dom: Cond, way: Vec<(usize, bool)> },
    /// 読めるが、ここでは決められない条件
    Unknown,
    And(Vec<F>),
    Or(Vec<F>),
    /// 量化。`step` (m, r) は、もとの変数が m v + r であること（余りごとに分けた整数。ふつうは (1, 0)）
    Q { ex: bool, var: usize, kind: Kind, aux: Vec<Aux>, step: (i64, i64), body: Box<F> },
    /// ただ 1 つある（`one` は ∃ の形、`all` は普通の量化で書いた形）
    Unique { neg: bool, one: Box<F>, all: Box<F> },
}

impl F {
    pub fn not(self) -> F {
        match self {
            F::True => F::False,
            F::False => F::True,
            F::Lit { main, dom, way } => F::Lit { main: main.not(), dom, way: way.into_iter().map(|(v, up)| (v, !up)).collect() },
            F::Unknown => F::Unknown,
            F::And(v) => F::Or(v.into_iter().map(F::not).collect()),
            F::Or(v) => F::And(v.into_iter().map(F::not).collect()),
            F::Q { ex, var, kind, aux, step, body } => F::Q { ex: !ex, var, kind, aux, step, body: Box::new(body.not()) },
            F::Unique { neg, one, all } => F::Unique { neg: !neg, one, all: Box::new(all.not()) },
        }
    }

    fn all(v: Vec<F>) -> F {
        F::gather(v, true)
    }

    fn any(v: Vec<F>) -> F {
        F::gather(v, false)
    }

    fn gather(v: Vec<F>, all: bool) -> F {
        let mut out = Vec::new();
        for f in v {
            match (f, all) {
                (F::True, true) | (F::False, false) => {}
                (F::False, true) => return F::False,
                (F::True, false) => return F::True,
                (F::And(w), true) | (F::Or(w), false) => out.extend(w),
                (f, _) => out.push(f),
            }
        }
        match out.len() {
            0 if all => F::True,
            0 => F::False,
            1 => out.pop().unwrap(),
            _ if all => F::And(out),
            _ => F::Or(out),
        }
    }
}

/// 直せなかった理由
#[derive(Debug, Clone, PartialEq)]
pub(crate) enum No {
    /// この条件だけ決められない
    Unknown,
    /// 大きすぎる
    Big,
    /// この文は受けない（複素数・決めていない名前など。今までの道に任せる）
    Leave,
}

impl From<Stop> for No {
    fn from(_: Stop) -> No {
        No::Big
    }
}
impl From<crate::exact::mpoly::Big> for No {
    fn from(_: crate::exact::mpoly::Big) -> No {
        No::Big
    }
}
impl From<crate::exact::TimeUp> for No {
    fn from(_: crate::exact::TimeUp) -> No {
        No::Big
    }
}

type R<T> = Result<T, No>;

/// 分数（分母は因数のまま。どの因数も定数でない）
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct Fr {
    pub num: MPoly,
    pub den: Vec<MPoly>,
}

impl Fr {
    pub fn of(num: MPoly) -> Fr {
        Fr { num, den: Vec::new() }
    }
    pub fn var(i: usize) -> Fr {
        Fr::of(MPoly::var(N, i))
    }
    pub fn rat(v: Rat) -> Fr {
        Fr::of(MPoly::constant(N, v))
    }
    pub fn int(v: i64) -> Fr {
        Fr::rat(Rat::from(Int::from(v)))
    }
    pub fn constant(&self) -> Option<Rat> {
        if self.den.is_empty() { self.num.as_constant() } else { None }
    }
    pub fn uses(&self, x: usize) -> bool {
        self.num.deg_in(x) > 0 || self.den.iter().any(|d| d.deg_in(x) > 0)
    }

    fn add(&self, o: &Fr) -> R<Fr> {
        // 共通の分母: 重なる因数は 1 回
        let mut den = self.den.clone();
        let mut mine = Vec::new();
        let mut left = self.den.clone();
        for d in &o.den {
            match left.iter().position(|e| e == d) {
                Some(k) => {
                    left.remove(k);
                }
                None => {
                    den.push(d.clone());
                    mine.push(d.clone());
                }
            }
        }
        let times = |p: &MPoly, v: &[MPoly]| v.iter().try_fold(p.clone(), |p, d| p.mul(d));
        Ok(Fr { num: times(&self.num, &mine)?.add(&times(&o.num, &left)?)?, den }.tidy())
    }
    pub fn neg(&self) -> Fr {
        Fr { num: self.num.neg(), den: self.den.clone() }
    }
    pub fn sub(&self, o: &Fr) -> R<Fr> {
        self.add(&o.neg())
    }
    pub fn mul(&self, o: &Fr) -> R<Fr> {
        let den = self.den.iter().chain(&o.den).cloned().collect();
        Ok(Fr { num: self.num.mul(&o.num)?, den }.tidy())
    }
    /// 逆数（分子が 0 なら None）
    fn inv(&self) -> R<Option<Fr>> {
        if self.num.is_zero() {
            return Ok(None);
        }
        let mut num = MPoly::one(N);
        for d in &self.den {
            num = num.mul(d)?;
        }
        // 分母は、文字の因数をくくり出しておく
        let mut den = Vec::new();
        let mut rest = self.num.clone();
        for i in 0..N {
            while let Some(r) = rest.div_var(i).filter(|_| rest.deg_in(i) > 0) {
                den.push(MPoly::var(N, i));
                rest = r;
            }
        }
        match rest.as_constant() {
            Some(c) => num = num.scale(&(Rat::ONE / c)),
            None => den.push(rest),
        }
        Ok(Some(Fr { num, den }.tidy()))
    }
    fn pow(&self, k: u32) -> R<Fr> {
        let den = (0..k).flat_map(|_| self.den.iter().cloned()).collect();
        Ok(Fr { num: self.num.pow(k)?, den })
    }
    /// 分子と同じ因数を約す（値の無い点は、式を読むときの「意味を持つ所」に残してある）
    fn tidy(mut self) -> Fr {
        if self.num.is_zero() {
            self.den.clear();
        }
        let mut k = 0;
        while k < self.den.len() {
            match super::algebra::divide(&self.num, &self.den[k]) {
                Ok(Some(q)) => {
                    self.num = q;
                    self.den.remove(k);
                }
                _ => k += 1,
            }
        }
        self
    }
}

/// $a\ \square\ b$（分母が 0 でない所で）
pub(crate) fn cmp(a: &Fr, b: &Fr, s: Sign) -> R<Cond> {
    let d = a.sub(b)?;
    sign_of(&d, s)
}

fn sign_of(d: &Fr, s: Sign) -> R<Cond> {
    if matches!(s, Sign::Eq | Sign::Ne) || d.den.is_empty() {
        return Ok(atom(d.num.clone(), s));
    }
    // 同じ因数が 2 つずつあれば、符号に関わらない
    let mut f: Vec<MPoly> = Vec::new();
    for q in &d.den {
        match f.iter().position(|p| p == q) {
            Some(k) => {
                f.remove(k);
            }
            None => f.push(q.clone()),
        }
    }
    f.push(d.num.clone());
    let lt = product(&f, Sign::Lt)?;
    Ok(if s == Sign::Lt { lt } else { or(vec![lt, atom(d.num.clone(), Sign::Eq)]) })
}

/// 場合ごとの値
type Cases = Vec<(Cond, Fr)>;

pub(crate) struct Builder {
    /// 量化の変数（名前・番号・種類）
    scope: Vec<(String, usize, Kind)>,
    /// そのうち、分数の格子を動くもの（番号と格子。文書 34 の NS2）
    grids: Vec<(usize, Lattice)>,
    live: Vec<Aux>,
    params: Params,
    /// 読んでいる条件の、意味を持つ所
    dom: Vec<Cond>,
    /// 使ったスライダー
    pub used: Vec<String>,
    /// 平方和の根を、長さ [`Fun::Norm`] として読む
    norms: bool,
    /// 三角関数・指数関数を、加法定理などで開いて読む（[`identities`]）
    identities: bool,
    /// 開いた角の、項（文字の次数）ごとの分母
    units: Vec<(Vec<u32>, Int)>,
    /// 長さ（`identities` なら、開ける関数）を 1 つでも読んだか
    found: bool,
    /// 読み方（ふつう・長さ・恒等式）で木の変わるもの（開ける関数・平方和の根・べき根の値）を 1 つでも読んだか
    special: bool,
    /// 読んだ「意味を持つ所」の外にも、値のある点があるかもしれないか（$(-2)^x$ は $x=2$ なら 4）
    partial: bool,
    /// 分数で計算した漸化式の項（計算できなければ None）と、近くの数とだけ分かっている項（下の端・上の端・変数）。[`terms`]
    terms: std::collections::HashMap<(String, i64), Option<Rat>>,
    soft: std::collections::HashMap<String, (f64, f64, Option<usize>)>,
    /// 展開で数にたたまれた、丸めの入っているかもしれない小数（ビット）
    folded: std::collections::HashSet<u64>,
}

impl Builder {
    pub fn new(params: &Params) -> Builder {
        Builder { scope: Vec::new(), grids: Vec::new(), live: Vec::new(), params: params.clone(), dom: Vec::new(), used: Vec::new(), norms: false, identities: false, units: Vec::new(), found: false, special: false, partial: false, terms: Default::default(), soft: Default::default(), folded: Default::default() }
    }

    /// 三角関数・指数関数を、加法定理などで開いて読む。`units` は、1 回読んだときの角の分母（[`Builder::angles`]）
    pub fn with_identities(params: &Params, units: Vec<(Vec<u32>, Int)>) -> Builder {
        Builder { identities: true, units, ..Builder::new(params) }
    }

    pub fn angles(&self) -> Vec<(Vec<u32>, Int)> {
        self.units.clone()
    }

    /// 平方和の根を、三角不等式だけを持つ「長さ」として読む
    pub fn with_norms(params: &Params) -> Builder {
        Builder { norms: true, ..Builder::new(params) }
    }

    /// 量化しない文字 `names`（番号は 0 から順に）が残る条件
    pub fn with_free(params: &Params, names: &[String]) -> Builder {
        let mut b = Builder::new(params);
        for (k, n) in names.iter().enumerate() {
            b.params.remove(n);
            b.scope.push((n.clone(), k, Kind::Real));
        }
        b
    }

    /// その読み方（長さ・恒等式）が要る式を 1 つでも読んだか
    /// どの読み方でも同じ木になるか
    pub fn alike(&self) -> bool {
        !self.special
    }

    pub fn found(&self) -> bool {
        self.found
    }

    /// 定数の値の変数（文の全体の外で量化する）
    pub fn constants(self) -> Vec<Aux> {
        self.live
    }

    fn fresh(&self) -> R<usize> {
        let next = self.scope.iter().map(|s| s.1 + 1).chain(self.live.iter().map(|a| a.var + 1)).max().unwrap_or(0);
        if next >= N - SPARE { Err(No::Big) } else { Ok(next) }
    }

    fn kind(&self, var: usize) -> Kind {
        self.scope.iter().find(|s| s.1 == var).map_or(Kind::Real, |s| s.2)
    }

    // ---- 論理式 ----

    pub fn formula(&mut self, f: &Formula) -> R<F> {
        let two = |me: &mut Self, a: &Formula, b: &Formula| -> R<(F, F)> { Ok((me.formula(a)?, me.formula(b)?)) };
        Ok(match f {
            Formula::True => F::True,
            Formula::False => F::False,
            Formula::Chain(c) => {
                let mut v = Vec::new();
                for (k, r) in c.rels.iter().enumerate() {
                    v.push(self.relation(&c.exprs[k], *r, &c.exprs[k + 1])?);
                }
                F::all(v)
            }
            Formula::Ne(a, b) => self.relation(a, Rel::Eq, b)?.not(),
            Formula::Not(a) => self.formula(a)?.not(),
            Formula::And(v) => {
                if let Some(u) = self.unique(v)? {
                    return Ok(u);
                }
                F::all(v.iter().map(|g| self.formula(g)).collect::<R<_>>()?)
            }
            Formula::Or(v) => F::any(v.iter().map(|g| self.formula(g)).collect::<R<_>>()?),
            Formula::Implies(a, b) => {
                let (a, b) = two(self, a, b)?;
                F::any(vec![a.not(), b])
            }
            Formula::Nand(a, b) => {
                let (a, b) = two(self, a, b)?;
                F::all(vec![a, b]).not()
            }
            Formula::Nor(a, b) => {
                let (a, b) = two(self, a, b)?;
                F::any(vec![a, b]).not()
            }
            Formula::Iff(a, b) => {
                let (a, b) = two(self, a, b)?;
                F::any(vec![F::all(vec![a.clone(), b.clone()]), F::all(vec![a.not(), b.not()])])
            }
            Formula::Xor(a, b) => {
                let (a, b) = two(self, a, b)?;
                F::any(vec![F::all(vec![a.clone(), b.clone().not()]), F::all(vec![a.not(), b])])
            }
            Formula::In(e, s) => self.member(e, s, 0)?,
            Formula::Set(_) => return Err(No::Leave),
            Formula::Big { .. } => {
                let g = crate::expand::expand_big(f, &self.params).map_err(|_| No::Leave)?;
                if matches!(g, Formula::Big { .. }) {
                    return Err(No::Leave);
                }
                self.formula(&g)?
            }
            Formula::Quant { exists, var, range, body } => self.quant(*exists, var, range.as_deref(), body)?,
        })
    }

    /// ∃! の形（[`crate::parser::unique_formula`]）か
    fn unique(&mut self, v: &[Formula]) -> R<Option<F>> {
        let [Formula::Quant { exists: true, var, .. }, all @ Formula::Quant { exists: false, body, .. }] = v else { return Ok(None) };
        if !matches!(&**body, Formula::Quant { var: w, .. } if *w == crate::parser::other_name(var)) {
            return Ok(None);
        }
        let one = self.formula(&v[0])?;
        let all = self.formula(all)?;
        Ok(Some(match one {
            F::True | F::False | F::Or(_) => F::all(vec![one, all]),
            _ => F::Unique { neg: false, one: Box::new(one.clone()), all: Box::new(F::all(vec![one, all])) },
        }))
    }

    fn relation(&mut self, l: &Expr, r: Rel, m: &Expr) -> R<F> {
        let (l, m) = (self.expand(l)?, self.expand(m)?);
        self.compare(&l, r, &m)
    }

    fn compare(&mut self, l: &Expr, r: Rel, m: &Expr) -> R<F> {
        // 点・ベクトル・行列どうしは成分ごと。v = 0 の 0 は零ベクトル（文書 33 の TI11）
        let parts = |e: &Expr| match e {
            Expr::Tuple(v) => Some((v.len(), 1, v.clone())),
            Expr::Matrix { rows, cols, items } => Some((*rows, *cols, items.clone())),
            _ => None,
        };
        let zeros = |(rows, cols, v): &(usize, usize, Vec<Expr>)| (*rows, *cols, vec![Expr::Num(0.0); v.len()]);
        let sides = match (parts(l), parts(m)) {
            (Some(a), Some(b)) => Some((a, b)),
            (Some(a), None) if *m == Expr::Num(0.0) => Some((a.clone(), zeros(&a))),
            (None, Some(b)) if *l == Expr::Num(0.0) => Some((zeros(&b), b)),
            (None, None) => None,
            _ => return Err(No::Leave),
        };
        if let Some(((n, k, a), (p, q, b))) = sides {
            if r != Rel::Eq || (n, k) != (p, q) || a.iter().chain(&b).any(|e| parts(e).is_some()) {
                return Err(No::Leave);
            }
            return Ok(F::all(a.iter().zip(&b).map(|(a, b)| self.compare(a, Rel::Eq, b)).collect::<R<_>>()?));
        }
        let (l, m, s) = match r {
            Rel::Eq => (l, m, Sign::Eq),
            Rel::Lt => (l, m, Sign::Lt),
            Rel::Le => (l, m, Sign::Le),
            Rel::Gt => (m, l, Sign::Lt),
            Rel::Ge => (m, l, Sign::Le),
            #[allow(unreachable_patterns)]
            _ => return Ok(F::Unknown),
        };
        self.literal(l, m, s)
    }

    /// $l\ \square\ m$（□ は <・≤・=）
    fn literal(&mut self, l: &Expr, m: &Expr, s: Sign) -> R<F> {
        // |u| < m は u < m ∧ −u < m。max・min も同じ（場合に分けるより式が増えない）
        if s != Sign::Eq {
            if let Some((v, max)) = extreme(l) {
                let parts = v.iter().map(|e| self.literal(e, m, s)).collect::<R<_>>()?;
                return Ok(if max { F::all(parts) } else { F::any(parts) });
            }
            if let Some((v, max)) = extreme(m) {
                let parts = v.iter().map(|e| self.literal(l, e, s)).collect::<R<_>>()?;
                return Ok(if max { F::any(parts) } else { F::all(parts) });
            }
        }
        let before = self.dom.len();
        let got = self.term(l).and_then(|a| Ok((a, self.term(m)?)));
        let dom = and(self.dom.split_off(before));
        let (a, b) = match got {
            Ok(v) => v,
            Err(No::Unknown) => return Ok(F::Unknown),
            Err(e) => return Err(e),
        };
        let mut out = Vec::new();
        let mut parts = Vec::new();
        for (g, x) in &a {
            for (h, y) in &b {
                let g = and(vec![g.clone(), h.clone()]);
                if g != Cond::False {
                    let d = x.sub(y)?;
                    let d = if self.identities { self.normal(d)? } else { d };
                    out.push(and(vec![g.clone(), self.rooted(&d, s)?]));
                    parts.push((g, d));
                }
            }
        }
        let way = if s == Sign::Eq { Vec::new() } else { self.ways(&parts) };
        Ok(match or(out) {
            Cond::True if dom == Cond::True => F::True,
            Cond::False if dom == Cond::True => F::False,
            main => F::Lit { main, dom, way },
        })
    }

    /// 場合ごとの条件 $d<0$（$d\le0$）が、どの変数について、どちら向きに成り立ちやすいか。
    /// $d=cv+r$（$c$・$r$ に v が無い）で、その場合の中で $c$ の符号が決まるもの。分母を払うと見えなくなるので、その前に見る
    fn ways(&self, parts: &[(Cond, Fr)]) -> Vec<(usize, bool)> {
        let one = |v: usize| -> Option<bool> {
            let mut way = None;
            for (g, d) in parts {
                if g.uses(v) || d.den.iter().any(|q| q.deg_in(v) > 0) || self.live.iter().any(|a| d.uses(a.var) && a.args.iter().any(|x| x.uses(v))) {
                    return None;
                }
                if d.num.deg_in(v) == 0 {
                    continue;
                }
                if d.num.deg_in(v) != 1 {
                    return None;
                }
                let c = Fr { num: super::algebra::coefficients(&d.num, v).remove(1), den: d.den.clone() }.tidy();
                let up = match c.constant() {
                    Some(c) => num::sign(&c) < 0,
                    None => {
                        let never = |s: Cond| super::simplify::tidy(&and(vec![g.clone(), s])) == Cond::False;
                        let zero = Fr::int(0);
                        if never(cmp(&c, &zero, Sign::Lt).ok()?) { false } else if never(cmp(&zero, &c, Sign::Lt).ok()?) { true } else { return None }
                    }
                };
                if way.is_some_and(|w| w != up) {
                    return None;
                }
                way = Some(up);
            }
            way
        };
        self.scope.iter().filter_map(|s| Some((s.1, one(s.1)?))).collect()
    }

    /// $d\ \square\ 0$。平方根が 1 つだけ入っていれば、根号を消した条件に直す
    fn rooted(&self, d: &Fr, s: Sign) -> R<Cond> {
        let roots: Vec<&Aux> = self.live.iter().filter(|a| a.fun == Fun::Root(2) && d.uses(a.var)).collect();
        if let [t] = roots[..] {
            let u = &t.args[0];
            if u.den.is_empty() && d.den.iter().all(|q| q.deg_in(t.var) == 0) {
                // t² を u に置き換えて P + Q t に
                let (mut p, mut q) = (MPoly::zero(N), MPoly::zero(N));
                let mut w = MPoly::one(N);
                for (k, c) in super::algebra::coefficients(&d.num, t.var).into_iter().enumerate() {
                    if k > 1 && k % 2 == 0 {
                        w = w.mul(&u.num)?;
                    }
                    let term = c.mul(&w)?;
                    if k % 2 == 0 { p = p.add(&term)? } else { q = q.add(&term)? }
                }
                let at = |p: MPoly, q: MPoly| super::algebra::radical(p, q, &u.num, s);
                if d.den.is_empty() || matches!(s, Sign::Eq | Sign::Ne) {
                    return Ok(at(p, q)?);
                }
                let minus: Vec<MPoly> = d.den.clone();
                let below = product(&minus, Sign::Lt)?;
                return Ok(or(vec![and(vec![below.clone(), at(p.neg(), q.neg())?]), and(vec![below.not(), at(p, q)?])]));
            }
        }
        sign_of(d, s)
    }

    // ---- 集合 ----

    /// 名前の集合の定義を開く
    fn open(&self, s: &SetE, depth: usize) -> R<SetE> {
        match s {
            SetE::Named(n) if depth < 32 => match crate::expand::set_def(n) {
                Some(t) => self.open(&t, depth + 1),
                None => Ok(s.clone()),
            },
            // 番号の消せる ⋃・⋂ と、ℚ・格子になる分数の内包（文書 34 の NS2）
            _ => Ok(crate::logic::endless::judged(s, &self.params)),
        }
    }

    /// 素数の集合 ℙ（自分で決めた名前でなければ）
    fn primes(s: &SetE) -> bool {
        matches!(s, SetE::Named(n) if matches!(n.as_str(), "vec_P" | "bb_P") && crate::expand::set_def(n).is_none())
    }

    fn member(&mut self, e: &Expr, s: &SetE, depth: usize) -> R<F> {
        if depth > 32 {
            return Err(No::Leave);
        }
        let s = self.open(s, 0)?;
        if Self::primes(&s) {
            return self.prime(e);
        }
        let d = depth + 1;
        if let Some((l, more)) = self.grid(&s) {
            let inside = self.on_grid(e, &l)?;
            let x = crate::logic::endless::element();
            return Ok(F::all(vec![inside, self.formula(&more.rewrite_exprs(&|v| (*v == x).then(|| e.clone())))?]));
        }
        Ok(match &s {
            SetE::Empty => F::False,
            SetE::Interval { lo, hi, .. } if lo.infinity_sign().is_some() && hi.infinity_sign().is_some() => self.defined(e)?,
            SetE::Finite(items) => F::any(items.iter().map(|x| self.relation(e, Rel::Eq, x)).collect::<R<_>>()?),
            SetE::Interval { lo, hi, lo_open, hi_open } => {
                let mut v = Vec::new();
                for (a, b, open) in [(lo, e, lo_open), (e, hi, hi_open)] {
                    if a.infinity_sign().is_none() && b.infinity_sign().is_none() {
                        v.push(self.relation(a, if *open { Rel::Lt } else { Rel::Le }, b)?);
                    }
                }
                F::all(v)
            }
            SetE::Numbers('ℝ') => self.defined(e)?,
            SetE::Numbers(c @ ('ℤ' | 'ℕ' | 'ℚ')) => {
                let inside = self.lattice(e, *c != 'ℚ')?;
                if *c == 'ℕ' { F::all(vec![inside, self.relation(&Expr::Num(1.0), Rel::Le, e)?]) } else { inside }
            }
            SetE::Product(parts) => {
                let Expr::Tuple(items) = self.expand(e)? else { return Err(No::Leave) };
                if items.len() != parts.len() {
                    return Err(No::Leave);
                }
                F::all(items.iter().zip(parts).map(|(x, p)| self.member(x, p, d)).collect::<R<_>>()?)
            }
            SetE::Union(a, b) => F::any(vec![self.member(e, a, d)?, self.member(e, b, d)?]),
            SetE::Inter(a, b) => F::all(vec![self.member(e, a, d)?, self.member(e, b, d)?]),
            SetE::Diff(a, b) => F::all(vec![self.member(e, a, d)?, self.member(e, b, d)?.not()]),
            SetE::SymDiff(a, b) => {
                let (a, b) = (self.member(e, a, d)?, self.member(e, b, d)?);
                F::any(vec![F::all(vec![a.clone(), b.clone().not()]), F::all(vec![a.not(), b])])
            }
            SetE::Complement(a) => self.member(e, a, d)?.not(),
            SetE::Builder { point, cond } => {
                let point_e = self.expand(e)?;
                // 式の集合 {f(t) ∣ t ∈ A} の要素: ある t で e = f(t)
                if let Some((names, point, cond)) = self.image(point, cond) {
                    let sides: Vec<(Expr, Expr)> = match (point_e, point) {
                        (Expr::Tuple(a), Expr::Tuple(b)) if a.len() == b.len() => a.into_iter().zip(b).collect(),
                        (Expr::Tuple(_), _) | (_, Expr::Tuple(_)) => return Err(No::Leave),
                        (a, b) => vec![(a, b)],
                    };
                    let equal = sides.into_iter().map(|(a, b)| Formula::Chain(crate::parser::Chain { exprs: vec![a, b], rels: vec![Rel::Eq], pos: Vec::new() })).collect();
                    return self.formula(&over_image(true, &names, cond, Formula::And(equal)));
                }
                let names: Vec<&String> = match point {
                    Expr::Var(v) => vec![v],
                    Expr::Tuple(v) => v.iter().map(|x| if let Expr::Var(n) = x { Ok(n) } else { Err(No::Unknown) }).collect::<R<_>>()?,
                    _ => return Ok(F::Unknown),
                };
                let values: Vec<Expr> = match (&point_e, point) {
                    (Expr::Tuple(v), Expr::Tuple(_)) if v.len() == names.len() => v.clone(),
                    (_, Expr::Var(_)) => vec![point_e.clone()],
                    _ => return Err(No::Leave),
                };
                let g = crate::logic::substitute(cond, &|v| names.iter().position(|n| *n == v).map(|k| values[k].clone()));
                self.formula(&g)?
            }
            _ => return Err(No::Leave),
        })
    }

    /// 実数の値があるか（$\frac1x\in\mathbb R$ は $x\ne0$ のこと）
    fn defined(&mut self, e: &Expr) -> R<F> {
        // 量化の変数そのもの
        if matches!(e, Expr::Var(v) if self.scope.iter().any(|s| s.0 == *v)) {
            return Ok(F::True);
        }
        Ok(self.value(e)?.map_or(F::Unknown, |(_, f)| f))
    }

    /// 式の値と、値がある条件。読めなければ None
    fn value(&mut self, e: &Expr) -> R<Option<(Cases, F)>> {
        let e = match self.expand(e) {
            Ok(e) => e,
            Err(No::Unknown) => return Ok(None),
            Err(x) => return Err(x),
        };
        let (before, partial) = (self.dom.len(), std::mem::replace(&mut self.partial, false));
        let got = self.term(&e);
        let dom = and(self.dom.split_off(before));
        let partial = std::mem::replace(&mut self.partial, partial);
        let v = match got {
            Ok(v) => v,
            Err(No::Unknown) => return Ok(None),
            Err(x) => return Err(x),
        };
        let has = match dom {
            Cond::True => F::True,
            // 外にも値があるかもしれなければ、「ある」とだけ言える
            dom if partial => F::Lit { main: Cond::True, dom, way: Vec::new() },
            Cond::False => F::False,
            main => F::Lit { main, dom: Cond::True, way: Vec::new() },
        };
        Ok(Some((v, has)))
    }

    /// 詰まった格子 {k/10ⁿ} か（文書 34 の NS2）
    fn grid(&self, s: &SetE) -> Option<(Lattice, Formula)> {
        crate::logic::endless::lattice(s, &self.params).filter(|(l, _)| l.dense())
    }

    /// 式の値が格子に入るか: 格子は和・差・整数の倍で閉じていて、格子の数の積は、積の格子に入る
    fn on_grid(&mut self, e: &Expr, l: &Lattice) -> R<F> {
        let Some((v, has)) = self.value(e)? else { return Ok(F::Unknown) };
        let [(Cond::True, x)] = &v[..] else { return Ok(F::Unknown) };
        if let Some(c) = x.constant() {
            return Ok(if l.contains(&c) { has } else { F::False });
        }
        if !x.den.is_empty() {
            return Ok(F::Unknown);
        }
        let ring = |i: usize| -> Option<Lattice> {
            if let Some((_, l)) = self.grids.iter().find(|g| g.0 == i) {
                return Some(l.clone());
            }
            let inside = self.scope.iter().any(|s| s.1 == i);
            match self.kind(i) {
                Kind::Int if inside => Some(Lattice::integers()),
                Kind::Rat if inside => Some(Lattice::rationals()),
                _ => None,
            }
        };
        let good = x.num.t.iter().all(|(powers, c)| {
            let one = Lattice::integers().times(c);
            let all = powers.iter().enumerate().try_fold(one, |acc, (i, k)| {
                let acc = acc?;
                if *k == 0 {
                    return Some(Some(acc));
                }
                let r = ring(i)?;
                Some((0..*k).try_fold(acc, |a, _| a.product(&r)))
            });
            all.flatten().is_some_and(|m| l.includes(&m))
        });
        Ok(if good { has } else { F::Unknown })
    }

    /// 整数か（`int`）・有理数か
    fn lattice(&mut self, e: &Expr, int: bool) -> R<F> {
        let Some((v, has)) = self.value(e)? else { return Ok(F::Unknown) };
        let [(Cond::True, x)] = &v[..] else { return Ok(F::Unknown) };
        if let Some(c) = x.constant() {
            return Ok(if !int || num::as_int(&c).is_some() { has } else { F::False });
        }
        let kinds = |k: Kind| k == Kind::Int || (!int && k == Kind::Rat);
        let good = (0..N).all(|i| !x.uses(i) || (kinds(self.kind(i)) && self.scope.iter().any(|s| s.1 == i)));
        let whole = !int || (x.den.is_empty() && x.num.t.values().all(|c| num::as_int(c).is_some()));
        Ok(if good && whole { has } else { F::Unknown })
    }

    fn prime(&mut self, e: &Expr) -> R<F> {
        let Some((v, has)) = self.value(e)? else { return Ok(F::Unknown) };
        let [(Cond::True, x)] = &v[..] else { return Ok(F::Unknown) };
        Ok(match x.constant().map(|c| num::as_int(&c)) {
            Some(Some(n)) => match num::is_prime_certain(&n) {
                Some(true) => has,
                Some(false) => F::False,
                None => F::Unknown,
            },
            Some(None) => F::False,
            None => F::Unknown,
        })
    }

    /// 要素が名前だけでない集合 {f(t) ∣ 条件} の、束縛する名前・要素の式・条件。名前は、外側・内側と重ならないものに替える。
    /// 要素が名前（の組）だけなら None
    fn image(&self, point: &Expr, cond: &Formula) -> Option<(Vec<String>, Expr, Formula)> {
        let plain = |e: &Expr| matches!(e, Expr::Var(_));
        if plain(point) || matches!(point, Expr::Tuple(v) if v.iter().all(plain)) {
            return None;
        }
        let names = crate::bound::names(point, cond, &|n| self.params.contains_key(n) || self.scope.iter().any(|s| s.0 == n));
        if names.is_empty() {
            return None;
        }
        let fresh = |n: &str| format!("{n}′{}", self.scope.len());
        let to = |v: &str| names.iter().any(|n| n == v).then(|| Expr::Var(fresh(v)));
        Some((names.iter().map(|n| fresh(n)).collect(), point.substitute(&to), crate::logic::substitute(cond, &to)))
    }

    // ---- 量化 ----

    /// 量化の変数が式の集合 {f(t) ∣ t ∈ A} を動くなら、t を動かす同じ文
    pub(super) fn through_image(&self, ex: bool, var: &str, range: Option<&SetE>, body: &Formula) -> R<Option<Formula>> {
        let Some((set, rest)) = range.map_or_else(|| element_of(ex, var, body), |s| Some((s.clone(), body.clone()))) else { return Ok(None) };
        let set = self.open(&set, 0)?;
        if self.grid(&set).is_some() {
            return Ok(None);
        }
        let SetE::Builder { point, cond } = set else { return Ok(None) };
        Ok(self.image(&point, &cond).map(|(names, point, cond)| {
            let rest = crate::logic::substitute(&rest, &|v| (v == var).then(|| point.clone()));
            over_image(ex, &names, cond, rest)
        }))
    }

    fn quant(&mut self, ex: bool, var: &str, range: Option<&SetE>, body: &Formula) -> R<F> {
        let join = |v: Vec<F>| if ex { F::any(v) } else { F::all(v) };
        // 式の集合を動く s ∈ {f(t) ∣ t ∈ A} は、t ∈ A を動かして s に f(t) を入れる（どちらの書き方も同じ文）
        if let Some(f) = self.through_image(ex, var, range, body)? {
            return self.formula(&f);
        }
        let range = range.map(|s| self.open(s, 0)).transpose()?;
        match &range {
            Some(SetE::Empty) => return Ok(if ex { F::False } else { F::True }),
            Some(SetE::Finite(items)) => {
                let items = items.clone();
                return self.each(ex, var, items.into_iter(), body);
            }
            Some(SetE::Union(a, b)) => {
                let parts = vec![self.quant(ex, var, Some(a), body)?, self.quant(ex, var, Some(b), body)?];
                return Ok(join(parts));
            }
            // 部分集合を動く X ∈ 𝒫(S)
            Some(SetE::Image(name, s)) if name == POWER_SET => {
                let items = match self.open(s, 0)? {
                    SetE::Finite(v) => v,
                    SetE::Empty => Vec::new(),
                    _ => return Ok(F::Unknown),
                };
                if items.len() > 10 {
                    return Ok(F::Unknown);
                }
                let mut parts = Vec::new();
                for bits in 0..1usize << items.len() {
                    let sub: Vec<Expr> = items.iter().enumerate().filter(|(k, _)| bits >> k & 1 == 1).map(|(_, e)| e.clone()).collect();
                    let sub = if sub.is_empty() { SetE::Empty } else { SetE::Finite(sub) };
                    parts.push(self.formula(&put_set(body, var, &sub))?);
                }
                return Ok(join(parts));
            }
            Some(s) => {
                // 数を並べられる整数の範囲
                if let Some((lo, hi)) = self.integer_ends(s)? {
                    let count = &hi - &lo + Int::ONE;
                    if count <= Int::from(200) {
                        let mut items = Vec::new();
                        let mut k = lo;
                        while k <= hi {
                            items.push(whole(&k));
                            k += Int::ONE;
                        }
                        let inside = Formula::In(Expr::Var(var.into()), s.clone());
                        let body = if ex { Formula::And(vec![inside, body.clone()]) } else { Formula::Implies(Box::new(inside), Box::new(body.clone())) };
                        return self.each(ex, var, items.into_iter(), &body);
                    }
                }
                // 点の変数は成分ごとに
                let n = match s {
                    SetE::Product(p) => p.len(),
                    _ => crate::logic::arity(s, &crate::expand::set_def).unwrap_or(1),
                };
                if n > 1 {
                    let names: Vec<String> = (1..=n).map(|k| format!("{var}′{k}")).collect();
                    let point = Expr::Tuple(names.iter().map(|v| Expr::Var(v.clone())).collect());
                    // 成分 p_1・p_x を先に、残りの p を組に
                    let body = body.rewrite_exprs(&|e| match e {
                        Expr::Index { name, index } if name == var => {
                            let k = match &**index {
                                Expr::Num(k) if k.fract() == 0.0 && *k >= 1.0 => *k as usize - 1,
                                Expr::Var(l) => ["x", "y", "z"].iter().position(|c| c == l)?,
                                _ => return None,
                            };
                            names.get(k).map(|v| Expr::Var(v.clone()))
                        }
                        _ => None,
                    });
                    let body = crate::logic::substitute(&body, &|v| (v == var).then(|| point.clone()));
                    let inside = Formula::In(point.clone(), s.clone());
                    let mut f = if ex { Formula::And(vec![inside, body]) } else { Formula::Implies(Box::new(inside), Box::new(body)) };
                    for v in names.into_iter().rev() {
                        f = Formula::Quant { exists: ex, var: v, range: None, body: Box::new(f) };
                    }
                    return self.formula(&f);
                }
            }
            None => {}
        }
        let kind = range.as_ref().map_or(Ok(Kind::Real), |s| self.kind_of(s))?;
        // 格子を動く変数の等式は、解が格子に入るかで決める
        if let Some(s) = range.as_ref().filter(|s| self.grid_in(s, 0).is_some()) {
            if let Some(f) = self.at_roots(ex, var, s, body)? {
                return Ok(f);
            }
        }
        // 0 でない数 N を割り切る d だけを見ればよい文は、約数を並べて調べる（文書 33 の TI11）
        if let (Kind::Int, Some(s)) = (kind, &range) {
            if let Some(items) = self.divisors(ex, var, body) {
                let inside = Formula::In(Expr::Var(var.into()), s.clone());
                let body = if ex { Formula::And(vec![inside, body.clone()]) } else { Formula::Implies(Box::new(inside), Box::new(body.clone())) };
                return self.each(ex, var, items.into_iter(), &body);
            }
        }
        // 余り・(−1)ⁿ があれば、余りごとに分ける
        if kind == Kind::Int {
            let m = self.modulus(var, body);
            if m > 1 {
                let parts = (0..m)
                    .map(|r| {
                        let to = Expr::Bin(
                            BinOp::Add,
                            Box::new(Expr::Bin(BinOp::Mul, Box::new(Expr::Num(m as f64)), Box::new(Expr::Var(var.into())))),
                            Box::new(Expr::Num(r as f64)),
                        );
                        self.bind(ex, var, kind, range.as_ref(), Some(((m, r), &to)), body)
                    })
                    .collect::<R<Vec<_>>>()?;
                return Ok(join(parts));
            }
        }
        self.bind(ex, var, kind, range.as_ref(), None, body)
    }

    /// ∃d (d ∣ N ∧ …)・∀d (d ∣ N ⇒ …) の、N の約数（正と負）。d ∣ N は $\exists k\in\mathbb Z\ N=dk$ と書いてもよい
    pub(super) fn divisors(&mut self, ex: bool, var: &str, body: &Formula) -> Option<Vec<Expr>> {
        /// ここまでの N（倍精度で正確に書ける整数）
        const TOP: i64 = 1 << 53;
        let given = match body {
            Formula::Implies(a, _) if !ex => a,
            f if ex => f,
            _ => return None,
        };
        let mut parts = vec![given];
        let mut whole = Vec::new();
        while let Some(f) = parts.pop() {
            match f {
                Formula::And(v) => parts.extend(v),
                Formula::Chain(c) => {
                    if let ([Expr::Call(Func::Mod, v), Expr::Num(z)], [Rel::Eq]) = (&c.exprs[..], &c.rels[..]) {
                        if *z == 0.0 && v.len() == 2 && matches!(&v[1], Expr::Var(d) if d == var) && !v[0].uses_var(var) {
                            whole.push(v[0].clone());
                        }
                    }
                    // gcd(d, N) = d・lcm(d, N) = N も、d が N の約数であること
                    if let ([a, b], [Rel::Eq]) = (&c.exprs[..], &c.rels[..]) {
                        let own = |e: &Expr| matches!(e, Expr::Var(d) if d == var);
                        for (call, side) in [(a, b), (b, a)] {
                            let Expr::Call(f @ (Func::Gcd | Func::Lcm), v) = call else { continue };
                            let Some(n) = (match v.as_slice() {
                                [p, q] if own(p) && !q.uses_var(var) => Some(q),
                                [p, q] if own(q) && !p.uses_var(var) => Some(p),
                                _ => None,
                            }) else { continue };
                            if if *f == Func::Gcd { own(side) } else { side == n } {
                                whole.push(n.clone());
                            }
                        }
                    }
                }
                Formula::Quant { exists: true, var: k, range: Some(s), body } if k != var && matches!(self.kind_of(s), Ok(Kind::Int)) => {
                    let Formula::Chain(c) = &**body else { continue };
                    let ([a, b], [Rel::Eq]) = (&c.exprs[..], &c.rels[..]) else { continue };
                    let is = |e: &Expr, n: &str| matches!(e, Expr::Var(v) if v == n);
                    let product = |e: &Expr| matches!(e, Expr::Bin(BinOp::Mul, p, q) if is(p, var) && is(q, k) || is(p, k) && is(q, var));
                    let free = |e: &Expr| !e.uses_var(var) && !e.uses_var(k);
                    whole.extend([(a, b), (b, a)].into_iter().filter(|(n, p)| free(n) && product(p)).map(|(n, _)| n.clone()));
                }
                _ => {}
            }
        }
        let n = whole.iter().find_map(|e| {
            let v = num::as_int(&self.number(e)?)?;
            i64::try_from(v).ok().map(|v| v.saturating_abs()).filter(|v| (1..=TOP).contains(v))
        })?;
        let out: Vec<i64> = crate::expand::divisor_sets::divisors(n as u64).into_iter().map(|d| d as i64).collect();
        (2 * out.len() <= MAX_LIST).then(|| out.iter().flat_map(|d| [*d, -d]).map(|d| Expr::Num(d as f64)).collect())
    }

    /// 格子（有理数だけ）を動く ∃x ∈ s（等式 かつ …）・∀x ∈ s（≠ …）を、有理数の解ごとの条件に。真か偽に決まらなければ None
    fn at_roots(&mut self, ex: bool, var: &str, s: &SetE, body: &Formula) -> R<Option<F>> {
        let parts: Vec<Formula> = match (body, ex) {
            (Formula::And(v), true) => v.clone(),
            (f @ Formula::Chain(_), true) => vec![f.clone()],
            (Formula::Ne(a, b), false) => vec![Formula::Chain(crate::parser::Chain { exprs: vec![a.clone(), b.clone()], rels: vec![Rel::Eq], pos: vec![0, 0] })],
            _ => return Ok(None),
        };
        let found = parts.iter().enumerate().find_map(|(k, f)| {
            let Formula::Chain(c) = f else { return None };
            let ([l, r], [Rel::Eq]) = (&c.exprs[..], &c.rels[..]) else { return None };
            crate::logic::endless::rational_solutions(l, r, var, &self.params).map(|v| (k, v))
        });
        let Some((k, roots)) = found else { return Ok(None) };
        let ways = roots.into_iter().map(|x| {
            let rest = parts.iter().enumerate().filter(|(j, _)| *j != k).map(|(_, f)| crate::logic::substitute(f, &|v| (v == var).then(|| x.clone())));
            Formula::And(std::iter::once(Formula::In(x.clone(), s.clone())).chain(rest).collect())
        });
        let f = self.formula(&Formula::Or(ways.collect()))?;
        Ok(matches!(f, F::True | F::False).then(|| if ex { f } else { f.not() }))
    }

    /// 値を 1 つずつ入れて並べる
    fn each(&mut self, ex: bool, var: &str, items: impl ExactSizeIterator<Item = Expr>, body: &Formula) -> R<F> {
        if items.len() > MAX_LIST {
            return Err(No::Big);
        }
        let mut parts = Vec::new();
        for x in items {
            let f = self.formula(&crate::logic::substitute(body, &|v| (v == var).then(|| x.clone())))?;
            match (&f, ex) {
                (F::True, true) => return Ok(F::True),
                (F::False, false) => return Ok(F::False),
                _ => parts.push(f),
            }
        }
        Ok(if ex { F::any(parts) } else { F::all(parts) })
    }

    /// 変数を 1 つ置いて、中身を読む。`to` があれば、変数の代わりにその式（余りごとの 2m+1 など）を使う
    fn bind(&mut self, ex: bool, var: &str, kind: Kind, range: Option<&SetE>, to: Option<((i64, i64), &Expr)>, body: &Formula) -> R<F> {
        let slot = self.fresh()?;
        let hidden = self.params.remove(var);
        self.scope.push((var.to_string(), slot, kind));
        let grids = self.grids.len();
        if to.is_none() {
            let found = range.and_then(|s| self.grid_in(s, 0));
            self.grids.extend(found.map(|l| (slot, l)));
        }
        let me = Expr::Var(var.into());
        let read = |b: &mut Self| -> R<F> {
            let point = to.map_or(&me, |t| t.1);
            let guard = match range {
                None => F::True,
                Some(s) => b.member(point, s, 0)?,
            };
            let body = match to {
                None => b.formula(body)?,
                Some((_, t)) => b.formula(&crate::logic::substitute(body, &|v| (v == var).then(|| t.clone())))?,
            };
            Ok(if ex { F::all(vec![guard, body]) } else { F::any(vec![guard.not(), body]) })
        };
        let mut out = read(self);
        self.scope.pop();
        // 格子を動く変数は、中身では「格子の数」と知っている。範囲の条件そのものは、ここでは決められない（有理数全体より少ない）
        if self.grids.len() > grids {
            self.grids.truncate(grids);
            out = out.map(|f| if ex { F::all(vec![F::Unknown, f]) } else { F::any(vec![F::Unknown, f]) });
        }
        if let Some(v) = hidden {
            self.params.insert(var.to_string(), v);
        }
        let (mine, rest) = std::mem::take(&mut self.live).into_iter().partition(|a| a.owner == Some(slot));
        self.live = rest;
        Ok(match out? {
            f @ (F::True | F::False) => f,
            body => F::Q { ex, var: slot, kind, aux: mine, step: to.map_or((1, 0), |t| t.0), body: Box::new(body) },
        })
    }

    /// 範囲が詰まった格子（とほかの条件）なら、その格子
    fn grid_in(&self, s: &SetE, depth: usize) -> Option<Lattice> {
        let s = self.open(s, 0).ok()?;
        if let Some((l, _)) = self.grid(&s) {
            return Some(l);
        }
        match &s {
            SetE::Inter(a, b) if depth < 8 => self.grid_in(a, depth + 1).or_else(|| self.grid_in(b, depth + 1)),
            SetE::Diff(a, _) if depth < 8 => self.grid_in(a, depth + 1),
            _ => None,
        }
    }

    /// 範囲の数の種類
    fn kind_of(&self, s: &SetE) -> R<Kind> {
        let s = self.open(s, 0)?;
        if self.grid(&s).is_some() {
            return Ok(Kind::Rat);
        }
        if Self::primes(&s) {
            return Ok(Kind::Int);
        }
        Ok(match &s {
            SetE::Numbers('ℤ' | 'ℕ') => Kind::Int,
            SetE::Numbers('ℚ') => Kind::Rat,
            SetE::Numbers('ℂ') => return Err(No::Leave),
            SetE::Inter(a, b) => match (self.kind_of(a)?, self.kind_of(b)?) {
                (Kind::Int, _) | (_, Kind::Int) => Kind::Int,
                (Kind::Rat, _) | (_, Kind::Rat) => Kind::Rat,
                _ => Kind::Real,
            },
            SetE::Diff(a, _) => self.kind_of(a)?,
            // {x ∈ ℤ ∣ …}
            SetE::Builder { point: Expr::Var(v), cond } => crate::logic::conjuncts(cond).into_iter().try_fold(Kind::Real, |k, c| match c {
                Formula::In(Expr::Var(w), t) if w == v && k == Kind::Real => self.kind_of(t),
                _ => Ok(k),
            })?,
            _ => Kind::Real,
        })
    }

    /// 範囲の数の種類（読めなければ None）
    pub fn range_kind(&self, s: &SetE) -> Option<Kind> {
        self.kind_of(s).ok()
    }

    /// 両端が数の、整数の範囲
    fn integer_ends(&mut self, s: &SetE) -> R<Option<(Int, Int)>> {
        if self.kind_of(s)? != Kind::Int {
            return Ok(None);
        }
        let (mut lo, mut hi): (Option<Int>, Option<Int>) = (None, None);
        let mut stack = vec![s.clone()];
        while let Some(s) = stack.pop() {
            match self.open(&s, 0)? {
                SetE::Inter(a, b) => stack.extend([*a, *b]),
                SetE::Diff(a, _) => stack.push(*a),
                SetE::Numbers('ℕ') => lo = Some(lo.map_or(Int::ONE, |l| l.max(Int::ONE))),
                SetE::Interval { lo: a, hi: b, .. } => {
                    if let Some(v) = self.number(&a) {
                        let v = Rat::from(v.ceil());
                        let v = num::as_int(&v).unwrap_or(Int::ZERO);
                        lo = Some(lo.map_or(v.clone(), |l| l.max(v)));
                    }
                    if let Some(v) = self.number(&b) {
                        let v = num::as_int(&Rat::from(v.floor())).unwrap_or(Int::ZERO);
                        hi = Some(hi.map_or(v.clone(), |h| h.min(v)));
                    }
                }
                _ => {}
            }
        }
        Ok(lo.zip(hi))
    }

    /// 文字の無い式の値（有理数に決まるとき）
    pub fn rational(&mut self, e: &Expr) -> Option<Rat> {
        self.number(e)
    }

    /// 数の式の値（有理数に決まるとき）
    fn number(&mut self, e: &Expr) -> Option<Rat> {
        if e.infinity_sign().is_some() {
            return None;
        }
        let e = self.expand(e).ok()?;
        let (dom, live) = (self.dom.len(), self.live.len());
        let v = self.term(&e).ok();
        self.dom.truncate(dom);
        self.live.truncate(live);
        // 消した変数の番号は、ほかの値がまた使う
        for s in self.soft.values_mut() {
            s.2 = s.2.filter(|t| self.live.iter().any(|a| a.var == *t));
        }
        match &v?[..] {
            [(Cond::True, x)] => x.constant(),
            _ => None,
        }
    }

    /// 変数の余り（mod・割り切る・(−1)ⁿ）を決める数
    fn modulus(&mut self, var: &str, body: &Formula) -> i64 {
        let found = std::cell::RefCell::new(Vec::new());
        body.rewrite_exprs(&|e| {
            match e {
                Expr::Call(Func::Mod, v) if v.len() == 2 && v[0].uses_var(var) => found.borrow_mut().push(v[1].clone()),
                Expr::Bin(BinOp::Pow, a, b) if a.is_minus_one() && b.uses_var(var) => found.borrow_mut().push(Expr::Num(2.0)),
                _ => {}
            }
            None
        });
        let mut m = 1i64;
        for e in found.into_inner() {
            let Some(k) = self.number(&e).and_then(|v| num::as_int(&v)).and_then(|v| i64::try_from(v).ok()) else { continue };
            if (2..=60).contains(&k) {
                let l = num::lcm(&Int::from(m), &Int::from(k));
                m = i64::try_from(l).ok().filter(|l| *l <= 60).unwrap_or(m);
            }
        }
        m
    }

    // ---- 数の式 ----

    /// 量化の変数が、Σ・Π の端か、数列の番号に入っているか
    fn counted(&self, e: &Expr) -> bool {
        let found = std::cell::Cell::new(false);
        let moves = |e: &Expr| self.scope.iter().any(|s| e.uses_var(&s.0));
        super::induction::opened(e).rewrite(&|x| {
            let hit = match x {
                Expr::Binder { op, args, .. } => matches!(op.as_str(), "sum" | "prod") && args.iter().any(moves),
                Expr::Index { name, index } => moves(index) && crate::expand::seq_def(name).is_some(),
                _ => false,
            };
            found.set(found.get() || hit);
            None
        });
        found.get()
    }

    fn expand(&mut self, e: &Expr) -> R<Expr> {
        // 番号の式で決まる数列 a_n = 1/n の、文字の番号の項
        let mut open = e.clone();
        // 数列が数列を使う b_n = c_n − 1 は、くり返し開く
        for _ in 0..8 {
            let found = std::cell::Cell::new(false);
            let next = open.rewrite(&|x| match x {
                Expr::Index { name, index } => {
                    let term = crate::expand::explicit_term(name, index);
                    found.set(found.get() || term.is_some());
                    term
                }
                _ => None,
            });
            if !found.get() {
                break;
            }
            open = next;
        }
        // 原始関数の分かる定積分は、正確に開く（文書 33 の TI15）
        let ints: Vec<String> = self.whole_names();
        let whole = |v: &str| ints.iter().any(|n| n == v);
        let open = super::integral::closed(&super::induction::opened(&open), &whole).unwrap_or(open);
        // 残った積分は数値でしか求まらず、正確な値ではない。1 つに数秒かかり、入れてみる数ごとに求めると終わらないので、求めない
        if integral_left(&open) {
            return Err(No::Unknown);
        }
        let open = self.with_terms(open)?;
        match crate::expand::expand_exactly(&open, &self.params) {
            // 番号の文字が残る和・漸化式の項は、読めるが、値は決められない
            (Err(_), _) if self.counted(&open) => Err(No::Unknown),
            (Err(_), _) => Err(No::Leave),
            // 積分・極限・無限和を数値で求めた値は、正確な値ではない
            (Ok(_), true) => Err(No::Unknown),
            // 整数 k の sin kπ = 0・cos kπ = (−1)^k
            (Ok(e), false) => {
                self.note_folded(&open, &e);
                let calc = crate::exact_zero::Calc::new(&whole);
                Ok(e.rewrite(&|x| match x {
                    Expr::Call(f @ (Func::Sin | Func::Cos), a) if a.len() == 1 && !ints.is_empty() => calc.turn(*f, &a[0]),
                    _ => None,
                }))
            }
        }
    }

    /// 展開で 1 つの数にたたまれた Σ・Π・割り算・関数の、桁の長い小数を覚える。f64 で足した $\sum_{j=0}^{9}\frac{9!}{j!}$ は 986410.000000004 になり、
    /// 15 桁の小数を書いたのと見分けられない（正しい主張に反例を出していた）
    fn note_folded(&mut self, written: &Expr, out: &Expr) {
        let numbers = |e: &Expr| {
            let all = std::cell::RefCell::new(Vec::new());
            e.rewrite(&|x| {
                if let Expr::Num(v) = x {
                    all.borrow_mut().push(v.abs());
                }
                None
            });
            all.into_inner()
        };
        let folds = std::cell::Cell::new(false);
        written.rewrite(&|x| {
            folds.set(folds.get() || matches!(x, Expr::Binder { .. } | Expr::Call(..) | Expr::Bin(BinOp::Div | BinOp::Pow, ..)));
            None
        });
        if !folds.get() {
            return;
        }
        let own = numbers(written);
        let long = |v: f64| v.is_finite() && v.fract() != 0.0 && format!("{v}").trim_start_matches(['0', '.']).bytes().filter(u8::is_ascii_digit).count() > 11;
        self.folded.extend(numbers(out).into_iter().filter(|v| long(*v) && !own.contains(v)).map(f64::to_bits));
    }

    /// 整数を動く変数の名前（同じ名前が内側でほかの数を動くものは除く）
    fn whole_names(&self) -> Vec<String> {
        let last = |v: &str| self.scope.iter().rev().find(|s| s.0 == v).is_some_and(|s| s.2 == Kind::Int);
        self.scope.iter().filter(|s| last(&s.0)).map(|s| s.0.clone()).collect()
    }

    fn one(v: Fr) -> Cases {
        vec![(Cond::True, v)]
    }

    /// 場合を組み合わせる
    fn pairs(a: Cases, b: Cases, f: &mut dyn FnMut(&Fr, &Fr) -> R<Fr>) -> R<Cases> {
        let mut out = Vec::new();
        for (g, x) in &a {
            for (h, y) in &b {
                let g = and(vec![g.clone(), h.clone()]);
                if g != Cond::False {
                    out.push((g, f(x, y)?));
                }
            }
        }
        if out.len() > MAX_CASES { Err(No::Big) } else { Ok(out) }
    }

    fn need(&mut self, guard: &Cond, c: Cond) {
        let c = or(vec![guard.not(), c]);
        if c != Cond::True {
            self.dom.push(c);
        }
    }

    fn divide(&mut self, a: Cases, b: Cases) -> R<Cases> {
        for (g, y) in &b {
            let c = atom(y.num.clone(), Sign::Ne);
            self.need(g, c);
        }
        Self::pairs(a, b, &mut |x, y| match y.inv()? {
            Some(i) => x.mul(&i),
            // 分母がいつも 0: 意味を持つ所が無いので、値は何でもよい
            None => Ok(Fr::int(0)),
        })
    }

    fn term(&mut self, e: &Expr) -> R<Cases> {
        Ok(match e {
            Expr::Num(v) => {
                if !v.is_finite() {
                    return Err(No::Unknown);
                }
                if let Some(r) = super::literal::exact(*v).filter(|_| !self.folded.contains(&v.abs().to_bits())) {
                    return Ok(Self::one(Fr::rat(r)));
                }
                // 桁の長い小数・大きい整数は、丸めた値かもしれない。その近くの数とだけ
                let gap = 1e-12 * (1.0 + v.abs());
                self.near(v - gap, v + gap)?
            }
            Expr::Const(Constant::I) => return Err(No::Leave),
            // 同じ定数 π・e は、いつも同じ値（出てくるたびに別の値にすると、π = π も決まらない）
            Expr::Const(c) => {
                let key = vec![Fr::int(if matches!(c, Constant::Pi) { 1 } else { 2 })];
                if !matches!(c, Constant::Pi | Constant::E) {
                    return self.numeric(e);
                }
                if let Some(a) = self.live.iter().find(|a| a.fun == Fun::Number && a.args == key) {
                    return Ok(Self::one(Fr::var(a.var)));
                }
                let v = self.numeric(e)?;
                if let Some(a) = self.live.last_mut() {
                    a.args = key;
                }
                v
            }
            Expr::Var(v) => {
                if let Some(s) = self.scope.iter().rev().find(|s| s.0 == *v) {
                    return Ok(Self::one(Fr::var(s.1)));
                }
                if v.starts_with(terms::SOFT) {
                    return self.soft_term(v);
                }
                let Some(c) = self.params.get(v).copied() else { return Err(No::Leave) };
                if c.im != 0.0 || !c.re.is_finite() {
                    return Err(No::Leave);
                }
                if !self.used.contains(v) {
                    self.used.push(v.clone());
                }
                // 式で書いた値 a = √2 は、その式で
                if let Some(e) = super::closed::slider(v, &self.params) {
                    return self.term(&e);
                }
                // 短い小数でなければ（a = π など）、その数の近くとだけ
                match super::literal::exact(c.re) {
                    None => self.numeric(e)?,
                    Some(r) => Self::one(Fr::rat(r)),
                }
            }
            Expr::Neg(a) => self.term(a)?.into_iter().map(|(g, x)| (g, x.neg())).collect(),
            Expr::Bin(op, a, b) => match op {
                BinOp::Add => Self::pairs(self.term(a)?, self.term(b)?, &mut |x, y| x.add(y))?,
                BinOp::Sub => Self::pairs(self.term(a)?, self.term(b)?, &mut |x, y| x.sub(y))?,
                BinOp::Mul => Self::pairs(self.term(a)?, self.term(b)?, &mut |x, y| x.mul(y))?,
                BinOp::Div => {
                    let (a, b) = (self.term(a)?, self.term(b)?);
                    self.divide(a, b)?
                }
                BinOp::Pow if matches!(**a, Expr::Const(Constant::E)) => self.call(Func::Exp, std::slice::from_ref(b), e)?,
                BinOp::Pow => self.power(a, b, e)?,
            },
            Expr::Call(f, args) => self.call(*f, args, e)?,
            Expr::Tuple(_) | Expr::List(..) | Expr::Matrix { .. } | Expr::Text(_) => return Err(No::Leave),
            Expr::Binder { op, var, args, body } if op == crate::relation::implicit::OP && var == crate::relation::implicit::SURE => self.only(var, args, body)?,
            _ => return Err(No::Unknown),
        })
    }

    fn power(&mut self, a: &Expr, b: &Expr, whole_e: &Expr) -> R<Cases> {
        let exponent = self.term(b)?;
        if let [(Cond::True, k)] = &exponent[..] {
            if let Some(k) = k.constant() {
                let Some(i) = num::as_int(&k).and_then(|i| i64::try_from(i).ok()) else {
                    // 分数乗 p/q は q 乗根の p 乗
                    let q = u32::try_from(k.denominator().clone()).ok().filter(|q| *q <= 12).ok_or(No::Unknown)?;
                    let p = i64::try_from(k.numerator().clone()).ok().filter(|p| p.abs() <= 24).ok_or(No::Unknown)?;
                    let base = self.term(a)?;
                    // 負の数の奇数乗根は、書き方によっては実数
                    self.partial |= q % 2 == 1;
                    for (g, x) in &base {
                        let c = sign_of(&x.neg(), if p < 0 { Sign::Lt } else { Sign::Le })?;
                        self.need(g, c);
                    }
                    let r = self.root(base, q, a)?;
                    return self.integer_power(r, p);
                };
                let base = self.term(a)?;
                return self.integer_power(base, i);
            }
        }
        let base = self.term(a)?;
        // (−1)ⁿ: n の偶奇が決まれば数
        if base.iter().all(|(_, x)| x.constant().is_some_and(|c| c == -Rat::ONE)) {
            // 整数でない指数の値は複素数で、大小も言えない
            for (g, y) in &exponent {
                let whole = self.integral_where(y)?.ok_or(No::Unknown)?;
                self.partial |= whole != Cond::True;
                self.need(g, whole);
            }
            let two = Self::one(Fr::int(2));
            let out = self.remainder(&exponent, &two)?;
            return Ok(out
                .into_iter()
                .map(|(g, r)| match r.constant() {
                    Some(c) => Ok((g, if c == Rat::ZERO { Fr::int(1) } else { Fr::int(-1) })),
                    None => {
                        let t = self.aux(Fun::Pow, vec![Fr::int(-1), r])?;
                        Ok((g, t))
                    }
                })
                .collect::<R<_>>()?);
        }
        let _ = whole_e;
        let whole = exponent.iter().all(|(_, x)| self.integral(x));
        let mut out = Vec::new();
        for (g, x) in &base {
            for (h, y) in &exponent {
                let g = and(vec![g.clone(), h.clone()]);
                if g == Cond::False {
                    continue;
                }
                let zero = Fr::int(0);
                let ok = or(vec![
                    cmp(&zero, x, Sign::Lt)?,
                    and(vec![cmp(x, &zero, Sign::Eq)?, cmp(&zero, y, Sign::Lt)?]),
                    if whole { cmp(x, &zero, Sign::Ne)? } else { Cond::False },
                ]);
                // 負の数の整数乗には、指数が実数の変数でも値がある
                self.partial |= !whole && or(vec![g.not(), cmp(&zero, x, Sign::Lt)?]) != Cond::True;
                self.need(&g, ok);
                out.push((g, self.aux(Fun::Pow, vec![x.clone(), y.clone()])?));
            }
        }
        Ok(out)
    }

    /// 整数の値だけを取る式か
    fn integral(&self, x: &Fr) -> bool {
        x.den.is_empty()
            && x.num.t.values().all(|c| num::as_int(c).is_some())
            && (0..N).all(|i| !x.uses(i) || (self.kind(i) == Kind::Int && self.scope.iter().any(|s| s.1 == i)))
    }

    /// 式の値が整数になる条件（整数の値だけを取るなら [`Cond::True`]）。分からなければ None
    fn integral_where(&self, x: &Fr) -> R<Option<Cond>> {
        if !x.den.is_empty() {
            return Ok(None);
        }
        let mut kinds: super::eval::Kinds = self.scope.iter().map(|s| (s.1, s.2)).collect();
        let mut when = Vec::new();
        for a in self.live.iter().filter(|a| x.uses(a.var)) {
            let whole = |k: usize| a.args.get(k).is_some_and(|u| self.integral(u));
            match a.fun {
                Fun::Floor => {}
                Fun::Mod if whole(0) && whole(1) => {}
                // 整数の、0 以上の整数乗
                Fun::Pow if whole(0) && whole(1) => when.push(cmp(&Fr::int(0), &a.args[1], Sign::Le)?),
                _ => return Ok(None),
            }
            kinds.push((a.var, Kind::Int));
        }
        Ok(super::eval::whole(&x.num, &kinds).then(|| and(when)))
    }

    fn integer_power(&mut self, base: Cases, k: i64) -> R<Cases> {
        let n = k.unsigned_abs();
        let mut out = Vec::new();
        for (g, x) in base {
            let limit = if x.constant().is_some() { 2000 } else { 24 };
            if n > limit {
                return Err(No::Unknown);
            }
            // 項の多い式のべきは、掛ける項の組の数を仕事に数える（sin を重ねた列 F_{n+1}=sin F_n+F_n^2 は、段ごとに項が何倍にもなる）
            let terms = x.num.t.len();
            if terms > 64 && n > 1 && !super::algebra::afford(terms.saturating_pow(n as u32).min(20_000).saturating_mul(terms) * n as usize / 64) {
                return Err(No::Big);
            }
            let y = match x.constant() {
                Some(c) => Fr::rat(power(&c, n as usize)),
                None => x.pow(n as u32)?,
            };
            out.push((g, y));
        }
        if k < 0 { self.divide(Self::one(Fr::int(1)), out) } else { Ok(out) }
    }

    /// n 乗根（n が奇数なら負の数も）
    /// 条件で決めた写像の値（文書 36 の RG5）: ただ 1 つの根。中身が、根の文字の多項式のときだけ
    fn only(&mut self, var: &str, ends: &[Expr], body: &Expr) -> R<Cases> {
        let v = self.fresh()?;
        let before = self.live.len();
        self.scope.push((var.to_string(), v, Kind::Real));
        let made = self.term(body);
        self.scope.pop();
        let made = made?;
        // 中身の関数の値（√ など）が根の文字を使っていれば、だめ
        if self.live[before..].iter().any(|a| a.args.iter().any(|x| x.uses(v))) {
            self.live.truncate(before);
            return Err(No::Unknown);
        }
        let [(Cond::True, f)] = &made[..] else { return Err(No::Unknown) };
        if !f.den.is_empty() {
            return Err(No::Unknown);
        }
        let mut args = vec![MPoly::zero(N); f.num.deg_in(v) as usize + 1];
        for (e, c) in &f.num.t {
            let mut rest = e.clone();
            let k = std::mem::take(&mut rest[v]) as usize;
            args[k].t.insert(rest, c.clone());
        }
        let mut args: Vec<Fr> = args.into_iter().map(Fr::of).collect();
        let mut used = 0;
        for (k, e) in ends.iter().enumerate().take(2) {
            let Expr::Num(x) = e else { return Err(No::Unknown) };
            if x.is_finite() {
                used |= 1 << k;
                args.push(Fr::rat(super::literal::exact(*x).ok_or(No::Unknown)?));
            } else {
                args.push(Fr::int(0));
            }
        }
        // 中身を読むときに足した関数の値があると、番号がずれる
        Ok(Self::one(self.aux(Fun::Only(used), args)?))
    }

    fn root(&mut self, base: Cases, n: u32, _e: &Expr) -> R<Cases> {
        let mut out = Vec::new();
        for (g, u) in base {
            // √(cos²t + sin²t) = √1
            let u = if self.identities { self.normal(u)? } else { u };
            if n % 2 == 0 {
                let c = sign_of(&u.neg(), Sign::Le)?;
                self.need(&g, c);
            }
            if let Some(c) = u.constant() {
                let part = |v: Int| if num::sign(&Rat::from(v.clone())) < 0 { (n % 2 == 1).then(|| num::exact_root(&-v, n as usize).map(|r| -r)).flatten() } else { num::exact_root(&v, n as usize) };
                if let (Some(p), Some(q)) = (part(c.numerator().clone()), part(Int::from(c.denominator().clone()))) {
                    out.push((g, Fr::rat(Rat::from(p) / Rat::from(q))));
                    continue;
                }
                if n % 2 == 0 && num::sign(&c) < 0 {
                    out.push((g, Fr::int(0)));
                    continue;
                }
            }
            out.push((g, self.aux(Fun::Root(n), vec![u])?));
        }
        Ok(out)
    }

    /// 余り（0 以上 m 未満）
    fn remainder(&mut self, a: &Cases, m: &Cases) -> R<Cases> {
        let mut out = Vec::new();
        for (g, x) in a {
            for (h, y) in m {
                let g = and(vec![g.clone(), h.clone()]);
                if g == Cond::False {
                    continue;
                }
                let d = y.constant().and_then(|v| num::as_int(&v)).filter(|v| *v > Int::ZERO);
                let value = match (d, x.constant()) {
                    (Some(d), Some(c)) => {
                        let d = Rat::from(d);
                        Fr::rat(c.clone() - Rat::from((c / &d).floor()) * d)
                    }
                    (Some(d), None) if self.integral(x) => {
                        // 係数を余りに直して、定数になれば決まる
                        let mut p = MPoly::zero(N);
                        for (e, c) in &x.num.t {
                            let c = num::modulo(&num::as_int(c).unwrap_or(Int::ZERO), &d);
                            if c != Int::ZERO {
                                p.t.insert(e.clone(), Rat::from(c));
                            }
                        }
                        match p.as_constant() {
                            Some(c) => Fr::rat(c),
                            None => self.aux(Fun::Mod, vec![Fr::of(p), y.clone()])?,
                        }
                    }
                    _ => {
                        let c = cmp(y, &Fr::int(0), Sign::Ne)?;
                        self.need(&g, c);
                        self.aux(Fun::Mod, vec![x.clone(), y.clone()])?
                    }
                };
                out.push((g, value));
            }
        }
        Ok(out)
    }

    /// 場合分け（[`Func::Piece`] の並び: 条件の数・狭義の印・条件（≥ 0）…・値、のくり返し）。初めに合う場合の値
    fn pieces(&mut self, args: &[Expr]) -> R<Cases> {
        let count = |e: Option<&Expr>| if let Some(Expr::Num(v)) = e { Ok(*v as u64) } else { Err(No::Unknown) };
        // 場合の中だけで要る「意味を持つ所」
        let inside = |me: &mut Self, guard: &Cond, e: &Expr| -> R<Cases> {
            let before = me.dom.len();
            let v = me.term(e)?;
            for d in me.dom.split_off(before) {
                me.need(guard, d);
            }
            Ok(v)
        };
        let (mut out, mut rest, mut k) = (Vec::new(), Cond::True, 0);
        while k < args.len() {
            let (n, strict) = (count(args.get(k))? as usize, count(args.get(k + 1))?);
            let value = args.get(k + 2 + n).ok_or(No::Unknown)?;
            let mut here = vec![rest.clone()];
            for (j, m) in args[k + 2..k + 2 + n].iter().enumerate() {
                let s = if strict >> j & 1 == 1 { Sign::Lt } else { Sign::Le };
                let parts = inside(self, &rest, m)?.into_iter().map(|(g, x)| Ok(and(vec![g, sign_of(&x.neg(), s)?]))).collect::<R<Vec<_>>>()?;
                here.push(or(parts));
            }
            let here = and(here);
            if here != Cond::False {
                for (g, v) in inside(self, &here, value)? {
                    let g = and(vec![here.clone(), g]);
                    if g != Cond::False {
                        out.push((g, v));
                    }
                }
            }
            if out.len() > MAX_CASES {
                return Err(No::Big);
            }
            rest = and(vec![rest, here.not()]);
            k += n + 3;
        }
        // どの場合にも合わない所には、値が無い
        self.need(&Cond::True, rest.not());
        if out.is_empty() { Err(No::Unknown) } else { Ok(out) }
    }

    fn call(&mut self, f: Func, args: &[Expr], e: &Expr) -> R<Cases> {
        if f == Func::Piece {
            return self.pieces(args);
        }
        self.special |= identities::opens(f) || f == Func::Sqrt && args.first().is_some_and(|a| squares(a).is_some());
        if let (true, [arg]) = (self.identities, args) {
            if let Some(v) = self.opened(f, arg)? {
                return Ok(v);
            }
        }
        let mut v = Vec::new();
        for a in args {
            v.push(self.term(a)?);
        }
        // 数だけの引数の n!・二項係数・gcd・φ(n) などは、整数と分数のまま計算する（丸めた小数で比べない）
        let numbers: Option<Vec<Rat>> = v.iter().map(|c| if let [(Cond::True, x)] = &c[..] { x.constant() } else { None }).collect();
        if let Some(r) = numbers.filter(|n| !n.is_empty()).and_then(|n| crate::views::table::exact_call(f, n)) {
            return Ok(Self::one(Fr::rat(r)));
        }
        let first = |v: &mut Vec<Cases>| if v.is_empty() { Err(No::Unknown) } else { Ok(v.remove(0)) };
        let zero = Fr::int(0);
        // 奇関数・偶関数は、引数の頭の項が正の形にそろえる（cos(−x) と cos x を同じ値に）
        let folded = |fun: Fun, me: &mut Self, x: Fr| -> R<Fr> {
            let odd = matches!(fun, Fun::Sin | Fun::Atan | Fun::Tanh | Fun::Sinh);
            let even = matches!(fun, Fun::Cos | Fun::Cosh);
            if (odd || even) && x.num.t.iter().next_back().is_some_and(|(_, c)| num::sign(c) < 0) {
                let v = me.aux(fun, vec![x.neg()])?;
                return Ok(if odd { v.neg() } else { v });
            }
            me.aux(fun, vec![x])
        };
        let simple = |fun: Fun, me: &mut Self, v: Cases, at_zero: i64| -> R<Cases> {
            v.into_iter()
                .map(|(g, x)| match x.constant() {
                    Some(c) if c == Rat::ZERO => Ok((g, Fr::int(at_zero))),
                    Some(_) => {
                        let mut n = me.numeric(e)?;
                        Ok((g, n.remove(0).1))
                    }
                    None => Ok((g, folded(fun, me, x)?)),
                })
                .collect()
        };
        Ok(match f {
            Func::Abs => {
                let mut out = Vec::new();
                for (g, x) in first(&mut v)? {
                    let below = cmp(&x, &zero, Sign::Lt)?;
                    out.push((and(vec![g.clone(), below.not()]), x.clone()));
                    out.push((and(vec![g, below]), x.neg()));
                }
                out.retain(|(g, _)| *g != Cond::False);
                if out.len() > MAX_CASES {
                    return Err(No::Big);
                }
                out
            }
            Func::Sign => {
                let mut out = Vec::new();
                for (g, x) in first(&mut v)? {
                    for (s, k) in [(cmp(&x, &zero, Sign::Lt)?, -1), (cmp(&x, &zero, Sign::Eq)?, 0), (cmp(&zero, &x, Sign::Lt)?, 1)] {
                        out.push((and(vec![g.clone(), s]), Fr::int(k)));
                    }
                }
                out.retain(|(g, _)| *g != Cond::False);
                out
            }
            Func::Min | Func::Max if !v.is_empty() => {
                let mut acc = first(&mut v)?;
                for w in v {
                    let mut out = Vec::new();
                    for (g, x) in &acc {
                        for (h, y) in &w {
                            let g = and(vec![g.clone(), h.clone()]);
                            let less = cmp(x, y, Sign::Lt)?;
                            let (small, big) = if f == Func::Min { (x, y) } else { (y, x) };
                            out.push((and(vec![g.clone(), less.clone()]), small.clone()));
                            out.push((and(vec![g, less.not()]), big.clone()));
                        }
                    }
                    out.retain(|(g, _)| *g != Cond::False);
                    if out.len() > MAX_CASES {
                        return Err(No::Big);
                    }
                    acc = out;
                }
                acc
            }
            Func::Sqrt => {
                if let Some(parts) = args.first().filter(|_| self.norms).and_then(squares) {
                    let mut to = Vec::new();
                    for p in parts {
                        match &self.term(p)?[..] {
                            [(Cond::True, x)] if x.den.is_empty() => to.push(x.clone()),
                            _ => break,
                        }
                    }
                    if to.len() > 1 && to.len() == squares(&args[0]).map_or(0, |v| v.len()) && to.iter().any(|x| x.constant().is_none()) {
                        self.found = true;
                        return Ok(Self::one(self.aux(Fun::Norm, to)?));
                    }
                }
                let u = first(&mut v)?;
                self.root(u, 2, e)?
            }
            Func::Surd if v.len() == 2 => {
                let n = match &v[1][..] {
                    [(Cond::True, n)] => n.constant().and_then(|n| num::as_int(&n)).and_then(|n| u32::try_from(n).ok()).filter(|n| (1..=12).contains(n)),
                    _ => None,
                }
                .ok_or(No::Unknown)?;
                let u = first(&mut v)?;
                self.root(u, n, e)?
            }
            Func::Mod if v.len() == 2 => self.remainder(&v[0], &v[1])?,
            Func::Floor | Func::Ceil => {
                let up = f == Func::Ceil;
                let mut out = Vec::new();
                for (g, x) in first(&mut v)? {
                    let x = if up { x.neg() } else { x };
                    let y = match x.constant() {
                        Some(c) => Fr::rat(Rat::from(c.floor())),
                        None if self.integral(&x) => x,
                        None => self.aux(Fun::Floor, vec![x])?,
                    };
                    out.push((g, if up { y.neg() } else { y }));
                }
                out
            }
            Func::NCr if v.len() == 2 => {
                let get = |c: &Cases| match &c[..] {
                    [(Cond::True, x)] => x.constant().and_then(|x| num::as_int(&x)),
                    _ => None,
                };
                // 下の数が決まっていれば、上が文字でも多項式 x(x−1)…(x−k+1)/k!
                if let (None, Some(k)) = (get(&v[0]), get(&v[1]).filter(|k| *k >= Int::ZERO && *k <= Int::from(8))) {
                    let mut out = Self::one(Fr::int(1));
                    for j in 0..i64::try_from(k).map_err(|_| No::Big)? {
                        let step = v[0].iter().map(|(g, x)| Ok((g.clone(), x.sub(&Fr::int(j))?.mul(&Fr::rat(Rat::from_parts_signed(1.into(), (j + 1).into())))?))).collect::<R<Cases>>()?;
                        out = Self::pairs(out, step, &mut |a, b| a.mul(b))?;
                    }
                    return Ok(out);
                }
                let (n, k) = (get(&v[0]).ok_or(No::Unknown)?, get(&v[1]).ok_or(No::Unknown)?);
                if n < Int::ZERO || n > Int::from(2000) {
                    return Err(No::Unknown);
                }
                Self::one(Fr::rat(Rat::from(num::binomial(&n, &k, &Budget::new(1_000_000))?)))
            }
            Func::Exp => {
                let u = first(&mut v)?;
                simple(Fun::Exp, self, u, 1)?
            }
            Func::Sin => {
                let u = first(&mut v)?;
                simple(Fun::Sin, self, u, 0)?
            }
            Func::Cos => {
                let u = first(&mut v)?;
                simple(Fun::Cos, self, u, 1)?
            }
            Func::Atan => {
                let u = first(&mut v)?;
                simple(Fun::Atan, self, u, 0)?
            }
            Func::Tanh => {
                let u = first(&mut v)?;
                simple(Fun::Tanh, self, u, 0)?
            }
            Func::Sinh => {
                let u = first(&mut v)?;
                simple(Fun::Sinh, self, u, 0)?
            }
            Func::Cosh => {
                let u = first(&mut v)?;
                simple(Fun::Cosh, self, u, 1)?
            }
            Func::Tan => {
                let (s, c) = (self.call(Func::Sin, args, &Expr::Call(Func::Sin, args.to_vec()))?, self.call(Func::Cos, args, &Expr::Call(Func::Cos, args.to_vec()))?);
                self.divide(s, c)?
            }
            Func::Ln => {
                let u = first(&mut v)?;
                let mut out = Vec::new();
                for (g, x) in u {
                    let c = cmp(&zero, &x, Sign::Lt)?;
                    self.need(&g, c);
                    let y = match x.constant() {
                        Some(c) if c == Rat::ONE => Fr::int(0),
                        Some(c) if num::sign(&c) <= 0 => Fr::int(0),
                        Some(_) => self.numeric(e)?.remove(0).1,
                        None => self.aux(Fun::Ln, vec![x])?,
                    };
                    out.push((g, y));
                }
                out
            }
            // ほかの関数は、数を入れたときだけ
            _ => self.numeric(e)?,
        })
    }

    /// 変数の無い式の値を、区間演算で囲む
    fn numeric(&mut self, e: &Expr) -> R<Cases> {
        let mut vs = Vec::new();
        e.collect_vars(&mut vs);
        if vs.iter().any(|v| self.scope.iter().any(|s| s.0 == *v)) {
            return Err(No::Unknown);
        }
        let (lo, hi) = crate::views::neighborhood::enclose(e, &self.params).ok_or(No::Unknown)?;
        self.near(lo.next_down(), hi.next_up())
    }

    /// `lo` と `hi` の間の、決まった数
    fn near(&mut self, lo: f64, hi: f64) -> R<Cases> {
        let (Some(l), Some(h)) = (num::rat_of_literal(lo), num::rat_of_literal(hi)) else { return Err(No::Unknown) };
        // 同じ囲みの数は 1 つに（囲みが同じでも別の数かもしれないので、式が同じときだけ使う引数を鍵にする）
        let key = Fr::rat(l.clone());
        let t = self.fresh()?;
        let v = Fr::var(t);
        let facts = and(vec![cmp(&key, &v, Sign::Lt)?, cmp(&v, &Fr::rat(h), Sign::Lt)?]);
        self.live.push(Aux { var: t, fun: Fun::Number, args: Vec::new(), light: facts.clone(), facts, paired: false, owner: None });
        Ok(Self::one(v))
    }

    /// 関数の値を表す変数（同じ引数なら同じ変数）
    fn aux(&mut self, fun: Fun, args: Vec<Fr>) -> R<Fr> {
        self.special |= matches!(fun, Fun::Root(_));
        if let Some(a) = self.live.iter().find(|a| a.fun == fun && a.args == args) {
            return Ok(Fr::var(a.var));
        }
        let var = self.fresh()?;
        let scope: Vec<usize> = self.scope.iter().map(|s| s.1).collect();
        let place = |v: usize| scope.iter().position(|s| *s == v);
        let owner = (0..N)
            .filter(|i| args.iter().any(|a| a.uses(*i)))
            .filter_map(|i| place(i).or_else(|| self.live.iter().find(|a| a.var == i).and_then(|a| a.owner).and_then(place)))
            .max()
            .map(|k| self.scope[k].1);
        let whole = args.get(1).is_some_and(|e| self.integral(e));
        let depth = |o: Option<usize>| o.and_then(place).map_or(0, |k| k + 1);
        // 引数の分母が 0 の点では、値について何も言わない
        let guarded = |args: &[&[Fr]], c: Cond| or(args.iter().flat_map(|a| a.iter()).flat_map(|a| &a.den).map(|d| atom(d.clone(), Sign::Eq)).chain([c]).collect());
        let own = guarded(&[&args], and(facts(fun, &Fr::var(var), &args, whole)?));
        // ほかの値との間の不等式は、いちばん内側で決まる値に持たせる（外側の値を消すときに、内側の値が残っていないように）
        let mut pairs: Vec<(Vec<usize>, Cond)> = Vec::new();
        for (k, o) in self.live.iter().enumerate().filter(|(_, a)| a.fun == fun) {
            let c = related(fun, (&Fr::var(var), &args), (&Fr::var(o.var), &o.args))?;
            pairs.push((vec![k], guarded(&[&args, &o.args], c)));
            if fun == Fun::Norm {
                for (j, p) in self.live.iter().enumerate().skip(k + 1).filter(|(_, a)| a.fun == fun) {
                    pairs.push((vec![k, j], polygon(&[(var, &args), (o.var, &o.args), (p.var, &p.args)])?));
                    // |u+v+w| ≤ |u|+|v|+|w|
                    for (l, q) in self.live.iter().enumerate().skip(j + 1).filter(|(_, a)| a.fun == fun) {
                        pairs.push((vec![k, j, l], polygon(&[(var, &args), (o.var, &o.args), (p.var, &p.args), (q.var, &q.args)])?));
                    }
                }
            }
        }
        let new = self.live.len();
        let light = if fun == Fun::Pow && whole { light_power(&Fr::var(var), &args)?.unwrap_or(own.clone()) } else { own.clone() };
        self.live.push(Aux { var, fun, args, light, facts: own, paired: false, owner });
        for (with, c) in pairs.into_iter().filter(|(_, c)| *c != Cond::True) {
            let all: Vec<usize> = with.into_iter().chain([new]).collect();
            for k in &all {
                if !std::mem::replace(&mut self.live[*k].paired, true) {
                    self.live[*k].light = Cond::True;
                }
            }
            let Some(at) = all.into_iter().max_by_key(|k| (depth(self.live[*k].owner), *k)) else { continue };
            let a = &mut self.live[at];
            a.light = and(vec![a.light.clone(), c.clone()]);
            a.facts = and(vec![a.facts.clone(), c]);
        }
        Ok(Fr::var(var))
    }
}

/// 2 乗の和 $u_1^2+\dots+u_n^2$ の $u_i$
fn squares(e: &Expr) -> Option<Vec<&Expr>> {
    match e {
        Expr::Bin(BinOp::Add, a, b) => Some([squares(a)?, squares(b)?].concat()),
        Expr::Bin(BinOp::Pow, a, k) if matches!(**k, Expr::Num(k) if k == 2.0) => Some(vec![a]),
        Expr::Bin(BinOp::Mul, a, b) if a == b => Some(vec![a]),
        _ => None,
    }
}

/// 1 つ目が残りの $\pm$ の和なら、どの長さも、ほかの長さの和以下（三角不等式）
fn polygon(all: &[(usize, &[Fr])]) -> R<Cond> {
    let (first, rest) = (&all[0], &all[1..]);
    if rest.iter().any(|v| v.1.len() != first.1.len()) {
        return Ok(Cond::True);
    }
    let made = |signs: usize| -> R<bool> {
        for (i, a) in first.1.iter().enumerate() {
            let mut left = a.clone();
            for (k, v) in rest.iter().enumerate() {
                left = if signs >> k & 1 == 1 { left.add(&v.1[i])? } else { left.sub(&v.1[i])? };
            }
            if !left.num.is_zero() {
                return Ok(false);
            }
        }
        Ok(true)
    };
    let mut found = false;
    for signs in 0..1usize << rest.len() {
        found = found || made(signs)?;
    }
    if !found {
        return Ok(Cond::True);
    }
    let mut out = Vec::new();
    for (k, one) in all.iter().enumerate() {
        let mut sum = Fr::int(0);
        for (_, o) in all.iter().enumerate().filter(|(j, _)| *j != k) {
            sum = sum.add(&Fr::var(o.0))?;
        }
        out.push(cmp(&Fr::var(one.0), &sum, Sign::Le)?);
    }
    Ok(and(out))
}

/// 整数を式に
fn whole(k: &Int) -> Expr {
    super::literal::whole(k)
}

/// 開けない積分が残っているか
fn integral_left(e: &Expr) -> bool {
    let found = std::cell::Cell::new(false);
    e.rewrite(&|x| {
        found.set(found.get() || matches!(x, Expr::Binder { op, .. } if op == "int"));
        None
    });
    found.get()
}

/// 大小の比べの片側の |u|・max・min の中身（`true` なら max）
fn extreme(e: &Expr) -> Option<(Vec<Expr>, bool)> {
    Some(match e {
        Expr::Call(Func::Abs, v) if v.len() == 1 => (vec![v[0].clone(), Expr::Neg(Box::new(v[0].clone()))], true),
        Expr::Call(Func::Max, v) if !v.is_empty() => (v.clone(), true),
        Expr::Call(Func::Min, v) if !v.is_empty() => (v.clone(), false),
        Expr::Neg(a) => {
            let (v, max) = extreme(a)?;
            (v.into_iter().map(|e| Expr::Neg(Box::new(e))).collect(), !max)
        }
        // 和の中の max・min も外へ: a + max(u, v) = max(a + u, a + v)（|u| の和は、場合に分ける方が軽い）
        Expr::Bin(op @ (BinOp::Add | BinOp::Sub), a, b) => {
            fn picks(e: &Expr) -> bool {
                match e {
                    Expr::Call(Func::Max | Func::Min, v) => (2..=4).contains(&v.len()),
                    Expr::Neg(a) => picks(a),
                    Expr::Bin(BinOp::Add | BinOp::Sub, a, b) => picks(a) || picks(b),
                    _ => false,
                }
            }
            let with = |a: Expr, b: Expr| Expr::Bin(*op, Box::new(a), Box::new(b));
            if picks(a) {
                let (v, max) = extreme(a)?;
                (v.into_iter().map(|e| with(e, (**b).clone())).collect(), max)
            } else if picks(b) {
                let (v, max) = extreme(b)?;
                (v.into_iter().map(|e| with((**a).clone(), e)).collect(), max == (*op == BinOp::Add))
            } else {
                return None;
            }
        }
        _ => return None,
    })
}

/// 集合の名前 `name` を集合 `to` に置き換える
pub(crate) fn put_set(f: &Formula, name: &str, to: &SetE) -> Formula {
    let g = |f: &Formula| put_set(f, name, to);
    let bx = |f: &Formula| Box::new(put_set(f, name, to));
    let s = |t: &SetE| put_in(t, name, to);
    match f {
        Formula::Not(a) => Formula::Not(bx(a)),
        Formula::And(v) => Formula::And(v.iter().map(g).collect()),
        Formula::Or(v) => Formula::Or(v.iter().map(g).collect()),
        Formula::Xor(a, b) => Formula::Xor(bx(a), bx(b)),
        Formula::Iff(a, b) => Formula::Iff(bx(a), bx(b)),
        Formula::Implies(a, b) => Formula::Implies(bx(a), bx(b)),
        Formula::Nand(a, b) => Formula::Nand(bx(a), bx(b)),
        Formula::Nor(a, b) => Formula::Nor(bx(a), bx(b)),
        Formula::In(e, t) => Formula::In(e.clone(), s(t)),
        Formula::Set(t) => Formula::Set(s(t)),
        Formula::Quant { exists, var, range, body } => {
            Formula::Quant { exists: *exists, var: var.clone(), range: range.as_ref().map(|t| Box::new(s(t))), body: if var == name { body.clone() } else { bx(body) } }
        }
        _ => f.clone(),
    }
}

fn put_in(t: &SetE, name: &str, to: &SetE) -> SetE {
    let b = |t: &SetE| Box::new(put_in(t, name, to));
    match t {
        SetE::Named(n) if n == name => to.clone(),
        SetE::Product(v) => SetE::Product(v.iter().map(|t| put_in(t, name, to)).collect()),
        SetE::Union(p, q) => SetE::Union(b(p), b(q)),
        SetE::Inter(p, q) => SetE::Inter(b(p), b(q)),
        SetE::Diff(p, q) => SetE::Diff(b(p), b(q)),
        SetE::SymDiff(p, q) => SetE::SymDiff(b(p), b(q)),
        SetE::Complement(p) => SetE::Complement(b(p)),
        SetE::Image(f, p) => SetE::Image(f.clone(), b(p)),
        SetE::Builder { point, cond } => SetE::Builder { point: point.clone(), cond: Box::new(put_set(cond, name, to)) },
        _ => t.clone(),
    }
}

/// 値 `t = fun(args)` について、いつも成り立つこと（引数が意味を持つ所で）
fn facts(fun: Fun, t: &Fr, args: &[Fr], whole: bool) -> R<Vec<Cond>> {
    let u = args.first().cloned().unwrap_or(Fr::int(0));
    let (zero, one) = (Fr::int(0), Fr::int(1));
    let lt = |a: &Fr, b: &Fr| cmp(a, b, Sign::Lt);
    let le = |a: &Fr, b: &Fr| cmp(a, b, Sign::Le);
    let implies = |a: Cond, b: Cond| or(vec![a.not(), b]);
    // |t| ≤ |u| で符号が同じ
    let inside = |t: &Fr, u: &Fr| -> R<Vec<Cond>> {
        Ok(vec![implies(le(&zero, u)?, le(t, u)?), implies(le(u, &zero)?, le(u, t)?)])
    };
    Ok(match fun {
        Fun::Only(used) => {
            let (c, ends) = args.split_at(args.len() - 2);
            let mut sum = Fr::int(0);
            for k in c.iter().rev() {
                sum = sum.mul(t)?.add(k)?;
            }
            let mut out = vec![atom(sum.num, Sign::Eq)];
            if used & 1 != 0 {
                out.push(le(&ends[0], t)?);
            }
            if used & 2 != 0 {
                out.push(le(t, &ends[1])?);
            }
            out
        }
        Fun::Root(n) => {
            let mut p = Fr::int(1);
            for _ in 0..n {
                p = p.mul(t)?;
            }
            // t ⁿ q = p
            let mut left = p.num.clone();
            for d in &u.den {
                left = left.mul(d)?;
            }
            let equal = atom(left.sub(&u.num)?, Sign::Eq);
            if n % 2 == 0 {
                vec![le(&zero, t)?, implies(le(&zero, &u)?, equal)]
            } else {
                vec![equal]
            }
        }
        Fun::Sin => {
            let mut v = vec![le(&Fr::int(-1), t)?, le(t, &one)?];
            v.extend(inside(t, &u)?);
            // −|u| ≤ t
            v.push(implies(le(&zero, &u)?, le(&u.neg(), t)?));
            v.push(implies(le(&u, &zero)?, le(t, &u.neg())?));
            v
        }
        Fun::Cos => {
            let half = Fr::rat(Rat::ONE / Rat::from(Int::from(2)));
            vec![le(&Fr::int(-1), t)?, le(t, &one)?, le(&one.sub(&u.mul(&u)?.mul(&half)?)?, t)?]
        }
        Fun::Exp => {
            let gap = one.sub(&u)?;
            vec![lt(&zero, t)?, le(&one.add(&u)?, t)?, implies(lt(&u, &one)?, le(&t.mul(&gap)?, &one)?)]
        }
        Fun::Ln => {
            let less = u.sub(&one)?;
            vec![implies(lt(&zero, &u)?, and(vec![le(t, &less)?, le(&less, &t.mul(&u)?)?]))]
        }
        Fun::Floor => {
            let mut v = vec![le(t, &u)?, lt(&u, &t.add(&one)?)?];
            for j in -2..=2 {
                let j = Fr::int(j);
                v.push(or(vec![and(vec![lt(&u, &j)?, le(t, &j.sub(&one)?)?]), and(vec![le(&j, &u)?, le(&j, t)?])]));
            }
            v
        }
        Fun::Atan => {
            let end = Fr::rat(Rat::from(Int::from(15708)) / Rat::from(Int::from(10000)));
            let mut v = vec![lt(&end.neg(), t)?, lt(t, &end)?, implies(le(&zero, &u)?, le(&zero, t)?), implies(le(&u, &zero)?, le(t, &zero)?)];
            v.extend(inside(t, &u)?);
            v
        }
        Fun::Tanh => {
            let mut v = vec![lt(&Fr::int(-1), t)?, lt(t, &one)?, implies(le(&zero, &u)?, le(&zero, t)?), implies(le(&u, &zero)?, le(t, &zero)?)];
            v.extend(inside(t, &u)?);
            v
        }
        Fun::Sinh => vec![implies(le(&zero, &u)?, le(&u, t)?), implies(le(&u, &zero)?, le(t, &u)?)],
        Fun::Cosh => {
            let half = Fr::rat(Rat::ONE / Rat::from(Int::from(2)));
            vec![le(&one.add(&u.mul(&u)?.mul(&half)?)?, t)?]
        }
        Fun::Pow => {
            let (b, e) = (&args[0], &args[1]);
            if b.constant().is_some_and(|c| c == -Rat::ONE) {
                return Ok(vec![or(vec![cmp(t, &one, Sign::Eq)?, cmp(t, &Fr::int(-1), Sign::Eq)?])]);
            }
            let plus = lt(&zero, b)?;
            // ベルヌーイの不等式 bᵉ ≥ 1 + e(b − 1)（e が整数か、e ≥ 1 か、e ≤ 0）。逆数 1/b にも使う
            let bernoulli = and(vec![
                le(&one.add(&e.mul(&b.sub(&one)?)?)?, t)?,
                le(&t.mul(&b.add(&e.mul(&one.sub(b)?)?)?)?, b)?,
            ]);
            let when = if whole { Cond::True } else { or(vec![le(&one, e)?, le(e, &zero)?]) };
            vec![
                implies(plus.clone(), lt(&zero, t)?),
                implies(and(vec![plus.clone(), when]), bernoulli),
                implies(and(vec![cmp(b, &zero, Sign::Eq)?, lt(&zero, e)?]), cmp(t, &zero, Sign::Eq)?),
                implies(and(vec![plus.clone(), le(b, &one)?, le(&zero, e)?]), le(t, &one)?),
                implies(and(vec![plus, le(&one, b)?, le(&zero, e)?]), le(&one, t)?),
            ]
        }
        Fun::Mod => {
            let m = &args[1];
            vec![implies(lt(&zero, m)?, and(vec![le(&zero, t)?, lt(t, m)?]))]
        }
        // どの成分の大きさも、長さを超えない
        Fun::Norm => args.iter().map(|u| Ok(and(vec![le(u, t)?, le(&u.neg(), t)?]))).chain([le(&zero, t)]).collect::<R<_>>()?,
        Fun::Number => vec![],
    })
}

/// $t=b^e$（$e$ は整数）の不等式を、$b$ の場合ごとに 1 つにまとめたもの。$0<b\le1,\ e\ge0$ では
/// $1+e(b-1)\le t\le\frac1{1+e(1-b)}$（右は $\frac1b\ge1+(1-b)$ とベルヌーイの不等式から）
fn light_power(t: &Fr, args: &[Fr]) -> R<Option<Cond>> {
    let (b, e) = (&args[0], &args[1]);
    if b.constant().is_some() || !b.den.is_empty() || !e.den.is_empty() {
        return Ok(None);
    }
    let (zero, one) = (Fr::int(0), Fr::int(1));
    let lt = |a: &Fr, b: &Fr| cmp(a, b, Sign::Lt);
    let le = |a: &Fr, b: &Fr| cmp(a, b, Sign::Le);
    let low = one.add(&e.mul(&b.sub(&one)?)?)?;
    let high = one.add(&e.mul(&one.sub(b)?)?)?;
    Ok(Some(or(vec![
        lt(b, &zero)?,
        and(vec![cmp(b, &zero, Sign::Eq)?, or(vec![le(e, &zero)?, cmp(t, &zero, Sign::Eq)?])]),
        // 0 < 1 + e(1 − b) も書いておく（t について解くとき、割る式の符号が分かる）
        and(vec![lt(&zero, b)?, le(b, &one)?, le(&zero, e)?, lt(&zero, &high)?, lt(&zero, t)?, le(&low, t)?, le(&t.mul(&high)?, &one)?]),
        and(vec![lt(&zero, b)?, lt(e, &zero)?, lt(&zero, t)?]),
        and(vec![lt(&one, b)?, le(&zero, e)?, le(&low, t)?]),
    ])))
}

/// 同じ関数の 2 つの値の間で、いつも成り立つこと
fn related(fun: Fun, (s, a): (&Fr, &[Fr]), (t, b): (&Fr, &[Fr])) -> R<Cond> {
    let (u, v) = (&a[0], &b[0]);
    let zero = Fr::int(0);
    let lt = |a: &Fr, b: &Fr| cmp(a, b, Sign::Lt);
    let le = |a: &Fr, b: &Fr| cmp(a, b, Sign::Le);
    let implies = |a: Cond, b: Cond| or(vec![a.not(), b]);
    // |s − t| ≤ |u − v|
    let close = || -> R<Cond> {
        let (d, e) = (s.sub(t)?, u.sub(v)?);
        Ok(or(vec![and(vec![le(&d, &e)?, le(&d.neg(), &e)?]), and(vec![le(&d, &e.neg())?, le(&d.neg(), &e.neg())?])]))
    };
    // u < v ⇔ s < t
    let rising = || -> R<Cond> { Ok(and(vec![implies(lt(u, v)?, lt(s, t)?), implies(lt(v, u)?, lt(t, s)?), implies(cmp(u, v, Sign::Eq)?, cmp(s, t, Sign::Eq)?)])) };
    Ok(match fun {
        Fun::Sin | Fun::Cos => close()?,
        Fun::Atan | Fun::Tanh => and(vec![close()?, rising()?]),
        // eᵘ − eᵛ ≥ eᵛ(u − v)
        Fun::Exp => and(vec![rising()?, le(&t.mul(&u.sub(v)?)?, &s.sub(t)?)?, le(&s.mul(&v.sub(u)?)?, &t.sub(s)?)?]),
        // ln u − ln v ≤ (u − v)/v
        Fun::Ln => implies(
            and(vec![lt(&zero, u)?, lt(&zero, v)?]),
            and(vec![rising()?, le(&v.mul(&s.sub(t)?)?, &u.sub(v)?)?, le(&u.mul(&t.sub(s)?)?, &v.sub(u)?)?]),
        ),
        Fun::Sinh => rising()?,
        Fun::Floor => and(vec![implies(le(u, v)?, le(s, t)?), implies(le(v, u)?, le(t, s)?)]),
        // u = c v なら |u| = |c||v|
        Fun::Norm if a.len() == b.len() => {
            let ratio = a.iter().zip(b).find_map(|(x, y)| {
                let (e, c) = y.num.t.iter().next()?;
                Some(x.num.t.get(e).cloned().unwrap_or(Rat::ZERO) / c)
            });
            let Some(k) = ratio else { return Ok(Cond::True) };
            for (x, y) in a.iter().zip(b) {
                if !x.sub(&y.mul(&Fr::rat(k.clone()))?)?.num.is_zero() {
                    return Ok(Cond::True);
                }
            }
            let k = if num::sign(&k) < 0 { -k } else { k };
            cmp(s, &t.mul(&Fr::rat(k))?, Sign::Eq)?
        }
        Fun::Pow if a[1] == b[1] => {
            let plus = and(vec![lt(&zero, u)?, lt(&zero, v)?, lt(&zero, &a[1])?]);
            implies(plus, rising()?)
        }
        // 根はそれぞれの式で決まっている
        _ => Cond::True,
    })
}

/// 集合 {f(t) ∣ 条件} の名前を動かす量化。条件の中の `t ∈ A` は、量化の範囲にする
fn over_image(ex: bool, names: &[String], cond: Formula, body: Formula) -> Formula {
    let mut parts = match cond {
        Formula::And(v) => v,
        Formula::True => Vec::new(),
        f => vec![f],
    };
    let ranges: Vec<Option<Box<SetE>>> = names
        .iter()
        .map(|n| {
            let k = parts.iter().position(|f| matches!(f, Formula::In(Expr::Var(v), _) if v == n))?;
            let Formula::In(_, s) = parts.remove(k) else { return None };
            Some(Box::new(s))
        })
        .collect();
    let body = match (parts.is_empty(), ex) {
        (true, _) => body,
        (_, true) => {
            parts.push(body);
            Formula::And(parts)
        }
        _ => Formula::Implies(Box::new(Formula::And(parts)), Box::new(body)),
    };
    names.iter().zip(ranges).rev().fold(body, |b, (n, range)| Formula::Quant { exists: ex, var: n.clone(), range, body: Box::new(b) })
}

/// 範囲を条件に書いた量化（∃s (s ∈ S かつ …)・∀s (s ∈ S ⇒ …)）の、S と残りの中身
fn element_of(ex: bool, var: &str, body: &Formula) -> Option<(SetE, Formula)> {
    let mine = |f: &Formula| matches!(f, Formula::In(Expr::Var(v), _) if v == var);
    let split = |f: &Formula| -> Option<(SetE, Vec<Formula>)> {
        let mut parts = if let Formula::And(v) = f { v.clone() } else { vec![f.clone()] };
        let k = parts.iter().position(mine)?;
        let Formula::In(_, s) = parts.remove(k) else { return None };
        Some((s, parts))
    };
    match body {
        Formula::Implies(a, b) if !ex => {
            let (s, rest) = split(a)?;
            Some((s, if rest.is_empty() { (**b).clone() } else { Formula::Implies(Box::new(Formula::And(rest)), b.clone()) }))
        }
        f if ex => split(f).map(|(s, rest)| (s, if rest.is_empty() { Formula::True } else { Formula::And(rest) })),
        _ => None,
    }
}
