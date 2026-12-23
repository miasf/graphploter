//! 2 つの量の点の図の見方と、ばらつく曲線の分位の帯（文書 30 の DF2）のテスト。中身は `core/src/views/joint.rs`・`bands.rs`、
//! マス目の芯のテストは `core/fieldnum/src/bins.rs`。答えは手で求めたもの（乱数は種を決めてある）。
//! 流すのは `cd core && cargo nextest run --cargo-profile fasttest -E 'binary(view_joint)' < /dev/null`
#[path = "common/view.rs"]
mod view;

use graph_core::scene::{Layer, Part, Role, Scene, Target, Write};
use view::{points, Sheet};

#[track_caller]
fn near(a: f64, b: f64, by: f64) {
    assert!((a - b).abs() <= by, "{a} と {b}");
}

fn notes(s: &Scene) -> String {
    s.notes.join("\n")
}

#[track_caller]
fn says(s: &Scene, text: &str) {
    assert!(notes(s).contains(text), "「{text}」が無い:\n{}", notes(s));
}

#[track_caller]
fn named<'a>(s: &'a Scene, name: &str) -> &'a Layer {
    let all = || s.lines.iter().chain(&s.points).chain(&s.fills);
    all().find(|l| l.name == name).unwrap_or_else(|| panic!("層 {name} が無い: {:?}", all().map(|l| &l.name).collect::<Vec<_>>()))
}

/// 層の有限の点の、座標 k の最小と最大
fn span(l: &Layer, k: usize) -> (f64, f64) {
    points(l).iter().map(|p| p[k]).filter(|v| v.is_finite()).fold((f64::INFINITY, f64::NEG_INFINITY), |(a, b), v| (a.min(v), b.max(v)))
}

/// マスの札（個数）を、マスの真ん中の点と
fn cells(l: &Layer) -> Vec<([f64; 2], String)> {
    let p = points(l);
    let ends: Vec<usize> = l.pieces.iter().skip(1).map(|&k| k as usize).chain([p.len()]).collect();
    l.pieces
        .iter()
        .zip(ends)
        .zip(&l.tags)
        .map(|((&a, b), t)| {
            let part = Layer::new(Role::Main, &p[a as usize..b]);
            let mid = |k: usize| 0.5 * (span(&part, k).0 + span(&part, k).1);
            ([mid(0), mid(1)], t.split(' ').next().unwrap_or("").to_string())
        })
        .collect()
}

/// 4 点の並び。横 0・1・1・3、縦 0・0・1・2
const FOUR: &str = "P=[(0,0),(1,0),(1,1),(3,2)]";

// ---------------------------------------------------------------------------
// 周りの分布
// ---------------------------------------------------------------------------

/// 棒の高さと置き場所: 点の上（横の値）と右（縦の値）
#[test]
fn sides_of_four_points() {
    let s = Sheet::new(&[FOUR]).set("jointSides", "bars").set("width", 1).over(0);
    // 横の値の棒: [0, 1) に 1 個、[1, 2) に 2 個、[3, 4) に 1 個。いちばん高い棒（密度 1/2）を、縦の広がり 2 の 0.2 倍にする
    let up = named(&s, "横の値 の分布");
    let (base, top) = (2.0 + 0.12, 2.0 + 0.12 + 0.4);
    near(span(up, 1).0, base, 1e-12);
    near(span(up, 1).1, top, 1e-12);
    assert_eq!(span(up, 0), (0.0, 4.0));
    let height = |x: f64| points(up).iter().filter(|p| p[0] == x).map(|p| p[1]).fold(0.0, f64::max);
    near(height(0.0), base + 0.2, 1e-12);
    near(height(2.0), top, 1e-12);
    near(height(4.0), base + 0.2, 1e-12);
    // 縦の値: [0, 1) に 2 個、[1, 2)・[2, 3) に 1 個ずつ。横の広がり 3
    let right = named(&s, "縦の値 の分布");
    near(span(right, 0).0, 3.0 + 0.18, 1e-12);
    near(span(right, 0).1, 3.0 + 0.18 + 0.6, 1e-12);
    assert_eq!(span(right, 1), (0.0, 3.0));
    says(&s, "データ 4 個");
    says(&s, "棒の幅 1 と 1");
}

