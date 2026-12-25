//! 文書 37 の LN5: 空間と写像。
//!
//! 文の答えは手計算で決めた表 `data/spaces_and_maps.tsv`（番号・分野・行（LaTeX）・答え・理由）。`data/spaces_and_maps.txt` は、その行を画面が
//! 計算エンジンの文に直したもの（同じ順。web の `latexSpaces.test.ts` が、今の変換と同じかを見る）
#[path = "common/sets.rs"]
mod sets;
#[path = "common/view.rs"]
mod view;

use graph_core::scene::Scene;
use view::Sheet;

#[test]
fn every_statement_gets_the_right_answer() {
    sets::check_table(include_str!("data/spaces_and_maps.tsv"), include_str!("data/spaces_and_maps.txt"));
}

fn sheet(rows: &[&str]) -> Sheet {
    Sheet::new(rows)
}

/// 最後の行の種類の文と注
fn read(rows: &[&str]) -> String {
    let k = rows.len() - 1;
    match sheet(rows).read(k) {
        Err(e) => format!("誤り: {e}"),
        Ok(l) => {
            let notes = if let graph_core::equation::Plot::Scene(s) = &l.plot { s.notes.join(" ／ ") } else { String::new() };
            format!("{} ／ {notes}", l.kind)
        }
    }
}

fn last(rows: &[&str]) -> Scene {
    sheet(rows).scene(rows.len() - 1)
}

const U: &str = "U= @span((1,0,1),(0,1,1))";
const W: &str = "W=⦃(x,y,z)∣((x,y,z)∈[-∞,∞]×[-∞,∞]×[-∞,∞])∧(x+y+z=0)⦄";
const T: &str = "@spacemap(T;ℝ^(3);ℝ^(2);x,y,z;(x+y,y-z))";

