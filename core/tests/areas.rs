//! 高い次元の平行四辺形・平行体の大きさと、座標面への影（core/src/areas.rs）。
//! 真の行と偽の行を対にし、短い書き方・定義の式のまま・名前や次元を変えた例が同じ答えになることを確かめる
#[path = "common/view.rs"]
mod view;
use graph_core::exact::Outcome;
use view::Sheet;

fn kind(lines: &[&str]) -> String {
    match Sheet::new(lines).read(lines.len() - 1) {
        Ok(l) => l.kind,
        Err(e) => format!("誤り: {e}"),
    }
}

fn judged(truth: bool, lines: &[&str]) {
    let k = kind(lines);
    let want = if truth { "成り立つ（真）" } else { "成り立たない（偽）" };
    assert!(k.starts_with(want), "{lines:?}: {k}");
}

/// 右下の厳密値の LaTeX と、画面の値
fn value(lines: &[&str]) -> (String, f64) {
    let params = graph_core::eval::Params::new();
    let (last, defs) = lines.split_last().unwrap();
    let mut own = [last.to_string()];
    let _defs = graph_core::generic::install(&defs.join("\n"), &mut own, &params).unwrap_or_else(|e| panic!("{lines:?}: {e}"));
    let r = graph_core::exact::evaluate(&own[0], &params);
    assert!(matches!(r.outcome, Outcome::Found(_)), "{lines:?}: {:?}", r.outcome);
    let v = graph_core::equation::eval_constant_with(&own[0], &params).unwrap_or_else(|e| panic!("{lines:?}: {e}"));
    (r.latex, v.0)
}

fn is(lines: &[&str], latex: &str, v: f64) {
    let (l, x) = value(lines);
    assert_eq!(l, latex, "{lines:?}");
    assert!((x - v).abs() < 1e-9 * v.abs().max(1.0), "{lines:?}: {x} ≠ {v}");
}

const U: &str = "u=(1,2,0,1)";
const V: &str = "v=(0,1,1,-1)";

/// 4 次元の 2 本: 短い書き方・内積の行列式・6 つの小行列式の 2 乗の和が、どれも √17（内積は 6・3・1）
#[test]
fn a_parallelogram_in_four_dimensions() {
    for row in [
        "abs(u∧v)",
        "@norm(u∧v)",
        "sqrt(@det ⟦u*u,u*v;u*v,v*v⟧)",
        "sqrt(@sumset(i; 1<=i<j<=4) (u_(i)v_(j)-u_(j)v_(i))^(2))",
        "sqrt(abs(u)^(2)abs(v)^(2)-(u*v)^(2))",
        "sqrt(@dot(u∧v,u∧v))",
        "{area}(⦃su+tv∣0<=s<=1,0<=t<=1⦄)",
        "{area}(⦃su+tv∣s,t∈[0,1]⦄)",
        "{area}(⦃u+sv+tu∣s∈[0,1],t∈[0,1]⦄)",
    ] {
        is(&[U, V, row], r"\sqrt{17}", 17f64.sqrt());
    }
    is(&[U, V, "W=u∧v", "abs(W)"], r"\sqrt{17}", 17f64.sqrt());
    is(&[U, V, "abs((2u)∧v)"], r"2\sqrt{17}", 2.0 * 17f64.sqrt());
    // 辺を 2 倍・3 倍にした平行四辺形
    is(&[U, V, "{area}(⦃su+tv∣0<=s<=2,-1<=t<=2⦄)"], r"6\sqrt{17}", 6.0 * 17f64.sqrt());
    // 名前を付けた集合
    is(&[U, V, "P=(⦃su+tv∣0<=s<=1,0<=t<=1⦄)", "{area}(P)"], r"\sqrt{17}", 17f64.sqrt());
    // 平行な 2 本
    is(&[U, "abs(u∧(3u))"], "0", 0.0);
    // 因子を書いていない元: √(4+9+1)
    is(&["{xi}=2e_1∧e_2-3e_2∧e_4+e_3∧e_5", "abs({xi})"], r"\sqrt{14}", 14f64.sqrt());
    // e_1∧e_2 と e_3∧e_4 を足した元（1 枚の面ではない）の大きさ √2
    is(&["abs(e_1∧e_2+e_3∧e_4)"], r"\sqrt{2}", 2f64.sqrt());
}

