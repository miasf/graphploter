//! リーマン和・上の和・下の和と、本来の形（文書 28 の 2.5・2.5a・RL4）。上積分・下積分・全変動などは `darboux.rs`
//!
//! 命令の引数（解析器 `parser/notation.rs` が作る。省いた引数は `Expr::Text("")`）:
//!
//! | 届く文 | 命令 | 引数 |
//! |---|---|---|
//! | `R(f,{Delta},{zeta})`・`S(f,{Delta},{zeta})`・`R(f,{Delta},{zeta};g)` | `rsum` | 名前, f, Δ, ζ, g（g は書いたときだけ） |
//! | `U(f,{Delta})`・`S(f,{Delta})`・`conj(S)(f,{Delta})` | `upsum` | 名前（`U`・`S`・`bar_S`）, f, Δ |
//! | `L(f,{Delta})`・`s(f,{Delta})`・`{under_S}(f,{Delta})` | `downsum` | 名前, f, Δ |
//!
//! - f は、定義した関数の名前（`Expr::Var`。`x.val` で `Val::Fn` になる）か、x の式（`x^(2)`・`sin` は `sin(x)`）
//! - 名前 `R`・`U` などのスライダーがあれば、いつもそちら（[`taken`]）。同じ名前の関数の定義は、解析器が先に呼び出しにする
//! - 分割の点は [`super::partition::nodes_of`]（区間の数に上限が無いので、点は番号から取る）
//! - テストは `core/tests/view_riemann.rs`
//!
//! **足すものの形**（文書 28 の 2.5a の (c) で種類を増やすときも、ここから使う）: 和は「関数の値 × 小片の大きさ」の並び [`Sum`]。
//!
//! | ファイル | 中身 | ほかの機能から引く入口 |
//! |---|---|---|
//! | この下 | 和の形と値 | [`Sum::of`]・[`Sum::value`]・[`Sum::extremes`]（上の和と下の和）・[`Sum::on`]（同じ決まりを別の分割に）・[`Sum::terms`]（書いた形の項） |
//! | `riemann/form.rs` | 本来の形（段 1〜4 の LaTeX） | `form::Shape`（足すものの文）・`form::stages` |
//! | `riemann/read.rs` | 本来の形で書いた Σ の読み取り | `read::read` |
//! | `riemann/draw.rs` | 行の絵（短冊・●・帯・小さなグラフ） | `draw::Bar`・`draw::layers` |
//! | `riemann/pieces.rs` | 分割が 2 つ以上・図形の上の和（$n$ 重・線・面・流束。RL9） | [`pieces::Pieces::of`]・[`pieces::Pieces::on`] |

use std::rc::Rc;

use super::choice::{choices_of, reach_on, Choices, Reach, Rule};
use super::partition::{nodes_of, plain, short, shown_name, Nodes};
use super::{Row, Shaped};
use crate::accurate;
use crate::eval::Program;
use crate::expand::{add_note, Expander, Val};
use crate::parser::{BinOp, Expr};
use crate::timing::{note_unfinished, resume, save, Resumed};

pub(crate) mod draw;
pub(crate) mod form;
pub(crate) mod pieces;
pub(crate) mod read;
mod solid;

/// 計算の中だけの変数（利用者が書けない名前）
const POINT: &str = "#riemann";
/// Σ の番号
pub(super) const INDEX: &str = "k";
/// 小区間ごとの値を覚えておく数（これより多い区間は、絵ではまとめて 1 本の短冊にする。区間の数の上限ではない）
pub(super) const KEPT: usize = 4000;
/// 区間がこれより多く、一般項の式があれば、今までの Σ の計算に任せる
const DIRECT: usize = 256;

/// リーマン和の行の絵（短冊・代表点の ●・上の和と下の和の帯）と、本来の形
pub fn row(row: &Row) -> Result<Shaped, String> {
    draw::row(row)
}

pub(super) fn num(v: f64) -> Expr {
    Expr::Num(v)
}

pub(super) fn bin(op: BinOp, a: Expr, b: Expr) -> Expr {
    Expr::Bin(op, Box::new(a), Box::new(b))
}

// ---------------------------------------------------------------------------
// 足す関数
// ---------------------------------------------------------------------------

/// 足す関数 f（と、スティルチェスの g）
#[derive(Debug, Clone, PartialEq)]
pub(crate) enum Integrand {
    /// 定義した関数の名前
    Named(String),
    /// 変数と、その式
    Body(String, Expr),
}

/// 式のまま書いた関数の変数: x。x が無く、ほかの変数の文字が 1 つだけなら、その文字（`R(1+cos t, Δ, τ)` の t）
fn own_letter(x: &Expander, e: &Expr) -> String {
    let free = |v: &&str| e.uses_var(v) && !x.params.contains_key(*v) && x.defs.get(v).is_none();
    let mut found = ["t", "u", "v", "s", "r", "theta", "phi"].into_iter().filter(|v| free(&v));
    match (e.uses_var("x"), found.next(), found.next()) {
        (false, Some(v), None) => v.into(),
        _ => "x".into(),
    }
}

