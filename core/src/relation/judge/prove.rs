//! 式の形で確かめる（`docs/plan-relations.md` の RL6。文書 13）: 標本でなく、式の形から言える性質を ✓（[`Grade::Proved`]）にする。
//!
//! 理由の番号（2.7）: 2 代入・3 核の形・4 引き戻した順序・5 値 = 式・6 階数。式は厳密値の道の [`Term`]（正規化はいつも正しい書き換えだけ）で比べ、
//! さらに積を和に開き、偶関数・奇関数の引数の符号をそろえてから「恒等的に 0 か」を見る（[`canon`]）。
//!
//! 守る決まり:
//! - **式の恒等式は、式が定義される所でしか言えない**（$x/x = 1$ は $x = 0$ で言えない）。成り立つ側の ✓（反射律・対称律・推移律・各 $x$ に $y$）は、
//!   原子の式が実数の全体で定義される形（[`total`]: 四則（割るのは 0 でない定数だけ）・0 以上の整数乗・正の定数の累乗・全体で定義される関数）のときだけ。
//!   ただし `u(x) = u(y)`・`u(x) ≤ u(y)` のように左右が同じ式の形（[`Atom::separable`]）なら、定義される所が $D \times D$ の形なので、
//!   対称律・推移律は定義域を問わずに言える（反射律は言えない: $\ln x = \ln y$ の $x = -1$）
//! - 成り立たない側（非反射律）は、定義されない所でも原子は「入らない」（2.4）ので、定義域を問わない
//! - 近似（max の等分点・数値の積分など）を使った原子は使わない（RL5 と同じ `begin_watch`）
//! - ✓ は、呼ぶ側（[`super::judge`]）が標本の判定と照らし合わせ（2.3）、標本が反例を出したら取り消す

use crate::eval::{Params, Program};
use crate::exact::num::{self, Rat};
use crate::exact::term::{add, call, mul, neg, pow, Term};
use crate::functions::Func;
use crate::interval::{Dec, Interval};
use crate::logic::Op;
use crate::parser::{BinOp, Constant, Expr, Formula, Rel, SetE};
use crate::relation::{Relation, Side};

use super::{Grade, Verdict, AT_MOST_ONE, EACH_HAS, INJECTIVE, IRREFLEXIVE, REFLEXIVE, SURJECTIVE, SYMMETRIC, TRANSITIVE};

/// 理由の番号（2.7。[`Verdict::reason`]）
pub const BY_SUBSTITUTION: u8 = 2;
pub const BY_KERNEL: u8 = 3;
pub const BY_ORDER: u8 = 4;
pub const BY_VALUE: u8 = 5;
pub const BY_RANK: u8 = 6;

/// 式の変換・正規化に使ってよい仕事の量（厳密値の道の単位。判定の 50 ms の中で小さく）
const WORK: u64 = 200_000;
/// 積を和に開いたときの項の数の上限（超えたら示さない）
const MAX_TERMS: usize = 400;
/// 正規化で調べる節の数の上限
const MAX_NODES: usize = 20_000;
/// 和を開く整数乗の上限
const MAX_EXPAND_POWER: u32 = 8;

/// 式の形で言えたこと
#[derive(Debug, Clone, Default)]
pub struct Proofs {
    /// 性質ごと（番号は [`super::EACH_HAS`] など）。✓（[`Grade::Proved`]）か、階数で示した ✗（[`Grade::Refuted`]）。None は式の形からは言えない
    pub verdicts: [Option<Verdict>; 10],
    /// 核の形 $u(x) = u(y)$・$u(x) - u(y) \in \mathbb Z$ の $u$（成分ごとに (式, ∈ℤ の形か)。左の変数の式。QT0 の塗り分けに渡す）
    pub kernel: Option<Vec<(Expr, bool)>>,
}

impl Proofs {
    fn set(&mut self, k: usize, reason: u8) {
        self.verdicts[k] = Some(Verdict { grade: Grade::Proved, reason, witness: [0.0; 6] });
    }
}

