//! 複素の方程式の零点の集合を、零点のまわりで調べる行（`core/src/varieties/orders.rs`・`tangents.rs`・`crossings.rs`・
//! `core/src/views/complex_zeros/tube.rs`・`core/src/exact/winding.rs`）。
//!
//! 文は `latexToText` の出力。答えは手計算。真の行には、数・係数・点・名前を変えた偽の行を置く。`…_right` は、直す前から正しかった行。

use graph_core::equation::{Plot, Space};
use graph_core::eval::Params;
use graph_core::exact::Outcome;

struct Said {
    kind: String,
    /// 図の注
    notes: Vec<String>,
    exact: String,
    /// 図の層ごとの（値の数, 頂点の数, 名前）
    layers: Vec<(usize, usize, String)>,
}

fn look(rows: &[&str], dims: usize, settings: &str) -> Result<Said, String> {
    graph_core::mesh::set_fixed_timing(true);
    let (mut params, mut plain) = (Params::new(), Vec::new());
    for r in rows {
        match r.strip_prefix('$').and_then(|r| r.split_once('=')) {
            Some((n, v)) => { let v = graph_core::equation::eval_constant_complex(v, &params).unwrap(); params.insert(n.into(), v); }
            None => plain.push(r.to_string()),
        }
    }
    let mut own = [plain[plain.len() - 1].clone()];
    let _defs = graph_core::generic::install(&plain.join("\n"), &mut own, &params)?;
    let space = if dims > 3 { Space::basic(dims, [0, 1, 2], vec![0.0; dims]) } else { Space::standard() };
    let l = graph_core::views::look(&own[0], &params, &space, [-2.0, 2.0, -2.0, 2.0, -2.0, 2.0], dims < 4, settings)?;
    let (notes, layers) = match &l.plot {
        Plot::Scene(s) => (s.notes.clone(), s.fills.iter().map(|f| (f.values.len(), f.points.len() / 3, f.name.clone())).collect()),
        _ => (Vec::new(), Vec::new()),
    };
    let r = graph_core::exact::evaluate(&own[0], &params);
    let exact = if matches!(r.outcome, Outcome::Found(_)) { r.latex } else { String::new() };
    Ok(Said { kind: l.kind, notes, exact, layers })
}

fn said(rows: &[&str]) -> String {
    look(rows, 3, "").map_or_else(|e| format!("誤り: {e}"), |l| l.kind)
}

fn yes(rows: &[&str]) {
    let t = said(rows);
    assert!(t.starts_with("成り立つ（真）"), "{rows:?}: {t}");
}

fn no(rows: &[&str]) {
    let t = said(rows);
    assert!(t.starts_with("成り立たない（偽）"), "{rows:?}: {t}");
}

fn value(rows: &[&str], want: &str) {
    let l = look(rows, 3, "").unwrap_or_else(|e| panic!("{rows:?}: {e}"));
    assert_eq!(l.exact, want, "{rows:?}: {}", l.kind);
}

fn error(rows: &[&str], part: &str) {
    let t = said(rows);
    assert!(t.starts_with("誤り") && t.contains(part), "{rows:?}: {t}");
}

// ---------------------------------------------------------------- 重複度

#[test]
fn order_of_a_zero() {
    let f = "f(z)=z sin z";
    yes(&[f, "{ord}_(z=0)f=2"]);
    yes(&[f, "{ord}_0f=2"]);
    no(&[f, "{ord}_0f=3"]);
    value(&[f, "{ord}_0(f)"], "2");
    let f = "f(z)=1- cos z";
    yes(&[f, "{ord}_(z=0)f=2"]);
    no(&[f, "{ord}_(z=0)f=3"]);
    let f = "f(z)=e^(z)-1-z";
    yes(&[f, "{ord}_(z=0)f=2"]);
    no(&[f, "{ord}_(z=0)f=1"]);
    // 式のまま・名前と点と文字を替えたもの
    yes(&["{ord}_(z=0)(e^(z)-1-z)=2"]);
    yes(&["h(z)=(z-1)^(3)e^(z)", "{ord}_1h=3"]);
    no(&["h(z)=(z-1)^(3)e^(z)", "{ord}_1h=2"]);
    yes(&["h(z)=(z^(2)+1)^(2)", "{ord}_(z=i)h=2"]);
    yes(&["q(w)= sin w-w", "{ord}_(w=0)q=3"]);
    yes(&["f(z)= tan z- sin z", "{ord}_0f=3"]);
    // 零点でない点は 0、極は負の数
    yes(&["h(z)=(z-1)^(3)e^(z)", "{ord}_0h=0"]);
    yes(&["f(z)=(( cos z-1)/(z^(4)))", "{ord}_0f=-2"]);
    // 主値の枝の上でも、展開できる点なら
    yes(&["f(z)= sqrt(1+z)-1-((z)/(2))", "{ord}_0f=2"]);
    // 次数が大きくても打ち切らない
    yes(&["f(z)=z^(50)-z^(49)", "{ord}_0f=49"]);
    no(&["f(z)=z^(50)-z^(49)", "{ord}_0f=50"]);
    yes(&["f(z)=( sin z)^(45)", "{ord}_0f=45"]);
    // 積の位数は和
    yes(&["f(z)= sin z", "g(z)=z^(2)", "{ord}_0(fg)= {ord}_0f+ {ord}_0g"]);
    no(&["f(z)= sin z", "g(z)=z^(2)", "{ord}_0(fg)= {ord}_0f"]);
}

