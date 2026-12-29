//! 選んだ元（代表点）: `c∈[0,1]`・`{zeta}_(k)∈[x_(k-1),x_(k)]`（文書 28 の 2.3・2.3a・RL1）。
//!
//! - **行**: 決めていない名前 `c`・番号つきの `{zeta}_(k)` の ∈ の行が「A から 1 つ選ぶ」（[`claim`]・[`row`]）。座標の名前と、もう決めてある名前は
//!   今までどおり（図・真偽の行）。A は区間・その和・有限集合・条件で書いた集合・平面と空間の図形（`choice/place.rs`）
//! - **選び方**（⚙ の `pick`。[`Rule`]）: 空（手で動かす）・own（自分で決める。定義の行を待つ）・left・right・middle・share（割合 `share`）・random（種 `seed`）・max・min（関数 `by` の最大・最小の所）・
//!   rational・irrational・any（任意）。自分で動かした所は `at`・`at.3`（集合の左端から右端までの割合）、無限の集合は `raw`、平面は `px`・`py`・`pz`
//! - **ほかの機能から引く入口**: [`choices_of`]（番号 k の値・由来・一般項・任意か）、任意の選び方での式の範囲は [`reach`]、
//!   1 つの式の範囲を区間の上で求めるのは [`reach_on`]（リーマン和の項ごとの上限・下限）
//! - 余った番号 k を並べる行 `f({zeta}_(k))`・`[x_(k-1),x_(k)]` は `choice/index.rs`、任意（2.3a）の計算は `choice/reach.rs`
//! - 行 `ζ=[0.1,0.4,0.9]` は、今までどおり数の並び（番号は 1 から）
//! - テストは `core/tests/view_choice.rs`

use std::cell::{Cell, RefCell};
use std::rc::Rc;

use super::partition::{nodes_of, plain, short, shown_name, subscript, Nodes};
use super::{unwritten, Claim, Known, Row, Settings, Shaped, Use};
use crate::expand::{Defs, Expander, Val};
use crate::functions::Func;
use crate::parser::{BinOp, Expr, Formula, SetE};
use crate::scene::{Act, Action, InputPoint, Label, Layer, Role, Scene, Write, BREAK, P3};
use fieldnum::rng::{name_id, unit};

pub(crate) mod index;
pub(crate) mod place;
pub(crate) mod reach;

pub(crate) use reach::{choiceinf, choicemax, choicemin, choicesup, NEEDS_NUMBERS};
#[allow(unused_imports)]
pub(crate) use reach::{reach, reach_on, Reach};

mod balls;
pub(crate) mod linear;
use place::{dist, Class, Piece, Place, Region};

const LABEL: &str = "選んだ元";
/// 集合の文の中の番号の文字（利用者の文字とぶつからない名前）
const INDEX: &str = "choiceindex";
/// 名前を付ける点の数の目安（数の上限ではない）
const LABELS: i64 = 10;
/// 説明の文に並べる値の数
const SHOWN: i64 = 8;
/// 図で 1 本に見える細かさ（表示範囲の幅の分の 1）
const FINE: i64 = 4000;
/// 終わりの無い番号の、図に出す数
const ENDLESS: i64 = 20;

// ---------------------------------------------------------------------------
// 行を引き受ける
// ---------------------------------------------------------------------------

/// 選んだ元の行の中身
#[derive(Debug, Clone)]
struct Spec {
    name: String,
    /// 番号の文字（番号つきのとき）
    index: Option<String>,
    /// ∈ の右の文（番号の文字は [`INDEX`] に替えてある）
    set: String,
}

/// 括弧の外の文字か
fn outside(text: &str, any: &str) -> bool {
    let mut depth = 0i32;
    text.chars().any(|c| {
        match c {
            '(' | '[' | '⟦' | '⦃' => depth += 1,
            ')' | ']' | '⟧' | '⦄' => depth -= 1,
            _ => {}
        }
        depth == 0 && any.contains(c)
    })
}

/// 左辺の名前と、番号の文字
fn left_name(text: &str) -> Option<(String, Option<String>)> {
    let t = text.trim();
    let word = |n: &str| !n.is_empty() && n.chars().all(|c| c.is_ascii_alphanumeric()) && n.starts_with(|c: char| c.is_ascii_alphabetic());
    if let Some((base, sub)) = t.split_once("_(") {
        let var = sub.strip_suffix(')')?.trim();
        let name = unwritten(base);
        let one = var.len() == 1 && var.chars().all(|c| c.is_ascii_alphabetic());
        // t_k・θ_k は座標ではない（x_k・y_k は、分割の点の文字）
        let free = crate::expand::definable(&name) || matches!(name.as_str(), "t" | "u" | "v" | "r" | "theta" | "phi" | "rho");
        // τ_k・σ_k は、画面からは波括弧つきの {tau}_(k) で届く（番号の無い τ は tau）
        let same = [super::written(&name), format!("{{{name}}}")].contains(&base.replace(' ', ""));
        return (one && word(&name) && free && same).then(|| (name, Some(var.to_string())));
    }
    let name = unwritten(t);
    let same = super::written(&name).replace(' ', "") == t.replace(' ', "");
    (same && word(&name) && crate::expand::definable(&name) && name != "r").then_some((name, None))
}

fn read(line: &str) -> Option<Spec> {
    let (left, right) = line.split_once('∈')?;
    let (name, index) = left_name(left)?;
    let right = right.trim();
    // 集合 1 つだけの右辺（関係・論理・条件の並び・商の集合が続けば、今までの読み）
    if right.is_empty() || outside(right, "=<>≤≥≠∈∉∋⊂⊆⊊⊃⊇∧∨¬⇒⇐⇔∼,;:/") {
        return None;
    }
    // 伸ばした数の集合 2ℤ+1・余りの集合は、今までの読み（隣に集合の演算か端だけがある ℤ・ℕ・ℚ なら、選ぶ集合）
    let chars: Vec<char> = right.chars().filter(|c| !c.is_whitespace()).collect();
    if chars.contains(&'ℂ') {
        return None;
    }
    let beside = |k: Option<usize>| k.and_then(|k| chars.get(k)).is_none_or(|c| "∩∪∖()[]⦃⦄∣".contains(*c));
    if chars.iter().enumerate().any(|(k, c)| "ℤℕℚ".contains(*c) && !(beside(k.checked_sub(1)) && beside(Some(k + 1)))) {
        return None;
    }
    let set = match &index {
        Some(k) => index::replaced(right, k, &format!("{{{INDEX}}}"))?,
        None => right.to_string(),
    };
    Some(Spec { name, index, set })
}

/// 選んだ元の行を引き受ける（スライダー・ほかの機能の名前なら引き受けない。ほかの行が決めた名前は [`elsewhere`]）
pub fn claim(line: &str, known: &Known) -> Option<Claim> {
    if !line.contains('∈') {
        return None;
    }
    let spec = read(line)?;
    if known.params.contains_key(&spec.name) || spec.index.is_none() && crate::matrix_letters::scalars::loose(&spec.name) {
        return None;
    }
    let mut c = Claim::new(LABEL, line, &[&spec.name]);
    c.value = Some(value);
    c.data = Some(Rc::new(spec));
    Some(c)
}

/// 引き受けた行の名前を、ほかの行 `lines` が別の決め方（`P=(1,0)`・`X∼N(0,1)`・`f(x)=…`・`a_(n+1)=…`）で決めているか
pub(crate) fn elsewhere(c: &Claim, lines: &[&str]) -> bool {
    c.label == LABEL
        && lines.iter().any(|l| {
            l.split(['=', '∼']).next().filter(|left| left.len() < l.len() && !left.contains(['∈', '<', '>', '∣'])).is_some_and(|left| {
                let base = left.trim();
                let base = base.strip_prefix("@arrow").unwrap_or(base).trim();
                // f(x)・a_(n+1)・X,Y の名前
                base.split(',').any(|b| {
                    let head = b.trim();
                    let head = head.split_once("_(").map_or(head, |h| h.0);
                    let head = if head.starts_with('{') { head.split_once('}').map_or(head, |h| if h.1.starts_with('_') { head } else { h.0 }) } else { head.split_once('(').map_or(head, |h| h.0) };
                    unwritten(head) == c.name()
                })
            })
        })
}

/// 名前を、数・関数・集合・数列の定義が決めているか（行を読む入口で）
pub(crate) fn decided(c: &Claim, defs: &Defs) -> bool {
    c.label == LABEL && (defs.get(c.name()).is_some() || defs.seq(c.name()).is_some() || crate::expand::is_set_name(c.name()))
}

fn spec_of(c: &Claim) -> Option<&Spec> {
    c.data.as_ref().and_then(|d| d.downcast_ref::<Spec>())
}

/// 式が、選んだ元の名前を使うか
pub(crate) fn mentioned(e: &Expr) -> bool {
    let defs = crate::expand::current_defs();
    if !defs.views.iter().any(is_choice) {
        return false;
    }
    let chosen = |n: &str| defs.views.get(n).is_some_and(is_choice) || crate::expand::split_subscript(n).is_some_and(|(h, _)| defs.views.get(h).is_some_and(is_choice));
    let found = Cell::new(false);
    let _ = e.rewrite(&|n| {
        found.set(found.get() || matches!(n, Expr::Var(v) if chosen(v)) || matches!(n, Expr::Index { name, .. } if chosen(name)));
        None
    });
    found.get()
}

/// 描いた行が使った、番号の無い選んだ元の注（真偽が、選んだ値での答えであること）
pub(crate) fn told() -> Option<String> {
    let used = crate::expand::used();
    let defs = crate::expand::current_defs();
    let names: Vec<String> = defs.views.iter().filter(|c| is_choice(c) && spec_of(c).is_some_and(|s| s.index.is_none()) && used.iter().any(|u| u == c.name())).map(|c| shown_name(c.name())).collect();
    (!names.is_empty()).then(|| format!("{} は、選んだ元の今の値で調べました", names.join("・")))
}

/// 選んだ元の行か
pub(crate) fn is_choice(c: &Claim) -> bool {
    c.label == LABEL
}

// ---------------------------------------------------------------------------
// 選び方
// ---------------------------------------------------------------------------

