//! 3 つの断面の十字の点の値（文書 30 の DF12）。答えはどれも手計算

use graph_core::{definitions, view_answer, view_settings};

/// 回転・断面を入れた空間の文（点;次元;軸;断面の値;回転;中心）
fn place(at: [f64; 3], dims: usize, axes: [usize; 3], slice: &[f64], rotation: &[(usize, f64)]) -> String {
    let m = dims.max(5);
    let mut rot = vec![0.0; m * (m - 1) / 2];
    for (k, a) in rotation {
        rot[*k] = *a;
    }
    let join = |v: &[f64]| v.iter().map(|x| x.to_string()).collect::<Vec<_>>().join(",");
    let axes: Vec<f64> = axes.iter().map(|a| *a as f64).collect();
    format!("{};{dims};{};{};{};{}", join(&at), join(&axes), join(slice), join(&rot), join(&vec![0.0; m]))
}

/// 行の並び（計算エンジンの文）の 1 行目の、頼みの答えの見出し
fn ask(rows: &[&str], sliders: &[(&str, f64)], args: &str) -> Result<String, String> {
    definitions(&rows.join("\n"));
    view_settings("");
    let names: Vec<&str> = sliders.iter().map(|s| s.0).collect();
    let values: Vec<f64> = sliders.iter().flat_map(|s| [s.1, 0.0]).collect();
    view_answer("slicepoint", args, rows[0], &names.join(","), &values).map(|a| a.head)
}

fn at(rows: &[&str], sliders: &[(&str, f64)], p: [f64; 3]) -> String {
    ask(rows, sliders, &place(p, 3, [0, 1, 2], &[0.0; 3], &[])).unwrap_or_else(|e| panic!("{}: {e}", rows[0]))
}

/// 見出しの種類と値
fn number(head: &str) -> (String, Option<f64>) {
    let part = |key: &str| head.split_once(&format!("\"{key}\":")).map(|(_, r)| r.split([',', '}']).next().unwrap_or("").trim_matches('"').to_string()).unwrap_or_default();
    (part("what"), part("value").parse().ok())
}

#[track_caller]
fn is(head: &str, what: &str, want: f64) {
    let (w, v) = number(head);
    assert_eq!(w, what, "{head}");
    assert!((v.unwrap_or_else(|| panic!("{head}")) - want).abs() < 1e-12, "{head}（{want} のはず）");
}

#[track_caller]
fn region(head: &str, inside: Option<bool>, edge: bool) {
    let flag = inside.map_or("null".to_string(), |b| b.to_string());
    assert_eq!(head, format!("{{\"what\":\"region\",\"value\":null,\"inside\":{flag},\"edge\":{edge}}}"));
}

#[test]
fn functions_of_three_variables() {
    // 1 − (1 + 4 + 0.25)/4 = −0.3125
    is(&at(&["1-(x^(2)+y^(2)+z^(2))/4"], &[], [1.0, 2.0, 0.5]), "value", -0.3125);
    is(&at(&["x y z"], &[], [2.0, 3.0, -4.0]), "value", -24.0);
    // スライダーと、ほかの行の定義
    is(&at(&["a x+y z"], &[("a", 3.0)], [1.0, 2.0, 5.0]), "value", 13.0);
    is(&at(&["g(x,y,z)-1", "g(u,v,s)=u+10v+100s"], &[], [1.0, 2.0, 3.0]), "value", 320.0);
}

#[test]
fn undefined_values_are_not_numbers() {
    let head = at(&["ln(x)+y+z"], &[], [-1.0, 0.0, 0.0]);
    assert_eq!(number(&head), ("value".into(), None), "{head}");
    let head = at(&["1/(x y z)"], &[], [0.0, 1.0, 1.0]);
    assert_eq!(number(&head), ("value".into(), None), "{head}");
}

#[test]
fn surfaces_give_the_difference_of_the_two_sides() {
    is(&at(&["x^(2)+y^(2)+z^(2)=4"], &[], [1.0, 1.0, 1.0]), "sides", -1.0);
    is(&at(&["x^(2)+y^(2)+z^(2)=4"], &[], [2.0, 0.0, 0.0]), "sides", 0.0);
    // z = x² − y²: 面からの高さ 3 − (4 − 1) = 0 と 5 − 3 = 2
    is(&at(&["z=x^(2)-y^(2)"], &[], [2.0, 1.0, 3.0]), "height", 0.0);
    is(&at(&["z=x^(2)-y^(2)"], &[], [2.0, 1.0, 5.0]), "height", 2.0);
}

#[test]
fn solids_say_inside_outside_or_the_edge() {
    let ball = ["x^(2)+y^(2)+z^(2)≤1"];
    region(&at(&ball, &[], [0.5, 0.5, 0.5]), Some(true), false);
    region(&at(&ball, &[], [0.9, 0.5, 0.0]), Some(false), false);
    // 境目の上（0.36 + 0.64 は丸めで 1 にならないことがある）は、中とも外とも言わない
    region(&at(&ball, &[], [0.6, 0.8, 0.0]), None, true);
    region(&at(&["x^(2)+y^(2)+z^(2)<1"], &[], [0.0, 0.0, 1.0]), None, true);
    // 2 つの立体の共通部分: 片方の外なら、もう片方の境目の上でも外
    let both = ["x^(2)+y^(2)≤1,y^(2)+z^(2)≤1"];
    region(&at(&both, &[], [0.5, 0.5, 0.5]), Some(true), false);
    region(&at(&both, &[], [1.0, 0.0, 2.0]), Some(false), false);
    region(&at(&both, &[], [0.0, 0.0, 1.0]), None, true);
}

