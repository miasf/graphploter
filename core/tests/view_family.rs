//! 番号で並べた曲線・集合の族（文書 25 の FV21）のテスト。中身は `core/src/views/family.rs`、計算の芯のテストは `core/fieldnum/`。
//! 書き方の見本は `core/tests/view_probe.rs`、図を文の並びで書く道具 `Sheet` は `core/tests/common/view.rs`。流すのは
//! `cd core && cargo nextest run --cargo-profile fasttest -E 'binary(view_family)' < /dev/null`
#[path = "common/view.rs"]
mod view;

use graph_core::equation::Plot;
use graph_core::scene::{Layer, Palette, Part, Scene, Target, P3};
use std::f64::consts::PI;
use view::{points, Sheet};

/// ハート形の線に寄る弦の束: 円周の k 番目と 2k 番目を結ぶ（latexToText の文のまま）
const CHORDS: &str = "⦃((1-t) cos ((2 pi k)/(n))+t cos ((4 pi k)/(n)),(1-t) sin ((2 pi k)/(n))+t sin ((4 pi k)/(n)))∣0<=t<=1,(k∈ℤ)∧(0<=k<=n-1)⦄";

/// 番号ごとの頂点（切れ目は除く）
fn pieces(layer: &Layer) -> Vec<Vec<P3>> {
    let p = points(layer);
    (0..layer.pieces.len())
        .map(|j| {
            let end = layer.pieces.get(j + 1).map_or(p.len(), |&e| e as usize);
            p[layer.pieces[j] as usize..end].iter().copied().filter(|q| q[0].is_finite()).collect()
        })
        .collect()
}

fn scene(row: &str) -> Scene {
    Sheet::new(&[row]).scene(0)
}

/// 族として受けず、今までの道で描いた行の種類の文
fn usual(sheet: Sheet, k: usize) -> String {
    let l = sheet.read(k).unwrap_or_else(|e| panic!("誤り: {e}"));
    assert!(!matches!(l.plot, Plot::Scene(_)), "族として受けた: {}", l.kind);
    l.kind
}

fn near(a: P3, b: [f64; 2], tol: f64) {
    assert!((a[0] - b[0]).abs() <= tol && (a[1] - b[1]).abs() <= tol && a[2] == 0.0, "{a:?} と {b:?}");
}

#[test]
fn thirteen_chords_end_on_the_circle() {
    let sheet = Sheet::new(&[CHORDS]).param("n", 13.0);
    let s = sheet.scene(0);
    assert_eq!((s.kind.as_str(), s.feature), ("曲線の族（13 本）", "family"));
    let lines = pieces(&s.lines[0]);
    assert_eq!(lines.len(), 13);
    for (k, l) in lines.iter().enumerate() {
        // 線分は端の 2 点だけ。0 番は、始まりと終わりが同じ点
        let (a, b) = (2.0 * PI * k as f64 / 13.0, 4.0 * PI * k as f64 / 13.0);
        near(l[0], [a.cos(), a.sin()], 1e-12);
        near(l[l.len() - 1], [b.cos(), b.sin()], 1e-12);
        assert_eq!(l.len(), 2);
    }
    assert_eq!(s.lines[0].tags[3], "k = 3");
    // 既定は 1 色
    assert!(s.lines[0].values.is_empty());
    assert_eq!(sheet.read(0).unwrap().used_params, ["n"]);
    // n のスライダーで本数が変わる
    assert_eq!(pieces(&sheet.clone().param("n", 60.0).scene(0).lines[0]).len(), 60);
}

#[test]
fn eight_points_are_exactly_eight() {
    let s = scene("⦃( cos ((2 pi k)/(8)), sin ((2 pi k)/(8)))∣k∈⦃0,1,2,3,4,5,6,7⦄⦄");
    assert_eq!(s.kind, "点の族（8 個）");
    let p = points(&s.points[0]);
    assert_eq!(p.len(), 8);
    for (k, q) in p.iter().enumerate() {
        let a = PI * k as f64 / 4.0;
        near(*q, [a.cos(), a.sin()], 1e-12);
    }
}