/// 関係を式の形で確かめる（`Indicator` と同じく、定義は今入っているもの）
pub fn prove(r: &Relation, params: &Params) -> Proofs {
    let mut out = Proofs::default();
    let n = r.left.vars.len();
    if !(1..=2).contains(&n) || r.right.vars.len() != n {
        return out;
    }
    crate::exact::with_work_limit(WORK, || {
        if r.left.set == r.right.set {
            relation_rules(r, params, &mut out);
        }
        map_rules(r, params, &mut out);
    });
    out
}

// ---------------------------------------------------------------------------
// 原子
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Kind {
    Le,
    Lt,
    Eq,
    Ne,
    /// p ∈ ℤ（`logic::member` の sin(πp) = 0）
    Int,
}

/// 原子 1 つ（展開した後の式）
#[derive(Debug, Clone)]
struct Atom {
    kind: Kind,
    /// g = 左 − 右（∈ℤ は p）
    g: Expr,
    /// 式が実数の全体で定義される形か
    total: bool,
    /// 左右が同じ式の形（片方が左の変数だけの式 u、もう片方がその変数を右の変数に置き換えた式）か。
    /// ∈ℤ は p = u(左) − u(右) の形
    separable: bool,
    /// 核の形の u（左の変数の式。separable のとき）
    u: Option<Expr>,
}

/// 変数の組（左右の変数を入れる文字）
#[derive(Clone, Copy)]
enum Slot {
    A,
    B,
    C,
}

impl Slot {
    fn sym(self, k: usize) -> Term {
        Term::Sym(format!("#{}{k}", match self {
            Slot::A => 'a',
            Slot::B => 'b',
            Slot::C => 'c',
        }))
    }
}

struct Ctx<'a> {
    r: &'a Relation,
    params: &'a Params,
    defs: std::rc::Rc<crate::expand::Defs>,
}

impl Ctx<'_> {
    fn vars(&self) -> Vec<String> {
        self.r.left.vars.iter().chain(&self.r.right.vars).cloned().collect()
    }

    /// 式 e(左 = p, 右 = q) の Term（左右の変数に文字を入れる）。変換できなければ None
    fn term(&self, e: &Expr, p: Slot, q: Slot) -> Option<Term> {
        let mut binds = Vec::new();
        for (k, v) in self.r.left.vars.iter().enumerate() {
            binds.push((v.clone(), p.sym(k)));
        }
        for (k, v) in self.r.right.vars.iter().enumerate() {
            binds.push((v.clone(), q.sym(k)));
        }
        let mut c = crate::exact::convert::Converter::new(&self.defs, self.params);
        c.term_with(binds, e).ok()
    }

    /// 左の変数だけの式 e の Term
    fn term_left(&self, e: &Expr) -> Option<Term> {
        let binds = self.r.left.vars.iter().enumerate().map(|(k, v)| (v.clone(), Slot::A.sym(k))).collect();
        let mut c = crate::exact::convert::Converter::new(&self.defs, self.params);
        c.term_with(binds, e).ok()
    }

    /// 定義を展開する。近似（等分点・数値の手続き）を使ったら None
    fn expand(&self, e: &Expr) -> Option<Expr> {
        let saved = crate::expand::begin_watch();
        let x = crate::expand::expand(e, self.params);
        let approx = crate::expand::end_watch(saved);
        if approx { None } else { x.ok() }
    }

    fn uses_any(&self, e: &Expr, vars: &[String]) -> bool {
        vars.iter().any(|v| e.uses_var(v))
    }

    /// e の左の変数を右の変数に置き換えた式
    fn to_right(&self, e: &Expr) -> Expr {
        let (l, r) = (&self.r.left.vars, &self.r.right.vars);
        e.substitute(&|n: &str| l.iter().position(|v| v == n).map(|k| Expr::Var(r[k].clone())))
    }

    /// 左右が同じ式の形か（a が左の変数だけの式で b = a(右)、か、その逆）。同じ形なら左の変数の式 u
    fn separable(&self, a: &Expr, b: &Expr) -> Option<Expr> {
        let (l, r) = (&self.r.left.vars, &self.r.right.vars);
        if !self.uses_any(a, r) && !self.uses_any(b, l) && self.to_right(a) == *b {
            return Some(a.clone());
        }
        if !self.uses_any(b, r) && !self.uses_any(a, l) && self.to_right(b) == *a {
            return Some(b.clone());
        }
        None
    }

    /// 原子を作る（展開できない・近似を使ったら None）
    fn atom(&self, lit: &crate::logic::Lit) -> Option<Atom> {
        let vars = self.vars();
        let sub = |a: Expr, b: Expr| Expr::Bin(BinOp::Sub, Box::new(a), Box::new(b));
        if let Some(p) = integer_member(lit) {
            let p = self.expand(p)?;
            let (separable, u) = match &p {
                Expr::Bin(BinOp::Sub, a, b) => match self.separable(a, b) {
                    Some(u) => (true, Some(u)),
                    None => (false, None),
                },
                _ => (false, None),
            };
            return Some(Atom { kind: Kind::Int, total: total(&p, &vars, self.params), g: p, separable, u });
        }
        let kind = match lit.op {
            Op::Le => Kind::Le,
            Op::Lt => Kind::Lt,
            Op::Eq => Kind::Eq,
            Op::Ne => Kind::Ne,
        };
        let (l, r) = (self.expand(&lit.l)?, self.expand(&lit.r)?);
        let total = total(&l, &vars, self.params) && total(&r, &vars, self.params);
        let u = self.separable(&l, &r);
        Some(Atom { kind, g: sub(l, r), total, separable: u.is_some(), u })
    }

    /// g(p, q) を正規化した式
    fn g(&self, a: &Atom, p: Slot, q: Slot) -> Option<Term> {
        self.term(&a.g, p, q)
    }
}

