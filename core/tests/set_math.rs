//! 集合の計算（文書 26 の SN18。`core/src/views/setmath.rs`）のテスト。答えは手計算。
//! 式は計算エンジンの文。新しく打った行の文（`A=⦃x∣x∈([0,2])⦄` など）と、保存した行の文の両方で見る
#[path = "common/sets.rs"]
mod sets;

use sets::{Sets, Shape};
use std::f64::consts::PI;

fn saved() -> Sets {
    Sets::new()
}

/// 新しく打った行
fn typed() -> Sets {
    Sets::new().set("line=true")
}

const DISK: &str = "D=⦃(x,y)∣x^2+y^2<=1⦄";
const TRIANGLE: &str = "T=⦃(x,y)∣x>=0,y>=0,x+y<=1⦄";

fn xs(v: &[[f64; 3]]) -> Vec<f64> {
    v.iter().map(|p| (p[0] * 1e4).round() / 1e4).collect()
}

/// 数直線の図: 点・線の端・○ の横の座標
#[track_caller]
fn line(s: &Sets, row: &str, points: &[f64], ends: &[f64], holes: &[f64]) -> Shape {
    let g = s.shape(row);
    assert_eq!((xs(&g.points), xs(&g.ends), xs(&g.holes)), (points.to_vec(), ends.to_vec(), holes.to_vec()), "{row}: {g:?}");
    g
}

/// 平面の領域: 面積と、実線・破線の長さ（0.5 % まで）
#[track_caller]
fn region(s: &Sets, row: &str, area: f64, solid: f64, dashed: f64) {
    let g = s.shape(row);
    let near = |a: f64, b: f64| (a - b).abs() < 0.02 + 0.005 * b;
    assert!(near(g.area, area) && near(g.solid, solid) && near(g.dashed, dashed), "{row}: 面積 {area}・実線 {solid}・破線 {dashed} のはず: {g:?}");
}

#[track_caller]
fn says(s: &Sets, row: &str, what: &str) {
    let k = s.read(row).unwrap_or_else(|e| panic!("{row} が誤り: {e}"));
    assert!(k.contains(what), "{row}: {k}");
}

#[track_caller]
fn refuses(s: &Sets, row: &str, what: &str) {
    let e = s.error(row);
    assert!(e.contains(what), "{row}: {e}");
}

// ---------------------------------------------------------------------------
// 定義域・値域
// ---------------------------------------------------------------------------

#[test]
fn domains_of_one_variable() {
    let s = saved().def("f(x)=sqrt(x-1)");
    line(&s, "{dom} f", &[], &[1.0, 5.0], &[]);
    line(&s, "{dom} (f)", &[], &[1.0, 5.0], &[]);
    line(&s, "{dom} f∩[0,3]", &[], &[1.0, 3.0], &[]);
    says(&s, "{dom} f", "[1, ∞)");
    s.member("{dom} f", &[1.0, 2.0, 100.0], &[0.0, 0.5]);
    // 式のまま・名前を付けて
    line(&saved(), "{dom} ( sqrt(x-1))", &[], &[1.0, 5.0], &[]);
    let d = s.clone().def("D= {dom} f");
    d.member("D", &[1.0, 2.0], &[0.5]);
    line(&d.clone().set("line=true"), "D∩[0,3]", &[], &[1.0, 3.0], &[]);
    line(&d, "D= {dom} f", &[], &[1.0, 5.0], &[]);
    // 対数と割り算: x > 0 と x ≠ 2
    let g = saved().def("g(x)=ln(x)/(x-2)");
    line(&g, "{dom} g∩[0,3]", &[], &[0.0, 3.0], &[0.0, 2.0]);
    g.member("{dom} g", &[1.0, 3.0], &[0.0, 2.0, -1.0]);
    // どこでも値がある
    says(&saved().def("f(x)=x^2"), "{dom} f", "(−∞, ∞)");
    // 決めていない
    refuses(&saved(), "{dom} f", "f は関数として決めてください");
}

#[test]
fn domains_of_two_variables() {
    let s = saved().def("f(x,y)=ln(1-x^2-y^2)");
    region(&s, "{dom} f", PI, 0.0, 2.0 * PI);
    s.member("{dom} f", &[(0.0, 0.0), (0.5, 0.5)], &[(1.0, 0.0), (1.0, 1.0)]);
    let s = saved().def("f(x,y)=sqrt(4-x^2-y^2)").def("E= {dom} f");
    region(&s, "E", 4.0 * PI, 4.0 * PI, 0.0);
}

#[test]
fn domains_with_cases_and_unknown_functions() {
    // 場合分け: 0 < x の √x と、x ≤ −1 の 1
    let s = saved().def("f(x)=@cases(@case(sqrt(x),x>0),@case(1,x<=-1))");
    if s.read("f(1)").is_ok() {
        s.member("{dom} f", &[1.0, -1.0, -2.0], &[0.0, -0.5]);
    }
    // 値のある範囲の分からない関数は、答えを出さない
    refuses(&saved().def("f(x)=@zeta(x)").def("g(x)=zeta(x)"), "{dom} g", "決められません");
}

