//! 0・1 の波形と決定図（文書 32 の BA9）。答えは手で計算したもの。短い名前と定義の対は `boolean_pairs.rs`
#[path = "common/sets.rs"]
mod sets;

use graph_core::equation::Plot;
use graph_core::scene::{Act, Part, Role, Scene, Target};
use sets::Sets;

/// `定義 ; 定義 ; 見る行`。`d=0.5` の形はスライダー、`⚙鍵=値` は見る行の設定
fn rows(text: &str, line: bool) -> (Sets, String) {
    let mut parts: Vec<&str> = text.split(" ; ").collect();
    let row = parts.pop().unwrap().to_string();
    let mut c = if line { Sets::new().set("line=true") } else { Sets::new() };
    for p in parts {
        c = match (p.strip_prefix('⚙'), p.split_once('=').filter(|(n, _)| !n.contains('(')).and_then(|(n, v)| Some((n.trim(), v.trim().parse::<f64>().ok()?)))) {
            (Some(s), _) => c.set(s),
            (_, Some((n, v))) => c.slider(n, v),
            _ => c.def(p),
        };
    }
    (c.def(&row), row)
}

#[track_caller]
fn scene_of(c: &Sets, row: &str, text: &str) -> Scene {
    match c.plot(row).unwrap_or_else(|e| panic!("{text}: {e}")) {
        Plot::Scene(s) => *s,
        p => panic!("{text}: 機能の絵でない（{}）", p.kind_label()),
    }
}

/// 新しい行・保存した行のどちらでも同じ絵
#[track_caller]
fn scene(text: &str) -> Scene {
    let (c, row) = rows(text, true);
    let s = scene_of(&c, &row, text);
    let (d, _) = rows(text, false);
    assert_eq!(scene_of(&d, &row, text).notes, s.notes, "{text}");
    s
}

#[track_caller]
fn error(text: &str, part: &str) {
    let (c, row) = rows(text, true);
    let e = c.error(&row);
    assert!(e.contains(part), "{text}: {e}");
}

/// 注のどれかに、この文がある
#[track_caller]
fn says(s: &Scene, part: &str) {
    assert!(s.notes.iter().any(|n| n.contains(part)), "{part} が無い: {:?}", s.notes);
}

/// いちばん下の波形（高さ 0 と 1）の、値 1 の範囲と 0 の範囲の札
fn result(s: &Scene) -> Vec<String> {
    s.lines.iter().rev().find(|l| !l.tags.is_empty()).unwrap().tags.clone()
}

// ---------------------------------------------------------------------------
// 波形
// ---------------------------------------------------------------------------

const X: &str = "x(t)= @cases(1, t<0; 0, t>=0) ; y(t)=1 ; z(t)=1";

/// 文書の例: ¬x だけ 2 遅れると [0, 2) で 0。y∧z を足すと、ずっと 1
#[test]
fn hazard() {
    let s = scene(&format!("{X} ; h(t)=(x(t)∧y(t))∨(¬x(t-2)∧z(t))"));
    assert_eq!(result(&s), ["h(t) = 1（t < 0）", "h(t) = 0（0 ≤ t < 2）", "h(t) = 1（2 ≤ t）"]);
    says(&s, "一瞬だけの変化: 0 ≤ t < 2 で 0");
    says(&s, "h(t) は −5 ≤ t ≤ 5 で 2 回変わる");
    let s = scene(&format!("{X} ; h(t)=(x(t)∧y(t))∨(¬x(t-2)∧z(t))∨(y(t)∧z(t))"));
    says(&s, "でいつも 1");
    says(&s, "一瞬だけの変化: 無し");
    // 遅れが無ければ、始めから起きない
    let s = scene(&format!("{X} ; h(t)=(x(t)∧y(t))∨(¬x(t)∧z(t))"));
    says(&s, "でいつも 1");
    says(&s, "一瞬だけの変化: 無し");
}

