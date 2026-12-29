//! 閉じた形式と完全な形式（文書 39 の WF8）: 「ω は閉形式」「ω は完全形式」・ω ∈ ker d・ω ∈ im d・∃η (ω = dη)・$H^k_{\mathrm{dR}}(M)$。
//! 文は `latexToText` の出力（LaTeX からの読みは web/src/lib/latexClosedForms.test.ts）。答えは手計算。真の例と同じ数だけ、符号・係数・範囲を 1 つ変えた偽の例を置く。

#[path = "common/view.rs"]
mod view;

use graph_core::eval::Params;
use graph_core::scene::{Part, Write};
use std::collections::{BTreeMap, BTreeSet};
use view::Sheet;

const TRUE: &str = "成り立つ（真）";
const FALSE: &str = "成り立たない（偽）";
const UNSURE: &str = "決められません";

fn sheet(rows: &[&str], ps: &[(&str, f64)]) -> Sheet {
    ps.iter().fold(Sheet::new(rows), |s, (n, v)| s.param(n, *v))
}

fn kind(rows: &[&str]) -> String {
    sheet(rows, &[]).kind(rows.len() - 1)
}

/// 種類の文と、式の下の注
fn told(rows: &[&str], ps: &[(&str, f64)]) -> (String, String) {
    let scene = sheet(rows, ps).scene(rows.len() - 1);
    (scene.kind, scene.notes.join("\n"))
}

fn error(rows: &[&str]) -> String {
    sheet(rows, &[]).error(rows.len() - 1)
}

fn value(rows: &[&str]) -> Result<f64, String> {
    let params = Params::new();
    let mut own = [rows[rows.len() - 1].to_string()];
    let _defs = graph_core::generic::install(&rows.join("\n"), &mut own, &params)?;
    graph_core::equation::eval_constant_with(&own[0], &params).map(|v| v.0)
}

/// 形式と、範囲の行（あれば）を決めて、同じことを言う書き方の全部
fn ways(w: &str, set: Option<&str>, degree: usize) -> (Vec<String>, Vec<String>) {
    let _ = w;
    match set {
        None => (
            vec!["{omega} は閉形式".into(), "{omega} は閉じている".into(), "{omega} ∈ @ker d".into(), format!("{{omega}} ∈ @ker d_{degree}"), "{omega} isclosed".into()],
            vec![
                "{omega} は完全形式".into(),
                "{omega} は完全".into(),
                "{omega} ∈ Im d".into(),
                format!("{{omega}} ∈ Im d_{}", degree - 1),
                "@exists({eta}) {omega} =d {eta}".into(),
                "@exists({eta}) d {eta} = {omega}".into(),
                "{omega} isexact".into(),
            ],
        ),
        Some(m) => (
            vec![format!("{{omega}} は {m} 上で閉形式"), format!("{{omega}} ∈ @ker (d;{degree};{m})")],
            vec![
                format!("{{omega}} は {m} 上で完全形式"),
                format!("{m} 上で {{omega}} は完全形式"),
                format!("{{omega}} ∈ Im (d;{};{m})", degree - 1),
                format!("@exists({{eta}}∈{{Omega}} ^({})) ({m}) ( {{omega}} =d {{eta}} )", degree - 1),
                format!("{{omega}} isexacton {m}"),
            ],
        ),
    }
}

/// どの書き方でも、閉じているか・完全かの答えが同じ
fn judged(defs: &[&str], set: Option<&str>, degree: usize, closed: bool, exact: bool) -> (String, String) {
    let (a, b) = ways(defs[0], set, degree);
    for (rows, want) in [(a, closed), (b, exact)] {
        for r in rows {
            let mut all = defs.to_vec();
            all.push(&r);
            let k = kind(&all);
            assert!(k.starts_with(if want { TRUE } else { FALSE }), "{all:?}: {k}");
        }
    }
    let last = set.map_or("{omega} は完全形式".to_string(), |m| format!("{{omega}} は {m} 上で完全形式"));
    let mut all = defs.to_vec();
    all.push(&last);
    told(&all, &[])
}

const TURN: &str = "{omega}=((-y dx+x dy)/(x^(2)+y^(2)))";
const RADIAL: &str = "{omega}=((x dx+y dy)/(x^(2)+y^(2)))";
const SOLID: &str = "{omega}=((x dy∧dz+y dz∧dx+z dx∧dy)/((x^(2)+y^(2)+z^(2))^(3/2)))";

// ---- 1・2: 定義のままの書き方と、η ----

#[test]
fn a_potential_is_shown_and_checked() {
    for (w, degree, eta) in [
        ("(2x+y) dx+x dy", 1, "η = x²+xy "),
        ("y dx+x dy", 1, "η = xy "),
        ("y z dx+x z dy+x y dz", 1, "η = xyz "),
        ("cos(x) dx", 1, "η = sin x "),
        ("3x^(2) y dx+(x^(3)+2y) dy", 1, "η = "),
        ("e^(x y)(y dx+x dy)", 1, "η = "),
        ("dx∧dy", 2, "η = x dy "),
        ("2 x dx∧dy", 2, "η = x² dy "),
        ("x dy∧dz+y dz∧dx-2z dx∧dy", 2, "η = "),
        ("dx∧dy∧dz", 3, "η = x dy∧dz "),
        ("dx_1∧dx_2+dx_3∧dx_4", 2, "η = "),
        ("x_1 dx_1∧dx_2∧dx_3∧dx_4", 4, "η = "),
        ("p dq+q dp", 1, "η = "),
        ("2r dr+d {theta}", 1, "η = "),
    ] {
        let def = format!("{{omega}}={w}");
        let (k, notes) = judged(&[&def], None, degree, true, true);
        assert!(k.contains(eta) && k.contains("dη = ω"), "{w}: {k}");
        assert!(notes.contains("範囲: 係数が定義される点すべて（どの点でも決まる）") && notes.contains("もう一度微分して ω に戻る"), "{w}: {notes}");
        assert!(notes.contains(if degree == 1 { "定数を足した分" } else { "dζ" }), "{w}: {notes}");
    }
}

