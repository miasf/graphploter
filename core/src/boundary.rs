//! 集合の境界（文書 11 `docs/plan-set-boundary.md`）の土台。BD1: 所属の式と点の型。
//!
//! 集合 V を、原子（1 本の式 g。左辺 − 右辺）と、原子についての条件（g < 0・g ≤ 0・g = 0・g ≠ 0）の
//! 「かつ」「または」のまま持つ（[`SetScene`]。1 本の不等式にまとめた式は塗りにだけ使う）。
//! 候補の線（面）の上の点 p（法線 n）で、すぐ隣の両側と点の上の 3 つの所属
//! $t(p) = (V(p - \delta n), V(p), V(p + \delta n))$ を調べ（[`Triple`]）、線の種類（[`EdgeKind`]）・
//! 境界・閉包・内部・外部（2.2 の表）・内点か境界点か外点か（[`Place`]）を、全部この 3 つ組の上の計算で決める。
//!
//! 決まり（2.2・2.4）:
//! - 原子の値が定義されない点（NaN・無限大・虚数）では、その原子の条件は全部「成り立たない」
//! - 側の点（p ± δn）は、どの候補の上にも無い点として、原子の符号をふつうに計算する。ただし 2D の線と境界の上の積分（[`SetScene::triples`]）では、
//!   点の上で 0 でなく定義される、候補でない原子は、側の点でも点の上の値を使う（δ → 0 の極限。角の δ ほど先の偽の縁を作らない。#371）
//! - 点の上は、候補を作った原子を計算せずに「ちょうど 0」とし、ほかの原子は、値が許し ε（その原子の、表示範囲での
//!   |g| の最大の 10⁻⁶ 倍。`lib.rs` の `strict_margin` と同じ）より 0 に近ければ「ちょうど 0」とする。
//!   「ちょうど 0」は、値を 0 に置き換えるのと同じ（< は偽、≤・= は真、≠ は偽）。ただし 2D の線の上の点（[`SetScene::triples`]）では、
//!   線を横切る原子は ε で 0 にせず本当の値を使う（線分の種類の見本の点なので。交わる 1 点のまわりの ε の帯を短い線にしない。#373）
//! - 型が「薄い部分」(0,1,0) か「切れ目」(1,0,1) になったら、δ を 1/100 にして 2 回まで調べ直す（δ より薄い領域を飛び越えない）

use crate::eval::{Params, Program};
use crate::logic::{SetLookup, MAX_CLAUSES};
use crate::mesh::Domain;
use crate::parser::{BinOp, Expr, Formula};

pub mod accumulation;
pub mod components;
pub mod faces;
pub mod integral;
pub(crate) mod outline;
pub mod probe;
pub use components::{components_2d, Components};
pub use faces::FaceTyping;
pub use integral::{boundary_parts, BoundaryParts, Piece};
pub(crate) use outline::chain;
pub use outline::{atom_values_at, outline_2d, shortest, snap_between, Outline2d};
pub use probe::{probe, probe_3d, Probe};

/// 原子の条件の関係（`logic::Op` と同じ。`>`・`≥` は [`Lit::flip`] で向きを持つ）
pub type Rel = crate::logic::Op;

/// 許し ε の倍率（表示範囲での |g| の最大に掛ける）
const TOLERANCE: f64 = 1e-6;

/// 表示範囲の点での値 `v` の大きさ: |v| の最大。ただし真ん中の大きさの 1,000 倍まで
/// （指数関数の入った式の最大は、端の 1 点だけで何桁も大きくなる。それで許しを決めると、値の小さい側がどこも「ちょうど 0」になる）
pub(crate) fn usual_size(v: &[f64]) -> f64 {
    let mut size: Vec<f64> = v.iter().map(|x| x.abs()).filter(|x| x.is_finite() && *x > 0.0).collect();
    if size.is_empty() {
        return 0.0;
    }
    size.sort_unstable_by(f64::total_cmp);
    size[size.len() - 1].min(1e3 * size[size.len() / 2])
}
/// 型が「薄い部分」「切れ目」のときに δ を縮める倍率と回数（2.4）
const SHRINK: f64 = 1e-2;
const RETRIES: usize = 2;
/// 特別な点のまわりを調べる方向の数（2.3）
pub const RING: usize = 16;
/// 点を調べる（PT1）: 候補の線（BD2 の線・印）までの距離がこの倍率 × 対角線より近ければ、候補の上の点として型で決める
pub const PROBE_NEAR: f64 = 1e-6;
/// 側の点で符号を固めない原子の、勾配と候補の法線の向きの余弦（これ以上なら同じ線・接する線として、側の点で計算する。#371）
const PARALLEL: f64 = 0.999;
/// 勾配が法線とほぼ平行な原子が、候補の線に接するだけか（同じ線を別の式で書いたものでないか）を見るとき、線に沿って動かす長さ（対角線に掛ける。#374）
const TOUCH_REACH: f64 = 1e-2;

/// 原子 g（左辺 − 右辺）。変数は表示中の座標
#[derive(Debug, Clone)]
pub struct Atom {
    pub g: Program,
    /// 式（`from_formula`・`from_lits` で作ったとき。`from_cuts`・`from_system` では無い）。2D の領域の行（`equation.rs` の `with_scene`）では、
    /// `g` と同じ表示中の 3 つの座標の式（回転・座標系の名前を入れた後。注目する点の記号微分に使う。文書 15 の PI5）
    pub expr: Option<Expr>,
}

/// 原子についての条件 s·g ⋚ 0（s は `flip` なら −1）
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Lit {
    pub atom: usize,
    pub rel: Rel,
    pub flip: bool,
}

impl Lit {
    /// 否定（¬(s g < 0) は (−s) g ≤ 0、¬(s g ≤ 0) は (−s) g < 0、= ↔ ≠）。
    /// 原子が定義されない点では、否定も「成り立たない」（`logic::clauses` の否定と同じ）
    pub fn negate(self) -> Lit {
        match self.rel {
            Rel::Lt => Lit { rel: Rel::Le, flip: !self.flip, ..self },
            Rel::Le => Lit { rel: Rel::Lt, flip: !self.flip, ..self },
            Rel::Eq => Lit { rel: Rel::Ne, ..self },
            Rel::Ne => Lit { rel: Rel::Eq, ..self },
        }
    }

    /// 原子の値 v での真偽（v が有限でなければ偽。v = 0 は「ちょうど 0」）
    #[inline]
    fn holds(self, v: f64) -> bool {
        if !v.is_finite() {
            return false;
        }
        let v = if self.flip { -v } else { v };
        match self.rel {
            Rel::Lt => v < 0.0,
            Rel::Le => v <= 0.0,
            Rel::Eq => v == 0.0,
            Rel::Ne => v != 0.0,
        }
    }
}

/// 所属の式の木。入れ子の演算は、3 つ組の上の計算（2.2）
#[derive(Debug, Clone)]
pub enum Node {
    /// 「かつ」のかたまりの「または」（`logic::clauses` の結果。空の並びは偽、空のかたまりは真）
    Dnf(Vec<Vec<Lit>>),
    Not(Box<Node>),
    And(Vec<Node>),
    Or(Vec<Node>),
    Closure(Box<Node>),
    Interior(Box<Node>),
    Boundary(Box<Node>),
    Exterior(Box<Node>),
}

/// 集合（所属の式）
#[derive(Debug, Clone)]
pub struct SetScene {
    /// 座標の数（1〜3）
    pub dims: usize,
    /// 原子。同じ式・符号だけ違う式は 1 つにまとめる（条件の向きは [`Lit::flip`]）
    pub atoms: Vec<Atom>,
    pub root: Node,
    /// 全部のかたまりに共通の等式の原子（2.6 の相対位相。無ければ空）
    pub relative: Vec<usize>,
    /// 原子ごとの許し ε（[`SetScene::set_view`] で決める。決める前は 0）
    pub eps: Vec<f64>,
    /// 表示範囲の対角線の長さ（勾配の差分の幅に使う。決める前は 1）
    pub size: f64,
    /// 原子ごとの、段差の線のちょうど上の点で計算する式（[`Program::nudged`]。段差の無い原子は `None`。[`SetScene::set_view`] で作る。#386）
    pub nudged: Vec<Option<Program>>,
}

/// 3 つの所属 (V(p − δn), V(p), V(p + δn))
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Triple {
    pub minus: bool,
    pub on: bool,
    pub plus: bool,
}

/// 線（面）の種類（2.2 の表）
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EdgeKind {
    /// 境界でない（(1,1,1)・(0,0,0)）
    None,
    /// 含む縁（両側が違い、点の上が V）。実線
    Closed,
    /// 含まない縁（両側が違い、点の上が V でない）。破線
    Open,
    /// 切れ目 (1,0,1)。V から抜かれた線
    Crack,
    /// 薄い部分 (0,1,0)。内部の無い線
    Thin,
}

