//! 論理式・集合（計画 `docs/plan-math-notation.md` の M11）を、描ける形（選言標準形: 「かつ」のかたまりを「または」でつないだもの）にする。
//!
//! 1. 集合と ∈ を条件に直す（[`member`]）: {点 | 条件} は点の変数を入れた条件、区間は不等式、ℤ は sin(πp) = 0、名前の集合は定義
//! 2. 否定を内側へ押し込み（ド・モルガン）、XOR・NAND・NOR・⇒・⇔ を「かつ・または・否定」に書き換える
//! 3. 「かつ」を「または」の上に分配して、かたまりの並びにする（64 個まで）。矛盾するかたまり（y = 0 と y ≠ 0、x ≤ 1/3 と x ≥ 2/3）を捨て、
//!    同じかたまりを 1 つにしてから数える（文書 23 の D12。集合の差の否定がかたまりを掛け算で増やすため）
//!
//! 原子は「左 関係 右」（関係は <・≤・=・≠）。原子の否定は、< ↔ ≥、≤ ↔ >、= ↔ ≠

use crate::parser::{Expr, Formula, Rel, SetE};

/// かたまりの数の上限（利用者の設定でなく、式の形から 2 の k 乗で増える数を止める守り。文書 23 の D12 で 16 → 64）
pub const MAX_CLAUSES: usize = 64;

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
        SetE::Builder { point, cond } => match point {
            Expr::Tuple(items) => items.len(),
            // 点の名前 1 つで、条件の中の順序・関係から平面の点と分かるもの（{p ∣ a ≼ p}。文書 13 の PO0）
            Expr::Var(v) => point_var_dim(v, cond, sets).unwrap_or(1),
            _ => 1,
        },
        SetE::Named(n) => arity(&sets(n).ok_or_else(|| undefined_set(n))?, sets)?,
        SetE::Interval { .. } | SetE::Numbers(_) => 1,
        // 名前の点（⦃P⦄ の P = (1, 2)）は組に開いて数える（#289）
        SetE::Finite(items) => match items.first().map(named_point) {
            Some(Expr::Tuple(c)) => c.len(),
            _ => 1,
        },
        SetE::Product(parts) => parts.iter().map(|p| arity(p, sets)).sum::<Result<usize, _>>()?,
        SetE::Union(a, _) | SetE::Inter(a, _) | SetE::Diff(a, _) | SetE::SymDiff(a, _) => arity(a, sets)?,
        SetE::Complement(a) | SetE::Boundary(a) | SetE::Closure(a) | SetE::Interior(a) | SetE::Exterior(a) => arity(a, sets)?,
        SetE::Empty => 0,
        // 逆関係・合成・像・逆像（文書 13 の RL4）
        SetE::Inverse(a) => arity(a, sets)?,
        SetE::Compose(s, r) => sides(r, sets)?.0 + sides(s, sets)?.1,
        SetE::Image(f, _) => sides(&SetE::Named(f.clone()), sets)?.1,
        SetE::Preimage(f, _) => sides(&SetE::Named(f.clone()), sets)?.0,
        // 順序の集合は S の点（文書 13 の PO0）
        // 名前の点の並び（`⦃P, Q⦄`）は点の成分の数
        SetE::Order(_, a, _) => arity(&crate::relation::order::open_points(a, 0), sets)?,
        // 同値類 [a]_R は R の右の側の点（文書 13 の QT0）
        SetE::Class(_, r) => match class_relation(r, sets)? {
            ClassRel::Compare(_) => 1,
            ClassRel::Named(n, swap) => {
                let (l, r) = sides(&SetE::Named(n), sets)?;
                if swap { l } else { r }
            }
        },
    })
}

/// 同値類 [a]_R の R（文書 13 の QT0）
#[derive(Debug, Clone, PartialEq)]
pub enum ClassRel {
    /// 比較 ≤ < ≥ > =（実数の上の関係）
    Compare(Rel),
    /// 定義した関係の名前（記号 ∼ ≼ … も）。`true` なら左右を入れ替えて読む（≽ が定義されていなくて ≼ が定義されているとき）
    Named(String, bool),
}

/// 同値類の下付き R を読む（文書 13 の QT0）。定義されていなければ誤り
pub fn class_relation(r: &str, sets: SetLookup) -> Result<ClassRel, String> {
    let compare = match r {
        "≤" => Some(Rel::Le),
        "<" => Some(Rel::Lt),
        "≥" => Some(Rel::Ge),
        ">" => Some(Rel::Gt),
        "=" => Some(Rel::Eq),
        _ => None,
    };
    if let Some(c) = compare {
        return Ok(ClassRel::Compare(c));
    }
    let pair = |n: &str| sets(n).is_some_and(|d| matches!(arity(&d, sets), Ok(2 | 4)));
    if pair(r) {
        return Ok(ClassRel::Named(r.to_string(), false));
    }
    let flipped = match r {
        "≽" => Some("≼"),
        "≼" => Some("≽"),
        "≻" => Some("≺"),
        "≺" => Some("≻"),
        _ => None,
    };
    if let Some(f) = flipped.filter(|f| pair(f)) {
        return Ok(ClassRel::Named(f.to_string(), true));
    }
    Err(format!(
        "同値類 [a]_{r} の {r} は、定義した関係の名前にしてください（x {r} y ⇔ … の行か、{r} = {{(x, y) | …}} の行。評価の角括弧なら [F]_a^b のように上端も書きます）"
    ))
}

/// 関係として見た集合の、左（定義域の側）と右（終域の側）の成分の数（文書 13 の RL4）。名前が関数（`f(x) = …`）なら、引数と値の成分の数
pub fn sides(s: &SetE, sets: SetLookup) -> Result<(usize, usize), String> {
    sides_at(s, sets, 0)
}

fn sides_at(s: &SetE, sets: SetLookup, depth: usize) -> Result<(usize, usize), String> {
    if depth > MAX_SET_DEPTH {
        return Err("集合の定義の入れ子が深すぎます".into());
    }
    match s {
        SetE::Named(n) => match sets(n) {
            Some(d) => sides_at(&d, sets, depth + 1),
            None => crate::expand::function_sides(n).ok_or_else(|| undefined_set(n)),
        },
        SetE::Builder { point: Expr::Tuple(items), cond } if items.len() >= 2 => {
            let l = split_point(items, cond);
            Ok((l, items.len() - l))
        }
        SetE::Inverse(a) => sides_at(a, sets, depth + 1).map(|(l, r)| (r, l)),
        SetE::Compose(s2, r1) => Ok((sides_at(r1, sets, depth + 1)?.0, sides_at(s2, sets, depth + 1)?.1)),
        SetE::Product(parts) if parts.len() == 2 => Ok((arity(&parts[0], sets)?, arity(&parts[1], sets)?)),
        SetE::Union(a, _) | SetE::Inter(a, _) | SetE::Diff(a, _) | SetE::SymDiff(a, _) | SetE::Complement(a) => sides_at(a, sets, depth + 1),
        _ => match arity(s, sets)? {
            n if n >= 2 && n % 2 == 0 => Ok((n / 2, n / 2)),
            3 => Ok((2, 1)),
            _ => Err("逆関係・合成は、2 つ組（平面の点どうしなら 4 つ組）の集合の関係で使ってください".into()),
        },
    }
}

/// 点の組の、左（定義域の側）の成分の数（文書 13 の RL4）。偶数の組は半分。3 つ組は、後ろの成分が「成分 = 式」の等式で決まる数だけを右にする
/// （矢印の書き方の値の変数。値が 1 つの平面の写像 `(x, y, w) ∣ w = x + y` は左 2・右 1、曲線 `(t, y, w) ∣ y = cos t, w = sin t` は左 1・右 2）。
/// 決まらなければ左 2・右 1（2 変数の関数のグラフ）
pub fn split_point(items: &[Expr], cond: &Formula) -> usize {
    let n = items.len();
    if n % 2 == 0 {
        return n / 2;
    }
    if n != 3 {
        return n - 1;
    }
    let vars: Vec<&str> = items.iter().filter_map(|e| if let Expr::Var(v) = e { Some(v.as_str()) } else { None }).collect();
    if vars.len() != n {
        return 2;
    }
    let mut eqs: Vec<(&Expr, &Expr)> = Vec::new();
    fn top<'a>(f: &'a Formula, out: &mut Vec<(&'a Expr, &'a Expr)>) {
        match f {
            Formula::And(v) => v.iter().for_each(|g| top(g, out)),
            Formula::Chain(c) if c.rels == [Rel::Eq] => out.push((&c.exprs[0], &c.exprs[1])),
            _ => {}
        }
    }
    top(cond, &mut eqs);
    for k in (1..n).rev() {
        let trailing = &vars[n - k..];
        let free = |e: &Expr| !trailing.iter().any(|v| e.uses_var(v));
        let solved = trailing.iter().all(|v| {
            eqs.iter().any(|(a, b)| matches!(a, Expr::Var(n) if n == v) && free(b) || matches!(b, Expr::Var(n) if n == v) && free(a))
        });
        if solved {
            return n - k;
        }
    }
    2
}

