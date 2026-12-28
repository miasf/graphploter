//! 行列・ベクトル・多変数の微積分・幾何の答えを、別の方法（sympy の正確な計算・手計算）で出した答えと突き合わせる。
//!
//! 真偽の表 `data/checked_linear.tsv` は、`core/scripts/qa7` の生成の台本（種は固定）から作った。表を作り直す・行を増やすときは
//! `scripts/qa7/run.py` の頭の説明のとおりに流す。ここに書いた行は、見つけた間違いの根ごとの組
#[path = "common/rows.rs"]
mod rows;

use rows::{check, Sets};

fn read(defs: &[&str], row: &str) -> String {
    defs.iter().fold(Sets::new().set("line=true"), |s, d| s.def(d)).read(row).unwrap_or_else(|e| format!("誤り: {e}"))
}

#[test]
fn every_generated_statement_gets_the_right_answer() {
    rows::check_statements(include_str!("data/checked_linear.tsv"), include_str!("data/checked_linear.txt"));
}

/// ∫・Σ・微分の文字と同じ名前のスライダーがあっても、中のベクトルの長さはスライダーの値の数にならない。
/// 前は $\int_0^1\lVert(s,1)\rVert ds$ が、$s=0.5$ のスライダーの下で $\sqrt{1.25}$ になっていた
#[test]
fn bound_letters_are_not_sliders() {
    check(&[
        ("$s=0.5", "@int(s,0,1)(@norm((s,1)))", "~1.147793574696319"),
        ("$s=0.5", "@at(@diff(s) @norm((s,1)),s,2)", "~0.8944271909999159"),
        ("$s=0.5 ; r(s)=(s^(2),1)", "@at(@diff(s) @norm(r(s)),s,2)", "~3.8805700005813275"),
        ("$s=0.5", "@sum(s,1,3)(@norm((s,1)))", "~6.812559200041264"),
        ("$s=0.5", "@at(@norm((s,1)),s,3)", "~3.1622776601683795"),
        ("$s=0.5", "@int(s,0,1)(@tr(⟦s,1;1,s⟧))", "~1"),
        // 範囲の側に書いた同じ文字は、スライダーの値
        ("$s=2", "@int(s,0,s)(@norm((s,0)))", "~2"),
        // 束縛していないスライダーは、今までどおり今の値
        ("$s=2", "@norm((s,0))", "~2"),
        ("$s=2", "@int(t,0,1)(@norm((s,0)))", "~2"),
        ("r(t)=(t,t^(2),1)", "@at(@diff(t) @norm(r(t)) ^(2),t,2)=36", "真"),
        ("r(t)=(t,t^(2),1)", "@at(@diff(t) @norm(r(t)) ^(2),t,2)=35", "偽"),
        ("", "@at(@diff(t) @norm((t,1)),t,1)=1/sqrt(2)", "真"),
    ]);
}

/// 重なった固有値のスペクトル半径（前は 1.9999999… になって、ρ(A)=2 が偽）
#[test]
fn spectral_radius_of_defective_matrices() {
    let a = "A=⟦-3/2,-5/2,-3/2;1/2,-1/2,1/2;-2,-2,-2⟧";
    check(&[
        (a, "{rho} (A)=2", "真"),
        (a, "{rho} (A)=2.0000001", "偽"),
        ("A=⟦5,1,0;0,5,1;0,0,5⟧", "{rho} (A)=5", "真"),
        ("A=⟦0,-2,0;2,0,0;0,0,1⟧", "{rho} (A)=2", "真"),
        ("A=⟦0,-2,0;2,0,0;0,0,1⟧", "{rho} (A)=1", "偽"),
        ("A=⟦1,1,0;1,0,0;0,0,1⟧", "{rho} (A)=(1+sqrt(5))/2", "真"),
        ("A=⟦0,1,0;0,0,1;0,0,0⟧", "{rho} (A)=0", "真"),
    ]);
}

/// 逆行列を通した有理数の行列の階数（前は丸めの残り 10⁻¹⁷ を 0 でないと数えた）
#[test]
fn rank_after_inverses() {
    let a = "A=⟦1,2;3,-4⟧";
    let c = "C=⟦-3,-3;3,-2⟧ ; P=C(C^(T)C)^(-1)C^(T)";
    check(&[
        (a, "@rank(AA^(-1)-I)=0", "真"),
        (a, "@rank(I-A^(-1)A)=0", "真"),
        (a, "@rank(AA^(-1)-I)=1", "偽"),
        (a, "@dim(@ker(AA^(-1)-I))=2", "真"),
        (a, "@rank(AA^(-1)-2I)=2", "真"),
        (c, "@rank(I-P)=0", "真"),
        (c, "@rank(P)=2", "真"),
        ("A=⟦1;2⟧", "@rank(A^(T)A)=1", "真"),
        ("A=⟦0;0⟧", "@rank(A^(T)A)=0", "真"),
        ("A=⟦0;0⟧", "@rank(A^(T)A)=1", "偽"),
    ]);
}