#[test]
fn order_is_refused_when_it_is_not_a_number() {
    error(&["f(z)=e^(1/z)", "{ord}_0f"], "真性特異点");
    error(&["f(z)= sqrt(z)", "{ord}_0f"], "決められません");
    error(&["f(z)=0", "{ord}_0f"], "恒等的に 0");
    // スライダーの値で変わる
    yes(&["$a=0", "f(z)=z^(2)-a", "{ord}_0f=2"]);
    no(&["$a=1", "f(z)=z^(2)-a", "{ord}_0f=2"]);
}

/// p 進の付値・法の位数は、今までどおり
#[test]
fn arithmetic_orders_right() {
    yes(&["{ord}_3(54)=3"]);
    value(&["{ord}_35(8)"], "4");
}

#[test]
fn order_along_a_line() {
    let f = "F(z,w)=w^(2)-z^(3)";
    let line = "{ord}_({lambda} =0)F(p+ {lambda} v)";
    yes(&[f, "p=(0,0)", "v=(1,0)", &format!("{line}=3")]);
    no(&[f, "p=(0,0)", "v=(1,0)", &format!("{line}=2")]);
    yes(&[f, "p=(0,0)", "v=(0,1)", &format!("{line}=2")]);
    yes(&["F(z,w)=zw", "p=(0,0)", "v=(1,1)", &format!("{line}=2")]);
    // 接する向きは 2、ほかの向きは 1
    yes(&["F(z,w)=z^(2)+w^(2)-1", "p=(1,0)", "v=(0,1)", &format!("{line}=2")]);
    yes(&["F(z,w)=z^(2)+w^(2)-1", "p=(1,0)", "v=(1,0)", &format!("{line}=1")]);
    // 直線の全体が零点
    error(&["F(z,w)=z^(2)+w^(2)", "p=(0,0)", "v=(1,i)", line], "恒等的に 0");
    // 名前を付けた関数・3 変数
    yes(&[f, "p=(0,0)", "v=(1,0)", "g( {lambda} )=F(p+ {lambda} v)", "{ord}_0g=3"]);
    yes(&["G(x,y,z)=x^(2)+y^(3)+z^(4)", "p=(0,0,0)", "v=(0,1,1)", "{ord}_(t=0)G(p+tv)=3"]);
    no(&["G(x,y,z)=x^(2)+y^(3)+z^(4)", "p=(0,0,0)", "v=(0,1,1)", "{ord}_(t=0)G(p+tv)=4"]);
    // 点での重複度は、向きの重複度の一番小さい値
    yes(&[f, "{ord}_((0,0))F=2"]);
    yes(&["F(z,w)=z^(2)+w^(2)-1", "{ord}_((1,0))F=1"]);
}

const INDEX: &str = "((1)/(2 pi i)) @intset((z),abs(z)=";
const SLOPE: &str = "; {d_z})(((f'(z))/(f(z))))";

