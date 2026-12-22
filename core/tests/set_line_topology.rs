//! 数直線の位相（文書 26 の SN22）と、数直線の集合の演算の残り（SN15）のテスト。答えは手計算。
//! 式は計算エンジンの文。新しく打った行の文（`A=⦃x∣x∈([0,2])⦄` など・`line=true`）と、保存した行の文の両方で見る
#[path = "common/sets.rs"]
mod sets;

use sets::{openings, Sets, Shape};

/// 保存した行
fn saved() -> Sets {
    Sets::new()
}

/// 新しく打った行
fn typed() -> Sets {
    Sets::new().set("line=true")
}

fn xs(v: &[[f64; 3]]) -> Vec<f64> {
    v.iter().map(|p| (p[0] * 1e4).round() / 1e4 + 0.0).collect()
}

/// 数直線の図: 点・線の端・○ の横の座標
#[track_caller]
fn line(s: &Sets, row: &str, points: &[f64], ends: &[f64], holes: &[f64]) -> Shape {
    let g = s.shape(row);
    assert_eq!((xs(&g.points), xs(&g.ends), xs(&g.holes)), (points.to_vec(), ends.to_vec(), holes.to_vec()), "{row}: {g:?}");
    g
}

#[track_caller]
fn says(s: &Sets, row: &str, what: &str) {
    // 絵の注も入った種類の文（誤りなら落ちる）
    let k = s.shape(row).kind;
    assert!(k.contains(what), "{row}: {k}");
}

#[track_caller]
fn silent(s: &Sets, row: &str, what: &str) {
    let k = s.shape(row).kind;
    assert!(!k.contains(what), "{row}: {k}");
}

#[track_caller]
fn refuses(s: &Sets, row: &str, what: &str) {
    let e = s.error(row);
    assert!(e.contains(what), "{row}: {e}");
}

/// 新しく打った A と、保存した A の両方で
fn both(typed_def: &str, saved_def: &str) -> [Sets; 2] {
    [typed().def(typed_def), saved().def(saved_def)]
}

// ---------------------------------------------------------------------------
// 区間・点
// ---------------------------------------------------------------------------

#[test]
fn half_open_interval() {
    for s in both("E=⦃x∣x∈((0,1])⦄", "E=⦃x∣0<x<=1⦄") {
        line(&s, "∂E", &[0.0, 1.0], &[], &[]);
        line(&s, "conj(E)", &[], &[0.0, 1.0], &[]);
        line(&s, "@cl E", &[], &[0.0, 1.0], &[]);
        line(&s, "E^(°)", &[], &[0.0, 1.0], &[0.0, 1.0]);
        line(&s, "{mathring_E}", &[], &[0.0, 1.0], &[0.0, 1.0]);
        line(&s, "@interior E", &[], &[0.0, 1.0], &[0.0, 1.0]);
        line(&s, "@ext E", &[], &[-5.0, 0.0, 1.0, 5.0], &[0.0, 1.0]);
        // 組み合わせ
        line(&s, "conj(E)∖E", &[0.0], &[], &[]);
        line(&s, "E∖E^(°)", &[1.0], &[], &[]);
        line(&s, "∂E∪(2,3)", &[0.0, 1.0], &[2.0, 3.0], &[2.0, 3.0]);
    }
    // 書いたままの集合に
    line(&typed(), "∂(0,1]", &[0.0, 1.0], &[], &[]);
    line(&saved(), "∂⦃x∣0<x<=1⦄", &[0.0, 1.0], &[], &[]);
    line(&saved(), "⦃x∣0<x<=1⦄ ^(°)", &[], &[0.0, 1.0], &[0.0, 1.0]);
}

/// 端の開閉の 4 通りとも、閉包・内部・境界は同じ
#[test]
fn ends_do_not_matter() {
    for (range, _, _) in openings("-1", "2") {
        let s = typed().def(&format!("E=⦃x∣x∈({range})⦄"));
        line(&s, "∂E", &[-1.0, 2.0], &[], &[]);
        line(&s, "conj(E)", &[], &[-1.0, 2.0], &[]);
        line(&s, "E^(°)", &[], &[-1.0, 2.0], &[-1.0, 2.0]);
    }
}