#[test]
fn ranges() {
    line(&saved().def("f(x)=x^2-2x"), "Im f", &[], &[-1.0, 5.0], &[]);
    says(&saved().def("f(x)=x^2-2x"), "Im (f)", "[−1, ∞)");
    says(&saved().def("f(x)=1/x"), "Im f", "(−∞, 0) ∪ (0, ∞)");
    says(&saved().def("f(x)=1/(1+x^2)"), "Im f", "(0, 1]");
    says(&saved().def("f(x)=3sin(2x)"), "Im f", "[−3, 3]");
    saved().def("f(x)=x^2-2x").member("Im f", &[-1.0, 0.0], &[-2.0]);
    // 2 変数の 1 次式は、線型写像の像（文書 37 の LN5）
    assert!(saved().def("f(x,y)=x+y").read("Im f").unwrap().contains("ℝ の全体（1 次元）"));
    assert!(saved().def("f(x,y)=x+y+1").read("Im f").unwrap_err().contains("線型写像ではありません"));
    // 複素数の虚部・行列の像は、今までどおり
    assert!(saved().read("Im (2+3i)").is_ok());
}

// ---------------------------------------------------------------------------
// 数直線の和・差・倍
// ---------------------------------------------------------------------------

#[test]
fn sums_of_intervals() {
    // 保存した行でも、端の開いた区間があれば集合
    for s in [saved().half(10.0), typed().half(10.0)] {
        line(&s, "[0,1]+[2,5)", &[], &[2.0, 6.0], &[6.0]);
    }
    let s = typed().half(10.0);
    line(&s, "[0,1]+[2,3]", &[], &[2.0, 4.0], &[]);
    line(&s, "(0,1]+[2,3]", &[], &[2.0, 4.0], &[2.0]);
    says(&s, "[0,∞)+(1,2)", "(1, ∞)");
    // 保存した行の (0,2) は、波括弧の {0,2} かもしれないので読まない
    refuses(&saved(), "(0,2)+[0,1)", "");
    says(&s, "(0,2)+[0,1)", "(0, 3)");
    typed().def("C=(((0,2)+[0,1)))").member("C", &[1.0, 2.5], &[0.0, 3.0]);
    says(&s, "[0,1)-[0,1)", "(−1, 1)");
    says(&s, "2[0,1)", "[0, 2)");
    says(&s, "-[0,1)", "(−1, 0]");
    // 端は丸める前の値: 0.1 + 0.2 = 0.3
    s.member("[0.1,0.3)+[0.2,0.4]", &["3/10", "0.69"], &["7/10", "0.29"]);
    s.member("[0,2^(1/2)]+[0,3^(1/2)]", &["2^(1/2)+3^(1/2)"], &["3.2"]);
    // 有限集合と区間・2 本の区間
    says(&s, "⦃0,3⦄+[0,1]", "[0, 1] ∪ [3, 4]");
    says(&s, "([0,1]∪[4,5])+[0,3)", "[0, 8)");
    line(&s, "⦃1,2⦄+⦃10,20⦄", &[], &[], &[]);
    says(&s, "⦃1,2⦄+⦃10,20⦄", "4 個: 11, 12, 21, 22");
    says(&s, "⦃0,1⦄+⦃0,1⦄", "3 個: 0, 1, 2");
    // 空集合
    says(&s, "[0,1)+∅", "空集合");
}

#[test]
fn sums_of_named_sets() {
    let pair = |s: Sets| s.half(10.0).def("A=⦃x∣x∈([0,2])⦄").def("B=⦃x∣x∈([1,3])⦄");
    let s = pair(typed());
    line(&s, "A+B", &[], &[1.0, 5.0], &[]);
    line(&s, "A-B", &[], &[-3.0, 1.0], &[]);
    line(&s, "A-A", &[], &[-2.0, 2.0], &[]);
    says(&s, "2A+B", "[1, 7]");
    says(&s, "((1)/(2))A+((1)/(2))B", "[0.5, 2.5]");
    says(&s, "((A+B)/(2))", "[0.5, 2.5]");
    says(&s, "(A+B)∩[3,9]", "[3, 5]");
    s.member("A+B", &[1.0, 5.0], &[0.0, 5.5]);
    // 定義。新しい行の印のある形・ない形
    let c = s.clone().def("C=A+B");
    c.member("C", &[1.0, 5.0], &[0.5]);
    line(&c, "C", &[], &[1.0, 5.0], &[]);
    line(&c, "C=A+B", &[], &[1.0, 5.0], &[]);
    says(&c.clone().def("E=C+C"), "E", "[2, 10]");
    let c = typed().def("C=(⦃1,2⦄+⦃10,20⦄)");
    c.member("C", &[11.0, 22.0], &[10.0]);
    typed().def("C=(([0,1]+[2,3]))").member("C", &[2.0, 4.0], &[1.0, 5.0]);
    says(&c, "C=(⦃1,2⦄+⦃10,20⦄)", "4 個");
    // 条件で書いた集合: x² < 2
    let q = saved().def("A=⦃x∣x^2<2⦄");
    line(&q, "A+[0,1)", &[], &[-1.4142, 2.4142], &[-1.4142, 2.4142]);
    // スライダー
    let s = typed().def("A=⦃x∣x∈([0,a])⦄").slider("a", 3.0);
    says(&s, "A+[0,1)", "[0, 4)");
    says(&s.slider("a", 1.0), "A+[0,1)", "[0, 2)");
}