fn undefined_set(n: &str) -> String {
    // 自分自身を使う定義（#387）は、その理由
    if let Some(reason) = crate::expand::cycles::broken_reason(n) {
        return reason.to_string();
    }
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
    // 値が組の関数の呼び出し F(x, y) ∈ B は、成分の組にしてから比べる（文書 13 の RL4。1.2 の F(x, y) ∈ 単位円板）
    if let Expr::Apply { .. } = p {
        if matches!(arity(s, sets), Ok(2..)) {
            if let Ok(t @ Expr::Tuple(_)) = crate::expand::expand(p, &crate::eval::Params::default()) {
                return member(&t, s, sets);
            }
        }
    }
    // 点の中の名前の点・入れ子の組（a ≼ p の (a, (x, y))）は、成分の数が合わなければ開く（文書 13 の PO0）
    if let Expr::Tuple(items) = p {
        if items.iter().any(|e| matches!(e, Expr::Tuple(_)) || matches!(e, Expr::Var(v) if crate::expand::defined_point(v).is_some())) {
            let flat = crate::relation::order::flat_points(p);
            if arity(s, sets).is_ok_and(|k| k == flat.len() && k != items.len()) || default_order_name(s, sets).is_some() {
                return member(&Expr::Tuple(flat), s, sets);
            }
        }
    }
    // 定義していない ≼ ≺ ≽ ≻ は既定の順序（実数の ≤・平面の成分ごとの ≤。D13・文書 13 の PO0）
    if let Some(sym) = default_order_name(s, sets) {
        return crate::relation::order::default_order(p, sym);
    }
    let comps = components;
    let chain = |exprs: Vec<Expr>, rels: Vec<Rel>| Formula::Chain(crate::parser::Chain { pos: vec![0; exprs.len()], exprs, rels });
    Ok(match s {
        // 点の名前 1 つの集合 {p ∣ a ≼ p} に平面の点が入る: 条件の p を点の組にする（文書 13 の PO0）
        SetE::Builder { point: Expr::Var(v), cond } if matches!(p, Expr::Tuple(_)) && point_var_dim(v, cond, sets).is_some() => {
            substitute(cond, &|n: &str| (n == v).then(|| p.clone()))
        }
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
                let qs = comps(&named_point(it));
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
        // 逆関係: (p, q) ∈ R⁻¹ は (q, p) ∈ R（文書 13 の RL4）
        SetE::Inverse(a) => {
            let (l, r) = sides(a, sets)?;
            let ps = comps(p);
            if ps.len() != l + r {
                return Err(format!("点の成分の数（{}）が、逆関係の点の成分の数（{}）と違います", ps.len(), l + r));
            }
            let mut swapped = ps[r..].to_vec();
            swapped.extend_from_slice(&ps[..r]);
            member(&tuple_of(swapped), a, sets)?
        }
        // 合成: (p, r) ∈ S ∘ R は ∃q ((p, q) ∈ R ∧ (q, r) ∈ S)。R が y = 式 の写像なら、∃ を消すときの代入で q が消える（RL3）
        SetE::Compose(s2, r1) => {
            let ((rl, rr), (sl, sr)) = (sides(r1, sets)?, sides(s2, sets)?);
            if rr != sl {
                return Err(format!("合成 S ∘ R は、R の値の成分の数（{rr}）と S の定義域の成分の数（{sl}）が同じときだけ使えます"));
            }
            let ps = comps(p);
            if ps.len() != rl + sr {
                return Err(format!("点の成分の数（{}）が、合成の点の成分の数（{}）と違います", ps.len(), rl + sr));
            }
            let qs = placeholders(rr);
            let first = member(&tuple_of(ps[..rl].iter().chain(&qs).cloned().collect()), r1, sets)?;
            let then = member(&tuple_of(qs.iter().chain(&ps[rl..]).cloned().collect()), s2, sets)?;
            // q の範囲: R の終域か S の定義域が端の数の区間なら、その区間（等分点で探すときの範囲。無ければ表示範囲。D10）
            let range = if rr == 1 { carrier_interval(r1, true, sets).or_else(|| carrier_interval(s2, false, sets)) } else { None };
            exists_over(&qs, range, Formula::And(vec![first, then]))?
        }
        // 像: q ∈ f[A] は ∃x ∈ A ((x, q) ∈ f)。A が閉区間なら、それを x の範囲にする（等式 1 本なら中間値の定理で消える。RL3）
        SetE::Image(f, a) => {
            let k = arity(a, sets)?;
            let xs = placeholders(k);
            let range = if k == 1 { exact_interval(a, sets) } else { None };
            let graph = graph_member(f, &xs, &comps(p), sets)?;
            let body = match &range {
                Some((_, _, true)) => graph,
                _ => Formula::And(vec![member(&tuple_of(xs.clone()), a, sets)?, graph]),
            };
            exists_over(&xs, range.map(|(lo, hi, _)| SetE::closed(lo, hi)), body)?
        }
        // 逆像: x ∈ f⁻¹[B] は、f が関数なら f(x) ∈ B、関係なら ∃y ∈ B ((x, y) ∈ f)
        SetE::Preimage(f, b) => {
            if sets(f).is_none() {
                let ps = comps(p);
                return member(&Expr::Apply { name: f.clone(), primes: 0, args: ps }, b, sets);
            }
            let k = sides(&SetE::Named(f.clone()), sets)?.1;
            let ys = placeholders(k);
            let range = if k == 1 { exact_interval(b, sets) } else { None };
            let graph = graph_member(f, &comps(p), &ys, sets)?;
            let body = match &range {
                Some((_, _, true)) => graph,
                _ => Formula::And(vec![member(&tuple_of(ys.clone()), b, sets)?, graph]),
            };
            exists_over(&ys, range.map(|(lo, hi, _)| SetE::closed(lo, hi)), body)?
        }
        // 同値類: p ∈ [a]_R は a R p（文書 13 の QT0）
        // 点の名前の a（定義 P = (1, 1)）は、その組
        SetE::Class(a, r) if matches!(&**a, Expr::Var(v) if crate::expand::defined_point(v).is_some()) => {
            let t = match &**a {
                Expr::Var(v) => crate::expand::defined_point(v).unwrap_or_else(|| (**a).clone()),
                e => e.clone(),
            };
            member(p, &SetE::Class(Box::new(t), r.clone()), sets)?
        }
        SetE::Class(a, r) => match class_relation(r, sets)? {
            ClassRel::Compare(rel) => {
                if matches!(p, Expr::Tuple(_)) || matches!(**a, Expr::Tuple(_)) {
                    return Err(format!("[a]_{r} は、数（座標 1 つ）の同値類だけです"));
                }
                chain(vec![(**a).clone(), p.clone()], vec![rel])
            }
            ClassRel::Named(n, swap) => {
                let (l, rr) = sides(&SetE::Named(n.clone()), sets)?;
                let (na, np) = if swap { (rr, l) } else { (l, rr) };
                let (ca, cp) = (comps(a), comps(p));
                if ca.len() != na {
                    return Err(format!("同値類 [a]_{r} の a の成分の数（{}）が、関係 {r} の点の成分の数（{na}）と違います", ca.len()));
                }
                if cp.len() != np {
                    return Err(format!("点の成分の数（{}）が、同値類 [a]_{r} の点の成分の数（{np}）と違います", cp.len()));
                }
                let items = if swap { cp.into_iter().chain(ca).collect() } else { ca.into_iter().chain(cp).collect() };
                member(&Expr::Tuple(items), &SetE::Named(n), sets)?
            }
        },
        // 順序の集合 ub(S)・lb(S)・maximal(S)・minimal(S)（文書 13 の PO0）
        SetE::Order(op, a, r) => crate::relation::order::member(p, *op, a, r.as_deref(), sets)?,
    })
}

/// 定義していない順序の記号 ≼ ≺ ≽ ≻ の名前の集合なら、その記号（既定の順序で読む。D13・文書 13 の PO0）
fn default_order_name<'a>(s: &'a SetE, sets: SetLookup) -> Option<&'a str> {
    match s {
        SetE::Named(n) if matches!(n.as_str(), "≼" | "≺" | "≽" | "≻") && sets(n).is_none() => Some(n.as_str()),
        _ => None,
    }
}

/// 点の名前 1 つの集合 `{p ∣ 条件}` の p の成分の数を、条件の中の関係の所属 `(…, p, …) ∈ R` から決める（2 以上のときだけ。文書 13 の PO0）。
/// 関係が定義されていればその点の成分の数から、既定の順序（定義していない ≼ など）なら相手の点の成分の数
pub fn point_var_dim(v: &str, cond: &Formula, sets: SetLookup) -> Option<usize> {
    fn find(v: &str, f: &Formula, sets: SetLookup) -> Option<usize> {
        match f {
            Formula::And(list) | Formula::Or(list) => list.iter().find_map(|g| find(v, g, sets)),
            Formula::Not(g) => find(v, g, sets),
            Formula::In(Expr::Tuple(items), SetE::Named(r)) if items.iter().any(|e| matches!(e, Expr::Var(n) if n == v)) => {
                let others: usize = items.iter().filter(|e| !matches!(e, Expr::Var(n) if n == v)).map(|e| crate::relation::order::flat_points(e).len()).sum();
                let k = match sets(r) {
                    Some(d) => arity(&d, sets).ok()?.checked_sub(others)?,
                    None if matches!(r.as_str(), "≼" | "≺" | "≽" | "≻") && items.len() == 2 => others,
                    None => return None,
                };
                (k >= 2).then_some(k)
            }
            _ => None,
        }
    }
    find(v, cond, sets)
}

/// 点の成分（組でなければ 1 つ）
fn components(e: &Expr) -> Vec<Expr> {
    match e {
        Expr::Tuple(items) => items.clone(),
        _ => vec![e.clone()],
    }
}

/// 名前の点（定義 P = (1, 2)）なら組に開いたもの、でなければそのもの（#289。波括弧の並びの要素）
fn named_point(e: &Expr) -> Expr {
    match e {
        Expr::Var(n) => crate::expand::defined_point(n).unwrap_or_else(|| e.clone()),
        _ => e.clone(),
    }
}

/// 成分の並びを点に（1 つならそのもの）
fn tuple_of(mut v: Vec<Expr>) -> Expr {
    if v.len() == 1 { v.remove(0) } else { Expr::Tuple(v) }
}

/// 成分 k 個の標準の点（x・(x, y)・(x, y, z)・(x, y, z, w)。文書 13 の RL4 の逆関係・合成・像・逆像を {点 | 条件} に開くとき）
pub fn standard_point(k: usize) -> Result<Expr, String> {
    const NAMES: [&str; 4] = ["x", "y", "z", "w"];
    if k == 0 || k > NAMES.len() {
        return Err(format!("{k} 個の成分の点の集合は、ここでは描けません"));
    }
    Ok(tuple_of(NAMES[..k].iter().map(|n| Expr::Var(n.to_string())).collect()))
}

/// ∃ で束縛する変数の仮の名前（利用者は書けない名前。[`exists_over`] が読める名前に変える）
const PLACEHOLDER: &str = "#q";

/// 呼ぶたびに違う番号の仮の名前。前は毎回 #q0 からで、3 つ以上の合成 R ∘ R ∘ R の内と外の中間の点が同じ名前になった（文書 26 の SN3）
fn placeholders(n: usize) -> Vec<Expr> {
    thread_local! {
        static NEXT: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
    }
    let first = NEXT.with(|c| c.replace(c.get().wrapping_add(n)));
    (0..n).map(|k| Expr::Var(format!("{PLACEHOLDER}{}", first.wrapping_add(k)))).collect()
}

/// (x, y) ∈ f のグラフの条件（文書 13 の RL4）: f が集合なら (x, y) ∈ f、関数なら y = f(x)（値が組なら組どうしの等式。∃ を消すときに成分に分かれる）
fn graph_member(f: &str, xs: &[Expr], ys: &[Expr], sets: SetLookup) -> Result<Formula, String> {
    if sets(f).is_some() {
        return member(&tuple_of(xs.iter().chain(ys).cloned().collect()), &SetE::Named(f.to_string()), sets);
    }
    if crate::expand::function_sides(f).is_none() {
        return Err(format!("{f} は定義されていません（像・逆像には、関数か関係の名前を使ってください）"));
    }
    let value = Expr::Apply { name: f.to_string(), primes: 0, args: xs.to_vec() };
    Ok(Formula::Chain(crate::parser::Chain { exprs: vec![tuple_of(ys.to_vec()), value], rels: vec![Rel::Eq], pos: vec![0, 0] }))
}

