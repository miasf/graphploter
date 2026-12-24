//! 微分の点での値・床や余りの連立・行列の書き方で、黙って違う答えを出していた行（文書 33 の「微分の点での値・連立・行列の直し」）。
//! 答えは手計算。文は `latex.ts` の `latexToSetText`（新しく打った行）と `latexToText`（保存した行）の出力で、違うものは両方を書く

#[path = "common/sets.rs"]
mod sets;

use sets::{same_points, Sets};

/// 行の値（数の行は 1 つ、点の行は成分ごと）
#[track_caller]
fn values(s: &Sets, row: &str) -> Vec<f64> {
    let v = s.mesh(row).values();
    // 形・個数・成分の数・点か・全部の個数の後に、成分ごとの実部と虚部
    v.get(5..).unwrap_or_else(|| panic!("{row} の値が出ない")).chunks(2).map(|c| c[0]).collect()
}

#[track_caller]
fn check(s: &Sets, rows: &[(&str, &[f64])]) {
    for (row, want) in rows {
        let got = values(s, row);
        assert!(got.len() == want.len() && got.iter().zip(*want).all(|(g, w)| (g - w).abs() <= 1e-9 * w.abs().max(1.0)), "{row}: {got:?}（正しくは {want:?}）");
    }
}

/// 厳密値の LaTeX（見つからなければ、その理由）
fn exact(s: &[&str], row: &str) -> String {
    let r = graph_core::exact_eval(row, &s.join("\n"), "", &[], "", 0.0);
    if r.status() == 1 { r.latex() } else { r.reason() }
}

#[track_caller]
fn truths(s: &Sets, rows: &[(&str, bool)]) {
    for (row, truth) in rows {
        let kind = s.read(row).unwrap_or_else(|e| format!("誤り: {e}"));
        assert!(kind.starts_with(if *truth { "成り立つ（真）" } else { "成り立たない（偽）" }), "{row}: {kind}");
    }
}

const DEFS: [&str; 7] = ["f(x,y)=x^(2)y+y^(2)", "F(x,y)=(x^(2),xy)", "G(x,y,z)=(yz,xz,x)", "g(x)=x^(3)", "q(r,s)=r^(2)s", "k(x)=x+t", "P=(1,2)"];

fn sheet() -> Sets {
    DEFS.iter().fold(Sets::new().set("line=true"), |s, d| s.def(d))
}

/// N1: 微分してから点を入れる。∇f(1,2) の f(1,2) を先に数にすると、どれも 0 になる
#[test]
fn derivatives_take_the_point_after_differentiating() {
    let s = sheet();
    // f_x = 2xy, f_y = x² + 2y, f_xy = 2x, Δf = 2y + 2
    check(
        &s,
        &[
            ("@grad f(1,2)", &[4.0, 5.0]),
            ("( @grad f)(1,2)", &[4.0, 5.0]),
            ("@grad f(P)", &[4.0, 5.0]),
            ("abs( @grad f(1,2))", &[41f64.sqrt()]),
            ("@norm(@grad f(1,2))", &[41f64.sqrt()]),
            ("@grad f(1,2)*(3,4)", &[32.0]),
            ("@div F(1,2)", &[3.0]),
            ("@div (F)(1,2)", &[3.0]),
            ("@rot G(1,2,3)", &[-1.0, 1.0, 0.0]),
            ("@diff(x) f(1,2)", &[4.0]),
            ("( @diff(x) f)(1,2)", &[4.0]),
            ("@diff(y) f(1,2)", &[5.0]),
            ("@diff(x) @diff(y) f(1,2)", &[2.0]),
            ("@lap f(1,2)", &[6.0]),
            ("@div @grad f(1,2)", &[6.0]),
            // 引数の文字は定義の仮引数でも
            ("@diff(r) q(1,2)", &[4.0]),
            ("@diff(s) q(3,2)", &[9.0]),
            ("@diff(x) g(2)", &[12.0]),
            ("@diff(x,2) g(2)", &[12.0]),
            ("@diff(x) 3g(2)", &[36.0]),
            ("3 @diff(x) g(2)+1", &[37.0]),
        ],
    );
    // 微分の文字を含む引数は、合成した式の微分のまま: d/dx (2x)³ = 24x²
    assert_eq!(exact(&DEFS, "@diff(x) g(2x)"), "24x^{2}");
    // 残した文字は残る: f_y(x, 2) = x² + 4
    assert_eq!(exact(&DEFS, "@diff(y) f(x,2)"), "x^{2}+4");
    // ほかの変数だけの式と、点の値をかけた式は、書いたとおり: ∂g(y)/∂x = 0、d/dx (x·g(2)) = 8、d/dt (2 + t) = 1
    check(&s, &[("@diff(x) g(y)", &[0.0]), ("@diff(x) (xg(2))", &[8.0]), ("@diff(t) k(2)", &[1.0])]);
    for (row, want) in [("@grad f(1,2)", r"\left(4,5\right)"), ("@norm(@grad f(1,2))", r"\sqrt{41}"), ("@rot G(1,2,3)", r"\left(-1,1,0\right)"), ("( @diff(x) f)(1,2)", "4"), ("@lap f(1,2)", "6")] {
        assert_eq!(exact(&DEFS, row), want, "{row}");
    }
}

