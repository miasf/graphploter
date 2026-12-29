//! 多価関数の値の集合（文書 1 `docs/plan-riemann-topology.md` の R1）。
//!
//! 式の木の中の多価の関数（$\sqrt{\ }$・有理数乗・有理数でない累乗・対数・逆三角関数・逆双曲線関数・ランベルトの $W$）の節を
//! 「場所」と呼び、場所ごとに枝の作り方を並べ、番号の組み合わせごとに 1 つの式（枝）を作る。
//! リーマン面（R2）は、格子の点ごとに全部の枝を計算して値の集合にし、となりどうしの集合を値の近さで対応させる
//! （R0 で決めた貪欲法と「端」）。対応は値の集合だけを見るので、**枝の番号の付け方は面のつながりに影響しない**。
//! ここで守るのは次の 3 つ:
//!
//! - 全部の値がそろう（$\sqrt[3]{\ }$ なら 3 つ）。枚数が無限の関数（対数の仲間）は、主値のまわりの窓
//!   $k = 0, 1, -1, 2, -2, \dots$（D2 の枚数だけ）で打ち切る。打ち切ると R2 の対応で「端」ができるが、誤りではない（R0）
//! - 同じ値の枝が 2 つ残らない（重なった枝があると、対応の「互いに一番近い」が決まらない）
//! - 枝 0 は主値（全部の場所で番号 0。元の式と同じ値）
//!
//! 枝の作り方（$P$ は主値。引数が座標に依らない節（$\sqrt 2$・スライダーだけの式）は一価として扱う）:
//!
//! | 関数 | 枝の値 | 枝の数 |
//! |---|---|---|
//! | $\sqrt u$ | $\pm P$ | 2 |
//! | $u^{p/q}$（既約、$q \le 12$ の定数） | $e^{2\pi i k p/q} P$ | $q$ |
//! | $u^a$（$a$ が有理数でない・複素数の定数） | $e^{2\pi i k a} P$ | D2 |
//! | $u^v$（指数が座標に依る） | $P \cdot e^{2\pi i k v}$ | D2 |
//! | $\ln u$・$\log_{10} u$ | $P + 2\pi i k$・$P + 2\pi i k / \ln 10$ | D2 |
//! | $\arcsin u$・$\arccos u$ | $(-1)^m P + m\pi$・$\pm P + 2\pi k$ | 2 × D2 |
//! | $\arctan u$ | $P + m\pi$ | D2 |
//! | $\operatorname{arsinh} u$・$\operatorname{arcosh} u$ | $(-1)^m P + i m\pi$・$\pm P + 2\pi i k$ | 2 × D2 |
//! | $\operatorname{artanh} u$ | $P + i m\pi$ | D2 |
//! | $W(u)$ | $W_k(u)$ | D2 |
//!
//! 合成した式では、場所ごとの番号の組み合わせを全部作る（$\sqrt{1 + \sqrt z}$ は 4 通り）。
//! **形が同じ節は同じ場所**（同じ番号を使う）: $\sqrt z + 1/\sqrt z$ は 2 通り（別々に選ぶと 4 通りになり、
//! 主値でつながらない $\sqrt z - 1/\sqrt z$ のような組み合わせが混ざる）。形が違っても、全部の枝の値が標本点で一致する場所
//! （$\sqrt z$ と $z^{1/2}$）は 1 つにまとめる。組み合わせが [`MAX_BRANCHES`] を超えたら、重複を除く前に打ち切る。
//! 最後に、標本点で全部の値が一致する枝を 1 つにまとめる（$(\sqrt z)^2$ は 1 枚）。
//!
//! 枝の規則が無い関数（`floor`・`abs`・`arg`・場合分け・規則の無い特殊関数など）が多価の関数の内側か外側にあると、誤り
//! 「リーマン面にできない関数が入っています（floor）」。多価の関数とつながっていなければ（$\sqrt z + \lvert z\rvert$）そのまま使う。

mod riemann;
pub use riemann::{riemann_mesh, NodeKind, RiemannMesh, RiemannStats};
pub mod algebraic;
pub use algebraic::Algebraic;
/// 分岐点・モノドロミー・種数（R3）
pub mod monodromy;
/// 経路に沿って値を続ける（R5。軌跡の L7・複素積分の Z5 から使う）
pub mod follow;
pub use follow::{continue_along, follow, follow_all, Followed, Stop, StopWhy};

/// 複素数の行の、枝を続けた値（文書 44 の CN7）
pub mod carry;

use crate::eval::{Params, Program};
use crate::functions::Func;
use crate::parser::{BinOp, Constant, Expr};
use num_complex::Complex64 as C;
use std::f64::consts::{LN_10, PI, TAU};
use std::sync::Arc;

/// 枝の組み合わせの上限（計画 6 章の「R1 の枝の爆発」）。重複を除く前の数で比べる
pub const MAX_BRANCHES: usize = 64;
/// 対数の仲間の枚数の既定（D2）
pub const DEFAULT_LOG_SHEETS: usize = 3;
/// 対数の仲間の枚数の上限（D2。⚙ の欄で 1〜9）
pub const MAX_LOG_SHEETS: usize = 9;
/// 有理数の指数とみなす分母の上限（これより大きい分母は、有理数でない指数と同じく D2 の枚数で打ち切る）
const MAX_DENOMINATOR: i64 = 12;
/// 重複を除く・同じ場所をまとめるのに使う標本点の数（表示範囲の中の乱数。種は固定）
const SAMPLES: usize = 64;
const SEED: u64 = 0x5EED_0001_2026_1210;
/// 同じ値とみなす差（相対）
const SAME_REL: f64 = 1e-10;
/// 同じ値とみなす差（絶対。0 の近くで丸めの誤差だけ違う値）
const SAME_ABS: f64 = 1e-12;

const ONE: C = C::new(1.0, 0.0);
const ZERO: C = C::new(0.0, 0.0);

/// 多価関数の全部の枝（[`enumerate`]）
#[derive(Debug, Clone)]
pub struct Branches {
    /// 枝ごとの式（変数は [`enumerate`] に渡した `vars`）。`progs[0]` は主値（元の式と同じ値）
    pub progs: Vec<Program>,
    /// 枝ごとの構文木（`progs` と同じ並び）。微分・経路に沿った追跡（R5）に
    pub exprs: Vec<Expr>,
    /// 枝ごとの、場所ごとの枝の番号（場所は式の内側から順）。番号 j は場所の枝の作り方の j 番目で、0 が主値
    /// （対数の仲間は窓 $k = 0, 1, -1, 2, \dots$ の j 番目、arcsin などは k ごとに 2 つずつ。√ は 0: $+P$、1: $-P$）
    pub choices: Vec<Vec<usize>>,
    /// 多価の関数の場所の数（同じ場所をまとめた後）
    pub sites: usize,
    /// 重複を除く前の組み合わせの数
    pub combos: usize,
    /// 枚数が無限の関数（対数の仲間）を D2 の枚数で打ち切ったか（R3: 種数を出さない）
    pub truncated: bool,
    /// 変数の名前（[`enumerate`] に渡した `vars`）と、定数として使ったパラメータ。枝の微分（R2 のニュートン法）に
    pub vars: Vec<String>,
    pub params: Params,
    /// 枝を作り直すための式と場所（窓を動かす [`ValueSet::recenter`] に）
    layout: Arc<Layout>,
}

