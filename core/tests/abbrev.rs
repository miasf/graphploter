//! まとめて書いた略記（2026-12-08 の AB1。調べた表は「略した書き方の調査」）: `c₁, c₂ ∈ ℝ`・`x, y ≠ 0`・`x ≠ 0, ±1`・`|x|, |y| ≤ 1`・
//! `@intset((x, y), x, y ∈ [0, 1]; …)`・Σ の添字の i・`Σ_{1 ≤ i < j ≤ n}`。どれも、名前ごとに書いた長い形と同じになること

use graph_core::{definitions, plot, MeshResult};

fn run(src: &str, defs: &str) -> Result<MeshResult, String> {
    graph_core::mesh::set_fixed_timing(true);
    definitions(defs);
    plot(src, &[-3.0, 3.0, -3.0, 3.0, -3.0, 3.0], 40, 24, "t", &[0.0, 5.0], "", &[], "", 3, &[0, 1, 2], &[0.0; 3], &[f64::NAN; 6], "", &[], 16, &[0.0; 10], &[0.0; 5], 0.0, 0, false, false, 1, false, 0)
        .map_err(|_| format!("{src} が描けない"))
}

/// 略記 `a` と長い形 `b` が同じメッシュ（頂点がビットまで同じ・三角形が同じ）になること
fn same(a: &str, b: &str, defs: &str) {
    // plot の誤りは JsError で、ネイティブでは文を読めない（作るとパニック）ので、先に compile で確かめる
    for src in [a, b] {
        let e = error_of(src, defs);
        assert!(e.is_empty(), "{src}: {e}");
    }
    let ma = run(a, defs).unwrap_or_else(|e| panic!("{e}: {}", error_of(a, defs)));
    let mb = run(b, defs).unwrap_or_else(|e| panic!("{e}: {}", error_of(b, defs)));
    let (pa, pb) = (ma.positions(), mb.positions());
    assert!(!pa.is_empty(), "{a} が空");
    assert_eq!(pa.len(), pb.len(), "{a} と {b} の頂点の数");
    assert!(pa.iter().zip(&pb).all(|(x, y)| x.to_bits() == y.to_bits() || (x.is_nan() && y.is_nan())), "{a} と {b} の頂点");
    assert_eq!(ma.indices(), mb.indices(), "{a} と {b} の三角形");
    assert_eq!(ma.kind(), mb.kind(), "{a} と {b} の説明");
}

fn error_of(src: &str, defs: &str) -> String {
    let _d = graph_core::expand::install(graph_core::expand::Defs::parse(defs, &Default::default()));
    match graph_core::equation::compile(src) {
        Ok(_) => String::new(),
        Err(e) => e,
    }
}

fn value(src: &str) -> f64 {
    graph_core::equation::eval_constant(src).unwrap_or_else(|e| panic!("{src}: {e}"))
}

const UV: &str = "{vec_u} =(1,0,1)\n{vec_v} =(0,1,1)";

#[test]
fn listed_names_before_in() {
    // 利用者が試したもの: {c₁u + c₂v | c₁, c₂ ∈ ℝ}（平面）
    same("⦃c_1 {vec_u} +c_2 {vec_v}∣c_1,c_2∈ℝ⦄", "⦃c_1 {vec_u} +c_2 {vec_v}∣c_1∈ℝ,c_2∈ℝ⦄", UV);
    same("⦃c_1 {vec_u} +c_2 {vec_v}∣c_1,c_2∈[0,1]⦄", "⦃c_1 {vec_u} +c_2 {vec_v}∣c_1∈[0,1],c_2∈[0,1]⦄", UV);
    // 媒介変数の範囲（曲面）・ギリシャの名前
    same("⦃(s,t,st)∣s,t∈[0,1]⦄", "⦃(s,t,st)∣s∈[0,1],t∈[0,1]⦄", "");
    same("⦃(cos s cos t,sin s cos t,sin t)∣s,t∈[0,2π]⦄", "⦃(cos s cos t,sin s cos t,sin t)∣s∈[0,2π],t∈[0,2π]⦄", "");
    same("⦃( cos theta , sin theta , phi )∣theta , phi ∈[0,1]⦄", "⦃( cos theta , sin theta , phi )∣theta∈[0,1], phi ∈[0,1]⦄", "");
    // ℤ と範囲（latex.ts が 0 ≤ x, y ≤ 3 を開いた形）
    same("⦃(x,y)∣x,y∈ℤ, 0<=x<=3, 0<=y<=3⦄", "⦃(x,y)∣x∈ℤ,y∈ℤ, 0<=x<=3, 0<=y<=3⦄", "");
    // 行に書いたもの（3 つ並べても）
    same("x,y∈[0,1]", "x∈[0,1],y∈[0,1]", "");
    same("x,y,z∈[0,1]", "x∈[0,1],y∈[0,1],z∈[0,1]", "");
    same("x^2+y^2+z^2<4, x,y∉ℤ", "x^2+y^2+z^2<4, x∉ℤ, y∉ℤ", "");
}