/// 入れなければ、今までの絵のまま
#[test]
fn nothing_changes_without_the_switch() {
    let rows = ["X,W∼N(0,1)", "(X,W)", "y=X x"];
    let s = Sheet::new(&rows);
    let plain = s.scene(1);
    assert_eq!((plain.points.len(), plain.fills.len()), (1, 2));
    assert!(plain.handles.is_empty());
    assert!(s.over(2).fills.is_empty() && s.over(2).lines.is_empty());
    // 分布の見せ方（箱ひげなど）を選んだ行は、点の図でない
    let boxed = s.clone().set("show", "box").set("jointTiles", "hex").scene(1);
    assert!(boxed.points.iter().chain(&boxed.fills).all(|l| l.name != "マスの個数"));
    // 点の図でない行には何もしない
    let one = Sheet::new(&["X∼N(0,1)", "y=x^(2)"]).set("jointSides", "bars").set("jointPick", "x");
    assert!(one.scene(0).handles.is_empty());
    assert!(one.read(1).unwrap().over.is_none());
}

/// 乱数の組: 下と左の縁の棒の代わりに、上と右。▶ と一緒に増える
#[test]
fn sides_grow_with_the_sample() {
    for style in ["bars", "smooth"] {
        let s = Sheet::new(&["X,W∼N(0,1)", "(X,W)"]).set("jointSides", style).scene(1);
        let (up, right) = (named(&s, "X の分布"), named(&s, "W の分布"));
        let dots = named(&s, "標本");
        assert!(span(up, 1).0 > span(dots, 1).1 && span(right, 0).0 > span(dots, 0).1);
        assert!(!s.fills.iter().any(|l| l.name == "横の成分"));
        let f = s.frames.as_ref().expect("▶");
        // 点・塗り 2 つ・線 2 つ
        assert_eq!(f.tracks.len(), 5, "{style}");
        // 全部の標本のコマは、止まっている絵と同じ
        for t in &f.tracks {
            let Target::Lines(k) = t.target else { continue };
            let n = s.lines[k].points.len();
            let last = &t.data[t.data.len() - n..];
            assert!(last.iter().zip(&s.lines[k].points).all(|(a, b)| a.is_nan() && b.is_nan() || (a - b).abs() < 1e-9), "{style}");
        }
    }
}

/// 滑らかな密度のいちばん高い所は、山が 1 つの分布の真ん中
#[test]
fn smooth_side_peaks_at_the_middle() {
    let s = Sheet::new(&["X∼N(3,1)", "W∼N(-2,1)", "(X,W)"]).set("jointSides", "smooth").set("n", 4000).scene(2);
    let up = points(named(&s, "X の分布"));
    let peak = up.iter().filter(|p| p[1].is_finite()).max_by(|a, b| a[1].total_cmp(&b[1])).unwrap()[0];
    near(peak, 3.0, 0.4);
    let right = points(named(&s, "W の分布"));
    let peak = right.iter().filter(|p| p[0].is_finite()).max_by(|a, b| a[0].total_cmp(&b[0])).unwrap()[1];
    near(peak, -2.0, 0.4);
}

/// 点の外側が画面に入らないほど拡大していれば、画面の端に置く
#[test]
fn sides_stay_in_the_window() {
    let mut sheet = Sheet::new(&["P=[(0,0),(100,100),(50,20)]"]).set("jointSides", "bars");
    sheet.view = [0.0, 10.0, 0.0, 10.0, -1.0, 1.0];
    let s = sheet.over(0);
    let (lo, hi) = span(named(&s, "横の値 の分布"), 1);
    assert!(lo >= 7.8 && hi <= 10.0, "{lo} {hi}");
}

// ---------------------------------------------------------------------------
// データの組・相手の書き方
// ---------------------------------------------------------------------------

/// 個数の同じ並び 2 つは、同じ番号どうしの点（入れるまでは、全部の組み合わせの 9 点のまま）
#[test]
fn two_lists_become_points() {
    let rows = ["L=[1,2,3]", "M=[2,4,7]", "(L,M)", "K=[1,2]", "(L,K)", "X∼N(0,1)", "(X,L)"];
    let s = Sheet::new(&rows);
    assert_eq!(s.kind(2), "点 × 9");
    let on = s.clone().set("jointSides", "bars");
    let got = on.over(2);
    assert!(on.kind(2).starts_with("点 × 3"), "{}", on.kind(2));
    // 横が 2〜3 の点は (2, 4)・(3, 7)
    says(&s.clone().set("jointPick", "x").set("jointFrom", 2).set("jointTo", 3).over(2), "2 個（66.67 %）。その中の M は、平均 5.5");
    // 小さな数・負の数・1 個だけの並び
    let odd = Sheet::new(&["L=[-0.5,0.0000001]", "M=[-3,2]", "(L,M)", "A=[4]", "(A,A)"]).set("jointTiles", "square");
    assert!(odd.kind(2).starts_with("点 × 2"), "{}", odd.kind(2));
    says(&got, "L と M の、同じ番号");
    let e = on.error(4);
    assert!(e.contains("L は 3 個") && e.contains("K は 2 個"), "{e}");
    // 乱数とデータは番号で組にできない（今までどおり誤り）
    assert!(on.read(6).is_err());
}

