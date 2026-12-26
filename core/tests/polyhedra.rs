//! 全称の付いた条件の領域と、多面体の上の 1 次式の最大・最小。値は頂点の手計算

#[path = "common/sets.rs"]
mod sets;

use sets::Sets;

fn with(defs: &[&str]) -> Sets {
    defs.iter().fold(Sets::new(), |s, d| s.def(d))
}

/// 行の値（座標によらない数）と、注を続けた種類の文
#[track_caller]
fn value(s: &Sets, row: &str) -> (f64, String) {
    let k = s.read(row).unwrap_or_else(|e| panic!("{row}: {e}"));
    let m = s.clone().half(50.0).solid().mesh(row);
    let z: Vec<f32> = m.positions().chunks_exact(3).map(|c| c[2]).filter(|z| z.is_finite()).collect();
    assert!(!z.is_empty() && z.iter().all(|v| *v == z[0]), "{row}: 1 つの値のはず: {k} {} {:?} {:?}", z.len(), z.first(), z.last());
    (f64::from(z[0]), k)
}

const POLAR: &str = "D= ⦃x∣(x∈[-∞,∞]×[-∞,∞])∧(@forall(y∈[-1,1]×[-1,1]) x*y<=1)⦄";
const DIAMOND: &str = "D= ⦃(x,y)∣abs(x)+ abs(y)<=1⦄";

#[test]
fn for_all_points_of_the_square() {
    let s = Sets::new();
    s.same(POLAR, "D= ⦃x∣(x∈[-∞,∞]×[-∞,∞])∧(@sum(i,1,2) abs(x_(i))<=1)⦄");
    s.same(POLAR, "D= ⦃x∣(x∈[-∞,∞]×[-∞,∞])∧(@forall(y∈[-1,1]×[-1,1]) x^(T)y<=1)⦄");
    let n = Sets::new().slider("n", 2.0);
    n.same("D= ⦃x∣(x∈ℝ^(n))∧(@forall(y∈[-1,1]^(n)) x*y<=1)⦄", POLAR);
    s.def(POLAR).member("D", &[(0.5, 0.5), (-1.0, 0.0), (0.25, -0.75)], &[(1.0, 0.5), (0.6, 0.6), (-1.0, -0.1)]);
}

#[test]
fn points_on_the_edge_of_a_condition_for_all() {
    // 2 つ以上の文字を続けて動かす ∀・∃ の、入る縁の点（前は「入らない」だった）
    let s = Sets::new();
    let two = "⦃(x,y)∣@forall(a∈[-1,1]) @forall(b∈[-1,1]) a x+b y<=1⦄";
    s.member(two, &[(0.25, 0.75), (0.25, -0.75), (-0.375, 0.625), (0.0, 0.0)], &[(0.25, 0.8), (1.0, 0.125), (-0.7, -0.7)]);
    s.member("⦃(x,y)∣@forall(a∈[-1,1]) @forall(b∈[-1,1]) a x+b y<1⦄", &[(0.25, 0.7)], &[(0.25, 0.75), (1.0, 0.0)]);
    s.member("⦃(x,y)∣@exists(a∈[-1,1]) @exists(b∈[-1,1]) a x+b y>=1⦄", &[(0.25, 0.75), (1.0, 0.0), (2.0, 2.0)], &[(0.25, 0.7), (0.0, 0.0)]);
    s.member("⦃(x,y)∣@exists(a∈[-1,1]) @exists(b∈[-1,1]) a x+b y>1⦄", &[(0.25, 0.8)], &[(0.25, 0.75), (0.0, 1.0)]);
    // 箱でない範囲（b ≤ a）・1 次式でない条件は、開かずに今までの道
    s.member("⦃(x,y)∣@forall(a∈[0,1]) @forall(b∈[0,a]) a x+b y<=1⦄", &[(0.5, 0.25), (-1.0, 1.0)], &[(1.5, 0.0), (0.75, 0.75)]);
}

#[test]
fn the_largest_value_as_a_function() {
    // もう 1 つの書き方 \max_{(x,y)\in D}(2x+by)
    let s = with(&[DIAMOND, "m(b)= @max(x,y; (x,y)∈D) (2x+b y)"]);
    for (row, want) in [("m(1)=2", true), ("m(-5)=5", true), ("m(1)=3", false)] {
        let k = s.read(row).unwrap_or_else(|e| panic!("{row}: {e}"));
        assert!(k.contains(if want { "成り立つ（真）" } else { "成り立たない（偽）" }), "{row}: {k}");
    }
    // max(2, |b|)
    for d in [DIAMOND, POLAR, "D= ⦃x∣(x∈[-∞,∞]×[-∞,∞])∧(@sum(i,1,2) abs(x_(i))<=1)⦄"] {
        let row = "m(b)= @choicemax(x∈D) (2,b)*x";
        let s = with(&[d, row]);
        let k = s.read(row).unwrap_or_else(|e| panic!("{d}: {e}"));
        assert!(k.contains("−2 < b < 2 では (1, 0) の 1 点だけ、b = 2 では (0, 1)・(1, 0) を結ぶ辺の全部"), "{d}: {k}");
        for (b, want) in [("0", 2), ("1", 2), ("2", 2), ("-3", 3), ("5", 5)] {
            for (v, sure) in [(want, true), (want + 1, false)] {
                let row = format!("m({b})={v}");
                let k = s.read(&row).unwrap_or_else(|e| panic!("{row}: {e}"));
                assert!(k.contains(if sure { "成り立つ（真）" } else { "成り立たない（偽）" }), "{d} {row}: {k}");
            }
        }
    }
}