/// 原子が sin(π p) = 0（`logic::member` の ∈ℤ）なら p
fn integer_member(lit: &crate::logic::Lit) -> Option<&Expr> {
    if lit.op != Op::Eq {
        return None;
    }
    let pick = |s: &'_ Expr, z: &'_ Expr| -> bool { matches!(z, Expr::Num(v) if *v == 0.0) && matches!(s, Expr::Call(Func::Sin, _)) };
    let s = if pick(&lit.l, &lit.r) {
        &lit.l
    } else if pick(&lit.r, &lit.l) {
        &lit.r
    } else {
        return None;
    };
    let Expr::Call(Func::Sin, args) = s else { return None };
    match args.as_slice() {
        [Expr::Bin(BinOp::Mul, a, p)] if matches!(**a, Expr::Const(Constant::Pi)) => Some(p),
        _ => None,
    }
}

/// 式が実数の全体で（左右の変数のどんな実数の値でも）定義される形か。
/// 四則（割るのは 0 でない定数だけ）・0 以上の整数乗・正の定数の累乗・全体で定義される関数（sin・cos・exp・|·|・⌊·⌋ など）だけ
pub(crate) fn total(e: &Expr, vars: &[String], params: &Params) -> bool {
    let constant = |e: &Expr| !vars.iter().any(|v| e.uses_var(v));
    match e {
        Expr::Num(v) => v.is_finite(),
        Expr::Const(c) => *c != Constant::I,
        Expr::Var(n) => vars.contains(n) || params.get(n).is_some_and(|c| c.im == 0.0 && c.re.is_finite()),
        Expr::Neg(a) => total(a, vars, params),
        Expr::Bin(BinOp::Add | BinOp::Sub | BinOp::Mul, a, b) => total(a, vars, params) && total(b, vars, params),
        Expr::Bin(BinOp::Div, a, b) => {
            total(a, vars, params) && constant(b) && total(b, vars, params) && value(b, params).is_some_and(|v| v.is_finite() && v != 0.0)
        }
        Expr::Bin(BinOp::Pow, a, b) => {
            let int_exp = matches!(**b, Expr::Num(k) if k >= 0.0 && k.fract() == 0.0 && k <= 64.0);
            let positive_base = constant(a) && total(a, vars, params) && value(a, params).is_some_and(|v| v.is_finite() && v > 0.0);
            total(a, vars, params) && total(b, vars, params) && (int_exp || positive_base)
        }
        Expr::Call(f, args) => {
            use Func::*;
            let ok = match f {
                Sin | Cos | Atan | Sinh | Cosh | Tanh | Asinh | Exp | Abs | Floor | Ceil | Round | Sign | Heaviside | Erf | Erfc | Sinc => args.len() == 1,
                Min | Max => !args.is_empty(),
                _ => false,
            };
            ok && args.iter().all(|a| total(a, vars, params))
        }
        _ => false,
    }
}