/// 係数か符号を 1 つ変えると、閉じていない
#[test]
fn a_changed_coefficient_breaks_it() {
    for (w, degree, d) in [
        ("(2x+y) dx+2x dy", 1, "dω = dx∧dy"),
        ("y dx-x dy", 1, "dω = −2 dx∧dy"),
        ("y z dx+x z dy-x y dz", 1, "dω = "),
        ("y cos(x) dx", 1, "dω = "),
        ("3x^(2) y dx+(x^(3)+2x) dy", 1, "dω = 2 dx∧dy"),
        ("e^(x y)(y dx-x dy)", 1, "dω"),
        ("x dy∧dz+y dz∧dx-z dx∧dy", 2, "dω = dx∧dy∧dz"),
        ("x_3 dx_1∧dx_2", 2, "dω"),
        ("p dq-q dp", 1, "dω"),
        ("r d {theta}", 1, "dω"),
        ("x dy", 1, "dω = dx∧dy"),
        ("z dx∧dy", 2, "dω = dx∧dy∧dz"),
    ] {
        let def = format!("{{omega}}={w}");
        let (k, notes) = judged(&[&def], None, degree, false, false);
        assert!(k.contains("閉じていない") && k.contains(d), "{w}: {k}");
        assert!(notes.contains("範囲: "), "{w}: {notes}");
    }
}

/// 0 でない点と値も言う
#[test]
fn a_point_where_it_fails_is_inside_the_place() {
    // x > 5 の所だけなら、外れる点もそこから
    let k = kind(&["{omega}=x y dx", "M=⦃(x,y)∣x>5⦄", "{omega} は M 上で閉形式"]);
    assert!(k.starts_with(FALSE) && k.contains("dω = −x dx∧dy"), "{k}");
    // x = 11/2 の点。係数は −5.5
    assert!(k.contains("(x, y) = (11/2, 0) で、dx∧dy の係数が −5.5"), "{k}");
}

#[test]
fn negations_and_pairs_of_words() {
    let e = "{omega}=(2x+y) dx+x dy";
    let n = "{omega}=y dx-x dy";
    for (w, row, want) in [
        (e, "{omega} は閉形式でない", FALSE),
        (n, "{omega} は閉形式ではない", TRUE),
        (n, "{omega} は閉じていない", TRUE),
        (e, "{omega} ∉ @ker d", FALSE),
        (e, "{omega} は完全形式でない", FALSE),
        (n, "{omega} ∉ Im d", TRUE),
        (n, "¬ @exists({eta}) {omega} =d {eta}", TRUE),
        (e, "¬ @exists({eta}) {omega} =d {eta}", FALSE),
        (TURN, "{omega} は閉じているが完全でない", TRUE),
        (RADIAL, "{omega} は閉じているが完全でない", FALSE),
        (n, "{omega} は閉じているが完全でない", FALSE),
        (TURN, "{omega} は閉形式だが完全形式ではない", TRUE),
        (e, "{omega} は閉形式かつ完全形式", TRUE),
        (TURN, "{omega} は閉形式かつ完全形式", FALSE),
        (TURN, "{omega} isnotexact", TRUE),
    ] {
        let k = kind(&[w, row]);
        assert!(k.starts_with(want), "{w} / {row}: {k}");
    }
    // 名前を付けずに、式のまま。∧ の入った文も
    assert!(kind(&["y dx+x dy は完全形式"]).starts_with(TRUE));
    assert!(kind(&["@exists({eta}) dx∧dy=d {eta}"]).starts_with(TRUE));
    assert!(kind(&["dx∧dy ∈ Im d"]).starts_with(TRUE));
    assert!(kind(&["x dy は完全形式"]).starts_with(FALSE));
    assert!(kind(&["{alpha}=y dx+x dy", "{beta}=x dy", "{alpha}-{beta} は閉形式"]).starts_with(FALSE));
    // η の代わりの文字
    assert!(kind(&[e, "@exists(f) {omega} =df"]).contains("f = x²+xy"));
    assert!(kind(&[e, "@exists(g) {omega} =d g"]).contains("g = x²+xy"));
}

/// 次数の合わない書き方
#[test]
fn degrees_must_match() {
    let w = "{omega}=(2x+y) dx+x dy";
    for (row, want) in [("{omega} ∈ @ker d_2", FALSE), ("{omega} ∈ Im d_1", FALSE), ("{omega} ∉ Im d_1", TRUE), ("@exists({eta}∈{Omega} ^(1)) (ℝ^(2)) ( {omega} =d {eta} )", FALSE), ("{omega} ∈ Im d_0", TRUE)] {
        let k = kind(&[w, row]);
        assert!(k.starts_with(want), "{row}: {k}");
    }
}

