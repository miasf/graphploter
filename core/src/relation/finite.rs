//! 有限集合の数え上げと、全部の組を調べる厳密な判定（`docs/plan-relations.md` の FN0。文書 13）。
//!
//! 台が要素を並べた有限集合（`A = ⦃1, 2, …, 12⦄`・`A × A`）の関係は、全部の組を調べられる。
//! - 要素が全部整数で、条件の式が `+ − ×`・`mod`・`floor`・`ceil`・`abs`・小さな整数の累乗だけなら、左辺と右辺を f64 でそのまま比べる
//!   （値が 2⁵⁰ より小さい整数なので丸めが無く、正確）
//! - そうでなければ RL5 の 3 値の所属（[`super::judge::Indicator`]）。境目の組がある性質は ✓ にしない（判定できない）
//!
//! 要素が 128 個を超える台は、要素の一部を標本にして調べる（[`sampled`]。#287。台の要素の上だけで、実数の上を走査しない。
//! 前は RL5 の標本に回していたが、RL5 は台の所属を選言標準形にするので、要素が 16 個を超えると全部「判定できない」になった）

use std::collections::HashMap;
use std::rc::Rc;

use crate::eval::{Params, Program};
use crate::functions::Func;
use crate::logic::{Lit, Op};
use crate::parser::{BinOp, Expr, Formula, SetE};

use super::judge::{Grade, Report, Tri, Verdict};
use super::{Declared, Relation, Side};

/// 数え上げる要素の数の上限
pub const MAX_ELEMENTS: usize = 4096;
/// 全部の組を調べる台の要素の数の上限（推移律は n³ 組）
pub const FULL: usize = 128;
/// 正確に比べる要素の大きさの上限（2²⁰）と、値の大きさの上限（2⁵⁰）
const EXACT_INPUT: f64 = 1_048_576.0;
const EXACT_VALUE: f64 = 1_125_899_906_842_624.0;

/// 要素を並べられる集合なら、その一覧（要素ごとに座標の並び。同じ要素は 1 つにする。4096 個まで）。
/// 名前の集合（波括弧の並びで定義した名前を含む）・直積・和・共通部分・差・対称差を開く。パラメータは今の値を入れる。数でない要素があれば None
pub fn enumerate(set: &SetE, params: &Params) -> Option<Vec<Vec<f64>>> {
    let out = enumerate_at(set, params, 0)?;
    let k = out.first().map_or(0, Vec::len);
    out.iter().all(|e| e.len() == k).then_some(out)
}

fn enumerate_at(set: &SetE, params: &Params, depth: usize) -> Option<Vec<Vec<f64>>> {
    if depth > 8 {
        return None;
    }
    let list = match set {
        SetE::Finite(items) => items
            .iter()
            .map(|it| match it {
                Expr::Tuple(c) => c.iter().map(|e| number(e, params)).collect(),
                e => number(e, params).map(|v| vec![v]),
            })
            .collect::<Option<Vec<_>>>()?,
        SetE::Named(n) => enumerate_at(&crate::expand::set_def(n)?, params, depth + 1)?,
        SetE::Product(parts) => {
            let mut acc: Vec<Vec<f64>> = vec![Vec::new()];
            for p in parts {
                let e = enumerate_at(p, params, depth + 1)?;
                if acc.len().saturating_mul(e.len()) > MAX_ELEMENTS {
                    return None;
                }
                acc = acc.iter().flat_map(|a| e.iter().map(move |b| a.iter().chain(b).copied().collect())).collect();
            }
            acc
        }
        SetE::Union(a, b) => {
            let mut x = enumerate_at(a, params, depth + 1)?;
            x.extend(enumerate_at(b, params, depth + 1)?);
            x
        }
        SetE::Inter(a, b) | SetE::Diff(a, b) => {
            let (x, y) = (enumerate_at(a, params, depth + 1)?, enumerate_at(b, params, depth + 1)?);
            let keep = matches!(set, SetE::Inter(..));
            x.into_iter().filter(|e| y.contains(e) == keep).collect()
        }
        SetE::SymDiff(a, b) => {
            let (x, y) = (enumerate_at(a, params, depth + 1)?, enumerate_at(b, params, depth + 1)?);
            let only = |p: &[Vec<f64>], q: &[Vec<f64>]| p.iter().filter(|e| !q.contains(e)).cloned().collect::<Vec<_>>();
            [only(&x, &y), only(&y, &x)].concat()
        }
        SetE::Empty => Vec::new(),
        _ => return None,
    };
    let mut out: Vec<Vec<f64>> = Vec::new();
    for e in list {
        if !out.contains(&e) {
            out.push(e);
        }
    }
    (out.len() <= MAX_ELEMENTS).then_some(out)
}

/// 数とパラメータだけの式の値（有限でなければ None）。展開の注記は行の説明に残さない
fn number(e: &Expr, params: &Params) -> Option<f64> {
    let saved = crate::expand::begin_watch();
    let v = crate::expand::expand(e, params).ok().and_then(|x| crate::expand::numbers(&[x], params)).and_then(|v| v.first().copied());
    crate::expand::end_watch(saved);
    v.filter(|x| x.is_finite())
}

