//! 複素数の集合 {z ∈ ℂ ∣ …}（文書 26 の SN19）。答えはどれも手で計算した値。
//! 文は画面から届く形 `⦃z∣(z∈ℂ)∧(…)⦄` と、`⦃z∣z∈ℂ,…⦄` の両方（保存した行と新しい行で同じ文。`web/src/lib/latexComplexSets.test.ts`）。

#[path = "common/sets.rs"]
mod sets;

use sets::{same_points, Sets, Shape, P3};
use std::f64::consts::PI;

fn at(points: &[(f64, f64)]) -> Vec<P3> {
    points.iter().map(|p| [p.0, p.1, 0.0]).collect()
}

/// 双曲円 {z ∣ hdist(c, z) = r}（文書 33 の TS6）。前は、値がいつも実数と見分けられず「解は無い（空集合）」と言っていた
#[test]
fn hyperbolic_circles_are_curves() {
    // 距離は 2 artanh |(z − c)/(1 − c̄z)|。描いた点が全部その曲線の上にあり、一回りしている（どの象限にも点がある）
    let far = |z: num_complex::Complex64, c: num_complex::Complex64| 2.0 * ((z - c) / (1.0 - c.conj() * z)).norm().atanh();
    let s = Sets::new().set("line=true");
    let c = |re, im| num_complex::Complex64::new(re, im);
    for (cond, center, r) in [("@hdist(0.3,z)=1", c(0.3, 0.0), 1.0), ("@hdist(z,0.3+0.2i)=2", c(0.3, 0.2), 2.0), ("2 artanh abs((z-0.3)/(1-0.3z))=1", c(0.3, 0.0), 1.0)] {
        let m = s.mesh(&format!("⦃z∣(z∈ℂ)∧({cond})⦄"));
        let points: Vec<_> = m.positions().chunks_exact(3).filter(|p| p.iter().all(|v| v.is_finite())).map(|p| c(p[0] as f64, p[1] as f64)).collect();
        assert!(points.len() > 50, "{cond}: {} 点（{}）", points.len(), s.read(&format!("⦃z∣(z∈ℂ)∧({cond})⦄")).unwrap());
        for z in &points {
            assert!((far(*z, center) - r).abs() < 0.02, "{cond}: {z} の距離 {}", far(*z, center));
        }
        for quarter in 0..4 {
            let turn = c(0.0, 1.0).powi(quarter);
            assert!(points.iter().any(|z| { let w = (z - center) * turn; w.re > 0.0 && w.im > 0.0 }), "{cond}: 象限 {quarter}");
        }
    }
    // 本当に解の無いもの
    assert!(s.shape("⦃z∣(z∈ℂ)∧(@hdist(0.3,z)=-1)⦄").is_empty());
    s.member("⦃z∣(z∈ℂ)∧(@hdist(0,z)<1)⦄", &["(0,0)", "(0.4,0.1)"], &["(0.5,0)", "(2,0)"]);
}

/// 描いた点がちょうど `want` だけ（線・面は無い）
#[track_caller]
fn dots(s: &Sets, row: &str, want: &[(f64, f64)]) -> Shape {
    let g = s.shape(row);
    assert!(same_points(&g.points, &at(want)), "{row}: 点が違う\n  描いた点 {:?}\n  正しい点 {want:?}", g.points);
    assert!(g.solid == 0.0 && g.dashed == 0.0 && g.triangles == 0 && g.holes.is_empty(), "{row}: 点のほかがある {g:?}");
    g
}

fn close(a: f64, b: f64, rate: f64) -> bool {
    (a - b).abs() <= rate * b.abs().max(1e-9)
}

/// 条件の 2 つの書き方
fn both(cond: &str) -> [String; 2] {
    [format!("⦃z∣(z∈ℂ)∧({cond})⦄"), format!("⦃z∣z∈ℂ,{cond}⦄")]
}

// ---------------------------------------------------------------------------
// 方程式: 解の点
// ---------------------------------------------------------------------------

#[test]
fn fourth_roots_of_one() {
    for row in both("z^(4)=1") {
        let g = dots(&Sets::new(), &row, &[(1.0, 0.0), (0.0, 1.0), (-1.0, 0.0), (0.0, -1.0)]);
        assert!(g.kind.contains("点 4 個: 1, i, −1, −i") && g.kind.contains("複素平面"), "{}", g.kind);
    }
}

