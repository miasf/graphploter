//! 値がベクトル・行列の積分と、積の積分（文書 41 の CG6）。答えは手で計算したもの。
//! 真の例と偽の例（符号・係数・順を 1 つ変えたもの）を同じ数だけ置く。計算は `core/src/expand/parts.rs`・`core/src/views/product_integral.rs`・`core/src/views/matrix_claims.rs`

use graph_core::equation::Space;
use graph_core::eval::Params;
use graph_core::exact::{self, Outcome};
use graph_core::views::Look;

fn read(row: &str) -> (&str, Params) {
    let mut params = Params::new();
    let Some((head, tail)) = row.strip_prefix('[').and_then(|l| l.split_once(']')).filter(|(h, _)| h.contains('=')) else { return (row, params) };
    for p in head.split(',') {
        let (n, v) = p.split_once('=').expect("[t=2] の形で");
        params.insert(n.into(), num_complex::Complex64::new(v.parse().expect("数"), 0.0));
    }
    (tail, params)
}

/// `;;` で区切った行の最後を、前の行を定義として見た結果。頭の `[t=2]` はスライダー
fn look(row: &str) -> Result<Look, String> {
    let (src, params) = read(row);
    graph_core::mesh::set_fixed_timing(true);
    let rows: Vec<&str> = src.split(";;").collect();
    let mut own = [rows[rows.len() - 1].trim().to_string()];
    let _d = graph_core::generic::install(&rows.join("\n"), &mut own, &params).unwrap_or_else(|e| panic!("{row}: {e}"));
    graph_core::views::look(&own[0], &params, &Space::standard(), [-10.0, 10.0, -10.0, 10.0, -10.0, 10.0], true, "")
}

fn kind(row: &str) -> String {
    let said = |l: Look| match &l.plot {
        graph_core::equation::Plot::Scene(s) => format!("{}。{}", l.kind, s.notes.join("。")),
        _ => l.kind,
    };
    look(row).map_or_else(|e| format!("誤り: {e}"), said)
}

fn says(row: &str, words: &[&str]) {
    let k = kind(row);
    for w in words {
        assert!(k.contains(w), "{row}\n  「{k}」\n  （「{w}」と言うはず）");
    }
}

fn yes(row: &str) {
    says(row, &["成り立つ（真）"]);
}

fn no(row: &str) {
    says(row, &["成り立たない（偽）"]);
}

/// 値（成分）
fn values(row: &str) -> Result<Vec<f64>, String> {
    let (src, params) = read(row);
    let rows: Vec<&str> = src.split(";;").collect();
    let _d = graph_core::expand::install(graph_core::expand::Defs::parse(&rows[..rows.len() - 1].join("\n"), &params));
    let e = graph_core::parser::parse_with(rows[rows.len() - 1].trim(), &graph_core::expand::names()).map_err(|e| e.to_string())?;
    let items = match graph_core::expand::matrix_value(&e, &params)? {
        Some((_, _, items)) => items,
        None => vec![graph_core::expand::expand(&e, &params)?],
    };
    graph_core::expand::numbers(&items, &params).ok_or_else(|| format!("数にならない: {items:?}"))
}

fn close(row: &str, want: &[f64], tol: f64) {
    let got = values(row).unwrap_or_else(|e| panic!("{row}: {e}"));
    assert!(got.len() == want.len() && got.iter().zip(want).all(|(a, b)| (a - b).abs() <= tol), "{row}\n  {got:?}\n→ {want:?}");
}

/// 厳密値の欄の LaTeX
fn exact_of(row: &str) -> (Outcome, String) {
    let (src, params) = read(row);
    let rows: Vec<&str> = src.split(";;").collect();
    let _d = graph_core::expand::install(graph_core::expand::Defs::parse(&rows[..rows.len() - 1].join("\n"), &params));
    let r = exact::evaluate(rows[rows.len() - 1].trim(), &params);
    (r.outcome, r.latex)
}

fn written(row: &str, want: &str) {
    let (o, latex) = exact_of(row);
    assert_eq!(latex, want, "{row}: {o:?}");
}

