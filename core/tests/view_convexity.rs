//! 凸な集合の見方（文書 30 の DF10。`core/src/views/convexity.rs`）のテスト: 支持関数 h_A・幅・極集合 polar(A)・⚙ の支持線・分ける直線。
//! 流すのは `cd core && cargo nextest run --cargo-profile fasttest -E 'binary(view_convexity)' < /dev/null`
//!
//! 正解は手で計算したもの。式は計算エンジンの文（latexToText の出力）
#[path = "common/sets.rs"]
mod sets;
#[path = "common/view.rs"]
mod view;

use graph_core::equation::Plot;
use graph_core::scene::{Follow, Layer, Role, Scene, Write};
use sets::Sets;
use std::f64::consts::{PI, SQRT_2};
use view::{points, Sheet};

const DISK: &str = "D=⦃(x,y)∣x^(2)+y^(2)<=1⦄";
/// 円 x² + y² ≤ 4 を (1, 2) へずらしたもの
const MOVED: &str = "E=⦃(x,y)∣(x-1)^(2)+(y-2)^(2)<=4⦄";
const SQUARE: &str = "Q=⦃(x,y)∣(x,y)∈[-1,1]×[-1,1]⦄";
const DIAMOND: &str = "R=⦃(x,y)∣abs(x)+abs(y)<=1⦄";
/// 楕円 x²/9 + y²/4 ≤ 1
const OVAL: &str = "V=⦃(x,y)∣((x^(2))/(9))+((y^(2))/(4))<=1⦄";
/// 角 (0,0)・(4,0)・(0,3)
const TRIANGLE: &str = "T=⦃(x,y)∣x>=0,y>=0,3x+4y<=12⦄";
const HALF: &str = "H=⦃(x,y)∣x+y<=2⦄";
/// 上に開く放物線
const BOWL: &str = "U=⦃(x,y)∣y>=x^(2)⦄";
/// 上半分の円板
const DOME: &str = "M=⦃(x,y)∣x^(2)+y^(2)<=1,y>=0⦄";

const ALL: [&str; 9] = [DISK, MOVED, SQUARE, DIAMOND, OVAL, TRIANGLE, HALF, BOWL, DOME];

/// 決めてある集合の全部と、`more` の行・1 行を y = 0x + 式 にして読んだ値
fn value_with(more: &[&str], text: &str) -> f64 {
    let row = format!("y=0x+{text}");
    let rows: Vec<&str> = ALL.iter().copied().chain(more.iter().copied()).chain([row.as_str()]).collect();
    Sheet::new(&rows).graph(rows.len() - 1, &[1.0])[0]
}

fn value(text: &str) -> f64 {
    value_with(&[], text)
}

#[track_caller]
fn about(got: f64, want: f64) {
    assert!(got == want || (got - want).abs() <= 1e-9 * want.abs().max(1.0), "{got} のはず {want}");
}

/// 集合を全部決めた図
fn sheet() -> Sets {
    ALL.iter().fold(Sets::new(), |s, d| s.def(d))
}

fn picture(rows: &[&str], k: usize, set: &[(&str, &str)]) -> Scene {
    let s = set.iter().fold(Sheet::new(rows), |s, (a, b)| s.set(a, b));
    match s.read(k) {
        Ok(l) => match l.plot {
            Plot::Scene(s) => *s,
            _ => l.over.unwrap_or_else(|| panic!("{} に重ねた絵が無い", rows[k])),
        },
        Err(e) => panic!("{} が誤り: {e}", rows[k]),
    }
}

#[track_caller]
fn has(s: &Scene, text: &str) {
    assert!(s.notes.iter().any(|n| n.contains(text)), "{text} が無い: {:?}", s.notes);
}

fn line<'a>(s: &'a Scene, name: &str) -> &'a Layer {
    s.lines.iter().find(|l| l.name == name).unwrap_or_else(|| panic!("線 {name} が無い: {:?}", s.lines.iter().map(|l| &l.name).collect::<Vec<_>>()))
}

/// 向き（度）のコマの文
#[track_caller]
fn frame(s: &Scene, degrees: f64) -> String {
    let f = s.frames.as_ref().expect("▶ が無い");
    let k = (0..f.times.len()).find(|k| (f.times[*k] - degrees).abs() < 1e-6).unwrap_or_else(|| panic!("{degrees}° のコマが無い"));
    f.texts[k].clone()
}

// ---------------------------------------------------------------------------
// 支持関数の値
// ---------------------------------------------------------------------------

#[test]
fn support_of_round_sets() {
    // 円: 半径だけ。ずらすと c·u が足される
    for t in ["0", "1", "{pi}/3"] {
        about(value(&format!("h_(D)({t})")), 1.0);
    }
    about(value("h_(E)(0)"), 1.0 + 2.0);
    about(value("h_(E)(pi/2)"), 2.0 + 2.0);
    about(value("h_(E)(pi)"), -1.0 + 2.0);
    about(value("h_(E)(1)"), 1f64.cos() + 2.0 * 1f64.sin() + 2.0);
    // 楕円: √(9cos² + 4sin²)
    about(value("h_(V)(0)"), 3.0);
    about(value("h_(V)(pi/2)"), 2.0);
    about(value("h_(V)(pi/4)"), (13f64 / 2.0).sqrt());
    about(value("h_(V)((3,4))"), (81f64 + 64.0).sqrt());
    // 傾いた楕円 x² + xy + y² ≤ 3: M = 3Q⁻¹ = [4, −2; −2, 4]
    about(value_with(&["W=⦃(x,y)∣x^(2)+x y+y^(2)<=3⦄"], "h_(W)((1,0))"), 2.0);
    about(value_with(&["W=⦃(x,y)∣x^(2)+x y+y^(2)<=3⦄"], "h_(W)((1,1))"), 2.0);
    about(value_with(&["W=⦃(x,y)∣x^(2)+x y+y^(2)<=3⦄"], "h_(W)((1,-1))"), 12f64.sqrt());
    // 原点までの距離の形で書いた円板
    about(value_with(&["W=⦃(x,y)∣sqrt(x^(2)+y^(2))<=3⦄"], "h_(W)(2)"), 3.0);
}

