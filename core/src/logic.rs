//! 論理式・集合（計画 `docs/plan-math-notation.md` の M11）を、描ける形（選言標準形: 「かつ」のかたまりを「または」でつないだもの）にする。
//!
//! 1. 集合と ∈ を条件に直す（[`member`]）: {点 | 条件} は点の変数を入れた条件、区間は不等式、ℤ は sin(πp) = 0、名前の集合は定義
//! 2. 否定を内側へ押し込み（ド・モルガン）、XOR・NAND・NOR・⇒・⇔ を「かつ・または・否定」に書き換える
//! 3. 「かつ」を「または」の上に分配して、かたまりの並びにする（16 個まで）
//!
//! 原子は「左 関係 右」（関係は <・≤・=・≠）。原子の否定は、< ↔ ≥、≤ ↔ >、= ↔ ≠

use crate::parser::{Expr, Formula, Rel, SetE};

/// かたまりの数の上限
pub const MAX_CLAUSES: usize = 16;

/// 原子の関係
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Op {
    Lt,
    Le,
    Eq,
    Ne,
}

/// 原子 `左 関係 右`
#[derive(Debug, Clone, PartialEq)]
pub struct Lit {
    pub l: Expr,
    pub op: Op,
    pub r: Expr,
}

impl Lit {
    fn negate(&self) -> Lit {
        match self.op {
            Op::Lt => Lit { l: self.r.clone(), op: Op::Le, r: self.l.clone() },
            Op::Le => Lit { l: self.r.clone(), op: Op::Lt, r: self.l.clone() },
            Op::Eq => Lit { op: Op::Ne, ..self.clone() },
            Op::Ne => Lit { op: Op::Eq, ..self.clone() },
        }
    }
}

/// 否定を原子まで押し込んだ論理式
#[derive(Debug, Clone, PartialEq)]
enum Nnf {
    True,
    False,
    Lit(Lit),
    And(Vec<Nnf>),
    Or(Vec<Nnf>),
}

/// 集合の名前の定義を引く（`expand.rs` が渡す）
pub type SetLookup<'a> = &'a dyn Fn(&str) -> Option<SetE>;

/// 集合の点の成分の数（名前の集合は定義から。区間・数の集合は 1）
pub fn arity(s: &SetE, sets: SetLookup) -> Result<usize, String> {
    Ok(match s {
        SetE::Builder { point, .. } => match point {
            Expr::Tuple(items) => items.len(),
            _ => 1,
        },
        SetE::Named(n) => arity(&sets(n).ok_or_else(|| undefined_set(n))?, sets)?,
        SetE::Interval { .. } | SetE::Numbers(_) => 1,
        SetE::Finite(items) => match items.first() {
            Some(Expr::Tuple(c)) => c.len(),
            _ => 1,
        },
        SetE::Product(parts) => parts.iter().map(|p| arity(p, sets)).sum::<Result<usize, _>>()?,
        SetE::Union(a, _) | SetE::Inter(a, _) | SetE::Diff(a, _) | SetE::SymDiff(a, _) => arity(a, sets)?,
        SetE::Complement(a) | SetE::Boundary(a) | SetE::Closure(a) | SetE::Interior(a) | SetE::Exterior(a) => arity(a, sets)?,
        SetE::Empty => 0,
    })
}

fn undefined_set(n: &str) -> String {
    format!("集合 {n} は定義されていません（{n} = {{(x, y) | …}} の行を足してください）")
}