/// 枝の作り方の元（[`enumerate`] が作り、窓を動かすときに使い直す）
#[derive(Debug, Clone)]
struct Layout {
    /// n 乗根を累乗に直した式
    expr: Expr,
    sites: Vec<Site>,
    /// 打ち切る関数の窓の枚数（D2）
    sheets: usize,
    /// 場所ごとの窓の真ん中の枝の番号 k（打ち切る場所だけ使う。最初は 0 = 主値の周り）
    centers: Vec<i64>,
    /// 重複を除く標本点を取る範囲
    dom: Vec<(f64, f64)>,
}

impl Layout {
    /// 場所 s の枝の作り方（窓の並び）
    fn rules(&self, s: usize) -> Vec<Rule> {
        match &self.sites[s].family {
            Family::Finite(r) => r.clone(),
            Family::Infinite(g) => window(self.sheets).into_iter().flat_map(|k| (0..g.per()).map(move |j| g.rule(k + self.centers[s], j))).collect(),
        }
    }

    /// 打ち切る場所 s の、枝の作り方の番号 j の枝の番号 k
    fn k_of(&self, s: usize, j: usize) -> Option<i64> {
        match &self.sites[s].family {
            Family::Finite(_) => None,
            Family::Infinite(g) => Some(self.centers[s] + window(self.sheets)[j / g.per()]),
        }
    }

    /// まとめた先の場所の番号（式の内側から）
    fn canon(&self) -> Vec<usize> {
        (0..self.sites.len()).filter(|&i| self.sites[i].canon == i).collect()
    }
}

impl Branches {
    /// 枝の数
    pub fn len(&self) -> usize {
        self.progs.len()
    }

    pub fn is_empty(&self) -> bool {
        self.progs.is_empty()
    }

    /// `n` 個の点で全部の枝を計算する。結果は点ごとに枝の数ずつ並べる（点 p の枝 b は `[p * len + b]`）。
    /// `inputs[k]` は k 番目の変数の値の列（長さ `n`）
    pub fn eval(&self, inputs: &[&[f64]], n: usize) -> Vec<C> {
        eval_set(&self.progs, inputs, n)
    }

    /// 打ち切った場所の窓を、枝 b の番号 k を真ん中にして作り直した枝（[`ValueSet::recenter`] の中身。枚数は D2 の枚数か 3 の大きいほう）。
    /// 打ち切っていない・作り直すと組み合わせが多すぎるときは None。複素積分の Z5 は、作り直した枝の式（`progs`）を 1 つずつ使う
    pub fn recentered(&self, b: usize) -> Option<Branches> {
        if !self.truncated || b >= self.len() {
            return None;
        }
        let mut lay = (*self.layout).clone();
        for (&s, &j) in self.layout.canon().iter().zip(&self.choices[b]) {
            if let Some(k) = self.layout.k_of(s, j) {
                lay.centers[s] = k;
            }
        }
        lay.sheets = lay.sheets.max(3);
        let vars: Vec<&str> = self.vars.iter().map(String::as_str).collect();
        assemble(Arc::new(lay), &vars, &self.params).ok()
    }
}

/// 値と、値の x・y での微分を点ごとに返す関数（[`ValueSet::slopes`]）。点 p の値 k は `[p * sheets + k]`
pub type Slopes<'a> = Box<dyn Fn(&[f64], &[f64]) -> (Vec<C>, Vec<C>, Vec<C>) + 'a>;

/// 点ごとの値の集合（R4）。リーマン面（[`riemann_mesh`]）・分岐点と種数（[`monodromy::analyze`]）・経路に沿った追跡（R5 の [`follow`]）に渡すもの:
/// 多価関数の全部の枝（[`Branches`]）と、方程式 $P(z, w) = 0$ の根（[`Algebraic`]）、関数で書いた集合（[`ValueFn`]）。
/// 点は $z = x + iy$ を 2 つの実数の列で渡す。値の並びは点ごとに決まっていなくてよい（どれも値の近さだけで対応を付ける）。
///
/// 有限でない値（NaN）の意味: リーマン面では、有限でない値のある点は「穴」。経路に沿った追跡では「その点に無い値」として除く
/// （L7 の交点のように点ごとに値の数が変わる集合は、一番多いときの数を `sheets` にして、足りない所を NaN で埋める）
pub trait ValueSet {
    /// 値の数（どの点でも同じ）
    fn sheets(&self) -> usize;
    /// 枚数が無限の関数を打ち切ったか（打ち切った関数では、対応の「端」は誤りではない。重心を引かない）
    fn truncated(&self) -> bool;
    /// 点 `(xs[p], ys[p])` の全部の値。点 p の値 k は `[p * sheets + k]`。有限でない値のある点は「穴」
    fn values(&self, xs: &[f64], ys: &[f64]) -> Vec<C>;
    /// 分岐点を詰めるニュートン法の微分（1 回だけ呼ぶ）: 点ごとの (値, ∂w/∂x, ∂w/∂y)。並びは 3 つとも同じ。
    /// None なら中心差分（`values` の k 番目が、点を少し動かしても同じ枝の値のときだけ使える）
    fn slopes(&self) -> Option<Slopes<'_>>;
    /// 値が発散する点（範囲 `dom` の中。`n` は格子の 1 辺のマス数）。リーマン面はここを節点にして「穴」にする
    /// （発散する点が三角形の中にあると、対応を取り違えることがある）。既定は無し
    fn poles(&self, _dom: [(f64, f64); 2], _n: usize) -> Vec<C> {
        Vec::new()
    }
    /// 打ち切った関数で、値 `k`（`values` の k 番目。点によらず同じ枝のとき）が窓の端の枝か。
    /// 経路に沿った追跡（[`follow`]）は、端の枝に来たら [`ValueSet::recenter`] で窓を動かす。既定は false
    fn at_edge(&self, _k: usize) -> bool {
        false
    }
    /// 打ち切った関数で、値 `k` の枝を窓の真ん中にして作り直した値の集合（窓は 3 枚以上）。作れなければ None（既定）。
    /// 窓を動かせない集合では、窓の外へ出る所で追跡が止まる
    fn recenter(&self, _k: usize) -> Option<Box<dyn ValueSet>> {
        None
    }
}

/// 関数で書いた値の集合（[`ValueSet`]）。`f(xs, ys)` は点ごとに `sheets` 個ずつ値を並べる（無い値は NaN）。
/// 打ち切りは無く、微分は中心差分（[`ValueSet::slopes`] が None）。L7 の「2 次方程式の解の集合」のような小さな集合に
pub struct ValueFn<F: Fn(&[f64], &[f64]) -> Vec<C>> {
    pub sheets: usize,
    pub f: F,
}

impl<F: Fn(&[f64], &[f64]) -> Vec<C>> ValueSet for ValueFn<F> {
    fn sheets(&self) -> usize {
        self.sheets
    }

    fn truncated(&self) -> bool {
        false
    }

    fn values(&self, xs: &[f64], ys: &[f64]) -> Vec<C> {
        (self.f)(xs, ys)
    }

    fn slopes(&self) -> Option<Slopes<'_>> {
        None
    }
}

impl ValueSet for Branches {
    fn sheets(&self) -> usize {
        self.len()
    }

    fn truncated(&self) -> bool {
        self.truncated
    }

    fn values(&self, xs: &[f64], ys: &[f64]) -> Vec<C> {
        self.eval(&[xs, ys], xs.len())
    }