/// 選び方
#[derive(Debug, Clone, PartialEq)]
pub(crate) enum Rule {
    /// 自分で（つかんで動かす。まだ動かしていない番号は真ん中）
    Hand,
    /// 自分で決める（定義の行 `ζ_k=…` を書く。あればそれが選び方になるので、ここに来るのは、まだ書いていないとき）
    Own,
    Left,
    Right,
    Middle,
    /// 割合 θ（0 が左端・1 が右端）
    Share(f64),
    /// 乱数（種）
    Random(u64),
    /// 関数の最大（真）か最小の所と、関数の名前
    Best(bool, String),
    Rational,
    Irrational,
    /// 任意（1 つに決めない。図には、自分で選んだ所を 1 つの例として出す）
    Any,
}

impl Rule {
    fn read(s: &Settings) -> Rule {
        match s.text("pick").unwrap_or("").trim() {
            "left" => Rule::Left,
            "right" => Rule::Right,
            "middle" => Rule::Middle,
            "share" => Rule::Share(s.number("share", 0.5).clamp(0.0, 1.0)),
            "random" => Rule::Random(s.number("seed", 1.0).abs().floor().min(9e15) as u64),
            k @ ("max" | "min") => Rule::Best(k == "max", s.text("by").unwrap_or("").trim().into()),
            "rational" => Rule::Rational,
            "irrational" => Rule::Irrational,
            "any" => Rule::Any,
            "own" => Rule::Own,
            _ => Rule::Hand,
        }
    }

    /// 画面に出す名前
    pub fn label(&self) -> String {
        match self {
            Rule::Hand => "手で動かす".into(),
            Rule::Own => "自分で決める".into(),
            Rule::Left => "左端".into(),
            Rule::Right => "右端".into(),
            Rule::Middle => "真ん中".into(),
            Rule::Share(s) => share_name(*s),
            Rule::Random(_) => "乱数".into(),
            Rule::Best(max, f) => format!("{f} が{}の所", if *max { "最大" } else { "最小" }),
            Rule::Rational => "有理数から".into(),
            Rule::Irrational => "無理数から".into(),
            Rule::Any => "任意".into(),
        }
    }
}

/// 小区間の中の割合の名前
pub(crate) fn share_name(s: f64) -> String {
    match s {
        0.0 => "左端".into(),
        0.5 => "真ん中".into(),
        1.0 => "右端".into(),
        s => format!("割合 {}", short(s)),
    }
}

/// 選んだ 1 つの元
#[derive(Debug, Clone)]
pub(crate) struct Pick {
    /// 値の式（端は書いた形のまま、有理数は分数、無理数は「有理数 ＋ √2 の倍数」。平面・空間の点は組）
    pub value: Expr,
    /// 値の数（成分ごと）
    pub at: Vec<f64>,
}

/// 小区間 $[x_{k-1}, x_k]$ そのもの（ℚ・無理数・端の開閉だけが違ってもよい）
#[derive(Debug, Clone)]
struct Cells {
    nodes: Nodes,
    lo_open: bool,
    hi_open: bool,
    class: Class,
}

/// 選んだ元の全部（番号つきなら番号ごと）。点は番号から直に計算するので、番号の数に上限が無い
#[derive(Debug, Clone)]
pub(crate) struct Choices {
    name: String,
    pub rule: Rule,
    /// 番号の文字（番号の無い `c∈A` なら `None`）
    pub index: Option<String>,
    set: SetE,
    cells: Option<Cells>,
    /// 番号の始まりと終わり（終わりが無ければ `None`）
    first: i64,
    last: Option<i64>,
    settings: Settings,
}

fn num(v: f64) -> Expr {
    Expr::Num(v)
}

fn bin(op: BinOp, a: Expr, b: Expr) -> Expr {
    Expr::Bin(op, Box::new(a), Box::new(b))
}

/// p/q の式
fn fraction(p: f64, q: f64) -> Expr {
    if q == 1.0 { num(p) } else { bin(BinOp::Div, num(p), num(q)) }
}

/// 手で動かした数の、割合の計算の丸めを取る（12 桁）
fn clean(v: f64) -> f64 {
    plain(v).parse().unwrap_or(v)
}

/// 開いた区間 (a, b) の、分母がいちばん小さい分数（分母 1 が 2 つ以上なら、真ん中に近い整数）
pub(crate) fn simplest(a: f64, b: f64) -> Option<(f64, f64)> {
    if a.is_nan() || b.is_nan() || a >= b {
        return None;
    }
    let (lo, hi) = (a.floor() + 1.0, b.ceil() - 1.0);
    if lo <= hi {
        let middle = if a.is_finite() && b.is_finite() { (0.5 * (a + b)).round() } else if a.is_finite() { lo } else if b.is_finite() { hi } else { 0.0 };
        return Some((middle.clamp(lo, hi), 1.0));
    }
    if a < 0.0 {
        return simplest(-b, -a).map(|(p, q)| (-p, q));
    }
    // 0 ≤ a < b で、間に整数が無い: 0/1 と 1/0 の間を、分子どうし・分母どうしを足した分数で分けていくと、初めて区間に入るものが
    // いちばん簡単。逆数を取ると丸めで端そのものを拾う（(2/3, 3/4) で 3/4）ので、分数の値だけを比べる。端から丸めの大きさまでは端とみなす
    let edge = (4.0 * f64::EPSILON * b).min(0.25 * (b - a));
    let (a, b) = (a + edge, b - edge);
    let step = |(p, q): (f64, f64), (r, s): (f64, f64), k: f64| (p + k * r, q + k * s);
    // `from + k·by` が `outside` でいる一番大きい k（倍々に進めてから、二分して決める）
    let farthest = |from: (f64, f64), by: (f64, f64), outside: &dyn Fn(f64) -> bool| -> Option<f64> {
        let holds = |k: f64| {
            let (p, q) = step(from, by, k);
            outside(p / q)
        };
        let (mut k, mut over) = (1.0, 2.0);
        while holds(over) {
            (k, over) = (over, 2.0 * over);
            if over > 9e15 {
                return None;
            }
        }
        while over - k > 1.0 {
            let m = (0.5 * (k + over)).floor();
            if holds(m) {
                k = m;
            } else {
                over = m;
            }
        }
        Some(k)
    };
    let (mut low, mut high) = ((0.0, 1.0), (1.0, 0.0));
    loop {
        let (p, q) = step(low, high, 1.0);
        if p > 9e15 || q > 9e15 {
            return None;
        }
        let v = p / q;
        if v <= a {
            low = step(low, high, farthest(low, high, &|v| v <= a)?);
        } else if v >= b {
            high = step(high, low, farthest(high, low, &|v| v >= b)?);
        } else {
            return Some((p, q));
        }
    }
}

/// 区間 (a, b) の無理数: 分母がいちばん小さい分数 ＋ √2 の小さい倍数
fn irrational(a: f64, b: f64) -> Option<(f64, Expr)> {
    let (p, q) = simplest(a, b)?;
    let r = p / q;
    let d = (1..=15).map(|m| 10f64.powi(m)).find(|d| r + std::f64::consts::SQRT_2 / d < b)?;
    let small = bin(BinOp::Div, Expr::Call(Func::Sqrt, vec![num(2.0)]), num(d));
    let value = if p == 0.0 { small } else { bin(BinOp::Add, fraction(p, q), small) };
    Some((r + std::f64::consts::SQRT_2 / d, value))
}

/// 式が有理数か（決められなければ理由）
fn rational(e: &Expr) -> Result<bool, String> {
    crate::belongs::rational(e).unwrap_or(Err("有理数かどうかを決められません".into()))
}

fn fits(e: &Expr, v: f64, class: Class) -> Result<bool, String> {
    Ok(match class {
        Class::All => true,
        Class::Rational => rational(e)?,
        Class::Irrational => !rational(e)?,
        Class::Whole => v.fract() == 0.0,
    })
}

impl Choices {
    /// 番号の始まりと終わり（番号つきのとき）
    pub fn numbers(&self) -> (i64, Option<i64>) {
        (self.first, self.last)
    }

    /// 任意（1 つに決めない）か
    pub fn arbitrary(&self) -> bool {
        self.rule == Rule::Any
    }

    /// 選ぶ小区間 $[x_{k-1}, x_k]$ の分割（小区間から選んでいなければ `None`）
    pub fn nodes(&self) -> Option<&Nodes> {
        self.cells.as_ref().map(|c| &c.nodes)
    }

    /// 小区間のすべての点から選べるか（有理数だけ・無理数だけに決めた集合なら偽）
    pub fn unrestricted(&self) -> bool {
        self.cells.as_ref().is_some_and(|c| c.class == Class::All)
    }

    /// 行の名前
    pub fn name(&self) -> &str {
        &self.name
    }

    /// 番号 k の元の式。任意の計算（[`reach`]）の間は、動く記号
    pub fn expr(self: &Rc<Self>, x: &mut Expander, k: i64) -> Result<Expr, String> {
        one(x, self, Some(k))
    }

    /// 番号 k の元をつかんで動かしたときに書き込む、この元の行の ⚙ の鍵と、割合の下端・上端（動かせない選び方なら `None`）
    pub fn share_key(&self, x: &mut Expander, k: i64) -> Option<(String, f64, f64)> {
        let place = self.place(x, Some(k)).ok()?;
        match self.write(&place, Some(k))? {
            [Write::Share(key, a, b), ..] => Some((key, a, b)),
            _ => None,
        }
    }

    /// 選び方だけを替えたもの（同じ分割で、左端・右端などを見比べるとき）
    #[allow(dead_code)]
    pub fn with_rule(&self, rule: Rule) -> Choices {
        Choices { rule, ..self.clone() }
    }

    /// 小区間 $[x_{k-1}, x_k]$ から選んだものを、別の分割の小区間に当てはめる（分割を細かくするとき）。選び方は同じ規則、手で選んだものは
    /// 番号ごとの割合（番号が増えた分は真ん中）。小区間から選んでいなければ `None`
    #[allow(dead_code)]
    pub fn on(&self, nodes: &Nodes) -> Option<Choices> {
        let cells = self.cells.as_ref()?;
        Some(Choices { cells: Some(Cells { nodes: nodes.clone(), ..cells.clone() }), last: Some(nodes.count() as i64), ..self.clone() })
    }