#[test]
fn polynomials_have_all_their_roots() {
    let s = Sets::new();
    let h = 3f64.sqrt() / 2.0;
    let kind = |cond: &str, want: &[(f64, f64)]| dots(&s, &both(cond)[0], want).kind;
    assert!(kind("z^(2)+z+1=0", &[(-0.5, h), (-0.5, -h)]).contains("−1/2+(√3/2)i"));
    // 重なった解は 1 点: (z − 1)²(z + 2i) = 0、z³ = z²
    kind("(z-1)^(2)*(z+2i)=0", &[(1.0, 0.0), (0.0, -2.0)]);
    kind("z^(3)=z^(2)", &[(0.0, 0.0), (1.0, 0.0)]);
    // 展開した重解 z² − 2z + 1
    kind("z^(2)-2*z+1=0", &[(1.0, 0.0)]);
    // 係数が複素数: z² = 2i は ±(1 + i)
    assert!(kind("z^(2)=2i", &[(1.0, 1.0), (-1.0, -1.0)]).contains("1+i"));
    // 分数式: (z² − 1)/(z − 1) = 0 は −1 だけ（1 は値が無い）。1/z = z は ±1
    kind("(z^(2)-1)/(z-1)=0", &[(-1.0, 0.0)]);
    kind("1/z=z", &[(1.0, 0.0), (-1.0, 0.0)]);
    // 5 次: 正五角形
    let want: Vec<(f64, f64)> = (0..5).map(|k| (2.0 * PI * k as f64 / 5.0).sin_cos()).map(|(s, c)| (c, s)).collect();
    assert!(kind("z^(5)=1", &want).contains("e^(2πi/5)"));
    // 解の無い式
    let g = dots(&s, &both("1/z=0")[0], &[]);
    assert!(g.kind.contains("解は無い"), "{}", g.kind);
}

#[test]
fn equations_with_more_conditions() {
    let s = Sets::new();
    dots(&s, &both("z^(4)=1, Im z>0")[0], &[(0.0, 1.0)]);
    dots(&s, &both("z^(4)=1, z≠1")[0], &[(0.0, 1.0), (-1.0, 0.0), (0.0, -1.0)]);
    dots(&s, &both("z^(4)=1, z^(2)=1")[0], &[(1.0, 0.0), (-1.0, 0.0)]);
    // 単位円の上の解は |z| < 1 に入らず、|z| ≤ 1 に入る
    dots(&s, &both("z^(6)=1, abs(z)<1")[0], &[]);
    assert_eq!(s.shape(&both("z^(6)=1, abs(z)<=1")[0]).points.len(), 6);
    // または
    dots(&s, &both("z^(2)=1∨z^(2)=-1")[0], &[(1.0, 0.0), (0.0, 1.0), (-1.0, 0.0), (0.0, -1.0)]);
}

#[test]
fn equations_that_are_not_polynomials() {
    // e^z = 1 は 2πik。箱 ±7 には 3 個
    let g = dots(&Sets::new().half(7.0), &both("e^(z)=1")[0], &[(0.0, 0.0), (0.0, 2.0 * PI), (0.0, -2.0 * PI)]);
    assert!(g.kind.contains("見えている範囲"), "{}", g.kind);
    // z² = z̄ は 0 と 1 の 3 乗根
    let h = 3f64.sqrt() / 2.0;
    dots(&Sets::new(), &both("z^(2)=conj(z)")[0], &[(0.0, 0.0), (1.0, 0.0), (-0.5, h), (-0.5, -h)]);
    // sin z = 2 は π/2 ± i ln(2 + √3)（と 2π ごと）
    let b = (2.0 + 3f64.sqrt()).ln();
    dots(&Sets::new().half(3.0), &both("sin(z)=2")[0], &[(PI / 2.0, b), (PI / 2.0, -b)]);
}