#[test]
fn old_readings_stay() {
    // 並びの足し算・要素ごとの計算・数の計算・ベクトル
    let kind = |s: &Sets, row: &str| s.read(row).unwrap();
    let old = saved().def("A=[0,2]").def("B=[1,3]");
    assert!(!kind(&old, "A+B").contains("集合"));
    assert!(!kind(&saved(), "[0,1]+[2,3]").contains("集合"));
    let s = typed().def("A=⦃x∣x∈([0,2])⦄");
    says(&s, "A+1", "像集合");
    says(&s, "2A", "像集合");
    says(&typed().def("A=(⦃1,2,3⦄)"), "A+1", "3 個: 2, 3, 4");
    says(&typed().def("A=(⦃1,2,3⦄)"), "B=A+1", "3 個: 2, 3, 4");
    // 保存した行の波括弧の並びは、式の中ではベクトルのまま
    let v = saved().def("A=⦃1,2,3⦄").def("B=⦃4,5,6⦄");
    assert_eq!(v.shape("A+B").points, saved().def("A=(1,2,3)").def("B=(4,5,6)").shape("A+B").points);
    says(&v.clone().def("C=A+B"), "C=(5,7,9)", "");
    // 1 要素の集合の名前は、式の中では数
    let one = typed().def("A=(⦃2⦄)").def("C=(⦃3⦄)");
    assert_eq!(kind(&one, "A+C"), kind(&typed().slider("A", 2.0).slider("C", 3.0), "A+C"));
    // 大文字のスライダー・点・行列
    let s = saved().slider("A", 2.0).slider("B", 3.0);
    assert!(!kind(&s, "A+B").contains("集合"));
    assert!(!kind(&s, "y=2A+Bx").contains("集合"));
    let s = saved().def("P=(1,2)").def("Q=(3,0)");
    assert_eq!(s.shape("P+Q").points, [[4.0, 2.0, 0.0]]);
    assert_eq!(s.shape("P-Q").points, [[-2.0, 2.0, 0.0]]);
    // 2 点の距離・関数 d・スライダー d
    says(&s, "@dist(P,Q)", "");
    assert!(saved().def("d(x,y)=abs(x-y)").read("d(1,3)").is_ok());
    assert!(saved().slider("d", 2.0).read("y=d(x+1)").is_ok());
    // 排他的論理和（D7）
    let s = saved().def("A=⦃x∣0<=x<=2⦄").def("B=⦃x∣1<=x<=3⦄");
    s.same("A⊕B", "A△B");
}

// ---------------------------------------------------------------------------
// 平面の和・差・倍
// ---------------------------------------------------------------------------

#[test]
fn points_plus_a_disk() {
    for s in [saved(), typed()] {
        region(&s, "⦃(0,0),(2,0)⦄+⦃(x,y)∣x^2+y^2<=1⦄", 2.0 * PI, 4.0 * PI, 0.0);
        s.member("⦃(0,0),(3,0)⦄+⦃(x,y)∣x^2+y^2<=1⦄", &[(1.0, 0.0), (2.0, 0.0), (3.0, 1.0)], &[(1.5, 0.0), (0.0, 1.5)]);
    }
    let s = saved().def(DISK);
    // 保存した行では、点の波括弧の並びが丸括弧で届く
    region(&s, "((0,0),(3,0))+D", 2.0 * PI, 4.0 * PI, 0.0);
    s.clone().def("C=((0,0),(3,0))+D").member("C", &[(3.0, 1.0)], &[(1.5, 0.0)]);
    region(&s, "D+(1,2)", PI, 2.0 * PI, 0.0);
    s.member("D+(1,2)", &[(1.0, 2.0), (2.0, 2.0)], &[(0.0, 0.0)]);
    s.clone().def("p=(1,2)").member("D+p", &[(2.0, 2.0)], &[(0.0, 0.0)]);
    s.clone().def("p=(1,2)").def("C=D-p").member("C", &[(-1.0, -2.0)], &[(1.0, 2.0)]);
    region(&s, "2D", 4.0 * PI, 4.0 * PI, 0.0);
    // D − D は半径 2 の円板（D + D も。2D と同じ）
    region(&s, "D-D", 4.0 * PI, 4.0 * PI, 0.0);
    s.member("D+D", &[(2.0, 0.0)], &[(1.5, 1.5)]);
}