impl Integrand {
    /// 引数の式から（`f`・`x^(2)`・`f+g`・`{one_Q}`）
    pub fn of(x: &mut Expander, e: &Expr) -> Result<Integrand, String> {
        let many = |n: usize| Err(format!("関数は {n} 変数ですが、分割は 1 つです（1 変数の関数にしてください）"));
        if let Expr::Var(name) = e {
            if !x.params.contains_key(name) {
                match crate::expand::function_arity(name) {
                    Some(1) => return Ok(Integrand::Named(name.clone())),
                    Some(n) => return many(n),
                    None => {}
                }
                // 引数の無い指示関数 𝟏_ℚ・𝟏_A
                if let Some(set) = name.strip_prefix("one_").filter(|_| x.defs.get(name).is_none()) {
                    let set = match set {
                        "Q" => "ℚ".to_string(),
                        "Z" => "ℤ".into(),
                        "N" => "ℕ".into(),
                        "R" => "ℝ".into(),
                        s => super::written(s),
                    };
                    let e = crate::parser::parse_with(&format!("@indicator(@cases(1,x∈{set};0))"), &crate::expand::names()).map_err(|e| e.to_string())?;
                    return Ok(Integrand::Body("x".into(), e));
                }
                if name != "x" && x.defs.get(name).is_none() && x.defs.views.get(name).is_none() {
                    let n = shown_name(name);
                    return Err(format!("関数 {n} を決める行がありません（{n}(x)=x^2 のような行を足してください）"));
                }
            }
        }
        match crate::expand::isolated(|| Expander::new(x.defs, x.params).val(e)) {
            Ok(Val::Fn { arity: 1, body }) => Ok(Integrand::Body(crate::expand::arg_name(0), body)),
            Ok(Val::Fn { arity, .. }) => many(arity),
            _ => Ok(Integrand::Body(own_letter(x, e), e.clone())),
        }
    }

    /// 点 `at` での値の式（展開する前）
    pub fn at(&self, at: &Expr) -> Expr {
        match self {
            Integrand::Named(f) => Expr::Apply { name: f.clone(), primes: 0, args: vec![at.clone()] },
            Integrand::Body(v, e) => e.substitute(&|n| (n == v).then(|| at.clone())),
        }
    }

    /// 定義の中身まで開いた、点 `at` での値の式（𝟏_ℚ のように開けないものは `None`）
    pub fn opened(&self, x: &mut Expander, at: &Expr) -> Option<Expr> {
        match self {
            Integrand::Named(f) => match crate::expand::isolated(|| x.val(&Expr::Var(f.clone()))) {
                Ok(Val::Fn { arity: 1, body }) => Some(crate::expand::apply_body(&body, std::slice::from_ref(at))),
                _ => None,
            },
            Integrand::Body(..) => Some(self.at(at)),
        }
    }

    /// 点 1 つの数の計算（𝟏_ℚ のように点の由来が要るもの・ほかの変数を使うものは `None`）
    fn program(&self, x: &mut Expander) -> Option<Program> {
        let e = crate::expand::isolated(|| x.scalar(&self.at(&Expr::Var(POINT.into())))).ok()?;
        let p = Program::compile_with(&e, &[POINT], x.params).ok()?;
        crate::expand::note_params(p.used_params());
        Some(p)
    }
}

fn eval(p: &Program, at: f64) -> f64 {
    let mut out = [f64::NAN];
    p.eval_batch_real(&[&[at]], &mut out);
    out[0]
}

/// 数だけの式の値
pub(crate) fn number(x: &mut Expander, e: &Expr) -> Result<f64, String> {
    let e = x.scalar(e)?;
    constant(x, &e).ok_or_else(|| "値が実数になりません".into())
}

/// 展開した式の値（無限大も。変数が残る・実数でないなら `None`）
fn constant(x: &Expander, e: &Expr) -> Option<f64> {
    let p = Program::compile_with(e, &[], x.params).ok()?;
    crate::expand::note_params(p.used_params());
    let mut out = [f64::NAN];
    p.eval_batch_real(&[], &mut out);
    (!out[0].is_nan()).then_some(out[0])
}

// ---------------------------------------------------------------------------
// 和
// ---------------------------------------------------------------------------

/// 代表点の決まり
#[derive(Debug, Clone)]
pub(crate) enum Tags {
    /// 小区間の中の割合（0 左端・1/2 真ん中・1 右端）
    Share(f64),
    /// 選んだ元の行（`{zeta}_(k)∈[x_(k-1),x_(k)]`）
    Chosen(Rc<Choices>),
    /// 書き並べたもの
    Items(Vec<Expr>),
    /// 番号の式（数列 ζ_k の行・Σ の中に書いた点）: 番号の文字と式
    Term(String, Expr),
}

/// 和の種類
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Kind {
    /// 代表点での値を足す $R(f,\Delta,\zeta)$
    Tagged,
    Upper,
    Lower,
}

