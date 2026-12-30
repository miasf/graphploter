//! 複素関数の写し方の行を、(1) 短い書き方、(2) 教科書の定義の式のまま、(3) 名前・数・変数を変えた例の 3 通りで（`complex_rows/written_maps.rs`）。
//! 文は `latexToText` の出力。真の行と偽の行を対にし、答えは手計算

use graph_core::equation::{Plot, Space};
use graph_core::eval::Params;

fn look(rows: &[&str]) -> Result<graph_core::views::Look, String> {
    let (sliders, rows): (Vec<&str>, Vec<&str>) = rows.iter().partition(|r| r.starts_with('$'));
    let params: Params = sliders.iter().map(|s| s[1..].split_once('=').unwrap()).map(|(n, v)| (n.to_string(), num_complex::Complex64::new(v.parse().unwrap(), 0.0))).collect();
    let mut own = [rows[rows.len() - 1].to_string()];
    let _defs = graph_core::generic::install(&rows.join("\n"), &mut own, &params)?;
    graph_core::views::look(&own[0], &params, &Space::standard(), [-10.0, 10.0, -10.0, 10.0, -10.0, 10.0], true, "")
}

fn kind(rows: &[&str]) -> String {
    look(rows).map_or_else(|e| format!("誤り: {e}"), |l| l.kind)
}

fn judged(truth: bool, rows: &[&str]) {
    let k = kind(rows);
    assert!(k.starts_with(if truth { "成り立つ（真）" } else { "成り立たない（偽）" }), "{rows:?}: {k}");
}

fn says(word: &str, rows: &[&str]) {
    let k = kind(rows);
    assert!(k.contains(word), "{rows:?}: 「{word}」が無い: {k}");
}

const DISC: &str = "D=⦃z∣(z∈ℂ)∧(abs(z)<=1)⦄";

/// 分母だけが 0 なら ∞、両方 0 なら決まらない
#[test]
fn the_ratio_at_a_point() {
    for f in ["f(z)=conj(z)", "f(z)=conj(z)^2"] {
        says("∞: 分母だけが 0", &[f, "abs(((f_(conj(z))(1))/(f_(z)(1))))"]);
        says("∞: 分母だけが 0", &[f, "((abs(f_(conj(z))(1)))/(abs(f_(z)(1))))"]);
    }
    says("∞: 分母だけが 0", &["g(z)=conj(z)", "abs(((g_(conj(z))(2+i))/(g_(z)(2+i))))"]);
    for f in ["f(z)=z^2", "f(z)=abs(z)^2", "f(z)=z^2*conj(z)"] {
        says("0/0", &[f, "abs(((f_(conj(z))(0))/(f_(z)(0))))"]);
    }
    judged(true, &["f(z)=z^2*conj(z)", "abs(((f_(conj(z))(1))/(f_(z)(1))))=1/2"]);
    judged(false, &["f(z)=z^2*conj(z)", "abs(((f_(conj(z))(1))/(f_(z)(1))))=2"]);
    judged(false, &["f(z)=conj(z)", "abs(((f_(conj(z))(1))/(f_(z)(1))))=1"]);
}

/// 定義の式 ½(∂_x ± i∂_y)f
#[test]
fn the_definition_of_the_two_parts() {
    let f = "f(z)=z^2*conj(z)";
    judged(true, &[f, "((1)/(2))( @diff(x) f +i @diff(y) f )=z^(2)"]);
    judged(false, &[f, "((1)/(2))( @diff(x) f +i @diff(y) f )=z conj(z)"]);
    judged(true, &[f, "((1)/(2))( @diff(x) f -i @diff(y) f )=2 abs(z)^(2)"]);
    judged(false, &[f, "((1)/(2))( @diff(x) f -i @diff(y) f )=abs(z)^(2)"]);
    judged(true, &["g(z)=z+3*conj(z)", "((1)/(2))( @diff(x) g +i @diff(y) g )=3"]);
    judged(false, &["g(z)=z+3*conj(z)", "((1)/(2))( @diff(x) g +i @diff(y) g )=1"]);
}

