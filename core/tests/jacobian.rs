//! ヤコビ行列 $J_F(u,v)$・$\partial(X,Y)/\partial(u,v)$ と、積分を定義の形で見せる絵（文書 30 の DF14。`core/src/views/jacobian.rs`・
//! `core/src/views/riemann/solid.rs`）。答えは手計算
#[path = "common/view.rs"]
mod view;

use graph_core::{exact_eval, scene::Scene};
use std::f64::consts::PI;
use view::{points, Sheet};

const POLAR: &str = "F(u,v)=(u cos v,u sin v)";

#[track_caller]
fn close(a: f64, b: f64) {
    assert!((a - b).abs() < 1e-9 * b.abs().max(1.0), "{b} のはずが {a}");
}

fn sheet(rows: &[&str], text: &str, sets: &[(&str, &str)]) -> Sheet {
    let rows: Vec<&str> = rows.iter().copied().chain([text]).collect();
    sets.iter().fold(Sheet::new(&rows), |s, (k, v)| s.set(k, v))
}

/// 今の道の値と、厳密値の道の近似
#[track_caller]
fn both(rows: &[&str], text: &str, want: f64) {
    close(sheet(rows, &format!("y={text}"), &[]).graph(rows.len(), &[0.0])[0], want);
    let r = exact_eval(text, &rows.join("\n"), "", &[], "", 0.0);
    assert_eq!(r.status(), 1, "{text}: {}", r.reason());
    close(r.approx()[0], want);
}

#[test]
fn the_determinant_is_a_number_anywhere() {
    both(&[POLAR], "@det J_(F)(2,1)", 2.0);
    // 点 1 つ・定義の中・大きさ
    both(&[POLAR, "P=(2,1)"], "@det J_(F)(P)", 2.0);
    both(&[POLAR, "D(a,b)=abs(@det J_(F)(a,b))"], "D(-3,1)", 3.0);
    both(&["F(r,s,t)=(r sin s cos t,r sin s sin t,r cos s)"], "@det J_(F)(2,1,3)", 4.0 * 1f64.sin());
    // 積分の中: 円板の面積・(x²−y², 2xy) で写した正方形の面積 ∫∫4(x²+y²)
    both(&[POLAR], "@int(v,0,2pi)(@int(u,0,1)(abs(@det J_(F)(u,v))))", PI);
    both(&["F(x,y)=(x^(2)-y^(2),2xy)"], "@int(y,0,1)(@int(x,0,1)(@det J_(F)(x,y)))", 8.0 / 3.0);
    // 1 つの名前になった {J_F}（点を書かない）は、F の引数の文字のまま
    both(&["F(x,y)=(x^(2)-y^(2),2xy)"], "@int(y,0,1)(@int(x,0,1)(@det {J_F}))", 8.0 / 3.0);
}

#[test]
fn the_matrix_multiplies_vectors() {
    // J_F(2,0) = [[1,0],[0,2]]
    both(&[POLAR], "@norm(J_(F)(2,0) ⟦3;2⟧)", 5.0);
    // 曲面の面積の倍率 √det(JᵀJ) = ‖S_u×S_v‖。S=(u,v²,uv) の (1,2): S_u=(1,0,2)、S_v=(0,4,1) → (−8,−1,4) の長さ 9
    both(&["S(u,v)=(u,v^(2),u v)"], "sqrt(@det(@transpose(J_(S)(1,2)) J_(S)(1,2)))", 9.0);
    // 数の関数なら 1 行の行列
    both(&["f(x,y)=x^(2)y"], "J_(f)(1,2) ⟦1;2⟧", 6.0);
}

