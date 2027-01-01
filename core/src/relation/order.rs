//! 順序: 上界と上限・極大元と最大元（`docs/plan-relations.md` の PO0。文書 13）。
//!
//! - 順序は、書いた関係（`@ub(S, ≼)`）か、定義した ≼（≽ だけなら左右を入れ替える）。どちらも無ければ実数は ≤、平面は成分ごとの ≤（D13）
//! - 有限集合 S（[`super::enumerate`] で並べられるもの）は全部の組を調べる（厳密。関係の所属は [`super::finite::classify`]）
//! - 実数・平面の集合は、実数の ≤・成分ごとの ≤ だけ。座標の最大は、列（行）ごとのファイバー（[`super::judge::fibre`]。等式の点・不等式の区間の端を
//!   二分法で詰めたもの）の上の端の最大を、となりの列の間で黄金分割の探索で詰める。上限が S に入るか（max S があるか）は 3 値の所属
//!   （境目なら「判定できません」）。極大元（パレート前線）は、右の列から左へ「それより右の列の上の端の最大」を持って、それを超える列の上の端
//! - 上界の集合 ub(S) の所属: 有限集合なら「かつ」で全部、成分ごとの順序なら sup S の成分（`@supof(S)` の節。展開の段で数にする）の上の集合
//! - 行の説明（情報の行）: 「sup S = (1, 1) · max S は無い · 極大元は曲線（無限個）· 最大元は無い」

use std::cell::{Cell, RefCell};

/// 凸性（弦の判定。文書 13 の PO1）
pub mod convex;

use super::judge::{self, Indicator, Tri};
use super::{Declared, Relation, Side};
use crate::eval::Params;
use crate::logic::{ClassRel, SetLookup};
use crate::parser::{Chain, Expr, Formula, OrderOp, Rel, SetE};
use crate::views::setmath::Num;

/// 列（行）の数（極大元の線・座標の最大の粗い探索）
pub const COLUMNS: usize = 512;
/// 黄金分割の探索の回数
const GOLDEN_STEPS: usize = 64;
/// 文に並べる要素の数の上限
const LISTED: usize = 12;
/// 有限集合の順序で、全体（台）と S の組の数の上限（超えたら台を S にする）
const MAX_PAIRS: usize = 1 << 20;

/// 順序
#[derive(Debug, Clone, PartialEq)]
pub enum Order {
    /// 実数の ≤（平面は成分ごとの ≤）。`flip` なら ≥
    Natural { flip: bool },
    /// 定義した関係（`swap` なら左右を入れ替えて読む）
    Named { name: String, swap: bool },
}

impl Order {
    /// 文に出す名前
    fn text(&self, dim: usize) -> String {
        match self {
            Order::Natural { .. } if dim == 1 => "実数の ≤".into(),
            Order::Natural { .. } => "成分ごとの順序".into(),
            Order::Named { name, swap: false } => format!("{name} の順序"),
            Order::Named { name, swap: true } => format!("{} の順序", flipped(name).unwrap_or(name)),
        }
    }
}

/// ≼ ↔ ≽、≺ ↔ ≻
fn flipped(c: &str) -> Option<&'static str> {
    Some(match c {
        "≼" => "≽",
        "≽" => "≼",
        "≺" => "≻",
        "≻" => "≺",
        _ => return None,
    })
}

/// 順序の関係を決める（`rel` は書いた関係。無ければ定義した ≼・≽、それも無ければ実数の ≤・成分ごとの ≤）
pub fn order_of(rel: Option<&str>, sets: SetLookup) -> Result<Order, String> {
    let defined = |n: &str| sets(n).is_some();
    let Some(r) = rel else {
        if defined("≼") {
            return Ok(Order::Named { name: "≼".into(), swap: false });
        }
        if defined("≽") {
            return Ok(Order::Named { name: "≽".into(), swap: true });
        }
        return Ok(Order::Natural { flip: false });
    };
    match r {
        "≤" => return Ok(Order::Natural { flip: false }),
        "≥" => return Ok(Order::Natural { flip: true }),
        "<" | ">" | "=" => return Err(format!("順序には ≤・≥ か、定義した関係（≼ など）を書いてください（{r} は使えません）")),
        // 定義していない ≼ ≽ は既定の順序（D13）
        "≼" | "≽" if !defined("≼") && !defined("≽") => return Ok(Order::Natural { flip: r == "≽" }),
        _ => {}
    }
    match crate::logic::class_relation(r, sets) {
        Ok(ClassRel::Named(n, swap)) => Ok(Order::Named { name: n, swap }),
        Ok(ClassRel::Compare(_)) => Ok(Order::Natural { flip: false }),
        Err(_) => Err(format!("順序の {r} は、定義した関係の名前にしてください（x {r} y ⇔ … の行か、{r} = {{(x, y) | …}} の行）")),
    }
}

/// 順序の関係の形（左右を入れ替えた読み方も）
fn relation(order: &Order) -> Result<Relation, String> {
    let Order::Named { name, swap } = order else { return Err("既定の順序には関係の形がありません".into()) };
    let r = super::of(name).ok_or_else(|| format!("{name} は関係として読めません（2 つ組か 4 つ組の集合で定義してください）"))?;
    Ok(if *swap { Relation { left: r.right, right: r.left, ..r } } else { r })
}

/// 点の成分（名前の点・入れ子の組は開く）
pub fn flat_points(e: &Expr) -> Vec<Expr> {
    match e {
        Expr::Tuple(items) => items.iter().flat_map(flat_points).collect(),
        Expr::Var(n) => match crate::expand::defined_point(n) {
            Some(Expr::Tuple(items)) => items,
            _ => vec![e.clone()],
        },
        // 値が点の関数の呼び出し M(p, q) と、点の和・倍（文書 34 の NS6）
        Expr::Apply { .. } | Expr::Bin(..) | Expr::Neg(_) => match crate::expand::expand(e, &crate::eval::Params::default()) {
            Ok(Expr::Tuple(items)) => items,
            _ => vec![e.clone()],
        },
        e => vec![e.clone()],
    }
}

fn chain(a: Expr, rel: Rel, b: Expr) -> Formula {
    Formula::Chain(Chain { exprs: vec![a, b], rels: vec![rel], pos: vec![0, 0] })
}

fn and(mut v: Vec<Formula>) -> Formula {
    if v.len() == 1 { v.remove(0) } else { Formula::And(v) }
}

fn tuple(mut v: Vec<Expr>) -> Expr {
    if v.len() == 1 { v.remove(0) } else { Expr::Tuple(v) }
}

/// 既定の順序（定義していない ≼ ≺ ≽ ≻。D13）の所属: 点の成分を半分ずつ左右に分け、実数の ≤・成分ごとの ≤（≺ は ≤ で、どれかの成分が <）
pub fn default_order(p: &Expr, sym: &str) -> Result<Formula, String> {
    let ps = flat_points(p);
    if ps.is_empty() || ps.len() % 2 != 0 {
        return Err(format!("{sym} の両側の点の成分の数をそろえてください（関係 {sym} を定義していないので、実数の ≤・平面の成分ごとの ≤ で読みます）"));
    }
    let k = ps.len() / 2;
    let (mut l, mut r) = (ps[..k].to_vec(), ps[k..].to_vec());
    if matches!(sym, "≽" | "≻") {
        std::mem::swap(&mut l, &mut r);
    }
    let le = and(l.iter().zip(&r).map(|(a, b)| chain(a.clone(), Rel::Le, b.clone())).collect());
    if matches!(sym, "≼" | "≽") {
        return Ok(le);
    }
    if k == 1 {
        return Ok(chain(l[0].clone(), Rel::Lt, r[0].clone()));
    }
    let lt: Vec<Formula> = l.iter().zip(&r).map(|(a, b)| chain(a.clone(), Rel::Lt, b.clone())).collect();
    Ok(Formula::And(vec![le, Formula::Or(lt)]))
}

/// 要素を式のまま並べられる有限集合（波括弧の並び・その名前・直積・和）なら、要素の式（組は成分の並び）
fn finite_items(s: &SetE, sets: SetLookup, depth: usize) -> Option<Vec<Vec<Expr>>> {
    if depth > 8 {
        return None;
    }
    match s {
        // 名前の点（`⦃P, Q⦄` の P = (1, 2)）・入れ子の組は成分に開く
        SetE::Finite(items) => Some(items.iter().map(flat_points).collect()),
        SetE::Named(n) => finite_items(&sets(n)?, sets, depth + 1),
        SetE::Product(parts) => {
            let mut acc: Vec<Vec<Expr>> = vec![Vec::new()];
            for p in parts {
                let e = finite_items(p, sets, depth + 1)?;
                if acc.len().saturating_mul(e.len()) > super::finite::MAX_ELEMENTS {
                    return None;
                }
                acc = acc.iter().flat_map(|a| e.iter().map(move |b| a.iter().chain(b).cloned().collect())).collect();
            }
            Some(acc)
        }
        SetE::Union(a, b) => {
            let mut x = finite_items(a, sets, depth + 1)?;
            x.extend(finite_items(b, sets, depth + 1)?);
            Some(x)
        }
        _ => None,
    }
}

/// 点 p が順序の集合（上界の集合・下界の集合・極大元・極小元）に入る条件（[`crate::logic::member`] から）
pub fn member(p: &Expr, op: OrderOp, s: &SetE, rel: Option<&str>, sets: SetLookup) -> Result<Formula, String> {
    let order = order_of(rel, sets)?;
    let ps = flat_points(p);
    let name = set_name(s);
    match op {
        OrderOp::Maximal | OrderOp::Minimal => {
            // 有限集合（数で書いたもの）なら、極大元・極小元を並べた集合の所属
            let Ok(info) = analyze(s, &order, &Params::new(), op.upward(), None) else {
                return Err(format!("{}({name}) は、1 行にそれだけを書いてください（{name} の{}を描きます）", op.name(), if op.upward() { "極大元" } else { "極小元" }));
            };
            match &info.extremal {
                Extremal::Points(pts) if info.finite => {
                    let ors: Vec<Formula> = pts
                        .iter()
                        .filter(|q| q.len() == ps.len())
                        .map(|q| and(ps.iter().zip(q.iter()).map(|(a, b)| chain(a.clone(), Rel::Eq, Expr::Num(*b))).collect()))
                        .collect();
                    Ok(if ors.is_empty() { Formula::False } else { Formula::Or(ors) })
                }
                _ => Err(format!("{}({name}) は、1 行にそれだけを書いてください（{name} の{}を描きます）", op.name(), if op.upward() { "極大元" } else { "極小元" })),
            }
        }
        OrderOp::Ub | OrderOp::Lb => {
            let up = op.upward();
            // 有限集合で関係の順序: 台の中の上界を並べた集合（全部の組を調べた。パラメータは今の値でなく 0。台が無ければ S の中）
            if matches!(order, Order::Named { .. }) && finite_items(s, sets, 0).is_some() {
                if let Ok(info) = analyze(s, &order, &Params::new(), up, None) {
                    if info.finite && info.no_bound.as_deref() != Some("判定できません") {
                        let ors: Vec<Formula> = info
                            .upper
                            .iter()
                            .filter(|q| q.len() == ps.len())
                            .map(|q| and(ps.iter().zip(q.iter()).map(|(a, b)| chain(a.clone(), Rel::Eq, Expr::Num(*b))).collect()))
                            .collect();
                        return Ok(if ors.is_empty() { Formula::False } else { Formula::Or(ors) });
                    }
                }
            }
            // 有限集合は「かつ」で全部（厳密）
            if let Some(items) = finite_items(s, sets, 0) {
                let mut parts = Vec::new();
                for it in &items {
                    if it.len() != ps.len() {
                        return Err(format!("点の成分の数（{}）が、{name} の要素の成分の数（{}）と違います", ps.len(), it.len()));
                    }
                    parts.push(le_formula(&order, if up { it } else { &ps }, if up { &ps } else { it }, sets)?);
                }
                return Ok(if parts.is_empty() { Formula::True } else { and(parts) });
            }
            match order {
                Order::Natural { flip } => {
                    let dim = crate::logic::arity(s, sets)?;
                    if dim != ps.len() {
                        return Err(format!("点の成分の数（{}）が、{name} の点の成分の数（{dim}）と違います", ps.len()));
                    }
                    // 成分ごとの順序: sup S の成分の上（inf S の成分の下）。≥ の順序なら逆
                    let above = up != flip;
                    let op = if above { "supof" } else { "infof" };
                    Ok(and(ps
                        .iter()
                        .enumerate()
                        .map(|(i, q)| {
                            let b = Expr::Op { op: op.into(), args: vec![Expr::Cond(Box::new(Formula::Set(s.clone()))), Expr::Num(i as f64)] };
                            if above { chain(b, Rel::Le, q.clone()) } else { chain(q.clone(), Rel::Le, b) }
                        })
                        .collect()))
                }
                Order::Named { .. } => Err(format!(
                    "{}_R({name}) は、{name} が有限集合のときか、順序が実数の ≤・平面の成分ごとの ≤ のときに使えます（ほかの順序の平面の集合は、まだ調べられません）",
                    if up { "ub" } else { "lb" }
                )),
            }
        }
    }
}