    /// 枝の式の記号微分（[`crate::diff`]）。どれか 1 つでもできなければ None（中心差分。枝の並びは点によらない）
    /// 打ち切った場所のどれかで、枝の番号 k が窓の一番外
    fn at_edge(&self, b: usize) -> bool {
        let lay = &self.layout;
        let w = window(lay.sheets);
        let (lo, hi) = (*w.iter().min().expect("窓"), *w.iter().max().expect("窓"));
        lay.canon().iter().zip(&self.choices[b]).any(|(&s, &j)| lay.k_of(s, j).is_some_and(|k| k == lay.centers[s] + lo || k == lay.centers[s] + hi))
    }

    /// 打ち切った場所の窓を、枝 b の番号 k を真ん中にして作り直す（枚数は D2 の枚数か 3 の大きいほう。[`Branches::recentered`]）
    fn recenter(&self, b: usize) -> Option<Box<dyn ValueSet>> {
        self.recentered(b).map(|b| Box::new(b) as Box<dyn ValueSet>)
    }

    fn slopes(&self) -> Option<Slopes<'_>> {
        if self.vars.len() != 2 {
            return None;
        }
        let vars: Vec<&str> = self.vars.iter().map(String::as_str).collect();
        let compile = |var: &str| -> Option<Vec<Program>> {
            self.exprs.iter().map(|e| crate::diff::diff(e, var).ok().and_then(|d| Program::compile_with(&d, &vars, &self.params).ok())).collect()
        };
        let (dx, dy) = (compile(vars[0])?, compile(vars[1])?);
        Some(Box::new(move |xs: &[f64], ys: &[f64]| {
            let n = xs.len();
            (self.eval(&[xs, ys], n), eval_set(&dx, &[xs, ys], n), eval_set(&dy, &[xs, ys], n))
        }))
    }
}

/// 式の並び `progs` を `n` 個の点で計算する（点 p の式 b は `[p * len + b]`。[`Branches::eval`] と同じ並び）
pub(crate) fn eval_set(progs: &[Program], inputs: &[&[f64]], n: usize) -> Vec<C> {
    let nb = progs.len();
    let mut out = vec![ZERO; n * nb];
    let mut tmp = vec![ZERO; n];
    for (b, p) in progs.iter().enumerate() {
        p.eval_batch(inputs, &mut tmp);
        for (i, v) in tmp.iter().enumerate() {
            out[i * nb + b] = *v;
        }
    }
    out
}

/// 多価の関数の 1 つの枝の作り方（主値 $P$ から）
#[derive(Debug, Clone, Copy, PartialEq)]
enum Rule {
    /// $aP + b$
    Affine(C, C),
    /// 指数が座標に依る累乗 $u^v$ の枝 k: $P \cdot e^{2\pi i k v}$
    Turn(i64),
    /// ランベルトの $W_k(u)$
    Lambert(i64),
}

/// 枚数が無限の関数の、枝の番号 k ごとの作り方（k ごとに [`Gen::per`] 個）
#[derive(Debug, Clone, Copy, PartialEq)]
enum Gen {
    /// $s_j P + b_j + k \cdot \mathrm{step}$（$j$ < `len`。対数は 1 つ、arcsin などは 2 つ）
    Affine { parts: [(f64, C); 2], len: usize, step: C },
    /// 定数 a（有理数でない）の累乗: $e^{2\pi i k a} P$
    Power(C),
    /// 指数が座標に依る累乗
    Turn,
    /// ランベルトの $W_k$
    Lambert,
}

impl Gen {
    fn per(&self) -> usize {
        match self {
            Gen::Affine { len, .. } => *len,
            _ => 1,
        }
    }

    fn rule(&self, k: i64, j: usize) -> Rule {
        match *self {
            Gen::Affine { parts, step, .. } => Rule::Affine(C::new(parts[j].0, 0.0), parts[j].1 + step * k as f64),
            Gen::Power(a) => Rule::Affine(turn(a, k), ZERO),
            Gen::Turn => Rule::Turn(k),
            Gen::Lambert => Rule::Lambert(k),
        }
    }
}

/// 多価の関数の場所の枝の作り方
#[derive(Debug, Clone, PartialEq)]
enum Family {
    /// 枝の数が有限（√・有理数乗）。0 番は主値
    Finite(Vec<Rule>),
    /// 枚数が無限（対数の仲間）。D2 の窓で打ち切る
    Infinite(Gen),
}

/// 多価の関数の場所
#[derive(Debug, Clone)]
struct Site {
    /// 式の中の節（n 乗根を累乗に直した後の形）。形が同じ節は同じ場所
    node: Expr,
    family: Family,
    /// 同じ場所とみなした先の番号（自分なら自分）
    canon: usize,
}

/// 式の中の多価の関数の全部の枝を作る（R1）。`vars` は座標の名前（リーマン面では表示中の 2 つの座標 = $\operatorname{Re} z$, $\operatorname{Im} z$）、
/// `dom` は座標ごとの表示範囲（重複を除く標本点を取る所）、`log_sheets` は対数の仲間の枚数（D2。1〜9 に収める）。
/// n 乗根（`surd`・`cbrt`）は主値の累乗 $x^{1/n}$ に直してから扱う（i を書いた行と同じ。実数の根は枝の 1 つになる）
pub fn enumerate(expr: &Expr, vars: &[&str], params: &Params, log_sheets: usize, dom: &[(f64, f64)]) -> Result<Branches, String> {
    if dom.len() != vars.len() {
        return Err("内部エラー: 範囲の数と座標の数が違います".into());
    }
    let sheets = log_sheets.clamp(1, MAX_LOG_SHEETS);
    let e = principal_roots(expr);
    let mut scan = Scan { vars, params, sites: Vec::new() };
    scan.scan(&e)?;
    let n_sites = scan.sites.len();
    let mut lay = Layout { expr: e, sites: scan.sites, sheets, centers: vec![0; n_sites], dom: dom.to_vec() };

    let pts = samples(dom);
    let cols: Vec<&[f64]> = pts.iter().map(Vec::as_slice).collect();
    let values = |ex: &Expr| -> Result<Vec<C>, String> {
        let p = Program::compile_with(ex, vars, params)?;
        let mut out = vec![ZERO; SAMPLES];
        p.eval_batch(&cols, &mut out);
        Ok(out)
    };

    // 形が違っても、全部の枝の値が標本点で一致する場所は 1 つにまとめる（√z と z^(1/2)）。内側の場所は主値のまま比べる
    let mut site_values: Vec<Vec<Vec<C>>> = Vec::with_capacity(n_sites);
    for i in 0..n_sites {
        let v = lay.rules(i).into_iter().map(|r| values(&apply(r, lay.sites[i].node.clone()))).collect::<Result<Vec<_>, _>>()?;
        if let Some(j) = (0..i).find(|&j| {
            lay.sites[j].canon == j && site_values[j].len() == v.len() && site_values[j].iter().zip(&v).all(|(a, b)| same_values(a, b) && any_finite(a, b))
        }) {
            lay.sites[i].canon = j;
        }
        site_values.push(v);
    }
    assemble(Arc::new(lay), vars, params)
}