/// 点 p が集合 s に属するという条件
pub fn member(p: &Expr, s: &SetE, sets: SetLookup) -> Result<Formula, String> {
    // 点の名前（定義 A = (1, 2)）は、その組の所属（A ∈ C。2026-12-09 の AB2c）
    if let Expr::Var(n) = p {
        if let Some(t) = crate::expand::defined_point(n) {
            return member(&t, s, sets);
        }
    }
    let comps = |e: &Expr| -> Vec<Expr> {
        match e {
            Expr::Tuple(items) => items.clone(),
            _ => vec![e.clone()],
        }
    };
    let chain = |exprs: Vec<Expr>, rels: Vec<Rel>| Formula::Chain(crate::parser::Chain { pos: vec![0; exprs.len()], exprs, rels });
    Ok(match s {
        SetE::Builder { point, cond } => {
            let qs = comps(point);
            let ps = comps(p);
            if ps.len() != qs.len() {
                return Err(format!("点の成分の数（{}）が、集合の点の成分の数（{}）と違います", ps.len(), qs.len()));
            }
            let mut names = Vec::new();
            qs.iter().for_each(|q| q.collect_vars(&mut names));
            let values = if qs.iter().zip(&names).all(|(q, n)| matches!(q, Expr::Var(v) if v == n)) && qs.len() == names.len() {
                ps
            } else {
                inverse_affine(&qs, &names, &ps).ok_or_else(|| {
                    "式で書いた像集合の ∈・∩・差集合には、逆変換できる同じ次元の一次・アフィン変換が必要です".to_string()
                })?
            };
            substitute(cond, &|v: &str| names.iter().position(|n| n == v).map(|k| values[k].clone()))
        }
        SetE::Named(n) => {
            let s = sets(n).ok_or_else(|| undefined_set(n))?;
            match member(p, &s, sets) {
                Ok(f) => f,
                // 数 1 つの ∈ で、集合が平面・空間の点の集合（x, y ∈ D の略を名前ごとに読んだもの。2026-12-08 の Q3）
                Err(e) => match arity(&s, sets) {
                    Ok(k @ 2..) if !matches!(p, Expr::Tuple(_)) => {
                        let names = ["x", "y", "z", "w"].iter().take(k.min(4)).copied().collect::<Vec<_>>().join(", ");
                        return Err(format!("{n} は {k} 次元の点の集合です。点の所属は ({names}) ∈ {n} のように組で書いてください"));
                    }
                    _ => return Err(e),
                },
            }
        }
        // 有限集合: どれかの要素と等しい
        SetE::Finite(items) => {
            let ps = comps(p);
            let mut ors = Vec::new();
            for it in items {
                let qs = comps(it);
                if qs.len() != ps.len() {
                    return Err(format!("点の成分の数（{}）が、集合の要素の成分の数（{}）と違います", ps.len(), qs.len()));
                }
                let eqs: Vec<Formula> = ps.iter().zip(&qs).map(|(a, b)| chain(vec![a.clone(), b.clone()], vec![Rel::Eq])).collect();
                ors.push(if eqs.len() == 1 { eqs.into_iter().next().unwrap_or(Formula::True) } else { Formula::And(eqs) });
            }
            if ors.is_empty() { Formula::False } else { Formula::Or(ors) }
        }
        SetE::Interval { lo, hi, lo_open, hi_open } => {
            if matches!(p, Expr::Tuple(_)) {
                return Err("区間には、数（座標 1 つ）の ∈ だけが使えます".into());
            }
            let infinite = |e: &Expr| match e {
                Expr::Num(v) => v.is_infinite(),
                Expr::Neg(a) => matches!(**a, Expr::Num(v) if v.is_infinite()),
                _ => false,
            };
            let rel = |open: bool| if open { Rel::Lt } else { Rel::Le };
            let mut parts = Vec::new();
            if !infinite(lo) {
                parts.push(chain(vec![lo.clone(), p.clone()], vec![rel(*lo_open)]));
            }
            if !infinite(hi) {
                parts.push(chain(vec![p.clone(), hi.clone()], vec![rel(*hi_open)]));
            }
            if parts.is_empty() { Formula::True } else { Formula::And(parts) }
        }
        SetE::Numbers(c) => {
            if matches!(p, Expr::Tuple(_)) {
                return Err(format!("{c} には、数の ∈ だけが使えます（点なら {c} × {c} と書いてください）"));
            }
            let pi_p = Expr::Bin(crate::parser::BinOp::Mul, Box::new(Expr::Const(crate::parser::Constant::Pi)), Box::new(p.clone()));
            let integer = chain(vec![Expr::Call(crate::functions::Func::Sin, vec![pi_p]), Expr::Num(0.0)], vec![Rel::Eq]);
            match c {
                'ℝ' | 'ℂ' => Formula::True,
                'ℤ' => integer,
                'ℕ' => Formula::And(vec![integer, chain(vec![p.clone(), Expr::Num(1.0)], vec![Rel::Ge])]),
                _ => return Err("有理数の集合 ℚ は描けません（どの区間にも詰まっていて、線や面になりません）".into()),
            }
        }
        SetE::Product(parts) => {
            let ps = comps(p);
            let mut out = Vec::new();
            let mut k = 0;
            for part in parts {
                let n = arity(part, sets)?;
                if k + n > ps.len() {
                    return Err("直積の成分の数が、点の成分の数より多くなっています".into());
                }
                let q = if n == 1 { ps[k].clone() } else { Expr::Tuple(ps[k..k + n].to_vec()) };
                out.push(member(&q, part, sets)?);
                k += n;
            }
            if k != ps.len() {
                return Err(format!("点の成分の数（{}）が、直積の成分の数（{k}）と違います", ps.len()));
            }
            Formula::And(out)
        }
        SetE::Union(a, b) => Formula::Or(vec![member(p, a, sets)?, member(p, b, sets)?]),
        SetE::Inter(a, b) => Formula::And(vec![member(p, a, sets)?, member(p, b, sets)?]),
        SetE::Diff(a, b) => Formula::And(vec![member(p, a, sets)?, Formula::Not(Box::new(member(p, b, sets)?))]),
        SetE::SymDiff(a, b) => Formula::Xor(Box::new(member(p, a, sets)?), Box::new(member(p, b, sets)?)),
        SetE::Complement(a) => Formula::Not(Box::new(member(p, a, sets)?)),
        // 位相の演算は点の近くを見て決まるので、1 点の条件の式にならない（描くのは [`topology`] の木。文書 11 の BD3）
        SetE::Boundary(_) | SetE::Closure(_) | SetE::Interior(_) | SetE::Exterior(_) => {
            return Err("∂・閉包・内部・外部は、ここでは使えません（2D 表示の集合の行で描けます）".into())
        }
        SetE::Empty => Formula::False,
    })
}

/// 成分が同じ次元の可逆なアフィン変換なら、像の点から入力の点を求める。
fn inverse_affine(items: &[Expr], names: &[String], target: &[Expr]) -> Option<Vec<Expr>> {
    use crate::parser::BinOp;
    let n = names.len();
    if n == 0 || items.len() != n {
        return None;
    }
    let number = |e: &Expr| {
        crate::expand::numbers(std::slice::from_ref(e), &crate::eval::Params::new())
            .and_then(|values| values.first().copied().filter(|v| v.is_finite()))
    };
    let mut rows = Vec::new();
    let mut shifted = Vec::new();
    for (i, (expr, output)) in items.iter().zip(target).enumerate() {
        for name in names {
            rows.push(number(&crate::diff::diff(expr, name).ok()?)?);
        }
        rows.extend((0..n).map(|j| f64::from(i == j)));
        let origin = number(&expr.substitute(&|_| Some(Expr::Num(0.0))))?;
        shifted.push(Expr::Bin(BinOp::Sub, Box::new(output.clone()), Box::new(Expr::Num(origin))));
    }
    let reduced = crate::linalg::Matrix::new(n, 2 * n, rows).reduce(n);
    if reduced.pivots.len() != n {
        return None;
    }
    Some((0..n).map(|i| {
        (0..n).filter_map(|j| {
            let coefficient = reduced.rref.at(i, n + j);
            (coefficient != 0.0).then(|| Expr::Bin(BinOp::Mul, Box::new(Expr::Num(coefficient)), Box::new(shifted[j].clone())))
        }).reduce(|a, b| Expr::Bin(BinOp::Add, Box::new(a), Box::new(b))).unwrap_or(Expr::Num(0.0))
    }).collect())
}