/// 点の集合（新しく打った行の形も）・名前だけの行・組で作った量・点の有限集合からの乱数
#[test]
fn many_ways_to_write_points() {
    let tiles = |rows: &[&str], k: usize| {
        let s = Sheet::new(rows).set("jointTiles", "square").set("jointTile", 1);
        let look = s.read(k).unwrap_or_else(|e| panic!("{}: {e}", rows[k]));
        let scene = look.over.or(match look.plot {
            graph_core::equation::Plot::Scene(s) => Some(*s),
            _ => None,
        });
        let mut c: Vec<String> = cells(named(&scene.expect("絵"), "マスの個数")).into_iter().map(|c| c.1).collect();
        c.sort();
        c
    };
    assert_eq!(tiles(&["P=((0,0),(0,0),(2,1))"], 0), ["1", "2"]);
    assert_eq!(tiles(&["⦃(1,2),(3,4)⦄"], 0), ["1", "1"]);
    assert_eq!(tiles(&["⦃(k,k^(2))∣k∈ℤ∧0<=k∧k<=3⦄"], 0), ["1", "1", "1", "1"]);
    assert_eq!(tiles(&["⦃(k,k^(2))∣k∈⦃1,2,3⦄⦄"], 0), ["1", "1", "1"]);
    assert_eq!(tiles(&["Q=⦃(1,2),(3,4),(5,6)⦄"], 0), ["1", "1", "1"]);
    assert_eq!(tiles(&["Q=(⦃(1,2),(3,4),(5,6)⦄)"], 0), ["1", "1", "1"]);
    // 等しい確率の 2 点を 1,000 回: 2 マスで合計 1,000 個
    let two = tiles(&["D∼((0,0),(5,1))"], 0);
    assert_eq!(two.iter().map(|t| t.parse::<u32>().unwrap()).sum::<u32>(), 1000);
    assert_eq!(two.len(), 2);
    let z = tiles(&["X∼(0,1)", "Z=(X,X)"], 1);
    assert_eq!(z.len(), 2);
    // 数の並び（点でない）には何もしない
    assert!(Sheet::new(&["L=[1,2,3]"]).set("jointTiles", "hex").scene(0).fills.is_empty());
}

// ---------------------------------------------------------------------------
// マス目
// ---------------------------------------------------------------------------

/// 四角のマスの個数（左と下の端を含み、右と上の端を含まない）と、色の目盛り
#[test]
fn square_counts() {
    let row = "P=[(0.5,0.5),(1.5,0.2),(1.1,0.9),(1,0),(2,0.5),(-0.5,3)]";
    let s = Sheet::new(&[row]).set("jointTiles", "square").set("jointTile", 1).set("jointTileTall", 1).over(0);
    let l = named(&s, "マスの個数");
    let mut got = cells(l);
    got.sort_by(|a, b| a.0[0].total_cmp(&b.0[0]));
    let want = [([-0.5, 3.5], "1"), ([0.5, 0.5], "1"), ([1.5, 0.5], "3"), ([2.5, 0.5], "1")];
    assert_eq!(got.len(), want.len());
    for (g, w) in got.iter().zip(want) {
        assert!((g.0[0] - w.0[0]).abs() < 1e-12 && (g.0[1] - w.0[1]).abs() < 1e-12 && g.1 == w.1, "{g:?} {w:?}");
    }
    assert_eq!(l.range, Some((0.0, 3.0)));
    assert_eq!(l.values.iter().copied().fold(0.0, f32::max), 3.0);
    says(&s, "点のあるマスは 4 個、いちばん多いマスは 3 個 = 50 %");
    says(&s, "濃い紫が 0 個、黄が 3 個（いちばん多いマス）");
    // 目盛りの上の端を決める
    let s = Sheet::new(&[row]).set("jointTiles", "square").set("jointTile", 1).set("jointTop", 2).over(0);
    assert_eq!(named(&s, "マスの個数").range, Some((0.0, 2.0)));
    says(&s, "2 個を超えるマス 1 個も同じ黄");
}

