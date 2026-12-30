//! 式の族（文書 26 の SN10）: 区切りの左が方程式・不等式の集合 {y = ax ∣ a ∈ [1, 2]} は、全部の図形の和 {(x, y) ∣ ∃a ∈ [1, 2], y = ax}。
//! 答えは手計算: 点ごとの所属と、描いた形（面積・線の長さ・点）で見る。

#[path = "common/sets.rs"]
mod sets;

use sets::{openings, Sets, Shape};
use std::f64::consts::PI;

/// 平面の集合: 入る点・入らない点
#[track_caller]
fn plane(set: &str, yes: &[(f64, f64)], no: &[(f64, f64)]) {
    Sets::new().member(set, yes, no);
}

/// 描いた形がビットまで同じ（種類の文は、族の説明が付くので見ない）
#[track_caller]
fn bits(s: &Sets, a: &str, b: &str) {
    let of = |row: &str| Shape { kind: String::new(), ..s.shape(row) };
    let (p, q) = (of(a), of(b));
    assert!(p == q, "{a} と {b} の図が違う\n  {p:?}\n  {q:?}");
}

#[track_caller]
fn close(what: &str, got: f64, want: f64, rate: f64) {
    assert!((got - want).abs() <= rate * want.abs(), "{what}: {got} は {want} でない");
}

/// 傾きが 1 から 2 の直線: x ≥ 0 では x ≤ y ≤ 2x、x ≤ 0 では 2x ≤ y ≤ x
#[test]
fn lines_of_slope_one_to_two() {
    let set = "⦃y=a x∣a∈[1,2]⦄";
    plane(set, &[(1.0, 1.0), (1.0, 1.5), (1.0, 2.0), (-1.0, -1.5), (0.0, 0.0)], &[(1.0, 3.0), (0.0, 1.0), (1.0, 0.9), (-1.0, 1.0)]);
    let g = Sets::new().shape(set);
    // 箱 ±5 の第 1 象限で、y = x の上は 25/2、そのうち y = 2x の上の 25/4 を除く。点対称で 2 倍
    close("面積", g.area, 12.5, 0.01);
    close("縁", g.solid, 2.0 * 50f64.sqrt() + 2.0 * 31.25f64.sqrt(), 0.01);
    assert_eq!(g.dashed, 0.0, "{g:?}");
    assert!(g.kind.contains("a ∈ [1, 2] のすべての和"), "{}", g.kind);
}

/// |c| < 1 の平行な直線: 縁が破線の帯
#[test]
fn an_open_band() {
    let set = "⦃y=x+c∣abs(c)<1⦄";
    plane(set, &[(0.0, 0.0), (0.0, 0.9), (2.0, 1.1)], &[(0.0, 1.0), (0.0, -1.0), (2.0, 3.5)]);
    let g = Sets::new().shape(set);
    // 帯の面積は、箱から角の三角形 2 つ（直角をはさむ辺 9）を除いた 100 − 81。縁は長さ 9√2 の破線 2 本
    close("面積", g.area, 19.0, 0.01);
    close("破線", g.dashed, 18.0 * 2f64.sqrt(), 0.01);
    assert_eq!(g.solid, 0.0, "{g:?}");
}

/// 半径 1 から 2 の同心円: 輪
#[test]
fn a_ring_of_circles() {
    let set = "⦃x^2+y^2=r^2∣1<=r<=2⦄";
    plane(set, &[(1.0, 0.0), (0.0, -1.5), (2.0, 0.0), (1.0, 1.0)], &[(0.0, 0.0), (0.5, 0.5), (2.0, 1.0)]);
    let g = Sets::new().shape(set);
    close("面積", g.area, 3.0 * PI, 0.01);
    close("縁", g.solid, 6.0 * PI, 0.01);
    assert_eq!(g.dashed, 0.0);
}