/// 場所の窓（`lay`）から、組み合わせごとに枝の式を作り、標本点で全部の値が一致する枝は 1 つにまとめる。
/// 番号 0（全部の場所が窓の真ん中。最初の窓では主値）が先頭に残る
fn assemble(lay: Arc<Layout>, vars: &[&str], params: &Params) -> Result<Branches, String> {
    let pts = samples(&lay.dom);
    let cols: Vec<&[f64]> = pts.iter().map(Vec::as_slice).collect();
    let rules: Vec<Vec<Rule>> = (0..lay.sites.len()).map(|s| lay.rules(s)).collect();
    let canon = lay.canon();
    // 重複を除く前に数えて打ち切る（6 章の「R1 の枝の爆発」）
    let mut combos = 1usize;
    for &c in &canon {
        combos = combos.saturating_mul(rules[c].len());
        if combos > MAX_BRANCHES {
            return Err(format!("枝が多すぎます（{MAX_BRANCHES} まで）"));
        }
    }
    let truncated = canon.iter().any(|&c| matches!(lay.sites[c].family, Family::Infinite(_)));

    let mut out = Branches {
        progs: Vec::new(),
        exprs: Vec::new(),
        choices: Vec::new(),
        sites: canon.len(),
        combos,
        truncated,
        vars: vars.iter().map(|v| v.to_string()).collect(),
        params: params.clone(),
        layout: lay.clone(),
    };
    let e = &lay.expr;
    let mut kept: Vec<Vec<C>> = Vec::new();
    let mut assign = vec![0usize; lay.sites.len()];
    for n in 0..combos {
        // 混合基数（内側の場所の番号が一番速く変わる）
        let mut r = n;
        for &c in &canon {
            let len = rules[c].len();
            assign[c] = r % len;
            r /= len;
        }
        let ex = build(e, &lay.sites, &rules, &assign);
        let prog = Program::compile_with(&ex, vars, params)?;
        let mut v = vec![ZERO; SAMPLES];
        prog.eval_batch(&cols, &mut v);
        if kept.iter().any(|k| same_values(k, &v)) {
            continue;
        }
        kept.push(v);
        out.progs.push(prog);
        out.exprs.push(ex);
        out.choices.push(canon.iter().map(|&c| assign[c]).collect());
    }
    Ok(out)
}

/// 対数の仲間の窓: 主値 0 から 1, −1, 2, −2, … の順に `sheets` 個（偶数なら正の側が 1 つ多い）
fn window(sheets: usize) -> Vec<i64> {
    (0..sheets as i64).map(|j| if j % 2 == 1 { (j + 1) / 2 } else { -(j / 2) }).collect()
}

/// 枝の規則が無い関数の名前（誤りの文に出す）
fn func_name(f: Func) -> &'static str {
    match f {
        Func::Piece => "場合分け",
        _ => f.names().first().copied().unwrap_or("内部の関数"),
    }
}

fn ruleless(name: &str) -> String {
    format!("リーマン面にできない関数が入っています（{name}）")
}

/// 節の下に何があるか
#[derive(Debug, Default, Clone, Copy)]
struct Inside {
    /// 多価の関数の場所がある
    multi: bool,
    /// 座標に依る、枝の規則が無い関数がある（その名前）
    ruleless: Option<&'static str>,
}

impl Inside {
    fn join(self, o: Inside) -> Inside {
        Inside { multi: self.multi || o.multi, ruleless: self.ruleless.or(o.ruleless) }
    }
}

/// 関数の呼び出しの節の種類
enum Kind {
    /// 多価の関数の場所（枝の作り方）
    Site(Family),
    /// 一価（座標に依らない・整関数や有理型関数など、多価の引数をそのまま通せる関数）
    Plain,
    /// 枝の規則が無い関数
    RuleLess(&'static str),
}

/// 式をたどって多価の関数の場所を集める
struct Scan<'a> {
    vars: &'a [&'a str],
    params: &'a Params,
    sites: Vec<Site>,
}

impl Scan<'_> {
    /// 座標に依るか（スライダーでない名前は全部、座標とみなす）
    fn depends(&self, e: &Expr) -> bool {
        let mut names = Vec::new();
        e.collect_vars(&mut names);
        names.iter().any(|n| self.vars.contains(&n.as_str()) || !self.params.contains_key(n))
    }

    /// 座標に依らない式の値（スライダーは今の値）
    fn const_value(&self, e: &Expr) -> Option<C> {
        let p = Program::compile_with(e, &[], self.params).ok()?;
        let mut out = [ZERO];
        p.eval_batch(&[], &mut out);
        Some(out[0])
    }

    /// 座標に依らない、整数の定数か（`nonneg` なら 0 以上）
    fn const_int(&self, e: &Expr, nonneg: bool) -> bool {
        !self.depends(e)
            && self.const_value(e).is_some_and(|c| c.im == 0.0 && c.re.is_finite() && c.re.fract() == 0.0 && (!nonneg || c.re >= 0.0))
    }

    fn scan(&mut self, e: &Expr) -> Result<Inside, String> {
        Ok(match e {
            Expr::Num(_) | Expr::Const(_) | Expr::Var(_) => Inside::default(),
            Expr::Neg(a) => self.scan(a)?,
            Expr::Bin(op, a, b) => {
                let inside = self.scan(a)?.join(self.scan(b)?);
                if *op == BinOp::Pow {
                    if let Some(family) = self.pow_rules(a, b) {
                        return self.site(e, family, inside);
                    }
                }
                inside
            }
            Expr::Call(f, args) => {
                let mut inside = Inside::default();
                for a in args {
                    inside = inside.join(self.scan(a)?);
                }
                match self.kind(*f, args, e) {
                    Kind::Site(family) => return self.site(e, family, inside),
                    Kind::Plain => inside,
                    Kind::RuleLess(name) => {
                        if inside.multi {
                            return Err(ruleless(name));
                        }
                        Inside { multi: false, ruleless: Some(name) }
                    }
                }
            }
            Expr::Tuple(items) | Expr::List(items, ..) => {
                let mut inside = Inside::default();
                for a in items {
                    inside = inside.join(self.scan(a)?);
                }
                inside
            }
            // 点ごとの極限は中を見ない（中身は主値で計算する 1 つの関数）。座標に依れば枝の規則が無い関数として扱う
            Expr::Binder { .. } if self.depends(e) => Inside { multi: false, ruleless: Some("極限") },
            // 展開されていない節は、コンパイルのときに誤りになる
            _ => Inside::default(),
        })
    }

    /// 多価の関数の場所を足す（形が同じ節が既にあれば、それと同じ場所）
    fn site(&mut self, e: &Expr, family: Family, inside: Inside) -> Result<Inside, String> {
        if let Some(name) = inside.ruleless {
            return Err(ruleless(name));
        }
        if !self.sites.iter().any(|s| s.node == *e) {
            let canon = self.sites.len();
            self.sites.push(Site { node: e.clone(), family, canon });
        }
        Ok(Inside { multi: true, ruleless: None })
    }

    /// 累乗 $u^v$ の枝の作り方（一価なら None）
    fn pow_rules(&self, base: &Expr, exp: &Expr) -> Option<Family> {
        // 底が座標に依らない a^v は exp(v log a) の一価（2^z・e^z。log a の別の値は別の整関数で、z を動かしてもつながらない）
        if !self.depends(base) {
            return None;
        }
        if self.depends(exp) {
            return Some(Family::Infinite(Gen::Turn));
        }
        let a = self.const_value(exp)?;
        if !(a.re.is_finite() && a.im.is_finite()) {
            return None;
        }
        if a.im == 0.0 {
            if let Some((p, q)) = rational(a.re) {
                if q == 1 {
                    return None;
                }
                return Some(Family::Finite((0..q).map(|k| Rule::Affine(root_of_unity(k * p, q), ZERO)).collect()));
            }
        }
        Some(Family::Infinite(Gen::Power(a)))
    }

    fn kind(&self, f: Func, args: &[Expr], e: &Expr) -> Kind {
        if !self.depends(e) {
            return Kind::Plain;
        }
        let im = |v: f64| C::new(0.0, v);
        let re = |v: f64| C::new(v, 0.0);
        // k ごとに 1 つ（P + k·step）か 2 つ（arcsin なら P + 2kπ と −P + π + 2kπ）。窓の順に並べる
        let single = |step: C| Kind::Site(Family::Infinite(Gen::Affine { parts: [(1.0, ZERO), (1.0, ZERO)], len: 1, step }));
        let pair = |b: C, step: C| Kind::Site(Family::Infinite(Gen::Affine { parts: [(1.0, ZERO), (-1.0, b)], len: 2, step }));
        use Func::*;
        match (f, args.len()) {
            (Sqrt, 1) => Kind::Site(Family::Finite(vec![Rule::Affine(ONE, ZERO), Rule::Affine(C::new(-1.0, 0.0), ZERO)])),
            (Ln, 1) => single(im(TAU)),
            (Log10, 1) => single(im(TAU / LN_10)),
            (Asin, 1) => pair(re(PI), re(TAU)),
            (Acos, 1) => pair(ZERO, re(TAU)),
            (Atan, 1) => single(re(PI)),
            (Asinh, 1) => pair(im(PI), im(TAU)),
            (Acosh, 1) => pair(ZERO, im(TAU)),
            (Atanh, 1) => single(im(PI)),
            (LambertW, 1) => Kind::Site(Family::Infinite(Gen::Lambert)),
            _ if self.analytic(f, args) => Kind::Plain,
            _ => Kind::RuleLess(func_name(f)),
        }
    }

    /// 多価の引数をそのまま通せる一価の関数か（整関数・有理型関数。ほかの引数が定数で、次数などが整数のとき）
    fn analytic(&self, f: Func, args: &[Expr]) -> bool {
        use Func::*;
        let fixed = |i: usize| !self.depends(&args[i]);
        let int = |i: usize, nonneg: bool| self.const_int(&args[i], nonneg);
        match (f, args.len()) {
            (
                Sin | Cos | Tan | Sec | Csc | Cot | Sinh | Cosh | Tanh | Exp | Sinc | Erf | Erfc | Erfi | Dawson | FresnelS | FresnelC
                | SinInt | SinhInt | AiryAi | AiryBi | AiryAiPrime | AiryBiPrime | Gamma | Digamma | Zeta | Eta,
                1,
            ) => true,
            (Polygamma, 2) => int(0, true),
            (BesselJ | BesselI, 2) => int(0, false),
            (SphericalJ | SphericalY | HermiteH | ChebyshevT | ChebyshevU | LegendreP | LaguerreL, 2) => int(0, true),
            (LaguerreL | GegenbauerC, 3) => int(0, true) && fixed(1),
            (JacobiP, 4) => int(0, true) && fixed(1) && fixed(2),
            (Hyp0F1, 2) => fixed(0),
            (Hyp1F1, 3) => fixed(0) && fixed(1),
            (JacobiSN | JacobiCN | JacobiDN, 2) => fixed(1),
            (WeierstrassP | WeierstrassPPrime, 3) => fixed(1) && fixed(2),
            _ => false,
        }
    }
}