#[test]
fn fractions_of_partials() {
    let rows = ["X(u,v)=u cos v", "Y(u,v)=u sin v"];
    both(&[&rows[..], &["g(u,v)=@det(@jacobianof((X,Y),u,v))"]].concat(), "g(3,1)", 3.0);
    // 式を直に。定義の中の u, v に値が入ってから微分しない
    both(&["g(u,v)=@det(@jacobianof((u^(2),v^(3)),u,v))"], "g(1,2)", 24.0);
    // 逆の順は逆数: ∂(x+y, x−y)/∂(x,y) = −2
    both(&["g(x,y)=@det(@jacobianof((x+y,x-y),x,y))"], "g(5,7)", -2.0);
    // 決めていない文字は、黙って 0 にしない
    let e = sheet(&[], "z=@det(@jacobianof((x,y),u,v))", &[]).error(0);
    assert!(e.contains("決まっていません") && e.contains("X(u, v)"), "{e}");
}

#[test]
fn bessel_and_own_names_stay() {
    // n が数なら、ベッセル関数のまま
    close(sheet(&["n(t)=t"], "y=J_(2)(3)", &[]).graph(1, &[0.0])[0], 0.4860912605858911);
    // J を自分で決めていれば、そのまま
    let s = Sheet::new(&["F(u,v)=(u,v)", "y=n+J_(n)(3)"]).param("n", 2.0);
    close(s.graph(1, &[0.0])[0], 2.4860912605858911);
}

// ---- 1 項の形 ----

fn over(rows: &[&str], text: &str, sets: &[(&str, &str)], flat: bool) -> Scene {
    let s = sheet(rows, text, sets);
    if flat { s.over(rows.len()) } else { s.solid().over(rows.len()) }
}

/// 絵の広がり（軸ごとの下端・上端）
fn extent(s: &Scene, layer: usize) -> [[f64; 2]; 3] {
    points(&s.fills[layer]).iter().fold([[f64::INFINITY, f64::NEG_INFINITY]; 3], |m, p| std::array::from_fn(|k| [m[k][0].min(p[k]), m[k][1].max(p[k])]))
}

#[test]
fn every_shape_has_the_size_of_its_term() {
    let one = ["{Delta}=[1,3]"];
    // 値 4π・厚さ 2: 半径 2 の円板
    let s = over(&one, "R(4pi, {Delta} )", &[("shape", "disk")], false);
    let e = extent(&s, 0);
    [[1.0, 3.0], [-2.0, 2.0], [-2.0, 2.0]].iter().flatten().zip(e.iter().flatten()).for_each(|(a, b)| close(*b, *a));
    // 輪: 内側の半径 1.5 なら、外は √(4+2.25)=2.5
    let s = over(&one, "R(4pi, {Delta} )", &[("shape", "disk"), ("hole", "x+0.5")], false);
    close(extent(&s, 0)[1][1], 2.5);
    assert!(s.notes.iter().any(|n| n.contains("輪")));
    // 内側の縁より内には、点が無い
    assert!(points(&s.fills[0]).iter().all(|p| p[1].hypot(p[2]) > 1.5 - 1e-9));
    // 正方形の板: 面積 9 なら 1 辺 3
    let e = extent(&over(&one, "R(9, {Delta} )", &[("shape", "square")], false), 0);
    close(e[1][1] - e[1][0], 3.0);
    close(e[2][1], 3.0);
    // 筒: 2πx·x² を [1,3] の真ん中 2 で → 高さ 4、半径 3 まで
    let mid = [one[0], "{zeta}_(k)∈[x_(k-1),x_(k)]"];
    let s = over(&mid, "R(2pi x*x^(2), {Delta} , {zeta} )", &[("shape", "shell"), ("@zeta pick", "middle")], false);
    let e = extent(&s, 0);
    close(e[1][1], 4.0);
    close(e[0][1], 3.0);
    // 扇形: f = r²/2。角 0 から π/2、半径 2。面積は三角形の和で π に近い（内側から）
    let s = over(&["{Delta}=[0,pi/2]"], "R(2, {Delta} )", &[("shape", "sector")], true);
    let area: f64 = points(&s.fills[0]).chunks(3).map(|t| 0.5 * ((t[1][0] - t[0][0]) * (t[2][1] - t[0][1]) - (t[2][0] - t[0][0]) * (t[1][1] - t[0][1])).abs()).sum();
    assert!(area < PI && PI - area < 0.02, "{area}");
}