/// a ≼ b の条件（a・b は成分の並び）
fn le_formula(order: &Order, a: &[Expr], b: &[Expr], sets: SetLookup) -> Result<Formula, String> {
    match order {
        Order::Natural { flip } => {
            let (a, b) = if *flip { (b, a) } else { (a, b) };
            Ok(and(a.iter().zip(b).map(|(x, y)| chain(x.clone(), Rel::Le, y.clone())).collect()))
        }
        Order::Named { name, swap } => {
            let (a, b) = if *swap { (b, a) } else { (a, b) };
            let items: Vec<Expr> = a.iter().chain(b).cloned().collect();
            crate::logic::member(&Expr::Tuple(items), &SetE::Named(name.clone()), sets)
        }
    }
}

/// 文に出す集合の名前（名前の集合ならその名前、ほかは S）
pub fn set_name(s: &SetE) -> String {
    match s {
        SetE::Named(n) => n.clone(),
        _ => "S".into(),
    }
}

/// 極大元（極小元）
#[derive(Debug, Clone, PartialEq)]
pub enum Extremal {
    /// 無い
    None,
    /// 点（有限集合の極大元、最大元があるときはそれ 1 つ）
    Points(Vec<Vec<f64>>),
    /// 線（平面の成分ごとの順序のパレート前線。線分の並びの組）
    Curves(Vec<Vec<[f64; 2]>>),
    /// 判定できない
    Unknown,
}

/// 上の側（上限・最大・極大元）か下の側を調べた結果
#[derive(Debug, Clone, PartialEq)]
pub struct Extent {
    /// 点の成分の数
    pub dim: usize,
    /// 上の側か
    pub up: bool,
    /// 有限集合を全部調べたか
    pub finite: bool,
    /// 順序の名前（文に出す）
    pub order: String,
    /// 上限（下限）。成分が範囲の端まで続けば ±∞。点が無ければ空
    pub bound: Vec<f64>,
    /// 上限が無い理由（有限集合の順序で、上界が無い・上界に最小のものが無い）
    pub no_bound: Option<String>,
    /// 上限が S に入るか（入れば最大がある）
    pub attained: Tri,
    /// 極大元（極小元）
    pub extremal: Extremal,
    /// 探した範囲（実数・平面の集合）
    pub range: Option<[f64; 4]>,
    /// 有限集合で、関係の順序のとき: 上界（下界）の集合（台の要素のうち）
    pub upper: Vec<Vec<f64>>,
    /// 調べた範囲の端まで続き、その先が分からない（±∞ と言い切れない）
    pub unsure: bool,
    /// 探し方の注（向きを分けて探した値など）
    pub note: Option<String>,
}

impl Extent {
    /// 最大（最小）
    pub fn greatest(&self) -> Option<&[f64]> {
        (self.attained == Tri::In && !self.unsure && self.no_bound.is_none() && !self.bound.is_empty() && self.bound.iter().all(|v| v.is_finite())).then_some(&self.bound)
    }

    /// 上限（下限）が数で決まったか
    pub fn bounded(&self) -> bool {
        !self.unsure && self.no_bound.is_none() && !self.bound.is_empty() && self.bound.iter().all(|v| v.is_finite())
    }
}

thread_local! {
    /// 調べた結果の覚え（[`crate::expand::install`] で空にする）。鍵: 集合・順序・向き・範囲・パラメータの値
    static MEMO: RefCell<Vec<(String, Extent)>> = const { RefCell::new(Vec::new()) };
}

/// 覚えの数の上限
const MAX_MEMO: usize = 16;

/// 覚えを空にする（定義を入れ直したとき）
pub fn clear() {
    MEMO.with(|m| m.borrow_mut().clear());
}

/// S の上の側（`up`）か下の側を調べる。`range` は実数・平面の集合を探す範囲 [x0, x1, y0, y1]（None なら表示の箱）
pub fn analyze(s: &SetE, order: &Order, params: &Params, up: bool, range: Option<[f64; 4]>) -> Result<Extent, String> {
    let range = range.unwrap_or_else(|| {
        let b = crate::expand::view_box();
        [b[0], b[1], b[2], b[3]]
    });
    let key = format!("{s:?}|{order:?}|{up}|{range:?}|{params:?}");
    LATE.set(false);
    SEEN.with(|v| v.borrow_mut().clear());
    REACHED.with(|v| *v.borrow_mut() = None);
    if let Some(hit) = MEMO.with(|m| m.borrow().iter().find(|(k, _)| *k == key).map(|(_, e)| e.clone())) {
        return Ok(hit);
    }
    // 余りの条件の整数の集合は、周期で残らず調べた端の元（見えている範囲の外にあっても。検算 qa6）
    if let Order::Natural { flip } = order {
        match crate::judge::residues::end_point(s, up != *flip, params) {
            Some(Ok(pts)) => return finite_extent(&pts, order, params, up),
            Some(Err(())) => {
                let bound = vec![if up != *flip { f64::INFINITY } else { f64::NEG_INFINITY }];
                return Ok(Extent { dim: 1, up, finite: false, order: order.text(1), bound, no_bound: None, attained: Tri::Out, extremal: Extremal::None, range: None, upper: Vec::new(), unsure: false, note: None });
            }
            None => {}
        }
        // ∃ と素数の条件の自然数の集合の最小は、1 から順に調べて（検算 qa9）
        if up == *flip {
            if let Some(v) = crate::judge::whole_points::least(s, params) {
                return finite_extent(&[vec![v]], order, params, up);
            }
        }
    }
    // 条件で絞った有限集合 {z ∈ D ∣ …} も、要素を並べて全部調べる（文書 32 の BA1。前は端の探索が要素を見落とした）
    let listed = super::enumerate(&open_points(s, 0), params).or_else(|| crate::value_logic::finite::listed(s, params));
    // 番号の式 {a_k ∣ k∈ℤ∩[1,3]} は、番号を 1 つずつ入れた値。値にできない番号があれば、その誤りを覚えておく
    let (listed, stuck) = match listed {
        Some(pts) => (Some(pts), None),
        None => match numbered(s, order, params, up) {
            Some(Ok(pts)) => (Some(pts), None),
            Some(Err(why)) if LATE.get() => return Err(why),
            Some(Err(why)) => (None, Some(why)),
            None => (None, None),
        },
    };
    let e = match listed {
        Some(pts) => finite_extent(&pts, order, params, up)?,
        None => {
            // ベクトルを動かすものは、文字を数と読む道に渡さない
            let vectors = over_condition(s, order, params, up, true);
            let on = shadow(s, params, 0);
            let found = settled(&on, order, up, range, || match vectors {
                Some(e) => e,
                None => searched(&on, order, params, up, range),
            });
            // 決まらなければ、動く点の向きを分けて探す（平面・空間のベクトルなど。文書 33 の TI4）。
            // 判定が「有界でない」「空集合」と決めた答えは、探した値で置き換えない
            let sure = matches!(&found, Ok(e) if !e.unsure && matches!(e.attained, Tri::In | Tri::Out) && (!e.bound.is_empty() || e.no_bound.is_some()));
            // 決まらなかったわけ: 値にできない番号・時間切れ。別の道で起きた誤りは、わけではない
            let reason = |why: String| match &stuck {
                Some(e) => e.clone(),
                None if LATE.get() => {
                    reached(s, order, params, up);
                    format!("{} の{}は、時間の中で決められませんでした{}", set_name(s), if up { "上の端" } else { "下の端" }, at_least("少なくとも "))
                }
                None if why.contains("′'") => format!("{} の上の端・下の端は決められません（{}）", set_name(s), "範囲の文字の値ごとに、数が決まりません"),
                None => why,
            };
            if let Some(e) = found.as_ref().ok().filter(|_| sure && !LATE.get()).and_then(|e| outdone(e, s, order, params, up)) {
                return Ok(e);
            }
            match if sure { None } else { over_condition(s, order, params, up, false) } {
                // 時間が切れた後に点を探した値は、判定の見当と同じときだけ。違えば、どちらも答えにしない
                Some(Ok(e)) if LATE.get() => {
                    SEEN.with(|v| v.borrow_mut().push(e.bound.clone()));
                    let near = |f: &Extent| f.bound.len() == e.bound.len() && !e.bound.is_empty() && f.bound.iter().zip(&e.bound).all(|(a, b)| (a - b).abs() <= 1e-6 * a.abs().max(1.0));
                    match found {
                        Ok(f) if near(&f) => e,
                        Ok(f) => Extent { unsure: true, attained: Tri::Edge, extremal: Extremal::Unknown, ..f },
                        Err(why) => return Err(reason(why)),
                    }
                }
                Some(Ok(e)) => e,
                Some(Err(why)) => found.map_err(|_| reason(why))?,
                None => found.map_err(reason)?,
            }
        }
    };
    // 時間切れの答えは覚えない（次に調べるときは、最後まで行けるかもしれない）
    if LATE.get() {
        if e.unsure {
            reached(s, order, params, up);
        }
        return Ok(e);
    }
    if crate::effort::over() {
        return Ok(e);
    }
    MEMO.with(|m| {
        let mut m = m.borrow_mut();
        if m.len() >= MAX_MEMO {
            m.remove(0);
        }
        m.push((key, e.clone()));
    });
    Ok(e)
}