/// 仮の名前 `qs`（[`placeholders`] が作ったもの。ほかの仮の名前は外側のもので、触らない）を ∃ で束縛する（文書 13 の RL4）。名前は、中身・座標・定義と重ならない読める名前（q・s・r…）に変える。
/// `range` は 1 つ目の変数の範囲（数とパラメータの式を端とする区間）
fn exists_over(qs: &[Expr], range: Option<SetE>, body: Formula) -> Result<Formula, String> {
    let n = qs.len();
    let mut taken = Vec::new();
    body.collect_vars(&mut taken);
    let defined = crate::expand::names();
    let mut names: Vec<String> = Vec::new();
    for candidate in ["q", "s", "r", "p", "k", "m", "n", "b", "c", "d", "g", "h"] {
        if names.len() == n {
            break;
        }
        if !taken.iter().any(|t| t == candidate) && !defined.iter().any(|d| d == candidate) {
            names.push(candidate.to_string());
        }
    }
    while names.len() < n {
        let mut fresh = format!("q{}", "'".repeat(names.len() + 1));
        while taken.contains(&fresh) || names.contains(&fresh) {
            fresh.push('\'');
        }
        names.push(fresh);
    }
    let body = substitute(&body, &|v: &str| qs.iter().position(|q| matches!(q, Expr::Var(n) if n == v)).map(|k| Expr::Var(names[k].clone())));
    let mut out = body;
    for (k, var) in names.iter().enumerate().rev() {
        let range = range.clone().filter(|_| k == 0).map(Box::new);
        out = Formula::Quant { exists: true, var: var.clone(), range, body: Box::new(out) };
    }
    Ok(out)
}

/// 集合が区間（名前・`{x ∣ a ≤ x ≤ b}` も）なら、その端と、閉区間か。端は座標を含まない式だけ（∃ の範囲にするため）
fn exact_interval(s: &SetE, sets: SetLookup) -> Option<(Expr, Expr, bool)> {
    let free = |e: &Expr| {
        let mut vs = Vec::new();
        e.collect_vars(&mut vs);
        !vs.iter().any(|v| crate::equation::coord_index(v).is_some() || v.starts_with(PLACEHOLDER))
    };
    let (lo, hi, closed) = match s {
        SetE::Interval { lo, hi, lo_open, hi_open } => (lo.clone(), hi.clone(), !lo_open && !hi_open),
        SetE::Named(n) => return exact_interval(&sets(n)?, sets),
        SetE::Builder { point: Expr::Var(v), cond } => match &**cond {
            Formula::Chain(c) if c.exprs.len() == 3 && matches!(&c.exprs[1], Expr::Var(w) if w == v) => {
                let up = c.rels.iter().all(|r| matches!(r, Rel::Lt | Rel::Le));
                let down = c.rels.iter().all(|r| matches!(r, Rel::Gt | Rel::Ge));
                let closed = c.rels.iter().all(|r| matches!(r, Rel::Le | Rel::Ge));
                match (up, down) {
                    (true, _) => (c.exprs[0].clone(), c.exprs[2].clone(), closed),
                    (_, true) => (c.exprs[2].clone(), c.exprs[0].clone(), closed),
                    _ => return None,
                }
            }
            _ => return None,
        },
        _ => return None,
    };
    (free(&lo) && free(&hi)).then_some((lo, hi, closed))
}

/// 関係 r の終域（`right`）か定義域の台 `(x, y) ∈ A × B` が区間なら、その端（合成の中間の点の範囲）
fn carrier_interval(r: &SetE, right: bool, sets: SetLookup) -> Option<SetE> {
    let SetE::Named(n) = r else { return None };
    let SetE::Builder { point, cond } = sets(n)? else { return None };
    let Expr::Tuple(items) = &point else { return None };
    let left = split_point(items, &cond);
    let product = |f: &Formula| match f {
        Formula::In(q, SetE::Product(parts)) if *q == point => Some(parts.clone()),
        _ => None,
    };
    let parts = match &*cond {
        Formula::And(v) => v.iter().find_map(product)?,
        f => product(f)?,
    };
    let part = match (parts.len(), right) {
        (2, true) => &parts[1],
        (2, false) => &parts[0],
        (n, true) if n == items.len() && items.len() - left == 1 => &parts[n - 1],
        (n, false) if n == items.len() && left == 1 => &parts[0],
        _ => return None,
    };
    exact_interval(part, sets).map(|(lo, hi, _)| SetE::closed(lo, hi))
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
        // ∃・∀ の変数は、中身の中で外の同じ名前を隠す。入れる式がその名前を使うなら、束縛する変数の名前を変えてから入れる（取り込まない）
        Formula::Quant { exists, var, range, body } => {
            let mut free = Vec::new();
            body.collect_vars(&mut free);
            let captures = free.iter().filter(|v| *v != var).any(|v| s(v).is_some_and(|e| e.uses_var(var)));
            let (var, body) = if captures {
                let mut taken = free.clone();
                free.iter().filter_map(|v| s(v)).for_each(|e| e.collect_vars(&mut taken));
                let mut fresh = format!("{var}'");
                while taken.contains(&fresh) {
                    fresh.push('\'');
                }
                let renamed = substitute(body, &|v: &str| (v == var).then(|| Expr::Var(fresh.clone())));
                (fresh, renamed)
            } else {
                (var.clone(), (**body).clone())
            };
            let inner = |v: &str| if v == var { None } else { s(v) };
            Formula::Quant {
                exists: *exists,
                range: range.as_ref().map(|r| Box::new(substitute_set(r, s))),
                body: Box::new(substitute(&body, &inner)),
                var,
            }
        }
    }
}