/// 六角のマス: 幅 1 の正六角形。中心は (i, 0) と、半分ずれた (i + 1/2, √3/2)
#[test]
fn hex_counts() {
    let s = Sheet::new(&["P=[(0,0),(0.2,0.1),(1,0),(0.5,0.9),(0.4,0.8)]"]).set("jointTiles", "hex").set("jointTile", 1).over(0);
    let mut got = cells(named(&s, "マスの個数"));
    got.sort_by(|a, b| a.0[0].total_cmp(&b.0[0]));
    let up = 3f64.sqrt() / 2.0;
    let want = [([0.0, 0.0], "2"), ([0.5, up], "2"), ([1.0, 0.0], "1")];
    assert_eq!(got.len(), 3, "{got:?}");
    for (g, w) in got.iter().zip(want) {
        assert!((g.0[0] - w.0[0]).abs() < 1e-12 && (g.0[1] - w.0[1]).abs() < 1e-12 && g.1 == w.1, "{g:?} {w:?}");
    }
    says(&s, "六角のマス（横 1・縦 1.1547）");
}

/// 整数の値は、整数がマスの真ん中。さいころ 2 個の 36 通り
#[test]
fn dice_fill_36_cells() {
    let s = Sheet::new(&["X,W∼(1,2,3,4,5,6)", "(X,W)"]).set("jointTiles", "square").scene(1);
    let got = cells(named(&s, "マスの個数"));
    assert_eq!(got.len(), 36);
    assert!(got.iter().all(|c| c.0.iter().all(|v| (v - v.round()).abs() < 1e-12)));
    assert_eq!(got.iter().map(|c| c.1.parse::<u32>().unwrap()).sum::<u32>(), 1000);
    // 点は隠れ、⚙ で出せる
    assert!(s.points.is_empty());
    let shown = Sheet::new(&["X,W∼(1,2,3,4,5,6)", "(X,W)"]).set("jointTiles", "square").set("jointDots", true).scene(1);
    assert_eq!(named(&shown, "標本").len(), 1000);
    // ▶ のコマの値は、初めの N 個の数: 初めのコマ（1 個）の合計は 1
    let f = s.frames.as_ref().unwrap();
    let t = f.tracks.iter().find(|t| t.part == Part::Values).unwrap();
    let n = t.data.len() / f.times.len();
    assert_eq!(f.times[0], 1.0);
    near(t.data[..n].iter().sum::<f64>(), 6.0, 0.0);
    near(t.data[t.data.len() - n..].iter().sum::<f64>(), 6000.0, 0.0);
}

/// どの点も同じ所・1 点だけでも描ける
#[test]
fn degenerate_points() {
    for row in ["P=[(2,3),(2,3),(2,3)]", "P=[(2,3)]", "P=[(0,1),(0,2),(0,5)]"] {
        for (key, value) in [("jointTiles", "square"), ("jointTiles", "hex"), ("jointSides", "bars"), ("jointSides", "smooth"), ("jointPick", "x"), ("jointPick", "y")] {
            let l = Sheet::new(&[row]).set(key, value).read(0).unwrap_or_else(|e| panic!("{row} {key}={value}: {e}"));
            if let Some(s) = l.over {
                assert!(!notes(&s).contains("NaN"), "{row} {key}={value}: {}", notes(&s));
                assert!(s.fills.iter().chain(&s.lines).chain(&s.points).all(|l| l.points.iter().all(|v| !v.is_infinite())), "{row} {key}={value}");
            }
        }
    }
}

// ---------------------------------------------------------------------------
// 範囲を選ぶ
// ---------------------------------------------------------------------------