#[test]
fn ways_to_write_the_same_family() {
    let from_zero = [
        "⦃(t,kt)∣0<=t<=1, k∈⦃0,1,2,3,4,5,6,7,8,9,10,11,12⦄⦄",
        "⦃(t,kt)∣0<=t<=1, k∈ℤ, 0<=k<=12⦄",
        "⦃(t,kt)∣t∈[0,1],(k∈ℤ)∧(-1<k<13)⦄",
        "@bigcup(k; 0<=k<=12) ⦃(t,kt)∣0<=t<=1⦄",
        "@bigcup(k; k∈⦃0,1,2,3,4,5,6,7,8,9,10,11,12⦄) ⦃(t,kt)∣0<=t<=1⦄",
    ];
    // このソフトの ℕ は 1 から
    let from_one = ["⦃(t,kt)∣0<=t<=1, k∈ℕ, k<=12⦄", "⦃(t,kt)∣0<=t<=1, k∈⦃1,2,3,4,5,6,7,8,9,10,11,12⦄⦄", "@bigcup(k; 1<=k<=12) ⦃(t,kt)∣0<=t<=1⦄"];
    for (group, first) in [(&from_zero[..], 0), (&from_one[..], 1)] {
        let want = scene(group[0]).lines[0].clone();
        let lines = pieces(&want);
        assert_eq!(lines.len(), 13 - first);
        for (j, l) in lines.iter().enumerate() {
            assert_eq!(l, &[[0.0, 0.0, 0.0], [1.0, (j + first) as f64, 0.0]]);
        }
        for row in group {
            let got = scene(row).lines[0].clone();
            assert_eq!((points(&got).len(), &got.pieces, &got.tags), (points(&want).len(), &want.pieces, &want.tags), "{row}");
            assert_eq!(pieces(&got), lines, "{row}");
        }
    }
}

#[test]
fn two_indices_make_a_grid() {
    let row = "⦃(j,k)∣(j∈ℤ)∧(1<=j<=m),(k∈ℤ)∧(1<=k<=n)⦄";
    let s = Sheet::new(&[row]).param("m", 4.0).param("n", 3.0).scene(0);
    assert_eq!(s.kind, "点の族（12 個）");
    let want: Vec<P3> = (1..=4).flat_map(|j| (1..=3).map(move |k| [j as f64, k as f64, 0.0])).collect();
    assert_eq!(points(&s.points[0]), want);
    assert_eq!(s.points[0].tags[4], "(j, k) = (2, 2)");
    // 曲線も m × n 本。⋃ を重ねても同じ
    let a = scene("⦃(j+t,kt)∣0<=t<=1,j∈⦃0,1,2⦄,k∈⦃1,2⦄⦄");
    let b = scene("@bigcup(j; 0<=j<=2) @bigcup(k; 1<=k<=2) ⦃(j+t,kt)∣0<=t<=1⦄");
    assert_eq!(a.kind, "曲線の族（6 本）");
    assert_eq!(pieces(&a.lines[0]), pieces(&b.lines[0]));
    assert_eq!(pieces(&a.lines[0])[3], [[1.0, 0.0, 0.0], [2.0, 2.0, 0.0]]);
}

#[test]
fn colors_and_steps() {
    let sheet = Sheet::new(&[CHORDS]).set("color", true);
    // 12 個までは番号ごとの色、多ければ順の色の帯
    let few = sheet.clone().param("n", 5.0).scene(0);
    let l = &few.lines[0];
    assert_eq!((l.palette, l.values.len(), l.range), (Palette::Class, l.len(), None));
    for (j, &at) in l.pieces.iter().enumerate() {
        assert_eq!(l.values[at as usize], j as f32);
    }
    let many = sheet.param("n", 60.0).scene(0);
    assert_eq!((many.lines[0].palette, many.lines[0].range), (Palette::Value, Some((0.0, 59.0))));
    // ▶: 番号を 1 つずつ増やす。最後のコマが全部
    let f = many.frames.unwrap();
    assert_eq!((f.name.as_str(), f.times.len(), f.at, f.texts[7].as_str()), ("k", 60, 59, "k = 7"));
    let t = &f.tracks[0];
    assert_eq!((t.target, t.part), (Target::Lines(0), Part::Shown));
    let ends: Vec<f64> = t.data.chunks(2).map(|c| c[1]).collect();
    assert!(t.data.chunks(2).all(|c| c[0] == 0.0) && ends.windows(2).all(|w| w[0] < w[1]));
    assert_eq!(ends[59] as usize, many.lines[0].len());
}