fn substitute_set(set: &SetE, s: &dyn Fn(&str) -> Option<Expr>) -> SetE {
    let b = |x: &SetE| Box::new(substitute_set(x, s));
    match set {
        SetE::Builder { point, cond } => {
            // 束縛の名前は [`crate::bound`] が決める。ほかの名前（外の ⋃ の番号）は、要素の中にも入れる（文書 26 の SN3）
            let mut elements = Vec::new();
            point.collect_vars(&mut elements);
            let mut bound = crate::bound::names_under(point, cond, &|_| false, &|n| s(n).is_some());
            bound.retain(|n| elements.contains(n));
            let mut free = elements.clone();
            cond.collect_vars(&mut free);
            free.retain(|v| !bound.contains(v));
            let mut put = Vec::new();
            free.iter().filter_map(|v| s(v)).for_each(|e| e.collect_vars(&mut put));
            // 入れる式が束縛の名前を使うなら、束縛の名前を変えてから入れる（∃ と同じ。取り込まない）
            let renamed: Vec<(String, Expr)> = bound
                .iter()
                .filter(|n| put.contains(n))
                .map(|n| {
                    let mut fresh = format!("{n}'");
                    while free.contains(&fresh) || put.contains(&fresh) || bound.contains(&fresh) {
                        fresh.push('\'');
                    }
                    (n.clone(), Expr::Var(fresh))
                })
                .collect();
            let inner = |v: &str| match renamed.iter().find(|(n, _)| n == v) {
                Some((_, e)) => Some(e.clone()),
                None if bound.iter().any(|n| n == v) => None,
                None => s(v),
            };
            SetE::Builder { point: point.substitute(&inner), cond: Box::new(substitute(cond, &inner)) }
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
        SetE::Inverse(x) => SetE::Inverse(b(x)),
        SetE::Compose(x, y) => SetE::Compose(b(x), b(y)),
        SetE::Image(f, x) => SetE::Image(f.clone(), b(x)),
        SetE::Preimage(f, x) => SetE::Preimage(f.clone(), b(x)),
        SetE::Class(a, r) => SetE::Class(Box::new(a.substitute(s)), r.clone()),
        SetE::Order(op, a, r) => SetE::Order(*op, b(a), r.clone()),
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
        // 描く道では [`eliminate`] が先に消す。ここに残るのは、積分の範囲・和の添字の条件など
        Formula::Quant { exists, .. } => {
            let sym = if *exists { "∃" } else { "∀" };
            return Err(format!("{sym} は、ここではまだ使えません（積分の範囲・和の添字の条件などの中）"));
        }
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
        Formula::In(..) | Formula::Set(_) | Formula::Big { .. } | Formula::Quant { .. } => Nnf::False, // resolve の後には残らない
    }
}

/// 「または」のかたまりが多すぎるときの誤りの文。`about` は刈り込んだ後のかたまりの数の目安（[`dnf_size`]）
pub fn too_many_clauses(about: u64) -> String {
    format!("条件が複雑すぎます（「または」で分けると約 {about} 個になり、{MAX_CLAUSES} 個を超えます）")
}

/// 数だけの式の値（四則・整数のべき・π・e。有限のときだけ）。原子の矛盾を見るのに使う
fn number(e: &Expr) -> Option<f64> {
    use crate::parser::{BinOp, Constant};
    let v = match e {
        Expr::Num(v) => *v,
        Expr::Const(Constant::Pi) => std::f64::consts::PI,
        Expr::Const(Constant::E) => std::f64::consts::E,
        Expr::Neg(a) => -number(a)?,
        Expr::Bin(op, a, b) => {
            let (x, y) = (number(a)?, number(b)?);
            match op {
                BinOp::Add => x + y,
                BinOp::Sub => x - y,
                BinOp::Mul => x * y,
                BinOp::Div => x / y,
                BinOp::Pow if y.fract() == 0.0 && y.abs() <= 64.0 => x.powi(y as i32),
                _ => return None,
            }
        }
        _ => return None,
    };
    v.is_finite().then_some(v)
}

/// 原子を「式 ⋚ 数」と見たときの、式の値の制限
#[derive(Clone, Copy)]
enum Bound {
    /// 数 < 式（`true`）・数 ≤ 式（`false`）
    Lower(f64, bool),
    /// 式 < 数（`true`）・式 ≤ 数（`false`）
    Upper(f64, bool),
    Eq(f64),
    Ne(f64),
}

/// 片方が数の原子の (数でない側の式, 制限)
fn bound(l: &Lit) -> Option<(&Expr, Bound)> {
    match (number(&l.l), number(&l.r)) {
        (None, Some(c)) => Some((
            &l.l,
            match l.op {
                Op::Lt => Bound::Upper(c, true),
                Op::Le => Bound::Upper(c, false),
                Op::Eq => Bound::Eq(c),
                Op::Ne => Bound::Ne(c),
            },
        )),
        (Some(c), None) => Some((
            &l.r,
            match l.op {
                Op::Lt => Bound::Lower(c, true),
                Op::Le => Bound::Lower(c, false),
                Op::Eq => Bound::Eq(c),
                Op::Ne => Bound::Ne(c),
            },
        )),
        _ => None,
    }
}

/// 2 つの原子が同時には成り立たないことが、式を見るだけで分かるか（D12。刈り込みで答えの集合を変えないために、確かなときだけ）:
/// 同じ 2 つの式の 等式と ≠・< 、a < b と b ≤ a（互いの否定）・a < b と b < a、
/// 同じ式を数と比べる 2 つの原子（y = 0 と y ≠ 0・y < 0、x ≤ 1/3 と x ≥ 2/3）。
/// 式が定義されない点では両方とも成り立たないので、そこでも答えは変わらない
fn contradicts(p: &Lit, q: &Lit) -> bool {
    let same = p.l == q.l && p.r == q.r;
    let swapped = p.l == q.r && p.r == q.l;
    let opposed = match (p.op, q.op) {
        (Op::Eq, Op::Ne) | (Op::Ne, Op::Eq) => same || swapped,
        (Op::Eq, Op::Lt) | (Op::Lt, Op::Eq) => same || swapped,
        (Op::Lt, Op::Lt) => swapped,
        (Op::Lt, Op::Le) | (Op::Le, Op::Lt) => swapped,
        _ => false,
    };
    if opposed {
        return true;
    }
    let (Some((e, a)), Some((f, b))) = (bound(p), bound(q)) else { return false };
    if e != f {
        return false;
    }
    // 下限と上限が交わらない（区間の 2 つの端）
    let apart = |lo: f64, lo_strict: bool, hi: f64, hi_strict: bool| lo > hi || (lo == hi && (lo_strict || hi_strict));
    match (a, b) {
        (Bound::Eq(u), Bound::Eq(v)) => u != v,
        (Bound::Eq(u), Bound::Ne(v)) | (Bound::Ne(v), Bound::Eq(u)) => u == v,
        (Bound::Eq(u), Bound::Lower(c, s)) | (Bound::Lower(c, s), Bound::Eq(u)) => apart(c, s, u, false),
        (Bound::Eq(u), Bound::Upper(c, s)) | (Bound::Upper(c, s), Bound::Eq(u)) => apart(u, false, c, s),
        (Bound::Lower(c, s), Bound::Upper(d, t)) | (Bound::Upper(d, t), Bound::Lower(c, s)) => apart(c, s, d, t),
        _ => false,
    }
}

/// かたまり `a` に `b` の原子を足す。矛盾する原子があれば None（そのかたまりは空集合なので捨てる）。同じ原子は 1 つにする
fn join(a: &[Lit], b: &[Lit]) -> Option<Vec<Lit>> {
    let mut c = a.to_vec();
    for l in b {
        if c.iter().any(|m| contradicts(m, l)) {
            return None;
        }
        if !c.contains(l) {
            c.push(l.clone());
        }
    }
    Some(c)
}

/// かたまりの並びに足す（原子の並びだけ違う同じかたまりは 1 つにする。原子は [`join`] で重ならない）
fn push_clause(out: &mut Vec<Vec<Lit>>, c: Vec<Lit>) {
    if !out.iter().any(|d| d.len() == c.len() && c.iter().all(|l| d.contains(l))) {
        out.push(c);
    }
}

/// 選言標準形: かたまり（原子の「かつ」）の並び。空の並びは「偽」、空のかたまりは「真」。
/// かたまりを作るたびに矛盾するかたまりを捨て、同じかたまりを 1 つにする（D12）。`cap` 個を超えれば None
fn dnf(f: &Nnf, cap: usize) -> Option<Vec<Vec<Lit>>> {
    Some(match f {
        Nnf::True => vec![Vec::new()],
        Nnf::False => Vec::new(),
        Nnf::Lit(l) => vec![vec![l.clone()]],
        Nnf::Or(v) => {
            let mut out = Vec::new();
            for g in v {
                for c in dnf(g, cap)? {
                    push_clause(&mut out, c);
                }
                if out.len() > cap {
                    return None;
                }
            }
            out
        }
        Nnf::And(v) => {
            let mut acc: Vec<Vec<Lit>> = vec![Vec::new()];
            for g in v {
                let d = dnf(g, cap)?;
                let mut next = Vec::new();
                for a in &acc {
                    for b in &d {
                        if let Some(c) = join(a, b) {
                            push_clause(&mut next, c);
                            if next.len() > cap {
                                return None;
                            }
                        }
                    }
                }
                acc = next;
            }
            acc
        }
    })
}

/// 刈り込む前の初めのかたまり（偽なら None）
fn first_raw(f: &Nnf) -> Option<Vec<Lit>> {
    match f {
        Nnf::True => Some(Vec::new()),
        Nnf::False => None,
        Nnf::Lit(l) => Some(vec![l.clone()]),
        Nnf::Or(v) => v.iter().find_map(first_raw),
        Nnf::And(v) => v.iter().map(first_raw).collect::<Option<Vec<_>>>().map(|cs| cs.concat()),
    }
}

/// 刈り込む前のかたまりの数（「または」は和、「かつ」は積。大きすぎれば飽和）
fn raw_size(f: &Nnf) -> u64 {
    match f {
        Nnf::True | Nnf::Lit(_) => 1,
        Nnf::False => 0,
        Nnf::Or(v) => v.iter().fold(0u64, |s, g| s.saturating_add(raw_size(g))),
        Nnf::And(v) => v.iter().fold(1u64, |s, g| s.saturating_mul(raw_size(g))),
    }
}

/// 上限を超えた式の、刈り込んだ後のかたまりの数の目安（上限の 16 倍までは数え、それより多ければ刈り込む前の数）
fn dnf_size(f: &Nnf) -> u64 {
    match dnf(f, MAX_CLAUSES * 16) {
        Some(v) => v.len() as u64,
        None => raw_size(f).max(MAX_CLAUSES as u64 * 16 + 1),
    }
}

/// 論理式を選言標準形にする。`coords` は表示中の座標の名前、`sets` は集合の名前の定義
pub fn clauses(f: &Formula, coords: &[String], sets: SetLookup) -> Result<Vec<Vec<Lit>>, String> {
    let resolved = resolve(f, coords, sets)?;
    let n = nnf(&resolved, false);
    let mut out = dnf(&n, MAX_CLAUSES).ok_or_else(|| too_many_clauses(dnf_size(&n)))?;
    // 全部のかたまりが矛盾したら、刈り込む前の初めのかたまりを 1 つ残す（空集合の式として今までどおり描く。
    // x > 0 ∧ x < 0 の領域の行は、空集合の「開いていて閉じている」の説明になる）
    if out.is_empty() {
        out.extend(first_raw(&n));
    }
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

/// 集合の定義をたどる深さの上限。輪・深すぎる入れ子は定義を読む所で止めてある（`expand/cycles.rs`）ので、ふつうは届かない
/// （1 段で名前と内包の 2 つ、逆関係などの節でも 1 つ数えるので、定義の段の上限の何倍か）
const MAX_SET_DEPTH: usize = 8 * crate::expand::cycles::MAX_NESTING;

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
            SetE::Complement(a) | SetE::Inverse(a) | SetE::Image(_, a) | SetE::Preimage(_, a) => go(a, sets, depth),
            SetE::Compose(a, b) => go(a, sets, depth) || go(b, sets, depth),
            SetE::Class(_, r) => sets(r).is_some_and(|d| go(&d, sets, depth + 1)),
            SetE::Order(_, a, _) => go(a, sets, depth),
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
            Formula::Quant { range, body, .. } => range.as_ref().is_some_and(|s| go(s, sets, depth)) || formula_go(body, sets, depth),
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
        Formula::Quant { range, body, .. } => range.as_ref().is_some_and(|s| set_has_topology(s, sets)) || has_topology(body, sets),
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
        Formula::Quant { .. } => return Err("∂・閉包・内部・外部は、∃・∀ の中ではまだ使えません".into()),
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
        return Err("集合の定義の入れ子が深すぎます".into());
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
        SetE::Inverse(_) | SetE::Compose(..) | SetE::Image(..) | SetE::Preimage(..) | SetE::Class(..) | SetE::Order(..) => {
            return Err("逆関係・合成・像・逆像・同値類・上界の集合の中の ∂・閉包・内部は、まだ使えません".into())
        }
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

// ---- ∃・∀ を消す（文書 13 の RL3） ----

/// ∃・∀ を消すときの設定
pub struct QuantOptions {
    /// 等分点で近似するときの等分の数（範囲で重ねる枚数と同じ）。等分点の ∃・∀ を 2 段重ねるときは、半分にして計算し直す
    pub samples: usize,
    /// 範囲の無い ∃・∀（`\exists a\in\mathbb R`）を等分点で探す範囲（表示範囲の横と縦の広いほう。文書 13 の D10）
    pub view: (f64, f64),
    /// 表示中の座標の名前（集合そのもの `S` が書かれたときの点）
    pub coords: Vec<String>,
}

/// 論理式が ∃・∀ を含むか（名前の集合は定義をたどる）
pub fn has_quantifier(f: &Formula, sets: SetLookup) -> bool {
    formula_has_quantifier(f, sets, 0)
}

fn formula_has_quantifier(f: &Formula, sets: SetLookup, depth: usize) -> bool {
    match f {
        Formula::Quant { .. } => true,
        Formula::In(_, s) | Formula::Set(s) => set_has_quantifier(s, sets, depth),
        Formula::Not(a) => formula_has_quantifier(a, sets, depth),
        Formula::And(v) | Formula::Or(v) => v.iter().any(|g| formula_has_quantifier(g, sets, depth)),
        Formula::Xor(a, b) | Formula::Iff(a, b) | Formula::Implies(a, b) | Formula::Nand(a, b) | Formula::Nor(a, b) => {
            formula_has_quantifier(a, sets, depth) || formula_has_quantifier(b, sets, depth)
        }
        Formula::Big { cond, body, .. } => formula_has_quantifier(cond, sets, depth) || formula_has_quantifier(body, sets, depth),
        Formula::True | Formula::False | Formula::Chain(_) | Formula::Ne(..) => false,
    }
}

fn set_has_quantifier(s: &SetE, sets: SetLookup, depth: usize) -> bool {
    if depth > MAX_SET_DEPTH {
        return false;
    }
    match s {
        SetE::Named(n) => sets(n).is_some_and(|d| set_has_quantifier(&d, sets, depth + 1)),
        SetE::Builder { cond, .. } => formula_has_quantifier(cond, sets, depth + 1),
        SetE::Product(parts) => parts.iter().any(|p| set_has_quantifier(p, sets, depth)),
        SetE::Union(a, b) | SetE::Inter(a, b) | SetE::Diff(a, b) | SetE::SymDiff(a, b) => {
            set_has_quantifier(a, sets, depth) || set_has_quantifier(b, sets, depth)
        }
        SetE::Complement(a) | SetE::Boundary(a) | SetE::Closure(a) | SetE::Interior(a) | SetE::Exterior(a) => set_has_quantifier(a, sets, depth),
        SetE::Finite(_) | SetE::Interval { .. } | SetE::Numbers(_) | SetE::Empty => false,
        // 合成・像・関係の逆像は ∃ に開く（文書 13 の RL4）
        SetE::Compose(..) | SetE::Image(..) => true,
        SetE::Preimage(f, b) => sets(f).is_some() || set_has_quantifier(b, sets, depth),
        SetE::Inverse(a) => set_has_quantifier(a, sets, depth),
        SetE::Class(_, r) => sets(r).is_some_and(|d| set_has_quantifier(&d, sets, depth + 1)),
        // 順序の集合（文書 13 の PO0）は、S が有限集合で関係に ∃ があるときだけ
        SetE::Order(_, a, r) => set_has_quantifier(a, sets, depth) || r.as_deref().and_then(|r| sets(r)).is_some_and(|d| set_has_quantifier(&d, sets, depth + 1)),
    }
}

/// 集合が（名前の定義をたどって）逆関係・合成・像・逆像を含むか（文書 13 の RL4）
pub fn set_reaches_derived(s: &SetE, sets: SetLookup) -> bool {
    fn go(s: &SetE, sets: SetLookup, depth: usize) -> bool {
        if depth > MAX_SET_DEPTH {
            return false;
        }
        match s {
            SetE::Inverse(_) | SetE::Compose(..) | SetE::Image(..) | SetE::Preimage(..) | SetE::Class(..) | SetE::Order(..) => true,
            SetE::Named(n) => sets(n).is_some_and(|d| go(&d, sets, depth + 1)),
            SetE::Product(parts) => parts.iter().any(|p| go(p, sets, depth)),
            SetE::Union(a, b) | SetE::Inter(a, b) | SetE::Diff(a, b) | SetE::SymDiff(a, b) => go(a, sets, depth) || go(b, sets, depth),
            SetE::Complement(a) | SetE::Boundary(a) | SetE::Closure(a) | SetE::Interior(a) | SetE::Exterior(a) => go(a, sets, depth),
            SetE::Builder { .. } | SetE::Finite(_) | SetE::Interval { .. } | SetE::Numbers(_) | SetE::Empty => false,
        }
    }
    go(s, sets, 0)
}

/// 逆関係・合成・像・逆像の中身の名前が使えるか（文書 13 の RL4）: 名前の集合は `is_set`、像・逆像の f は `is_map`（関係・写像の集合か関数）。
/// `h = f ∘ g`（関数の合成）・`x^(-1)` を集合の行と読まないため
pub fn derived_operands(s: &SetE, is_set: &dyn Fn(&str) -> bool, is_map: &dyn Fn(&str) -> bool) -> bool {
    let go = |t: &SetE| derived_operands(t, is_set, is_map);
    match s {
        SetE::Named(n) => is_set(n),
        SetE::Image(f, a) | SetE::Preimage(f, a) => is_map(f) && go(a),
        // 同値類 [a]_R（文書 13 の QT0）: R は関係の名前・記号か比較
        SetE::Class(_, r) => is_set(r) || ["≤", "<", "≥", ">", "=", "≽", "≼", "≻", "≺"].contains(&r.as_str()),
        // 順序の集合（文書 13 の PO0）
        SetE::Order(_, a, r) => go(a) && r.as_deref().is_none_or(|r| is_set(r) || ["≤", "≥", "≽", "≼", "≻", "≺"].contains(&r)),
        SetE::Inverse(a) | SetE::Complement(a) | SetE::Boundary(a) | SetE::Closure(a) | SetE::Interior(a) | SetE::Exterior(a) => go(a),
        SetE::Compose(a, b) | SetE::Union(a, b) | SetE::Inter(a, b) | SetE::Diff(a, b) | SetE::SymDiff(a, b) => go(a) && go(b),
        SetE::Product(parts) => parts.iter().all(go),
        SetE::Builder { .. } | SetE::Finite(_) | SetE::Interval { .. } | SetE::Numbers(_) | SetE::Empty => true,
    }
}

/// 論理式の中の ∃・∀ を、内側から消した論理式と、説明に出す注記（文書 13 の RL3・計画の 2.6）。
/// かたまり（選言標準形の「かつ」）ごとに、束縛した変数 a を次の順で消す。否定は、消した結果に掛ける
/// - ∃ で、a を含む原子が等式 1 本で a について 2 次以下（範囲が有限）: 中間値の定理 $\min_a F \le 0 \le \max_a F$（正確。
///   行の先頭の「範囲で重ねる」の境目 [`crate::sweep`] と同じ式）
/// - ∃ で、a について解ける等式がある: 解を入れて消す（代入。範囲は解への不等式、解が複数なら「または」。正確）
/// - ∃ で、a を含む原子が不等式だけ: $\min_a \max_j g_j \le 0$。∀ は、不等式だけのかたまりの「または」を
///   $G = \min_c \max_j g_{cj}$ にして $\max_a G \le 0$（a について 2 次以下なら正確、ほかは等分点と放物線の近似で注記）。
///   ∀ の ≠ は $\lnot\exists a\,\lnot(\dots)$ にして代入で消す
/// - 範囲の無い ∃・∀ を等分点で探すときは、表示範囲の横と縦の広いほう（注記に範囲を出す）
///
/// 等分点で近似する ∃・∀ が 2 段重なれば、等分の数を半分にして作り直す。3 段以上は誤り
pub fn eliminate(f: &Formula, params: &crate::eval::Params, opts: &QuantOptions, sets: SetLookup) -> Result<(Formula, Vec<String>), String> {
    if !has_quantifier(f, sets) {
        return Ok((f.clone(), Vec::new()));
    }
    let run = |n: usize| -> Result<(Formula, Vec<String>), String> {
        let mut e = Eliminator { params, opts, sets, n, bound: Vec::new(), notes: Vec::new() };
        let out = e.formula(f, 0)?;
        Ok((out, e.notes))
    };
    let (out, notes) = run(opts.samples.max(2))?;
    match formula_sweep_depth(&out) {
        0 | 1 => Ok((out, notes)),
        2 => run((opts.samples / 2).max(2)),
        _ => Err("∃・∀ の入れ子は 2 段まで（等分点で近似する ∃・∀ を 3 段以上重ねると、計算が重すぎます）".into()),
    }
}

/// 論理式の中の、等分点で近似する範囲の最小の節（[`crate::sweep::OP`]）の重なりの深さ
fn formula_sweep_depth(f: &Formula) -> usize {
    let deepest = std::cell::Cell::new(0);
    f.rewrite_exprs(&|e| {
        deepest.set(deepest.get().max(sweep_depth(e)));
        Some(e.clone())
    });
    deepest.get()
}

fn sweep_depth(e: &Expr) -> usize {
    let deepest = std::cell::Cell::new(0);
    e.rewrite(&|x| {
        if let Expr::Binder { op, args, body, .. } = x {
            if op == crate::sweep::OP {
                let approx = !matches!(args.get(3), Some(Expr::Num(v)) if *v != 0.0);
                deepest.set(deepest.get().max(approx as usize + sweep_depth(body)));
                return Some(x.clone());
            }
        }
        None
    });
    deepest.get()
}

/// 原子を論理式に
fn lit_formula(l: Lit) -> Formula {
    let rel = match l.op {
        Op::Lt => Rel::Lt,
        Op::Le => Rel::Le,
        Op::Eq => Rel::Eq,
        Op::Ne => return Formula::Ne(l.l, l.r),
    };
    Formula::Chain(crate::parser::Chain { exprs: vec![l.l, l.r], rels: vec![rel], pos: vec![0, 0] })
}

/// 「かつ」・「または」（1 つならそのもの）
fn and_of(mut v: Vec<Formula>) -> Formula {
    if v.len() == 1 { v.pop().unwrap_or(Formula::True) } else { Formula::And(v) }
}

fn or_of(mut v: Vec<Formula>) -> Formula {
    if v.len() == 1 { v.pop().unwrap_or(Formula::False) } else { Formula::Or(v) }
}

/// 原子が変数を使うか
fn lit_uses(l: &Lit, var: &str) -> bool {
    l.l.uses_var(var) || l.r.uses_var(var)
}

/// 組どうしの等式 `(x, y) = (t, t²)` を成分ごとの等式に分ける
fn split_tuples(c: Vec<Lit>) -> Vec<Lit> {
    c.into_iter()
        .flat_map(|l| match (&l.l, &l.r, l.op) {
            (Expr::Tuple(a), Expr::Tuple(b), Op::Eq) if a.len() == b.len() => {
                a.iter().zip(b).map(|(p, q)| Lit { l: p.clone(), op: Op::Eq, r: q.clone() }).collect()
            }
            _ => vec![l],
        })
        .collect()
}

/// 範囲の端の値（±∞ も。数とパラメータで書けていなければ None）
fn end_value(e: &Expr, params: &crate::eval::Params) -> Option<f64> {
    match e {
        Expr::Num(v) if v.is_infinite() => Some(*v),
        Expr::Neg(a) => match &**a {
            Expr::Num(v) if v.is_infinite() => Some(-*v),
            _ => crate::expand::numbers(std::slice::from_ref(e), params).map(|v| v[0]),
        },
        _ => crate::expand::numbers(std::slice::from_ref(e), params).map(|v| v[0]),
    }
}

struct Eliminator<'a> {
    params: &'a crate::eval::Params,
    opts: &'a QuantOptions,
    sets: SetLookup<'a>,
    /// 等分点の数
    n: usize,
    /// 外側で束縛している変数（展開するとき、同じ名前のパラメータを入れない）
    bound: Vec<String>,
    notes: Vec<String>,
}

impl Eliminator<'_> {
    fn note(&mut self, s: String) {
        if !self.notes.contains(&s) {
            self.notes.push(s);
        }
    }

    /// パラメータから、束縛している変数を除いたもの
    fn params(&self) -> crate::eval::Params {
        let mut ps = self.params.clone();
        for b in &self.bound {
            ps.remove(b);
        }
        ps
    }

    fn formula(&mut self, f: &Formula, depth: usize) -> Result<Formula, String> {
        let b = |me: &mut Self, g: &Formula| me.formula(g, depth).map(Box::new);
        Ok(match f {
            Formula::True | Formula::False | Formula::Chain(_) | Formula::Ne(..) => f.clone(),
            Formula::Not(a) => Formula::Not(b(self, a)?),
            Formula::And(v) => Formula::And(v.iter().map(|g| self.formula(g, depth)).collect::<Result<_, _>>()?),
            Formula::Or(v) => Formula::Or(v.iter().map(|g| self.formula(g, depth)).collect::<Result<_, _>>()?),
            Formula::Xor(x, y) => Formula::Xor(b(self, x)?, b(self, y)?),
            Formula::Iff(x, y) => Formula::Iff(b(self, x)?, b(self, y)?),
            Formula::Implies(x, y) => Formula::Implies(b(self, x)?, b(self, y)?),
            Formula::Nand(x, y) => Formula::Nand(b(self, x)?, b(self, y)?),
            Formula::Nor(x, y) => Formula::Nor(b(self, x)?, b(self, y)?),
            // 逆関係・合成・像・逆像の所属は、条件（合成・像は ∃）に開いてから消す（文書 13 の RL4）
            Formula::In(p, s) if set_reaches_derived(s, self.sets) && !set_has_topology(s, self.sets) => {
                if depth > MAX_SET_DEPTH {
                    return Err("集合の定義が深すぎます（自分自身を使っていませんか）".into());
                }
                let opened = member(p, s, self.sets)?;
                self.formula(&opened, depth + 1)?
            }
            Formula::In(p, s) => Formula::In(p.clone(), self.set(s, depth)?),
            Formula::Set(s) => Formula::Set(self.set(s, depth)?),
            Formula::Big { or, vars, cond, body } => Formula::Big { or: *or, vars: vars.clone(), cond: b(self, cond)?, body: b(self, body)? },
            Formula::Quant { exists, var, range, body } => self.quant(*exists, var, range.as_deref(), body, depth)?,
        })
    }

    /// 集合の中の ∃・∀ を消す。∃・∀ を含む名前の集合は、定義を開く
    fn set(&mut self, s: &SetE, depth: usize) -> Result<SetE, String> {
        if !set_has_quantifier(s, self.sets, 0) {
            return Ok(s.clone());
        }
        if depth > MAX_SET_DEPTH {
            return Err("集合の定義が深すぎます（自分自身を使っていませんか）".into());
        }
        let b = |me: &mut Self, x: &SetE| me.set(x, depth).map(Box::new);
        Ok(match s {
            SetE::Named(n) => match (self.sets)(n) {
                Some(d) => self.set(&d, depth + 1)?,
                None => s.clone(),
            },
            SetE::Builder { point, cond } => SetE::Builder { point: point.clone(), cond: Box::new(self.formula(cond, depth + 1)?) },
            SetE::Product(parts) => SetE::Product(parts.iter().map(|p| self.set(p, depth)).collect::<Result<_, _>>()?),
            SetE::Union(x, y) => SetE::Union(b(self, x)?, b(self, y)?),
            SetE::Inter(x, y) => SetE::Inter(b(self, x)?, b(self, y)?),
            SetE::Diff(x, y) => SetE::Diff(b(self, x)?, b(self, y)?),
            SetE::SymDiff(x, y) => SetE::SymDiff(b(self, x)?, b(self, y)?),
            SetE::Complement(x) => SetE::Complement(b(self, x)?),
            SetE::Boundary(x) => SetE::Boundary(b(self, x)?),
            SetE::Closure(x) => SetE::Closure(b(self, x)?),
            SetE::Interior(x) => SetE::Interior(b(self, x)?),
            SetE::Exterior(x) => SetE::Exterior(b(self, x)?),
            SetE::Finite(_) | SetE::Interval { .. } | SetE::Numbers(_) | SetE::Empty => s.clone(),
            // 逆関係・合成・像・逆像は、標準の点の {点 | 条件} に開いてから消す（文書 13 の RL4）
            SetE::Inverse(_) | SetE::Compose(..) | SetE::Image(..) | SetE::Preimage(..) | SetE::Class(..) | SetE::Order(..) => {
                let point = standard_point(arity(s, self.sets)?)?;
                let cond = member(&point, s, self.sets)?;
                SetE::Builder { point, cond: Box::new(self.formula(&cond, depth + 1)?) }
            }
        })
    }

    /// ∃・∀ 1 つ（中身の ∃・∀ を先に消す）。範囲は区間と ℝ（None）だけを受ける。区間の開閉はまだ見ず、閉じて扱う（文書 26 の SN2・SN7 が広げる）
    fn quant(&mut self, exists: bool, var: &str, range: Option<&SetE>, body: &Formula, depth: usize) -> Result<Formula, String> {
        let sym = if exists { "∃" } else { "∀" };
        if crate::equation::coord_index(var).is_some() || self.opts.coords.iter().any(|c| c == var) {
            return Err(format!("{sym} の変数に座標 {var} は使えません"));
        }
        let (lo, hi) = match range {
            Some(SetE::Interval { lo, hi, .. }) => {
                let ps = self.params();
                let value = |e: &Expr| {
                    let e = crate::expand::expand(e, &ps).ok();
                    e.as_ref().and_then(|e| end_value(e, &ps)).ok_or_else(|| {
                        // 決めていない名前なら、その名前の誤り（画面が「a のスライダーを追加」を出す。BF23）
                        e.as_ref().and_then(|e| crate::eval::param_error_in(e, &[], &ps)).unwrap_or_else(|| format!("{sym} の範囲は、数とパラメータで書いてください"))
                    })
                };
                (value(lo)?, value(hi)?)
            }
            Some(_) => return Err(format!("{sym} の範囲は、数とパラメータで書いてください")),
            None => (f64::NEG_INFINITY, f64::INFINITY),
        };
        if lo == f64::INFINITY || hi == f64::NEG_INFINITY {
            return Err(format!("{sym} の範囲の端が正しくありません"));
        }
        // 範囲が空: ∃ は偽、∀ は真
        if lo > hi {
            self.note(format!("{sym}{var} の範囲が空なので{}", if exists { "偽" } else { "真" }));
            return Ok(if exists { Formula::False } else { Formula::True });
        }
        // 範囲が 1 点: その値を入れる
        if lo == hi {
            let at = Expr::Num(lo);
            let body = substitute(body, &|v: &str| (v == var).then(|| at.clone()));
            return self.formula(&body, depth);
        }
        // ∃ の変数が有限集合を動く（「かつ」の項に a ∈ {…}・a = c₁ ∨ a = c₂ ∨ …・(…, a, …) ∈ 有限集合）: 要素ごとに代入した「または」（正確。#291）
        if exists {
            let ps = self.params();
            if let Some((values, drop)) = finite_domain(var, body, &ps) {
                let terms = conjuncts(body);
                let rest = and_of(terms.iter().enumerate().filter(|(k, _)| Some(*k) != drop).map(|(_, f)| (*f).clone()).collect());
                // 代入した後の、数だけの点の所属（1 ∈ A など）は真・偽にする（選言標準形を小さく）
                let alts: Vec<Formula> = values
                    .into_iter()
                    .filter(|v| lo <= *v && *v <= hi)
                    .map(|v| fold_known(&substitute(&rest, &|n: &str| (n == var).then_some(Expr::Num(v))), &ps, self.sets, 0))
                    .filter(|f| *f != Formula::False)
                    .collect();
                if alts.is_empty() {
                    return Ok(Formula::False);
                }
                return self.formula(&or_of(alts), depth);
            }
        }
        self.bound.push(var.to_string());
        let out = self.formula(body, depth).and_then(|b| self.eliminate_one(exists, var, (lo, hi), &b));
        self.bound.pop();
        out
    }

    /// 中身に ∃・∀ が残っていない量化 1 つを消す
    fn eliminate_one(&mut self, exists: bool, var: &str, range: (f64, f64), body: &Formula) -> Result<Formula, String> {
        let ps = self.params();
        let mut cs = Vec::new();
        for clause in clauses(body, &self.opts.coords, self.sets)? {
            let mut lits = Vec::with_capacity(clause.len());
            for l in clause {
                lits.push(Lit { l: crate::expand::expand(&l.l, &ps)?, op: l.op, r: crate::expand::expand(&l.r, &ps)? });
            }
            cs.push(split_tuples(lits));
        }
        if exists {
            let parts = cs.into_iter().map(|c| self.exists_clause(var, range, c, &ps, "∃")).collect::<Result<Vec<_>, _>>()?;
            Ok(or_of(parts))
        } else {
            self.forall(var, range, cs, &ps)
        }
    }

    /// ∃a（かたまり 1 つ）
    fn exists_clause(&mut self, var: &str, (lo, hi): (f64, f64), clause: Vec<Lit>, ps: &crate::eval::Params, sym: &str) -> Result<Formula, String> {
        use crate::diff::{neg, sub};
        let (with, free): (Vec<Lit>, Vec<Lit>) = clause.into_iter().partition(|l| lit_uses(l, var));
        let mut out: Vec<Formula> = free.into_iter().map(lit_formula).collect();
        if with.is_empty() {
            return Ok(and_of(out));
        }
        let finite = lo.is_finite() && hi.is_finite();
        let le0 = |e: Expr, strict: bool| lit_formula(Lit { l: e, op: if strict { Op::Lt } else { Op::Le }, r: Expr::Num(0.0) });
        if with.iter().any(|l| l.op == Op::Eq) {
            // 等式 1 本だけで a について 2 次以下: 中間値の定理（正確）
            if let [l] = with.as_slice() {
                let f = sub(l.l.clone(), l.r.clone());
                if finite && l.op == Op::Eq && crate::sweep::degree(&f, var).is_some() {
                    let below = crate::sweep::minimum(&f, var, (lo, hi), self.n, ps);
                    let above = crate::sweep::minimum(&neg(f), var, (lo, hi), self.n, ps);
                    if !(below.exact && above.exact) {
                        self.note(format!("{sym} は {var} の範囲を {} 等分した点と、その間の放物線での近似", self.n));
                    }
                    out.push(le0(below.expr, false));
                    out.push(le0(above.expr, false));
                    return Ok(and_of(out));
                }
            }
            // 代入: 解の少ない等式を選ぶ
            let best = with
                .iter()
                .enumerate()
                .filter(|(_, l)| l.op == Op::Eq)
                .filter_map(|(k, l)| solve_for(l, var, ps).map(|roots| (k, roots)))
                .min_by_key(|(_, roots)| roots.len());
            let Some((k, roots)) = best else {
                // 等式 1 本で、片側が a だけの連続な式 h(a)（もう片側は a を含まない）: 中間値の定理で min h ≤ 他方 ≤ max h（#286。y ∈ sin[A]）
                if let [l] = with.as_slice() {
                    if finite {
                        if let Some(f) = self.continuous_image(var, l, (lo, hi), ps, sym) {
                            out.push(f);
                            return Ok(and_of(out));
                        }
                    }
                }
                return Err(format!(
                    "{sym}{var} の中の等式が {var} について解けません（{var} を含む条件が等式 1 本だけなら、行の先頭で範囲で重ねて描けます）"
                ));
            };
            let rest: Vec<&Lit> = with.iter().enumerate().filter(|(j, _)| *j != k).map(|(_, l)| l).collect();
            let mut alts = Vec::with_capacity(roots.len());
            for root in roots {
                let put = |e: &Expr| e.substitute(&|v: &str| (v == var).then(|| root.value.clone()));
                let mut c = Vec::new();
                if lo.is_finite() {
                    c.push(lit_formula(Lit { l: Expr::Num(lo), op: Op::Le, r: root.value.clone() }));
                }
                if hi.is_finite() {
                    c.push(lit_formula(Lit { l: root.value.clone(), op: Op::Le, r: Expr::Num(hi) }));
                }
                for (e, strict) in &root.conds {
                    c.push(lit_formula(Lit { l: Expr::Num(0.0), op: if *strict { Op::Lt } else { Op::Le }, r: e.clone() }));
                }
                for l in &rest {
                    c.push(lit_formula(Lit { l: put(&l.l), op: l.op, r: put(&l.r) }));
                }
                alts.push(and_of(c));
            }
            out.push(or_of(alts));
            return Ok(and_of(out));
        }
        if with.iter().any(|l| l.op == Op::Ne) {
            return Err(format!("{sym}{var} の作用域の中の ≠ は、まだ描けません（{var} について解ける等式と組にすれば描けます）"));
        }
        // 不等式だけ: min_a max_j g_j ≤ 0
        let strict = with.iter().all(|l| l.op == Op::Lt);
        let linear = linear_exists(var, (lo, hi), &with, ps);
        let g = with.into_iter().map(|l| sub(l.l, l.r)).reduce(|a, b| Expr::Call(crate::functions::Func::Max, vec![a, b])).unwrap_or(Expr::Num(0.0));
        if finite {
            let m = crate::sweep::minimum(&g, var, (lo, hi), self.n, ps);
            if m.exact {
                out.push(le0(m.expr, strict));
                return Ok(and_of(out));
            }
        }
        // a について 1 次の不等式だけなら、下の限りと上の限りの組で正確に消す（R ∘ R など。文書 13 の RL4）
        if let Some(f) = linear {
            out.push(f);
            return Ok(and_of(out));
        }
        let m = self.extremum(&g, var, (lo, hi), ps, sym, false);
        out.push(le0(m, strict));
        Ok(and_of(out))
    }

    /// 等式 h(a) = g（h は a だけの式、g は a を含まない）の ∃a ∈ [lo, hi] を、h が [lo, hi] で連続なら
    /// 中間値の定理で $\min h \le g \le \max h$ にする（#286）。連続は飾り付きの区間演算で確かめる（確かめられなければ None）。
    /// 最小・最大は等分点の値を、区間演算の分枝限定で囲い込んだもの（囲い込めなければ等分点の値で、注記に近似と書く）
    fn continuous_image(&mut self, var: &str, l: &Lit, (lo, hi): (f64, f64), ps: &crate::eval::Params, sym: &str) -> Option<Formula> {
        let (h, g) = match (l.l.uses_var(var), l.r.uses_var(var)) {
            (true, false) => (&l.l, &l.r),
            (false, true) => (&l.r, &l.l),
            _ => return None,
        };
        let prog = crate::eval::Program::compile_with(h, &[var], ps).ok()?;
        if !prog.supports_interval() {
            return None;
        }
        let n = self.n.max(2);
        let at = |k: usize| if k == n { hi } else { lo + (hi - lo) * k as f64 / n as f64 };
        // 連続: 等分した小区間のどれでも、定義されていて連続（Dac 以上）
        let continuous = (0..n).all(|k| prog.eval_interval_dec(&[crate::interval::Interval::new(at(k), at(k + 1))]).dec >= crate::interval::Dec::Dac);
        if !continuous {
            return None;
        }
        let (min, min_sure) = enclose_extreme(&prog, (lo, hi), n, false)?;
        let (max, max_sure) = enclose_extreme(&prog, (lo, hi), n, true)?;
        let (a, b) = (crate::critical::num_text(lo), crate::critical::num_text(hi));
        self.note(if min_sure && max_sure {
            format!("{sym}{var} は中間値の定理（{var} ∈ [{a}, {b}] での最小・最大は、区間演算で囲い込んだ値）")
        } else {
            format!("{sym}{var} は中間値の定理（{var} ∈ [{a}, {b}] での最小・最大は、{n} 等分した点での近似）")
        });
        let le = |x: Expr, y: Expr| lit_formula(Lit { l: x, op: Op::Le, r: y });
        Some(Formula::And(vec![le(Expr::Num(min), g.clone()), le(g.clone(), Expr::Num(max))]))
    }

    /// ∀a（かたまりの並び）
    fn forall(&mut self, var: &str, range: (f64, f64), cs: Vec<Vec<Lit>>, ps: &crate::eval::Params) -> Result<Formula, String> {
        use crate::diff::sub;
        let (with, free): (Vec<Vec<Lit>>, Vec<Vec<Lit>>) = cs.into_iter().partition(|c| c.iter().any(|l| lit_uses(l, var)));
        let mut out: Vec<Formula> = free.into_iter().map(|c| and_of(c.into_iter().map(lit_formula).collect())).collect();
        if with.is_empty() {
            return Ok(or_of(out));
        }
        if with.iter().flatten().any(|l| l.op == Op::Eq && lit_uses(l, var)) {
            return Err(format!("∀{var} の作用域の中の等式は、まだ描けません（∀ の中身は、不等式だけにしてください）"));
        }
        if with.iter().flatten().all(|l| matches!(l.op, Op::Lt | Op::Le)) {
            // 不等式だけ: G = min_c max_j g_cj、max_a G ≤ 0
            let strict = with.iter().flatten().all(|l| l.op == Op::Lt);
            let max = |a: Expr, b: Expr| Expr::Call(crate::functions::Func::Max, vec![a, b]);
            let min = |a: Expr, b: Expr| Expr::Call(crate::functions::Func::Min, vec![a, b]);
            let g = with
                .into_iter()
                .filter_map(|c| c.into_iter().map(|l| sub(l.l, l.r)).reduce(max))
                .reduce(min)
                .unwrap_or(Expr::Num(0.0));
            let m = self.extremum(&g, var, range, ps, "∀", true);
            out.push(lit_formula(Lit { l: m, op: if strict { Op::Lt } else { Op::Le }, r: Expr::Num(0.0) }));
            return Ok(or_of(out));
        }
        // ≠ を含む: ∀a P = ¬∃a ¬P（≠ の否定の等式を代入で消す）
        let p = or_of(with.into_iter().map(|c| and_of(c.into_iter().map(lit_formula).collect())).collect());
        let negated = clauses(&Formula::Not(Box::new(p)), &self.opts.coords, self.sets)?;
        let parts = negated
            .into_iter()
            .map(|c| self.exists_clause(var, range, c, ps, "∀"))
            .collect::<Result<Vec<_>, _>>()
            .map_err(|_| format!("∀{var} の作用域の中の ≠ は、{var} について解ける形（{var} = … にできる式）のときだけ描けます"))?;
        out.push(Formula::Not(Box::new(or_of(parts))));
        Ok(or_of(out))
    }

    /// $\min_a g$（`max` なら $\max_a g$）の式。範囲が無限なら表示範囲で探す。近似なら注記を足す
    fn extremum(&mut self, g: &Expr, var: &str, (lo, hi): (f64, f64), ps: &crate::eval::Params, sym: &str, max: bool) -> Expr {
        let finite = lo.is_finite() && hi.is_finite();
        let range = if finite {
            (lo, hi)
        } else {
            let (vlo, vhi) = self.opts.view;
            let width = vhi - vlo;
            let a = if lo.is_finite() { lo } else if vlo < hi { vlo } else { hi - width };
            let b = if hi.is_finite() { hi } else if vhi > a { vhi } else { a + width };
            (a, b)
        };
        let m = if max {
            crate::sweep::maximum(g, var, range, self.n, ps)
        } else {
            crate::sweep::minimum(g, var, range, self.n, ps)
        };
        let n = self.n;
        if !finite {
            let (a, b) = (crate::critical::num_text(range.0), crate::critical::num_text(range.1));
            self.note(if m.exact {
                format!("{sym} は {var} の範囲を表示範囲の [{a}, {b}] にした近似")
            } else {
                format!("{sym} は {var} の範囲を表示範囲の [{a}, {b}] にして {n} 等分した点と、その間の放物線での近似")
            });
        } else if !m.exact {
            self.note(format!("{sym} は {var} の範囲を {n} 等分した点と、その間の放物線での近似"));
        }
        m.expr
    }
}