/// 点を式で書いても、微分してから入れる（文書 33 の TS6）。前は 2q・曲線の点・数列の項・並びの点・自作の関数の引数で、黙って 0 か誤りだった
#[test]
fn points_given_by_expressions() {
    // f_x = 2xy, f_y = x² + 2y, Δf = 2y + 2
    let s = sheet().def("c(t)=(t,2)").def("L=[(5,5),(1,2)]").def("M(p,q)=(p+q)/2").def("V(p)=@grad f(p)").def("J(p)=p-0.5 @grad f(p)").def("h(x,y,z)=xyz").def("W(p)=@lap f(2p)");
    check(
        &s,
        &[
            ("W((1,2))", &[10.0]),
            ("@grad f(2P)", &[16.0, 12.0]),
            ("@grad f(P+(1,0))", &[8.0, 8.0]),
            ("@grad f(P-(1,2))", &[0.0, 0.0]),
            ("@grad f(c(1))", &[4.0, 5.0]),
            ("@grad f(c(1))*c'(1)", &[4.0]),
            ("@grad f(L_(2))", &[4.0, 5.0]),
            ("@grad f(M(P,(1,4)))", &[6.0, 7.0]),
            ("@grad f(@mid(P,(1,4)))", &[6.0, 7.0]),
            ("@lap f(2P)", &[10.0]),
            ("@diff(x) f(2P)", &[16.0]),
            ("@diff(y) f(2P)", &[12.0]),
            ("@grad h(2(1,2,3))", &[24.0, 12.0, 8.0]),
            ("( @grad f)(2P)", &[16.0, 12.0]),
            ("V((1,2))", &[4.0, 5.0]),
            ("V(2P)", &[16.0, 12.0]),
            ("J((1,2))", &[-1.0, -0.5]),
            ("J(P)", &[-1.0, -0.5]),
        ],
    );
    // 点でないもの・成分の数が違うものは、値を出さない
    for row in ["@grad f(3)", "@grad f((1,2,3))", "V(3)", "V((1,2,3))"] {
        assert!(s.read(row).is_err(), "{row}: {:?}", s.read(row));
    }
    // 引数が 2 つの関数に点のまま渡す定義も、3 つ目の成分を黙って捨てない（どちらの引数でも、名前の付いた点でも）
    let t = sheet().def("U(p)=f(p)").def("B(a,p)=a+f(p)").def("E=(1,2,3)");
    check(&t, &[("U((1,2))", &[6.0]), ("B(1,(1,2))", &[7.0])]);
    for row in ["U((1,2,3))", "U(E)", "B(1,(1,2,3))", "B(1,E)"] {
        assert!(t.read(row).is_err(), "{row}: {:?}", t.read(row));
    }
    // 勾配降下の定義: x ← 0.8x, y ← 0.6y
    let s = Sets::new().set("line=true").def("f(x,y)=x^(2)+2y^(2)").def("p_0=(1,1)").def("p_(n+1)=p_(n)-0.1 @grad f(p_(n))");
    check(&s, &[("p_1", &[0.8, 0.6]), ("p_(10)", &[0.8f64.powi(10), 0.6f64.powi(10)]), ("@grad f(p_1)", &[1.6, 2.4])]);
}