/// 番号が有限個: 円 2 つ
#[test]
fn two_circles() {
    let set = "⦃(x-k)^2+y^2=1∣k∈⦃0,3⦄⦄";
    plane(set, &[(1.0, 0.0), (-1.0, 0.0), (3.0, 1.0), (4.0, 0.0)], &[(0.0, 0.0), (1.5, 0.0), (3.0, 0.0)]);
    let g = Sets::new().shape(set);
    close("長さ", g.solid, 4.0 * PI, 0.01);
    assert!(g.area == 0.0 && g.points.is_empty(), "{g:?}");
}

/// 単位円の接線の全部: 円の外側（縁は入る）
#[test]
fn tangent_lines_of_the_circle() {
    let set = "⦃x cos(a)+y sin(a)=1∣0<=a<2pi⦄";
    plane(set, &[(1.0, 0.0), (0.0, 1.0), (-1.0, 0.0), (0.0, -1.0), (3.0, 4.0), (-2.0, 1.0)], &[(0.0, 0.0), (0.5, 0.5), (0.0, -0.9)]);
    let g = Sets::new().shape(set);
    close("面積", g.area, 100.0 - PI, 0.01);
    close("縁", g.solid, 2.0 * PI, 0.01);
    assert_eq!(g.dashed, 0.0, "{g:?}");
}

/// 不等式の族: 半平面の和
#[test]
fn a_family_of_inequalities() {
    let set = "⦃y>=a x∣a∈⦃0,1⦄⦄";
    plane(set, &[(1.0, 0.0), (-1.0, -1.0), (-1.0, -0.5), (0.0, 0.0)], &[(1.0, -0.1), (-1.0, -1.1)]);
    Sets::new().same(set, "⦃(x,y)∣y>=0∨y>=x⦄");
}

/// 空の範囲は空の図（誤りにしない）
#[test]
fn an_empty_range() {
    for set in ["⦃y=a∣a∈∅⦄", "⦃y=a∣1<a<1⦄", "⦃y=a∣a∈(1,1)⦄"] {
        let g = Sets::new().shape(set);
        assert!(g.is_empty(), "{set}: {g:?}");
        plane(set, &[], &[(0.0, 0.0), (1.0, 1.0)]);
    }
}

/// 族の文字と同じ名前のスライダーがあっても、図は変わらない（D3）
#[test]
fn a_slider_of_the_same_name() {
    let s = Sets::new();
    for (set, name) in [("⦃y=a x∣a∈[1,2]⦄", "a"), ("⦃y=x+c∣abs(c)<1⦄", "c"), ("⦃x^2+y^2=r^2∣1<=r<=2⦄", "r"), ("⦃y=a∣a>=1⦄", "a"), ("⦃x cos(a)+y sin(a)=1∣0<=a<2pi⦄", "a")] {
        let plain = s.shape(set);
        for v in [0.0, 1.5, -3.0] {
            assert_eq!(plain, s.clone().slider(name, v).shape(set), "{set} と {name} = {v}");
        }
    }
    s.slider("a", 5.0).member("⦃y=a x∣a∈[1,2]⦄", &[(1.0, 1.5)], &[(1.0, 5.0)]);
}

/// 3D: 水平な平面の和は、厚さ 1 の板
#[test]
fn a_slab() {
    let s = Sets::new().solid();
    let set = "⦃z=c∣0<=c<=1⦄";
    s.member(set, &[(0.0, 0.0, 0.0), (3.0, -2.0, 0.5), (0.0, 0.0, 1.0)], &[(0.0, 0.0, 1.1), (0.0, 0.0, -0.1)]);
    // 3D の面は、同じ行を 2 回描いても座標のビットが変わるので、形で比べる
    s.same(set, "⦃(x,y,z)∣@exists(c) z=c∧0<=c<=1⦄");
    s.same(set, "⦃(x,y,z)∣0<=z<=1⦄");
    // 上と下の面
    close("面積", s.shape(set).area, 200.0, 0.01);
    // z の無い族も、3D 表示では空間の図形（平面 y = ax の和）
    s.same("⦃y=a x∣a∈[1,2]⦄", "⦃(x,y,z)∣@exists(a∈[1,2]) y=a x⦄");
}