/// 1 変数の式の [lo, hi] での最小（`max` なら最大）: n 等分した点の値から始め、区間演算で値がそれより良くなりうる小区間だけを
/// 2 つに分けて中点の値を足す（分枝限定）。どの小区間も、区間演算の下限（最大なら上限）が見つけた値から 10⁻⁹ (1 + |値|) の中に
/// 入れば囲い込めた（true）。区間演算が使えない・回数を使い切ったら false（等分点の値）。値の無い点があれば None
fn enclose_extreme(prog: &crate::eval::Program, (lo, hi): (f64, f64), n: usize, max: bool) -> Option<(f64, bool)> {
    use crate::interval::{Interval, Range};
    const BUDGET: usize = 20_000;
    let sign = if max { -1.0 } else { 1.0 };
    let value = |x: f64| {
        let mut out = [0.0];
        prog.eval_batch_real(&[&[x]], &mut out);
        sign * out[0]
    };
    let at = |k: usize| if k == n { hi } else { lo + (hi - lo) * k as f64 / n as f64 };
    let mut best = f64::INFINITY;
    for k in 0..=n {
        let v = value(at(k));
        if !v.is_finite() {
            return None;
        }
        best = best.min(v);
    }
    let mut boxes: Vec<(f64, f64)> = (0..n).map(|k| (at(k), at(k + 1))).collect();
    let mut sure = true;
    let mut used = 0;
    while let Some((a, b)) = boxes.pop() {
        let lower = match prog.eval_interval(&[Interval::new(a, b)]) {
            Range::Known(i) => if max { -i.hi } else { i.lo },
            Range::Unknown => {
                sure = false;
                continue;
            }
        };
        if lower >= best - 1e-9 * (1.0 + best.abs()) {
            continue;
        }
        let mid = 0.5 * (a + b);
        used += 1;
        if used > BUDGET || !(a < mid && mid < b) {
            sure = false;
            continue;
        }
        let v = value(mid);
        if v.is_finite() {
            best = best.min(v);
        }
        boxes.push((a, mid));
        boxes.push((mid, b));
    }
    Some((sign * best, sure))
}