/// 足すもの 1 組: $\sum_k f(\zeta_k)(x_k-x_{k-1})$（`weight` があれば $g(x_k)-g(x_{k-1})$）
#[derive(Debug, Clone)]
pub(crate) struct Sum {
    pub kind: Kind,
    /// 行に書いた名前（`R`・`U`・`bar_S`。Σ で書いた行では空）
    pub name: String,
    pub f: Integrand,
    pub nodes: Nodes,
    pub tags: Tags,
    pub weight: Option<Integrand>,
    /// 書いた引数（f・Δ・ζ・g。LaTeX にするため。Σ で書いた行では空）
    pub written: Vec<Expr>,
    /// 区間の数の式（スライダー n を使うとき、一般項を n のまま書く）
    pub count: Option<Expr>,
    /// 分割の点の文字（$x_k$ と書けばこの分割の点になるときだけ）
    pub letter: Option<String>,
}

/// 上の和と下の和（1 度に計算する）
#[derive(Debug, Clone)]
pub(crate) struct Extremes {
    pub lower: f64,
    pub upper: f64,
    /// 下限・上限の全部を取る選び方があるか（分からなければ `None`）
    pub lower_in: Option<bool>,
    pub upper_in: Option<bool>,
    /// 式の形から求めたか（偽なら標本で確かめた）
    pub proven: bool,
    /// 小区間ごとの下限と上限（[`KEPT`] 個まで。足し終えた所まで）
    pub cells: Vec<[f64; 2]>,
    /// 足し終えた区間の数
    pub done: usize,
}

/// 続きから足すための状態
#[derive(Clone)]
struct Running {
    done: usize,
    lower: accurate::Sum,
    upper: accurate::Sum,
    /// 無限大の項の和
    far: [f64; 2],
    sure: [Option<bool>; 2],
    proven: bool,
    cells: Vec<[f64; 2]>,
}

impl Running {
    fn start() -> Running {
        Running { done: 0, lower: Default::default(), upper: Default::default(), far: [0.0; 2], sure: [Some(true); 2], proven: true, cells: Vec::new() }
    }

    /// 小片 1 つの下限・上限 `c` に、大きさ `w` を掛けて足す
    fn add(&mut self, c: &Reach, w: f64) {
        if self.cells.len() < KEPT {
            self.cells.push([c.lo, c.hi]);
        }
        // 大きさが負（減る g）なら、上限と下限が入れ替わる
        let ends = if w < 0.0 { [(c.hi, c.hi_in), (c.lo, c.lo_in)] } else { [(c.lo, c.lo_in), (c.hi, c.hi_in)] };
        for (j, (v, inside)) in ends.into_iter().enumerate().filter(|_| w != 0.0) {
            if v.is_infinite() {
                self.far[j] += v * w;
            } else {
                if j == 0 { &mut self.lower } else { &mut self.upper }.add(v * w);
            }
            self.sure[j] = match (self.sure[j], inside) {
                (Some(false), _) | (_, Some(false)) => Some(false),
                (Some(true), Some(true)) => Some(true),
                _ => None,
            };
        }
        self.proven &= c.proven;
        self.done += 1;
    }

    /// 足し終えた所までの答え
    fn finished(&self) -> Extremes {
        Extremes {
            lower: tidy(self.lower.value()) + self.far[0],
            upper: tidy(self.upper.value()) + self.far[1],
            lower_in: self.sure[0],
            upper_in: self.sure[1],
            proven: self.proven,
            cells: self.cells.clone(),
            done: self.done,
        }
    }
}

impl Extremes {
    /// 上の和か下の和の値の式と、その知らせ
    fn told(&self, kind: Kind) -> Expr {
        let (v, inside, word) = if kind == Kind::Upper { (self.upper, self.upper_in, "上の和") } else { (self.lower, self.lower_in, "下の和") };
        if !self.proven {
            add_note("標本で確かめた上限・下限");
        }
        if v.is_infinite() {
            add_note(&format!("{word}は {}∞（関数に限りの無い小区間があります）", if v < 0.0 { "−" } else { "" }));
        } else if inside == Some(false) {
            add_note("ちょうど取られない上限・下限があります");
        }
        num(v)
    }
}

impl Sum {
    /// 命令 `rsum`・`upsum`・`downsum` の引数 [名前, f, Δ, ζ, g] から
    pub fn of(x: &mut Expander, op: &str, args: &[Expr]) -> Result<Sum, String> {
        let [name, f, partition, rest @ ..] = args else { return Err("内部エラー: 和の形".into()) };
        let nodes = nodes_of(x, partition)?;
        let kind = match op {
            "upsum" => Kind::Upper,
            "downsum" => Kind::Lower,
            _ => Kind::Tagged,
        };
        let tags = match rest.first().filter(|_| kind == Kind::Tagged) {
            Some(z) => tags(x, z, &nodes)?,
            None => Tags::Share(0.0),
        };
        Ok(Sum {
            kind,
            name: if let Expr::Var(n) = name { n.clone() } else { String::new() },
            f: Integrand::of(x, f)?,
            tags,
            weight: rest.get(1).map(|g| Integrand::of(x, g)).transpose()?,
            written: args[1..].to_vec(),
            count: super::partition::count_expr(x, partition),
            letter: super::partition::letter(x, partition),
            nodes,
        })
    }