#[test]
fn curves_and_surfaces_in_space() {
    // 緯度ごとの円: どの点も半径 1 の球の上で、高さは k / 4
    let s = Sheet::new(&["⦃(sqrt(1-(((k)/(4)))^(2)) cos t,sqrt(1-(((k)/(4)))^(2)) sin t,((k)/(4)))∣0<=t<=2 pi,k∈ℤ,-3<=k<=3⦄"]).solid().scene(0);
    assert_eq!(s.kind, "曲線の族（7 本）");
    for (j, l) in pieces(&s.lines[0]).iter().enumerate() {
        assert!(l.len() > 60);
        for p in l {
            assert!((p[0].hypot(p[1]).hypot(p[2]) - 1.0).abs() < 1e-12 && p[2] == (j as f64 - 3.0) / 4.0);
        }
    }
    // 球 3 つ（面は f32 で作る道）
    let s = Sheet::new(&["⦃(3k+ cos u sin v, sin u sin v, cos v)∣0<=u<=2 pi ,0<=v<= pi ,k∈⦃0,1,2⦄⦄"]).solid().scene(0);
    assert_eq!(s.kind, "曲面の族（3 枚）");
    let balls = pieces(&s.fills[0]);
    assert_eq!(balls.len(), 3);
    for (k, ball) in balls.iter().enumerate() {
        assert!(ball.len() % 3 == 0 && ball.iter().all(|p| ((p[0] - 3.0 * k as f64).hypot(p[1]).hypot(p[2]) - 1.0).abs() < 1e-5));
        // 三角形の面積の和が 4π に近い
        let area: f64 = ball
            .chunks_exact(3)
            .map(|t| {
                let (a, b) = ([0, 1, 2].map(|i| t[1][i] - t[0][i]), [0, 1, 2].map(|i| t[2][i] - t[0][i]));
                [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]].iter().map(|v| v * v).sum::<f64>().sqrt() / 2.0
            })
            .sum();
        assert!((area - 4.0 * PI).abs() < 0.02, "{area}");
    }
}

#[test]
fn definitions_can_be_used() {
    // 定義の行・名前だけの行・点の並びの k 番目・行列の累乗・複素数の式
    let s = Sheet::new(&["A=⦃(t,kt)∣0<=t<=1,k∈⦃0,1,2⦄⦄", "A"]);
    assert_eq!(s.kind(0), "A の定義（曲線の族（3 本））");
    assert_eq!(s.kind(1), "曲線の族（3 本）");
    assert_eq!(s.read(1).unwrap().used, ["A"]);
    assert_eq!(s.scene(0).lines[0].points.len(), s.scene(1).lines[0].points.len());
    let s = Sheet::new(&["M=⟦0,-1;1,0⟧", "⦃M^(k)(1,0)∣k∈⦃0,1,2,3⦄⦄"]).scene(1);
    for (p, q) in points(&s.points[0]).iter().zip([[1.0, 0.0], [0.0, 1.0], [-1.0, 0.0], [0.0, -1.0]]) {
        near(*p, q, 1e-12);
    }
    // 5 乗根を結ぶ半径（i は虚数単位）
    let s = scene("⦃te^(2 pi ik/5)∣0<=t<=1,k∈⦃0,1,2,3,4⦄⦄");
    for (k, l) in pieces(&s.lines[0]).iter().enumerate() {
        let a = 2.0 * PI * k as f64 / 5.0;
        near(l[0], [0.0, 0.0], 0.0);
        near(l[l.len() - 1], [a.cos(), a.sin()], 1e-12);
    }
    // n 乗根の点（番号の終わりがスライダー。今までの道は数直線の集合と読んで 1 点だけになる）
    let s = Sheet::new(&["⦃e^(((2 pi ik)/(n)))∣(k∈ℤ)∧(0<=k<=n-1)⦄"]).param("n", 6.0).scene(0);
    near(points(&s.points[0])[1], [0.5, 3f64.sqrt() / 2.0], 1e-12);
    // i が番号のとき（i ∈ {…}）は変数
    let s = scene("⦃(i+j,j)∣i∈⦃0,1⦄,j∈⦃0,1,2,3⦄⦄");
    assert_eq!(points(&s.points[0])[6], [3.0, 2.0, 0.0]);
    assert_eq!(scene("⦃(i,j)∣i,j∈⦃0,1,2,3⦄⦄").kind, "点の族（16 個）");
    // 番号と同じ名前のスライダー・定義があっても、集合の中の番号が勝つ
    let row = "⦃(t,kt)∣0<=t<=1,k∈⦃0,1,2⦄⦄";
    let want = pieces(&scene(row).lines[0]);
    assert_eq!(pieces(&Sheet::new(&[row]).param("k", 2.0).param("t", 5.0).scene(0).lines[0]), want);
    assert_eq!(pieces(&Sheet::new(&[row, "k(x)=x^2"]).scene(0).lines[0]), want);
}