/// 対角化できるかは、数の範囲で変わるときに黙って決めない
#[test]
fn diagonalizable_over_which_numbers() {
    let turn = "A=⟦0,-1;1,0⟧";
    assert!(read(&[turn], "A は対角化可能").starts_with("数の範囲で変わる"), "{}", read(&[turn], "A は対角化可能"));
    assert!(read(&[turn], "A は ℂ 上で対角化可能").starts_with("成り立つ（真）"));
    assert!(read(&[turn], "A は ℝ 上で対角化可能").starts_with("成り立たない（偽）"));
    // 固有値が無理数・3 次の既約多項式の根でも
    assert!(read(&["A=⟦1,1;1,0⟧"], "A は対角化できる").starts_with("成り立つ（真）"));
    assert!(read(&["A=⟦0,0,1;1,0,3;0,1,0⟧"], "A は対角化できる").starts_with("成り立つ（真）"), "λ³ − 3λ − 1 の根は 3 つとも実数");
    assert!(read(&["A=⟦1,2,3;4,5,6⟧"], "A は対角化可能").contains("正方行列でない"));
}

/// 曲率・捩率の記号は、曲線の行が 1 つのときだけ。自分で決めた κ・行列の条件数 κ(A) は、そのまま
#[test]
fn curvature_letters() {
    let helix = "r(t)=(3 cos t,3 sin t,4t)";
    check(&[
        (helix, "{kappa} (0)=3/25", "真"),
        (helix, "{kappa} (0)=4/25", "偽"),
        (helix, "tau (2)=4/25", "真"),
        (helix, "tau (2)=3/25", "偽"),
        ("r(t)=(2 cos t,3 sin t)", "{kappa} (0)=2/9", "真"),
        ("r(t)=(2 cos t,3 sin t)", "{kappa} (pi/2)=3/4", "真"),
        ("r(t)=(2 cos t,3 sin t)", "{kappa} (0)=3/4", "偽"),
        ("r(t)=(t,t^(2)) ; A=⟦2,0;0,1⟧", "{kappa} (A)=2", "真"),
    ]);
    assert!(read(&[helix, "c(t)=(t,t^(2),0)"], "{kappa} (0)=3/25").contains("どの曲線"));
}

/// 平面・直線・半空間までの距離
#[test]
fn distances_to_flats() {
    let p = "p=(1,2,3)";
    let with = |h: &str| format!("{p} ; H={h}");
    let rows = [
        ("⦃(x,y,z)∣x+2y+2z=2⦄", "d(p,H)=3", "真"),
        ("⦃(x,y,z)∣x+2y+2z=2⦄", "d(p,H)=9", "偽"),
        ("⦃(x,y,z)∣x=0, y=0⦄", "d(p,H)=sqrt(5)", "真"),
        ("⦃(x,y,z)∣x+y=1, x-y=1⦄", "d(p,H)=2", "真"),
        ("⦃(x,y,z)∣x+2y+2z<=20⦄", "d(p,H)=0", "真"),
        ("⦃(x,y,z)∣x+2y+2z<=2⦄", "d(p,H)=3", "真"),
        ("⦃(t,0,0)∣t∈ℝ⦄", "d(p,H)=sqrt(13)", "真"),
        ("⦃(1+t,t,2t)∣t∈ℝ⦄", "d(p,H)=sqrt(7/3)", "真"),
        ("⦃(1+t,t,2t)∣t∈ℝ⦄", "d(p,H)=sqrt(5)", "偽"),
    ];
    for (h, row, want) in rows {
        assert_eq!(rows::wrong(&with(h), row, want), None, "{h} {row}");
    }
}

