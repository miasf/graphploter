//! 点の名前・図形の名前の行（2026-12-09 の AB2c。調べた表は「略した書き方の調査」の J6・J6'、決めごとは Q7・Q10）。
//! latex.ts が `\mathrm{A}(1,2)` を `A=(1,2)`、`C: x^2+y^2=1` を `C= ⦃(x,y)∣x^(2)+y^(2)=1⦄` にした行を、
//! 計算エンジンが点・集合の定義として使えること（`A ∈ C`・`∮_C`・`C ∩ ℓ`）。範囲の欄が空の `∮_C` は `(x,y),(x,y)∈C` で渡る

use graph_core::equation::{compile, eval_constant};
use graph_core::expand::{def_line, install, kind_label, Defs};

fn compiled(src: &str, defs: &str) -> Result<(Option<String>, Option<String>), String> {
    let _d = install(Defs::parse(defs, &Default::default()));
    compile(src).map(|_| (def_line(), kind_label()))
}

fn value(src: &str, defs: &str) -> Result<f64, String> {
    let _d = install(Defs::parse(defs, &Default::default()));
    eval_constant(src)
}

fn close(src: &str, defs: &str, want: f64) {
    let got = value(src, defs).unwrap_or_else(|e| panic!("{src}: {e}"));
    assert!((got - want).abs() < 1e-6, "{src}: {got}（期待 {want}）");
}

const CIRCLE: &str = "C= ⦃(x,y)∣x^(2)+y^(2)=1⦄";
const LINE: &str = "{ell} = ⦃(x,y)∣y=2x+1⦄";

#[test]
fn point_and_figure_rows_are_definitions() {
    // 点の名前の行（latex.ts の読み替えの後）は、今までの点の定義 A=(1,2) と同じ
    let (def, _) = compiled("A=(1,2)", "A=(1,2)").unwrap();
    assert_eq!(def.as_deref(), Some("A"));
    let (def, _) = compiled("B=(1,2,3)", "B=(1,2,3)").unwrap();
    assert_eq!(def.as_deref(), Some("B"));
    let (def, _) = compiled("P_1=(3,4)", "P_1=(3,4)").unwrap();
    assert_eq!(def.as_deref(), Some("P1"));
    // 図形の名前の行は集合の定義（描く）
    let (def, _) = compiled(CIRCLE, CIRCLE).unwrap();
    assert_eq!(def.as_deref(), Some("C"));
    let (def, _) = compiled(LINE, LINE).unwrap();
    assert_eq!(def.as_deref(), Some("ell"));
    // 添字の付いた名前 C_1 は、式の中の C_1 と同じ C1
    let c1 = "C_1= ⦃(x,y)∣x^(2)+y^(2)=4⦄";
    let (def, _) = compiled(c1, c1).unwrap();
    assert_eq!(def.as_deref(), Some("C1"));
    assert!(Defs::parse(c1, &Default::default()).names().contains(&"C1".to_string()));
    compiled("(x,y)∈C_1", c1).unwrap();
}

#[test]
fn point_membership_rows() {
    let defs = |a: &str| format!("{CIRCLE}\n{LINE}\nA={a}");
    // 座標を使わない所属の行は、成り立つかを説明に出す（図形は描かない）
    assert_eq!(compiled("A ∈C", &defs("(1,0)")).unwrap().1.as_deref(), Some("成り立つ（真）"));
    assert_eq!(compiled("A ∈C", &defs("(1,2)")).unwrap().1.as_deref(), Some("成り立たない（偽）"));
    assert_eq!(compiled("A ∉C", &defs("(1,2)")).unwrap().1.as_deref(), Some("成り立つ（真）"));
    assert_eq!(compiled("A ∈ {ell}", &defs("(0,1)")).unwrap().1.as_deref(), Some("成り立つ（真）"));
    assert_eq!(compiled("A ∈C∩ {ell}", &defs("(1,0)")).unwrap().1.as_deref(), Some("成り立たない（偽）"));
    assert_eq!(compiled("A ∈C∩ {ell}", &defs("(0,1)")).unwrap().1.as_deref(), Some("成り立つ（真）"));
    // 丸めの誤差は許す
    assert_eq!(compiled("A ∈C", &defs("(cos(1),sin(1))")).unwrap().1.as_deref(), Some("成り立つ（真）"));
    assert_eq!(compiled("(0,-1)∈C", CIRCLE).unwrap().1.as_deref(), Some("成り立つ（真）"));
    // 平面の点の組の所属・交わり（今までどおり描く）
    compiled("(x,y)∈C∩ {ell}", &format!("{CIRCLE}\n{LINE}")).unwrap();
    // 座標の ∈ は今までどおり（Q3 の文）
    let e = compiled("x∈C", CIRCLE).unwrap_err();
    assert!(e.contains("(x, y) ∈ C"), "{e}");
}

#[test]
fn named_regions_from_sheet_rows() {
    // 範囲の欄が空の ∮_C: シートの行の C（曲線）の上の線積分
    close("( @intset((x,y),(x,y)∈C; {d_x})(-y) + @intset((x,y),(x,y)∈C; {d_y})(x) )", CIRCLE, 2.0 * std::f64::consts::PI);
    close("@intset((x,y),(x,y)∈C; {d_s})(1)", CIRCLE, 2.0 * std::f64::consts::PI);
    // 範囲の欄に書いた形と同じ値
    let field = value("@intset((x,y),y=2x+1,0<=x<=1; {d_s})(x)", "").unwrap();
    close("@intset((x,y),(x,y)∈L; {d_s})(x)", "L= ⦃(x,y)∣y=2x+1,0<=x<=1⦄", field);
    // 媒介変数で書いた曲線・空間の曲線（点の成分の数は C の定義に合わせる）
    close("@intset((x,y),(x,y)∈C; {d_s})(1)", "C= ⦃(cos(t),sin(t))∣0<=t<=pi⦄", std::f64::consts::PI);
    close("@intset((x,y),(x,y)∈S; {d_s})(1)", "S= ⦃(x,y,z)∣x^(2)+y^(2)=1,z=0⦄", 2.0 * std::f64::consts::PI);
    // 領域は今までどおり ∈ の条件で積分する
    close("@intset((x,y),(x,y)∈D; {d_A})(1)", "D= ⦃(x,y)∣x^(2)+y^(2)<=1⦄", std::f64::consts::PI);
    // 境界 ∂D（名前 1 つでも）
    close("( @intset((x,y),(x,y)∈∂(D); {d_x})(-y) + @intset((x,y),(x,y)∈∂(D); {d_y})(x) )", "D= ⦃(x,y)∣x^(2)+y^(2)<=1⦄", 2.0 * std::f64::consts::PI);
    // 定義も欄も無い名前
    let e = value("@intset((x,y),(x,y)∈C; {d_s})(1)", "").unwrap_err();
    assert!(e.starts_with("C の範囲を、下の欄に書くか"), "{e}");
}

#[test]
fn italic_call_and_point_definition_unchanged() {
    // 斜体の A(1,2) は関数の呼び出しのまま
    close("A(1,2)", "A(x,y)=x+y", 3.0);
    // 点の定義の成分
    close("@dist(A,(0,0))", "A=(3,4)", 5.0);
}