#[test]
fn support_of_polygons() {
    // 正方形 |cos| + |sin|、ひし形 max(|cos|, |sin|)
    for t in [0.0, 0.3, 1.0, 2.0, 4.0, 6.0f64] {
        about(value(&format!("h_(Q)({t:?})")), t.cos().abs() + t.sin().abs());
        about(value(&format!("h_(R)({t:?})")), t.cos().abs().max(t.sin().abs()));
    }
    about(value("h_(Q)(pi/4)"), SQRT_2);
    // 三角形: 斜辺の法線 (3, 4)/5 で 12/5
    about(value("h_(T)((3,4))"), 12.0);
    about(value("h_(T)(pi)"), 0.0);
    about(value("h_(T)((1,1))"), 4.0);
    // カンマだけで書いた向き・名前の付いた向き・2 倍すると 2 倍
    about(value("h_(T)(1,1)"), 4.0);
    about(value_with(&["c=(1,2)"], "h_(T)(c)"), 6.0);
    about(value("h_(T)((2,2))"), 8.0);
    // 点の並びの凸包・点 1 つ・線分
    let p = "P=[(0,0),(2,1),(1,3),(1,1)]";
    about(value_with(&[p, "K={hull}(P)"], "h_(K)((0,1))"), 3.0);
    about(value_with(&[p], "h_({hull}(P))((1,0))"), 2.0);
    about(value_with(&[p], "h_({conv} P)((1,1))"), 4.0);
    about(value_with(&["O=⦃(2,3)⦄"], "h_(O)((1,1))"), 5.0);
    about(value_with(&["S=⦃(t,2t)∣0<=t<=1⦄"], "h_(S)((1,1))"), 3.0);
}

#[test]
fn support_of_unbounded_sets() {
    // 半平面 x + y ≤ 2 は、法線の向きだけ有限
    about(value("h_(H)((1,1))"), 2.0);
    about(value("h_(H)(pi/4)"), SQRT_2);
    assert_eq!(value("h_(H)(0)"), f64::INFINITY);
    // 帯 |x| ≤ 1 の横は 1、縦は ∞
    let strip = "S=⦃(x,y)∣abs(x)<=1⦄";
    about(value_with(&[strip], "h_(S)(0)"), 1.0);
    about(value_with(&[strip], "h_(S)(pi)"), 1.0);
    assert_eq!(value_with(&[strip], "h_(S)(pi/2)"), f64::INFINITY);
    // 平方で書いた帯
    about(value_with(&["S=⦃(x,y)∣x^(2)<=4⦄"], "h_(S)(0)"), 2.0);
    // 第 3 象限の側だけ有限の角 x ≥ 1, y ≥ 2
    let corner = "S=⦃(x,y)∣x>=1,y>=2⦄";
    about(value_with(&[corner], "h_(S)((-1,-1))"), -3.0);
    about(value_with(&[corner], "h_(S)(pi)"), -1.0);
    assert_eq!(value_with(&[corner], "h_(S)((1,-5))"), f64::INFINITY);
    // 直積で書いた半分の帯 [0,∞)×[0,1]
    about(value_with(&["S=⦃(x,y)∣(x,y)∈[0,∞)×[0,1]⦄"], "h_(S)((-1,1))"), 1.0);
    // 放物線の内側 y ≥ x²: u = (a, −1) で a²/4
    about(value("h_(U)((3,-1))"), 9.0 / 4.0);
    about(value("h_(U)((0,-1))"), 0.0);
    assert_eq!(value("h_(U)(0)"), f64::INFINITY);
    assert_eq!(value("h_(U)((0,1))"), f64::INFINITY);
}

#[test]
fn support_of_cut_sets() {
    // 上半分の円板: 上半分の向きは 1、真下は 0、右下は角 (1, 0)
    about(value("h_(M)(1)"), 1.0);
    about(value("h_(M)(pi/2)"), 1.0);
    about(value("h_(M)((0,-1))"), 0.0);
    about(value("h_(M)((1,-1))"), 1.0);
    // 放物線を y ≤ 4 で切る: 角 (±2, 4)
    let cup = "S=⦃(x,y)∣x^(2)<=y,y<=4⦄";
    about(value_with(&[cup], "h_(S)((1,0))"), 2.0);
    about(value_with(&[cup], "h_(S)((1,1))"), 6.0);
    about(value_with(&[cup], "h_(S)((1,-1))"), 0.25);
    about(value_with(&[cup], "h_(S)((10,-1))"), 16.0);
    // 片側だけ切った放物線: 右は x ≤ 1 で止まり、左は止まらない
    let side = "S=⦃(x,y)∣y>=x^(2),x<=1⦄";
    about(value_with(&[side], "h_(S)((1,0))"), 1.0);
    assert_eq!(value_with(&[side], "h_(S)((-1,0))"), f64::INFINITY);
    about(value_with(&[side], "h_(S)((4,-1))"), 3.0);
    // 円 2 つの重なり（レンズ）: 角 (0, ±√3)、横は 2 − 1
    let lens = "S=⦃(x,y)∣(x-1)^(2)+y^(2)<=4,(x+1)^(2)+y^(2)<=4⦄";
    about(value_with(&[lens], "h_(S)(0)"), 1.0);
    about(value_with(&[lens], "h_(S)(pi/2)"), 3f64.sqrt());
    // 弧だけの集合の凸包: 右半分の弧
    let arc = "S=⦃(x,y)∣x^(2)+y^(2)=1,x>=0⦄";
    about(value_with(&[arc], "h_(S)(pi)"), 0.0);
    about(value_with(&[arc], "h_(S)(0)"), 1.0);
}