#[test]
fn claims_about_parallelograms() {
    for (truth, row) in [
        (true, "abs(u∧v)=sqrt(17)"),
        (false, "abs(u∧v)=sqrt(18)"),
        (true, "abs(u∧v)=sqrt(@det ⟦u*u,u*v;u*v,v*v⟧)"),
        (false, "abs(u∧v)=@det ⟦u*u,u*v;u*v,v*v⟧"),
        (true, "abs(u∧v)^(2)=abs(u)^(2)abs(v)^(2)-(u*v)^(2)"),
        (false, "abs(u∧v)^(2)=abs(u)^(2)abs(v)^(2)+(u*v)^(2)"),
        (true, "abs(u∧v)^(2)=@sumset(i; 1<=i<j<=4) (u_(i)v_(j)-u_(j)v_(i))^(2)"),
        (false, "abs(u∧v)^(2)=@sumset(i; 1<=i<j<=3) (u_(i)v_(j)-u_(j)v_(i))^(2)"),
        (true, "abs(u∧v)=abs(v∧u)"),
        (true, "abs(u∧v)<=abs(u)abs(v)"),
        (false, "abs(u∧v)>=abs(u)abs(v)"),
        (true, "{area}(⦃su+tv∣0<=s<=1,0<=t<=1⦄)=abs(u∧v)"),
        (false, "{area}(⦃su+tv∣0<=s<=2,0<=t<=1⦄)=abs(u∧v)"),
        // u と v+2u は、同じ面積
        (true, "abs(u∧(v+2u))=abs(u∧v)"),
        (false, "abs((u+v)∧(u-v))=abs(u∧v)"),
        (true, "abs((u+v)∧(u-v))=2abs(u∧v)"),
    ] {
        judged(truth, &[U, V, row]);
    }
}

/// どの u, v でも（成分の文字のまま）
#[test]
fn identities_for_every_pair() {
    const ALL: &str = "@forall(u∈ℝ^(4)) @forall(v∈ℝ^(4)) ";
    for (truth, row) in [
        (true, "abs(u∧v)^(2)=abs(u)^(2)abs(v)^(2)-(u*v)^(2)"),
        (false, "abs(u∧v)^(2)=abs(u)^(2)abs(v)^(2)+(u*v)^(2)"),
        (false, "abs(u∧v)=abs(u)abs(v)"),
        (true, "abs(u∧v)=sqrt(@det ⟦u*u,u*v;u*v,v*v⟧)"),
        (true, "abs(u∧v)=sqrt(abs(u)^(2)abs(v)^(2)-(u*v)^(2))"),
        (true, "sqrt(abs(u)^(2)abs(v)^(2)-(u*v)^(2))=sqrt(@sumset(i; 1<=i<j<=4) (u_(i)v_(j)-u_(j)v_(i))^(2))"),
        (false, "sqrt(abs(u)^(2)abs(v)^(2)-(u*v)^(2))=sqrt(@sumset(i; 1<=i<j<=3) (u_(i)v_(j)-u_(j)v_(i))^(2))"),
        (true, "abs(u∧v)^(2)=@sumset(i; 1<=i<j<=4) (u_(i)v_(j)-u_(j)v_(i))^(2)"),
        (false, "abs(u∧v)^(2)=@sumset(i; 1<=i<j<=3) (u_(i)v_(j)-u_(j)v_(i))^(2)"),
        (true, "abs(u)^(2)abs(v)^(2)-(u*v)^(2)=@sumset(i; 1<=i<j<=4) (u_(i)v_(j)-u_(j)v_(i))^(2)"),
        (true, "abs(u∧v)<=abs(u)abs(v)"),
        (false, "abs(u∧v)>=abs(u)abs(v)"),
    ] {
        judged(truth, &[&format!("{ALL}{row}")]);
    }
    // 名前と次元を変える
    judged(true, &["@forall(p∈ℝ^(5)) @forall(q∈ℝ^(5)) abs(p∧q)^(2)=abs(p)^(2)abs(q)^(2)-(p*q)^(2)"]);
    judged(false, &["@forall(p∈ℝ^(5)) @forall(q∈ℝ^(5)) abs(p∧q)^(2)=abs(p)^(2)abs(q)^(2)"]);
    // 空間の外積でも
    judged(true, &["@forall(u∈[-∞,∞]×[-∞,∞]×[-∞,∞]) @forall(v∈[-∞,∞]×[-∞,∞]×[-∞,∞]) abs(u×v)^(2)=abs(u)^(2)abs(v)^(2)-(u*v)^(2)"]);
    judged(false, &["@forall(u∈[-∞,∞]×[-∞,∞]×[-∞,∞]) @forall(v∈[-∞,∞]×[-∞,∞]×[-∞,∞]) abs(u×v)^(2)=abs(u)^(2)abs(v)^(2)"]);
}