/// 式が整数の上で f64 のまま正確に計算できる形か（変数は `vars` だけ。`+ − ×`・mod・floor・ceil・abs・0〜3 乗。割り算は floor・ceil の中だけ）
fn integral(e: &Expr, vars: &[String]) -> bool {
    match e {
        Expr::Num(v) => v.fract() == 0.0 && v.abs() <= EXACT_INPUT,
        Expr::Var(n) => vars.contains(n),
        Expr::Neg(a) => integral(a, vars),
        Expr::Bin(BinOp::Add | BinOp::Sub | BinOp::Mul, a, b) => integral(a, vars) && integral(b, vars),
        Expr::Bin(BinOp::Pow, a, b) => integral(a, vars) && matches!(**b, Expr::Num(k) if k.fract() == 0.0 && (0.0..=3.0).contains(&k)),
        // 整数どうしの割り算は、床・天井の中だけ（|a|, |b| ≤ 2²⁰ なら fl(a / b) の床・天井は正確な商の床・天井と同じ）
        Expr::Call(Func::Floor | Func::Ceil, args) if matches!(args.as_slice(), [Expr::Bin(BinOp::Div, ..)]) => match &args[0] {
            Expr::Bin(BinOp::Div, a, b) => integral(a, vars) && integral(b, vars),
            _ => false,
        },
        Expr::Call(Func::Mod | Func::Floor | Func::Ceil | Func::Abs, args) => args.iter().all(|a| integral(a, vars)),
        // 素数か（値は 0 か 1）・最大公約数・最小公倍数・φ 関数（#381。前は 3 値の所属へ回り、素数でない点が「境目」になった）。
        // 値からは引数の丸めが分からないので、引数が途中も含めて正確な大きさに収まる式だけ
        Expr::Call(Func::IsPrime | Func::Gcd | Func::Lcm | Func::Totient | Func::Moebius | Func::PrimeOmega | Func::PrimeBigOmega, args) => {
            args.iter().all(|a| integral(a, vars) && largest(a) <= EXACT_VALUE)
        }
        _ => false,
    }
}

/// 整数の変数（|v| ≤ [`EXACT_INPUT`]）で、途中の値も含めて f64 のまま正確に計算できる式か（文書 25 の FV5 の表）
pub(crate) fn exact_in_f64(e: &Expr, vars: &[String]) -> bool {
    integral(e, vars) && largest(e) <= EXACT_VALUE
}

/// [`integral`] な式の、途中の値も含めた絶対値の上限（変数は |v| ≤ [`EXACT_INPUT`]）
fn largest(e: &Expr) -> f64 {
    match e {
        Expr::Num(v) => v.abs(),
        Expr::Var(_) => EXACT_INPUT,
        Expr::Neg(a) => largest(a),
        Expr::Bin(BinOp::Add | BinOp::Sub, a, b) => largest(a) + largest(b),
        Expr::Bin(BinOp::Mul, a, b) => largest(a).max(1.0) * largest(b).max(1.0),
        Expr::Bin(BinOp::Pow, a, b) => match **b {
            Expr::Num(k) => largest(a).max(1.0).powf(k),
            _ => f64::INFINITY,
        },
        // 商の床・天井の途中は割られる数まで
        Expr::Bin(BinOp::Div, a, b) => largest(a).max(largest(b)),
        // 最小公倍数だけは引数の積まで大きくなる
        Expr::Call(Func::Lcm, args) => args.iter().map(|a| largest(a).max(1.0)).product(),
        Expr::Call(_, args) => args.iter().map(largest).fold(1.0, f64::max),
        _ => f64::INFINITY,
    }
}

/// 点ごとの所属（点は左右の変数の値を並べたもの）。正確に比べられる組は正確に、ほかは 3 値の所属
pub fn classify(r: &Relation, params: &Params, pts: &[Vec<f64>], scale: f64) -> Vec<Tri> {
    let m = Membership::new(r, params, scale);
    let nv = m.nv;
    let cols: Vec<Vec<f64>> = (0..nv).map(|k| pts.iter().map(|p| p.get(k).copied().unwrap_or(0.0)).collect()).collect();
    let inputs: Vec<&[f64]> = cols.iter().map(Vec::as_slice).collect();
    let mut out = m.classify_cols(&inputs);
    // 座標の数が合わない点は境目（3 値の所属も境目を返す）
    for (cell, p) in out.iter_mut().zip(pts) {
        if p.len() != nv {
            *cell = Tri::Edge;
        }
    }
    out
}

/// 点ごとの所属を求める道具（式の準備は 1 回だけ。全数の判定・標本の判定（#287）・描く点で使う）。
/// 正確に比べられる点は正確に、ほかは 3 値の所属（台を外した関係の [`super::judge::Indicator`]。要るときに 1 回だけ作る）
struct Membership<'a> {
    nv: usize,
    exact: Option<Exact>,
    bare: Relation,
    params: &'a Params,
    scale: f64,
    ind: std::cell::OnceCell<Option<super::judge::Indicator>>,
}