/// 開発用: 行の答えを並べる（`LM_PROBE=文のファイル`）
#[test]
#[ignore = "開発用の一覧"]
fn probe() {
    let Ok(path) = std::env::var("LM_PROBE") else { return };
    for line in std::fs::read_to_string(path).expect("文のファイル").lines().map(str::trim).filter(|l| !l.is_empty() && !l.starts_with('#')) {
        let start = std::time::Instant::now();
        println!("■ {line}\n  {} [{} ms]\n  厳密: {}", kind(line), start.elapsed().as_millis(), exact_of(line).1);
    }
}

// ---------------------------------------------------------------- 成分ごとの積分

const NIL: &str = "A=⟦0,1;0,0⟧;;";
const TURN: &str = "A=⟦0,1;-1,0⟧;;";

#[test]
fn integrals_of_vectors_and_matrices() {
    written(&format!("{NIL}@int(s,0,1)(e^(sA))"), r"\begin{pmatrix}1 & \frac{1}{2}\\0 & 1\end{pmatrix}");
    written("@int(s,0,1)(⟦s,1;s^2,2s⟧)", r"\begin{pmatrix}\frac{1}{2} & 1\\\frac{1}{3} & 1\end{pmatrix}");
    close("@int(s,0,1)(⟦s,1;s^2,2s⟧)", &[0.5, 1.0, 1.0 / 3.0, 1.0], 1e-14);
    close("@int(s,0,1)((s,s^2,1))", &[0.5, 1.0 / 3.0, 1.0], 1e-14);
    close("{gamma}(t)=(cos(t),sin(t),t);;@int(t,0,pi)({gamma}(t))", &[0.0, 2.0, std::f64::consts::PI.powi(2) / 2.0], 1e-13);
    close("@int(s,0,1)(@diff(s) ⟦s^2,s;1,s^3⟧)", &[1.0, 1.0, 0.0, 1.0], 1e-13);
    // 1 周期: cos² は π、sin は 0
    close("@int(t,0,2pi)((cos(t)^2,sin(t)))", &[std::f64::consts::PI, 0.0], 1e-13);
    // 端がスライダー・逆向き・4 成分・3 × 2
    close("[b=2]@int(s,b,0)((s,1))", &[-2.0, -2.0], 1e-14);
    close("@int(s,0,1)((s,s^2,s^3,s^4))", &[0.5, 1.0 / 3.0, 0.25, 0.2], 1e-14);
    close("@int(u,-1,1)(⟦u,1;u^2,0;3,u^3⟧)", &[0.0, 2.0, 2.0 / 3.0, 0.0, 6.0, 0.0], 1e-14);
    // 広義積分・関数に入れたもの
    close("@int(s,0,∞)((e^(-s),e^(-2s)))", &[1.0, 0.5], 1e-10);
    close("A=⟦1,0;0,2⟧;;F(t)=@int(s,0,t)(e^(sA));;F(1)", &[1f64.exp() - 1.0, 0.0, 0.0, (2f64.exp() - 1.0) / 2.0], 1e-12);
    // 平面の範囲（重心の分子）と、線分の範囲
    close("@intset((x,y),x>=0,y>=0,x+y<=1)((x,y,1))", &[1.0 / 6.0, 1.0 / 6.0, 0.5], 1e-9);
    close("@intset(s,0<=s<=1; {d_s})((s,s^2))", &[0.5, 1.0 / 3.0], 1e-12);
}

#[test]
fn numbers_made_from_vectors_are_unchanged() {
    close("@int(s,0,1)((s,s^2)*(1,3))", &[1.5], 1e-13);
    close("v(t)=(3,4t);;@int(t,0,1)(abs(v(t))^2)", &[9.0 + 16.0 / 3.0], 1e-12);
    says("@int(s,0,1)(s)=1/2", &["成り立つ（真）"]);
}

#[test]
fn indefinite_integrals() {
    written("@int(s)((s,cos(s)))", r"\left(\frac{s^{2}}{2},\sin s\right)");
    written("@int(s)(⟦2s,1;0,e^s⟧)", r"\begin{pmatrix}s^{2} & s\\0 & e^{s}\end{pmatrix}");
}