/// 遅れをほかの行に書いても・スライダーでも・名前と文字を変えても同じ
#[test]
fn delays_anywhere() {
    for text in [
        "x(t)= @cases(1, t<0; 0, t>=0) ; n(t)=¬x(t-2) ; h(t)=x(t)∨n(t)",
        "x(t)= @cases(1, t<0; 0, t>=0) ; d=2 ; h(t)=x(t)∨¬x(t-d)",
        "a(t)= @cases(1, t<0; 0, t>=0) ; h(s)=a(s)∨¬a(s-2)",
        "x(t)= @cases(1, t<0; 0, t>=0) ; b(t)=x(t-1)∧x(t-1) ; h(t)=x(t)∨¬b(t-1)",
        "x(t)= @cases(1, t<0; 0, t>=0) ; x(t)∨¬x(t-2)",
    ] {
        let s = scene(text);
        assert!(s.notes.iter().any(|n| n.contains("一瞬だけの変化: 0 ≤ ") && n.contains(" < 2 で 0")), "{text}: {:?}", s.notes);
    }
    // 0.1 + 0.2 の丸めの誤差で、端の開閉が変わらない
    let s = scene("x(t)= @cases(1, t<0; 0, t>=0) ; b(t)=x(t-0.1)∧x(t-0.1) ; h(t)=b(t-0.2)⊕0");
    assert_eq!(result(&s), ["h(t) = 1（t < 0.3）", "h(t) = 0（0.3 ≤ t）"]);
}

/// 端の開閉と、1 点だけ違う所
#[test]
fn open_and_closed_ends() {
    let s = scene("x(t)= @cases(1, t<=0; 0, t>0) ; h(t)=x(t)∨¬x(t-2)");
    assert_eq!(result(&s)[1], "h(t) = 0（0 < t ≤ 2）");
    // 両方とも開いていれば、境目の 1 点だけ 0
    let s = scene("a(t)= @cases(1, t<1; 0) ; b(t)= @cases(1, t>1; 0) ; h(t)=a(t)∨b(t)");
    says(&s, "一瞬だけの変化: t = 1 で 0");
    assert_eq!(s.points.iter().filter(|p| p.role == Role::Warn).count(), 1);
    // 片方が閉じていれば、いつも 1
    let s = scene("a(t)= @cases(1, t<1; 0) ; b(t)= @cases(1, t>=1; 0) ; h(t)=a(t)∨b(t)");
    says(&s, "でいつも 1");
    // 値のある点 ● と、無い点 ○
    let s = scene("a(t)= @cases(1, t<1; 0) ; h(t)=¬a(t)");
    let at = |r: Role| s.points.iter().find(|p| p.role == r).unwrap().points.clone();
    assert_eq!((at(Role::Closed), at(Role::Open)), (vec![1.0, 1.0, 0.0], vec![1.0, 0.0, 0.0]));
}

/// 遅れて届いただけの短い波には、印を付けない
#[test]
fn late_pulses() {
    let p = "u(t)= @cases(1, 0<=t<1; 0)";
    let s = scene(&format!("{p} ; v(t)=u(t-2)⊕0"));
    assert_eq!(result(&s)[1], "v(t) = 1（2 ≤ t < 3）");
    says(&s, "一瞬だけの変化: 無し");
    // 立ち上がりを見つける式は、遅れだけで作った波
    let s = scene("u(t)= @cases(1, t>=0; 0) ; v(t)=u(t)∧¬u(t-0.5)");
    says(&s, "一瞬だけの変化: 0 ≤ t < 0.5 で 1");
}

/// ⌊ ⌋ と mod の時計。[−5, 5] で a ⊕ b（b は半分の速さ）は 1, 1, 0, 0, … の 4 の周期: t = 0, 1, 2, 3 で 0, 1, 1, 0
#[test]
fn clocks() {
    let ab = "a(t)= mod ( floor(t),2) ; b(t)= mod ( floor(t/2),2)";
    let s = scene(&format!("{ab} ; c(t)=a(t)⊕b(t)"));
    let tags = result(&s);
    assert!(tags.contains(&"c(t) = 1（1 ≤ t < 3）".to_string()) && tags.contains(&"c(t) = 0（−1 ≤ t < 1）".to_string()), "{tags:?}");
    // y = a(x) ⊕ b(x) の行も（前は x = 0, 1 の 2 点だけを描いていた）
    let s = scene(&format!("{ab} ; y=a(x)⊕b(x)"));
    assert_eq!(result(&s).iter().filter(|t| t.contains("（1 ≤ x < 3）")).count(), 1);
    // 半分の速さの側が 0.5 遅れると、値の変わる所だけに幅 0.5 の余り。落ち着いた値には印を付けない
    let s = scene(&format!("{ab} ; c(t)=a(t)⊕b(t-0.5)"));
    let band = &s.fills[0];
    assert!(!band.tags.is_empty());
    assert!(band.points.chunks_exact(18).all(|p| p[3] - p[0] <= 0.5 + 1e-9), "{:?}", band.tags);
    // 1 次式でない境目は数値で探し、そう言う: sin t > 0 は (0, π)
    let s = scene("a(t)= @cases(1, sin(t)>0; 0) ; h(t)=¬a(t)");
    says(&s, "数値で探しました");
    assert!(result(&s).iter().any(|t| t.starts_with("h(t) = 0（0 < t < 3.14")), "{:?}", result(&s));
}