#[test]
fn values_that_do_not_exist() {
    let s = scene("⦃(k,((1)/(k)))∣k∈⦃0,1,2⦄⦄");
    assert_eq!(points(&s.points[0]), [[1.0, 1.0, 0.0], [2.0, 0.5, 0.0]]);
    assert!(s.notes[0].contains("k = 0") && s.notes[0].contains("値が無い"), "{:?}", s.notes);
    let s = scene("⦃(t,ikt)∣0<=t<=1,k∈⦃0,1⦄⦄");
    assert_eq!(pieces(&s.lines[0]), [[[0.0, 0.0, 0.0], [1.0, 0.0, 0.0]]]);
    assert!(s.notes[0].contains("k = 1"), "{:?}", s.notes);
    // 途中で値が飛ぶ曲線は、またいで結ばない
    let s = scene("⦃(t,((1)/(t))+k)∣-1<=t<=1,k∈⦃0,1⦄⦄");
    let p = points(&s.lines[0]);
    assert!(p.windows(2).all(|w| !(w[0][0] < 0.0 && w[1][0] > 0.0)), "極をまたぐ線がある");
    // 含まない端
    assert!(scene("⦃(t,kt)∣0<t<1,k∈⦃0,1⦄⦄").notes[0].contains("含みません"));
}

#[test]
fn mistakes_are_explained() {
    let error = |row: &str| Sheet::new(&[row]).error(0);
    let e = error("⦃(t,kt)∣0<=t<=1,(k∈ℤ)∧(5<=k<=1)⦄");
    assert!(e.contains("番号 k の範囲が空") && e.contains("5 ≤ k ≤ 1"), "{e}");
    let e = error("⦃(t,kt)∣1<=t<=0,k∈⦃0,1,2⦄⦄");
    assert!(e.contains("t の範囲が空") && e.contains("1 ≤ t ≤ 0"), "{e}");
    let e = error("⦃(k,sqrt(-1-k))∣k∈⦃0,1,2⦄⦄");
    assert!(e.contains("どの番号でも点の値がありません"), "{e}");
    // 決めていない文字は、今までと同じ誤り（画面がスライダーを足すボタンを出す）
    let e = error("⦃(t,ct)∣0<=t<=1,k∈⦃0,1,2⦄⦄");
    assert!(e.contains("'c'"), "{e}");
}

#[test]
fn other_sets_stay_as_they_were() {
    let one = |row: &str| usual(Sheet::new(&[row]), 0);
    // 番号の無い像集合・領域・領域の和集合・番号で変わる範囲・番号の別の条件・終わりの無い番号
    for (row, kind) in [
        ("⦃(t,t^(2))∣0<=t<=1⦄", "像集合（近似）"),
        ("⦃(x,y)∣x^(2)+y^(2)<=1⦄", "不等式の領域"),
        ("@bigcup(k; 0<=k<=7) ⦃(x,y)∣(x-k)^(2)+y^(2)<=1⦄", "不等式の領域"),
        ("⦃(x,y)∣x∈ℤ,-3<=x<=3,0<=y<=1⦄", "像集合（近似）"),
        ("⦃(t,kt)∣0<=t<=k,k∈⦃0,1,2,3,4⦄⦄", "像集合（近似）"),
        ("⦃(t,kt)∣0<=t<=1,k∈⦃0,1,2,3,4⦄,t>=((k)/(5))⦄", "像集合（近似）"),
        ("⦃(((p)/(q)),((1)/(q)))∣p∈ℤ,q∈ℤ,1<=q<=4,0<=p<=q, gcd (p,q)=1⦄", "像集合（入力 7 組 → 点 7 個）"),
        ("⦃(((1)/(n)),0)∣n∈ℕ⦄", "像集合（近似）"),
        // 整数の範囲の番号 1 つだけの点の列は、前からちょうどの点（集積点もある）
        ("⦃(((1)/(n)),0)∣n∈ℕ,n<=50⦄", "有限集合（50 個: (0.02, 0), (1/49, 0), (1/48, 0), (1/47, 0), (1/46, 0), (1/45, 0), (1/44, 0), (1/43, 0), …）"),
        ("⦃(k,k^(2))∣(k∈ℤ)∧(0<=k<=4)⦄", "有限集合（5 個: (0, 0), (1, 1), (2, 4), (3, 9), (4, 16)）"),
        ("⦃(x,0)∣x∈ℤ,-3<=x<=3⦄", "有限集合（7 個: (−3, 0), (−2, 0), (−1, 0), (0, 0), (1, 0), (2, 0), (3, 0)）"),
        ("⦃(t,kt)∣0<=t<=1,k∈ℕ⦄", "像集合（近似）"),
        ("⦃(t,kt)∣k∈⦃0,1,2⦄⦄", "像集合（近似）"),
        ("⦃(t,t)∣0<=t<=1,k∈⦃0,1,2⦄⦄", "像集合（近似）"),
        ("⦃((1)/(k))∣k∈⦃1,2,3,4⦄⦄", "像集合（数直線・入力 4 組 → 点 4 個）"),
        ("⦃(j,k)∣j∈⦃1,2,3,4⦄,k∈⦃1,2,3⦄⦄", "有限集合の点 12 個（すべての点 12 個を調べた）"),
        ("⦃(t,kt)∣0<=t<=1,k∈⦃0,1,2⦄⦄∪⦃(t,-t)∣0<=t<=1⦄", "像集合（近似）"),
        ("⦃1,2,3⦄", ""),
    ] {
        if !kind.is_empty() {
            assert_eq!(one(row), kind, "{row}");
        }
    }
    let s = Sheet::new(&["D=⦃(x,y)∣x^(2)+y^(2)<=1⦄", "D"]);
    assert_eq!((usual(s.clone(), 0), usual(s, 1)), ("D の定義".into(), "不等式の領域".into()));
}