    /// 同じ関数・同じ選び方の、別の分割での和（分割を細かくするとき。書き並べた代表点は別の分割に使えないので `None`）
    pub fn on(&self, nodes: &Nodes) -> Option<Sum> {
        let tags = match &self.tags {
            _ if self.kind != Kind::Tagged => Tags::Share(0.0),
            Tags::Share(s) => Tags::Share(*s),
            Tags::Chosen(c) => Tags::Chosen(Rc::new(c.on(nodes)?)),
            _ => return None,
        };
        Some(Sum { tags, nodes: nodes.clone(), count: None, letter: None, ..self.clone() })
    }

    /// 同じ関数・同じ分割の、割合 s の所を選んだ和
    pub fn with_share(&self, s: f64) -> Sum {
        Sum { kind: Kind::Tagged, tags: Tags::Share(s), ..self.clone() }
    }

    /// 任意の代表点か
    pub fn arbitrary(&self) -> bool {
        self.kind == Kind::Tagged && matches!(&self.tags, Tags::Chosen(c) if c.arbitrary())
    }

    /// 代表点が小区間の中の決まった割合なら、その割合
    pub fn share(&self) -> Option<f64> {
        match &self.tags {
            Tags::Share(s) => Some(*s),
            Tags::Chosen(c) => c.nodes().and(match c.rule {
                Rule::Left => Some(0.0),
                Rule::Right => Some(1.0),
                Rule::Middle => Some(0.5),
                Rule::Share(s) => Some(s),
                _ => None,
            }),
            _ => None,
        }
    }

    /// 番号の式・並びで決めた代表点が、どの小区間でも同じ割合の所なら、その割合（調べるのは [`KEPT`] 個まで）
    pub(super) fn even_share(&self, x: &mut Expander) -> Option<f64> {
        let mut found: Option<f64> = None;
        for k in 1..=self.nodes.count().min(KEPT) {
            let t = self.tag(x, k).ok()?;
            let (v, a, b) = (number(x, &t).ok()?, self.nodes.at(k - 1), self.nodes.at(k));
            if b <= a {
                continue;
            }
            let s = (v - a) / (b - a);
            // 小区間の外・割合が番号で変わる
            if !(-1e-9..=1.0 + 1e-9).contains(&s) || found.is_some_and(|f| (f - s).abs() > 1e-9 * (1.0 + a.abs().max(b.abs()) / (b - a))) {
                return None;
            }
            found = found.or(Some(s));
        }
        found.map(|s| [0.0, 0.5, 1.0].into_iter().find(|n| (n - s).abs() <= 1e-9).unwrap_or(s))
    }

    /// 代表点の取り方と、それをどこで決めているか（「左端（ζₖ = … の行で決まっています）」）。値を足す和でなければ `None`
    pub fn manner(&self, x: &mut Expander) -> Option<String> {
        if self.kind != Kind::Tagged {
            return None;
        }
        let greek = super::choice::greek;
        let by_rule = |x: &mut Expander, other: &str| self.even_share(x).map_or(other.to_string(), super::choice::share_name);
        Some(match &self.tags {
            Tags::Chosen(c) if c.index.is_none() => format!("{}（{} ∈ … の行で選びます）", c.rule.label(), greek(c.name())),
            Tags::Chosen(c) => format!("{}（{}ₖ ∈ … の行で選びます）", c.rule.label(), greek(c.name())),
            Tags::Share(s) if !self.written.is_empty() => format!("{}（代表点を書いていないので）", super::choice::share_name(*s)),
            Tags::Share(s) => format!("{}（式に書いたとおり）", super::choice::share_name(*s)),
            Tags::Term(_, Expr::Index { name, index }) if matches!(**index, Expr::Var(_)) && !super::partition::is_letter(x, name) => {
                format!("{}（{}ₖ = … の行で決まっています）", by_rule(x, "式のとおり"), greek(name))
            }
            Tags::Term(..) => format!("{}（式に書いたとおり）", by_rule(x, "式の点")),
            Tags::Items(_) => self.even_share(x).map_or("1 つずつ書いた点".into(), |s| format!("{}（1 つずつ書いた点）", super::choice::share_name(s))),
        })
    }

    /// k 番目の代表点の式
    pub fn tag(&self, x: &mut Expander, k: usize) -> Result<Expr, String> {
        Ok(match &self.tags {
            Tags::Share(s) => between(&self.nodes, k, *s),
            Tags::Chosen(c) if c.index.is_none() => c.at(x, None)?.value,
            Tags::Chosen(c) => c.expr(x, k as i64)?,
            Tags::Items(v) => v[k - 1].clone(),
            Tags::Term(v, e) => x.scalar(&e.substitute(&|n| (n == v).then_some(num(k as f64))))?,
        })
    }

    /// k 番目の小片の大きさの式
    pub fn size(&self, k: usize) -> Expr {
        match &self.weight {
            None => self.nodes.width(k),
            Some(g) => bin(BinOp::Sub, g.at(&self.nodes.expr(k)), g.at(&self.nodes.expr(k - 1))),
        }
    }

