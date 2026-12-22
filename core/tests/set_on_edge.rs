//! 縁に乗る曲線と、領域・曲線・点の和（文書 26 の SN8）。答えは手計算。
//!
//! 曲線の頂点は 32 ビットに丸めてあるので、領域の縁の上に乗る曲線は、値の符号だけで切ると丸めの向きしだいで消えていた。
//! 縁の上の部分は、等号つきの条件なら残り、狭義の条件なら消える。

#[path = "common/sets.rs"]
mod sets;

use sets::{same_points, Sets, Shape, P3};
use std::f64::consts::PI;

const FINE: [u32; 6] = [60, 80, 100, 128, 160, 200];

#[track_caller]
fn near(got: f64, want: f64, tol: f64) {
    assert!((got - want).abs() <= tol, "{got}（答えは {want}）");
}

/// 曲線だけの図: 線の長さと端
#[track_caller]
fn curve(s: &Sets, row: &str, length: f64, ends: &[P3]) {
    for n in FINE {
        let g = s.clone().fineness(n).shape(row);
        assert!((g.solid - length).abs() <= 1e-3 * length.max(1.0), "{row}（細かさ {n}）: 長さ {}（答えは {length}）", g.solid);
        assert!(same_points(&g.ends, ends), "{row}（細かさ {n}）: 端 {:?}（答えは {ends:?}）", g.ends);
        assert!(g.points.is_empty(), "{row}（細かさ {n}）: 余分な点 {:?}", g.points);
    }
}

#[track_caller]
fn nothing(s: &Sets, row: &str) {
    for n in FINE {
        let g = s.clone().fineness(n).shape(row);
        assert!(g.is_empty(), "{row}（細かさ {n}）: 空のはず {g:?}");
    }
}

/// 点・印を除いた図（塗り・実線・破線・○）が同じ
#[track_caller]
fn same_body(a: &Shape, b: &Shape) {
    assert_eq!(a.triangles, b.triangles);
    near(a.area, b.area, 1e-9);
    near(a.solid, b.solid, 1e-6);
    near(a.dashed, b.dashed, 1e-6);
    assert!(same_points(&a.ends, &b.ends) && same_points(&a.holes, &b.holes), "{a:?} と {b:?}");
}

const SQUARE: &str = "⦃(x,y)∣abs(x)<=1,abs(y)<=1⦄";
const DISK: &str = "⦃(x,y)∣x^2+y^2<1⦄";

// ---- 縁に乗る曲線 ----

#[test]
fn axes_on_the_edge_of_a_square() {
    let s = Sets::new();
    let (o, a, b) = ([0.0; 3], [2.0, 0.0, 0.0], [0.0, 2.0, 0.0]);
    curve(&s, "⦃(x,y)∣x y=0,0<=x<=2,0<=y<=2⦄", 4.0, &[a, b]);
    // x > 0 なら縦の線が消え、原点も入らない
    curve(&s, "⦃(x,y)∣x y=0,0<x<=2,0<=y<=2⦄", 2.0, &[o, a]);
    nothing(&s, "⦃(x,y)∣x y=0,0<x<=2,0<y<=2⦄");
    // 集合の括弧の無い行・条件の順・不等号の向き・両辺の入れ替え
    for row in ["x y=0,0<=x<=2,0<=y<=2", "⦃(x,y)∣0<=y<=2,2>=x>=0,0=x y⦄", "⦃(x,y)∣x y=0⦄∩⦃(x,y)∣0<=x<=2,0<=y<=2⦄"] {
        curve(&s, row, 4.0, &[a, b]);
    }
}