#[test]
fn argument_principle() {
    let row = |r: &str, n: &str| format!("{INDEX}{r}{SLOPE} ={n}");
    for (f, r, n, other) in [
        ("f(z)=z sin z", "1", "2", "3"),
        ("f(z)=1- cos z", "1", "2", "3"),
        ("f(z)=e^(z)-1-z", "1", "2", "1"),
        ("f(z)=e^(z)-1-z-((z^(2))/(2))", "1", "3", "2"),
        // 0・±2π がどれも 2 重
        ("f(z)=1- cos z", "7", "6", "3"),
        // 0 が 2 重と、2.0888 ± 7.4615i
        ("f(z)=e^(z)-1-z", "8", "4", "2"),
        // 零点は根号でも書けない: z⁵ と比べて 5 個、3z² と比べて 2 個
        ("f(z)=z^(5)+z+1", "2", "5", "4"),
        ("f(z)=e^(z)-3z^(2)", "1", "2", "1"),
    ] {
        yes(&[f, &row(r, n)]);
        no(&[f, &row(r, other)]);
    }
    // 半径の範囲だけの行
    yes(&["f(z)=1- cos z", "0<r<1", &row("r", "2")]);
    let t = said(&["f(z)=z sin z", &row("r", "2")]);
    assert!(t.starts_with("0 < r < π のときだけ成り立つ（真）") && t.contains("r < 10 の範囲だけ"), "{t}");
    // ∮ df/f
    yes(&["f(z)=z sin z", "((1)/(2 pi i)) @intset((f),abs(z)=1; {d_f})(((1)/(f))) =2"]);
    no(&["f(z)=z sin z", "((1)/(2 pi i)) @intset((f),abs(z)=1; {d_f})(((1)/(f))) =1"]);
    // 積分の文字が λ
    let g = ["F(z,w)=w^(2)-z^(3)", "p=(0,0)", "v=(1,0)", "g( {lambda} )=F(p+ {lambda} v)"];
    let c = "((1)/(2 pi i)) @intset((x,y),abs( {lambda} )=1; {form})(((g'( {lambda} ))/(g( {lambda} ))) d {lambda})";
    yes(&[g[0], g[1], g[2], g[3], &format!("{c} =3")]);
    no(&[g[0], g[1], g[2], g[3], &format!("{c} =2")]);
}

#[test]
fn zeros_on_the_path_are_refused() {
    for (f, r) in [("f(z)= sin z", " pi"), ("f(z)=z cos z", "((pi)/(2))"), ("f(z)=e^(z)-1", "2 pi"), ("f(z)=1- cos z", "2 pi")] {
        error(&[f, &format!("{INDEX}{r}{SLOPE}")], "経路の上に特異点");
        error(&[f, &format!("{INDEX}{r}{SLOPE} =1")], "経路の上に特異点");
    }
}

/// 分母が多項式でない積分: 1/(1−cos z) は偶関数なので 0、z/(1−cos z) = 2/z + …、1/(e^z−1−z) = 2/z² − 2/(3z) + …
#[test]
fn residues_at_double_zeros() {
    let row = |f: &str| format!("@intset((z),abs(z)=1; {{d_z}})(({f}))");
    yes(&[&format!("{}=0", row("(1)/(1- cos z)"))]);
    yes(&[&format!("{}=4 pi i", row("(z)/(1- cos z)"))]);
    no(&[&format!("{}=2 pi i", row("(z)/(1- cos z)"))]);
    value(&[&row("(1)/(e^(z)-1-z)")], "-\\frac{4\\pi}{3}i");
}

#[test]
fn factored_by_a_power() {
    let f = "f(z)= sin z-z";
    yes(&[f, "f(z)=z^(3)g(z), g(0)≠0"]);
    no(&[f, "f(z)=z^(2)g(z), g(0)≠0"]);
    no(&[f, "f(z)=z^(4)g(z)∧g(0)≠0"]);
    yes(&["f(z)=z sin z", "@exists(g) f(z)=z^(2)g(z)∧g(0)≠0"]);
    no(&["f(z)=z sin z", "@exists(g) f(z)=zg(z)∧g(0)≠0"]);
    yes(&["f(z)=(z-2)^(2) cos z", "f(z)=(z-2)^(2)g(z)∧g(2)≠0"]);
    yes(&["f(z)=z sin z", "@forall(z∈ℂ) (f(z)=z^(2)g(z))∧g(0)≠0"]);
    // g を決めた行があれば、その g（除去可能特異点は埋める）
    yes(&["f(z)=z sin z", "g(z)=(( sin z)/(z))", "f(z)=z^(2)g(z)∧g(0)≠0"]);
    no(&["f(z)=z sin z", "g(z)=(( sin z)/(z))", "f(z)=z^(3)g(z)∧g(0)≠0"]);
    // 0 でない最初の微分係数
    yes(&["f(z)=e^(z)-1-z", "min ⦃k∣(k∈ℕ)∧(f^((k))(0)≠0)⦄ =2"]);
    no(&["f(z)=e^(z)-1-z", "min ⦃k∣(k∈ℕ)∧(f^((k))(0)≠0)⦄ =3"]);
    // cos は f(0) ≠ 0 だが、番号は 1 から
    yes(&["f(z)= cos z", "min ⦃k∣(k∈ℕ)∧(f^((k))(0)≠0)⦄ =2"]);
}

// ---------------------------------------------------------------- 動ける向き