/// 行列の成分を、番号を並べた字 A_{ij} で書く（文書 33 の TS6）。前は「行と列の番号で書いてください」の誤り
#[test]
fn matrix_entries_with_letters_side_by_side() {
    let s = Sets::new().set("line=true").def("A=⟦2,7;5,1⟧").def("B=⟦1,0,2;0,3,0⟧").def("v=(4,5,6)");
    check(
        &s,
        &[
            ("@sum(i,1,2) A_(ii)", &[3.0]),
            ("@sum(i,1,2) @sum(j,1,2) A_(ij)", &[15.0]),
            ("@sum(i,1,2) A_(1i)A_(i2)", &[21.0]),
            ("@sum(i,1,2) @sum(k,1,3) k B_(ik)", &[13.0]),
            // ベクトルの添字の積は、今までどおり番号の積
            ("@sum(i,1,1) v_(3i)", &[6.0]),
        ],
    );
    // 無い成分
    assert!(s.read("@sum(i,1,3) A_(ii)").is_err());
}

/// 読み方を注に書く。文の中・別の定義の中でも同じ値
#[test]
fn the_reading_is_told_and_works_inside_other_rows() {
    let s = sheet().def("p(a)=abs( @grad f(a,2))");
    let told = s.mesh("@diff(x) g(2)").ellipsis_reading();
    assert!(told.contains("微分してから") && told.contains(r"g\left(2\right)"), "{told}");
    assert!(!s.mesh("@diff(x) g(2x)").ellipsis_reading().contains("微分してから"));
    check(&s, &[("p(1)", &[41f64.sqrt()])]);
    truths(&s, &[("@diff(x) f(1,2)=4", true), ("@diff(x) g(2)=0", false), ("@grad f(1,2)=(4,5)", true), ("@grad f(1,2)=(4,6)", false)]);
}

/// N1 の方向微分: 向きは単位ベクトルに直す（(1,1,0)/√2）
#[test]
fn directional_derivatives_in_space() {
    // h = xyz, ∇h(1,2,3) = (6,3,2) → 9/√2。h = x+y+z なら 2/√2 = √2
    let s = Sets::new().solid().def("h(x,y,z)=xyz").def("l(x,y,z)=x+y+z").def("m(x,y,z)=x^(2)+yz");
    let root = 2f64.sqrt();
    check(
        &s,
        &[
            ("@at(@ddir((1,1,0)) h,x,1,y,2,z,3)", &[9.0 / root]),
            ("@ddir((1,1,0)) h(1,2,3)", &[9.0 / root]),
            ("( @ddir((1,1,0)) h)(1,2,3)", &[9.0 / root]),
            ("@ddir((1,1,0)) l(5,6,7)", &[root]),
            // ∇m(1,2,3) = (2,3,2)、(0,3,4)/5 との内積 17/5
            ("@ddir((0,3,4)) m(1,2,3)", &[17.0 / 5.0]),
        ],
    );
}

/// N2: ⌊x⌋・x mod m・sgn x は、微分が定数でも 1 次式ではない
#[test]
fn step_functions_are_not_linear_equations() {
    let s = Sets::new();
    for (row, same) in [
        ("floor(x)=1, y=2", "1<=x<2, y=2"),
        ("y=2, 1=floor(x)", "1<=x<2, y=2"),
        ("ceil(x)=1, y=2", "0<x<=1, y=2"),
        ("sign (x)=1, y=0", "x>0, y=0"),
        ("sign (y)=-1, x=1", "y<0, x=1"),
        ("floor(x)=0, x+y=1", "0<=x<1, x+y=1"),
        ("floor(x)=0, floor(y)=0", "0<=x<1, 0<=y<1"),
        ("floor(2x)=3, y=1", "1.5<=x<2, y=1"),
        ("⦃(x,y)∣floor(x)=1, y=2⦄", "⦃(x,y)∣1<=x<2, y=2⦄"),
    ] {
        s.same(row, same);
    }
    let segment = s.shape("floor(x)=1, y=2");
    assert!(same_points(&segment.ends, &[[1.0, 2.0, 0.0], [2.0, 2.0, 0.0]]), "{segment:?}");
    assert!(s.error("floor(x)=1.5, y=2").contains("解がありません"));
    // 本当の 1 次式は今までどおり
    assert!(s.error("x+y=1, 2x+2y=5").contains("矛盾"));
}