/// 変数を使わない式の値（実数でなければ None）
fn value(e: &Expr, params: &Params) -> Option<f64> {
    let prog = Program::compile_with(e, &[], params).ok()?;
    let mut out = [num_complex::Complex64::new(0.0, 0.0)];
    prog.eval_batch(&[], &mut out);
    (out[0].im == 0.0 && !out[0].re.is_nan()).then_some(out[0].re)
}

// ---------------------------------------------------------------------------
// 正規化（恒等的に 0 か）
// ---------------------------------------------------------------------------

/// 積を和に開き（整数乗の和も 8 乗まで）、偶関数（|·|・cos・cosh）の引数は u と −u の小さい方（正規の順）に、
/// 奇関数（sin・tan・sinh・tanh・atan・asinh・sign・erf）は f(−u) = −f(u) で引数を小さい方にそろえる。
/// どれも恒等式なので、結果が 0 なら元の式も（定義される所で）恒等的に 0
fn canon(t: &Term, budget: &mut usize) -> Option<Term> {
    *budget = budget.checked_sub(1)?;
    // 判定の時間の締め切りを過ぎたら示さない（`exact::with_deadline`。BF20。節の数の上限だけでは、項 2000 の Σ で 50 ms ほどかかった）
    if crate::exact::timed_out() {
        return None;
    }
    Some(match t {
        Term::Num(_) | Term::Atom(_) | Term::Sym(_) => t.clone(),
        Term::Add(v) => add(v.iter().map(|x| canon(x, budget)).collect::<Option<_>>()?),
        Term::Mul(v) => {
            let mut acc = vec![Term::one()];
            for f in v {
                acc = times(&acc, &summands(canon(f, budget)?))?;
            }
            add(acc)
        }
        Term::Pow(b, e) => {
            let (b, e) = (canon(b, budget)?, canon(e, budget)?);
            let k = e.as_rat().and_then(num::as_int).and_then(|k| u32::try_from(k).ok());
            match (k, &b) {
                (Some(k), Term::Add(_)) if (2..=MAX_EXPAND_POWER).contains(&k) => {
                    let parts = summands(b.clone());
                    let mut acc = vec![Term::one()];
                    for _ in 0..k {
                        acc = times(&acc, &parts)?;
                    }
                    add(acc)
                }
                _ => pow(b, e),
            }
        }
        Term::Fn(f, a) => {
            let args: Vec<Term> = a.iter().map(|x| canon(x, budget)).collect::<Option<_>>()?;
            if args.len() != 1 {
                return Some(call(*f, args));
            }
            let u = args[0].clone();
            let m = canon(&neg(u.clone()), budget)?;
            use Func::*;
            let out = match f {
                Abs | Cos | Cosh => call(*f, vec![if m < u { m } else { u }]),
                Sin | Tan | Sinh | Tanh | Atan | Asinh | Sign | Erf if m < u => neg(call(*f, vec![m])),
                _ => call(*f, vec![u]),
            };
            // call の自明な値・恒等式が新しい形を作ったら、もう一度そろえる（関数の節が消えたときだけ。止まる）
            match &out {
                Term::Fn(..) => out,
                Term::Mul(v) if v.iter().any(|x| matches!(x, Term::Fn(..))) => out,
                _ => canon(&out, budget)?,
            }
        }
        Term::Tuple(_) | Term::List(_) | Term::Matrix(..) => return None,
    })
}

fn summands(t: Term) -> Vec<Term> {
    match t {
        Term::Add(v) => v,
        t => vec![t],
    }
}

/// 和どうしの積を開く
fn times(acc: &[Term], parts: &[Term]) -> Option<Vec<Term>> {
    if acc.len() * parts.len() > MAX_TERMS {
        return None;
    }
    let mut out = Vec::with_capacity(acc.len() * parts.len());
    for a in acc {
        for p in parts {
            out.extend(summands(mul(vec![a.clone(), p.clone()])));
        }
    }
    Some(out)
}

/// 恒等的に 0 と示せるか
fn zero(t: &Term) -> bool {
    let mut budget = MAX_NODES;
    !crate::exact::exhausted() && canon(t, &mut budget).is_some_and(|c| c.is_zero())
}