/// 時間が切れたとき、見つけた点（[`SEEN`]）のうち、集合の点だと所属の判定で確かめられたものの、いちばん上（下）の値を [`REACHED`] に。
/// 探した値は端を少し越えることがあるので、内側へ少しずつ寄せて確かめる。確かめられなければ、何も言わない
fn reached(s: &SetE, order: &Order, params: &Params, up: bool) {
    /// 確かめるのに使う時間（ミリ秒）と、成分ごとに確かめる点の数
    const TIME: f64 = 200.0;
    const TRIED: usize = 3;
    const INWARD: [f64; 5] = [0.0, 1e-9, 1e-6, 1e-4, 1e-2];
    let Order::Natural { flip } = order else { return };
    let upward = up != *flip;
    let sign = if upward { 1.0 } else { -1.0 };
    let mut seen = SEEN.with(|v| std::mem::take(&mut *v.borrow_mut()));
    seen.retain(|p| !p.is_empty() && p.iter().all(|v| v.is_finite()));
    let Some(dim) = seen.first().map(Vec::len) else { return };
    seen.retain(|p| p.len() == dim);
    let mean: Vec<f64> = (0..dim).map(|k| seen.iter().map(|p| p[k]).sum::<f64>() / seen.len() as f64).collect();
    let until = crate::timing::now_ms() + TIME;
    let mut best = Vec::with_capacity(dim);
    for k in 0..dim {
        seen.sort_by(|a, b| (sign * b[k]).total_cmp(&(sign * a[k])));
        let tried = seen.iter().take(TRIED).flat_map(|p| INWARD.iter().map(move |d| (p, *d)));
        let mut found = None;
        for (n, (p, d)) in tried.enumerate() {
            if n >= INWARD.len() && !crate::mesh::fixed_timing() && crate::timing::now_ms() > until {
                break;
            }
            let at: Vec<f64> = if dim == 1 { vec![p[0] - sign * d * p[0].abs().max(1.0)] } else { p.iter().zip(&mean).map(|(v, m)| v + d * (m - v)).collect() };
            let e = if dim == 1 { Expr::Num(at[0]) } else { Expr::Tuple(at.iter().map(|v| Expr::Num(*v)).collect()) };
            if matches!(crate::claim::line::belongs(&e, s, params), Some((crate::belongs::Answer::Yes, false))) {
                found = Some(at[k]);
                break;
            }
        }
        let Some(v) = found else { return };
        best.push(v);
    }
    REACHED.with(|v| *v.borrow_mut() = Some((best, upward)));
}

/// 時間が切れても確かなことの文 `（少なくとも 1.41421 以上です）`。確かめた点が無ければ空。最大の値だとは言わない
fn at_least(head: &str) -> String {
    REACHED.with(|r| r.borrow().as_ref().map(|(v, upward)| bound_words(head, v, *upward)).unwrap_or_default())
}

/// 「v 以上」「v 以下」の文。書く数は、画面の文字にした後でも正しい向き（以上なら v を超えない、以下なら v を下回らない）に丸める
fn bound_words(head: &str, v: &[f64], upward: bool) -> String {
    let shown = |v: f64| {
        let read = |t: &str| t.replace('−', "-").parse::<f64>().ok();
        let good = |t: &String| read(t).is_some_and(|r| (r - v).abs() <= 1e-15 * v.abs() || (r < v) == upward);
        if let Some(t) = Some(fmt(v)).filter(good) {
            return Some(t);
        }
        (0..=9).rev().map(|d| 10f64.powi(d)).map(|unit| fmt((if upward { (v * unit).floor() } else { (v * unit).ceil() }) / unit)).find(good)
    };
    let Some(parts) = v.iter().map(|v| shown(*v)).collect::<Option<Vec<String>>>() else { return String::new() };
    let text = if let [one] = parts.as_slice() { one.clone() } else { format!("({})", parts.join(", ")) };
    format!("（{head}{text} {}{}）", if upward { "以上" } else { "以下" }, if v.len() > 1 { "。成分ごと" } else { "" })
}

/// 番号の式の集合 `⦃a_(k)∣k∈ℤ∩[1,3]⦄` の要素を、番号を 1 つずつ入れて（Σ と同じ数え方）。番号の範囲が、整数の範囲か並べた集合と
/// **書いてある**ときだけ（`0<t<1` の t は実数）。要素を数にできなければ、その誤り。この形でない・数え切れないなら None
fn numbered(s: &SetE, order: &Order, params: &Params, up: bool) -> Option<Result<Vec<Vec<f64>>, String>> {
    /// 組を全部くらべる順序（数の大小でないもの）で、並べて数える最大の数。数の大小なら、時間だけで区切る
    const MOST: usize = 4096;
    /// 番号ごとの値にかける時間（ミリ秒）
    const TIME: f64 = 5000.0;
    fn whole(s: &SetE, depth: usize) -> bool {
        match s {
            SetE::Numbers(c) => matches!(c, 'ℤ' | 'ℕ'),
            SetE::Finite(_) => true,
            SetE::Inter(a, b) => whole(a, depth) || whole(b, depth),
            SetE::Diff(a, _) => whole(a, depth),
            SetE::Named(n) => depth < 8 && crate::expand::set_def(n).is_some_and(|d| whole(&d, depth + 1)),
            _ => false,
        }
    }
    let own = if let SetE::Named(n) = s { crate::expand::set_def(n)? } else { s.clone() };
    let SetE::Builder { point, cond } = own else { return None };
    if matches!(point, Expr::Var(_)) {
        return None;
    }
    let parts = if let Formula::And(v) = &*cond { v.clone() } else { vec![(*cond).clone()] };
    let names: Vec<String> = parts.iter().filter_map(|f| if let Formula::In(Expr::Var(n), s) = f { whole(s, 0).then(|| n.clone()) } else { None }).collect();
    let mut free = Vec::new();
    point.collect_vars(&mut free);
    cond.collect_vars(&mut free);
    if names.is_empty() || free.iter().any(|v| !names.contains(v) && !params.contains_key(v) && !crate::expand::is_defined(v)) {
        return None;
    }
    // 同じ名前のスライダーがあれば、番号のほうを別の名前に
    let put = |v: &str| (names.iter().any(|n| n == v) && params.contains_key(v)).then(|| Expr::Var(format!("{v}″")));
    let (point, cond) = (point.substitute(&put), cond.rewrite_exprs(&|e| Some(e.substitute(&put))));
    let names: Vec<String> = names.iter().map(|n| if params.contains_key(n) { format!("{n}″") } else { n.clone() }).collect();
    crate::expand::isolated(|| {
        let defs = crate::expand::current_defs();
        let mut x = crate::expand::Expander::new(&defs, params);
        // 途中までしか並べられなかった番号では、答えを出さない
        let (values, cut) = crate::timing::trial(|| x.enumerate(&names, &cond));
        let values = values.ok()?;
        let items = if let Expr::Tuple(v) = &point { v.clone() } else { vec![point.clone()] };
        if values.len() > MOST && !(items.len() == 1 && matches!(order, Order::Natural { .. })) {
            return None;
        }
        // 計算した分の中のいちばん上（下）は、集合の点の値なので、最大（最小）はそれ以上（以下）
        let late = |k: usize, out: &[Vec<f64>]| {
            LATE.set(true);
            let words = match order {
                Order::Natural { flip } if items.len() == 1 => {
                    let upward = up != *flip;
                    let best = out.iter().map(|p| p[0]).reduce(|a, b| if (b > a) == upward { b } else { a });
                    let told = best.map(|v| bound_words("少なくとも ", &[v], upward)).filter(|t| !t.is_empty());
                    told.map(|t| format!("。{}は{}", if up { "最大" } else { "最小" }, t.trim_matches(['（', '）']))).unwrap_or_default()
                }
                _ => String::new(),
            };
            Some(Err(format!("{} の番号は {} 個より多く、時間の中で計算し切れませんでした（{k} 個まで計算しました{words}）", set_name(s), if cut { values.len() } else { values.len() - 1 })))
        };
        if cut {
            return late(0, &[]);
        }
        let until = if crate::mesh::fixed_timing() { f64::INFINITY } else { crate::timing::now_ms() + TIME };
        let mut seen = std::collections::HashSet::new();
        let mut out: Vec<Vec<f64>> = Vec::with_capacity(values.len());
        for (done, at) in values.iter().enumerate() {
            if done % 64 == 63 && crate::timing::now_ms() >= until {
                return late(done, &out);
            }
            let put = |v: &str| names.iter().position(|n| n == v).map(|k| Expr::Num(at[k]));
            match items.iter().map(|e| x.number(&e.substitute(&put), "番号ごとの値")).collect::<Result<Vec<f64>, _>>() {
                Ok(p) if p.iter().all(|v| v.is_finite()) => {
                    // −0 と 0 は同じ値
                    if seen.insert(p.iter().map(|v| (v + 0.0).to_bits()).collect::<Vec<u64>>()) {
                        out.push(p);
                    }
                }
                Ok(_) => return None,
                Err(why) => return Some(Err(why)),
            }
        }
        Some(Ok(out))
    })
}

/// 数直線の全体で区間と点に正確に決まる集合は、上の端と、それが集合に入るかをその形から決める（[`crate::views::topology::end`]。文書 33 の TI13）。
/// 前は $\{x\mid x^3\le2\}$ の最大を、丸めた ∛2 の所属を調べて「無い」と言っていた。端が `found` の値と食い違えば、`found` のまま
fn settled(s: &SetE, order: &Order, up: bool, range: [f64; 4], found: impl FnOnce() -> Result<Extent, String>) -> Result<Extent, String> {
    let Order::Natural { flip } = order else { return found() };
    let found = found();
    // 正確に決まった有理数の端（1・1/3）は、そのままでよい
    let plain = |v: f64| (1..=1000).map(f64::from).any(|d| (v * d).round() / d == v);
    let sure = |e: &Extent| !e.unsure && e.attained != Tri::Edge && e.bound.iter().all(|v| !v.is_finite() || plain(*v));
    if found.as_ref().is_ok_and(sure) || crate::logic::arity(s, &crate::expand::set_def) != Ok(1) {
        return found;
    }
    let Some((top, inside)) = crate::views::topology::exact_end(s, up != *flip) else { return found };
    match &found {
        Ok(e) if e.bounded() && (e.bound[0] - top.v).abs() > 1e-6 * (1.0 + top.v.abs()) => found,
        _ => Ok(Extent {
            dim: 1,
            up,
            finite: false,
            order: order.text(1),
            bound: vec![top.v],
            no_bound: None,
            attained: if inside { Tri::In } else { Tri::Out },
            extremal: if inside { Extremal::Points(vec![vec![top.v]]) } else { Extremal::None },
            range: Some(range),
            upper: Vec::new(),
            unsure: false,
            note: None,
        }),
    }
}

/// 上限（下限）の正確な値の式（文書 33 の TI13）。集合の端の式・有限集合の要素・簡単な形の候補のうち、**定義の文で確かめられたもの**だけ。
/// 決められなければ None
fn exact_bound(s: &SetE, order: &Order, e: &Extent, params: &Params) -> Option<Num> {
    let Order::Natural { flip } = order else { return None };
    let v = *e.bound.first().filter(|_| e.dim == 1 && e.bounded())?;
    let up = e.up != *flip;
    let near = |n: &Num| (n.v - v).abs() <= 1e-9 * (1.0 + v.abs()) && crate::views::set_size::is_exact(n);
    let s = shadow(s, params, 0);
    // 有限集合は、いちばん端の要素
    if let Some(items) = crate::views::set_size::elements(&s, params) {
        let last = if up { items.last() } else { items.first() };
        if let Some(n) = last.and_then(|p| p.first()).filter(|n| near(n)) {
            return Some(n.clone());
        }
    }
    // 番号で並べた集合（(1 + 1/n)ⁿ の e など）
    if let Some(n) = crate::textbook::terms::extreme(&s, params, up).and_then(|e| crate::views::setmath::number(&e.value?)).filter(near) {
        return Some(n);
    }
    // 端が小数でしか分からなければ、下の候補を試す
    let op = if up { "supof" } else { "infof" };
    let sure = |e: &Expr| crate::judge::is_extreme(op, &s, e, params) == Some(true);
    // 点を並べて探した集合は、描いた形の端も細い山を落とすので、定義の文でも確かめる
    let searched = e.note.as_ref().is_some_and(|n| !n.contains(crate::views::supremum::ends::SURE));
    if let Some((n, _)) = crate::views::topology::exact_end(&s, up).filter(|e| near(&e.0)).filter(|e| !searched || sure(&e.0.expr())) {
        return Some(n);
    }
    let found = crate::expand::trial(|| simple_forms(v).into_iter().find(sure))?;
    let q = crate::linalg::rational_value(&found, params);
    Some(Num::new(found, v, q))
}

