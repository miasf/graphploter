//! 数の集合だけの行（文書 26 の SN5a。`core/src/views/numbers.rs`）のテスト: ℝ は x 軸、ℝ² は xy 平面、ℝ³ は空間、ℤ・ℕ は点、ℚ は分母の小さい点と閉包、
//! 積は形の積。届く文は `latexToText` の出力（`ℝ^(2)`・`(0,∞)`・`(ℤ∩[0,∞))`。`web/src/lib/latexSets.test.ts` が同じ文を留めている）
#[path = "common/view.rs"]
mod view;

use graph_core::equation::Plot;
use graph_core::scene::{Layer, Role, Scene, P3};
use view::{points, Sheet};

/// 表示範囲（横・奥・縦）
fn sheet(rows: &[&str], view: [f64; 6]) -> Sheet {
    let mut s = Sheet::new(rows).set("line", true);
    s.view = view;
    s
}

fn cube(rows: &[&str], half: f64) -> Sheet {
    sheet(rows, [-half, half, -half, half, -half, half])
}

/// 印の無い行（保存した行）
fn saved(rows: &[&str], half: f64) -> Sheet {
    let mut s = Sheet::new(rows);
    s.view = [-half, half, -half, half, -half, half];
    s
}

fn drawn(l: &Layer) -> bool {
    l.name != "閉包"
}

/// 描いた点（閉包でなく、端の印でないもの）。小さい順
fn dots(s: &Scene) -> Vec<P3> {
    let mut v: Vec<P3> = s.points.iter().filter(|l| l.role != Role::Open && l.role != Role::Closed).flat_map(points).filter(|p| p[0].is_finite()).collect();
    v.sort_by(|a, b| a.partial_cmp(b).unwrap());
    v
}

fn ends(s: &Scene, role: Role) -> Vec<P3> {
    let mut v: Vec<P3> = s.points.iter().filter(|l| l.role == role).flat_map(points).collect();
    v.sort_by(|a, b| a.partial_cmp(b).unwrap());
    v
}

fn segments<'a>(layers: impl Iterator<Item = &'a Layer>) -> Vec<(P3, P3)> {
    let mut v = Vec::new();
    for l in layers {
        let p = points(l);
        v.extend(p.windows(2).filter(|w| w[0][0].is_finite() && w[1][0].is_finite()).map(|w| (w[0], w[1])));
    }
    v.sort_by(|a, b| a.partial_cmp(b).unwrap());
    v
}

fn lines(s: &Scene) -> Vec<(P3, P3)> {
    segments(s.lines.iter().filter(|l| drawn(l)))
}

/// 三角形の面積の合計
fn area<'a>(layers: impl Iterator<Item = &'a Layer>) -> f64 {
    layers
        .flat_map(|l| points(l).chunks_exact(3).map(|t| t.to_vec()).collect::<Vec<_>>())
        .map(|t| {
            let (u, v) = ([0, 1, 2].map(|k| t[1][k] - t[0][k]), [0, 1, 2].map(|k| t[2][k] - t[0][k]));
            let c = [u[1] * v[2] - u[2] * v[1], u[2] * v[0] - u[0] * v[2], u[0] * v[1] - u[1] * v[0]];
            0.5 * (c[0] * c[0] + c[1] * c[1] + c[2] * c[2]).sqrt()
        })
        .sum()
}

fn filled(s: &Scene) -> f64 {
    area(s.fills.iter().filter(|l| drawn(l)))
}

/// 面の頂点の、軸 a の座標（重なりを除いて小さい順）
fn levels(s: &Scene, a: usize) -> Vec<f64> {
    let mut v: Vec<f64> = s.fills.iter().filter(|l| drawn(l)).flat_map(points).map(|p| p[a]).collect();
    v.sort_by(f64::total_cmp);
    v.dedup();
    v
}