#[test]
fn listed_names_before_ne() {
    same("x^2+y^2<4, x,y≠0", "x^2+y^2<4, x≠0, y≠0", "");
    same("⦃(x,y,z)∣x,y≠0, x^2+y^2+z^2<1⦄", "⦃(x,y,z)∣x≠0, y≠0, x^2+y^2+z^2<1⦄", "");
    // ≠ の後ろに値を並べる
    same("y=x,x≠0,±1", "y=x,x≠0,x≠±1", "");
    same("y=x,x≠0,1,2", "y=x,x≠0,x≠1,x≠2", "");
    same("x^2+y^2<4, x,y≠0,1", "x^2+y^2<4, x≠0, y≠0, x≠1, y≠1", "");
}

#[test]
fn listed_expressions_share_a_bound() {
    same("⦃(x,y,z)∣abs(x), abs(y)<=1, z=0⦄", "⦃(x,y,z)∣abs(x)<=1, abs(y)<=1, z=0⦄", "");
    same("⦃(x,y,z)∣abs(x), abs(y), abs(z)<=1⦄", "⦃(x,y,z)∣abs(x)<=1, abs(y)<=1, abs(z)<=1⦄", "");
}

/// 行の `|x|, |y| ≤ 1`（2026-12-09 の AB4。debug-log の「区切りの質問の決定」の (4)）: 前は「連立の式は、行ごとに = か不等号を…」。
/// 集合の条件・積分の範囲と同じく、式ごとの範囲 `|x| ≤ 1` かつ `|y| ≤ 1`（3D と 2D）
#[test]
fn listed_expressions_in_row() {
    let cases = [
        ("abs(x), abs(y)<=1", "abs(x)<=1, abs(y)<=1"),
        ("abs(x),abs(y)<1", "abs(x)<1, abs(y)<1"),
        ("abs(x), abs(y), abs(z)<=1", "abs(x)<=1, abs(y)<=1, abs(z)<=1"),
        ("abs(x-1), abs(y)<=1", "abs(x-1)<=1, abs(y)<=1"),
        ("x^2+y^2<=4, abs(x), abs(y)<=1", "x^2+y^2<=4, abs(x)<=1, abs(y)<=1"),
        ("1/2<=abs(x), abs(y)", "1/2<=abs(x), 1/2<=abs(y)"),
    ];
    for (a, b) in cases {
        same(a, b, "");
        let (ma, mb) = (run_flat(a), run_flat(b));
        assert_eq!(ma.positions().iter().map(|v| v.to_bits()).collect::<Vec<_>>(), mb.positions().iter().map(|v| v.to_bits()).collect::<Vec<_>>(), "{a} と {b} の 2D の頂点");
        assert_eq!(ma.kind(), mb.kind(), "{a} と {b} の 2D の説明");
    }
    // 2D の正方形 [−1, 1]²（面積 4 の領域）
    let m = run_flat("abs(x), abs(y)<=1");
    let p = m.positions();
    let (lo, hi) = p.chunks(3).fold((f64::MAX, f64::MIN), |(lo, hi), v| (lo.min(v[0] as f64).min(v[1] as f64), hi.max(v[0] as f64).max(v[1] as f64)));
    assert!((lo + 1.0).abs() < 0.05 && (hi - 1.0).abs() < 0.05, "正方形の端 {lo} {hi}");
    // 組む相手が無い・式だけの行は、今までどおりの誤り
    for src in ["abs(x), abs(y)", "x+y, abs(x)"] {
        assert!(error_of(src, "").contains("連立の式は"), "{src}: {}", error_of(src, ""));
    }
    // 組（媒介変数表示の形）は並びに入れない（今までどおり）
    assert_eq!(error_of("(cos(t),sin(t)), t<=3", ""), "パラメータの定義は、1 行に 1 つだけ書いてください");
}

#[test]
fn region_integral_with_listed_names() {
    assert_eq!(value("@intset((x,y),x,y∈[0,1]; {d_A})(xy)"), value("@intset((x,y),x∈[0,1],y∈[0,1]; {d_A})(xy)"));
    assert!((value("@intset((x,y),x,y∈[0,1]; {d_A})(xy)") - 0.25).abs() < 1e-9);
    assert!((value("@intset((x,y,z),x,y,z∈[0,1]; {d_V})(xyz)") - 0.125).abs() < 1e-9);
    assert!((value("@intset((x,y),abs(x),abs(y)<=1; {d_A})(1)") - 4.0).abs() < 1e-9);
    // 今までの形
    assert!((value("@intset((x,y),0<=x<=1,0<=y<=1; {d_A})(xy)") - 0.25).abs() < 1e-9);
}