/// 上に入力が 1 本ずつ。⚙ で途中の式・式だけ・遅れの無い波形
#[test]
fn lanes() {
    let text = "h(t)=(x(t)∧y(t))∨(¬x(t-2)∧z(t))";
    let names = |s: &Scene| s.arrows.iter().map(|a| a.tag.clone()).collect::<Vec<_>>();
    assert_eq!(names(&scene(&format!("{X} ; {text}"))), ["x(t)", "y(t)", "x(t − 2)", "z(t)", "h(t)"].map(String::from));
    assert_eq!(names(&scene(&format!("{X} ; ⚙wavelanes=out ; {text}"))), ["h(t)"]);
    assert_eq!(names(&scene(&format!("{X} ; ⚙wavelanes=all ; {text}"))).len(), 8);
    assert_eq!(names(&scene(&format!("{X} ; ⚙waveideal=true ; {text}")))[4], "遅れが 0 なら");
    // ▶ は時刻を左から右へ。点は波形の数だけ
    let s = scene(&format!("{X} ; {text}"));
    let f = s.frames.as_ref().unwrap();
    assert!(f.at == 0 && (f.times[0] + 10.0 / 3.0).abs() < 1e-9 && (f.times.last().unwrap() - 10.0 / 3.0).abs() < 1e-9 && f.times.contains(&0.0) && f.times.contains(&2.0));
    let k = f.times.iter().position(|t| *t == 0.0).unwrap();
    assert_eq!(f.texts[k], "t = 0: x(t) = 0、y(t) = 1、x(t − 2) = 1、z(t) = 1、h(t) = 0");
}

/// 0・1 の点にしか値の無い関数・0・1 でない値を取る関数は、波形にしない（今までの道）
#[test]
fn other_rows_stay() {
    for text in ["f(t)=¬t", "f(x)=¬x", "y=¬x", "u(t)=2 ; f(t)=u(t)∧1", "a(t)=t ; h(t)=a(t)∧a(t)"] {
        let (c, row) = rows(text, true);
        if let Ok(Plot::Scene(s)) = c.plot(&row) {
            assert!(s.feature != "waveform", "{text}: {}", s.kind);
        }
    }
    // 2 変数は立方体
    let (c, row) = rows("f(x,y)=x∧y", true);
    assert_eq!(scene_of(&c, &row, "").feature, "cube");
}

/// 定義の行のまま、ほかの式で値が使える
#[test]
fn values() {
    for (text, want) in [("h(t)=x(t)∨¬x(t-2) ; h(1)", 0.0), ("h(t)=x(t)∨¬x(t-2) ; h(2)", 1.0), ("h(t)=x(t)∨¬x(t-2) ; h(-1)", 1.0), ("h(t)= max (x(t),1-x(t-2)) ; h(1)", 0.0)] {
        let (c, row) = rows(&format!("x(t)= @cases(1, t<0; 0, t>=0) ; {text}"), true);
        assert_eq!(c.mesh(&row).values()[5], want, "{text}");
    }
}

// ---------------------------------------------------------------------------
// 決定図
// ---------------------------------------------------------------------------

const F: &str = "f(x,y,z)=(x∧¬y)∨z";
const PAIRS: &str = "f(x_1,x_2,x_3,x_4,x_5,x_6)=(x_1∧x_2)∨(x_3∧x_4)∨(x_5∧x_6)";

/// 種類の文にある節の数
#[track_caller]
fn nodes(text: &str, want: usize) {
    let s = scene(text);
    // けたをそろえる空白は除いて見る
    assert!(s.kind.replace('\u{2007}', "").contains(&format!("節 {want} 個")), "{text}: {}", s.kind);
}

