//! 内積・直交化・二次形式・最小二乗・分解（文書 37 の LN6）。答えは手計算か、掛け戻し。真の例と偽の例を対にする
use graph_core::equation::{Plot, Space};
use graph_core::eval::Params;
use graph_core::scene::Scene;
use graph_core::views::Look;
use num_complex::Complex64 as C;

const VIEW: [f64; 6] = [-5.0, 5.0, -5.0, 5.0, -5.0, 5.0];

fn params(sliders: &[(&str, f64)]) -> Params {
    sliders.iter().map(|(n, v)| (n.to_string(), C::new(*v, 0.0))).collect()
}

/// 終わりの行を読む（前の行は定義）
fn look(rows: &[&str], sliders: &[(&str, f64)], flat: bool) -> Result<Look, String> {
    graph_core::mesh::set_fixed_timing(true);
    let params = params(sliders);
    let mut last = [rows[rows.len() - 1].to_string()];
    let _defs = graph_core::generic::install(&rows.join("\n"), &mut last, &params)?;
    graph_core::views::look(&last[0], &params, &Space::standard(), VIEW, flat, "")
}

fn kind(rows: &[&str]) -> String {
    look(rows, &[], true).unwrap_or_else(|e| panic!("{rows:?} が誤り: {e}")).kind
}

fn error(rows: &[&str]) -> String {
    match look(rows, &[], true) {
        Ok(l) => panic!("{rows:?} は誤りになるはず: {}", l.kind),
        Err(e) => e,
    }
}

fn holds(rows: &[&str]) {
    let k = kind(rows);
    assert!(k.starts_with("成り立つ（真）") && !k.contains("数値で"), "{rows:?} → {k}");
}

fn fails(rows: &[&str]) {
    let k = kind(rows);
    assert!(k.starts_with("成り立たない（偽）"), "{rows:?} → {k}");
}

/// 厳密値の道の答え
fn exact(rows: &[&str]) -> String {
    let defs = rows[..rows.len() - 1].join("\n");
    graph_core::exact_eval(rows[rows.len() - 1], &defs, "", &[], "", 0.0).latex()
}

fn scene(rows: &[&str], flat: bool) -> Scene {
    match look(rows, &[], flat).unwrap().plot {
        Plot::Scene(s) => *s,
        p => panic!("{rows:?} は機能の絵でない: {}", p.kind_label()),
    }
}

/// 大きさ・成分を変えた行列（縦長・従属・負・分数・小数）
const MATRICES: [&str; 8] =
    ["⟦1,1;1,0⟧", "⟦3,0;4,5⟧", "⟦1,2;2,4;3,5⟧", "⟦1,2,0;2,4,1;3,6,5⟧", "⟦-1,2;0,3;1,1;2,-2⟧", "⟦1/2,1/3;1,-1⟧", "⟦0.5,0.1;0.2,2⟧", "⟦1,2;2,4⟧"];

#[test]
fn qr_multiplies_back() {
    for m in MATRICES {
        let (a, split) = (format!("A={m}"), "(Q,R)={qr}(A)");
        holds(&[&a, split, "QR=A"]);
        fails(&[&a, split, "QR=2A"]);
        fails(&[&a, split, "2QR=A"]);
    }
    // 列は正規直交（縦長でも）。行は、正方のときだけ
    for m in ["⟦1,1;1,0⟧", "⟦1,2;2,4;3,5⟧", "⟦1,2;3,4;0,1⟧"] {
        holds(&[&format!("A={m}"), "(Q,R)={qr}(A)", "Q^(T)Q=I"]);
    }
    holds(&["A=⟦1,1;1,0⟧", "(Q,R)={qr}(A)", "QQ^(T)=I"]);
    fails(&["A=⟦1,2;2,4;3,5⟧", "(Q,R)={qr}(A)", "QQ^(T)=I"]);
    // 名前を変えても、添字で 1 つだけ選んでも同じ
    holds(&["M=⟦2,1;2,3⟧", "(E,F)={qr}(M)", "E={qr_Q}(M)", "EF=M"]);
    holds(&["M=⟦2,1;2,3⟧", "(E,F)={qr}(M)", "F-{qr_R}(M)=O"]);
    fails(&["M=⟦2,1;2,3⟧", "(E,F)={qr}(M)", "FE=M"]);
    // R は上三角で、対角は正: (1,2),(3,4) を列に持つと r₁₁ = √5
    assert_eq!(exact(&["M=⟦1,3;2,4⟧", "{qr_R}(M)"]), r"\begin{pmatrix}\sqrt{5} & \frac{11\sqrt{5}}{5}\\0 & \frac{2\sqrt{5}}{5}\end{pmatrix}");
}