fn closure(s: &Scene) -> (Vec<(P3, P3)>, f64) {
    (segments(s.lines.iter().filter(|l| !drawn(l))), area(s.fills.iter().filter(|l| !drawn(l))))
}

fn text(s: &Sheet, k: usize) -> String {
    let scene = s.scene(k);
    format!("{} {}", s.kind(k), scene.notes.join(" "))
}

const O: P3 = [0.0, 0.0, 0.0];

fn both(s: &Sheet) -> [Sheet; 2] {
    [s.clone(), s.clone().solid()]
}

#[test]
fn real_line_is_the_x_axis() {
    for s in both(&cube(&["ℝ"], 3.0)) {
        let s = s.scene(0);
        assert_eq!(lines(&s), [([-3.0, 0.0, 0.0], [3.0, 0.0, 0.0])]);
        assert_eq!((s.points.len(), s.fills.len(), s.feature), (0, 0, "numbers"));
    }
}

#[test]
fn half_lines_have_an_end_mark() {
    for (row, from, to, open) in [("(0,∞)", 0.0, 3.0, true), ("[0,∞)", 0.0, 3.0, false), ("(-∞,0)", -3.0, 0.0, true), ("(-∞,0]", -3.0, 0.0, false), ("[1,∞)", 1.0, 3.0, false)] {
        for s in both(&cube(&[row], 3.0)) {
            let s = s.scene(0);
            assert_eq!(lines(&s), [([from, 0.0, 0.0], [to, 0.0, 0.0])], "{row}");
            let end = if from > -3.0 { from } else { to };
            let (o, c) = (ends(&s, Role::Open), ends(&s, Role::Closed));
            assert_eq!(if open { (&o, c.len()) } else { (&c, o.len()) }, (&vec![[end, 0.0, 0.0]], 0), "{row}");
        }
    }
    // 端が表示範囲の外なら、印は無い（表示範囲で切れているだけの所には付けない）
    let s = sheet(&["(0,∞)"], [2.0, 5.0, -1.0, 1.0, -1.0, 1.0]).scene(0);
    assert_eq!((lines(&s), s.points.len()), (vec![([2.0, 0.0, 0.0], [5.0, 0.0, 0.0])], 0));
    // 端はスライダーでもよい
    let s = cube(&["(a,∞)"], 3.0).param("a", 1.5);
    assert_eq!(ends(&s.scene(0), Role::Open), [[1.5, 0.0, 0.0]]);
    assert_eq!(s.read(0).unwrap().used_params, ["a"]);
    // 見えている範囲が全部はみ出したら、何も無いことを知らせる
    let s = sheet(&["(0,∞)"], [-5.0, -2.0, -1.0, 1.0, -1.0, 1.0]);
    assert!(lines(&s.scene(0)).is_empty() && text(&s, 0).contains("表示範囲には"), "{}", text(&s, 0));
}

#[test]
fn planes() {
    for row in ["ℝ^(2)", "ℂ", "ℝ×ℝ"] {
        for s in both(&cube(&[row], 3.0)) {
            let s = s.scene(0);
            assert_eq!((filled(&s), levels(&s, 2), s.lines.len(), s.points.len()), (36.0, vec![0.0], 0, 0), "{row}");
        }
    }
    assert!(text(&cube(&["ℂ"], 3.0), 0).contains("虚部"));
    // 正の数どうしの積は第 1 象限。含まない縁は破線、含む縁は実線
    let s = cube(&["(0,∞)^(2)"], 3.0).scene(0);
    assert_eq!(filled(&s), 9.0);
    let dashed = lines(&s);
    assert!(dashed.len() > 10 && dashed.iter().all(|(a, b)| (a[0] == 0.0 && b[0] == 0.0) || (a[1] == 0.0 && b[1] == 0.0)));
    let s = cube(&["ℝ×[0,∞)"], 3.0).scene(0);
    assert_eq!((filled(&s), lines(&s)), (18.0, vec![([-3.0, 0.0, 0.0], [3.0, 0.0, 0.0])]));
}

