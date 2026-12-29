//! 波・直交多項式・ハール・円板と球面の波・制御点での展開のテスト: 番号 2 つの関数（`textbook/two_indices.rs`）、変数を分ける重積分
//! （`separable.rs`）、直交多項式の厳密値（`exact/orthogonal.rs`）、1 項ずつ見る図（`views/partial_sums.rs`）。正解は手計算。
//! 流すのは `cd core && cargo nextest run --cargo-profile fasttest -E 'binary(expansions)' < /dev/null`
#[path = "common/view.rs"]
mod view;

use graph_core::equation::Plot;
use graph_core::scene::{Image, Scene, Write};
use view::Sheet;

/// 行の並び（`;;` で区切る。`$N=2` はスライダー）と、答えを見る行の番号
fn sheet(text: &str) -> (Sheet, usize) {
    let all: Vec<&str> = text.split(";;").collect();
    let rows: Vec<&str> = all.iter().copied().filter(|r| !r.starts_with('$')).collect();
    let mut s = Sheet::new(&rows).set("line", true);
    for (n, v) in all.iter().filter_map(|r| r.strip_prefix('$')?.split_once('=')) {
        s = s.param(n, v.parse().expect("スライダーの値"));
    }
    (s, rows.len() - 1)
}

fn kind(text: &str) -> String {
    let (s, k) = sheet(text);
    s.kind(k)
}

#[track_caller]
fn right(text: &str) {
    let k = kind(text);
    assert!(k.starts_with("成り立つ（真）"), "{text}\n  → {k}");
}

#[track_caller]
fn wrong(text: &str) {
    let k = kind(text);
    assert!(k.starts_with("成り立たない（偽）"), "{text}\n  → {k}");
}

fn image<'a>(s: &'a Scene, name: &str) -> &'a Image {
    s.images.iter().find(|m| m.name == name).unwrap_or_else(|| panic!("図 {name} が無い: {:?}", s.notes))
}

fn at(m: &Image, k: i64, l: i64) -> f64 {
    let (a, b) = ((m.rect[0] + 0.5).round() as i64, (m.rect[2] + 0.5).round() as i64);
    f64::from(m.data[((l - b) * m.w as i64 + k - a) as usize])
}

/// $z=f(x,y)$ の行の、点での値
fn height(s: &Sheet, k: usize, x: f64, y: f64) -> f64 {
    match s.read(k).unwrap_or_else(|e| panic!("{e}")).plot {
        Plot::Explicit { axis: 2, prog, .. } => {
            let mut out = [0.0];
            prog.eval_batch_real(&[&[x], &[y]], &mut out);
            out[0]
        }
        p => panic!("z = f(x, y) の形でない: {}", p.kind_label()),
    }
}

#[track_caller]
fn near(got: f64, want: f64, tol: f64) {
    assert!((got - want).abs() <= tol, "{got} と {want}（許す差 {tol}）");
}

const HAAR: &str = "h(x)=@cases(1, 0<=x<((1)/(2)); -1, ((1)/(2))<=x<1; 0);;h_(a,b)(x)=2^(a/2)h(2^(a)x-b)";
const BERNSTEIN: &str = "B_(i)^(n)(t)=nCr(n,i) t^(i)(1-t)^(n-i)";
const SPLINE: &str = "N_(i,p)(t)=((t-i)/(p))N_(i,p-1)(t)+((i+p+1-t)/(p))N_(i+1,p-1)(t);;N_(i,0)(t)=@cases(1, i<=t<i+1; 0)";
const NET: &str = "Q_(0,0)=(0,0,0);;Q_(0,1)=(0,1,0);;Q_(1,0)=(1,0,0);;Q_(1,1)=(1,1,2)";
const WAVES: &str = "g(x,y)= sign ( sin x) sin y;;d_(k,l)=((1)/(4 pi ^(2))) @int(y,- pi,pi)(@int(x,- pi,pi)(g(x,y)e^(-i(kx+ly))))";
const POLY: &str = "f(x)= abs(x);;c_(n)=((2n+1)/(2)) @int(x,-1,1)(f(x)P_(n)(x))";

// ---- 直交多項式 ----