impl<'a> Membership<'a> {
    fn new(r: &Relation, params: &'a Params, scale: f64) -> Membership<'a> {
        let vars: Vec<String> = r.left.vars.iter().chain(&r.right.vars).cloned().collect();
        // 3 値の所属（台は数え上げた要素なので、条件だけで調べる）
        let bare = Relation {
            name: r.name.clone(),
            left: Side { vars: r.left.vars.clone(), set: None },
            right: Side { vars: r.right.vars.clone(), set: None },
            cond: r.cond.clone(),
            declared: r.declared,
        };
        Membership { nv: vars.len(), exact: Exact::new(&r.cond, &vars, params), bare, params, scale, ind: std::cell::OnceCell::new() }
    }

    /// 点の並びの所属。`cols` は座標ごとの列（左右の変数の順。列の長さが点の数）
    fn classify_cols(&self, cols: &[&[f64]]) -> Vec<Tri> {
        let n = cols.first().map_or(0, |c| c.len());
        if cols.len() != self.nv {
            return vec![Tri::Edge; n];
        }
        let mut out: Vec<Option<Tri>> = self.exact.as_ref().map_or_else(|| vec![None; n], |e| e.cells(cols, n));
        if out.iter().any(Option::is_none) {
            let ind = self.ind.get_or_init(|| super::judge::Indicator::of(&self.bare, self.params).ok().map(|i| i.with_scale(self.scale)));
            let h = self.bare.left.vars.len();
            let mut p = vec![0.0; self.nv];
            for (k, cell) in out.iter_mut().enumerate() {
                if cell.is_none() {
                    for (v, c) in p.iter_mut().zip(cols) {
                        *v = c[k];
                    }
                    *cell = Some(ind.as_ref().map_or(Tri::Edge, |i| i.test(&p[..h], &p[h..])));
                }
            }
        }
        out.into_iter().map(|c| c.unwrap_or(Tri::Edge)).collect()
    }
}

/// 条件を正確に比べる形（選言標準形の原子ごとの左辺・右辺）
pub(crate) struct Exact {
    lits: Vec<(Op, Program, Program)>,
    clauses: Vec<Vec<usize>>,
}

impl Exact {
    /// 条件の形が正確に計算できなければ None
    pub(crate) fn new(cond: &Formula, vars: &[String], params: &Params) -> Option<Exact> {
        let f = crate::expand::expand_big(cond, params).ok()?;
        let normal = crate::logic::clauses(&f, vars, &crate::expand::set_def).ok()?;
        let names: Vec<&str> = vars.iter().map(String::as_str).collect();
        let mut lits: Vec<(Op, Program, Program)> = Vec::new();
        let mut found: Vec<Lit> = Vec::new();
        let mut clauses: Vec<Vec<usize>> = Vec::new();
        for clause in normal {
            let mut idx = Vec::new();
            for lit in clause {
                let k = match found.iter().position(|l| *l == lit) {
                    Some(k) => k,
                    None => {
                        let saved = crate::expand::begin_watch();
                        let sides = crate::expand::expand(&lit.l, params).and_then(|l| Ok((l, crate::expand::expand(&lit.r, params)?)));
                        let approx = crate::expand::end_watch(saved);
                        let (l, r) = sides.ok()?;
                        if approx || !integral(&l, vars) || !integral(&r, vars) {
                            return None;
                        }
                        let (pl, pr) = (Program::compile_with(&l, &names, params).ok()?, Program::compile_with(&r, &names, params).ok()?);
                        crate::expand::note_params(pl.used_params());
                        crate::expand::note_params(pr.used_params());
                        lits.push((lit.op, pl, pr));
                        found.push(lit);
                        found.len() - 1
                    }
                };
                idx.push(k);
            }
            clauses.push(idx);
        }
        Some(Exact { lits, clauses })
    }