/// 上限（下限）の、成分ごとの正確な値（文書 33）。平面・空間の集合では、成分ごとの影 $\{s_k\mid s\in S\}$ の上限を [`exact_bound`] で決める。
/// 1 つでも決められなければ None
fn exact_bounds(s: &SetE, order: &Order, e: &Extent, params: &Params) -> Option<Vec<Num>> {
    if e.dim == 1 {
        return exact_bound(s, order, e, params).map(|n| vec![n]);
    }
    if !matches!(order, Order::Natural { .. }) || !e.bounded() || e.finite {
        return None;
    }
    let claims = Claims { set: s, dim: e.dim, params, until: f64::INFINITY };
    let names = claims.names("′");
    (0..e.dim)
        .map(|k| {
            let Expr::Var(own) = &names[k] else { return None };
            let inside = Formula::In(tuple(names.clone()), s.clone());
            let others = names.iter().filter_map(|n| if let Expr::Var(v) = n { Some(v) } else { None }).filter(|v| *v != own);
            let cond = others.fold(inside, |body, v| Formula::Quant { exists: true, var: v.clone(), range: None, body: Box::new(body) });
            let shade = SetE::Builder { point: names[k].clone(), cond: Box::new(cond) };
            let one = Extent { dim: 1, bound: vec![*e.bound.get(k)?], attained: Tri::Edge, extremal: Extremal::Unknown, ..e.clone() };
            exact_bound(&shade, order, &one, params)
        })
        .collect()
}

/// 値 v に合う簡単な数（整数・分数・$\sqrt{q}$・$\frac{a\pm\sqrt b}{c}$）。合っているかは、使う側が確かめる
fn simple_forms(v: f64) -> Vec<Expr> {
    // 探して詰めた値（向きを分けたもの）は 10⁻⁸ ほどずれるので、広めに拾う
    const NEAR: f64 = 1e-7;
    let whole = |x: f64| (x - x.round()).abs() <= NEAR * (1.0 + x.abs());
    let num = |x: f64| Expr::Num(x);
    let bin = |op, a: Expr, b: Expr| Expr::Bin(op, Box::new(a), Box::new(b));
    use crate::parser::BinOp::{Add, Div, Sub};
    let root = |x: f64| Expr::Call(crate::functions::Func::Sqrt, vec![num(x)]);
    let mut out = Vec::new();
    if let Some(d) = (1..=100u32).map(f64::from).find(|d| whole(v * d)) {
        let n = (v * d).round();
        out.push(if d == 1.0 { num(n) } else { bin(Div, num(n), num(d)) });
    }
    for c in (1..=12u32).map(f64::from) {
        for a in 0..=40 {
            for a in if a == 0 { vec![0.0] } else { vec![f64::from(a), -f64::from(a)] } {
                let r = v * c - a;
                let b = r * r;
                // 平方数の根は、上の分数
                if !whole(b) || b.round() < 2.0 || b > 1e6 || b.round().sqrt().fract() == 0.0 {
                    continue;
                }
                let e = match (a == 0.0, r < 0.0) {
                    (true, false) => root(b.round()),
                    (true, true) => Expr::Neg(Box::new(root(b.round()))),
                    (false, neg) => bin(if neg { Sub } else { Add }, num(a), root(b.round())),
                };
                out.push(if c == 1.0 { e } else { bin(Div, e, num(c)) });
                if out.len() >= 3 {
                    return out;
                }
            }
        }
    }
    out
}

/// 厳密値の道に渡す、値の演算 `@supof(S)` などの式（[`exact_bound`]）。最大・最小は、取られるときだけ
pub(crate) fn exact_value(op: &str, args: &[Expr], params: &Params) -> Option<Expr> {
    let Some(Expr::Cond(f)) = args.first() else { return None };
    let Formula::Set(s) = &**f else { return None };
    let rel = match args.get(1) {
        None => None,
        Some(Expr::Text(r)) => Some(r.as_str()),
        _ => return None,
    };
    let order = order_of(rel, &crate::expand::set_def).ok()?;
    let e = analyze(s, &order, params, matches!(op, "supof" | "maxof"), None).ok()?;
    if matches!(op, "maxof" | "minof") {
        e.greatest()?;
    }
    exact_bounds(s, &order, &e, params).map(|v| tuple(v.iter().map(|n| n.expr()).collect()))
}

/// 式の集合 {f(v) ∣ 条件} の上限を、条件の上で探す（[`super::optimum`]）。実数の ≤ だけ
fn over_condition(s: &SetE, order: &Order, params: &Params, up: bool, vectors: bool) -> Option<Result<Extent, String>> {
    // 名前を付けた集合 S = {‖Av‖ ∣ ‖v‖ = 1} の sup S も、中身で（文書 33 の TS3）
    if let SetE::Named(n) = s {
        return match crate::expand::set_def(n)? {
            d @ (SetE::Builder { .. } | SetE::Named(_)) if d != *s => over_condition(&d, order, params, up, vectors),
            _ => None,
        };
    }
    let (SetE::Builder { point, cond }, Order::Natural { flip }) = (s, order) else { return None };
    if matches!(point, Expr::Tuple(_)) {
        return None;
    }
    let best = match super::optimum::over(point, cond, params, up != *flip, vectors)? {
        Ok(b) => b,
        Err(e) => return Some(Err(e)),
    };
    let top = vec![best.value];
    Some(Ok(Extent {
        dim: 1,
        up,
        finite: false,
        order: order.text(1),
        bound: top.clone(),
        no_bound: None,
        attained: if best.open { Tri::Edge } else { best.attained },
        extremal: match best.attained {
            _ if best.open => Extremal::Unknown,
            Tri::In => Extremal::Points(vec![top]),
            _ => Extremal::None,
        },
        range: None,
        upper: Vec::new(),
        unsure: best.open,
        note: (!best.exact).then(|| "動く点の向きを細かく分けて探し、最良の点の近くをさらに詰めた値".into()),
    }))
}

thread_local! {
    /// 直前の [`analyze`] が、判定の時間（[`Claims::TIME`]）を使い切ったか。答えの言い方と、覚えるかを変える
    static LATE: Cell<bool> = const { Cell::new(false) };
    /// 時間が切れたときに、集合の点の候補として見つけた点（[`reached`]）
    static SEEN: RefCell<Vec<Vec<f64>>> = const { RefCell::new(Vec::new()) };
    /// 時間が切れても確かなこと: 集合の点と確かめた点の、成分ごとの最大（`true` なら。`false` なら最小）
    static REACHED: RefCell<Option<(Vec<f64>, bool)>> = const { RefCell::new(None) };
    /// 今の行の、波括弧の外の文（[`row_scope`]）
    static ROW: RefCell<Option<String>> = const { RefCell::new(None) };
}

/// 行を計算する間、波括弧の外で使っている文字を覚える（[`shadow`]）。中で別の式を計算しても、外側の行のまま
pub(crate) fn row_scope(source: &str) -> Option<RowScope> {
    if ROW.with(|r| r.borrow().is_some()) || !source.contains('⦃') {
        return None;
    }
    let mut depth = 0;
    let outside = source.chars().filter(|c| {
        depth += i32::from(*c == '⦃');
        let out = depth == 0;
        depth -= i32::from(*c == '⦄');
        out
    });
    ROW.with(|r| *r.borrow_mut() = Some(outside.collect()));
    Some(RowScope)
}

pub(crate) struct RowScope;

impl Drop for RowScope {
    fn drop(&mut self) {
        ROW.with(|r| *r.borrow_mut() = None);
    }
}

/// 動く文字が 2 つ以上の値の集合 $\{xy\mid x^2+y^2\le1\}$ で、条件の上の点を探して見つけた値が、`found` の上限より上（下限より下）にあるとき、
/// その値の答え。値だけを並べて調べる道は、点を見落として小さい値を上限と答えることがある（$xy$ で 0）。点のある値は、上限を必ず超えない
fn outdone(found: &Extent, s: &SetE, order: &Order, params: &Params, up: bool) -> Option<Extent> {
    let mut at = s.clone();
    for _ in 0..8 {
        let SetE::Named(n) = &at else { break };
        at = crate::expand::set_def(n)?;
    }
    let SetE::Builder { point, cond } = &at else { return None };
    if matches!(point, Expr::Var(_) | Expr::Tuple(_)) || found.dim != 1 || !found.bounded() || super::optimum::letters(point, cond, params) < 2 {
        return None;
    }
    let Order::Natural { flip } = order else { return None };
    let seen = over_condition(&at, order, params, up, false)?.ok().filter(|e| !e.unsure && e.bounded())?;
    let sign = if up != *flip { 1.0 } else { -1.0 };
    (sign * (seen.bound[0] - found.bound[0]) > 1e-7 * (1.0 + found.bound[0].abs())).then_some(seen)
}

/// 影と読んだ集合（影でなければ、そのまま。[`shadow`]）
pub(crate) fn shadowed(s: &SetE, params: &Params) -> SetE {
    shadow(s, params, 0)
}

/// 平面の集合の影 $\{x\mid(x,y)\in A\}$（文書 33 の TI3）: 条件に要素でない座標 y が残り、行のほかの所で座標を使っていなければ、
/// 「ある y で」と読む。集合の行の絵と同じ読み方
fn shadow(s: &SetE, params: &Params, depth: usize) -> SetE {
    match s {
        SetE::Named(n) if depth < 8 => match crate::expand::set_def(n) {
            Some(d @ (SetE::Builder { .. } | SetE::Named(_))) => shadow(&d, params, depth + 1),
            _ => s.clone(),
        },
        SetE::Builder { point: Expr::Var(p), cond } => {
            let mut free = Vec::new();
            cond.collect_vars(&mut free);
            // 行のほかの所に座標があれば（y = sup{t | t < x}）、残った座標は、その行の変数
            let alone = ROW.with(|r| r.borrow().as_deref().is_none_or(|t| !t.contains(['x', 'y', 'z'])));
            if !alone || crate::equation::coord_index(p).is_none() {
                return s.clone();
            }
            let cond = ["x", "y", "z"]
                .into_iter()
                .filter(|v| v != p && free.iter().any(|f| f == v) && !params.contains_key(*v) && !crate::expand::is_defined(v))
                .fold((**cond).clone(), |body, v| Formula::Quant { exists: true, var: v.into(), range: None, body: Box::new(body) });
            SetE::Builder { point: Expr::Var(p.clone()), cond: Box::new(cond) }
        }
        _ => s.clone(),
    }
}

/// 文の判定（[`crate::judge`]）で決めた上限（下限）
struct Judged {
    /// 成分ごとの上限（有界でなければ ±∞）。空集合なら空
    bound: Vec<f64>,
    attained: Tri,
}

/// 集合の点についての文を作って判定する。点の成分の名前は s′0・s′1
struct Claims<'a> {
    set: &'a SetE,
    dim: usize,
    params: &'a Params,
    until: f64,
}

