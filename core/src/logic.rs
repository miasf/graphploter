//! 論理式・集合（計画 `docs/plan-math-notation.md` の M11）を、描ける形（選言標準形: 「かつ」のかたまりを「または」でつないだもの）にする。
//!
//! 1. 集合と ∈ を条件に直す（[`member`]）: {点 | 条件} は点の変数を入れた条件、区間は不等式、ℤ は sin(πp) = 0、名前の集合は定義
//! 2. 否定を内側へ押し込み（ド・モルガン）、XOR・NAND・NOR・⇒・⇔ を「かつ・または・否定」に書き換える
//! 3. 「かつ」を「または」の上に分配して、かたまりの並びにする（64 個まで）。矛盾するかたまり（y = 0 と y ≠ 0、x ≤ 1/3 と x ≥ 2/3）を捨て、
//!    同じかたまりを 1 つにしてから数える（文書 23 の D12。集合の差の否定がかたまりを掛け算で増やすため）
//!
//! 原子は「左 関係 右」（関係は <・≤・=・≠）。原子の否定は、< ↔ ≥、≤ ↔ >、= ↔ ≠

use crate::line_set::Span;
use crate::parser::{Expr, Formula, Rel, SetE};

pub(crate) mod corners;
pub(crate) mod endless;
mod index_ends;
pub(crate) mod inclusion;
pub(crate) mod lattice;
pub(crate) mod vectors;
mod ranges;
pub(crate) use ranges::{atoms_at_most, clauses_formula, limited, line_spans, many_clauses, single_point, spans_formula, PARTIAL_NOTE};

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
            // 複素数の集合 {z ∈ ℂ ∣ …} は平面の点（文書 26 の SN19）
            _ if crate::views::complex_sets::is_complex(s) => 2,
            Expr::Var(v) => point_var_dim(v, cond, sets).unwrap_or(1),
            e => element_size(e),
        },
        SetE::Named(n) => arity(&sets(n).ok_or_else(|| undefined_set(n))?, sets)?,
        SetE::Interval { .. } | SetE::Numbers(_) => 1,
        // 名前の点（⦃P⦄ の P = (1, 2)）は組に開いて数える（#289）
        SetE::Finite(items) => match items.first().map(named_point) {
            Some(Expr::Tuple(c)) => c.len(),
            _ => 1,
        },
        SetE::Product(parts) => parts.iter().map(|p| arity(p, sets)).sum::<Result<usize, _>>()?,
        // ∅ ∪ {3} の成分の数は、もう片方の集合から
        SetE::Union(a, b) | SetE::Inter(a, b) | SetE::Diff(a, b) | SetE::SymDiff(a, b) => match arity(a, sets)? {
            0 => arity(b, sets)?,
            n => n,
        },
        SetE::Complement(a) | SetE::Boundary(a) | SetE::Closure(a) | SetE::Interior(a) | SetE::Exterior(a) => arity(a, sets)?,
        SetE::Empty => 0,
        // 逆関係・合成・像・逆像（文書 13 の RL4）
        SetE::Inverse(a) => arity(a, sets)?,
        SetE::Compose(s, r) => sides(r, sets)?.0 + sides(s, sets)?.1,
        SetE::Image(f, a) if f == crate::parser::DERIVED => arity(a, sets)?,
        SetE::Image(f, _) => sides(&SetE::Named(f.clone()), sets)?.1,
        SetE::Preimage(f, _) => sides(&SetE::Named(f.clone()), sets)?.0,
        // 順序の集合は S の点（文書 13 の PO0）
        // 名前の点の並び（`⦃P, Q⦄`）は点の成分の数
        SetE::Order(_, a, _) => arity(&crate::relation::order::open_points(a, 0), sets)?,
        SetE::Class(k, r) if crate::views::recursion::carrier(r) => crate::views::recursion::arity(k, r)?,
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

/// 式で書いた要素 $p+(2,0)$・$sa+tb$（a・b は点の名前）の成分の数（文書 30 の NX2）
fn element_size(e: &Expr) -> usize {
    components_of(e).map_or(1, |v| v.len())
}

