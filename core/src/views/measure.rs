//! 測度の値・$\mu(A)$・$\int_A f\,d\mu$・外測度・容積・$L^p$ ノルム（文書 28 の 2.6・2.7・2.7a・RL2・RL5・RL7）。
//!
//! 命令の引数（解析器 `parser/notation.rs` が作る。**集合の引数は `Expr::Cond(Formula::Set(集合))`** で、[`set_of`] が取り出す）:
//!
//! | 届く文 | 命令 | 引数 |
//! |---|---|---|
//! | `mu([0,2]∪[3,4])`・`{lambda}(A)`・`m(A)`・`{count}(⦃1,2,5⦄)` | `measure` | 測度の式, 集合 |
//! | `mu^(∗)(A)`・`{mu}_(*)(A)` | `outermeasure`・`innermeasure` | 測度の名前, 集合 |
//! | `conj(J)(A)`・`{under_J}(A)`・`{outercontent}(A)`・`{innercontent}(A)` | `outercontent`・`innercontent` | 集合 |
//! | `abs(A)`（条件・区間で決めた集合）・`{length}(A)`・`{area}(A)`・`{volume}(A)` | `size`・`length`・`area`・`volume` | 集合 |
//! | `f_(*) mu`・`f_(*)(@restrict(…))`（`f_(*) mu(B)` は `measure` の測度の式） | `pushforward` | 写像の名前, 測度の式 |
//! | `@restrict(mu,A)`・`@pointmass(a)` | `restrict`・`pointmass` | 測度の式, 集合・点の式（組も） |
//! | `@lebint(集合; 測度; x)(f)` | `lebint` | x, 集合, 測度の式（`{dx}` は、$dx$ と書いた 1 次元の集合の上の積分）, f |
//! | `@lpnorm(f,p)`・`@lpnorm(f,p,{mu})`・`@lpnormon(f,p,集合)` | `lpnorm`・`lpnormon` | f, p（∞ は `Num(∞)`）, 測度の式・集合 |
//! | `@esssup(f)`・`@esssup(f,集合)` | `esssup`・`essinf` | f, 集合 |
//! | `{disc}(f)`・`D_(f)`（集合の位置） | [`named_set`] | 関数の名前 |
//!
//! - 測度の式の名前: `mu`・`{lambda}`・`{count}`（数える測度）・`{delta}_1`（字句では `delta1`。点 1 の重み）・決めた行の名前
//! - 測度の行 `mu=2{lambda}+3{delta}_1`・`d mu=e^(-x)dx`・`mu((a,b])=F(b)-F(a)`・`mu(A)=@intset(…)` は [`claim`] が引き受ける。
//!   **`marks` に `mu%measure`（`crate::parser::MEASURE`）を入れる**と、`mu(…)` の括弧がいつも集合になり、`∫_A f dμ`（A が名前・平面の集合の
//!   ときの `{by_mu}` の印）が [`over_region`] へ来る
//! - 今は印を付ける行が無いので、平面の集合の上の `∫ f dμ` は今までどおり面積で計算する
//! - テストは `core/tests/view_measure.rs`

use super::{soon, Claim, Known, Row, Shaped};
use crate::expand::{Expander, Val};
use crate::parser::{BinOp, Expr, Formula, SetE};

/// 不連続点の集合 $D_f$ を運ぶ名前の頭（`SetE::Named("disc of f")`。空白があるので、書いた名前とぶつからない）
pub const DISCONTINUITIES: &str = "disc of ";

/// 測度の行・$\mu(A)$ の行の絵。中身は RL2・RL7
pub fn row(_: &Row) -> Result<Shaped, String> {
    Ok(Shaped::No)
}

/// 測度の行を引き受ける。中身は RL2（今は、どの行も今までどおり）
pub fn claim(_: &str, _: &Known) -> Option<Claim> {
    None
}

/// 名前で運ぶ集合（[`crate::expand::set_def`] から）: 不連続点の集合。中身は RL5（今は無いので、使う所が「集合ではありません」と言う）
pub(crate) fn named_set(name: &str) -> Option<SetE> {
    let _function = name.strip_prefix(DISCONTINUITIES)?;
    None
}

/// 引数の集合
pub(crate) fn set_of(e: &Expr) -> Option<&SetE> {
    match e {
        Expr::Cond(f) => match &**f {
            Formula::Set(s) => Some(s),
            _ => None,
        },
        _ => None,
    }
}