/// 論理式の式に変数の置き換えをする（{点 | 条件} の点の変数は、中で外の同じ名前を隠す）
pub fn substitute(f: &Formula, s: &dyn Fn(&str) -> Option<Expr>) -> Formula {
    let b = |g: &Formula| Box::new(substitute(g, s));
    match f {
        Formula::True | Formula::False => f.clone(),
        Formula::Chain(c) => Formula::Chain(crate::parser::Chain { exprs: c.exprs.iter().map(|e| e.substitute(s)).collect(), ..c.clone() }),
        Formula::Ne(a, c) => Formula::Ne(a.substitute(s), c.substitute(s)),
        Formula::Not(a) => Formula::Not(b(a)),
        Formula::And(v) => Formula::And(v.iter().map(|g| substitute(g, s)).collect()),
        Formula::Or(v) => Formula::Or(v.iter().map(|g| substitute(g, s)).collect()),
        Formula::Xor(x, y) => Formula::Xor(b(x), b(y)),
        Formula::Iff(x, y) => Formula::Iff(b(x), b(y)),
        Formula::Implies(x, y) => Formula::Implies(b(x), b(y)),
        Formula::Nand(x, y) => Formula::Nand(b(x), b(y)),
        Formula::Nor(x, y) => Formula::Nor(b(x), b(y)),
        Formula::In(p, set) => Formula::In(p.substitute(s), substitute_set(set, s)),
        Formula::Set(set) => Formula::Set(substitute_set(set, s)),
        Formula::Big { or, vars, cond, body } => {
            let mut bound = Vec::new();
            vars.collect_vars(&mut bound);
            let inner = |v: &str| if bound.iter().any(|n| n == v) { None } else { s(v) };
            Formula::Big { or: *or, vars: vars.clone(), cond: Box::new(substitute(cond, &inner)), body: Box::new(substitute(body, &inner)) }
        }
    }
}

fn substitute_set(set: &SetE, s: &dyn Fn(&str) -> Option<Expr>) -> SetE {
    let b = |x: &SetE| Box::new(substitute_set(x, s));
    match set {
        SetE::Builder { point, cond } => {
            let mut bound = Vec::new();
            point.collect_vars(&mut bound);
            let inner = |v: &str| if bound.iter().any(|n| n == v) { None } else { s(v) };
            SetE::Builder { point: point.clone(), cond: Box::new(substitute(cond, &inner)) }
        }
        SetE::Interval { lo, hi, lo_open, hi_open } => {
            SetE::Interval { lo: lo.substitute(s), hi: hi.substitute(s), lo_open: *lo_open, hi_open: *hi_open }
        }
        SetE::Product(parts) => SetE::Product(parts.iter().map(|p| substitute_set(p, s)).collect()),
        SetE::Union(x, y) => SetE::Union(b(x), b(y)),
        SetE::Inter(x, y) => SetE::Inter(b(x), b(y)),
        SetE::Diff(x, y) => SetE::Diff(b(x), b(y)),
        SetE::SymDiff(x, y) => SetE::SymDiff(b(x), b(y)),
        SetE::Complement(x) => SetE::Complement(b(x)),
        SetE::Boundary(x) => SetE::Boundary(b(x)),
        SetE::Closure(x) => SetE::Closure(b(x)),
        SetE::Interior(x) => SetE::Interior(b(x)),
        SetE::Exterior(x) => SetE::Exterior(b(x)),
        SetE::Finite(items) => SetE::Finite(items.iter().map(|e| e.substitute(s)).collect()),
        SetE::Named(_) | SetE::Numbers(_) | SetE::Empty => set.clone(),
    }
}

/// 集合と ∈ を、条件に直す。`coords` は、集合そのもの（`S`・{…}）が書かれたときの点（その行の表示中の座標）
fn resolve(f: &Formula, coords: &[String], sets: SetLookup) -> Result<Formula, String> {
    let r = |g: &Formula| resolve(g, coords, sets).map(Box::new);
    Ok(match f {
        Formula::In(p, s) => resolve(&member(p, s, sets)?, coords, sets)?,
        Formula::Set(s) => {
            let n = arity(s, sets)?.clamp(1, coords.len());
            let p = if n == 1 {
                Expr::Var(coords[0].clone())
            } else {
                Expr::Tuple(coords[..n].iter().map(|c| Expr::Var(c.clone())).collect())
            };
            resolve(&member(&p, s, sets)?, coords, sets)?
        }
        Formula::Not(a) => Formula::Not(r(a)?),
        Formula::And(v) => Formula::And(v.iter().map(|g| resolve(g, coords, sets)).collect::<Result<_, _>>()?),
        Formula::Or(v) => Formula::Or(v.iter().map(|g| resolve(g, coords, sets)).collect::<Result<_, _>>()?),
        Formula::Xor(x, y) => Formula::Xor(r(x)?, r(y)?),
        Formula::Iff(x, y) => Formula::Iff(r(x)?, r(y)?),
        Formula::Implies(x, y) => Formula::Implies(r(x)?, r(y)?),
        Formula::Nand(x, y) => Formula::Nand(r(x)?, r(y)?),
        Formula::Nor(x, y) => Formula::Nor(r(x)?, r(y)?),
        Formula::True | Formula::False | Formula::Chain(_) | Formula::Ne(..) => f.clone(),
        Formula::Big { .. } => return Err("内部エラー: ⋃・⋂ が展開されていません".into()),
    })
}