    /// 番号 k の、選ぶ集合
    pub(super) fn place(&self, x: &mut Expander, k: Option<i64>) -> Result<Place, String> {
        if let Some(k) = k {
            if k < self.first || self.last.is_some_and(|l| k > l) {
                let to = self.last.map_or(String::new(), |l| format!(" から {}_{l}", shown_name(&self.name)));
                return Err(format!("選んだ元 {} の番号は {}_{}{to} までです（{}_{k} はありません）", shown_name(&self.name), shown_name(&self.name), self.first, shown_name(&self.name)));
            }
            if let Some(c) = &self.cells {
                let j = k as usize;
                let span = crate::line_set::Span::new(c.nodes.at(j - 1), c.nodes.at(j), c.lo_open, c.hi_open);
                return Ok(Place::Line { pieces: vec![Piece { span, lo: c.nodes.expr(j - 1), hi: c.nodes.expr(j) }], class: c.class, complete: true });
            }
        }
        let set = match k {
            Some(k) => substituted(&self.set, &num(k as f64)),
            None => self.set.clone(),
        };
        // 自分自身を使う集合 ζ_k ∈ [ζ_{k-1}, …] で止まらないように
        thread_local!(static DEPTH: Cell<u32> = const { Cell::new(0) });
        if DEPTH.with(|d| d.get()) > 16 {
            return Err(format!("{} の選ぶ集合が、{} 自身を使っています", shown_name(&self.name), shown_name(&self.name)));
        }
        DEPTH.with(|d| d.set(d.get() + 1));
        let out = place::place(x, &set);
        DEPTH.with(|d| d.set(d.get() - 1));
        out
    }

    /// 番号 k の元（番号の無いものは `None`）。平面・空間の点は組
    pub fn at(&self, x: &mut Expander, k: Option<i64>) -> Result<Pick, String> {
        let place = self.place(x, k)?;
        if self.rule == Rule::Own {
            return Err(self.undefined());
        }
        self.choose(x, &place, k)
    }

    /// 小区間 $[x_{k-1}, x_k]$ の点の文字 x（小区間から選んでいなければ `None`）
    fn node_name(&self) -> Option<String> {
        self.cells.as_ref()?;
        index::uses_in_set(&self.set, INDEX).into_iter().next().map(|u| u.name)
    }

    /// 「自分で決める」なのに、定義の行がまだ無い
    fn undefined(&self) -> String {
        let name = greek(&self.name);
        match &self.index {
            Some(k) => {
                let points = self.node_name().map_or(String::new(), |x| {
                    let x = greek(&x);
                    format!("。例: {name}_{k} = ({x}_({k}-1) + {x}_{k})/2")
                });
                format!("{name}_{k} の取り方がまだ決まっていません。別の行に {name}_{k} = … の式を書いてください{points}")
            }
            None => format!("{name} の値がまだ決まっていません。別の行に {name} = … を書いてください"),
        }
    }

    /// 「自分で決める」の、書き出しの行（真ん中を取る式。ここから書き換えてもらう）
    fn starter(&self, x: &mut Expander) -> Option<String> {
        match (&self.index, self.node_name()) {
            (Some(k), Some(node)) => {
                let node = tex_name(&node);
                Some(format!(r"{}_{{{k}}}=\frac{{{node}_{{{k}-1}}+{node}_{{{k}}}}}{{2}}", tex_name(&self.name)))
            }
            (None, _) => {
                let p = self.with_rule(Rule::Middle).at(x, None).ok().filter(|p| p.at.len() == 1)?;
                Some(format!("{}={}", tex_name(&self.name), short(p.at[0])))
            }
            _ => None,
        }
    }

    fn key(&self, base: &str, k: Option<i64>) -> String {
        k.map_or(base.to_string(), |k| format!("{base}.{k}"))
    }

    fn setting(&self, base: &str, k: Option<i64>) -> Option<f64> {
        self.settings.text(&self.key(base, k)).and_then(|t| t.trim().parse::<f64>().ok()).filter(|v| v.is_finite())
    }

    fn chance(&self, seed: u64, k: Option<i64>, draw: u32) -> f64 {
        unit(seed, name_id(&self.name), k.unwrap_or(0), 0, draw)
    }

    fn choose(&self, x: &mut Expander, place: &Place, k: Option<i64>) -> Result<Pick, String> {
        match place {
            Place::Line { pieces, class, .. } if place.finite() => {
                let mut items: Vec<Vec<(f64, Expr)>> = Vec::new();
                for p in pieces {
                    if fits(&p.lo, p.span.lo, *class)? {
                        items.push(vec![(p.span.lo, p.lo.clone())]);
                    }
                }
                self.listed(x, place, &items, k)
            }
            Place::Points(items) => self.listed(x, place, items, k),
            Place::Line { pieces, class, .. } => self.on_line(x, place, pieces, *class, k),
            Place::Space(r) => self.in_space(x, r, k),
        }
    }

    /// 有限個の中から
    fn listed(&self, x: &mut Expander, place: &Place, items: &[Vec<(f64, Expr)>], k: Option<i64>) -> Result<Pick, String> {
        let pick = |i: &Vec<(f64, Expr)>| {
            let at: Vec<f64> = i.iter().map(|c| c.0).collect();
            let value = if let [one] = i.as_slice() { one.1.clone() } else { Expr::Tuple(i.iter().map(|c| c.1.clone()).collect()) };
            Pick { value, at }
        };
        let want = match self.rule {
            Rule::Rational => Some(true),
            Rule::Irrational => Some(false),
            _ => None,
        };
        let mut left = Vec::new();
        for i in items {
            let mut ok = true;
            if let Some(w) = want {
                for c in i {
                    ok &= rational(&c.1)? == w;
                }
            }
            if ok {
                left.push(i);
            }
        }
        let n = left.len();
        if n == 0 {
            return Err(match want {
                Some(true) => "選ぶ集合に有理数がありません".into(),
                Some(false) => "選ぶ集合に無理数がありません".into(),
                None => "選ぶ集合が空です".into(),
            });
        }
        let nth = |s: f64| ((s * (n - 1) as f64).round() as usize).min(n - 1);
        let j = match &self.rule {
            Rule::Left => 0,
            Rule::Right => n - 1,
            Rule::Share(s) => nth(*s),
            Rule::Random(seed) => ((self.chance(*seed, k, 0) * n as f64) as usize).min(n - 1),
            Rule::Best(max, f) => {
                let score = Score::new(x, f, items[0].len())?;
                let v: Vec<f64> = left.iter().map(|i| score.at(&i.iter().map(|c| c.0).collect::<Vec<_>>())).collect();
                let good = |a: f64, b: f64| if *max { a > b } else { a < b };
                (0..n).filter(|&i| v[i].is_finite()).reduce(|a, b| if good(v[b], v[a]) { b } else { a }).ok_or(format!("{f} の値がある所がありません"))?
            }
            Rule::Hand | Rule::Any => {
                let target = match place.hull() {
                    Some((a, b)) => self.setting("at", k).map(|s| vec![a + (b - a) * s]),
                    None => self.held(k, items[0].len()),
                };
                match target {
                    Some(t) => (0..n).min_by(|&a, &b| dist(&pick(left[a]).at, &t).total_cmp(&dist(&pick(left[b]).at, &t))).unwrap_or(0),
                    None => (n - 1) / 2,
                }
            }
            _ => (n - 1) / 2,
        };
        Ok(pick(left[j]))
    }

    /// つかんで動かした平面・空間の点
    fn held(&self, k: Option<i64>, dims: usize) -> Option<Vec<f64>> {
        ["px", "py", "pz"][..dims].iter().map(|b| self.setting(b, k)).collect()
    }