/// 原始関数が式で書けないときは、積分の形
#[test]
fn an_integral_form_when_no_formula_exists() {
    for w in ["e^(-x^(2)) dx", "e^(-x^(2)) dx+dy", "e^(-x^(2)) dx∧dy", "sin(x^(2)) dx∧dy+dy∧dz"] {
        let def = format!("{{omega}}={w}");
        let (k, notes) = told(&[&def, "{omega} は完全形式"], &[]);
        assert!(k.starts_with(TRUE) && k.contains('∫') || k.contains("dη = ω"), "{w}: {k}");
        assert!(notes.contains("式のまま確かめ"), "{w}: {notes}");
    }
    // 偽の相手
    assert!(kind(&["{omega}=e^(-x^(2)) dx+x dy", "{omega} は完全形式"]).starts_with(FALSE));
}

#[test]
fn sliders_and_constants() {
    let w = "{omega}=a y dx+x dy";
    let row = "{omega} は完全形式";
    let k = told(&[w, row], &[("a", 1.0)]).0;
    assert!(k.starts_with(TRUE) && k.contains("a = 1 のとき"), "{k}");
    let k = told(&[w, row], &[("a", 1.01)]).0;
    assert!(k.starts_with(FALSE) && k.contains("a = 1.01 のとき"), "{k}");
    // どの a でも
    let k = told(&["{omega}=a y dx+a x dy", row], &[("a", 1.01)]).0;
    assert!(k.starts_with(TRUE) && k.contains("axy") && !k.contains("のとき"), "{k}");
    // べきの指数が −1 になる所では、別の η
    let p = "{omega}=x^(n) dx";
    let k = told(&[p, row], &[("n", 2.0)]).0;
    assert!(k.starts_with(TRUE), "{k}");
    let k = told(&[p, row], &[("n", -1.0)]).0;
    assert!(k.starts_with(TRUE) && k.contains("ln"), "{k}");
}

// ---- 3: 穴 ----

#[test]
fn periods_around_points() {
    let (k, notes) = judged(&[TURN], None, 1, true, false);
    assert!(k.contains("原点のまわりの円 x² + y² = 1 を回る積分が 2π"), "{k}");
    assert!(notes.contains("範囲: 係数が定義される点すべて（x²+y² ≠ 0）"), "{notes}");
    let (k, _) = judged(&[RADIAL], None, 1, true, true);
    assert!(k.contains("ln(x²+y²)"), "{k}");
    // 中心と倍率を変えて
    for (w, value) in [
        ("((-(y-2) dx+(x+1) dy)/((x+1)^(2)+(y-2)^(2)))", "2π"),
        ("((3y dx-3x dy)/(x^(2)+y^(2)))", "−6π"),
        ("((-y dx+x dy)/(x^(2)+4y^(2)))", "π"),
        ("((-y dx+x dy)/(x^(2)+y^(2)))+2x dx", "2π"),
        ("((x dy-y dx)/(5(x^(2)+y^(2))))", "2π/5"),
    ] {
        let def = format!("{{omega}}={w}");
        let (k, _) = judged(&[&def], None, 1, true, false);
        assert!(k.contains(&format!("積分が {value}で")) || k.contains(&format!("積分が {value} で")), "{w}: {k}");
    }
    // 穴があっても、周期が 0 なら完全
    for w in ["((x dx+4y dy)/(x^(2)+4y^(2)))", "((y^(2)-x^(2))/((x^(2)+y^(2))^(2))) dx-((2x y)/((x^(2)+y^(2))^(2))) dy", "((x dx+y dy)/((x^(2)+y^(2))^(2)))", "((dx)/(x))+((dy)/(y))", "((x dx+y dy+z dz)/((x^(2)+y^(2)+z^(2))^(3/2)))"] {
        let def = format!("{{omega}}={w}");
        let (_, notes) = judged(&[&def], None, 1, true, true);
        assert!(notes.contains("範囲: 係数が定義される点すべて（x"), "{w}: {notes}");
    }
}

/// 穴ごとに、別の道
#[test]
fn every_hole_has_its_own_path() {
    let two = |a: &str, b: &str| format!("{{omega}}=(({a}((x+1) dy-y dx))/((x+1)^(2)+y^(2)))+(({b}((x-1) dy-y dx))/((x-1)^(2)+y^(2)))");
    let (k, notes) = told(&[&two("", "2"), "{omega} は完全形式"], &[]);
    assert!(k.starts_with(FALSE), "{k}");
    assert!(notes.contains("点 (−1, 0) のまわりの円 (x + 1)² + y² = 1 → 2π") && notes.contains("点 (1, 0) のまわりの円 (x − 1)² + y² = 1 → 4π"), "{notes}");
    // 大きい輪の積分は 0 でも、穴ごとには 0 でない
    let (k, notes) = told(&[&two("", "-"), "{omega} は完全形式"], &[]);
    assert!(k.starts_with(FALSE), "{k}");
    assert!(notes.contains("→ 2π") && notes.contains("→ −2π"), "{notes}");
}

