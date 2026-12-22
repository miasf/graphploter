//! 量化の開いた端と、割れない所（文書 26 の SN2）。答えは手計算: 点ごとの所属と、描いた形（線の端・○・実線と破線）で見る。

#[path = "common/sets.rs"]
mod sets;

use sets::{openings, same_points, Sets};
use std::f64::consts::{PI, TAU};

/// 数直線の集合: 入る点・入らない点
#[track_caller]
fn line(set: &str, yes: &[f64], no: &[f64]) {
    Sets::new().member(set, yes, no);
}

/// 平面の集合: 入る点・入らない点
#[track_caller]
fn plane(set: &str, yes: &[(f64, f64)], no: &[(f64, f64)]) {
    Sets::new().member(set, yes, no);
}

/// 節の表（数直線）
#[test]
fn table_on_the_line() {
    line("⦃x∣@exists(t∈(0,1)) x=3t⦄", &[1.5], &[0.0, 3.0]);
    line("⦃x∣@exists(t∈[0,1)) x=3t⦄", &[0.0], &[3.0]);
    line("⦃x∣@exists(t∈(-1,2)) x=t^2⦄", &[0.0, 1.0], &[4.0, -0.5]);
    line("⦃x∣@exists(t∈(0,1)) x=t^2-t⦄", &[-0.25, -0.1], &[0.0, -0.26]);
    line("⦃x∣@exists(t∈(0,1)) x>=t+1⦄", &[1.01], &[1.0]);
    line("⦃x∣@forall(t∈(0,1)) x>t⦄", &[1.0, 3.0], &[0.99]);
    line("⦃x∣@exists(t) x t=2⦄", &[1.0, -3.0], &[0.0]);
    line("⦃x∣@exists(t) x t=3⦄", &[1.0], &[0.0]);
    line("⦃x∣@exists(t,0,1) x(1-t)=1⦄", &[1.0, 4.0], &[0.0, 0.5]);
    line("⦃x∣¬(@exists(t∈(0,1)) x=t)⦄", &[0.0, 1.0], &[0.5]);
    line("⦃x∣@exists(t∈(2,2)) x=t⦄", &[], &[2.0]);
    line("⦃x∣@exists(t∈[2,2]) x=t⦄", &[2.0], &[1.0]);
}

/// 節の表（平面）
#[test]
fn table_on_the_plane() {
    plane("⦃(x,y)∣@exists(t∈(0,1)) x^2+y^2<=t⦄", &[(0.9, 0.0), (0.0, 0.0)], &[(1.0, 0.0)]);
    plane("⦃(x,y)∣@exists(t∈(0,1)) (x-t)^2+y^2<=1⦄", &[(0.5, 1.0), (0.5, 0.0), (-0.9, 0.0)], &[(0.0, 1.0), (-1.0, 0.0), (2.0, 0.0), (1.0, 1.0)]);
    plane("⦃(x,y)∣@exists(t∈(0,1]) y=t x⦄", &[(0.0, 0.0), (1.0, 1.0), (-1.0, -0.5)], &[(1.0, 0.0), (0.0, 1.0)]);
    plane("⦃(x,y)∣@exists(t) y=t x⦄", &[(0.0, 0.0), (1.0, 5.0)], &[(0.0, 1.0)]);
    plane("⦃(x,y)∣@exists(t) (x-1)/t=y⦄", &[(3.0, 2.0), (1.0, 0.0)], &[(1.0, 2.0), (3.0, 0.0)]);
}