    /// 区間・その和から
    fn on_line(&self, x: &mut Expander, place: &Place, pieces: &[Piece], class: Class, k: Option<i64>) -> Result<Pick, String> {
        let one = |v: f64, value: Expr| Pick { value, at: vec![v] };
        let (first, last) = (&pieces[0], &pieces[pieces.len() - 1]);
        let (a, b) = (first.span.lo, last.span.hi);
        let finite = a.is_finite() && b.is_finite();
        let whole = |v: f64| place.nearest(&[v]).map(|p| one(p[0], num(p[0]))).ok_or_else(|| "選ぶ集合に整数がありません".to_string());
        // 端の点: 入らない端・有理数だけの集合の無理数の端なら、理由を言う
        let end = |p: &Piece, left: bool| -> Result<Pick, String> {
            let (v, e, open) = if left { (p.span.lo, &p.lo, p.span.lo_open) } else { (p.span.hi, &p.hi, p.span.hi_open) };
            let side = if left { "左端" } else { "右端" };
            if v.is_infinite() {
                return if class == Class::Whole { Err(format!("選ぶ集合に{side}がありません（限りなく続きます）")) } else { Err(format!("選ぶ集合に{side}がありません（限りなく続きます）")) };
            }
            if class == Class::Whole {
                return whole(v);
            }
            if open {
                return Err(format!("{side} {} は、選ぶ集合に入りません（開いた端）", short(v)));
            }
            if !fits(e, v, class)? {
                return Err(format!("{side} {} は、選ぶ集合に入りません（{}だけの集合）", short(v), if class == Class::Rational { "有理数" } else { "無理数" }));
            }
            Ok(one(v, e.clone()))
        };
        // 全部の長さの中の割合の所（すき間は数えない）
        let along = |s: f64| -> (f64, Expr) {
            let total: f64 = pieces.iter().map(|p| p.span.hi - p.span.lo).sum();
            let mut rest = s * total;
            for p in pieces {
                let w = p.span.hi - p.span.lo;
                if rest <= w {
                    let t = if w > 0.0 { rest / w } else { 0.0 };
                    let value = if t <= 0.0 { p.lo.clone() } else if t >= 1.0 { p.hi.clone() } else { mixed(&p.lo, &p.hi, t) };
                    return (p.span.lo + w * t, value);
                }
                rest -= w;
            }
            (b, last.hi.clone())
        };
        // 有理数・無理数: いちばん広い区間から
        let from = |want: Class| -> Result<Pick, String> {
            let wide = pieces.iter().filter(|p| !p.span.is_point()).max_by(|p, q| (p.span.hi - p.span.lo).total_cmp(&(q.span.hi - q.span.lo)));
            let clash = matches!((class, want), (Class::Rational | Class::Whole, Class::Irrational) | (Class::Irrational, Class::Rational));
            let p = wide.filter(|_| !clash).ok_or(format!("選ぶ集合に{}がありません", if want == Class::Rational { "有理数" } else { "無理数" }))?;
            if class == Class::Whole {
                return whole(0.5 * (p.span.lo.max(-1e15) + p.span.hi.min(1e15)));
            }
            let found = if want == Class::Rational {
                simplest(p.span.lo, p.span.hi).map(|(n, d)| one(n / d, fraction(n, d)))
            } else {
                irrational(p.span.lo, p.span.hi).map(|(v, e)| one(v, e))
            };
            found.ok_or_else(|| "区間がせますぎて、この精度では選べません".to_string())
        };
        // 選んだ値が、有理数だけ・無理数だけの集合に入るか
        let checked = |p: Pick| -> Result<Pick, String> {
            let inside = pieces.iter().any(|q| q.span.contains(p.at[0]));
            if class == Class::Whole {
                return whole(p.at[0]);
            }
            if !inside {
                // 割合・真ん中が開いた端・すき間に当たった
                return Err(format!("{} は、選ぶ集合に入りません", short(p.at[0])));
            }
            if class != Class::All && !fits(&p.value, p.at[0], class)? {
                return Err(format!("{} は、選ぶ集合に入りません（{}だけの集合）", short(p.at[0]), if class == Class::Rational { "有理数" } else { "無理数" }));
            }
            Ok(p)
        };
        let middle = || -> Result<Pick, String> {
            match class {
                Class::Rational | Class::Irrational => from(class),
                Class::Whole => whole(if finite { 0.5 * (a + b) } else if a.is_finite() { a } else if b.is_finite() { b } else { 0.0 }),
                Class::All if finite => {
                    let (v, e) = along(0.5);
                    if pieces.iter().any(|q| q.span.contains(v)) { Ok(one(v, e)) } else { place.nearest(&[v]).map(|p| one(p[0], num(p[0]))).ok_or_else(|| "選ぶ集合が空です".into()) }
                }
                Class::All => {
                    let v = if a.is_finite() { a + 1.0 } else if b.is_finite() { b - 1.0 } else { 0.0 };
                    place.nearest(&[v]).map(|p| one(p[0], num(p[0]))).ok_or_else(|| "選ぶ集合が空です".into())
                }
            }
        };
        match &self.rule {
            Rule::Left => end(first, true),
            Rule::Right => end(last, false),
            Rule::Middle if !finite => Err("選ぶ集合が限りなく続くので、真ん中がありません".into()),
            Rule::Share(_) if !finite => Err("選ぶ集合が限りなく続くので、割合では選べません".into()),
            Rule::Middle if class == Class::All || class == Class::Whole => middle(),
            Rule::Middle => {
                let (v, e) = along(0.5);
                checked(one(v, e))
            }
            Rule::Share(s) => {
                let (v, e) = along(*s);
                checked(one(v, e))
            }
            Rule::Rational => from(Class::Rational),
            Rule::Irrational => from(Class::Irrational),
            Rule::Random(seed) => {
                let u = self.chance(*seed, k, 0);
                let v = if finite {
                    along(u).0
                } else if a.is_finite() {
                    a - u.ln()
                } else if b.is_finite() {
                    b + u.ln()
                } else {
                    (u / (1.0 - u)).ln()
                };
                match class {
                    Class::All => Ok(one(v, num(v))),
                    Class::Whole => whole(if finite { v } else { 10.0 * v }),
                    // 乱数の近くの、有理数・無理数
                    _ => {
                        let near = 1e-3 * if finite { b - a } else { 1.0 };
                        let p = pieces.iter().find(|q| q.span.contains(v)).unwrap_or(first);
                        let (lo, hi) = ((v - near).max(p.span.lo), (v + near).min(p.span.hi));
                        let found = if class == Class::Rational { simplest(lo, hi).map(|(n, d)| one(n / d, fraction(n, d))) } else { irrational(lo, hi).map(|(v, e)| one(v, e)) };
                        found.ok_or_else(|| "区間がせますぎて、この精度では選べません".to_string())
                    }
                }
            }
            Rule::Hand | Rule::Any => {
                let target = if finite { self.setting("at", k).map(|s| clean(a + (b - a) * s)) } else { self.setting("raw", k) };
                let Some(t) = target else { return middle() };
                let v = place.nearest(&[t]).ok_or("選ぶ集合に、近い点がありません")?[0];
                // 端ちょうどなら、書いた形のまま
                let value = pieces.iter().flat_map(|p| [(p.span.lo, &p.lo), (p.span.hi, &p.hi)]).find(|e| e.0 == v).map_or(num(v), |e| e.1.clone());
                match class {
                    Class::Irrational => {
                        let p = pieces.iter().find(|q| q.span.contains(v)).unwrap_or(first);
                        let near = 1e-6 * if finite { b - a } else { 1.0 };
                        irrational((v - near).max(p.span.lo), (v + near).min(p.span.hi)).map(|(v, e)| one(v, e)).ok_or_else(|| "区間がせますぎて、この精度では選べません".into())
                    }
                    Class::Rational if !fits(&value, v, class)? => from(class),
                    _ => Ok(one(v, value)),
                }
            }
            Rule::Own => Err(self.undefined()),
            Rule::Best(max, f) => self.best_on_line(x, pieces, class, *max, f),
        }
    }

    /// 関数の最大・最小の所
    fn best_on_line(&self, x: &mut Expander, pieces: &[Piece], class: Class, max: bool, f: &str) -> Result<Pick, String> {
        let score = Score::new(x, f, 1)?;
        let sign = if max { 1.0 } else { -1.0 };
        let word = if max { "最大" } else { "最小" };
        let at = |v: f64| sign * score.at(&[v]);
        if class != Class::All {
            return Err(format!("{f} が{word}の所は、有理数・無理数・整数だけの集合ではまだ探せません"));
        }
        let mut best: Option<(f64, Pick)> = None;
        // 同じ大きさなら、先に見つけたもの（端の書いた形）を残す
        let mut take = |s: f64, p: Pick| {
            if s.is_finite() && best.as_ref().is_none_or(|b| s > b.0 + 1e-12 * b.0.abs().max(1e-300)) {
                best = Some((s, p));
            }
        };
        // 開いた端に近づくときの値と、その端
        let mut open: Option<(f64, f64)> = None;
        for p in pieces {
            for (v, e, out) in [(p.span.lo, &p.lo, p.span.lo_open), (p.span.hi, &p.hi, p.span.hi_open)] {
                if !out {
                    take(at(v), Pick { value: e.clone(), at: vec![v] });
                } else if v.is_finite() {
                    // 開いた端に近づくときの値
                    let w = if p.span.hi.is_finite() && p.span.lo.is_finite() { p.span.hi - p.span.lo } else { 1.0 };
                    let s = at(if v == p.span.lo { v + 1e-9 * w } else { v - 1e-9 * w });
                    if s.is_finite() || s == f64::INFINITY {
                        if open.is_none_or(|o| s > o.0) {
                            open = Some((s, v));
                        }
                    }
                }
            }
            if p.span.is_point() {
                continue;
            }
            let (lo, hi) = (if p.span.lo.is_finite() { p.span.lo } else { p.span.hi.min(1e3) - 2e3 }, if p.span.hi.is_finite() { p.span.hi } else { p.span.lo.max(-1e3) + 2e3 });
            const N: usize = 2000;
            let xs: Vec<f64> = (1..N).map(|i| lo + (hi - lo) * i as f64 / N as f64).collect();
            let ys: Vec<f64> = score.along(&xs).into_iter().map(|v| sign * v).collect();
            for i in 0..xs.len() {
                let up = |j: Option<&f64>| j.is_none_or(|y| !(*y > ys[i]));
                if !ys[i].is_finite() || !up(i.checked_sub(1).and_then(|j| ys.get(j))) || !up(ys.get(i + 1)) {
                    continue;
                }
                // 3 分割で詰める（平らな所は、そのまま）
                let flat = |j: Option<&f64>| j.is_none_or(|y| *y == ys[i]);
                let level = flat(i.checked_sub(1).and_then(|j| ys.get(j))) && flat(ys.get(i + 1));
                let (mut a, mut b) = if level { (xs[i], xs[i]) } else { (if i == 0 { lo } else { xs[i - 1] }, *xs.get(i + 1).unwrap_or(&hi)) };
                for _ in 0..120 {
                    let (c, d) = (a + (b - a) / 3.0, b - (b - a) / 3.0);
                    if at(c) >= at(d) { b = d } else { a = c }
                }
                let v = 0.5 * (a + b);
                if !p.span.contains(v) {
                    continue;
                }
                // 見分けられない近さに簡単な分数があれば、その分数（(a+b)/2 など）
                let near = 2e-7 * (hi - lo).max(v.abs());
                let nice = simplest(v - near, v + near).map(|(n, d)| (n / d, d, fraction(n, d))).filter(|(w, d, _)| *d <= 1000.0 && p.span.contains(*w) && at(*w) >= at(v) - 1e-13 * at(v).abs().max(1e-300));
                match nice {
                    Some((w, _, e)) => take(at(w).max(at(v)), Pick { value: e, at: vec![w] }),
                    None => take(at(v), Pick { value: num(v), at: vec![v] }),
                }
            }
        }
        let (s, p) = best.ok_or(format!("{f} の値がある所がありません"))?;
        let size = pieces.iter().map(|p| p.span.hi - p.span.lo).fold(0.0, f64::max).min(1e3);
        if open.is_some_and(|o| o.0 > s + 1e-7 * s.abs().max(1.0) || (o.0 >= s - 1e-6 * s.abs().max(1.0) && (p.at[0] - o.1).abs() < 1e-6 * size)) {
            return Err(format!("{f} が{word}になる所がありません（開いた端に近づくほど{}なります）", if max { "大きく" } else { "小さく" }));
        }
        Ok(p)
    }