#[test]
fn polygons_and_disks() {
    let s = saved().def(DISK).def(TRIANGLE).def("Q=⦃(x,y)∣0<=x<=1,0<=y<=1⦄").def("O=⦃(x,y)∣x^2+y^2<1⦄");
    // 正方形 + 三角形は面積 1/2 + 1 + 2 = 7/2 の五角形（頂点 (0,0),(2,0),(2,1),(1,2),(0,2)）
    region(&s, "Q+T", 3.5, 6.0 + 2f64.sqrt(), 0.0);
    s.member("Q+T", &["(2,1)", "(3/2,3/2)", "(0,2)"], &["(2,1.01)", "(1.51,1.5)"]);
    // 正方形 + 円板: 1 + 4 + π
    region(&s, "Q+D", 5.0 + PI, 4.0 + 2.0 * PI, 0.0);
    region(&s, "Q+O", 5.0 + PI, 0.0, 4.0 + 2.0 * PI);
    s.member("Q+D", &["(2,1/2)", "(-3/5,-4/5)"], &["(-7/10,-4/5)", "(2.01,0.5)"]);
    s.member("Q+O", &["(1.9,1/2)"], &["(2,1/2)", "(-3/5,-4/5)"]);
    // 三角形 + 半径 1/2 の円板: 1/2 + (2 + √2)/2 + π/4
    region(&s, "T+((1)/(2))D", 0.5 + (2.0 + 2f64.sqrt()) / 2.0 + PI / 4.0, 2.0 + 2f64.sqrt() + PI, 0.0);
    // ダイヤ |x| + |y| ≤ 1 と箱の差: 辺が 8 本の多角形。2 + 1 + 4 = 7
    let s = s.def("K=⦃(x,y)∣abs(x)+abs(y)<=1⦄");
    region(&s, "K-Q", 7.0, 4.0 + 4.0 * 2f64.sqrt(), 0.0);
    // 縁の片側だけ入る: [0,1)×[0,1] + 三角形 T
    let s = s.def("H=⦃(x,y)∣0<=x<1,0<=y<=1⦄");
    s.member("H+T", &["(0,0)", "(1/2,2)", "(1.9,0)"], &["(2,0)", "(2,1)", "(3/2,3/2)"]);
    // 直積
    typed().member("([0,1]×[0,1])+⦃(5,0)⦄", &[(5.0, 0.0), (6.0, 1.0)], &[(0.0, 0.0)]);
    typed().member("[0,1)×[0,1]+[0,1]×[0,1]", &[(0.0, 2.0), (1.9, 0.0)], &[(2.0, 0.0)]);
}

#[test]
fn segments_and_curves() {
    let s = saved().def("L=⦃(t,0)∣0<=t<1⦄").def("M=⦃(0,t)∣0<=t<=1⦄").def("C=⦃(t,t^2)∣0<=t<=1⦄").def(DISK);
    // 直角の線分どうし: 右の辺だけ入らない正方形
    region(&s, "L+M", 1.0, 3.0, 1.0);
    s.member("L+M", &["(0,0)", "(0.9,1)"], &["(1,0)", "(1,1/2)"]);
    // 同じ向きの線分どうしは線分
    let g = s.shape("L+L");
    assert_eq!((xs(&g.ends), xs(&g.holes), g.triangles), (vec![0.0, 2.0], vec![2.0], 0));
    // 曲線のずらし・倍は、曲線のまま
    let g = s.shape("C+(1,1)");
    assert_eq!((g.triangles, xs(&g.ends)), (0, vec![1.0, 2.0]));
    s.same("2C", "⦃(2t,2t^2)∣0<=t<=1⦄");
    s.same("-C", "⦃(-t,-t^2)∣0<=t<=1⦄");
    // 曲線 + 円板（管）
    let g = s.shape("C+((1)/(4))D");
    assert!((g.area - (0.5 * 1.4789 + PI / 16.0)).abs() < 0.02, "{g:?}");
    // 有限集合 + どんな領域でも、ずらした写し
    let s = s.def("U=⦃(x,y)∣x^2<y,y<1⦄");
    s.member("U+⦃(0,0),(3,0)⦄", &[(0.0, 0.5), (3.0, 0.5)], &[(0.0, 0.0), (1.5, 0.5)]);
}

#[test]
fn half_planes_and_unknown_sums() {
    let s = saved().def(DISK).def("H=⦃(x,y)∣x+y<=0⦄").def("O=⦃(x,y)∣x^2+y^2<1⦄").def("B=⦃(x,y)∣x^2<=y,y<=1⦄");
    // 半平面 + 円板: 縁が法線の向きに 1 だけ動く
    s.member("H+D", &["(2^(1/2),0)", "(-9,3)"], &["(1.42,0)"]);
    s.member("H+O", &["(1.41,0)"], &["(2^(1/2),0)"]);
    // 閉じた形にならない領域どうしは、違う図を描かずに言う
    refuses(&s, "D+B", "まだ計算できません");
    refuses(&s, "ℤ+[0,1/2)", "まだ計算できません");
}