#[test]
fn union_of_single_points() {
    // ⋃_k {(k, k²)} は、点の括弧だけの文で届く。終わりの無い ⋃ は、今までの点の列の道
    let s = scene("@bigcup(k; 0<=k<=3) ((k,k^(2)))");
    assert_eq!(points(&s.points[0]), [[0.0, 0.0, 0.0], [1.0, 1.0, 0.0], [2.0, 4.0, 0.0], [3.0, 9.0, 0.0]]);
    let s = scene("@bigcup(k; k∈⦃0.5,2⦄) ((k,k^(2)))");
    assert_eq!(points(&s.points[0]), [[0.5, 0.25, 0.0], [2.0, 4.0, 0.0]]);
    assert_eq!(usual(Sheet::new(&["@bigcup(k; 1<=k) ((((1)/(k)),0))"]), 0), "像集合（近似）");
}

#[test]
fn own_examples_from_other_fields() {
    // 二項分布の棒: 高さは C(10, k) / 2¹⁰（パスカルの三角形を足し算で作って比べる）
    let mut pascal = vec![1.0f64];
    for _ in 0..10 {
        let next: Vec<f64> = (0..=pascal.len()).map(|j| pascal.get(j).copied().unwrap_or(0.0) + if j > 0 { pascal[j - 1] } else { 0.0 }).collect();
        pascal = next;
    }
    let s = scene("⦃(k,t nCr(10,k) 2^(-10))∣0<=t<=1,k∈⦃0,1,2,3,4,5,6,7,8,9,10⦄⦄");
    for (k, l) in pieces(&s.lines[0]).iter().enumerate() {
        near(l[1], [k as f64, pascal[k] / 1024.0], 1e-12);
    }
    // 和の上の端が番号の部分和: t = 1 に近い点を、1 つずつ足した値と比べる
    let s = scene("⦃(t, @sum(j,1,k) ((sin (jt))/(j)))∣0<=t<=1,k∈⦃1,2,3,4,5,6⦄⦄");
    for (n, l) in pieces(&s.lines[0]).iter().enumerate() {
        let want: f64 = (1..=n + 1).map(|j| (j as f64).sin() / j as f64).sum();
        near(l[l.len() - 1], [1.0, want], 1e-12);
    }
    // 円の接線 12 本: 円までの距離がちょうど 1
    let s = scene("⦃( cos ((pi k)/(6))-t sin ((pi k)/(6)), sin ((pi k)/(6))+t cos ((pi k)/(6)))∣-2<=t<=2,k∈⦃0,1,2,3,4,5,6,7,8,9,10,11⦄⦄");
    for l in pieces(&s.lines[0]) {
        let (a, b) = (l[0], l[1]);
        let cross = a[0] * b[1] - a[1] * b[0];
        assert!((cross.abs() / (b[0] - a[0]).hypot(b[1] - a[1]) - 1.0).abs() < 1e-12);
    }
    // 整数でない番号の並び
    assert_eq!(scene("⦃(t,t^(k))∣0<=t<=1,k∈⦃((1)/(2)),1,2,3⦄⦄").lines[0].tags[0], "k = 0.5");
}