/// 否定を原子まで押し込む（`neg` は外側に否定が奇数個あるか）
fn nnf(f: &Formula, neg: bool) -> Nnf {
    let and_or = |v: Vec<Nnf>, is_and: bool| if is_and { Nnf::And(v) } else { Nnf::Or(v) };
    match f {
        Formula::True => if neg { Nnf::False } else { Nnf::True },
        Formula::False => if neg { Nnf::True } else { Nnf::False },
        Formula::Chain(c) => {
            let mut lits = Vec::new();
            for (k, rel) in c.rels.iter().enumerate() {
                let (a, b) = (c.exprs[k].clone(), c.exprs[k + 1].clone());
                lits.push(match rel {
                    Rel::Lt => Lit { l: a, op: Op::Lt, r: b },
                    Rel::Le => Lit { l: a, op: Op::Le, r: b },
                    Rel::Gt => Lit { l: b, op: Op::Lt, r: a },
                    Rel::Ge => Lit { l: b, op: Op::Le, r: a },
                    Rel::Eq => Lit { l: a, op: Op::Eq, r: b },
                });
            }
            // 連鎖は「かつ」。否定すると、それぞれの否定の「または」
            if neg {
                Nnf::Or(lits.iter().map(|l| Nnf::Lit(l.negate())).collect())
            } else {
                Nnf::And(lits.into_iter().map(Nnf::Lit).collect())
            }
        }
        Formula::Ne(a, b) => {
            let l = Lit { l: a.clone(), op: Op::Ne, r: b.clone() };
            Nnf::Lit(if neg { l.negate() } else { l })
        }
        Formula::Not(a) => nnf(a, !neg),
        Formula::And(v) => and_or(v.iter().map(|g| nnf(g, neg)).collect(), !neg),
        Formula::Or(v) => and_or(v.iter().map(|g| nnf(g, neg)).collect(), neg),
        // A ⊕ B = (A ∧ ¬B) ∨ (¬A ∧ B)、A ⇔ B = (A ∧ B) ∨ (¬A ∧ ¬B)
        Formula::Xor(a, b) | Formula::Iff(a, b) => {
            let xor = matches!(f, Formula::Xor(..)) != neg;
            if xor {
                Nnf::Or(vec![Nnf::And(vec![nnf(a, false), nnf(b, true)]), Nnf::And(vec![nnf(a, true), nnf(b, false)])])
            } else {
                Nnf::Or(vec![Nnf::And(vec![nnf(a, false), nnf(b, false)]), Nnf::And(vec![nnf(a, true), nnf(b, true)])])
            }
        }
        // A ⇒ B = ¬A ∨ B
        Formula::Implies(a, b) => and_or(vec![nnf(a, !neg), nnf(b, neg)], neg),
        // A ⊼ B = ¬(A ∧ B)、A ⊽ B = ¬(A ∨ B)
        Formula::Nand(a, b) => and_or(vec![nnf(a, !neg), nnf(b, !neg)], neg),
        Formula::Nor(a, b) => and_or(vec![nnf(a, !neg), nnf(b, !neg)], !neg),
        Formula::In(..) | Formula::Set(_) | Formula::Big { .. } => Nnf::False, // resolve の後には残らない
    }
}

/// 選言標準形: かたまり（原子の「かつ」）の並び。空の並びは「偽」、空のかたまりは「真」
fn dnf(f: &Nnf) -> Result<Vec<Vec<Lit>>, String> {
    let too_many = || format!("条件が複雑すぎます（「または」で分けると {MAX_CLAUSES} 個を超えます）");
    Ok(match f {
        Nnf::True => vec![Vec::new()],
        Nnf::False => Vec::new(),
        Nnf::Lit(l) => vec![vec![l.clone()]],
        Nnf::Or(v) => {
            let mut out = Vec::new();
            for g in v {
                out.extend(dnf(g)?);
                if out.len() > MAX_CLAUSES {
                    return Err(too_many());
                }
            }
            out
        }
        Nnf::And(v) => {
            let mut acc: Vec<Vec<Lit>> = vec![Vec::new()];
            for g in v {
                let d = dnf(g)?;
                let mut next = Vec::new();
                for a in &acc {
                    for b in &d {
                        let mut c = a.clone();
                        c.extend(b.iter().cloned());
                        next.push(c);
                    }
                }
                if next.len() > MAX_CLAUSES {
                    return Err(too_many());
                }
                acc = next;
            }
            acc
        }
    })
}

/// 論理式を選言標準形にする。`coords` は表示中の座標の名前、`sets` は集合の名前の定義
pub fn clauses(f: &Formula, coords: &[String], sets: SetLookup) -> Result<Vec<Vec<Lit>>, String> {
    let resolved = resolve(f, coords, sets)?;
    let mut out = dnf(&nnf(&resolved, false))?;
    out.iter_mut().flatten().for_each(point_ne);
    Ok(out)
}

/// 点（組・定義した点の名前）どうしの ≠ を、差の長さ $\sqrt{\sum_i (a_i - b_i)^2} \ne 0$ にする（文書 11 の PT5）。
/// 組のままでは原子の式にならず、`(x, y) ≠ (1, 1)` が点を除かなかった。2 乗の和 ≠ 0 と同じ集合だが、
/// 2 乗の和は点の近くで 0 に 2 次で近づき、原子を「ちょうど 0」とみなす許し ε（`boundary::SetScene::set_view`）の幅が
/// 距離で $\sqrt\varepsilon$（表示範囲の 10⁻³ 倍ほど）に広がって、線の上の点のまわりが破線になり白丸が付かないことがある。長さなら距離で ε
fn point_ne(lit: &mut Lit) {
    if lit.op != Op::Ne {
        return;
    }
    let comps = |e: &Expr| match e {
        Expr::Tuple(items) => Some(items.clone()),
        Expr::Var(n) => match crate::expand::defined_point(n) {
            Some(Expr::Tuple(items)) => Some(items),
            _ => None,
        },
        _ => None,
    };
    let (Some(a), Some(b)) = (comps(&lit.l), comps(&lit.r)) else { return };
    if a.len() != b.len() || a.len() < 2 {
        return;
    }
    use crate::parser::BinOp;
    let squares = a.into_iter().zip(b).map(|(p, q)| {
        let d = Expr::Bin(BinOp::Sub, Box::new(p), Box::new(q));
        Expr::Bin(BinOp::Pow, Box::new(d), Box::new(Expr::Num(2.0)))
    });
    let sum = squares.reduce(|s, t| Expr::Bin(BinOp::Add, Box::new(s), Box::new(t))).unwrap_or(Expr::Num(0.0));
    lit.l = Expr::Call(crate::functions::Func::Sqrt, vec![sum]);
    lit.r = Expr::Num(0.0);
}