#[test]
fn errors_are_told() {
    let s = saved().def(DISK).def("A=⦃x∣0<=x<=1⦄");
    refuses(&s, "D+A", "成分の数");
    refuses(&s, "D+(1,2,3)", "成分の数");
    refuses(&s.clone().def("G=G+D"), "G", "");
    // 外側の番号を中で使う
    refuses(&s, "@bigcup(k,0,2) (D+(k,0))", "");
}

// ---------------------------------------------------------------------------
// 距離
// ---------------------------------------------------------------------------

#[test]
fn distance_values() {
    // 式の中の距離は、比べる主張で確かめる
    let s = saved().def(DISK).def(TRIANGLE).def("L=⦃(t,0)∣0<=t<=2⦄").def("P=⦃(0,0),(3,4)⦄").def("p=(3,4)");
    for row in [
        "d((3,4),D)=4",
        "@dist (p,D)=4",
        "d((0,1/2),D)=0",
        "d((1,3),L)=3",
        "d((5,4),L)=5",
        "d((3,5),P)=1",
        "d((1,1),T)=1/2^(1/2)",
        "d((-3,-4),T)=5",
        "d((1/4,1/4),T)=0",
        "d(5,[0,2])=3",
        "d(1,[0,2])=0",
        "d(-1,⦃0,4⦄)=1",
        "d(7/2,[0,2]∪[4,5])=1/2",
        "d((0,2),⦃(x,y)∣x^2+y^2=1⦄)=1",
        "d((0,0),⦃(x,y)∣x^2+y^2=1⦄)=1",
        "d((3,0),⦃(x,y)∣x+y<=1⦄)=2^(1/2)",
    ] {
        says(&s, row, "成り立つ（真）");
    }
    assert!(s.read("d((3,4),D)").is_ok());
    refuses(&s, "d(3,D)", "成分の数");
    // 集合どうしの距離（文書 36 の RG4）: 円板と、原点から右へ出る線分は重なる
    says(&s, "d(D,L)", "共通の点");
}

#[test]
fn neighbourhoods() {
    // 線分・多角形・円板・有限集合の近傍（点の名前 p は、集合の成分の数の組）
    let s = saved().def(DISK).def(TRIANGLE).def("L=⦃(t,0)∣0<=t<=2⦄").def("P=⦃(-2,0),(2,0)⦄").slider("varepsilon", 0.5);
    region(&s, "⦃p∣d(p,L)<1⦄", 4.0 + PI, 0.0, 4.0 + 2.0 * PI);
    region(&s, "⦃p∣d(p,L)<= {varepsilon}⦄", 2.0 + PI / 4.0, 4.0 + PI, 0.0);
    region(&s, "⦃(x,y)∣@dist ((x,y),L)<=1⦄", 4.0 + PI, 4.0 + 2.0 * PI, 0.0);
    region(&s, "⦃p∣(p∈[-∞,∞]×[-∞,∞])∧(@dist (p,D)<1)⦄", 4.0 * PI, 0.0, 4.0 * PI);
    region(&s, "⦃p∣d(p,P)<1⦄", 2.0 * PI, 0.0, 4.0 * PI);
    region(&s, "d((x,y),D)<=1", 4.0 * PI, 4.0 * PI, 0.0);
    // 近傍は、開いた円板との和と同じ
    s.same("⦃p∣d(p,T)<1⦄", "T+⦃(x,y)∣x^2+y^2<1⦄");
    // 集合の名前にしても
    s.clone().def("N=⦃p∣d(p,L)<1⦄").member("N", &[(0.0, 0.5), (2.5, 0.0)], &[(3.0, 0.0), (0.0, 1.0)]);
    // 数直線
    line(&typed().def("A=⦃x∣x∈([0,2])⦄"), "⦃x∣d(x,A)<1⦄", &[], &[-1.0, 3.0], &[-1.0, 3.0]);
}

#[test]
fn distance_written_with_min() {
    // 線分までの距離を min で書いた不等式（閉じた形になり、近似の注記が付かない）
    let s = saved();
    for row in ["⦃(x,y)∣@min(t,0,1) sqrt((x-2t)^2+y^2)<1⦄", "⦃(x,y)∣@min(t,0,1) @norm((x,y)-(2t,0))<1⦄"] {
        region(&s, row, 4.0 + PI, 0.0, 4.0 + 2.0 * PI);
        assert!(!s.read(row).unwrap().contains("近似"), "{}", s.read(row).unwrap());
    }
    s.same("⦃(x,y)∣@min(t,0,1) sqrt((x-2t)^2+(y-t)^2)<=1⦄", "⦃(x,y)∣d((x,y),⦃(2t,t)∣0<=t<=1⦄)<=1⦄");
}

// ---------------------------------------------------------------------------
// argmin・argmax
// ---------------------------------------------------------------------------

