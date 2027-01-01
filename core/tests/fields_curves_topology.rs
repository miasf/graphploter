//! 数体・楕円関数・変分・位相幾何の、教科書の書き方のままの行（core/src/textbook/early_laws.rs から読む段）。
//!
//! 表 `data/fields_curves_topology.txt` は 1 行に 1 つ: 期待（T 真・F 偽）・タブ・計算エンジンの文（` ; ` で区切り、最後が調べる行）・タブ・もとの LaTeX。
//! 答えは手計算か、公式の別の導き方。真と偽の対で書いた

#[path = "common/view.rs"]
mod view;

use view::Sheet;

fn kind(rows: &[&str]) -> String {
    graph_core::mesh::set_fixed_timing(true);
    match Sheet::new(rows).set("line", true).read(rows.len() - 1) {
        Ok(l) => l.kind,
        Err(e) => format!("誤り: {e}"),
    }
}

fn truth(kind: &str) -> char {
    let head = kind.split('。').next().unwrap_or_default();
    if head.contains("成り立つ（真）") {
        'T'
    } else if head.contains("（偽）") {
        'F'
    } else {
        '?'
    }
}

/// 表を分けて流す（1 つのテストが長くならないように）
fn table(part: usize) {
    let mut bad = Vec::new();
    for l in include_str!("data/fields_curves_topology.txt").lines().filter(|l| !l.is_empty() && !l.starts_with('#')).skip(part).step_by(8) {
        let mut parts = l.split('\t');
        let (want, rows) = (parts.next().expect("期待"), parts.next().expect("行"));
        let rows: Vec<&str> = rows.split(" ; ").collect();
        let k = kind(&rows);
        if !want.starts_with(truth(&k)) {
            bad.push(format!("{l}\n    → {k}"));
        }
    }
    assert!(bad.is_empty(), "\n{}", bad.join("\n"));
}

macro_rules! parts {
    ($($name:ident $k:expr),*) => {
        $(
            #[test]
            fn $name() {
                table($k);
            }
        )*
    };
}

parts!(rows_1 0, rows_2 1, rows_3 2, rows_4 3, rows_5 4, rows_6 5, rows_7 6, rows_8 7);

/// 仮定・条件が足りない行は、真とも偽とも言わない
#[test]
fn nothing_is_said_without_the_conditions() {
    for rows in [
        // 値の間に無い値は、取るかもしれない
        &["f:[0,2]→[-∞,∞] は連続", "f(0)=-3", "f(2)=5", "@exists(x,0,2) f(x)=6"][..],
        // s=sn u の行が無い
        &["jacobiSN (3u)=((3s-4(1+k^(2))s^(3)+6k^(2)s^(5)-k^(4)s^(9))/(1-6k^(2)s^(4)+4k^(2)(1+k^(2))s^(6)-3k^(4)s^(8)))"],
        // a・b の方程式
        &["K=ℚ( surd(2,3))", "N_(K/ℚ)(a+b surd(2,3))=1"],
        // X を決める条件
        &["{pi}_1(X)≅ℤ"],
    ] {
        let k = kind(rows);
        assert_eq!(truth(&k), '?', "{rows:?}\n    → {k}");
    }
}

/// 運動方程式の行の下でだけ成り立つ式を、条件を見ずに偽と言わない
#[test]
fn equations_of_motion_are_conditions() {
    let energy = ["W=((1)/(2))Lq'^(2)+((q^(2))/(2C))", "@diff(t) W =-Rq'^(2)"];
    assert_eq!(truth(&kind(&[&["Lq''+Rq'+((q)/(C))=0"], &energy[..]].concat())), 'T');
    assert_ne!(truth(&kind(&[&["Lq''+Rq'+((q)/(C))=1"], &energy[..]].concat())), 'T');
}

/// 楕円関数の行は、スライダーの値を見ずに恒等式を答えるが、決めた値でだけ成り立つかもしれない式を偽と言わない
#[test]
fn sliders_do_not_make_a_false_answer() {
    let at = |row: &str, k: f64| Sheet::new(&[row]).param("k", k).set("line", true).read(0).map_or_else(|e| format!("誤り: {e}"), |l| l.kind);
    for k in [0.3, 0.8] {
        assert_eq!(truth(&at("jacobiSN ^(2)u+ jacobiCN ^(2)u=1", k)), 'T');
    }
    // k=0 のときだけ成り立つ
    assert_ne!(truth(&at("jacobiDN (u,k)=1", 0.0)), 'F');
}

/// 画面では、α=1+√2 の行は小数の値（スライダー）と、書いた式で届く。小数を正確な値と読んで、ノルムを「偽」と言わない
#[test]
fn numbers_written_as_sliders() {
    let a = 1.0 + 2f64.sqrt();
    let norm = |written: &str| {
        graph_core::written_sliders(written);
        let k = Sheet::new(&["K=ℚ( sqrt(2))", "N_(K/ℚ)( {alpha} )=-1"]).param("alpha", a).set("line", true).read(1).map_or_else(|e| format!("誤り: {e}"), |l| l.kind);
        graph_core::written_sliders("");
        k
    };
    assert_eq!(truth(&norm("{alpha} =1+ sqrt(2)")), 'T');
    // 動かした後（書いた式が無い）は、答えない
    assert_eq!(truth(&norm("")), '?');
}

/// スライダーの行 α=∛2 そのものは、自分の書いた式と比べて「真」と答えず、パラメータのまま（下の行が使えなくなる）
#[test]
fn a_slider_row_stays_a_slider() {
    for (name, text, v) in [("alpha", "{alpha} = surd(2,3)", 2f64.cbrt()), ("a", "a=1+ sqrt(2)", 1.0 + 2f64.sqrt()), ("varepsilon", "{varepsilon} =((1+ sqrt(5))/(2))", (1.0 + 5f64.sqrt()) / 2.0)] {
        graph_core::written_sliders(text);
        let k = Sheet::new(&[text]).param(name, v).read(0).map_or_else(|e| format!("誤り: {e}"), |l| l.kind);
        graph_core::written_sliders("");
        assert!(k.contains("パラメータ"), "{text}: {k}");
    }
}