#[test]
fn the_two_parts_under_a_quantifier() {
    let f = "f(z)=z^2*conj(z)";
    judged(true, &[f, "@forall(z∈ℂ) f_(conj(z))(z)=z^(2)"]);
    judged(false, &[f, "@forall(z∈ℂ) f_(conj(z))(z)=0"]);
    judged(true, &["h(z)=z^3", "@forall(z∈ℂ) h_(conj(z))(z)=0"]);
    judged(true, &["h(z)=z^3", "@forall(z∈ℂ) h_(z)(z)=3z^2"]);
    judged(false, &["h(z)=z^3", "@forall(z∈ℂ) h_(z)(z)=3z"]);
    judged(true, &["f(z)=z^2", "@forall(z∈ℂ) @diff({bar_z}) f(z)=0"]);
    judged(false, &["f(z)=z+1/2*conj(z)", "@forall(z∈ℂ) @diff({bar_z}) f(z)=0"]);
}

/// 方向ごとの微分 = f_z e^{iθ} + f_z̄ e^{−iθ}
#[test]
fn directional_derivatives() {
    let f = "f(z)=z^2*conj(z)";
    let left = "@lim(t,0) ((f(1+te^(is))-f(1))/(t))";
    for s in ["$s=0.7", "$s=2", "$s=0"] {
        judged(true, &[s, f, &format!("{left}=f_(z)(1)e^(is)+f_(conj(z))(1)e^(-is)")]);
        judged(false, &[s, f, &format!("{left}=f_(z)(1)e^(is)")]);
    }
    judged(true, &["f(z)=z^2", "@lim(h,0) ((f(1+h)-f(1))/(h))=f_(z)(1)"]);
    judged(false, &["f(z)=z^2", "@lim(h,0) ((f(1+h)-f(1))/(h))=f_(conj(z))(1)"]);
    let g = "g(z)=z+1/2*conj(z)";
    let all = "@forall(theta,0,2 pi) @lim(t,0) ((g(1+te^(i theta))-g(1))/(t))";
    judged(true, &[g, &format!("{all}=g_(z)(1)e^(i theta)+g_(conj(z))(1)e^(-i theta)")]);
    judged(false, &[g, &format!("{all}=g_(z)(1)e^(i theta)-g_(conj(z))(1)e^(-i theta)")]);
}

/// 長い半径・短い半径は、向き θ を 1 周させた最大・最小
#[test]
fn half_axes_as_extrema() {
    for (f, p, long, short) in [("f(z)=z+2*conj(z)", "1", "3", "1"), ("f(z)=z^2*conj(z)", "1+i", "6", "2"), ("f(z)=abs(z)^2", "1", "2", "0")] {
        let body = format!("abs(f_(z)({p})e^(i theta)+f_(conj(z))({p})e^(-i theta))");
        judged(true, &[f, &format!("@max(theta,0,2 pi) {body}={long}")]);
        judged(false, &[f, &format!("@max(theta,0,2 pi) {body}={long}+1")]);
        judged(true, &[f, &format!("@min(theta,0,2 pi) {body}={short}")]);
        judged(false, &[f, &format!("@min(theta,0,2 pi) {body}={short}+1")]);
        judged(true, &[f, &format!("@max(theta,0,2 pi) {body}=abs(f_(z)({p}))+abs(f_(conj(z))({p}))")]);
        judged(true, &[f, &format!("@min(theta,0,2 pi) {body}=abs(abs(f_(z)({p}))-abs(f_(conj(z))({p})))")]);
    }
    // 1 周しない区間・ほかの形は、書き直さない: 0 ≤ θ ≤ π/4 の |e^{iθ} + 2e^{−iθ}| の最小は √(1+4+4cos(π/2)) = √5
    // 点を並べた最小は「本当の最小はこの値以下」としか分からないので、1 と違うとは言い切らない。真と言わないことだけを見る
    let k = look(&["@min(theta,0,pi/4) abs((1)e^(i theta)+(2)e^(-i theta))=1"]).unwrap().kind;
    assert!(!k.contains("（真）"), "{k}");
    judged(false, &["@min(theta,0,pi/4) abs((1)e^(i theta)+(2)e^(-i theta))=3"]);
    judged(true, &["f(z)=z+2*conj(z)", "@det Df(0)= abs(f_(z)(0))^(2)- abs(f_(conj(z))(0))^(2)"]);
    judged(false, &["f(z)=z+2*conj(z)", "@det Df(0)= abs(f_(z)(0))^(2)+ abs(f_(conj(z))(0))^(2)"]);
}