#[test]
fn a_component_without_a_value_is_named() {
    says("@int(s,0,∞)((e^(-s),1))", &["第 2 成分", "+∞"]);
    says("@int(s,0,∞)(⟦e^(-s),0;0-s,e^(-s)⟧)", &["(2, 1) 成分", "−∞"]);
    says("@int(s,0,1)((1/s,1))", &["第 1 成分"]);
    // 固有値 1 と −2: 実部が全部負でない
    says("A=⟦0,1;2,-1⟧;;@int(s,0,∞)(e^(sA))", &["固有値の実部がすべて負のときだけ", "1"]);
    assert!(matches!(exact_of("@int(s,0,∞)((e^(-s),1))").0, Outcome::NotExist(w) if w.contains("第 2 成分")));
}

// ---------------------------------------------------------------- ∫e^{sA}

#[test]
fn exponentials_with_letters() {
    for (a, i) in [(NIL, "I"), (TURN, "I"), ("A=⟦2,1;0,2⟧;;", "I"), ("A=⟦1,2;3,4⟧;;", "I"), ("A=⟦0,1,0;0,0,1;0,0,0⟧;;", "I")] {
        yes(&format!("{a}A @int(s,0,t)(e^(sA))=e^(tA)-{i}"));
        no(&format!("{a}A @int(s,0,t)(e^(sA))=e^(tA)+{i}"));
        yes(&format!("{a}@diff(t) @int(s,0,t)(e^(sA))=e^(tA)"));
        no(&format!("{a}@diff(t) @int(s,0,t)(e^(sA))=Ae^(tA)"));
    }
    // 名前・文字を変える
    yes("M=⟦0,2;-2,0⟧;;M @int(r,0,u)(e^(rM))=e^(uM)-I");
    no("M=⟦0,2;-2,0⟧;;@int(r,0,u)(e^(rM))=e^(uM)-I");
    // 文字がスライダーでも
    yes(&format!("[t=0.5]{TURN}A @int(s,0,t)(e^(sA))=e^(tA)-I"));
    no(&format!("[t=0.5]{TURN}@int(s,0,t)(e^(sA))=e^(tA)-I"));
}

#[test]
fn laplace_at_zero_is_minus_the_inverse() {
    yes("A=⟦0,1;-2,-3⟧;;@int(s,0,∞)(e^(sA))=-A^(-1)");
    no("A=⟦0,1;-2,-3⟧;;@int(s,0,∞)(e^(sA))=A^(-1)");
    yes("A=⟦-1,1;-1,-1⟧;;@int(s,0,∞)(e^(sA))=-A^(-1)");
    no("A=⟦-1,1;-1,-1⟧;;@int(s,0,∞)(e^(sA))=-2A^(-1)");
}

#[test]
fn equations_with_letters() {
    yes("A(s)=⟦0,-s;s,0⟧;;A(s)A(t)=A(t)A(s)");
    no("A(s)=⟦0,1;s,0⟧;;A(s)A(t)=A(t)A(s)");
    yes(&format!("{TURN}e^(sA)e^(tA)=e^((s+t)A)"));
    no(&format!("{TURN}e^(sA)e^(tA)=e^((s-t)A)"));
    yes("A=⟦1,2;3,4⟧;;e^(sA)e^(tA)=e^((s+t)A)");
    no("A=⟦1,2;3,4⟧;;e^(sA)e^(tA)=e^(stA)");
    // ベクトルの等式
    yes("@int(s,0,t)((cos(s),sin(s)))=(sin(t),1-cos(t))");
    no("@int(s,0,t)((cos(s),sin(s)))=(sin(t),1+cos(t))");
    // 文字が負の数だと違う等式を、正の数だけ見て「真」と言わない
    yes("@int(s,1,t)((1/s,1))=(ln(t),t-1)");
    no("@int(s,1,t)((1/s,1))=(ln(t),t+1)");
    no("@int(s,0,t)((abs(s),1))=(t^2/2,t)");
    // |s| の原始関数 s|s|/2 が見つかるので、前は「決められません」だったこの等式も決まる
    yes("@int(s,0,t)((abs(s),1))=(t abs(t)/2,t)");
    no("(@prodint(s,0,t)(1+abs(s) {dstep}))=e^(t^2/2)");
    yes("@int(s,0,1)((s,s^2))=(1/2,1/3)");
    no("@int(s,0,1)((s,s^2))=(1/2,1/4)");
}