/// 範囲を狭くすると、完全になる
#[test]
fn the_place_decides() {
    for (set, exact) in [
        ("M=⦃(x,y)∣x>0⦄", true),
        ("M=⦃(x,y)∣y<0⦄", true),
        ("M=⦃(x,y)∣(x-3)^(2)+y^(2)<=1⦄", true),
        ("M=(1,2)×(-1,1)", true),
        ("M=⦃(x,y)∣x+y>1⦄", true),
        ("M=ℝ^(2)∖⦃(0,0)⦄", false),
        ("M=(ℝ^(2)∖⦃(0,0)⦄)", false),
        ("M=ℝ^(2)∖⦃(x,y)∣x^(2)+y^(2)<=1⦄", false),
        ("M=⦃(x,y)∣x^(2)+y^(2)>1⦄", false),
        ("M=⦃(x,y)∣1<x^(2)+y^(2)<4⦄", false),
        ("M=⦃(x,y)∣(x,y)≠(0,0)⦄", false),
        ("M=⦃(x,y)∣x^(2)+y^(2)<9⦄∖⦃(0,0)⦄", false),
        ("M=ℝ^(2)∖([-1,1]×[-1,1])", false),
        ("M=ℝ^(2)∖⦃(0,0),(3,0)⦄", false),
    ] {
        let k = kind(&[TURN, set, "{omega} は M 上で完全形式"]);
        assert!(k.starts_with(if exact { TRUE } else { FALSE }), "{set}: {k}");
        // 閉じているのは、どこでも同じ
        assert!(kind(&[TURN, set, "{omega} は M 上で閉形式"]).starts_with(TRUE), "{set}");
    }
    let defs = [TURN, "M=ℝ^(2)∖⦃(0,0)⦄"];
    let (_, notes) = judged(&defs, Some("M"), 1, true, false);
    assert!(notes.contains("範囲: M = ℝ² ∖ {(0, 0)}"), "{notes}");
    judged(&[TURN, "M=⦃(x,y)∣x>1⦄"], Some("M"), 1, true, true);
    // 名前の円板を抜く。スライダーで動く円板
    let d = "D=⦃(x,y)∣(x-c)^(2)+y^(2)<=1⦄";
    let row = "{omega} は ℝ^(2)∖D 上で完全形式";
    assert!(told(&[TURN, d, row], &[("c", 0.5)]).0.starts_with(FALSE));
    let s = sheet(&[TURN, d, row], &[("c", 2.0)]);
    assert!(s.error(2).contains("原点 (0, 0)"), "{}", s.error(2));
}

/// 形式の決まらない点が範囲にあれば、答えない
#[test]
fn undefined_points_are_refused() {
    let e = error(&[TURN, "{omega} は ℝ^(2) 上で完全形式"]);
    assert!(e.contains("原点 (0, 0)") && e.contains("抜いて"), "{e}");
    let e = error(&[TURN, "M=ℝ^(2)∖⦃(1,0)⦄", "{omega} は M 上で閉形式"]);
    assert!(e.contains("原点 (0, 0)"), "{e}");
    let e = error(&["{omega}=((dx)/(x-1))", "M=(0,3)", "{omega} は M 上で完全形式"]);
    assert!(e.contains("点 (1)"), "{e}");
    assert!(kind(&["{omega}=((dx)/(x-1))", "M=(1,3)", "{omega} は M 上で完全形式"]).contains("ln(x−1)"));
}

#[test]
fn spheres_and_lines_in_space() {
    let (k, _) = judged(&[SOLID], None, 2, true, false);
    assert!(k.contains("原点のまわりの球面 x² + y² + z² = 1 を回る積分が 4π"), "{k}");
    // 中心・符号を変えて
    let k = kind(&["{omega}=-((x dy∧dz+y dz∧dx+(z-1) dx∧dy)/((x^(2)+y^(2)+(z-1)^(2))^(3/2)))", "{omega} は完全形式"]);
    assert!(k.starts_with(FALSE) && k.contains("−4π") && k.contains("点 (0, 0, 1)"), "{k}");
    // 上半分だけなら、穴が無い
    assert!(kind(&[SOLID, "M=⦃(x,y,z)∣z>0⦄", "{omega} は M 上で完全形式"]).starts_with(TRUE));
    // 直線のまわり
    let (k, _) = judged(&["{omega}=((x dy-y dx)/(x^(2)+y^(2)))+z dz"], None, 1, true, false);
    assert!(k.contains("2π") && k.contains("直線 x = 0, y = 0"), "{k}");
    let (k, _) = judged(&["{omega}=((y dz-z dy)/(y^(2)+z^(2)))"], None, 1, true, false);
    assert!(k.contains("2π"), "{k}");
    // 斜めの直線 x = z, y = 0 のまわり
    let k = kind(&["{omega}=(((x-z) dy-y (dx-dz))/((x-z)^(2)+y^(2)))", "{omega} は完全形式"]);
    assert!(k.starts_with(FALSE) && k.contains("2π"), "{k}");
    // 空間から直線を抜いても、2 次の形式は完全
    assert!(kind(&["{omega}=((x dx+y dy)/(x^(2)+y^(2)))∧dz", "{omega} は完全形式"]).starts_with(TRUE));
    // 点を抜いた空間の 1 次の形式は、どれも完全
    judged(&["{omega}=((x dx+y dy+z dz)/(x^(2)+y^(2)+z^(2)))"], None, 1, true, true);
}