/// 像の定義の式。どれも f(D) と同じ種類の図
#[test]
fn images_by_definition() {
    let base = kind(&["f(z)=z^2", DISC, "f(D)"]);
    assert!(base.starts_with("像集合"), "{base}");
    for last in [
        "⦃w∣(w∈ℂ)∧(@exists(z∈D) f(z)=w)⦄",
        "⦃w∣(w∈ℂ)∧(@exists(z∈D) w=f(z))⦄",
        "⦃w∣@exists(z∈D) w=f(z)⦄",
        "⦃w∣(w∈ℂ)∧(@exists(z∈ℂ) abs(z)<=1∧f(z)=w)⦄",
        "⦃u∣(u∈ℂ)∧(@exists(z∈D) u=z^2)⦄",
    ] {
        let k = kind(&["f(z)=z^2", DISC, last]);
        assert!(k.starts_with("像集合（近似）") && k.contains("横が実部・縦が虚部"), "{last}: {k}");
    }
    says("E の定義", &["f(z)=z^2", DISC, "E=⦃w∣(w∈ℂ)∧(@exists(z∈D) f(z)=w)⦄"]);
    judged(false, &["f(z)=z^2", DISC, "f(D)= ⦃w∣(w∈ℂ)∧(abs(w)<=2)⦄"]);
}

/// f が z̄・|z| を含んでも、像の行が読める
#[test]
fn images_of_maps_with_z_bar() {
    for f in ["f(z)=z+1/2*conj(z)", "f(z)=z+1/2*conj(z)^2", "f(z)=z^2*conj(z)", "f(z)=conj(z)^2+1"] {
        says("像集合", &[f, DISC, "f(D)"]);
        says("E の定義", &[f, DISC, "E=f(D)"]);
        says("像集合", &[f, "f(⦃z∣(z∈ℂ)∧(abs(z)<=1)⦄)"]);
    }
    says("像集合", &["$k=0.3", "f(z)=z+k*conj(z)", DISC, "f(D)"]);
    // 閉じた形になる z̄ は、今までの答え
    says("不等式の領域", &["f(z)=conj(z)", DISC, "f(D)"]);
}

/// 帯の上の e^z = 2 は ln 2 + 2kπi。範囲の漏れない探し方（views/complex_sets/zeros/enclosed.rs）で、個数まで決まる
#[test]
fn counting_by_search() {
    let s = "S=⦃z∣(z∈ℂ)∧(0<= Re z<=1, 0<= Im z<=4 pi)⦄";
    let t = "S=⦃z∣(z∈ℂ)∧(0<= Re z<=1, 1<= Im z<=16)⦄";
    // 縁（実軸と Im z = 4π）の上の解も数える
    says("点 3 個: ≈0.6931, ≈0.6931+6.2832i, ≈0.6931+12.5664i", &["f(z)=e^z", s, "abs(⦃z∣(z∈S)∧(f(z)=2)⦄)"]);
    says("点 2 個: ≈0.6931+6.2832i, ≈0.6931+12.5664i", &["f(z)=e^z", t, "abs(⦃z∣(z∈S)∧(f(z)=2)⦄)"]);
    // 原点から離れた円板: ln 2 + 2πi は 6i から 0.75
    says("点 1 個: ≈0.6931+6.2832i", &["abs(⦃z∣(z∈ℂ)∧(abs(z-6i)<=2)∧(e^z=2)⦄)"]);
    says("点 1 個: π/6", &["abs(⦃z∣(z∈ℂ)∧(abs(z)<=2)∧(sin(z)=1/2)⦄)"]);
    // z² = z̄ は 0 と 1 の 3 乗根
    says("≈ 4（", &["abs(⦃z∣(z∈ℂ)∧(abs(z)<=2)∧(z^2=conj(z))⦄)"]);
    judged(true, &["f(z)=e^z", t, "abs(⦃z∣(z∈S)∧(f(z)=2)⦄)=2"]);
    judged(false, &["f(z)=e^z", t, "abs(⦃z∣(z∈S)∧(f(z)=2)⦄)=1"]);
    judged(true, &["f(z)=e^z", t, "abs(⦃z∣(z∈S)∧(f(z)=2)⦄)>=2"]);
    judged(false, &["f(z)=e^z", t, "abs(⦃z∣(z∈S)∧(f(z)=2)⦄)=3"]);
}