#[test]
fn touching_intervals_join() {
    let s = typed();
    line(&s, "@cl([0,1)∪(1,2])", &[], &[0.0, 2.0], &[]);
    line(&s, "( @cl([0,1)∪(1,2]) )^(°)", &[], &[0.0, 2.0], &[0.0, 2.0]);
    line(&s, "∂([0,1)∪(1,2])", &[0.0, 1.0, 2.0], &[], &[]);
    line(&s, "@interior ([0,1)∪(1,2])", &[], &[0.0, 2.0], &[0.0, 1.0, 2.0]);
    line(&s, "@interior ([0,1]∪[1,2])", &[], &[0.0, 2.0], &[0.0, 2.0]);
    // 離れた点は内部に入らず、閉包に残る
    line(&s, "@interior ([0,1]∪⦃3⦄)", &[], &[0.0, 1.0], &[0.0, 1.0]);
    line(&s, "@cl((0,1)∪⦃3⦄)", &[3.0], &[0.0, 1.0], &[]);
    // 半直線・補集合
    line(&s, "∂[2,∞)", &[2.0], &[], &[]);
    line(&s, "∂(ℝ∖[0,1))", &[0.0, 1.0], &[], &[]);
}

#[test]
fn finite_sets_and_integers() {
    let s = typed();
    line(&s, "@cl(⦃1,2⦄)", &[1.0, 2.0], &[], &[]);
    line(&s, "∂⦃1,2⦄", &[1.0, 2.0], &[], &[]);
    says(&s, "@interior (⦃1,2⦄)", "空集合");
    for s in both("A=(⦃1,2⦄)", "A=⦃1,2⦄") {
        line(&s, "@cl(A)", &[1.0, 2.0], &[], &[]);
        line(&s, "∂A", &[1.0, 2.0], &[], &[]);
    }
    line(&s, "∂(ℤ∩[0,2])", &[0.0, 1.0, 2.0], &[], &[]);
    assert_eq!(s.shape("∂ℤ").points.len(), 11);
    says(&s, "@interior ℤ", "空集合");
    // 整数を抜いた集合は開、ℤ と区間の和
    let g = s.shape("@interior (ℝ∖ℤ)");
    assert_eq!((g.points.len(), g.holes.len()), (0, 11), "{g:?}");
    line(&s, "∂((ℤ∩[0,3])∪(0.5,1.5))", &[0.0, 0.5, 1.5, 2.0, 3.0], &[], &[]);
}

/// 空・全体・退化した形
#[test]
fn empty_and_whole() {
    let s = typed();
    for row in ["@cl(∅)", "∂ℝ", "@cl((2,1))", "@cl([1,1))", "∂(0,0)", "@interior ([1,1])"] {
        says(&s, row, "空集合");
    }
    line(&s, "∂[1,1]", &[1.0], &[], &[]);
    // 0 < x < a の a = 0
    let a = saved().slider("a", 0.0);
    says(&a, "∂⦃x∣0<x<a⦄", "空集合");
    line(&a.slider("a", 1.5), "∂⦃x∣0<x<a⦄", &[0.0, 1.5], &[], &[]);
}

// ---------------------------------------------------------------------------
// ℚ
// ---------------------------------------------------------------------------

#[test]
fn rationals_are_dense() {
    let s = typed();
    line(&s, "@cl(ℚ∩[0,1])", &[], &[0.0, 1.0], &[]);
    says(&s, "@interior (ℚ∩[0,1])", "空集合");
    says(&s, "∂ℚ", "(−∞, ∞)");
    says(&s, "@interior ℚ", "空集合");
    says(&s, "ℚ^(°)", "空集合");
    line(&s, "∂([0,1]∖ℚ)", &[], &[0.0, 1.0], &[]);
    line(&s, "@cl((ℚ∩(0,1))∪⦃3⦄)", &[3.0], &[0.0, 1.0], &[]);
    // 無理数の端で切っても
    line(&s, "@cl(⦃x∣x∈ℚ, x^2<2⦄)", &[], &[-1.4142, 1.4142], &[]);
    // 有理数と無理数を合わせると区間に戻る
    line(&s, "@interior ((ℚ∩[0,1])∪([0,1]∖ℚ))", &[], &[0.0, 1.0], &[0.0, 1.0]);
    // 名前を付けて使う
    let n = saved().def("Q=ℚ∩[0,1]").def("B=@cl(Q)");
    n.member("B", &["0", "1/3", "2^(1/2)/2"], &["-1/3", "3/2"]);
    n.member("@interior(Q)", &[] as &[f64], &[0.0, 0.5]);
}