/// xy 平面の回転（3/5, 4/5）と、別の回転。元の 2 本の成分は変わり、大きさは変わらない
#[test]
fn turning_keeps_the_size() {
    const R: &str = "R=⟦(3)/(5),-(4)/(5),0,0;(4)/(5),(3)/(5),0,0;0,0,1,0;0,0,0,1⟧";
    let on = |t, row: &str| judged(t, &[U, V, R, row]);
    on(true, "R u∧R v=({Lambda}^(2)R)(u∧v)");
    on(true, "abs((R u)∧(R v))=abs(u∧v)");
    on(false, "R u∧R v=u∧v");
    // 引き伸ばす行列では、大きさも変わる
    judged(false, &[U, V, "R=⟦2,0,0,0;0,1,0,0;0,0,1,0;0,0,0,1⟧", "abs((R u)∧(R v))=abs(u∧v)"]);
}

/// 5 次元の 3 本: 内積の行列式は 63
#[test]
fn a_box_in_five_dimensions() {
    const A: &str = "a=(1,0,2,0,1)";
    const B: &str = "b=(0,1,1,1,0)";
    const C: &str = "c=(1,1,0,0,2)";
    let on = |row: &str| is(&[A, B, C, row], r"3\sqrt{7}", 63f64.sqrt());
    on("abs(a∧b∧c)");
    on("sqrt(@det ⟦a*a,a*b,a*c;b*a,b*b,b*c;c*a,c*b,c*c⟧)");
    on("{volume}(⦃pa+qb+rc∣0<=p<=1,0<=q<=1,0<=r<=1⦄)");
    is(&[A, B, C, "abs(a∧b∧(2a))"], "0", 0.0);
    is(&[A, B, C, "abs(a∧b∧(2a-3b))"], "0", 0.0);
    judged(true, &[A, B, C, "abs(a∧b∧(c+a-2b))=abs(a∧b∧c)"]);
    judged(false, &[A, B, C, "abs(a∧b∧(2c))=abs(a∧b∧c)"]);
    // 違う面どうしの内積: (a·b)(b·c) − (a·c)(b·b) = 2·1 − 3·3 = −7
    is(&[A, B, C, "@dot(a∧b,b∧c)"], "-7", -7.0);
    judged(true, &[A, B, C, "@dot(a∧b,b∧c)=(a*b)(b*c)-(a*c)(b*b)"]);
    judged(false, &[A, B, C, "@dot(a∧b,b∧c)=(a*c)(b*b)-(a*b)(b*c)"]);
}