#[test]
fn space() {
    for row in ["ℝ^(3)", "ℂ×ℝ", "ℝ×ℂ", "ℝ^(2)×ℝ"] {
        // 3D: 表示範囲の箱の 6 つの面（6 × 36）
        let s = cube(&[row], 3.0).solid().scene(0);
        assert_eq!((filled(&s), levels(&s, 2)), (216.0, vec![-3.0, 3.0]), "{row}");
        // 2D: z = 0 の切り口（平面の全体）と注
        let s = cube(&[row], 3.0);
        assert_eq!((filled(&s.scene(0)), levels(&s.scene(0), 2)), (36.0, vec![0.0]), "{row}");
        assert!(text(&s, 0).contains("z = 0"), "{}", text(&s, 0));
    }
    // 上の半分だけ: 箱は z ≥ 0 の側
    let s = cube(&["ℝ^(2)×[0,∞)"], 3.0).solid().scene(0);
    assert_eq!(levels(&s, 2), [0.0, 3.0]);
}

#[test]
fn whole_numbers_are_points() {
    for s in both(&cube(&["ℤ", "ℕ", "(ℤ∩[0,∞))", "(ℤ∩(0,∞))", "(ℕ∩[2,∞))"], 3.0)) {
        let at = |v: &[f64]| v.iter().map(|&x| [x, 0.0, 0.0]).collect::<Vec<P3>>();
        assert_eq!(dots(&s.scene(0)), at(&[-3.0, -2.0, -1.0, 0.0, 1.0, 2.0, 3.0]));
        assert_eq!(dots(&s.scene(1)), at(&[1.0, 2.0, 3.0]));
        assert_eq!(dots(&s.scene(2)), at(&[0.0, 1.0, 2.0, 3.0]));
        assert_eq!(dots(&s.scene(3)), at(&[1.0, 2.0, 3.0]));
        assert_eq!(dots(&s.scene(4)), at(&[2.0, 3.0]));
        assert!(text(&s, 1).contains("1 から"), "{}", text(&s, 1));
        assert!(ends(&s.scene(3), Role::Open).is_empty());
    }
    // 表示範囲が負だけ
    let s = sheet(&["ℕ"], [-9.0, -2.0, -1.0, 1.0, -1.0, 1.0]);
    assert!(dots(&s.scene(0)).is_empty() && text(&s, 0).contains("表示範囲には"), "{}", text(&s, 0));
}

#[test]
fn lattices() {
    for s in both(&cube(&["ℤ^(2)", "ℤ×ℤ", "ℤ×ℕ", "ℕ×ℤ"], 2.0)) {
        assert_eq!(dots(&s.scene(0)).len(), 25);
        assert_eq!(dots(&s.scene(0)), dots(&s.scene(1)));
        // ℤ×ℕ は上の半分（y = 1, 2）、ℕ×ℤ は右の半分
        assert!(dots(&s.scene(2)).len() == 10 && dots(&s.scene(2)).iter().all(|p| p[1] >= 1.0));
        assert!(dots(&s.scene(3)).len() == 10 && dots(&s.scene(3)).iter().all(|p| p[0] >= 1.0));
    }
    let s = cube(&["ℤ×ℤ×ℤ"], 2.0);
    assert_eq!(dots(&s.clone().solid().scene(0)).len(), 125);
    // 2D は z = 0 の点だけ
    assert_eq!(dots(&s.scene(0)).len(), 25);
    // ℕ は 0 を含まないので、z = 0 の切り口は空
    let s = cube(&["ℤ^(2)×ℕ"], 2.0);
    assert_eq!(dots(&s.clone().solid().scene(0)).len(), 50);
    assert!(dots(&s.scene(0)).is_empty() && text(&s, 0).contains("z = 0"), "{}", text(&s, 0));
}