/// 数だけの点の所属 `(1, 2) ∈ A`（A は要素を並べられる集合）を真・偽にし、直積への所属 `(1, y) ∈ A × B` は成分ごとに分けてから同じにする。
/// 真・偽は「かつ」「または」「でない」の中で畳む（#291。有限集合の上の ∃ を要素ごとに代入した後）
fn fold_known(f: &Formula, params: &crate::eval::Params, sets: SetLookup, depth: usize) -> Formula {
    if depth > MAX_SET_DEPTH {
        return f.clone();
    }
    let fold = |g: &Formula| fold_known(g, params, sets, depth + 1);
    match f {
        Formula::And(v) => {
            let mut parts: Vec<Formula> = v.iter().map(fold).filter(|g| *g != Formula::True).collect();
            // 「かつ」の中の 名前 = 数（y = 0）は、ほかの項に入れてから畳む（y ∈ B ∧ y = 0 は y = 0、y = 0 ∧ y = 1 は偽）
            let fixed: Vec<(String, f64)> = parts
                .iter()
                .filter_map(|g| match g {
                    Formula::Chain(c) if c.rels == [Rel::Eq] => match (&c.exprs[0], &c.exprs[1]) {
                        (Expr::Var(n), e) | (e, Expr::Var(n)) if !params.contains_key(n) => known_number(e, params).map(|v| (n.clone(), v)),
                        _ => None,
                    },
                    _ => None,
                })
                .collect();
            if let Some((name, value)) = fixed.first() {
                let defining = |g: &Formula| matches!(g, Formula::Chain(c) if c.rels == [Rel::Eq] && c.exprs.iter().any(|e| matches!(e, Expr::Var(n) if n == name)) && c.exprs.iter().any(|e| known_number(e, params) == Some(*value)));
                let at = |g: &Formula| substitute(g, &|n: &str| (n == name).then_some(Expr::Num(*value)));
                let mut kept = false;
                parts = parts
                    .iter()
                    .map(|g| {
                        if !kept && defining(g) {
                            kept = true;
                            g.clone()
                        } else {
                            fold(&at(g))
                        }
                    })
                    .filter(|g| *g != Formula::True)
                    .collect();
            }
            if parts.contains(&Formula::False) {
                Formula::False
            } else if parts.is_empty() {
                Formula::True
            } else {
                and_of(parts)
            }
        }
        Formula::Or(v) => {
            let parts: Vec<Formula> = v.iter().map(fold).filter(|g| *g != Formula::False).collect();
            if parts.contains(&Formula::True) {
                Formula::True
            } else if parts.is_empty() {
                Formula::False
            } else {
                or_of(parts)
            }
        }
        // 数だけの比べ（代入した後の 0 = 1 など）
        Formula::Chain(c) => {
            let Some(vals) = c.exprs.iter().map(|e| known_number(e, params)).collect::<Option<Vec<f64>>>() else { return f.clone() };
            let holds = c.rels.iter().zip(vals.windows(2)).all(|(r, w)| match r {
                Rel::Eq => (w[0] - w[1]).abs() <= 1e-12 * (1.0 + w[0].abs().max(w[1].abs())),
                Rel::Lt => w[0] < w[1],
                Rel::Le => w[0] <= w[1],
                Rel::Gt => w[0] > w[1],
                Rel::Ge => w[0] >= w[1],
            });
            if holds { Formula::True } else { Formula::False }
        }
        Formula::Not(a) => match fold(a) {
            Formula::True => Formula::False,
            Formula::False => Formula::True,
            g => Formula::Not(Box::new(g)),
        },
        Formula::In(p, set) => {
            let items = components(p);
            let point: Option<Vec<f64>> = items.iter().map(|e| known_number(e, params)).collect();
            if let Some(point) = point {
                if let Some(list) = crate::relation::finite::enumerate(set, params) {
                    if list.iter().all(|q| q.len() == point.len()) {
                        let same = |q: &Vec<f64>| q.iter().zip(&point).all(|(a, b)| (a - b).abs() <= 1e-12 * (1.0 + a.abs().max(b.abs())));
                        return if list.iter().any(same) { Formula::True } else { Formula::False };
                    }
                }
                return f.clone();
            }
            let resolved = match set {
                SetE::Named(n) => sets(n),
                s => Some(s.clone()),
            };
            if let Some(SetE::Product(parts)) = resolved {
                if items.len() > 1 && parts.len() == items.len() && parts.iter().all(|q| arity(q, sets).is_ok_and(|k| k == 1)) {
                    return fold(&Formula::And(items.iter().zip(parts).map(|(e, q)| Formula::In(e.clone(), q)).collect()));
                }
            }
            f.clone()
        }
        _ => f.clone(),
    }
}