impl Claims<'_> {
    /// 判定に使う時間の上限（ミリ秒）。過ぎたら、点を並べて探す道に戻る
    const TIME: f64 = 400.0;

    fn names(&self, mark: &str) -> Vec<Expr> {
        (0..self.dim).map(|k| Expr::Var(format!("s{mark}{k}"))).collect()
    }

    /// 「集合のすべての点（ある点）で body」
    fn over(&self, exists: bool, mark: &str, body: Option<Formula>) -> Formula {
        let inside = Formula::In(tuple(self.names(mark)), self.set.clone());
        let body = match body {
            None => inside,
            Some(b) if exists => Formula::And(vec![inside, b]),
            Some(b) => Formula::Implies(Box::new(inside), Box::new(b)),
        };
        (0..self.dim).rev().fold(body, |b, k| Formula::Quant { exists, var: format!("s{mark}{k}"), range: None, body: Box::new(b) })
    }

    /// k 番目の成分が b を超えない点だけか
    fn below(&self, k: usize, up: bool, b: Expr) -> Formula {
        self.over(false, "′", Some(le(self.names("′")[k].clone(), b, up)))
    }

    fn holds(&self, f: &Formula) -> Option<bool> {
        if !crate::mesh::fixed_timing() && crate::timing::now_ms() > self.until {
            LATE.set(true);
            crate::timing::note_cut();
            return None;
        }
        crate::judge::holds(f, self.params)
    }

    /// k 番目の成分の上限（`up` でなければ下限）。有界でなければ ±∞、決められなければ None
    fn edge(&self, k: usize, up: bool) -> Option<f64> {
        let sign = if up { 1.0 } else { -1.0 };
        let some = Formula::Quant { exists: true, var: "b′".into(), range: None, body: Box::new(self.below(k, up, Expr::Var("b′".into()))) };
        if !self.holds(&some)? {
            return Some(sign * f64::INFINITY);
        }
        // t = sign·b で考える: t が大きければ真、小さければ偽
        let beyond = |t: f64| self.holds(&self.below(k, up, dyadic(sign * t)));
        let (mut lo, mut hi) = if beyond(0.0)? { (-1.0, 0.0) } else { (0.0, 1.0) };
        while lo < 0.0 && beyond(lo)? {
            (lo, hi) = (lo * 8.0, lo);
            if lo < -1e18 {
                return None;
            }
        }
        while hi > 0.0 && !beyond(hi)? {
            (lo, hi) = (hi, hi * 8.0);
            if hi > 1e18 {
                return None;
            }
        }
        while hi - lo > 1e-15 * (hi.abs() + lo.abs()) {
            let mid = lo + (hi - lo) / 2.0;
            if mid <= lo || mid >= hi {
                break;
            }
            match beyond(mid) {
                Some(true) => hi = mid,
                Some(false) => lo = mid,
                None if hi - lo <= 1e-9 * (1.0 + hi.abs()) => break,
                None => return None,
            }
            // きりのよい数なら、そこで終わり（上限なら t で真、すぐ下で偽）
            let near = snap(lo + (hi - lo) / 2.0);
            if hi - lo <= 1e-11 * (1.0 + hi.abs()) && near >= lo && near <= hi {
                break;
            }
        }
        let near = snap(lo + (hi - lo) / 2.0);
        Some(sign * if near >= lo && near <= hi { near } else { hi })
    }

    /// 上限が集合に入るか: ある点が、すべての点の上にある
    fn attained(&self, up: bool) -> Tri {
        let above = (0..self.dim).map(|k| le(self.names("″")[k].clone(), self.names("′")[k].clone(), up)).collect();
        match self.holds(&self.over(true, "′", Some(self.over(false, "″", Some(Formula::And(above)))))) {
            Some(true) => Tri::In,
            Some(false) => Tri::Out,
            None => Tri::Edge,
        }
    }

    fn judged(&self, up: bool) -> Option<Judged> {
        if !self.holds(&self.over(true, "′", None))? {
            return Some(Judged { bound: Vec::new(), attained: Tri::Out });
        }
        let bound: Vec<f64> = (0..self.dim).map(|k| self.edge(k, up)).collect::<Option<_>>()?;
        let attained = if bound.iter().all(|v| v.is_finite()) { self.attained(up) } else { Tri::Out };
        Some(Judged { bound, attained })
    }
}

/// a ≤ b（`up` でなければ b ≤ a）
fn le(a: Expr, b: Expr, up: bool) -> Formula {
    let exprs = if up { vec![a, b] } else { vec![b, a] };
    Formula::Chain(crate::parser::Chain { exprs, rels: vec![crate::parser::Rel::Le], pos: Vec::new() })
}

/// 実数・平面の集合の上の側。文の判定で決められる集合（多項式の条件）は、表示の箱によらない正しい上限を二分法で求める。
/// 決められない集合は、箱の中の点を並べて探し、範囲を 10 倍ずつ広げて変わらなくなった値。広げても端まで続けば「決められません」（`unsure`）
fn searched(s: &SetE, order: &Order, params: &Params, up: bool, range: [f64; 4]) -> Result<Extent, String> {
    let Order::Natural { flip } = order else { return continuous_extent(s, order, params, up, range) };
    let mut free: Vec<String> = Vec::new();
    Formula::Set(s.clone()).collect_vars(&mut free);
    if let Some(v) = free.iter().find(|v| crate::equation::coord_index(v).is_some() && !params.contains_key(*v) && !crate::expand::is_defined(v)) {
        return Err(format!("{} の条件に {v} が残っています（{v} ごとに変わる上限・下限は、まだ計算できません）", set_name(s)));
    }
    let upward = up != *flip;
    let dim = crate::logic::arity(s, &crate::expand::set_def)?;
    let before = LATE.replace(false);
    if dim <= 2 {
        let claims = Claims { set: s, dim, params, until: crate::timing::now_ms() + Claims::TIME };
        let judged = claims.judged(upward);
        // 番号で並べた集合は、番号の全部についての証明から（文書 33 の残りの組 2）
        if judged.as_ref().is_none_or(|j| j.attained == Tri::Edge) && dim == 1 {
            if let Some(e) = crate::textbook::terms::extreme(s, params, upward) {
                let sign = if upward { 1.0 } else { -1.0 };
                let at = match &e.value {
                    None => Some(sign * f64::INFINITY),
                    Some(v) => crate::expand::isolated(|| crate::views::setmath::number(v)).map(|n| n.v),
                };
                if let Some(at) = at {
                    let attained = e.attained.map_or(Tri::Edge, |a| if a { Tri::In } else { Tri::Out });
                    return judged_extent(&claims, Judged { bound: vec![at], attained }, s, order, up, upward, range);
                }
            }
        }
        if let Some(j) = judged {
            return judged_extent(&claims, j, s, order, up, upward, range);
        }
        // 番号の極限・閉包の形から（文書 33 の TS1）
        if let Some(e) = if dim == 1 { crate::views::supremum::end(s, params, upward) } else { None } {
            let j = Judged { bound: vec![e.at], attained: e.attained };
            return Ok(Extent { note: e.note, ..judged_extent(&claims, j, s, order, up, upward, range)? });
        }
    }
    // 証明の途中で時間が切れたら、点を並べて探した値は見当だけ（証明が続けば、違う値になることがある）
    let cut = LATE.get();
    LATE.set(before || cut);
    let guess = |e: Extent| if cut && !e.bound.is_empty() {
        SEEN.with(|v| {
            let mut v = v.borrow_mut();
            match &e.extremal {
                Extremal::Curves(c) => v.extend(c.iter().flatten().map(|p| p.to_vec())),
                Extremal::Points(p) => v.extend(p.iter().cloned()),
                _ => {}
            }
            if e.dim == 1 || v.is_empty() {
                v.push(e.bound.clone());
            }
        });
        Extent { unsure: true, attained: Tri::Edge, extremal: Extremal::Unknown, ..e }
    } else {
        e
    };
    let mut best = match continuous_extent(s, order, params, up, range) {
        Ok(e) => e,
        // 点を並べられない、番号の集合は、調べた個数とその中の最大だけを言う
        Err(why) => return if dim == 1 { counted(s, order, params, up, upward) } else { None }.ok_or(why),
    };
    let sign = if upward { 1.0 } else { -1.0 };
    for k in 1..=4 {
        let wide = |lo: f64, hi: f64| {
            let (c, h) = ((lo + hi) / 2.0, (hi - lo) / 2.0 * 10f64.powi(k));
            [c - h, c + h]
        };
        let ([x0, x1], [y0, y1]) = (wide(range[0], range[1]), wide(range[2], range[3]));
        let next = continuous_extent(s, order, params, up, [x0, x1, y0, y1])?;
        let same = next.bound.len() == best.bound.len() && next.bound.iter().zip(&best.bound).all(|(a, b)| a == b || (a - b).abs() <= 1e-6 * (1.0 + b.abs()));
        let finite = best.bounded();
        // 粗く探し直して見落とした
        let less = finite && (next.bound.is_empty() || next.bound.iter().zip(&best.bound).any(|(a, b)| sign * (a - b) < 0.0));
        if finite && (same || less) {
            // 整数を数える上限で止まった値は、答えにしない（文書 33 の TS1）
            if dim == 1 && crate::views::supremum::beaten(s, params, best.bound[0], upward) {
                return Ok(Extent { unsure: true, attained: Tri::Edge, extremal: Extremal::Unknown, ..best });
            }
            return Ok(guess(best));
        }
        best = next;
    }
    Ok(if best.bound.is_empty() { best } else { Extent { unsure: true, attained: Tri::Edge, extremal: Extremal::Unknown, ..best } })
}

/// 番号で並べた集合の、調べた分だけの答え（上限は「決められません」）
fn counted(s: &SetE, order: &Order, params: &Params, up: bool, upward: bool) -> Option<Extent> {
    let (best, note) = crate::textbook::terms::checked(s, params, upward)?;
    Some(Extent {
        dim: 1,
        up,
        finite: false,
        order: order.text(1),
        bound: vec![best],
        no_bound: None,
        attained: Tri::Edge,
        extremal: Extremal::Unknown,
        range: None,
        upper: Vec::new(),
        unsure: true,
        note: Some(note),
    })
}

/// 判定で決めた上限から、説明と極大元まで
fn judged_extent(claims: &Claims, j: Judged, s: &SetE, order: &Order, up: bool, upward: bool, range: [f64; 4]) -> Result<Extent, String> {
    let dim = claims.dim;
    let made = |bound: Vec<f64>, attained: Tri, extremal: Extremal| Extent {
        dim,
        up,
        finite: false,
        order: Order::Natural { flip: false }.text(dim),
        no_bound: bound.is_empty().then(|| "空集合".to_string()),
        bound,
        attained,
        extremal,
        range: Some(range),
        upper: Vec::new(),
        unsure: false,
        note: None,
    };
    if j.bound.is_empty() {
        return Ok(made(Vec::new(), Tri::Out, Extremal::None));
    }
    if j.attained == Tri::In {
        return Ok(made(j.bound.clone(), Tri::In, Extremal::Points(vec![j.bound])));
    }
    if dim == 1 {
        let extremal = if j.attained == Tri::Out { Extremal::None } else { Extremal::Unknown };
        return Ok(made(j.bound, j.attained, extremal));
    }
    // 平面の極大元の線は、集合を囲む箱で点を並べて探す
    let mut fit = range;
    for k in 0..2 {
        let (a, b) = (j.bound[k], claims.edge(k, !upward).unwrap_or(f64::NAN));
        let (lo, hi) = (a.min(b), a.max(b));
        if lo.is_finite() && hi.is_finite() {
            let pad = 0.05 * (hi - lo).max(1e-3);
            (fit[2 * k], fit[2 * k + 1]) = (lo - pad, hi + pad);
        } else if a.is_finite() {
            (fit[2 * k], fit[2 * k + 1]) = (fit[2 * k].min(a - 1.0), fit[2 * k + 1].max(a + 1.0));
        }
    }
    let found = continuous_extent(s, order, claims.params, up, fit)?;
    let extremal = if found.bound.is_empty() { Extremal::Unknown } else { found.extremal };
    Ok(Extent { range: Some(fit), ..made(j.bound, j.attained, extremal) })
}

/// 波括弧の並びの中の名前の点（`⦃P, Q⦄` の P = (1, 2)）を組に開いた集合（並べて数えるため）
pub fn open_points(s: &SetE, depth: usize) -> SetE {
    if depth > 8 {
        return s.clone();
    }
    let b = |t: &SetE| Box::new(open_points(t, depth + 1));
    match s {
        SetE::Finite(items) => SetE::Finite(items.iter().map(|e| tuple(flat_points(e))).collect()),
        SetE::Named(n) => match crate::expand::set_def(n) {
            Some(d @ (SetE::Finite(_) | SetE::Union(..) | SetE::Product(_) | SetE::Inter(..) | SetE::Diff(..))) => open_points(&d, depth + 1),
            _ => s.clone(),
        },
        SetE::Product(parts) => SetE::Product(parts.iter().map(|t| open_points(t, depth + 1)).collect()),
        SetE::Union(x, y) => SetE::Union(b(x), b(y)),
        SetE::Inter(x, y) => SetE::Inter(b(x), b(y)),
        SetE::Diff(x, y) => SetE::Diff(b(x), b(y)),
        _ => s.clone(),
    }
}