#[test]
fn lines_of_products() {
    for s in both(&cube(&["ℝ×ℤ", "ℤ×ℝ", "(0,∞)×ℤ"], 2.0)) {
        let ys = [-2.0, -1.0, 0.0, 1.0, 2.0];
        assert_eq!(lines(&s.scene(0)), ys.map(|y| ([-2.0, y, 0.0], [2.0, y, 0.0])));
        assert_eq!(lines(&s.scene(1)), ys.map(|x| ([x, -2.0, 0.0], [x, 2.0, 0.0])));
        // 半直線の列は、端がどれも ○
        assert_eq!(lines(&s.scene(2)), ys.map(|y| ([0.0, y, 0.0], [2.0, y, 0.0])));
        assert_eq!(ends(&s.scene(2), Role::Open), ys.map(|y| [0.0, y, 0.0]));
        assert!(text(&s, 0).contains("水平") && text(&s, 1).contains("垂直"));
    }
    // ℤ²×ℝ: 平行な柱の線
    let s = cube(&["ℤ×ℤ×ℝ"], 1.0);
    let v = lines(&s.clone().solid().scene(0));
    assert_eq!(v.len(), 9);
    assert!(v.iter().all(|(a, b)| a[..2] == b[..2] && (a[2], b[2]) == (-1.0, 1.0)));
    // 2D の z = 0 の切り口は格子の点
    assert_eq!(dots(&s.scene(0)).len(), 9);
    // ℤ×ℝ×ℤ は y 軸に平行
    assert!(lines(&cube(&["ℤ×ℝ×ℤ"], 1.0).solid().scene(0)).iter().all(|(a, b)| a[0] == b[0] && a[2] == b[2] && a[1] == -1.0 && b[1] == 1.0));
}

#[test]
fn parallel_planes() {
    let s = cube(&["ℝ^(2)×ℤ", "ℤ×[-∞,∞]×[-∞,∞]", "ℝ×ℤ×ℝ"], 2.0).solid();
    for (k, a) in [(0, 2), (1, 0), (2, 1)] {
        let s = s.scene(k);
        assert_eq!((filled(&s), levels(&s, a)), (5.0 * 16.0, vec![-2.0, -1.0, 0.0, 1.0, 2.0]), "{k}");
        // 重なる面は 5 枚（画面が 1 枚を薄くする）。表示範囲で切れた所の細い線は、1 枚に 4 本（端の印ではない）
        assert_eq!((s.fills[0].sheets, lines(&s).len(), s.lines[0].role), (5, 20, Role::Faint), "{k}");
        assert!(ends(&s, Role::Open).is_empty() && ends(&s, Role::Closed).is_empty());
    }
    // 2D の z = 0: 平面の全体・垂直の線・水平の線
    let s = cube(&["ℝ^(2)×ℤ", "ℤ×[-∞,∞]×[-∞,∞]", "ℝ×ℤ×ℝ"], 2.0);
    assert_eq!(filled(&s.scene(0)), 16.0);
    assert_eq!(lines(&s.scene(1))[0], ([-2.0, -2.0, 0.0], [-2.0, 2.0, 0.0]));
    assert_eq!(lines(&s.scene(2))[0], ([-2.0, -2.0, 0.0], [2.0, -2.0, 0.0]));
}