#[test]
fn where_the_minimum_is_taken() {
    let s = saved().def("f(x)=(x^2-1)^2").def("g(x)=x").def("h(x)=(x-1/3)^2");
    line(&s, "{argmin}_(x∈[-2,2])f(x)", &[-1.0, 1.0], &[], &[]);
    line(&s, "{argmin}_(x∈[0,3])(x^2-2x)", &[1.0], &[], &[]);
    line(&s, "{argmax}_(x∈[0,3])(x^2-2x)", &[3.0], &[], &[]);
    line(&s, "{argmax}_(x∈[-1,1])abs(x)", &[-1.0, 1.0], &[], &[]);
    s.member("{argmin}_(x∈ℝ)h(x)", &["1/3"], &["1/2"]);
    // 谷が 2 つで、低い方だけ（(x² − 1)² + 0.3x は x ≈ −1.0357…）
    let g = s.shape("{argmin}_(x∈[-2,2])((x^2-1)^2+0.3x)");
    assert!(g.points.len() == 1 && (4.0 * g.points[0][0].powi(3) - 4.0 * g.points[0][0] + 0.3).abs() < 1e-4 && g.points[0][0] < -1.0, "{g:?}");
    line(&s.clone().half(10.0), "{argmin}_(x∈[0,10])cos(x)", &[3.1416, 9.4248], &[], &[]);
    // 平らな所は区間: max(|x| − 1, 0) の最小は [−1, 1]
    line(&s, "{argmin}_(x∈[-3,3])max(abs(x)-1,0)", &[], &[-1.0, 1.0], &[]);
    // 取られない
    let g = s.shape("{argmin}_(x∈(0,1])g(x)");
    assert!(g.is_empty() && g.kind.contains("下限は 0。取られない"), "{g:?}");
    says(&s, "{argmax}_(x∈(0,1))g(x)", "上限は 1。取られない");
    says(&s, "{argmax}_(x∈ℝ)(x^2)", "上限は ∞");
    // 有限集合は、丸める前の値で比べる
    line(&s, "{argmin}_(x∈⦃1,2,3,4⦄)(x-5/2)^2", &[2.0, 3.0], &[], &[]);
    let p = s.clone().def("q=(1,1)");
    assert_eq!(p.shape("{argmin}_(p∈⦃(0,0),(1,2),(3,3)⦄)@dist(p,q)").points, [[1.0, 2.0, 0.0]]);
    // 名前の集合・定義・ほかの集合との計算
    let m = s.def("A=⦃x∣-1<=x<=2⦄").def("M= {argmin}_(x∈A)(x^2)");
    m.member("M", &[0.0], &[1.0]);
    line(&m, "M", &[0.0], &[], &[]);
}

// ---------------------------------------------------------------------------
// p ノルム・凸包
// ---------------------------------------------------------------------------

#[test]
fn norms_of_points() {
    let s = saved();
    region(&s, "⦃(x,y)∣@lpnorm((x,y),1) <=1⦄", 2.0, 4.0 * 2f64.sqrt(), 0.0);
    region(&s, "⦃(x,y)∣@lpnorm((x,y),2) <=1⦄", PI, 2.0 * PI, 0.0);
    // 最大の式の縁は、角が升目で少し欠ける
    let g = s.shape("⦃(x,y)∣@lpnorm((x,y),∞) <1⦄");
    assert!((g.area - 4.0).abs() < 0.02 && g.solid == 0.0 && (g.dashed - 8.0).abs() < 0.1, "{g:?}");
    s.member("⦃(x,y)∣@lpnorm((x,y),∞) <=1⦄", &[(1.0, 1.0)], &[(1.1, 0.0)]);
    // p はスライダーでもよい。p = 4 の球の面積は 4 Γ(5/4)² / Γ(3/2) = 3.7081…
    region(&s.clone().slider("p", 1.0), "⦃(x,y)∣@lpnorm((x,y),p) <=1⦄", 2.0, 4.0 * 2f64.sqrt(), 0.0);
    let g = s.clone().slider("p", 4.0).shape("⦃(x,y)∣@lpnorm((x,y),p) <=1⦄");
    assert!((g.area - 3.7081).abs() < 0.01, "{g:?}");
    says(&s.clone().slider("p", 0.5), "⦃(x,y)∣@lpnorm((x,y),p) <=1⦄", "ノルムではありません");
    refuses(&s.clone().slider("p", -1.0), "⦃(x,y)∣@lpnorm((x,y),p) <=1⦄", "正の数か ∞");
    s.member("⦃(x,y)∣@lpnorm((x,y),1) <=1⦄", &[(0.5, 0.5), (1.0, 0.0)], &[(0.6, 0.5)]);
    // 数だけの組は、今までどおり値
    says(&s, "@lpnorm((3,4),2)", "ノルム");
}