    /// 平面・空間の図形から
    fn in_space(&self, x: &mut Expander, r: &Region, k: Option<i64>) -> Result<Pick, String> {
        let axis = |sign: f64| reach::climb(r, &|p| sign * p[0]);
        let p = match &self.rule {
            Rule::Left => Some(axis(-1.0)),
            Rule::Right => Some(axis(1.0)),
            Rule::Random(seed) => r.samples.get(((self.chance(*seed, k, 0) * r.samples.len() as f64) as usize).min(r.samples.len() - 1)).cloned(),
            Rule::Best(max, f) => {
                let score = Score::new(x, f, r.dims)?;
                let sign = if *max { 1.0 } else { -1.0 };
                Some(reach::climb(r, &|p| sign * score.at(p)))
            }
            Rule::Own => return Err(self.undefined()),
            Rule::Middle | Rule::Share(_) => return Err("平面・空間の集合からは、左端・右端・乱数・手で動かす・関数の最大最小の所・任意で選んでください".into()),
            Rule::Rational | Rule::Irrational => return Err("平面・空間の集合からは、有理数・無理数だけではまだ選べません".into()),
            Rule::Hand | Rule::Any => {
                let target = self.held(k, r.dims).unwrap_or_else(|| {
                    if r.thin() {
                        let mut t = vec![0.0; r.dims];
                        t[0] = 1.0;
                        t
                    } else {
                        let n = r.samples.len() as f64;
                        (0..r.dims).map(|d| r.samples.iter().map(|s| s[d]).sum::<f64>() / n).collect()
                    }
                });
                r.nearest(&target)
            }
        };
        let at = p.ok_or("選ぶ集合の点を見つけられません")?;
        Ok(Pick { value: Expr::Tuple(at.iter().map(|v| num(*v)).collect()), at })
    }

    /// 一般項の式（規則で選んだときだけ）。`k` は番号の式: 左端なら $x_{k-1}$、真ん中なら $\frac{x_{k-1}+x_k}2$
    pub fn general(&self, k: &Expr) -> Option<Expr> {
        let SetE::Interval { lo, hi, .. } = &classless(&self.set) else { return None };
        let put = |e: &Expr| e.substitute(&|v| (v == INDEX).then(|| k.clone()));
        let (lo, hi) = (put(lo), put(hi));
        Some(match &self.rule {
            Rule::Left => lo,
            Rule::Right => hi,
            Rule::Middle => bin(BinOp::Div, bin(BinOp::Add, lo, hi), num(2.0)),
            Rule::Share(s) if *s == 0.0 => lo,
            Rule::Share(s) if *s == 1.0 => hi,
            Rule::Share(s) => bin(BinOp::Add, bin(BinOp::Mul, num(clean(1.0 - s)), lo), bin(BinOp::Mul, num(*s), hi)),
            _ => return None,
        })
    }

    /// 等分した分割の一般項の LaTeX: $a+\frac{(2k-1)(b-a)}{2n}$（等分でない・規則で選んでいなければ `None`）
    pub fn even_general(&self) -> Option<String> {
        let (k, cells) = (self.index.as_ref()?, self.cells.as_ref()?);
        let (a, b, n) = cells.nodes.even()?;
        let n = n as f64;
        // 分子の番号の式と、分母
        let (top, mut under) = match &self.rule {
            Rule::Left => (format!("{k}-1"), n),
            Rule::Right => (k.clone(), n),
            Rule::Middle => (format!("2{k}-1"), 2.0 * n),
            Rule::Share(s) => (format!("{k}-{}", plain(clean(1.0 - s))), n),
            _ => return None,
        };
        let zero = matches!(a, Expr::Num(v) if v == 0.0);
        let width = match (&a, &b) {
            (Expr::Num(a), Expr::Num(b)) => num(clean(b - a)),
            _ if zero => b,
            _ => crate::diff::sub(b, a.clone()),
        };
        let mut factor = None;
        match width {
            Expr::Num(w) if w.fract() == 0.0 && w < 9e15 => {
                let g = gcd(w, under);
                under /= g;
                if w / g != 1.0 {
                    factor = Some(plain(w / g));
                }
            }
            w => factor = Some(crate::ellipsis::tex_of(&w)),
        }
        let single = top.chars().count() == 1;
        let top = match factor {
            Some(f) if single && f.chars().all(|c| c.is_ascii_digit() || c == '.') => format!("{f}{top}"),
            Some(f) if single => format!("{top}\\,{f}"),
            Some(f) if f.chars().all(|c| c.is_ascii_digit() || c == '.') => format!("{f}\\left({top}\\right)"),
            Some(f) => format!("\\left({top}\\right){f}"),
            None => top,
        };
        let step = if under == 1.0 { top } else { format!("\\frac{{{top}}}{{{}}}", plain(under)) };
        Some(if zero { step } else { format!("{}+{step}", crate::ellipsis::tex_of(&a)) })
    }

    /// 選び方の説明の LaTeX（値の所に出す）。規則なら一般項、手・乱数なら値の並び、有理数・無理数からなら集合と値、任意なら集合だけ
    pub fn explain(&self, x: &mut Expander) -> Result<String, String> {
        let name = tex_name(&self.name);
        let member = match &self.index {
            Some(k) => crate::ellipsis::tex_of(&Expr::Index { name: self.name.clone(), index: Box::new(Expr::Var(k.clone())) }),
            None => name.clone(),
        };
        let index = Expr::Var(self.index.clone().unwrap_or_else(|| "k".into()));
        let set = |s: &SetE| set_tex(s, &index);
        if let Some(e) = self.general(&index) {
            let mut out = format!("{member}={}", crate::ellipsis::tex_of(&e));
            if let Some(even) = self.even_general() {
                out.push_str(&format!("={even}"));
            } else if self.index.is_none() {
                let v = short(self.at(x, None)?.at[0]);
                if !out.ends_with(&format!("={v}")) {
                    out.push_str(&format!("={v}"));
                }
            }
            return Ok(out);
        }
        if self.arbitrary() {
            return Ok(match set(&self.set) {
                Some(s) => format!("{member}\\in {s}\\ \\text{{（任意）}}"),
                None => format!("{member}\\ \\text{{（任意）}}"),
            });
        }
        let values = self.list_tex(x)?;
        let head = match (&self.rule, set(&classless(&self.set))) {
            (Rule::Rational, Some(s)) => format!("{member}\\in\\mathbb{{Q}}\\cap {s},\\ "),
            (Rule::Irrational, Some(s)) => format!("{member}\\in {s}\\setminus\\mathbb{{Q}},\\ "),
            // ℚ などの条件を行に書いた集合は、書いた形のまま
            _ if classless(&self.set) != self.set => set(&self.set).map_or(String::new(), |s| format!("{member}\\in {s},\\ ")),
            _ => String::new(),
        };
        Ok(format!("{head}{name}={values}"))
    }

    /// 値の並び $(0.1, 0.4, 0.9)$（多ければ … と個数）
    fn list_tex(&self, x: &mut Expander) -> Result<String, String> {
        let exact = matches!(self.rule, Rule::Rational | Rule::Irrational);
        if self.index.is_none() {
            return Ok(pick_tex(&self.at(x, None)?, exact));
        }
        let end = self.last.unwrap_or(i64::MAX).min(self.first + SHOWN - 1);
        let items = (self.first..=end).map(|k| self.at(x, Some(k)).map(|p| pick_tex(&p, exact))).collect::<Result<Vec<_>, _>>()?;
        let rest = match self.last {
            Some(l) if l > end => format!(",\\dots\\right)\\ \\text{{（{} 個）}}", l - self.first + 1),
            None => ",\\dots\\right)".into(),
            _ => "\\right)".into(),
        };
        Ok(format!("\\left({}{rest}", items.join(",")))
    }
}

fn gcd(a: f64, b: f64) -> f64 {
    let (mut a, mut b) = (a.abs(), b.abs());
    while b >= 1.0 {
        (a, b) = (b, a % b);
    }
    a.max(1.0)
}

/// $(1 - t) a + t b$ の式（真ん中は $\frac{a + b}2$。どちらも短い小数なら、その値）
fn mixed(a: &Expr, b: &Expr, t: f64) -> Expr {
    if let (Expr::Num(p), Expr::Num(q)) = (a, b) {
        let v = p + (q - p) * t;
        // 短い小数で書けるときだけ（1/3 などは式のまま）
        if (clean(v) - v).abs() <= 2.0 * f64::EPSILON * v.abs() && plain(v).len() <= 10 {
            return num(clean(v));
        }
    }
    if t == 0.5 {
        return bin(BinOp::Div, bin(BinOp::Add, a.clone(), b.clone()), num(2.0));
    }
    bin(BinOp::Add, bin(BinOp::Mul, num(clean(1.0 - t)), a.clone()), bin(BinOp::Mul, num(t), b.clone()))
}

/// 有理数・無理数だけの条件（ℚ ∩ …・… ∖ ℚ）を外した集合
fn classless(set: &SetE) -> SetE {
    let q = |s: &SetE| *s == SetE::Numbers('ℚ');
    match set {
        SetE::Inter(a, b) if q(a) => classless(b),
        SetE::Inter(a, b) if q(b) => classless(a),
        SetE::Diff(a, b) if q(b) => classless(a),
        s => s.clone(),
    }
}

/// 集合の中の番号の文字に、式を入れる
fn substituted(set: &SetE, k: &Expr) -> SetE {
    match crate::logic::substitute(&Formula::Set(set.clone()), &|v| (v == INDEX).then(|| k.clone())) {
        Formula::Set(s) => s,
        _ => set.clone(),
    }
}

fn tex_name(name: &str) -> String {
    crate::ellipsis::tex_of(&Expr::Var(name.into()))
}

/// 値の LaTeX: 有理数・無理数から選んだもの（`exact`）と、$\frac13$・$\sqrt2$ のような短い式は、式の形のまま。ほかは数
fn pick_tex(p: &Pick, exact: bool) -> String {
    match &p.value {
        Expr::Num(_) | Expr::Tuple(_) => {
            // 端数だけの成分（−3.7e−16）は 0
            let size = p.at.iter().fold(0.0f64, |m, v| m.max(v.abs()));
            let c: Vec<String> = p.at.iter().map(|v| short(if v.abs() < 1e-12 * size { 0.0 } else { *v })).collect();
            if let [one] = c.as_slice() { one.clone() } else { format!("\\left({}\\right)", c.join(",")) }
        }
        e if e.node_count() <= if exact { 9 } else { 3 } => crate::ellipsis::tex_of(e),
        _ => short(p.at[0]),
    }
}