#[test]
fn support_of_sums_and_scaled_sets() {
    // h_{A+B} = h_A + h_B
    about(value("h_(Q+D)(1)"), 1f64.cos() + 1f64.sin() + 1.0);
    about(value("h_(2T)((1,1))"), 8.0);
    about(value("h_(T+(1,1))((1,1))"), 6.0);
    // 和が閉じた形にならない楕円 + 円板でも
    about(value("h_(V+D)(0)"), 4.0);
    about(value("h_(V+D)(pi/2)"), 3.0);
    // 共通部分・名前
    about(value("h_(Q∩R)(0.3)"), 0.3f64.cos());
    about(value("h_(D∩H)(1)"), 1.0);
}

#[test]
fn rough_shapes_say_so() {
    // |x|⁴ + |y|⁴ ≤ 1 の支持関数は、(4/3)-ノルム
    let s = sheet().def("S=⦃(x,y)∣x^(4)+y^(4)<=1⦄");
    let kind = s.read("h_(S)(pi/4)").unwrap();
    assert!(kind.contains("近似"), "{kind}");
    let want = |t: f64| (t.cos().abs().powf(4.0 / 3.0) + t.sin().abs().powf(4.0 / 3.0)).powf(0.75);
    for t in [0.0, 0.4, 1.3, 2.9f64] {
        let got = value_with(&["S=⦃(x,y)∣x^(4)+y^(4)<=1⦄"], &format!("h_(S)({t:?})"));
        assert!((got - want(t)).abs() < 2e-5, "{t}: {got} {}", want(t));
    }
    // 角のある形: 2 次でない縁 y ≥ x⁴ を y ≤ 1 で切った角 (±1, 1)
    let got = value_with(&["S=⦃(x,y)∣y>=x^(4),y<=1⦄"], "h_(S)((1,1))");
    assert!((got - 2.0).abs() < 1e-6, "{got}");
    // 限りなく伸びて閉じた形の無い集合は、決められないと言う
    let e = sheet().def("S=⦃(x,y)∣y>=x^(4)⦄").error("h_(S)(1)");
    assert!(e.contains("数値では決められません"), "{e}");
}

#[test]
fn sets_that_are_not_convex_use_the_hull() {
    // L の字（正方形 2 つの合併）: 斜めの向きは凸包の辺
    let l = "L=⦃(x,y)∣(x,y)∈[0,2]×[0,1]⦄∪⦃(x,y)∣(x,y)∈[0,1]×[0,2]⦄";
    let k = sheet().def(l).read("h_(L)(1)").unwrap();
    assert!(k.contains("凸でないので、凸包の支持関数"), "{k}");
    about(value_with(&[l], "h_(L)((1,1))"), 3.0);
    // 離れた 2 点・円周
    let k = sheet().def("S=⦃(x,y)∣x^(2)+y^(2)=1⦄").read("h_(S)(1)").unwrap();
    assert!(k.contains("凸でない"), "{k}");
    about(value_with(&["S=⦃(0,0),(1,0)⦄"], "h_(S)((1,0))"), 1.0);
    // 輪 1 ≤ x² + y² ≤ 4
    let ring = "S=⦃(x,y)∣1<=x^(2)+y^(2)<=4⦄";
    let k = sheet().def(ring).read("h_(S)(1)").unwrap();
    assert!(k.contains("凸でないので"), "{k}");
    // 凸な集合には、何も言わない
    for n in ["D", "Q", "V", "T", "H", "U", "M"] {
        let k = sheet().read(&format!("h_({n})(5)")).unwrap();
        assert!(!k.contains("凸でない") && !k.contains("近似"), "{n}: {k}");
    }
    // ぴったりつながって凸になる合併を「凸でない」と言わない
    let k = sheet().def("S=⦃(x,y)∣(x,y)∈[0,1]×[0,1]⦄∪⦃(x,y)∣(x,y)∈[1,2]×[0,1]⦄").read("h_(S)(1)").unwrap();
    assert!(!k.contains("凸でない"), "{k}");
}

#[test]
fn own_names_win() {
    // h を関数・スライダーに、h_A を自分で決めたら、そちら
    let own = Sheet::new(&[DISK, "h(x)=x^(2)", "y=h(x)"]);
    assert_eq!(own.graph(2, &[3.0]), [9.0]);
    let slider = Sheet::new(&[DISK, "y=h x"]).param("h", 5.0);
    assert_eq!(slider.graph(1, &[2.0]), [10.0]);
    let r = Sets::new().def(DISK).def("h(x)=x^(2)").read("h_(D)(1)");
    assert!(r.is_err() || !r.unwrap().contains("支持"));
    // 名前 A が集合でなければ、読み替えない
    assert!(Sets::new().read("h_(A)(1)").is_err());
}