/// 端を含む範囲と、その中の平均
#[test]
fn chosen_mean_by_hand() {
    let mut sheet = Sheet::new(&["P=[(0,1),(1,3),(2,5),(3,9),(4,2)]"]);
    sheet.view = [-20.0, 20.0, -20.0, 20.0, -1.0, 1.0];
    let pick = |axis: &str, a: f64, b: f64| sheet.clone().set("jointPick", axis).set("jointFrom", a).set("jointTo", b).over(0);
    // 横が 1〜3 の点は 3・5・9: 平均 17/3、分散 (9 + 25 + 81)/3 − (17/3)² = 56/9
    let s = pick("x", 1.0, 3.0);
    says(&s, "横の値 が 1 以上 3 以下の点だけ: 3 個（60 %）。その中の 縦の値 は、平均 5.66667、標準偏差 2.49444");
    says(&s, "全部の点では、縦の値 の平均 4、");
    assert_eq!(points(named(&s, "選んだ点")), [[1.0, 3.0, 0.0], [2.0, 5.0, 0.0], [3.0, 9.0, 0.0]]);
    near(span(named(&s, "選んだ点の 縦の値 の平均"), 1).0, 17.0 / 3.0, 1e-12);
    assert!(span(named(&s, "選んだ点だけの 縦の値"), 0).0 > 4.0);
    // 逆に書いた端・端が同じ
    assert_eq!(notes(&pick("x", 3.0, 1.0)), notes(&s));
    says(&pick("x", 2.0, 2.0), "1 個（20 %）。その中の 縦の値 は、平均 5、標準偏差 0");
    // 縦の範囲 2〜3 の点は (1, 3)・(4, 2): 横の平均 2.5。分布は上に
    let s = pick("y", 2.0, 3.0);
    says(&s, "2 個（40 %）。その中の 横の値 は、平均 2.5、標準偏差 1.5");
    assert!(span(named(&s, "選んだ点だけの 横の値"), 1).0 > 9.0);
}

/// 選んだ点が 0 個
#[test]
fn nothing_chosen() {
    let s = Sheet::new(&[FOUR]).set("jointPick", "x").set("jointFrom", 1.5).set("jointTo", 2.5).over(0);
    says(&s, "横の値 が 1.5 以上 2.5 以下の点は 0 個");
    says(&s, "平均も分布も決まりません");
    assert!(!notes(&s).contains("NaN"));
    assert!(s.fills.iter().chain(&s.lines).all(|l| !l.name.starts_with("選んだ点")));
    // 全部の点の分布は残り、端はつまめる
    named(&s, "縦の値 の分布");
    assert_eq!(ends(&s).len(), 2);
    let s = Sheet::new(&["X,W∼N(0,1)", "(X,W)"]).set("jointPick", "y").set("jointFrom", 50).set("jointTo", 60).scene(1);
    says(&s, "標本の数を増やす");
}

/// つまむ帯の端（点の並びの行には、点そのもののつまみもある）
fn ends(s: &Scene) -> Vec<(f64, [Write; 3])> {
    let setting = |w: &Write| matches!(w, Write::Setting(_));
    s.handles.iter().filter(|h| h.write.iter().any(setting)).map(|h| (h.at[1], h.write.clone())).collect()
}

/// つまむ端は ⚙ の値に書き戻す
#[test]
fn handles_write_the_ends() {
    let s = Sheet::new(&[FOUR]).set("jointPick", "y").set("jointFrom", 0.5).set("jointTo", 1.5).over(0);
    let w = ends(&s);
    assert_eq!(w[0], (0.5, [Write::None, Write::Setting("jointFrom".into()), Write::None]));
    assert_eq!(w[1], (1.5, [Write::None, Write::Setting("jointTo".into()), Write::None]));
    // はじめの範囲にも点がある（点が 2 つだけでも）
    let two = Sheet::new(&["P=[(1,2),(2,4)]"]).set("jointPick", "x").over(0);
    assert!(!named(&two, "選んだ点").is_empty());
    let s = Sheet::new(&["X,W∼N(0,1)", "(X,W)"]).set("jointPick", "x").scene(1);
    assert!(named(&s, "選んだ点").len() > 100);
}