/// 集合の LaTeX（条件で書いた集合は `None`）
pub(crate) fn set_tex(s: &SetE, k: &Expr) -> Option<String> {
    let e = |e: &Expr| crate::ellipsis::tex_of(&e.substitute(&|v| (v == INDEX).then(|| k.clone())));
    let end = |v: &Expr| match v.infinity_sign() {
        Some(1) => "\\infty".to_string(),
        Some(_) => "-\\infty".into(),
        None => e(v),
    };
    let pair = |a: &SetE, b: &SetE, op: &str| Some(format!("{}{op} {}", set_tex(a, k)?, set_tex(b, k)?));
    Some(match s {
        SetE::Interval { lo, hi, lo_open, hi_open } => format!("\\left{}{},{}\\right{}", if *lo_open { '(' } else { '[' }, end(lo), end(hi), if *hi_open { ')' } else { ']' }),
        SetE::Finite(v) => format!("\\left\\{{{}\\right\\}}", v.iter().map(e).collect::<Vec<_>>().join(",")),
        SetE::Numbers(c) => format!("\\mathbb{{{}}}", match c { 'ℝ' => 'R', 'ℤ' => 'Z', 'ℕ' => 'N', 'ℂ' => 'C', _ => 'Q' }),
        SetE::Named(n) => tex_name(n),
        SetE::Union(a, b) => pair(a, b, "\\cup")?,
        SetE::Inter(a, b) => pair(a, b, "\\cap")?,
        SetE::Diff(a, b) => pair(a, b, "\\setminus")?,
        _ => return None,
    })
}

/// 点の良さ（関数 `f` の値）
struct Score(crate::eval::Program);

impl Score {
    fn new(x: &mut Expander, f: &str, dims: usize) -> Result<Score, String> {
        if f.is_empty() {
            return Err("⚙ で、最大・最小にする関数の名前を書いてください（f など）".into());
        }
        let vars = &["?x", "?y", "?z"][..dims];
        let args: Vec<Expr> = vars.iter().map(|v| Expr::Var((*v).into())).collect();
        // 名前 f か、x（x, y, z）の式
        let e = match crate::expand::function_arity(f) {
            Some(n) if n == dims => Expr::Apply { name: f.into(), primes: 0, args },
            Some(n) => return Err(format!("{f} は引数が {n} 個なので、この集合の点には使えません")),
            None => {
                let e = crate::parser::parse_with(f, &crate::expand::names()).map_err(|_| format!("⚙ の「{f}」を、関数の名前か x の式として読めません"))?;
                e.substitute(&|v| ["x", "y", "z"].iter().position(|c| *c == v).filter(|k| *k < dims).map(|k| args[k].clone()))
            }
        };
        let e = x.scalar(&e)?;
        let p = crate::eval::Program::compile_with(&e, vars, x.params).map_err(|e| format!("⚙ の関数 {f}: {}", e.replace('?', "")))?;
        crate::expand::note_params(p.used_params());
        Ok(Score(p))
    }

    /// 数直線の点の並びでの値
    fn along(&self, xs: &[f64]) -> Vec<f64> {
        let mut out = vec![f64::NAN; xs.len()];
        self.0.eval_batch_real(&[xs], &mut out);
        out
    }

    fn at(&self, p: &[f64]) -> f64 {
        let cols: Vec<&[f64]> = p.iter().map(std::slice::from_ref).collect();
        let mut out = [f64::NAN];
        self.0.eval_batch_real(&cols, &mut out);
        out[0]
    }
}

// ---------------------------------------------------------------------------
// ほかの機能から引く入口
// ---------------------------------------------------------------------------

/// 同じ頼みの中で、Σ の項ごとに集合を読み直さないための控え
struct Kept {
    line: String,
    defs: Rc<Defs>,
    params: crate::eval::Params,
    settings: Settings,
    choices: Rc<Choices>,
}

thread_local! {
    static KEPT: RefCell<Vec<Kept>> = const { RefCell::new(Vec::new()) };
}

/// 控えを捨てる（頼みが変わったとき。[`super::enter`]）
pub(crate) fn forget() {
    KEPT.with(|k| k.borrow_mut().clear());
    reach::forget();
}

thread_local! {
    /// 小区間から選ぶ元の、行の選び方の代わりに使う選び方（[`apart`]）
    static PICKED: RefCell<Option<Rule>> = const { RefCell::new(None) };
}

/// 替えた分割（[`super::partition::replaced`]）の中での計算: 控えを分け、任意の計算の外に出す。`rule` があれば、小区間から選ぶ元は全部その選び方にする
pub(crate) fn apart<T>(rule: Option<Rule>, f: impl FnOnce() -> T) -> T {
    let kept = KEPT.with(|k| std::mem::take(&mut *k.borrow_mut()));
    let picked = PICKED.with(|p| p.replace(rule));
    let out = reach::still(f);
    PICKED.with(|p| p.replace(picked));
    KEPT.with(|k| *k.borrow_mut() = kept);
    out
}

/// 引き受けた行の、選んだ元
fn choices(x: &mut Expander, claim: &Claim, settings: Settings) -> Result<Rc<Choices>, String> {
    let defs = crate::expand::current_defs();
    let found = KEPT.with(|k| k.borrow().iter().find(|k| k.line == claim.line && Rc::ptr_eq(&k.defs, &defs) && k.params == *x.params && k.settings == settings).map(|k| k.choices.clone()));
    if let Some(c) = found {
        return Ok(c);
    }
    let spec = spec_of(claim).ok_or("内部エラー: 選んだ元の行の形")?;
    let set = crate::parser::parse_set(&spec.set, &crate::expand::names()).map_err(|e| e.message.replace(INDEX, spec.index.as_deref().unwrap_or("k")))?;
    let mut c = Choices { name: spec.name.clone(), rule: Rule::read(&settings), index: spec.index.clone(), set, cells: None, first: 1, last: None, settings: settings.clone() };
    if c.index.is_some() {
        c.cells = cells(x, &c.set)?;
        (c.first, c.last) = match &c.cells {
            Some(d) => {
                if let Some(r) = PICKED.with(|p| p.borrow().clone()) {
                    c.rule = r;
                }
                (1, Some(d.nodes.count() as i64))
            }
            None => index::limits(x, &index::uses_in_set(&c.set, INDEX))?.unwrap_or((1, None)),
        };
        if c.last.is_some_and(|l| l < c.first) {
            return Err(format!("{} の番号の範囲が空です", shown_name(&c.name)));
        }
    }
    let c = Rc::new(c);
    KEPT.with(|k| k.borrow_mut().push(Kept { line: claim.line.clone(), defs, params: x.params.clone(), settings, choices: c.clone() }));
    Ok(c)
}

/// 集合が小区間 $[x_{k-1}, x_k]$ そのものか
fn cells(x: &mut Expander, set: &SetE) -> Result<Option<Cells>, String> {
    let (plain, class) = match place::classed(&classless(set), 0) {
        Ok((p, _)) => (p, if classless(set) == *set { Class::All } else if matches!(set, SetE::Diff(..)) { Class::Irrational } else { Class::Rational }),
        Err(_) => return Ok(None),
    };
    let SetE::Interval { lo: Expr::Index { name: a, index: i }, hi: Expr::Index { name: b, index: j }, lo_open, hi_open } = &plain else { return Ok(None) };
    let step = |e: &Expr| crate::expand::sequence_index(e, INDEX);
    if a != b || step(i) != Some((1, -1)) || step(j) != Some((1, 0)) || !(super::partition::is_letter(x, a) || super::partition::has_letter(x, a)) {
        return Ok(None);
    }
    let nodes = nodes_of(x, &Expr::Var(a.clone()))?;
    Ok(Some(Cells { nodes, lo_open: *lo_open, hi_open: *hi_open, class }))
}

/// 式の中の選んだ元（名前 `{zeta}`・`c`）の全部。リーマン和などが使う入口。名前が選んだ元の行でなければ `None`
/// （`ζ=[0.1,0.4,0.9]` の並びや数列なら、`Expr::Index` をそのまま展開すればよい）
#[allow(dead_code)]
pub(crate) fn choices_of(x: &mut Expander, e: &Expr) -> Result<Option<Rc<Choices>>, String> {
    let Expr::Var(name) = e else { return Ok(None) };
    let defs = x.defs;
    let Some(c) = defs.views.used(name, x.params).filter(is_choice) else { return Ok(None) };
    let settings = settings_for(&c);
    choices(x, &c, settings).map(Some)
}

thread_local! {
    /// 今描いている選んだ元の行の名前（その行の ⚙ は、ほかの行の値としては届かない）
    static DRAWING: RefCell<Option<String>> = const { RefCell::new(None) };
}

fn settings_for(c: &Claim) -> Settings {
    if DRAWING.with(|d| d.borrow().as_deref() == Some(c.name())) { super::settings() } else { super::settings().of(c.name()) }
}

/// 番号つきの選んだ元が使う、分割の点の文字（無ければ `None`）
pub(crate) fn letter_of(c: &Claim) -> Option<String> {
    let spec = spec_of(c)?;
    let set = crate::parser::parse_set(&spec.set, &crate::expand::names()).ok()?;
    index::uses_in_set(&set, INDEX).into_iter().next().map(|u| u.name)
}

/// 式の中での値: 選んだ元（番号の無い `{zeta}` は全部の並び）。任意の計算の間（[`reach`]）は、動く記号
fn value(x: &mut Expander, claim: &Claim, of: &Use) -> Result<Option<Val>, String> {
    let numbered = spec_of(claim).is_some_and(|s| s.index.is_some());
    // t_k と書いた行があっても、t だけは媒介変数のまま
    if !of.args.is_empty() || (of.index.is_none() && !crate::expand::definable(claim.name())) {
        return Ok(None);
    }
    let settings = settings_for(claim);
    let c = choices(x, claim, settings)?;
    if !numbered {
        if of.index.is_some() {
            return Err(format!("{} は番号の無い、選んだ元です（番号つきは {}_k ∈ … と書きます）", shown_name(claim.name()), shown_name(claim.name())));
        }
        return one(x, &c, None).map(|e| Some(Val::S(e)));
    }
    let Some(index) = of.index else {
        let Some(last) = c.last else { return Err(format!("{} の番号には終わりが無いので、並びにできません（{}_1 のように番号を付けてください）", shown_name(&c.name), shown_name(&c.name))) };
        let mut items: Vec<Expr> = Vec::new();
        items.try_reserve_exact((last - c.first + 1) as usize).map_err(|_| "選んだ元が多すぎて、並びにできません")?;
        for k in c.first..=last {
            items.push(one(x, &c, Some(k))?);
        }
        return Ok(Some(Val::S(Expr::list(items))));
    };
    // 決めていない n は、番号の終わり（分割の点 x_n と同じ）
    let free = !x.params.contains_key("n") && x.defs.get("n").is_none();
    let index = match c.last.filter(|_| free) {
        Some(l) => index.substitute(&|v| (v == "n").then_some(num(l as f64))),
        None => index.clone(),
    };
    let k = x.integer(&index, &format!("{} の番号", shown_name(&c.name)))?;
    one(x, &c, Some(k)).map(|e| Some(Val::S(e)))
}