/// 要素の式を成分の組に計算したもの（点を使わない式なら None）
pub(crate) fn components_of(e: &Expr) -> Option<Vec<Expr>> {
    let mut vector = false;
    let seen = std::cell::RefCell::new(&mut vector);
    e.rewrite(&|e| {
        let found = match e {
            Expr::Tuple(_) | Expr::Matrix { .. } => true,
            Expr::Var(n) => crate::expand::is_defined(n) && crate::expand::defined_point(n).is_some(),
            Expr::Apply { .. } => true,
            _ => false,
        };
        **seen.borrow_mut() |= found;
        None
    });
    if !vector {
        return None;
    }
    let saved = crate::expand::begin_watch();
    let value = crate::expand::expand(e, &crate::expand::sliders());
    crate::expand::end_watch(saved);
    if let Ok(Expr::Tuple(items)) = value { Some(items) } else { None }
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

pub(crate) fn undefined_set(n: &str) -> String {
    // 集合の計算 ⟪A+B⟫（文書 26 の SN18）の誤り
    if let Some(reason) = crate::views::setmath::reason(n) {
        return reason;
    }
    // 自分自身を使う定義（#387）は、その理由
    if let Some(reason) = crate::expand::cycles::broken_reason(n) {
        return reason.to_string();
    }
    if let Some(reason) = crate::views::data::plane::why_not(n) {
        return reason;
    }
    if let Some(reason) = crate::views::hulls::not_a_set(n) {
        return reason;
    }
    // 体の名前に使う文字
    if n == "K" {
        return "集合 K は定義されていません（体なら K = ℝ や K = ℂ、ほかの集合なら K = {(x, y) | …} の行を足してください）".into();
    }
    format!("集合 {n} は定義されていません（{n} = {{(x, y) | …}} の行を足してください）")
}

/// 座標が有理数かどうかを式にできないときの誤りの頭
pub(crate) const NOT_DRAWN_Q: &str = "有理数の集合 ℚ は描けません";

/// 点 p が集合 s に属するという条件。集合の演算の木を下りる所は小さな関数に分けておく
/// （全部を 1 つに書くと 1 段 9 KB になり、[0,1]∪[2,3]∪… を 100 個並べただけでスタックがあふれる）
pub fn member(p: &Expr, s: &SetE, sets: SetLookup) -> Result<Formula, String> {
    Ok(match s {
        SetE::Union(a, b) => Formula::Or(vec![member(p, a, sets)?, member(p, b, sets)?]),
        SetE::Inter(a, b) => Formula::And(vec![member(p, a, sets)?, member(p, b, sets)?]),
        SetE::Diff(a, b) => Formula::And(vec![member(p, a, sets)?, Formula::Not(Box::new(member(p, b, sets)?))]),
        SetE::SymDiff(a, b) => Formula::Xor(Box::new(member(p, a, sets)?), Box::new(member(p, b, sets)?)),
        SetE::Complement(a) => Formula::Not(Box::new(member(p, a, sets)?)),
        _ => return member_of_one(p, s, sets),
    })
}

/// 集合の演算でない集合 s（区間・内包・名前・像など）の [`member`]
#[inline(never)]
fn member_of_one(p: &Expr, s: &SetE, sets: SetLookup) -> Result<Formula, String> {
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
                // 式の中に書いたままの複素数の集合（λ(…) の引数など）
                if let Some(t) = crate::views::complex_sets::planar(s) {
                    return member(p, &t, sets);
                }
                // 点を 1 文字で書いた集合 {p+(2,0) ∣ p ∈ A} は、文字を成分に開いて、要素の式を成分の組にする（文書 30 の NX2）
                if !matches!(point, Expr::Tuple(_)) {
                    if let SetE::Builder { point, cond } = crate::views::point_letters::open(s.clone()) {
                        if let Some(point) = components_of(&point).filter(|v| v.len() == ps.len()) {
                            return member(p, &SetE::Builder { point: Expr::Tuple(point), cond }, sets);
                        }
                    }
                }
                return Err(format!("点の成分の数（{}）が、集合の点の成分の数（{}）と違います", ps.len(), qs.len()));
            }
            builder_member(&ps, &qs, point, cond, sets, true)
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
            if parts.is_empty() { defined(p, false) } else { Formula::And(parts) }
        }
        SetE::Numbers(c) => {
            if matches!(p, Expr::Tuple(_)) {
                return Err(format!("{c} には、数の ∈ だけが使えます（点なら {c} × {c} と書いてください）"));
            }
            let pi_p = Expr::Bin(crate::parser::BinOp::Mul, Box::new(Expr::Const(crate::parser::Constant::Pi)), Box::new(p.clone()));
            let integer = chain(vec![Expr::Call(crate::functions::Func::Sin, vec![pi_p]), Expr::Num(0.0)], vec![Rel::Eq]);
            match c {
                // 複素数の集合の印（元の方程式・像の式。文書 26 の SN19）は、いつも真
                'ℂ' if crate::views::complex_sets::is_mark(p) => Formula::True,
                'ℝ' | 'ℂ' => defined(p, *c == 'ℂ'),
                'ℤ' => integer,
                'ℕ' => Formula::And(vec![integer, chain(vec![p.clone(), Expr::Num(1.0)], vec![Rel::Ge])]),
                // 数 1 つなら、元の式から決める（√2 の近くの小数かどうかでなく）
                _ => match crate::belongs::rational(p) {
                    Some(answer) => if answer? { Formula::True } else { Formula::False },
                    None => return Err(format!("{NOT_DRAWN_Q}（どの区間にも詰まっていて、線や面になりません）")),
                },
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
        SetE::Union(..) | SetE::Inter(..) | SetE::Diff(..) | SetE::SymDiff(..) | SetE::Complement(_) => return member(p, s, sets),
        // 位相の演算は点の近くを見て決まるので、1 点の条件の式にならない（描くのは [`topology`] の木。文書 11 の BD3）
        // 数直線の集合なら、区間と点に直せる（文書 26 の SN22）
        SetE::Boundary(_) | SetE::Closure(_) | SetE::Interior(_) | SetE::Exterior(_) => match crate::views::topology::resolved_at(p, s) {
            Some(found) => member(p, &found?, sets)?,
            None => return Err("∂・閉包・内部・外部は、ここでは使えません（2D 表示の集合の行で描けます）".into()),
        },
        SetE::Image(f, _) if f == crate::parser::DERIVED => match crate::views::topology::resolved_at(p, s) {
            Some(found) => member(p, &found?, sets)?,
            None => return Err("導集合 E′ は、数直線の集合だけ求められます".into()),
        },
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
        // 漸化式の段 C_k（文書 26 の SN17）
        SetE::Class(k, r) if crate::views::recursion::carrier(r) => member(p, &crate::views::recursion::last(k, r)?, sets)?,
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
pub(crate) fn components(e: &Expr) -> Vec<Expr> {
    match e {
        Expr::Tuple(items) => items.clone(),
        _ => vec![e.clone()],
    }
}

/// 名前の点（定義 P = (1, 2)）なら組に開いたもの、でなければそのもの（#289。波括弧の並びの要素）
fn named_point(e: &Expr) -> Expr {
    match e {
        Expr::Var(n) => crate::expand::defined_point(n).unwrap_or_else(|| e.clone()),
        // 番号の付いた点の族の p_(2)
        Expr::Index { .. } => crate::views::index_rows::point(e).unwrap_or_else(|| e.clone()),
        _ => e.clone(),
    }
}

/// 成分の並びを点に（1 つならそのもの）
pub(crate) fn tuple_of(mut v: Vec<Expr>) -> Expr {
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
pub(crate) fn placeholders(n: usize) -> Vec<Expr> {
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
pub(crate) fn exists_over(qs: &[Expr], range: Option<SetE>, body: Formula) -> Result<Formula, String> {
    let n = qs.len();
    let mut taken = Vec::new();
    body.collect_vars(&mut taken);
    let defined = crate::expand::names();
    let mut names: Vec<String> = Vec::new();
    for candidate in ["q", "s", "r", "p", "k", "m", "n", "b", "c", "d", "g", "h"] {
        if names.len() == n {
            break;
        }
        if !taken.iter().any(|t| t == candidate) && !defined.iter().any(|d| d == candidate) && !crate::expand::is_slider(candidate) {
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
    // 1 次式の係数（式のまま）と、無理数の係数があるか
    let (mut exact, mut surd) = (Vec::new(), false);
    for (i, (expr, output)) in items.iter().zip(target).enumerate() {
        for name in names {
            let slope = crate::diff::diff(expr, name).ok()?;
            let value = number(&slope)?;
            surd |= crate::belongs::is_rounded(value);
            rows.push(value);
            exact.push(slope);
        }
        rows.extend((0..n).map(|j| f64::from(i == j)));
        let origin = number(&expr.substitute(&|_| Some(Expr::Num(0.0))))?;
        shifted.push(Expr::Bin(BinOp::Sub, Box::new(output.clone()), Box::new(Expr::Num(origin))));
    }
    let reduced = crate::linalg::Matrix::new(n, 2 * n, rows).reduce(n);
    if reduced.pivots.len() != n {
        return None;
    }
    // 小数で解くと、$m+\frac n2=-\frac12$・$\frac{\sqrt3}2n=\frac{\sqrt3}2$ の $m,n$ がちょうど整数かが分からなくなる
    if surd && n <= 3 {
        let origins = items.iter().map(|e| e.substitute(&|_| Some(Expr::Num(0.0))));
        let right: Vec<Expr> = target.iter().cloned().zip(origins).map(|(p, o)| crate::diff::sub(p, o)).collect();
        return Some(cramer(&exact, &right));
    }
    Some((0..n).map(|i| {
        (0..n).filter_map(|j| {
            let coefficient = reduced.rref.at(i, n + j);
            (coefficient != 0.0).then(|| Expr::Bin(BinOp::Mul, Box::new(Expr::Num(coefficient)), Box::new(shifted[j].clone())))
        }).reduce(|a, b| Expr::Bin(BinOp::Add, Box::new(a), Box::new(b))).unwrap_or(Expr::Num(0.0))
    }).collect())
}

/// 連立 1 次方程式（係数は行ごとの並び。行列式は 0 でない）の解を、式のまま。0 の係数の項は書かない
fn cramer(m: &[Expr], right: &[Expr]) -> Vec<Expr> {
    use crate::parser::BinOp;
    fn det(m: &[Expr], n: usize) -> Expr {
        if n == 1 {
            return m[0].clone();
        }
        (0..n).filter(|&k| m[k] != Expr::Num(0.0)).fold(Expr::Num(0.0), |sum, k| {
            let minor: Vec<Expr> = (n..n * n).filter(|at| at % n != k).map(|at| m[at].clone()).collect();
            let term = crate::diff::mul(m[k].clone(), det(&minor, n - 1));
            if k % 2 == 0 { crate::diff::add(sum, term) } else { crate::diff::sub(sum, term) }
        })
    }
    let n = right.len();
    let whole = det(m, n);
    (0..n).map(|k| {
        let put: Vec<Expr> = m.iter().enumerate().map(|(at, e)| if at % n == k { right[at / n].clone() } else { e.clone() }).collect();
        Expr::Bin(BinOp::Div, Box::new(det(&put, n)), Box::new(whole.clone()))
    }).collect()
}

/// 点 `ps` が内包 {`point` ∣ `cond`}（成分は `qs`）に属する条件（文書 26 の 2.3）。束縛の名前は [`crate::bound::names`] の決まりで、
/// 束縛でない名前（スライダー・定義）は外の値のまま、成分どうしの等式にする。
/// - 要素が束縛の名前の並び: 条件の名前を点の成分に替える
/// - 可逆な 1 次式（`affine` のとき）: 逆に解いて替える
/// - ほか: 名前 1 つだけの成分は替え、残りは ∃t (p = f(t) ∧ 条件)（∃ は [`eliminate`] が消す）
pub(crate) fn builder_member(ps: &[Expr], qs: &[Expr], point: &Expr, cond: &Formula, sets: SetLookup, affine: bool) -> Formula {
    let mut elements = Vec::new();
    qs.iter().for_each(|q| q.collect_vars(&mut elements));
    let (names, inner) = bound_names(point, cond, &elements);
    let plain = qs.len() == names.len() && qs.iter().zip(&names).all(|(q, n)| matches!(q, Expr::Var(v) if v == n));
    let values = if plain {
        Some(ps.to_vec())
    } else if affine && names.len() == elements.len() {
        inverse_affine(qs, &names, ps)
    } else {
        None
    };
    if let Some(values) = values {
        return substitute(cond, &|v: &str| names.iter().position(|n| n == v).map(|k| values[k].clone()));
    }
    let mut put: Vec<(String, Expr)> = Vec::new();
    let mut rest: Vec<(&Expr, &Expr)> = Vec::new();
    for (p, q) in ps.iter().zip(qs) {
        match q {
            Expr::Var(v) if names.contains(v) && !put.iter().any(|(n, _)| n == v) => put.push((v.clone(), p.clone())),
            _ => rest.push((p, q)),
        }
    }
    let left: Vec<String> = names.iter().chain(&inner).filter(|n| !put.iter().any(|(m, _)| m == *n)).cloned().collect();
    let holes = placeholders(left.len());
    put.extend(left.iter().cloned().zip(holes.iter().cloned()));
    let at = |v: &str| put.iter().find(|(n, _)| n == v).map(|(_, e)| e.clone());
    let equal = |p: &Expr, q: &Expr| lit_formula(Lit { l: p.clone(), op: Op::Eq, r: q.substitute(&at) });
    let mut parts: Vec<Formula> = rest.iter().map(|(p, q)| equal(p, q)).collect();
    // t について解けない等式 1 本（x = t + sin t）は、条件が区間なら、それを ∃ の範囲にする（中間値の定理で消せる）
    let mut range = None;
    if let ([name], [(p, q)]) = (left.as_slice(), rest.as_slice()) {
        let var = holes[0].clone();
        let Expr::Var(hole) = &var else { return Formula::False };
        let lit = Lit { l: (*p).clone(), op: Op::Eq, r: q.substitute(&at) };
        let expanded = |e: &Expr| crate::expand::expand(e, &crate::expand::sliders()).unwrap_or_else(|_| e.clone());
        let lit = Lit { l: expanded(&lit.l), op: Op::Eq, r: expanded(&lit.r) };
        if solve_for(&lit, hole, &crate::eval::Params::new()).is_none() {
            range = interval_of(name, cond, sets);
        }
    }
    if range.is_none() {
        parts.push(substitute(cond, &at));
    }
    exists_named(&left, &holes, range, and_of(parts))
}

/// 内包 {`point` ∣ `cond`} の束縛の名前: 要素に出るもの（`elements` の順）と、条件だけに出る宣言した名前（{2s ∣ s = k², k ∈ [0, 1]} の k）
fn bound_names(point: &Expr, cond: &Formula, elements: &[String]) -> (Vec<String>, Vec<String>) {
    let bound = crate::bound::names(point, cond, &crate::expand::is_slider);
    let coordinate = |n: &String| crate::equation::coord_index(crate::bound::shown(n)).is_some();
    let any_coordinate = elements.iter().any(coordinate);
    // 条件に出てこない名前は、ほかに束縛の名前があれば外の名前（{an ∣ n ∈ ℤ} の a。値が無ければ、a が決まっていないと言う）。
    // 組の成分の名前 {(c, d) ∣ 1 ≤ c} の d は、束縛
    let mut said = Vec::new();
    cond.collect_vars(&mut said);
    let component = |n: &String| match point {
        Expr::Tuple(p) => p.iter().any(|e| matches!(e, Expr::Var(v) if v == n)),
        _ => false,
    };
    let outside = |n: &String| !component(n) && !said.contains(n) && elements.iter().any(|m| bound.contains(m));
    // スライダー・定義か、座標と並ぶ名前（{(a, y) ∣ …} の a）は外の名前
    let free = |n: &String| crate::belongs::is_quantified(n) || !bound.contains(n) && (any_coordinate || outside(n) || crate::expand::is_slider(n) || crate::expand::is_defined(n));
    let names: Vec<String> = elements.iter().filter(|n| !free(n)).cloned().collect();
    let mut declared = Vec::new();
    if crate::bound::distinct_names(point).is_none() {
        crate::bound::declared(cond, &|e| !elements.iter().any(|n| e.uses_var(n)), &mut declared);
        declared.retain(|n| bound.contains(n) && !elements.contains(n) && !coordinate(n));
        declared.dedup();
    }
    (names, declared)
}

/// 条件が、名前 `name` の区間（端は数とパラメータ）だけを言っているなら、その区間
fn interval_of(name: &str, cond: &Formula, sets: SetLookup) -> Option<SetE> {
    let var = Expr::Var(name.to_string());
    let (set, open) = match cond {
        Formula::In(p, s) if *p == var => {
            let mut s = s.clone();
            for _ in 0..MAX_SET_DEPTH {
                match &s {
                    SetE::Named(n) => s = sets(n)?,
                    _ => break,
                }
            }
            let open = match &s {
                SetE::Interval { lo_open, hi_open, .. } => Some((*lo_open, *hi_open)),
                _ => None,
            };
            (s, open)
        }
        Formula::Chain(c) => {
            let strict = |r: &Rel| matches!(r, Rel::Lt | Rel::Gt);
            let open = match c.rels.as_slice() {
                [a @ (Rel::Lt | Rel::Le), b] => Some((strict(a), strict(b))),
                [a, b] => Some((strict(b), strict(a))),
                _ => None,
            };
            (SetE::Builder { point: var, cond: Box::new(cond.clone()) }, open)
        }
        _ => return None,
    };
    let (lo_open, hi_open) = open?;
    let (lo, hi, _) = exact_interval(&set, sets)?;
    if lo.infinity_sign().is_some() || hi.infinity_sign().is_some() {
        return None;
    }
    Some(SetE::Interval { lo, hi, lo_open, hi_open })
}

/// 仮の名前 `holes` を ∃ で束縛する。名前は、元の名前（`names`）が中身・座標・定義とぶつからなければそのまま、ぶつかれば [`exists_over`] と同じく別の文字
fn exists_named(names: &[String], holes: &[Expr], range: Option<SetE>, body: Formula) -> Formula {
    let mut taken = Vec::new();
    body.collect_vars(&mut taken);
    let mut out = body;
    for (name, hole) in names.iter().zip(holes).rev() {
        let Expr::Var(hole) = hole else { continue };
        let original = crate::bound::shown(name).to_string();
        let usable = |n: &str| !taken.iter().any(|t| t == n) && crate::equation::coord_index(n).is_none() && !crate::expand::is_defined(n) && !crate::expand::is_slider(n);
        let mut fresh = std::iter::once(original.as_str())
            .chain(["t", "s", "q", "p", "k", "m", "n", "b", "c", "d", "g", "h"])
            .find(|n| usable(n))
            .map_or_else(|| "q'".to_string(), str::to_string);
        while taken.contains(&fresh) {
            fresh.push('\'');
        }
        taken.push(fresh.clone());
        out = substitute(&out, &|v: &str| (v == hole).then(|| Expr::Var(fresh.clone())));
        out = Formula::Quant { exists: true, var: fresh, range: range.clone().map(Box::new), body: Box::new(out) };
    }
    out
}

/// 式 `e` に（実数の。`complex` なら複素数の）値がある条件（文書 26 の 2.3）: √u は u ≥ 0、ln u は u > 0、1/u は u ≠ 0 など。
/// 関数の定義は開いてから調べる。値のある範囲の分からない関数は、値があるものとして注記する
pub fn defined(e: &Expr, complex: bool) -> Formula {
    if matches!(e, Expr::Num(v) if v.is_finite()) || matches!(e, Expr::Var(n) if !crate::expand::is_defined(n)) {
        return Formula::True;
    }
    let sliders = crate::expand::sliders();
    let e = crate::expand::expand(e, &sliders).unwrap_or_else(|_| e.clone());
    let mut out = Vec::new();
    if !defined_into(&e, complex, &sliders, &mut out) {
        crate::expand::add_note("値のある範囲の分からない関数は、どこでも値があるものとした");
    }
    match out.len() {
        0 => Formula::True,
        _ => and_of(out),
    }
}

/// 展開した実数の式 `e` に値がある条件。値のある範囲の分からない関数があれば None（定義域 dom f。文書 26 の SN18）
pub(crate) fn domain(e: &Expr) -> Option<Formula> {
    let mut out = Vec::new();
    defined_into(e, false, &crate::expand::sliders(), &mut out).then(|| if out.is_empty() { Formula::True } else { and_of(out) })
}

/// 展開した式 `e` に複素数の値がある条件。値のある範囲の分からない関数があれば None（文書 34 の NS4）
pub(crate) fn complex_domain(e: &Expr) -> Option<Formula> {
    let mut out = Vec::new();
    defined_into(e, true, &crate::expand::sliders(), &mut out).then_some(Formula::And(out))
}

/// [`defined`] の中身。分からない関数があれば偽
fn defined_into(e: &Expr, complex: bool, ps: &crate::eval::Params, out: &mut Vec<Formula>) -> bool {
    use crate::functions::Func as F;
    use crate::parser::BinOp;
    use crate::solve::{coefficient, Coef};
    let zero = || Expr::Num(0.0);
    let call = |f: F, a: &Expr| Expr::Call(f, vec![a.clone()]);
    let mut add = |f: Formula| {
        if !out.contains(&f) {
            out.push(f);
        }
    };
    let lit = |l: Expr, op: Op, r: Expr| lit_formula(Lit { l, op, r });
    let nonzero = |a: &Expr| (coefficient(a, ps) != Coef::NonZero).then(|| lit(a.clone(), Op::Ne, zero()));
    let mut known = true;
    match e {
        Expr::Num(v) if !v.is_finite() => add(Formula::False),
        Expr::Num(_) | Expr::Const(_) | Expr::Var(_) => {}
        // 双曲距離は、2 点とも円板（上半平面）の中にあるとき（中の ln・√・割り算の ≠ 0 を別々に付けると、枝が 4 倍になって遅い。文書 33）
        _ if crate::hyperbolic::distance_room(e).is_some() => {
            crate::hyperbolic::distance_room(e).into_iter().for_each(|room| add(lit(zero(), Op::Lt, room.clone())));
        }
        Expr::Neg(a) => return defined_into(a, complex, ps, out),
        Expr::Bin(op, a, b) => {
            match op {
                BinOp::Add | BinOp::Sub | BinOp::Mul => {}
                BinOp::Div => nonzero(b).into_iter().for_each(&mut add),
                BinOp::Pow => {
                    let positive = || lit(zero(), Op::Lt, (**a).clone());
                    match known_number(b, ps) {
                        Some(k) if complex || k.fract() == 0.0 => {
                            if k < 0.0 {
                                nonzero(a).into_iter().for_each(&mut add);
                            }
                        }
                        Some(k) if k > 0.0 => add(lit(zero(), Op::Le, (**a).clone())),
                        Some(_) => add(positive()),
                        // 指数が文字: 底が正か、0 の正の数乗か、整数乗
                        None if complex => {}
                        None => {
                            let base = if matches!(**a, Expr::Const(crate::parser::Constant::E)) { Some(1.0) } else { known_number(a, ps) };
                            let whole = |b: &Expr| lit(call(F::Sin, &Expr::Bin(BinOp::Mul, Box::new(Expr::Const(crate::parser::Constant::Pi)), Box::new(b.clone()))), Op::Eq, zero());
                            match base {
                                Some(c) if c > 0.0 => {}
                                Some(c) if c < 0.0 => add(whole(b)),
                                Some(_) => add(lit(zero(), Op::Lt, (**b).clone())),
                                None => add(Formula::Or(vec![
                                    positive(),
                                    Formula::And(vec![lit((**a).clone(), Op::Eq, zero()), lit(zero(), Op::Lt, (**b).clone())]),
                                    Formula::And(vec![lit((**a).clone(), Op::Lt, zero()), whole(b)]),
                                ])),
                            }
                        }
                    }
                }
            }
            known &= defined_into(a, complex, ps, out);
            known &= defined_into(b, complex, ps, out);
        }
        Expr::Call(f, args) => {
            let one = || Expr::Num(1.0);
            let minus = || Expr::Neg(Box::new(one()));
            match (f, args.as_slice()) {
                (F::Sqrt, [_]) if complex => {}
                (F::Sqrt, [u]) => add(lit(zero(), Op::Le, u.clone())),
                (F::Surd, [_, n]) if known_number(n, ps).is_some_and(|n| crate::functions::real_surd(1.0, n).is_some()) => {}
                (F::Surd, [u, _]) if !complex => add(lit(zero(), Op::Le, u.clone())),
                (F::Ln | F::Log10, [u]) if complex => nonzero(u).into_iter().for_each(&mut add),
                (F::Ln | F::Log10, [u]) => add(lit(zero(), Op::Lt, u.clone())),
                (F::Asin | F::Acos, [u]) if !complex => {
                    add(lit(minus(), Op::Le, u.clone()));
                    add(lit(u.clone(), Op::Le, one()));
                }
                (F::Acosh, [u]) if !complex => add(lit(one(), Op::Le, u.clone())),
                (F::Atanh, [u]) if !complex => {
                    add(lit(minus(), Op::Lt, u.clone()));
                    add(lit(u.clone(), Op::Lt, one()));
                }
                (F::Tan | F::Sec, [u]) => add(lit(call(F::Cos, u), Op::Ne, zero())),
                (F::Cot | F::Csc, [u]) => add(lit(call(F::Sin, u), Op::Ne, zero())),
                (F::Mod, [_, m]) => nonzero(m).into_iter().for_each(&mut add),
                (
                    F::Sin | F::Cos | F::Atan | F::Sinh | F::Cosh | F::Tanh | F::Asinh | F::Exp | F::Abs | F::Sinc | F::Floor | F::Ceil | F::Round | F::Sign
                    | F::Heaviside | F::Min | F::Max | F::Re | F::Im | F::Conj | F::Erf | F::Erfc | F::Erfi | F::Dawson | F::FresnelS | F::FresnelC | F::SinInt
                    | F::AiryAi | F::AiryBi,
                    _,
                ) => {}
                // 数だけの引数なら、値を計算して決める所（[`crate::belongs`]）で分かる
                _ => known = args.iter().all(|a| known_number(a, ps).is_some()),
            }
            for a in args {
                known &= defined_into(a, complex, ps, out);
            }
        }
        _ => known = false,
    }
    known
}

/// 像の内包（∃ を使う所属になるもの）を、描く道でも使えるように {標準の点 ∣ ∃t …} に開く。行の全体・∪ の項の像は、像として描くので
/// そのまま。∩・差・補集合・直積・∈ の中だけ（文書 26 の SN6）。変わらなければ None
pub(crate) fn open_images(f: &Formula, sets: SetLookup) -> Option<Formula> {
    let both = |a: &Formula, b: &Formula| -> Option<(Box<Formula>, Box<Formula>)> {
        let (x, y) = (open_images(a, sets), open_images(b, sets));
        (x.is_some() || y.is_some()).then(|| (Box::new(x.unwrap_or_else(|| a.clone())), Box::new(y.unwrap_or_else(|| b.clone()))))
    };
    let all = |v: &[Formula]| -> Option<Vec<Formula>> {
        let new: Vec<Option<Formula>> = v.iter().map(|g| open_images(g, sets)).collect();
        new.iter().any(Option::is_some).then(|| new.into_iter().zip(v).map(|(n, g)| n.unwrap_or_else(|| g.clone())).collect())
    };
    Some(match f {
        Formula::In(p, s) => Formula::In(p.clone(), open_set(s, sets, 0, false)?),
        Formula::Set(s) => Formula::Set(open_set(s, sets, 0, true)?),
        Formula::Not(a) => Formula::Not(Box::new(match &**a {
            Formula::Set(s) => Formula::Set(open_set(s, sets, 0, false)?),
            g => open_images(g, sets)?,
        })),
        Formula::And(v) => {
            let inner = |g: &Formula| match g {
                Formula::Set(s) if v.len() > 1 => open_set(s, sets, 0, false).map(Formula::Set),
                g => open_images(g, sets),
            };
            let new: Vec<Option<Formula>> = v.iter().map(inner).collect();
            if new.iter().all(Option::is_none) {
                return None;
            }
            Formula::And(new.into_iter().zip(v).map(|(n, g)| n.unwrap_or_else(|| g.clone())).collect())
        }
        Formula::Or(v) => Formula::Or(all(v)?),
        Formula::Xor(a, b) => both(a, b).map(|(a, b)| Formula::Xor(a, b))?,
        Formula::Iff(a, b) => both(a, b).map(|(a, b)| Formula::Iff(a, b))?,
        Formula::Implies(a, b) => both(a, b).map(|(a, b)| Formula::Implies(a, b))?,
        Formula::Nand(a, b) => both(a, b).map(|(a, b)| Formula::Nand(a, b))?,
        Formula::Nor(a, b) => both(a, b).map(|(a, b)| Formula::Nor(a, b))?,
        Formula::Quant { exists, var, range, body } => {
            Formula::Quant { exists: *exists, var: var.clone(), range: range.clone(), body: Box::new(open_images(body, sets)?) }
        }
        Formula::True | Formula::False | Formula::Chain(_) | Formula::Ne(..) | Formula::Big { .. } => return None,
    })
}

/// [`open_images`] の集合の側。`top` は、像として描く所（行の全体・∪ の項）か
fn open_set(s: &SetE, sets: SetLookup, depth: usize, top: bool) -> Option<SetE> {
    if depth > MAX_SET_DEPTH {
        return None;
    }
    let two = |a: &SetE, b: &SetE, top: bool| -> Option<(Box<SetE>, Box<SetE>)> {
        let (x, y) = (open_set(a, sets, depth, top), open_set(b, sets, depth, top));
        (x.is_some() || y.is_some()).then(|| (Box::new(x.unwrap_or_else(|| a.clone())), Box::new(y.unwrap_or_else(|| b.clone()))))
    };
    Some(match s {
        SetE::Builder { point, cond } => {
            let opened = open_images(cond, sets);
            let cond = opened.as_ref().unwrap_or(cond);
            if !top {
                let qs = components(point);
                if let Ok(at) = standard_point(qs.len()) {
                    if point_var_dim_of(point, cond, sets).is_none() {
                        let member = builder_member(&components(&at), &qs, point, cond, sets, true);
                        if matches!(member, Formula::Quant { .. }) {
                            return Some(SetE::Builder { point: at, cond: Box::new(member) });
                        }
                    }
                }
            }
            SetE::Builder { point: point.clone(), cond: Box::new(opened?) }
        }
        // 行の全体の名前は、定義が像・∪ なら像として描く。中に ∩ などがあれば開く
        SetE::Named(n) => return open_set(&sets(n)?, sets, depth + 1, top),
        SetE::Union(a, b) => two(a, b, top).map(|(a, b)| SetE::Union(a, b))?,
        SetE::Inter(a, b) => two(a, b, false).map(|(a, b)| SetE::Inter(a, b))?,
        SetE::Diff(a, b) => two(a, b, false).map(|(a, b)| SetE::Diff(a, b))?,
        SetE::SymDiff(a, b) => two(a, b, false).map(|(a, b)| SetE::SymDiff(a, b))?,
        SetE::Complement(a) => SetE::Complement(Box::new(open_set(a, sets, depth, false)?)),
        SetE::Product(parts) => {
            let new: Vec<Option<SetE>> = parts.iter().map(|p| open_set(p, sets, depth, false)).collect();
            if new.iter().all(Option::is_none) {
                return None;
            }
            SetE::Product(new.into_iter().zip(parts).map(|(n, p)| n.unwrap_or_else(|| p.clone())).collect())
        }
        // 位相の演算の中の像は、像の閉包の道（文書 11 の PT3）。逆関係・合成・像・逆像は、消すときに [`member`] が開く
        _ => return None,
    })
}

/// 点の名前 1 つで平面の点の集合（{p ∣ a ≼ p}）なら、その成分の数
fn point_var_dim_of(point: &Expr, cond: &Formula, sets: SetLookup) -> Option<usize> {
    match point {
        Expr::Var(v) => point_var_dim(v, cond, sets),
        _ => None,
    }
}

/// 本体が $\lvert z_n\rvert\le2$ のように、文字 `var` を数列の項の番号に使っているときの、番号の並びと、ℕ を途中で打ち切ったか（文書 33 の TI10）。
/// 番号の集合は数の有限集合か ℕ（初めの [`TERMS`] 個）。その形でなければ None
pub(crate) fn indexed_terms(var: &str, range: &SetE, body: &Formula) -> Option<(Vec<f64>, bool)> {
    /// ℕ を打ち切る番号
    const TERMS: usize = 60;
    let hit = std::cell::Cell::new(false);
    body.rewrite_exprs(&|e| {
        e.rewrite(&|x| {
            hit.set(hit.get() || matches!(x, Expr::Index { name, index } if index.uses_var(var) && crate::expand::seq_def(name).is_some()));
            None
        });
        None
    });
    if !hit.get() {
        return None;
    }
    match range {
        SetE::Finite(v) => Some((v.iter().map(|e| if let Expr::Num(v) = e { Some(*v) } else { None }).collect::<Option<_>>()?, false)),
        SetE::Numbers('ℕ') => Some(((1..=TERMS).map(|k| k as f64).collect(), true)),
        _ => None,
    }
}

/// 番号が数列の項の番号になっている量化 $\forall n\in S\ \lvert z_n\rvert\le2$ を、番号ごとの「かつ」（∃ は「または」）に開く。
/// ℕ は打ち切って注を付ける。その形でなければ None
///
/// 初項か規則に座標の入る漸化式は、番号を 1 つずつ進める 1 本の条件に（[`crate::recurrence_rule`]）。`complex` は、複素数を動くと決めた文字
pub(crate) fn term_by_term(exists: bool, var: &str, range: &SetE, body: &Formula, complex: &[String]) -> Option<Formula> {
    if let Some(f) = crate::expand::trial(|| crate::recurrence_rule::condition(exists, var, range, body, complex)) {
        return Some(f);
    }
    let (numbers, more) = indexed_terms(var, range, body)?;
    if more {
        let sym = if exists { "∃" } else { "∀" };
        crate::expand::add_note(&format!("{sym}{var} ∈ ℕ は {var} = 1〜{} まで調べた近似", numbers.len()));
    }
    let each = numbers.iter().map(|k| substitute(body, &|n: &str| (n == var).then(|| Expr::Num(*k)))).collect();
    Some(if exists { Formula::Or(each) } else { Formula::And(each) })
}

/// 式に変数の置き換えをする。$\nabla f(x,y)$・$\frac{\partial}{\partial x}f$ の x に値を入れるのは、微分した後
/// （先に入れると、定数 f(1, 2) の勾配 0 になる）
fn put(e: &Expr, s: &dyn Fn(&str) -> Option<Expr>) -> Expr {
    let kept = std::cell::RefCell::new(Vec::new());
    let mark = |k: usize| format!(" d{k}");
    let marked = e.rewrite(&|x| {
        let own = match x {
            Expr::Op { op, .. } if matches!(op.as_str(), "grad" | "div" | "rot" | "curl" | "lap") => None,
            Expr::Binder { op, var, .. } if op == "diff" && s(var).is_some_and(|v| !matches!(v, Expr::Var(_))) => Some(var.clone()),
            _ => return None,
        };
        let mut vars = Vec::new();
        x.collect_vars(&mut vars);
        vars.extend(own);
        vars.sort();
        vars.dedup();
        let mut args = vec![x.clone()];
        for v in vars {
            if let Some(value) = s(&v).filter(|e| *e != Expr::Var(v.clone())) {
                args.extend([Expr::Var(v), value]);
            }
        }
        if args.len() == 1 {
            return None;
        }
        let mut kept = kept.borrow_mut();
        kept.push(Expr::Op { op: "at".into(), args });
        Some(Expr::Var(mark(kept.len() - 1)))
    });
    let kept = kept.into_inner();
    if kept.is_empty() {
        return e.substitute(s);
    }
    marked.substitute(&|v| match v.strip_prefix(" d").and_then(|k| k.parse::<usize>().ok()) {
        Some(k) => kept.get(k).cloned(),
        None => s(v),
    })
}

/// 論理式の式に変数の置き換えをする（{点 | 条件} の点の変数は、中で外の同じ名前を隠す）
pub fn substitute(f: &Formula, s: &dyn Fn(&str) -> Option<Expr>) -> Formula {
    let b = |g: &Formula| Box::new(substitute(g, s));
    match f {
        Formula::True | Formula::False => f.clone(),
        Formula::Chain(c) => Formula::Chain(crate::parser::Chain { exprs: c.exprs.iter().map(|e| put(e, s)).collect(), ..c.clone() }),
        Formula::Ne(a, c) => Formula::Ne(put(a, s), put(c, s)),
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
            // 入れる式が番号の名前を使うなら、番号の名前を変えてから入れる（∃ と同じ。取り込まない）
            let mut free = Vec::new();
            cond.collect_vars(&mut free);
            body.collect_vars(&mut free);
            let mut put = Vec::new();
            free.iter().filter(|v| !bound.contains(v)).filter_map(|v| s(v)).for_each(|e| e.collect_vars(&mut put));
            if bound.iter().any(|n| put.contains(n)) {
                let fresh = |v: &str| {
                    bound.iter().any(|n| n == v).then(|| {
                        let mut name = format!("{v}'");
                        while free.contains(&name) || put.contains(&name) {
                            name.push('\'');
                        }
                        Expr::Var(name)
                    })
                };
                let renamed = Formula::Big { or: *or, vars: vars.substitute(&fresh), cond: Box::new(substitute(cond, &fresh)), body: Box::new(substitute(body, &fresh)) };
                return substitute(&renamed, s);
            }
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
        SetE::Class(a, r) => crate::views::recursion::landed(SetE::Class(Box::new(a.substitute(s)), r.clone())),
        SetE::Order(op, a, r) => SetE::Order(*op, b(a), r.clone()),
    }
}

/// 集合と ∈ を、条件に直す。`coords` は、集合そのもの（`S`・{…}）が書かれたときの点（その行の表示中の座標）
pub(crate) fn resolve(f: &Formula, coords: &[String], sets: SetLookup) -> Result<Formula, String> {
    let r = |g: &Formula| resolve(g, coords, sets).map(Box::new);
    Ok(match f {
        Formula::In(p, s) => resolve(&member(p, s, sets)?, coords, sets)?,
        Formula::Set(s) => {
            let n = arity(s, sets)?;
            // 点の座標が無い所（∀・∃ の範囲・集合の比べ）に、集合だけが書いてある（(a,b)∈A の「(a,b)∈」を書き落とした）
            if coords.is_empty() {
                return Err("ここには条件を書いてください（集合だけが書いてあります。x ∈ A のように、何が属するかも書いてください）".into());
            }
            let n = n.clamp(1, coords.len());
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
        // 名前の定義の中・∈ の右に残った ⋃・⋂（描く道の行の ⋃・⋂ は先に展開してある）
        Formula::Big { .. } => resolve(&crate::expand::expand_big(f, &crate::expand::sliders())?, coords, sets)?,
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

/// [`nnf`] で開いた後の原子の数の上限（メモリの守り。1 つ 200 バイトほど）
const MOST_OPENED: u64 = 1 << 21;

/// [`nnf`] で開いた後の原子の数（⇔・⊕ は両側を 2 回ずつ書くので、n 個並べると 2ⁿ 倍になる）。作る前に数える
fn opened_size(f: &Formula) -> u64 {
    match f {
        Formula::Not(a) => opened_size(a),
        Formula::And(v) | Formula::Or(v) => v.iter().fold(0, |s, g| s.saturating_add(opened_size(g))),
        Formula::Xor(a, b) | Formula::Iff(a, b) => opened_size(a).saturating_add(opened_size(b)).saturating_mul(2),
        Formula::Implies(a, b) | Formula::Nand(a, b) | Formula::Nor(a, b) => opened_size(a).saturating_add(opened_size(b)),
        _ => 1,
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
    join_into(&mut c, b).then_some(c)
}

/// [`join`] を、`c` に直接。矛盾すれば偽（`c` は使わない）
fn join_into(c: &mut Vec<Lit>, b: &[Lit]) -> bool {
    for l in b {
        if c.iter().any(|m| contradicts(m, l)) {
            return false;
        }
        if !c.contains(l) {
            c.push(l.clone());
        }
    }
    true
}

/// 長いかたまりに原子を足すときの、比べる相手の表。矛盾する原子・同じ原子は、同じ式の組か、同じ式を数と比べるものだけなので
/// （[`contradicts`]）、その式の指紋ごとに番号を持てば、何万個あっても 1 つずつ比べずに済む
#[derive(Default)]
struct Nearby {
    /// 指紋 → かたまりの中の番号
    at: std::collections::HashMap<u64, Vec<usize>>,
    /// 表に入れた原子の数
    known: usize,
}

impl Nearby {
    fn key(l: &Lit) -> u64 {
        use std::hash::{Hash, Hasher};
        let of = |e: &Expr| {
            let mut h = std::collections::hash_map::DefaultHasher::new();
            format!("{e:?}").hash(&mut h);
            h.finish()
        };
        match bound(l) {
            Some((e, _)) => of(e),
            None => of(&l.l).wrapping_add(of(&l.r)),
        }
    }

    /// かたまり `c` に `b` の原子を足す（[`join`] と同じ答え）。矛盾すれば false
    fn add(&mut self, c: &mut Vec<Lit>, b: &[Lit]) -> bool {
        if c.len() + b.len() < 64 {
            return join_into(c, b);
        }
        for (k, l) in c.iter().enumerate().skip(self.known) {
            self.at.entry(Self::key(l)).or_default().push(k);
        }
        for l in b {
            let near = self.at.entry(Self::key(l)).or_default();
            if near.iter().any(|&k| contradicts(&c[k], l)) {
                return false;
            }
            if !near.iter().any(|&k| c[k] == *l) {
                near.push(c.len());
                c.push(l.clone());
            }
        }
        self.known = c.len();
        true
    }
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
            let mut near = Nearby::default();
            for g in v {
                let d = dnf(g, cap)?;
                let mut next = Vec::new();
                // かたまりが 1 つずつなら、写さずに足していく（∀n ∈ ℕ を開いた、何万個もの「かつ」）
                if let ([a], [b]) = (acc.as_mut_slice(), d.as_slice()) {
                    if crate::timing::overtime_now_and_then() {
                        return None;
                    }
                    if !near.add(a, b) {
                        acc.clear();
                    }
                    continue;
                }
                near = Nearby::default();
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
    if opened_size(&resolved) > MOST_OPENED {
        return Err("条件が複雑すぎます（⇔・⊕ を「かつ」「または」に開くと、並べた数だけ 2 倍になります。⇔・⊕ を減らしてください）".into());
    }
    let n = nnf(&resolved, false);
    let mut out = dnf(&n, MAX_CLAUSES).ok_or_else(|| if crate::timing::overtime() { crate::timing::OVERTIME.to_string() } else { too_many_clauses(dnf_size(&n)) })?;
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

/// 集合が位相の演算（∂・閉包・内部・外部）を含むか（名前の集合は定義をたどる）。数直線の集合の演算は、区間と点に直して読む（[`member`]。
/// 文書 26 の SN22）ので数えない。`line` なら、それも数える
fn topology_in_set(s: &SetE, sets: SetLookup, line: bool, depth: usize) -> bool {
    if depth > MAX_SET_DEPTH {
        return false;
    }
    let go = |s: &SetE| topology_in_set(s, sets, line, depth);
    let below = |s: &SetE| topology_in_set(s, sets, line, depth + 1);
    match s {
        SetE::Boundary(_) | SetE::Closure(_) | SetE::Interior(_) | SetE::Exterior(_) => line || !crate::views::topology::on_line(s),
        SetE::Named(n) => sets(n).is_some_and(|d| below(&d)),
        SetE::Builder { cond, .. } => topology_in_formula(cond, sets, line, depth + 1),
        SetE::Product(parts) => parts.iter().any(go),
        SetE::Union(a, b) | SetE::Inter(a, b) | SetE::Diff(a, b) | SetE::SymDiff(a, b) | SetE::Compose(a, b) => go(a) || go(b),
        SetE::Complement(a) | SetE::Inverse(a) | SetE::Image(_, a) | SetE::Preimage(_, a) | SetE::Order(_, a, _) => go(a),
        SetE::Class(_, r) => sets(r).is_some_and(|d| below(&d)),
        SetE::Finite(_) | SetE::Interval { .. } | SetE::Numbers(_) | SetE::Empty => false,
    }
}

fn topology_in_formula(f: &Formula, sets: SetLookup, line: bool, depth: usize) -> bool {
    let go = |f: &Formula| topology_in_formula(f, sets, line, depth);
    match f {
        Formula::In(_, s) | Formula::Set(s) => topology_in_set(s, sets, line, depth),
        Formula::Not(a) => go(a),
        Formula::And(v) | Formula::Or(v) => v.iter().any(go),
        Formula::Xor(a, b) | Formula::Iff(a, b) | Formula::Implies(a, b) | Formula::Nand(a, b) | Formula::Nor(a, b) => go(a) || go(b),
        Formula::Big { cond, body, .. } => go(cond) || go(body),
        Formula::Quant { range, body, .. } => range.as_ref().is_some_and(|s| topology_in_set(s, sets, line, depth)) || go(body),
        Formula::True | Formula::False | Formula::Chain(_) | Formula::Ne(..) => false,
    }
}

/// 集合が、点の近くを見て描く位相の演算（平面・空間の集合の ∂・閉包・内部・外部）を含むか
pub fn set_has_topology(s: &SetE, sets: SetLookup) -> bool {
    topology_in_set(s, sets, false, 0)
}

/// 論理式が、点の近くを見て描く位相の演算を含むか
pub fn has_topology(f: &Formula, sets: SetLookup) -> bool {
    topology_in_formula(f, sets, false, 0)
}

/// 論理式が位相の演算を含むか（数直線の集合の演算も）
pub fn mentions_topology(f: &Formula, sets: SetLookup) -> bool {
    topology_in_formula(f, sets, true, 0)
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
    mentions_topology(f, sets) && go(f, sets)
}

/// 位相の演算の中身の名前 `n` が集合でないときの誤り
fn not_a_set(op: TopoOp, n: &str) -> String {
    match op {
        // ∮_{∂D} の D がまだ決まっていない（文書 33 の TI12。小文字の ∂x は偏微分のつもりの書き方）
        TopoOp::Boundary if n.starts_with(|c: char| c.is_ascii_uppercase()) => {
            format!("集合 {n} が決まっていません。{n} = {{(x, y) | …}} か {n}: x^2 + y^2 ≤ 1 のような行で決めてください")
        }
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
                    return Err(not_a_set(op, n));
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
                    return Err(not_a_set(op, n));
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
        // ⋃_k {…}・⋂_k {…}: 標準の点の {x ∣ ⋃_k (x ∈ {…})}。番号の名前が点の名前なら読まない（文書 26 の SN6）
        Formula::Big { .. } => {
            let Formula::Big { or, vars, cond, body } = &crate::views::point_letters::open_formula(f.clone()) else { return None };
            let body = as_set(body)?;
            let point = standard_point(arity(&body, &|_| None).ok().filter(|k| *k > 0)?).ok()?;
            if components(&point).iter().any(|c| matches!(c, Expr::Var(v) if vars.uses_var(v))) {
                return None;
            }
            let cond = Formula::Big { or: *or, vars: vars.clone(), cond: cond.clone(), body: Box::new(Formula::In(point.clone(), body)) };
            SetE::Builder { point, cond: Box::new(cond) }
        }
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

/// 命題変数の全部に ∀・∃ の付いた文 $\forall p,q,\ \lnot(p\land q)\Leftrightarrow\lnot p\lor\lnot q$ の真偽と、
/// 外側の ∀（∃）だけで決まる反例（例）の値。範囲の書いていない文字だけで、量化していない文字の残る文は None
pub fn quantified_propositional(source: &str, names: &[String], sets: SetLookup) -> Option<(bool, Vec<(String, bool)>)> {
    let mut rest = source.trim();
    let mut heads: Vec<(bool, String)> = Vec::new();
    loop {
        let exists = if rest.starts_with("@forall(") { false } else if rest.starts_with("@exists(") { true } else { break };
        let (inside, after) = rest["@forall(".len()..].split_once(')')?;
        for v in inside.split(',').map(str::trim) {
            if v.is_empty() || !v.chars().all(|c| c.is_alphanumeric() || c == '_') || heads.iter().any(|(_, w)| w == v) {
                return None;
            }
            heads.push((exists, v.to_string()));
        }
        rest = after.trim_start();
    }
    // 囲む括弧の中の量化は読まない（記号のある文だけ。文字 1 つの ∀p p も、数の文字との見分けが付かないので受けない）
    let (f, vars) = propositional(rest, names, sets)?;
    if heads.is_empty() || heads.len() > 12 || !vars.iter().all(|v| heads.iter().any(|(_, w)| w == v)) {
        return None;
    }
    fn run(k: usize, heads: &[(bool, String)], put: &mut Vec<bool>, f: &Formula) -> Option<bool> {
        let Some((exists, _)) = heads.get(k) else {
            return truth_value(f, &|n| heads.iter().position(|(_, v)| v == n).map(|i| put[i]));
        };
        for v in [true, false] {
            put.truncate(k);
            put.push(v);
            if run(k + 1, heads, put, f)? == *exists {
                return Some(*exists);
            }
        }
        Some(!exists)
    }
    let mut put = Vec::new();
    let truth = run(0, &heads, &mut put, &f)?;
    // 決め手の値があるのは、答えと同じ向きの量化が外側に並ぶ所まで
    let shown = heads.iter().zip(&put).take_while(|((exists, _), _)| *exists == truth).map(|((_, v), p)| (v.clone(), *p)).collect();
    Some((truth, shown))
}

/// 主張の形の式（$\dots\Leftrightarrow\dots$、中にも ⇒ のある $\dots\Rightarrow\dots$）が、変数のどの真偽でも成り立つか。
/// $P\Rightarrow Q$・$P\land Q$ のような、変数の値で変わる式を書いただけの行には何も言わない
pub(crate) fn tautology(f: &Formula, vars: &[String]) -> String {
    fn nested(f: &Formula) -> bool {
        match f {
            Formula::Implies(..) | Formula::Iff(..) => true,
            Formula::Not(a) => nested(a),
            Formula::And(v) | Formula::Or(v) => v.iter().any(nested),
            _ => false,
        }
    }
    let single = |f: &Formula| matches!(f, Formula::Set(SetE::Named(_)));
    let claim = match f {
        Formula::Iff(a, b) => !(single(a) && single(b)),
        // 仮定か結論に、また ⇒・⇔ のある文
        Formula::Implies(a, b) => nested(a) || nested(b),
        _ => false,
    };
    // 仮定が、∨・¬ のある文を「かつ」で並べた (P∨Q)∧¬P⇒Q は、推論の規則の主張。真のときだけ言う（P∧Q⇒P は、式を書いただけの行）
    let rule = matches!(f, Formula::Implies(a, _) if matches!(&**a, Formula::And(v) if v.iter().any(|f| !single(f))));
    if !claim && !rule || vars.len() > 12 {
        return String::new();
    }
    let at = |m: u32, n: &str| vars.iter().position(|v| v == n).map(|k| m >> k & 1 == 0);
    let broken = (0..1u32 << vars.len()).find(|m| truth_value(f, &|n| at(*m, n)) != Some(true));
    match broken {
        None => "。成り立つ（真）: 変数のどの真偽でも成り立ちます（恒真）".into(),
        // 変数の値で変わる式を書いただけの行
        Some(_) if !claim => String::new(),
        Some(m) => format!("。成り立たない（偽）。反例: {}", vars.iter().map(|v| format!("{} = {}", crate::expand::pretty_name(v), if at(m, v) == Some(true) { "真" } else { "偽" })).collect::<Vec<_>>().join("、")),
    }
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
    /// `coords` の表示範囲（∃n ∈ ℤ で、図に関わる整数を選ぶ。分からなければ空。文書 26 の SN7）
    pub ranges: Vec<(f64, f64)>,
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
    let opened = open_images(f, sets);
    let f = opened.as_ref().unwrap_or(f);
    if !has_quantifier(f, sets) {
        return Ok((f.clone(), Vec::new()));
    }
    let apart = vectors::split(f, params);
    let f = apart.as_ref().unwrap_or(f);
    let near = approximated(f, params, opts, sets);
    // 「または」で分けると多すぎて描けない式になっていないか
    let heavy = |g: &Formula| resolve(g, &opts.coords, sets).is_ok_and(|g| opened_size(&g) > MOST_OPENED || dnf(&nnf(&g, false), MAX_CLAUSES).is_none());
    if near.as_ref().is_ok_and(|(g, notes)| notes.is_empty() && !heavy(g)) {
        return near;
    }
    // 実数の番号が片側の辺に単調に入るだけなら、端の値で
    if let Some(g) = index_ends::removed(f, sets) {
        let exact = approximated(&g, params, opts, sets);
        if exact.as_ref().is_ok_and(|(g, notes)| notes.is_empty() && !heavy(g)) {
            return exact;
        }
    }
    // 等分点の近似になる・読めない条件は、式の計算だけで正確に消せれば、そちらで（文書 31 の LF4）
    match crate::judge::regions::exact(f, params, sets, &opts.coords) {
        Some(g) => Ok((settle_points(g, params), Vec::new())),
        None => near,
    }
}

/// ∃・∀ を消せるか（中間値の定理などの近似でも）。初等関数の入った条件は、多項式の計算（[`crate::judge::regions`]）では消せないので、そこは試さない
pub(crate) fn solved(f: &Formula, params: &crate::eval::Params, opts: &QuantOptions, sets: SetLookup) -> bool {
    if approximated(f, params, opts, sets).is_ok() {
        return true;
    }
    let calls = std::cell::Cell::new(false);
    f.rewrite_exprs(&|e: &Expr| {
        calls.set(calls.get() || matches!(e, Expr::Call(..)));
        None
    });
    !calls.get() && crate::judge::regions::exact(f, params, sets, &opts.coords).is_some()
}

/// [`eliminate`] の、内側から 1 つずつ消す道
fn approximated(f: &Formula, params: &crate::eval::Params, opts: &QuantOptions, sets: SetLookup) -> Result<(Formula, Vec<String>), String> {
    let run = |n: usize| -> Result<(Formula, Vec<String>), String> {
        let ranges = opts.coords.iter().cloned().zip(opts.ranges.iter().copied()).collect();
        let mut e = Eliminator { params, opts, sets, n, bound: Vec::new(), ranges, notes: Vec::new() };
        let out = settle_points(e.formula(f, 0)?, params);
        Ok((out, e.notes))
    };
    let (out, notes) = run(opts.samples.max(2))?;
    match formula_sweep_depth(&out) {
        0 | 1 => Ok((out, notes)),
        2 => run((opts.samples / 2).max(2)),
        _ => Err("∃・∀ の入れ子は 2 段まで（等分点で近似する ∃・∀ を 3 段以上重ねると、計算が重すぎます）".into()),
    }
}

/// 割る式が 0 の枝の点・線（[`zero_lit`] の |e| ≤ 0）を、描ける形にそろえる: 領域と一緒なら |e| ≤ 0 のまま（領域の縁の線と印を作る道が、
/// 入る点の印にする）、曲線と一緒か、ほかに何も無ければ等式 e = 0（点・曲線として描く）。集合はどちらも同じ
fn settle_points(f: Formula, ps: &crate::eval::Params) -> Formula {
    /// 「かつ」でつながる等式の数の最大
    fn equations(f: &Formula) -> usize {
        match f {
            Formula::Chain(c) => c.rels.iter().filter(|r| **r == Rel::Eq).count(),
            Formula::And(v) => v.iter().map(equations).sum(),
            Formula::Or(v) => v.iter().map(equations).max().unwrap_or(0),
            Formula::Set(SetE::Builder { cond, .. }) => equations(cond),
            _ => 0,
        }
    }
    /// |e| ≤ 0 の付かない枝があるか
    fn wide(f: &Formula) -> bool {
        match f {
            Formula::False => false,
            Formula::Chain(c) => zero_of(c).is_none(),
            Formula::And(v) => v.iter().all(wide),
            Formula::Or(v) => v.iter().any(wide),
            Formula::Set(SetE::Builder { cond, .. }) => wide(cond),
            _ => true,
        }
    }
    /// 「かつ」の中の等式を、|e| ≤ 0 のある「または」の枝に配って片付ける（y = x² ∧ (x ≠ 0 ∨ (x = 0 ∧ y = 0)) の点の枝を、
    /// 等式 3 本の点でなく x = 0 ∧ y = 0 に。円周の上に無い点の枝は消す）
    fn share(v: Vec<Formula>, ps: &crate::eval::Params) -> Vec<Formula> {
        let atom = |f: &Formula| match f {
            Formula::Chain(c) if c.rels.len() == 1 => {
                let (l, r) = (c.exprs[0].clone(), c.exprs[1].clone());
                Some(match c.rels[0] {
                    Rel::Lt => Lit { l, op: Op::Lt, r },
                    Rel::Le => Lit { l, op: Op::Le, r },
                    Rel::Gt => Lit { l: r, op: Op::Lt, r: l },
                    Rel::Ge => Lit { l: r, op: Op::Le, r: l },
                    Rel::Eq => Lit { l, op: Op::Eq, r },
                })
            }
            Formula::Ne(l, r) => Some(Lit { l: l.clone(), op: Op::Ne, r: r.clone() }),
            _ => None,
        };
        let v: Vec<Formula> = v.iter().flat_map(conjuncts).cloned().collect();
        let (eqs, mut rest): (Vec<Formula>, Vec<Formula>) = v.into_iter().partition(|f| atom(f).is_some_and(|l| l.op == Op::Eq));
        let Some(k) = rest.iter().position(|f| matches!(f, Formula::Or(_)) && !matches!(f, Formula::Or(p) if p.iter().all(wide))).filter(|_| !eqs.is_empty()) else {
            return eqs.into_iter().chain(rest).collect();
        };
        let Formula::Or(parts) = rest.remove(k) else { return eqs.into_iter().chain(rest).collect() };
        let mut out = Vec::new();
        for p in parts {
            let all: Vec<Formula> = conjuncts(&p).into_iter().chain(&eqs).cloned().collect();
            let lits: Option<Vec<Lit>> = if wide(&p) { None } else { all.iter().map(atom).collect() };
            match lits {
                Some(lits) => out.extend(tidy_branch(lits, ps).map(|lits| and_of(lits.into_iter().map(lit_formula).collect()))),
                None => out.push(Formula::And(all)),
            }
        }
        rest.push(or_of(out));
        rest
    }
    fn equal(f: Formula, ps: &crate::eval::Params) -> Formula {
        let equal = |f| equal(f, ps);
        let each = |v: Vec<Formula>| v.into_iter().map(equal).collect();
        match f {
            Formula::Chain(ref c) => match zero_of(c) {
                Some(e) => lit_formula(Lit { l: e.clone(), op: Op::Eq, r: Expr::Num(0.0) }),
                None => f,
            },
            Formula::And(v) => and_of(each(share(v, ps))),
            Formula::Or(v) => Formula::Or(each(v)),
            Formula::Not(a) => Formula::Not(Box::new(equal(*a))),
            Formula::Set(SetE::Builder { point, cond }) => Formula::Set(SetE::Builder { point, cond: Box::new(equal(*cond)) }),
            f => f,
        }
    }
    /// |e| ≤ 0 があるか
    fn has_zero(f: &Formula) -> bool {
        match f {
            Formula::Chain(c) => zero_of(c).is_some(),
            Formula::And(v) | Formula::Or(v) => v.iter().any(has_zero),
            Formula::Not(a) => has_zero(a),
            Formula::Set(SetE::Builder { cond, .. }) => has_zero(cond),
            _ => false,
        }
    }
    if !has_zero(&f) {
        return f;
    }
    // 曲線になる等式の数（2D 表示なら 1 本、3D 表示なら 2 本。1 本は曲面）
    let curve = if crate::equation::flat_view() { 1 } else { 2 };
    if equations(&f) >= curve || !wide(&f) { equal(f, ps) } else { f }
}

/// 条件 e = 0 を、不等式の原子 |e| ≤ 0 で（[`settle_points`] が描く形を決める）
fn zero_lit(e: Expr) -> Lit {
    let e = match e {
        Expr::Neg(a) => *a,
        e => e,
    };
    Lit { l: Expr::Call(crate::functions::Func::Abs, vec![e]), op: Op::Le, r: Expr::Num(0.0) }
}

/// 条件 e ≠ 0 の枝。3D 表示では e < 0 と e > 0 の 2 つ（「または」の中の ≠ は抜いた面を描かないため）
fn nonzero(e: &Expr) -> Vec<Vec<Lit>> {
    let zero = || Expr::Num(0.0);
    if crate::equation::flat_view() {
        vec![vec![Lit { l: e.clone(), op: Op::Ne, r: zero() }]]
    } else {
        vec![vec![Lit { l: e.clone(), op: Op::Lt, r: zero() }], vec![Lit { l: zero(), op: Op::Lt, r: e.clone() }]]
    }
}

/// 原子 |e| ≤ 0（[`zero_lit`]）の e
fn zero_of(c: &crate::parser::Chain) -> Option<&Expr> {
    match (c.exprs.as_slice(), c.rels.as_slice()) {
        ([Expr::Call(crate::functions::Func::Abs, a), Expr::Num(z)], [Rel::Le]) if *z == 0.0 && a.len() == 1 => Some(&a[0]),
        _ => None,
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
pub(crate) fn lit_formula(l: Lit) -> Formula {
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
pub(crate) fn end_value(e: &Expr, params: &crate::eval::Params) -> Option<f64> {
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
    /// 名前の動く範囲（表示中の座標・外側の集合の点の名前・外側で束縛している変数。後ろが内側）
    ranges: Vec<(String, (f64, f64))>,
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
            Formula::In(_, s) | Formula::Set(s) if !set_has_quantifier(s, self.sets, 0) => f.clone(),
            Formula::In(p, s) => {
                let at: Vec<(f64, f64)> = components(p).iter().map(|e| self.range_of(e)).collect();
                Formula::In(p.clone(), self.set(s, Some(&at), depth)?)
            }
            Formula::Set(s) => {
                let at: Vec<(f64, f64)> = self.opts.coords.iter().map(|c| self.range_of(&Expr::Var(c.clone()))).collect();
                Formula::Set(self.set(s, Some(&at), depth)?)
            }
            Formula::Big { or, vars, cond, body } => Formula::Big { or: *or, vars: vars.clone(), cond: b(self, cond)?, body: b(self, body)? },
            Formula::Quant { exists, var, range, body } => self.quant(*exists, var, range.as_deref(), body, depth)?,
        })
    }

    /// 集合の中の ∃・∀ を消す。∃・∀ を含む名前の集合は、定義を開く。`at` は、集合の点の成分の動く範囲（先頭から）
    fn set(&mut self, s: &SetE, at: Option<&[(f64, f64)]>, depth: usize) -> Result<SetE, String> {
        if !set_has_quantifier(s, self.sets, 0) {
            return Ok(s.clone());
        }
        if depth > MAX_SET_DEPTH {
            return Err("集合の定義が深すぎます（自分自身を使っていませんか）".into());
        }
        let b = |me: &mut Self, x: &SetE| me.set(x, at, depth).map(Box::new);
        Ok(match s {
            SetE::Named(n) => match (self.sets)(n) {
                Some(d) => self.set(&d, at, depth + 1)?,
                None => s.clone(),
            },
            SetE::Builder { point, cond } => SetE::Builder { point: point.clone(), cond: Box::new(self.builder_cond(point, cond, at, depth + 1)?) },
            SetE::Product(parts) => {
                let mut from = 0;
                let mut out = Vec::with_capacity(parts.len());
                for p in parts {
                    let k = arity(p, self.sets).unwrap_or(1);
                    out.push(self.set(p, at.and_then(|a| a.get(from..)), depth)?);
                    from += k;
                }
                SetE::Product(out)
            }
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
                let cond = Box::new(self.builder_cond(&point, &cond, at, depth + 1)?);
                SetE::Builder { point, cond }
            }
        })
    }

    /// ∃・∀ 1 つ（中身の ∃・∀ を先に消す）。範囲は区間（端の開閉のとおり。文書 26 の 2.2）・ℝ（None）と、ほかの集合・端が座標の式の区間
    /// （[`Self::over_set`]。文書 26 の SN7）
    fn quant(&mut self, exists: bool, var: &str, range: Option<&SetE>, body: &Formula, depth: usize) -> Result<Formula, String> {
        let sym = if exists { "∃" } else { "∀" };
        if crate::equation::coord_index(var).is_some() || self.opts.coords.iter().any(|c| c == var) {
            // {x ∣ ∃y …} の y は、外の座標と別の文字に
            let mut used = Vec::new();
            body.collect_vars(&mut used);
            let new = format!("{var}′");
            // 整数を動く y だけ（区間を動く文は、この誤りを受けて、別の消去の道が読む）
            if !matches!(range, Some(SetE::Numbers('ℕ' | 'ℤ'))) || used.contains(&new) || range.is_some_and(|r| { let mut v = Vec::new(); r.collect_vars(&mut v); v.iter().any(|n| n == var) }) {
                return Err(format!("{sym} の変数に座標 {var} は使えません"));
            }
            let body = substitute(body, &|n: &str| (n == var).then(|| Expr::Var(new.clone())));
            return self.quant(exists, &new, range, &body, depth);
        }
        let span = match range {
            Some(set @ SetE::Interval { lo, hi, lo_open, hi_open }) => {
                let ps = self.params();
                let value = |e: &Expr| crate::expand::expand(e, &ps).ok().and_then(|e| end_value(&e, &ps));
                match (value(lo), value(hi)) {
                    (Some(lo), Some(hi)) => Span::new(lo, hi, *lo_open, *hi_open),
                    _ => {
                        // 決めていない名前なら、その名前の誤り（画面が「a のスライダーを追加」を出す。BF23）。座標・外側の変数の式なら、範囲を条件に
                        for e in [lo, hi].into_iter().filter(|e| value(e).is_none()) {
                            let e = crate::expand::expand(e, &ps).unwrap_or_else(|_| e.clone());
                            let mut names = Vec::new();
                            e.collect_vars(&mut names);
                            if !names.iter().any(|n| !ps.contains_key(n)) {
                                return Err(format!("{sym} の範囲は、数とパラメータで書いてください"));
                            }
                        }
                        return self.over_set(exists, var, set, body, depth);
                    }
                }
            }
            Some(set) => {
                if let Some(f) = term_by_term(exists, var, set, body, &[]) {
                    return self.formula(&f, depth);
                }
                return self.over_set(exists, var, set, body, depth);
            }
            None => Span::new(f64::NEG_INFINITY, f64::INFINITY, true, true),
        };
        if span.lo == f64::INFINITY || span.hi == f64::NEG_INFINITY {
            return Err(format!("{sym} の範囲の端が正しくありません"));
        }
        // 範囲が空（1 点で、どちらかの端が開いているときも）: ∃ は偽、∀ は真
        if span.is_empty() {
            self.note(format!("{sym}{var} の範囲が空なので{}", if exists { "偽" } else { "真" }));
            return Ok(if exists { Formula::False } else { Formula::True });
        }
        self.over_span(exists, var, span, body, depth)
    }

    /// 空でない区間の上の量化
    fn over_span(&mut self, exists: bool, var: &str, span: Span, body: &Formula, depth: usize) -> Result<Formula, String> {
        let (lo, hi) = (span.lo, span.hi);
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
                    .filter(|v| span.contains(*v))
                    .map(|v| fold_known(&substitute(&rest, &|n: &str| (n == var).then_some(Expr::Num(v))), &ps, self.sets, 0))
                    .filter(|f| *f != Formula::False)
                    .collect();
                if alts.is_empty() {
                    return Ok(Formula::False);
                }
                return self.formula(&or_of(alts), depth);
            }
        }
        // ∀a (a ∈ {…} ⇒ φ) は ¬∃a (a ∈ {…} ∧ ¬φ)
        if let (false, Formula::Implies(p, q)) = (exists, body) {
            if finite_domain(var, p, &self.params()).is_some() {
                let body = Formula::And(vec![(**p).clone(), Formula::Not(q.clone())]);
                return Ok(Formula::Not(Box::new(self.over_span(true, var, span, &body, depth)?)));
            }
        }
        let inner = self.inside(var, (lo, hi), body, depth)?;
        self.bound.push(var.to_string());
        let out = self.eliminate_one(exists, var, span, &inner);
        self.bound.pop();
        out
    }

    /// 中身に ∃・∀ が残っていない量化 1 つを消す
    fn eliminate_one(&mut self, exists: bool, var: &str, span: Span, body: &Formula) -> Result<Formula, String> {
        let ps = self.params();
        // ∀a ¬φ は ¬∃a φ
        if let (false, Formula::Not(inner)) = (exists, body) {
            return Ok(Formula::Not(Box::new(self.eliminate_one(true, var, span, inner)?)));
        }
        // 有限集合の ∃ などが作った大きい「または」は、∃ なら項ごとに、∀ なら否定（大きい「かつ」）で消す
        if !exists && ranges::split_wide(body).is_some() {
            let out = self.eliminate_one(true, var, span, &Formula::Not(Box::new(body.clone())))?;
            return Ok(Formula::Not(Box::new(out)));
        }
        let cs = self.expanded_clauses(body)?;
        if exists {
            let parts = cs.into_iter().map(|c| self.exists_clause(var, span, c, &ps, "∃", false)).collect::<Result<Vec<_>, _>>()?;
            Ok(or_of(parts))
        } else {
            self.forall(var, span, cs, &ps)
        }
    }

    /// ∃a（かたまり 1 つ）。`solved` は、等式を解いた後の「どの a でもよい」枝の残りの条件か（≠ も受ける）
    fn exists_clause(&mut self, var: &str, span: Span, clause: Vec<Lit>, ps: &crate::eval::Params, sym: &str, solved: bool) -> Result<Formula, String> {
        use crate::diff::{neg, sub};
        let (lo, hi) = (span.lo, span.hi);
        // 有限の端が開いている: 端の値が取られるかを見る（閉じた端だけなら、今までの式のまま）
        let open = has_open_end(&span);
        let (mut with, free): (Vec<Lit>, Vec<Lit>) = clause.into_iter().map(|l| self.cancelled(l, var, ps)).partition(|l| lit_uses(l, var));
        // 内側の量化が残した |e| ≤ 0 は、等式 e = 0 として解く
        for l in &mut with {
            if let (Expr::Call(crate::functions::Func::Abs, a), Op::Le, Expr::Num(z)) = (&l.l, l.op, &l.r) {
                if *z == 0.0 && a.len() == 1 {
                    *l = Lit { l: a[0].clone(), op: Op::Eq, r: Expr::Num(0.0) };
                }
            }
        }
        let mut out: Vec<Formula> = free.into_iter().map(lit_formula).collect();
        if with.is_empty() {
            return Ok(and_of(out));
        }
        // a だけの条件（0 ≤ a ≤ π など）は、範囲にする（文書 26 の SN7）
        if let Some(f) = self.hoist(var, &span, &with, ps, sym)? {
            out.push(f);
            return Ok(and_of(out));
        }
        let finite = lo.is_finite() && hi.is_finite();
        let le0 = |e: Expr, strict: bool| lit_formula(Lit { l: e, op: if strict { Op::Lt } else { Op::Le }, r: Expr::Num(0.0) });
        if with.iter().any(|l| l.op == Op::Eq) {
            // 等式 1 本だけで a について 2 次以下: 中間値の定理（正確）
            if let [l] = with.as_slice() {
                let f = sub(l.l.clone(), l.r.clone());
                if open {
                    if let Some(f) = polynomial_image(l, var, &span, ps) {
                        out.push(f);
                        return Ok(and_of(out));
                    }
                }
                if open || !finite {
                    if let Some(f) = quadratic_equation(&f, var, &span, ps) {
                        out.push(f);
                        return Ok(and_of(out));
                    }
                }
                if finite && !open && crate::sweep::degree(&f, var).is_some() {
                    // a の係数の分母（a/x = y の x）が 0 なら、値が無い
                    let mut poles = Vec::new();
                    coefficient_poles(&f, var, ps, &mut poles);
                    for (e, c) in poles {
                        let l = cond_lit(e, c);
                        match settled(&l, ps) {
                            Some(false) => return Ok(Formula::False),
                            Some(true) => {}
                            None => out.push(lit_formula(l)),
                        }
                    }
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
                        if let Some(f) = self.continuous_image(var, l, &span, ps, sym) {
                            out.push(f);
                            return Ok(and_of(out));
                        }
                    }
                }
                // a を含む分母を払えば 2 次以下になる等式（x = a/(1 + a)）
                let cleared = with.iter().enumerate().filter(|(_, l)| l.op == Op::Eq).find_map(|(k, l)| self.cleared(l, var, &span, ps).map(|c| (k, c)));
                if let Some((k, mut c)) = cleared {
                    c.extend(with.iter().enumerate().filter(|(j, _)| *j != k).map(|(_, l)| l.clone()));
                    out.push(self.exists_clause(var, span, c, ps, sym, solved)?);
                    return Ok(and_of(out));
                }
                return Err(format!(
                    "{sym}{var} の中の等式が {var} について解けません（{var} を含む条件が等式 1 本だけなら、行の先頭で範囲で重ねて描けます）"
                ));
            };
            let rest: Vec<&Lit> = with.iter().enumerate().filter(|(j, _)| *j != k).map(|(_, l)| l).collect();
            let mut alts = Vec::with_capacity(roots.len());
            for root in roots {
                let conds: Vec<Lit> = root.conds.into_iter().map(|(e, c)| cond_lit(e, c)).collect();
                // 数だけで偽と分かる条件のある枝は無い（値の無い解を残さない）
                if conds.iter().any(|l| settled(l, ps) == Some(false)) {
                    continue;
                }
                let Some(value) = root.value else {
                    // どの a でもよい枝: 残りの条件（と、a を含む条件）を満たす a があるか
                    let Some(left) = tidy_branch(conds.into_iter().chain(rest.iter().map(|l| (*l).clone())).collect(), ps) else { continue };
                    alts.push(self.exists_clause(var, span, left, ps, sym, true)?);
                    continue;
                };
                let put = |e: &Expr| e.substitute(&|v: &str| (v == var).then(|| value.clone()));
                let below = |strict: bool| if strict { Op::Lt } else { Op::Le };
                let mut c = Vec::new();
                if lo.is_finite() {
                    c.push(lit_formula(Lit { l: Expr::Num(lo), op: below(span.lo_open), r: value.clone() }));
                }
                if hi.is_finite() {
                    c.push(lit_formula(Lit { l: value.clone(), op: below(span.hi_open), r: Expr::Num(hi) }));
                }
                c.extend(conds.into_iter().map(lit_formula));
                let lits: Vec<Lit> = rest.iter().map(|l| Lit { l: put(&l.l), op: l.op, r: put(&l.r) }).collect();
                // 数だけで偽と分かる条件のある枝は無い（x a = x の x ≠ 0 では a = 1）
                if lits.iter().any(|l| decided(l, ps) == Some(false)) {
                    continue;
                }
                c.extend(lits.into_iter().map(lit_formula));
                alts.push(and_of(c));
            }
            out.push(or_of(alts));
            return Ok(and_of(out));
        }
        if let Some(k) = with.iter().position(|l| l.op == Op::Ne).filter(|_| solved) {
            // u ≠ v は u < v ∨ u > v
            let mut parts = Vec::with_capacity(2);
            for flip in [false, true] {
                let mut c = with.clone();
                let Lit { l, r, .. } = c[k].clone();
                c[k] = if flip { Lit { l: r, op: Op::Lt, r: l } } else { Lit { l, op: Op::Lt, r } };
                match self.exists_clause(var, span, c, ps, sym, true)? {
                    Formula::True => return Ok(and_of(out)),
                    Formula::False => {}
                    f => parts.push(f),
                }
            }
            out.push(or_of(parts));
            return Ok(and_of(out));
        }
        if with.iter().any(|l| l.op == Op::Ne) {
            return Err(format!("{sym}{var} の作用域の中の ≠ は、まだ描けません（{var} について解ける等式と組にすれば描けます）"));
        }
        // 不等式だけ: min_a max_j g_j ≤ 0
        let strict = with.iter().all(|l| l.op == Op::Lt);
        // 開いた端は、< だけなら閉じた端と同じ（g < 0 の所は端の近くまで続く）。≤ があれば、最小が開いた端でだけ取られるかを見る
        let unsure = open && !strict;
        if unsure {
            // |a − x| ≤ 1・min(…) ≤ 0 は、「かつ」「または」に分けてから（分けた不等式ごとに、端の値が取られるかを正確に決められる）
            let found = with.iter().enumerate().find_map(|(k, l)| split_extreme(l, var).map(|s| (k, s)));
            if let Some((k, (both, pair))) = found {
                let mut others = with;
                others.remove(k);
                if both {
                    others.extend(pair);
                    out.push(self.exists_clause(var, span, others, ps, sym, solved)?);
                } else {
                    let mut parts = Vec::with_capacity(2);
                    for l in pair {
                        let c = others.iter().cloned().chain([l]).collect();
                        parts.push(self.exists_clause(var, span, c, ps, sym, solved)?);
                    }
                    out.push(or_of(parts));
                }
                return Ok(and_of(out));
            }
        }
        if let ([l], true) = (with.as_slice(), unsure) {
            if let Some(f) = quadratic_exists(l, var, &span, ps) {
                out.push(f);
                return Ok(and_of(out));
            }
            if finite {
                if let Some(f) = self.continuous_image(var, l, &span, ps, sym) {
                    out.push(f);
                    return Ok(and_of(out));
                }
            }
        }
        let linear = linear_exists(var, &span, &with, ps);
        let g = with.into_iter().map(|l| sub(l.l, l.r)).reduce(|a, b| Expr::Call(crate::functions::Func::Max, vec![a, b])).unwrap_or(Expr::Num(0.0));
        if finite && !unsure {
            let m = crate::sweep::minimum(&g, var, (lo, hi), self.n, ps);
            if m.exact {
                out.push(le0(m.expr, strict));
                return Ok(and_of(out));
            }
        }
        // a について 1 次の不等式だけなら、下の限りと上の限りの組で正確に消す（R ∘ R など。文書 13 の RL4）
        if let Some(f) = linear {
            out.push(self.without_sliders(f));
            return Ok(and_of(out));
        }
        let m = self.extremum(&g, var, (lo, hi), ps, sym, false);
        if unsure {
            self.note(format!("{sym}{var} の範囲の開いた端でだけ成り立つ点は確かめられていません"));
        }
        out.push(le0(m, strict));
        Ok(and_of(out))
    }

    /// 等式 h(a) = g（h は a だけの式、g は a を含まない）の ∃a ∈ [lo, hi] を、h が [lo, hi] で連続なら
    /// 中間値の定理で $\min h \le g \le \max h$ にする（#286。不等式 h(a) ≤ g・g ≤ h(a) なら、その片側だけ）。
    /// 連続は飾り付きの区間演算で確かめる（確かめられなければ None）。
    /// 最小・最大は等分点の値を、区間演算の分枝限定で囲い込んだもの（囲い込めなければ等分点の値で、注記に近似と書く）。
    /// 開いた端でだけ取られる最小・最大は < にする（[`taken_inside`]）
    fn continuous_image(&mut self, var: &str, l: &Lit, span: &Span, ps: &crate::eval::Params, sym: &str) -> Option<Formula> {
        let (h, g, left) = match (l.l.uses_var(var), l.r.uses_var(var)) {
            (true, false) => (&l.l, &l.r, true),
            (false, true) => (&l.r, &l.l, false),
            _ => return None,
        };
        let (lo, hi) = (span.lo, span.hi);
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
        let (open, close) = (if span.lo_open { '(' } else { '[' }, if span.hi_open { ')' } else { ']' });
        self.note(if min_sure && max_sure {
            format!("{sym}{var} は中間値の定理（{var} ∈ {open}{a}, {b}{close} での最小・最大は、区間演算で囲い込んだ値）")
        } else {
            format!("{sym}{var} は中間値の定理（{var} ∈ {open}{a}, {b}{close} での最小・最大は、{n} 等分した点での近似）")
        });
        // 等式なら両側、h ≤ g なら下だけ、g ≤ h なら上だけ
        let mut out = Vec::new();
        for (is_max, value) in [(false, min), (true, max)] {
            if l.op != Op::Eq && is_max == left {
                continue;
            }
            let taken = if has_open_end(span) {
                let slope = crate::diff::diff(h, var).ok().and_then(|d| crate::eval::Program::compile_with(&d, &[var], ps).ok());
                taken_inside(&prog, slope.as_ref(), span, value, n, is_max).unwrap_or_else(|| {
                    self.note(format!("{var} の範囲の開いた端での値 {} が入るかは確かめられていません", crate::critical::num_text(value)));
                    false
                })
            } else {
                true
            };
            let op = if taken && l.op != Op::Lt { Op::Le } else { Op::Lt };
            let (x, y) = if is_max { (g.clone(), Expr::Num(value)) } else { (Expr::Num(value), g.clone()) };
            out.push(lit_formula(Lit { l: x, op, r: y }));
        }
        Some(and_of(out))
    }

    /// ∀a（かたまりの並び）
    fn forall(&mut self, var: &str, span: Span, cs: Vec<Vec<Lit>>, ps: &crate::eval::Params) -> Result<Formula, String> {
        use crate::diff::sub;
        let (with, free): (Vec<Vec<Lit>>, Vec<Vec<Lit>>) = cs.into_iter().partition(|c| c.iter().any(|l| lit_uses(l, var)));
        let mut out: Vec<Formula> = free.into_iter().map(|c| and_of(c.into_iter().map(lit_formula).collect())).collect();
        if with.is_empty() {
            return Ok(or_of(out));
        }
        // a だけのかたまり（0 ≤ a ≤ 1 ⇒ φ の a < 0・1 < a）が成り立つ所は、範囲から除く（文書 26 の SN7）
        if let Some((spans, rest)) = self.narrowed(var, &span, &with, ps) {
            let mut parts = Vec::with_capacity(spans.len());
            for s in spans {
                parts.push(if rest.is_empty() {
                    Formula::False
                } else if s.is_point() {
                    let at = |e: &Expr| e.substitute(&|v: &str| (v == var).then_some(Expr::Num(s.lo)));
                    let put = |c: &Vec<Lit>| and_of(c.iter().map(|l| lit_formula(Lit { l: at(&l.l), op: l.op, r: at(&l.r) })).collect());
                    or_of(rest.iter().map(put).collect())
                } else {
                    self.forall(var, s, rest.clone(), ps)?
                });
            }
            if parts.is_empty() {
                return Ok(Formula::True);
            }
            out.push(and_of(parts));
            return Ok(or_of(out));
        }
        if with.iter().flatten().any(|l| l.op == Op::Eq && lit_uses(l, var)) {
            return Err(format!("∀{var} の作用域の中の等式は、まだ描けません（∀ の中身は、不等式だけにしてください）"));
        }
        // ∀a (P ∧ Q) は (∀a P) ∧ (∀a Q): < と ≤ の混ざった「かつ」は、別々に（まとめて最大を取ると、< の境目の点まで入れてしまう）
        let mixed = with.iter().flatten().any(|l| l.op == Op::Lt) && with.iter().flatten().any(|l| l.op == Op::Le);
        if let (true, [clause]) = (mixed, &with[..]) {
            let (open, closed): (Vec<Lit>, Vec<Lit>) = clause.iter().cloned().partition(|l| l.op == Op::Lt);
            let parts = vec![self.forall(var, span.clone(), vec![open], ps)?, self.forall(var, span, vec![closed], ps)?];
            out.push(and_of(parts));
            return Ok(or_of(out));
        }
        // 開いた端で < があるときは、端の値だけが境目に乗ってもよい（∀a ∈ (0, 1), x > a は x ≥ 1）ので、下の ¬∃a ¬P で
        let unsure = has_open_end(&span) && with.iter().flatten().any(|l| l.op == Op::Lt);
        if !unsure && with.iter().flatten().all(|l| matches!(l.op, Op::Lt | Op::Le)) {
            // 不等式だけ: G = min_c max_j g_cj、max_a G ≤ 0
            let strict = with.iter().flatten().all(|l| l.op == Op::Lt);
            let max = |a: Expr, b: Expr| Expr::Call(crate::functions::Func::Max, vec![a, b]);
            let min = |a: Expr, b: Expr| Expr::Call(crate::functions::Func::Min, vec![a, b]);
            let g = with
                .into_iter()
                .filter_map(|c| c.into_iter().map(|l| sub(l.l, l.r)).reduce(max))
                .reduce(min)
                .unwrap_or(Expr::Num(0.0));
            let m = self.extremum(&g, var, (span.lo, span.hi), ps, "∀", true);
            out.push(lit_formula(Lit { l: m, op: if strict { Op::Lt } else { Op::Le }, r: Expr::Num(0.0) }));
            return Ok(or_of(out));
        }
        // ≠・開いた端の < を含む: ∀a P = ¬∃a ¬P（≠ の否定の等式を代入で消す）
        let p = or_of(with.into_iter().map(|c| and_of(c.into_iter().map(lit_formula).collect())).collect());
        let negated = clauses(&Formula::Not(Box::new(p)), &self.opts.coords, self.sets)?;
        let parts = negated
            .into_iter()
            .map(|c| self.exists_clause(var, span, c, ps, "∀", false))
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
            crate::sweep::sharp_maximum(g, var, range, self.n, ps)
        } else {
            crate::sweep::sharp_minimum(g, var, range, self.n, ps)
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
            if let ([Rel::Eq], [l, r]) = (c.rels.as_slice(), c.exprs.as_slice()) {
                if let Some(whole) = large_integer(&Lit { l: l.clone(), op: Op::Eq, r: r.clone() }, params) {
                    return if whole { Formula::True } else { Formula::False };
                }
            }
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
pub(crate) fn conjuncts(f: &Formula) -> Vec<&Formula> {
    match f {
        Formula::And(v) => v.iter().flat_map(conjuncts).collect(),
        f => vec![f],
    }
}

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
        if found.as_ref().map_or(true, |(v, _)| values.len() < v.len()) {
            found = Some((values, drop.then_some(k)));
        }
    }
    found
}

/// ∃a（a について 1 次の不等式だけのかたまり）を、下からの限り L と上からの限り U の組ごとの L ≤ U にして消す
/// （Fourier–Motzkin。正確。文書 13 の RL4 の R ∘ R）。|e| ≤ r は e ≤ r ∧ −e ≤ r に分ける。範囲の端も限りに入れる。
/// 係数が数でない原子・1 次でない原子があるか、組が多すぎれば None
fn linear_exists(var: &str, span: &Span, with: &[Lit], ps: &crate::eval::Params) -> Option<Formula> {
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
    if span.lo.is_finite() {
        lower.push((Expr::Num(span.lo), span.lo_open));
    }
    if span.hi.is_finite() {
        upper.push((Expr::Num(span.hi), span.hi_open));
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
pub(crate) fn solve_for(l: &Lit, var: &str, ps: &crate::eval::Params) -> Option<Vec<crate::solve::Root>> {
    use crate::diff::{add, div, mul, neg, sub};
    use crate::solve::{Root, RootCond};
    let isolated = match (l.l.uses_var(var), l.r.uses_var(var)) {
        (true, false) => crate::solve::isolate(&l.l, l.r.clone(), var, ps),
        (false, true) => crate::solve::isolate(&l.r, l.l.clone(), var, ps),
        _ => crate::solve::isolate(&sub(l.l.clone(), l.r.clone()), Expr::Num(0.0), var, ps),
    };
    if isolated.is_some() {
        return isolated;
    }
    // 2 次以下: a v² + b v + c = 0（a が 0 でなければ根の公式、0 で b が 0 でなければ −c / b、すべて 0 ならどの v でもよい。
    // 0 になりうるのは、座標による係数だけ）
    let g = sub(l.l.clone(), l.r.clone());
    let mut names = Vec::new();
    g.collect_vars(&mut names);
    let names: Vec<&str> = names.iter().map(|s| s.as_str()).collect();
    let (a, b, c, a_const, b_const) = crate::solve::quadratic(&g, var, &names, ps)?;
    let is_zero = |k: Option<f64>| k.map(|k| k.abs() <= 1e-12);
    let mut out = Vec::new();
    if is_zero(a_const) != Some(true) {
        let disc = sub(mul(b.clone(), b.clone()), mul(mul(Expr::Num(4.0), a.clone()), c.clone()));
        let root = Expr::Call(crate::functions::Func::Sqrt, vec![disc.clone()]);
        let two_a = mul(Expr::Num(2.0), a.clone());
        let mut conds = vec![(disc, RootCond::Ge0)];
        if a_const.is_none() {
            conds.push((tidy(&a), RootCond::Ne0));
        }
        out.push(Root { value: Some(div(add(neg(b.clone()), root.clone()), two_a.clone())), conds: conds.clone() });
        out.push(Root { value: Some(div(sub(neg(b.clone()), root), two_a)), conds });
    }
    if is_zero(a_const) != Some(false) {
        let flat = if a_const.is_none() { vec![(tidy(&a), RootCond::Eq0)] } else { Vec::new() };
        if is_zero(b_const) != Some(true) {
            let mut conds = flat.clone();
            if b_const.is_none() {
                conds.push((tidy(&b), RootCond::Ne0));
            }
            out.push(Root { value: Some(div(neg(c.clone()), b.clone())), conds });
        }
        if is_zero(b_const) != Some(false) {
            let mut conds = flat;
            if b_const.is_none() {
                conds.push((tidy(&b), RootCond::Eq0));
            }
            conds.push((tidy(&c), RootCond::Eq0));
            out.push(Root { value: None, conds });
        }
    }
    Some(out)
}

/// 有限の端が開いているか（無限の端は、いつも端の値が無い）
fn has_open_end(s: &Span) -> bool {
    (s.lo_open && s.lo.is_finite()) || (s.hi_open && s.hi.is_finite())
}

/// 解の条件を原子に
pub(crate) fn cond_lit(e: Expr, c: crate::solve::RootCond) -> Lit {
    use crate::solve::RootCond;
    let zero = Expr::Num(0.0);
    match c {
        RootCond::Ge0 => Lit { l: zero, op: Op::Le, r: e },
        RootCond::Gt0 => Lit { l: zero, op: Op::Lt, r: e },
        RootCond::Ne0 => Lit { l: e, op: Op::Ne, r: zero },
        RootCond::Eq0 => zero_lit(e),
    }
}

/// 「p が整数」（sin(πp) = 0）の p が大きな数のときの真偽（ほかは None）。倍精度は 2⁵³ から先がどれも整数なので、
/// 厳密な有理数で確かめる。できなければ、成り立つとは言わない
fn large_integer(l: &Lit, ps: &crate::eval::Params) -> Option<bool> {
    let p = ranges::integer_term(l)?;
    known_number(p, ps).filter(|p| p.abs() > 1e11)?;
    // 1 つの数になっているのは、代入して計算した倍精度の値かもしれない（π·(2ⁿ + 1) など）
    Some(!matches!(p, Expr::Num(_)) && crate::belongs::exact_rational(p, ps).is_some_and(|q| crate::exact::num::as_int(&q).is_some()))
}

/// 数とパラメータだけの原子の真偽（座標などを含めば None。値が無ければ偽）
fn settled(l: &Lit, ps: &crate::eval::Params) -> Option<bool> {
    let mut vars = Vec::new();
    l.l.collect_vars(&mut vars);
    l.r.collect_vars(&mut vars);
    if vars.iter().any(|v| !ps.contains_key(v)) {
        return None;
    }
    if let Some(whole) = large_integer(l, ps) {
        return Some(whole);
    }
    let (Some(a), Some(b)) = (known_number(&l.l, ps), known_number(&l.r, ps)) else { return Some(false) };
    let near = (a - b).abs() <= 1e-12 * (1.0 + a.abs().max(b.abs()));
    Some(match l.op {
        Op::Lt => a < b && !near,
        Op::Le => a < b || near,
        Op::Eq => near,
        Op::Ne => !near,
    })
}

/// 不等式 g ≤ 0（< 0）の和・差の項に、a を含む |u|・max(u, v)・min(u, v) があれば、それを片方ずつに替えた 2 つの不等式。
/// 真なら「かつ」（足している |u| = max(u, −u)・max、引いている min）、偽なら「または」。無ければ None
fn split_extreme(l: &Lit, var: &str) -> Option<(bool, [Lit; 2])> {
    use crate::functions::Func;
    use crate::parser::BinOp;
    /// `plus` は、項が足されているか。返すのは (上に大きい側か, 2 つの式)
    fn split(e: &Expr, var: &str, plus: bool) -> Option<(bool, Expr, Expr)> {
        if !e.uses_var(var) {
            return None;
        }
        let bin = |op: BinOp, a: Expr, b: Expr| Expr::Bin(op, Box::new(a), Box::new(b));
        match e {
            Expr::Neg(a) => split(a, var, !plus).map(|(m, x, y)| (m, crate::diff::neg(x), crate::diff::neg(y))),
            Expr::Bin(op @ (BinOp::Add | BinOp::Sub), a, b) => match split(a, var, plus) {
                Some((m, x, y)) => Some((m, bin(*op, x, (**b).clone()), bin(*op, y, (**b).clone()))),
                None => split(b, var, plus == (*op == BinOp::Add)).map(|(m, x, y)| (m, bin(*op, (**a).clone(), x), bin(*op, (**a).clone(), y))),
            },
            Expr::Call(Func::Abs, a) if a.len() == 1 => Some((plus, a[0].clone(), crate::diff::neg(a[0].clone()))),
            Expr::Call(f @ (Func::Max | Func::Min), a) if a.len() == 2 => Some((plus == (*f == Func::Max), a[0].clone(), a[1].clone())),
            _ => None,
        }
    }
    if !matches!(l.op, Op::Lt | Op::Le) {
        return None;
    }
    let (both, x, y) = split(&crate::diff::sub(l.l.clone(), l.r.clone()), var, true)?;
    Some((both, [x, y].map(|g| Lit { l: tidy(&g), op: l.op, r: Expr::Num(0.0) })))
}

/// 0 を足す・0 や 1 を掛けるなどを片付ける（代入で作った係数の式を、縁や点の式に使うとき）
fn tidy(e: &Expr) -> Expr {
    use crate::diff::{add, div, mul, neg, sub};
    use crate::parser::BinOp;
    match e {
        Expr::Neg(a) => neg(tidy(a)),
        Expr::Bin(op, a, b) => {
            let (a, b) = (tidy(a), tidy(b));
            match op {
                BinOp::Add => add(a, b),
                BinOp::Sub => sub(a, b),
                BinOp::Mul => mul(a, b),
                BinOp::Div => div(a, b),
                BinOp::Pow => match (&a, &b) {
                    (Expr::Num(x), Expr::Num(k)) if x.powf(*k).is_finite() => Expr::Num(x.powf(*k)),
                    _ => Expr::Bin(BinOp::Pow, Box::new(a), Box::new(b)),
                },
            }
        }
        _ => e.clone(),
    }
}

/// a の係数（a を含む項の、a を含まない因子・分母）が値を失う所の条件（a/x = y の x ≠ 0）
fn coefficient_poles(e: &Expr, var: &str, ps: &crate::eval::Params, out: &mut Vec<(Expr, crate::solve::RootCond)>) {
    use crate::parser::BinOp;
    if !e.uses_var(var) {
        return;
    }
    match e {
        Expr::Neg(a) => coefficient_poles(a, var, ps, out),
        Expr::Bin(op, a, b) => {
            if matches!(op, BinOp::Mul | BinOp::Div) {
                for k in [a, b].into_iter().filter(|k| !k.uses_var(var)) {
                    crate::solve::poles(k, ps, out);
                }
                if *op == BinOp::Div && crate::solve::coefficient(b, ps) != crate::solve::Coef::NonZero {
                    out.push(((**b).clone(), crate::solve::RootCond::Ne0));
                }
            }
            coefficient_poles(a, var, ps, out);
            coefficient_poles(b, var, ps, out);
        }
        _ => {}
    }
}

/// a について 2 次以下で、a² と a の係数が数の等式 p(a) + c = 0 の ∃a ∈ span: p の値域（取られる端は ≤、取られない端は <）に −c が入る。
/// 当てはまらなければ None
fn polynomial_image(l: &Lit, var: &str, span: &Span, ps: &crate::eval::Params) -> Option<Formula> {
    use crate::diff::{neg, sub};
    // 片側が a だけの式なら、もう片側をそのまま使う
    let (h, target) = match (l.l.uses_var(var), l.r.uses_var(var)) {
        (true, false) if only(&l.l, var, ps) => (l.l.clone(), l.r.clone()),
        (false, true) if only(&l.r, var, ps) => (l.r.clone(), l.l.clone()),
        _ => {
            let f = sub(l.l.clone(), l.r.clone());
            let rest = f.substitute(&|v: &str| (v == var).then_some(Expr::Num(0.0)));
            (f, neg(tidy(&rest)))
        }
    };
    crate::sweep::degree(&h, var)?;
    let mut names = Vec::new();
    h.collect_vars(&mut names);
    let names: Vec<&str> = names.iter().map(|s| s.as_str()).collect();
    let (_, _, c, a, b) = crate::solve::quadratic(&h, var, &names, ps)?;
    let (a, b) = (a?, b?);
    // 片側だけの式の定数の項（ほかの形では target に入れてある）
    let c = if only(&h, var, ps) { known_number(&c, ps)? } else { 0.0 };
    let value = |t: f64| {
        if t.is_infinite() {
            let lead = if a != 0.0 { a } else { b * t.signum() };
            if lead == 0.0 { c } else { lead * f64::INFINITY }
        } else {
            (a * t + b) * t + c
        }
    };
    let still = a == 0.0 && b == 0.0;
    let mut seen = vec![(value(span.lo), still || !span.lo_open), (value(span.hi), still || !span.hi_open)];
    if a != 0.0 {
        let t = -b / (2.0 * a);
        if span.lo < t && t < span.hi {
            seen.push((value(t), true));
        }
    }
    let mut out = Vec::new();
    for max in [false, true] {
        let v = seen.iter().map(|s| s.0).fold(if max { f64::NEG_INFINITY } else { f64::INFINITY }, |x, y| if max { x.max(y) } else { x.min(y) });
        if v.is_infinite() {
            continue;
        }
        let taken = seen.iter().any(|s| s.1 && (s.0 - v).abs() <= 1e-12 * (1.0 + v.abs()));
        let op = if taken { Op::Le } else { Op::Lt };
        let (x, y) = if max { (target.clone(), Expr::Num(v)) } else { (Expr::Num(v), target.clone()) };
        out.push(lit_formula(Lit { l: x, op, r: y }));
    }
    Some(if out.is_empty() { Formula::True } else { and_of(out) })
}

/// a について 2 次以下の等式 F(a) = p a² + q a + c = 0（係数は座標によってよい）の ∃a ∈ span を、根の √ と割り算を使わずに（正確）:
/// - 端で符号が変わる: F(lo) < 0 < F(hi) か、その逆（閉じた端は 0 も。中間値の定理。無限の端の符号は、いちばん高い次数の係数の符号）
/// - 谷か山の底 a* が範囲の中にあり、底の値が 0 か反対の符号で、端のどちらかが谷・山の外側の符号
/// - F が a によらず 0（どの a でもよい）
///
/// 範囲が ℝ なら、p ≠ 0 で判別式 ≥ 0・p = 0 で q ≠ 0・すべて 0。係数に値の無い所があるもの、係数が数で範囲に有限の開いた端の無いものは None
/// （今までどおり根で解く）
fn quadratic_equation(f: &Expr, var: &str, span: &Span, ps: &crate::eval::Params) -> Option<Formula> {
    use crate::diff::{div, mul, neg, sub};
    crate::sweep::degree(f, var)?;
    let everywhere = span.lo.is_infinite() && span.hi.is_infinite();
    let mut poles = Vec::new();
    coefficient_poles(f, var, ps, &mut poles);
    if !poles.is_empty() {
        return None;
    }
    let mut names = Vec::new();
    f.collect_vars(&mut names);
    let names: Vec<&str> = names.iter().map(|s| s.as_str()).collect();
    let (.., a_const, b_const) = crate::solve::quadratic(f, var, &names, ps)?;
    let snap = |k: Option<f64>| k.map(|k| if k.abs() <= 1e-12 { 0.0 } else { k });
    let (a_const, b_const) = (snap(a_const), snap(b_const));
    let at = |t: &Expr| tidy(&f.substitute(&|v: &str| (v == var).then(|| t.clone())));
    let origin = |e: &Expr| tidy(&e.substitute(&|v: &str| (v == var).then_some(Expr::Num(0.0))));
    let slope = crate::diff::diff(f, var).ok()?;
    let (a, b, c) = (tidy(&div(origin(&crate::diff::diff(&slope, var).ok()?), Expr::Num(2.0))), origin(&slope), at(&Expr::Num(0.0)));
    let zero = || Expr::Num(0.0);
    let lit = |l: Expr, op: Op, r: Expr| Lit { l, op, r };
    if !has_open_end(span) && a_const.is_some_and(|k| k != 0.0 || b_const.is_some()) {
        return None;
    }
    if everywhere {
        let disc = lit(zero(), Op::Le, tidy(&sub(mul(b.clone(), b.clone()), mul(mul(Expr::Num(4.0), a.clone()), c.clone()))));
        let with = |e: &Expr, more: Lit| nonzero(e).into_iter().map(move |mut v| { v.push(more.clone()); v });
        let mut alts: Vec<Vec<Lit>> = Vec::new();
        if a_const.is_none() {
            alts.extend(with(&a, disc));
        }
        alts.extend(with(&b, zero_lit(a.clone())));
        alts.push(vec![zero_lit(a), zero_lit(b), zero_lit(c)]);
        return Some(alternatives(alts, ps));
    }
    // 端の値の符号の条件（「または」の並び。原子の「かつ」）
    let sign = |t: f64, open: bool, positive: bool| -> Vec<Vec<Lit>> {
        let of = |e: Expr, op: Op, positive: bool| if positive { lit(zero(), op, e) } else { lit(e, op, zero()) };
        if t.is_infinite() {
            // p ≠ 0 なら p の符号、p = 0 なら q の符号（−∞ では逆）
            let slope = vec![zero_lit(a.clone()), of(b.clone(), Op::Lt, positive == (t > 0.0))];
            return vec![vec![of(a.clone(), Op::Lt, positive)], slope];
        }
        vec![vec![of(at(&Expr::Num(t)), if open { Op::Lt } else { Op::Le }, positive)]]
    };
    let (lo, hi) = (|p| sign(span.lo, span.lo_open, p), |p| sign(span.hi, span.hi_open, p));
    let mut alts: Vec<Vec<Lit>> = Vec::new();
    for up in [true, false] {
        for l in lo(!up) {
            alts.extend(hi(up).into_iter().map(|h| l.iter().cloned().chain(h).collect()));
        }
    }
    // 谷（a > 0）と山（a < 0）
    for valley in [true, false] {
        let size = match a_const {
            Some(k) if (k > 0.0) != valley || k == 0.0 => continue,
            Some(_) => None,
            None => Some(if valley { a.clone() } else { tidy(&neg(a.clone())) }),
        };
        let mut inside = Vec::new();
        match &size {
            // 底 a* = −b / 2a（a は数）
            None => {
                let t = tidy(&div(neg(b.clone()), mul(Expr::Num(2.0), a.clone())));
                if span.lo.is_finite() {
                    inside.push(lit(Expr::Num(span.lo), Op::Lt, t.clone()));
                }
                if span.hi.is_finite() {
                    inside.push(lit(t.clone(), Op::Lt, Expr::Num(span.hi)));
                }
                let bottom = at(&t);
                inside.push(if valley { lit(bottom, Op::Le, zero()) } else { lit(zero(), Op::Le, bottom) });
            }
            // a が座標による: |2a| を掛ける。底の値の符号は判別式 b² − 4ac ≥ 0
            Some(size) => {
                let twice = tidy(&mul(Expr::Num(2.0), size.clone()));
                let top = if valley { tidy(&neg(b.clone())) } else { b.clone() };
                inside.push(lit(zero(), Op::Lt, size.clone()));
                if span.lo.is_finite() {
                    inside.push(lit(mul(Expr::Num(span.lo), twice.clone()), Op::Lt, top.clone()));
                }
                if span.hi.is_finite() {
                    inside.push(lit(top, Op::Lt, mul(Expr::Num(span.hi), twice)));
                }
                inside.push(lit(zero(), Op::Le, sub(mul(b.clone(), b.clone()), mul(mul(Expr::Num(4.0), a.clone()), c.clone()))));
            }
        }
        for end in lo(valley).into_iter().chain(hi(valley)) {
            alts.push(inside.iter().cloned().chain(end).collect());
        }
    }
    // a によらず 0
    if a_const.is_none_or(|k| k == 0.0) && b_const.is_none_or(|k| k == 0.0) {
        let mut flat = Vec::new();
        if a_const.is_none() {
            flat.push(zero_lit(a));
        }
        if b_const.is_none() {
            flat.push(zero_lit(b));
        }
        flat.push(zero_lit(c));
        alts.push(flat);
    }
    Some(alternatives(alts, ps))
}

/// 枝（原子の「かつ」）を片付ける: 割る式が 0 の条件 |e| ≤ 0 を座標について解いてほかの原子に入れ（x = 0 ∧ y = x² は x = 0 ∧ y = 0。
/// 同じ点を 3 本の等式で書くと、連立方程式として描けない）、いつも成り立つ原子を省く。成り立たない原子があれば None
fn tidy_branch(mut lits: Vec<Lit>, ps: &crate::eval::Params) -> Option<Vec<Lit>> {
    use crate::diff::{div, neg};
    let mut used: Vec<String> = Vec::new();
    for i in 0..lits.len() {
        let (Expr::Call(crate::functions::Func::Abs, a), Op::Le, Expr::Num(z)) = (&lits[i].l, lits[i].op, &lits[i].r) else { continue };
        let [e] = a.as_slice() else { continue };
        if *z != 0.0 {
            continue;
        }
        let mut vars = Vec::new();
        e.collect_vars(&mut vars);
        let found = vars.into_iter().filter(|v| !ps.contains_key(v) && !used.contains(v)).find_map(|v| {
            if crate::sweep::degree(e, &v)? != 1 {
                return None;
            }
            let k = tidy(&crate::diff::diff(e, &v).ok()?);
            let value = known_number(&k, ps).filter(|k| *k != 0.0)?;
            let rest = tidy(&e.substitute(&|n: &str| (n == v).then_some(Expr::Num(0.0))));
            Some((v, tidy(&div(neg(rest), Expr::Num(value)))))
        });
        let Some((v, value)) = found else { continue };
        let put = |e: &Expr| tidy(&e.substitute(&|n: &str| (n == v).then(|| value.clone())));
        for (j, l) in lits.iter_mut().enumerate() {
            if j != i && lit_uses(l, &v) {
                *l = Lit { l: put(&l.l), op: l.op, r: put(&l.r) };
            }
        }
        used.push(v);
    }
    let mut out: Vec<Lit> = Vec::new();
    for l in lits {
        match decided(&l, ps) {
            Some(true) => {}
            Some(false) => return None,
            None if out.contains(&l) => {}
            None => out.push(l),
        }
    }
    Some(out)
}

/// いつも同じ真偽の原子か: 数だけの原子（[`settled`]）と、差が座標によらない多項式（x < x・x ≤ x + 1）
fn decided(l: &Lit, ps: &crate::eval::Params) -> Option<bool> {
    if let Some(t) = settled(l, ps) {
        return Some(t);
    }
    let g = crate::diff::sub(l.l.clone(), l.r.clone());
    let mut vars = Vec::new();
    g.collect_vars(&mut vars);
    vars.retain(|v| !ps.contains_key(v));
    if !vars.iter().all(|v| crate::sweep::degree(&g, v).is_some()) {
        return None;
    }
    settled(&Lit { l: Expr::Num(constant_value(&g, ps)?), op: l.op, r: Expr::Num(0.0) }, ps)
}

/// 原子の「かつ」の並びの「または」。いつも同じ真偽の原子は片付ける
fn alternatives(alts: Vec<Vec<Lit>>, ps: &crate::eval::Params) -> Formula {
    let mut out: Vec<Formula> = Vec::new();
    for lits in alts {
        let Some(lits) = tidy_branch(lits, ps) else { continue };
        let left: Vec<Formula> = lits.into_iter().map(lit_formula).collect();
        if left.is_empty() {
            return Formula::True;
        }
        let f = and_of(left);
        if !out.contains(&f) {
            out.push(f);
        }
    }
    or_of(out)
}

/// 式の変数が、var とパラメータだけか
fn only(e: &Expr, var: &str, ps: &crate::eval::Params) -> bool {
    let mut vars = Vec::new();
    e.collect_vars(&mut vars);
    vars.iter().all(|v| v == var || ps.contains_key(v))
}

/// g(a) ≤ 0（g は a について 2 次以下。係数は座標によってよい）の ∃a ∈ span。端のどちらかが開いているときに使う（正確）:
/// g(lo) < 0 ∨ g(hi) < 0（閉じた端は ≤）と、谷の底が範囲の中にある lo < a* < hi ∧ g(a*) ≤ 0、g が a によらず 0 の所。
/// 無限の端は、そこで g → −∞ になる条件。当てはまらなければ None
fn quadratic_exists(l: &Lit, var: &str, span: &Span, ps: &crate::eval::Params) -> Option<Formula> {
    use crate::diff::{div, mul, neg, sub};
    let g = sub(l.l.clone(), l.r.clone());
    crate::sweep::degree(&g, var)?;
    let mut names = Vec::new();
    g.collect_vars(&mut names);
    let names: Vec<&str> = names.iter().map(|s| s.as_str()).collect();
    let (.., a_const, b_const) = crate::solve::quadratic(&g, var, &names, ps)?;
    let slope = crate::diff::diff(&g, var).ok()?;
    let origin = |e: &Expr| tidy(&e.substitute(&|v: &str| (v == var).then_some(Expr::Num(0.0))));
    let (a, b, c) = (tidy(&div(origin(&crate::diff::diff(&slope, var).ok()?), Expr::Num(2.0))), origin(&slope), origin(&g));
    let snap = |k: Option<f64>| k.map(|k| if k.abs() <= 1e-12 { 0.0 } else { k });
    let (a_const, b_const) = (snap(a_const), snap(b_const));
    let lit = |l: Expr, op: Op, r: Expr| lit_formula(Lit { l, op, r });
    let zero = || Expr::Num(0.0);
    let at = |t: &Expr| tidy(&g.substitute(&|v: &str| (v == var).then(|| t.clone())));
    let end = |t: f64, open: bool| lit(at(&Expr::Num(t)), if open { Op::Lt } else { Op::Le }, zero());
    let mut alts: Vec<Formula> = Vec::new();
    // 底 a* が数なら、最小の場所は 1 つに決まる
    let bottom = match (a_const, b_const) {
        (Some(k), Some(m)) if k > 0.0 => Some(-m / (2.0 * k)),
        (Some(k), Some(m)) if k == 0.0 && m > 0.0 => Some(f64::NEG_INFINITY),
        (Some(k), Some(m)) if k == 0.0 && m < 0.0 => Some(f64::INFINITY),
        (Some(k), Some(_)) if k == 0.0 => return Some(lit(c, Op::Le, zero())),
        _ => None,
    };
    if let Some(t) = bottom {
        let (t, open) = if t <= span.lo { (span.lo, span.lo_open) } else if t >= span.hi { (span.hi, span.hi_open) } else { (t, false) };
        return Some(if t.is_infinite() { Formula::True } else { end(t, open) });
    }
    for (t, open, down) in [(span.lo, span.lo_open, false), (span.hi, span.hi_open, true)] {
        if t.is_finite() {
            alts.push(end(t, open));
            continue;
        }
        // 無限の端: a² の係数が負、または 0 で、a の係数が端に向かって下がる向き
        let slope = if down { lit(b.clone(), Op::Lt, zero()) } else { lit(zero(), Op::Lt, b.clone()) };
        match a_const {
            Some(k) if k < 0.0 => return Some(Formula::True),
            Some(k) if k > 0.0 => {}
            Some(_) => alts.push(slope),
            None => {
                alts.push(lit(a.clone(), Op::Lt, zero()));
                alts.push(Formula::And(vec![lit_formula(zero_lit(a.clone())), slope]));
            }
        }
    }
    // 谷の底 a* = −b / 2a
    if !a_const.is_some_and(|k| k <= 0.0) {
        let mut inside = Vec::new();
        if a_const.is_none() {
            inside.push(lit(zero(), Op::Lt, a.clone()));
        }
        let t = tidy(&div(neg(b.clone()), mul(Expr::Num(2.0), a.clone())));
        if span.lo.is_finite() {
            inside.push(lit(Expr::Num(span.lo), Op::Lt, t.clone()));
        }
        if span.hi.is_finite() {
            inside.push(lit(t.clone(), Op::Lt, Expr::Num(span.hi)));
        }
        inside.push(lit(at(&t), Op::Le, zero()));
        alts.push(and_of(inside));
    }
    // g が a によらず 0（閉じた端があれば、その端の条件に入っている）
    let closed = (span.lo.is_finite() && !span.lo_open) || (span.hi.is_finite() && !span.hi_open);
    if !closed && b_const.is_none_or(|k| k == 0.0) && a_const.is_none_or(|k| k == 0.0) {
        let mut flat = vec![zero_lit(c)];
        if b_const.is_none() {
            flat.insert(0, zero_lit(b));
        }
        if a_const.is_none() {
            flat.insert(0, zero_lit(a));
        }
        if let Some(flat) = tidy_branch(flat, ps) {
            alts.push(and_of(flat.into_iter().map(lit_formula).collect()));
        }
    }
    Some(or_of(alts))
}

/// 連続な h の [lo, hi] での最小（`max` なら最大）`value` が、開いた端のほか（範囲の内側・閉じた端）でも取られるか。
/// 開いた端で取るときは、その端の近くで h が単調なこと（微分の区間演算）を確かめ、残りの範囲の最小と比べる。確かめられなければ None
fn taken_inside(h: &crate::eval::Program, slope: Option<&crate::eval::Program>, span: &Span, value: f64, n: usize, max: bool) -> Option<bool> {
    use crate::interval::{Interval, Range};
    let tol = 1e-9 * (1.0 + value.abs());
    let at = |x: f64| {
        let mut out = [0.0];
        h.eval_batch_real(&[&[x]], &mut out);
        out[0]
    };
    let (mut lo, mut hi) = (span.lo, span.hi);
    let width = hi - lo;
    for lower in [true, false] {
        let (end, open) = if lower { (span.lo, span.lo_open) } else { (span.hi, span.hi_open) };
        if !open || (at(end) - value).abs() > tol {
            continue;
        }
        // 端から離れると値が悪くなる向き（下の端の最小なら増える向き）だけの幅
        let rising = lower != max;
        let mut d = width / 4.0;
        loop {
            let near = if lower { Interval::new(end, end + d) } else { Interval::new(end - d, end) };
            if let Range::Known(i) = slope?.eval_interval(&[near]) {
                let slack = 1e-12 * (1.0 + i.lo.abs().max(i.hi.abs()));
                if (rising && i.lo >= -slack) || (!rising && i.hi <= slack) {
                    break;
                }
            }
            d /= 2.0;
            if d < width * 1e-6 {
                return None;
            }
        }
        if lower { lo += d } else { hi -= d }
    }
    let (best, _) = enclose_extreme(h, (lo, hi), n, max)?;
    Some((best - value).abs() <= tol)
}