#[test]
fn sizes() {
    for (order, want) in [("x,y,z", 3), ("z,x,y", 3), ("x,z,y", 4)] {
        nodes(&format!("{F} ; {{bdd}} (f;{order})"), want);
        nodes(&format!("{F} ; {{bdd}} (f,{order})"), want);
        nodes(&format!("{F} ; {{bdd}} (f;({order}))"), want);
        nodes(&format!("{F} ; {{bdd}} ((¬x∧f(0,y,z))∨(x∧f(1,y,z)),{order})"), want);
    }
    for order in ["x,y,z", "y,z,x", "z,y,x"] {
        nodes(&format!("m(x,y,z)=(x∧y)∨(y∧z)∨(z∧x) ; {{bdd}} (m;{order})"), 4);
        nodes(&format!("p(x,y,z)=x⊕y⊕z ; {{bdd}} (p;{order})"), 5);
    }
    nodes(&format!("{PAIRS} ; {{bdd}} (f;x_1,x_2,x_3,x_4,x_5,x_6)"), 6);
    nodes(&format!("{PAIRS} ; {{bdd}} (f;x_1,x_3,x_5,x_2,x_4,x_6)"), 14);
    // 順を書かなければ、引数の順
    nodes(&format!("{F} ; {{bdd}} (f)"), 3);
    nodes("{bdd} (x∧y;y,x)", 2);
    // 引数の名前を変えても（x∧¬y と同じ）
    nodes("g(b,a)=b∧¬a ; {bdd} (g;a,b)", 2);
    // 定数・使わない変数
    nodes("g(x,y)=x∨¬x ; {bdd} (g)", 0);
    nodes("{bdd} (x∧x;x,y)", 1);
}

/// 順を ⚙ で替えると、前と後の数が並ぶ。文の行の数と、ボタンの数は変わらない
#[test]
fn reordering() {
    let before = scene(&format!("{F} ; {{bdd}} (f;x,z,y)"));
    let after = scene(&format!("{F} ; ⚙bddorder=0 1 2 ; {{bdd}} (f;x,z,y)"));
    says(&before, "書いた順 (x, z, y) で 4 個 → 今の順 (x, z, y) で 4 個");
    says(&after, "書いた順 (x, z, y) で 4 個 → 今の順 (x, y, z) で 3 個");
    says(&after, "いちばん少ないのは (x, y, z) などの 3 個、多いのは (x, z, y) などの 4 個");
    assert_eq!((before.notes.len(), before.actions.len()), (after.notes.len(), after.actions.len()));
    // ボタンの先が、本当にその数
    let set = |s: &Scene, label: &str| s.actions.iter().find_map(|a| match &a.what { Act::Set(k, v) if a.label == label => Some(format!("{k}={v}")), _ => None }).unwrap();
    let s = scene(&format!("{PAIRS} ; {{bdd}} (f;x_1,x_3,x_5,x_2,x_4,x_6)"));
    nodes(&format!("{PAIRS} ; ⚙{} ; {{bdd}} (f)", set(&s, "いちばん少ない順にする")), 6);
    nodes(&format!("{PAIRS} ; ⚙{} ; {{bdd}} (f)", set(&s, "いちばん多い順にする")), 14);
    // 並べ替えでない設定は使わない
    nodes(&format!("{F} ; ⚙bddorder=0 0 2 ; {{bdd}} (f;x,z,y)"), 4);
    // どの順でも同じ関数は、そう言う
    says(&scene("p(x,y,z)=x⊕y⊕z ; {bdd} (p)"), "どの順にしても 5 個");
}

/// 割り当ての道
#[test]
fn paths() {
    let way = |text: &str, note: &str, tag: &str| {
        let s = scene(text);
        says(&s, note);
        assert_eq!(s.lines.iter().find(|l| l.name == "選んだ割り当ての道").unwrap().tags, [tag], "{text}");
    };
    way(&format!("{F} ; ⚙bddat=4 ; {{bdd}} (f;x,y,z)"), "(x, y, z) = (1, 0, 0) のとき、見る変数は 2 個で、値は 1", "x = 1 → y = 0 → 値は 1");
    way(&format!("{F} ; ⚙bddat=6 ; {{bdd}} (f;x,y,z)"), "(1, 1, 0) のとき、見る変数は 3 個で、値は 0", "x = 1 → y = 1 → z = 0 → 値は 0");
    // 順を替えても、割り当ては f の引数の順
    way(&format!("{F} ; ⚙bddat=6 ; {{bdd}} (f;z,x,y)"), "(1, 1, 0) のとき", "z = 0 → x = 1 → y = 1 → 値は 0");
    way(&format!("{F} ; ⚙bddat=1 ; {{bdd}} (f;z,x,y)"), "(0, 0, 1) のとき、見る変数は 1 個", "z = 1 → 値は 1");
}