#[test]
fn support_as_an_expression() {
    // 周の長さ = ∫h、x cos θ + y sin θ = h の直線
    about(value("@int(t,0,2 pi)(h_(D)(t))"), 2.0 * PI);
    let got = value("@int(t,0,2 pi)(h_(Q)(t))");
    assert!((got - 8.0).abs() < 1e-6, "{got}");
    // 関数にして使う・グラフにする
    about(value_with(&["f(t)=h_(T)(t)"], "f(0)"), 4.0);
    let g = Sheet::new(&[SQUARE, "y=h_(Q)(x)"]).graph(1, &[0.0, PI / 4.0, 2.0]);
    about(g[1], SQRT_2);
    about(g[2], 2f64.cos().abs() + 2f64.sin().abs());
    // 向きを変えられる支持線（直線 1 本）
    let s = Sheet::new(&[TRIANGLE, "a x+b y=h_(T)((a,b))"]).param("a", 1.0).param("b", 1.0);
    let l = s.read(1).unwrap();
    assert!(l.used_params.contains(&"a".into()) && l.used.contains(&"T".into()), "{:?} {:?}", l.used_params, l.used);
    let g = sheet().slider("a", 1.0).slider("b", 1.0).shape("a x+b y=h_(T)((a,b))");
    // x + y = 4 が、箱 ±5 を切る長さ: (−1, 5) から (5, −1)
    assert!((g.solid - 6.0 * SQRT_2).abs() < 0.02, "{g:?}");
    // その場に書いた集合
    about(value("h_(⦃(x,y)∣x^(2)+y^(2)<=9⦄)(1)"), 3.0);
}

#[test]
fn widths() {
    about(value("{width}(D,1)"), 2.0);
    about(value("{width}(Q,0)"), 2.0);
    about(value("{width}(Q,pi/4)"), 2.0 * SQRT_2);
    about(value("w_(Q)(pi/4)"), 2.0 * SQRT_2);
    // 向きのベクトルの長さによらない
    about(value("{width}(T,(6,8))"), 12.0 / 5.0);
    about(value("{width}(T,3,4)"), 12.0 / 5.0);
    // いちばん狭い幅: 3-4-5 の直角三角形は斜辺までの高さ
    about(value("{width}(T)"), 12.0 / 5.0);
    about(value("{width}(V)"), 4.0);
    about(value("{width}(R)"), SQRT_2);
    // 帯の幅・半平面の幅
    about(value_with(&["S=⦃(x,y)∣abs(x+y)<=1⦄"], "{width}(S)"), SQRT_2);
    assert_eq!(value("{width}(H)"), f64::INFINITY);
    // 定幅の図形: 1 辺 2 の正三角形の角を中心に、半径 2 の円板 3 つの重なり
    let round = "S=⦃(x,y)∣x^(2)+y^(2)<=4,(x-2)^(2)+y^(2)<=4,(x-1)^(2)+(y-3^((1)/(2)))^(2)<=4⦄";
    let k = Sets::new().def(round).read("{width}(S)").unwrap();
    assert!(k.contains("どの向きの幅も同じ"), "{k}");
    // 丸い縁が角で終わる向きを、辺と取り違えない
    let s = picture(&[round], 0, &[("support", "true")]);
    assert!(s.frames.as_ref().unwrap().texts.iter().all(|t| !t.contains("辺の全体")), "{:?}", s.frames.unwrap().texts);
    let fan = s.fills.iter().find(|l| l.name == "角の法線の扇").unwrap();
    // 角 3 つの扇は、どれも 60°
    assert_eq!(fan.points.len() / 9, 3 * 21);
    for t in [0.0, 0.2, 0.7, 1.1, 1.9, 2.8] {
        let got = value_with(&[round], &format!("{{width}}(S,{t:?})"));
        assert!((got - 2.0).abs() < 1e-9, "{t}: {got}");
    }
}

#[test]
fn wrong_sets_say_why() {
    let s = sheet().def("I=⦃x∣0<=x<=1⦄");
    assert!(s.error("h_(I)(1)").contains("平面の集合だけ"));
    assert!(s.error("{polar}(I)").contains("平面の集合だけ"));
    let e = sheet().def("S=⦃(x,y)∣x^(2)+y^(2)<0⦄").error("h_(S)(1)");
    assert!(e.contains("空集合"), "{e}");
    assert!(sheet().error("h_(D)((1,2,3))").contains("2 成分"));
}

// ---------------------------------------------------------------------------
// 極集合
// ---------------------------------------------------------------------------

#[test]
fn polars_with_the_origin_inside() {
    let s = sheet();
    // 半径 1 の円板は自分自身、半径 2 なら 1/2
    s.same("{polar}(D)", "D");
    s.same("{polar}(⦃(x,y)∣x^(2)+y^(2)<=4⦄)", "⦃(x,y)∣x^(2)+y^(2)<=0.25⦄");
    // 正方形 ↔ ひし形
    s.same("{polar}(Q)", "R");
    s.same("{polar}(R)", "Q");
    // 楕円は半軸が逆数
    s.same("{polar}(V)", "⦃(x,y)∣9x^(2)+4y^(2)<=1⦄");
    // 三角形 (−1,−1)・(2,−1)・(−1,2) の極: 角は辺 x = −1・y = −1・x + y = 1 から (−1,0)・(0,−1)・(1,1)
    s.clone().def("S=⦃(x,y)∣x>=-1,y>=-1,x+y<=1⦄").same("{polar}(S)", "{conv}(⦃(-1,0),(0,-1),(1,1)⦄)");
    // 中心をずらした円は楕円: (x−1)²+y² ≤ 4 → 3x² + 4y² + 2x ≤ 1
    s.clone().def("S=⦃(x,y)∣(x-1)^(2)+y^(2)<=4⦄").same("{polar}(S)", "⦃(x,y)∣3x^(2)+4y^(2)+2x<=1⦄");
}