/// 候補の線（面）がどこから来たか（2.2 の ①〜③）
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Cand {
    /// 原子 k の零点（①）。点の上では原子 k を計算せずに「ちょうど 0」とする
    Zero(usize),
    /// 原子 k が 0 を通らずに符号を変える所（② 極・段差）か、定義域の縁（③）。点の上も原子 k の値をそのまま使う
    /// （1/x の x = 0 は定義されないので偽、√x の x = 0 は √0 = 0）。点は飛ぶ所のちょうど上にあること
    /// （BD2 の `outline_2d` は、飛ぶ所を挟んで二分法で詰め、いちばん短い小数の点に寄せる。[`outline::snap_jumps`]）
    Jump(usize),
    /// 原子 k の極（値が限りなく大きくなる所。`mesh::jump_curve_2d` の極の線）。点の上では原子 k は定義されない（条件は全部偽）。
    /// 浮動小数点では極のちょうど上に点を置けない（tan の π/2 は有限の大きな値）ので、計算せずに決める（BD2）
    Pole(usize),
}

/// 特別な点（孤立した零点・候補の交点・候補の端）の型（2.3）
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PointType {
    /// 中心の所属（その点で 0 になる原子は全部「ちょうど 0」として）
    pub center: bool,
    /// まわり 16 方向（半径 δ）の所属
    pub ring: [bool; RING],
    /// その点に来ている候補の線の型
    pub lines: Vec<Triple>,
}

/// 内点・境界点・外点
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Place {
    Interior,
    Boundary,
    Exterior,
}

/// 真偽の並びが、全部真なら内点、全部偽なら外点、混ざれば境界点
fn place_of(bits: impl Iterator<Item = bool>) -> Place {
    let (mut any, mut every) = (false, true);
    for b in bits {
        any |= b;
        every &= b;
    }
    if every {
        Place::Interior
    } else if any {
        Place::Boundary
    } else {
        Place::Exterior
    }
}

impl std::fmt::Display for Triple {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        write!(f, "({},{},{})", self.minus as u8, self.on as u8, self.plus as u8)
    }
}

impl std::ops::Not for Triple {
    type Output = Triple;
    fn not(self) -> Triple {
        Triple { minus: !self.minus, on: !self.on, plus: !self.plus }
    }
}

impl std::ops::BitAnd for Triple {
    type Output = Triple;
    fn bitand(self, o: Triple) -> Triple {
        Triple { minus: self.minus && o.minus, on: self.on && o.on, plus: self.plus && o.plus }
    }
}

impl std::ops::BitOr for Triple {
    type Output = Triple;
    fn bitor(self, o: Triple) -> Triple {
        Triple { minus: self.minus || o.minus, on: self.on || o.on, plus: self.plus || o.plus }
    }
}

impl Triple {
    pub const EMPTY: Triple = Triple { minus: false, on: false, plus: false };
    pub const FULL: Triple = Triple { minus: true, on: true, plus: true };

    pub fn new(minus: bool, on: bool, plus: bool) -> Triple {
        Triple { minus, on, plus }
    }

    /// 2.2 の表の名前
    pub fn kind(self) -> EdgeKind {
        match (self.minus, self.on, self.plus) {
            (a, b, c) if a != c => {
                if b {
                    EdgeKind::Closed
                } else {
                    EdgeKind::Open
                }
            }
            (true, false, true) => EdgeKind::Crack,
            (false, true, false) => EdgeKind::Thin,
            _ => EdgeKind::None,
        }
    }

    /// 候補の上の点: (1,1,1) なら内点、(0,0,0) なら外点、ほかは境界点
    pub fn place(self) -> Place {
        place_of([self.minus, self.on, self.plus].into_iter())
    }

    /// 閉包 (a, a ∨ b ∨ c, c)
    pub fn closure(self) -> Triple {
        let Triple { minus: a, on: b, plus: c } = self;
        Triple { minus: a, on: a || b || c, plus: c }
    }

    /// 内部 (a, a ∧ b ∧ c, c)
    pub fn interior(self) -> Triple {
        let Triple { minus: a, on: b, plus: c } = self;
        Triple { minus: a, on: a && b && c, plus: c }
    }

    /// 境界 (0, (a ∨ b ∨ c) ∧ ¬(a ∧ b ∧ c), 0)
    pub fn boundary(self) -> Triple {
        let Triple { minus: a, on: b, plus: c } = self;
        Triple { minus: false, on: (a || b || c) && !(a && b && c), plus: false }
    }

    /// 外部 (¬a, ¬a ∧ ¬b ∧ ¬c, ¬c)
    pub fn exterior(self) -> Triple {
        let Triple { minus: a, on: b, plus: c } = self;
        Triple { minus: !a, on: !a && !b && !c, plus: !c }
    }

    /// 両側が同じで、点の上だけ違う（薄い部分・切れ目）。δ より薄い領域を飛び越えたかもしれない
    fn unsure(self) -> bool {
        self.minus == self.plus && self.on != self.minus
    }
}

impl PointType {
    /// 中心・まわり・来ている線（両側と上）が全部 V なら内点、全部 V でなければ外点、ほかは境界点
    pub fn place(&self) -> Place {
        let lines = self.lines.iter().flat_map(|t| [t.minus, t.on, t.plus]);
        place_of(std::iter::once(self.center).chain(self.ring.iter().copied()).chain(lines))
    }
}

/// 0 の数か
fn is_zero(e: &Expr) -> bool {
    matches!(e, Expr::Num(v) if *v == 0.0)
}

/// 原子の鍵 (p, q)（g = p − q）と向き。0 − q は q − 0 の逆向き、(−a) − 0 は a − 0 の逆向きにそろえる
fn canonical(p: Expr, q: Expr) -> (Expr, Expr, bool) {
    let (mut p, q, mut flip) = if is_zero(&p) && !is_zero(&q) { (q, p, true) } else { (p, q, false) };
    if is_zero(&q) {
        while let Expr::Neg(a) = p {
            p = *a;
            flip = !flip;
        }
    }
    (p, q, flip)
}

/// 原子の表（[`SetScene::from_topo`]）。構文木が同じ・符号だけ違う原子は 1 つにまとめる
struct AtomTable<'a> {
    keys: Vec<(Expr, Expr)>,
    atoms: Vec<Atom>,
    compile: &'a dyn Fn(&Expr) -> Result<Program, String>,
}

impl AtomTable<'_> {
    fn lit(&mut self, l: &crate::logic::Lit) -> Result<Lit, String> {
        let (p, q, flip) = canonical(l.l.clone(), l.r.clone());
        let found = self
            .keys
            .iter()
            .position(|(a, b)| *a == p && *b == q)
            .map(|k| (k, flip))
            .or_else(|| self.keys.iter().position(|(a, b)| *a == q && *b == p).map(|k| (k, !flip)));
        let (atom, flip) = match found {
            Some(found) => found,
            None => {
                let expr = if is_zero(&q) { p.clone() } else { Expr::Bin(BinOp::Sub, Box::new(p.clone()), Box::new(q.clone())) };
                let g = (self.compile)(&expr)?;
                self.keys.push((p, q));
                self.atoms.push(Atom { g, expr: Some(expr) });
                (self.atoms.len() - 1, flip)
            }
        };
        Ok(Lit { atom, rel: l.op, flip })
    }
}

/// 全部のかたまりに共通の等式の原子
fn common_equalities(dnf: &[Vec<Lit>]) -> Vec<usize> {
    let Some(first) = dnf.first() else { return Vec::new() };
    let mut out: Vec<usize> = first.iter().filter(|l| l.rel == Rel::Eq).map(|l| l.atom).collect();
    out.sort_unstable();
    out.dedup();
    out.retain(|&a| dnf.iter().all(|c| c.iter().any(|l| l.atom == a && l.rel == Rel::Eq)));
    out
}

/// かたまりの数が上限を超えた（[`fill`] の中だけ。外へは [`SetScene::fill_clauses`] が数の目安を付けた文にする）
struct TooMany;

/// 同じ原子の 2 つの条件が同時には成り立たないか（g = 0 と g ≠ 0・±g < 0、s g < 0 と −s g ≤ 0・−s g < 0。文書 23 の D12。
/// 刈り込みで答えの集合を変えないために、同じ原子だけを見る。数と比べる別の原子どうしは `logic::clauses` が刈り込み済み）
fn contradicts(p: Lit, q: Lit) -> bool {
    if p.atom != q.atom {
        return false;
    }
    match (p.rel, q.rel) {
        (Rel::Eq, Rel::Ne) | (Rel::Ne, Rel::Eq) | (Rel::Eq, Rel::Lt) | (Rel::Lt, Rel::Eq) => true,
        (Rel::Lt, Rel::Lt) | (Rel::Lt, Rel::Le) | (Rel::Le, Rel::Lt) => p.flip != q.flip,
        _ => false,
    }
}

/// かたまりの並びに足す（矛盾するかたまりは捨て、同じかたまりは 1 つにする）
fn push_clause(out: &mut Vec<Vec<Lit>>, a: &[Lit], b: &[Lit]) {
    let mut c = a.to_vec();
    for &l in b {
        if c.iter().any(|&m| contradicts(m, l)) {
            return;
        }
        if !c.contains(&l) {
            c.push(l);
        }
    }
    if !out.iter().any(|d| d.len() == c.len() && c.iter().all(|l| d.contains(l))) {
        out.push(c);
    }
}

