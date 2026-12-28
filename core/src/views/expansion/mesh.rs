//! 三角形の網: 頂点の番号の三つ組の並び $K=[(1,2,3),(1,3,4),\dots]$ の、向きの付いた接続行列と、残りの次元。
//!
//! - $\operatorname{incidence}(K,1)$: 辺 → 頂点の $D_1$（列が辺。始点 −1・終点 +1。辺は番号の小さい方から大きい方へ、辞書の順）
//! - $\operatorname{incidence}(K,2)$: 三角形 → 辺の $D_2$（列が三角形。書いた順に回る）
//! - $\operatorname{hodge}(K)$ の行: 頂点・辺・三角形の数と、残りの次元 $E-\operatorname{rank}D_1-\operatorname{rank}D_2=\dim\ker(D_1^{\mathsf T}D_1+D_2D_2^{\mathsf T})$。
//!   網の図は、頂点を円の上に並べて辺を引いたもの（つながり方だけの図）
//!
//! 同じ点は同じ番号で書くので、球面・トーラスなど、縁を貼り合わせた面もそのまま書ける

use std::f64::consts::TAU;

use super::{line, Row, Shaped};
use crate::expand::{Expander, Val};
use crate::parser::Expr;
use crate::scene::{Label, Layer, Role, Scene, BREAK, P3};
use fieldnum::expansion::{rank, Complex};

const HOW: &str = "三角形の網は、頂点の番号（1, 2, 3, …）の三つ組の並び K = [(1,2,3),(1,3,4),…] で書いてください（同じ三角形は 1 回だけ、1 つの三角形の 3 つの番号は別々に）";

/// 網と、使った頂点の番号（小さい順）
fn read(x: &mut Expander, e: &Expr) -> Result<(Complex, Vec<i64>), String> {
    let points = crate::views::principal::points_of(x, e)?.ok_or(HOW)?;
    let mut all: Vec<[i64; 3]> = Vec::new();
    for p in &points {
        let [a, b, c] = p.as_slice() else { return Err(HOW.into()) };
        if [a, b, c].iter().any(|v| v.fract() != 0.0 || v.abs() > 1e9) {
            return Err(HOW.into());
        }
        all.push([*a as i64, *b as i64, *c as i64]);
    }
    let mut names: Vec<i64> = all.iter().flatten().copied().collect();
    names.sort_unstable();
    names.dedup();
    let id = |v: i64| names.binary_search(&v).unwrap_or(0);
    let triangles: Vec<[usize; 3]> = all.iter().map(|t| t.map(id)).collect();
    Ok((Complex::new(names.len(), &triangles).ok_or(HOW)?, names))
}

/// 式の中の $\operatorname{incidence}(K,j)$
pub(crate) fn incidence(x: &mut Expander, args: &[Expr]) -> Result<Val, String> {
    let how = || "接続行列は incidence(K, 1)（辺 → 頂点）・incidence(K, 2)（三角形 → 辺）と書きます".to_string();
    let [k, j] = args else { return Err(how()) };
    let j = x.scalar(j)?;
    let (c, _) = read(x, k)?;
    let rows = match j {
        Expr::Num(1.0) => c.first(),
        Expr::Num(2.0) => c.second(),
        _ => return Err(how()),
    };
    let (r, w) = (rows.len(), rows.first().map_or(0, Vec::len));
    crate::expand::linalg::check_numbers(r, w)?;
    let number = |v: &i64| if *v < 0 { Expr::Neg(Box::new(Expr::Num(-(*v as f64)))) } else { Expr::Num(*v as f64) };
    Ok(Val::S(crate::expand::linalg::Mat { rows: r, cols: w, items: rows.iter().flatten().map(number).collect() }.into_expr()))
}

/// 式の中の $\operatorname{hodge}(K)$: 残りの次元
pub(crate) fn left_over(x: &mut Expander, args: &[Expr]) -> Result<Val, String> {
    let [k] = args else { return Err("hodge(K) の K は、三角形の並び 1 つです".into()) };
    let left = read(x, k)?.0.left_over().ok_or("接続行列の階数を計算できません（数が大きくなりすぎます）")?;
    Ok(Val::S(Expr::Num(left as f64)))
}

/// $\operatorname{hodge}(K)$ の行
pub fn row(row: &Row) -> Result<Shaped, String> {
    let args = row.args();
    let [k] = args.as_slice() else { return Err("hodge(K) の K は、三角形の並び 1 つです".into()) };
    let e = crate::parser::parse_with(&k.text, &crate::expand::names()).map_err(|e| e.to_string())?;
    let defs = crate::expand::current_defs();
    let (c, names) = read(&mut Expander::new(&defs, row.params), &e)?;
    let (v, e, f) = (c.vertices, c.edges.len(), c.faces.len());
    let (one, two) = (rank(c.first()), rank(c.second()));
    let (Some(one), Some(two)) = (one, two) else { return Err("接続行列の階数を計算できません（数が大きくなりすぎます）".into()) };
    crate::views::note_sliders(row.source, row.params);
    let mut s = Scene::new(format!("三角形の網の上の流れの、残りの次元 = {}", e - one - two));
    s.note(format!("頂点 {v}・辺 {e}・三角形 {f}。辺の上の流れは {e} 次元"));
    s.note(format!("頂点の値の差で書ける流れ {one} 次元（rank D₁）＋ 三角形のまわりを回る流れ {two} 次元（rank D₂）＋ 残り {} 次元", e - one - two));
    s.note("残りは、どの頂点でも湧き出さず、どの三角形のまわりでも 0 の流れ（つながった閉じた面なら、球面 0・トーラス 2）");
    if row.draw {
        let at = |k: usize| -> P3 {
            let (sin, cos) = (TAU * k as f64 / v as f64 + TAU / 4.0).sin_cos();
            row.place(&[4.0 * cos, 4.0 * sin])
        };
        let edges: Vec<P3> = c.edges.iter().flat_map(|[a, b]| [at(*a), at(*b), BREAK]).collect();
        line(&mut s, Role::Main, 0, "網の辺（つながり方だけの図）", &edges);
        s.point(Layer::new(Role::Result, &(0..v).map(at).collect::<Vec<_>>()).named("頂点"));
        s.labels = names.iter().enumerate().map(|(k, n)| Label { at: at(k), text: n.to_string(), role: Role::Main }).collect();
    }
    Ok(Shaped::Scene(s))
}