#[test]
fn svd_multiplies_back() {
    for m in MATRICES {
        let (a, split) = (format!("A={m}"), "(U,{Sigma},V)={svd}(A)");
        let l = look(&[&a, split, "U {Sigma}V^(T)=A"], &[], true).unwrap().kind;
        assert!(l.starts_with("成り立つ（真）"), "{m} {l}");
        fails(&[&a, split, "U {Sigma}V^(T)=3A"]);
    }
    let b = "A=⟦3,0;4,5⟧";
    holds(&[b, "(U,S,V)={svd}(A)", "USV^(T)=A"]);
    holds(&[b, "(U,S,V)={svd}(A)", "U^(T)U=I"]);
    holds(&[b, "(U,S,V)={svd}(A)", "V^(T)V=I"]);
    // 転置を忘れると違う
    fails(&["A=⟦1,2,0;0,1,3;1,0,1⟧", "(U,S,V)={svd}(A)", "USV=A"]);
    // σ = 3√5, √5。大きい順
    assert_eq!(exact(&[b, "{svd_S}(A)"]), r"\begin{pmatrix}3\sqrt{5} & 0\\0 & \sqrt{5}\end{pmatrix}");
    assert_eq!(exact(&[b, "{svd_Sigma}(A)"]), exact(&[b, "{svd}_(2)(A)"]));
}

#[test]
fn polar_and_cholesky() {
    let b = "B=⟦3,0;4,5⟧";
    holds(&[b, "(Q,S)={polar}(B)", "QS=B"]);
    holds(&[b, "(Q,S)={polar}(B)", "S^(2)=B^(T)B"]);
    holds(&[b, "(Q,S)={polar}(B)", "Q^(T)Q=I"]);
    fails(&[b, "(Q,S)={polar}(B)", "SQ=B"]);
    assert!(kind(&[b, "(Q,S)={polar}(B)", "S≻0"]).starts_with("成り立つ（真）"));
    assert!(error(&["B=⟦1,2,3;4,5,6⟧", "(Q,S)={polar}(B)"]).contains("行の数が列の数以上"));
    holds(&["C=⟦4,2;2,5⟧", "L={chol}(C)", "LL^(T)=C"]);
    fails(&["C=⟦4,2;2,5⟧", "L={chol}(C)", "L^(T)L=C"]);
    holds(&["C=⟦2,1,0;1,2,1;0,1,2⟧", "L={chol}(C)", "LL^(T)=C"]);
    // 半正定値は 0 の列で分かれる。不定・非対称は断る
    holds(&["C=⟦1,2;2,4⟧", "L={chol}(C)", "LL^(T)=C"]);
    assert!(error(&["C=⟦1,2;2,3⟧", "{chol}(C)"]).contains("正定値でない"));
    assert!(error(&["C=⟦0,1;1,0⟧", "{chol}(C)"]).contains("半正定値でない"));
    assert!(error(&["C=⟦1,2;3,9⟧", "{chol}(C)"]).contains("対称行列"));
    // 極集合 polar(A) の読みは変えない
    assert!(!kind(&["A=⦃(x,y)∣x^(2)+y^(2)<=4⦄", "{polar}(A)"]).contains("分解"));
}