/// 位相の演算（文書 11 の BD3）
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TopoOp {
    Closure,
    Interior,
    Boundary,
    Exterior,
}

/// 位相の演算を含む集合の木（文書 11 の BD3）。葉は位相の演算を含まない条件（`L` は論理式か、その選言標準形）
#[derive(Debug, Clone)]
pub enum Topo<L> {
    Leaf(L),
    Not(Box<Topo<L>>),
    And(Vec<Topo<L>>),
    Or(Vec<Topo<L>>),
    Op(TopoOp, Box<Topo<L>>),
}

impl<L> Topo<L> {
    /// 葉を写す
    pub fn try_map<M>(&self, f: &mut dyn FnMut(&L) -> Result<M, String>) -> Result<Topo<M>, String> {
        Ok(match self {
            Topo::Leaf(l) => Topo::Leaf(f(l)?),
            Topo::Not(a) => Topo::Not(Box::new(a.try_map(f)?)),
            Topo::And(v) => Topo::And(v.iter().map(|t| t.try_map(f)).collect::<Result<_, _>>()?),
            Topo::Or(v) => Topo::Or(v.iter().map(|t| t.try_map(f)).collect::<Result<_, _>>()?),
            Topo::Op(op, a) => Topo::Op(*op, Box::new(a.try_map(f)?)),
        })
    }

    /// 根の位相の演算（無ければ None）
    pub fn root_op(&self) -> Option<TopoOp> {
        match self {
            Topo::Op(op, _) => Some(*op),
            _ => None,
        }
    }
}

/// 集合の定義をたどる深さの上限（循環した定義で止まらないように）
const MAX_SET_DEPTH: usize = 32;

/// 集合が位相の演算（∂・閉包・内部・外部）を含むか（名前の集合は定義をたどる）
pub fn set_has_topology(s: &SetE, sets: SetLookup) -> bool {
    fn go(s: &SetE, sets: SetLookup, depth: usize) -> bool {
        if depth > MAX_SET_DEPTH {
            return false;
        }
        match s {
            SetE::Boundary(_) | SetE::Closure(_) | SetE::Interior(_) | SetE::Exterior(_) => true,
            SetE::Named(n) => sets(n).is_some_and(|d| go(&d, sets, depth + 1)),
            SetE::Builder { cond, .. } => formula_go(cond, sets, depth + 1),
            SetE::Product(parts) => parts.iter().any(|p| go(p, sets, depth)),
            SetE::Union(a, b) | SetE::Inter(a, b) | SetE::Diff(a, b) | SetE::SymDiff(a, b) => go(a, sets, depth) || go(b, sets, depth),
            SetE::Complement(a) => go(a, sets, depth),
            SetE::Finite(_) | SetE::Interval { .. } | SetE::Numbers(_) | SetE::Empty => false,
        }
    }
    fn formula_go(f: &Formula, sets: SetLookup, depth: usize) -> bool {
        match f {
            Formula::In(_, s) | Formula::Set(s) => go(s, sets, depth),
            Formula::Not(a) => formula_go(a, sets, depth),
            Formula::And(v) | Formula::Or(v) => v.iter().any(|g| formula_go(g, sets, depth)),
            Formula::Xor(a, b) | Formula::Iff(a, b) | Formula::Implies(a, b) | Formula::Nand(a, b) | Formula::Nor(a, b) => {
                formula_go(a, sets, depth) || formula_go(b, sets, depth)
            }
            Formula::Big { cond, body, .. } => formula_go(cond, sets, depth) || formula_go(body, sets, depth),
            Formula::True | Formula::False | Formula::Chain(_) | Formula::Ne(..) => false,
        }
    }
    go(s, sets, 0)
}

/// 論理式が位相の演算を含むか
pub fn has_topology(f: &Formula, sets: SetLookup) -> bool {
    match f {
        Formula::In(_, s) | Formula::Set(s) => set_has_topology(s, sets),
        Formula::Not(a) => has_topology(a, sets),
        Formula::And(v) | Formula::Or(v) => v.iter().any(|g| has_topology(g, sets)),
        Formula::Xor(a, b) | Formula::Iff(a, b) | Formula::Implies(a, b) | Formula::Nand(a, b) | Formula::Nor(a, b) => {
            has_topology(a, sets) || has_topology(b, sets)
        }
        Formula::Big { cond, body, .. } => has_topology(cond, sets) || has_topology(body, sets),
        Formula::True | Formula::False | Formula::Chain(_) | Formula::Ne(..) => false,
    }
}

/// 位相の演算の中身が、全部集合として読めるか（名前は集合の定義があること）。`conj(A)`・`A^(°)` の行を、
/// 共役・度でなく閉包・内部として読んでよいかを決める（`conj(z)` の z が複素数の座標なら共役のまま）
pub fn topology_on_sets(f: &Formula, sets: SetLookup) -> bool {
    fn set_ok(s: &SetE, sets: SetLookup, under: bool) -> bool {
        match s {
            SetE::Boundary(a) | SetE::Closure(a) | SetE::Interior(a) | SetE::Exterior(a) => set_ok(a, sets, true),
            SetE::Named(n) => !under || sets(n).is_some(),
            SetE::Union(a, b) | SetE::Inter(a, b) | SetE::Diff(a, b) | SetE::SymDiff(a, b) => set_ok(a, sets, under) && set_ok(b, sets, under),
            SetE::Complement(a) => set_ok(a, sets, under),
            SetE::Product(parts) => parts.iter().all(|p| set_ok(p, sets, under)),
            _ => true,
        }
    }
    fn go(f: &Formula, sets: SetLookup) -> bool {
        match f {
            Formula::In(_, s) | Formula::Set(s) => set_ok(s, sets, false),
            Formula::Not(a) => go(a, sets),
            Formula::And(v) | Formula::Or(v) => v.iter().all(|g| go(g, sets)),
            Formula::Xor(a, b) | Formula::Iff(a, b) | Formula::Implies(a, b) | Formula::Nand(a, b) | Formula::Nor(a, b) => go(a, sets) && go(b, sets),
            _ => true,
        }
    }
    has_topology(f, sets) && go(f, sets)
}