#[test]
fn directions_that_keep_the_value() {
    let (f, p) = ("F(z,w)=z^(2)+w^(2)-1", "p=(1,0)");
    let v = "⦃v∣(v∈ℂ^(2))∧(dF_(p)(v)=0)⦄";
    yes(&[f, p, &format!("{v} = @span((0,1))")]);
    yes(&[f, p, &format!("{v} = {{scalars}} (ℂ) @span((0,1))")]);
    no(&[f, p, &format!("{v} = {{scalars}} (ℂ) @span((1,0))")]);
    yes(&[f, "@ker dF_((1,0))= {scalars} (ℂ) @span((0,1))"]);
    // ∇F(p)·v・DF(p)v・次元
    yes(&[f, p, "⦃v∣(v∈ℂ^(2))∧(@grad F(p)*v=0)⦄ = @span((0,1))"]);
    yes(&[f, p, "⦃v∣(v∈ℂ^(2))∧(DF(p)v=0)⦄ = @span((0,1))"]);
    yes(&[f, p, "@dim {scalars} (ℂ) @ker dF_(p)=1"]);
    no(&[f, p, "@dim {scalars} (ℂ) @ker dF_(p)=2"]);
    let t = said(&[f, p, v]);
    assert!(t.contains("span_ℂ{(0, 1)}") && t.contains("複素 1 次元"), "{t}");
    // 特異点では、全部の向き
    yes(&["F(z,w)=zw", "p=(0,0)", &format!("{v} =ℂ^(2)")]);
    no(&["F(z,w)=zw", "p=(1,0)", &format!("{v} =ℂ^(2)")]);
    assert!(said(&["F(z,w)=zw", "p=(0,0)", v]).contains("全部の向き"));
    // ほかの曲線・3 変数・指数関数
    yes(&["F(z,w)=w^(2)-z^(3)", "p=(1,1)", "@ker dF_(p)= @span((2,3))"]);
    no(&["F(z,w)=w^(2)-z^(3)", "p=(1,1)", "@ker dF_(p)= @span((3,2))"]);
    yes(&["F(z,w)=z^(2)+iw", p, "@ker dF_(p)= {scalars} (ℂ) @span((1,2i))"]);
    yes(&["F(z,w)=e^(z)-w", "p=(0,1)", &format!("{v} = @span((1,1))")]);
    // 値が組の写像
    yes(&["F(z,w)=(z^(2),w)", "p=(0,0)", "@ker dF_(p)= @span((1,0))"]);
    yes(&["F(z,w)=(z^(2),w)", "p=(1,0)", "@ker dF_(p)=((0,0))"]);
    no(&["F(z,w)=(z^(2),w)", "p=(0,0)", "@ker dF_(p)=((0,0))"]);
    let g = ["G(z,w,u)=zwu-1", "p=(1,1,1)"];
    yes(&[g[0], g[1], "⦃v∣(v∈ℂ^(3))∧(dG_(p)(v)=0)⦄ = @span((1,-1,0),(0,1,-1))"]);
    no(&[g[0], g[1], "⦃v∣(v∈ℂ^(3))∧(dG_(p)(v)=0)⦄ = @span((1,-1,0))"]);
}

#[test]
fn complex_subspaces() {
    let v = ["F(z,w)=z^(2)+w^(2)-1", "p=(1,0)", "V= ⦃v∣(v∈ℂ^(2))∧(dF_(p)(v)=0)⦄"];
    yes(&[v[0], v[1], v[2], "@forall(v∈V) iv∈V"]);
    yes(&[v[0], v[1], v[2], "V は ℂ^(2) の部分空間"]);
    // 実数の係数で張る集合は、i 倍で閉じていないことがある
    no(&["W= {scalars} (ℝ) @span((1,0),(0,1))", "@forall(v∈W) iv∈W"]);
    yes(&["W= {scalars} (ℝ) @span((1,0),(i,0))", "@forall(v∈W) iv∈W"]);
    yes(&["W= {scalars} (ℂ) @span((1,i))", "@forall(v∈W) iv∈W"]);
    no(&["W= {scalars} (ℝ) @span((1,0))", "W は ℂ^(2) の部分空間"]);
}

/// 実数の文字の写像の核は、今までどおり実数の直線
#[test]
fn real_kernel_right() {
    assert!(said(&["f(x,y)=x^(2)+y^(2)", "p=(1,0)", "@ker df_(p)"]).starts_with("ker A = span{(0, 1)}"));
}