    /// 点ごとの所属（比べられない点は None）。`cols` は座標ごとの列（長さ n）
    pub(crate) fn cells(&self, cols: &[&[f64]], n: usize) -> Vec<Option<Tri>> {
        let whole = |v: f64, limit: f64| v.fract() == 0.0 && v.abs() <= limit;
        let ok_point: Vec<bool> = (0..n).map(|k| cols.iter().all(|c| whole(c[k], EXACT_INPUT))).collect();
        // 原子ごとに、点ごとの真偽（値が正確でなければ None）
        let mut truth: Vec<Vec<Option<bool>>> = Vec::with_capacity(self.lits.len());
        let (mut a, mut b) = (vec![0.0; n], vec![0.0; n]);
        for (op, pl, pr) in &self.lits {
            pl.eval_batch_real(cols, &mut a);
            pr.eval_batch_real(cols, &mut b);
            truth.push(
                a.iter()
                    .zip(&b)
                    .map(|(&x, &y)| {
                        (whole(x, EXACT_VALUE) && whole(y, EXACT_VALUE)).then(|| match op {
                            Op::Lt => x < y,
                            Op::Le => x <= y,
                            Op::Eq => x == y,
                            Op::Ne => x != y,
                        })
                    })
                    .collect(),
            );
        }
        (0..n)
            .map(|k| {
                if !ok_point[k] {
                    return None;
                }
                let mut any = false;
                for c in &self.clauses {
                    let mut all = true;
                    for &a in c {
                        match truth[a][k] {
                            None => return None,
                            Some(false) => all = false,
                            Some(true) => {}
                        }
                    }
                    any |= all;
                }
                Some(if any { Tri::In } else { Tri::Out })
            })
            .collect()
    }
}

/// 範囲の長さ（3 値の所属の距離のしきい値。要素の座標の幅、無ければ 1）
fn spread(lists: &[&[Vec<f64>]]) -> f64 {
    let all = lists.iter().flat_map(|l| l.iter().flatten().copied());
    let (lo, hi) = all.fold((f64::INFINITY, f64::NEG_INFINITY), |(a, b), v| (a.min(v), b.max(v)));
    if hi > lo { hi - lo } else { 1.0 }
}

/// 全称の主張 1 つの集計（反例・判定できない例）
#[derive(Default)]
struct Acc {
    refuted: Option<[f64; 6]>,
    unknown: bool,
    /// 決まった例の数（標本の判定の「反例なし」に使う）
    checked: usize,
}

impl Acc {
    /// 例 1 つ: Some(true) 成り立つ・Some(false) 反例・None 決まらない
    fn see(&mut self, v: Option<bool>, witness: &dyn Fn() -> [f64; 6]) {
        if v.is_some() {
            self.checked += 1;
        }
        match v {
            Some(true) => {}
            Some(false) => {
                if self.refuted.is_none() {
                    self.refuted = Some(witness());
                }
            }
            None => self.unknown = true,
        }
    }
    fn done(&self) -> bool {
        self.refuted.is_some()
    }
    fn verdict(&self) -> Verdict {
        match self.refuted {
            Some(w) => Verdict { grade: Grade::Refuted, reason: 0, witness: w },
            None if self.unknown => Verdict { grade: Grade::Unknown, reason: 0, witness: [0.0; 6] },
            None => Verdict { grade: Grade::Proved, reason: 1, witness: [0.0; 6] },
        }
    }
    /// 標本の判定（一部の要素だけを調べた）: 反例があれば ✗、決まった例があれば「反例なし」、なければ判定できない
    fn sampled_verdict(&self) -> Verdict {
        match self.refuted {
            Some(w) => Verdict { grade: Grade::Refuted, reason: 0, witness: w },
            None if self.checked > 0 => Verdict { grade: Grade::NoCounterexample, reason: 0, witness: [0.0; 6] },
            None => Verdict { grade: Grade::Unknown, reason: 0, witness: [0.0; 6] },
        }
    }
}

fn and(a: Tri, b: Tri) -> Tri {
    match (a, b) {
        (Tri::Out, _) | (_, Tri::Out) => Tri::Out,
        (Tri::In, Tri::In) => Tri::In,
        _ => Tri::Edge,
    }
}

fn or(a: Tri, b: Tri) -> Tri {
    match (a, b) {
        (Tri::In, _) | (_, Tri::In) => Tri::In,
        (Tri::Out, Tri::Out) => Tri::Out,
        _ => Tri::Edge,
    }
}

fn not(t: Tri) -> Tri {
    match t {
        Tri::In => Tri::Out,
        Tri::Out => Tri::In,
        Tri::Edge => Tri::Edge,
    }
}

fn truth(t: Tri) -> Option<bool> {
    match t {
        Tri::In => Some(true),
        Tri::Out => Some(false),
        Tri::Edge => None,
    }
}

/// 証拠の並び（要素の座標をつなげて 6 個まで）
fn witness(parts: &[&[f64]]) -> [f64; 6] {
    let mut out = [0.0; 6];
    for (o, v) in out.iter_mut().zip(parts.iter().flat_map(|p| p.iter())) {
        *o = *v;
    }
    out
}

/// 台が有限集合（左右とも書かれていて、数え上げられる）の関係を、要素が 128 個までなら全部の組を調べて判定する。当てはまらなければ None。
/// 格は「✓（全数。理由 1）」「✗（反例）」「判定できない（境目の組がある）」だけ。存在の主張（0 各 x に y・3 全射）も、
/// 全部の相手を調べたので「見つからない」でなく ✗。証拠の並びは [`super::judge::judge`] と同じ。
///
/// 要素が 128 個を超える台（4096 個まで数え上げられるもの）は、要素の一部を標本にして調べる（[`sampled`]。#287。`budget_ms` は時間の上限）
pub fn judge(r: &Relation, params: &Params, budget_ms: f64) -> Option<Report> {
    let (ls, rs) = (r.left.set.as_ref()?, r.right.set.as_ref()?);
    let left = enumerate(ls, params)?;
    let same = r.left.set == r.right.set;
    let right = if same { left.clone() } else { enumerate(rs, params)? };
    if left.is_empty() || right.is_empty() {
        return None;
    }
    if left.iter().any(|e| e.len() != r.left.vars.len()) || right.iter().any(|e| e.len() != r.right.vars.len()) {
        return None;
    }
    if left.len() > FULL || right.len() > FULL {
        return Some(sampled(r, params, &left, &right, same, budget_ms));
    }
    let (nl, nr) = (left.len(), right.len());
    let pts: Vec<Vec<f64>> = left.iter().flat_map(|a| right.iter().map(move |b| a.iter().chain(b).copied().collect())).collect();
    let m = classify(r, params, &pts, spread(&[&left, &right]));
    let at = |i: usize, j: usize| m[i * nr + j];
    let range = |l: &[Vec<f64>]| l.iter().map(|e| e[0]).fold((f64::INFINITY, f64::NEG_INFINITY), |(a, b), v| (a.min(v), b.max(v)));
    let mut acc: [Acc; 10] = Default::default();
    use super::judge::{ANTISYMMETRIC, AT_MOST_ONE, COMPLETE, EACH_HAS, INJECTIVE, IRREFLEXIVE, REFLEXIVE, SURJECTIVE, SYMMETRIC, TRANSITIVE};
    // 0・1: 行ごと（各 a に b がある・b は 1 つまで）
    for (i, a) in left.iter().enumerate() {
        let row: Vec<Tri> = (0..nr).map(|j| at(i, j)).collect();
        let ins: Vec<usize> = (0..nr).filter(|&j| row[j] == Tri::In).collect();
        let edges = row.iter().filter(|t| **t == Tri::Edge).count();
        let has = if !ins.is_empty() { Some(true) } else if edges == 0 { Some(false) } else { None };
        acc[EACH_HAS].see(has, &|| witness(&[a]));
        let one = if ins.len() >= 2 { Some(false) } else if ins.len() + edges >= 2 { None } else { Some(true) };
        acc[AT_MOST_ONE].see(one, &|| witness(&[a, &right[ins[0]], &right[ins[1]]]));
    }
    // 2・3: 列ごと（単射・全射）
    for (j, b) in right.iter().enumerate() {
        let col: Vec<Tri> = (0..nl).map(|i| at(i, j)).collect();
        let ins: Vec<usize> = (0..nl).filter(|&i| col[i] == Tri::In).collect();
        let edges = col.iter().filter(|t| **t == Tri::Edge).count();
        let one = if ins.len() >= 2 { Some(false) } else if ins.len() + edges >= 2 { None } else { Some(true) };
        acc[INJECTIVE].see(one, &|| witness(&[b, &left[ins[0]], &left[ins[1]]]));
        let has = if !ins.is_empty() { Some(true) } else if edges == 0 { Some(false) } else { None };
        acc[SURJECTIVE].see(has, &|| witness(&[b]));
    }
    if same {
        let n = nl;
        let e = |i: usize| left[i].as_slice();
        for i in 0..n {
            acc[REFLEXIVE].see(truth(at(i, i)), &|| witness(&[e(i)]));
            acc[IRREFLEXIVE].see(truth(at(i, i)).map(|v| !v), &|| witness(&[e(i)]));
        }
        for i in 0..n {
            for j in 0..n {
                // 対称律 a R b ⇒ b R a
                if !acc[SYMMETRIC].done() {
                    acc[SYMMETRIC].see(truth(or(not(at(i, j)), at(j, i))), &|| witness(&[e(i), e(j)]));
                }
                // 反対称律 a ≠ b ⇒ ¬(a R b ∧ b R a)
                if i != j && !acc[ANTISYMMETRIC].done() {
                    acc[ANTISYMMETRIC].see(truth(not(and(at(i, j), at(j, i)))), &|| witness(&[e(i), e(j)]));
                }
            }
        }
        // 完全律: 違う 2 点を先に、a = b も
        for diagonal in [false, true] {
            for i in 0..n {
                for j in 0..n {
                    if (i == j) == diagonal && !acc[COMPLETE].done() {
                        acc[COMPLETE].see(truth(or(at(i, j), at(j, i))), &|| witness(&[e(i), e(j)]));
                    }
                }
            }
        }
        // 推移律 a R b ∧ b R c ⇒ a R c（n³ 組）
        'outer: for i in 0..n {
            for j in 0..n {
                let ab = at(i, j);
                if ab == Tri::Out {
                    continue;
                }
                for k in 0..n {
                    let p = and(ab, at(j, k));
                    if p == Tri::Out {
                        continue;
                    }
                    acc[TRANSITIVE].see(truth(or(not(p), at(i, k))), &|| witness(&[e(i), e(j), e(k)]));
                    if acc[TRANSITIVE].done() {
                        break 'outer;
                    }
                }
            }
        }
    }
    let mut verdicts = [Verdict { grade: Grade::Unknown, reason: 0, witness: [0.0; 6] }; 10];
    for (k, a) in acc.iter().enumerate() {
        if same || k < REFLEXIVE {
            verdicts[k] = a.verdict();
        }
    }
    Some(Report { carrier: 2, range: range(&left), right_range: range(&right), samples: nl, planned: nl, pairs: nl * nr, verdicts, dims: (r.left.vars.len(), r.right.vars.len()), rejected: Vec::new() })
}