/// 定数（有理数）に正規化できれば、その値
fn constant(t: &Term) -> Option<Rat> {
    let mut budget = MAX_NODES;
    canon(t, &mut budget)?.as_rat().cloned()
}

// ---------------------------------------------------------------------------
// 関係の性質（理由 2・3・4）
// ---------------------------------------------------------------------------

/// 対角 (a, a) での原子の真偽（g(a, a) が有理数の定数になるときだけ）
fn on_diagonal(cx: &Ctx, a: &Atom) -> Option<bool> {
    let q = constant(&cx.g(a, Slot::A, Slot::A)?)?;
    let s = num::sign(&q);
    Some(match a.kind {
        Kind::Eq => s == 0,
        Kind::Ne => s != 0,
        Kind::Le => s <= 0,
        Kind::Lt => s < 0,
        Kind::Int => num::as_int(&q).is_some(),
    })
}

/// 左右を入れ替えても同じ原子か（g(b, a) = ±g(a, b)。不等式は同じ符号だけ）
fn swaps_to_itself(cx: &Ctx, a: &Atom) -> bool {
    if a.separable && matches!(a.kind, Kind::Eq | Kind::Ne | Kind::Int) {
        return true;
    }
    if !a.total {
        return false;
    }
    let (Some(g), Some(h)) = (cx.g(a, Slot::A, Slot::B), cx.g(a, Slot::B, Slot::A)) else { return false };
    let same = zero(&add(vec![h.clone(), neg(g.clone())]));
    match a.kind {
        Kind::Le | Kind::Lt => same,
        _ => same || zero(&add(vec![h, g])),
    }
}

/// g(a, b) + g(b, c) = g(a, c) か（g が u(a) − u(b) の形。左右が同じ式の形なら式を見ずに真）
fn cocycle(cx: &Ctx, a: &Atom) -> bool {
    if a.separable {
        return true;
    }
    if !a.total {
        return false;
    }
    let (Some(ab), Some(bc), Some(ac)) = (cx.g(a, Slot::A, Slot::B), cx.g(a, Slot::B, Slot::C), cx.g(a, Slot::A, Slot::C)) else { return false };
    zero(&add(vec![ab, bc, neg(ac)]))
}

/// 反射・非反射・対称（理由 2）、核の形（理由 3）、引き戻した順序（理由 4）。左右の台が同じときだけ呼ぶ
fn relation_rules(r: &Relation, params: &Params, out: &mut Proofs) {
    let cx = Ctx { r, params, defs: crate::expand::current_defs() };
    let vars = cx.vars();
    let Ok(f) = crate::expand::expand_big(&r.cond, params) else { return };
    let Ok(normal) = crate::logic::clauses(&f, &vars, &crate::expand::set_def) else { return };
    let clauses: Vec<Vec<Option<Atom>>> = normal.iter().map(|c| c.iter().map(|lit| cx.atom(lit)).collect()).collect();
    // 1. 代入（理由 2）: 全部の原子が (a, a) で成り立つかたまりがあれば反射（原子の式が全体で定義されるときだけ）。
    //    どのかたまりにも (a, a) で成り立たない原子があれば非反射
    let holds = |a: &Option<Atom>| a.as_ref().is_some_and(|a| a.total && on_diagonal(&cx, a) == Some(true));
    let fails = |a: &Option<Atom>| a.as_ref().is_some_and(|a| on_diagonal(&cx, a) == Some(false));
    if clauses.iter().any(|c| c.iter().all(holds)) {
        out.set(REFLEXIVE, BY_SUBSTITUTION);
    }
    if clauses.iter().all(|c| c.iter().any(fails)) {
        out.set(IRREFLEXIVE, BY_SUBSTITUTION);
    }
    // 2. 入れ替え（理由 2）: 原子ごとに同じなら対称
    if clauses.iter().flatten().all(|a| a.as_ref().is_some_and(|a| swaps_to_itself(&cx, a))) {
        out.set(SYMMETRIC, BY_SUBSTITUTION);
    }
    // 3・4. 核の形・引き戻した順序: かたまりが 1 つで、原子が全部 u(x) ◇ u(y) の形（g(a, b) + g(b, c) = g(a, c)）
    let [clause] = clauses.as_slice() else { return };
    let Some(atoms) = clause.iter().cloned().collect::<Option<Vec<Atom>>>() else { return };
    if atoms.is_empty() || !atoms.iter().all(|a| a.kind != Kind::Ne && cocycle(&cx, a)) {
        return;
    }
    let all_total = atoms.iter().all(|a| a.total);
    if atoms.iter().all(|a| matches!(a.kind, Kind::Eq | Kind::Int)) {
        // 核の形: 同値関係（反射律は式が全体で定義されるときだけ）
        if all_total {
            out.set(REFLEXIVE, BY_KERNEL);
        }
        out.set(SYMMETRIC, BY_KERNEL);
        out.set(TRANSITIVE, BY_KERNEL);
        out.kernel = atoms
            .iter()
            .map(|a| {
                let u = match &a.u {
                    Some(u) => u.clone(),
                    // g(x, 0) = u(x) − u(0)（u は定数の差を除いて決まる）
                    None => a.g.substitute(&|n: &str| r.right.vars.iter().any(|v| v == n).then_some(Expr::Num(0.0))),
                };
                Some((u, a.kind == Kind::Int))
            })
            .collect();
    } else {
        // 引き戻した順序（等式・∈ℤ の原子は同値関係なので、混ざっていても推移律は保たれる）
        out.set(TRANSITIVE, BY_ORDER);
        if atoms.iter().any(|a| a.kind == Kind::Lt) {
            out.set(IRREFLEXIVE, BY_ORDER);
        } else if all_total {
            out.set(REFLEXIVE, BY_ORDER);
        }
    }
}