#[test]
fn legendre_products_integrate_exactly() {
    right("@int(x,-1,1)(P_2(x)P_3(x)) =0");
    wrong("@int(x,-1,1)(P_2(x)P_4(x)) =1");
    right("@int(x,-1,1)(P_3(x)^(2)) =((2)/(7))");
    wrong("@int(x,-1,1)(P_3(x)^(2)) =1");
    // 正規直交にそろえれば 1
    right("@int(x,-1,1)((sqrt(((7)/(2)))P_3(x))^(2)) =1");
}

#[test]
fn each_weight_belongs_to_its_polynomials() {
    right("@int(x,-1,1)(((T_1(x)T_3(x))/(sqrt(1-x^(2))))) =0");
    right("@int(x,-1,1)(((T_3(x)^(2))/(sqrt(1-x^(2))))) =((pi)/(2))");
    // 重みを忘れると、直交しない（−2/5）
    wrong("@int(x,-1,1)(T_1(x)T_3(x)) =0");
    right("@int(x,-1,1)(T_1(x)T_3(x)) =-((2)/(5))");
    right("@int(x,-∞,∞)(H_2(x)H_4(x)e^(-x^(2))) =0");
    right("@int(x,-∞,∞)(H_3(x)^(2)e^(-x^(2))) =48 sqrt(pi)");
    wrong("@int(x,-∞,∞)(H_3(x)^(2)e^(-x^(2))) = sqrt(pi)");
    right("@int(x,0,∞)(L_2(x)L_3(x)e^(-x)) =0");
    right("@int(x,0,∞)(L_3(x)^(2)e^(-x)) =1");
    wrong("@int(x,0,∞)(L_1(x)e^(-2x)) =0");
}

#[test]
fn orthogonality_for_every_pair_of_a_finite_set() {
    let set = "⦃0,1,2,3⦄";
    right(&format!("@forall(m∈{set}) @forall(n∈{set}) m≠n⇒ @int(x,-1,1)(P_(m)(x)P_(n)(x)) =0"));
    wrong(&format!("@forall(m∈{set}) @forall(n∈{set}) @int(x,-1,1)(P_(m)(x)P_(n)(x)) =0"));
    right(&format!("@forall(n∈{set}) @int(x,-1,1)(P_(n)(x)^(2)) =((2)/(2n+1))"));
    // 重みの無いチェビシェフは、直交しない組がある
    let k = kind(&format!("@forall(m∈{set}) @forall(n∈{set}) m≠n⇒ @int(x,-1,1)(T_(m)(x)T_(n)(x)) =0"));
    assert!(k.starts_with("成り立たない（偽）") && k.contains("反例"), "{k}");
    right(&format!("@exists(n∈{set}) @int(x,-1,1)(P_(n)(x)) =2"));
    wrong(&format!("@exists(n∈{set}) @int(x,-1,1)(P_(n)(x)) =1"));
}

#[test]
fn slopes_of_named_polynomials() {
    // P_2'(x) = 3x、T_3''(x) = 24x
    right("P_2'(1)=3");
    wrong("P_2'(1)=2");
    right("T_3''(1)=24");
    right("$n=2;;P_(n)'(1)=3");
    // 自分で決めた P は、そのまま
    right("P_(n)(x)=nx^(2);;P_3'(1)=6");
}

#[test]
fn squares_of_coefficients_are_the_length_only_when_orthonormal() {
    // |x|² の積分は 2/3。a_0² + a_2² = 1/2 + 5/32 = 21/32
    right("a_(n)= sqrt(((2n+1)/(2))) @int(x,-1,1)(abs(x)P_(n)(x));; @sum(n,0,2) a_(n)^(2)=((21)/(32))");
    // そろえていない c_0² + c_2² = 1/4 + 25/64 = 41/64
    wrong("c_(n)=((2n+1)/(2)) @int(x,-1,1)(abs(x)P_(n)(x));; @sum(n,0,2) c_(n)^(2)=((21)/(32))");
    right("c_(n)=((2n+1)/(2)) @int(x,-1,1)(abs(x)P_(n)(x));; @sum(n,0,2) c_(n)^(2)=((41)/(64))");
}

// ---- 番号 2 つの関数 ----