/// 測度の名前と同じ名前のスライダーがあれば、今までどおりの積（μ·[a, b]・μ·A）
fn taken(x: &mut Expander, args: &[Expr]) -> Option<Result<Val, String>> {
    let Expr::Var(name) = args.first()? else { return None };
    if !x.params.contains_key(name) {
        return None;
    }
    let right = match args.get(1).and_then(set_of)? {
        SetE::Interval { lo, hi, lo_open: false, hi_open: false } => Expr::List(vec![lo.clone(), hi.clone()]),
        SetE::Interval { lo, hi, lo_open: true, hi_open: true } => Expr::Tuple(vec![lo.clone(), hi.clone()]),
        SetE::Named(n) => Expr::Var(n.clone()),
        _ => return Some(Err(format!("{name} はスライダーなので、集合の測度にできません（測度には、ほかの名前を使ってください）"))),
    };
    Some(x.val(&Expr::Bin(BinOp::Mul, Box::new(Expr::Var(name.clone())), Box::new(right))))
}

/// $\mu(A)$
pub(crate) fn measure(x: &mut Expander, args: &[Expr]) -> Result<Val, String> {
    taken(x, args).unwrap_or_else(|| Err(soon("測度 μ(A)")))
}

/// 外測度 $\mu^*(A)$
pub(crate) fn outermeasure(_: &mut Expander, _: &[Expr]) -> Result<Val, String> {
    Err(soon("外測度 μ*(A)"))
}

/// 内測度 $\mu_*(A)$
pub(crate) fn innermeasure(_: &mut Expander, _: &[Expr]) -> Result<Val, String> {
    Err(soon("内測度 μ_*(A)"))
}

/// ジョルダン外容積
pub(crate) fn outercontent(_: &mut Expander, _: &[Expr]) -> Result<Val, String> {
    Err(soon("ジョルダン外容積"))
}

/// ジョルダン内容積
pub(crate) fn innercontent(_: &mut Expander, _: &[Expr]) -> Result<Val, String> {
    Err(soon("ジョルダン内容積"))
}

/// $|A|$（有限集合なら個数、ほかは長さ・面積・体積）
pub(crate) fn size(_: &mut Expander, _: &[Expr]) -> Result<Val, String> {
    Err(soon("集合の大きさ |A|"))
}

/// 長さ
pub(crate) fn length(_: &mut Expander, _: &[Expr]) -> Result<Val, String> {
    Err(soon("集合の長さ"))
}

/// 面積
pub(crate) fn area(_: &mut Expander, _: &[Expr]) -> Result<Val, String> {
    Err(soon("集合の面積"))
}

/// 体積
pub(crate) fn volume(_: &mut Expander, _: &[Expr]) -> Result<Val, String> {
    Err(soon("集合の体積"))
}

/// 写した測度 $f_*\mu$（値にならない。測度の行の中で使う）
pub(crate) fn pushforward(_: &mut Expander, _: &[Expr]) -> Result<Val, String> {
    Err(soon("写した測度 f_*μ"))
}

/// 制限 $\mu|_A$
pub(crate) fn restrict(_: &mut Expander, _: &[Expr]) -> Result<Val, String> {
    Err(soon("制限 μ|_A"))
}

/// 点の重み $\delta_a$
pub(crate) fn pointmass(_: &mut Expander, _: &[Expr]) -> Result<Val, String> {
    Err(soon("点の重み δ_a"))
}

/// $\int_A f\,d\mu$
pub(crate) fn lebint(_: &mut Expander, args: &[Expr]) -> Result<Val, String> {
    // dx と書いた区間の和・ℝ の上の積分は、測度の言葉を出さない
    let plain = matches!(args.get(2), Some(Expr::Var(m)) if m == "dx");
    Err(soon(if plain { "区間の和・ℝ・有限集合の上の積分" } else { "測度の積分 ∫ f dμ" }))
}

/// 測度 μ を決めた図の、平面の集合・名前の集合の上の $\int_A f\,d\mu$。`args` は `@intset` の引数（[変数の組, 条件…, 印 `mode:…`…, 中身]。
/// 印 `mode:by_mu` の名前が測度）
pub(crate) fn over_region(_: &mut Expander, _: &[Expr]) -> Result<Expr, String> {
    Err(soon("測度の積分 ∫_A f dμ"))
}

/// $\lVert f\rVert_p$・$\lVert f\rVert_{L^p(\mu)}$
pub(crate) fn lpnorm(_: &mut Expander, _: &[Expr]) -> Result<Val, String> {
    Err(soon("L^p ノルム"))
}

/// $\lVert f\rVert_{L^p(A)}$
pub(crate) fn lpnormon(_: &mut Expander, _: &[Expr]) -> Result<Val, String> {
    Err(soon("L^p ノルム"))
}

/// 本質的な上限
pub(crate) fn esssup(_: &mut Expander, _: &[Expr]) -> Result<Val, String> {
    Err(soon("本質的な上限 ess sup"))
}

/// 本質的な下限
pub(crate) fn essinf(_: &mut Expander, _: &[Expr]) -> Result<Val, String> {
    Err(soon("本質的な下限 ess inf"))
}