/// 標本の判定の台の種類（[`Report::carrier`]。0 実数・1 平面・2 有限の全数に続けて 3）
pub const SAMPLED: u8 = 3;
/// 要素が 128 個を超える台で、標本に選ぶ要素の数（RL5 の等分の標本と同じ 97）
const SAMPLE: usize = 97;
/// 推移律の中間の要素 b の数（RL5 と同じ 16。時間が足りなそうなら半分ずつ 2 まで減らす）
const MIDDLE: usize = 16;

/// 座標ごとの列（要素の並びを、座標 k の値の並び k 本にする）
fn columns(list: &[Vec<f64>], dim: usize) -> Vec<Vec<f64>> {
    (0..dim).map(|k| list.iter().map(|e| e[k]).collect()).collect()
}

/// 標本に選ぶ要素の番号（n 個から等間隔に `SAMPLE` 個。両端を含む）を、粗い所から並べる（時間で止まっても全体が粗く調べてある）
fn sample_order(n: usize) -> Vec<usize> {
    let s = n.min(SAMPLE);
    if s <= 1 {
        return (0..s).collect();
    }
    let pick = |k: usize| (k * (n - 1) + (s - 1) / 2) / (s - 1);
    let mut order: Vec<usize> = vec![0, s - 1];
    let mut taken = vec![false; s];
    taken[0] = true;
    taken[s - 1] = true;
    let mut step = (s - 1).next_power_of_two();
    while step >= 1 {
        for k in (0..s).step_by(step) {
            if !taken[k] {
                taken[k] = true;
                order.push(k);
            }
        }
        step /= 2;
    }
    order.into_iter().map(pick).collect()
}

/// 番号の並びから等間隔に `cap` 個（両端を含む）
fn spread_indices(list: &[usize], cap: usize) -> Vec<usize> {
    if list.len() <= cap.max(2) {
        return list.to_vec();
    }
    (0..cap).map(|k| list[k * (list.len() - 1) / (cap - 1)]).collect()
}