/// 4 次元の点のまわりの 3 次元の球面（面積 2π²）
#[test]
fn a_point_in_four_dimensions() {
    let w = |s: &str| format!("{{omega}}=((x_1 dx_2∧dx_3∧dx_4-x_2 dx_1∧dx_3∧dx_4+x_3 dx_1∧dx_2∧dx_4{s}x_4 dx_1∧dx_2∧dx_3)/((x_1^(2)+x_2^(2)+x_3^(2)+x_4^(2))^(2)))");
    let k = kind(&[&w("-"), "{omega} は完全形式"]);
    assert!(k.starts_with(FALSE) && k.contains("積分が 2π²"), "{k}");
    let k = kind(&[&w("+"), "{omega} は完全形式"]);
    assert!(k.starts_with(FALSE) && k.contains("閉じていない"), "{k}");
}

/// 平面の 2 次の形式は、穴があっても完全（H² = 0）
#[test]
fn top_forms_of_the_punctured_plane() {
    for w in ["((dx∧dy)/(x^(2)+y^(2)))", "((dx∧dy)/((x^(2)+y^(2))^(2)))", "((x dx∧dy)/(x^(2)+y^(2)))"] {
        let def = format!("{{omega}}={w}");
        let (k, notes) = judged(&[&def], None, 2, true, true);
        assert!(notes.contains("x²+y² ≠ 0"), "{w}: {k} {notes}");
    }
}

/// 決められないときは、完全でないとは言わない
#[test]
fn unknown_is_not_false() {
    // 符号の変わらない形の分からない所で決まらない係数
    for w in ["((dx)/(x^(4)+y^(4)-1))+((dy)/(x^(4)+y^(4)-1))", "tan(x) dx+((y^(3) dy)/(sin(y)+x))"] {
        let def = format!("{{omega}}={w}");
        let k = kind(&[&def, "{omega} は完全形式"]);
        assert!(k.starts_with(FALSE) && k.contains("閉じていない") || k.starts_with(UNSURE), "{w}: {k}");
    }
    let k = kind(&["{omega}=((-y dx+x dy)/(x^(2)+y^(2)))+e^(-x^(2)) dx", "{omega} は完全形式"]);
    assert!(k.starts_with(FALSE) && k.contains("2π"), "{k}");
}

/// 原始関数の書けない項があっても、穴のまわりの周期はちょうどの値で決まる
#[test]
fn a_smooth_rest_does_not_change_the_period() {
    let w = |rest: &str| format!("{{omega}}=((-y dx+x dy)/(x^(2)+y^(2))){rest}");
    for (rest, want) in [("+e^(-x^(2)) dx", FALSE), ("+sin(y^(2)) dy", FALSE), ("+((y dx-x dy)/(x^(2)+y^(2)))+cos(x) dx", TRUE)] {
        let k = kind(&[&w(rest), "{omega} は完全形式"]);
        assert!(k.starts_with(want) && (want == TRUE || k.contains("積分が 2π で")), "{rest}: {k}");
    }
    // 円周の上で決まらない形式
    let k = kind(&["{omega}=((x dx+y dy)/(1-x^(2)-y^(2)))", "{omega} は完全形式"]);
    assert!(k.starts_with(TRUE) && k.contains("ln|"), "{k}");
}

/// 複素の形式は、実部と虚部の両方で
#[test]
fn complex_forms() {
    let z = "z=x+i y";
    let k = kind(&[z, "((dz)/(z)) は完全形式"]);
    assert!(k.starts_with(FALSE) && k.contains("2πi"), "{k}");
    assert!(kind(&[z, "z dz は完全形式"]).starts_with(TRUE));
    assert!(kind(&[z, "((dz)/(z^(2))) は完全形式"]).starts_with(TRUE));
    assert!(kind(&[z, "z dz は閉形式"]).starts_with(TRUE));
}

/// 微分形式でないもの・ほかの読み方の行には触らない
#[test]
fn other_rows_keep_their_reading() {
    for row in ["x は閉形式", "3 は完全形式"] {
        assert!(error(&[row]).contains("微分形式"), "{row}");
    }
    // 行列の核と像・∃ の数の文
    assert_eq!(value(&["A=⟦1,2;2,4⟧", "@dim @ker A"]), Ok(1.0));
    assert!(kind(&["@exists(x) x^(2)=2"]).contains('真'));
    assert!(!sheet(&["d=⟦1,2;2,4⟧", "@ker d"], &[]).read(1).is_ok_and(|l| l.kind.contains("形式")));
    // d という名前のスライダーがあれば、d は微分の印でない
    let s = sheet(&["{omega}=y dx+x dy", "{omega} ∈ @ker d"], &[("d", 2.0)]);
    assert!(!s.read(1).is_ok_and(|l| l.kind.starts_with(TRUE)));
}

// ---- 4: H^k_dR ----