/// 選言標準形の「かつ」（かたまりの組み合わせ）
fn product(parts: Vec<Vec<Vec<Lit>>>, cap: usize) -> Result<Vec<Vec<Lit>>, TooMany> {
    // 全部が矛盾したときに残す、刈り込む前の初めのかたまり（空集合の式として今までどおり。`logic::clauses` と同じ）
    let first: Option<Vec<Lit>> = parts.iter().map(|d| d.first().cloned()).collect::<Option<Vec<_>>>().map(|cs| cs.concat());
    let mut acc: Vec<Vec<Lit>> = vec![Vec::new()];
    for d in parts {
        let mut next = Vec::with_capacity(acc.len() * d.len());
        for a in &acc {
            for b in &d {
                push_clause(&mut next, a, b);
                if next.len() > cap {
                    return Err(TooMany);
                }
            }
        }
        acc = next;
    }
    if acc.is_empty() {
        acc.extend(first);
    }
    Ok(acc)
}

/// 塗る所の式（`neg` は外側に否定が奇数個あるか）。かたまりが `cap` 個を超えれば誤り
fn fill(node: &Node, neg: bool, cap: usize) -> Result<Vec<Vec<Lit>>, TooMany> {
    Ok(match node {
        Node::Dnf(cs) => {
            if neg {
                // ¬(C₁ ∨ C₂ …) = ¬C₁ ∧ ¬C₂ …、¬(l₁ ∧ l₂ …) = ¬l₁ ∨ ¬l₂ …
                product(cs.iter().map(|c| c.iter().map(|l| vec![l.negate()]).collect()).collect(), cap)?
            } else {
                cs.clone()
            }
        }
        Node::Not(n) => fill(n, !neg, cap)?,
        Node::And(v) | Node::Or(v) => {
            let parts = v.iter().map(|n| fill(n, neg, cap)).collect::<Result<Vec<_>, _>>()?;
            if matches!(node, Node::And(_)) != neg {
                product(parts, cap)?
            } else {
                let mut out: Vec<Vec<Lit>> = Vec::new();
                for c in parts.iter().flatten() {
                    push_clause(&mut out, c, &[]);
                }
                if out.len() > cap {
                    return Err(TooMany);
                }
                out
            }
        }
        Node::Closure(n) | Node::Interior(n) => fill(n, neg, cap)?,
        Node::Boundary(_) => {
            if neg {
                vec![Vec::new()]
            } else {
                Vec::new()
            }
        }
        Node::Exterior(n) => fill(n, !neg, cap)?,
    })
}

/// [`fill`] の、刈り込む前のかたまりの数（大きすぎれば飽和）
fn fill_raw(node: &Node, neg: bool) -> u64 {
    let sum = |v: &[Node], neg| v.iter().fold(0u64, |s, n| s.saturating_add(fill_raw(n, neg)));
    let prod = |v: &[Node], neg| v.iter().fold(1u64, |s, n| s.saturating_mul(fill_raw(n, neg)));
    match node {
        Node::Dnf(cs) if neg => cs.iter().fold(1u64, |s, c| s.saturating_mul(c.len() as u64)),
        Node::Dnf(cs) => cs.len() as u64,
        Node::Not(n) | Node::Exterior(n) => fill_raw(n, !neg),
        Node::And(v) if !neg => prod(v, neg),
        Node::Or(v) if neg => prod(v, neg),
        Node::And(v) | Node::Or(v) => sum(v, neg),
        Node::Closure(n) | Node::Interior(n) => fill_raw(n, neg),
        Node::Boundary(_) => u64::from(neg),
    }
}

/// どの候補の上にも無い点での所属（∂ は空、閉包・内部は中身、外部は補集合）
fn truth(node: &Node, lit: &dyn Fn(Lit) -> bool) -> bool {
    match node {
        Node::Dnf(cs) => cs.iter().any(|c| c.iter().all(|&l| lit(l))),
        Node::Not(n) => !truth(n, lit),
        Node::And(v) => v.iter().all(|n| truth(n, lit)),
        Node::Or(v) => v.iter().any(|n| truth(n, lit)),
        Node::Closure(n) | Node::Interior(n) => truth(n, lit),
        Node::Boundary(_) => false,
        Node::Exterior(n) => !truth(n, lit),
    }
}

/// 候補の上の点での 3 つ組（2.2 の表を木に沿って繰り返す）。`unsure` は、かたまり（葉）か根が薄い部分・切れ目になったか
fn triple_of(node: &Node, lit: &dyn Fn(Lit) -> Triple, unsure: &mut bool) -> Triple {
    match node {
        Node::Dnf(cs) => {
            let t = cs.iter().fold(Triple::EMPTY, |t, c| t | c.iter().fold(Triple::FULL, |a, &l| a & lit(l)));
            *unsure |= t.unsure();
            t
        }
        Node::Not(n) => !triple_of(n, lit, unsure),
        Node::And(v) => v.iter().fold(Triple::FULL, |t, n| t & triple_of(n, lit, unsure)),
        Node::Or(v) => v.iter().fold(Triple::EMPTY, |t, n| t | triple_of(n, lit, unsure)),
        Node::Closure(n) => triple_of(n, lit, unsure).closure(),
        Node::Interior(n) => triple_of(n, lit, unsure).interior(),
        Node::Boundary(n) => triple_of(n, lit, unsure).boundary(),
        Node::Exterior(n) => triple_of(n, lit, unsure).exterior(),
    }
}

/// 入れ子の演算（閉包・内部・境界・外部）を含むか（含めば、中心の所属もまわりで決まる）
fn nested(node: &Node) -> bool {
    match node {
        Node::Dnf(_) => false,
        Node::Not(n) => nested(n),
        Node::And(v) | Node::Or(v) => v.iter().any(nested),
        Node::Closure(_) | Node::Interior(_) | Node::Boundary(_) | Node::Exterior(_) => true,
    }
}

/// 特別な点での (中心, まわり)。入れ子の演算は、中の集合での点の位置（内点・境界点・外点）で中心を決め、まわりは塗る所と同じ
fn local(node: &Node, center: &dyn Fn(Lit) -> bool, ring: &dyn Fn(usize, Lit) -> bool) -> (bool, [bool; RING]) {
    let place = |c: bool, r: &[bool; RING]| place_of(std::iter::once(c).chain(r.iter().copied()));
    match node {
        Node::Dnf(cs) => {
            let holds = |f: &dyn Fn(Lit) -> bool| cs.iter().any(|c| c.iter().all(|&l| f(l)));
            (holds(center), std::array::from_fn(|k| holds(&|l| ring(k, l))))
        }
        Node::Not(n) => {
            let (c, r) = local(n, center, ring);
            (!c, r.map(|b| !b))
        }
        Node::And(v) => v.iter().fold((true, [true; RING]), |(c, r), n| {
            let (d, s) = local(n, center, ring);
            (c && d, std::array::from_fn(|k| r[k] && s[k]))
        }),
        Node::Or(v) => v.iter().fold((false, [false; RING]), |(c, r), n| {
            let (d, s) = local(n, center, ring);
            (c || d, std::array::from_fn(|k| r[k] || s[k]))
        }),
        Node::Closure(n) => {
            let (c, r) = local(n, center, ring);
            (place(c, &r) != Place::Exterior, r)
        }
        Node::Interior(n) => {
            let (c, r) = local(n, center, ring);
            (place(c, &r) == Place::Interior, r)
        }
        Node::Boundary(n) => {
            let (c, r) = local(n, center, ring);
            (place(c, &r) == Place::Boundary, [false; RING])
        }
        Node::Exterior(n) => {
            let (c, r) = local(n, center, ring);
            (place(c, &r) == Place::Exterior, r.map(|b| !b))
        }
    }
}

fn dot(a: [f64; 3], b: [f64; 3]) -> f64 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}

/// a + s b
fn axpy(a: [f64; 3], s: f64, b: [f64; 3]) -> [f64; 3] {
    [a[0] + s * b[0], a[1] + s * b[1], a[2] + s * b[2]]
}

/// v から basis（正規直交）の成分を除いて長さ 1 にする。ほとんど残らなければ None
fn reduce(v: [f64; 3], basis: &[[f64; 3]]) -> Option<[f64; 3]> {
    let len = dot(v, v).sqrt();
    let w = basis.iter().fold(v, |w, b| axpy(w, -dot(w, *b), *b));
    let n = dot(w, w).sqrt();
    (n.is_finite() && n > 1e-6 * len).then(|| [w[0] / n, w[1] / n, w[2] / n])
}

/// 正規直交にする（ほかの並びに沿う向き・計算できない向きは捨てる）
fn orthonormal(vs: &[[f64; 3]]) -> Vec<[f64; 3]> {
    let mut out = Vec::new();
    for &v in vs {
        if let Some(u) = reduce(v, &out) {
            out.push(u);
        }
    }
    out
}