// ---------------------------------------------------------------------------
// 写像の性質（理由 5・6）
// ---------------------------------------------------------------------------

/// 条件が「右の変数 = 左の変数の式」の等式だけなら、右の変数ごとの式（RL2 の `relation::function_of` の矢印の形と同じ読み方）
fn direct_values(r: &Relation) -> Option<Vec<Expr>> {
    fn eqs(f: &Formula, out: &mut Vec<(Expr, Expr)>) -> Option<()> {
        match f {
            Formula::True => Some(()),
            Formula::And(v) => v.iter().try_for_each(|g| eqs(g, out)),
            Formula::Chain(c) if c.rels == [Rel::Eq] => {
                out.push((c.exprs[0].clone(), c.exprs[1].clone()));
                Some(())
            }
            _ => None,
        }
    }
    let mut list = Vec::new();
    eqs(&r.cond, &mut list)?;
    let outs = &r.right.vars;
    if list.len() != outs.len() {
        return None;
    }
    let free = |e: &Expr| !outs.iter().any(|o| e.uses_var(o));
    let mut taken = vec![false; list.len()];
    let mut values = Vec::new();
    for v in outs {
        let hit = list.iter().enumerate().find_map(|(k, (a, b))| {
            if taken[k] {
                return None;
            }
            match (a, b) {
                (Expr::Var(n), e) | (e, Expr::Var(n)) if n == v && free(e) => Some((k, e.clone())),
                _ => None,
            }
        })?;
        taken[hit.0] = true;
        values.push(hit.1);
    }
    Some(values)
}

/// 台の区間（成分ごとの [lo, hi] と端が開いているか）。`exact` なら台そのもの（ℤ などの区間でない台は None）、
/// でなければ台を含む区間（ℤ・ℕ は全体）
fn side_box(side: &Side, params: &Params, exact: bool) -> Option<Vec<(f64, f64, bool, bool)>> {
    let n = side.vars.len();
    let whole = (f64::NEG_INFINITY, f64::INFINITY, true, true);
    let one = |s: &SetE| -> Option<(f64, f64, bool, bool)> {
        match s {
            SetE::Numbers('ℝ') => Some(whole),
            SetE::Numbers('ℤ' | 'ℕ') if !exact => Some(whole),
            SetE::Interval { lo, hi, lo_open, hi_open } => {
                let (a, b) = (value(lo, params)?, value(hi, params)?);
                (a <= b).then_some((a, b, *lo_open || a.is_infinite(), *hi_open || b.is_infinite()))
            }
            _ => None,
        }
    };
    match &side.set {
        None => Some(vec![whole; n]),
        Some(SetE::Product(parts)) if parts.len() == n => parts.iter().map(one).collect(),
        Some(s) if n == 1 => one(s).map(|b| vec![b]),
        _ => None,
    }
}