#[test]
fn inner_products_of_ones_own() {
    let g = "G=⟦2,1;1,2⟧";
    // 内積の行列・ベクトルの式・成分・番号の和・名前を変えたもの
    for h in ["H(x,y)=x^(T)Gy", "H(x,y)=2x_1y_1+x_1y_2+x_2y_1+2x_2y_2", "H(p,q)=p^(T)Gq"] {
        holds(&[g, h, "P={gramschmidt_H}((1,0),(0,1))", "P^(T)GP=I"]);
        fails(&[g, h, "P={gramschmidt_H}((1,0),(0,1))", "P^(T)P=I"]);
    }
    holds(&[g, "P={gramschmidt_G}((1,0),(0,1))", "P^(T)GP=I"]);
    holds(&["K=⟦1,0,0;0,2,0;0,0,3⟧", "H(x,y)=@sum(k,1,3) kx_(k)y_(k)", "P={gramschmidt_H}((1,1,0),(1,0,1))", "P^(T)KP=I"]);
    // 内積でないもの: 1 次でない・負の向き・長さ 0 の向き・対称でない
    let bad = |h: &str| error(&[h, "{gramschmidt_H}((1,0),(0,1))"]);
    assert!(bad("H(x,y)=x_1y_1+x_2y_2+1").contains("1 次の式になっていない"));
    assert!(bad("H(x,y)=x_1y_1-x_2y_2").contains("負"));
    assert!(bad("H(x,y)=x_1y_1").contains("正定値の内積ではありません"));
    assert!(bad("H(x,y)=x_1y_1+x_1y_2+x_2y_2").contains("対称ではない"));
    assert!(error(&["{gramschmidt_G}((1,0,0),(0,1,0))", "G=⟦2,1;1,2⟧", "{gramschmidt_G}((1,0,0),(0,1,0))"]).contains("3 成分"));
}

#[test]
fn shadows() {
    // (2,0) の (1,1) への影は (1,1)。重み 3, 1 なら (3/2, 3/2)
    assert_eq!(exact(&["{proj}_((1,1))(2,0)"]), r"\left(1,1\right)");
    assert_eq!(exact(&["v=(1,1)", "u=(2,0)", "{proj}_(v)(u)"]), r"\left(1,1\right)");
    assert_eq!(exact(&["v=(1,1)", "u=(2,0)", "W=⟦3,0;0,1⟧", "{proj}_(v)(u,W)"]), r"\left(\frac{3}{2},\frac{3}{2}\right)");
    // 平面への影。従属な並びでも同じ
    assert_eq!(exact(&["{proj}_([(1,0,0),(0,1,0)])(1,2,3)"]), r"\left(1,2,0\right)");
    assert_eq!(exact(&["{proj}_([(1,0,0),(0,1,0),(1,1,0)])(1,2,3)"]), r"\left(1,2,0\right)");
    assert_eq!(exact(&["A=⟦1,0;0,1;0,0⟧", "{proj_A}((1,2,3))"]), r"\left(1,2,0\right)");
    // 動く点の影は曲線
    assert_eq!(kind(&["{proj}_((1,1))(cos t,sin t)"]), "媒介変数表示の曲線");
    assert!(error(&["{proj}_((1,0,0))(1,2)"]).contains("3 成分"));
}

/// 関数の並びの注（「直交化した関数: …」）
fn family(h: &str, fs: &str) -> String {
    kind(&[h, &format!("y={{orthogonalize_H}}({fs})")])
}

#[test]
fn families_of_polynomials() {
    // 区間・重みを変えると、名前のある多項式の族（いちばん上の係数は 1）
    for (h, want) in [
        ("@int(t,-1,1)(f(t)g(t))", "1、x、x² − 1/3、x³ − (3/5)x"),
        ("@int(t,0,1)(f(t)g(t))", "1、x − 1/2、x² − x + 1/6、x³ − (3/2)x² + (3/5)x − 1/20"),
        ("@int(t,0,∞)(f(t)g(t)e^(-t))", "1、x − 1、x² − 4x + 2、x³ − 9x² + 18x − 6"),
        ("@int(t,-∞,∞)(f(t)g(t)e^(-t^(2)))", "1、x、x² − 1/2、x³ − (3/2)x"),
        ("@int(t,-1,1)(((f(t)g(t))/(sqrt(1-t^(2)))))", "1、x、x² − 1/2、x³ − (3/4)x"),
        ("@sum(k,0,3) f(k)g(k)", "1、x − 3/2、x² − 3x + 1、x³ − (9/2)x² + (47/10)x − 3/10"),
    ] {
        let k = family(&format!("H(f,g)={h}"), "1,x,x^(2),x^(3)");
        assert!(k.contains(&format!("直交化した関数: {want}")), "{h} → {k}");
    }
    let h = "H(f,g)=@int(t,-1,1)(f(t)g(t))";
    // 名前の付いた関数・1 次結合の関数（sin² + cos² = 1）
    assert!(kind(&[h, "p(x)=x", "q(x)=x^(3)", "y={orthogonalize_H}(p,q)"]).contains("x、x³ − (3/5)x"));
    assert!(family(h, "1,sin(x)^(2),cos(x)^(2)").contains("3 本目は前の関数の 1 次結合"));
    // 内積でないもの・内積を書かないもの
    assert!(error(&["H(f,g)=@int(t,-1,1)(f(t)g(t) t)", "y={orthogonalize_H}(1,x,x^(2))"]).contains("正定値の内積ではありません"));
    assert!(error(&["y=@gramschmidt(1,x,x^(2))"]).contains("内積が要ります"));
}