/// まわり 16 方向（接する向きの正規直交の並び basis の上。1 本なら ±、2 本なら円、3 本なら球の上に散らす）。
/// 円は半分ずらす（軸・対角線の向きの候補の線の上に、まわりの点が乗らないように）
fn ring_dirs(basis: &[[f64; 3]]) -> [[f64; 3]; RING] {
    std::array::from_fn(|k| {
        let c = match basis.len() {
            0 => [0.0; 3],
            1 => [if k % 2 == 0 { 1.0 } else { -1.0 }, 0.0, 0.0],
            2 => {
                let t = std::f64::consts::TAU * (k as f64 + 0.5) / RING as f64;
                [t.cos(), t.sin(), 0.0]
            }
            _ => {
                let z = 1.0 - (2.0 * k as f64 + 1.0) / RING as f64;
                let r = (1.0 - z * z).sqrt();
                let phi = k as f64 * std::f64::consts::PI * (3.0 - 5f64.sqrt());
                [r * phi.cos(), r * phi.sin(), z]
            }
        };
        basis.iter().zip(c).fold([0.0; 3], |d, (b, s)| axpy(d, s, *b))
    })
}

impl SetScene {
    /// 論理式・集合から作る（`logic::clauses` の選言標準形）。`coords` は表示中の座標の名前（1〜3 個）。
    /// 原子は 左辺 − 右辺 を展開（`expand::expand`）して作り、構文木が同じ・符号だけ違う原子は 1 つにまとめる
    /// （1 ≤ r² と r² < 1 は同じ原子の、向きが逆の条件）
    pub fn from_formula(f: &Formula, coords: &[String], params: &Params, sets: SetLookup) -> Result<SetScene, String> {
        if coords.is_empty() || coords.len() > 3 {
            return Err(format!("集合の座標は 1〜3 個です（{} 個）", coords.len()));
        }
        let clauses = crate::logic::clauses(f, coords, sets)?;
        let mut expanded = Vec::with_capacity(clauses.len());
        for c in clauses {
            let mut out = Vec::with_capacity(c.len());
            for l in c {
                out.push(crate::logic::Lit { l: crate::expand::expand(&l.l, params)?, op: l.op, r: crate::expand::expand(&l.r, params)? });
            }
            expanded.push(out);
        }
        let vars: Vec<&str> = coords.iter().map(String::as_str).collect();
        SetScene::from_lits(&expanded, coords.len(), &|e: &Expr| Program::compile_with(e, &vars, params))
    }

    /// 展開済みの選言標準形（`logic::Lit` の左辺・右辺は `expand::expand` した式）から作る。`compile` は 左辺 − 右辺 の式を
    /// `Program` にする（`equation.rs` は、表示中の座標・回転・隠れた座標の値を入れたコンパイルを渡す。変数の並びは自由）。
    /// 構文木が同じ・符号だけ違う原子は 1 つにまとめる
    pub fn from_lits(clauses: &[Vec<crate::logic::Lit>], dims: usize, compile: &dyn Fn(&Expr) -> Result<Program, String>) -> Result<SetScene, String> {
        SetScene::from_topo(&crate::logic::Topo::Leaf(clauses.to_vec()), dims, compile)
    }

    /// 位相の演算（∂・閉包・内部・外部）を含む集合の木から作る（文書 11 の BD3）。葉は [`SetScene::from_lits`] と同じ、展開済みの選言標準形。
    /// 原子は木の全部の葉で共有する。相対位相（2.6）の面は、否定の下に無い全部の葉の全部のかたまりに共通の等式
    pub fn from_topo(
        tree: &crate::logic::Topo<Vec<Vec<crate::logic::Lit>>>,
        dims: usize,
        compile: &dyn Fn(&Expr) -> Result<Program, String>,
    ) -> Result<SetScene, String> {
        use crate::logic::{Topo, TopoOp};
        type Leaves = Vec<(Vec<Vec<Lit>>, bool)>;
        fn build(t: &Topo<Vec<Vec<crate::logic::Lit>>>, table: &mut AtomTable, leaves: &mut Leaves, neg: bool) -> Result<Node, String> {
            Ok(match t {
                Topo::Leaf(cs) => {
                    let dnf = cs.iter().map(|c| c.iter().map(|l| table.lit(l)).collect::<Result<Vec<_>, _>>()).collect::<Result<Vec<_>, _>>()?;
                    leaves.push((dnf.clone(), neg));
                    Node::Dnf(dnf)
                }
                Topo::Not(a) => Node::Not(Box::new(build(a, table, leaves, !neg)?)),
                Topo::And(v) => Node::And(v.iter().map(|a| build(a, table, leaves, neg)).collect::<Result<_, _>>()?),
                Topo::Or(v) => Node::Or(v.iter().map(|a| build(a, table, leaves, neg)).collect::<Result<_, _>>()?),
                Topo::Op(op, a) => {
                    let inner = Box::new(build(a, table, leaves, neg ^ (*op == TopoOp::Exterior))?);
                    match op {
                        TopoOp::Closure => Node::Closure(inner),
                        TopoOp::Interior => Node::Interior(inner),
                        TopoOp::Boundary => Node::Boundary(inner),
                        TopoOp::Exterior => Node::Exterior(inner),
                    }
                }
            })
        }
        let mut table = AtomTable { keys: Vec::new(), atoms: Vec::new(), compile };
        // (葉の選言標準形, 否定の下か)
        let mut leaves: Leaves = Vec::new();
        let root = build(tree, &mut table, &mut leaves, false)?;
        // 相対位相の面: 否定の下に葉があれば作らない（補集合は面の外に広がる）
        let mut relative: Vec<usize> = Vec::new();
        if !leaves.iter().any(|l| l.1) {
            let mut first = true;
            for (dnf, _) in leaves.iter().filter(|l| !l.0.is_empty()) {
                let eqs = common_equalities(dnf);
                if first {
                    relative = eqs;
                    first = false;
                } else {
                    relative.retain(|a| eqs.contains(a));
                }
            }
        }
        // 等式が座標の数以上なら点の集まり（面の中で考えても同じ）。相対位相にしない
        if relative.len() >= dims {
            relative.clear();
        }
        let atoms = table.atoms;
        let n = atoms.len();
        Ok(SetScene { dims, atoms, root, relative, eps: vec![0.0; n], size: 1.0, nudged: Vec::new() })
    }

    /// 不等式の「かつ」のかたまりが 1 つだけ（その閉包・内部・外部も）で、`=`・`≠` が無いか
    pub fn is_one_clause(&self) -> bool {
        let root = match &self.root {
            Node::Closure(n) | Node::Interior(n) | Node::Exterior(n) => n,
            n => n,
        };
        self.relative.is_empty() && matches!(root, Node::Dnf(cs) if cs.len() == 1 && cs[0].iter().all(|l| matches!(l.rel, Rel::Lt | Rel::Le)))
    }