#[test]
fn rationals_are_dots_over_their_closure() {
    let unit = |rows: &[&str]| sheet(rows, [0.0, 1.0, 0.0, 1.0, 0.0, 1.0]).set("q", 8);
    let s = unit(&["ℚ"]);
    let v = dots(&s.scene(0));
    // 分母 8 以下の 0 以上 1 以下の既約分数は 1 + φ(1) + … + φ(8) = 1 + 22 個。0 と 1 は 1 回ずつ、2/4 は 1/2 と同じ点
    assert_eq!(v.len(), 23);
    assert_eq!((v[0], v[1][0], v[22]), (O, 1.0 / 8.0, [1.0, 0.0, 0.0]));
    assert_eq!(v.iter().filter(|p| p[0] == 0.5).count(), 1);
    assert_eq!(v.iter().filter(|p| p[0] == 1.0 / 3.0).count(), 1);
    assert_eq!(closure(&s.scene(0)).0, [(O, [1.0, 0.0, 0.0])]);
    let t = text(&s, 0);
    assert!(t.contains("詰まって") && t.contains("分母 8 以下") && t.contains("23 個"), "{t}");
    // ⚙ で閉包を消す
    assert_eq!(closure(&s.clone().set("closure", false).scene(0)).0, []);
    // 負の数・0 をまたぐ範囲も、1 回ずつ: [−1, 1] の分母 3 以下は 0, ±1/3, ±1/2, ±2/3, ±1
    let v = cube(&["ℚ"], 1.0).set("q", 3).scene(0);
    assert_eq!(dots(&v).iter().map(|p| p[0]).collect::<Vec<_>>(), [-1.0, -2.0 / 3.0, -0.5, -1.0 / 3.0, 0.0, 1.0 / 3.0, 0.5, 2.0 / 3.0, 1.0]);
    // 整数でない端: [0.4, 0.75] の分母 5 以下は 2/5・1/2・3/5・2/3・3/4
    let v = sheet(&["ℚ"], [0.4, 0.75, -1.0, 1.0, -1.0, 1.0]).set("q", 5).scene(0);
    assert_eq!(dots(&v).iter().map(|p| p[0]).collect::<Vec<_>>(), [0.4, 0.5, 0.6, 2.0 / 3.0, 0.75]);
    // ℚ_{>0} は 0 を含まない（○）
    let v = unit(&["(ℚ∩(0,∞))"]).scene(0);
    assert_eq!((dots(&v).len(), ends(&v, Role::Open)), (22, vec![O]));
}

#[test]
fn products_of_rationals() {
    let s = sheet(&["ℚ^(2)", "ℚ×ℤ", "ℚ×ℝ", "ℝ×ℚ"], [0.0, 1.0, 0.0, 1.0, 0.0, 1.0]).set("q", 2);
    for s in both(&s) {
        // 0, 1/2, 1 の組 9 個。閉包は正方形
        assert_eq!((dots(&s.scene(0)).len(), closure(&s.scene(0)).1), (9, 1.0));
        // ℚ×ℤ: y = 0, 1 の線の上。閉包は水平の線 2 本
        assert_eq!((dots(&s.scene(1)).len(), closure(&s.scene(1)).0), (6, vec![(O, [1.0, 0.0, 0.0]), ([0.0, 1.0, 0.0], [1.0, 1.0, 0.0])]));
        // ℚ×ℝ: 垂直の線 3 本、閉包は平面
        assert_eq!(lines(&s.scene(2)).iter().map(|l| l.0[0]).collect::<Vec<_>>(), [0.0, 0.5, 1.0]);
        assert_eq!(closure(&s.scene(2)).1, 1.0);
        assert_eq!(lines(&s.scene(3)).iter().map(|l| l.0[1]).collect::<Vec<_>>(), [0.0, 0.5, 1.0]);
    }
}