#[test]
fn haar_functions_by_level_and_place() {
    right(&format!("{HAAR};; @int(x,0,1)(h_(2,1)(x)^(2)) =1"));
    right(&format!("{HAAR};; @int(x,0,1)(h_(2,1)(x)h_(1,0)(x)) =0"));
    wrong(&format!("{HAAR};; @int(x,0,1)(h_(2,1)(x)) =1"));
    let (s, _) = sheet("psi (x)=x^(2);;{psi}_(j,k)(x)=2^(j/2) psi (2^(j)x-k);;{psi}_(1,0)(1)");
    assert!(s.kind(1).contains("の定義（"), "{}", s.kind(1));
    right("psi (x)=x^(2);;{psi}_(j,k)(x)=2^(j/2) psi (2^(j)x-k);;{psi}_(2,0)(1)=32");
    // 番号の順を取り違えない
    right("q(x)=x^(2);;{psi}_(j,k)(x)=q(2^(j)x-k);;{psi}_(1,3)(2)=1");
    wrong("q(x)=x^(2);;{psi}_(j,k)(x)=q(2^(j)x-k);;{psi}_(3,1)(2)=1");
}

#[test]
fn bernstein_and_spline_weights() {
    right(&format!("{BERNSTEIN};; @forall(t,0,1) @sum(i,0,4) B_(i)^(4)(t)=1"));
    wrong(&format!("{BERNSTEIN};; @forall(t,0,1) @sum(i,1,4) B_(i)^(4)(t)=1"));
    right(&format!("{BERNSTEIN};;(B_1^(3))'(0)=3"));
    right(&format!("{BERNSTEIN};; @int(t,0,1)(B_2^(5)(t)) =((1)/(6))"));
    // 2 次の一様な B スプラインの真ん中は 3/4、3 次は 2/3
    right(&format!("{SPLINE};;N_(1,2)(((5)/(2)))=((3)/(4))"));
    wrong(&format!("{SPLINE};;N_(1,2)(((5)/(2)))=((2)/(3))"));
    right(&format!("{SPLINE};;N_(0,3)(2)=((2)/(3))"));
    // 重みの和が 1 になるのは、4 つの重みがそろう所だけ
    right(&format!("{SPLINE};; @sum(i,0,3) N_(i,3)(((7)/(2)))=1"));
    wrong(&format!("{SPLINE};; @sum(i,0,3) N_(i,3)(((1)/(2)))=1"));
}

#[test]
fn recurrences_without_a_start_are_refused() {
    let (s, k) = sheet("N_(i,p)(t)=((t-i)/(p))N_(i,p-1)(t)+((i+p+1-t)/(p))N_(i+1,p-1)(t);;y=N_(0,2)(x)");
    let e = s.error(k);
    assert!(e.contains("始めの行"), "{e}");
    let (s, k) = sheet(&format!("{SPLINE};;y=N_(0,-1)(x)"));
    let e = s.error(k);
    assert!(e.contains("決まっていません"), "{e}");
    // 番号ごとに別の行で決めた側は、Σ で動かせない
    let (s, k) = sheet(&format!("{SPLINE};;y= @sum(p,0,2) N_(0,p)(x)"));
    let e = s.error(k);
    assert!(e.contains("スライダーで決まる整数"), "{e}");
}

#[test]
fn listed_points_with_two_indices() {
    let sum = "@sum(i,0,1) @sum(j,0,1) Q_(i,j)B_(i)^(1)(u)B_(j)^(1)(v)";
    right(&format!("{NET};;{BERNSTEIN};; {sum}=(u,v,2uv)"));
    wrong(&format!("{NET};;{BERNSTEIN};; {sum}=(u,v,3uv)"));
    let (s, k) = sheet(&format!("{NET};;Q_(0,2)"));
    let e = s.error(k);
    assert!(e.contains("(0, 2)"), "{e}");
    right("P=[[1,2],[3,4]];;P_(2,1)=3");
    wrong("P=[[1,2],[3,4]];;P_(1,2)=3");
    right("w_(1,1)=5;;w_(1,2)=7;; @sum(j,1,2) w_(1,j)=12");
    wrong("w_(1,1)=5;;w_(1,2)=7;; @sum(j,1,2) w_(1,j)=11");
    // 行列の成分の主張は、前のまま
    right("A=⟦1,2;3,4⟧;;A_(2,1)=3");
    wrong("A=⟦1,2;3,4⟧;;A_(1,2)=3");
    // 点の行そのものは、点の定義
    let (s, _) = sheet(&format!("{NET};;1"));
    assert!(s.kind(3).contains("Q の定義"), "{}", s.kind(3));
}