/// 画面は、読む行そのものも一覧に入れて渡す。主張の行 $d(p,H)=3$ が、d の定義と読まれないように
#[test]
fn claims_are_not_definitions_of_the_distance() {
    let (p, q, h) = ("p=(1,2,3)", "q=(1,-1,7)", "H=⦃(x,y,z)∣x+2y+2z=2⦄");
    for (row, want) in [("d(p,H)=3", "成り立つ（真）"), ("d(p,H)=4", "成り立たない（偽）"), ("d(p,q)=5", "成り立つ（真）"), ("d(p,q)=6", "成り立たない（偽）")] {
        let got = read(&[p, q, h, row], row);
        assert!(got.starts_with(want), "{row}: {got}");
    }
    // 命令の値の主張も。前は adj(A)=M が adj の定義と読まれて、どんな M でも真だった
    let a = "A=⟦1,2;3,4⟧";
    for (row, want) in [
        ("{adj} (A)=⟦4,-2;-3,1⟧", "成り立つ（真）"),
        ("{adj} (A)=⟦4,-2;-3,2⟧", "成り立たない（偽）"),
        ("{pinv} (A)=⟦1,0;0,1⟧", "成り立たない（偽）"),
        ("{rref} (A)=⟦1,0;0,1⟧", "成り立つ（真）"),
        ("{rref} (A)=⟦1,0;0,2⟧", "成り立たない（偽）"),
        ("{vec} (A)=(1,3,2,4)", "成り立つ（真）"),
        ("{vec} (A)=(1,3,2,5)", "成り立たない（偽）"),
    ] {
        let got = read(&[a, row], row);
        assert!(got.starts_with(want), "{row}: {got}");
    }
    let t = ["A=(0,0)", "B=(4,0)", "C=(0,3)"];
    for (row, want) in [("{lambda} ({conv} (A,B,C))=6", "成り立つ（真）"), ("{lambda} ({conv} (A,B,C))=5", "成り立たない（偽）")] {
        let got = read(&[t[0], t[1], t[2], row], row);
        assert!(got.starts_with(want), "{row}: {got}");
    }
    // 自分で決めた距離は、その定義
    check(&[("d(a,b)=abs(a-b)^(2)", "d(1,3)", "~4"), ("d((a,b),(c,e))=abs(a-c)+abs(b-e)", "d((1,2),(2,4))", "~3")]);
}

/// べきの極限: 収束しないものに、値も「真」も答えない
#[test]
fn limits_of_powers() {
    check(&[
        ("A=⟦1/2,1;0,1/3⟧", "@lim(n,∞) A^(n)=O", "真"),
        ("P=⟦1/5,3/5;4/5,2/5⟧", "@lim(n,∞) P^(n)=⟦3/7,3/7;4/7,4/7⟧", "真"),
        ("P=⟦1/5,3/5;4/5,2/5⟧", "@lim(n,∞) P^(n)=⟦3/7,3/7;4/7,5/7⟧", "偽"),
        ("P=⟦1/5,3/5;4/5,2/5⟧", "@lim(n,∞) P^(n+1)=⟦3/7,3/7;4/7,4/7⟧", "真"),
    ]);
    for a in ["A=⟦2,0;0,0⟧", "A=⟦0,1;1,0⟧", "A=⟦1,1;0,1⟧", "A=⟦0,-1;1,0⟧", "A=⟦-4/3,0,2/3;-28/3,4,26/3;-2/3,0,1/3⟧"] {
        let got = read(&[a], "@lim(n,∞) A^(n)=O");
        assert!(got.contains("極限はありません") || got.contains("（偽）"), "{a}: {got}");
    }
}

/// 集合に書いた四面体の積分も、条件を並べて書いたのと同じ累次積分に（前は数値の道に落ちて、終わらないことがあった）
#[test]
fn integrals_over_simplices() {
    check(&[
        ("V=⦃(x,y,z)∣x>=0, y>=0, z>=0, x+y+z/3<=1⦄", "@intset((x,y,z),(x,y,z)∈V; {d_x},{d_y},{d_z})(x+2y)", "~0.375"),
        ("V=⦃(x,y,z)∣x>=0, y>=0, z>=0, x/3+y/3+z/2<=1⦄", "@intset((x,y,z),(x,y,z)∈V; {d_x},{d_y},{d_z})(x+2y)", "~6.75"),
        ("V=⦃(x,y,z)∣x^(2)+y^(2)<=4, 0<=z<=3⦄", "@intset((x,y,z),(x,y,z)∈V; {d_x},{d_y},{d_z})(x^(2)+y^(2))", "~75.39822368615503"),
        ("D=⦃(x,y)∣x>=0, y>=0, 2x+y<=2⦄", "@intset((x,y),(x,y)∈D; {d_x},{d_y})(1)", "~1"),
    ]);
}