/// 縁の線の種類と ○
#[test]
fn edges_are_dashed_where_open() {
    let s = Sets::new();
    s.same("⦃x∣@exists(t∈(0,1)) x=3t⦄", "⦃x∣0<x<3⦄");
    s.same("⦃x∣@exists(t∈(0,1)) x=t^2-t⦄", "⦃x∣-1/4<=x<0⦄");
    s.same("⦃x∣@exists(t∈(-1,2)) x=t^2⦄", "⦃x∣0<=x<4⦄");
    s.same("⦃x∣@forall(t∈(0,1)) x>t⦄", "⦃x∣x>=1⦄");
    s.same("⦃x∣@exists(t∈(0,1)) x>=t+1⦄", "⦃x∣x>1⦄");
    s.same("⦃x∣@exists(t) x t=2⦄", "⦃x∣x≠0⦄");
    s.same("⦃(x,y)∣@exists(t∈(0,1)) x^2+y^2<=t⦄", "⦃(x,y)∣x^2+y^2<1⦄");
    // 長丸: 上下の辺（長さ 1 ずつ）は実線、両側の半円は破線
    let g = s.shape("⦃(x,y)∣@exists(t∈(0,1)) (x-t)^2+y^2<=1⦄");
    assert!((g.solid - 2.0).abs() < 0.1 && (g.dashed - TAU).abs() < 0.1 && (g.area - (2.0 + PI)).abs() < 0.05, "{g:?}");
    // 閉じた範囲の長丸は、縁の全部が実線
    let g = s.shape("⦃(x,y)∣@exists(t,0,1) (x-t)^2+y^2<=1⦄");
    assert!((g.solid - 2.0 - TAU).abs() < 0.1 && g.dashed == 0.0, "{g:?}");
    // 0 < y/x ≤ 1 と原点: y = x は実線、y = 0 は破線（箱 ±5 の縁まで）、面積は 25
    let g = s.shape("⦃(x,y)∣@exists(t∈(0,1]) y=t x⦄");
    assert!((g.solid - 200f64.sqrt()).abs() < 0.1 && (g.dashed - 10.0).abs() < 0.1 && (g.area - 25.0).abs() < 0.2, "{g:?}");
    // 原点は、どの t でもよいので入る（●）。y 軸は抜ける
    let origin = |g: &sets::Shape| same_points(&g.marks, &[[0.0; 3]]) && g.holes.is_empty();
    assert!(origin(&g), "{g:?}");
    for row in ["⦃(x,y)∣@exists(t) y=t x⦄", "@exists(t) y=t x"] {
        let g = s.shape(row);
        assert!(origin(&g) && (g.dashed - 10.0).abs() < 0.1 && g.solid == 0.0 && (g.area - 100.0).abs() < 0.5, "{row}: {g:?}");
    }
    // x ≠ 1 ∧ y ≠ 0 と点 (1, 0)
    let g = s.shape("⦃(x,y)∣@exists(t) (x-1)/t=y⦄");
    assert!(same_points(&g.marks, &[[1.0, 0.0, 0.0]]) && (g.dashed - 20.0).abs() < 0.2 && (g.area - 100.0).abs() < 0.5, "{g:?}");
    // x t ≤ y: y > 0 ∨ y > x ∨ 原点。縁は破線（y = 0 の x > 0 と、y = x の x < 0）
    let g = s.shape("⦃(x,y)∣@exists(t∈(0,1)) x t<=y⦄");
    assert!(origin(&g) && (g.dashed - 5.0 - 50f64.sqrt()).abs() < 0.1 && g.solid == 0.0 && (g.area - 62.5).abs() < 0.5, "{g:?}");
    // 曲線と点: x = 0 も入る放物線 y = x²（点の枝は x = 0 ∧ y = 0）。(x − 1) t = y なら、x = 1 の点は y = 0 ≠ 1² で無い
    let g = s.shape("⦃(x,y)∣@exists(t) x t=y∧y=x^2⦄");
    assert!(same_points(&g.points, &[[0.0; 3]]) && g.holes.is_empty() && g.solid > 11.0, "{g:?}");
    assert!(s.shape("⦃(x,y)∣@exists(t) (x-1)t=y∧y=x^2⦄").points.is_empty());
    // x t² = y: x と y が同じ符号の所。y = 0 は実線、x = 0 は原点だけ入る
    let g = s.shape("⦃(x,y)∣@exists(t) x t^2=y⦄");
    assert!(origin(&g) && (g.solid - 10.0).abs() < 0.1 && (g.dashed - 10.0).abs() < 0.1 && (g.area - 50.0).abs() < 0.5, "{g:?}");
    // 根が 1 つの範囲に収まるとは限らない等式: 円周の和（外の半円 2 つと、内側の抜けた所の弧 4 本 × π/3 が破線）
    let g = s.shape("@exists(t∈(0,1)) (x-t)^2+y^2=1");
    assert!((g.solid - 2.0).abs() < 0.05 && (g.dashed - TAU * 5.0 / 3.0).abs() < 0.05, "{g:?}");
    // 点だけになる集合
    assert!(same_points(&s.shape("⦃x∣@exists(t∈(0,1)) x t=x⦄").points, &[[0.0; 3]]));
    // 行の先頭でも同じ: 0 < x² + y² < 1（原点に ○）
    let g = s.shape("@exists(t∈(0,1)) x^2+y^2=t");
    assert!((g.dashed - TAU).abs() < 0.05 && g.solid == 0.0 && same_points(&g.holes, &[[0.0; 3]]), "{g:?}");
}