/// 要素が 128 個を超える有限の台の判定（#287）。要素の一部（等間隔に 97 個）を標本にし、相手は台の要素の全部を調べる
/// （実数の上を走査しない。所属は全数と同じ [`Membership`] で、整数の式なら正確）。
///
/// - 反射律・非反射律: 対角は n 個なので全部を調べる（✓ は全数。理由 1）
/// - 各 x に y・y は 1 つまで: 標本の a ごとに、行 χ(a, ·) の全部。単射・全射: 標本の b ごとに、列 χ(·, b) の全部。
///   相手が無いのは全部の相手を調べた確かな ✗（全数の判定と同じ）
/// - 対称律・反対称律・完全: 標本の a と、台の全部の b（(a, b) と (b, a) の両方）
/// - 推移律: 標本の a、F(a) から等間隔に 16 個の b、F(b) の全部の c で χ(a, c)
///
/// ✗ は確かな反例（境目の組は使わない）。標本で反例が無ければ「反例なし」（格 3。証明ではない）
fn sampled(r: &Relation, params: &Params, left: &[Vec<f64>], right: &[Vec<f64>], same: bool, budget_ms: f64) -> Report {
    use super::judge::{ANTISYMMETRIC, AT_MOST_ONE, COMPLETE, EACH_HAS, INJECTIVE, IRREFLEXIVE, REFLEXIVE, SURJECTIVE, SYMMETRIC, TRANSITIVE};
    let start = crate::timing::now_ms();
    let elapsed = || crate::timing::now_ms() - start;
    let (nl, nr) = (left.len(), right.len());
    let (hl, hr) = (r.left.vars.len(), r.right.vars.len());
    let m = Membership::new(r, params, spread(&[left, right]));
    let (lcols, rcols) = (columns(left, hl), columns(right, hr));
    // 行 χ(left[i], ·)（右の全部）と列 χ(·, right[j])（左の全部）
    let row = |i: usize| -> Vec<Tri> {
        let fixed: Vec<Vec<f64>> = left[i].iter().map(|&v| vec![v; nr]).collect();
        let cols: Vec<&[f64]> = fixed.iter().chain(&rcols).map(Vec::as_slice).collect();
        m.classify_cols(&cols)
    };
    let col = |j: usize| -> Vec<Tri> {
        let fixed: Vec<Vec<f64>> = right[j].iter().map(|&v| vec![v; nl]).collect();
        let cols: Vec<&[f64]> = lcols.iter().chain(&fixed).map(Vec::as_slice).collect();
        m.classify_cols(&cols)
    };
    let range = |l: &[Vec<f64>]| l.iter().map(|e| e[0]).fold((f64::INFINITY, f64::NEG_INFINITY), |(a, b), v| (a.min(v), b.max(v)));
    let mut acc: [Acc; 10] = Default::default();
    let mut pairs = 0usize;
    // 列の判定（単射・全射）: 列 χ(·, b) の全部
    let see_column = |acc: &mut [Acc; 10], b: &[f64], c: &[Tri]| {
        let ins: Vec<usize> = (0..nl).filter(|&i| c[i] == Tri::In).collect();
        let edges = c.iter().filter(|t| **t == Tri::Edge).count();
        let one = if ins.len() >= 2 { Some(false) } else if ins.len() + edges >= 2 { None } else { Some(true) };
        acc[INJECTIVE].see(one, &|| witness(&[b, &left[ins[0]], &left[ins[1]]]));
        let has = if !ins.is_empty() { Some(true) } else if edges == 0 { Some(false) } else { None };
        acc[SURJECTIVE].see(has, &|| witness(&[b]));
    };
    // 対角（反射律・非反射律は全部の要素）
    let diagonal: Vec<Tri> = if same {
        let cols: Vec<&[f64]> = lcols.iter().chain(&lcols).map(Vec::as_slice).collect();
        let d = m.classify_cols(&cols);
        pairs += nl;
        for (i, t) in d.iter().enumerate() {
            acc[REFLEXIVE].see(truth(*t), &|| witness(&[&left[i]]));
            acc[IRREFLEXIVE].see(truth(*t).map(|v| !v), &|| witness(&[&left[i]]));
        }
        d
    } else {
        Vec::new()
    };
    let ls = sample_order(nl);
    let rs = if same { Vec::new() } else { sample_order(nr) };
    let mut rows: HashMap<usize, Rc<Vec<Tri>>> = HashMap::new();
    let mut cap = MIDDLE;
    let mut done = 0;
    for k in 0..ls.len().max(rs.len()) {
        if elapsed() > budget_ms {
            break;
        }
        if let Some(&i) = ls.get(k) {
            let a = left[i].as_slice();
            let ra = rows.entry(i).or_insert_with(|| Rc::new(row(i))).clone();
            pairs += nr;
            // 0・1: 行の全部（各 a に b がある・b は 1 つまで）
            let ins: Vec<usize> = (0..nr).filter(|&j| ra[j] == Tri::In).collect();
            let edges = ra.iter().filter(|t| **t == Tri::Edge).count();
            let has = if !ins.is_empty() { Some(true) } else if edges == 0 { Some(false) } else { None };
            acc[EACH_HAS].see(has, &|| witness(&[a]));
            let one = if ins.len() >= 2 { Some(false) } else if ins.len() + edges >= 2 { None } else { Some(true) };
            acc[AT_MOST_ONE].see(one, &|| witness(&[a, &right[ins[0]], &right[ins[1]]]));
            if same {
                // 列 χ(·, a)（a は右の要素でもある）: 単射・全射と、(b, a) の向き
                let ca = col(i);
                pairs += nl;
                see_column(&mut acc, a, &ca);
                let e = |j: usize| left[j].as_slice();
                for j in (0..nl).filter(|&j| j != i) {
                    // 対称律 a R b ⇒ b R a と b R a ⇒ a R b
                    if !acc[SYMMETRIC].done() {
                        acc[SYMMETRIC].see(truth(or(not(ra[j]), ca[j])), &|| witness(&[a, e(j)]));
                        acc[SYMMETRIC].see(truth(or(not(ca[j]), ra[j])), &|| witness(&[e(j), a]));
                    }
                    // 反対称律 a ≠ b ⇒ ¬(a R b ∧ b R a)
                    if !acc[ANTISYMMETRIC].done() {
                        acc[ANTISYMMETRIC].see(truth(not(and(ra[j], ca[j]))), &|| witness(&[a, e(j)]));
                    }
                    // 完全（違う 2 点。a = b は最後に対角で）
                    if !acc[COMPLETE].done() {
                        acc[COMPLETE].see(truth(or(ra[j], ca[j])), &|| witness(&[a, e(j)]));
                    }
                }
                // 8: 推移律（b ∈ F(a) から等間隔に、c ∈ F(b) の全部で a R c）
                if !acc[TRANSITIVE].done() {
                    'chain: for b in spread_indices(&ins, cap) {
                        let rb = rows.entry(b).or_insert_with(|| Rc::new(row(b))).clone();
                        pairs += nr;
                        for c in (0..nr).filter(|&c| rb[c] == Tri::In) {
                            acc[TRANSITIVE].see(truth(ra[c]), &|| witness(&[a, e(b), e(c)]));
                            if acc[TRANSITIVE].done() {
                                break 'chain;
                            }
                        }
                    }
                }
            }
            done = k + 1;
            // 時間が足りなそうなら、推移律の中間の要素を減らす（半分ずつ 2 まで）
            let now = elapsed();
            if now / done as f64 * (ls.len() - done) as f64 > budget_ms - now {
                cap = (cap / 2).max(2);
            }
        }
        if let Some(&j) = rs.get(k) {
            let cb = col(j);
            pairs += nl;
            see_column(&mut acc, &right[j], &cb);
        }
    }
    // 完全の a = b（対角の全部）
    if same && !acc[COMPLETE].done() {
        for (i, t) in diagonal.iter().enumerate() {
            acc[COMPLETE].see(truth(*t), &|| witness(&[&left[i], &left[i]]));
            if acc[COMPLETE].done() {
                break;
            }
        }
    }
    let mut verdicts = [Verdict { grade: Grade::Unknown, reason: 0, witness: [0.0; 6] }; 10];
    for (k, a) in acc.iter().enumerate() {
        if k == REFLEXIVE || k == IRREFLEXIVE {
            if same {
                verdicts[k] = a.verdict();
            }
        } else if same || k < REFLEXIVE {
            verdicts[k] = a.sampled_verdict();
        }
    }
    Report { carrier: SAMPLED, range: range(left), right_range: range(right), samples: done, planned: ls.len(), pairs, verdicts, dims: (hl, hr), rejected: Vec::new() }
}