// ---------------------------------------------------------------- 積の積分

const AIRY: &str = "A(s)=⟦0,1;s,0⟧;;";
/// $y''=sy$ の 2 つの解のべき級数を手で足した、$Y(1)$
const AIRY_ONE: [f64; 4] = [1.172_299_970_7, 1.085_339_648_8, 0.534_034_8, 1.347_444_5];

fn prod(a: &str, b: &str, body: &str) -> String {
    format!("(@prodint(s,{a},{b})({body}))")
}

#[test]
fn ordered_products() {
    let airy = prod("0", "1", "I+A(s) {dstep}");
    close(&format!("{AIRY}{airy}"), &AIRY_ONE, 2e-7);
    // 書き方: e^{A ds}・P exp ∫・順と符号を変えた中身
    for way in ["(@prodint(s,0,1)(exp(A(s) {dstep})))", "(@pexp(s,0,1)(A(s)))", "(@prodint(s,0,1)(A(s) {dstep}+I))", "(@prodint(s,0,1)(I-(-A(s)) {dstep}))"] {
        close(&format!("{AIRY}{way}"), &AIRY_ONE, 2e-7);
    }
    // 定義の行（番号の大きい方＝後の時刻が左）
    close(&format!("{AIRY}@lim(n,∞) @prod(k,1,n) (I+A(1-k/n)(1/n))"), &AIRY_ONE, 2e-7);
    close(&format!("{AIRY}@lim(n,∞) @prod(j,1,2n) (I+A(1-j/(2n))(1/(2n)))"), &AIRY_ONE, 2e-7);
    // 逆の順は、別の値: A(1 − s) の積の積分
    let back = values(&format!("{AIRY}@lim(n,∞) @prod(k,1,n) (I+A(k/n)(1/n))")).unwrap();
    close(&format!("{AIRY}{}", prod("0", "1", "I+A(1-s) {dstep}")), &back, 1e-8);
    assert!((back[0] - AIRY_ONE[0]).abs() > 0.1, "{back:?}");
    // 端が逆なら逆行列（行列式 1）
    close(&format!("{AIRY}{}", prod("1", "0", "I+A(s) {dstep}")), &[AIRY_ONE[3], -AIRY_ONE[1], -AIRY_ONE[2], AIRY_ONE[0]], 2e-7);
    // 端が同じなら単位行列
    close(&format!("{AIRY}{}", prod("2", "2", "I+A(s) {dstep}")), &[1.0, 0.0, 0.0, 1.0], 0.0);
}

#[test]
fn exact_ordered_products() {
    // 回転: 角は ∫₀²s ds = 2
    written(&format!("R(s)=⟦0,-s;s,0⟧;;{}", prod("0", "2", "I+R(s) {dstep}")), r"\begin{pmatrix}\cos 2 & -\sin 2\\\sin 2 & \cos 2\end{pmatrix}");
    // 三角（交換しない）: 角の成分は e∫₀¹re^r dr = e。順を忘れると (e² − e)/2
    written(&format!("T(s)=⟦1,s;0,2⟧;;{}", prod("0", "1", "I+T(s) {dstep}")), r"\begin{pmatrix}e & e\\0 & e^{2}\end{pmatrix}");
    close(&format!("T(s)=⟦1,s;0,2⟧;;{}", prod("0", "1", "I+T(s) {dstep}")), &[1f64.exp(), 1f64.exp(), 0.0, 2f64.exp()], 1e-12);
    // 下三角・べき零の 3 次: 角は ∫₀¹r·∫₀^r u² du dr = 1/15
    close(&format!("L(s)=⟦2,0;s,1⟧;;{}", prod("0", "1", "I+L(s) {dstep}")), &[2f64.exp(), 0.0, 1f64.exp(), 1f64.exp()], 1e-12);
    written(&format!("N(s)=⟦0,s,0;0,0,s^2;0,0,0⟧;;{}", prod("0", "1", "I+N(s) {dstep}")), r"\begin{pmatrix}1 & \frac{1}{2} & \frac{1}{15}\\0 & 1 & \frac{1}{3}\\0 & 0 & 1\end{pmatrix}");
    // 数だけ
    // −i の付いた順序のある指数関数: cos 1 と −i sin 1
    written("H(s)=⟦0,1;1,0⟧;;(@pexp(s,0,1)(-i H(s)))", r"\begin{pmatrix}\cos 1 & -i\sin 1\\-i\sin 1 & \cos 1\end{pmatrix}");
    written("(@prodint(s,0,1)(1+s {dstep}))", r"e^{\frac{1}{2}}");
    written("(@prodint(s,0,∞)(1+e^(-s) {dstep}))", "e");
    // 式で書けないとき
    let (o, _) = exact_of(&format!("{AIRY}{}", prod("0", "1", "I+A(s) {dstep}")));
    assert!(matches!(&o, Outcome::NotFound(w) if w.contains("交換せず")), "{o:?}");
}