#[test]
fn the_curve_of_the_largest_value() {
    // y = max(2, |x|) の図: 折れ目 (±2, 2) を通り、x = ±5 で高さ 5
    let row = "m(b)= @choicemax(x∈D) (2,b)*x";
    let m = with(&[DIAMOND, row]).mesh(row);
    let points: Vec<[f32; 3]> = m.positions().chunks_exact(3).map(|c| [c[0], c[1], c[2]]).filter(|p| p[0].is_finite()).collect();
    assert!(points.len() > 20, "{}", points.len());
    for p in &points {
        assert!((p[1] - p[0].abs().max(2.0)).abs() < 1e-3 || (p[2] - p[0].abs().max(2.0)).abs() < 1e-3, "{p:?}");
    }
}

#[test]
fn where_the_largest_value_is() {
    let s = with(&[DIAMOND, "K=([0,2]×[-1,3])", "T= ⦃(x,y)∣x>=0,y>=0,x+y<=1⦄"]);
    for (row, want, place) in [
        ("@choicemax(x∈D) (2,1)*x", 2.0, "最大値になるのは (1, 0) の 1 点だけ"),
        ("@choicemax(x∈D) (1,1)*x", 1.0, "最大値になるのは (0, 1)・(1, 0) を結ぶ辺の全部"),
        ("@choicemin(x∈D) (2,1)*x", -2.0, "最小値になるのは (-1, 0) の 1 点だけ"),
        ("@choicemax(p∈K) (1,1)*p", 5.0, "(2, 3) の 1 点だけ"),
        ("@choicemax(p∈K) (0,1)*p", 3.0, "(0, 3)・(2, 3) を結ぶ辺の全部"),
        ("@choicemin(q∈T) (1,2)*q", 0.0, "(0, 0) の 1 点だけ"),
        ("@choicemax(q∈T) (1,2)*q", 2.0, "(0, 1) の 1 点だけ"),
    ] {
        let (v, k) = value(&s, row);
        assert!((v - want).abs() < 1e-6, "{row}: {v}");
        assert!(k.replace('−', "-").contains(place), "{row}: {k}");
    }
}

#[test]
fn three_and_more_dimensions() {
    let s = with(&["D= ⦃x∣(x∈ℝ^(4))∧(@sum(i,1,4) abs(x_(i))<=1)⦄", "K=([0,1]×[0,1]×[0,1])"]);
    let (v, k) = value(&s, "@choicemax(x∈D) (1,-3,2,0)*x");
    assert!((v - 3.0).abs() < 1e-6 && k.replace('−', "-").contains("(0, -1, 0, 0) の 1 点だけ"), "{v} {k}");
    let (v, k) = value(&s, "@choicemax(x∈K) (1,1,0)*x");
    assert!((v - 2.0).abs() < 1e-6 && k.contains("を結ぶ辺の全部"), "{v} {k}");
    let (v, k) = value(&s, "@choicemax(x∈K) (0,0,5)*x");
    assert!((v - 5.0).abs() < 1e-6 && k.contains("を頂点に持つ面の全部"), "{v} {k}");
}

#[test]
fn a_set_without_a_largest_value() {
    // 限りなく伸びる・空・入らない縁
    let s = with(&["H= ⦃(x,y)∣x>=0,y>=0⦄", "N= ⦃(x,y)∣x>=1,x<=0,y=0⦄", "O= ⦃(x,y)∣abs(x)+ abs(y)<1⦄"]);
    assert!(s.error("@choicemax(x∈H) (1,1)*x").contains("最大値は無い"));
    assert!(s.error("@choicemax(x∈N) (1,1)*x").contains("空"));
    assert!((value(&s, "@choicemax(x∈H) (-1,-1)*x").0).abs() < 1e-9);
    // 開いた集合では、最大値を取ると言わない
    if let Ok(k) = s.read("@choicemax(x∈O) (2,1)*x") {
        assert!(!k.contains("最大値になるのは"), "{k}");
    }
}

#[test]
fn a_slider_in_the_direction() {
    let s = with(&[DIAMOND]).slider("c", 4.0);
    let k = s.read("@choicemax(x∈D) (2,c)*x").unwrap();
    assert!(k.contains("(0, 1) の 1 点だけ"), "{k}");
    // スライダーの 2 倍が向きに入る m(b) = max(b, 4)
    let s = s.def("m(b)= @choicemax(x∈D) (b,c)*x");
    for (row, want) in [("m(1)=4", true), ("m(9)=9", true), ("m(1)=1", false)] {
        assert!(s.read(row).unwrap().contains(if want { "成り立つ（真）" } else { "成り立たない（偽）" }), "{row}");
    }
    assert!(s.used_sliders("@choicemax(x∈D) (2,c)*x").unwrap().contains(&"c".to_string()));
}