/// 位相の演算の中身が集合でないときの誤り
fn not_a_set(op: TopoOp) -> String {
    match op {
        TopoOp::Boundary => crate::parser::NOT_A_SET_AFTER_PARTIAL.into(),
        TopoOp::Closure => "閉包（\\overline{A}・cl A）の中には集合を書いてください".into(),
        TopoOp::Interior => "内部（A^{\\circ}・int A）の中には集合を書いてください".into(),
        TopoOp::Exterior => "外部（ext A）の中には集合を書いてください".into(),
    }
}

/// 論理式を、位相の演算の木にする（文書 11 の BD3）。葉は位相の演算を含まない論理式（点 ∈ 集合 の形か、元の条件）。
/// `coords` は、集合そのもの（`∂A`）が書かれたときの点の座標（2D 表示なら表示中の 2 つ）。集合の成分の数は `coords` の数と同じであること
pub fn topology(f: &Formula, coords: &[String], sets: SetLookup) -> Result<Topo<Formula>, String> {
    if !has_topology(f, sets) {
        return Ok(Topo::Leaf(f.clone()));
    }
    let t = |g: &Formula| topology(g, coords, sets);
    let not = |x: Topo<Formula>| Topo::Not(Box::new(x));
    Ok(match f {
        Formula::Not(a) => not(t(a)?),
        Formula::And(v) => Topo::And(v.iter().map(t).collect::<Result<_, _>>()?),
        Formula::Or(v) => Topo::Or(v.iter().map(t).collect::<Result<_, _>>()?),
        Formula::Xor(a, b) | Formula::Iff(a, b) => {
            let (x, y) = (t(a)?, t(b)?);
            let xor = Topo::Or(vec![Topo::And(vec![x.clone(), not(y.clone())]), Topo::And(vec![not(x), y])]);
            if matches!(f, Formula::Xor(..)) { xor } else { not(xor) }
        }
        Formula::Implies(a, b) => Topo::Or(vec![not(t(a)?), t(b)?]),
        Formula::Nand(a, b) => not(Topo::And(vec![t(a)?, t(b)?])),
        Formula::Nor(a, b) => not(Topo::Or(vec![t(a)?, t(b)?])),
        Formula::In(p, s) => set_topology(p, s, sets, 0)?,
        Formula::Set(s) => {
            check_bases(s, sets)?;
            let n = arity(s, sets)?;
            if n != coords.len() {
                return Err(match n {
                    1 => "数直線の集合の ∂・閉包・内部は、まだ描けません（平面の集合 {(x, y) | …} で書いてください）".into(),
                    3 => "空間の集合の ∂・閉包・内部は、まだ描けません（平面の集合 {(x, y) | …} で書いてください）".into(),
                    _ => format!("∂・閉包・内部は、{} 成分の集合で使ってください（{n} 成分の集合です）", coords.len()),
                });
            }
            let p = Expr::Tuple(coords.iter().map(|c| Expr::Var(c.clone())).collect());
            set_topology(&p, s, sets, 0)?
        }
        Formula::Big { .. } => return Err("内部エラー: ⋃・⋂ が展開されていません".into()),
        Formula::True | Formula::False | Formula::Chain(_) | Formula::Ne(..) => Topo::Leaf(f.clone()),
    })
}

/// 位相の演算の中身が名前だけで、その名前が集合でなければ誤り（`∂x` は偏微分のつもりの書き方）
fn check_bases(s: &SetE, sets: SetLookup) -> Result<(), String> {
    match s {
        SetE::Boundary(a) | SetE::Closure(a) | SetE::Interior(a) | SetE::Exterior(a) => {
            if let SetE::Named(n) = &**a {
                if sets(n).is_none() {
                    let op = match s {
                        SetE::Boundary(_) => TopoOp::Boundary,
                        SetE::Closure(_) => TopoOp::Closure,
                        SetE::Interior(_) => TopoOp::Interior,
                        _ => TopoOp::Exterior,
                    };
                    return Err(not_a_set(op));
                }
            }
            check_bases(a, sets)
        }
        SetE::Union(a, b) | SetE::Inter(a, b) | SetE::Diff(a, b) | SetE::SymDiff(a, b) => {
            check_bases(a, sets)?;
            check_bases(b, sets)
        }
        SetE::Complement(a) => check_bases(a, sets),
        SetE::Product(parts) => parts.iter().try_for_each(|p| check_bases(p, sets)),
        _ => Ok(()),
    }
}