/// 有限集合の上の側（全部の組を調べる）
fn finite_extent(pts: &[Vec<f64>], order: &Order, params: &Params, up: bool) -> Result<Extent, String> {
    let dim = pts.first().map_or(1, Vec::len);
    let empty = |order: &Order| Extent {
        dim,
        up,
        finite: true,
        order: order.text(dim),
        bound: Vec::new(),
        no_bound: Some("空集合".into()),
        attained: Tri::Out,
        extremal: Extremal::None,
        range: None,
        upper: Vec::new(),
        unsure: false,
        note: None,
    };
    if pts.is_empty() {
        return Ok(empty(order));
    }
    match order {
        Order::Natural { flip } => {
            let sign = if up != *flip { 1.0 } else { -1.0 };
            let bound: Vec<f64> = (0..dim).map(|i| pts.iter().map(|p| sign * p[i]).fold(f64::NEG_INFINITY, f64::max) * sign).collect();
            let attained = if pts.iter().any(|p| *p == bound) { Tri::In } else { Tri::Out };
            // a が b より上（成分ごと。等しくない）
            let above = |a: &[f64], b: &[f64]| a != b && a.iter().zip(b).all(|(x, y)| sign * x >= sign * y);
            let maximal: Vec<Vec<f64>> = if dim == 1 { vec![bound.clone()] } else { pts.iter().filter(|p| !pts.iter().any(|q| above(q, p))).cloned().collect() };
            Ok(Extent { dim, up, finite: true, order: order.text(dim), bound, no_bound: None, attained, extremal: Extremal::Points(sorted(maximal)), range: None, upper: Vec::new(), unsure: false, note: None })
        }
        Order::Named { .. } => {
            let r = relation(order)?;
            if r.left.vars.len() != dim || r.right.vars.len() != dim {
                return Err(format!("順序 {} の点の成分の数（{}）が、集合の要素の成分の数（{dim}）と違います", r.name, r.left.vars.len()));
            }
            // 全体（台）: 関係の左の台を並べられればそれ、無ければ S
            let mut universe: Vec<Vec<f64>> = r.left.set.as_ref().and_then(|t| super::enumerate(t, params)).unwrap_or_default();
            if universe.len().saturating_mul(universe.len() + pts.len()) > MAX_PAIRS {
                universe.clear();
            }
            for p in pts {
                if !universe.contains(p) {
                    universe.push(p.clone());
                }
            }
            let n = universe.len();
            let idx: Vec<usize> = pts.iter().filter_map(|p| universe.iter().position(|u| u == p)).collect();
            // le[i][j]: universe[i] ≼ universe[j]（上の側なら、下の側は逆向き）
            let mut cells = Vec::with_capacity(n * n);
            for a in &universe {
                for b in &universe {
                    cells.push(a.iter().chain(b).copied().collect::<Vec<f64>>());
                }
            }
            let tri = super::finite::classify(&r, params, &cells, 1.0);
            let le = |i: usize, j: usize| if up { tri[i * n + j] } else { tri[j * n + i] };
            let uncertain = tri.contains(&Tri::Edge);
            // 上界: 全部の s ∈ S について s ≼ u
            let ub: Vec<usize> = (0..n).filter(|&u| idx.iter().all(|&s| le(s, u) == Tri::In)).collect();
            let least: Vec<usize> = ub.iter().copied().filter(|&u| ub.iter().all(|&v| le(u, v) == Tri::In)).collect();
            let (bound, no_bound) = match least.as_slice() {
                [u] => (universe[*u].clone(), None),
                _ if ub.is_empty() => (Vec::new(), Some(if uncertain { "判定できません".to_string() } else { "上界が無い".to_string() })),
                _ => (Vec::new(), Some(if uncertain { "判定できません".to_string() } else { "上界の中に最小のものが無い".to_string() })),
            };
            let attained = match least.as_slice() {
                [u] if idx.contains(u) => Tri::In,
                _ if uncertain => Tri::Edge,
                _ => Tri::Out,
            };
            let maximal: Vec<Vec<f64>> = idx
                .iter()
                .filter(|&&s| idx.iter().all(|&t| t == s || le(s, t) != Tri::In))
                .map(|&s| universe[s].clone())
                .collect();
            let extremal = if uncertain && maximal.is_empty() { Extremal::Unknown } else { Extremal::Points(sorted(maximal)) };
            let upper = sorted(ub.iter().map(|&u| universe[u].clone()).collect());
            Ok(Extent { dim, up, finite: true, order: order.text(dim), bound, no_bound, attained, extremal, range: None, upper, unsure: false, note: None })
        }
    }
}

fn sorted(mut v: Vec<Vec<f64>>) -> Vec<Vec<f64>> {
    v.sort_by(|a, b| a.iter().zip(b).map(|(x, y)| x.total_cmp(y)).find(|o| o.is_ne()).unwrap_or(std::cmp::Ordering::Equal));
    v
}

/// 実数・平面の集合の所属（点の変数を `vars` にした関係の形。右の側は `right` の変数）
fn indicator(s: &SetE, left: &[&str], right: &[&str], point: &[&str], params: &Params, scale: f64) -> Result<Indicator, String> {
    let lookup = crate::expand::set_def;
    let p = tuple(point.iter().map(|v| Expr::Var(v.to_string())).collect());
    let cond = crate::logic::member(&p, s, &lookup)?;
    // ∀・∃ は、同じ意味の量化の無い条件に直せれば、それで（文書 31 の LF4。等分点の近似は表示の箱の中だけを見る）
    let letters: Vec<String> = point.iter().map(|v| v.to_string()).collect();
    let cond = if crate::logic::has_quantifier(&cond, &lookup) { crate::judge::regions::exact(&cond, params, &lookup, &letters).unwrap_or(cond) } else { cond };
    let r = Relation {
        name: set_name(s),
        left: Side { vars: left.iter().map(|v| v.to_string()).collect(), set: None },
        right: Side { vars: right.iter().map(|v| v.to_string()).collect(), set: None },
        cond,
        declared: Declared::Set,
    };
    Ok(Indicator::of(&r, params)?.with_scale(scale))
}

/// ファイバーの上の端（下の側なら下の端）。点が無ければ None、範囲の端まで続けば ±∞
fn edge_of(f: &judge::Fibre, range: (f64, f64), up: bool) -> Option<f64> {
    let tol = 1e-9 * (range.1 - range.0);
    let mut best: Option<f64> = None;
    let mut take = |v: f64| {
        best = Some(match best {
            None => v,
            Some(b) => if up { b.max(v) } else { b.min(v) },
        });
    };
    for &v in f.points.iter().chain(&f.isolated) {
        take(v);
    }
    for &(lo, hi) in &f.intervals {
        if up {
            take(if hi >= range.1 - tol { f64::INFINITY } else { hi });
        } else {
            take(if lo <= range.0 + tol { f64::NEG_INFINITY } else { lo });
        }
    }
    best
}

/// 区間の端の目安 v を、入る点と入らない点の間の二分法で詰める（入る所の端と入らない所の端の真ん中。境目の幅の真ん中が本当の端）。
/// `test(b)` は b の所属、`up` なら v より上が外。詰められなければ v のまま
fn sharpen(test: &dyn Fn(f64) -> Tri, v: f64, up: bool, l: f64) -> f64 {
    sharpen_n(test, v, up, l, 100)
}

/// [`sharpen`] の二分法の回数を `steps` にしたもの（極大元の線の点は 40 回）
fn sharpen_n(test: &dyn Fn(f64) -> Tri, v: f64, up: bool, l: f64, steps: usize) -> f64 {
    if !v.is_finite() {
        return v;
    }
    let dir = if up { 1.0 } else { -1.0 };
    let find = |sign: f64, want: Tri| -> Option<f64> {
        let mut h = 1e-7 * l;
        for _ in 0..12 {
            let t = v + sign * dir * h;
            if test(t) == want {
                return Some(t);
            }
            h *= 4.0;
        }
        None
    };
    let (Some(a), Some(b)) = (find(-1.0, Tri::In), find(1.0, Tri::Out)) else { return v };
    let bisect = |mut good: f64, mut bad: f64, want: Tri| {
        for _ in 0..steps {
            let m = 0.5 * (good + bad);
            if m == good || m == bad {
                break;
            }
            if test(m) == want {
                good = m;
            } else {
                bad = m;
            }
        }
        good
    };
    0.5 * (bisect(a, b, Tri::In) + bisect(b, a, Tri::Out))
}

/// 小さな分母の分数に近ければ、その分数（二分法で詰めた端を、境目の上の点の所属（整数なら不等号どおり）に使えるように）
pub fn snap(v: f64) -> f64 {
    if !v.is_finite() {
        return v;
    }
    for d in [1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 8.0, 10.0, 12.0, 16.0, 20.0, 100.0, 1000.0] {
        let r = (v * d).round() / d;
        if (v - r).abs() <= 1e-9 * (1.0 + v.abs()) {
            return r;
        }
    }
    v
}

/// 関数 h の [lo, hi] の中の最大（黄金分割。`best` は分かっている最良の (x, h(x))。単峰でなくても、評価した中の最良を返す）
fn golden(h: &dyn Fn(f64) -> f64, lo: f64, hi: f64, best: (f64, f64)) -> (f64, f64) {
    let g = 0.5 * (5f64.sqrt() - 1.0);
    let (mut a, mut b) = (lo, hi);
    let mut best = best;
    let keep = |x: f64, v: f64, best: &mut (f64, f64)| {
        if v > best.1 {
            *best = (x, v);
        }
    };
    let mut c = b - g * (b - a);
    let mut d = a + g * (b - a);
    let (mut fc, mut fd) = (h(c), h(d));
    keep(c, fc, &mut best);
    keep(d, fd, &mut best);
    for _ in 0..GOLDEN_STEPS {
        if fc >= fd {
            b = d;
            d = c;
            fd = fc;
            c = b - g * (b - a);
            fc = h(c);
            keep(c, fc, &mut best);
        } else {
            a = c;
            c = d;
            fc = fd;
            d = a + g * (b - a);
            fd = h(d);
            keep(d, fd, &mut best);
        }
        if (b - a).abs() <= 1e-15 * (1.0 + a.abs()) {
            break;
        }
    }
    best
}