    /// 根が位相の演算なら、その名前（式の下の分類の文。文書 11 の BD3）。木の途中にだけあれば「位相の演算をした集合」、無ければ None
    pub fn topology_label(&self) -> Option<&'static str> {
        fn has(n: &Node) -> bool {
            match n {
                Node::Dnf(_) => false,
                Node::Not(a) => has(a),
                Node::And(v) | Node::Or(v) => v.iter().any(has),
                Node::Closure(_) | Node::Interior(_) | Node::Boundary(_) | Node::Exterior(_) => true,
            }
        }
        Some(match &self.root {
            Node::Boundary(_) if !self.relative.is_empty() => {
                if self.dims == 2 {
                    "曲線の端"
                } else {
                    "曲面の縁"
                }
            }
            Node::Boundary(_) => "集合の境界",
            Node::Closure(_) => "閉包",
            Node::Interior(_) => "内部",
            Node::Exterior(_) => "外部",
            n if has(n) => "位相の演算をした集合",
            _ => return None,
        })
    }

    /// 「かつ」だけの行（今の `Plot::System` の `cuts`・`strict`）。G < 0（厳密）か G ≤ 0。
    /// `dims` は式の変数の数（`cuts` は 2D の表示でも x, y, z の 3 つ。2D なら `dims = 2` にしてから `set_view` を呼ぶ）
    pub fn from_cuts(cuts: &[Program], strict: &[bool]) -> SetScene {
        let atoms: Vec<Atom> = cuts.iter().map(|g| Atom { g: g.clone(), expr: None }).collect();
        let clause = (0..cuts.len())
            .map(|k| Lit { atom: k, rel: if strict.get(k) == Some(&true) { Rel::Lt } else { Rel::Le }, flip: false })
            .collect();
        let dims = cuts.first().map_or(2, |g| g.vars().len().clamp(1, 3));
        SetScene { dims, atoms, root: Node::Dnf(vec![clause]), relative: Vec::new(), eps: vec![0.0; cuts.len()], size: 1.0, nudged: Vec::new() }
    }

    /// 等式と不等式の「かつ」の行（文書 15 の PI5: 範囲つきの曲線 `y = x^2, 0 < x ≤ 1`・`x^2 + y^2 = 4, y ≥ 0`）。
    /// 原子は等式 F_i（= 0）、不等式 G_j（< 0（厳密）か ≤ 0）の順。等式は全部のかたまりに共通なので相対位相（2.6）の面の等式にする
    /// （等式が座標の数以上なら点の集まりなので相対位相にしない。[`SetScene::from_lits`] と同じ）。
    /// `dims` は式の変数の数（2D の表示なら、呼ぶ側が `dims = 2` にしてから [`SetScene::set_view`] を呼ぶ。[`SetScene::from_cuts`] と同じ）
    pub fn from_system(eqs: &[Program], cuts: &[Program], strict: &[bool]) -> SetScene {
        let mut s = SetScene::from_cuts(cuts, strict);
        if eqs.is_empty() {
            return s;
        }
        let m = eqs.len();
        let mut atoms: Vec<Atom> = eqs.iter().map(|g| Atom { g: g.clone(), expr: None }).collect();
        atoms.append(&mut s.atoms);
        let mut clause: Vec<Lit> = (0..m).map(|k| Lit { atom: k, rel: Rel::Eq, flip: false }).collect();
        if let Node::Dnf(cs) = &s.root {
            clause.extend(cs[0].iter().map(|l| Lit { atom: l.atom + m, ..*l }));
        }
        let dims = eqs[0].vars().len().clamp(1, 3);
        let relative = if m < dims { (0..m).collect() } else { Vec::new() };
        let n = atoms.len();
        SetScene { dims, atoms, root: Node::Dnf(vec![clause]), relative, eps: vec![0.0; n], size: 1.0, nudged: Vec::new() }
    }

    /// 表示範囲から、原子ごとの許し ε（|g| の最大の 10⁻⁶ 倍。2D は z = 0 の 33 × 33 点、3D は 17³ 点、1D は 257 点）と
    /// 対角線の長さを決める
    pub fn set_view(&mut self, dom: &Domain) {
        let d = self.dims.clamp(1, 3);
        let n: usize = match d {
            1 => 257,
            2 => 33,
            _ => 17,
        };
        let at = |a: usize, k: usize| dom.lo[a] + (dom.hi[a] - dom.lo[a]) * k as f64 / (n - 1) as f64;
        let pts: Vec<[f64; 3]> = (0..n.pow(d as u32))
            .map(|i| {
                let mut p = [0.0; 3];
                let mut r = i;
                for (a, x) in p.iter_mut().enumerate().take(d) {
                    *x = at(a, r % n);
                    r /= n;
                }
                p
            })
            .collect();
        self.eps = self
            .values(&pts)
            .iter()
            .map(|v| (TOLERANCE * usual_size(v)).max(1e-300))
            .collect();
        self.size = (0..d).map(|a| (dom.hi[a] - dom.lo[a]).powi(2)).sum::<f64>().sqrt();
        self.nudged = self.atoms.iter().map(|a| a.g.nudged()).collect();
    }

    /// 原子 j の値（点ごと）
    fn atom_values(&self, j: usize, cols: &[Vec<f64>; 3], n: usize) -> Vec<f64> {
        self.program_values(&self.atoms[j].g, cols, n)
    }

    /// 原子 j の 1 点での値
    fn atom_at(&self, j: usize, p: [f64; 3]) -> f64 {
        self.atom_values(j, &p.map(|x| vec![x]), 1)[0]
    }

    /// 原子の値（点ごと）。段差のある原子は、段差の線のちょうど上の点として計算する（[`Program::nudged`]。#386）
    fn values_on_steps(&self, pts: &[[f64; 3]]) -> Vec<Vec<f64>> {
        let cols: [Vec<f64>; 3] = [0, 1, 2].map(|c| pts.iter().map(|p| p[c]).collect());
        (0..self.atoms.len())
            .map(|j| self.program_values(self.nudged.get(j).and_then(Option::as_ref).unwrap_or(&self.atoms[j].g), &cols, pts.len()))
            .collect()
    }

    fn program_values(&self, g: &Program, cols: &[Vec<f64>; 3], n: usize) -> Vec<f64> {
        let inputs: Vec<&[f64]> = cols[..g.vars().len().min(3)].iter().map(Vec::as_slice).collect();
        let mut out = vec![0.0; n];
        if n > 0 {
            g.eval_batch_real(&inputs, &mut out);
        }
        out
    }

    /// 全部の原子の値（原子ごとに、点の数だけ）
    pub(crate) fn values(&self, pts: &[[f64; 3]]) -> Vec<Vec<f64>> {
        let cols: [Vec<f64>; 3] = [0, 1, 2].map(|c| pts.iter().map(|p| p[c]).collect());
        (0..self.atoms.len()).map(|j| self.atom_values(j, &cols, pts.len())).collect()
    }

    /// 側の点・まわりの点の原子の値。相対位相なら、点を面の上へ寄せ、面の等式は「ちょうど 0」にする
    fn side_values(&self, mut pts: Vec<[f64; 3]>) -> Vec<Vec<f64>> {
        if self.relative.is_empty() {
            return self.values(&pts);
        }
        self.onto(&mut pts);
        let mut vals = self.values(&pts);
        for &j in &self.relative {
            let e = self.eps[j];
            vals[j].iter_mut().filter(|v| v.abs() <= e).for_each(|v| *v = 0.0);
        }
        vals
    }

    /// 点 p で 0 になる原子（|g| ≤ ε。相対位相の面の等式は除く）
    pub fn atoms_zero_at(&self, p: [f64; 3]) -> Vec<usize> {
        let vals = self.values_on_steps(&[p]);
        (0..self.atoms.len()).filter(|j| !self.relative.contains(j) && vals[*j][0].abs() <= self.eps[*j]).collect()
    }

    /// どの候補の上にも無い点での所属（塗り・ずらした点）。∂ は空、閉包・内部は中身、外部は補集合として読む
    pub fn member(&self, pts: &[[f64; 3]]) -> Vec<bool> {
        let vals = self.values(pts);
        (0..pts.len()).map(|i| truth(&self.root, &|l: Lit| l.holds(vals[l.atom][i]))).collect()
    }

    /// [`SetScene::member`] と同じ所属を、座標の列（x・y・z の 3 列。同じ長さ）で調べる（升の中心のように点が多いとき。文書 11 の PT2）。
    /// 根が「かつ」のかたまりの「または」だけなら、かたまりごとに列のまま判定する
    pub fn member_cols(&self, cols: &[Vec<f64>; 3]) -> Vec<bool> {
        let n = cols[0].len();
        let vals: Vec<Vec<f64>> = (0..self.atoms.len()).map(|j| self.atom_values(j, cols, n)).collect();
        match &self.root {
            Node::Dnf(cs) => {
                let mut out = vec![false; n];
                for c in cs {
                    for (i, o) in out.iter_mut().enumerate() {
                        if !*o && c.iter().all(|l| l.holds(vals[l.atom][i])) {
                            *o = true;
                        }
                    }
                }
                out
            }
            root => (0..n).map(|i| truth(root, &|l: Lit| l.holds(vals[l.atom][i]))).collect(),
        }
    }

    /// 相対位相の面（曲線）の上の点での所属（面の等式の原子は「ちょうど 0」として。点は面の上にあること）。
    /// 曲面の縁の上の積分（文書 11 の BD6）が、曲面を囲む箱を探すのに使う
    pub fn member_on(&self, pts: &[[f64; 3]]) -> Vec<bool> {
        let mut vals = self.values(pts);
        for &j in &self.relative {
            vals[j].fill(0.0);
        }
        (0..pts.len()).map(|i| truth(&self.root, &|l: Lit| l.holds(vals[l.atom][i]))).collect()
    }

    /// 条件の左辺・右辺 (l, r)（展開済み）が原子 j の条件なら、その向き [`Lit::flip`]（[`SetScene::from_topo`] と同じ鍵で比べる）。
    /// 曲面の縁の上の積分（BD6）が、面の等式を書いたとおりの向き（左辺 − 右辺）で取り出すのに使う
    pub fn lit_atom(&self, j: usize, l: &Expr, r: &Expr) -> Option<bool> {
        let own = self.atoms.get(j)?.expr.as_ref()?;
        let (p, q, flip) = canonical(l.clone(), r.clone());
        let expr = |a: &Expr, b: &Expr| if is_zero(b) { a.clone() } else { Expr::Bin(BinOp::Sub, Box::new(a.clone()), Box::new(b.clone())) };
        if expr(&p, &q) == *own {
            Some(flip)
        } else if expr(&q, &p) == *own {
            Some(!flip)
        } else {
            None
        }
    }

    /// 候補の上の点の型（2.2）。`normals` は単位法線（2D は線分を 90° 回した向きでよい）。
    /// 相対位相（2.6）では、法線を面に沿わせ、ずらした点を面の上へ寄せる
    pub fn triples(&self, cand: Cand, pts: &[[f64; 3]], normals: &[[f64; 3]], delta: f64) -> Vec<Triple> {
        assert_eq!(pts.len(), normals.len());
        // 点の上: 候補の零点の原子は「ちょうど 0」、面の等式も「ちょうど 0」、ほかは許しの中なら「ちょうど 0」
        let mut on = self.values_on_steps(pts);
        for (j, vs) in on.iter_mut().enumerate() {
            if cand == Cand::Zero(j) || self.relative.contains(&j) {
                vs.fill(0.0);
            } else if cand == Cand::Pole(j) {
                vs.fill(f64::NAN);
            } else {
                let e = self.eps[j];
                vs.iter_mut().filter(|v| v.abs() <= e).for_each(|v| *v = 0.0);
            }
        }
        self.unzero_crossings(cand, pts, normals, &mut on);
        // 点の上で 0 でない原子は、側の点でも点の上の符号のまま（候補の原子と、0・定義されない原子は側の点で計算する）
        let keep = match cand {
            Cand::Jump(k) => Some(k),
            _ => None,
        };
        self.sides_of(&on, pts, normals, delta, keep, cand)
    }

    /// 2D の線の上の点（[`SetScene::triples`]）で、許し ε の中で「ちょうど 0」にした、候補でない原子のうち、線を横切る（勾配が法線と
    /// 平行でない）ものは、点の上の本当の値に戻す（#373）。
    ///
    /// 線の上の点は、線分の種類を決める見本（ふつうの点）なので、横切る原子が「ちょうど 0」になるのは、交わる 1 点だけのはず。
    /// ε で 0 にすると、交わる所のまわりの ε の帯（1 次の零点で $\varepsilon/|\nabla g|$、$x^2+y^2$ の孤立した零点で $\sqrt{\varepsilon}$ ほど）が、
    /// 点の型（交わる 1 点の所属）を持った短い線になる。閉じた三角形から角で触れる閉じた三角形を抜いた (0, 1/2) では、線 x = 0 の上の
    /// 帯が「含まない縁」の短い破線になり、来ている線に実線と破線が混ざって白丸が付かなかった（$0 \le x,\ 0 \le y,\ x^2+y^2 \ne 0$ の角も同じ）。
    /// 本当の値を使えば、種類の変わり目は本当の交点に来て、交点の型は特別な点（[`SetScene::point_type_at`]。ε で 0 にする）で決まる。
    /// 値がちょうど 0（見本が交点の上に落ちた）なら、線に沿って対角線の 10⁻⁹ 倍ずらした点の値を使う（片側の線分の種類）。
    /// 勾配が法線とほぼ平行な原子（同じ線を別の式で書いた $y > x^2,\ y < x^2$）は、前のまま ε で 0 にする。ただし 2D の零点の線に接するだけの原子（[`SetScene::touches`]）は横切るものと同じく本当の値に戻す（#374）
    fn unzero_crossings(&self, cand: Cand, pts: &[[f64; 3]], normals: &[[f64; 3]], on: &mut [Vec<f64>]) {
        if self.dims != 2 || !self.relative.is_empty() {
            return;
        }
        let own = match cand {
            Cand::Zero(k) | Cand::Pole(k) | Cand::Jump(k) => k,
        };
        for j in 0..on.len() {
            if j == own {
                continue;
            }
            // 原子 j の本当の値（要るときだけ）
            let mut raw: Option<Vec<f64>> = None;
            for i in 0..pts.len() {
                if on[j][i] != 0.0 {
                    continue;
                }
                let raw = raw.get_or_insert_with(|| {
                    let cols: [Vec<f64>; 3] = [0, 1, 2].map(|c| pts.iter().map(|p| p[c]).collect());
                    self.atom_values(j, &cols, pts.len())
                });
                let v = raw[i];
                let cross = self.crosses(j, pts[i], normals[i]);
                let touch = if cross { None } else { self.touches(cand, j, pts[i], normals[i]) };
                if !v.is_finite() || !(cross || touch.is_some()) {
                    continue;
                }
                on[j][i] = if let (Some(side), Cand::Zero(k)) = (touch, cand) {
                    // 接するだけの原子は、見本の点（折れ線の弦の上。線 k から丸めの分ずれる）を線 k の上へ寄せた所の値。
                    // 接する原子は線から離れる向きに 1 次で変わるので、弦のずれ（−0.23〜1.37 × −0.31〜1.13 の y = 1.2 × 10⁻⁸）だけで
                    // 接点のまわり（|x| ≤ 1.6 × 10⁻⁴）が円の内に入り、線が途切れた。寄せた所でほぼ 0（接点の上）なら、離れた側の値の符号
                    let q = self.onto_zero(k, &pts[i..=i])[0];
                    let w = self.atom_at(j, q);
                    if w.is_finite() && w.abs() > 1e-6 * self.eps[j] { w } else { side }
                } else if v != 0.0 {
                    v
                } else {
                    let n = normals[i];
                    let q = axpy(pts[i], 1e-9 * self.size, [-n[1], n[0], 0.0]);
                    let w = self.atom_at(j, q);
                    if w.is_finite() { w } else { 0.0 }
                };
            }
        }
    }

    /// [`SetScene::triples`] の、点の上の原子の値（原子ごとに点の数だけ。「ちょうど 0」は 0、定義されないは NaN）を
    /// 先に決めて渡す版（3D の面の三角形の型。文書 11 の BD4）
    pub(crate) fn triples_on(&self, on: &[Vec<f64>], pts: &[[f64; 3]], normals: &[[f64; 3]], delta: f64) -> Vec<Triple> {
        self.sides_of_with(on, pts, normals, delta, None, None)
    }

    /// [`SetScene::triples`] の側の点の計算。点の上で 0 でなく定義される原子（`keep` を除く）は、側の点でも点の上の値を使う（#371）。
    ///
    /// 3 つ組は δ → 0 の極限の意味（2.2）なので、点の上で 0 でない連続な原子は、すぐ隣でも同じ符号のはず。それを δ で計算すると、
    /// 候補の線がほかの原子の線と交わる角の δ ほど手前・先で、側の点だけがもう 1 本の線をまたぐ。閉じた円板 3 つの共通部分
    /// （ルーローの三角形）では、1 本の円の、角を少し越えた所（両側とも集合の外）が「含まない縁」(1,0,0) の短い破線になり、
    /// 閉集合が「開でも閉でもない」と判定された。点の上で値が許し ε の中の原子は「ちょうど 0」として、側の点で計算する。
    /// 勾配が候補の法線とほぼ平行な原子（同じ線を別の式で書いた $y > x^2,\ y < x^2$）も、前のまま側の点で計算する
    /// （折れ線の弦のたわみで点の上の値が ε を超えても、2 つの線は同じ所にあるので、符号を固めると片側だけが集合に入ってしまう）。
    /// 2D の零点の線に接するだけの原子（[`SetScene::touches`]）は、横切るものと同じく固める（#374。接点のまわりの、δ より薄い所が「薄い部分」にならない）
    fn sides_of(&self, on: &[Vec<f64>], pts: &[[f64; 3]], normals: &[[f64; 3]], delta: f64, keep: Option<usize>, cand: Cand) -> Vec<Triple> {
        let frozen: Vec<bool> = (0..on.len()).map(|j| Some(j) != keep && !self.relative.contains(&j)).collect();
        self.sides_of_with(on, pts, normals, delta, Some(&frozen), Some(cand))
    }

    /// `frozen` は原子ごとに、点の上で 0 でない値を側の点でも使うか（`None` は使わない。3D の面の三角形）。
    /// `cand` は線の候補（接するだけの原子も固める。[`SetScene::touches`]。#374）
    fn sides_of_with(&self, on: &[Vec<f64>], pts: &[[f64; 3]], normals: &[[f64; 3]], delta: f64, frozen: Option<&[bool]>, cand: Option<Cand>) -> Vec<Triple> {
        assert_eq!(pts.len(), normals.len());
        let n = pts.len();
        let dirs = if self.relative.is_empty() { normals.to_vec() } else { self.along(pts, normals) };
        // 位相の演算のある木（BD3）では、根の型は演算で薄い部分になる（∂ はいつも (0,1,0)）ので、調べ直すかは葉だけで決める。
        // 根で決めると、δ を縮めたときに、折れ線の弦のたわみ（候補の線から δ/100 より離れる）で両側が同じ側に落ちる
        let root_decides = self.topology_label().is_none();
        let mut out = vec![Triple::EMPTY; n];
        let mut todo: Vec<usize> = (0..n).collect();
        let mut d = delta;
        let memo: Vec<std::cell::Cell<Option<bool>>> = vec![std::cell::Cell::new(None); on.len()];
        for round in 0..=RETRIES {
            let mut minus = self.side_values(todo.iter().map(|&i| axpy(pts[i], -d, dirs[i])).collect());
            let mut plus = self.side_values(todo.iter().map(|&i| axpy(pts[i], d, dirs[i])).collect());
            // 漸化式の番号ごとの条件の縁は、すぐ隣でも細かく出入りする。格子で見た線の両側は、中と外とみなす
            if let Some(Cand::Zero(k)) = cand.filter(|c| matches!(c, Cand::Zero(k) if self.atoms[*k].g.orbit().is_some())) {
                for (a, b) in minus[k].iter_mut().zip(plus[k].iter_mut()).filter(|(a, b)| !(**a < 0.0 && **b > 0.0 || **a > 0.0 && **b < 0.0)) {
                    (*a, *b) = (-1.0, 1.0);
                }
            }
            let mut again = Vec::new();
            for (s, &i) in todo.iter().enumerate() {
                let at = |l: Lit| on[l.atom][i];
                // 側の点で符号が変わる原子だけ、横切る線（角）かを調べる（変わらなければ、どちらの値でも同じ）。
                // 勾配を計算するので、原子ごとに 1 回だけ（同じ原子は、かたまりの数だけ・両側で 2 回ずつ聞かれる。#380）
                let decide = |l: Lit| {
                    let (j, v) = (l.atom, at(l));
                    if !(frozen.is_some_and(|f| f[j]) && v.is_finite() && v != 0.0) {
                        return false;
                    }
                    let same = |w: f64| w.is_finite() && (w > 0.0) == (v > 0.0);
                    !(same(minus[j][s]) && same(plus[j][s]))
                        && (self.crosses(j, pts[i], dirs[i]) || cand.is_some_and(|c| self.touches(c, j, pts[i], dirs[i]).is_some()))
                };
                memo.iter().for_each(|c| c.set(None));
                let fixed = |l: Lit| {
                    memo[l.atom].get().unwrap_or_else(|| {
                        let f = decide(l);
                        memo[l.atom].set(Some(f));
                        f
                    })
                };
                let side = |l: Lit, v: f64| l.holds(if fixed(l) { at(l) } else { v });
                let lit = |l: Lit| Triple { minus: side(l, minus[l.atom][s]), on: l.holds(at(l)), plus: side(l, plus[l.atom][s]) };
                let mut unsure = false;
                let t = triple_of(&self.root, &lit, &mut unsure);
                out[i] = t;
                if (unsure || (root_decides && t.unsure())) && round < RETRIES {
                    again.push(i);
                }
            }
            if again.is_empty() {
                break;
            }
            todo = again;
            d *= SHRINK;
        }
        out
    }

    /// 特別な点の型（2.3）。`zero_atoms` はその点で 0 になる原子（中心では「ちょうど 0」）、`lines` は来ている候補の線の型。
    /// 入れ子の演算は、中の集合での点の位置で中心を決める。来ている線の型は根の型として、そのまま入れる
    pub fn point_type(&self, p: [f64; 3], zero_atoms: &[usize], lines: &[Triple], delta: f64) -> PointType {
        self.point_type_at(p, zero_atoms, &[], lines, delta)
    }

    /// 中心での原子の値（定義されない原子は NaN、0 になる原子・面の等式・許しの中の原子は「ちょうど 0」）
    fn center_values(&self, p: [f64; 3], zero_atoms: &[usize], undefined: &[usize]) -> Vec<Vec<f64>> {
        let mut center = self.values_on_steps(&[p]);
        for (j, v) in center.iter_mut().enumerate() {
            if undefined.contains(&j) {
                v[0] = f64::NAN;
            } else if zero_atoms.contains(&j) || self.relative.contains(&j) || v[0].abs() <= self.eps[j] {
                v[0] = 0.0;
            }
        }
        center
    }

    /// [`SetScene::point_type`] の、中心で定義されない原子（極の上。条件は全部偽）も渡せるもの（BD2）
    pub fn point_type_at(&self, p: [f64; 3], zero_atoms: &[usize], undefined: &[usize], lines: &[Triple], delta: f64) -> PointType {
        let center = self.center_values(p, zero_atoms, undefined);
        let dirs = ring_dirs(&self.tangents(p));
        let ring = self.side_values(dirs.iter().map(|&d| axpy(p, delta, d)).collect());
        let (c, r) = local(&self.root, &|l| l.holds(center[l.atom][0]), &|k, l| l.holds(ring[l.atom][k]));
        PointType { center: c, ring: r, lines: lines.to_vec() }
    }

    /// 点 p が集合に入るか（[`SetScene::point_type_at`] の `center` と同じ答え。注目する点の ● と ○。文書 15 の PI5）。
    /// 所属の式が入れ子の演算（閉包・内部・境界・外部）を含まなければ、まわりを調べずに中心だけで決める
    pub fn center_at(&self, p: [f64; 3], zero_atoms: &[usize], undefined: &[usize], delta: f64) -> bool {
        if nested(&self.root) {
            return self.point_type_at(p, zero_atoms, undefined, &[], delta).center;
        }
        let center = self.center_values(p, zero_atoms, undefined);
        truth(&self.root, &|l: Lit| l.holds(center[l.atom][0]))
    }

    /// 点 p は内点・境界点・外点のどれか。候補から遠い点（どの原子も 0 でなく、定義されている）は所属だけで、
    /// 候補の上の点は、中心とまわり 16 方向（[`SetScene::point_type`]）で決める
    pub fn place(&self, p: [f64; 3], delta: f64) -> Place {
        self.locate(p, delta, false).0
    }

    /// 点 p の位置（内点・境界点・外点）と、p が V に入るか（PT1）。`on_line` は、点が候補の線（BD2 の線・印）から
    /// 対角線の 10⁻⁶ 倍より近いと分かっているとき: 原子の値が許しより大きくても候補の上の点として、中心とまわり 16 方向で決める
    /// （√x の定義域の縁 x = 0 の上の点は、原子の値が有限で 0 でもないので、値だけでは候補の上と分からない）。
    /// そのとき、値が |∇g| × 対角線の 10⁻⁶ 倍より 0 に近い原子も「ちょうど 0」とする（急な式の零点の線の上）
    pub fn locate(&self, p: [f64; 3], delta: f64, on_line: bool) -> (Place, bool) {
        let vals = self.values(&[p]);
        let mut zero = Vec::new();
        let mut near = on_line || !self.relative.is_empty();
        let reach = PROBE_NEAR * self.size;
        for (j, v) in vals.iter().enumerate() {
            if self.relative.contains(&j) {
                continue;
            }
            let v = v[0];
            if !v.is_finite() {
                near = true;
            } else if v.abs() <= self.eps[j] || (on_line && v.abs() <= self.slope(j, p) * reach) {
                near = true;
                zero.push(j);
            }
        }
        if !near {
            let m = self.member(&[p])[0];
            return (if m { Place::Interior } else { Place::Exterior }, m);
        }
        let t = self.point_type(p, &zero, &[], delta);
        (t.place(), t.center)
    }

    /// 原子 j の点 p での勾配の大きさ（中心差分。定義されなければ 0）
    fn slope(&self, j: usize, p: [f64; 3]) -> f64 {
        let g2: f64 = self.gradient(j, p).iter().map(|d| d * d).sum();
        if g2.is_finite() {
            g2.sqrt()
        } else {
            0.0
        }
    }

    /// 原子 j の点 p での勾配（中心差分。座標の数より先の成分は 0。定義されなければ有限でない成分がある）
    fn gradient(&self, j: usize, p: [f64; 3]) -> [f64; 3] {
        let h = 1e-6 * self.size;
        let d = self.dims.min(3);
        let mut pts = Vec::with_capacity(2 * d);
        for a in 0..d {
            let (mut hi, mut lo) = (p, p);
            hi[a] += h;
            lo[a] -= h;
            pts.push(hi);
            pts.push(lo);
        }
        let cols: [Vec<f64>; 3] = [0, 1, 2].map(|c| pts.iter().map(|q| q[c]).collect());
        let v = self.atom_values(j, &cols, pts.len());
        let mut g = [0.0; 3];
        for (a, w) in v.chunks_exact(2).enumerate() {
            g[a] = (w[0] - w[1]) / (2.0 * h);
        }
        g
    }

    /// 原子 j の線（面）が、点 p で向き `n`（単位）の候補と横切って交わるか（勾配が `n` とほぼ平行なら、同じ線を別の式で書いたもの・接する線）
    fn crosses(&self, j: usize, p: [f64; 3], n: [f64; 3]) -> bool {
        let g = self.gradient(j, p);
        let len = g.iter().map(|x| x * x).sum::<f64>().sqrt();
        if !(len.is_finite() && len > 0.0) {
            return true;
        }
        let dot = g[0] * n[0] + g[1] * n[1] + g[2] * n[2];
        (dot / len).abs() < PARALLEL
    }

    /// 勾配が向き `n` とほぼ平行な原子 j（[`SetScene::crosses`] が偽）の線が、2D の零点の候補 `cand`（原子 k の線）に点 p で接するだけか（#374）。
    /// 接するだけなら、離れた側の j の値（0 でない）。
    ///
    /// 線 k に沿って両側へ対角線の 1/100 だけ動かし（k の零点の上へ寄せる。[`SetScene::onto_zero`]）、寄せられた側のどちらかで |g_j| が許し ε を超えれば、
    /// j は線 k の上で 0 になる点が離れている（接するだけ）。両側とも ε の中なら、同じ線を別の式で書いたもの。
    /// 線に接する円の外 $y \ge 0,\ x^2+(y-1)^2 > 1$ の円の原子は、線 y = 0 の上で $x^2$ なので、接点のまわり $|x| \le \sqrt{\varepsilon}$ で ε の中になる。
    /// 前は同じ線と区別せずに「ちょうど 0」のままにしたので、その帯が接点の所属（集合の外）を持つ線になり、帯の両端の変わり目に白丸が 2 つ付いた。
    /// 段差・極の候補・3D・相対位相では見ない（`None`）
    fn touches(&self, cand: Cand, j: usize, p: [f64; 3], n: [f64; 3]) -> Option<f64> {
        let Cand::Zero(k) = cand else { return None };
        if self.dims != 2 || !self.relative.is_empty() || j == k {
            return None;
        }
        // 点 p で飛んでいる原子（同じ線の上の段差 $\lfloor x\rfloor$ と $x \ge -2$）は、接しているのではない（#386）
        if self.nudged.get(j).is_some_and(Option::is_some) {
            let w = 1e-6 * self.size;
            let q = [axpy(p, w, n), axpy(p, -w, n)];
            let cols: [Vec<f64>; 3] = [0, 1, 2].map(|a| q.iter().map(|c| c[a]).collect());
            let v = self.atom_values(j, &cols, 2);
            if !((v[0] - v[1]).abs() <= self.eps[j]) {
                return None;
            }
        }
        let h = TOUCH_REACH * self.size;
        let t = [-n[1], n[0], 0.0];
        let q = self.onto_zero(k, &[axpy(p, h, t), axpy(p, -h, t)]);
        let cols: [Vec<f64>; 3] = [0, 1, 2].map(|a| q.iter().map(|c| c[a]).collect());
        let (vk, vj) = (self.atom_values(k, &cols, 2), self.atom_values(j, &cols, 2));
        (0..2).find(|&s| vk[s].abs() <= self.eps[k] && vj[s].is_finite() && vj[s].abs() > self.eps[j]).map(|s| vj[s])
    }

    /// 2D の点を原子 k の零点の上へ寄せる（勾配の向きのニュートン法 4 回。勾配が無い・定義されない点はそこで止める）
    fn onto_zero(&self, k: usize, pts: &[[f64; 3]]) -> Vec<[f64; 3]> {
        let e = 1e-7 * self.size;
        let mut q = pts.to_vec();
        let mut live = vec![true; q.len()];
        for _ in 0..4 {
            let st: Vec<[f64; 3]> = q.iter().flat_map(|c| [*c, [c[0] + e, c[1], 0.0], [c[0] - e, c[1], 0.0], [c[0], c[1] + e, 0.0], [c[0], c[1] - e, 0.0]]).collect();
            let cols: [Vec<f64>; 3] = [0, 1, 2].map(|a| st.iter().map(|c| c[a]).collect());
            let v = self.atom_values(k, &cols, st.len());
            for (s, c) in q.iter_mut().enumerate() {
                let w = &v[5 * s..5 * s + 5];
                let g = [(w[1] - w[2]) / (2.0 * e), (w[3] - w[4]) / (2.0 * e)];
                let n2 = g[0] * g[0] + g[1] * g[1];
                if !live[s] || !(n2 > 0.0 && n2.is_finite() && w[0].is_finite()) || w[0] == 0.0 {
                    live[s] = false;
                    continue;
                }
                *c = [c[0] - w[0] * g[0] / n2, c[1] - w[0] * g[1] / n2, c[2]];
            }
        }
        q
    }

    /// 折れ線の弦の上の点のうち、原子 k の零点の線から `tol` より離れたものだけを線の上へ寄せる。
    /// 格子が粗いと（▶ の間の下書き・小さな円）、弦のたわみが側の点の幅 δ を超え、縁の両側が同じ側に落ちて縁が消える。
    /// 寄せる先が `reach` より遠い点（つぶれた零点の近く）と、`tol` より近い点はそのまま
    fn chord_onto_zero(&self, k: usize, pts: &[[f64; 3]], tol: f64, reach: f64) -> Vec<[f64; 3]> {
        let e = 1e-7 * self.size;
        let st: Vec<[f64; 3]> = pts.iter().flat_map(|c| [*c, [c[0] + e, c[1], 0.0], [c[0] - e, c[1], 0.0], [c[0], c[1] + e, 0.0], [c[0], c[1] - e, 0.0]]).collect();
        let cols: [Vec<f64>; 3] = [0, 1, 2].map(|a| st.iter().map(|c| c[a]).collect());
        let v = self.atom_values(k, &cols, st.len());
        let far: Vec<usize> = (0..pts.len())
            .filter(|&s| {
                let w = &v[5 * s..5 * s + 5];
                w[0].abs() > tol * ((w[1] - w[2]) / (2.0 * e)).hypot((w[3] - w[4]) / (2.0 * e))
            })
            .collect();
        let mut out = pts.to_vec();
        if far.is_empty() {
            return out;
        }
        let moved = self.onto_zero(k, &far.iter().map(|&s| pts[s]).collect::<Vec<_>>());
        for (&s, q) in far.iter().zip(moved) {
            if (q[0] - pts[s][0]).hypot(q[1] - pts[s][1]) <= reach {
                out[s] = q;
            }
        }
        out
    }

    /// 塗る所の式（∂ → 空、閉包・内部 → 中身、外部 → 補集合 にした選言標準形）。矛盾するかたまりを捨て、同じかたまりを 1 つにして、
    /// かたまりが [`MAX_CLAUSES`] 個を超えれば誤り（文は刈り込んだ後の数の目安。上限の 16 倍までは数え、それより多ければ刈り込む前の数）
    pub fn fill_clauses(&self) -> Result<Vec<Vec<Lit>>, String> {
        fill(&self.root, false, MAX_CLAUSES).map_err(|TooMany| {
            let about = match fill(&self.root, false, MAX_CLAUSES * 16) {
                Ok(v) => v.len() as u64,
                Err(TooMany) => fill_raw(&self.root, false).max(MAX_CLAUSES as u64 * 16 + 1),
            };
            crate::logic::too_many_clauses(about)
        })
    }

    // ---- 相対位相（2.6）。BD1 では形だけ（使うのは BD3・BD6）

    /// 面の等式の勾配（点ごと。中心差分）
    fn relative_gradients(&self, pts: &[[f64; 3]]) -> Vec<Vec<[f64; 3]>> {
        let h = 1e-6 * self.size;
        let mut out = vec![vec![[0.0; 3]; self.relative.len()]; pts.len()];
        for a in 0..self.dims.min(3) {
            let shifted = |s: f64| -> [Vec<f64>; 3] {
                [0, 1, 2].map(|c| pts.iter().map(|p| if c == a { p[c] + s } else { p[c] }).collect())
            };
            let (hi, lo) = (shifted(h), shifted(-h));
            for (r, &j) in self.relative.iter().enumerate() {
                let (f, b) = (self.atom_values(j, &hi, pts.len()), self.atom_values(j, &lo, pts.len()));
                for (i, g) in out.iter_mut().enumerate() {
                    g[r][a] = (f[i] - b[i]) / (2.0 * h);
                }
            }
        }
        out
    }

    /// 点 p で面（曲線）に接する向きの正規直交の並び（相対位相でなければ座標軸）
    fn tangents(&self, p: [f64; 3]) -> Vec<[f64; 3]> {
        let axes: Vec<[f64; 3]> = (0..self.dims.min(3)).map(|a| std::array::from_fn(|c| f64::from(u8::from(c == a)))).collect();
        if self.relative.is_empty() {
            return axes;
        }
        let normals = orthonormal(&self.relative_gradients(&[p])[0]);
        let mut out: Vec<[f64; 3]> = Vec::new();
        for v in axes {
            if out.len() + normals.len() >= self.dims {
                break;
            }
            let basis: Vec<[f64; 3]> = normals.iter().chain(&out).copied().collect();
            if let Some(u) = reduce(v, &basis) {
                out.push(u);
            }
        }
        out
    }

    /// 法線を面に沿わせる（面の法線の成分を除いて長さ 1 に。除くと残らなければ元のまま）
    fn along(&self, pts: &[[f64; 3]], normals: &[[f64; 3]]) -> Vec<[f64; 3]> {
        let grads = self.relative_gradients(pts);
        normals.iter().zip(&grads).map(|(&n, g)| reduce(n, &orthonormal(g)).unwrap_or(n)).collect()
    }

    /// 点を面（曲線）の上へ寄せる（最小ノルムのニュートン法 p ← p − Jᵀ(JJᵀ)⁻¹g を 3 回。寄せる量は対角線の 1/100 まで）
    fn onto(&self, pts: &mut [[f64; 3]]) {
        for _ in 0..3 {
            let cols: [Vec<f64>; 3] = [0, 1, 2].map(|c| pts.iter().map(|p| p[c]).collect());
            let vals: Vec<Vec<f64>> = self.relative.iter().map(|&j| self.atom_values(j, &cols, pts.len())).collect();
            let grads = self.relative_gradients(pts);
            for (i, p) in pts.iter_mut().enumerate() {
                let j = &grads[i];
                let g: Vec<f64> = vals.iter().map(|v| v[i]).collect();
                if !g.iter().all(|v| v.is_finite()) {
                    continue;
                }
                let step = match j.len() {
                    1 => {
                        let n2 = dot(j[0], j[0]);
                        if !(n2 > 0.0 && n2.is_finite()) {
                            continue;
                        }
                        axpy([0.0; 3], g[0] / n2, j[0])
                    }
                    2 => {
                        let (a, b, d) = (dot(j[0], j[0]), dot(j[0], j[1]), dot(j[1], j[1]));
                        let det = a * d - b * b;
                        if !(det.abs() > 0.0 && det.is_finite()) {
                            continue;
                        }
                        let c0 = (d * g[0] - b * g[1]) / det;
                        let c1 = (a * g[1] - b * g[0]) / det;
                        axpy(axpy([0.0; 3], c0, j[0]), c1, j[1])
                    }
                    _ => continue,
                };
                if dot(step, step).sqrt() <= 1e-2 * self.size {
                    *p = axpy(*p, -1.0, step);
                }
            }
        }
    }
}