/// 合同式の連立は、1 つの合同式にまとまる（中国の剰余定理）
#[test]
fn congruences_are_solved_together() {
    let s = Sets::new().half(20.0);
    // x ≡ 1 (4), x ≡ 2 (5): 17, −3, …。x ≡ 2 (3), x ≡ 3 (5), x ≡ 2 (7): 23 (105)。2x ≡ 1 (3), x ≡ 0 (2): 2 (6)
    for (row, told, same) in [
        ("mod((x)-(1),4)=0,mod((x)-(2),5)=0", "x ≡ 17 (mod 20)", "mod(x-17,20)=0"),
        ("mod((y)-(2),3)=0,mod((y)-(3),5)=0,mod((y)-(2),7)=0", "y ≡ 23 (mod 105)", "mod(y-23,105)=0"),
        ("mod((2x)-(1),3)=0,mod((x)-(0),2)=0", "x ≡ 2 (mod 6)", "mod(x-2,6)=0"),
        ("x%%4=1,x%%5=2", "x ≡ 17 (mod 20)", "mod(x-17,20)=0"),
    ] {
        let kind = s.read(row).unwrap();
        assert!(kind.contains(told), "{row}: {kind}");
        s.same(row, same);
    }
    assert!(s.error("mod((x)-(1),4)=0,mod((x)-(2),6)=0").contains("両立しません"));
    // 2 つの文字なら格子の点: ±5 の箱で x = −3, 1, 5、y = −3, 2
    let points = Sets::new().shape("mod((x)-(1),4)=0,mod((y)-(2),5)=0").points;
    assert!([[-3.0, -3.0, 0.0], [1.0, 2.0, 0.0], [-3.0, 2.0, 0.0], [1.0, -3.0, 0.0]].iter().all(|p| points.iter().any(|q| (0..2).all(|k| (p[k] - q[k]).abs() < 1e-3))), "{points:?}");
}

/// N3: 複素数の成分の長さは √Σ|c|²
#[test]
fn lengths_of_complex_vectors() {
    let defs = ["v=(2,i)", "m=(1+i,1-i,1)"];
    let s = Sets::new().def(defs[0]).def(defs[1]).slider("a", 3.0);
    check(
        &s,
        &[
            ("@norm((1,i))", &[2f64.sqrt()]),
            ("@norm(v)", &[5f64.sqrt()]),
            ("abs(v)", &[5f64.sqrt()]),
            ("@norm(m)", &[5f64.sqrt()]),
            ("@norm(⟦1+i;1-i⟧)", &[2.0]),
            ("@norm((a,4i))", &[5.0]),
            ("@norm((3,4))", &[5.0]),
        ],
    );
    for (row, want) in [("@norm((1,i))", r"\sqrt{2}"), ("@norm(v)", r"\sqrt{5}"), ("abs(m)", r"\sqrt{5}")] {
        assert_eq!(exact(&defs, row), want, "{row}");
    }
}

/// N4: 測度の積分の中身が関数の名前なら、その名前は動く文字ではない。∫₀² (x + 3) = 8
#[test]
fn a_function_name_is_not_the_moving_letter() {
    for name in ["s", "t", "u", "v", "w", "k", "g"] {
        let def = format!("{name}(x)=x+3");
        let s = Sets::new().def(&def);
        for measure in ["{lambda}", "mu"] {
            check(&s, &[(&format!("@lebint([0,2]; {measure})({name})"), &[8.0])]);
        }
        assert_eq!(exact(&[&def], &format!("@lebint([0,2]; {{lambda}})({name})")), "8", "{name}");
    }
    // 定義していなければ、今までどおり動く文字: ∫₀² t dλ = 2
    check(&Sets::new(), &[("@lebint([0,2]; {lambda})(t)", &[2.0]), ("@lebint([0,2]; {lambda})(s^(2))", &[8.0 / 3.0])]);
}