/// 戻る点の数
#[test]
fn counting_the_points_that_return() {
    let rows = |last: &'static str| ["f(z)=z^2", DISC, last];
    judged(true, &rows("abs( ⦃z∣(z∈D)∧(f(z)=((1)/(4)))⦄ )=2"));
    judged(true, &rows("abs( ⦃z∣(z∈D)∧(f(z)=0)⦄ )=1"));
    judged(false, &rows("abs( ⦃z∣(z∈D)∧(f(z)=0)⦄ )=2"));
    judged(true, &rows("abs( ⦃z∣(z∈D)∧(f(z)=4)⦄ )=0"));
    judged(true, &rows("abs(f^(-1)( ⦃1/4⦄ )∩D)=2"));
    judged(false, &rows("abs(f^(-1)( ⦃4⦄ )∩D)=2"));
    judged(true, &rows("abs(D∩f^(-1)( ⦃0⦄ ))=1"));
    // z³ − 3z = 1 の 3 つの解 1.879, −1.532, −0.347 のうち、円板の中は 1 つ
    let p = |last: &'static str| ["p(z)=z^3-3z", "K=⦃w∣(w∈ℂ)∧(abs(w)<=1)⦄", last];
    judged(true, &p("abs( ⦃z∣(z∈K)∧(p(z)=1)⦄ )=1"));
    judged(false, &p("abs( ⦃z∣(z∈K)∧(p(z)=1)⦄ )=3"));
}

/// 面積: 重なりを数える ∬|f′|² と、像そのもの
#[test]
fn areas() {
    let sq = |last: &'static str| ["f(z)=z^2", DISC, last];
    judged(true, &sq("@intset((x,y),(x,y)∈D; {d_A})(abs(f'(z))^(2)) =2 pi"));
    judged(false, &sq("@intset((x,y),(x,y)∈D; {d_A})(abs(f'(z))^(2)) = pi"));
    judged(true, &sq("@intset((x,y),(x,y)∈D; {d_x},{d_y})(abs(f')^(2)) =2 pi"));
    judged(true, &sq("@intset((x,y),(x,y)∈D; {d_A})(( abs(f_(z))^(2)- abs(f_(conj(z)))^(2)))=2 pi"));
    judged(false, &sq("@intset((x,y),(x,y)∈D; {d_A})(( abs(f_(z))^(2)- abs(f_(conj(z)))^(2)))=3 pi"));
    // 原点から離れた円板 |z − 6i| ≤ 1: 1 対 1 で、∬4|z|² = 4π(36 + 1/2) = 146π
    let k = kind(&["f(z)=z^2", "B=⦃z∣(z∈ℂ)∧(abs(z-6i)<=1)⦄", "{Area} (f(B))"]);
    assert!(k.starts_with("≈ 458."), "{k}");
    // 1 次の写像 z + z̄/2 は、面積が |1 − 1/4| 倍
    let li = |last: &'static str| ["g(z)=z+1/2*conj(z)", DISC, last];
    judged(true, &li("{Area} (g(D))=3 pi/4"));
    judged(false, &li("{Area} (g(D))= pi"));
    judged(true, &["g(z)=1/2*z+conj(z)", DISC, "{Area} (g(D))=3 pi/4"]);
}

/// 変数の文字を w にしても同じ
#[test]
fn the_letter_of_the_variable() {
    judged(true, &["g(w)=w+1/3*conj(w)", "abs(g_(conj(w))(1))=1/3"]);
    judged(false, &["g(w)=w+1/3*conj(w)", "abs(g_(conj(w))(1))=1/2"]);
    judged(true, &["g(w)=w^2*conj(w)", "g_(conj(w))(1+i)=2i"]);
    judged(false, &["g(w)=w^2*conj(w)", "g_(conj(w))(1+i)=4"]);
    judged(true, &["g(w)=w^2*conj(w)", "g_(w)(1+i)=4"]);
    says("∞: 分母だけが 0", &["g(w)=conj(w)", "abs(((g_(conj(w))(1))/(g_(w)(1))))"]);
    judged(true, &["g(w)=w^2*conj(w)", "(@diff({bar_w}) g)=w^2"]);
    judged(false, &["g(w)=w^2*conj(w)", "(@diff({bar_w}) g)=w"]);
}