    /// 和の項（展開する前の式）。任意の選び方の計算（[`super::choice::reach`]）の間は、代表点は動く記号
    pub fn terms(&self, x: &mut Expander) -> Result<Vec<Expr>, String> {
        (1..=self.nodes.count()).map(|k| Ok(bin(BinOp::Mul, self.f.at(&self.tag(x, k)?), self.size(k)))).collect()
    }

    /// 選んだ元の行の名前のまま書いた項 $f(\zeta_k)\cdot$ 大きさ。代表点がこの分割の小区間を選ぶ行でなければ `None`
    pub fn named_terms(&self, x: &mut Expander) -> Option<Vec<Expr>> {
        let Tags::Chosen(c) = &self.tags else { return None };
        let own = choices_of(x, &Expr::Var(c.name().into())).ok()??;
        if own.index.is_none() || own.nodes().is_some() && !own.nodes().is_some_and(|d| same(d, &self.nodes)) {
            return None;
        }
        let tag = |k: usize| Expr::Index { name: c.name().into(), index: Box::new(num(k as f64)) };
        Some((1..=self.nodes.count()).map(|k| bin(BinOp::Mul, self.f.at(&tag(k)), self.size(k))).collect())
    }

    /// 等分のときの、番号 `k` と区間の数 `n` の式で書いた代表点と小片の大きさ（等分でない・規則の無い選び方なら `None`）
    pub fn general(&self, k: &Expr, n: &Expr) -> Option<(Expr, Expr)> {
        let share = self.share()?;
        let (a, b, _) = self.nodes.even()?;
        // −2 は数に（$2--2$ と書かない）
        let whole = |e: Expr| match e {
            Expr::Neg(v) if matches!(*v, Expr::Num(_)) => num(if let Expr::Num(v) = *v { -v } else { 0.0 }),
            e => e,
        };
        let (a, b) = (whole(a), whole(b));
        let at = |s: f64| even_point(&a, &b, k, n, s - 1.0);
        let size = match &self.weight {
            None => even_width(&a, &b, n),
            Some(g) => bin(BinOp::Sub, g.at(&at(1.0)), g.at(&at(0.0))),
        };
        Some((at(share), size))
    }

    /// 値の式（ふつうは数。座標などの文字を使う関数・任意の選び方の計算の間は、項を足した式）
    pub fn value(&self, x: &mut Expander) -> Result<Expr, String> {
        if self.kind != Kind::Tagged {
            let e = self.extremes(x)?;
            return Ok(e.told(self.kind));
        }
        let n = self.nodes.count();
        let first = self.tag(x, 1)?;
        let mut vars = Vec::new();
        first.collect_vars(&mut vars);
        let moving = vars.iter().any(|v| v.starts_with('?'));
        let f = self.f.program(x);
        let g = self.weight.as_ref().and_then(|g| g.program(x));
        let free = !moving && f.is_none() && {
            let t = x.scalar(&bin(BinOp::Mul, self.f.at(&first), self.size(1)))?;
            let mut vars = Vec::new();
            t.collect_vars(&mut vars);
            vars.iter().any(|v| !x.params.contains_key(v))
        };
        if n > DIRECT && !moving && (f.is_some() || free) && self.weight.is_none() {
            // 一般項があれば、今までの Σ（項の数に上限なし・時間で区切る）
            if let Some((at, size)) = self.general(&Expr::Var(POINT.into()), &num(n as f64)) {
                let body = bin(BinOp::Mul, self.f.at(&at), size);
                return x.scalar(&Expr::Binder { op: "sum".into(), var: POINT.into(), args: vec![num(1.0), num(n as f64)], body: Box::new(body) });
            }
        }
        if moving || free {
            let mut parts = Vec::new();
            for t in self.terms(x)? {
                parts.push(x.scalar(&t)?);
            }
            return Ok(balanced(&parts));
        }
        let key = crate::timing::digest(&[&"riemann.tagged", self, x.params, &crate::expand::current_defs(), &super::settings()]);
        let (mut done, mut sum) = match resume::<(usize, accurate::Sum)>(&key) {
            Resumed::Done(v) => v,
            Resumed::Paused(v) => {
                partial(v.0, n);
                let out = v.1.value();
                save(&key, v, false);
                return Ok(num(out));
            }
            Resumed::Continue(v) => v.unwrap_or_default(),
        };
        let job = crate::timing::job();
        while done < n {
            let k = done + 1;
            sum.add(self.height(x, f.as_ref(), k)? * self.size_number(x, g.as_ref(), k)?);
            done = k;
            if k % 64 == 0 && k < n && job.out_of_time() {
                partial(k, n);
                let v = sum.value();
                save(&key, (done, sum), false);
                return Ok(num(v));
            }
        }
        let v = sum.value();
        save(&key, (done, sum), true);
        Ok(num(v))
    }