/// 条件つきの分布: Y = X + W なら、X = c の近くで Y の平均は c、標準偏差は 1（全部では √2）。独立なら変わらない
#[test]
fn conditional_distributions() {
    let rows = ["X,W∼N(0,1)", "Y=X+W", "(X,Y)", "(X,W)"];
    let mean = |k: usize| {
        let s = Sheet::new(&rows).set("jointPick", "x").set("jointFrom", 0.95).set("jointTo", 1.05).set("n", 20000).scene(k);
        let l = s.lines.iter().find(|l| l.role == Role::Result).unwrap();
        span(l, 1).0
    };
    near(mean(2), 1.0, 0.11);
    near(mean(3), 0.0, 0.11);
    // 選んだ数は、ほかの行の P(0.95 ≤ X ≤ 1.05) = 0.0242 とほぼ同じ
    let s = Sheet::new(&rows).set("jointPick", "x").set("jointFrom", 0.95).set("jointTo", 1.05).set("n", 20000).scene(2);
    let share = named(&s, "選んだ点").len() as f64 / 20000.0;
    near(share, 0.0242, 0.004);
    // さいころの 1 個目が 6 のとき、和は 7〜12
    let s = Sheet::new(&["A,B∼(1,2,3,4,5,6)", "(A,A+B)"]).set("jointPick", "x").set("jointFrom", 6).set("jointTo", 6).scene(1);
    assert_eq!(span(named(&s, "選んだ点"), 1), (7.0, 12.0));
    // 分布は、その値になる割合の棒（合計 1）のまま
    assert_eq!(span(named(&s, "選んだ点だけの A+B"), 1), (7.0, 12.0));
}

/// ▶ の途中のコマは、初めの N 個のうちの選んだ点。0 個のコマには分布を描かない
#[test]
fn chosen_points_grow() {
    let s = Sheet::new(&["X,W∼N(0,1)", "(X,W)"]).set("jointPick", "x").set("jointFrom", 1).set("jointTo", 2).scene(1);
    let all = points(named(&s, "標本"));
    let k = s.points.iter().position(|l| l.name == "選んだ点").unwrap();
    let f = s.frames.as_ref().unwrap();
    let t = f.tracks.iter().find(|t| t.target == Target::Points(k)).unwrap();
    for (n, c) in f.times.iter().zip(t.data.chunks_exact(2)) {
        let want = all[..*n as usize].iter().filter(|p| (1.0..=2.0).contains(&p[0])).count();
        assert_eq!(c, [0.0, want as f64]);
        if want == 0 {
            let j = s.fills.iter().position(|l| l.tone == 1 && l.role == Role::Main).unwrap();
            let t = f.tracks.iter().find(|t| t.target == Target::Fills(j)).unwrap();
            assert!(t.data[..t.data.len() / f.times.len()].iter().all(|v| v.is_nan()));
        }
    }
}

// ---------------------------------------------------------------------------
// 分位の帯
// ---------------------------------------------------------------------------

const Z95: f64 = 1.6448536269514722;

/// 帯の、横の値 x での下の端・中央値・上の端
#[track_caller]
fn band_at(s: &Scene, x: f64) -> [f64; 3] {
    let at = |l: &Layer| {
        let p = points(l);
        let k = p.iter().position(|p| (p[0] - x).abs() < 1e-9).unwrap_or_else(|| panic!("x = {x} の点が無い"));
        p[k][1]
    };
    let edges: Vec<&Layer> = s.lines.iter().filter(|l| l.role == Role::Aux && l.name.is_empty()).collect();
    [at(edges[0]), at(named(s, "x ごとの中央値")), at(edges[1])]
}

#[track_caller]
fn band(rows: &[&str], x: f64, want: [f64; 3], by: f64) -> Scene {
    let k = rows.len() - 1;
    let s = Sheet::new(rows).set("bands", true).over(k);
    let got = band_at(&s, x);
    assert!(got.iter().zip(want).all(|(g, w)| (g - w).abs() <= by), "{} の x = {x}: {got:?} と {want:?}\n{}", rows[k], notes(&s));
    s
}