/// 性質「端」: 端の開閉の 4 通りで、答えの端だけが変わる
#[test]
fn four_openings() {
    let s = Sets::new();
    let lt = |open: bool| if open { "<" } else { "<=" };
    for (range, a, b) in openings("0", "1") {
        let q = |body: &str| format!("⦃x∣@exists(t∈{range}) {body}⦄");
        s.same(&q("x=3t"), &format!("⦃x∣0{}x{}3⦄", lt(a), lt(b)));
        // 減る関数は、端が入れ替わる
        s.same(&q("x=1-2t"), &format!("⦃x∣-1{}x{}1⦄", lt(b), lt(a)));
        s.same(&q("x=2^t"), &format!("⦃x∣1{}x{}2⦄", lt(a), lt(b)));
        s.same(&q("x=t^2+t"), &format!("⦃x∣0{}x{}2⦄", lt(a), lt(b)));
        s.same(&q("x<=t"), &format!("⦃x∣x{}1⦄", lt(b)));
        // 厳密な不等号は、端の開閉によらない
        s.same(&q("x<t"), "⦃x∣x<1⦄");
        // ∀ t, x ≥ t は開閉によらず x ≥ 1。∀ t, x > t は上の端が閉じているときだけ 1 が抜ける
        s.same(&format!("⦃x∣@forall(t∈{range}) x>=t⦄"), "⦃x∣x>=1⦄");
        s.same(&format!("⦃x∣@forall(t∈{range}) x>t⦄"), if b { "⦃x∣x>=1⦄" } else { "⦃x∣x>1⦄" });
        // 円板の和の塗り: 縁の種類だけが変わる
        let disk = s.shape(&format!("⦃(x,y)∣@exists(t∈{range}) x^2+y^2<=t⦄"));
        let (on, off) = if b { (disk.dashed, disk.solid) } else { (disk.solid, disk.dashed) };
        assert!((on - TAU).abs() < 0.05 && off == 0.0 && (disk.area - PI).abs() < 0.03, "{range}: {disk:?}");
    }
}

/// 性質「書き方」「名前」「空」「細かさ」
#[test]
fn properties() {
    let s = Sets::new();
    // ∃t ∈ S, φ と ∃t (t ∈ S ∧ φ)、∀t ∈ S, φ と ¬∃t ∈ S, ¬φ
    for (range, ..) in openings("0", "1") {
        s.same(&format!("⦃x∣@exists(t∈{range}) x=3t⦄"), &format!("⦃x∣@exists(t) t∈{range}∧x=3t⦄"));
        s.same_at(&format!("⦃x∣@forall(t∈{range}) x>t⦄"), &format!("⦃x∣¬(@exists(t∈{range}) x<=t)⦄"), &[0.0, 0.5, 1.0, 2.0]);
    }
    s.same("⦃x∣@exists(t∈(0,1)) x=3t⦄", "⦃x∣@exists(t∈(0,1)) x/3=t⦄");
    for row in ["⦃x∣@exists($∈(0,1]) x=$^2-$⦄", "⦃(x,y)∣@exists($∈(0,1)) (x-$)^2+y^2<=1⦄", "⦃(x,y)∣@exists($∈[0,1)) y=$ x⦄"] {
        s.names(row, &["t", "s", "k", "a"]);
    }
    // 同じ名前のスライダーがあっても同じ
    Sets::new().slider("t", 7.0).same("⦃x∣@exists(t∈(0,1)) x=3t⦄", "⦃x∣0<x<3⦄");
    for empty in ["(2,2)", "(2,2]", "[2,2)", "(2,1)", "[2,1]"] {
        assert!(s.shape(&format!("⦃x∣@exists(t∈{empty}) x=t⦄")).is_empty(), "{empty}");
        s.member(&format!("⦃x∣@forall(t∈{empty}) x>t⦄"), &[-1.0, 0.0, 9.0], &[]);
        assert!(s.shape(&format!("@exists(t∈{empty}) x^2+y^2=t")).is_empty(), "{empty}");
    }
    for row in ["⦃x∣@exists(t∈(0,1)) x=t^2-t⦄", "⦃x∣@exists(t∈(0,1)) x=3t⦄", "⦃x∣@exists(t) x t=2⦄"] {
        s.steady(row);
    }
}