/// 長方形の行列の倍率 √det(AᵀA) と、小行列式の 2 乗の和
#[test]
fn scale_of_a_rectangular_matrix() {
    const M: &str = "A=⟦1,0;2,1;0,1;1,-1⟧";
    is(&[M, "sqrt(@det (A^(T)A))"], r"\sqrt{17}", 17f64.sqrt());
    is(&[M, "sqrt(@sumset(S; ⊤) ( @det {A_S} )^(2))"], r"\sqrt{17}", 17f64.sqrt());
    is(&[M, "sqrt(@sumset(S; S⊂⦃1,2,3,4⦄, abs(S)=2) ( @det {A_S} )^(2))"], r"\sqrt{17}", 17f64.sqrt());
    is(&[M, "sqrt(@sumset(i; 1<=i<j<=4) ( @det A_(ij))^(2))"], r"\sqrt{17}", 17f64.sqrt());
    judged(true, &[M, "sqrt(@det (A^(T)A))=sqrt(@sumset(S; ⊤) ( @det {A_S} )^(2))"]);
    judged(false, &[M, "sqrt(@det (A^(T)A))=sqrt(@sumset(S; ⊤) ( @det {A_S} )^(4))"]);
    judged(true, &["@forall(A∈M_(4,2)(ℝ)) sqrt(@det (A^(T)A))=sqrt(@sumset(S; ⊤) ( @det {A_S} )^(2))"]);
    // 5×3 の行列（上の 3 本を列に）
    judged(true, &["B=⟦1,0,1;0,1,1;2,1,0;0,1,0;1,0,2⟧", "sqrt(@det (B^(T)B))=sqrt(@sumset(I; ⊤) ( @det {B_I} )^(2))"]);
    judged(true, &["B=⟦1,0,1;0,1,1;2,1,0;0,1,0;1,0,2⟧", "sqrt(@sumset(I; ⊤) ( @det {B_I} )^(2))=3 sqrt(7)"]);
    judged(false, &["B=⟦1,0,1;0,1,1;2,1,0;0,1,0;1,0,2⟧", "sqrt(@sumset(I; ⊤) ( @det {B_I} )^(2))=8"]);
}

const TORUS: &str = "{sigma}(s,t)=(cos(s),sin(s),cos(t),sin(t))";
const TAU2: f64 = 4.0 * std::f64::consts::PI * std::f64::consts::PI;

/// 面積の積分: ∧ の大きさ・第 1 基本量・影の成分の 2 乗の和が、どれも 4π²
#[test]
fn area_of_a_surface_in_four_dimensions() {
    let over = |f: &str| format!("@int(t,0,2pi)(@int(s,0,2pi)({f}))");
    for f in [
        "abs({sigma}_(s)∧{sigma}_(t))",
        "@norm( @diff(s) {sigma} ∧ @diff(t) {sigma} )",
        "abs( @diff(s) {sigma}(s,t)∧ @diff(t) {sigma}(s,t))",
        "sqrt(( @diff(s) {sigma}(s,t)* @diff(s) {sigma}(s,t))( @diff(t) {sigma}(s,t)* @diff(t) {sigma}(s,t))-( @diff(s) {sigma}(s,t)* @diff(t) {sigma}(s,t))^(2))",
        "sqrt(abs({sigma}_(s))^(2)abs({sigma}_(t))^(2)-({sigma}_(s)*{sigma}_(t))^(2))",
        "sqrt(sin(s)^(2)sin(t)^(2)+sin(s)^(2)cos(t)^(2)+cos(s)^(2)sin(t)^(2)+cos(s)^(2)cos(t)^(2))",
    ] {
        is(&[TORUS, &over(f)], r"4\pi^{2}", TAU2);
    }
    // E・F・G に名前を付けて
    let efg = ["E={sigma}_(s)*{sigma}_(s)", "F={sigma}_(s)*{sigma}_(t)", "G={sigma}_(t)*{sigma}_(t)"];
    let area = over("sqrt(E G-F^(2))");
    is(&[TORUS, efg[0], efg[1], efg[2], &area], r"4\pi^{2}", TAU2);
    judged(true, &[TORUS, efg[0], efg[1], efg[2], &format!("{area}=4pi^(2)")]);
    judged(false, &[TORUS, efg[0], efg[1], efg[2], &format!("{area}=4pi")]);
    // 引数つきの定義でも
    let with = ["E(s,t)= @diff(s) {sigma}(s,t)* @diff(s) {sigma}(s,t)", "F(s,t)= @diff(s) {sigma}(s,t)* @diff(t) {sigma}(s,t)", "G(s,t)= @diff(t) {sigma}(s,t)* @diff(t) {sigma}(s,t)"];
    is(&[TORUS, with[0], with[1], with[2], &area], r"4\pi^{2}", TAU2);
    // 同じ形の面を、別の回し方で書いたもの（E = G = 1・F = 0）。文字は θ・φ
    let turned = "g({theta},{phi})=(cos({theta})cos({phi}),cos({theta})sin({phi}),sin({theta})cos({phi}),sin({theta})sin({phi}))";
    is(&[turned, "@int({phi},0,2pi)(@int({theta},0,2pi)(abs({g_theta}∧{g_phi})))"], r"4\pi^{2}", TAU2);
    judged(false, &[turned, "@int({phi},0,2pi)(@int({theta},0,2pi)(abs({g_theta}∧{g_phi})))=2pi^(2)"]);
    // 半径 2 と 3 の円の積: (2·2π)(3·2π) = 24π²
    let wide = "S(u,v)=(2cos(u),2sin(u),3cos(v),3sin(v))";
    is(&[wide, "@int(v,0,2pi)(@int(u,0,2pi)(abs(S_(u)∧S_(v))))"], r"24\pi^{2}", 6.0 * TAU2);
    // 名前を変えた平らな面: p_s = (1,0,1,1)、p_t = (0,1,1,−1)、面積 3
    let flat = "p(s,t)=(s,t,s+t,s-t)";
    is(&[flat, "@int(t,0,1)(@int(s,0,1)(abs(p_(s)∧p_(t))))"], "3", 3.0);
    judged(false, &[flat, "@int(t,0,1)(@int(s,0,1)(abs(p_(s)∧p_(t))))=2"]);
}