fn one(x: &mut Expander, c: &Rc<Choices>, k: Option<i64>) -> Result<Expr, String> {
    if let Some(e) = reach::symbol(x, c, k)? {
        return Ok(e);
    }
    if c.arbitrary() {
        crate::expand::add_note(&format!("{} は任意です。図は、今つかんでいる 1 つの選び方", shown_name(&c.name)));
    }
    c.at(x, k).map(|p| p.value)
}

// ---------------------------------------------------------------------------
// 行と絵
// ---------------------------------------------------------------------------

/// 選んだ元の行・余った番号を並べる行・任意の選び方での値の行
pub fn row(row: &Row) -> Result<Shaped, String> {
    let text = row.source;
    let defs = crate::expand::current_defs();
    if text.contains('∈') {
        let own = defs.views.iter().find(|c| c.line == text && is_choice(c)).cloned();
        let own = own.or_else(|| claim(text, &Known { claims: &defs.views, params: row.params, lines: &defs.views.lines() }).filter(|c| defs.views.get(c.name()).is_none() && !decided(c, &defs)));
        // 番号つきの名前を、別の行 ζ_k=… が決めている: 選ぶ行ではなく、その点が集合に入るかを確かめる行
        let settled = || claim(text, &Known { claims: &defs.views, params: row.params, lines: &defs.views.lines() }).filter(|c| decided(c, &defs) && spec_of(c).is_some_and(|s| s.index.is_some()));
        if own.is_none() {
            if let Some(c) = settled() {
                return checked(row, &c).map(Shaped::Scene);
            }
        }
        if let Some(c) = own {
            DRAWING.with(|d| *d.borrow_mut() = Some(c.name().to_string()));
            let out = draw(row, &c);
            DRAWING.with(|d| *d.borrow_mut() = None);
            return out.map(Shaped::Scene);
        }
    }
    // 収束の主張 f_n(x) → 0 の n は、並べる番号ではない（`measure.rs` が答える）
    if text.starts_with("@tends(") || text.starts_with("@unif(") {
        return Ok(Shaped::No);
    }
    let any = defs.views.iter().any(|c| is_choice(c) && settings_for(c).text("pick") == Some("any"));
    match index::row(row, any)? {
        Shaped::No if any => reach::row(row),
        found => Ok(found),
    }
}

/// 式で決まっている代表点の行 `ζ_k∈[x_{k-1},x_k]`（と `ζ_k=…` の行）: 選ぶボタンは出さず、どこで決まっているかと、集合に入っているかを言う
fn checked(row: &Row, claim: &Claim) -> Result<Scene, String> {
    let defs = crate::expand::current_defs();
    let x = &mut Expander::new(&defs, row.params);
    let c = choices(x, claim, Settings::default())?;
    let letter = c.index.clone().unwrap_or_else(|| "k".into());
    let name = greek(&c.name);
    let member = crate::ellipsis::tex_of(&Expr::Index { name: c.name.clone(), index: Box::new(Expr::Var(letter.clone())) });
    let mut s = Scene::new(format!("代表点の条件（{name} は別の行で決まっています）"));
    s.value_only = true;
    s.note(format!("${member}=\\ldots$ の行で決まっています"));
    // 並びには「自分で決める」だけを送る（画面は、ほかのボタンを薄くして並べる）
    s.actions = vec![Action { label: Rule::Own.label(), what: Act::Set("pick".into(), "own".into()) }];
    if !row.draw {
        return Ok(s);
    }
    let to = c.last.unwrap_or(c.first + ENDLESS - 1);
    // 番号が多くても、行を打つたびに待たせない
    let end = to.min(c.first + 10_000);
    for k in c.first..=end {
        let e = x.scalar(&Expr::Index { name: c.name.clone(), index: Box::new(num(k as f64)) })?;
        let items = if let Expr::Tuple(v) = e { v } else { vec![e] };
        let at = items
            .iter()
            .map(|i| x.constant_value(i).map(crate::eval::as_real).filter(|v| v.is_finite()))
            .collect::<Option<Vec<f64>>>()
            .ok_or_else(|| format!("{name} の {letter} = {k} の値が、数になりません"))?;
        let place = c.place(x, Some(k))?;
        let size = at.iter().fold(1.0f64, |m, v| m.max(v.abs()));
        if place.dims() != at.len() || !place.nearest(&at).is_some_and(|p| dist(&p, &at) <= 1e-9 * size) {
            let shown: Vec<String> = at.iter().map(|v| short(*v)).collect();
            s.note(format!("入っていない点があります: {letter} = {k} の {}", if shown.len() == 1 { shown[0].clone() } else { format!("({})", shown.join(", ")) }));
            return Ok(s);
        }
    }
    s.note(if c.last == Some(end) { format!("{letter} = {}〜{end} のすべてが、この集合に入っています", c.first) } else { format!("調べた {letter} = {}〜{end} は、すべてこの集合に入っています", c.first) });
    Ok(s)
}

/// 軸の上の置き方
struct Axis<'a, 'r> {
    row: &'a Row<'r>,
    tick: f64,
}

impl Axis<'_, '_> {
    fn at(&self, v: f64, s: f64) -> P3 {
        self.row.place(&[v, s * self.tick, 0.0])
    }
}

fn draw(row: &Row, claim: &Claim) -> Result<Scene, String> {
    let defs = crate::expand::current_defs();
    let x = &mut Expander::new(&defs, row.params);
    let c = choices(x, claim, row.settings.clone())?;
    let count = c.last.map(|l| l - c.first + 1);
    let mut s = Scene::new(match (&c.index, count) {
        (None, _) => format!("選んだ元（{}）", c.rule.label()),
        (_, Some(n)) => format!("選んだ元（{}、{n} 個）", c.rule.label()),
        _ => format!("選んだ元（{}、番号の終わりなし）", c.rule.label()),
    });
    // 選べない選び方の誤りは、ボタンを残して出す（別の選び方に戻せるように）
    let start = c.index.as_ref().map(|_| c.first);
    let place = c.place(x, start)?;
    let plane = place.dims() > 1;
    s.actions = buttons(&c, plane);
    let first = match c.at(x, start) {
        Ok(p) => p,
        Err(e) => {
            if let Some(line) = c.starter(x).filter(|_| c.rule == Rule::Own) {
                s.actions.push(Action { label: "定義の行を足す".into(), what: Act::AddRows(vec![line]) });
            }
            s.problem = Some(e);
            return Ok(s);
        }
    };
    // 数直線から選んだ 1 つの元は、同じ名前のスライダーにもできる（この行は、その範囲の条件になる）
    if c.index.is_none() && !plane && !place.finite() {
        s.actions.push(Action { label: "スライダーにする".into(), what: Act::AddRows(vec![format!("{}={}", tex_name(&c.name), short(first.at[0]))]) });
    }
    if !row.draw {
        return Ok(s);
    }
    match c.explain(x) {
        Ok(t) => s.note(format!("${t}$")),
        Err(e) => {
            s.problem = Some(e);
            return Ok(s);
        }
    }
    if let Place::Line { complete: false, .. } = place {
        s.note("条件を満たす所は、調べた範囲で見つけたものだけです（ほかにもあるかもしれません）");
    }
    let axis = Axis { row, tick: 0.02 * (row.view[3] - row.view[2]) };
    let (left, right) = (row.view[0], row.view[1]);
    // 図に出す番号: 小区間なら表示範囲の中だけ。多すぎるときは間を飛ばす
    let ks: Vec<Option<i64>> = match (&c.index, &c.cells) {
        (None, _) => vec![None],
        (_, Some(d)) => {
            let n = d.nodes.count();
            let first = |v: f64| {
                let (mut a, mut b) = (0usize, n + 1);
                while a < b {
                    let m = (a + b) / 2;
                    if d.nodes.at(m) < v { a = m + 1 } else { b = m }
                }
                a
            };
            let (from, to) = (first(left).max(1) as i64, (first(right) as i64).min(n as i64));
            (from..=to).step_by(((to - from) / FINE + 1).max(1) as usize).map(Some).collect()
        }
        _ => {
            let to = c.last.unwrap_or(c.first + ENDLESS - 1);
            if c.last.is_none() {
                s.note(format!("番号は限りなく続きます（図は {} = {to} まで）", c.index.as_deref().unwrap_or("k")));
            }
            (c.first..=to).step_by(((to - c.first) / FINE + 1).max(1) as usize).map(Some).collect()
        }
    };
    let few = ks.len() as i64 <= LABELS;
    let (mut lines, mut dots, mut closed, mut opened) = (Vec::new(), Vec::new(), Vec::new(), Vec::new());
    let mut grabbed: Vec<P3> = Vec::new();
    let near = 0.006 * (right - left);
    let mut fills = Vec::new();
    for k in ks {
        let place = c.place(x, k)?;
        let p = c.choose(x, &place, k)?;
        // 選ぶ集合
        if few || ks_ok(&place) && dots.len() < 60 {
            match &place {
                Place::Line { pieces, .. } => {
                    for q in pieces {
                        let (a, b) = (q.span.lo.max(left - (right - left)), q.span.hi.min(right + (right - left)));
                        if a < b {
                            lines.extend([axis.at(a, 0.0), axis.at(b, 0.0), BREAK]);
                        }
                        for (v, open) in [(q.span.lo, q.span.lo_open), (q.span.hi, q.span.hi_open)] {
                            if v.is_finite() && k.is_none() {
                                if open { &mut opened } else { &mut closed }.push(axis.at(v, 0.0));
                            } else if v.is_finite() {
                                lines.extend([axis.at(v, -0.7), axis.at(v, 0.7), BREAK]);
                            }
                        }
                    }
                }
                Place::Points(items) => closed.extend(items.iter().map(|i| row.place(&i.iter().map(|c| c.0).collect::<Vec<_>>()))),
                Place::Space(_) => {
                    if let Some((l, f)) = figure(row, claim, k) {
                        lines.extend(l);
                        fills.extend(f);
                    }
                }
            }
        }
        let at = if plane { row.place(&p.at) } else { axis.at(p.at[0], 0.0) };
        dots.push(at);
        if few {
            let name = match k {
                Some(k) => format!("{}{}", greek(&c.name), subscript(k.max(0) as usize)),
                None => greek(&c.name),
            };
            let up = row.place(&if plane { let mut q = p.at.clone(); q[1] += 1.8 * axis.tick; q } else { vec![p.at[0], 1.8 * axis.tick, 0.0] });
            s.labels.push(Label { at: up, text: name, role: Role::Main });
        }
        // つかめる点（近すぎてつまみ分けられない所は、拡大すると出る）
        if grabbed.iter().rev().take(4).all(|g| dist(g, &at) > near) {
            if let Some(write) = c.write(&place, k) {
                grabbed.push(at);
                s.handles.push(InputPoint { at, write, within: None });
            }
        }
    }
    if !fills.is_empty() {
        s.fill(Layer::new(Role::Faint, &fills));
    }
    if !lines.is_empty() {
        s.line(Layer::new(Role::Aux, &lines));
    }
    if !closed.is_empty() {
        s.point(Layer::new(Role::Aux, &closed));
    }
    if !opened.is_empty() {
        s.point(Layer::new(Role::Open, &opened));
    }
    s.point(Layer::new(Role::Main, &dots));
    Ok(s)
}