#[test]
fn sets_written_with_conditions_and_names() {
    let shell = ["⦃(x,y,z)∣(1≤x^(2)+y^(2)+z^(2))∧(x^(2)+y^(2)+z^(2)≤4)⦄"];
    region(&at(&shell, &[], [0.5, 0.0, 0.0]), Some(false), false);
    region(&at(&shell, &[], [1.5, 0.0, 0.0]), Some(true), false);
    region(&at(&shell, &[], [0.0, 2.5, 0.0]), Some(false), false);
    let union = ["⦃(x,y,z)∣(x^(2)+y^(2)+z^(2)≤1)∨((x-3)^(2)+y^(2)+z^(2)≤1)⦄"];
    region(&at(&union, &[], [3.5, 0.0, 0.0]), Some(true), false);
    region(&at(&union, &[], [1.5, 0.0, 0.0]), Some(false), false);
    region(&at(&["x^(2)+y^(2)+z^(2)≤r"], &[("r", 4.0)], [1.0, 1.0, 1.0]), Some(true), false);
}

#[test]
fn rotation_and_hidden_coordinates_are_the_same_as_the_picture() {
    let turn = std::f64::consts::FRAC_PI_2;
    // xy の回転 90°（番号 0 の組）: 図の点 (0, 2) は、元の (2, 0) か (−2, 0) を回した所。x² の値は 4、y² の値は 0
    is(&ask(&["x^(2)+z-z+y-y"], &[], &place([0.0, 2.0, 0.0], 3, [0, 1, 2], &[0.0; 3], &[(0, turn)])).unwrap(), "value", 4.0);
    // 4 次元の球 x²+y²+z²+w² = 4 の w = 1 の断面は、半径 √3 の球
    let four = |w: f64, p: [f64; 3]| ask(&["x^(2)+y^(2)+z^(2)+w^(2)≤4"], &[], &place(p, 4, [0, 1, 2], &[0.0, 0.0, 0.0, w], &[])).unwrap();
    region(&four(1.0, [1.7, 0.0, 0.0]), Some(true), false);
    region(&four(1.0, [1.8, 0.0, 0.0]), Some(false), false);
    region(&four(0.0, [1.8, 0.0, 0.0]), Some(true), false);
    // 軸の入れ替え: 横に z・奥に x・縦に y
    is(&ask(&["x+10y+100z"], &[], &place([1.0, 2.0, 3.0], 3, [2, 0, 1], &[0.0; 3], &[])).unwrap(), "value", 132.0);
}

/// 集合の書き方の立体も、yz・zx 平面では座標が入れ替わって読まれない（前は横・奥・縦の順に当てていた）
#[test]
fn sets_keep_their_coordinates_on_every_plane() {
    // x² + y² ≤ 1 かつ y² + z² ≤ 1 の、点 (x, y, z) = (0.9, 0.1, 0.9) は中、(0.1, 0.9, 0.9) は外（y² + z² = 1.62）
    for row in [
        "x^(2)+y^(2)≤1,y^(2)+z^(2)≤1",
        "⦃(x,y,z)∣(x^(2)+y^(2)≤1)∧(y^(2)+z^(2)≤1)⦄",
        "⦃(u,v,s)∣(u^(2)+v^(2)≤1)∧(v^(2)+s^(2)≤1)⦄",
        "A∩B",
    ] {
        let rows = [row, "A=⦃(x,y,z)∣x^(2)+y^(2)≤1⦄", "B=⦃(x,y,z)∣y^(2)+z^(2)≤1⦄"];
        for axes in [[0, 1, 2], [1, 2, 0], [2, 0, 1]] {
            for (p, inside) in [([0.9, 0.1, 0.9], true), ([0.1, 0.9, 0.9], false), ([0.9, 0.9, 0.1], false)] {
                // 図の座標（横, 奥, 縦）に並べた点
                let shown = axes.map(|a: usize| p[a]);
                region(&ask(&rows, &[], &place(shown, 3, axes, &[0.0; 3], &[])).unwrap_or_else(|e| panic!("{row}: {e}")), Some(inside), false);
            }
        }
    }
}

#[test]
fn other_rows_are_refused() {
    for row in ["(cos(t),sin(t),t)", "(x,y,z)"] {
        assert!(ask(&[row], &[], &place([0.0; 3], 3, [0, 1, 2], &[0.0; 3], &[])).is_err(), "{row}");
    }
    assert!(ask(&["x+y+z"], &[], "0,0,0;3").is_err());
    assert!(ask(&["x+y+z"], &[], &place([f64::NAN, 0.0, 0.0], 3, [0, 1, 2], &[0.0; 3], &[])).is_err());
}