#[test]
fn convex_hulls() {
    for s in [saved(), typed()] {
        region(&s, "{conv} (⦃(0,0),(2,0),(1,2),(1,1)⦄)", 2.0, 2.0 + 2.0 * 5f64.sqrt(), 0.0);
        s.member("{conv} (⦃(0,0),(2,0),(1,2)⦄)", &["(1,2)", "(1/2,1)", "(1,1)"], &["(1/2,1.01)", "(-0.1,0)"]);
    }
    // 保存した行では、波括弧の並びが丸括弧の組で届く
    region(&saved(), "{conv} (((0,0),(2,0),(1,2)))", 2.0, 2.0 + 2.0 * 5f64.sqrt(), 0.0);
    region(&saved().def("P=[(0,0),(2,0),(2,2),(0,2),(1,1)]"), "{conv} P", 4.0, 8.0, 0.0);
    for row in ["{conv} (⦃1,3,2⦄)", "{conv} ((1,3,2))", "{conv} ((1,3))"] {
        line(&typed(), row, &[], &[1.0, 3.0], &[]);
    }
    // 一直線の点は線分
    let g = saved().shape("{conv} (⦃(0,0),(1,1),(3,3)⦄)");
    assert_eq!((g.triangles, xs(&g.ends)), (0, vec![0.0, 3.0]));
    // 多角形を円板の幅だけ太らせる
    let s = saved().def("K= {conv} (⦃(0,0),(3,0),(0,4)⦄)").def(DISK);
    region(&s, "K+D", 6.0 + 12.0 + PI, 12.0 + 2.0 * PI, 0.0);
    region(&s, "K", 6.0, 12.0, 0.0);
    // 定義の行も、その集合の図（等しさの主張と読まない）
    region(&s, "K= {conv} (⦃(0,0),(3,0),(0,4)⦄)", 6.0, 12.0, 0.0);
    region(&s.clone().def("E=K+D"), "E=K+D", 6.0 + 12.0 + PI, 12.0 + 2.0 * PI, 0.0);
    says(&s.def("F=K"), "K+D=D+K", "真");
    refuses(&saved().def("U=⦃(x,y)∣x^2<=y,y<=1⦄"), "{conv} U", "conv は");
}

#[test]
fn sums_are_used_by_other_rows() {
    let s = typed().def("A=⦃x∣x∈([0,2])⦄").def("B=⦃x∣x∈([1,3])⦄");
    says(&s, "A+B⊆[0,5]", "真");
    says(&s, "A+B⊆[0,4]", "偽");
    let s = saved().def(DISK).def("Q=⦃(x,y)∣0<=x<=1,0<=y<=1⦄");
    region(&s, "(Q+D)∩⦃(x,y)∣x>=0,y>=0,x<=1⦄", 2.0, 6.0, 0.0);
    region(&s, "(Q+D)∖Q", 4.0 + PI, 4.0 + 2.0 * PI, 4.0);
}

#[test]
fn many_pieces_have_no_limit() {
    // 100 個の円板（3 個ごとに間を空けて並べた格子）・頂点 40 個の凸包・300 × 200 個の和
    let grid: Vec<String> = (0..100).map(|k| format!("({},{})", k % 10, k / 10)).collect();
    let s = typed().half(12.0);
    let row = format!("⦃{}⦄+⦃(x,y)∣x^2+y^2<=0.16⦄", grid.join(","));
    s.member(&row, &["(9,9.4)", "(0,-0.4)"], &["(1/2,1/2)", "(9,9.41)"]);
    let g = s.shape(&row);
    assert!((g.area - 100.0 * PI * 0.16).abs() < 2.5, "{g:?}");
    let ring: Vec<String> = (0..40).map(|k| format!("({:.6},{:.6})", 4.0 * (k as f64 * PI / 20.0).cos(), 4.0 * (k as f64 * PI / 20.0).sin())).collect();
    let g = saved().shape(&format!("{{conv}} (⦃{}⦄)", ring.join(",")));
    assert!((g.area - 20.0 * 16.0 * (PI / 20.0).sin()).abs() < 0.1, "{g:?}");
    let list = |n: usize, step: usize| (0..n).map(|k| (k * step).to_string()).collect::<Vec<_>>().join(",");
    says(&s, &format!("⦃{}⦄+⦃{}⦄", list(300, 1), list(200, 300)), "60000 個");
}