fn ks_ok(p: &Place) -> bool {
    p.dims() == 1
}

/// 画面に出す名前（ギリシャ文字は記号で）
pub(crate) fn greek(name: &str) -> String {
    let (head, digits) = crate::expand::split_subscript(name).unwrap_or((name, ""));
    const NAMES: [(&str, &str); 26] = [
        ("alpha", "α"), ("beta", "β"), ("gamma", "γ"), ("delta", "δ"), ("epsilon", "ϵ"), ("varepsilon", "ε"), ("zeta", "ζ"), ("eta", "η"), ("theta", "θ"),
        ("iota", "ι"), ("kappa", "κ"), ("lambda", "λ"), ("mu", "μ"), ("nu", "ν"), ("xi", "ξ"), ("rho", "ρ"), ("sigma", "σ"), ("tau", "τ"), ("phi", "φ"),
        ("varphi", "φ"), ("varrho", "ρ"), ("vartheta", "θ"), ("chi", "χ"), ("psi", "ψ"), ("omega", "ω"), ("pi", "π"),
    ];
    let head = NAMES.iter().find(|n| n.0 == head).map_or(head, |n| n.1);
    format!("{head}{}", digits.parse().map_or(String::new(), subscript))
}

/// 平面・空間の集合の絵（今までの集合の行と同じ形）
#[allow(clippy::type_complexity)]
fn figure(row: &Row, claim: &Claim, k: Option<i64>) -> Option<(Vec<P3>, Vec<P3>)> {
    let spec = spec_of(claim)?;
    let text = match k {
        Some(k) => spec.set.replace(&format!("{{{INDEX}}}"), &format!("({k})")),
        None => spec.set.clone(),
    };
    let f = crate::expand::isolated(|| crate::figure_of(&text, row, &row.view, &[(0.0, std::f64::consts::TAU); 3])).ok()?;
    let points = |v: &[f64]| v.chunks_exact(3).map(|p| if p[0].is_nan() { BREAK } else { row.place(p) }).collect::<Vec<_>>();
    Some((points(&f.lines), points(&f.fills)))
}

impl Choices {
    /// つかんで動かしたときの書き込む先
    fn write(&self, place: &Place, k: Option<i64>) -> Option<[Write; 3]> {
        let line = |w: Write| Some([w, Write::None, Write::None]);
        match (&self.rule, place.hull()) {
            (Rule::Hand | Rule::Any, Some((a, b))) if a < b && a.is_finite() && b.is_finite() => line(Write::Share(self.key("at", k), a, b)),
            (Rule::Hand | Rule::Any, Some((a, b))) if a < b => line(Write::Setting(self.key("raw", k))),
            (Rule::Hand | Rule::Any, None) => {
                let set = |b: &str| Write::Setting(self.key(b, k));
                Some([set("px"), set("py"), if place.dims() == 3 { set("pz") } else { Write::None }])
            }
            // 割合: どの点をつかんでも、全部の割合が一緒に変わる
            (Rule::Share(_), Some((a, b))) if a < b && a.is_finite() && b.is_finite() && matches!(place, Place::Line { pieces, .. } if pieces.len() == 1) => line(Write::Share("share".into(), a, b)),
            _ => None,
        }
    }
}

/// 選び方のボタン（いつも同じ並び。乱数は、もう 1 度押すと引き直す）
fn buttons(c: &Choices, plane: bool) -> Vec<Action> {
    let set = |label: &str, rule: &str| Action { label: label.into(), what: Act::Set("pick".into(), rule.into()) };
    let random = match c.rule {
        Rule::Random(seed) => Action { label: "乱数".into(), what: Act::Set("seed".into(), (seed + 1).to_string()) },
        _ => set("乱数", "random"),
    };
    let mut out = vec![set("左端", "left")];
    if !plane {
        out.push(set("真ん中", "middle"));
    }
    out.extend([set("右端", "right"), random, set("手で動かす", "hand"), set("自分で決める", "own"), set("任意", "any")]);
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::eval::Params;

    #[test]
    fn simplest_fractions() {
        let f = |a, b| simplest(a, b);
        assert_eq!(f(0.0, 0.3), Some((1.0, 4.0)));
        assert_eq!(f(0.3, 0.5), Some((1.0, 3.0)));
        assert_eq!(f(0.5, 1.0), Some((2.0, 3.0)));
        // 端は入らない: (1/3, 1/2) は 2/5、(0, 1/4) は 1/5
        assert_eq!(f(1.0 / 3.0, 0.5), Some((2.0, 5.0)));
        assert_eq!(f(0.0, 0.25), Some((1.0, 5.0)));
        // 整数が 2 つ以上なら真ん中に近いもの、負の側・無限の側
        assert_eq!(f(0.0, 5.0), Some((3.0, 1.0)));
        assert_eq!(f(-0.5, -0.3), Some((-1.0, 3.0)));
        assert_eq!(f(2.5, f64::INFINITY), Some((3.0, 1.0)));
        let (p, q) = f(3.14159, 3.1416).unwrap();
        assert!(3.14159 < p / q && p / q < 3.1416);
        assert!(f(1.0, 1.0).is_none());
        // 等分の小区間は、いつも選べて、端は選ばない（[8/12, 9/12] で端の 3/4 を拾っていた）
        assert_eq!(f(8.0 / 12.0, 9.0 / 12.0), Some((5.0, 7.0)));
        for n in 1..=200 {
            for k in 1..=n {
                let n = n as f64;
                for (a, b) in [((k - 1) as f64 / n, k as f64 / n), ((k - 1) as f64 * (1.0 / n), k as f64 * (1.0 / n))] {
                    let (p, q) = f(a, b).unwrap_or_else(|| panic!("({a}, {b})"));
                    // p/q が両端 (k−1)/n・k/n の間（整数の比べ）
                    assert!((k - 1) as f64 * q < p * n && p * n < k as f64 * q, "({a}, {b}) で {p}/{q}");
                    assert!(irrational(a, b).is_some_and(|(v, _)| a < v && v < b), "({a}, {b})");
                }
            }
        }
        // 細い区間・0 のすぐそば
        let (p, q) = f(0.0, 1e-12).unwrap();
        assert!(p == 1.0 && (q - 1e12).abs() < 2.0, "{p}/{q}");
        let (p, q) = f(0.7, 0.7 + 1e-13).unwrap();
        assert!(0.7 < p / q && p / q < 0.7 + 1e-13, "{p}/{q}");
    }

    /// 図の行 `rows` を定義にして、式の中から引く入口を使う
    fn with<T>(rows: &[&str], settings: &str, f: impl FnOnce(&mut Expander) -> T) -> T {
        let params = Params::default();
        let _defs = crate::expand::install(Defs::parse(&rows.join("\n"), &params));
        let _entered = super::super::enter([-10.0, 10.0, -10.0, 10.0, -10.0, 10.0], true, false, true, settings);
        let defs = crate::expand::current_defs();
        f(&mut Expander::new(&defs, &params))
    }

    #[test]
    fn choices_are_read_by_other_features() {
        let rows = ["{Delta}={partition}([0,1],4)", "{zeta}_(k)∈[x_(k-1),x_(k)]"];
        with(&rows, "@zeta pick=middle", |x| {
            let c = choices_of(x, &Expr::Var("zeta".into())).unwrap().unwrap();
            assert_eq!(c.numbers(), (1, Some(4)));
            assert_eq!(c.at(x, Some(3)).unwrap().at, [0.625]);
            assert_eq!((c.arbitrary(), c.even_general().as_deref()), (false, Some("\\frac{2k-1}{8}")));
            // 同じ規則を、2 等分の分割に
            let nodes = nodes_of(x, &crate::parser::parse_with("{partition}([0,1],2)", &[]).unwrap()).unwrap();
            let two = c.on(&nodes).unwrap();
            assert_eq!((two.numbers(), two.at(x, Some(2)).unwrap().at), ((1, Some(2)), vec![0.75]));
            assert!(choices_of(x, &Expr::Var("xi".into())).unwrap().is_none());
        });
    }

    #[test]
    fn ranges_of_one_letter() {
        with(&["f(x)=x^(2)"], "", |x| {
            let e = |t: &str| crate::parser::parse_with(t, &crate::expand::names()).unwrap();
            // x² の [−1, 0.5]: 0 から 1、どちらも取る
            let r = reach_on(x, &e("f(s)"), "s", &num(-1.0), &num(0.5)).unwrap();
            assert_eq!((r.lo, r.hi, r.lo_in, r.hi_in, r.proven), (0.0, 1.0, Some(true), Some(true), true));
            // 有理数なら 1、無理数なら 0
            let r = reach_on(x, &e("@indicator(@cases(1,(s)∈ℚ;0))"), "s", &num(0.0), &num(1.0)).unwrap();
            assert_eq!((r.lo, r.hi, r.lo_in, r.hi_in), (0.0, 1.0, Some(true), Some(true)));
        });
    }
}