#[test]
fn shapes_seen_from_the_front_and_negative_terms() {
    // 2D では、輪は上と下の 2 つの長方形
    let s = over(&["{Delta}=[1,3]"], "R(4pi, {Delta} )", &[("shape", "disk"), ("hole", "1.5")], true);
    let ys: Vec<f64> = points(&s.fills[0]).iter().map(|p| p[1].abs()).collect();
    assert!(ys.iter().all(|y| (y - 1.5).abs() < 1e-9 || (y - 2.5).abs() < 1e-9), "{ys:?}");
    // 負の項は別の色
    let s = over(&["{Delta}=[-1,0,1]"], "R(x, {Delta} )", &[("shape", "disk")], false);
    assert!(s.fills.iter().any(|l| l.name == "負の板"));
    // 軸をまたぐ筒は描かずに、そう言う
    let s = over(&["{Delta}=[-1,2]"], "R(1, {Delta} )", &[("shape", "shell")], false);
    assert!(s.notes.iter().any(|n| n.contains("またぐ")), "{:?}", s.notes);
}

#[test]
fn the_kind_of_the_integral_is_written() {
    let rows = ["{Delta}={partition}([0,1],2)", "F(u,v)=(u^(2)-v^(2),2u v)", "S(u,v)=(u,v,u v)", "{gamma} (t)=(t,t^(2))"];
    for (text, set, want) in [
        ("R(x, {Delta} )", &[("shape", "disk")][..], "円板法"),
        ("R(x, {Delta} )", &[("shape", "disk"), ("hole", "x")], "ワッシャー法"),
        ("R(x, {Delta} )", &[("shape", "shell")], "バームクーヘン"),
        ("R(x, {Delta} ; {gamma} )", &[], "線積分"),
        ("R(x y, {Delta} × {Delta} )", &[], "二重積分"),
        ("R(x y z, {Delta} × {Delta} × {Delta} )", &[], "三重積分"),
        ("R(1, {Delta} × {Delta} ;S)", &[], "面積分"),
        ("R((x,y,z), {Delta} × {Delta} ;S)", &[], "流束"),
        ("R(1, {Delta} × {Delta} ;F)", &[], "変数変換"),
    ] {
        let kind = sheet(&rows, text, set).kind(rows.len());
        assert!(kind.contains(want), "{text}: {kind}");
    }
}

#[test]
fn the_letter_of_the_integrand_and_high_dimensions() {
    // x の代わりに t で書いた関数。π/2 刻みの左端: (1+1)+(1+0)+(1−1)+(1+0) = 4 に π/2 を掛ける
    let d = "{Delta}={partition}([0,2pi],4)";
    close(sheet(&[d], "y=R(1+cos t, {Delta} )", &[]).graph(1, &[0.0])[0], 2.0 * PI);
    // 名前の決まった文字は、変数にしない
    close(Sheet::new(&["{Delta}=[0,2]", "y=R(s, {Delta} )"]).param("s", 3.0).graph(1, &[0.0])[0], 6.0);
    // 4 重: 箱は 2³ 個で、色は 4 つ目の軸で足した値 Σ(x+p)/2
    let rows = ["{Delta}=[0,0.5,1]", "f(x,y,z,p)=x+p"];
    let s = over(&rows, "R(f, {Delta} × {Delta} × {Delta} × {Delta} )", &[], false);
    let v: std::collections::BTreeSet<i32> = s.fills[0].values.iter().map(|v| (v * 100.0).round() as i32).collect();
    assert_eq!(v.into_iter().collect::<Vec<_>>(), [25, 75]);
    // 3 次元球面の小片の場所: 単位球の中の点で、色が 4 つ目の座標
    let ball = ["{Delta}={partition}([0,pi],3)", "S(u,v,w)=(cos u,sin u cos v,sin u sin v cos w,sin u sin v sin w)"];
    let s = over(&ball, "R(1, {Delta} × {Delta} × {Delta} ;S)", &[], false);
    let l = &s.points[0];
    assert!(points(l).iter().zip(&l.values).all(|(p, c)| (p.iter().map(|v| v * v).sum::<f64>() + f64::from(c * c) - 1.0).abs() < 1e-6));
}