#[test]
fn rows_say_whether_the_order_matters() {
    says(&format!("{AIRY}{}", prod("0", "1", "I+A(s) {dstep}")), &["2×2", "1.1723", "交換しない", "exp∫A", "1.2606", "違う値", "後の時刻を左"]);
    says(&format!("R(s)=⟦0,-s;s,0⟧;;{}", prod("0", "1", "I+R(s) {dstep}")), &["交換する", "同じ値"]);
    // 交換しなくても、A(s) が 1 つの行列の倍なら交換する
    says(&format!("R(s)=⟦s,2s;3s,4s⟧;;{}", prod("0", "1", "I+R(s) {dstep}")), &["交換する", "同じ値"]);
}

#[test]
fn claims_about_ordered_products() {
    let (u, v, w) = (prod("0", "2", "I+A(s) {dstep}"), prod("1", "2", "I+A(s) {dstep}"), prod("0", "1", "I+A(s) {dstep}"));
    yes(&format!("{AIRY}{u}={v} {w}"));
    no(&format!("{AIRY}{u}={w} {v}"));
    let t = prod("0", "t", "I+A(s) {dstep}");
    // 途中の時刻が文字でも。逆行列は、端を逆にしたもの（符号を逆にしたものではない）
    yes(&format!("{AIRY}{t}={} {}", prod("b", "t", "I+A(s) {dstep}"), prod("0", "b", "I+A(s) {dstep}")));
    no(&format!("{AIRY}{t}={} {}", prod("0", "b", "I+A(s) {dstep}"), prod("b", "t", "I+A(s) {dstep}")));
    yes(&format!("{AIRY}{w}^(-1)={}", prod("1", "0", "I+A(s) {dstep}")));
    no(&format!("{AIRY}{w}^(-1)={}", prod("0", "1", "I-A(s) {dstep}")));
    yes(&format!("{AIRY}@diff(t) {t}=A(t) {t}"));
    no(&format!("{AIRY}@diff(t) {t}={t} A(t)"));
    yes(&format!("R(s)=⟦0,-s;s,0⟧;;{}=e^(@int(s,0,1)(R(s)))", prod("0", "1", "I+R(s) {dstep}")));
    no(&format!("{AIRY}{w}=e^(@int(s,0,1)(A(s)))"));
    // ≠
    yes(&format!("{AIRY}{w}≠e^(@int(s,0,1)(A(s)))"));
    no(&format!("R(s)=⟦0,-s;s,0⟧;;{}≠e^(@int(s,0,1)(R(s)))", prod("0", "1", "I+R(s) {dstep}")));
}

#[test]
fn determinants_and_numbers() {
    let g = "G(s)=⟦s,1;s,0⟧;;";
    let y = prod("0", "1", "I+G(s) {dstep}");
    yes(&format!("{g}@det {y}=e^(@int(s,0,1)(@tr G(s)))"));
    no(&format!("{g}@det {y}=e^(-@int(s,0,1)(@tr G(s)))"));
    yes(&format!("{g}@det({y})=sqrt(e)"));
    no(&format!("{g}@det({y})=e"));
    yes("(@prodint(s,0,t)(1+s {dstep}))=e^(t^2/2)");
    no("(@prodint(s,0,t)(1+s {dstep}))=e^(t^2)");
    yes("f(s)=cos(s);;(@prodint(s,0,b)(1+f(s) {dstep}))=e^(@int(s,0,b)(f(s)))");
    no("f(s)=cos(s);;(@prodint(s,0,b)(1+f(s) {dstep}))=e^(2@int(s,0,b)(f(s)))");
}