// ---------------------------------------------------------------------------
// 条件で書いた集合・点の列
// ---------------------------------------------------------------------------

#[test]
fn conditions() {
    let s = saved();
    line(&s, "∂⦃x∣x^2<2⦄", &[-1.4142, 1.4142], &[], &[]);
    line(&s, "@cl(⦃x∣x^3>x⦄)", &[], &[-1.0, 0.0, 1.0, 5.0], &[]);
    line(&s, "@interior (⦃x∣x^2>=1⦄)", &[], &[-5.0, -1.0, 1.0, 5.0], &[-1.0, 1.0]);
    line(&s, "∂⦃x∣cos(x)=x⦄", &[0.7391], &[], &[]);
    // 束縛の名前と、同名のスライダー
    s.names("∂⦃$∣0<$<=1⦄", &["x", "t", "s", "k", "a"]);
    line(&s.clone().slider("s", 3.0), "∂⦃s∣0<s<=1⦄", &[0.0, 1.0], &[], &[]);
    // 終わりの無い条件は、見えている範囲で
    line(&s, "∂⦃x∣sin(x)>0⦄", &[-3.1416, 0.0, 3.1416], &[], &[]);
    says(&s, "∂⦃x∣sin(x)>0⦄", "見えている範囲の中だけで決めた");
    silent(&s, "∂⦃x∣sin(x)>0⦄", "7.8");
    // 点の所属は、見えていない所でも
    s.member("∂⦃x∣sin(x)>0⦄", &["0", "10*pi"], &["1", "31"]);
}

#[test]
fn sequences_gather() {
    for s in [saved().def("S=⦃1/n∣n∈ℕ⦄"), typed().def("S=⦃((1)/(n))∣n∈ℕ⦄")] {
        line(&s, "@cl(S)∖S", &[0.0], &[], &[]);
        says(&s, "@interior (S)", "空集合");
        let b = s.clone().def("B=@cl(S)");
        b.member("B", &["0", "1", "1/7"], &["2/7", "-1", "2"]);
        s.member("∂S", &["0", "1/3"], &["2/3"]);
        s.member("@cl([0,1]∖S)", &["0", "1/2", "1"], &["2"]);
        s.member("@interior([0,1]∖S)", &["2/3", "3/4"], &["0", "1/2", "1"]);
        // 0 から離れた部分は、有限個なので閉じている
        let t = s.clone().def("T=S∩[0.2,1]");
        says(&t, "@cl(T)∖T", "空集合");
        says(&s.clone().set("line=true"), "S∪⦃0⦄", "ℝ の閉集合");
        says(&s, "@cl(S)=S", "偽");
    }
    let s = saved();
    line(&s.clone().def("S=⦃(-1)^(n)*(1+1/n)∣n∈ℕ⦄"), "@cl(S)∖S", &[-1.0, 1.0], &[], &[]);
    line(&s.clone().def("S=⦃1/n∣n∈ℤ, n≠0⦄"), "@cl(S)∖S", &[0.0], &[], &[]);
    line(&s.clone().def("S=⦃2^(-n)∣n∈ℕ⦄"), "@cl(S)∖S", &[0.0], &[], &[]);
    line(&s.clone().def("S=⦃n/(n+1)∣n∈ℕ⦄"), "@cl(S)∖S", &[1.0], &[], &[]);
    // 集まらない列
    says(&s.clone().def("S=⦃2k∣k∈ℤ⦄"), "@cl(S)∖S", "空集合");
    line(&typed(), "@cl((2ℤ)∩[0,5])", &[0.0, 2.0, 4.0], &[], &[]);
}

// ---------------------------------------------------------------------------
// 部分空間の中
// ---------------------------------------------------------------------------