#[test]
fn equations_that_are_curves() {
    let s = Sets::new();
    // 円・実軸・垂直二等分線・双曲線の一部でない全部
    for (cond, length) in [("abs(z)=1", 2.0 * PI), ("z*conj(z)=4", 4.0 * PI)] {
        let g = s.shape(&both(cond)[0]);
        assert!(close(g.solid, length, 2e-3) && g.points.is_empty() && g.triangles == 0, "{cond}: {g:?}");
    }
    let g = s.shape(&both("z=conj(z)")[0]);
    assert!(g.points.is_empty() && g.solid >= 10.0 - 1e-6 && g.ends.iter().all(|p| p[1].abs() < 1e-6), "{g:?}");
    s.same(&both("abs(z-1)=abs(z-i)")[0], "⦃(x,y)∣x=y⦄");
    // |z| = 0 は原点だけ
    dots(&s, &both("abs(z)=0")[0], &[(0.0, 0.0)]);
    s.member(&both("z=conj(z)")[0], &["2", "-1/3"], &["i", "1+i"]);
}

// ---------------------------------------------------------------------------
// 領域
// ---------------------------------------------------------------------------

#[test]
fn regions_are_plane_regions() {
    let s = Sets::new();
    for (cond, plane) in [
        ("abs(z)<=1", "x^2+y^2<=1"),
        ("abs(z)<1", "x^2+y^2<1"),
        ("1<abs(z)<=2", "1<x^2+y^2,x^2+y^2<=4"),
        ("abs(z-1)<abs(z+1)", "x>0"),
        ("abs(z-1)<=2*abs(z+1)", "(x-1)^2+y^2<=4*((x+1)^2+y^2)"),
        ("Re(z^(2))>0", "x^2>y^2"),
        ("Im(z^(2))>=0", "x*y>=0"),
        ("Re z+Im z<1", "x+y<1"),
        ("z*conj(z)<=2", "x^2+y^2<=2"),
        ("abs(z-1-i)<1", "(x-1)^2+(y-1)^2<1"),
        ("abs((z-1)/(z+1))<1", "x>0"),
        ("abs(z)≠1", "x^2+y^2≠1"),
        ("z≠0", "(x,y)≠(0,0)"),
    ] {
        for row in both(cond) {
            let (p, q) = (s.shape(&row), s.shape(&format!("⦃(x,y)∣{plane}⦄")));
            assert!(close(p.area, q.area, 1e-2), "{row}: 面積 {} と {}", p.area, q.area);
            assert!(close(p.solid + 1.0, q.solid + 1.0, 1e-2) && close(p.dashed + 1.0, q.dashed + 1.0, 1e-2), "{row}: 縁 {p:?}\n{q:?}");
            assert_eq!(p.holes.len(), q.holes.len(), "{row}");
        }
    }
}

#[test]
fn sectors() {
    let s = Sets::new();
    // 開いた扇 0 < arg z < π/4 は、箱の右上の三角形。縁は破線 2 本（5 と 5√2）
    let g = s.shape(&both("0<arg z<pi/4")[0]);
    assert!(close(g.area, 12.5, 1e-2) && close(g.dashed, 5.0 + 5.0 * 2f64.sqrt(), 1e-2) && g.solid == 0.0, "{g:?}");
    // 枝の切れ目（負の実軸）に、縁の線は出ない: arg z > π/2 は第 2 象限で、負の実軸は入る
    s.member(&both("arg z>pi/2")[0], &["-1", "-1+i", "-1/100+i"], &["i", "-1-i", "0", "1"]);
    s.member(&both("arg z>=pi/2")[0], &["i", "-1"], &["0", "-i"]);
    // 平角・平角より広い扇・全部
    s.member(&both("arg z>0")[0], &["i", "-1", "3+i"], &["1", "0", "-i"]);
    s.member(&both("-pi/2<arg z<=3*pi/4")[0], &["1", "i", "-1+i", "1-i"], &["-1", "-i", "0", "-2+i"]);
    s.member(&both("abs(arg z)<=pi/6")[0], &["1", "3^(1/2)+i", "3^(1/2)-i"], &["1+i", "0", "-1"]);
    s.member(&both("arg z<=pi")[0], &["-1", "i"], &["0"]);
    // 1 本の半直線
    let g = s.shape(&both("arg z=pi/4")[0]);
    // 箱（±5）の少し外まで描く。原点は ○
    assert!(g.solid >= 5.0 * 2f64.sqrt() && g.triangles == 0 && same_points(&g.holes, &at(&[(0.0, 0.0)])), "{g:?}");
    assert!(g.ends.iter().all(|p| (p[0] - p[1]).abs() < 1e-5 && p[0] > -1e-5), "{g:?}");
    s.member(&both("arg z=pi/4")[0], &["1+i"], &["0", "-1-i", "1"]);
    // 中が式: arg((z − 1)/(z + 1)) = π/2 は、上半分の単位円（円周角）
    s.member(&both("arg((z-1)/(z+1))=pi/2")[0], &["i", "3/5+4i/5"], &["-i", "1", "0", "2i"]);
    // 空の範囲
    dots(&s, &both("arg z>4")[0], &[]);
}