/// 点の所属の行。2 つ組の点は、3D 表示でも平面の族として見る
#[test]
fn membership_rows() {
    for s in [Sets::new(), Sets::new().solid()] {
        let kind = s.read("(1,3/2)∈⦃y=a x∣a∈[1,2]⦄").unwrap();
        assert!(kind.contains("成り立つ（真）"), "{kind}");
        let kind = s.read("(1,3)∉⦃y=a x∣a∈[1,2]⦄").unwrap();
        assert!(kind.contains("成り立つ（真）"), "{kind}");
    }
}

/// ∃ で書いた行とビットまで同じ
#[test]
fn the_same_as_exists() {
    let s = Sets::new();
    for (set, exists) in [
        ("⦃y=a x∣a∈[1,2]⦄", "⦃(x,y)∣@exists(a∈[1,2]) y=a x⦄"),
        ("⦃y=x+c∣abs(c)<1⦄", "⦃(x,y)∣@exists(c) (y=x+c∧abs(c)<1)⦄"),
        ("⦃x^2+y^2=r^2∣1<=r<=2⦄", "⦃(x,y)∣@exists(r) (x^2+y^2=r^2∧1<=r<=2)⦄"),
        ("⦃(x-k)^2+y^2=1∣k∈⦃0,3⦄⦄", "⦃(x,y)∣@exists(k∈⦃0,3⦄) (x-k)^2+y^2=1⦄"),
        ("⦃y>=a x∣a∈⦃0,1⦄⦄", "⦃(x,y)∣@exists(a∈⦃0,1⦄) y>=a x⦄"),
        ("⦃x cos(a)+y sin(a)=1∣0<=a<2pi⦄", "⦃(x,y)∣@exists(a) (x cos(a)+y sin(a)=1∧0<=a<2pi)⦄"),
        ("⦃x=a+b∣a∈[0,1],b∈[0,1]⦄", "⦃(x,y)∣@exists(a∈[0,1]) @exists(b∈[0,1]) x=a+b⦄"),
    ] {
        bits(&s, set, exists);
    }
}

/// 文字の名前を替えても同じ（座標・虚数単位・媒介変数と紛れる名前も）
#[test]
fn names_do_not_matter() {
    let s = Sets::new();
    let names = ["a", "t", "s", "k", "i", "u", "c", "theta"];
    s.names("⦃y=$ x∣$∈[1,2]⦄", &names);
    s.names("⦃y=x+$∣abs($)<1⦄", &names);
    s.names("⦃x^2+y^2=$^2∣1<=$<=2⦄", &names);
    s.names("⦃(x-$)^2+y^2=1∣$∈⦃0,3⦄⦄", &names);
    s.names("⦃y>=$ x∣$∈⦃0,1⦄⦄", &names);
}

/// 条件の書き方・並びを替えても同じ
#[test]
fn the_order_of_conditions() {
    let s = Sets::new();
    for other in ["⦃a x=y∣a∈[1,2]⦄", "⦃y=a x∣1<=a<=2⦄", "⦃y=a x∣1<=a,a<=2⦄", "⦃y=a x∣a<=2∧a>=1⦄", "⦃y=a x∣abs(a-3/2)<=1/2,a∈[1,2]⦄"] {
        s.same("⦃y=a x∣a∈[1,2]⦄", other);
    }
    bits(&s, "⦃y=a x+b∣a∈⦃0,1⦄,b∈[0,1]⦄", "⦃y=a x+b∣b∈[0,1],a∈⦃0,1⦄⦄");
    s.same("⦃y=a x,y<=2∣a∈[1,2]⦄", "⦃y=a x∣a∈[1,2],y<=2⦄");
}