fn is_whole(b: &[(f64, f64, bool, bool)]) -> bool {
    b.iter().all(|&(lo, hi, ..)| lo == f64::NEG_INFINITY && hi == f64::INFINITY)
}

/// 値 = 式（理由 5）と階数（理由 6）
fn map_rules(r: &Relation, params: &Params, out: &mut Proofs) {
    let cx = Ctx { r, params, defs: crate::expand::current_defs() };
    let Some(values) = direct_values(r) else { return };
    let Some(values) = values.iter().map(|e| cx.expand(e)).collect::<Option<Vec<Expr>>>() else { return };
    // 1: y は 1 つまで（値が式で決まる）
    out.set(AT_MOST_ONE, BY_VALUE);
    let left = &r.left.vars;
    let dom = side_box(&r.left, params, false);
    let cod = side_box(&r.right, params, true);
    // 0: 各 x に y がある（定義域の全部で式が定義され、値が終域に入る）
    let names: Vec<&str> = left.iter().map(String::as_str).collect();
    let ranges: Option<Vec<(f64, f64, Dec)>> = dom.as_ref().and_then(|d| {
        let boxes: Vec<Interval> = d.iter().map(|&(lo, hi, ..)| Interval::new(lo, hi)).collect();
        values
            .iter()
            .map(|e| {
                let prog = Program::compile_with(e, &names, params).ok()?;
                let v = prog.eval_interval_dec(&boxes);
                (!v.is_empty()).then_some((v.lo, v.hi, v.dec))
            })
            .collect()
    });
    let defined = values.iter().all(|e| total(e, left, params)) || ranges.as_ref().is_some_and(|rs| rs.iter().all(|&(.., d)| d >= Dec::Def));
    let inside = match &cod {
        Some(c) if is_whole(c) => true,
        Some(c) => ranges.as_ref().is_some_and(|rs| {
            rs.iter().zip(c).all(|(&(lo, hi, d), &(a, b, ao, bo))| {
                d >= Dec::Def && (a == f64::NEG_INFINITY || if ao { lo > a } else { lo >= a }) && (b == f64::INFINITY || if bo { hi < b } else { hi <= b })
            })
        }),
        None => false,
    };
    if defined && inside {
        out.set(EACH_HAS, BY_VALUE);
    }
    linear_rules(&cx, &values, dom.as_deref(), cod.as_deref(), out);
}