#[test]
fn comparisons_of_complex_values_need_real_values() {
    // z² < 1 は z² が実数の所だけ: 虚軸の全部と、実軸の −1 < x < 1
    let s = Sets::new();
    let row = &both("z^(2)<1")[0];
    s.member(row, &["i", "3i", "1/2", "0"], &["1", "2", "1+i"]);
    assert!(s.read(row).unwrap().contains("両辺が実数になる点だけ"));
}

#[test]
fn names_do_not_matter() {
    let s = Sets::new();
    s.names("⦃$∣($∈ℂ)∧(abs($-1)<1)⦄", &["z", "w", "s", "q", "c"]);
    // 同じ名前のスライダーがあっても、集合の中の名前
    let c = Sets::new().slider("c", 2.0);
    s.same("⦃c∣(c∈ℂ)∧(c^(4)=1)⦄", "⦃(x,y)∣(x,y)∈⦃(1,0),(-1,0),(0,1),(0,-1)⦄⦄");
    dots(&c, "⦃c∣(c∈ℂ)∧(c^(2)=-1)⦄", &[(0.0, 1.0), (0.0, -1.0)]);
    // 要素の名前の i は、虚数単位でない
    s.member("⦃i^2-i∣i∈(0,3)⦄", &["0", "5"], &["6", "-1"]);
    // ζ
    dots(&s, "⦃{zeta}∣({zeta}∈ℂ)∧({zeta}^(2)=-1)⦄", &[(0.0, 1.0), (0.0, -1.0)]);
    dots(&s, "⦃{zeta}∣({zeta}∈ℂ)∧(zeta({zeta}-1)=0)⦄", &[(0.0, 0.0), (1.0, 0.0)]);
}

// ---------------------------------------------------------------------------
// 所属
// ---------------------------------------------------------------------------

#[test]
fn membership_is_exact() {
    let s = Sets::new();
    s.member(&both("z^(4)=1")[0], &["i", "1", "-1", "-i"], &["1+i", "0", "2"]);
    // 数の値は元の式から: (1 + i)/√2 は 8 乗して 1、4 乗では −1
    s.member(&both("z^(8)=1")[0], &["(1+i)/2^(1/2)", "i"], &["(1+i)/2"]);
    s.member(&both("abs(z)<=1")[0], &["3/5+4i/5", "0", "i"], &["1+i", "3/5+4i/5+1/10^12"]);
    s.member(&both("abs(z)<1")[0], &["0", "i/2"], &["3/5+4i/5", "i"]);
    // 組でも同じ点
    s.member(&both("abs(z)<=1")[0], &[(0.0, 1.0)], &[(1.0, 1.0)]);
    // 名前の定義と、∉
    let a = Sets::new().def("A=⦃z∣(z∈ℂ)∧(abs(z)<=2)⦄");
    a.member("A", &["1+i", "2", "-2i"], &["2+i", "3"]);
    assert!(a.read("3∉A").unwrap().contains("成り立つ（真）"));
    // スライダーの点
    let p = a.slider("p", 1.0);
    assert!(p.read("p+i∈A").unwrap().contains("成り立つ（真）") && p.slider("p", 2.0).read("p+i∈A").unwrap().contains("成り立たない（偽）"));
    // 有限集合
    s.member("⦃1+i,2,-i⦄", &["1+i", "2", "-i"], &["1", "i"]);
}

// ---------------------------------------------------------------------------
// ほかの集合の機能と
// ---------------------------------------------------------------------------