/// 実数・平面の集合の上の側（実数の ≤・成分ごとの ≤ だけ）
fn continuous_extent(s: &SetE, order: &Order, params: &Params, up: bool, range: [f64; 4]) -> Result<Extent, String> {
    let lookup = crate::expand::set_def;
    let name = set_name(s);
    let Order::Natural { flip } = order else {
        return Err(format!("{name} が有限集合でないので、{} の上限・極大元はまだ調べられません（実数の ≤・平面の成分ごとの ≤ なら調べられます）", order.text(2)));
    };
    // 文の言葉（sup・極大元）は書いた順序の向き、座標の向きは ≥ の順序なら逆
    let word_up = up;
    let up = up != *flip;
    let dim = crate::logic::arity(s, &lookup)?;
    let [x0, x1, y0, y1] = range;
    if !(x0.is_finite() && x1 > x0 && y0.is_finite() && y1 > y0) {
        return Err("調べる範囲が決まりません".into());
    }
    let sign = if up { 1.0 } else { -1.0 };
    let text = Order::Natural { flip: false }.text(dim);
    match dim {
        1 => {
            let ind = indicator(s, &["#t"], &["x"], &["x"], params, x1 - x0)?;
            let f = judge::fibre(&ind, 0.0, (x0, x1), false);
            let edge = edge_of(&f, (x0, x1), up);
            let Some(v) = edge else {
                return Ok(Extent { dim, up: word_up, finite: false, order: text, bound: Vec::new(), no_bound: None, attained: Tri::Out, extremal: Extremal::None, range: Some(range), upper: Vec::new(), unsure: false, note: None });
            };
            let v = snap(sharpen(&|b| ind.test(&[0.0], &[b]), v, up, x1 - x0));
            let attained = match if v.is_finite() { ind.test(&[0.0], &[v]) } else { Tri::Out } {
                // 数値では境目の上: きれいな分数の端なら、条件に入れて正確に決める（文書 32 の BA1）
                Tri::Edge => crate::value_logic::finite::contains(s, v, params).map_or(Tri::Edge, |inside| if inside { Tri::In } else { Tri::Out }),
                t => t,
            };
            let extremal = match attained {
                Tri::In => Extremal::Points(vec![vec![v]]),
                Tri::Out => Extremal::None,
                Tri::Edge => Extremal::Unknown,
            };
            Ok(Extent { dim, up: word_up, finite: false, order: text, bound: vec![v], no_bound: None, attained, extremal, range: Some(range), upper: Vec::new(), unsure: false, note: None })
        }
        2 => {
            let scale = (x1 - x0).max(y1 - y0);
            let cols = indicator(s, &["x"], &["y"], &["x", "y"], params, scale)?;
            let rows = indicator(s, &["y"], &["x"], &["x", "y"], params, scale)?;
            // 列ごとの上の端（y）と、行ごとの右の端（x）
            let col_edge = |x: f64| edge_of(&judge::fibre(&cols, x, (y0, y1), false), (y0, y1), up);
            let row_edge = |y: f64| edge_of(&judge::fibre(&rows, y, (x0, x1), false), (x0, x1), up);
            let hx = (x1 - x0) / COLUMNS as f64;
            let hy = (y1 - y0) / COLUMNS as f64;
            let xs: Vec<f64> = (0..COLUMNS).map(|j| x0 + (j as f64 + 0.5) * hx).collect();
            let ys: Vec<f64> = (0..COLUMNS).map(|i| y0 + (i as f64 + 0.5) * hy).collect();
            // 列・行の端は、ファイバーの目安を二分法で詰めておく（極大元の線を画素より細かく、どの列が上かを正しく比べるため）
            let fine = |ind: &Indicator, a: f64, v: Option<f64>| v.map(|v| sharpen_n(&|b| ind.test(&[a], &[b]), v, up, scale, 40));
            let tops: Vec<Option<f64>> = xs.iter().map(|&x| fine(&cols, x, col_edge(x))).collect();
            if tops.iter().all(Option::is_none) {
                return Ok(Extent { dim, up: word_up, finite: false, order: text, bound: Vec::new(), no_bound: None, attained: Tri::Out, extremal: Extremal::None, range: Some(range), upper: Vec::new(), unsure: false, note: None });
            }
            let rights: Vec<Option<f64>> = ys.iter().map(|&y| fine(&rows, y, row_edge(y))).collect();
            // 1 つの座標の最大（最小）: 粗い列の最良から、となりの列の間を黄金分割で詰める
            // 最後に、見つけた所の端を二分法で詰める
            let refine = |vals: &[Option<f64>], at: &[f64], h: f64, edge: &dyn Fn(f64) -> Option<f64>, ind: &Indicator| -> f64 {
                let score = |v: Option<f64>| v.map_or(f64::NEG_INFINITY, |v| sign * v);
                let (k, best) = vals.iter().enumerate().map(|(k, v)| (k, score(*v))).fold((0, f64::NEG_INFINITY), |acc, (k, v)| if v > acc.1 { (k, v) } else { acc });
                if !best.is_finite() {
                    return sign * best;
                }
                let lo = at[k] - h;
                let hi = at[k] + h;
                let (t, v) = golden(&|t| score(edge(t)), lo, hi, (at[k], best));
                sharpen(&|b| ind.test(&[t], &[b]), sign * v, up, scale)
            };
            let by = refine(&tops, &xs, hx, &col_edge, &cols);
            let bx = refine(&rights, &ys, hy, &row_edge, &rows);
            let bound = vec![snap(bx), snap(by)];
            let attained = if bound.iter().all(|v| v.is_finite()) { cols.test(&bound[..1], &bound[1..]) } else { Tri::Out };
            let extremal = match attained {
                Tri::In => Extremal::Points(vec![bound.clone()]),
                Tri::Edge => Extremal::Unknown,
                Tri::Out => front(&xs, &tops, &ys, &rights, up, hx.max(hy)),
            };
            Ok(Extent { dim, up: word_up, finite: false, order: text, bound, no_bound: None, attained, extremal, range: Some(range), upper: Vec::new(), unsure: false, note: None })
        }
        k => Err(format!("{k} 個の成分の点の集合の上限・極大元は、まだ調べられません（実数か平面の集合にしてください）")),
    }
}

/// パレート前線: 右の列から左へ「それより右の列の上の端の最大」を持ち、それを超える列の上の端を極大元にする（下の側は左から、下の端の最小）。
/// 行でも同じように（上の行から「それより上の行の右の端の最大」）。急な所（円弧の端）は行の点が埋める。
/// 両方の点を x の順に並べ、となりが画素 4 つより離れていなければ線分でつなぐ。`h` は列（行）の幅
fn front(xs: &[f64], tops: &[Option<f64>], ys: &[f64], rights: &[Option<f64>], up: bool, h: f64) -> Extremal {
    let tol = 1e-9 * h * COLUMNS as f64;
    let sign = if up { 1.0 } else { -1.0 };
    // 1 方向の走査: at の並びを（上の側なら）大きいほうから見て、それまでの端の最大を超える所だけ残す
    let scan = |at: &[f64], edge: &[Option<f64>]| -> Vec<(f64, f64)> {
        let n = at.len();
        let order: Vec<usize> = if up { (0..n).rev().collect() } else { (0..n).collect() };
        let mut best = f64::NEG_INFINITY;
        let mut out = Vec::new();
        for j in order {
            let Some(t) = edge[j] else { continue };
            let v = sign * t;
            if v > best + tol && t.is_finite() {
                out.push((at[j], t));
            }
            best = best.max(v);
        }
        out
    };
    let mut pts: Vec<[f64; 2]> = scan(xs, tops).into_iter().map(|(x, y)| [x, y]).collect();
    pts.extend(scan(ys, rights).into_iter().map(|(y, x)| [x, y]));
    if pts.is_empty() {
        return Extremal::None;
    }
    // x の順（同じ x なら y の大きい順。上の側の前線は右下がり）
    pts.sort_by(|a, b| a[0].total_cmp(&b[0]).then(b[1].total_cmp(&a[1])));
    pts.dedup_by(|a, b| (a[0] - b[0]).abs() <= tol && (a[1] - b[1]).abs() <= tol);
    let mut curves: Vec<Vec<[f64; 2]>> = Vec::new();
    for p in pts {
        match curves.last_mut() {
            Some(c) if c.last().is_some_and(|q| (p[0] - q[0]).hypot(p[1] - q[1]) <= 4.0 * h) => c.push(p),
            _ => curves.push(vec![p]),
        }
    }
    Extremal::Curves(curves)
}

/// 値の演算 `@supof(S)` など（展開の段から。`args` は [集合, 関係（文字列）か成分の番号]）。上限・下限は数（平面は点）、
/// 最大・最小が無ければ誤り。成分の番号を付けたもの（ub(S) の所属の中）は、その成分（上に有界でなければ ±∞、空なら ∓∞）
pub fn value(op: &str, args: &[Expr], params: &Params) -> Result<Expr, String> {
    let lookup = crate::expand::set_def;
    let Some(Expr::Cond(f)) = args.first() else { return Err(format!("@{op} の引数には集合を書いてください")) };
    let Formula::Set(s) = &**f else { return Err(format!("@{op} の引数には集合を書いてください")) };
    let (rel, comp) = match args.get(1) {
        Some(Expr::Text(r)) => (Some(r.as_str()), None),
        Some(Expr::Num(k)) => (None, Some(*k as usize)),
        _ => (None, None),
    };
    note_used_params(s, rel, params);
    // 成分の番号を付けたもの（ub(S) の所属）は、向きを member が決めた実数の ≤
    let order = if comp.is_some() { Order::Natural { flip: false } } else { order_of(rel, &lookup)? };
    let up = matches!(op, "supof" | "maxof");
    let e = analyze(s, &order, params, up, None)?;
    if let Some(n) = &e.note {
        crate::expand::add_note(n);
        // 初めの項・探した点から決めた値は、片側だけ確か
        if !n.contains(crate::views::supremum::ends::SURE) {
            crate::claim::doubt::mark(crate::claim::doubt::Side::of(up), crate::claim::doubt::SEARCHED);
        }
    }
    if let Some(k) = comp {
        // ub(S) の所属の中の成分（空なら全部が上界、上に有界でなければ上界は無い）
        if let Some(why) = &e.no_bound {
            return Err(format!("{}: {why}", set_name(s)));
        }
        let v = if e.bound.is_empty() { if up { f64::NEG_INFINITY } else { f64::INFINITY } } else { e.bound.get(k).copied().unwrap_or(f64::NAN) };
        return Ok(Expr::Num(v));
    }
    let name = set_name(s);
    let word = match op {
        "supof" => "sup",
        "infof" => "inf",
        "maxof" => "max",
        _ => "min",
    };
    let point = |v: &[f64]| tuple(v.iter().map(|x| Expr::Num(*x)).collect());
    if e.bound.is_empty() && e.no_bound.is_none() {
        return Err(format!("{word} {name} は無い（範囲の中に {name} の点が見つかりません）"));
    }
    match op {
        "supof" | "infof" => {
            if let Some(why) = &e.no_bound {
                return Err(format!("{word} {name} は無い（{why}）"));
            }
            if e.unsure {
                return Err(format!("{word} {name} は{}", undecided("少なくとも ")));
            }
            if !e.bounded() {
                return Err(format!("{word} {name} は無い（{name} は{}に有界でありません）", if up { "上" } else { "下" }));
            }
            Ok(point(&e.bound))
        }
        _ => match e.greatest() {
            Some(v) => Ok(point(v)),
            None => Err(format!("{word} {name} は{}", max_words(&e, &name).1)),
        },
    }
}

/// 値の行・集合の行で、集合の定義に出てくるパラメータを「使った」に数える（数に書き換えるので、式に残らない）
fn note_used_params(s: &SetE, rel: Option<&str>, params: &Params) {
    let mut text = format!("{s:?}|{rel:?}");
    let mut names: Vec<String> = Vec::new();
    collect_names(s, &mut names, 0);
    if let Some(r) = rel {
        names.push(r.to_string());
    }
    names.push("≼".into());
    names.push("≽".into());
    for n in &names {
        if let Some(d) = crate::expand::set_def(n) {
            text.push_str(&format!("|{d:?}"));
        }
    }
    let used: Vec<String> = params.keys().filter(|n| text.contains(&format!("Var({n:?})"))).cloned().collect();
    crate::expand::note_params(&used);
}