#[test]
fn the_farthest_direction() {
    let rows = ["phi (u,v)=(2u,v)", "p=(1,0)"];
    let max = "@max(v; abs(v)=1) abs(D phi (p)v)";
    yes(&[rows[0], rows[1], &format!("{max}=2")]);
    no(&[rows[0], rows[1], &format!("{max}=1")]);
    assert!(said(&[rows[0], rows[1], max]).contains("v = ±(1, 0)"));
    assert!(said(&[rows[0], rows[1], "{argmax}_(abs(v)=1) abs(D phi (p)v)"]).contains("±(1, 0)"));
    // 固有値 3, −1 の行列。前は、数値で探した最大値と比べて「偽」と答えていた
    yes(&["M= ⟦1,2;2,1⟧", "@max(v; abs(v)=1) abs(Mv)=3"]);
    no(&["M= ⟦1,2;2,1⟧", "@max(v; abs(v)=1) abs(Mv)=2"]);
    // 値だけの行は文を変えず（単位円と像の図を選べる）、厳密な値を注に
    assert!(said(&["A= ⟦1,2,0;2,1,0;0,0,1⟧", "@max(v; abs(v)=1) abs(Av)"]).contains("平方根 3 です"));
    // 最小（前は「偽」）と、範囲・上限で書いた形
    yes(&["M= ⟦1,2;2,1⟧", "@min(v; abs(v)=1) abs(Mv)=1"]);
    no(&["M= ⟦1,2;2,1⟧", "@min(v; abs(v)=1) abs(Mv)=0"]);
    yes(&["M= ⟦1,2;2,1⟧", "@sup(v; abs(v)=1) abs(Mv)=3"]);
    yes(&["M= ⟦1,2;2,1⟧", "@max(v; v∈[-∞,∞]×[-∞,∞], abs(v)=1) abs(Mv)=3"]);
    // 長さ 2 の向き（前は「偽」）・横長の行列
    yes(&["A= ⟦2,0;0,1⟧", "@max(v; abs(v)=2) abs(Av)=4"]);
    no(&["A= ⟦2,0;0,1⟧", "@min(v; abs(v)<=1) abs(Av)=1"]);
    yes(&["A= ⟦1,0,2;0,3,0⟧", "@min(v; abs(v)=1) abs(Av)=0"]);
    // 複素数の成分があれば、向きも複素数から: |v₁ + iv₂| ≤ √2
    value(&["M= ⟦1,i⟧", "@max(v; abs(v)=1) abs(Mv)"], "\\sqrt{2}");
    assert!(said(&["M= ⟦3,0;0,3⟧", "{argmax}_(abs(v)=1) abs(Mv)"]).contains("どの単位ベクトルでも"));
}

// ---------------------------------------------------------------- 見かけの交差

const EXISTS: &str = "@exists(s∈[0,2 pi)) @exists(t∈[0,2 pi)) s≠t∧";

#[test]
fn a_projection_makes_apparent_crossings() {
    let c = "{gamma} (t)=(e^(it),e^(2it))";
    no(&[c, &format!("{EXISTS} {{gamma}} (s)= {{gamma}} (t)")]);
    let q = "p(z,w)=( Re z, Re w, Im w)";
    let t = said(&[c, q, &format!("{EXISTS}p( {{gamma}} (s))=p( {{gamma}} (t))")]);
    assert!(t.starts_with("成り立つ（真）") && t.contains("t = π/2 と t = 3π/2（元の点の距離 2。見かけの交差）"), "{t}");
    let t = said(&[c, q, &format!("{EXISTS}(p ∘ {{gamma}} )(s)=(p ∘ {{gamma}} )(t)")]);
    assert!(t.contains("見かけの交差"), "{t}");
    // 落とす座標を替えると、重ならない
    no(&[c, "p(z,w)=( Re z, Im z, Re w)", &format!("{EXISTS}p( {{gamma}} (s))=p( {{gamma}} (t))")]);
    // 実 4 つの成分で書いても同じ
    let r = "c(t)=( cos t, sin t, cos 2t, sin 2t)";
    no(&[r, &format!("{EXISTS}c(s)=c(t)")]);
    yes(&[r, "q(x,y,z,w)=(x,z,w)", &format!("{EXISTS}q(c(s))=q(c(t))")]);
    no(&[r, "q(x,y,z,w)=(x,y,z)", &format!("{EXISTS}q(c(s))=q(c(t))")]);
    // e^{3it}: Re z を落とすと 2 組、距離は √3
    let t = said(&["⦃(e^(it),e^(3it))∣t∈[0,2 pi ]⦄"]);
    assert!(t.contains("Re z を落とすと、t = π/6 と t = 5π/6（元の点の距離 √3。見かけの交差）"), "{t}");
}