/// 範囲の右辺と、手で数えた次元（k = 0, 1, …）
const PLACES: &[(&str, &[f64])] = &[
    ("ℝ^(2)", &[1.0, 0.0, 0.0]),
    ("ℝ^(2)∖⦃(0,0)⦄", &[1.0, 1.0, 0.0]),
    ("ℝ^(2)∖⦃(0,0),(2,0)⦄", &[1.0, 2.0, 0.0]),
    ("(ℝ^(2)∖⦃(0,0),(2,0),(0,2)⦄)", &[1.0, 3.0, 0.0]),
    ("ℝ^(2)∖⦃(0,0),(0,0)⦄", &[1.0, 1.0, 0.0]),
    ("ℝ^(2)∖⦃(x,y)∣x^(2)+y^(2)<=1⦄", &[1.0, 1.0, 0.0]),
    ("⦃(x,y)∣1<x^(2)+y^(2)<4⦄", &[1.0, 1.0, 0.0]),
    ("⦃(x,y)∣x^(2)+y^(2)<4⦄∖⦃(0,0),(1,0)⦄", &[1.0, 2.0, 0.0]),
    ("⦃(x,y)∣x^(2)+y^(2)<4⦄∖⦃(0,0),(5,0)⦄", &[1.0, 1.0, 0.0]),
    ("ℝ^(2)∖⦃(x,y)∣x=0⦄", &[2.0, 0.0, 0.0]),
    ("⦃(x,y)∣x≠0⦄", &[2.0, 0.0, 0.0]),
    ("ℝ^(2)∖⦃(x,0)∣x<=0⦄", &[1.0, 0.0, 0.0]),
    ("ℝ^(2)∖⦃(x,0)∣0<=x<=1⦄", &[1.0, 1.0, 0.0]),
    ("ℝ^(2)∖⦃(x,y)∣x^(2)+y^(2)=1⦄", &[2.0, 1.0, 0.0]),
    ("[0,1]×[0,1]", &[1.0, 0.0, 0.0]),
    ("ℝ∖⦃0⦄", &[2.0, 0.0]),
    ("ℝ∖⦃0,1⦄", &[3.0, 0.0]),
    ("ℝ^(3)∖⦃(0,0,0)⦄", &[1.0, 0.0, 1.0, 0.0]),
    ("ℝ^(3)∖⦃(0,0,0),(1,1,1)⦄", &[1.0, 0.0, 2.0, 0.0]),
    ("ℝ^(3)∖ ⦃(0,0,z)∣z∈ℝ⦄", &[1.0, 1.0, 0.0, 0.0]),
    ("ℝ^(3)∖ ⦃(x,y,z)∣x=y=0⦄", &[1.0, 1.0, 0.0, 0.0]),
    ("ℝ^(3)∖ ⦃(x,y,z)∣x=y,z=0⦄", &[1.0, 1.0, 0.0, 0.0]),
    ("ℝ^(3)∖(⦃(0,0,z)∣z∈ℝ⦄∪⦃(3,0,0)⦄)", &[1.0, 1.0, 1.0, 0.0]),
    ("ℝ^(3)∖ ⦃(x,y,z)∣x^(2)+y^(2)+z^(2)<=1⦄", &[1.0, 0.0, 1.0, 0.0]),
    ("⦃(x,y,z)∣x^(2)+y^(2)>1⦄", &[1.0, 1.0, 0.0, 0.0]),
    ("ℝ^(4)∖⦃(0,0,0,0)⦄", &[1.0, 0.0, 0.0, 1.0, 0.0]),
];

#[test]
fn dimensions_are_numbers() {
    for (set, dims) in PLACES {
        let def = format!("M={set}");
        for (k, want) in dims.iter().enumerate() {
            for row in [format!("@dim H_(d R)^({k})(M)"), format!("@dim H^({k})(M)"), format!("@dim H_(dR)^({k})({set})")] {
                assert_eq!(value(&[&def, &row]), Ok(*want), "{set} / {row}");
            }
            // 定義のままの ker d / im d
            if k > 0 {
                let row = format!("@dim ( @ker (d;{k};M)/ Im (d;{};M))", k - 1);
                assert_eq!(value(&[&def, &row]), Ok(*want), "{set} / {row}");
                let row = format!("1+@dim @ker ((d;{k};M))/ Im ((d;{};M))", k - 1);
                assert_eq!(value(&[&def, &row]), Ok(1.0 + *want), "{set} / {row}");
            }
        }
        assert_eq!(value(&[&def, "@dim H_(d R)^(9)(M)"]), Ok(0.0));
    }
}

/// 数として使える。等式・≅ の真偽
#[test]
fn dimensions_in_other_rows() {
    let m = "M=ℝ^(2)∖⦃(0,0),(2,0)⦄";
    assert_eq!(value(&[m, "2@dim H_(d R)^(1)(M)+1"]), Ok(5.0));
    assert_eq!(value(&[m, "@dim H_(d R)^(0)(M)-@dim H_(d R)^(1)(M)+@dim H_(d R)^(2)(M)"]), Ok(-1.0));
    assert!(kind(&[m, "@dim H_(d R)^(1)(M)"]).starts_with("dim = 2（高さがこの値の平面）"));
    for (row, want) in [("H_(d R)^(1)(M)≅ℝ^(2)", TRUE), ("H_(d R)^(1)(M)≅ℝ", FALSE), ("H_(d R)^(2)(M)=0", TRUE), ("H_(d R)^(1)(M)=0", FALSE), ("@dim H_(d R)^(1)(M)=2", TRUE), ("@dim H_(d R)^(1)(M)=1", FALSE)] {
        let k = kind(&[m, row]);
        assert!(k.starts_with(want) || k.contains(want.trim_start_matches("成り立")), "{row}: {k}");
    }
    let (k, notes) = told(&[m, "H_(d R)^(1)(M)"], &[]);
    assert!(k.contains("ℝ²") && k.contains("2 次元"), "{k}");
    assert!(notes.contains("範囲: M = ℝ² ∖ {(0, 0), (2, 0)}") && notes.contains("点 (2, 0)"), "{notes}");
    // スライダーを動かした途中の長い小数は、丸めて見せる
    let notes = told(&["H_(d R)^(1)(ℝ^(2)∖⦃(c,0)⦄)"], &[("c", 2.562375000000002)]).1;
    assert!(notes.contains("点 (2.562, 0)") && !notes.contains("000"), "{notes}");
    // 穴が動いて重なると、1 つになる
    let d = ["D=⦃(x,y)∣(x-c)^(2)+y^(2)<=1⦄", "E=⦃(x,y)∣(x+c)^(2)+y^(2)<=1⦄", "H_(d R)^(1)(ℝ^(2)∖(D∪E))"];
    for (c, want) in [(2.0, "2 次元"), (1.5, "2 次元"), (0.9, "1 次元"), (0.0, "1 次元")] {
        assert!(told(&d, &[("c", c)]).0.contains(want), "c = {c}: {}", told(&d, &[("c", c)]).0);
    }
}