/// ▶: 上から 1 段ずつ。多数決は、z の段で 3 本が 1 つに… 書いた順 x, y, z: y の段 2 個、z の段に着く枝は 2 本（x≠y）で 1 個
#[test]
fn unfolding() {
    let s = scene("m(x,y,z)=(x∧y)∨(y∧z)∨(z∧x) ; {bdd} (m;x,y,z)");
    let f = s.frames.as_ref().unwrap();
    assert!(f.texts[0].contains("始めは m の節 1 つ。ここから x = 0（破線）と x = 1（実線）") && f.texts[1].contains("y の段: 2 個（同じ関数は無い）"), "{:?}", f.texts);
    assert!(f.texts[2].contains("z の段: 分けた先が 2 個") && f.texts[3].contains("2 個 → 1 個"), "{:?}", f.texts);
    assert!(f.texts.last().unwrap().contains("4 個 → 2 個。節は全部で 4 個"), "{:?}", f.texts);
    assert_eq!(f.at, f.times.len() - 1);
    // 終わりのコマは、始めから入れてある絵と同じ
    for t in f.tracks.iter().filter(|t| t.part == Part::All) {
        let now = match t.target { Target::Lines(k) => &s.lines[k].points, Target::Fills(k) => &s.fills[k].points, _ => panic!() };
        let last = &t.data[t.data.len() - now.len()..];
        assert!(last.iter().zip(now).all(|(a, b)| a == b || a.is_nan() && b.is_nan()));
    }
    // 使わない変数の段は飛ばす
    let s = scene("g(x,y,z)=x⊕z ; {bdd} (g)");
    assert!(s.frames.unwrap().texts.iter().any(|t| t.contains("y には、どの節もよらない")));
}

#[test]
fn wrong_arguments() {
    error(&format!("{F} ; {{bdd}} (f;x,y,w)"), "f の変数は x, y, z です（w はありません）");
    error(&format!("{F} ; {{bdd}} (f;x,y,x)"), "x が 2 回");
    error("f(x,y)=x+y ; {bdd} (f;x,y)", "0・1 の関数ではありません");
    error("f(x,y)=x-y ; {bdd} (f)", "0・1 の関数ではありません");
    error("{bdd} (k;x,y)", "定義されていません");
    error("{bdd} ()", "決定図は");
    // 書いていない変数は後ろに置いて、そう言う
    says(&scene(&format!("{F} ; {{bdd}} (f;y)")), "順に書いていない x, z は、後ろに置きました");
}

/// スライダーの入った関数
#[test]
fn sliders() {
    nodes("a=1 ; f(x,y)=(x∧a)∨y ; {bdd} (f)", 2);
    nodes("a=0 ; f(x,y)=(x∧a)∨y ; {bdd} (f)", 1);
    error("a=0.5 ; f(x,y)=(x∧a)∨y ; {bdd} (f)", "0・1 の関数ではありません");
}

/// 節の数を、定義のまま数える: y の段の節は、x を決めて残る関数のうち、y で変わる違うものの数
#[test]
fn the_expansion() {
    let truth = |text: &str, want: bool| {
        let (c, row) = rows(text, true);
        let k = c.read(&row).unwrap_or_else(|e| panic!("{text}: {e}"));
        assert!(k.contains(if want { "（真）" } else { "（偽）" }), "{text}: {k}");
    };
    let all = "@forall(x∈⦃0,1⦄) @forall(y∈⦃0,1⦄) @forall(z∈⦃0,1⦄)";
    truth(&format!("{F} ; {all} f(x,y,z)=(¬x∧f(0,y,z))∨(x∧f(1,y,z))"), true);
    truth(&format!("{F} ; {all} f(x,y,z)=(¬x∧f(1,y,z))∨(x∧f(0,y,z))"), false);
    truth(&format!("{F} ; {all} f(x,y,z)=(¬y∧f(x,0,z))⊕(y∧f(x,1,z))"), true);
    truth(&format!("{F} ; {all} f(x,y,z)=(¬y∧f(x,0,z))⊕f(x,1,z)"), false);
}