#[test]
fn sums_over_listed_indices() {
    assert_eq!(value("@sumset((m,n); m,n∈⦃1,2⦄) m n"), 9.0);
    assert_eq!(value("@sumset((i,j); i,j∈⦃1,2,3⦄) ij"), 36.0);
    assert_eq!(value("@prodset((i,j); i,j∈⦃1,2⦄) (i+j)"), 72.0);
}

/// 添字の i（字句では虚数単位）。集合の上の Σ・Π・⋃ でも添字にする（Σ_{i=1}^{n} と同じ）
#[test]
fn index_named_i() {
    assert_eq!(value("@sumset(i; 1<=i<=4) i"), 10.0);
    assert_eq!(value("@prodset(i; 1<=i<=3) i"), 6.0);
    assert_eq!(value("@sumset(i; i∈⦃1,2⦄) i"), 3.0);
    assert_eq!(value("@sumset(i; 1<=i<=4, mod(i,2)=0) i^2"), 20.0);
    // 添字でない i は虚数単位のまま
    let c = graph_core::equation::eval_constant_complex("@sumset(k; 1<=k<=4) i^k", &Default::default()).unwrap();
    assert!(c.re.abs() < 1e-12 && c.im.abs() < 1e-12, "{c:?}");
    let c = graph_core::equation::eval_constant_complex("@sumset(k; 1<=k<=1) k i", &Default::default()).unwrap();
    assert!((c.im - 1.0).abs() < 1e-12, "{c:?}");
    // ⋃ の添字の i
    same("@bigcup(i; 0<=i<=1) ⦃(x,y,z)∣(x-i)^2+y^2+z^2<=0.2⦄", "@bigcup(k; 0<=k<=1) ⦃(x,y,z)∣(x-k)^2+y^2+z^2<=0.2⦄", "");
}

/// Σ_{1 ≤ i < j ≤ n}: 連鎖の内側の名前を全部添字にする（両端はパラメータ。2026-12-08 の Q4）
#[test]
fn chain_inner_names_are_indices() {
    assert_eq!(value("@sumset(i; 1<=i<j<=4) ij"), 35.0);
    assert_eq!(value("@sumset(m; 1<=m<n<=3) m n"), 11.0);
    assert_eq!(value("@sumset(m; 1<=m<=n<=2) m n"), 1.0 + 2.0 + 4.0);
    // 上の端がパラメータ
    let mut ps = graph_core::eval::Params::new();
    ps.insert("N".into(), num_complex::Complex64::new(3.0, 0.0));
    assert_eq!(graph_core::equation::eval_constant_with("@sumset(m; 1 ≤ m < n ≤ N) m n", &ps).unwrap().0, 11.0);
    // 今までの形: 内側の名前が 1 つなら、端はパラメータのまま
    assert_eq!(graph_core::equation::eval_constant_with("@sumset(k; 1 ≤ k ≤ N) k", &ps).unwrap().0, 6.0);
    assert_eq!(value("@sumset((m,n); 1<=m<n<=3) m n"), 11.0);
}

/// 略にしないもの・誤りのままのもの
#[test]
fn not_abbreviations() {
    // 同じ名前を並べたものは略にしない（locus の t, t ∈ ℝ と同じ決まり）
    assert!(error_of("⦃(t,t^2,0)∣t,t∈ℝ⦄", "").contains("集合 t"), "{}", error_of("⦃(t,t^2,0)∣t,t∈ℝ⦄", ""));
    // 並べた名前の相手が無い
    let e = error_of("⦃(x,y,z)∣x^2+y^2+z^2<1, a⦄", "");
    assert!(e.contains("集合 a"), "{e}");
    // 式だけで、組む相手が無い（今までと同じ誤り）
    let e = error_of("⦃(x,y,z)∣x^2+y^2+z^2<1, abs(x)⦄", "");
    assert!(e.contains("条件には"), "{e}");
    // ≠ の後ろでも、文字を含む式は値として並べない
    let e = error_of("⦃(x,y,z)∣x^2+y^2+z^2<1, x≠0, abs(y)⦄", "");
    assert!(e.contains("条件には"), "{e}");
    // 平面の集合の名前に、名前 1 つの ∈（x, y ∈ D を名前ごとに読んだもの。Q3）
    let e = error_of("⦃(x,y,z)∣x,y∈D, z=0⦄", "D= ⦃(x,y)∣x^(2)+y^(2)<4⦄");
    assert!(e.contains("(x, y) ∈ D"), "{e}");
}