#[test]
fn members_of_a_family() {
    let h = "H(f,g)=@int(t,-1,1)(f(t)g(t))";
    let p = "P={orthogonalize_H}(1,x,x^(2))";
    let value = |e: &str| {
        let mut last = [e.to_string()];
        let _d = graph_core::generic::install(&[h, p, e].join("\n"), &mut last, &Params::new()).unwrap();
        graph_core::equation::eval_constant(&last[0])
    };
    let near = |e: &str, w: f64| assert!((value(e).unwrap() - w).abs() < 1e-9, "{e} {:?}", value(e));
    near("P_3(2)", 11.0 / 3.0);
    near("@int(x,-1,1)(P_2P_3)", 0.0);
    near("@int(x,-1,1)(P_3P_3)", 8.0 / 45.0);
    assert!(value("P_4(2)").is_err());
    // 名前の無い所の P_3(x)（ルジャンドル多項式）は今のまま
    let mut last = ["P_3(2)".to_string()];
    let _d = graph_core::generic::install("", &mut last, &Params::new()).unwrap();
    assert!((graph_core::equation::eval_constant("P_3(2)").unwrap() - 17.0).abs() < 1e-12);
}

#[test]
fn least_squares() {
    let (a, b) = ("A=⟦1,0;1,1;1,2⟧", "b=(1,2,2)");
    assert_eq!(exact(&[a, b, "{lstsq}(A,b)"]), r"\left(\frac{7}{6},\frac{1}{2}\right)");
    assert_eq!(exact(&[a, b, "{lstsq}(A,b)"]), exact(&[a, b, "A^(+)b"]));
    // 重み 1, 1, 4（正規方程式 6c + 9m = 11、9c + 17m = 18）。1 つずつ同じ重みなら、重みなしと同じ
    assert_eq!(exact(&[a, b, "W=⟦1,0,0;0,1,0;0,0,4⟧", "{lstsq}(A,b,W)"]), r"\left(\frac{25}{21},\frac{3}{7}\right)");
    assert_eq!(exact(&[a, b, "W=⟦3,0,0;0,3,0;0,0,3⟧", "{lstsq}(A,b,W)"]), r"\left(\frac{7}{6},\frac{1}{2}\right)");
    // 列が従属なら、いちばん短い答えと、その注
    assert_eq!(exact(&["A=⟦1,2;2,4⟧", "{lstsq}(A,(1,1))"]), r"\left(\frac{3}{25},\frac{6}{25}\right)");
    assert!(kind(&["A=⟦1,2;2,4⟧", "{lstsq}(A,(1,1))"]).contains("1 つに決まりません"));
    assert!(!kind(&[a, b, "{lstsq}(A,b)"]).contains("1 つに決まりません"));
    assert!(error(&[a, "{lstsq}(A,(1,2))"]).contains("3 成分"));
    // 残差は列に垂直
    holds(&[a, b, "A^(T)(b-A {lstsq}(A,b))=(0,0)"]);
}