#[test]
fn capital_letters_name_random_variables() {
    // 同時密度 f_{X,Y}(x,y) は、番号 2 つの関数でない
    let (s, _) = sheet("X∼U(0,1);;Y∼U(0,1);;f_(X,Y)(x,y)");
    assert!(!s.kind(2).contains("番号"), "{}", s.kind(2));
}

// ---- 波 ----

#[test]
fn plane_fourier_coefficients_of_a_jump() {
    // sgn(sin x) の c_1 は 2/(πi)、sin y の c_1 は 1/(2i): 積は −1/π
    right(&format!("{WAVES};;abs(d_(1,1)+((1)/(pi)))<=10^(-6)"));
    wrong(&format!("{WAVES};;d_(2,1)=((1)/(4))"));
    // 実数の関数なので、対は共役
    right(&format!("{WAVES};;abs(d_(-3,-1)-conj(d_(3,1)))<=10^(-6)"));
    wrong(&format!("{WAVES};;d_(1,-1)=d_(1,1)"));
}

#[test]
fn separated_double_integrals_keep_plain_values() {
    let (s, k) = sheet("@int(y,- pi,pi)(@int(x,- pi,pi)(sin (x) sin (y)e^(-i(x+y))))");
    assert!(s.read(k).is_ok());
    // (−iπ)² = −π²
    right("abs(@int(y,- pi,pi)(@int(x,- pi,pi)(sin (x) sin (y)e^(-i(x+y))))+pi^(2))<=10^(-6)");
    wrong("@int(y,- pi,pi)(@int(x,- pi,pi)(sin (x) sin (y)e^(-i(x+y))))=pi^(2)");
    // 分けられない中身も、前のまま: ∬|x−y| = 8/3
    right("abs(@int(y,-1,1)(@int(x,-1,1)(abs(x-y)))-((8)/(3)))<=10^(-6)");
    // 球面の波: θ と φ に分ける
    right("abs(@int(phi,0,2 pi)(@int(theta,0,pi)(Y_3^(2)( theta , phi ) conj(Y_3^(2)( theta , phi )) sin theta))-1)<=10^(-6)");
    wrong("@int(phi,0,2 pi)(@int(theta,0,pi)(Y_3^(2)( theta , phi ) conj(Y_3^(1)( theta , phi )) sin theta))=1");
}

#[test]
fn finite_fourier_transform_goes_back() {
    let rows = "a_(m,n)=m+2n;;A_(k,l)= @sum(m,0,3) @sum(n,0,3) a_(m,n)e^(-2 pi i(km+l*n)/4)";
    right(&format!("{rows};;A_(0,0)=72"));
    right(&format!("{rows};;abs(a_(1,2)-((1)/(16)) @sum(k,0,3) @sum(l,0,3) A_(k,l)e^(2 pi i(k+2l)/4))<=10^(-6)"));
    wrong(&format!("{rows};;a_(1,2)=((1)/(4)) @sum(k,0,3) @sum(l,0,3) A_(k,l)e^(2 pi i(k+2l)/4)"));
}

#[test]
fn bessel_zeros() {
    // J_{1/2} の零点は nπ
    right("abs(j_(((1)/(2)),2)-2 pi)<=10^(-6)");
    right("abs(j_(0,1)-2.404825557695773)<=10^(-12)");
    right("abs(j_(2,3)-11.619841172149059)<=10^(-11)");
    wrong("j_(0,1)>=j_(1,1)");
    right("abs(@int(r,0,1)(J_0(j_(0,1)r)J_0(j_(0,2)r)r))<=10^(-6)");
    // 重み r を忘れると、直交しない
    wrong("@int(r,0,1)(J_0(j_(0,1)r)J_0(j_(0,2)r)) =0");
    let (s, k) = sheet("j_(0,0)");
    assert!(s.error(k).contains("1 以上"));
    right("abs(@int(r,0,1)(J_0(j_(0,1)r)^(2)r)-((J_1(j_(0,1))^(2))/(2)))<=10^(-6)");
    // 自分で決めた j は、そのまま
    right("j_(m,k)=m+10k;;j_(1,2)=21");
}