#[test]
fn subspaces_of_the_line() {
    for s in [typed().def("A=⦃x∣x∈([0,1))⦄").def("Y=⦃x∣x∈([0,2))⦄"), saved().def("A=⦃x∣0<=x<1⦄").def("Y=⦃x∣0<=x<2⦄")] {
        line(&s, "@relint(Y) A", &[], &[0.0, 1.0], &[1.0]);
        line(&s, "@relcl(Y) A", &[], &[0.0, 1.0], &[]);
        line(&s, "@relbd(Y) A", &[1.0], &[], &[]);
        // \partial_Y A は、Y が集合のとき境界
        line(&s, "@diff(Y) A", &[1.0], &[], &[]);
        line(&s, "@relext(Y) A", &[], &[1.0, 2.0], &[1.0, 2.0]);
        says(&s, "@relint(Y) A", "A は Y の中で開");
        s.member("@diff(Y) A", &[1.0], &[0.0, 0.5, 2.0]);
        let b = s.clone().def("B=@diff(Y) A").def("C= @relint(Y) A");
        line(&b, "B", &[1.0], &[], &[]);
        line(&b, "C", &[], &[0.0, 1.0], &[1.0]);
    }
    let s = typed();
    line(&s, "@relcl([0,2)) [1,2)", &[], &[1.0, 2.0], &[2.0]);
    says(&s, "@relcl([0,2)) [1,2)", "[1, 2) は [0, 2) の中で閉");
    says(&s, "@relint([0,3]) [1,2)", "[1, 2) は [0, 3] の中で開でも閉でもない");
    says(&s, "@relint([0,1]∪[2,3]) [0,1]", "の中で開かつ閉");
    // ℚ の中では、ℚ∩[0,1] は閉じている
    says(&s.clone().def("A=(ℚ∩[0,1])"), "@relcl(ℚ) A", "A は ℚ の中で閉");
    line(&s, "@relcl(ℤ) (0,3)", &[1.0, 2.0], &[], &[]);
    // 全体が ℝ なら、ふつうの閉包と同じ
    s.same("@relcl(ℝ) (0,1)", "@cl((0,1))");
    // Y からはみ出す A
    says(&s, "@relcl([0,2)) [1,3)", "に含まれないので");
    line(&s, "@relcl([0,2)) [1,3)", &[], &[1.0, 2.0], &[2.0]);
    says(&s, "@relcl([0,2)) [1,2)=[1,2)", "真");
}

/// 同名のスライダーがあれば、\partial_Y は今までどおり偏微分
#[test]
fn partial_derivatives_stay() {
    let s = saved().def("f(x)=x^2");
    says(&s, "@diff(x) f(x)", "z");
    let y = saved().slider("Y", 2.0).def("A=⦃x∣0<=x<1⦄");
    assert!(y.read("@diff(Y) A").map_or(true, |k| !k.contains("有限集合")));
    // 共役・度も今までどおり
    assert!(saved().read("y=45^(°)*x").is_ok());
}

#[test]
fn subspaces_of_the_plane() {
    let near = |a: f64, b: f64| (a - b).abs() < 0.02 + 0.01 * b;
    let pi = std::f64::consts::PI;
    let s = saved().def("D=⦃(x,y)∣x^2+y^2<1⦄").def("Y=⦃(x,y)∣x>=0⦄");
    // 半円の弧だけが、右半平面の中での境界
    for row in ["@relbd(Y) D", "@diff(Y) D"] {
        let g = s.shape(row);
        assert!(near(g.solid, pi) && g.area.abs() < 0.01, "{row}: {g:?}");
    }
    let g = s.shape("@relcl(Y) D");
    assert!(near(g.area, pi / 2.0) && near(g.solid, pi + 2.0), "{g:?}");
    let g = s.def("E=⦃(x,y)∣x^2+y^2<=1⦄").shape("@relint(Y) E");
    // 直径は入り、弧は入らない
    assert!(near(g.solid, 2.0) && near(g.dashed, pi), "{g:?}");
}

// ---------------------------------------------------------------------------
// ほかの機能と
// ---------------------------------------------------------------------------