/// 分母が [`MAX_DENOMINATOR`] 以下の既約分数 p/q（一番小さい q）
fn rational(x: f64) -> Option<(i64, i64)> {
    (1..=MAX_DENOMINATOR).find_map(|q| {
        let p = (x * q as f64).round();
        ((x - p / q as f64).abs() <= 1e-12 * x.abs().max(1.0)).then_some((p as i64, q))
    })
}

/// $e^{2\pi i n/q}$。実部・虚部が 0・±1/2・±1 に近ければその値にそろえる（$\sqrt u$ を $u^{1/2}$ と書いても、2 つ目の枝がちょうど $-P$）
fn root_of_unity(n: i64, q: i64) -> C {
    let r = n.rem_euclid(q);
    let (s, c) = (TAU * r as f64 / q as f64).sin_cos();
    let snap = |v: f64| [0.0, 0.5, -0.5, 1.0, -1.0].into_iter().find(|t| (v - t).abs() < 1e-15).unwrap_or(v);
    C::new(snap(c), snap(s))
}

/// $e^{2\pi i k a}$（a は複素数の定数）
fn turn(a: C, k: i64) -> C {
    let k = k as f64;
    let frac = (k * a.re).rem_euclid(1.0);
    C::from_polar((-TAU * k * a.im).exp(), TAU * frac)
}

/// 複素数の定数の式
fn cnum(c: C) -> Expr {
    let i_times = |v: f64| Expr::Bin(BinOp::Mul, Box::new(Expr::Num(v)), Box::new(Expr::Const(Constant::I)));
    if c.im == 0.0 {
        Expr::Num(c.re)
    } else if c.re == 0.0 {
        i_times(c.im)
    } else {
        Expr::Bin(BinOp::Add, Box::new(Expr::Num(c.re)), Box::new(i_times(c.im)))
    }
}

/// 主値の節 `p` から、枝の作り方 `rule` の式を作る
fn apply(rule: Rule, p: Expr) -> Expr {
    match rule {
        Rule::Affine(a, b) => {
            let scaled = if a == ONE {
                p
            } else if a == -ONE {
                Expr::Neg(Box::new(p))
            } else {
                Expr::Bin(BinOp::Mul, Box::new(cnum(a)), Box::new(p))
            };
            if b == ZERO {
                scaled
            } else {
                Expr::Bin(BinOp::Add, Box::new(scaled), Box::new(cnum(b)))
            }
        }
        Rule::Turn(0) | Rule::Lambert(0) => p,
        Rule::Turn(k) => {
            let Expr::Bin(BinOp::Pow, _, v) = &p else { return p };
            let arg = Expr::Bin(BinOp::Mul, Box::new(cnum(C::new(0.0, TAU * k as f64))), v.clone());
            Expr::Bin(BinOp::Mul, Box::new(p), Box::new(Expr::Call(Func::Exp, vec![arg])))
        }
        Rule::Lambert(k) => {
            let Expr::Call(_, args) = &p else { return p };
            Expr::Call(Func::LambertW, vec![Expr::Num(k as f64), args[0].clone()])
        }
    }
}

/// 場所ごとの番号 `assign`（同じ場所をまとめた先の番号で引く）で、枝の式を作る。内側から作る。
/// `rules[s]` は場所 s の枝の作り方（[`Layout::rules`]）
fn build(e: &Expr, sites: &[Site], rules: &[Vec<Rule>], assign: &[usize]) -> Expr {
    let rec = |a: &Expr| build(a, sites, rules, assign);
    let rebuilt = match e {
        Expr::Neg(a) => Expr::Neg(Box::new(rec(a))),
        Expr::Bin(o, a, b) => Expr::Bin(*o, Box::new(rec(a)), Box::new(rec(b))),
        Expr::Call(f, args) => Expr::Call(*f, args.iter().map(rec).collect()),
        Expr::Tuple(items) => Expr::Tuple(items.iter().map(rec).collect()),
        Expr::List(items, from) => Expr::List(items.iter().map(rec).collect(), from.clone()),
        _ => return e.clone(),
    };
    if matches!(e, Expr::Call(..) | Expr::Bin(BinOp::Pow, ..)) {
        if let Some(s) = sites.iter().find(|s| s.node == *e) {
            return apply(rules[s.canon][assign[s.canon]], rebuilt);
        }
    }
    rebuilt
}