#[test]
fn close_points_become_a_pale_fill() {
    // 幅 6,000 の範囲を 900 画素で見ると、整数の間隔は 0.15 画素
    let s = cube(&["ℤ", "ℤ×ℤ", "ℤ×ℝ"], 3000.0);
    let z = s.scene(0);
    assert_eq!((dots(&z).len(), lines(&z)), (0, vec![([-3000.0, 0.0, 0.0], [3000.0, 0.0, 0.0])]));
    assert!(text(&s, 0).contains("画面より細かい"), "{}", text(&s, 0));
    assert_eq!((dots(&s.scene(1)).len(), filled(&s.scene(1))), (0, 3.6e7));
    assert_eq!((lines(&s.scene(2)).len(), filled(&s.scene(2))), (0, 3.6e7));
    // 画面の細かさは画面が知らせる: 1 画素 0.4 なら間隔 2.5 画素で、点のまま全部描く
    let s = cube(&["ℤ"], 3000.0).set("px", 0.4);
    assert_eq!(dots(&s.scene(0)).len(), 6001);
    // ℚ の分母を大きくしても止まらない（点の代わりに塗る）
    let s = cube(&["ℚ"], 3.0).set("q", 1_000_000_000);
    assert!(dots(&s.scene(0)).is_empty() && text(&s, 0).contains("画面より細かい"));
}

/// 点の印の大きさ: 画面は 1000 個以上の層を小さい印にする（`flatDots.ts` の DENSE_DOTS）
#[test]
fn wide_lattices_keep_large_dots() {
    // 1 画素 0.05 なら間隔 20 画素。41 × 41 = 1681 個を、1000 個より小さい層に分ける
    let s = cube(&["ℤ×ℤ"], 20.0).set("px", 0.05);
    let z = s.scene(0);
    assert_eq!(dots(&z).len(), 1681);
    assert!(z.points.len() == 2 && z.points.iter().all(|l| l.len() < 1000));
    // 間隔 5 画素（1 画素 0.2）と、奥まで重なる ℤ³ は小さい印
    assert!(cube(&["ℤ×ℤ"], 20.0).set("px", 0.2).scene(0).points.iter().all(|l| l.len() >= 1000));
    let z = cube(&["ℤ×ℤ×ℤ"], 2.0).solid().scene(0);
    assert_eq!((dots(&z).len(), z.points.len()), (125, 1));
    assert!(z.points[0].len() >= 1000);
}

#[test]
fn deep_and_far_views() {
    // 0.1 のまわり 10⁻⁹ の幅: 1/10 の隣の分数 p/q は |1/10 − p/q| ≥ 1/(10q) だけ離れるので、分母 q < 2·10⁸ では 1/10 だけ
    let s = sheet(&["ℚ"], [0.1 - 5e-10, 0.1 + 5e-10, -5e-10, 5e-10, -1.0, 1.0]);
    let v = dots(&s.scene(0));
    assert_eq!(v.iter().map(|p| p[0]).collect::<Vec<_>>(), [0.1]);
    // 無理数 √2 − 1 のまわりの同じ幅: 分母 q 以下の分数は 3q²/π² × 幅 ほど（はじめの分母は、幅 1350 画素に 5 画素おきの 270 個ほど）
    let c = 2f64.sqrt() - 1.0;
    let s = sheet(&["ℚ"], [c - 5e-10, c + 5e-10, -5e-10, 5e-10, -1.0, 1.0]);
    let v = dots(&s.scene(0));
    assert!(v.len() > 180 && v.len() < 360 && v.iter().all(|p| (p[0] - c).abs() <= 5e-10), "{}", v.len());
    // 遠くの整数
    let s = sheet(&["ℤ"], [1e12 - 1.5, 1e12 + 1.5, -1.0, 1.0, -1.0, 1.0]);
    assert_eq!(dots(&s.scene(0)).iter().map(|p| p[0]).collect::<Vec<_>>(), [1e12 - 1.0, 1e12, 1e12 + 1.0]);
}

#[test]
fn four_axes_are_an_error() {
    for (row, n) in [("ℂ^(2)", 4), ("ℝ^(4)", 4), ("ℝ^(2)×ℂ", 4), ("ℤ^(5)", 5), ("ℂ^(2)×ℝ", 5), ("ℝ^(1000000)", 1_000_000)] {
        for s in both(&cube(&[row], 3.0)) {
            let e = s.error(0);
            assert!(e.contains(&format!("{n} 次元なので、そのままは描けません")), "{row}: {e}");
        }
    }
}