/// 範囲の端を開くと、縁がその側だけ破線になる（塗り・縁の長さの和は同じ）
#[test]
fn open_ends_dash_their_edge() {
    let s = Sets::new();
    for (range, lo_open, hi_open) in openings("0", "1") {
        let g = s.shape(&format!("⦃y=c∣c∈{range}⦄"));
        close("面積", g.area, 10.0, 0.01);
        let open = lo_open as usize + hi_open as usize;
        assert!((g.dashed - 10.0 * open as f64).abs() < 0.05 && (g.solid - 10.0 * (2 - open) as f64).abs() < 0.05, "{range}: {g:?}");
        s.same_at(&format!("⦃y=c∣c∈{range}⦄"), &format!("⦃(x,y)∣y∈{range}⦄"), &[(0.0, 0.0), (2.0, 0.5), (0.0, 1.0), (0.0, 1.5)]);
    }
}

/// 陰関数の細かさによらない
#[test]
fn fineness_does_not_matter() {
    let s = Sets::new();
    s.steady("⦃x^2+y^2=r^2∣1<=r<=2⦄");
    s.steady("⦃(x-k)^2+y^2=1∣k∈⦃0,3⦄⦄");
    s.steady("⦃y=c∣c∈⦃-1,0,2⦄⦄");
    s.steady("⦃y=x+c∣abs(c)<1⦄");
}

// ---- 節に無い例 ----

/// 範囲が 2 つの文字
#[test]
fn two_letters() {
    // y = ax + b の 0 ≤ a ≤ 1, 0 ≤ b ≤ 1: x ≥ 0 で 0 ≤ y ≤ x + 1、x ≤ 0 で x ≤ y ≤ 1
    let set = "⦃y=a x+b∣0<=a<=1,0<=b<=1⦄";
    plane(set, &[(0.0, 0.0), (0.0, 1.0), (2.0, 3.0), (2.0, 0.0), (-2.0, -2.0), (-2.0, 1.0)], &[(0.0, 1.1), (2.0, 3.1), (2.0, -0.1), (-2.0, 1.1), (-2.0, -2.1)]);
    // 並びの略記 a, b ∈ [0, 1]
    Sets::new().same(set, "⦃y=a x+b∣a,b∈[0,1]⦄");
    // 2 つ目の範囲が 1 つ目の文字による: 0 ≤ b ≤ a ≤ 1 の y = b は 0 ≤ y ≤ 1
    Sets::new().same_at("⦃x=a,y=b∣a∈[0,1],b∈[0,a]⦄", "⦃(x,y)∣0<=y<=x<=1⦄", &[(0.0, 0.0), (1.0, 1.0), (0.5, 0.2), (0.2, 0.5), (1.5, 0.0)]);
    Sets::new().same_at("⦃x=a,y=b∣b∈[0,a],a∈[0,1]⦄", "⦃(x,y)∣0<=y<=x<=1⦄", &[(0.0, 0.0), (1.0, 1.0), (0.5, 0.2), (0.2, 0.5), (1.5, 0.0)]);
}

/// 範囲の端がスライダー: 動かすと族が変わる。条件だけに出るスライダーは、族の文字にしない
#[test]
fn the_end_is_a_slider() {
    for b in [2.0, 3.0] {
        let s = Sets::new().slider("b", b);
        for set in ["⦃y=a x∣a∈[1,b]⦄", "⦃y=a x∣1<=a<=b⦄", "⦃y=a x∣1<=a<=b,b>0⦄"] {
            s.member(set, &[(1.0, 1.0), (1.0, b)], &[(1.0, b + 0.1), (1.0, 0.9)]);
            s.same(set, &format!("⦃y=a x∣a∈[1,{b}]⦄"));
        }
    }
    let used = |row: &str| Sets::new().slider("b", 2.0).slider("a", 0.0).mesh(row).used_params();
    assert_eq!(used("⦃y=a x∣a∈[1,b]⦄"), "b", "使ったスライダーは b だけ");
}