/// 決められない範囲は断る
#[test]
fn unsupported_places_are_refused() {
    // 交わる 2 直線・3 つの円板の輪・曲線
    for set in ["ℝ^(3)∖(⦃(0,0,z)∣z∈ℝ⦄∪⦃(x,0,0)∣x∈ℝ⦄)", "⦃(x,y)∣x^(2)+y^(2)=1⦄", "⦃(x,y)∣x^(3)+y^(3)>1⦄"] {
        let def = format!("M={set}");
        let e = value(&[&def, "@dim H_(d R)^(1)(M)"]).unwrap_err();
        assert!(e.contains("扱え"), "{set}: {e}");
    }
    let e = value(&["@dim ( @ker d/ Im d)"]).unwrap_err();
    assert!(e.contains("範囲"), "{e}");
    let e = value(&["M=ℝ^(2)", "@dim ( @ker (d;1;M)/ Im (d;1;M))"]).unwrap_err();
    assert!(e.contains("im d が ker d の中"), "{e}");
    // H・d_1 を自分で決めていれば、その読み
    assert_eq!(value(&["H(x)=x^(2)", "H(3)"]), Ok(9.0));
}

/// 三角形の網（フロイデンタールの分け方）の境界の行列の階数で数えた次元。`inside` は、升の中心が範囲の中か
fn counted(n: usize, cells: usize, inside: impl Fn(&[f64]) -> bool) -> Vec<f64> {
    type Simplex = Vec<Vec<usize>>;
    let mut faces: Vec<BTreeSet<Simplex>> = vec![BTreeSet::new(); n + 1];
    let orders = (0..n).fold(vec![Vec::new()], |lists: Vec<Vec<usize>>, _| lists.iter().flat_map(|l| (0..n).filter(|j| !l.contains(j)).map(|j| [l.as_slice(), &[j]].concat()).collect::<Vec<_>>()).collect());
    for mut k in 0..cells.pow(n as u32) {
        let corner: Vec<usize> = (0..n).map(|_| {
            let i = k % cells;
            k /= cells;
            i
        }).collect();
        let center: Vec<f64> = corner.iter().map(|i| *i as f64 + 0.5 - cells as f64 / 2.0).collect();
        if !inside(&center) {
            continue;
        }
        for o in &orders {
            let mut chain = vec![corner.clone()];
            for i in o {
                let mut next = chain[chain.len() - 1].clone();
                next[*i] += 1;
                chain.push(next);
            }
            for bits in 1..1usize << (n + 1) {
                let own: Simplex = (0..=n).filter(|j| bits >> j & 1 == 1).map(|j| chain[j].clone()).collect();
                faces[own.len() - 1].insert(own);
            }
        }
    }
    const P: i64 = 1_000_003;
    let power = |mut a: i64, mut e: i64| {
        let mut out = 1;
        while e > 0 {
            if e & 1 == 1 {
                out = out * a % P;
            }
            a = a * a % P;
            e >>= 1;
        }
        out
    };
    let mut ranks = vec![0; n + 2];
    for k in 1..=n {
        let index: BTreeMap<&Simplex, usize> = faces[k - 1].iter().enumerate().map(|(i, s)| (s, i)).collect();
        let mut pivots: BTreeMap<usize, BTreeMap<usize, i64>> = BTreeMap::new();
        for s in &faces[k] {
            let mut row: BTreeMap<usize, i64> = (0..=k).map(|j| {
                let mut f = s.clone();
                f.remove(j);
                (index[&f], if j % 2 == 0 { 1 } else { P - 1 })
            }).collect();
            while let Some((&lead, &c)) = row.iter().next() {
                let Some(p) = pivots.get(&lead) else {
                    let inv = power(c, P - 2);
                    row.values_mut().for_each(|v| *v = *v * inv % P);
                    pivots.insert(lead, row);
                    ranks[k] += 1;
                    break;
                };
                for (i, v) in p {
                    let e = row.entry(*i).or_insert(0);
                    *e = (*e + (P - c) * v) % P;
                    if *e == 0 {
                        row.remove(i);
                    }
                }
            }
        }
    }
    (0..=n).map(|k| (faces[k].len() - ranks[k] - ranks[k + 1]) as f64).collect()
}