#[test]
fn four_conditions_of_the_pseudo_inverse() {
    for m in ["⟦1,2;2,4;3,6⟧", "⟦1,0,1;0,1,1⟧", "⟦1,2;3,4⟧"] {
        let a = format!("A={m}");
        for c in ["AA^(+)A=A", "A^(+)AA^(+)=A^(+)", "(AA^(+))^(T)=AA^(+)", "(A^(+)A)^(T)=A^(+)A"] {
            holds(&[&a, c]);
        }
    }
    // 半分だけ満たすもの: B = ⟦1,0;0,0⟧ は A = ⟦1,1;0,0⟧ に ABA = A、BAB = B だが、BA が対称でない
    let (a, b) = ("A=⟦1,1;0,0⟧", "B=⟦1,0;0,0⟧");
    holds(&[a, b, "ABA=A"]);
    holds(&[a, b, "BAB=B"]);
    holds(&[a, b, "(AB)^(T)=AB"]);
    fails(&[a, b, "(BA)^(T)=BA"]);
    fails(&[a, b, "C=A^(+)", "C-B=O"]);
}

#[test]
fn low_ranks() {
    let a = "A=⟦3,0;4,5⟧";
    assert_eq!(exact(&[a, "{lowrank}(A,1)"]), r"\begin{pmatrix}\frac{3}{2} & \frac{3}{2}\\\frac{9}{2} & \frac{9}{2}\end{pmatrix}");
    holds(&[a, "{lowrank}(A,2)=A"]);
    holds(&[a, "{lowrank}(A,0)=O"]);
    // 誤差は次の特異値 √5
    assert!(kind(&[a, "{lowrank}(A,1)"]).contains("‖A − Aₖ‖ = 2.236068"));
    assert!(error(&[a, "{lowrank}(A,-1)"]).contains("0 以上の整数"));
}

#[test]
fn inertia_and_forms() {
    for (m, want) in [
        ("⟦0,1;1,0⟧", "正 1・負 1・0 が 0"),
        ("⟦2,1;1,2⟧", "正 2・負 0・0 が 0"),
        ("⟦-2,1;1,-2⟧", "正 0・負 2・0 が 0"),
        ("⟦1,2;2,4⟧", "正 1・負 0・0 が 1"),
        // 先頭の小行列式は 0, 0 だが、半正定値ではない
        ("⟦0,0;0,-1⟧", "正 0・負 1・0 が 1"),
        ("⟦0,1,1;1,0,1;1,1,0⟧", "正 1・負 2・0 が 0"),
        ("⟦1,sqrt(2);sqrt(2),2⟧", "正 1・負 0・0 が 1"),
    ] {
        let l = look(&[&format!("{{inertia}}({m})")], &[], true).unwrap();
        let notes: Vec<String> = l.over.iter().flat_map(|s| s.notes.clone()).collect();
        assert!(l.kind.contains(want) || notes.iter().any(|n| n.contains(want)), "{m} → {} {notes:?}", l.kind);
    }
    assert_eq!(exact(&["{inertia}(⟦1,0,0;0,-2,0;0,0,0⟧)"]), r"\left(1,1,1\right)");
    // 基底を取り替えても同じ（SᵀAS）
    assert_eq!(exact(&["A=⟦1,2;2,1⟧", "S=⟦2,1;-1,3⟧", "{inertia}(S^(T)AS)"]), r"\left(1,1,0\right)");
    assert!(error(&["{inertia}(⟦1,2;3,4⟧)"]).contains("対称行列"));
    // 1 と 1 + 10⁻¹² の違いは、小数でも書いたとおりの分数で
    assert_eq!(exact(&["{inertia}(⟦1,1;1,0.999999999999⟧)"]), r"\left(1,1,0\right)");
}