/// 円の族の包む形: 中心 (k, 0) が線分を動く円板の和
#[test]
fn an_envelope_of_disks() {
    let set = "⦃(x-c)^2+y^2<=1∣c∈[-2,2]⦄";
    plane(set, &[(3.0, 0.0), (0.0, 1.0), (-2.0, -1.0), (2.5, 0.8)], &[(3.0, 0.5), (0.0, 1.1), (-3.1, 0.0)]);
    let g = Sets::new().shape(set);
    close("面積", g.area, 8.0 + PI, 0.01);
    close("縁", g.solid, 8.0 + 2.0 * PI, 0.01);
    // 端が両方の軸の上を動く線分（切片の和が 1）: 包む形は √x + √y = 1 で、面積 1/6
    let segments = "⦃x/a+y/(1-a)=1,x>=0,y>=0∣0<a<1⦄";
    plane(segments, &[(0.25, 0.25), (0.5, 0.0), (0.0, 0.9), (0.1, 0.1)], &[(0.3, 0.3), (1.0, 0.0), (0.0, 0.0), (-0.1, 0.1)]);
    close("面積", Sets::new().half(1.0).shape(segments).area, 1.0 / 6.0, 0.02);
    // 放物線の族 y = 2cx − c²（放物線 y = x² の接線の全部）は y ≤ x²
    plane("⦃y=2c x-c^2∣c∈ℝ⦄", &[(0.0, 0.0), (1.0, 1.0), (1.0, -3.0), (-2.0, 4.0)], &[(0.0, 0.1), (1.0, 1.1)]);
}

/// 等式が文字について解けない族: 行の先頭の ∃ と同じ道（文字を範囲で重ねる）で描く
#[test]
fn equations_that_cannot_be_solved() {
    let s = Sets::new();
    let tangents = "⦃x cos(a)+y sin(a)=1∣a∈[0,2pi]⦄";
    bits(&s, tangents, "@exists(a,0,2pi) x cos(a)+y sin(a)=1");
    // 画面の文（括弧の無い引数・2 pi）と、名前の定義の行・名前だけの行
    let screen = "⦃x cos a+y sin a=1∣0<=a<=2 pi⦄";
    bits(&s, tangents, screen);
    assert!(s.read(screen).unwrap().contains("0 ≤ a ≤ 2π のすべての和"));
    let named = Sets::new().def(&format!("F={screen}"));
    bits(&named, "F", screen);
    bits(&named, &format!("F={screen}"), screen);
    // 範囲が 2 つに分かれても
    let g = s.shape("⦃x cos(a)+y sin(a)=1∣a∈[0,pi]∪[pi,2pi]⦄");
    close("面積", g.area, 100.0 - PI, 0.01);
    // 範囲が 1 点
    let g = s.shape("⦃x cos(a)+y sin(a)=1∣a∈[0,0]⦄");
    assert!(g.ends.len() == 2 && g.ends.iter().all(|p| (p[0] - 1.0).abs() < 1e-6), "直線 x = 1: {g:?}");
    // 正弦の束 y = sin(ax) は、x = 1 で sin 1 から 1 まで（π/2 が範囲に入る）
    plane("⦃y=sin(a x)∣a∈[1,2]⦄", &[(1.0, 0.9), (1.0, 1.0), (0.0, 0.0)], &[(1.0, 0.8), (1.0, 1.1), (0.0, 0.1)]);
    assert!(s.shape("⦃y=sin(a x)∣a∈[1,2]⦄").area > 5.0);
}

/// 外の ⋃ の番号を範囲に使う族
#[test]
fn families_under_a_big_union() {
    // 0 ≤ y − x ≤ 1 と 2 ≤ y − x ≤ 3 の帯
    Sets::new().same("@bigcup(n;n∈⦃0,2⦄) ⦃y=x+c∣n<=c<=n+1⦄", "⦃(x,y)∣0<=y-x<=1∨2<=y-x<=3⦄");
}