#[test]
fn turned_sphere_waves_keep_their_size() {
    // 軸を y と z の間で 0.6 だけ傾けた Y_2^0 の、m ごとの係数
    let rows = "$a=0.6;;F(x,y,z)= sqrt(((5)/(16 pi)))(3(z cos a+y sin a)^(2)-1);;c_(m)= @int(phi,0,2 pi)(@int(theta,0,pi)(F( sin theta cos phi , sin theta sin phi , cos theta ) conj(Y_2^(m)( theta , phi )) sin theta))";
    right(&format!("{rows};;abs(@sum(m,-2,2) abs(c_(m))^(2)-1)<=10^(-6)"));
    // m = 0 の係数は P_2(cos a) で、1 より小さい
    right(&format!("{rows};;abs(c_(0)-((3 cos (a)^(2)-1)/(2)))<=10^(-6)"));
    wrong(&format!("{rows};;abs(c_(0))^(2)=1"));
}

// ---- 1 項ずつ見る図 ----

#[test]
fn one_row_shows_four_pictures() {
    let row = format!("{POLY};;$N=4;;y= @sum(n,0,N) c_(n)P_(n)(x)");
    let xs = [-0.9, -0.3, 0.0, 0.4, 1.0];
    // c_0 = 1/2, c_2 = 5/8, c_4 = −3/16
    let p2 = |x: f64| (3.0 * x * x - 1.0) / 2.0;
    let p4 = |x: f64| (35.0 * x.powi(4) - 30.0 * x * x + 3.0) / 8.0;
    let sum = |x: f64| 0.5 + 0.625 * p2(x) - 0.1875 * p4(x);
    let graph = |mode: &str, k: i64| {
        let (s, n) = sheet(&row);
        s.set("exMode", mode).set("exK", k).graph(n, &xs)
    };
    for (j, x) in xs.into_iter().enumerate() {
        near(graph("sum", 2)[j], sum(x), 1e-9);
        near(graph("term", 2)[j], 0.625 * p2(x), 1e-9);
        near(graph("term", 4)[j], -0.1875 * p4(x), 1e-9);
        near(graph("of", 2)[j], x.abs(), 1e-12);
        near(graph("rest", 2)[j], x.abs() - sum(x), 1e-9);
    }
}

#[test]
fn the_coefficient_bars_and_the_choice() {
    let (s, k) = sheet(&format!("{POLY};;$N=4;;y= @sum(n,0,N) c_(n)P_(n)(x)"));
    let scene = s.clone().set("exMode", "sum").over(k);
    assert_eq!(scene.feature, "partial_sums");
    let real = image(&scene, "real");
    near(at(real, 0, 0), 0.5, 1e-6);
    near(at(real, 1, 0), 0.0, 1e-6);
    near(at(real, 2, 0), 0.625, 1e-6);
    near(at(real, 4, 0), -0.1875, 1e-6);
    let inside = image(&scene, "inside");
    assert_eq!((at(inside, 4, 0), at(inside, 5, 0)), (1.0, 0.0));
    // 0 番でない、いちばん大きい項から始める
    assert_eq!(scene.knobs.iter().find(|k| k.key == "exK").map(|k| (k.name.clone(), k.value)), Some(("n".into(), 2.0)));
    assert_eq!(scene.notes.len(), 3, "{:?}", scene.notes);
    assert!(scene.notes[2].contains("上限ではありません"), "{:?}", scene.notes);
}

#[test]
fn a_pair_of_waves_is_real_and_the_range_can_change_shape() {
    let (s, k) = sheet(&format!("{WAVES};;$N=3;;z= @sum(k,-N,N) @sum(l,-N,N) d_(k,l)e^(i(kx+ly))"));
    let s = s.solid();
    // d_{1,1} = −1/π: 対と足して −(2/π)cos(x + y)
    let term = s.clone().set("exMode", "term").set("exK", 1).set("exL", 1);
    near(height(&term, k, 0.4, 0.9), -2.0 / std::f64::consts::PI * 1.3f64.cos(), 1e-9);
    let count = |shape: &str| {
        let scene = s.clone().set("exMode", "sum").set("exShape", shape).over(k);
        image(&scene, "inside").data.iter().filter(|v| **v > 0.5).count()
    };
    // |k|,|l| ≤ 3 は 49、k²+l² ≤ 9 は 29、|k|+|l| ≤ 3 は 25
    assert_eq!((count(""), count("disc"), count("diamond")), (49, 29, 25));
    // 元の式は、係数の重積分の中の g
    let of = s.clone().set("exMode", "of");
    near(height(&of, k, 1.0, 0.7), 0.7f64.sin(), 1e-12);
    near(height(&of, k, -1.0, 0.7), -0.7f64.sin(), 1e-12);
}