/// 節に無い例: いろいろな関数・端
#[test]
fn other_functions() {
    line("⦃x∣@exists(t∈(0,∞)) x=1/t⦄", &[0.01, 1.0, 50.0], &[0.0, -1.0]);
    line("⦃x∣@exists(t∈(-1,1]) x=t^3⦄", &[1.0, 0.0, -0.9], &[-1.0]);
    line("⦃x∣@exists(t∈(0,1)) x=e^t⦄", &[1.01, 2.7], &[1.0, 3.0]);
    line("⦃x∣@exists(t∈(-∞,1)) x=t^2⦄", &[0.0, 1.0, 9.0], &[-0.1]);
    line("⦃x∣@exists(t∈(1,∞)) x=t^2⦄", &[1.1, 9.0], &[1.0, 0.0]);
    // 解けない関数: 最小・最大が範囲の内側で取られるか
    line("⦃x∣@exists(t∈(0,pi)) x=sin(t)⦄", &[1.0, 0.5], &[0.0, 1.1]);
    line("⦃x∣@exists(t∈(0,2pi)) x=cos(t)⦄", &[-1.0, 0.9], &[1.0]);
    line("⦃x∣@exists(t∈(0,4pi)) x=cos(t)⦄", &[-1.0, 1.0], &[1.1]);
    line("⦃x∣@exists(t∈(0,1)) x=t^3+t⦄", &[0.1, 1.9], &[0.0, 2.0]);
    line("⦃x∣@exists(t∈(0,1]) x=t^3+t⦄", &[2.0], &[0.0]);
    line("⦃x∣@exists(t∈(0,pi)) x>=sin(t)⦄", &[0.01, 2.0], &[0.0]);
    line("⦃x∣@exists(t∈[0,pi)) x>=sin(t)⦄", &[0.0], &[-0.01]);
}

/// 節に無い例: 不等式の組・∀
#[test]
fn inequalities() {
    // x² ≤ t ≤ x
    line("⦃x∣@exists(t∈(0,1)) x^2<=t∧t<=x⦄", &[0.01, 0.99], &[0.0, 1.0]);
    line("⦃x∣@exists(t,0,1) x^2<=t∧t<=x⦄", &[0.0, 1.0], &[1.01]);
    // t² − 2xt + 1 ≤ 0（t + 1/t ≤ 2x）
    line("⦃x∣@exists(t∈(0,1)) t^2-2x t+1<=0⦄", &[1.01, 3.0], &[1.0, 0.0]);
    line("⦃x∣@exists(t∈(0,1]) t^2-2x t+1<=0⦄", &[1.0], &[0.9]);
    // 係数が座標による 1 次・2 次
    plane("⦃(x,y)∣@exists(t∈(0,1)) x t<=y⦄", &[(0.0, 0.0), (1.0, 0.5), (-1.0, -0.5)], &[(1.0, 0.0), (-1.0, -1.0), (0.0, -1.0)]);
    plane("⦃(x,y)∣@forall(t∈(0,1)) x t<=y⦄", &[(0.0, 0.0), (1.0, 1.0), (-1.0, 0.0)], &[(1.0, 0.9), (0.0, -0.1)]);
    plane("⦃(x,y)∣@forall(t∈(0,1)) x t<y⦄", &[(1.0, 1.0), (-1.0, 0.0)], &[(0.0, 0.0), (1.0, 0.9)]);
    // x t² + y t + 1 ≤ 0
    plane("⦃(x,y)∣@exists(t∈(0,1)) x t^2+y t+1<=0⦄", &[(4.0, -4.0), (0.0, -1.1), (-1.1, 0.0)], &[(0.0, 0.0), (1.0, -2.0), (0.0, -1.0), (-1.0, 0.0)]);
    // 端が無限
    line("⦃x∣@exists(t∈(0,∞)) x>=t⦄", &[0.1], &[0.0]);
    line("⦃x∣@exists(t∈(1,∞)) t^2<=x⦄", &[1.1], &[1.0]);
    line("⦃x∣@forall(t∈(0,1)) x^2>t⦄", &[1.0, -1.0], &[0.9]);
    line("⦃x∣@forall(t∈(0,1)) t^2+x>0⦄", &[0.0], &[-0.1]);
    line("⦃x∣@forall(t∈(-1,1)) t^2+x>0⦄", &[0.1], &[0.0]);
    line("⦃x∣@forall(t∈(0,1)) x≠t⦄", &[0.0, 1.0], &[0.5]);
    // 絶対値・入れ子（min・max に分かれる）
    line("⦃x∣@forall(t∈(0,1)) abs(x-t)<1⦄", &[0.0, 1.0, 0.5], &[-0.1, 1.1]);
    line("⦃x∣@exists(t∈(0,1)) abs(x-t)<=1⦄", &[-0.99, 1.99], &[-1.0, 2.0]);
    line("⦃x∣@forall(s∈(0,1)) @exists(t∈(0,1)) x<s t⦄", &[0.0, -1.0], &[0.1]);
    line("⦃x∣@forall(s∈(0,1)) @exists(t∈(0,1)) x>s+t⦄", &[1.0], &[0.9]);
    line("⦃x∣@exists(t∈(0,1)) @forall(s∈(0,1)) x>s+t⦄", &[1.1], &[1.0]);
    // ひし形の和: 上下の頂点の間（長さ 1 ずつ）は実線、両側の辺 4 本（√2 ずつ）は破線
    let g = Sets::new().shape("⦃(x,y)∣@exists(t∈(0,1)) abs(x-t)+abs(y)<=1⦄");
    assert!((g.solid - 2.0).abs() < 0.05 && (g.dashed - 32f64.sqrt()).abs() < 0.05 && (g.area - 4.0).abs() < 0.05, "{g:?}");
    // 「または」・「かつ」の ∀
    line("⦃x∣@forall(t∈(0,1)) x>t∨x<=0⦄", &[1.0, 0.0], &[0.5]);
    line("⦃x∣@forall(t∈(0,1)) x>t∧x<2-t⦄", &[1.0], &[0.99, 1.01]);
}