/// 座標の名前の関数で書いたヤコビアンと、2 点の距離
#[test]
fn jacobians_of_named_coordinates() {
    let c = "x(u,v)=u^(2)-v^(2) ; y(u,v)=2uv";
    let polar = "x(r,theta)=r cos theta ; y(r,theta)=r sin theta";
    check(&[
        (c, "@det(@jacobianof((x,y),u,v))=4u^(2)+4v^(2)", "真"),
        (c, "@det(@jacobianof((x,y),u,v))=4u^(2)-4v^(2)", "偽"),
        (polar, "@det(@jacobianof((x,y),r,theta))=r", "真"),
        ("A=(1,2,3) ; B=(1,-1,7)", "d(A,B)=5", "真"),
        ("A=(1,2,3) ; B=(1,-1,7)", "d(A,B)=7", "偽"),
        ("S(u,v)=(u cos v,u sin v,u^(2))", "@int(v,0,2pi)(@int(u,0,1)(@norm(S_(u)×S_(v))))", "~5.330413500268972"),
        ("S(u,v)=(u cos v,u sin v,2u)", "@int(v,0,2pi)(@int(u,0,3)(@norm(S_(u)×S_(v))))=9sqrt(5)pi", "真"),
        ("S(u,v)=(u cos v,u sin v,2u)", "@int(v,0,2pi)(@int(u,0,3)(@norm(S_(u)×S_(v))))=18sqrt(5)pi", "偽"),
    ]);
}

/// ベクトル解析の恒等式: 多項式でない場でも、式のまま 0 なら真。そうでなければ外れる点を注に
#[test]
fn identities_of_fields() {
    let f = "F(x,y,z)=(2y^(2)z-3,3x^(2)y+3x,-2xy^(2)+2e^(xy))";
    let g = "f(x,y,z)=z^(2)-ln(1+(x^(2)+y)^(2))";
    for row in ["@div(@rot F)=0", "@rot(@grad f)=0", "@div(fF)=@grad f·F+f @div F"] {
        assert!(read(&[f, g], row).starts_with("成り立つ（真）"), "{row}: {}", read(&[f, g], row));
    }
    for row in ["@rot F=0", "@div(fF)=@grad f·F-f @div F", "@div(@rot F)=1"] {
        let got = read(&[f, g], row);
        assert!(!got.contains("（真）"), "{row}: {got}");
    }
}

/// 残り: 今の答えと、原因の見込み
mod not_yet {
    use super::*;

    #[test]
    #[ignore = "座標の文字と同じ名前の列ベクトル w を使って決めた行列 H が、座標の関数の定義と読まれる（@det(H) と括弧を書けば読める）"]
    fn matrices_made_of_a_column_named_like_a_coordinate() {
        check(&[("w=⟦0;-2⟧ ; H=I-2((ww^(T))/(w^(T)w))", "@det H=-1", "真")]);
    }

    #[test]
    #[ignore = "ベクトルの勾配の等式を条件に書いた集合は、成分ごとの連立にならない（組は式の中では使えません）"]
    fn sets_of_critical_points() {
        check(&[("f(x,y)=x^(2)+xy+4x+y^(2)+5y+7", "⦃(x,y)∣@grad f(x,y)=0⦄=⦃(-1,-2)⦄", "真")]);
    }

    #[test]
    #[ignore = "1 次の写像で写した集合の面積 λ(f([0,1]²))。写像に区間の直積を 1 つの引数で渡す読みが無い"]
    fn area_of_an_image() {
        check(&[("f(x,y)=(-y,-3x-2y)", "{lambda} (f([0,1]^(2)))=3", "真")]);
    }

    #[test]
    #[ignore = "数の不等式 2 つを ∧ でつないだ行で、片方が偏微分の添字の点での値だと、図の式と読まれる"]
    fn second_derivative_test_as_one_statement() {
        check(&[("f(x,y)=x^(2)+xy+y^(2)", "@det H_(f)(0,0)>0∧f_(xx)(0,0)>0", "真")]);
    }

    #[test]
    #[ignore = "√((2t²+1)²·9) の原始関数が見つからず、近い値としか言えない（値は合っている）"]
    fn lengths_with_perfect_squares() {
        check(&[("r(t)=(3t,3t^(2),2t^(3))", "@int(t,0,2)(@norm(r'(t)))=22", "真")]);
    }

    #[test]
    #[ignore = "円周の上の 1 次式の最大 |∇f|r が式で決まらず、近い値としか言えない（値は合っている）"]
    fn largest_value_of_a_linear_form_on_a_circle() {
        check(&[("f(x,y)=3x+y", "@supof(⦃f(x,y)∣x^(2)+y^(2)=1⦄)=sqrt(10)", "真")]);
    }
}