/// 答えの分かる帯は正確（係数が負の所では、上と下の割合が入れ替わる）
#[test]
fn exact_bands() {
    let e = 1e-9;
    for x in [-10.0, -2.5, 0.0, 1.0, 10.0] {
        // X x: 標準偏差 |x|
        band(&["X∼N(0,1)", "y=X x"], x, [-Z95 * x.abs(), 0.0, Z95 * x.abs()], e);
        // 独立な 2 つの正規の和 X + W x: 分散 1 + x²
        let r = Z95 * (1.0 + x * x).sqrt();
        band(&["X,W∼N(0,1)", "y=X+W x"], x, [-r, 0.0, r], e);
        // 同じ X が 2 回: (1 + x) X
        let r = Z95 * (1.0 + x).abs();
        band(&["X∼N(0,1)", "y=X+X x"], x, [-r, 0.0, r], e);
        // 平均 2・分散 9 の X に sin x を足す
        band(&["X∼N(2,9)", "y= sin x-X"], x, [x.sin() - 2.0 - 3.0 * Z95, x.sin() - 2.0, x.sin() - 2.0 + 3.0 * Z95], e);
        // 0〜4 の一様: 5 % は 0.2、95 % は 3.8
        band(&["U∼U(0,4)", "y=U x+1"], x, [(0.2 * x).min(3.8 * x) + 1.0, 2.0 * x + 1.0, (0.2 * x).max(3.8 * x) + 1.0], e);
        // 指数分布: p 分位は −ln(1 − p)
        let q = |p: f64| -(1.0 - p).ln() * x;
        band(&["T∼ {Exp} (1)", "y=T x"], x, [q(0.05).min(q(0.95)), q(0.5), q(0.05).max(q(0.95))], e);
        // さいころ: 5 % は 1、中央値 3.5、95 % は 6
        band(&["D∼(1,2,3,4,5,6)", "y=D+x"], x, [1.0 + x, 3.5 + x, 6.0 + x], e);
    }
    let s = band(&["X∼N(0,1)", "f(t)=X t^(2)"], 2.5, [-Z95 * 6.25, 0.0, Z95 * 6.25], e);
    says(&s, "正確な値");
    says(&s, "5 %〜95 % の範囲");
    says(&s, "丸ごと帯に入る確率が 90 % という意味ではありません");
}

/// 係数・母数のスライダー、割合の設定
#[test]
fn bands_follow_settings() {
    let sheet = Sheet::new(&["X∼N(m,1)", "y=a X x"]).param("a", 2.0).param("m", 3.0).set("bands", true);
    let s = sheet.clone().set("bandsFrom", 15.865525393145708).set("bandsTo", 84.13447460685429).over(1);
    let got = band_at(&s, 5.0);
    // 平均 a m x = 30、標準偏差 a x = 10 の、±1 倍
    for (g, w) in got.iter().zip([20.0, 30.0, 40.0]) {
        near(*g, w, 1e-6);
    }
    assert!(sheet.read(1).unwrap().used_params.contains(&"a".to_string()));
    let s = sheet.clone().set("bandsFrom", 75).set("bandsTo", 25).over(1);
    let got = band_at(&s, 5.0);
    assert!(got[0] < got[1] && got[1] < got[2]);
    says(&s, "25 %〜75 %");
    says(&sheet.clone().set("bandsFrom", -5).over(1), "0 % から 100 % の間");
    // 正規分布の 0 %・100 % は無限に遠い
    let s = sheet.clone().set("bandsFrom", 0).set("bandsTo", 100).over(1);
    says(&s, "端が無限に遠い");
    assert!(s.fills.iter().all(|l| l.is_empty()));
}

/// 式の分からない量は標本から。標本の数を言う
#[test]
fn sampled_bands() {
    // X² x: X² の分位は、5 % が 0.0627²、50 % が 0.6745²、95 % が 1.96²
    let q = [0.0627067779432138f64, 0.6744897501960817, 1.959963984540054].map(|v| v * v);
    let s = band(&["X∼N(0,1)", "y=X^(2) x"], 5.0, q.map(|v| 5.0 * v), 0.9);
    says(&s, "標本 10,000 個から");
    band(&["X∼N(0,1)", "y=X^(2) x"], -5.0, [-5.0 * q[2], -5.0 * q[1], -5.0 * q[0]], 0.9);
    // e^(X) は中央値 1。独立な一様の和 U + V x（x = 1）は三角の分布: 5 % 分位は √0.1
    band(&["X∼N(0,1)", "y=e^(X x)"], 0.0, [1.0, 1.0, 1.0], 1e-12);
    band(&["U,V∼U(0,1)", "y=U+V x"], 0.0, [0.05, 0.5, 0.95], 0.02);
    let mut one = Sheet::new(&["U,V∼U(0,1)", "y=U+V x"]).set("bands", true);
    one.view = [-1.0, 1.0, -1.0, 3.0, -1.0, 1.0];
    let got = band_at(&one.over(1), 1.0);
    for (g, w) in got.iter().zip([0.1f64.sqrt(), 1.0, 2.0 - 0.1f64.sqrt()]) {
        near(*g, w, 0.03);
    }
    // 値の無い標本のある x では描かない
    let s = Sheet::new(&["U∼U(0,1)", "y= sqrt(U+x)"]).set("bands", true).over(1);
    assert!(band_at_is_empty(&s, -0.5));
    band_at(&s, 5.0).iter().for_each(|v| assert!((5f64.sqrt()..=6f64.sqrt()).contains(v)));
    says(&s, "値の無い標本がある x");
}