/// サンプル（`web/src/lib/samples/views/setMath.ts`）の行が、スライダーの動く範囲の全部で描ける
#[test]
fn samples_are_drawn_over_their_sliders() {
    let grid = |a: f64, b: f64| (0..=12).map(move |k| a + (b - a) * f64::from(k) / 12.0);
    for a in grid(0.2, 3.5) {
        let s = saved().half(10.0).slider("a", a).def("A= ⦃x∣0<=x<a⦄").def("B= ⦃x∣x∈⦃0,2,5⦄⦄");
        // 写しは [0,a)・[2,2+a)・[5,5+a)。重なる分はつながる
        let g = s.shape("⦃(x,1)∣x∈A+B⦄");
        let length = a.min(2.0) + a.min(3.0) + a;
        assert!((g.solid - length).abs() < 0.01, "a = {a}: {g:?}");
        s.read("⦃(x,3)∣x∈A⦄").unwrap();
        says(&s, "3∈A+B", if a > 1.0 { "真" } else { "偽" });
    }
    let quad = saved().def("P=[(-2,-1.5),(1.5,-1.2),(2.2,0.6),(-0.6,1.7)]").def("K= {conv} P").def("D= ⦃(x,y)∣x^(2)+y^(2)<=r_0^(2)⦄");
    let g = quad.clone().slider("r0", 0.5).shape("K");
    let (area, edge) = (g.area, g.solid);
    for r in grid(0.3, 1.4) {
        let s = quad.clone().slider("r0", r);
        region(&s, "K+D", area + edge * r + PI * r * r, edge + 2.0 * PI * r, 0.0);
        let g = s.shape("@dist ((x,y),K)=r_0");
        assert!((g.solid - edge - 2.0 * PI * r).abs() < 0.05, "r = {r}: {g:?}");
    }
    for p in grid(1.0, 8.0) {
        let s = saved().slider("p", p).slider("s", p);
        let g = s.shape("⦃(x,y)∣@lpnorm((x,y),p) <=1⦄");
        assert!(g.area > 1.99 && g.area < 4.0, "p = {p}: {g:?}");
        assert_eq!(s.shape("((( cos s, sin s))/(@lpnorm(( cos s, sin s),p)))").points.len(), 1);
    }
    says(&saved(), "@lpnorm((x,y),∞) =1", "");
}

/// キーの長押しで入る式の空欄を埋めたもの
#[test]
fn keys_draw_their_rows() {
    let s = typed().def("A=⦃x∣x∈([0,2])⦄").def(DISK).def("f(x)=x^2-2x");
    for row in ["A+[0,1)", "D+D", "⦃p∣d(p,D)<1⦄", "⦃p∣d(p,A)<1⦄", "{conv} (((0,0),(2,0),(1,2)))", "{conv} ((1,3,2))", "{dom} f", "Im f", "{argmin}_(x∈[0,3])(x-1)^(2)", "{argmin}_(x∈[0,3])f(x)", "{argmax}_(x∈[0,3])x^(2)"] {
        let g = s.shape(row);
        assert!(!g.is_empty(), "{row}: {g:?}");
    }
    // 点の並びまでの距離は、保存した行の形でも
    region(&saved(), "⦃p∣d(p,((-2,0),(2,0)))<1⦄", 2.0 * PI, 0.0, 4.0 * PI);
}

/// 集合の計算の中身はスライダーの今の値で計算した数の式なので、数は GLSL に入れず uniform で渡す: ▶ の間にシェーダーを組み立て直さない
/// （K + D では 1 刻みごとに 1 万 8 千字を組み立て直し、画面が固まっていた）
#[test]
fn sliders_do_not_rebuild_the_shader() {
    let defs = "P=[(-2,-1.5),(1.5,-1.2),(2.2,0.6),(-0.6,1.7)]\nK= {conv} P\nD= ⦃(x,y)∣x^(2)+y^(2)<=r_0^(2)⦄";
    let at = |src: &str, r: f64| {
        graph_core::definitions(defs);
        graph_core::plot(src, &[-4.0, 4.0, -4.0, 4.0, -4.0, 4.0], 60, 40, "t", &[0.0, 5.0], "r0", &[r, 0.0], "", 3, &[0, 1, 2], &[0.0; 3], &[f64::NAN; 6], "", &[], 16, &[0.0; 10], &[0.0; 5], 0.0, 0, false, true, 1, false, 0)
            .unwrap_or_else(|_| panic!("{src} が描けない"))
    };
    // 辺の多い形は GLSL が長く、組み立てに 10 秒以上かかるので、画素ごとの描き方を使わない（計算の図のまま）
    for src in ["K+D", "E=K+D", "D-K", "K+D+D"] {
        for r in [0.3, 0.8, 1.0] {
            assert!(at(src, r).gpu2d_glsl().is_empty(), "{src}: r0 = {r}");
        }
    }
    for src in ["{conv} (⦃(0,0),(2,0)⦄)+D", "r_0*D", "D+(r_0,0)", "D∪(D+(r_0,0))", "⦃(x,y)∣(x,y)∈D+(r_0,0),x<=1⦄", "r_0*K", "K+(r_0,0)"] {
        let first = at(src, 0.3);
        assert!(!first.gpu2d_glsl().is_empty(), "{src}");
        // 0.05 刻みの全部（半径が頂点の座標や 0・1/2・1 とたまたま同じになる所も通る）
        for r in (1..=22).map(|k| 0.3 + 0.05 * f64::from(k)) {
            let g = at(src, r);
            assert!(g.gpu2d_glsl() == first.gpu2d_glsl(), "{src}: r0 = {r} で GLSL が変わる");
            assert_eq!(g.gpu2d_params().split(',').count(), g.gpu2d_values().len(), "{src}");
            assert_ne!(g.gpu2d_values(), first.gpu2d_values(), "{src}: r0 の値が渡っていない");
        }
    }
}