/// N5: 大きなべきの余りは、余りを取りながら計算する
#[test]
fn remainders_of_big_integers() {
    // 5⁶ ≡ 1 (7) → 5¹⁰⁰ ≡ 5⁴ ≡ 2。7⁴ ≡ 1 (10) → 7²²² ≡ 49 ≡ 9。3 の位数は 7 で 6 → 3⁵⁰ ≡ 9 ≡ 2
    let s = Sets::new().def("a_(n)=3^(n)%%7").slider("p", 100.0);
    check(
        &s,
        &[
            ("5^(100)%%7", &[2.0]),
            ("7^(222)%%10", &[9.0]),
            ("(5^(100)+1)%%7", &[3.0]),
            ("5^(p)%%7", &[2.0]),
            ("9007199254740993%%2", &[1.0]),
            ("3^(-1)%%11", &[4.0]),
            ("3^(-2)%%11", &[5.0]),
            ("a_50", &[2.0]),
            // 1 周期 3+2+6+4+5+1 = 21 が 6 回と、3+2+6+4
            ("@sum(n,1,40) (3^(n)%%7)", &[141.0]),
            ("17%%5", &[2.0]),
            ("2^(-1)%%1", &[0.5]),
        ],
    );
    assert!(s.error("2^(-1)%%4").contains("逆元がありません"));
    for (row, want) in [("9007199254740993%%2", "1"), ("3^(-1)%%11", "4"), ("5^(100)%%7", "2")] {
        assert_eq!(exact(&[], row), want, "{row}");
    }
    truths(&s, &[("mod((3^(40))-(4),7)=0", true), ("mod((3^(-1))-(4),11)=0", true), ("mod((5^(100))-(3),7)=0", false)]);
}

const MATRICES: [&str; 6] = ["A=⟦2,1;1,2⟧", "B=⟦1,0;0,1⟧", "C=⟦0,1;2,3⟧", "R=⟦0,-1;1,0⟧", "S=⟦1,1;1,1⟧", "H=⟦1,1/2,1/3;1/2,1/3,1/4;1/3,1/4,1/5⟧"];

fn matrices() -> Sets {
    MATRICES.iter().fold(Sets::new(), |s, d| s.def(d))
}

/// N6: 正定値の順序。A の固有値は 1, 3、S は 0, 2、ヒルベルト行列 H は正定値
#[test]
fn the_order_of_symmetric_matrices() {
    let s = matrices().slider("c", 0.5);
    truths(
        &s,
        &[
            ("A≻0", true),
            ("A≽0", true),
            ("A≽B", true),
            ("A≻B", false),
            ("B≼A", true),
            ("A≻2I", false),
            ("A≻cI", true),
            ("0≺A", true),
            ("A≺0", false),
            ("S≽0", true),
            ("S≻0", false),
            ("H≻0", true),
            ("A^(T)A≻0", true),
        ],
    );
    let kind = s.read("C≻0").unwrap();
    assert!(kind.contains("対称行列ではない"), "{kind}");
    assert!(s.error("A≻1").contains("比べられません"));
    // 点の成分ごとの順序は、今までどおり
    truths(&Sets::new(), &[("(1,2)≼(3,4)", true)]);
}

/// N6: 行列の等式は、成分が全部同じか。ケイリー・ハミルトン: A² − 4A + 3I = O、R⁴ = I
#[test]
fn equations_between_matrices_are_statements() {
    let s = matrices().slider("a", 0.7);
    truths(
        &s,
        &[
            ("AB=BA", true),
            ("AC=CA", false),
            ("AC≠CA", true),
            ("AB≠BA", false),
            ("A^(2)-4A+3I=O", true),
            ("A^(2)-4A+3I=0", true),
            ("A^(2)-3A+2I=O", false),
            ("R^(4)=I", true),
            ("R^(2)=I", false),
            ("R^(2)=-I", true),
            ("A^(T)=A", true),
            ("AA^(-1)=I", true),
            ("A ⟦1;1⟧ = ⟦3;3⟧", true),
            ("⟦cos(a),-sin(a);sin(a),cos(a)⟧ ⟦cos(a),sin(a);-sin(a),cos(a)⟧=I", true),
        ],
    );
    // 未知数のある式は方程式のまま: A(x, y) = (3, 3) は点 (1, 1)
    assert!(!s.read("A(x,y)=(3,3)").unwrap().contains("成り立"));
    // 定義の行も、定義のまま
    assert!(!Sets::new().solid().def("F(x,y,z)=(1,0,0)").read("F(x,y,z)=(1,0,0)").unwrap().contains("成り立"));
    assert!(s.read("A=⟦2,1;1,2⟧").unwrap().starts_with("A の定義"));
}