/// f_z だけの行も、複素関数の微分として答える
#[test]
fn the_first_part_alone() {
    judged(true, &["f(z)=z*conj(z)", "f_(z)(1+i)=1-i"]);
    judged(false, &["f(z)=z*conj(z)", "f_(z)(1+i)=1+i"]);
    judged(true, &["f(z)=e^(conj(z))", "f_(z)(0)=0"]);
    judged(true, &["f(z)=1/z", "f_(z)(2)=-1/4"]);
    judged(false, &["f(z)=1/z", "f_(z)(2)=1/4"]);
    judged(true, &["f(z)=z^2*conj(z)", "f_(z)=2 abs(z)^2"]);
    judged(false, &["f(z)=z^2*conj(z)", "f_(z)=abs(z)^2"]);
}

#[test]
fn determinants_under_a_quantifier() {
    judged(true, &["f(z)=z+2*conj(z)", "@forall(z∈ℂ) @det Df(z)<0"]);
    judged(false, &["f(z)=z+2*conj(z)", "@forall(z∈ℂ) @det Df(z)>0"]);
    judged(true, &["f(z)=z^2", "@forall(z∈ℂ) @det Df(z)>=0"]);
    // 折り目 |2z| = 1 の円
    says("複素平面の集合", &["f(z)=z^2+conj(z)", "⦃z∣(z∈ℂ)∧(@det Df(z)=0)⦄"]);
}

/// 戻る点の数の関数 N(w)
#[test]
fn a_function_that_counts() {
    let rows = |last: &'static str| ["f(z)=z^2", DISC, "N(w)=abs( ⦃z∣(z∈D)∧(f(z)=w)⦄ )", last];
    judged(true, &rows("N(1/4)=2"));
    judged(true, &rows("N(0)=1"));
    judged(false, &rows("N(0)=2"));
    judged(true, &["f(z)=z^2", "B=⦃z∣(z∈ℂ)∧(1<=abs(z)<=2)⦄", "@intset((x,y),(x,y)∈B; {d_A})(abs(2z)^(2)) =30 pi"]);
    judged(false, &["f(z)=z^2", "B=⦃z∣(z∈ℂ)∧(1<=abs(z)<=2)⦄", "@intset((x,y),(x,y)∈B; {d_A})(abs(2z)^(2)) =31 pi"]);
}

/// 縁に沿う dz の積分は、面積分と読まない
#[test]
fn contour_integrals_are_left_alone() {
    let r = |last: &'static str| ["D= ⦃z∣abs(z)<=1⦄", last];
    judged(true, &r("@forall(w∈ℂ) abs(w)<1⇒ @intset((x,y),(x,y)∈∂(D); {d_z})(((1)/(z-w))) =2 pi i"));
    judged(false, &r("@forall(w∈ℂ) abs(w)<1⇒ @intset((x,y),(x,y)∈∂(D); {d_z})(((1)/(z-w))) =0"));
}

/// 前から正しかった行
#[test]
fn rows_that_were_right() {
    judged(true, &["f(z)=z^2*conj(z)", "f_(conj(z))=z^(2)"]);
    judged(false, &["f(z)=z^2*conj(z)", "f_(conj(z))=z conj(z)"]);
    judged(true, &["f(z)=z+1/2*conj(z)", "@forall(z∈ℂ) abs(f_(conj(z))(z))< abs(f_(z)(z))"]);
    judged(false, &["f(z)=z+2*conj(z)", "@forall(z∈ℂ) abs(f_(conj(z))(z))<= abs(f_(z)(z))"]);
    says("∞: 分母はどこでも 0", &["f(z)=conj(z)", "abs(((f_(conj(z)))/(f_(z))))"]);
    judged(true, &["f(z)=z^3-3z", "abs( ⦃z∣(z∈ℂ)∧(f(z)=2)⦄ )=2"]);
    judged(false, &["f(z)=z^3-3z", "abs(f^(-1)( @fracpart(2) ))=3"]);
    assert!(matches!(look(&["f(z)=z^2", DISC, "f(D)"]).unwrap().plot, Plot::SetImage(_) | Plot::Scene(_) | Plot::System { .. } | Plot::ComplexPlane { .. }));
}