#[test]
fn a_line_on_its_own_half_plane() {
    let s = Sets::new();
    let whole = 10.0 * 2f64.sqrt();
    let ends = [[-5.0, -5.0, 0.0], [5.0, 5.0, 0.0]];
    for cond in ["x<=y", "y>=x", "y<=x", "(x-y)^2<=0", "abs(x-y)<=0", "2x-2y<=0", "x^3<=y^3", "e^x<=e^y"] {
        curve(&s, &format!("y=x,{cond}"), whole, &ends);
        curve(&s, &format!("x=y,{cond}"), whole, &ends);
        // 集合の行の曲線は、表示範囲より少し広く作る: 条件の無い直線と同じ
        s.same(&format!("⦃(x,y)∣y=x,{cond}⦄"), "⦃(x,y)∣y=x⦄");
        curve(&s, &format!("⦃(x,y)∣y=x,{cond},-3<=x<=4⦄"), 7.0 * 2f64.sqrt(), &[[-3.0, -3.0, 0.0], [4.0, 4.0, 0.0]]);
    }
    for cond in ["x<y", "y<x", "(x-y)^2>0", "2x-2y<0", "x^3<y^3"] {
        nothing(&s, &format!("⦃(x,y)∣y=x,{cond}⦄"));
        nothing(&s, &format!("y=x,{cond}"));
    }
    // 傾き 1/3（どの頂点も 32 ビットで丸まる）
    for (cond, on) in [("3y<=x", true), ("3y>=x", true), ("3y<x", false), ("3y>x", false)] {
        let row = format!("y=x/3,{cond}");
        if on {
            curve(&s, &row, 10.0 * (10f64 / 9.0).sqrt(), &[[-5.0, -5.0 / 3.0, 0.0], [5.0, 5.0 / 3.0, 0.0]]);
        } else {
            nothing(&s, &row);
        }
    }
}

#[test]
fn curves_on_curved_edges() {
    let s = Sets::new();
    // 円周と、同じ円の円板・円の外
    for cond in ["x^2+y^2<=1", "x^2+y^2>=1", "sqrt(x^2+y^2)<=1"] {
        curve(&s, &format!("⦃(x,y)∣x^2+y^2=1,{cond}⦄"), 2.0 * PI, &[]);
    }
    nothing(&s, "⦃(x,y)∣x^2+y^2=1,x^2+y^2<1⦄");
    nothing(&s, "⦃(x,y)∣x^2+y^2=1,x^2+y^2>1⦄");
    // 上の半円: 縁に乗らない、ふつうの切り取り
    curve(&s, "⦃(x,y)∣x^2+y^2=1,y>=0⦄", PI, &[[1.0, 0.0, 0.0], [-1.0, 0.0, 0.0]]);
    curve(&s, "⦃(x,y)∣x^2+y^2=1,x^2+y^2<=1,y>=0⦄", PI, &[[1.0, 0.0, 0.0], [-1.0, 0.0, 0.0]]);
    // 放物線の上の 1 つの枝だけが縁に乗る: (y − x²)(y + 1) = 0, y ≥ x²
    let arc = |a: f64| a * (1.0 + 4.0 * a * a).sqrt() + (2.0 * a).asinh() / 2.0;
    let r = 5f64.sqrt();
    curve(&s, "(y-x^2)(y+1)=0,y>=x^2", arc(r), &[[-r, 5.0, 0.0], [r, 5.0, 0.0]]);
}

/// 縁の途中から乗る・離れる
#[test]
fn a_line_partly_on_the_edge() {
    let s = Sets::new();
    // y = 0 の上で |x| − x − y ≤ 0 は x ≥ 0
    curve(&s, "y=0,abs(x)-x<=y", 5.0, &[[0.0; 3], [5.0, 0.0, 0.0]]);
    // y ≥ max(0, x − 1): 線 y = 0 のうち x ≤ 1
    curve(&s, "y=0,y>=max(0,x-1)", 6.0, &[[-5.0, 0.0, 0.0], [1.0, 0.0, 0.0]]);
}

/// 縁に接するだけの点は、線にならない（#206）
#[test]
fn touching_points_stay_points() {
    let s = Sets::new();
    for (row, p) in [
        ("⦃(x,y)∣x^2+y^2=1,x>=1⦄", [1.0, 0.0, 0.0]),
        ("⦃(x,y)∣y=x^2,y<=0⦄", [0.0; 3]),
        ("⦃(x,y)∣x^2+y^2=1,x+y>=2^(1/2)⦄", [0.5f64.sqrt(), 0.5f64.sqrt(), 0.0]),
    ] {
        for n in FINE {
            let g = s.clone().fineness(n).shape(row);
            assert!(g.solid == 0.0 && g.points.len() == 1, "{row}（細かさ {n}）: {g:?}");
            assert!((0..2).all(|k| (g.points[0][k] - p[k]).abs() < 1e-3), "{row}: {:?}", g.points);
        }
    }
    nothing(&s, "⦃(x,y)∣x^2+y^2=1,x>1⦄");
    nothing(&s, "⦃(x,y)∣y=x^2,y<0⦄");
}