#[test]
fn set_operations() {
    let s = Sets::new().def("A=⦃z∣(z∈ℂ)∧(abs(z)<2)⦄").def("B=⦃w∣(w∈ℂ)∧(abs(w)<1)⦄");
    // 輪・点を抜く・実軸の線分を抜く・点を足す
    let ring = s.shape("A∖B");
    assert!(close(ring.area, 3.0 * PI, 1e-2) && close(ring.solid, 2.0 * PI, 1e-2) && close(ring.dashed, 4.0 * PI, 1e-2), "{ring:?}");
    let g = s.shape("A∖⦃0,i⦄");
    assert!(same_points(&g.holes, &at(&[(0.0, 0.0), (0.0, 1.0)])) && close(g.area, 4.0 * PI, 1e-2), "{g:?}");
    let g = s.shape("A∪⦃3,3i⦄");
    assert!(same_points(&g.points, &at(&[(3.0, 0.0), (0.0, 3.0)])), "{g:?}");
    s.member("A∖[0,1]", &["i", "-1", "3/2"], &["0", "1/2", "1", "2"]);
    s.member("A∪[0,5]", &["i", "4"], &["4+i", "6"]);
    s.member("ℂ∖⦃0⦄", &["i", "1"], &["0"]);
    s.member("ℂ∖ℝ", &["i", "1-i"], &["0", "3"]);
    s.member("A^(c)", &["2", "2i", "3"], &["0", "1+i"]);
    s.member("⦃z∣(z∈ℂ∖⦃0⦄)∧(abs(z)<1)⦄", &["i/2"], &["0", "i"]);
    s.member("⦃z∣(z∈A)∧(Im z>0)⦄", &["i"], &["-i", "2i", "1"]);
    let g = s.shape("ℂ∖⦃0⦄");
    assert!(same_points(&g.holes, &at(&[(0.0, 0.0)])) && g.triangles > 0, "{g:?}");
    // 負の実軸に切れ目を入れた平面・線分を足した円板
    s.member("ℂ∖(-∞,0]", &["i", "1", "-1+i"], &["0", "-1", "-100"]);
    let g = s.shape("ℂ∖(-∞,0]");
    assert!(close(g.area, 100.0, 1e-2) && close(g.dashed, 5.0, 1e-2), "{g:?}");
    let g = s.shape("A∪[2,4]");
    assert!(close(g.area, 4.0 * PI, 1e-2) && close(g.solid, 2.0, 1e-2), "{g:?}");
    // 区間と混ぜた定義（保存した行と新しい行の文）も、ほかの行から使える
    for d in ["C=A∖[0,1]", "C=(A∖[0,1])"] {
        let s = Sets::new().def(d).def("D=C∪[3,4]").def("A=⦃z∣(z∈ℂ)∧(abs(z)<2)⦄");
        s.member("C", &["i", "-1", "3/2"], &["1/2", "2"]);
        s.member("D", &["i", "7/2"], &["1/2", "7/2+i"]);
        assert!(s.read(d).unwrap().starts_with("C の定義"));
    }
    // 平面の集合とも
    s.member("A∩⦃(x,y)∣y>0⦄", &["i"], &["-i", "2i"]);
}

#[test]
fn topology_and_area() {
    let s = Sets::new().def("A=⦃z∣(z∈ℂ)∧(abs(z)<1)⦄");
    for row in ["∂A", "∂⦃z∣(z∈ℂ)∧(abs(z)<1)⦄"] {
        let g = s.shape(row);
        assert!(close(g.solid, 2.0 * PI, 1e-2) && g.triangles == 0, "{row}: {g:?}");
    }
    let g = s.shape("@cl(A)");
    assert!(close(g.solid, 2.0 * PI, 1e-2) && g.dashed == 0.0 && close(g.area, PI, 1e-2), "{g:?}");
    // 円板の面積 π（面積の行の値は、値の行と同じ道で確かめる）
    assert!(s.read("y=@area(A)").is_ok(), "{:?}", s.read("y=@area(A)"));
    // 包含と等しさ
    assert!(s.read("⦃z∣(z∈ℂ)∧(z^(4)=1/16)⦄⊆A").unwrap().contains("成り立つ（真）"));
    assert!(s.read("⦃z∣(z∈ℂ)∧(z^(4)=1)⦄⊆A").unwrap().contains("成り立たない（偽）"));
    assert!(s.read("A⊆⦃z∣(z∈ℂ)∧(Re z<1)⦄").unwrap().contains("成り立つ（真）"));
}