#[test]
fn polars_with_the_origin_outside() {
    let s = sheet();
    // 点 (1, 2) の極は半平面、原点の極は平面の全体
    s.member("{polar}(⦃(1,2)⦄)", &[(0.0, 0.0), (1.0, 0.0), (-5.0, 3.0)], &[(1.0, 1.0)]);
    s.member("{polar}(⦃(0,0)⦄)", &[(100.0, -3.0)], &[]);
    // 角 T（原点が角）: x ≤ 1/4, y ≤ 1/3
    s.member("{polar}(T)", &[(-9.0, -9.0), (0.25, 0.3)], &[(0.26, 0.0), (0.0, 0.34)]);
    // 半平面 x + y ≤ 2 の極は、原点から (1/2, 1/2) までの線分
    s.member("{polar}(H)", &[(0.5, 0.5), (0.25, 0.25), (0.0, 0.0)], &[(0.6, 0.6), (-0.1, -0.1), (0.5, 0.4)]);
    // 原点が縁の上の円 (x−1)² + y² ≤ 1: 放物線の内側 y² + 2x ≤ 1
    s.clone().def("S=⦃(x,y)∣(x-1)^(2)+y^(2)<=1⦄").same("{polar}(S)", "⦃(x,y)∣y^(2)+2x<=1⦄");
    // 原点が外の円 (x−2)² + y² ≤ 1: 2x + √(x²+y²) ≤ 1
    let out = s.clone().def("S=⦃(x,y)∣(x-2)^(2)+y^(2)<=1⦄");
    out.same_at("{polar}(S)", "⦃(x,y)∣2x+sqrt(x^(2)+y^(2))<=1⦄", &[(0.0, 0.0), (0.3, 0.0), (0.4, 0.0), (1.1, 0.0), (2.0, 1.0), (-3.0, 4.0), (-1.0, 3.0), (-1.0, 2.0)]);
    // 放物線の内側 y ≥ x²（原点が縁）: x² + 4y ≤ 0
    s.same("{polar}(U)", "⦃(x,y)∣x^(2)+4y<=0⦄");
    // 上半分の円板: y ≥ 0 なら x² + y² ≤ 1、y ≤ 0 なら |x| ≤ 1
    s.member("{polar}(M)", &[(0.7, 0.7), (1.0, -5.0), (-1.0, 0.0)], &[(0.8, 0.8), (1.1, -5.0)]);
}

#[test]
fn polar_is_a_set_like_any_other() {
    let s = sheet().def("B={polar}(Q)");
    s.member("B", &[(0.5, 0.5), (1.0, 0.0)], &[(0.6, 0.6)]);
    s.same("B", "R");
    s.same("Q∩{polar}(Q)", "R");
    s.member("D∪{polar}(V)", &[(0.0, 1.0)], &[(1.0, 1.0)]);
    about(value("{area}({polar}(Q))"), 2.0);
    about(value("{lambda}({polar}(D))"), PI);
    about(value("{area}({polar}(V))"), PI / 6.0);
    // もう一度: 原点の入る閉じた凸集合なら、もとに戻る
    s.same("{polar}({polar}(Q))", "Q");
    s.same("{polar}({polar}(V))", "V");
    s.same("{polar}(B)", "Q");
    s.same("{polar}({polar}(D))", "D");
    // 原点が外なら、原点との凸包
    s.clone().def("S=⦃(x,y)∣(x,y)∈[1,2]×[0,1]⦄").same("{polar}({polar}(S))", "{conv}(⦃(0,0),(1,1),(2,1),(2,0)⦄)");
    // 上半分の円板は、縁の上に原点があるので、もとに戻る
    s.same("{polar}({polar}(M))", "M");
    // 端の入らない円板の極は、閉じた円板と同じ
    s.clone().def("S=⦃(x,y)∣x^(2)+y^(2)<1⦄").same("{polar}(S)", "D");
    // 支持関数とゲージ: 極集合の支持関数は、原点から縁までの長さの逆数
    about(value("h_({polar}(Q))(0.3)"), 0.3f64.cos());
    about(value("h_({polar}(V))((3,0))"), 1.0);
    // 2.5 を掛けた集合の極は 1/2.5 倍
    s.same("{polar}(2.5Q)", "((2)/(5))R");
}

#[test]
fn general_polars() {
    // 角の丸い正方形 Q + D の極: |x| + |y| + √(x²+y²) ≤ 1
    let s = sheet().def("K=Q+D");
    s.same("{polar}(K)", "⦃(x,y)∣abs(x)+abs(y)+sqrt(x^(2)+y^(2))<=1⦄");
    let h = value_with(&["K=Q+D"], "h_({polar}(K))(0)");
    assert!((h - 0.5).abs() < 1e-5, "{h}");
    // 凸でない集合の極は、凸包の極
    let l = sheet().def("L=⦃(1,0),(-1,0),(0,1),(0,-1)⦄");
    l.same("{polar}(L)", "Q");
}