/// 微分どうしの積: 前の関数だけを微分する（E(1,2) が 0 だった）
#[test]
fn products_of_derivatives() {
    is(&[TORUS, " @diff(s) {sigma}(1,2)* @diff(s) {sigma}(1,2)"], "1", 1.0);
    // f = s²t、g = st: f_s g_t = 2st·s = 2s²t（積の全体を微分すると 3s²t）
    let (f, g) = ("f(s,t)=s^(2)t", "g(s,t)=s t");
    judged(true, &[f, g, "@forall(s∈ℝ) @forall(t∈ℝ) @diff(s) f(s,t)* @diff(t) g(s,t)=2s^(2)t"]);
    judged(false, &[f, g, "@forall(s∈ℝ) @forall(t∈ℝ) @diff(s) f(s,t)* @diff(t) g(s,t)=3s^(2)t"]);
    judged(true, &[f, g, "@forall(s∈ℝ) @forall(t∈ℝ) @diff(s) f(s,t) @diff(t) g(s,t)=2s^(2)t"]);
    // 関数でない式の続く微分は、今までどおり項の全部に掛かる: d/dx(x · d/dx x²) = 4x
    judged(true, &["@forall(x∈ℝ) @diff(x) x @diff(x) x^(2)=4x"]);
}

/// 決めていない文字の点での接平面の元も読める（成分は偏微分の式のまま）
#[test]
fn tangent_planes() {
    let k = kind(&[TORUS, "{sigma}_(s)(0,0)∧{sigma}_(t)(0,0)"]);
    assert!(k.contains("e₂∧e₄"), "{k}");
    let k = kind(&[TORUS, "{sigma}_(s)∧{sigma}_(t)"]);
    assert!(k.contains("外積の元") && k.contains("e₁∧e₃"), "{k}");
    // 決めていない文字が s・t でなくても: r_a = (1,0,2a,b)、r_b = (0,1,0,a)
    let k = kind(&["r(a,b)=(a,b,a^(2),a b)", "r_(a)∧r_(b)"]);
    assert!(k.contains("e₁∧e₂") && k.contains("a e₁∧e₄") && k.contains("2a² e₃∧e₄"), "{k}");
}