#[test]
fn powers_and_parentheses() {
    let s = cube(&["ℝ^(1)", "ℤ^(1)×ℤ", "(ℝ×ℤ)×ℝ", "ℝ×(ℤ×ℝ)", "ℝ^(n)"], 2.0).solid();
    assert_eq!(lines(&s.scene(0)).len(), 1);
    assert_eq!(dots(&s.scene(1)).len(), 25);
    assert_eq!(filled(&s.scene(2)), 80.0);
    assert_eq!(filled(&s.scene(3)), 80.0);
    assert!(s.error(4).contains("自然数"), "{}", s.error(4));
}

#[test]
fn named_sets_are_drawn_and_usable() {
    let s = cube(&["A=ℝ^(2)", "(1,2)∈A", "A∩⦃(x,y)∣x^(2)+y^(2)<4⦄", "A"], 3.0);
    let l = s.read(0).unwrap();
    assert_eq!(l.def.as_deref(), Some("A"));
    assert!(matches!(l.plot, Plot::Scene(_)) && l.kind.starts_with("A の定義"), "{}", l.kind);
    assert_eq!(filled(&s.scene(0)), 36.0);
    assert!(s.kind(1).contains("真"), "{}", s.kind(1));
    assert_eq!(s.kind(2), saved(&["⦃(x,y)∣x^(2)+y^(2)<4⦄"], 3.0).kind(0));
    assert_eq!(filled(&s.scene(3)), 36.0);
    // 使った行に数える（A を書き換えたら計算し直される）
    assert_eq!(s.read(3).unwrap().used, ["A"]);

    let s = cube(&["A=ℤ×ℝ", "(1,0.5)∈A", "(0.5,1)∈A", "(x,y)∈A"], 2.0);
    assert_eq!(lines(&s.scene(0)).len(), 5);
    assert!(s.kind(1).contains("真") && s.kind(2).contains("偽"));
    assert!(s.read(3).is_ok());
    // 1 つの集合の名前
    let s = cube(&["A=ℝ", "x∈A", "B=(ℤ∩[0,∞))", "2∈B", "-1∈B", "C=(0,∞)", "0∈C", "1∈C"], 3.0);
    assert_eq!(lines(&s.scene(0)).len(), 1);
    assert_eq!(s.read(0).unwrap().def.as_deref(), Some("A"));
    assert_eq!(dots(&s.scene(2)).len(), 4);
    assert_eq!([3, 4, 6, 7].map(|k| s.kind(k).contains("真")), [true, false, false, true]);
    assert_eq!(ends(&s.scene(5), Role::Open), [O]);
    // 4 次元の名前は、図は無いが次元を言う（文書 37 の LN5）。所属にも使える
    let s = cube(&["A=ℝ^(4)", "(1,2,3,4)∈A"], 3.0);
    assert!(s.kind(0).contains("4 次元の空間") && s.kind(1).contains("真"));
    // 名前だけの行の見た目は、定義の行の印に従う
    let mut s = saved(&["A=ℝ", "A"], 3.0);
    assert!(!matches!(s.read(1).unwrap().plot, Plot::Scene(_)));
    s = s.set("@A line", true);
    assert_eq!(lines(&s.scene(1)).len(), 1);
}