/// 帯の点のうち、x に線が無いか
fn band_at_is_empty(s: &Scene, x: f64) -> bool {
    points(named(s, "x ごとの中央値")).iter().all(|p| !p[0].is_finite() || (p[0] - x).abs() > 1e-9)
}

/// ほかの標本の曲線の本数・乱数の無い曲線・3D 表示・E[X] の入った行
#[test]
fn paths_and_other_rows() {
    let rows = ["X∼N(0,1)", "y=X x", "y=E[X] x", "y=X x+E[X^(2)]"];
    let s = Sheet::new(&rows).set("bands", true);
    // 4 本の直線は、x = 0 で 0 を通る
    let l = s.over(1);
    let paths = points(named(&l, "ほかの標本 4 本"));
    assert_eq!(paths.iter().filter(|p| p[0] == 0.0 && p[1] == 0.0).count(), 4);
    let none = s.clone().set("bandsPaths", 0).over(1);
    assert!(none.lines.iter().all(|l| !l.name.starts_with("ほかの標本")));
    // 「重ねる本数」を使っていれば、2 重に描かない
    let copies = s.clone().set("copies", 3).over(1);
    assert_eq!(copies.lines.iter().filter(|l| l.name.starts_with("ほかの標本")).count(), 1);
    // E[X²] = 1（標本からの見積もり）だけ上に
    let m = s.over(3);
    let got = band_at(&m, 1.0);
    near(got[1], 1.0, 0.05);
    near(got[2] - got[1], Z95, 1e-9);
    let solid = s.clone().solid().over(1);
    says(&solid, "2D 表示");
    // 乱数の入らない曲線に入れても、誤りにしない
    if let Some(o) = s.read(2).unwrap().over {
        assert!(o.fills.iter().all(Layer::is_empty));
    }
}

// ---------------------------------------------------------------------------
// 乱数と座標の混ざった量の分位（式の中の値）
// ---------------------------------------------------------------------------

#[test]
fn mixed_quantiles_as_values() {
    let xs = [-2.0, 0.0, 1.0, 3.0];
    let graph = |rows: &[&str]| Sheet::new(rows).graph(rows.len() - 1, &xs);
    // 中央値 0.4549 x
    let got = graph(&["X∼N(0,1)", "y={median}(X^(2) x)"]);
    let one = got[2];
    near(one, 0.454936423119572, 0.05);
    // 同じ標本なので、x を何倍しても比はちょうど
    near(got[3], 3.0 * one, 1e-12);
    near(got[1], 0.0, 0.0);
    assert!(got[0] < 0.0);
    // 正確な道: X x の 97.5 % 分位は 1.96 |x|、T x の中央値は x ln 2
    for (x, y) in xs.iter().zip(graph(&["X∼N(0,1)", "y={quantile}(X x,0.975)"])) {
        near(y, 1.959963984540054 * x.abs(), 1e-9);
    }
    for (x, y) in xs.iter().zip(graph(&["T∼ {Exp} (1)", "y={median}(T x)"])) {
        near(y, 2f64.ln() * x, 1e-9);
    }
    // 割合が座標でもよい: U(0, 1) の x 倍の p 分位は p x（p = x/4）
    let y = Sheet::new(&["U∼U(0,1)", "y={quantile}(U x,((x)/(4)))"]).graph(1, &[1.0, 2.0, 4.0]);
    for (g, w) in y.iter().zip([0.25, 1.0, 4.0]) {
        near(*g, w, 1e-9);
    }
    // 四分位範囲: X x なら 1.349 |x|
    near(graph(&["X∼N(0,1)", "y={iqr}(X x)"])[0], 2.0 * 1.3489795003921634, 1e-9);
    let s = Sheet::new(&["X∼N(0,1)", "y={median}(X^(2) x)", "y={median}(X x)"]);
    assert!(s.kind(1).contains("点ごとに標本 2,000 個の分位"), "{}", s.kind(1));
    assert!(s.kind(2).contains("正確な値"), "{}", s.kind(2));
    // 細かく見ると段か折れ線なので、微分は誤り
    assert!(Sheet::new(&["X∼N(0,1)", "f(x)={median}(X^(2) x)", "y=f'(x)"]).error(2).contains("微分できません"));
}