/// 台が有限集合の集合の定義 `⦃(a, b) ∣ ((a, b) ∈ A × A) ∧ 条件⦄`（点が違う変数 2 つか 3 つの組）の、関係に入る点（FN0 の「描く」）。
/// 台を数え上げられなければ None。
///
/// 台の直積 `A × A` は、因子ごとに数え上げてから組にする（直積をまとめて数え上げると 4096 個の上限に当たり、要素が 65 個からの台が
/// 描けなかった。#287 の申し送り）。点の数に上限は付けず、[`MEMBERS_BUDGET_MS`] を過ぎたらそこまでの点を返す（止まらない守り）
pub fn members(point: &Expr, cond: &Formula, params: &Params) -> Option<Members> {
    let Expr::Tuple(items) = point else { return None };
    let vars: Vec<String> = items
        .iter()
        .map(|e| match e {
            Expr::Var(v) => Some(v.clone()),
            _ => None,
        })
        .collect::<Option<_>>()?;
    if !(2..=3).contains(&vars.len()) || (1..vars.len()).any(|k| vars[..k].contains(&vars[k])) {
        return None;
    }
    // ∧ の入れ子はほどく（⇔ の定義 `(x, y) ∈ A × A ∧ 条件 1 ∧ 条件 2` は入れ子で届く。文書 13 の FN1）
    let mut parts: Vec<Formula> = Vec::new();
    super::conjuncts(cond, &mut parts);
    let (carrier, cond) = match parts.iter().position(|f| matches!(f, Formula::In(p, _) if p == point)) {
        Some(k) => {
            let Formula::In(_, carrier) = &parts[k] else { return None };
            let rest: Vec<Formula> = parts.iter().enumerate().filter(|(i, _)| *i != k).map(|(_, f)| f.clone()).collect();
            let cond = match rest.len() {
                0 => Formula::True,
                1 => rest.into_iter().next().unwrap_or(Formula::True),
                _ => Formula::And(rest),
            };
            (carrier.clone(), cond)
        }
        // 左右を別々に書いた台 `a ∈ A ∧ b ∈ B`（2 つ組だけ）
        None if vars.len() == 2 => match super::split_carrier(cond, point, 1) {
            (Some((a, b)), rest) => (SetE::Product(vec![a, b]), rest),
            _ => return None,
        },
        // 3 つ組の成分ごとの台 `p ∈ A ∧ q ∈ B ∧ r ∈ C`
        None => {
            let mut carriers = Vec::new();
            for v in &vars {
                let k = parts.iter().position(|f| matches!(f, Formula::In(Expr::Var(n), _) if n == v))?;
                let Formula::In(_, set) = parts.remove(k) else { return None };
                carriers.push(set);
            }
            (SetE::Product(carriers), if parts.is_empty() { Formula::True } else { Formula::And(parts) })
        }
    };
    // 要素に無い入力が条件で宣言されていれば（`c ∈ C`）、その値も動かす像集合の道（`set_image/discrete.rs`）へ
    let mut inputs = Vec::new();
    crate::set_image::declared_inputs(&cond, params, &mut inputs);
    if inputs.iter().any(|n| !vars.contains(n)) {
        return None;
    }
    let factors = factors(&carrier, params)?;
    // 値としての ∧・∨・⊕・¬ を使う条件は、要素から少しでも離れると値が無いので、分数で正確に調べる（文書 32 の BA1）
    if crate::value_logic::finite::uses_logic(&cond, params) {
        let total = factors.iter().fold(1usize, |acc, f| acc.saturating_mul(f.len()));
        let set = SetE::Builder { point: point.clone(), cond: Box::new(Formula::And(vec![Formula::In(point.clone(), carrier.clone()), cond.clone()])) };
        if let Some(inside) = crate::value_logic::finite::listed(&set, params) {
            return Some(Members { inside, edges: 0, checked: total, total, lists: factors.iter().flat_map(|f| (0..f.first().map_or(0, Vec::len)).map(|d| { let mut v: Vec<f64> = Vec::new(); f.iter().for_each(|e| if !v.contains(&e[d]) { v.push(e[d]) }); v }).collect::<Vec<_>>()).collect() });
        }
    }
    if factors.iter().any(Vec::is_empty) || factors.iter().map(|f| f[0].len()).sum::<usize>() != vars.len() {
        return None;
    }
    let r = Relation {
        name: String::new(),
        left: Side { vars: vars[..1].to_vec(), set: None },
        right: Side { vars: vars[1..].to_vec(), set: None },
        cond,
        declared: Declared::Set,
    };
    let lists: Vec<&[Vec<f64>]> = factors.iter().map(Vec::as_slice).collect();
    let m = Membership::new(&r, params, spread(&lists));
    let total = factors.iter().fold(1usize, |acc, f| acc.saturating_mul(f.len()));
    let start = crate::timing::now_ms();
    let (mut inside, mut edges, mut checked) = (Vec::new(), 0usize, 0usize);
    let mut cols: Vec<Vec<f64>> = vec![Vec::with_capacity(MEMBERS_CHUNK); vars.len()];
    while checked < total {
        if checked > 0 && crate::timing::now_ms() - start > MEMBERS_BUDGET_MS {
            break;
        }
        let end = total.min(checked + MEMBERS_CHUNK);
        for c in cols.iter_mut() {
            c.clear();
        }
        for k in checked..end {
            // 後ろの因子ほど速く回る（`enumerate` の直積と同じ順）
            let mut rest = k;
            let mut at = vars.len();
            for f in factors.iter().rev() {
                let e = &f[rest % f.len()];
                rest /= f.len();
                at -= e.len();
                for (d, v) in e.iter().enumerate() {
                    cols[at + d].push(*v);
                }
            }
        }
        let inputs: Vec<&[f64]> = cols.iter().map(Vec::as_slice).collect();
        for (i, t) in m.classify_cols(&inputs).into_iter().enumerate() {
            match t {
                Tri::In => inside.push(cols.iter().map(|c| c[i]).collect()),
                Tri::Edge => edges += 1,
                Tri::Out => {}
            }
        }
        checked = end;
    }
    // 境目が残ったら、要素を分数で正確に調べる（組どうしの等式 G(x,y)=(x,y) は、上の道では読めない。文書 32）
    if edges > 0 && checked == total {
        let set = SetE::Builder { point: point.clone(), cond: Box::new(Formula::And(vec![Formula::In(point.clone(), carrier.clone()), r.cond.clone()])) };
        if let Some(found) = crate::value_logic::finite::listed(&set, params) {
            (inside, edges) = (found, 0);
        }
    }
    // 座標ごとの、台に出てくる値（出てくる順。表の見出し。文書 25 の FV5）
    let mut lists: Vec<Vec<f64>> = Vec::new();
    for f in &factors {
        for d in 0..f[0].len() {
            let mut seen: Vec<f64> = Vec::new();
            f.iter().map(|e| e[d]).for_each(|v| {
                if !seen.contains(&v) {
                    seen.push(v);
                }
            });
            lists.push(seen);
        }
    }
    Some(Members { inside, edges, checked, total, lists })
}