#[test]
fn saved_rows_keep_their_picture() {
    // 印の無い ℝ・ℂ・ℤ・ℕ・1 つの略記は、今までの道（文書 26 の D1）
    for (row, kind) in [("ℝ", "不等式の領域"), ("ℂ", "不等式の領域"), ("ℤ", "陰関数"), ("ℕ", "陰関数（不等式で切り取り）"), ("(0,∞)", "点")] {
        // 3D 表示の種類の文（2D は、行の全部の比べ row_digest で確かめた）
        let l = saved(&[row], 3.0).solid().read(0).unwrap();
        assert!(!matches!(l.plot, Plot::Scene(_)), "{row}");
        assert_eq!(l.kind, kind, "{row}");
    }
    assert!(saved(&["[0,∞)"], 3.0).read(0).is_err());
    // A=(0,∞) は、∞ を座標にした点の定義（何も見えない）だった
    let s = saved(&["A=(0,∞)", "A"], 3.0);
    for (k, kind) in [(0, "A の定義"), (1, "点")] {
        assert_eq!(s.kind(k), kind);
        let z = s.scene(k);
        assert!(z.lines.is_empty() && z.points.is_empty() && z.fills.is_empty(), "{k}");
    }
    // 今まで誤りだった行（ℚ・冪・積）は、印が無くても描く
    for row in ["ℚ", "ℝ^(2)", "ℤ×ℤ", "ℝ×ℤ", "A=ℚ", "A=ℤ×ℝ"] {
        assert_eq!(saved(&[row], 3.0).scene(0).feature, "numbers", "{row}");
    }
}

#[test]
fn other_rows_are_left_alone() {
    // 似ているが、数の集合だけではない行（印があっても、今までの道と同じ答え）
    for row in [
        "x∈ℝ", "x∈ℤ", "⦃(x,y)∣((x,y)∈[-∞,∞]×[-∞,∞])∧(x<y)⦄", "⦃(x,y)∣(x,y)∈ℝ×ℤ⦄", "A=⦃(x,y)∣(x,y)∈ℝ×ℤ⦄", "ℝ/ℤ", "ℝ^(2)/ℤ×ℤ", "ℕ⊆ℤ", "1∈ℕ",
        "(0,1)", "(1,2,3)", "y=x^(2)", "a×b", "x=ℝ",
    ] {
        for (new, old) in both(&cube(&[row], 3.0)).iter().zip(both(&saved(&[row], 3.0))) {
            match (new.read(0), old.read(0)) {
                (Ok(a), Ok(b)) => {
                    assert_eq!(a.kind, b.kind, "{row}");
                    assert!(!matches!(&a.plot, Plot::Scene(s) if s.feature == "numbers"), "{row}");
                }
                (Err(a), Err(b)) => assert_eq!(a, b, "{row}"),
                (a, b) => panic!("{row}: {:?} {:?}", a.map(|l| l.kind), b.map(|l| l.kind)),
            }
        }
    }
    // 区間・集合の演算は、印があれば数直線の集合（views/lines.rs。文書 26 の SN5）、区間どうしの直積は平面の領域
    for (row, kind) in [
        ("ℝ∖ℤ", "数直線の集合（整数の条件つき）"),
        ("ℝ∖⦃0⦄", "数直線の集合 (−∞, 0) ∪ (0, ∞)"),
        ("[0,1]", "数直線の集合 [0, 1]"),
        ("ℤ∪[0,1]", "数直線の集合（整数の条件つき）"),
    ] {
        let s = cube(&[row], 3.0);
        assert_eq!((s.kind(0).as_str(), s.scene(0).feature), (kind, "lines"), "{row}");
    }
    for row in ["[0,1]×[0,1]", "ℝ×(0,1)"] {
        assert!(cube(&[row], 3.0).kind(0).contains("不等式の領域"), "{row}: {}", cube(&[row], 3.0).kind(0));
    }
    // 名前がスライダーなら、定義にしない（今までの道と同じ）
    assert_eq!(cube(&["A=ℝ^(2)", "A"], 3.0).param("A", 1.0).read(1).unwrap().kind, saved(&["A"], 3.0).param("A", 1.0).read(0).unwrap().kind);
}

#[test]
fn screen_entry_returns_the_scene() {
    let r = cube(&["ℤ"], 10.0).mesh(0);
    assert!(r.scene_head().starts_with("{\"feature\":\"numbers\",\"over\":false"), "{}", r.scene_head());
    assert!(r.positions().is_empty());
}