#[test]
fn results_are_sets() {
    for s in both("A=⦃x∣x∈([0,2))⦄", "A=⦃x∣0<=x<2⦄") {
        s.member("∂A", &[0.0, 2.0], &[1.0, 3.0]);
        s.member("conj(A)", &[0.0, 1.0, 2.0], &[2.5]);
        for (row, truth) in [("A⊆ conj(A)", "真"), ("conj(A)⊆A", "偽"), ("conj(A)=[0,2]", "真"), ("conj(A)=A", "偽"), ("∂A=⦃0,2⦄", "真"), ("A^(°)⊆A", "真")] {
            says(&s, row, truth);
        }
        let b = s.clone().def("B=conj(A)").def("C=∂A");
        line(&b, "B", &[], &[0.0, 2.0], &[]);
        line(&b, "C", &[0.0, 2.0], &[], &[]);
        // B は要素ごとの共役ではない
        line(&b, "B+1", &[], &[1.0, 3.0], &[]);
        line(&s, "∂A+[0,1]", &[], &[0.0, 1.0, 2.0, 3.0], &[]);
        line(&s, "∂(A+[0,1])", &[0.0, 3.0], &[], &[]);
        line(&s, "2∂A", &[0.0, 4.0], &[], &[]);
        for (row, v) in [("{lambda} ( conj(A) )", 2.0), ("{lambda} ( C )", 0.0), ("{lambda} ( A^(°) )", 2.0), ("{lambda} ( B )", 2.0)] {
            says(&b, &format!("{row}={v}"), "真");
        }
        // 平面の条件の中で
        let g = s.shape("⦃(x,y)∣x∈conj(A), 0<=y<=1⦄");
        assert!((g.area - 2.0).abs() < 0.02, "{g:?}");
    }
    says(&saved().def("B=@cl(ℚ∩[0,1])"), "{lambda} ( B )=1", "真");
    says(&saved().def("S=⦃1/n∣n∈ℕ⦄"), "{lambda} ( @cl(S) )=0", "真");
}

/// 端を動かすスライダーは、使ったスライダーに数える（値が変われば計算し直す）
#[test]
fn sliders_are_noted() {
    let s = saved().slider("a", 1.5).def("A=⦃x∣0<x<a⦄");
    line(&s, "∂A", &[0.0, 1.5], &[], &[]);
    line(&s.clone().slider("a", -1.0), "∂A", &[], &[], &[]);
    let params: graph_core::eval::Params = [("a".to_string(), num_complex::Complex64::new(1.5, 0.0))].into_iter().collect();
    let _defs = graph_core::expand::install(graph_core::expand::Defs::parse("A=⦃x∣0<x<a⦄", &params));
    for _ in 0..2 {
        // 2 度目（覚えた答え）でも
        let l = graph_core::views::look("∂A", &params, &graph_core::equation::Space::standard(), [-5.0, 5.0, -5.0, 5.0, -5.0, 5.0], true, "").unwrap();
        assert!(l.used_params.iter().any(|p| p == "a") || l.used.iter().any(|u| u == "A"), "{:?} {:?}", l.used_params, l.used);
    }
}

#[test]
fn undefined_names() {
    refuses(&saved(), "∂B", "∂ の後には集合を書いてください");
    refuses(&saved(), "∂⦃x∣0<x<b⦄", "'b'");
    refuses(&typed().def("C=∂C"), "C", "自分（C）");
}

// ---------------------------------------------------------------------------
// 説明の文（開閉・長さ）と、SN15 の残り
// ---------------------------------------------------------------------------

#[test]
fn open_or_closed() {
    let s = typed();
    for (row, open, long) in [
        ("[0,1)", "ℝ の中で開でも閉でもない", "長さ 1"),
        ("[0,1]∪⦃3⦄", "ℝ の閉集合", "長さ 1"),
        ("(0,1)∪(2,3.5)", "ℝ の開集合", "長さ 2.5"),
        ("[0,∞)", "", ""),
        ("[0,1]∪[2,∞)", "ℝ の閉集合", "長さ ∞"),
        ("⦃1,2,3⦄", "ℝ の閉集合", "長さ 0"),
        ("ℝ∖⦃0⦄", "ℝ の開集合", "長さ ∞"),
        ("[0,1/3]", "ℝ の閉集合", "長さ 1/3"),
        ("⦃x∣0<x<=1⦄", "ℝ の中で開でも閉でもない", "長さ 1"),
        ("⦃x∣x^2<2⦄", "ℝ の開集合", "長さ ≈ 2.828"),
    ] {
        says(&s, row, open);
        says(&s, row, long);
    }
    // 保存した行の説明は、今までのまま
    silent(&saved(), "⦃x∣0<x<=1⦄", "長さ");
    let abc = s.def("A=⦃x∣x∈([0,2])⦄").def("B=⦃x∣x∈([1,3])⦄").def("C=(⦃1.5⦄)");
    line(&abc, "A∩B∖C", &[], &[1.0, 2.0], &[1.5]);
    says(&abc, "A∩B∖C", "長さ 1");
}