/// [`members`] の結果
#[derive(Debug, Clone)]
pub struct Members {
    /// 関係に入る点
    pub inside: Vec<Vec<f64>>,
    /// 境目で決まらなかった点の数
    pub edges: usize,
    /// 調べた点の数（時間の上限で止めたら `total` より少ない）
    pub checked: usize,
    /// 台のすべての点の数
    pub total: usize,
    /// 座標ごとの、台に出てくる値（出てくる順）
    pub lists: Vec<Vec<f64>>,
}

/// [`members`] の時間の上限（ms）。過ぎたら、そこまでに調べた点を描く
pub const MEMBERS_BUDGET_MS: f64 = 3000.0;
/// [`members`] が 1 度に調べる点の数（時間の上限はこの区切りごとに見る）
const MEMBERS_CHUNK: usize = 1 << 14;

/// 台を直積の因子ごとに数え上げる（名前は開く。直積でなければ因子 1 つ）。因子ごとに 4096 個まで
fn factors(set: &SetE, params: &Params) -> Option<Vec<Vec<Vec<f64>>>> {
    let mut s = set.clone();
    for _ in 0..8 {
        match &s {
            SetE::Named(n) => s = crate::expand::set_def(n)?,
            _ => break,
        }
    }
    match &s {
        SetE::Product(parts) => parts.iter().map(|p| enumerate(p, params)).collect(),
        other => Some(vec![enumerate(other, params)?]),
    }
}