/// 数とパラメータだけの式の値（有限でなければ None）。展開の注記は行の説明に残さない
fn known_number(e: &Expr, params: &crate::eval::Params) -> Option<f64> {
    let mut vars = Vec::new();
    e.collect_vars(&mut vars);
    if vars.iter().any(|v| !params.contains_key(v)) {
        return None;
    }
    let saved = crate::expand::begin_watch();
    let v = crate::expand::expand(e, params).ok().and_then(|x| crate::expand::numbers(&[x], params)).and_then(|v| v.first().copied());
    crate::expand::end_watch(saved);
    v.filter(|x| x.is_finite())
}

/// 「かつ」の項（入れ子の「かつ」も開く）
fn conjuncts(f: &Formula) -> Vec<&Formula> {
    match f {
        Formula::And(v) => v.iter().flat_map(conjuncts).collect(),
        f => vec![f],
    }
}

/// ∃ で要素ごとに代入する有限集合の要素の数の上限（#291）
const MAX_FINITE_EXISTS: usize = 128;

/// ∃ の変数 `var` が有限集合を動くと分かる「かつ」の項（#291）: 動く値の並び（少ない項）と、代入した後に消してよい項の番号。
/// - `var ∈ S`（S は要素を並べられる集合）・`var = c₁ ∨ var = c₂ ∨ …`（c は数）: 項は消してよい
/// - `(…, var, …) ∈ S`（S は要素を並べられる点の集合。台が有限の関係）: その成分の値。項はほかの成分も縛るので残す
fn finite_domain(var: &str, body: &Formula, params: &crate::eval::Params) -> Option<(Vec<f64>, Option<usize>)> {
    let is_var = |e: &Expr| matches!(e, Expr::Var(n) if n == var);
    let number = |e: &Expr| known_number(e, params);
    let mut found: Option<(Vec<f64>, Option<usize>)> = None;
    for (k, term) in conjuncts(body).into_iter().enumerate() {
        let candidate: Option<(Vec<f64>, bool)> = match term {
            Formula::In(p, set) if is_var(p) => crate::relation::finite::enumerate(set, params)
                .filter(|pts| pts.iter().all(|q| q.len() == 1))
                .map(|pts| (pts.into_iter().map(|q| q[0]).collect(), true)),
            Formula::In(Expr::Tuple(items), set) if items.iter().filter(|e| e.uses_var(var)).count() == 1 => {
                let Some(i) = items.iter().position(is_var) else { continue };
                crate::relation::finite::enumerate(set, params)
                    .filter(|pts| pts.iter().all(|q| q.len() == items.len()))
                    .map(|pts| (pts.into_iter().map(|q| q[i]).collect(), false))
            }
            Formula::Or(list) if !list.is_empty() => list
                .iter()
                .map(|g| match g {
                    Formula::Chain(c) if c.rels == [Rel::Eq] && is_var(&c.exprs[0]) => number(&c.exprs[1]),
                    Formula::Chain(c) if c.rels == [Rel::Eq] && is_var(&c.exprs[1]) => number(&c.exprs[0]),
                    _ => None,
                })
                .collect::<Option<Vec<f64>>>()
                .map(|v| (v, true)),
            _ => None,
        };
        let Some((mut values, drop)) = candidate else { continue };
        values.sort_by(f64::total_cmp);
        values.dedup();
        if values.len() > MAX_FINITE_EXISTS {
            continue;
        }
        if found.as_ref().map_or(true, |(v, _)| values.len() < v.len()) {
            found = Some((values, drop.then_some(k)));
        }
    }
    found
}