/// 有限個の積の極限と、方程式の数値解は、別の計算。どれだけ近くても「真」とは言わない
#[test]
fn close_numbers_are_not_a_proof() {
    let w = prod("0", "1", "I+A(s) {dstep}");
    says(&format!("{AIRY}@lim(n,∞) @prod(k,1,n) (I+A(1-k/n)(1/n))={w}"), &["決められません", "一致"]);
    no(&format!("{AIRY}@lim(n,∞) @prod(k,1,n) (I+A(k/n)(1/n))={w}"));
}

#[test]
fn bodies_that_are_not_small_changes_are_refused() {
    says("(@prodint(s,0,1)(2+s {dstep}))", &["I + A(s) ds の形"]);
    says("(@prodint(s,0,1)(s {dstep}))", &["I + A(s) ds の形"]);
    says("(@prodint(s,0,1)(1+s {dstep}^2))", &["I + A(s) ds の形"]);
    says("(@prodint(s,0,1)(1+(1/s) {dstep}))", &["誤り"]);
    says("(@prodint(s,0,1)(I+(s,1) {dstep}))", &["正方行列"]);
    says(&format!("{AIRY}{}", prod("0", "∞", "I+A(s) {dstep}")), &["誤り", "交換"]);
}

#[test]
fn definitions_and_functions() {
    let y = prod("0", "t", "I+A(s) {dstep}");
    close(&format!("{AIRY}Y(t)={y};;Y(1)"), &AIRY_ONE, 2e-7);
    says(&format!("{AIRY}Y(t)={y}"), &["Y の定義"]);
    let k = kind(&format!("{AIRY}P={}", prod("0", "1", "I+A(s) {dstep}")));
    assert!(!k.contains("誤り"), "{k}");
    // 名前を付けた値は、点・行列として使える
    close("P=@int(s,0,1)((s,s^2));;2P", &[1.0, 2.0 / 3.0], 1e-13);
    close(&format!("{AIRY}P={};;P-P", prod("0", "1", "I+A(s) {dstep}")), &[0.0; 4], 0.0);
    // 値が数の積分・積の積分の名前は、今までどおりパラメータ
    says("c=@int(s,0,1)(s)", &["パラメータ"]);
    // 座標まで積むと、グラフ
    says("y=(@prodint(s,0,x)(1+s {dstep}))", &["y = f(x"]);
    // 普通の Π は、番号の小さい方が左のまま: (2 1; 1 1)(3 2; 1 1)
    close("M(k)=⟦1,k;0,1⟧;;L=⟦1,0;1,1⟧;;@prod(k,1,2) (M(k)L)", &[7.0, 5.0, 4.0, 3.0], 0.0);
    close("@prod(n,1,4) (1+n)", &[120.0], 0.0);
}

/// ▶ のコマは、始めから終わりまで。最後のコマの矢印の先は、値と同じ
#[test]
fn the_picture_follows_the_order() {
    let l = look(&format!("{AIRY}{} ⟦1;0⟧", prod("0", "1", "I+A(s) {dstep}"))).unwrap();
    assert!(l.kind.contains("終点 ≈ (\u{2007}1.1723, \u{2007}0.5340)"), "{}", l.kind);
    let graph_core::equation::Plot::Scene(scene) = l.plot else { panic!("図が無い") };
    let f = scene.frames.as_ref().expect("▶");
    assert_eq!((f.times[0], *f.times.last().unwrap()), (0.0, 1.0));
    let end = scene.arrows.last().unwrap().to;
    assert!((end[0] - AIRY_ONE[0]).abs() < 1e-6 && (end[1] - AIRY_ONE[2]).abs() < 1e-6);
    // 順を忘れた道すじも
    assert!(scene.lines.iter().any(|l| l.name.contains("exp∫A")));
}