/// 拡大しても・遠くでも同じ
#[test]
fn zoomed_boxes() {
    for half in [5e-4, 1e-2, 40.0, 1e3] {
        let s = Sets::new().half(half);
        let d = half * 2f64.sqrt();
        let g = s.shape("y=x,x<=y");
        near(g.solid / (2.0 * d), 1.0, 1e-3);
        assert!(s.shape("y=x,x<y").is_empty(), "±{half}");
        let g = s.shape("x y=0,x>=0,y>=0");
        near(g.solid / (2.0 * half), 1.0, 1e-3);
        // 幅の 1/1000 だけ離れた線は、縁の上ではない
        let gap = half * 1e-3;
        assert!(s.shape(&format!("y=x,y>=x+{gap}")).is_empty());
        near(s.shape(&format!("y=x,y<x+{gap}")).solid / (2.0 * d), 1.0, 1e-3);
    }
}

/// 2 本の等式の点が、不等式の縁の上にある
#[test]
fn points_on_the_edge() {
    let s = Sets::new();
    let third = [1.0 / 3.0, 1.0 / 3.0, 0.0];
    for (row, want) in [
        ("⦃(x,y)∣y=x,x+y=2/3,x<=1/3⦄", vec![third]),
        ("⦃(x,y)∣y=x,x+y=2/3,x>=1/3⦄", vec![third]),
        ("⦃(x,y)∣y=x,x+y=2/3,x<1/3⦄", vec![]),
        ("⦃(x,y)∣y=x,x+y=2/3,x>1/3⦄", vec![]),
        ("⦃(x,y)∣x^2+y^2=2,y=x,x^2<=1⦄", vec![[1.0, 1.0, 0.0], [-1.0, -1.0, 0.0]]),
        ("⦃(x,y)∣x^2+y^2=2,y=x,x^2<1⦄", vec![]),
        ("⦃(x,y)∣x^2+y^2=2,y=x,x<1⦄", vec![[-1.0, -1.0, 0.0]]),
    ] {
        let g = s.shape(row);
        assert!(same_points(&g.points, &want) && g.solid == 0.0, "{row}: {g:?}");
    }
}

/// 像の入力側の曲線にも効く
#[test]
fn images_of_curves_on_the_edge() {
    let s = Sets::new();
    curve(&s, "⦃(x+1,2y)∣x y=0,0<=x<=2,0<=y<=2⦄", 6.0, &[[3.0, 0.0, 0.0], [1.0, 4.0, 0.0]]);
}

// ---- 領域と、点・曲線の和 ----

/// 点を 1 つ足すと、点が 1 つ増えるだけ
#[test]
fn one_more_point() {
    let s = Sets::new();
    let square = s.shape(SQUARE);
    near(square.solid, 8.0, 1e-3);
    for row in [
        format!("{SQUARE}∪⦃(3,3)⦄"),
        format!("⦃(3,3)⦄∪{SQUARE}"),
        format!("{SQUARE}∪⦃(x,y)∣x=3,y=3⦄"),
        format!("{SQUARE}∪⦃(x,y)∣(x-3)^2+(y-3)^2=0⦄"),
        "⦃(x,y)∣abs(x)<=1∧abs(y)<=1∨x=3∧y=3⦄".into(),
        "abs(x)<=1∧abs(y)<=1∨x=3∧y=3".into(),
    ] {
        let g = s.shape(&row);
        same_body(&g, &square);
        assert!(same_points(&g.points, &[[3.0, 3.0, 0.0]]) && g.marks.is_empty(), "{row}: {g:?}");
    }
    // 中の点・縁の上の点を足しても変わらない
    for p in ["(0,0)", "(0.3,-0.7)", "(1,1/3)", "(1,1)"] {
        let g = s.shape(&format!("{SQUARE}∪⦃{p}⦄"));
        same_body(&g, &square);
        assert!(g.points.is_empty() && g.marks.is_empty(), "{p}: {g:?}");
    }
    let g = s.shape(&format!("{SQUARE}∪⦃(3,3),(-2,1/3),(0,0)⦄"));
    same_body(&g, &square);
    assert!(same_points(&g.points, &[[3.0, 3.0, 0.0], [-2.0, 1.0 / 3.0, 0.0]]), "{g:?}");
}

