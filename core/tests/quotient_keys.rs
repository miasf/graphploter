//! 商と数の集合のキー（文書 27 の NQ6）が入れる式を、計算エンジンが読んで描けること。文は `web/src/lib/keyboardCoverage.test.ts` の表と同じ。
//! 文書 27 の「芯のテスト」の表のうち、行の答えとしてはまだ無かったものと、伸ばした有理数で割った商 ℝ/aℚ もここで見る。答えは手で計算した値
#[path = "common/view.rs"]
mod view;

use graph_core::scene::Scene;
use view::{points, Sheet};

fn sheet(rows: &[&str]) -> Sheet {
    let mut s = Sheet::new(rows);
    s.view = [-5.0, 5.0, -5.0, 5.0, -5.0, 5.0];
    s
}

fn has(text: &str, parts: &[&str]) {
    for p in parts {
        assert!(text.contains(p), "「{text}」に「{p}」が無い");
    }
}

fn drawn(s: &Scene) -> bool {
    s.points.iter().chain(&s.lines).chain(&s.fills).any(|l| !l.is_empty())
}

#[test]
fn every_key_draws_its_row() {
    for (row, words) in [
        ("ℝ/6ℤ", &["周の長さ 6", "円"][..]),
        ("ℚ/ℤ", &["有理数の点"]),
        ("ℝ/ℚ", &["割る側が詰まっている"]),
        ("ℝ^(2)/ℤ^(2)", &["トーラス"]),
        ("ℝ^(2)/⟨(2,0),(1,3)⟩", &["トーラス"]),
        ("ℝ^(2)/(ℤ×⦃0⦄)", &["円柱"]),
        ("ℂ/(ℤ+iℤ)", &["トーラス"]),
        ("ℤ/12ℤ", &["12 個"]),
        ("ℤ/4ℤ×ℤ/5ℤ", &["20 個"]),
        ("ℤ^(2)/⟨(2,1),(0,3)⟩", &["6 個"]),
        ("[2]_(ℝ/6ℤ)", &["の類"]),
        ("[(2,3)]_(ℝ^(2)/ℤ^(2))", &["の類"]),
        ("[0]_(ℝ/ℤ)=[2]_(ℝ/ℤ)", &["同じ類"]),
        ("d([0]_(ℝ/ℤ),[2]_(ℝ/ℤ))", &["= 0"]),
        ("[(t,2t)]_(ℝ^(2)/ℤ^(2))", &["直線", "閉じ"]),
        ("[0,1]×[-1,1]/((0,t)∼(1,-t))", &["メビウスの帯"]),
        ("[0,1]×[-1,1]/((0,t)∼(1,t))", &["円柱"]),
        ("[0,1]/⦃0,1⦄", &["円"]),
        ("[0,1]^(2)/((0,v)∼(1,v),(u,0)∼(u,1))", &["トーラス"]),
        ("[0,1]^(2)/((0,v)∼(1,v),(u,0)∼(1-u,1))", &["クラインの壺"]),
        ("[0,1]^(2)/((0,v)∼(1,1-v),(u,0)∼(1-u,1))", &["射影平面"]),
        ("S^(2)/(p∼-p)", &["射影平面"]),
        ("S^(1)/(p∼-p)", &["円"]),
        ("S^(2)", &["球面"]),
        ("D^(2)", &["円板"]),
        ("S^(1)×S^(1)", &["トーラス"]),
        ("D^(2)/∂D^(2)", &["球面"]),
        ("[0,1]^(2)/∂[0,1]^(2)", &["球面"]),
        ("ℝ/(x∼-x)", &["半直線"]),
        ("ℝ/(x∼x+1)", &["円"]),
        ("3ℤ+1", &["3"]),
        ("2ℤ", &["2"]),
        ("2ℕ", &["2"]),
        ("2ℤ+3ℤ", &["ℤ"]),
        ("ℤ+iℤ", &["格子"]),
        ("ℤ @gauss(i)", &["格子"]),
        ("(1,0)ℤ+(0,2)ℤ", &["格子"]),
        ("⦃(t,t^(2))∣t∈ℚ⦄", &["有理数"]),
        ("⦃(t,t^(2))∣t∉ℚ⦄", &["無理数", "稠密"]),
    ] {
        for solid in [false, true] {
            let s = if solid { sheet(&[row]).solid() } else { sheet(&[row]) };
            let scene = s.scene(0);
            has(&format!("{row}: {} {}", scene.kind, scene.notes.join(" ")), words);
            assert!(drawn(&scene), "{row} が何も描かない（3D: {solid}）");
        }
    }
}