/// 今動いている略記が変わらないこと
#[test]
fn existing_shorthands_stay() {
    same("-1<=x,y,z<=1", "-1<=x<=1,-1<=y<=1,-1<=z<=1", "");
    same("x,y,z>=0, x+y+z<=1", "x>=0,y>=0,z>=0, x+y+z<=1", "");
    same("⦃(x,y,z)∣0<x<y<1, abs(z)<1⦄", "⦃(x,y,z)∣0<x, x<y, y<1, abs(z)<1⦄", "");
    // 並べた名前が無い 0 ≤ x, y ≤ 1 は、今までどおり 2 つの条件（latex.ts が先に名前ごとに開く）
    same("0<=x, y<=1, abs(z)<1", "x>=0, y<=1, abs(z)<1", "");
    // ±・Σ の添字を並べたもの
    assert_eq!(value("@sum(i,1,3) @sum(j,1,3) ij"), 36.0);
    assert!(run("y=±sqrt(1-x^2)", "").is_ok());
    // 集合の名前だけの条件は、今までどおり点の所属
    same("⦃(x,y,z)∣z>0, D⦄", "⦃(x,y,z)∣z>0, x^2+y^2+z^2<4⦄", "D= ⦃(x,y,z)∣x^(2)+y^(2)+z^(2)<4⦄");
}

/// 2D 表示（flat）で描いたメッシュ
fn run_flat(src: &str) -> MeshResult {
    graph_core::mesh::set_fixed_timing(true);
    definitions("");
    plot(src, &[-3.0, 3.0, -3.0, 3.0, -3.0, 3.0], 40, 24, "t", &[0.0, 5.0], "", &[], "", 3, &[0, 1, 2], &[0.0; 3], &[f64::NAN; 6], "", &[], 16, &[0.0; 10], &[0.0; 5], 0.0, 0, false, true, 1, false, 0)
        .unwrap_or_else(|_| panic!("{src} が描けない: {}", error_of(src, "")))
}

/// Σ・Π が集合の上の和だけの行（2026-12-09 の AB3。debug-log の AB2a の残り）: 添字の条件の ∈ で行全体を論理式と読んでいた
/// （`Σ_{n∈{1,4,9}} n` が「条件には…」、`y = Σ_{n∈{1,4,9}} n` が論理式の道で描かれて画面が「値が実数になりません」）。
/// 値の道と同じく和の中だけの記号として読み、同じ値の定数の行・Σ_{n=1}^{3} の行と同じに描くこと（3D と 2D）
#[test]
fn set_sum_rows_draw_like_constants() {
    let cases = [
        ("@sumset(n; n∈⦃1,4,9⦄) n", "@sum(n,1,1) 14"),
        ("y= @sumset(n; n∈⦃1,4,9⦄) n", "y=@sum(n,1,1) 14"),
        ("@sumset((i,j); i,j∈⦃1,2⦄) ij", "@sum(n,1,1) 9"),
        ("y=x+ @sumset((i,j); i,j∈⦃1,2,3⦄) ij", "y=x+@sum(n,1,1) 36"),
        ("@prodset(n; n∈⦃1,2,3⦄) n", "@sum(n,1,1) 6"),
        ("y= @sumset(n; n∈ℕ,n<4) n", "y=@sum(n,1,3) n"),
        ("z= @sumset((m,n); (m,n)∈⦃1,2⦄×⦃1,2⦄) mn", "z=@sum(n,1,1) 9"),
    ];
    for (a, b) in cases {
        same(a, b, "");
        let (ma, mb) = (run_flat(a), run_flat(b));
        assert_eq!(ma.positions().iter().map(|v| v.to_bits()).collect::<Vec<_>>(), mb.positions().iter().map(|v| v.to_bits()).collect::<Vec<_>>(), "{a} と {b} の 2D の頂点");
        assert_eq!((ma.kind(), ma.curve(), ma.values()), (mb.kind(), mb.curve(), mb.values()), "{a} と {b} の 2D の説明・値");
    }
    // 値の道（変わらない）
    assert_eq!(value("@sumset(n; n∈⦃1,4,9⦄) n"), 14.0);
    assert_eq!(value("@sumset((i,j); i,j∈⦃1,2⦄) ij"), 9.0);
    // 和の外の ∈ は今までどおり論理式（集合の行）
    assert!(run("x∈[0,1], y= @sumset(n; n∈⦃1,2⦄) n", "").is_ok());
}