#[test]
fn unions_with_points() {
    // 4 つの解と、小さい円板
    let g = Sets::new().shape("⦃z∣(z∈ℂ)∧(z^(4)=1)⦄∪⦃z∣(z∈ℂ)∧(abs(z)<1/2)⦄");
    assert!(same_points(&g.points, &at(&[(1.0, 0.0), (0.0, 1.0), (-1.0, 0.0), (0.0, -1.0)])) && close(g.area, PI / 4.0, 1e-2), "{g:?}");
    // 円板から解を抜く
    let g = Sets::new().shape("⦃z∣(z∈ℂ)∧(abs(z)<=2)⦄∖⦃z∣(z∈ℂ)∧(z^(2)=-1)⦄");
    assert!(same_points(&g.holes, &at(&[(0.0, 1.0), (0.0, -1.0)])) && close(g.area, 4.0 * PI, 1e-2), "{g:?}");
}

#[test]
fn images_of_complex_sets() {
    let s = Sets::new().def("A=⦃z∣(z∈ℂ)∧(abs(z)<=1)⦄").def("f(z)=2*z+i");
    // 1 次式の像は半径 2・中心 i の円板。3 つの書き方で同じ
    for row in ["⦃2*z+i∣z∈A⦄", "f(A)", "⦃f(z)∣z∈A⦄"] {
        let g = s.shape(row);
        assert!(close(g.area, 4.0 * PI, 1e-2), "{row}: {}", g.area);
        s.member(row, &["3i", "2+i", "0"], &["2+2i", "-2i", "3"]);
    }
    // 2 乗の像: 扇 0 ≤ arg z ≤ π/2 の単位円板は、上半分の円板へ
    let q = Sets::new().def("S=⦃z∣(z∈ℂ)∧(abs(z)<=1,Re z>=0,Im z>=0)⦄");
    let g = q.shape("⦃z^2∣z∈S⦄");
    assert!(close(g.area, PI / 2.0, 2e-2), "{g:?}");
    // 解の像: z⁴ = 1 の 2 乗は ±1
    dots(&Sets::new().def("U=⦃z∣(z∈ℂ)∧(z^(4)=1)⦄"), "⦃z^2∣z∈U⦄", &[(1.0, 0.0), (-1.0, 0.0)]);
    // 主値の平方根の像は、右半分の円板。e^z の像の所属は、z = πi/2・0 から
    let g = Sets::new().def("A=⦃z∣(z∈ℂ)∧(abs(z)<=1)⦄").shape("⦃sqrt(z)∣z∈A⦄");
    assert!(close(g.area, PI / 2.0, 3e-2), "{g:?}");
    Sets::new().def("A=⦃z∣(z∈ℂ)∧(abs(z)<=2)⦄").member("⦃e^(z)∣z∈A⦄", &["i", "1"], &[]);
    // 逆像 f⁻¹(B): |2z + i| ≤ 1 は中心 −i/2・半径 1/2
    let g = s.shape("⦃z∣(z∈ℂ)∧(f(z)∈A)⦄");
    assert!(close(g.area, PI / 4.0, 1e-2), "{g:?}");
    // |f(z)| の条件（関数の定義は開いて読む）
    let g = s.shape("⦃z∣(z∈ℂ)∧(abs(f(z))<2)⦄");
    assert!(close(g.area, PI, 1e-2) && close(g.dashed, 2.0 * PI, 1e-2), "{g:?}");
}

#[test]
fn numbers_and_claims() {
    let s = Sets::new().def("A=⦃z∣(z∈ℂ)∧(abs(z)<=1)⦄").def("U=⦃z∣(z∈ℂ)∧(z^(4)=1)⦄");
    let holds = |row: &str| s.read(row).unwrap_or_else(|e| panic!("{row}: {e}")).contains("成り立つ（真）");
    assert!(holds("⦃1,-1⦄⊆U") && holds("⦃1,i,-1,-i⦄=U") && holds("U⊆A") && holds("A⊆ℂ") && holds("ℂ⊆ℂ"));
    assert!(!holds("U⊆ℝ") && !holds("U⊆⦃1,i⦄") && !holds("A=U"));
    // 集合の計算: 2A は半径 2、A + A も
    for row in ["2A", "A+A"] {
        assert!(close(s.shape(row).area, 4.0 * PI, 1e-2), "{row}");
    }
    // z ∈ A の行は A そのもの
    s.same("z∈A", "A");
    // 像の所属と、|z| の像（実数の集合）
    s.member("⦃e^(i*t)∣0<=t<=pi⦄", &["i", "-1", "1"], &["-i", "0", "2"]);
    s.member("⦃z^2∣z∈ℂ,abs(z)<=1⦄", &["1", "i", "-1"], &["2", "1+i"]);
    s.same("⦃abs(z)∣z∈ℂ,abs(z-3)<=1⦄", "⦃x∣2<=x<=4⦄");
    s.same("⦃z*conj(z)∣z∈A⦄", "⦃x∣0<=x<=1⦄");
}