/// 整数の番号・x の条件つき
#[test]
fn integers_and_coordinate_conditions() {
    let s = Sets::new();
    let g = s.shape("⦃y=n∣n∈ℤ,0<=n<=3⦄");
    assert!(g.ends.len() == 8 && g.dashed + g.area == 0.0, "直線 4 本: {g:?}");
    s.same("⦃y=n∣n∈ℤ,0<=n<=3⦄", "⦃(x,y)∣y∈⦃0,1,2,3⦄⦄");
    // x ≥ 0 は座標の条件（族の文字ではない）
    let set = "⦃y=a x∣a∈[1,2],x>=0⦄";
    plane(set, &[(1.0, 1.5), (0.0, 0.0)], &[(-1.0, -1.5)]);
    close("面積", Sets::new().shape(set).area, 6.25, 0.01);
    // ≠ の族: y ≠ c（c ∈ {0}）は平面から直線を除いたもの
    plane("⦃y≠c∣c∈⦃0⦄⦄", &[(0.0, 1.0)], &[(0.0, 0.0)]);
}

/// 名前の定義・集合の演算・∈ の右の族
#[test]
fn families_inside_other_sets() {
    let s = Sets::new().def("F=⦃y=a x∣a∈[1,2]⦄");
    s.member("F", &[(1.0, 1.5)], &[(1.0, 3.0)]);
    bits(&s, "F", "⦃y=a x∣a∈[1,2]⦄");
    s.same("F∩⦃(x,y)∣x>=0⦄", "⦃(x,y)∣x>=0∧x<=y<=2x⦄");
    s.same("⦃y=a x∣a∈[1,2]⦄∩⦃(x,y)∣x>=0⦄", "⦃(x,y)∣x>=0∧x<=y<=2x⦄");
    let kind = s.read("F=⦃y=a x∣a∈[1,2]⦄").unwrap();
    assert!(kind.contains("a ∈ [1, 2] のすべての和"), "{kind}");
}

/// 範囲を書いていない文字は、書き方を伝える誤り
#[test]
fn a_letter_without_a_range() {
    let s = Sets::new();
    for row in ["⦃y=a x∣x>=0⦄", "⦃y=a x∣a≠x⦄"] {
        let e = s.error(row);
        assert!(e.contains("∣ a ∈ [0, 1]}") && e.contains("範囲を書いてください"), "{row}: {e}");
    }
    // スライダーがあっても、族の文字が 1 つも無ければ同じ
    assert!(s.clone().slider("a", 1.0).error("⦃y=a x∣x>=0⦄").contains("範囲を書いてください"));
    // 一部の文字だけに範囲が無い
    let e = s.error("⦃y=a x+b∣a∈[0,1]⦄");
    assert!(e.contains('b'), "{e}");
    // 条件だけの波括弧は族でなく、条件を満たす点の集合
    for (row, points) in [("⦃y=x⦄", "点 (x, y) の全体"), ("⦃0<x<1⦄", "実数 x の全体")] {
        let k = s.mesh(row).kind();
        assert!(k.contains(points) && !k.contains("範囲を"), "{row}: {k}");
    }
}

/// 普通の集合の行は変わらない（族の説明も付かない）
#[test]
fn other_sets_are_not_families() {
    let s = Sets::new();
    for row in ["⦃(x,y)∣x^2+y^2<1⦄", "⦃(t,t^2)∣0<=t<=1⦄", "⦃x∣0<x<1⦄", "⦃x∣x∈ℤ⦄", "⦃(x,y)∣@exists(a∈[1,2]) y=a x⦄"] {
        let kind = s.read(row).unwrap();
        assert!(!kind.contains("すべての和"), "{row}: {kind}");
    }
}