#[test]
fn a_named_partial_sum_opens() {
    let (s, k) = sheet(&format!("{POLY};;$M=2;;S_(N)(x)= @sum(n,0,N) c_(n)P_(n)(x);;y=S_(M)(x)"));
    let got = s.clone().set("exMode", "term").set("exK", 0).graph(k, &[0.3])[0];
    near(got, 0.5, 1e-9);
    near(s.clone().set("exMode", "sum").graph(k, &[0.0])[0], 0.5 - 0.3125, 1e-9);
}

#[test]
fn the_gap_is_looked_at_inside_the_written_range() {
    let (s, k) = sheet(&format!("{POLY};;$N=0;;y= @sum(n,0,N) c_(n)P_(n)(x),-1<=x<=1"));
    let scene = s.set("exMode", "sum").over(k);
    // | |x| − 1/2 | は [−1, 1] で 1/2 まで。図の範囲（±10）の端の 9.5 ではない
    assert!(scene.notes[2].contains("最大 0.5（"), "{:?}", scene.notes);
}

#[test]
fn an_unknown_original_is_asked_for() {
    let row = "$N=3;;y= @sum(k,1,N) ((sin (kx))/(k))";
    let (s, k) = sheet(row);
    let scene = s.clone().set("exMode", "rest").over(k);
    assert!(scene.notes.iter().any(|n| n.contains("元の式がまだ分かりません")), "{:?}", scene.notes);
    // 書けば、その差
    let got = s.clone().set("exMode", "rest").set("exOf", "((pi-x)/(2))").graph(k, &[1.0])[0];
    near(got, (std::f64::consts::PI - 1.0) / 2.0 - (1f64.sin() + 2f64.sin() / 2.0 + 3f64.sin() / 3.0), 1e-12);
    // 無限級数は、有限の和と読まない
    let (s, k) = sheet("y= @sum(k,1,∞) ((sin (kx))/(k^(3)))");
    let scene = s.set("exMode", "term").over(k);
    assert!(scene.notes.iter().any(|n| n.contains("無限級数")), "{:?}", scene.notes);
}

#[test]
fn levels_with_moving_ranges() {
    let (s, k) = sheet(&format!("f(x)=x^(2);;{HAAR};;d_(j,k)= @int(x,0,1)(f(x)h_(j,k)(x));;$J=3;;y= @int(t,0,1)(f(t)) + @sum(j,0,J-1) @sum(k,0,2^(j)-1) d_(j,k)h_(j,k)(x)"));
    let scene = s.clone().set("exMode", "sum").over(k);
    let inside = image(&scene, "inside").data.iter().filter(|v| **v > 0.5).count();
    assert_eq!(inside, 1 + 2 + 4);
    // [0, 1/8) の上は、その区間の平均 (1/8)²/3
    near(s.set("exMode", "sum").graph(k, &[0.05])[0], 1.0 / 192.0, 1e-9);
}

#[test]
fn ranges_written_after_a_point_valued_sum() {
    let (s, k) = sheet("P_0=(0,0);;P_1=(1,2);;(1-t)P_0+t P_1,0<=t<=1");
    assert!(s.kind(k).starts_with("媒介変数表示の曲線"), "{}", s.kind(k));
    // 範囲の無い文字・点でない式は、受けない
    let (s, k) = sheet("P_0=(0,0,0);;P_1=(1,2,1);;u P_0+v P_1,0<=u<=1");
    assert!(s.read(k).is_err());
}

#[test]
fn control_points_reach_all_or_only_near() {
    let points = "$a=3;;P_0=(0,0);;P_1=(1,2);;P_2=(a,3);;P_3=(4,-1);;P_4=(5,2);;P_5=(6,0)";
    let (s, k) = sheet(&format!("{points};;{BERNSTEIN};; @sum(i,0,5) B_(i)^(5)(t)P_(i),0<=t<=1"));
    let scene = s.clone().set("exMode", "sum").set("exK", 2).set("exT", 0.5).over(k);
    let weight = image(&scene, "weight");
    // C(5, i)/32
    for (i, w) in [1.0, 5.0, 10.0, 10.0, 5.0, 1.0].into_iter().enumerate() {
        near(at(weight, i as i64, 0), w / 32.0, 1e-6);
    }
    assert!(scene.notes[2].ends_with("重みの和は 1"), "{:?}", scene.notes);
    // P_2 の横だけがスライダー
    assert_eq!(scene.handles.len(), 1);
    assert_eq!(scene.handles[0].write, [Write::Param("a".into()), Write::None, Write::None]);
    let reach = |scene: &Scene| {
        let l = scene.lines.iter().find(|l| l.name == "選んだ制御点が影響する範囲").expect("効く所の線");
        l.points.chunks_exact(3).filter(|p| p[0].is_finite()).count()
    };
    let bezier = reach(&scene);
    let (s, k) = sheet(&format!("{points};;{SPLINE};; @sum(i,0,5) N_(i,3)(t)P_(i),3<=t<6"));
    let near_only = s.set("exMode", "sum").set("exK", 5).set("exT", 4.5).over(k);
    // N_{5,3} は t > 5 だけ: 3 分の 1
    assert!(bezier > 470 && reach(&near_only) < 170, "{bezier} と {}", reach(&near_only));
}