#[test]
fn sliders_move_the_polar_without_new_shaders() {
    let defs = format!("{OVAL}\nQ=⦃(x,y)∣abs(x)<=a_0,abs(y)<=1⦄\nE=⦃(x,y)∣x^(2)+a_0^(2)y^(2)<=1⦄\nD=⦃(x,y)∣x^(2)+y^(2)<=a_0^(2)⦄");
    let at = |src: &str, a: f64| {
        graph_core::definitions(&defs);
        graph_core::plot(src, &[-4.0, 4.0, -4.0, 4.0, -4.0, 4.0], 60, 40, "t", &[0.0, 5.0], "a0", &[a, 0.0], "", 3, &[0, 1, 2], &[0.0; 3], &[f64::NAN; 6], "", &[], 16, &[0.0; 10], &[0.0; 5], 0.0, 0, false, true, 1, false, 0)
            .unwrap_or_else(|_| panic!("{src} が描けない"))
    };
    for src in ["{polar}(Q)", "{polar}(E)", "{polar}(D)", "{polar}(D+(0.5,0))", "{polar}({polar}(Q))"] {
        // 半径 0.5 をまたぐと、ずらした円板の原点が中から外へ変わる（形の種類が変わる）ので、その外側だけ
        let first = at(src, 0.7);
        assert!(!first.gpu2d_glsl().is_empty(), "{src}");
        for k in 1..=26 {
            let g = at(src, 0.7 + 0.05 * f64::from(k));
            assert!(g.gpu2d_glsl() == first.gpu2d_glsl(), "{src}: a0 = {} で GLSL が変わる", 0.7 + 0.05 * f64::from(k));
        }
    }
}

// ---------------------------------------------------------------------------
// ⚙ の支持線
// ---------------------------------------------------------------------------

#[test]
fn rows_do_not_change_until_asked() {
    for (k, row) in ALL.iter().enumerate() {
        let plain = Sheet::new(&ALL).read(k).unwrap();
        assert!(plain.over.as_ref().is_none_or(|s| s.lines.is_empty() && s.notes.is_empty()), "{row}");
        let turned = Sheet::new(&ALL).set("support", true).read(k).unwrap();
        assert_eq!(plain.kind, turned.kind, "{row}");
        assert!(turned.over.is_some_and(|s| s.feature == "convexity" && s.frames.is_some()), "{row}");
    }
}

#[test]
fn support_line_of_a_square() {
    let s = picture(&[SQUARE], 0, &[("support", "true")]);
    // 向き 0°: 右の辺の全体、45°: 角
    let right = frame(&s, 0.0);
    assert!(right.contains("h = 1、辺の全体 (1, −1) – (1, 1)"), "{right}");
    let corner = frame(&s, 46.0);
    assert!(corner.contains("触れる点 (1, 1)"), "{corner}");
    assert!(frame(&s, 180.0).contains("辺の全体"), "{}", frame(&s, 180.0));
    // 法線の扇は角ごとに 90°
    let fan = s.fills.iter().find(|l| l.name == "角の法線の扇").unwrap();
    assert_eq!(fan.points.len() / 9, 4 * 32);
    // グラフの線は ▶ を追い、値は |cos| + |sin|
    let g = &s.graphs[0];
    assert_eq!((g.series.len(), g.follow), (2, Follow::Frames));
    for (t, h) in g.xs.iter().zip(&g.series[0].ys) {
        let t = t.to_radians();
        about(*h, t.cos().abs() + t.sin().abs());
    }
    // 扇を消す
    let s = picture(&[SQUARE], 0, &[("support", "true"), ("fan", "false")]);
    assert!(s.fills.is_empty());
}

#[test]
fn support_lines_of_other_shapes() {
    // 三角形: 斜辺の法線 53.13…° のコマがちょうどある
    let s = picture(&[TRIANGLE], 0, &[("support", "true")]);
    let t = frame(&s, (4f64).atan2(3.0).to_degrees());
    assert!(t.contains("h = 2.4、辺の全体 (4, 0) – (0, 3)"), "{t}");
    // 円は点に触れるだけで、角が無い
    let s = picture(&[DISK], 0, &[("support", "true")]);
    assert!(s.fills.is_empty());
    assert!(frame(&s, 90.0).contains("触れる点 (0, 1)"), "{}", frame(&s, 90.0));
    assert!(s.frames.as_ref().unwrap().texts.iter().all(|t| !t.contains("辺の全体")));
    // 半平面は、法線の向きだけ支持線がある
    let s = picture(&[HALF], 0, &[("support", "true")]);
    assert!(frame(&s, 45.0).contains("限りなく続く縁"), "{}", frame(&s, 45.0));
    assert!(frame(&s, 90.0).contains("h = ∞"), "{}", frame(&s, 90.0));
    // 半分の円板: 真下で直径の全体、角 2 つの扇は 0° から −90° と 180° から 270°
    let s = picture(&[DOME], 0, &[("support", "true")]);
    assert!(frame(&s, 270.0).contains("h = 0、辺の全体 (−1, 0) – (1, 0)"), "{}", frame(&s, 270.0));
    assert!(frame(&s, 60.0).contains("触れる点 (0.5, 0.866)"), "{}", frame(&s, 60.0));
    let fan = s.fills.iter().find(|l| l.name == "角の法線の扇").unwrap();
    assert_eq!(fan.points.len() / 9, 2 * 32);
    // 角の丸い正方形: 辺はあるが、角は無い
    let s = picture(&[SQUARE, DISK, "Q+D"], 2, &[("support", "true")]);
    assert!(frame(&s, 0.0).contains("h = 2、辺の全体 (2, −1) – (2, 1)"), "{}", frame(&s, 0.0));
    assert!(s.fills.is_empty());
}