#[test]
fn curves_that_really_cross() {
    // ∞ の字・リサージュ図形・内側に輪のある蝸牛線
    yes(&["c(t)=( sin t, sin 2t)", &format!("{EXISTS}c(s)=c(t)")]);
    no(&["c(t)=( sin t, sin 2t)", "@forall(s∈[0,2 pi)) @forall(t∈[0,2 pi)) c(s)=c(t)⇒s=t"]);
    assert!(said(&["c(t)=( cos 3t, sin 5t)", &format!("{EXISTS}c(s)=c(t)")]).contains("22 組"));
    let t = said(&["c(t)=((1+2 cos t) cos t,(1+2 cos t) sin t)", &format!("{EXISTS}c(s)=c(t)")]);
    assert!(t.contains("s = 2π/3、t = 4π/3"), "{t}");
    // 2 周する曲線は、組が動く
    let t = said(&["c(t)=(e^(2it),e^(4it))", &format!("{EXISTS}c(s)=c(t)")]);
    assert!(t.starts_with("成り立つ（真）") && t.contains("s − t = π"), "{t}");
    no(&["c(t)=(e^(2it),e^(3it))", &format!("{EXISTS}c(s)=c(t)")]);
    // e^{it} + 2e^{−2it} は t = arccos(1/4) などの 3 か所。尖点のある星芒形・三尖点の曲線は重ならない
    let t = said(&["c(t)=( cos t+2 cos 2t, sin t-2 sin 2t)", &format!("{EXISTS}c(s)=c(t)")]);
    assert!(t.contains("3 組") && t.contains("arccos"), "{t}");
    no(&["c(t)=(3 cos t+ cos 3t,3 sin t- sin 3t)", &format!("{EXISTS}c(s)=c(t)")]);
    no(&["c(t)=(2 cos t+ cos 2t,2 sin t- sin 2t)", &format!("{EXISTS}c(s)=c(t)")]);
    // 三つ葉結び目と、上から見た図
    let (x, y) = ("(2+ cos 3t) cos 2t", "(2+ cos 3t) sin 2t");
    no(&[&format!("c(t)=({x},{y}, sin 3t)"), &format!("{EXISTS}c(s)=c(t)")]);
    yes(&[&format!("c(t)=({x},{y})"), &format!("{EXISTS}c(s)=c(t)")]);
}

/// 範囲の端: [0, 2π] では 0 と 2π が同じ点
#[test]
fn ends_of_the_range() {
    let c = "c(t)=( cos t, sin t)";
    no(&[c, &format!("{EXISTS}c(s)=c(t)")]);
    yes(&[c, "@exists(s,0,2 pi) @exists(t,0,2 pi) s≠t∧c(s)=c(t)"]);
    yes(&[c, "c は [0,2 pi ) で単射"]);
    no(&[c, "c は [0,2 pi ] で単射"]);
    yes(&["c(t)=( cos t, cos 2t)", "c は [0, pi ] で単射"]);
    no(&["c(t)=( cos t, cos 2t)", "c は [0,2 pi ) で単射"]);
    // π を少し超えた範囲では、π の両側の 2 点（s + t = 2π）が重なる
    yes(&["c(t)=( cos t, cos 2t)", "c は [0,3] で単射"]);
    no(&["c(t)=( cos t, cos 2t)", "c は [0,3.15] で単射"]);
    // 2 周する円: 差が π の組
    yes(&["c(t)=( cos 2t, sin 2t)", "c は [0, pi ) で単射"]);
    no(&["c(t)=( cos 2t, sin 2t)", "c は [0, pi ] で単射"]);
    yes(&["c(t)=( cos 2t, sin 2t)", "c は [1,4] で単射"]);
    no(&["c(t)=( cos 2t, sin 2t)", "c は [1,4.2] で単射"]);
    // 半分の速さの角
    yes(&["c(t)=( cos ((t)/(2)), sin ((t)/(2)))", "c は [0,2 pi ) で単射"]);
    yes(&["c(t)=( cos ((t)/(2)), sin t)", "@exists(s∈[0,4 pi)) @exists(t∈[0,4 pi)) s≠t∧c(s)=c(t)"]);
}

/// 前は、名前 γ をガンマ関数と読んで、Γ(1) = Γ(2) を反例にしていた
#[test]
fn greek_names_are_not_functions() {
    yes(&["{gamma} (t)=(e^(it),e^(2it))", "{gamma} は [0,2 pi ) で単射"]);
    no(&["{gamma} (t)=( cos t, sin 2t)", "{gamma} は [0,2 pi ) で単射"]);
    yes(&["{gamma} (t)=t^(3)", "{gamma} は単射"]);
    no(&["{gamma} (t)=t^(2)", "{gamma} は単射"]);
}

/// 多項式の曲線は、今までの道
#[test]
fn polynomial_curves_right() {
    yes(&["c(t)=(t^(2)-1,t(t^(2)-1))", "@exists(s) @exists(t) s≠t∧c(s)=c(t)"]);
    no(&["c(t)=(t^(2)-1,t(t^(2)-1),t)", "@exists(s) @exists(t) s≠t∧c(s)=c(t)"]);
}