#[test]
fn rayleigh_quotients() {
    let a = "A=⟦2,1;1,2⟧";
    for (row, want) in [
        ("@max(x;@norm(x)=1) x^(T)Ax", "3"),
        ("@min(x;@norm(x)=1) x^(T)Ax", "1"),
        ("@sup(x;x≠0) ((x^(T)Ax)/(x^(T)x))", "3"),
        ("@inf(v;v≠0) ((v^(T)Av)/(@norm(v)^(2)))", "1"),
        ("@max(x;@norm(x)=1) x^(T)⟦1,2;0,1⟧x", "2"),
        ("@max(x;@norm(x)=1) x^(T)⟦2,1,0;1,2,1;0,1,2⟧x", r"2+\sqrt{2}"),
        // 楕円の上: x² + 4y² = 4 の xy は ±1
        ("@max(x,y;x^(2)+4y^(2)=4) xy", "1"),
        ("@min(x,y;x^(2)+4y^(2)=4) xy", "-1"),
        // 円板の中: 負の形は原点が最大、不定なら縁
        ("@max(x,y;x^(2)+y^(2)<=1) (-x^(2)-3y^(2))", "0"),
        ("@min(x,y;x^(2)+y^(2)<=1) (x^(2)-3y^(2)+5)", "2"),
        // 2 つの形の比: det(A − λB) = 4λ² − 10λ + 3
        ("@sup(x;x≠0) ((x^(T)Ax)/(x^(T)⟦1,0;0,4⟧x))", r"\frac{5+\sqrt{13}}{4}"),
    ] {
        assert_eq!(exact(&[a, row]), want, "{row}");
    }
    let says = |r: &str| kind(&[a, r]);
    assert!(says("@max(x;@norm(x)=1) x^(T)Ax=3").starts_with("成り立つ（真）"));
    assert!(says("@max(x;@norm(x)=1) x^(T)Ax=4").starts_with("成り立たない（偽）"));
    assert!(says("@min(x;@norm(x)=1) x^(T)Ax=1").starts_with("成り立つ（真）"));
    assert!(says("@min(x;@norm(x)=1) x^(T)Ax=0").starts_with("成り立たない（偽）"));
}

#[test]
fn sliders_follow_and_degenerate() {
    let rows = ["A=⟦1,s;s,1⟧", "(Q,R)={qr}(A)", "QR=A"];
    for s in [-1.0, -0.3, 0.0, 0.5, 1.0, 2.25] {
        assert!(look(&rows, &[("s", s)], true).unwrap().kind.starts_with("成り立つ（真）"), "{s}");
        assert!(look(&["A=⟦1,s;s,1⟧", "(U,S,V)={svd}(A)", "USV^(T)=A"], &[("s", s)], true).unwrap().kind.starts_with("成り立つ（真）"), "{s}");
    }
    // 列が重なる所では、残りは 1 本で、そう言う
    let k = look(&rows[..2], &[("s", 1.0)], true).unwrap().kind;
    assert!(k.contains("除きました"), "{k}");
    assert!(!look(&rows[..2], &[("s", 0.5)], true).unwrap().kind.contains("除きました"));
}

#[test]
fn pictures_of_the_stages() {
    // 特異値分解: 3 段。終わりのコマの矢印は σu
    let s = scene(&["B=⟦3,0;4,5⟧", "(U,S,V)={svd}(B)"], true);
    let f = s.frames.as_ref().unwrap();
    assert_eq!((f.times.first(), f.times.last()), (Some(&0.0), Some(&3.0)));
    let long: Vec<f64> = s.arrows.iter().map(|a| a.to[0].hypot(a.to[1])).collect();
    assert!((long[0] - 45f64.sqrt()).abs() < 1e-9 && (long[1] - 5f64.sqrt()).abs() < 1e-9, "{long:?}");
    assert!(s.check().is_ok());
    // 3 次は 3D 表示で、2D 表示では案内
    let rows = ["B=⟦2,0,0;1,1,0;0,0,1⟧", "(U,S,V)={svd}(B)"];
    assert!(scene(&rows, false).frames.is_some());
    assert!(scene(&rows, true).notes.iter().any(|n| n.contains("3D 表示")));
    // 極分解は 2 段、QR は直交化の段
    assert_eq!(scene(&["B=⟦3,0;4,5⟧", "(Q,S)={polar}(B)"], true).frames.unwrap().times.last(), Some(&2.0));
    assert!(scene(&["B=⟦3,0;4,5⟧", "(Q,R)={qr}(B)"], true).frames.is_some());
}

#[test]
fn old_readings_stay() {
    // 1 行だけの命令の図と文は、今までのまま
    assert!(kind(&["@gramschmidt(⟦1,1;0,1⟧)"]).starts_with("グラム・シュミットの正規直交化 ／ u₁ = (1, 0)"));
    // 答えが 2 つの命令を式に入れたら、書き方を案内する
    assert!(error(&["A=⟦1,1;1,0⟧", "{qr}(A)A"]).contains("(Q, R) = qr(A)"));
    // 4 つ以上の引数の括弧（関数を渡す定義があると、読み終わらずに落ちていた）
    look(&["H(f,g)=@int(t,-1,1)(f(t)g(t))", "M=max(1,2,3,4)", "y=2x"], &[], true).unwrap();
}