/// 割れない所: 係数が 0 になる所の枝
#[test]
fn division_by_zero_is_not_a_solution() {
    // x t² + y t = 0（t ≠ 0 なので y = −xt）
    plane("⦃(x,y)∣@exists(t∈(0,1)) x t^2+y t=0⦄", &[(0.0, 0.0), (1.0, -0.5)], &[(1.0, 0.0), (1.0, -1.0), (0.0, 1.0)]);
    plane("⦃(x,y)∣@exists(t) x t^2=y⦄", &[(0.0, 0.0), (1.0, 0.0), (-1.0, -2.0)], &[(0.0, 1.0), (1.0, -1.0)]);
    plane("⦃(x,y)∣@exists(t) x sqrt(t)=y⦄", &[(0.0, 0.0), (1.0, 2.0), (1.0, 0.0)], &[(0.0, 1.0), (1.0, -1.0)]);
    // x ln t = y で t < 0 だけなら、x = y = 0 でも t が無い
    plane("⦃(x,y)∣@exists(t∈(-2,-1)) x ln(t)=y⦄", &[], &[(0.0, 0.0), (1.0, 1.0)]);
    line("⦃x∣@exists(t) t^(-1)=x⦄", &[1.0, -1.0], &[0.0]);
    line("⦃x∣@exists(t) t^(-2)=x⦄", &[1.0], &[0.0, -1.0]);
    line("⦃x∣@exists(t) 1/t=x⦄", &[1.0, -1.0], &[0.0]);
    // 分母が座標（閉じた範囲でも）
    plane("⦃(x,y)∣@exists(t,-1,1) t/x=y⦄", &[(1.0, 1.0), (-1.0, 0.0), (0.5, -2.0)], &[(0.0, 0.0), (0.0, 1.0), (1.0, 1.1)]);
    plane("⦃(x,y)∣@exists(t) t/x=y⦄", &[(1.0, 3.0), (2.0, 0.0)], &[(0.0, 0.0), (0.0, 1.0)]);
    // 残りの条件は、どの t でもよい枝にも付く
    plane("⦃(x,y)∣@exists(t∈(0,1)) x t=y∧t>1/2⦄", &[(0.0, 0.0), (4.0, 3.0)], &[(4.0, 2.0), (4.0, 4.0), (0.0, 1.0)]);
    plane("⦃(x,y)∣@exists(t) x t=y∧t≠1⦄", &[(0.0, 0.0), (1.0, 2.0)], &[(1.0, 1.0), (0.0, 1.0)]);
    plane("⦃(x,y)∣@exists(t) x t=y∧x t=2y⦄", &[(0.0, 0.0), (1.0, 0.0)], &[(0.0, 1.0), (1.0, 1.0)]);
    // 係数がスライダー: 0 なら「どの t でもよい」か「無い」、0 でなければ今の式のまま
    Sets::new().slider("a", 0.0).member("⦃x∣@exists(t) a t=x⦄", &[0.0], &[1.0]);
    Sets::new().slider("a", 2.0).member("⦃x∣@exists(t∈(0,1)) a t=x⦄", &[1.0], &[0.0, 2.0]);
}