/// 同じ主張の、ほかの書き方
#[test]
fn other_ways_to_write_the_crossing() {
    let c = "c(t)=( sin t, sin 2t)";
    let d = "c(t)=(e^(it),e^(2it))";
    // ∃ s ≠ t ∈ [0, 2π)（latexToText の文）・範囲を条件に書いた形
    yes(&[c, "@exists(s∈ℝ∖⦃t∈[0,2 pi )⦄) c(s)=c(t)"]);
    no(&[d, "@exists(s∈ℝ∖⦃t∈[0,2 pi )⦄) c(s)=c(t)"]);
    yes(&[c, "@exists(s) @exists(t) 0<=s<t<2 pi ∧c(s)=c(t)"]);
    no(&[d, "@exists(s) @exists(t) 0<=s<t<2 pi ∧c(s)=c(t)"]);
    no(&[c, "@forall(s∈[0,2 pi)) @forall(t∈[0,2 pi)) s≠t⇒c(s)≠c(t)"]);
    // 重なる組の集合: (0, π) と (π, 0)
    let set = "⦃(s,t)∣((s,t)∈[0,2 pi )×[0,2 pi ))∧(s≠t,c(s)=c(t))⦄";
    let t = said(&[c, set]);
    assert!(t.contains("解は 2 点"), "{t}");
    let t = said(&[c, &set.replace("s≠t", "s<t")]);
    assert!(t.contains("解は 1 点"), "{t}");
}

// ---------------------------------------------------------------- 管

fn tube(rows: &[&str], settings: &str) -> Said {
    look(rows, 4, settings).unwrap_or_else(|e| panic!("{rows:?}: {e}"))
}

#[test]
fn tubes_are_coloured_by_the_argument() {
    for f in ["F(z,w)=z^(2)+w^(2)-1", "F(z,w)=zw-1", "F(z,w)=w-z^(2)"] {
        for sign in ["=", "<="] {
            let l = tube(&[f, "$varepsilon=0.3", &format!("⦃(z,w)∣((z,w)∈ℂ^(2))∧(abs(F(z,w)){sign} {{varepsilon}})⦄")], "");
            assert!(l.kind.starts_with("零点の集合のまわりの管"), "{f}: {}", l.kind);
            // 塗るのは、偏角の値の付いた面だけ（F = 0 は網）
            assert_eq!(l.layers.len(), 1);
            assert!(l.layers[0].0 == l.layers[0].1 && l.layers[0].1 > 0);
            assert_eq!(l.notes.len(), 5, "{:?}", l.notes);
        }
    }
    // dF = 0 の点での値
    let l = tube(&["⦃(z,w)∣((z,w)∈ℂ^(2))∧(abs(zw-1)=0.3)⦄"], "");
    assert!(l.notes.iter().any(|n| n.contains("(0, 0) で F = −1")), "{:?}", l.notes);
}

/// ε を動かしても、注の数は同じ。ε = 0 は F = 0、負なら空、小さすぎれば誤差を言う
#[test]
fn tubes_at_the_ends_of_the_slider() {
    let row = "⦃(z,w)∣((z,w)∈ℂ^(2))∧(abs(zw-1)= {varepsilon})⦄";
    let at = |e: &str| tube(&[&format!("$varepsilon={e}"), row], "");
    for e in ["0.5", "0.01", "0.0005", "0", "-1"] {
        assert_eq!(at(e).notes.len(), 5, "{e}: {:?}", at(e).notes);
    }
    assert!(at("0").notes[0].contains("F = 0 の面そのもの") && at("0").layers.len() == 1);
    assert!(at("-1").notes[0].contains("空集合") && at("-1").layers.is_empty());
    assert!(at("0.0005").notes.iter().any(|n| n.contains("見分けられません")), "{:?}", at("0.0005").notes);
    assert!(!at("0.5").notes.iter().any(|n| n.contains("見分けられません")));
}

/// 太さの決まらない所だけを調べ直す
#[test]
fn only_the_loose_parts_are_refined() {
    let rows = ["F(z,w)=z^(2)+w^(2)-1", "⦃(z,w)∣((z,w)∈ℂ^(2))∧(abs(F(z,w))=0.01)⦄"];
    let (a, b) = (tube(&rows, ""), tube(&rows, "czf=true"));
    assert!(a.notes[4].contains("枚あります"), "{:?}", a.notes);
    assert!(b.notes[4].contains("だけを 2 倍の細かさにし"), "{:?}", b.notes);
    // 増えるのは、その三角形の分（1 枚が 4 枚に）だけ
    let n: usize = a.notes[4].split(" 枚").next().unwrap().rsplit(' ').next().unwrap().parse().unwrap();
    assert_eq!(b.layers[0].1 - a.layers[0].1, 9 * n);
}