    /// 小区間 `ks` の代表点と、そこでの値（絵に使う。値の無い所は NaN）
    pub fn heights(&self, x: &mut Expander, ks: &[usize]) -> Vec<(f64, f64)> {
        let f = self.f.program(x);
        ks.iter()
            .map(|&k| {
                let at = self.tag(x, k).and_then(|t| number(x, &t)).unwrap_or(f64::NAN);
                (at, self.height(x, f.as_ref(), k).unwrap_or(f64::NAN))
            })
            .collect()
    }

    /// k 番目の代表点での値
    fn height(&self, x: &mut Expander, f: Option<&Program>, k: usize) -> Result<f64, String> {
        let at = self.tag(x, k)?;
        let v = match f {
            Some(p) => eval(p, number(x, &at)?),
            None => number(x, &self.f.at(&at))?,
        };
        if v.is_nan() { Err(format!("代表点 {} で、関数の値がありません", short(number(x, &at)?))) } else { Ok(v) }
    }

    fn size_number(&self, x: &mut Expander, g: Option<&Program>, k: usize) -> Result<f64, String> {
        let (a, b) = (self.nodes.at(k - 1), self.nodes.at(k));
        match (&self.weight, g) {
            (None, _) => Ok(b - a),
            (_, Some(p)) => Ok(eval(p, b) - eval(p, a)),
            _ => number(x, &self.size(k)),
        }
    }

    /// 上の和と下の和: 小区間ごとの上限・下限に、小片の大きさを掛けて足す（時間で区切って続きから）
    pub fn extremes(&self, x: &mut Expander) -> Result<Extremes, String> {
        let n = self.nodes.count();
        let key = crate::timing::digest(&[&"riemann.extremes", &self.f, &self.weight, &self.nodes, x.params, &crate::expand::current_defs()]);
        let g = self.weight.as_ref().and_then(|g| g.program(x));
        let (mut r, paused) = match resume::<Running>(&key) {
            Resumed::Done(r) => (r, false),
            Resumed::Paused(r) => (r, true),
            Resumed::Continue(r) => (r.unwrap_or_else(Running::start), false),
        };
        let body = self.f.at(&Expr::Var(POINT.into()));
        let job = crate::timing::job();
        while r.done < n && !paused {
            let k = r.done + 1;
            let c = reach_on(x, &body, POINT, &self.nodes.expr(k - 1), &self.nodes.expr(k)).map_err(|e| self.named(e, k))?;
            let w = self.size_number(x, g.as_ref(), k)?;
            r.add(&c, w);
            if k % 16 == 0 && job.out_of_time() {
                break;
            }
        }
        if r.done < n {
            partial(r.done, n);
        }
        let out = r.finished();
        let done = r.done == n;
        save(&key, r, done);
        Ok(out)
    }

    fn named(&self, e: String, k: usize) -> String {
        if e == "座標を使う式" {
            return "上の和・下の和の関数は、1 つの変数の式にしてください（決まっていない文字があります）".into();
        }
        format!("{k} 番目の小区間 [{}, {}]: {e}", short(self.nodes.at(k - 1)), short(self.nodes.at(k)))
    }

    /// 代表点が入っていない初めの小区間（番号と代表点）
    pub fn outside(&self, x: &mut Expander) -> Option<(usize, f64)> {
        if matches!(self.tags, Tags::Share(_)) || self.kind != Kind::Tagged {
            return None;
        }
        let near = 1e-9 * self.nodes.mesh();
        for k in 1..=self.nodes.count().min(KEPT) {
            let t = self.tag(x, k).ok()?;
            let v = number(x, &t).ok()?;
            if v < self.nodes.at(k - 1) - near || v > self.nodes.at(k) + near {
                return Some((k, v));
            }
        }
        None
    }

    /// $\int_a^b f$ の値（スティルチェス・計算できないものは `None`）
    pub fn integral(&self, x: &mut Expander) -> Option<f64> {
        if self.weight.is_some() {
            return None;
        }
        let n = self.nodes.count();
        let body = self.f.at(&Expr::Var(POINT.into()));
        let e = Expr::Binder { op: "int".into(), var: POINT.into(), args: vec![self.nodes.expr(0), self.nodes.expr(n)], body: Box::new(body) };
        crate::expand::isolated(|| number(x, &e)).ok().filter(|v| v.is_finite())
    }
}

/// 途中までの和の知らせ
fn partial(k: usize, n: usize) {
    note_unfinished(&format!("小区間 {k} 個目まで"));
    add_note(&format!("途中の値（小区間 {n} 個のうち {k} 個まで）"));
}

/// 和の丸め（12 桁より下）を取る
pub(super) fn tidy(v: f64) -> f64 {
    if !v.is_finite() || v == 0.0 {
        return v;
    }
    let c: f64 = plain(v).parse().unwrap_or(v);
    if (c - v).abs() <= 1e-13 * v.abs() { c } else { v }
}

/// 項を足した式（深くならないように、半分ずつ）
fn balanced(parts: &[Expr]) -> Expr {
    match parts {
        [] => num(0.0),
        [one] => one.clone(),
        many => {
            let (a, b) = many.split_at(many.len() / 2);
            bin(BinOp::Add, balanced(a), balanced(b))
        }
    }
}