#[test]
fn undefined_values_are_left_out() {
    // 1/z・ln z の 0 は入らない。図では ○
    let s = Sets::new();
    for cond in ["abs(1/z)>1", "Re(ln(z))<0"] {
        let g = s.shape(&both(cond)[0]);
        assert!(same_points(&g.holes, &at(&[(0.0, 0.0)])) && close(g.area, PI, 1e-2), "{cond}: {g:?}");
    }
    s.member(&both("abs(1/z)>1")[0], &["1/2", "i/2"], &["0", "1"]);
}

#[test]
fn indexed_families() {
    let s = Sets::new().def("D_(n)=⦃z∣(z∈ℂ)∧(abs(z-n)<=1/2)⦄");
    s.member("D_1", &["1", "3/2", "1+i/2"], &["0", "1+i"]);
    let g = s.shape("@bigcup(n; 1<=n<=3) D_(n)");
    assert!(close(g.area, 3.0 * PI / 4.0, 2e-2), "{g:?}");
    let g = Sets::new().shape("@bigcup(n; 1<=n<=3) ⦃z∣(z∈ℂ)∧(abs(z-n*i)<1/4)⦄");
    assert!(close(g.area, 3.0 * PI / 16.0, 2e-2), "{g:?}");
}

#[test]
fn sliders() {
    let row = |n: f64| Sets::new().slider("n", n);
    for n in 2..=9 {
        assert_eq!(row(n as f64).shape("⦃z∣(z∈ℂ)∧(z^(n)=1)⦄").points.len(), n, "n = {n}");
    }
    let s = |k: f64| Sets::new().half(20.0).slider("k", k).shape("⦃z∣(z∈ℂ)∧(abs(z-i)<k*abs(z+i))⦄");
    // k < 1 は円の内側: 中心 i(1 + k²)/(1 − k²)、半径 2k/(1 − k²)
    let k = 0.5;
    assert!(close(s(k).area, PI * (2.0 * k / (1.0 - k * k)).powi(2), 1e-2), "{}", s(k).area);
    // 扇の開き
    let a = |v: f64| Sets::new().slider("a", v).shape("⦃z∣(z∈ℂ)∧(0<arg z<a,abs(z)<1)⦄");
    assert!(close(a(0.9).area, 0.45, 2e-2) && close(a(3.1).area, 1.55, 2e-2) && close(a(4.0).area, PI / 2.0, 2e-2), "{} {} {}", a(0.9).area, a(3.1).area, a(4.0).area);
    // 消えた方程式（a = 0）でも誤りにならない
    let e = |v: f64| Sets::new().slider("a", v).shape("⦃z∣(z∈ℂ)∧(z^(2)=a)⦄").points.len();
    assert_eq!([e(1.0), e(0.0), e(-1.0)], [2, 1, 2]);
}

// ---------------------------------------------------------------------------
// 変えない所
// ---------------------------------------------------------------------------

#[test]
fn rows_without_the_complex_plane_stay() {
    let s = Sets::new();
    dots(&s, "⦃z∣z^(4)=1⦄", &[(1.0, 0.0), (-1.0, 0.0)]);
    s.same("⦃z^2∣abs(z-1)<=1⦄", "⦃x∣0<=x<=4⦄");
    // 要素が式の像の行は、今までの道
    let g = s.shape("⦃z^2∣z∈ℂ,abs(z)<=1⦄");
    assert!(g.kind.contains("要素は複素数") && close(g.area, 2.0 * PI, 1e-2), "{g:?}");
    assert!(s.read("ℂ").is_ok());
    // 決めた名前の点・平面の集合の所属の誤りは、今までどおり
    assert!(Sets::new().def("P=⦃(x,y)∣x>0⦄").error("z∈P").contains("2 次元"));
    // 数直線だけの集合に、虚数の所属
    assert!(s.read("i∈[0,1]").unwrap().contains("偽"));
    assert!(s.read("i∈ℂ").unwrap().contains("真"));
}