/// 縁の開いた所に乗る点は ○ でなく ●
#[test]
fn a_point_on_an_open_edge() {
    let s = Sets::new();
    let disk = s.shape(DISK);
    near(disk.dashed, 2.0 * PI, 1e-2);
    for (p, at) in [("(1,0)", [1.0, 0.0, 0.0]), ("(3/5,4/5)", [0.6, 0.8, 0.0])] {
        for row in [format!("{DISK}∪⦃{p}⦄"), format!("⦃{p}⦄∪{DISK}")] {
            let g = s.shape(&row);
            same_body(&g, &disk);
            assert!(same_points(&g.marks, &[at]) && g.points.is_empty() && g.holes.is_empty(), "{row}: {g:?}");
        }
    }
    s.member(&format!("{DISK}∪⦃(1,0)⦄"), &[(1.0, 0.0), (0.0, 0.0)], &[(0.0, 1.0), (-1.0, 0.0)]);
    // 点を抜いた円板に、その点を戻す
    let g = s.shape("⦃(x,y)∣x^2+y^2<1,(x,y)≠(0,0)⦄∪⦃(0,0)⦄");
    assert!(g.holes.is_empty() && g.points.is_empty() && g.marks.is_empty(), "{g:?}");
}

#[test]
fn regions_and_curves() {
    let s = Sets::new();
    let disk = s.shape(DISK);
    for row in [
        format!("{DISK}∪⦃(x,y)∣y=2⦄"),
        format!("⦃(x,y)∣y=2⦄∪{DISK}"),
        "⦃(x,y)∣x^2+y^2<1∨y=2⦄".into(),
        "x^2+y^2<1∨y=2".into(),
    ] {
        let g = s.shape(&row);
        assert_eq!(g.triangles, disk.triangles, "{row}");
        near(g.dashed, disk.dashed, 1e-6);
        near(g.solid, 10.0, 1e-3);
        assert!(same_points(&g.ends, &[[-5.0, 2.0, 0.0], [5.0, 2.0, 0.0]]) && g.points.is_empty() && g.holes.is_empty(), "{row}: {g:?}");
    }
    // 円板に円周を足すと、閉じた円板（縁は実線）
    let closed = format!("{DISK}∪⦃(x,y)∣x^2+y^2=1⦄");
    s.same(&closed, "⦃(x,y)∣x^2+y^2<=1⦄");
    assert_eq!(s.shape(&closed).dashed, 0.0);
    // 同じ円を別の式で書いても、どちらを先に書いても同じ
    for (a, b) in [("x^2+y^2=1", "sqrt(x^2+y^2)<1"), ("y^2+x^2=1", "x^2+y^2<1"), ("3x^2+3y^2=3", "x^2<1-y^2"), ("sqrt(x^2+y^2)=1", "x^2+y^2<1")] {
        for row in [format!("⦃(x,y)∣{a}⦄∪⦃(x,y)∣{b}⦄"), format!("⦃(x,y)∣{b}∨{a}⦄")] {
            s.same(&row, "⦃(x,y)∣x^2+y^2<=1⦄");
        }
    }
    // 半平面 x > 0 に、縁の上の半分 x = 0, y > 0 を足す: 上が実線・下が破線（5 ずつ）、原点は入らない
    let row = "⦃(x,y)∣x>0⦄∪⦃(x,y)∣x=0,y>0⦄";
    let g = s.shape(row);
    near(g.solid, 5.0, 1e-3);
    near(g.dashed, 5.0, 1e-3);
    s.member(row, &[(0.0, 1.0), (1.0, -1.0)], &[(0.0, 0.0), (0.0, -1.0)]);
    // 2 つのくさび（縁は y = x が実線、y = 0 が破線）に原点を足す: 実線の途中でも、破線も来ているので ●
    let wedge = "0<y∧y<=x∨x<=y∧y<0";
    for origin in ["x=0∧y=0", "x^2+y^2=0", "abs(x)<=0∧abs(y)<=0"] {
        let g = s.shape(&format!("⦃(x,y)∣{wedge}∨{origin}⦄"));
        assert!(same_points(&g.marks, &[[0.0; 3]]) && g.holes.is_empty() && g.points.is_empty(), "{origin}: {g:?}");
        near(g.solid, 10.0 * 2f64.sqrt(), 1e-3);
        near(g.dashed, 10.0, 1e-3);
    }
    // 上の半円だけ足すと、上が実線・下が破線。端 (±1, 0) は入る
    let g = s.shape(&format!("{DISK}∪⦃(x,y)∣x^2+y^2=1,y>=0⦄"));
    near(g.solid, PI, 1e-2);
    near(g.dashed, PI, 1e-2);
    // 円板を横切る直線は、円板の外だけ見える: 10 − 2 = 8
    let g = s.shape("⦃(x,y)∣x^2+y^2<=1⦄∪⦃(x,y)∣y=0⦄");
    near(g.solid, 2.0 * PI + 8.0, 1e-2);
    // はみ出した線分 1 ≤ x < 3: 長さ 2、端 (3, 0) に ○
    let g = s.shape(&format!("{SQUARE}∪⦃(x,y)∣y=0,0<=x<3⦄"));
    near(g.solid, 10.0, 1e-3);
    assert!(same_points(&g.holes, &[[3.0, 0.0, 0.0]]), "{g:?}");
}