/// 小区間 k の、割合 s の所の式
fn between(d: &Nodes, k: usize, s: f64) -> Expr {
    if s == 0.0 {
        return d.expr(k - 1);
    }
    if s == 1.0 {
        return d.expr(k);
    }
    let (a, b) = (d.at(k - 1), d.at(k));
    let v = a + (b - a) * s;
    // 短い小数で書けるときは、その値
    let t = plain(v);
    if let Some(c) = t.parse::<f64>().ok().filter(|c| t.len() <= 10 && (c - v).abs() <= 2.0 * f64::EPSILON * v.abs()) {
        return num(c);
    }
    if s == 0.5 {
        return bin(BinOp::Div, bin(BinOp::Add, d.expr(k - 1), d.expr(k)), num(2.0));
    }
    bin(BinOp::Add, bin(BinOp::Mul, num(tidy(1.0 - s)), d.expr(k - 1)), bin(BinOp::Mul, num(s), d.expr(k)))
}

fn whole(e: &Expr) -> Option<f64> {
    if let Expr::Num(v) = e { (v.fract() == 0.0 && v.abs() < 9e15).then_some(*v) } else { None }
}

fn gcd(a: f64, b: f64) -> f64 {
    let (mut a, mut b) = (a.abs(), b.abs());
    while b >= 1.0 {
        (a, b) = (b, a % b);
    }
    a.max(1.0)
}

/// $w\cdot p/q$ を、数どうしは約分して書く
fn scaled(w: Expr, p: Option<Expr>, q: Expr) -> Expr {
    // 2π·p/4 は π·p/2 に
    if let (Expr::Bin(BinOp::Mul, a, rest), Some(b)) = (&w, whole(&q)) {
        if let Some(a) = whole(a).filter(|a| *a != 0.0 && gcd(*a, b) > 1.0) {
            let g = gcd(a, b);
            let w = if a == g { (**rest).clone() } else { bin(BinOp::Mul, num(a / g), (**rest).clone()) };
            return scaled(w, p, num(b / g));
        }
    }
    // 4·p/(2n) は 2·p/n に
    if let (Some(a), Expr::Bin(BinOp::Mul, b, rest)) = (whole(&w), &q) {
        if let Some(b) = whole(b).filter(|b| a != 0.0 && gcd(a, *b) > 1.0) {
            let g = gcd(a, b);
            let q = if b == g { (**rest).clone() } else { bin(BinOp::Mul, num(b / g), (**rest).clone()) };
            return scaled(num(a / g), p, q);
        }
    }
    let (w, q) = match (whole(&w), whole(&q)) {
        (Some(a), Some(b)) if a != 0.0 => {
            let g = gcd(a, b);
            (num(a / g), num(b / g))
        }
        _ => (w, q),
    };
    let one = |e: &Expr| matches!(e, Expr::Num(v) if *v == 1.0);
    let top = match p {
        Some(p) if one(&w) => p,
        Some(p) => bin(BinOp::Mul, w, p),
        None => w,
    };
    if one(&q) { top } else { bin(BinOp::Div, top, q) }
}

/// 区間の長さ $b-a$
fn length(a: &Expr, b: &Expr) -> Expr {
    match (a, b) {
        (Expr::Num(p), Expr::Num(q)) => num(tidy(q - p)),
        (Expr::Num(p), _) if *p == 0.0 => b.clone(),
        _ => bin(BinOp::Sub, b.clone(), a.clone()),
    }
}

/// 等分の点 $a+\frac{(b-a)(k+c)}n$（c = 0 が右端・−1 が左端・−1/2 が真ん中）
fn even_point(a: &Expr, b: &Expr, k: &Expr, n: &Expr, c: f64) -> Expr {
    let (top, under) = if c == 0.0 {
        (k.clone(), n.clone())
    } else if c == -0.5 {
        let double = whole(n).map_or_else(|| bin(BinOp::Mul, num(2.0), n.clone()), |n| num(2.0 * n));
        (bin(BinOp::Sub, bin(BinOp::Mul, num(2.0), k.clone()), num(1.0)), double)
    } else {
        (bin(BinOp::Sub, k.clone(), num(tidy(-c))), n.clone())
    };
    let step = scaled(length(a, b), Some(top), under);
    if matches!(a, Expr::Num(v) if *v == 0.0) { step } else { bin(BinOp::Add, a.clone(), step) }
}

/// 等分の幅 $\frac{b-a}n$
fn even_width(a: &Expr, b: &Expr, n: &Expr) -> Expr {
    scaled(length(a, b), None, n.clone())
}