#[test]
fn lengths_and_angles_of_ones_own() {
    let value = |rows: &[&str]| {
        let mut last = [rows[rows.len() - 1].to_string()];
        let _d = graph_core::generic::install(&rows.join("\n"), &mut last, &Params::new()).unwrap();
        graph_core::equation::eval_constant(&last[0])
    };
    let near = |rows: &[&str], w: f64| assert!((value(rows).unwrap() - w).abs() < 1e-12, "{rows:?} {:?}", value(rows));
    let (g, h) = ("G=⟦2,1;1,2⟧", "H(x,y)=x^(T)Gy");
    near(&[g, "@lpnorm((1,1),G)"], 6f64.sqrt());
    near(&[g, h, "@lpnorm((1,1),H)"], 6f64.sqrt());
    near(&[g, h, "sqrt(H((1,1),(1,1)))"], 6f64.sqrt());
    // (1,0) と (0,1) は、この内積では cos θ = 1/2
    near(&[g, h, "arccos(H((1,0),(0,1))/(@lpnorm((1,0),H)@lpnorm((0,1),H)))"], std::f64::consts::FRAC_PI_3);
    // 今までの下付きは変えない
    near(&["@lpnorm((1,-2),1)"], 3.0);
    near(&["A=⟦1,2;3,4⟧", "@lpnorm(A,F)"], 30f64.sqrt());
    assert!(value(&["G=⟦2,1;1,-2⟧", "@lpnorm((1,1),G)"]).unwrap_err().contains("内積になっていません"));
    // 長さ 1 の点の曲線
    assert_eq!(kind(&[g, "@lpnorm((x,y),G)=1"]), "陰関数");
}

#[test]
fn pictures_with_few_numbers() {
    let s = scene(&["c(i,j)=ij+1", "{lowrank}(c,1,6,8)"], true);
    let cells = s.cells.as_ref().unwrap();
    assert_eq!((cells.raster.w, cells.raster.h), (8, 6));
    // ij + 1 は階数 2。2 つ足せば、もとの表に戻る（絵は下の行から: 左下は c(6,1) = 7、右上は c(1,8) = 9）
    let s = scene(&["c(i,j)=ij+1", "{lowrank}(c,2,6,8)"], true);
    let data = &s.cells.as_ref().unwrap().raster.data;
    assert!((data[0] - 7.0).abs() < 1e-4 && (data[47] - 9.0).abs() < 1e-4, "{:?}", &data[..3]);
    assert!(s.notes.iter().any(|n| n.contains("2 個でほとんどちょうど")) && s.notes[0].contains("28 個（もとの表は 48 個）"), "{:?}", s.notes);
    assert!(s.check().is_ok());
    assert!(error(&["c(i,j)=1/(i-3)", "{lowrank}(c,1,6,8)"]).contains("c(3, 1)"));
    assert!(error(&["c(i)=i", "{lowrank}(c,1,6,8)"]).contains("行の番号と列の番号の関数"));
}

#[test]
fn rounding_while_solving() {
    let a = "A=⟦0.0001,1;1,1⟧";
    let at = |e: &str| {
        let p = Params::new();
        let mut last = [e.to_string()];
        let _d = graph_core::generic::install(&[a, e].join("\n"), &mut last, &p).unwrap();
        let e = graph_core::parser::parse_with(e, &graph_core::expand::names()).unwrap();
        let items = graph_core::expand::matrix_value(&e, &p).unwrap().unwrap().2;
        graph_core::expand::numbers(&items, &p).unwrap()
    };
    // 3 桁では、割る数を選ばないと (0, 1)、選べば (1, 1)
    assert_eq!(at("{roundsolve}(A,(1,2),3)"), [0.0, 1.0]);
    assert_eq!(at("{pivotsolve}(A,(1,2),3)"), [1.0, 1.0]);
    assert!(error(&[a, "{roundsolve}(A,(1,2),0)"]).contains("1 から 15 まで"));
    assert!(error(&["{roundsolve}(⟦0,1;1,0⟧,(1,2),3)"]).contains("割る数が 0"));
}