/// n 乗根 `surd(x, n)`・`cbrt(x)` を主値の累乗 $x^{1/n}$ に直す（枝ごとに式の中の i の有無が変わっても、同じ値の集合になるように。
/// i の無い式では `surd` が実数の根を返し、i のある式では主値を返すため）
pub(crate) fn principal_roots(e: &Expr) -> Expr {
    let pow = |x: Expr, n: Expr| {
        Expr::Bin(BinOp::Pow, Box::new(x), Box::new(Expr::Bin(BinOp::Div, Box::new(Expr::Num(1.0)), Box::new(n))))
    };
    match e {
        Expr::Neg(a) => Expr::Neg(Box::new(principal_roots(a))),
        Expr::Bin(o, a, b) => Expr::Bin(*o, Box::new(principal_roots(a)), Box::new(principal_roots(b))),
        Expr::Call(Func::Surd, args) if args.len() == 2 => pow(principal_roots(&args[0]), principal_roots(&args[1])),
        Expr::Call(Func::Cbrt, args) if args.len() == 1 => pow(principal_roots(&args[0]), Expr::Num(3.0)),
        Expr::Call(f, args) => Expr::Call(*f, args.iter().map(principal_roots).collect()),
        Expr::Tuple(items) => Expr::Tuple(items.iter().map(principal_roots).collect()),
        Expr::List(items, from) => Expr::List(items.iter().map(principal_roots).collect(), from.clone()),
        _ => e.clone(),
    }
}

/// 表示範囲の中の乱数の標本点（座標ごとの列。種は固定の splitmix64）
fn samples(dom: &[(f64, f64)]) -> Vec<Vec<f64>> {
    let mut s = SEED;
    let mut next = || {
        s = s.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = s;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        z ^= z >> 31;
        (z >> 11) as f64 / (1u64 << 53) as f64
    };
    dom.iter().map(|&(lo, hi)| (0..SAMPLES).map(|_| lo + (hi - lo) * next()).collect()).collect()
}

fn finite(z: C) -> bool {
    z.re.is_finite() && z.im.is_finite()
}

/// 同じ値か（有限でない値どうしは同じ）
fn same(a: C, b: C) -> bool {
    match (finite(a), finite(b)) {
        (true, true) => (a - b).norm() <= SAME_REL * a.norm().max(b.norm()) + SAME_ABS,
        (fa, fb) => !fa && !fb,
    }
}

/// 全部の標本点で同じ値か
fn same_values(a: &[C], b: &[C]) -> bool {
    a.iter().zip(b).all(|(x, y)| same(*x, *y))
}