/// 代表点の引数 ζ を読む（省けば左端）
fn tags(x: &mut Expander, e: &Expr, nodes: &Nodes) -> Result<Tags, String> {
    let n = nodes.count();
    let items = |v: Vec<Expr>| {
        if v.len() == n { Ok(Tags::Items(v)) } else { Err(format!("代表点が {} 個、小区間が {n} 個で、数が合いません", v.len())) }
    };
    if matches!(e, Expr::Text(_)) {
        return Ok(Tags::Share(0.0));
    }
    // ζ_k と書いても、ζ と同じ
    let name = match e {
        Expr::Var(n) => Some(n.clone()),
        Expr::Index { name, index } if matches!(&**index, Expr::Var(v) if !x.params.contains_key(v)) => Some(name.clone()),
        _ => None,
    };
    if let Some(name) = name {
        let shown = super::choice::greek(&name);
        if let Some(c) = choices_of(x, &Expr::Var(name.clone()))? {
            if c.index.is_none() {
                return if n == 1 { Ok(Tags::Chosen(c)) } else { Err(format!("{shown} は 1 つだけ選んだ元です（小区間ごとに選ぶなら {shown}_k ∈ [x_{{k-1}}, x_k] と書いてください）")) };
            }
            if c.nodes().is_some_and(|d| same(d, nodes)) {
                return Ok(Tags::Chosen(c));
            }
            // 別の分割で決めた選び方は、同じ規則をこの分割に使う
            if let Some(c) = c.on(nodes) {
                add_note(&format!("{shown} は、同じ選び方をこの分割の小区間に使いました"));
                return Ok(Tags::Chosen(Rc::new(c)));
            }
            let (from, to) = c.numbers();
            if from != 1 || to.is_some_and(|t| t != n as i64) {
                return Err(format!("代表点 {shown} の番号（{from} から{}）が、小区間の番号（1 から {n}）と合いません", to.map_or(String::new(), |t| format!(" {t}"))));
            }
            return Ok(Tags::Chosen(c));
        }
        if x.defs.seq(&name).is_some() {
            return Ok(Tags::Term(INDEX.into(), Expr::Index { name, index: Box::new(Expr::Var(INDEX.into())) }));
        }
        if x.defs.get(&name).is_none() && !x.params.contains_key(&name) && x.defs.views.get(&name).is_none() {
            return Err(format!("{MISSING}{shown} を決める行がありません（{shown}_k ∈ [x_{{k-1}}, x_k] の行を足してください）"));
        }
        return listed(x, &Expr::Var(name), n).and_then(items);
    }
    listed(x, e, n).and_then(items)
}

/// 書き並べた代表点（小区間が 1 つなら、数 1 つでもよい）
fn listed(x: &mut Expander, e: &Expr, n: usize) -> Result<Vec<Expr>, String> {
    match x.scalar(e)? {
        Expr::List(v, ..) => Ok(v),
        v if n == 1 => Ok(vec![v]),
        _ => Err("代表点は、小区間ごとに 1 つずつ決めてください（ζ_k ∈ [x_{k-1}, x_k] の行か、並び [0.1, 0.4, 0.9]）".into()),
    }
}

/// 決める行の無い代表点の誤りの頭（行の絵は、足すボタンを付ける）
pub(super) const MISSING: &str = "代表点 ";

/// 同じ点の分割か
pub(super) fn same(a: &Nodes, b: &Nodes) -> bool {
    let n = a.count();
    n == b.count() && a.ends() == b.ends() && (1..n).step_by(n / 1000 + 1).all(|k| a.at(k) == b.at(k))
}

/// 和の名前（1 つ目の引数）と同じ名前のスライダーがあるか
pub(crate) fn is_taken(x: &Expander, args: &[Expr]) -> bool {
    matches!(args.first(), Some(Expr::Var(name)) if x.params.contains_key(name.trim_start_matches("bar_")))
}

/// 和の名前と同じ名前のスライダーがあれば、今までどおり名前と組 (f, Δ, …) の積
fn taken(x: &mut Expander, args: &[Expr]) -> Option<Result<Val, String>> {
    if !is_taken(x, args) {
        return None;
    }
    let Expr::Var(name) = args.first()? else { return None };
    let items: Vec<Expr> = args[1..].iter().filter(|a| !matches!(a, Expr::Text(_))).cloned().collect();
    Some(x.val(&Expr::Bin(BinOp::Mul, Box::new(Expr::Var(name.trim_start_matches("bar_").into())), Box::new(Expr::Tuple(items)))))
}

fn sum(x: &mut Expander, op: &str, args: &[Expr]) -> Result<Val, String> {
    if let Some(v) = taken(x, args) {
        return v;
    }
    // 分割が 2 つ以上・図形の上の和（n 重・線・面・流束）
    if pieces::applies(x, op, args) {
        return pieces::Pieces::of(x, op, args)?.value(x).map(Val::S);
    }
    Sum::of(x, op, args)?.value(x).map(Val::S)
}

/// $R(f, \Delta, \zeta)$・$R(f, \Delta, \zeta; g)$
pub(crate) fn rsum(x: &mut Expander, args: &[Expr]) -> Result<Val, String> {
    sum(x, "rsum", args)
}

/// 上の和
pub(crate) fn upsum(x: &mut Expander, args: &[Expr]) -> Result<Val, String> {
    sum(x, "upsum", args)
}

/// 下の和
pub(crate) fn downsum(x: &mut Expander, args: &[Expr]) -> Result<Val, String> {
    sum(x, "downsum", args)
}