/// N6: ベクトルで書いた微分方程式は、成分ごとに書いたものと同じ解曲線
#[test]
fn vector_differential_equations_are_split() {
    let s = Sets::new().def("M=⟦0,1;-1,0⟧");
    let bits = |row: &str| s.shape(row).bits;
    let plain = bits("x'=y, y'=-x");
    for row in ["@diff(t) ⟦x;y⟧ = ⟦0,1;-1,0⟧ ⟦x;y⟧", "@diff(t) (x,y)=(y,-x)", "⟦x';y'⟧ = ⟦0,1;-1,0⟧ ⟦x;y⟧", "(x',y')=(y,-x)", "⟦x';y'⟧ =M ⟦x;y⟧", "@diff(t) (x,y)=M(x,y)"] {
        assert_eq!(s.read(row).unwrap(), s.read("x'=y, y'=-x").unwrap(), "{row}");
        assert_eq!(bits(row), plain, "{row}");
        assert!(exact(&["M=⟦0,1;-1,0⟧"], row).contains(r"\cos t"), "{row}");
    }
    s.same("@diff(t) (x,y)=(y,-sin(x))", "x'=y, y'=-sin(x)");
}

/// N6: ‖A‖ = ‖A‖₂ = 最大の特異値、‖A‖_F = √Σa²。C = ⟦0,1;2,3⟧ の CᵀC = ⟦4,6;6,10⟧、σ² = 7 ± √45
#[test]
fn norms_of_matrices() {
    let s = matrices();
    let sigma = (7.0 + 45f64.sqrt()).sqrt();
    check(
        &s,
        &[
            ("@norm(A)", &[3.0]),
            ("@lpnorm(A,2)", &[3.0]),
            ("@lpnorm(A,F)", &[10f64.sqrt()]),
            ("@norm(C)", &[sigma]),
            ("@lpnorm(C,2)", &[sigma]),
            ("@lpnorm(C,F)", &[14f64.sqrt()]),
            ("@lpnorm(C,1)", &[4.0]),
            ("@lpnorm(C,∞)", &[5.0]),
            ("@norm(A+I)", &[4.0]),
            // ベクトルは今までどおり
            ("@lpnorm((3,4),1)", &[7.0]),
        ],
    );
    for (row, want) in [("@norm(A)", "3"), ("@lpnorm(A,2)", "3"), ("@lpnorm(A,F)", r"\sqrt{10}"), ("@norm(A+I)", "4"), ("@lpnorm(C,∞)", "5")] {
        assert_eq!(exact(&MATRICES, row), want, "{row}");
    }
}

/// N6: 単位行列・転置の入った行列の値
#[test]
fn values_of_matrix_expressions() {
    let m = |a: &str| format!(r"\begin{{pmatrix}}{a}\end{{pmatrix}}");
    for (row, want) in [
        ("A+I", r"3 & 1\\1 & 3"),
        ("I-A", r"-1 & -1\\-1 & -1"),
        ("A^(2)-4A+4I", r"1 & 0\\0 & 1"),
        ("C^(T)", r"0 & 2\\1 & 3"),
        ("C^(T)C", r"4 & 6\\6 & 10"),
        ("(A+I)^(T)", r"3 & 1\\1 & 3"),
    ] {
        assert_eq!(exact(&MATRICES, row), m(want), "{row}");
    }
}

