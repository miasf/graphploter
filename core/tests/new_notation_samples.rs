//! 最近読めるようになった書き方のサンプル（web/src/lib/samples/declared.ts）と同じ形の行を、名前・数を変えて確かめる。
//! 答えは手計算で、正しい主張と間違った主張の対
#[path = "common/sets.rs"]
mod sets;

use sets::Sets;

fn read(rows: &[&str]) -> String {
    let (row, defs) = rows.split_last().unwrap();
    defs.iter().fold(Sets::new().set("line=true"), |s, d| s.def(d)).read(row).unwrap_or_else(|e| format!("誤り: {e}"))
}

#[track_caller]
fn all(defs: &[&str], rows: &[(&str, bool)]) {
    for (row, want) in rows {
        let got = read(&[defs, &[*row]].concat());
        assert!(got.contains(if *want { "（真）" } else { "（偽）" }), "{defs:?} のとき {row}: {got}（正しくは {want}）");
    }
}

#[track_caller]
fn says(rows: &[&str], part: &str) {
    let got = read(rows);
    assert!(got.contains(part), "{rows:?}: {got}（「{part}」が入るはず）");
}

#[test]
fn fields_made_from_square_roots() {
    all(&["K=ℚ(sqrt(2),sqrt(5))"], &[("[K:ℚ]=4", true), ("[K:ℚ]=2", false), ("sqrt(10)∈K", true), ("sqrt(6)∈K", false), ("(1)/(sqrt(2)+sqrt(5))∈K", true), ("sqrt(3)∈K", false)]);
    all(&[], &[
        ("ℚ(sqrt(3)+sqrt(7))=ℚ(sqrt(3),sqrt(7))", true),
        ("ℚ(sqrt(3))=ℚ(sqrt(3),sqrt(7))", false),
        ("ℚ(sqrt(12))=ℚ(sqrt(3))", true),
        ("ℚ(sqrt(6))=ℚ(sqrt(3))", false),
    ]);
}

/// 根号の符号を替える写像は積を保ち、係数を 3 倍する写像は和だけを保つ
#[test]
fn maps_that_keep_products() {
    let (sum, product) = ("@forall(u∈ℚ(sqrt(3))) @forall(v∈ℚ(sqrt(3))) {rho}(u+v)={rho}(u)+{rho}(v)", "@forall(u∈ℚ(sqrt(3))) @forall(v∈ℚ(sqrt(3))) {rho}(uv)={rho}(u){rho}(v)");
    all(&["{rho}(a+b sqrt(3))=a-b sqrt(3)"], &[(sum, true), (product, true), ("{rho}((2+sqrt(3))^(2))=7-4sqrt(3)", true), ("{rho}((2+sqrt(3))^(2))=7+4sqrt(3)", false)]);
    all(&["{rho}(a+b sqrt(3))=a+3b sqrt(3)"], &[(sum, true), (product, false)]);
}

/// u = 2e^{3t}・sin(2t)/2・1/(1 − 3t)
#[test]
fn integral_equations_with_coefficients() {
    all(&["u(t)=2+3@int(s,0,t)(u(s))"], &[("u(1)=2e^(3)", true), ("u(1)=2e^(2)", false)]);
    all(&["u(t)=t-4@int(s,0,t)((t-s)u(s))"], &[("u( pi /4)=1/2", true), ("u( pi /4)=1", false)]);
    all(&["u(t)=1+3@int(s,0,t)(u(s)^(2))"], &[("u(1/6)=2", true), ("u(1/6)=3", false)]);
}

/// 余り 6 の群: 部分群 {0,2,4} の剰余類なら位相群、{0,1,2} と {3,4,5} では違う
#[test]
fn open_sets_that_fit_addition() {
    let g = "G=ℤ/6ℤ";
    all(&[g, "T=(⦃∅,⦃0,2,4⦄,⦃1,3,5⦄,G⦄)"], &[("(G,+,T)", true)]);
    all(&[g, "T=(⦃∅,⦃0,1,2⦄,⦃3,4,5⦄,G⦄)"], &[("(G,+,T)", false)]);
}

/// 写像 {1,2} → {1,2,3} は 9 個。f(1) ≤ f(2) が 6 個、f(1) > f(2) が 3 個
#[test]
fn values_of_all_maps() {
    let (x, y) = ("X=(⦃1,2⦄)", "Y=(⦃1,2,3⦄)");
    says(&[x, y, "⦃(f(1),f(2))∣(f∈Y^(X))⦄"], "9 個");
    says(&[x, y, "⦃(f(1),f(2))∣(f∈Y^(X))∧(f(1)<=f(2))⦄"], "6 個");
    says(&[x, y, "⦃(f(1),f(2))∣(f∈Y^(X))∧(f(1)>f(2))⦄"], "3 個");
}

/// det は 3・3・2
#[test]
fn matrices_related_by_their_determinants() {
    all(&["X∼Y⇔@det X=@det Y", "P=⟦2,1;1,2⟧", "Q=⟦3/2,0;0,2⟧", "R=⟦1,0;0,2⟧"], &[("P∼Q", true), ("P∼R", false)]);
}

/// 宣言した文字の等式と、x + iy で書いた等式は同じ点・同じ曲線
#[test]
fn declared_letters_draw_the_same_picture() {
    let points = |rows: &[&str], flat: bool| {
        graph_core::mesh::set_fixed_timing(true);
        graph_core::definitions(&rows.join("\n"));
        graph_core::view_settings("");
        let r = graph_core::plot(
            rows[rows.len() - 1], &[-4.0, 4.0, -4.0, 4.0, -4.0, 4.0], 100, 60, "t,u,v", &[0.0, 1.0, 0.0, 1.0, 0.0, 1.0], "", &[], "", 4, &[0, 1, 2], &[0.0; 4], &[f64::NAN; 8], "", &[], 16, &[0.0; 10], &[0.0; 5], 0.0, 0, false, flat, 1, false, 0,
        )
        .unwrap_or_else(|_| panic!("{rows:?} が描けない"));
        let mut at: Vec<[i64; 3]> = r.positions().chunks_exact(3).filter(|p| p[0].is_finite()).map(|p| std::array::from_fn(|k| (f64::from(p[k]) * 1e4).round() as i64)).collect();
        at.sort_unstable();
        at.dedup();
        at
    };
    for (declared, letter, written, other) in [
        ("p∈ℂ", "p^(3)=8", "(x+i y)^(3)-8=0", "(x+i y)^(3)+8=0"),
        ("p∈ℂ", "p^(3)+4p^(2)+5p+2=0", "(x+i y)^(3)+4(x+i y)^(2)+5(x+i y)+2=0", "(x+i y)^(3)+4(x+i y)^(2)+5(x+i y)+3=0"),
        ("(p,q)∈ℂ^(2)", "p^(3)+q^(3)=2", "(x+i y)^(3)+(z+i w)^(3)=2", "(x+i y)^(3)+(z+i w)^(3)=3"),
    ] {
        // 複素数 1 つなら平面の点、2 つなら 4 次元の曲線の断面
        let flat = declared == "p∈ℂ";
        let own = points(&[declared, letter], flat);
        assert!(!own.is_empty(), "{letter}: 何も描いていない");
        assert_eq!(own, points(&[written], flat), "{letter} と {written}");
        assert_ne!(own, points(&[other], flat), "{letter} と {other}");
    }
}