/// 点 p ∈ 集合 s の、位相の演算の木
fn set_topology(p: &Expr, s: &SetE, sets: SetLookup, depth: usize) -> Result<Topo<Formula>, String> {
    if !set_has_topology(s, sets) {
        return Ok(Topo::Leaf(Formula::In(p.clone(), s.clone())));
    }
    if depth > MAX_SET_DEPTH {
        return Err("集合の定義が循環しています".into());
    }
    let t = |x: &SetE| set_topology(p, x, sets, depth);
    let not = |x: Topo<Formula>| Topo::Not(Box::new(x));
    Ok(match s {
        SetE::Boundary(a) | SetE::Closure(a) | SetE::Interior(a) | SetE::Exterior(a) => {
            let op = match s {
                SetE::Boundary(_) => TopoOp::Boundary,
                SetE::Closure(_) => TopoOp::Closure,
                SetE::Interior(_) => TopoOp::Interior,
                _ => TopoOp::Exterior,
            };
            if let SetE::Named(n) = &**a {
                if sets(n).is_none() {
                    return Err(not_a_set(op));
                }
            }
            Topo::Op(op, Box::new(t(a)?))
        }
        SetE::Named(n) => match sets(n) {
            Some(d) => set_topology(p, &d, sets, depth + 1)?,
            None => return Err(undefined_set(n)),
        },
        SetE::Union(a, b) => Topo::Or(vec![t(a)?, t(b)?]),
        SetE::Inter(a, b) => Topo::And(vec![t(a)?, t(b)?]),
        SetE::Diff(a, b) => Topo::And(vec![t(a)?, not(t(b)?)]),
        SetE::SymDiff(a, b) => {
            let (x, y) = (t(a)?, t(b)?);
            Topo::Or(vec![Topo::And(vec![x.clone(), not(y.clone())]), Topo::And(vec![not(x), y])])
        }
        SetE::Complement(a) => not(t(a)?),
        // {点 | 条件} の条件の中の ∂（{(x, y) | (x, y) ∈ ∂A, x > 0}）: 点の変数を入れた条件の木
        SetE::Builder { point, cond } => {
            let qs = match point {
                Expr::Tuple(items) => items.clone(),
                e => vec![e.clone()],
            };
            let ps = match p {
                Expr::Tuple(items) => items.clone(),
                e => vec![e.clone()],
            };
            let plain = qs.iter().all(|q| matches!(q, Expr::Var(_)));
            if !plain || qs.len() != ps.len() {
                return Err("∂・閉包・内部を条件に含む集合は、点を (x, y) の形で書いてください".into());
            }
            let names: Vec<String> = qs.iter().filter_map(|q| if let Expr::Var(v) = q { Some(v.clone()) } else { None }).collect();
            let cond = substitute(cond, &|v: &str| names.iter().position(|n| n == v).map(|k| ps[k].clone()));
            topology_in(&cond, sets, depth + 1)?
        }
        SetE::Product(_) => return Err("直積の中の ∂・閉包・内部は、まだ使えません".into()),
        SetE::Finite(_) | SetE::Interval { .. } | SetE::Numbers(_) | SetE::Empty => Topo::Leaf(Formula::In(p.clone(), s.clone())),
    })
}

/// 条件の中の ∈ を木にする（[`set_topology`] の {点 | 条件}）
fn topology_in(f: &Formula, sets: SetLookup, depth: usize) -> Result<Topo<Formula>, String> {
    if !has_topology(f, sets) {
        return Ok(Topo::Leaf(f.clone()));
    }
    let t = |g: &Formula| topology_in(g, sets, depth);
    let not = |x: Topo<Formula>| Topo::Not(Box::new(x));
    Ok(match f {
        Formula::Not(a) => not(t(a)?),
        Formula::And(v) => Topo::And(v.iter().map(t).collect::<Result<_, _>>()?),
        Formula::Or(v) => Topo::Or(v.iter().map(t).collect::<Result<_, _>>()?),
        Formula::In(p, s) => set_topology(p, s, sets, depth)?,
        _ => return Err("∂・閉包・内部を含む条件には、∧・∨・¬ と ∈ だけを使ってください".into()),
    })
}