fn collect_names(s: &SetE, out: &mut Vec<String>, depth: usize) {
    if depth > 8 {
        return;
    }
    let mut go = |t: &SetE| collect_names(t, out, depth + 1);
    match s {
        SetE::Named(n) => {
            if let Some(d) = crate::expand::set_def(n) {
                collect_names(&d, out, depth + 1);
            }
            out.push(n.clone());
        }
        SetE::Product(parts) => parts.iter().for_each(go),
        SetE::Union(a, b) | SetE::Inter(a, b) | SetE::Diff(a, b) | SetE::SymDiff(a, b) | SetE::Compose(a, b) => {
            go(a);
            go(b);
        }
        SetE::Complement(a) | SetE::Boundary(a) | SetE::Closure(a) | SetE::Interior(a) | SetE::Exterior(a) | SetE::Inverse(a) | SetE::Order(_, a, _) => go(a),
        _ => {}
    }
}

/// 数の文字（有効数字 6 桁ほど。整数はそのまま。負は −）
pub fn fmt(v: f64) -> String {
    if v.is_infinite() {
        return if v > 0.0 { "∞".into() } else { "−∞".into() };
    }
    if v == v.round() && v.abs() < 1e15 {
        return format!("{}", v as i64).replace('-', "−");
    }
    let s = format!("{:.6}", v);
    let s = s.trim_end_matches('0').trim_end_matches('.');
    if s == "-0" { "0".into() } else { s.replace('-', "−") }
}

/// 値の文の「= 1」・「≈ 1.414214」（書いた桁で終わらない値は ≈）
fn equals(v: &[f64]) -> String {
    let whole = v.iter().all(|x| !x.is_finite() || fmt(*x).replace('−', "-").parse::<f64>().is_ok_and(|d| (d - x).abs() <= 1e-15 * x.abs()));
    format!("{} {}", if whole { "=" } else { "≈" }, fmt_point(v))
}

/// 点の文字（1 成分なら数）
pub fn fmt_point(v: &[f64]) -> String {
    if v.len() == 1 { fmt(v[0]) } else { format!("({})", v.iter().map(|x| fmt(*x)).collect::<Vec<_>>().join(", ")) }
}

/// 最大（最小）の文と、無いときの言い方（「は無い」など）
fn max_words(e: &Extent, name: &str) -> (String, String) {
    let word = if e.up { "max" } else { "min" };
    let bword = if e.up { "sup" } else { "inf" };
    match e.greatest() {
        _ if e.unsure && LATE.get() => (format!("{word} {name} も決められません"), undecided("あれば、少なくとも ")),
        _ if e.unsure => (format!("{word} {name} は決められません"), undecided("")),
        Some(v) => (format!("{word} {name} {}", equals(v)), String::new()),
        None if e.attained == Tri::Edge && LATE.get() => (
            format!("{word} {name} は、時間の中で判定できませんでした"),
            format!("時間の中で判定できませんでした（{bword} {name} {} が {name} に入るかを、調べ切れていません）", equals(&e.bound)),
        ),
        None if e.attained == Tri::Edge => (
            format!("{word} {name} は判定できません（{bword} {name} が {name} の境目にあります）"),
            format!("判定できません（{bword} {name} {} が {name} の境目にあります）", equals(&e.bound)),
        ),
        None if e.bounded() => (format!("{word} {name} は無い"), format!("無い（{bword} {name} {} は {name} に入りません）", equals(&e.bound))),
        None => (format!("{word} {name} は無い"), "無い".into()),
    }
}

/// 上の端・下の端が決まらなかったわけ
fn undecided(head: &str) -> String {
    if LATE.get() { format!("、時間の中で決められませんでした{}", at_least(head)) } else { "決められません（調べた範囲の端まで続きます）".into() }
}

/// 情報の行の文（行の説明の後ろ）: 「sup S = (1, 1) · max S は無い · 極大元は曲線（無限個）· 最大元は無い」
pub fn summary(e: &Extent, name: &str) -> String {
    let bword = if e.up { "sup" } else { "inf" };
    let mut parts = Vec::new();
    if e.bound.is_empty() && e.no_bound.is_none() {
        parts.push(format!("{name} の点が範囲の中に見つかりません"));
        return parts.join(" · ");
    }
    parts.push(match &e.no_bound {
        Some(why) => format!("{bword} {name} は無い（{why}）"),
        // 番号で並べた集合で、調べた個数を注に書いたもの
        None if e.unsure && e.note.is_some() && e.range.is_none() => format!("{bword} {name} は決められません"),
        None if e.unsure && LATE.get() => format!("{bword} {name} は、時間の中で決められませんでした{}", at_least("少なくとも ")),
        None if e.unsure => format!("{bword} {name} は決められません（調べた範囲の端まで続く）"),
        None if e.bounded() => format!("{bword} {name} {}", equals(&e.bound)),
        None => format!("{bword} {name} は無い（{}に有界でない）", if e.up { "上" } else { "下" }),
    });
    parts.push(max_words(e, name).0);
    let (ext, top) = if e.up { ("極大元", "最大元") } else { ("極小元", "最小元") };
    match (&e.extremal, e.greatest()) {
        (Extremal::Points(p), Some(_)) if p.len() == 1 => parts.push(format!("{ext} 1 つ = {top}")),
        (Extremal::Points(p), _) => {
            let mut list: Vec<String> = p.iter().take(LISTED).map(|q| fmt_point(q)).collect();
            if p.len() > LISTED {
                list.push(format!("ほか {} 個", p.len() - LISTED));
            }
            parts.push(if p.is_empty() { format!("{ext}は無い") } else { format!("{ext} {}", list.join(", ")) });
            if e.greatest().is_none() {
                parts.push(format!("{top}は無い"));
            }
        }
        (Extremal::Curves(_), _) => {
            parts.push(format!("{ext}は曲線（無限個）"));
            parts.push(format!("{top}は無い"));
        }
        (Extremal::None, _) => {
            parts.push(format!("{ext}は無い"));
            parts.push(format!("{top}は無い"));
        }
        (Extremal::Unknown, _) => {
            parts.push(format!("{ext}は判定できません"));
            parts.push(format!("{top}は判定できません"));
        }
    }
    parts.join(" · ")
}

/// 順序の行（[`line_of`]）
#[derive(Debug, Clone, PartialEq)]
pub enum Line {
    /// 集合 ub(S)・lb(S)・maximal(S)・minimal(S)
    Set(OrderOp, SetE, Option<String>),
    /// 値 sup S・inf S・max S・min S（`@supof` などの名前）
    Value(String, SetE, Option<String>),
}

/// 行（定義の行 `N = …` なら右辺）が順序の行だけなら、その形と、定義の行なら名前
pub fn line_of(source: &str) -> Option<(Line, Option<String>)> {
    if !["@ub", "@lb", "@maximal", "@minimal", "@supof", "@infof", "@maxof", "@minof"].iter().any(|n| source.contains(n)) {
        return None;
    }
    let names = crate::expand::names();
    let read = |src: &str| -> Option<Line> {
        if let Ok(Formula::Set(SetE::Order(op, s, r))) = crate::parser::parse_formula(src, &names) {
            return Some(Line::Set(op, *s, r));
        }
        let chains = crate::parser::parse_system_with(src, &names).ok()?;
        let [c] = chains.as_slice() else { return None };
        match (c.rels.as_slice(), c.exprs.as_slice()) {
            ([], [Expr::Op { op, args }]) if crate::parser::ORDER_VALUES.contains(&op.as_str()) => {
                let Some(Expr::Cond(f)) = args.first() else { return None };
                let Formula::Set(s) = &**f else { return None };
                let rel = match args.get(1) {
                    Some(Expr::Text(r)) => Some(r.clone()),
                    _ => None,
                };
                Some(Line::Value(op.clone(), s.clone(), rel))
            }
            _ => None,
        }
    };
    if let Some(l) = read(source) {
        return Some((l, None));
    }
    let (lhs, rhs) = source.split_once('=')?;
    let name = crate::expand::set_def_name(lhs);
    if !(crate::expand::definable(&name) && name.starts_with(char::is_alphabetic) && name.chars().all(|c| c.is_alphanumeric() || c == '_')) {
        return None;
    }
    read(rhs).map(|l| (l, Some(name)))
}

/// 行の説明の頭（何を描いたか）
pub fn head(line: &Line, name: &str, order: &str) -> String {
    let what = match line {
        Line::Set(OrderOp::Ub, ..) => format!("上界の集合 ub({name})"),
        Line::Set(OrderOp::Lb, ..) => format!("下界の集合 lb({name})"),
        Line::Set(OrderOp::Maximal, ..) => format!("極大元 maximal({name})"),
        Line::Set(OrderOp::Minimal, ..) => format!("極小元 minimal({name})"),
        Line::Value(op, ..) => match op.as_str() {
            "supof" => format!("上限 sup {name}"),
            "infof" => format!("下限 inf {name}"),
            "maxof" => format!("最大 max {name}"),
            _ => format!("最小 min {name}"),
        },
    };
    format!("{what}（{order}）")
}

/// 順序の行を調べる（説明の文と、描く点・線）。`params` はパラメータの値
pub fn line_extent(line: &Line, params: &Params) -> Result<(Extent, String), String> {
    let lookup = crate::expand::set_def;
    let (s, rel, up) = match line {
        Line::Set(op, s, r) => (s, r.as_deref(), op.upward()),
        Line::Value(op, s, r) => (s, r.as_deref(), matches!(op.as_str(), "supof" | "maxof")),
    };
    note_used_params(s, rel, params);
    let order = order_of(rel, &lookup)?;
    let e = analyze(s, &order, params, up, None)?;
    if let Some(n) = &e.note {
        crate::expand::add_note(n);
    }
    let name = set_name(s);
    let mut text = format!("{} · {}", head(line, &name, &e.order), summary(&e, &name));
    // 小数で終わらない値が正確に分かれば、「= √2 ≈ 1.414214」（文書 33 の TI13）
    let plain = equals(&e.bound);
    if e.bounded() && plain.starts_with('≈') {
        let words = |v: Vec<Num>| v.iter().map(crate::views::set_size::exact_text).collect::<Option<Vec<_>>>();
        if let Some(exact) = exact_bounds(s, &order, &e, params).and_then(words) {
            let exact = if exact.len() == 1 { exact[0].clone() } else { format!("({})", exact.join(", ")) };
            text = text.replace(&plain, &format!("= {exact} {plain}"));
        }
    }
    Ok((e, text))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn snapping_and_numbers() {
        assert_eq!(snap(1.0 - 1e-13), 1.0);
        assert_eq!(snap(0.5 + 3e-12), 0.5);
        assert_eq!(snap(0.123456789), 0.123456789);
        assert_eq!(fmt(-1.5), "−1.5");
        assert_eq!(fmt(2.0), "2");
        assert_eq!(fmt_point(&[1.0, 1.0]), "(1, 1)");
    }

    #[test]
    fn pareto_front_of_columns() {
        // 上の端が右へ下がる列は全部が極大元、平らな列は右の端だけ
        let xs = [0.0, 1.0, 2.0, 3.0];
        let none = [None; 4];
        let down = [Some(3.0), Some(2.0), Some(1.0), Some(0.0)];
        assert!(matches!(front(&xs, &down, &xs, &none, true, 1.0), Extremal::Curves(c) if c.len() == 1 && c[0].len() == 4));
        let flat = [Some(1.0), Some(1.0), Some(1.0), None];
        assert!(matches!(front(&xs, &flat, &xs, &none, true, 1.0), Extremal::Curves(c) if c == vec![vec![[2.0, 1.0]]]));
    }
}

/// 2 進の小数 v を、ちょうどの分数 m/2ᵏ で書いた式（判定は、桁の長い小数を丸めた値と見るため）
pub(crate) fn dyadic(v: f64) -> Expr {
    let mut k = 1.0;
    while (v * k).fract() != 0.0 && k < 1e300 {
        k *= 2.0;
    }
    if k == 1.0 || !(v * k).is_finite() { Expr::Num(v) } else { Expr::Bin(crate::parser::BinOp::Div, Box::new(Expr::Num(v * k)), Box::new(Expr::Num(k))) }
}