/// N7: 求積の点が細い山に 1 つも入らないと、0 をよい精度の答えとして返していた
#[test]
fn integrals_find_narrow_peaks() {
    let s = Sets::new();
    let root = std::f64::consts::PI.sqrt();
    check(
        &s,
        &[
            ("@int(t,-100000,100000)(e^(-t^(2)))", &[root]),
            ("@int(t,100000,-100000)(e^(-t^(2)))", &[-root]),
            ("@int(x,-∞,∞)(e^(-(x-200)^(2)))", &[root]),
            ("@int(x,-∞,∞)(e^(-x^(2)+400x-40000))", &[root]),
            ("@int(t,0,100000)(e^(-(t-777)^(2)))", &[root]),
            // 山が 2 つ
            ("@int(t,-100000,100000)(e^(-t^(2))+e^(-(t-500)^(2)))", &[2.0 * root]),
            ("@int(t,0,1000000)(te^(-t))", &[1.0]),
            ("@int(t,-1000,1000)(1/(1+t^(2)))", &[2.0 * 1000f64.atan()]),
            // 山でない式は今までどおり: 5·10⁴ − sin(2·10⁵)/4
            ("@int(t,0,100000)(sin^(2)(t))", &[50000.0 - 200000f64.sin() / 4.0]),
        ],
    );
    check(&s, &[("@lim(x,∞) @int(t,-∞,x)(e^(-t^(2)))", &[root]), ("@lim(x,∞) @int(t,0,x)(e^(-(t-200)^(2)))", &[root])]);
    truths(&s, &[("@int(t,-100000,100000)(e^(-t^(2))) =0", false), ("@lim(x,∞) @int(t,-∞,x)(e^(-t^(2))) = sqrt(pi)", true)]);
    // 厳密値の欄が、見落とした 0 から形を推定しない
    let r = graph_core::exact_eval("@int(x,-∞,∞)(e^(-(x-200)^(2)))", "", "", &[], "", 0.0);
    assert!(r.latex() != "0", "{}", r.latex());
}

/// N8: 決めていない u の Δu は 0 でない
#[test]
fn undefined_functions_are_named() {
    let s = Sets::new();
    for row in ["@lap u=-1", "@lap u=0", "@div u=0", "@grad u", "@diff(x) u=0"] {
        let e = s.error(row);
        assert!(e.contains("u が決まっていません"), "{row}: {e}");
    }
    // 決めてあれば確かめる: Δ(x² + y²) = 4
    let s = s.def("u(x,y)=x^(2)+y^(2)");
    assert!(s.read("@lap u").is_ok());
    assert_eq!(exact(&["u(x,y)=x^(2)+y^(2)"], "@lap u(x,y)"), "4");
}

/// N8: くり返しの合成 f^{∘3}(1) = f(f(f(1))) = 15
#[test]
fn iterated_functions() {
    let defs = ["f(x)=2x+1", "h(x)=4x(1-x)", "F(x,y)=(y,x+y)"];
    let s = defs.iter().fold(Sets::new(), |s, d| s.def(d)).slider("n", 5.0);
    check(
        &s,
        &[
            ("f^(∘3)(1)", &[15.0]),
            ("f^(∘0)(7)", &[7.0]),
            ("f^(∘n)(0)", &[31.0]),
            // フィボナッチ: (0,1) → (1,1) → (1,2) → (2,3) → (3,5)
            ("F^(∘4)(0,1)", &[3.0, 5.0]),
            ("f^(∘2)(1)+1", &[8.0]),
            ("h^(∘2)(1/4)", &[0.75]),
        ],
    );
    assert_eq!(exact(&defs, "f^(∘3)(x)"), "8x+7");
    assert!(s.error("f^(∘(-1))(2)").contains("0 から 1000"));
    assert!(s.error("h^(∘40)(x)").contains("大きくなりすぎます"));
    // f^3(1) は今までどおり累乗
    check(&s, &[("f^(3)(1)", &[27.0])]);
}

/// N8: φ・θ・ρ・t の名前の関数
#[test]
fn greek_letters_can_name_functions() {
    for name in ["phi", "theta", "rho", "t"] {
        let def = format!("{name}(x)=x^(2)+1");
        let s = Sets::new().def(&def);
        assert!(s.read(&def).unwrap().contains("の定義"), "{name}");
        check(&s, &[(&format!("{name}(3)"), &[10.0]), (&format!("@int(x,0,1)({name}(x))"), &[4.0 / 3.0])]);
        s.same(&format!("y={name}(x)"), "y=x^(2)+1");
    }
    // t(x) を決めても、組の中の括弧の無い t は媒介変数
    let s = Sets::new().def("t(x)=x+3");
    s.same("(cos(t),sin(t))", "(cos(t)+0,sin(t))");
}