/// 網の階数で数えた次元と、範囲の行の答えが同じ（別の道で数えた値）
#[test]
fn dimensions_match_a_triangulation() {
    let near = |c: &[f64], p: &[f64]| c.iter().zip(p).all(|(a, b)| (a - b).abs() < 0.6);
    let ball = |c: &[f64], r: f64| c.iter().map(|x| x * x).sum::<f64>() < r * r;
    type Inside = Box<dyn Fn(&[f64]) -> bool>;
    let list: Vec<(&str, usize, usize, Inside)> = vec![
        ("ℝ^(2)", 2, 7, Box::new(|_| true)),
        ("ℝ^(2)∖⦃(0,0)⦄", 2, 7, Box::new(move |c| !near(c, &[0.0, 0.0]))),
        ("ℝ^(2)∖⦃(-2,0),(2,0)⦄", 2, 7, Box::new(move |c| !near(c, &[-2.0, 0.0]) && !near(c, &[2.0, 0.0]))),
        ("ℝ^(2)∖⦃(-2,0),(2,0),(0,2)⦄", 2, 7, Box::new(move |c| !near(c, &[-2.0, 0.0]) && !near(c, &[2.0, 0.0]) && !near(c, &[0.0, 2.0]))),
        ("ℝ^(2)∖⦃(x,y)∣x=0⦄", 2, 7, Box::new(|c| c[0] != 0.0)),
        ("ℝ^(2)∖⦃(x,0)∣x<=0⦄", 2, 7, Box::new(|c| c[1] != 0.0 || c[0] > 0.0)),
        ("⦃(x,y)∣1<x^(2)+y^(2)<16⦄", 2, 9, Box::new(move |c| !ball(c, 1.2) && ball(c, 4.2))),
        ("ℝ^(2)∖⦃(x,y)∣x^(2)+y^(2)=4⦄", 2, 9, Box::new(move |c| ball(c, 1.2) || !ball(c, 2.9))),
        ("ℝ^(3)∖⦃(0,0,0)⦄", 3, 5, Box::new(move |c| !near(c, &[0.0, 0.0, 0.0]))),
        ("ℝ^(3)∖ ⦃(0,0,z)∣z∈ℝ⦄", 3, 5, Box::new(|c| c[0] != 0.0 || c[1] != 0.0)),
        ("ℝ^(3)∖(⦃(-1,0,z)∣z∈ℝ⦄∪⦃(1,0,0)⦄)", 3, 5, Box::new(move |c| (c[0] != -1.0 || c[1] != 0.0) && !near(c, &[1.0, 0.0, 0.0]))),
        ("ℝ^(3)∖(⦃(-1,0,z)∣z∈ℝ⦄∪⦃(1,y,0)∣y∈ℝ⦄)", 3, 5, Box::new(|c| (c[0] != -1.0 || c[1] != 0.0) && (c[0] != 1.0 || c[2] != 0.0))),
    ];
    for (set, n, cells, inside) in list {
        let def = format!("M={set}");
        let got: Vec<f64> = (0..=n).map(|k| value(&[&def, &format!("@dim H_(d R)^({k})(M)")]).unwrap_or_else(|e| panic!("{set}: {e}"))).collect();
        assert_eq!(got, counted(n, cells, inside), "{set}");
    }
}

// ---- 6: 図 ----

#[test]
fn the_loop_jumps_only_across_a_hole() {
    let mut s = Sheet::new(&[TURN, "{omega} は完全形式"]);
    s.view = [-3.0, 3.0, -2.0, 2.0, -3.0, 3.0];
    let scene = s.clone().set("loopx", -1.5).set("loopy", 0.2).set("loopr", 0.6).scene(1);
    let f = scene.frames.expect("▶ がある");
    // 始めのコマは、つかんだ所
    assert!(f.times[f.at] == -1.5 && f.texts[f.at].contains("= 0（穴を囲んでいない）"), "{:?}", f.texts);
    assert_eq!(f.texts.len(), f.times.len());
    // 輪が原点を囲む間だけ 2π。跳ぶのは 2 回だけ
    let inside = |x: f64| x.hypot(0.2) < 0.6;
    for (x, t) in f.times.iter().zip(&f.texts) {
        if (x.hypot(0.2) - 0.6).abs() > 0.02 {
            assert!(t.contains(if inside(*x) { "= 2π（囲んだ穴: 原点）" } else { "= 0（穴を囲んでいない）" }), "{x}: {t}");
        }
    }
    let words: Vec<&String> = f.texts.iter().filter(|t| !t.contains("決まりません")).collect();
    assert_eq!(words.windows(2).filter(|w| w[0] != w[1]).count(), 2, "{words:?}");
    // 動くのは輪だけ
    assert!(f.tracks.len() == 1 && f.tracks[0].part == Part::All);
    let scene = s.clone().set("loopx", 0.3).set("loopy", 0).set("loopr", 1).scene(1);
    let f = scene.frames.as_ref().expect("▶ がある");
    assert!(f.texts[f.at].contains("= 2π"), "{:?}", f.texts);
    assert!(scene.handles.iter().any(|h| h.write[0] == Write::Setting("loopx".into())) && scene.handles.len() == 2);
    // 閉じていない形式では、少しずつ変わる
    let mut s = Sheet::new(&["{omega}=x^(2) dy", "{omega} は完全形式"]);
    s.view = [-3.0, 3.0, -2.0, 2.0, -3.0, 3.0];
    let f = s.set("loopr", 0.5).scene(1).frames.expect("▶ がある");
    // ∮ x² dy = 2x・π r²
    for (x, t) in f.times.iter().zip(&f.texts) {
        let v: f64 = t.split('≈').nth(1).unwrap_or_else(|| panic!("{t}")).trim().replace('−', "-").parse().unwrap();
        assert!((v - 2.0 * x * std::f64::consts::PI * 0.25).abs() < 1e-3, "{x}: {t}");
    }
}