/// ε → 0 で零点の集合: ⋂ は ε を実数として読む（前は番号 1, 2, … と読んで、(0, 0) が入ると答えていた）
#[test]
fn tubes_shrink_to_the_zero_set() {
    let tube = "@bigcap({varepsilon}; {varepsilon} >0) ⦃(z,w)∣((z,w)∈ℂ^(2))∧(abs(zw-1)<= {varepsilon})⦄";
    let wrong = |t: String| t.starts_with("成り立たない（偽）");
    assert!(!wrong(said(&[&format!("{tube} = ⦃(z,w)∣((z,w)∈ℂ^(2))∧(zw-1=0)⦄")])));
    // 番号の ⋂ も、点の成分は複素数のまま（前は (i, −i) が左に無いと答えていた）
    assert!(!wrong(said(&["@bigcap(n;n>=1) ⦃(z,w)∣((z,w)∈ℂ^(2))∧(abs(zw-1)<=1/n)⦄ = ⦃(z,w)∣((z,w)∈ℂ^(2))∧(zw=1)⦄"])));
    yes(&["@bigcap({varepsilon}; {varepsilon} >0) ⦃z∣(z∈ℂ)∧(abs(z-1)<= {varepsilon})⦄ = ⦃1⦄"]);
    assert!(!said(&[&format!("(0,0)∈{tube}")]).starts_with("成り立つ"));
    let disc = "@bigcap({varepsilon}; {varepsilon} >0) ⦃(x,y)∣x^(2)+y^(2)<= {varepsilon} ⦄";
    assert!(!wrong(said(&[&format!("{disc} = ⦃(0,0)⦄")])));
    assert!(!said(&[&format!("(0.5,0)∈{disc}")]).starts_with("成り立つ"));
    // 包含は、式で
    let set = |e: &str| format!("⦃(z,w)∣((z,w)∈ℂ^(2))∧(abs(zw-1)<={e})⦄");
    yes(&[&format!("{} ⊂ {}", set("0.3"), set("0.5"))]);
    no(&[&format!("{} ⊂ {}", set("0.5"), set("0.3"))]);
}

/// F = 0 の行では、見せ方として選ぶ。絶対値の和などの行は、管と読まない
#[test]
fn tubes_are_chosen_for_equations() {
    let l = tube(&["⦃(z,w)∣((z,w)∈ℂ^(2))∧(zw-1=0)⦄"], "cz=tube\ncze=0.2");
    assert!(l.notes[0].contains("|F| = 0.2"), "{:?}", l.notes);
    // |F|² = ε² も同じ管
    let l = tube(&["⦃(z,w)∣((z,w)∈ℂ^(2))∧(abs(zw-1)^(2)=0.09)⦄"], "");
    assert!(l.notes[0].contains("|F| = 0.3"), "{:?}", l.notes);
    let l = tube(&["⦃(z,w)∣((z,w)∈ℂ^(2))∧(abs(zw-1)=0.3)⦄"], "cz=plain");
    assert!(!l.kind.contains("管"), "{}", l.kind);
    let l = tube(&["⦃(z,w)∣((z,w)∈ℂ^(2))∧(abs(z)^(2)+abs(w)^(2)=1)⦄"], "");
    assert!(!l.kind.contains("管"), "{}", l.kind);
}

/// 書きかけの行・括弧の種類の違う行で止まらない
#[test]
fn broken_rows_do_not_stop() {
    for row in [
        "@forall⦃n∈ℕ⦄ n>0", "@forall⟦n∈ℕ⟧ n>0", "@exists⦃e,(1 2)⦄ x^2=1/9", "@exists(", "@forall(s", "@exists(s∈", "@exists(s∈[0,1)) @exists(t∈", "{argmax}_⦃v⦄ abs(v)",
        "{argmax}_", "@max(", "@max(v;", "@max(v; abs(v)=1) abs(", "{ord}_", "{ord}_(", "{ord}_(z=", "{ord}_(z=0)", "{ord}_0", "{mult}_(⦃)f", "min ⦃k∣", "min ⦃k∣k⦄", "@ker d", "@ker dF_", "@dim", "@dim @ker dF_(",
        "⦃v∣⦄ = dF", "⦃(s,t)∣⦄", "⦃(e^(it),e^(2it))∣t∈⦄", "⦃(e^(it),e^(2it))∣t∈[⦄", "は単射", "c は で単射", "V は ℂ^ の部分空間", "abs(⦃)=1", "⦃(z,w)∣((z,w)∈ℂ^(2))∧(abs()=1)⦄", "@intset((f),;{d_f})(", "@exists(s∈ℝ∖⦃", "@exists(s∈ℝ∖⦃t∈⦄)",
    ] {
        said(&["F(z,w)=zw", "c(t)=( cos t, sin t)", "f(z)=z", row]);
        let _ = look(&["F(z,w)=zw", row], 4, "");
    }
}