/// 論理式を集合として読む（`S = A ∪ B` の右辺。集合と、その「または」「かつ」「否定」「XOR」だけ）
pub fn as_set(f: &Formula) -> Option<SetE> {
    Some(match f {
        Formula::Set(s) => s.clone(),
        Formula::Or(v) => v.iter().map(as_set).collect::<Option<Vec<_>>>()?.into_iter().reduce(|a, b| SetE::Union(Box::new(a), Box::new(b)))?,
        Formula::And(v) => v.iter().map(as_set).collect::<Option<Vec<_>>>()?.into_iter().reduce(|a, b| SetE::Inter(Box::new(a), Box::new(b)))?,
        Formula::Not(a) => SetE::Complement(Box::new(as_set(a)?)),
        Formula::Xor(a, b) => SetE::SymDiff(Box::new(as_set(a)?), Box::new(as_set(b)?)),
        Formula::False => SetE::Empty,
        _ => return None,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::parser::parse_formula;

    fn no_sets(_: &str) -> Option<SetE> {
        None
    }

    fn count(src: &str) -> (usize, Vec<usize>) {
        let f = parse_formula(src, &[]).unwrap_or_else(|e| panic!("{src}: {e}"));
        let c = clauses(&f, &["x".into(), "y".into(), "z".into()], &no_sets).unwrap_or_else(|e| panic!("{src}: {e}"));
        (c.len(), c.iter().map(Vec::len).collect())
    }

    #[test]
    fn normal_forms() {
        assert_eq!(count("x < 1 ∧ y < 1"), (1, vec![2]));
        assert_eq!(count("x < 1 ∨ y < 1"), (2, vec![1, 1]));
        assert_eq!(count("¬(x < 1 ∨ y < 1)"), (1, vec![2])); // ド・モルガン
        assert_eq!(count("x < 1 ⊕ y < 1"), (2, vec![2, 2])); // XOR
        assert_eq!(count("x < 1 ⇒ y < 1"), (2, vec![1, 1]));
        assert_eq!(count("x < 1 ⊼ y < 1"), (2, vec![1, 1])); // NAND = ¬A ∨ ¬B
        assert_eq!(count("x < 1 ⊽ y < 1"), (1, vec![2])); // NOR = ¬A ∧ ¬B
        assert_eq!(count("0 ≤ x < 1"), (1, vec![2]));
        assert_eq!(count("¬(0 ≤ x < 1)"), (2, vec![1, 1]));
        assert_eq!(count("(x < 1 ∨ x > 2) ∧ (y < 1 ∨ y > 2)"), (4, vec![2, 2, 2, 2]));
        assert_eq!(count("⊤"), (1, vec![0]));
        assert_eq!(count("⊥ ∨ ∅"), (0, vec![]));
        // 否定の向き: ¬(x < 1) は 1 ≤ x
        let f = parse_formula("¬(x < 1)", &[]).unwrap();
        let c = clauses(&f, &["x".into()], &no_sets).unwrap();
        assert_eq!(c[0][0].op, Op::Le);
        assert_eq!(c[0][0].l, Expr::Num(1.0));
    }

    #[test]
    fn sets_and_membership() {
        assert_eq!(count("⦃(x, y, z) ∣ x < 1, y < 1⦄"), (1, vec![2]));
        assert_eq!(count("(x, y, z) ∈ [0, 1] × [0, 2] × (0, 1]"), (1, vec![6]));
        assert_eq!(count("x ∈ [0, ∞)"), (1, vec![1]));
        assert_eq!(count("x ∈ ℝ"), (1, vec![0]));
        assert_eq!(count("x ∉ [0, 1]"), (2, vec![1, 1]));
        // 点の名前の置き換え（(a, b) を (x, y) に）
        let f = parse_formula("⦃(a, b) ∣ a^2 + b^2 < 1⦄", &[]).unwrap();
        let c = clauses(&f, &["x".into(), "y".into(), "z".into()], &no_sets).unwrap();
        assert!(c[0][0].l.uses_var("x") && c[0][0].l.uses_var("y") && !c[0][0].l.uses_var("a"));
        // 名前の集合と、差・対称差・補集合
        let a = parse_formula("⦃(x, y, z) ∣ x < 0⦄", &[]).unwrap();
        let sets = move |n: &str| if n == "A" { as_set(&a) } else { None };
        let c = |src: &str| clauses(&parse_formula(src, &[]).unwrap(), &["x".into(), "y".into(), "z".into()], &sets).unwrap().len();
        assert_eq!(c("A ∖ ⦃(x, y, z) ∣ y < 0⦄"), 1);
        assert_eq!(c("A △ ⦃(x, y, z) ∣ y < 0⦄"), 2);
        assert_eq!(c("Aᶜ"), 1);
        assert_eq!(c("A^(c) ∪ A"), 2);
        assert!(clauses(&parse_formula("B", &[]).unwrap(), &["x".into()], &sets).is_err());
        assert!(clauses(&parse_formula("x ∈ ℚ", &[]).unwrap(), &["x".into()], &sets).is_err());
    }
}

/// 命題論理の式（文書 8 の DM3）か。原子が全部「定義されていない名前」か ⊤・⊥ で、論理の記号（∧ ∨ ¬ ⇒ ⇐ ⇔ ⊕ ⊼ ⊽）を
/// 1 つ以上含む行なら、(論理式, 変数の名前（名前の順）)。集合の記号（∪ ∩ ∖ △ 補集合 ∈ など）を使った行は集合の式として今までどおり描く。
/// 名前の集合が 1 つでも定義されていれば、命題論理の式ではない（集合の式）
pub fn propositional(source: &str, names: &[String], sets: SetLookup) -> Option<(Formula, Vec<String>)> {
    const LOGIC: &[char] = &['∧', '∨', '¬', '⇒', '⇐', '⇔', '⊕', '⊙', '⊼', '⊽'];
    const SET: &[char] = &['∪', '∩', '∖', '△', 'ᶜ', '∁', '⦃', '∈', '∉', '∋', '∅', '∣', '|', '='];
    if !source.contains(LOGIC) || source.contains(SET) {
        return None;
    }
    let f = crate::parser::parse_formula(source, names).ok()?;
    let mut vars = Vec::new();
    if !atoms_are_names(&f, &mut vars) || vars.iter().any(|v| sets(v).is_some()) {
        return None;
    }
    vars.sort();
    vars.dedup();
    Some((f, vars))
}

/// 原子が全部、名前だけ（`Formula::Set(SetE::Named)`）か ⊤・⊥ か。名前を `out` に足す
fn atoms_are_names(f: &Formula, out: &mut Vec<String>) -> bool {
    match f {
        Formula::True | Formula::False => true,
        Formula::Set(SetE::Named(n)) => {
            out.push(n.clone());
            true
        }
        Formula::Not(a) => atoms_are_names(a, out),
        Formula::And(v) | Formula::Or(v) => v.iter().all(|g| atoms_are_names(g, out)),
        Formula::Xor(a, b) | Formula::Iff(a, b) | Formula::Implies(a, b) | Formula::Nand(a, b) | Formula::Nor(a, b) => {
            atoms_are_names(a, out) && atoms_are_names(b, out)
        }
        _ => false,
    }
}

/// 命題論理の式の値。`value` は変数の真偽（命題論理の式でない部分があれば None）
pub fn truth_value(f: &Formula, value: &dyn Fn(&str) -> Option<bool>) -> Option<bool> {
    Some(match f {
        Formula::True => true,
        Formula::False => false,
        Formula::Set(SetE::Named(n)) => value(n)?,
        Formula::Not(a) => !truth_value(a, value)?,
        Formula::And(v) => {
            let mut r = true;
            for g in v {
                r &= truth_value(g, value)?;
            }
            r
        }
        Formula::Or(v) => {
            let mut r = false;
            for g in v {
                r |= truth_value(g, value)?;
            }
            r
        }
        Formula::Xor(a, b) => truth_value(a, value)? != truth_value(b, value)?,
        Formula::Iff(a, b) => truth_value(a, value)? == truth_value(b, value)?,
        Formula::Implies(a, b) => !truth_value(a, value)? || truth_value(b, value)?,
        Formula::Nand(a, b) => !(truth_value(a, value)? && truth_value(b, value)?),
        Formula::Nor(a, b) => !(truth_value(a, value)? || truth_value(b, value)?),
        _ => return None,
    })
}