#[test]
fn support_works_on_every_way_to_write_a_set() {
    let p = "P=[(0,0),(4,0),(0,3),(1,1)]";
    let slope = (4f64).atan2(3.0).to_degrees();
    for (rows, k) in [
        (vec![p, "{hull}(P)"], 1),
        (vec![p, "K={hull}(P)"], 1),
        (vec![p, "K={conv} P"], 1),
        (vec![TRIANGLE, "T"], 1),
        (vec!["⦃(x,y)∣x>=0,y>=0,3x+4y<=12⦄"], 0),
        (vec!["x>=0,y>=0,3x+4y<=12"], 0),
    ] {
        let s = picture(&rows, k, &[("support", "true")]);
        assert!(frame(&s, slope).contains("(4, 0) – (0, 3)"), "{rows:?}: {}", frame(&s, slope));
    }
    // 不等式 1 つの行・極集合の行
    assert!(frame(&picture(&["x^(2)+y^(2)<=4"], 0, &[("support", "true")]), 0.0).contains("h = 2"));
    let s = picture(&[SQUARE, "B={polar}(Q)"], 1, &[("support", "true")]);
    assert!(frame(&s, 45.0).contains("辺の全体 (1, 0) – (0, 1)"), "{}", frame(&s, 45.0));
    // 平面の集合でない行は、誤りにせずに、そう言う
    has(&picture(&["y=x^(2)"], 0, &[("support", "true")]), "平面の集合ではありません");
    // 縁を数値で求めた形でも、刻んだだけの短い辺を「辺」と言わない。まっすぐな辺と角は残る
    let s = picture(&["⦃(x,y)∣x^(4)+y^(4)<=1,y>=0⦄"], 0, &[("support", "true")]);
    let edges = s.frames.as_ref().unwrap().texts.iter().filter(|t| t.contains("辺の全体")).count();
    assert_eq!((edges, s.fills[0].points.len() / 9), (1, 2 * 32), "{:?}", s.frames.as_ref().unwrap().texts);
    // 凸でなければ、輪郭と知らせ
    let s = picture(&["⦃(x,y)∣(x,y)∈[0,2]×[0,1]⦄∪⦃(x,y)∣(x,y)∈[0,1]×[0,2]⦄"], 0, &[("support", "true")]);
    has(&s, "凸でないので、凸包");
    assert!(frame(&s, 45.0).contains("辺の全体 (2, 1) – (1, 2)"), "{}", frame(&s, 45.0));
}

/// 線形計画: 目的の向き c について、角を全部比べた答えと、支持関数の値・触れる所が同じ
#[test]
fn linear_programs_agree_with_the_corners() {
    // x ≥ 0, y ≥ 0, x + y ≤ 4, x + 3y ≤ 6: 角 (0,0)・(4,0)・(3,1)・(0,2)
    let feasible = "S=⦃(x,y)∣x>=0,y>=0,x+y<=4,x+3y<=6⦄";
    let corners = [(0.0, 0.0), (4.0, 0.0), (3.0, 1.0), (0.0, 2.0)];
    let s = picture(&[feasible], 0, &[("support", "true")]);
    let f = s.frames.as_ref().unwrap();
    // 触れる所の点の層のコマ
    let ends = &f.tracks[3].data;
    for (k, t) in f.times.iter().enumerate() {
        let c = (t.to_radians().cos(), t.to_radians().sin());
        let worth = |p: (f64, f64)| c.0 * p.0 + c.1 * p.1;
        let best = corners.iter().map(|p| worth(*p)).fold(f64::NEG_INFINITY, f64::max);
        about(s.graphs[0].series[0].ys[k], best);
        let mut want: Vec<(f64, f64)> = corners.iter().copied().filter(|p| worth(*p) > best - 1e-9).collect();
        let mut got: Vec<(f64, f64)> = ends[6 * k..6 * k + 6].chunks(3).map(|p| (p[0], p[1])).collect();
        got.sort_by(|a, b| a.partial_cmp(b).unwrap());
        got.dedup_by(|a, b| (a.0 - b.0).hypot(a.1 - b.1) < 1e-9);
        want.sort_by(|a, b| a.partial_cmp(b).unwrap());
        assert_eq!(got.len(), want.len(), "{t}°: {got:?} {want:?}");
        assert!(got.iter().zip(&want).all(|(a, b)| (a.0 - b.0).hypot(a.1 - b.1) < 1e-9), "{t}°: {got:?} {want:?}");
    }
    // 辺の全体が答えになる向きが、辺の数だけある
    let edges = f.texts.iter().filter(|t| t.contains("辺の全体")).count();
    assert_eq!(edges, 4);
    // 2x + 3y の最大は (3, 1) で 9、x + y の最大は辺の全体で 4
    about(value_with(&[feasible], "h_(S)((2,3))"), 9.0);
    about(value_with(&[feasible], "h_(S)((1,1))"), 4.0);
}

// ---------------------------------------------------------------------------
// 極集合を並べる・分ける直線
// ---------------------------------------------------------------------------

#[test]
fn the_point_and_its_line() {
    // a = (1, 1) は正方形の角: 直線 x + y = 1 は、ひし形の辺に触れる
    let s = picture(&[SQUARE], 0, &[("polar", "over"), ("px", "1"), ("py", "1")]);
    has(&s, "直線は極集合に触れます");
    has(&s, "原点が中にある");
    for p in points(line(&s, "a に対応する直線")) {
        about(p[0] + p[1], 1.0);
    }
    assert_eq!(s.handles[0].write[..2], [Write::Setting("px".into()), Write::Setting("py".into())]);
    has(&picture(&[SQUARE], 0, &[("polar", "over"), ("px", "0.5"), ("py", "0")]), "届きません");
    has(&picture(&[SQUARE], 0, &[("polar", "over"), ("px", "2"), ("py", "0")]), "切ります");
    has(&picture(&[SQUARE], 0, &[("polar", "over"), ("px", "0"), ("py", "0")]), "原点なので");
    // 初めの点は縁の上
    for row in [DISK, MOVED, OVAL, TRIANGLE] {
        has(&picture(&[row], 0, &[("polar", "over")]), "触れます");
    }
    // 小窓のときは、本体に極集合を描かない
    let s = picture(&[SQUARE], 0, &[("polar", "pane")]);
    assert!(s.fills.is_empty() && s.handles.len() == 1);
    // 原点との位置
    has(&picture(&[TRIANGLE], 0, &[("polar", "over")]), "縁の上にある");
    has(&picture(&["(x-3)^(2)+y^(2)<=1"], 0, &[("polar", "over")]), "原点が外にある");
}