#[test]
fn rows_say_the_space_and_its_dimension() {
    let cases: &[(&[&str], &[&str])] = &[
        (&[U, W, "U∩W"], &["span{(1, −1, 0)}", "1 次元", "3 = 2 + 2 − 1"]),
        (&[U, W, "U+W"], &["ℝ³", "3 次元"]),
        (&[U, W, "@dim (U∩W)"], &["dim (U∩W) = 1", "3 = 2 + 2 − 1"]),
        (&["P=@span((1,2,0,1))", "Q=@span((0,1,1,0),(1,0,0,0))", "P+Q"], &["3 次元", "ℝ⁴ の中", "P ⊕ Q"]),
        (&[U, "ℝ^(3)/U"], &["商空間", "1 次元", "3 − 2 = 1"]),
        (&[T, "@ker T"], &["ker T = span{(1, −1, −1)}", "1 次元"]),
        (&[T, "T^(-1)(((3,1)))"], &["span{(1, −1, −1)}", "平行に動かした"]),
        (&["V={polys}(ℝ,t,2)"], &["V = ℝ[t]（2 次以下）" , "3 次元", "1、t、t²"]),
        (&["V=ℝ^(5)"], &["5 次元"]),
        (&["U=⦃p∣(p∈{polys}(ℝ,t,3))∧(p(1)=0,p'(1)=0)⦄"], &["2 次元"]),
        (&["V={polys}({vec_F}_4,t,2)"], &["誤り", "素数"]),
        (&[T], &["線型写像 T: ℝ³ → ℝ²（階数 2、核は 1 次元。全射。単射ではない）", "[1 1 0; 0 1 −1]"]),
        (&["@spacemap(T;ℝ^(3);ℝ^(2);x,y,z;(x+y,y-z+1))"], &["線型でない写像", "T(0) = (0, 1)"]),
        (&["@spacemap(T;ℝ^(3);ℝ;x,y,z;x y+z)"], &["線型でない写像", "T(2u)"]),
        (&["@spacemap(T;ℝ^(3);ℝ;x,y,z;abs(x)+z)"], &["線型でない写像", "u = "]),
        (&["@arrow D=⦃(p,y)∣((p,y)∈{polys} (ℝ,t,3)× {polys} (ℝ,t,2))∧(y=p')⦄"], &["線型写像 D", "階数 3、核は 1 次元", "ker D = span{1}"]),
        (&["@arrow D=⦃(p,y)∣((p,y)∈{polys} (ℝ,t,3)× {polys} (ℝ,t,1))∧(y=p')⦄"], &["誤り", "終域"]),
        (&["@arrow T=⦃(A,y)∣((A,y)∈M_2(ℝ)×M_2(ℝ))∧(y=A^(T))⦄"], &["全単射"]),
        (&["@arrow T=⦃(A,y)∣((A,y)∈M_2(ℝ)×ℝ)∧(y=@det A)⦄"], &["線型でない写像", "T(2u) = "]),
        (&["(1,2,0,0)∧(0,1,3,0)"], &["e₁∧e₂ + 3 e₁∧e₃ + 6 e₂∧e₃"]),
        (&["(1,2,0,0)∧(2,4,0,0)"], &["外積代数の元 0"]),
        (&["{relations}((1,0),(0,1),(1,1))"], &["span{(1, 1, −1)}", "= 0", "3 − 関係の次元 1 = 張る空間の次元 2"]),
        (&["{relations}((1,0),(0,1))"], &["1 次独立"]),
    ];
    let mut wrong = Vec::new();
    for (rows, want) in cases {
        let got = read(rows);
        for w in *want {
            if !got.contains(w) {
                wrong.push(format!("{rows:?}\n    「{w}」が無い: {got}"));
            }
        }
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

/// 自分で決めた和と定数倍: 法則を 1 つずつ。成り立たないものは反例つき
#[test]
fn spaces_with_their_own_operations() {
    let laws = |ops: &[&str], tuple: &str| read(&[ops, &[tuple]].concat());
    let got = laws(&["x⊕y=xy", "a⊙x=x^(a)"], "V=((0,∞),⊕,⊙)");
    assert!(got.contains("ベクトル空間 V（ℝ の上で 1 次元）") && got.contains("零ベクトル 1"), "{got}");
    // 名前を替えても、余分な 2 倍があれば壊れる
    let got = laws(&["u⊕v=2u v", "k⊙u=u^(k)"], "W=((0,∞),⊕,⊙)");
    assert!(got.contains("W はベクトル空間ではありません"), "{got}");
    // ずらした和: 零ベクトルは −1
    let got = laws(&["x⊕y=x+y+1", "a⊙x=a x+a-1"], "V=(ℝ,⊕,⊙)");
    assert!(got.contains("ℝ の上で 1 次元") && got.contains("零ベクトル −1"), "{got}");
    let got = laws(&["x⊕y=x+y+1", "a⊙x=a x"], "V=(ℝ,⊕,⊙)");
    assert!(got.contains("ベクトル空間ではありません") && got.contains("(a+b)⊙x"), "{got}");
    // 2 つ目の成分を動かさない定数倍
    let plane = "(x,y)⊕(u,v)=(x+u,y+v)";
    let got = laws(&[plane, "a⊙(x,y)=(a x,a y)"], "V=(ℝ^(2),⊕,⊙)");
    assert!(got.contains("ℝ の上で 2 次元"), "{got}");
    let got = laws(&[plane, "a⊙(x,y)=(a x,y)"], "V=(ℝ^(2),⊕,⊙)");
    assert!(got.contains("ベクトル空間ではありません（成り立たない法則が 1 個）"), "{got}");
    // 定数倍が台の外へ出る
    let got = laws(&["x⊕y=x y", "a⊙x=a x"], "V=((0,∞),⊕,⊙)");
    assert!(got.contains("ベクトル空間ではありません") && got.contains("定数倍が閉じている"), "{got}");
    // 使う行
    let ops = ["x⊕y=xy", "a⊙x=x^(a)", "V=((0,∞),⊕,⊙)"];
    for (row, truth) in [("2⊕3=6", "（真）"), ("2⊕3=5", "（偽）"), ("2⊙3=9", "（真）"), ("2⊙(3⊕4)=2⊙3⊕2⊙4", "（真）"), ("2⊙3=8", "（偽）"), ("@dim V=1", "（真）"), ("@dim V=2", "（偽）")] {
        let got = read(&[&ops[..], &[row]].concat());
        assert!(got.contains(truth), "{row}: {got}");
    }
    // 組の行が無くても、決めた演算（文書 43）。決めていなければ、論理の記号のまま
    assert!(read(&["x⊕y=xy", "2⊕3=6"]).contains("（真）") && read(&["x⊕y=xy", "2⊕3=5"]).contains("（偽）"));
    assert!(read(&["1⊕1=0"]).contains("（真）"));
}

#[test]
fn dual_bases_and_extensions() {
    let got = read(&["{cal_B}=((1,1),(1,-1))", "{cal_B}^(∗)"]);
    assert!(got.contains("b₁*(v) = (1/2)x + (1/2)y") && got.contains("b₂*(v) = (1/2)x − (1/2)y"), "{got}");
    let got = read(&["B=(1,t-1,(t-1)^(2))", "B^(∗)"]);
    assert!(got.contains("b₁*(v) = c₀ + c₁ + c₂") && got.contains("b₂*(v) = c₁ + 2c₂"), "{got}");
    // 1 本のベクトル・行列の * は、今までの読み
    assert!(!read(&["A=⟦1,2;3,4⟧", "A^(∗)"]).contains("双対"));
    let got = read(&["{extend}((1,0,1),(0,1,1))"]);
    assert!(got.contains("(1, 0, 0) を足す"), "{got}");
    assert!(read(&["{extend}((1,2),(2,4))"]).contains("1 次従属"));
}

/// 値になる書き方は、行列・数としてほかの式で使える
#[test]
fn matrices_and_numbers_go_on() {
    let t = "T(x,y)=(2x+y,x+2y)";
    let b = "B=((1,1),(1,-1))";
    // 行列式・べき・積
    for (rows, truth) in [
        (vec![t, b, "@det(@class(T,B))=3"], "（真）"),
        (vec![t, b, "@det(@class(T,B))=4"], "（偽）"),
        (vec![t, b, "@class(T,B)^(2)=⟦9,0;0,1⟧"], "（真）"),
        (vec![t, b, "@class(T,B)^(2)=⟦9,0;0,2⟧"], "（偽）"),
        (vec![t, "@det T=3"], "（真）"),
        (vec![t, "@tr T=3"], "（偽）"),
        (vec![T, "@rank T=2"], "（真）"),
        (vec![T, "@rank T=1"], "（偽）"),
    ] {
        let got = read(&rows);
        assert!(got.contains(truth), "{rows:?}: {got}");
    }
    // 直線の傾きに次元を使う
    let s = sheet(&[U, W, "y=@dim(U∩W) x+@dim(U+W)"]);
    assert_eq!(s.graph(2, &[0.0, 2.0]), [3.0, 5.0]);
}

/// スライダーを動かすと、その値での答えになる（重なった瞬間だけ次元が変わる）
#[test]
fn sliders_change_the_dimension() {
    let rows = ["U=@span((1,a),(2,4))", "@dim U"];
    for (a, d) in [(1.0, "2"), (2.0, "1"), (2.5, "2")] {
        let s = Sheet::new(&["U=@span((1,a,0),(2,4,0))", "@dim U"]).param("a", a);
        assert!(s.kind(1).contains(&format!("= {d}")), "a = {a}: {}", s.kind(1));
        let s = Sheet::new(&rows).param("a", a);
        assert!(s.kind(1).contains(&format!("= {d}")), "a = {a}: {}", s.kind(1));
    }
}

/// 表現行列の数を領域に使っても、スライダーで GLSL が変わらない（変わる数は uniform）
#[test]
fn sliders_do_not_rebuild_the_shader() {
    let at = |defs: &str, src: &str, k: f64| {
        graph_core::definitions(defs);
        graph_core::plot(src, &[-4.0, 4.0, -4.0, 4.0, -4.0, 4.0], 60, 40, "t", &[0.0, 5.0], "k", &[k, 0.0], "", 3, &[0, 1, 2], &[0.0; 3], &[f64::NAN; 6], "", &[], 16, &[0.0; 10], &[0.0; 5], 0.0, 0, false, true, 1, false, 0)
            .unwrap_or_else(|_| panic!("{src} が描けない"))
    };
    let defs = "T(x,y)=(2x+k y,x+3y)\nB=((1,1),(1,-1))";
    let src = "⦃(x,y)∣y<@det(@class(T,B)) x+k⦄";
    let first = at(defs, src, 0.3);
    assert!(!first.gpu2d_glsl().is_empty());
    for j in 0..=20 {
        let k = -1.0 + 0.1 * f64::from(j);
        let g = at(defs, src, (k * 10.0).round() / 10.0);
        assert!(g.gpu2d_glsl() == first.gpu2d_glsl(), "k = {k} で GLSL が変わる");
    }
}

/// 断るべきものを、違う答えで通さない
#[test]
fn refusals_say_why() {
    for (rows, want) in [
        (vec!["T(x,y)=(2x+y,x+2y)", "B=((1,1),(2,2))", "@class(T,B)=⟦1,0;0,1⟧"], "基底ではありません"),
        (vec![T, "B=((1,1),(1,-1))", "@class(T,B)=⟦1,0;0,1⟧"], "基底を 2 つ"),
        (vec!["U=@span((1,0,1))", "V=@span((0,0,1))", "@dim(V/U)=0"], "V の部分空間"),
        (vec!["U=@span((1,sqrt(2),0))", "@dim U=1"], "正確に計算できません"),
        (vec!["@dim {vec_F}_6^(2)=2"], "素数"),
        (vec!["U=@span((1,0,1))", "P=@span((1,0,1,0))", "U=P"], "別の空間"),
        (vec!["@spacemap(T;ℝ^(3);ℝ^(2);x,y,z;(x+y,y^(2)))", "@ker T=⦃0⦄"], "線型写像ではありません"),
    ] {
        let got = read(&rows);
        assert!(got.starts_with("誤り") && got.contains(want), "{rows:?}: {got}");
    }
}

/// 前からの行の読みは変えない
#[test]
fn other_rows_are_left_alone() {
    // 平面の部分空間は、今までの円 2 つの図・√2 の入った向きでも
    let got = read(&["a=@span((1,sqrt(2)))", "b=@span((sqrt(2),2))", "a=b"]);
    assert!(got.contains("（真）"), "{got}");
    let got = read(&["A=⟦1,2;2,4⟧", "@ker A"]);
    assert!(got.contains("ker A = span{(2, −1)}"), "{got}");
    // 同値類・虚部・集合の割り算の形
    let got = read(&["R=⦃(1,1),(2,2),(1,2),(2,1),(3,3)⦄", "@class(1,R)"]);
    assert!(!got.contains("基底"), "{got}");
    let got = read(&["y=Im((1+x i)^(2))"]);
    assert!(got.contains("y"), "{got}");
}

#[test]
fn pictures() {
    let s = last(&[U, W, "U+W"]);
    assert!(s.notes.iter().any(|n| n.contains("3D 表示")), "{:?}", s.notes);
    let solid = |rows: &[&str]| sheet(rows).solid().scene(rows.len() - 1);
    let s = solid(&[U, W, "U∩W"]);
    assert!(s.fills.len() == 2 && !s.lines.is_empty() && s.labels.len() == 3, "面 {}・札 {}", s.fills.len(), s.labels.len());
    // 商: つかめる代表と、平行な層
    let s = last(&["ℝ^(2)/@span((1,1))"]);
    assert!(s.handles.len() == 1 && s.lines.len() >= 7, "{}", s.lines.len());
    // 準同型定理: ▶ で動く
    let s = last(&["T(x,y)=(x+y,2x+2y)", "ℝ^(2)/@ker T≃Im T"]);
    assert!(s.frames.is_some() && s.handles.len() == 1);
    // 1 次関係: 矢印は、いつも始めに戻る
    let s = last(&["{relations}((1,0),(0,1),(1,1))"]);
    let (first, end) = (s.arrows[0].from, s.arrows[2].to);
    assert!((0..3).all(|k| (first[k] - end[k]).abs() < 1e-9), "{first:?} {end:?}");
    let f = s.frames.expect("コマがある");
    for c in f.tracks[0].data.chunks(18) {
        assert!((0..3).all(|k| (c[k] - c[15 + k]).abs() < 1e-9));
    }
    assert!(!last(&["V={polys}(ℝ,t,2)"]).lines.is_empty());
}

/// 空間の間の写像の行には、数の関係の判定（標本で調べる 10 個の性質・「写像か」の帯）を重ねない。数の写像には、今までどおり出す
#[test]
fn maps_between_spaces_are_not_sampled_as_relations() {
    use graph_core::{definitions, plot, relation_counts, relation_style};
    let judged = |rows: &[&str]| {
        definitions(&rows.join(&char::from(10).to_string()));
        relation_style(1, -1, &[-5.0, 5.0, -5.0, 5.0]);
        relation_counts(1, 400, 300);
        let dom = [-5.0, 5.0, -5.0, 5.0, -1.0, 1.0];
        let src = rows[rows.len() - 1];
        let m = plot(src, &dom, 150, 80, "", &[], "", &[], "", 3, &[0, 1, 2], &[0.0; 3], &[f64::NAN; 6], "", &[], 16, &[0.0; 10], &[0.0; 5], 0.0, 0, false, true, 1, false, 0)
            .unwrap_or_else(|_| panic!("{src} が描けない"));
        (m.relation_available(), !m.relation().is_empty(), m.relation_counts_available())
    };
    assert_eq!(judged(&["V={polys}(ℝ,t,2)", "@spacemap(D;V;V;p;p')"]), (false, false, false));
    assert_eq!(judged(&["@arrow k= ⦃(x,y)∣((x,y)∈ℝ×[0,1])∧(y=x^(2))⦄"]), (true, true, true));
}

/// 分数で書けない成分の張る空間（名前で決める行も）は、前からの道が答える
#[test]
fn spans_of_rough_directions_keep_their_rows() {
    for rows in [&["c= @span(( cos (1), sin (1)))"][..], &["c= @span((pi,1,2))"], &["@span(( cos (1), sin (1)))"], &["c= @span(( cos (1), sin (1)))", "c"]] {
        let t = read(rows);
        assert!(t.contains("1 次元") && !t.contains("誤り"), "{rows:?}: {t}");
    }
}

/// Im・ker は、数の虚部・関数の値域・群の準同型の核でもある。空間の言葉が横取りしない
#[test]
fn image_and_kernel_of_other_things_are_left_alone() {
    for (rows, want) in [
        (&["f(x)=x^2-2x", "Im f"][..], "[−1, ∞)"),
        (&["f(x)=3sin(2x)", "Im f"], "[−3, 3]"),
        (&["@arrow f=⦃(x,y)∣((x,y)∈ℤ/6ℤ×ℤ/6ℤ)∧(y=2x)⦄", "@ker f"], "2 個: 0, 3"),
        (&["T(x,y)=(x+y,x-y)", "Im T"], "2 次元"),
    ] {
        let t = read(rows);
        assert!(t.contains(want) && !t.contains("誤り"), "{rows:?}: {t}");
    }
}

/// 次元・小行列式を数に替えるとき、前の係数の数字とつながらない（$2\dim U$ が 23、$4\Lambda^2I_2$ が 41 になっていた）
#[test]
fn coefficients_do_not_join_the_value() {
    for (rows, truth) in [
        (&["{Lambda} ^(2)(2I_2)=4 {Lambda} ^(2)I_2"][..], true),
        (&["{Lambda} ^(2)(2I_2)=2 {Lambda} ^(2)I_2"], false),
        (&["2 {Lambda} ^(2)(2I_2)=8"], true),
        (&["2 {Lambda} ^(2)(2I_2)=24"], false),
        (&["A=⟦0,1;1,0⟧", "3 {Lambda} ^(2)A=-3"], true),
        (&["A=⟦0,1;1,0⟧", "( {Lambda} ^(2)A)^(2)=1"], true),
        (&["A=⟦0,1;1,0⟧", "3- {Lambda} ^(2)A=4"], true),
        (&["U=@span((1,0,0),(0,1,0))", "2 @dim U=4"], true),
        (&["U=@span((1,0,0),(0,1,0))", "2 @dim U=22"], false),
        (&["U=@span((1,0,0),(0,1,0))", "3 @dim U+1=7"], true),
        (&["U=@span((1,0,0),(0,1,0))", "2 @dim U+3 @dim U=10"], true),
    ] {
        let says = read(rows);
        let want = if truth { "成り立つ（真）" } else { "成り立たない（偽）" };
        assert!(says.contains(want), "{rows:?}: {says}");
    }
}