/// 番号を動かす和の中の、動くベクトルの成分・範囲を省いた Σ_{i<j}
#[test]
fn sums_over_components() {
    is(&[U, V, "@sumset(i; i<j) (u_(i)v_(j)-u_(j)v_(i))^(2)"], "17", 17.0);
    // 4·|u|² ≥ (Σu_i)² なので、Σ_{i<j}u_iu_j ≤ (3/2)|u|²（4 次元）
    judged(true, &["@forall(u∈ℝ^(4)) @sumset(i; 1<=i<j<=4) u_(i)u_(j)<=((3)/(2))abs(u)^(2)"]);
    judged(false, &["@forall(u∈ℝ^(4)) @sumset(i; 1<=i<j<=4) u_(i)u_(j)<=abs(u)^(2)"]);
    judged(true, &["@forall(u∈ℝ^(4)) @forall(v∈ℝ^(4)) sqrt(@sumset(i; i<j) (u_(i)v_(j)-u_(j)v_(i))^(2))<=abs(u)abs(v)"]);
    judged(true, &["@forall(A∈M_(4,2)(ℝ)) sqrt(@det (A^(T)A))=sqrt(@sumset(i; 1<=i<j<=4) (A_(i1)A_(j2)-A_(i2)A_(j1))^(2))"]);
    // 反例には、動かしたベクトルが全部そろう
    let k = kind(&["@forall(u∈ℝ^(4)) @forall(v∈ℝ^(4)) abs(u∧v)=abs(u)abs(v)"]);
    assert!(k.contains("u = (") && k.contains("v = ("), "{k}");
}

/// 分からないものを、真・偽・0 と言わない
#[test]
fn refusals() {
    // 成分の数の違う 2 本
    let k = kind(&[U, "w=(1,2)", "abs(u∧w)"]);
    assert!(!k.contains("真") && !k.contains("偽"), "{k}");
    // 三角形・曲がった像は、平行四辺形の面積にしない
    // 根号の中が負の数（小行列式の和 −1）は、真とも偽とも言わない
    assert!(kind(&["A=⟦1,0;2,1;0,1;1,-1⟧", "sqrt(@sumset(S; ⊤) @det {A_S})=1"]).starts_with("誤り"));
    for row in ["{area}(⦃su+tv∣0<=s<=1,0<=t<=s⦄)", "{area}(⦃s^(2)u+tv∣0<=s<=1,0<=t<=1⦄)"] {
        assert!(kind(&[U, V, row]).starts_with("誤り"), "{row}: {}", kind(&[U, V, row]));
    }
}

/// 図: 棒を選ぶと影が替わり、棒の数・説明の行の数は変わらない。画面に写った大きさは、本当の面積と分けて言う
#[test]
fn the_picture_in_the_space() {
    let s = Sheet::new(&[U, V, "u∧v"]).solid().set("extpic", "world");
    let a = s.scene(2);
    let b = s.clone().set("extpick", 4).scene(2);
    assert_eq!((a.notes.len(), a.fills.len(), a.lines.len(), a.labels.len()), (b.notes.len(), b.fills.len(), b.lines.len(), b.labels.len()));
    assert!(a.notes.last().unwrap().contains("面積 √17"), "{:?}", a.notes);
    // 影のカードと、説明の数が同じ（ボタンで行き来しても、下の欄が動かない）
    for lines in [&[U, V, "u∧v"][..], &["e_1∧e_2+e_3∧e_4"], &["2e_1∧e_3-e_1∧e_4"], &["a=(1,0,2,0,1)", "b=(0,1,1,1,0)", "c=(1,1,0,0,2)", "a∧b∧c"]] {
        let s = Sheet::new(lines).solid();
        let k = lines.len() - 1;
        assert_eq!(s.scene(k).notes.len(), s.clone().set("extpic", "world").scene(k).notes.len(), "{lines:?}");
    }
    assert!(b.labels.iter().any(|l| l.text.contains("e₂∧e₄")), "{:?}", b.labels);
    let backs = a.fills.iter().find(|f| f.pick == "extpick").expect("棒の欄");
    assert_eq!(backs.pieces.len(), 6);
    assert!(a.actions.iter().any(|x| x.label == "射影のカードに戻す"));
    // 5 次元の 3 本は 10 本の棒と、6 枚の面
    let c = Sheet::new(&["a=(1,0,2,0,1)", "b=(0,1,1,1,0)", "c=(1,1,0,0,2)", "a∧b∧c"]).solid().set("extpic", "world").scene(3);
    assert_eq!(c.fills.iter().find(|f| f.pick == "extpick").unwrap().pieces.len(), 10);
}