#[test]
fn the_polar_picture_has_the_right_area() {
    let area = |row: &str| {
        let s = picture(&[row], 0, &[("polar", "over")]);
        let l = s.fills.iter().find(|l| l.name == "極集合").unwrap();
        points(l).chunks(3).map(|t| 0.5 * ((t[1][0] - t[0][0]) * (t[2][1] - t[0][1]) - (t[2][0] - t[0][0]) * (t[1][1] - t[0][1])).abs()).sum::<f64>()
    };
    about(area(SQUARE), 2.0);
    about(area(DIAMOND), 4.0);
    assert!((area(DISK) - PI).abs() < 1e-4);
    assert!((area(OVAL) - PI / 6.0).abs() < 1e-4);
}

#[test]
fn dividing_lines() {
    let apart = |a: &str, b: &str| picture(&[a, b], 0, &[("with", "B")]);
    // 円どうし: 中心の間 5、半径 1 と 1
    let s = apart("A=⦃(x,y)∣x^(2)+y^(2)<=1⦄", "B=⦃(x,y)∣(x-3)^(2)+(y-4)^(2)<=1⦄");
    has(&s, "(0.6, 0.8) と (2.4, 3.2)、距離 3");
    has(&s, "真ん中で分ける直線は 0.75x + y = 3.125");
    // 正方形と三角形の角: 辺と点
    let s = apart("A=⦃(x,y)∣(x,y)∈[0,1]×[0,2]⦄", "B={conv}(⦃(3,1),(5,0),(5,3)⦄)");
    has(&s, "(1, 1) と (3, 1)、距離 2");
    has(&s, "x = 2");
    // 向かい合う平行な辺: 組は 1 つでない
    let s = apart("A=⦃(x,y)∣(x,y)∈[0,1]×[0,2]⦄", "B=⦃(x,y)∣(x,y)∈[2,3]×[1,5]⦄");
    has(&s, "(1, 1.5) と (2, 1.5)、距離 1（平行な縁");
    // 角と角
    let s = apart("A=⦃(x,y)∣(x,y)∈[0,1]×[0,1]⦄", "B=⦃(x,y)∣(x,y)∈[2,3]×[3,4]⦄");
    has(&s, "(1, 1) と (2, 3)、距離 2.236");
    // 放物線の内側と半平面 y ≤ x − 1: 傾き 1 の接点 (1/2, 1/4) から直線へ
    let s = apart("A=⦃(x,y)∣y>=x^(2)⦄", "B=⦃(x,y)∣y<=x-1⦄");
    has(&s, "(0.5, 0.25) と (0.875, −0.125)、距離 0.5303");
    // 半平面どうし
    has(&apart("A=⦃(x,y)∣y>=1⦄", "B=⦃(x,y)∣y<=-1⦄"), "距離 2（平行な縁");
    // 触れる・重なる
    has(&apart("A=⦃(x,y)∣x^(2)+y^(2)<=1⦄", "B=⦃(x,y)∣(x-2)^(2)+y^(2)<=1⦄"), "(1, 0) で触れています");
    has(&apart("A=⦃(x,y)∣x^(2)+y^(2)<=1⦄", "B=⦃(x,y)∣(x-1)^(2)+y^(2)<=1⦄"), "分けられません");
    // 点の群どうし
    let s = picture(&["P=[(0,0),(1,2),(0,3)]", "N=[(4,2),(5,0),(6,4)]", "A={hull}(P)", "B={hull}(N)"], 2, &[("with", "B")]);
    has(&s, "(1, 2) と (4, 2)、距離 3");
    has(&s, "x = 2.5");
    assert_eq!(line(&s, "分ける直線").role, Role::Result);
    // 相手が無い
    has(&picture(&[DISK], 0, &[("with", "B")]), "B がありません");
}

/// 距離は、縁の点を総当たりで比べた値と合う
#[test]
fn distances_agree_with_brute_force() {
    let shape = |a: f64, b: f64, x: f64, y: f64| (0..2000).map(move |k| (x + a * (PI * k as f64 / 1000.0).cos(), y + b * (PI * k as f64 / 1000.0).sin())).collect::<Vec<_>>();
    for (x, y, a, b) in [(4.0, 3.0, 1.0, 0.5), (-5.0, 1.0, 1.5, 1.0), (0.5, -6.0, 2.0, 1.0)] {
        let other = format!("B=⦃(x,y)∣((x-({x:?}))^(2))/({:?})+((y-({y:?}))^(2))/({:?})<=1⦄", a * a, b * b);
        let s = picture(&[OVAL, &other], 0, &[("with", "B")]);
        let pair = points(line(&s, "いちばん近い 2 点"));
        let got = (pair[0][0] - pair[1][0]).hypot(pair[0][1] - pair[1][1]);
        let (p, q) = (shape(3.0, 2.0, 0.0, 0.0), shape(a, b, x, y));
        let want = p.iter().flat_map(|p| q.iter().map(move |q| (p.0 - q.0).hypot(p.1 - q.1))).fold(f64::INFINITY, f64::min);
        assert!((got - want).abs() < 1e-4, "{got} {want}");
    }
}