#[test]
fn unions_of_finite_sets() {
    let s = typed().half(40.0);
    line(&s, "@bigcup(k; 1<=k<=3) ⦃4k^(2)⦄", &[4.0, 16.0, 36.0], &[], &[]);
    line(&s, "@bigcup(k; 1<=k<=3) ⦃k,k+0.5⦄", &[1.0, 1.5, 2.0, 2.5, 3.0, 3.5], &[], &[]);
    line(&s.clone().slider("m", 4.0), "@bigcup(k; 1<=k<=m) ⦃k/2⦄", &[0.5, 1.0, 1.5, 2.0], &[], &[]);
    line(&s, "⦃x∣@bigcup(k; 1<=k<=2) (k<=x<k+0.5)⦄", &[], &[1.0, 1.5, 2.0, 2.5], &[1.5, 2.5]);
    s.def("A=@bigcup(k; 1<=k<=3) ⦃4k^(2)⦄").member("A", &[4.0, 16.0], &[8.0]);
    // 保存した行の図は変えない
    says(&saved(), "@bigcup(k; 1<=k<=3) ⦃4k^(2)⦄", "× 3");
}

#[test]
fn line_and_plane_do_not_mix() {
    let s = typed().def("A=⦃x∣x∈([0,2])⦄").def("D=⦃(x,y)∣x^2+y^2<=1⦄");
    refuses(&s, "A∪D", "A は数直線の集合、D は平面の集合なので、∪ で組み合わせられません");
    refuses(&s, "A∪D", "A×{0}");
    refuses(&s, "D∖[0,1]", "[0, 1]×ℝ");
    // 文のとおりに直すと描ける
    let g = s.shape("A×⦃0⦄∪D");
    assert!((g.area - std::f64::consts::PI).abs() < 0.05 && g.ends.iter().any(|p| (p[0] - 2.0).abs() < 1e-3), "{g:?}");
}

#[test]
fn stages() {
    let s = typed().def("A=⦃x∣x∈([0,2])⦄").def("B=⦃x∣x∈([1,3])⦄").def("C=(⦃1.5⦄)");
    let row = "A∪(B∖C)";
    let plain = s.shape(row);
    let g = s.clone().set("stages=true").shape(row);
    // 結果の線は動かず、A・B・C・B∖C の 4 段が増える
    let on = |g: &Shape, y0: bool| g.ends.iter().filter(|p| (p[1] == 0.0) == y0).count();
    assert_eq!((on(&plain, true), on(&plain, false)), (2, 0), "{plain:?}");
    assert_eq!((on(&g, true), on(&g, false)), (2, 6), "{g:?}");
    assert_eq!((g.points.len(), g.holes.len()), (1, 1), "{g:?}");
    let mut levels: Vec<i64> = g.ends.iter().chain(&g.points).map(|p| (p[1] * 1e3).round() as i64).collect();
    levels.sort_unstable();
    levels.dedup();
    assert_eq!(levels.len(), 5, "{levels:?}");
    // 閉包と内部の段・条件で書いた集合の段
    let g = s.clone().set("stages=true").shape("@interior (conj(A))");
    assert_eq!(g.ends.len(), 6, "{g:?}");
    let g = s.clone().def("G=⦃x∣x^2<2⦄").set("stages=true").shape("A∖G");
    assert_eq!(g.ends.len(), 6, "{g:?}");
    // 名前 1 つだけの行・3D でも落ちない
    assert_eq!(s.clone().set("stages=true").shape("A").ends.len(), 2);
    assert_eq!(s.set("stages=true").solid().shape(row).ends.len(), 8);
}