/// 入れ子・スライダーの端・定義の中
#[test]
fn nested_and_sliders() {
    line("⦃x∣@exists(s∈(0,1)) @exists(t∈(0,1)) x=s+t⦄", &[0.01, 1.0, 1.99], &[0.0, 2.0]);
    line("⦃x∣@exists((s,t)∈(0,1]×[0,1]) x=s+t⦄", &[2.0, 1.0], &[0.0]);
    // どの s でも 0 < x < 2s になる x は無い。s ∈ (1, 2) なら 0 < x ≤ 2
    line("⦃x∣@forall(s∈(0,1)) @exists(t∈(0,2)) x=s t⦄", &[], &[0.0, 0.5, 2.0]);
    line("⦃x∣@forall(s∈(1,2)) @exists(t∈(0,2)) x=s t⦄", &[0.1, 2.0], &[0.0, 2.1]);
    let s = Sets::new().slider("b", 1.5).def("A=⦃x∣@exists(t∈(0,b)) x=t^2⦄");
    s.same("A", "⦃x∣0<x<2.25⦄");
    s.member("A", &[1.0], &[0.0, 2.25]);
    s.same("⦃x∣@exists(t∈(-b,b]) x=2t⦄", "⦃x∣-3<x<=3⦄");
    // 端が等しくなったスライダー
    assert!(Sets::new().slider("b", 0.0).shape("⦃x∣@exists(t∈(0,b]) x=t⦄").is_empty());
    // 有限集合と組にした範囲
    line("⦃x∣@exists(t∈(0,2]) t∈⦃0,1,2⦄∧x=t⦄", &[1.0, 2.0], &[0.0]);
}

/// 解けない式は、分かる誤りか注記
#[test]
fn unreadable_forms_are_told() {
    let s = Sets::new();
    // t について解けない等式だけの集合は、行の先頭の ∃ と同じ図にして、端の点を描き分けていないことを知らせる（SN10）
    let set = s.shape("⦃(x,y)∣@exists(t∈(0,1)) y=sin(t x)⦄");
    assert!(set == s.shape("@exists(t∈(0,1)) y=sin(t x)") && set.area > 1.0 && set.kind.contains("開いた端の点は描き分けていない"), "{set:?}");
    // ほかの集合との演算の中では、まだ誤り
    assert!(s.error("⦃(x,y)∣@exists(t∈(0,1)) y=sin(t x)⦄∩⦃(x,y)∣x>0⦄").contains("∃t の中の等式が t について解けません"));
    // 端が座標の範囲は読める（SN7）
    assert!(s.read("@exists(t∈(0,x)) y<t").is_ok());
    assert!(s.error("@exists(t∈(0,q)) x<t").contains('q'));
    assert!(s.error("@exists(t∈(0,1))").contains("条件を書いてください"));
    // 行の先頭の曲線（t について解けない）は、曲線のまま描いて、端の点が入らないことを知らせる
    let g = Sets::new().solid().shape("@exists(t∈(0,pi)) x=cos(t),y=sin(t),z=0");
    assert!((g.solid - PI).abs() < 0.01 && g.kind.contains("端の点"), "{g:?}");
}

/// 閉じた端は今までの図（ビットまで）: 範囲の書き方だけを替えても同じ
#[test]
fn closed_ends_do_not_change() {
    let s = Sets::new();
    for (old, new) in [
        ("⦃x∣@exists(t,0,1) x=3t⦄", "⦃x∣@exists(t∈[0,1]) x=3t⦄"),
        ("@exists(t,0,1) x^2+y^2=t", "@exists(t∈[0,1]) x^2+y^2=t"),
        ("@forall(t,0,1) x>t", "@forall(t∈[0,1]) x>t"),
        ("x>0∧(@exists(t,0,∞) y=t)", "x>0∧(@exists(t∈[0,∞)) y=t)"),
    ] {
        assert_eq!(s.shape(old), s.shape(new), "{old}");
    }
}