#[test]
fn union_with_a_moving_range_is_opened() {
    // ⋃ の中の範囲が番号で変わる行は、条件を中に入れた 1 つの集合として今までの道が描く（前は「変数 'k' は使えません」）
    let a = Sheet::new(&["@bigcup(k; 1<=k<=3) ⦃(t,kt)∣0<=t<=k⦄"]);
    assert_eq!(usual(a.clone(), 0), "像集合（近似）");
    let b = Sheet::new(&["⦃(t,kt)∣0<=t<=k,1<=k<=3,k∈ℤ⦄"]);
    let (a, b) = (a.mesh(0).positions(), b.mesh(0).positions());
    assert!(!a.is_empty() && a.len() == b.len() && a.iter().zip(&b).all(|(x, y)| x.to_bits() == y.to_bits()));
}

#[test]
fn many_members_go_on_in_slices() {
    // 本数に上限は無い: 100 × 100 個の点
    let s = Sheet::new(&["⦃(((j)/(10)),((k)/(10)))∣(j∈ℤ)∧(1<=j<=100),(k∈ℤ)∧(1<=k<=n)⦄"]).param("n", 100.0);
    let s = s.scene(0);
    assert_eq!((s.kind.as_str(), s.points[0].len()), ("点の族（10,000 個）", 10_000));
    let f = s.frames.unwrap();
    assert!(f.times.len() <= 2000 && f.tracks[0].data[2 * f.times.len() - 1] == 10_000.0);
}

#[test]
fn unfinished_work_is_told_and_continued() {
    let row = "⦃( cos t,((k)/(100)) sin t)∣0<=t<=2 pi,(k∈ℤ)∧(1<=k<=1000)⦄";
    // 画面と同じ入口だけを通す（Sheet::mesh は、区切りの無い読みを先にする）
    let draw = || {
        graph_core::definitions(row);
        let (view, nan) = ([-10.0, 10.0, -10.0, 10.0, -10.0, 10.0], [f64::NAN; 6]);
        graph_core::plot(row, &view, 60, 40, "", &[], "", &[], "", 3, &[0, 1, 2], &[0.0; 3], &nan, "", &[], 16, &[0.0; 10], &[0.0; 5], 0.0, 0, false, true, 1, true, 0)
            .unwrap_or_else(|_| panic!("描けない"))
    };
    let before = graph_core::timing::work_slice();
    graph_core::timing::set_work_slice(5.0);
    // 見るたびに 1 ミリ秒進む時計（本当の時計では、速い機械が 1 回で描き終えることがあった）
    let (told, last) = graph_core::timing::with_test_clock(1.0, || {
        let mut last = draw();
        let told = last.unfinished();
        let mut rounds = 1;
        while !last.unfinished().is_empty() {
            rounds += 1;
            assert!(rounds < 5000, "終わらない");
            last = draw();
        }
        (told, last)
    });
    graph_core::timing::set_work_slice(before);
    assert!(told.contains("本まで"), "{told}");
    // 区切って進めた絵は、一度に計算した絵と同じ
    let whole = Sheet::new(&[row]).scene(0);
    let mut last = last;
    let data = last.take_scene_data();
    assert!(data.len() > whole.lines[0].points.len());
    assert!(data.iter().zip(&whole.lines[0].points).all(|(a, b)| *a == *b as f32 || (a.is_nan() && b.is_nan())));
}

#[test]
fn a_changed_definition_makes_a_new_family() {
    // 行の文が同じでも、使う定義が変われば前の絵を返さない（途中を覚える鍵に定義の中身が入る。`Row::key`）
    let top = |def: &str| {
        let s = Sheet::new(&[def, "⦃(t,f(t)+k)∣0<=t<=1,k∈⦃0,1,2⦄⦄"]).scene(1);
        s.lines[0].points.chunks_exact(3).filter(|p| p[0].is_finite()).map(|p| p[1]).fold(f64::MIN, f64::max)
    };
    assert!((top("f(x)=x") - 3.0).abs() < 1e-9);
    assert!((top("f(x)=5x") - 7.0).abs() < 1e-9);
}