/// 階数（理由 6）: 成分が定数の項の無い 1 次式で、係数が有理数なら、階数で単射・全射を決める
fn linear_rules(cx: &Ctx, values: &[Expr], dom: Option<&[(f64, f64, bool, bool)]>, cod: Option<&[(f64, f64, bool, bool)]>, out: &mut Proofs) {
    let n = values.len();
    let syms: Vec<String> = (0..n).map(|k| match Slot::A.sym(k) {
        Term::Sym(s) => s,
        _ => unreachable!(),
    }).collect();
    let mut m: Vec<Vec<Rat>> = Vec::new();
    for e in values {
        let Some(t) = cx.term_left(e) else { return };
        let mut row = Vec::new();
        let mut rest = vec![t.clone()];
        for s in &syms {
            let Ok(d) = crate::exact::diff::diff(&t, s) else { return };
            let Some(q) = constant(&d) else { return };
            rest.push(neg(mul(vec![Term::Num(q.clone()), Term::Sym(s.clone())])));
            row.push(q);
        }
        if !zero(&add(rest)) {
            return;
        }
        m.push(row);
    }
    let f = |q: &Rat| q.to_f64().value();
    let rank = match n {
        1 => usize::from(!m[0][0].is_zero()),
        _ => {
            let det = m[0][0].clone() * &m[1][1] - m[0][1].clone() * &m[1][0];
            if !det.is_zero() {
                2
            } else if m.iter().flatten().all(|q| q.is_zero()) {
                0
            } else {
                1
            }
        }
    };
    let whole_dom = dom.is_some_and(is_whole);
    let whole_cod = cod.is_some_and(is_whole);
    if rank == n {
        out.set(INJECTIVE, BY_RANK);
        if whole_dom {
            out.set(SURJECTIVE, BY_RANK);
        }
        return;
    }
    if !(whole_dom && whole_cod) {
        return;
    }
    // ✗ の証拠: 核の向き k で 0 と k が同じ点 0 に写る（単射）。像に入らない点（像の直線の法線の向き。全射）
    let (kernel, missing): (Vec<f64>, Vec<f64>) = match (n, rank) {
        (1, _) => (vec![1.0], vec![1.0]),
        (_, 0) => (vec![1.0, 0.0], vec![1.0, 0.0]),
        _ => {
            // 0 でない行 (p, q) に垂直な (−q, p) が核。0 でない列 (c₀, c₁) に垂直な (−c₁, c₀) は像に入らない
            let row = m.iter().find(|row| row.iter().any(|q| !q.is_zero())).map(|row| (f(&row[0]), f(&row[1]))).unwrap_or((1.0, 0.0));
            let col = (0..2).map(|j| (f(&m[0][j]), f(&m[1][j]))).find(|c| c.0 != 0.0 || c.1 != 0.0).unwrap_or((1.0, 0.0));
            (vec![-row.1, row.0], vec![-col.1, col.0])
        }
    };
    let mut w = [0.0; 6];
    // 単射の証拠の並び [b, a₁, a₂]: b = 0、a₁ = 0、a₂ = 核の向き
    w[2 * n..3 * n].copy_from_slice(&kernel);
    out.verdicts[INJECTIVE] = Some(Verdict { grade: Grade::Refuted, reason: BY_RANK, witness: w });
    let mut w = [0.0; 6];
    w[..n].copy_from_slice(&missing);
    out.verdicts[SURJECTIVE] = Some(Verdict { grade: Grade::Refuted, reason: BY_RANK, witness: w });
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sym(s: &str) -> Term {
        Term::Sym(s.into())
    }

    #[test]
    fn canonical_forms() {
        let (x, y) = (sym("x"), sym("y"));
        let d1 = add(vec![x.clone(), neg(y.clone())]);
        let d2 = add(vec![y.clone(), neg(x.clone())]);
        // |x − y| − |y − x| = 0
        assert!(zero(&add(vec![call(Func::Abs, vec![d1.clone()]), neg(call(Func::Abs, vec![d2.clone()]))])));
        // sin(π(x − y)) + sin(π(y − x)) = 0
        let pi = Term::Atom(crate::exact::term::Atom::Pi);
        let s1 = call(Func::Sin, vec![mul(vec![pi.clone(), d1.clone()])]);
        let s2 = call(Func::Sin, vec![mul(vec![pi, d2.clone()])]);
        assert!(zero(&add(vec![s1.clone(), s2])));
        // (x − y)² − (y − x)² = 0、(x + y)² − x² − 2xy − y² = 0
        assert!(zero(&add(vec![pow(d1.clone(), Term::int(2)), neg(pow(d2, Term::int(2)))])));
        let s = add(vec![x.clone(), y.clone()]);
        let two_xy = mul(vec![Term::int(2), x.clone(), y.clone()]);
        assert!(zero(&add(vec![pow(s, Term::int(2)), neg(pow(x.clone(), Term::int(2))), neg(two_xy), neg(pow(y.clone(), Term::int(2)))])));
        // x − y は 0 でない・sin(π(x − y)) は 0 でない
        assert!(!zero(&d1));
        assert!(!zero(&s1));
    }

    #[test]
    fn totality() {
        let ps = Params::new();
        let vars = vec!["x".to_string(), "y".to_string()];
        let e = |s: &str| crate::parser::parse(s).unwrap();
        assert!(total(&e("abs(x-y)-1"), &vars, &ps));
        assert!(total(&e("floor(x)+sin(y)^(2)+2^x"), &vars, &ps));
        assert!(total(&e("x/2"), &vars, &ps));
        assert!(!total(&e("1/x"), &vars, &ps));
        assert!(!total(&e("ln(x)"), &vars, &ps));
        assert!(!total(&e("x^(0.5)"), &vars, &ps));
        assert!(!total(&e("sqrt(x)"), &vars, &ps));
        assert!(!total(&e("x/0"), &vars, &ps));
    }
}