/// 番号を数で書いた行 B_1^3(t)=… は、決める行でなく主張。t だけの和の等式も、真か偽
#[test]
fn numbered_members_and_sums_in_t_are_claims() {
    right(&format!("{BERNSTEIN};;B_1^(3)(t)=(1-t)B_1^(2)(t)+tB_0^(2)(t)"));
    wrong(&format!("{BERNSTEIN};;B_1^(3)(t)=(1-t)B_1^(2)(t)-tB_0^(2)(t)"));
    right(&format!("{BERNSTEIN};; @sum(i,0,3) B_(i)^(3)(t)=1"));
    wrong(&format!("{BERNSTEIN};; @sum(i,0,2) B_(i)^(3)(t)=1"));
    right(" @sum(k,0,3) t^(k)(1-t)=1-t^(4)");
    wrong(" @sum(k,0,3) t^(k)(1-t)=1-t^(3)");
}

/// 自分で決めた $P_n(x)$・$T_n(x)$・$H_n(x)$ は、特殊関数の名前と同じでも、その式で
#[test]
fn own_families_win_over_built_in_polynomials() {
    for name in ["P", "T", "H", "L", "J", "U"] {
        right(&format!("{name}_(n)(x)=x^(n);;{name}_2(3)=9"));
        wrong(&format!("{name}_(n)(x)=x^(n);;{name}_2(3)=13"));
        let k = kind(&format!("{name}_(n)(x)=x^(n)"));
        assert!(k.contains("の定義"), "{name}: {k}");
    }
    right("T_(n)(x)=x^(n);;@int(x,0,1)(T_2(x)) =((1)/(3))");
}

/// 番号の式と、番号を数で書いた 1 つの行・∀ の文
#[test]
fn one_member_is_compared_with_the_rule() {
    let legendre = "P_(n)(x)=((1)/(2^(n)n!)) @diff(x,n) (x^(2)-1)^(n)";
    let hermite = "H_(n)(x)=(-1)^(n)e^(x^(2)) @diff(x,n) e^(-x^(2))";
    let chebyshev = "T_0(x)=1;;T_1(x)=x;;T_(n+1)(x)=2xT_(n)(x)-T_(n-1)(x)";
    for (rule, good, bad) in [
        (legendre, "P_2(x)=((3x^(2)-1)/(2))", "P_2(x)=((3x^(2)+1)/(2))"),
        (hermite, "H_2(x)=4x^(2)-2", "H_2(x)=4x^(2)+2"),
        (chebyshev, "T_3(x)=4x^(3)-3x", "T_3(x)=4x^(3)+3x"),
        ("f_(n)(x)=x^(n)", "f_2(x)=x^(2)", "f_2(x)=x^(3)"),
    ] {
        let k = kind(&format!("{rule};;{good}"));
        assert!(k.contains("の定義") && k.contains("成り立つ（真）"), "{good}: {k}");
        let k = kind(&format!("{rule};;{bad}"));
        assert!(k.contains("の定義") && k.contains("成り立たない（偽）"), "{bad}: {k}");
        right(&format!("{rule};;@forall(x∈ℝ) {good}"));
        wrong(&format!("{rule};;@forall(x∈ℝ) {bad}"));
    }
    // 漸化式の始めの段は、確かめる主張ではない
    let k = kind("T_0(x)=1;;T_(n+1)(x)=2xT_(n)(x)-T_(n-1)(x);;T_1(x)=x");
    assert!(k.contains("の定義") && !k.contains("番号の式で決まる"), "{k}");
}