/// 面積のある等式・座標の無い等式・整数の点は、和でも落ちない
#[test]
fn other_equations_in_a_union() {
    let s = Sets::new();
    // ⌊x⌋ + ⌊y⌋ = 0 は 1 × 1 の正方形の並び（表示範囲の中に、⌊x⌋ = −4〜4 の 9 個）。x < −4.5, y < 0 の長方形 0.5 × 5 とは重ならない
    let g = s.shape("⦃(x,y)∣x<-4.5,y<0⦄∪⦃(x,y)∣floor(x)+floor(y)=0⦄");
    near(g.area, 11.5, 0.6);
    let t = s.clone().slider("a", 1.0);
    t.same("⦃(x,y)∣x^2+y^2<=1∧a=1∨x=3∧y=3⦄", "⦃(x,y)∣x^2+y^2<=1⦄∪⦃(3,3)⦄");
    let g = t.shape("⦃(x,y)∣x^2+y^2<=1∨x>=3∧a=2⦄");
    near(g.area, PI, 0.05);
    // 格子点と円板: 円板の外の整数の点は 121 − 5 = 116 個。縁は残る
    let g = s.shape("⦃(x,y)∣x^2+y^2<=1⦄∪⦃(x,y)∣x∈ℤ,y∈ℤ⦄");
    near(g.solid, 2.0 * PI, 1e-2);
    assert_eq!(g.points.iter().filter(|p| p[0].hypot(p[1]) > 1.01).count(), 116, "{:?}", g.points);
}

/// 細かさ・スライダー
#[test]
fn unions_are_steady() {
    let s = Sets::new();
    for row in [format!("{SQUARE}∪⦃(3,3)⦄"), format!("{DISK}∪⦃(1,0)⦄"), format!("{DISK}∪⦃(x,y)∣y=2⦄"), "⦃(x,y)∣x y=0,0<=x<=2,0<=y<=2⦄".into()] {
        s.steady(&row);
    }
    let t = s.clone().slider("a", 3.0).slider("b", 1.0);
    t.same(&format!("{SQUARE}∪⦃(a,b)⦄"), &format!("{SQUARE}∪⦃(3,1)⦄"));
    // 点だけに出るスライダーも「使った名前」に入る（動かすと描き直す）
    let used = t.mesh(&format!("{SQUARE}∪⦃(a,b)⦄")).used_params();
    assert!(["a", "b"].iter().all(|n| used.split(',').any(|u| u == *n)), "{used}");
}