/// ∃a（a について 1 次の不等式だけのかたまり）を、下からの限り L と上からの限り U の組ごとの L ≤ U にして消す
/// （Fourier–Motzkin。正確。文書 13 の RL4 の R ∘ R）。|e| ≤ r は e ≤ r ∧ −e ≤ r に分ける。範囲の端も限りに入れる。
/// 係数が数でない原子・1 次でない原子があるか、組が多すぎれば None
fn linear_exists(var: &str, (lo, hi): (f64, f64), with: &[Lit], ps: &crate::eval::Params) -> Option<Formula> {
    use crate::diff::{div, neg, sub};
    const MAX_PAIRS: usize = 64;
    let mut gs: Vec<(Expr, bool)> = Vec::new();
    for l in with {
        let strict = match l.op {
            Op::Lt => true,
            Op::Le => false,
            _ => return None,
        };
        match &l.l {
            Expr::Call(crate::functions::Func::Abs, a) if a.len() == 1 && !l.r.uses_var(var) => {
                gs.push((sub(a[0].clone(), l.r.clone()), strict));
                gs.push((sub(neg(a[0].clone()), l.r.clone()), strict));
            }
            _ => gs.push((sub(l.l.clone(), l.r.clone()), strict)),
        }
    }
    let mut lower: Vec<(Expr, bool)> = Vec::new();
    let mut upper: Vec<(Expr, bool)> = Vec::new();
    if lo.is_finite() {
        lower.push((Expr::Num(lo), false));
    }
    if hi.is_finite() {
        upper.push((Expr::Num(hi), false));
    }
    for (g, strict) in gs {
        let mut names = Vec::new();
        g.collect_vars(&mut names);
        let names: Vec<&str> = names.iter().map(|s| s.as_str()).collect();
        let (_, _, c, a, b) = crate::solve::quadratic(&g, var, &names, ps)?;
        let k = b?;
        if a?.abs() > 1e-12 || k.abs() <= 1e-12 {
            return None;
        }
        // k a + c ≤ 0: k > 0 なら a ≤ −c / k、k < 0 なら a ≥ −c / k
        let bound = div(neg(c), Expr::Num(k));
        if k > 0.0 { upper.push((bound, strict)) } else { lower.push((bound, strict)) }
    }
    if lower.len() * upper.len() > MAX_PAIRS {
        return None;
    }
    let mut out = Vec::new();
    for (l, ls) in &lower {
        for (u, us) in &upper {
            let strict = *ls || *us;
            // いつも成り立つ組（x − 1 ≤ x + 1 など）は省く
            if let Some(v) = constant_value(&sub(l.clone(), u.clone()), ps) {
                if v < 0.0 || (v == 0.0 && !strict) {
                    continue;
                }
                return Some(Formula::False);
            }
            out.push(lit_formula(Lit { l: l.clone(), op: if strict { Op::Lt } else { Op::Le }, r: u.clone() }));
        }
    }
    Some(if out.is_empty() { Formula::True } else { and_of(out) })
}

/// 式が変数によらない数なら、その値（変数ごとに 1 次の係数も 2 次の係数も 0 か確かめる）
fn constant_value(g: &Expr, ps: &crate::eval::Params) -> Option<f64> {
    let mut names = Vec::new();
    g.collect_vars(&mut names);
    let refs: Vec<&str> = names.iter().map(|s| s.as_str()).collect();
    for v in &refs {
        let (_, _, _, a, b) = crate::solve::quadratic(g, v, &refs, ps)?;
        if a?.abs() > 1e-12 || b?.abs() > 1e-12 {
            return None;
        }
    }
    let at = g.substitute(&|v: &str| refs.contains(&v).then_some(Expr::Num(0.0)));
    crate::expand::numbers(std::slice::from_ref(&at), ps).map(|v| v[0]).filter(|v| v.is_finite())
}

/// 等式 `l = r` を var について解いた解（[`crate::solve::isolate`]。だめなら 2 次以下の根の公式）。解けなければ None
fn solve_for(l: &Lit, var: &str, ps: &crate::eval::Params) -> Option<Vec<crate::solve::Root>> {
    use crate::diff::{add, div, mul, neg, sub};
    use crate::solve::Root;
    let isolated = match (l.l.uses_var(var), l.r.uses_var(var)) {
        (true, false) => crate::solve::isolate(&l.l, l.r.clone(), var),
        (false, true) => crate::solve::isolate(&l.r, l.l.clone(), var),
        _ => crate::solve::isolate(&sub(l.l.clone(), l.r.clone()), Expr::Num(0.0), var),
    };
    if let Some(roots) = isolated.filter(|r| !r.is_empty()) {
        return Some(roots);
    }
    // 2 次以下: a v² + b v + c = 0（a が 0 でない定数のときだけ根の公式。1 次なら −c / b）
    let g = sub(l.l.clone(), l.r.clone());
    let mut names = Vec::new();
    g.collect_vars(&mut names);
    let names: Vec<&str> = names.iter().map(|s| s.as_str()).collect();
    let (a, b, c, a_const, _) = crate::solve::quadratic(&g, var, &names, ps)?;
    match a_const {
        Some(k) if k.abs() <= 1e-12 => Some(vec![Root { value: div(neg(c), b), conds: Vec::new() }]),
        Some(_) => {
            let disc = sub(mul(b.clone(), b.clone()), mul(mul(Expr::Num(4.0), a.clone()), c));
            let root = Expr::Call(crate::functions::Func::Sqrt, vec![disc.clone()]);
            let two_a = mul(Expr::Num(2.0), a);
            Some(vec![
                Root { value: div(add(neg(b.clone()), root.clone()), two_a.clone()), conds: vec![(disc.clone(), false)] },
                Root { value: div(sub(neg(b), root), two_a), conds: vec![(disc, false)] },
            ])
        }
        None => None,
    }
}