/// 文書 27 の 4 章の表の最後の行: Λ = ⟨1, τ⟩、τ = 1/2 + i/4、p − q = 0.49 + 0.49τ = 0.735 + 0.1225i。
/// 係数を丸めると 0 だが、いちばん近い格子点は τ で、差は 0.235 − 0.1275i、長さ √(0.05522500 + 0.01625625) = √0.07148125 = 0.267360…
/// （0 までは 0.745…、1 までは 0.291…）
#[test]
fn the_nearest_lattice_point_is_not_the_rounded_one() {
    let x = "ℂ/(ℤ+(1/2+i/4)ℤ)";
    let want = 0.07148125f64.sqrt();
    let kind = sheet(&[&format!("[0.49+0.49(1/2+i/4)]_({x})=[0]_({x})")]).kind(0);
    has(&kind, &["違う類", "平らな距離 0.267"]);
    let s = sheet(&[&format!("d([0]_({x}),[0.49+0.49(1/2+i/4)]_({x}))")]).set("view", "cover").scene(0);
    let ways: Vec<_> = s.lines.iter().flat_map(points).filter(|p| p[0].is_finite()).collect();
    assert!(ways.iter().any(|p| ways.iter().any(|q| ((p[0] - q[0]).hypot(p[1] - q[1]) - want).abs() < 1e-9)), "{}", s.kind);
    has(&s.kind, &["0.267"]);
}

/// aℚ（a ≠ 0 が有理数）は ℚ と同じ集合。√2ℚ は違い、√8 = 2√2 を含み、1 を含まない
#[test]
fn stretched_rationals_on_the_dividing_side() {
    for (row, want) in [
        ("[1/3]_(ℝ/2ℚ)=[0]_(ℝ/2ℚ)", "同じ類"),
        ("[ sqrt(2)]_(ℝ/2ℚ)=[0]_(ℝ/2ℚ)", "違う類"),
        ("[ sqrt(8)]_(ℝ/ sqrt(2)ℚ)=[0]_(ℝ/ sqrt(2)ℚ)", "同じ類"),
        ("[1]_(ℝ/ sqrt(2)ℚ)=[0]_(ℝ/ sqrt(2)ℚ)", "違う類"),
        ("[ sqrt(6)]_(ℝ/ sqrt(2)ℚ)=[ sqrt(2)]_(ℝ/ sqrt(2)ℚ)", "違う類"),
        ("[1]_(ℝ/ sin(1)ℚ)=[0]_(ℝ/ sin(1)ℚ)", "判定できません"),
    ] {
        has(&sheet(&[row]).kind(0), &[want]);
    }
    // 分母 2 までの √2ℚ: [−2, 2] の中は 0, ±√2/2, ±√2。2 つ目の類は、交わらない
    let mut s = sheet(&["ℝ/ sqrt(2)ℚ"]).set("q", 2);
    s.view = [-2.0, 2.0, -2.0, 2.0, -2.0, 2.0];
    let scene = s.scene(0);
    let list: Vec<Vec<f64>> = scene.points.iter().map(|l| points(l).iter().filter(|p| p[0].is_finite()).map(|p| p[0]).collect()).collect();
    assert_eq!(list.len(), 2);
    let mut zero = list[0].clone();
    zero.sort_by(f64::total_cmp);
    let r = 2f64.sqrt();
    assert_eq!(zero.len(), 5, "{zero:?}");
    zero.iter().zip([-r, -r / 2.0, 0.0, r / 2.0, r]).for_each(|(a, b)| assert!((a - b).abs() < 1e-12));
    assert!(!list[0].iter().any(|a| list[1].iter().any(|b| (a - b).abs() < 1e-9)));
    // 0ℚ = {0} で割っても何も重ならない。黙って別の答えを出さない
    has(&sheet(&["ℝ/0ℚ"]).error(0), &["0"]);
    // 平面・複素数は、まだ描けないと言う
    has(&sheet(&["ℂ/2ℚ"]).error(0), &["まだ描けません"]);
}

/// サンプルの題に書いた答え（文書 27 の NQ6）
#[test]
fn what_the_samples_say() {
    // 4 通りの貼り方: j は左右、k は上下の辺の向き
    let square = "[0,1]^(2)/((0,v)∼(1,1/2+j(v-1/2)),(u,0)∼(1/2+k(u-1/2),1))";
    for (j, k, name) in [(1.0, 1.0, "トーラス"), (1.0, -1.0, "クラインの壺"), (-1.0, 1.0, "クラインの壺"), (-1.0, -1.0, "射影平面")] {
        has(&sheet(&[square]).param("j", j).param("k", k).kind(0), &[name]);
    }
    // |det((m, 1), (0, 3))| = 3m 個の類
    for m in 1..=5 {
        has(&sheet(&["ℤ^(2)/⟨(m,1),(0,3)⟩"]).param("m", f64::from(m)).kind(0), &[&format!("（{} 個の類", 3 * m)]);
    }
    // 基底 (n, 1) を替えても、類は同じ: (0.3, 0.4) と (1.3, 0.4)・(0.3, 1.4) は同じ、(0.4, 0.3) は違う
    for n in -3..=3 {
        for (q, want) in [("(1.3,0.4)", "同じ類"), ("(0.3,1.4)", "同じ類"), ("(0.4,0.3)", "違う類")] {
            let x = "ℝ^(2)/⟨(1,0),(n,1)⟩";
            has(&sheet(&[&format!("[(0.3,0.4)]_({x})=[{q}]_({x})")]).param("n", f64::from(n)).kind(0), &[want]);
        }
    }
    // 10 時の 5 時間後は 3 時
    has(&sheet(&["[h+k]_(ℤ/12ℤ)"]).param("h", 10.0).param("k", 5.0).kind(0), &["代表 3"]);
}