/// どちらも有限な標本点が 1 つはあるか（どこでも定義されない 2 つの式を、同じ場所にまとめない）
fn any_finite(a: &[C], b: &[C]) -> bool {
    a.iter().zip(b).any(|(x, y)| finite(*x) && finite(*y))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::parser::parse;

    const DOM: [(f64, f64); 2] = [(-3.0, 3.0), (-3.0, 3.0)];
    /// 確かめる点（主値の切れ目・分岐点から離れた所。負の実軸のすぐ上も 1 つ）
    const POINTS: [(f64, f64); 6] = [(0.7, 0.3), (-1.2, 0.5), (-0.8, -1.1), (2.1, -0.4), (-2.5, 0.01), (0.3, 2.2)];

    /// z を x + i y に置き換えた式
    fn in_z(src: &str) -> Expr {
        let z = parse("(x + i*y)").unwrap();
        parse(src).unwrap().substitute(&|n| (n == "z").then(|| z.clone()))
    }

    fn branches_with(src: &str, sheets: usize, params: &Params) -> Result<Branches, String> {
        enumerate(&in_z(src), &["x", "y"], params, sheets, &DOM)
    }

    fn branches(src: &str, sheets: usize) -> Branches {
        branches_with(src, sheets, &Params::new()).unwrap_or_else(|e| panic!("{src}: {e}"))
    }

    /// 点 z での全部の枝の値
    fn values_at(br: &Branches, z: C) -> Vec<C> {
        br.eval(&[&[z.re], &[z.im]], 1)
    }

    fn close(a: C, b: C, tol: f64) -> bool {
        (a - b).norm() <= tol * a.norm().max(b.norm()).max(1.0)
    }

    /// 値が全部違う（枝が重なっていない）
    fn distinct(v: &[C]) {
        for i in 0..v.len() {
            for j in 0..i {
                assert!((v[i] - v[j]).norm() > 1e-6, "枝 {i} と {j} が同じ値 {}", v[i]);
            }
        }
    }

    /// すべての点で、枝の数が `n`、値が全部違い、`inverse(z, w)` が 0（元に戻すと z）
    fn check(src: &str, sheets: usize, n: usize, inverse: impl Fn(C, C) -> C) {
        let br = branches(src, sheets);
        assert_eq!(br.len(), n, "{src}（log の枚数 {sheets}）の枝の数");
        for &(x, y) in &POINTS {
            let z = C::new(x, y);
            let v = values_at(&br, z);
            distinct(&v);
            for w in &v {
                let r = inverse(z, *w);
                assert!(r.norm() <= 1e-12 * (1.0 + z.norm()) * (1.0 + w.norm()), "{src}: z = {z}, w = {w}, 元に戻した差 {r}");
            }
        }
    }

    /// すべての点で、各枝の値が `expected(z)` のどれかと 1e-12 以内で一致し、使った候補が全部違う
    fn matches_closed_form(src: &str, sheets: usize, expected: impl Fn(C) -> Vec<C>) {
        let br = branches(src, sheets);
        for &(x, y) in &POINTS {
            let z = C::new(x, y);
            let cand = expected(z);
            let mut used = vec![false; cand.len()];
            for w in values_at(&br, z) {
                let j = cand.iter().position(|c| close(*c, w, 1e-12)).unwrap_or_else(|| panic!("{src}: z = {z} の値 {w} が正解の中に無い"));
                assert!(!used[j], "{src}: z = {z} で同じ正解に 2 つの枝");
                used[j] = true;
            }
        }
    }

    #[test]
    fn window_is_around_the_principal_value() {
        assert_eq!(window(1), vec![0]);
        assert_eq!(window(2), vec![0, 1]);
        assert_eq!(window(3), vec![0, 1, -1]);
        assert_eq!(window(4), vec![0, 1, -1, 2]);
        assert_eq!(window(9), vec![0, 1, -1, 2, -2, 3, -3, 4, -4]);
    }

    #[test]
    fn rational_exponents() {
        assert_eq!(rational(2.0 / 3.0), Some((2, 3)));
        assert_eq!(rational(0.5), Some((1, 2)));
        assert_eq!(rational(-1.5), Some((-3, 2)));
        assert_eq!(rational(4.0 / 6.0), Some((2, 3)));
        assert_eq!(rational(1.0 / 12.0), Some((1, 12)));
        assert_eq!(rational(1.0 / 13.0), None);
        assert_eq!(rational(std::f64::consts::SQRT_2), None);
        assert_eq!(root_of_unity(1, 2), C::new(-1.0, 0.0));
        assert_eq!(root_of_unity(3, 4), C::new(0.0, -1.0));
        assert_eq!(root_of_unity(1, 3).re, -0.5);
    }

    /// 完了の条件の枝の数（値は元に戻して確かめる）
    #[test]
    fn counts_of_the_plan() {
        check("sqrt(z)", 3, 2, |z, w| w * w - z);
        check("z^(2/3)", 3, 3, |z, w| w * w * w - z * z);
        check("sqrt(1 + sqrt(z))", 3, 4, |z, w| (w * w - 1.0) * (w * w - 1.0) - z);
        check("sqrt(z)^2", 3, 1, |z, w| w - z);
        for s in 1..=MAX_LOG_SHEETS {
            check("ln(z)", s, s, |z, w| w.exp() - z);
            check("arcsin(z)", s, 2 * s, |z, w| w.sin() - z);
        }
    }

    #[test]
    fn log_branches_are_the_window_around_the_principal_value() {
        for s in 1..=MAX_LOG_SHEETS {
            matches_closed_form("ln(z)", s, |z| window(s).iter().map(|&k| z.ln() + C::new(0.0, TAU * k as f64)).collect());
            let br = branches("ln(z)", s);
            assert!(br.truncated);
            assert_eq!(br.choices, (0..s).map(|j| vec![j]).collect::<Vec<_>>());
        }
    }

    /// 逆三角関数の枝は $(-1)^m \operatorname{Arcsin} z + m\pi$ など（主値を別の式で計算した正解と比べる）
    #[test]
    fn inverse_trig_branches_match_closed_forms() {
        for s in [1, 3, 9] {
            let w = window(s);
            let ms = || w.iter().flat_map(|&k| [2 * k, 2 * k + 1]).map(|m| m as f64);
            let sign = |m: f64| if m.rem_euclid(2.0) == 0.0 { 1.0 } else { -1.0 };
            matches_closed_form("arcsin(z)", s, |z| ms().map(|m| sign(m) * z.asin() + m * PI).collect());
            matches_closed_form("arccos(z)", s, |z| w.iter().flat_map(|&k| [z.acos() + TAU * k as f64, -z.acos() + TAU * k as f64]).collect());
            matches_closed_form("arctan(z)", s, |z| w.iter().map(|&k| z.atan() + k as f64 * PI).collect());
            matches_closed_form("arcsinh(z)", s, |z| ms().map(|m| sign(m) * z.asinh() + C::new(0.0, m * PI)).collect());
            matches_closed_form("arccosh(z)", s, |z| w.iter().flat_map(|&k| [z.acosh() + C::new(0.0, TAU * k as f64), -z.acosh() + C::new(0.0, TAU * k as f64)]).collect());
            matches_closed_form("arctanh(z)", s, |z| w.iter().map(|&k| z.atanh() + C::new(0.0, k as f64 * PI)).collect());
            check("arccos(z)", s, 2 * s, |z, w| w.cos() - z);
            check("arctan(z)", s, s, |z, w| w.tan() - z);
            check("arcsinh(z)", s, 2 * s, |z, w| w.sinh() - z);
            check("arccosh(z)", s, 2 * s, |z, w| w.cosh() - z);
            check("arctanh(z)", s, s, |z, w| w.tanh() - z);
        }
    }

    #[test]
    fn other_log_like_functions() {
        check("log(z)", 3, 3, |z, w| (w * LN_10).exp() - z);
        check("lambertW(z)", 3, 3, |z, w| w * w.exp() - z);
        matches_closed_form("lambertW(z)", 5, |z| window(5).iter().map(|&k| crate::special::lambert_w(k as f64, z)).collect());
        // 有理数でない指数・複素数の指数・座標に依る指数は D2 の枚数
        let sq2 = std::f64::consts::SQRT_2;
        matches_closed_form("z^sqrt(2)", 3, |z| window(3).iter().map(|&k| (sq2 * (z.ln() + C::new(0.0, TAU * k as f64))).exp()).collect());
        matches_closed_form("z^i", 3, |z| window(3).iter().map(|&k| (C::i() * (z.ln() + C::new(0.0, TAU * k as f64))).exp()).collect());
        matches_closed_form("z^z", 3, |z| window(3).iter().map(|&k| (z * (z.ln() + C::new(0.0, TAU * k as f64))).exp()).collect());
        // 分母が 12 を超える有理数は、有理数でない指数と同じ扱い
        assert_eq!(branches("z^(1/12)", 3).len(), 12);
        assert_eq!(branches("z^(1/13)", 3).len(), 3);
        assert!(branches("z^(1/13)", 3).truncated);
    }

    #[test]
    fn roots_and_powers() {
        check("z^0.5", 3, 2, |z, w| w * w - z);
        check("z^(-1/2)", 3, 2, |z, w| w * w * z - 1.0);
        check("z^(3/2)", 3, 2, |z, w| w * w - z * z * z);
        check("(z^3 - 1)^(1/3)", 3, 3, |z, w| w * w * w - (z * z * z - 1.0));
        check("cbrt(z^3 - 1)", 3, 3, |z, w| w * w * w - (z * z * z - 1.0));
        check("sqrt(z*(z - 1))", 3, 2, |z, w| w * w - z * (z - 1.0));
        check("sqrt((z^2 - 1)*(z^2 - 4))", 3, 2, |z, w| w * w - (z * z - 1.0) * (z * z - 4.0));
        // 整数乗・底が定数の累乗・定数の √ は一価
        for src in ["z^2 + 1", "2^z", "exp(z)", "sqrt(2)*z", "e^z"] {
            let br = branches(src, 3);
            assert_eq!((br.len(), br.sites, br.truncated), (1, 0, false), "{src}");
        }
        // 多価の引数を通す一価の関数
        check("exp(sqrt(z))", 3, 2, |z, w| w.ln() * w.ln() - z);
        check("2^sqrt(z)", 3, 2, |z, w| {
            let l = w.ln() / 2f64.ln();
            l * l - z
        });
        check("sin(sqrt(z))", 3, 2, |z, w| w.asin() * w.asin() - z);
        // 6 重の √ はちょうど 64 枚（z^(1/64) の全部の値）
        check("sqrt(sqrt(sqrt(sqrt(sqrt(sqrt(z))))))", 3, 64, |z, w| w.powi(64) - z);
    }

    /// 形が同じ節は同じ番号を使う（√z + 1/√z は 2 枚で、4 枚にならない）
    #[test]
    fn same_node_shares_the_branch() {
        let br = branches("sqrt(z) + 1/sqrt(z)", 3);
        assert_eq!((br.len(), br.sites, br.combos), (2, 1, 2));
        for &(x, y) in &POINTS {
            let z = C::new(x, y);
            for w in values_at(&br, z) {
                // w = s + 1/s（s² = z）なら w² = z + 2 + 1/z
                assert!(close(w * w, z + 2.0 + 1.0 / z, 1e-12), "z = {z}, w = {w}");
            }
        }
        assert_eq!(branches("sqrt(z)*sqrt(z)", 3).len(), 1);
        assert_eq!(branches("ln(z) - ln(z)", 3).len(), 1);
        assert_eq!(branches("ln(z) + ln(z)", 3).len(), 3);
    }

    /// 形が違っても全部の枝が一致する場所は 1 つにまとめる（√z と z^(1/2)、∛ の書き方の違い）
    #[test]
    fn equal_sites_are_unified() {
        let br = branches("sqrt(z)*z^(1/2)", 3);
        assert_eq!((br.len(), br.sites, br.combos), (1, 1, 2));
        check("sqrt(z)*z^(1/2)", 3, 1, |z, w| w - z);
        check("sqrt(z) - z^(1/2)", 3, 1, |_, w| w);
        check("cbrt(z) / z^(1/3)", 3, 1, |_, w| w - 1.0);
        // 値が定数倍だけ違う場所（√(4z) = 2√z）はまとめない: 組み合わせ 4 通りが 2√z, 0, −2√z の 3 枚
        let br = branches("sqrt(z) + sqrt(4*z)/2", 3);
        assert_eq!((br.sites, br.combos, br.len()), (2, 4, 3));
    }

    /// 重複を除く: 組み合わせの数と、残る枝の数
    #[test]
    fn duplicates_are_removed() {
        // (√z)² は 2 通りが同じ z
        let br = branches("sqrt(z)^2", 3);
        assert_eq!((br.combos, br.len()), (2, 1));
        // √(z²) は ±z の 2 枚（主値の切れ目で入れ替わるが、値の集合は同じ）
        let br = branches("sqrt(z^2)", 3);
        assert_eq!((br.combos, br.len()), (2, 2));
        // J₀ は偶関数なので J₀(±√z) は 1 枚、J₁ は奇関数なので 2 枚
        assert_eq!(branches("besselJ(0, sqrt(z))", 3).len(), 1);
        assert_eq!(branches("besselJ(1, sqrt(z))", 3).len(), 2);
        // 別々の √ の 2 乗の和は、組み合わせ 2⁶ = 64 通りが全部同じ
        let br = branches("sqrt(z)^2 + sqrt(z+1)^2 + sqrt(z+2)^2 + sqrt(z+3)^2 + sqrt(z+4)^2 + sqrt(z+5)^2", 3);
        assert_eq!((br.sites, br.combos, br.len()), (6, 64, 1));
    }

    /// 枝の爆発: 重複を除く前に 64 を超えたら打ち切る
    #[test]
    fn too_many_branches() {
        let err = |src: &str, s: usize| branches_with(src, s, &Params::new()).unwrap_err();
        let msg = "枝が多すぎます（64 まで）";
        assert_eq!(err("sqrt(sqrt(sqrt(sqrt(sqrt(sqrt(sqrt(z)))))))", 3), msg);
        // 重複を除けば 1 枚になる式でも、数えるのは除く前（2⁷ = 128）
        assert_eq!(err("sqrt(z)^2 + sqrt(z+1)^2 + sqrt(z+2)^2 + sqrt(z+3)^2 + sqrt(z+4)^2 + sqrt(z+5)^2 + sqrt(z+6)^2", 3), msg);
        // log の 4 重は 3⁴ = 81 で打ち切り、2 枚なら 2⁴ = 16
        assert_eq!(err("ln(ln(ln(ln(z))))", 3), msg);
        let br = branches("ln(ln(ln(ln(z))))", 2);
        assert_eq!((br.combos, br.len()), (16, 16));
        // arcsin は 2 × 枚数: 9 枚なら 18、2 つの別の arcsin は 324 で打ち切り
        assert_eq!(branches("arcsin(z)", 9).len(), 18);
        assert_eq!(err("arcsin(z) + arcsin(2*z)", 9), msg);
    }

    /// 枝の規則が無い関数が、多価の関数の内側・外側にあると誤り。つながっていなければそのまま
    #[test]
    fn functions_without_rules() {
        let err = |src: &str| branches_with(src, 3, &Params::new()).unwrap_err();
        assert_eq!(err("floor(sqrt(z))"), "リーマン面にできない関数が入っています（floor）");
        assert_eq!(err("sqrt(abs(z))"), "リーマン面にできない関数が入っています（abs）");
        assert_eq!(err("ln(arg(z) + 1)"), "リーマン面にできない関数が入っています（arg）");
        assert_eq!(err("sqrt(Re(z))"), "リーマン面にできない関数が入っています（Re）");
        // 整数でない次数のベッセル関数・規則の無い特殊関数・枝を選んだランベルトの W
        assert_eq!(err("sqrt(besselJ(0.5, z))"), "リーマン面にできない関数が入っています（besselJ）");
        assert_eq!(err("polylog(2, sqrt(z))"), "リーマン面にできない関数が入っています（polylog）");
        assert_eq!(err("sqrt(lambertW(1, z))"), "リーマン面にできない関数が入っています（lambertW）");
        // 多価の関数とつながっていない規則の無い関数は、一価としてそのまま
        check("sqrt(z) + abs(z)", 3, 2, |z, w| (w - z.norm()) * (w - z.norm()) - z);
        assert_eq!(branches("sqrt(z) + floor(x)", 3).len(), 2);
        // 座標に依らない引数なら規則の無い関数も定数
        assert_eq!(branches("sqrt(z + abs(-2))", 3).len(), 2);
    }

    /// スライダーは定数（今の値）として扱う
    #[test]
    fn parameters_are_constants() {
        let mut ps = Params::new();
        ps.insert("a".into(), C::new(0.3, 0.2));
        ps.insert("b".into(), C::new(1.0 / 3.0, 0.0));
        ps.insert("c".into(), C::new(0.37, 0.0));
        let n = |src: &str| branches_with(src, 3, &ps).unwrap().len();
        assert_eq!(n("sqrt((z - 1)*(z - a))"), 2);
        assert_eq!(n("z^b"), 3);
        assert_eq!(n("z^c"), 3);
        assert_eq!(n("sqrt(a)*z"), 1);
        assert_eq!(n("a^z"), 1);
    }

    /// 枝 0 は主値（元の式と同じ値）。番号は内側の場所が一番速く変わる
    #[test]
    fn branch_zero_is_the_principal_value() {
        for src in ["sqrt(1 + sqrt(z))", "arcsin(z)", "ln(z)", "z^(2/3)", "lambertW(z)", "z^z", "sqrt(z) + 1/sqrt(z)"] {
            let br = branches(src, 3);
            let orig = Program::compile(&in_z(src), &["x", "y"]).unwrap();
            for &(x, y) in &POINTS {
                let mut o = [ZERO];
                orig.eval_batch(&[&[x], &[y]], &mut o);
                assert_eq!(values_at(&br, C::new(x, y))[0], o[0], "{src}");
            }
        }
        let br = branches("sqrt(1 + sqrt(z))", 3);
        assert_eq!(br.choices, vec![vec![0, 0], vec![1, 0], vec![0, 1], vec![1, 1]]);
    }

    /// 値の集合の並べ方（[`Branches::eval`]）
    #[test]
    fn eval_layout() {
        let br = branches("z^(1/3)", 3);
        let xs = [0.7, -1.2, 2.0];
        let ys = [0.3, 0.5, -1.0];
        let v = br.eval(&[&xs, &ys], 3);
        assert_eq!(v.len(), 9);
        for p in 0..3 {
            let z = C::new(xs[p], ys[p]);
            let set = &v[p * 3..p * 3 + 3];
            distinct(set);
            assert!(set.iter().all(|w| close(w * w * w, z, 1e-13)));
            assert_eq!(set[0], values_at(&br, z)[0]);
        }
    }

    /// R2 が使う道: 陽関数の行の式（展開の後の構文木）と、縦でない 2 つの座標
    #[test]
    fn explicit_plot_expression() {
        for (src, n) in [("z = sqrt(x + i y)", 2), ("z = (x + i y)^(2/3)", 3), ("z = arcsin(x + i y)", 6), ("z = cbrt((x + i y)^3 - 1)", 3), ("z = ln(x + i y)", 3)] {
            let crate::equation::Plot::Explicit { axis: 2, names, expr, .. } = crate::equation::compile(src).unwrap() else {
                panic!("{src} が陽関数にならない")
            };
            let br = enumerate(&expr, &[&names[0], &names[1]], &Params::new(), DEFAULT_LOG_SHEETS, &DOM).unwrap();
            assert_eq!(br.len(), n, "{src}");
        }
    }

    #[test]
    fn sheets_are_clamped_and_domain_is_checked() {
        assert_eq!(branches("ln(z)", 0).len(), 1);
        assert_eq!(branches("ln(z)", 20).len(), MAX_LOG_SHEETS);
        assert!(enumerate(&in_z("sqrt(z)"), &["x", "y"], &Params::new(), 3, &DOM[..1]).is_err());
    }
}
