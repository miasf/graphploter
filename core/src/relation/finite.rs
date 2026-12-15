//! 有限集合の数え上げと、全部の組を調べる厳密な判定（`docs/plan-relations.md` の FN0。文書 13）。
//!
//! 台が要素を並べた有限集合（`A = ⦃1, 2, …, 12⦄`・`A × A`）の関係は、全部の組を調べられる。
//! - 要素が全部整数で、条件の式が `+ − ×`・`mod`・`floor`・`ceil`・`abs`・小さな整数の累乗だけなら、左辺と右辺を f64 でそのまま比べる
//!   （値が 2⁵⁰ より小さい整数なので丸めが無く、正確）
//! - そうでなければ RL5 の 3 値の所属（[`super::judge::Indicator`]）。境目の組がある性質は ✓ にしない（判定できない）
//!
//! 要素が 128 個を超える台は、RL5 の標本で調べる（[`super::judge::judge`] がそのまま続ける）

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
/// 名前の集合（波括弧の並びで定義した名前を含む）・直積・和・共通部分・差を開く。パラメータは今の値を入れる。数でない要素があれば None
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
        _ => false,
    }
}

/// 点ごとの所属（点は左右の変数の値を並べたもの）。正確に比べられる組は正確に、ほかは 3 値の所属
pub fn classify(r: &Relation, params: &Params, pts: &[Vec<f64>], scale: f64) -> Vec<Tri> {
    let vars: Vec<String> = r.left.vars.iter().chain(&r.right.vars).cloned().collect();
    let mut out: Vec<Option<Tri>> = exact_cells(&r.cond, &vars, params, pts).unwrap_or_else(|| vec![None; pts.len()]);
    if out.iter().any(Option::is_none) {
        // 3 値の所属（台は数え上げた要素なので、条件だけで調べる）
        let bare = Relation {
            name: r.name.clone(),
            left: Side { vars: r.left.vars.clone(), set: None },
            right: Side { vars: r.right.vars.clone(), set: None },
            cond: r.cond.clone(),
            declared: r.declared,
        };
        let ind = super::judge::Indicator::of(&bare, params).ok().map(|i| i.with_scale(scale));
        let h = r.left.vars.len();
        for (cell, p) in out.iter_mut().zip(pts) {
            if cell.is_none() {
                *cell = Some(ind.as_ref().map_or(Tri::Edge, |i| i.test(&p[..h], &p[h..])));
            }
        }
    }
    out.into_iter().map(|c| c.unwrap_or(Tri::Edge)).collect()
}

/// 条件を正確に比べた所属（比べられない点は None）。条件の形が正確に計算できなければ None
fn exact_cells(cond: &Formula, vars: &[String], params: &Params, pts: &[Vec<f64>]) -> Option<Vec<Option<Tri>>> {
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
                    lits.push((lit.op, Program::compile_with(&l, &names, params).ok()?, Program::compile_with(&r, &names, params).ok()?));
                    found.push(lit);
                    found.len() - 1
                }
            };
            idx.push(k);
        }
        clauses.push(idx);
    }
    let whole = |v: f64, limit: f64| v.fract() == 0.0 && v.abs() <= limit;
    let ok_point: Vec<bool> = pts.iter().map(|p| p.len() == vars.len() && p.iter().all(|&v| whole(v, EXACT_INPUT))).collect();
    let cols: Vec<Vec<f64>> = (0..vars.len()).map(|k| pts.iter().map(|p| p.get(k).copied().unwrap_or(0.0)).collect()).collect();
    let inputs: Vec<&[f64]> = cols.iter().map(Vec::as_slice).collect();
    // 原子ごとに、点ごとの真偽（値が正確でなければ None）
    let mut truth: Vec<Vec<Option<bool>>> = Vec::with_capacity(lits.len());
    for (op, pl, pr) in &lits {
        let (mut a, mut b) = (vec![0.0; pts.len()], vec![0.0; pts.len()]);
        pl.eval_batch_real(&inputs, &mut a);
        pr.eval_batch_real(&inputs, &mut b);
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
    Some(
        (0..pts.len())
            .map(|k| {
                if !ok_point[k] {
                    return None;
                }
                let mut any = false;
                for c in &clauses {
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
            .collect(),
    )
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
}

impl Acc {
    /// 例 1 つ: Some(true) 成り立つ・Some(false) 反例・None 決まらない
    fn see(&mut self, v: Option<bool>, witness: &dyn Fn() -> [f64; 6]) {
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

/// 台が有限集合（左右とも書かれていて、要素が 128 個まで）の関係を、全部の組を調べて判定する。当てはまらなければ None。
/// 格は「✓（全数。理由 1）」「✗（反例）」「判定できない（境目の組がある）」だけ。存在の主張（0 各 x に y・3 全射）も、
/// 全部の相手を調べたので「見つからない」でなく ✗。証拠の並びは [`super::judge::judge`] と同じ
pub fn judge(r: &Relation, params: &Params) -> Option<Report> {
    let (ls, rs) = (r.left.set.as_ref()?, r.right.set.as_ref()?);
    let left = enumerate(ls, params)?;
    let same = r.left.set == r.right.set;
    let right = if same { left.clone() } else { enumerate(rs, params)? };
    if left.len() > FULL || right.len() > FULL || left.is_empty() || right.is_empty() {
        return None;
    }
    if left.iter().any(|e| e.len() != r.left.vars.len()) || right.iter().any(|e| e.len() != r.right.vars.len()) {
        return None;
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

/// 台が有限集合の集合の定義 `⦃(a, b) ∣ ((a, b) ∈ A × A) ∧ 条件⦄`（点が違う変数 2 つか 3 つの組）の、関係に入る点（FN0 の「描く」）。
/// 台を数え上げられなければ None。戻り値は (入る点, 境目で決まらなかった点の数, 調べた点の数)
pub fn members(point: &Expr, cond: &Formula, params: &Params) -> Option<(Vec<Vec<f64>>, usize, usize)> {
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
        None => return None,
    };
    let pts = enumerate(&carrier, params)?;
    if pts.iter().any(|p| p.len() != vars.len()) {
        return None;
    }
    let r = Relation {
        name: String::new(),
        left: Side { vars: vars[..1].to_vec(), set: None },
        right: Side { vars: vars[1..].to_vec(), set: None },
        cond,
        declared: Declared::Set,
    };
    let t = classify(&r, params, &pts, spread(&[&pts]));
    let edges = t.iter().filter(|c| **c == Tri::Edge).count();
    let n = pts.len();
    let inside = pts.into_iter().zip(t).filter(|(_, c)| *c == Tri::In).map(|(p, _)| p).collect();
    Some((inside, edges, n))
}
