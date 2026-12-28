//! 分野ごとの見方の口（文書 25 の FV0a）のテスト。見本の命令 `@viewprobe`（`core/src/views/probe.rs`）で、部品と 5 つの表が全部つながっているかを見る。
//! 新しい機能のテスト（`view_<機能>.rs`）は、ここの書き方をまねる
#[path = "common/view.rs"]
mod view;

use graph_core::equation::Plot;
use graph_core::scene::{Part, Role, Target, Write};
use graph_core::views::{self, figure};
use view::{points, Sheet};

#[test]
fn every_part_is_drawn() {
    let s = Sheet::new(&["@viewprobe((1, 2), 5)"]).set("points", 9).scene(0);
    assert_eq!((s.kind.as_str(), s.feature), ("部品の見本", "probe"));
    assert_eq!((s.lines.len(), s.points.len(), s.fills.len(), s.arrows.len()), (3, 4, 1, 1));
    assert!(s.points.iter().any(|l| l.role == Role::Closed) && s.points.iter().any(|l| l.role == Role::Open));
    // 引数の点のまわりに描く。⚙ の値（点の数）が届く
    assert_eq!(s.lines[0].len(), 9);
    assert_eq!(points(&s.lines[0])[0], [1.0, 2.0, 0.0]);
    let f = s.frames.as_ref().unwrap();
    assert_eq!(f.times.len(), 5);
    assert!(f.tracks.iter().any(|t| t.target == Target::Cells && t.part == Part::Values && t.data.len() == 5 * 12));
    assert_eq!((s.cells.is_some(), s.labels.len(), s.graphs.len(), s.actions.len()), (true, 1, 1, 1));
    // つかめる点: 行の中の 0 番目・1 番目の数に書き戻す
    assert_eq!(s.handles[0].at, [1.0, 2.0, 0.0]);
    assert_eq!(s.handles[0].write, [Write::Number(0), Write::Number(1), Write::None]);
    // 引数は省ける。{名前}(…) の形（\operatorname の文）も同じ
    assert_eq!(Sheet::new(&["{viewprobe}()"]).scene(0).frames.unwrap().times.len(), 8);
}

#[test]
fn sliders_are_counted_and_written_back() {
    let sheet = Sheet::new(&["@viewprobe((a, 2), 2n)"]).param("a", 3.0).param("n", 2.0);
    let l = sheet.read(0).unwrap();
    assert_eq!(l.used_params, ["a", "n"]);
    let Plot::Scene(s) = l.plot else { panic!() };
    assert_eq!(s.handles[0].write, [Write::Param("a".into()), Write::Number(0), Write::None]);
    assert_eq!(s.frames.unwrap().times.len(), 4);
    // 決めていない名前は、その名前の誤り（画面がスライダーを足すボタンを出す）。スライダーにできない座標なら、書き方の誤り
    for (row, want) in [("@viewprobe((a, 2))", "変数 'a' はここでは使えません"), ("@viewprobe((x, 2))", "数とスライダーだけ")] {
        let e = Sheet::new(&[row]).error(0);
        assert!(e.contains(want), "{row}: {e}");
    }
}

#[test]
fn plot_returns_the_scene() {
    let mut r = Sheet::new(&["@viewprobe((1, 2), 3)"]).set("points", 5).mesh(0);
    let (head, data) = (r.scene_head(), r.take_scene_data());
    assert!(head.starts_with("{\"feature\":\"probe\",\"over\":false") && head.contains("\"title\":\"端の高さ\"") && head.contains("\"keep\":{\"left\":\"-10\"}"), "{head}");
    assert_eq!(&data[..3], &[1.0, 2.0, 0.0]);
    assert!(r.positions().is_empty());
    assert_eq!(r.kind(), "部品の見本");
    // ⚙ の値は、次の plot 1 回だけに効く
    let r = Sheet::new(&["y=x^2"]).mesh(0);
    assert!(r.scene_head().is_empty() && !r.positions().is_empty());
}

#[test]
fn over_keeps_the_usual_graph() {
    let sheet = Sheet::new(&["y=x+@viewprobe(2)"]);
    assert_eq!(sheet.graph(0, &[0.0, 1.5]), [2.0, 3.5]);
    assert_eq!(points(&sheet.over(0).lines[0]), [[-10.0, 2.0, 0.0], [10.0, 2.0, 0.0]]);
    let r = sheet.mesh(0);
    assert!(r.scene_head().starts_with("{\"feature\":\"probe\",\"over\":true") && !r.positions().is_empty() && r.kind().starts_with("y = f"), "{}", r.kind());
}

#[test]
fn claimed_names_are_used_from_other_rows() {
    let sheet = Sheet::new(&["X∼@viewprobe(a)", "y=x+X", "y=X_(3)", "y=X_4", "y=X(x)", "y=X_(5)(x)", "y=X_6(x)", "y=@sum(k,1,3) X_(k)"]).param("a", 2.0);
    let l = sheet.read(0).unwrap();
    assert_eq!((l.kind.as_str(), l.def.as_deref()), ("X の定義（名前の見本）", Some("X")));
    assert_eq!(l.used_params, ["a"]);
    for (k, want) in [(1, 12.0), (2, 5.0), (3, 6.0), (4, 20.0), (5, 25.0), (6, 26.0), (7, 12.0)] {
        assert_eq!(sheet.graph(k, &[10.0]), [want], "{k}");
        // 使った行・その行のスライダーを数える（変わったら計算し直される）
        let l = sheet.read(k).unwrap();
        assert_eq!((l.used, l.used_params), (vec!["X".to_string()], vec!["a".to_string()]), "{k}");
    }
    // 同じ名前のスライダーがあれば、そちらが勝つ
    assert_eq!(sheet.param("X", 1.0).graph(1, &[10.0]), [11.0]);
}

#[test]
fn a_claimed_row_can_be_rewritten() {
    // 書き直した文 X_(n)=2n は、数列の定義として今までの道が描き、ほかの行からも数列として使える
    let sheet = Sheet::new(&["X∼@viewprobe(2,1)", "y=x+X_(3)"]);
    let l = sheet.read(0).unwrap();
    assert_eq!(l.def.as_deref(), Some("X"));
    assert!(!matches!(l.plot, Plot::Scene(_)) && l.kind.contains("数列"), "{}", l.kind);
    assert_eq!(l.over.unwrap().feature, "probe");
    assert_eq!(sheet.graph(1, &[10.0]), [16.0]);
}

#[test]
fn figures_of_named_rows() {
    // 円板（三角形と縁）・円（曲線）・点・関数のグラフ
    let rows = ["S=⦃(x,y)∣x^2+y^2≤1⦄", "c(t)=(2cos(t),sin(t))", "P=(3,1)", "f(x)=x^2", "Q=[(0,1),(1,2),(3,2)]"];
    let of = |name: &str| {
        let mut all = rows.to_vec();
        let last = format!("@viewprobe((0,0),1,{name})");
        all.push(&last);
        Sheet::new(&all).scene(5)
    };
    let area = |t: &[f64]| t.chunks_exact(9).map(|p| 0.5 * ((p[3] - p[0]) * (p[7] - p[1]) - (p[6] - p[0]) * (p[4] - p[1])).abs()).sum::<f64>();
    let s = of("S");
    assert!((area(&s.fills[1].points) - std::f64::consts::PI).abs() < 0.02, "{}", area(&s.fills[1].points));
    assert!(points(&s.lines[3]).iter().filter(|p| p[0].is_finite()).all(|p| (p[0].hypot(p[1]) - 1.0).abs() < 1e-3));
    let c = points(&of("c").lines[3]);
    assert!(c.len() > 100 && c.iter().all(|p| ((p[0] / 2.0).powi(2) + p[1].powi(2) - 1.0).abs() < 1e-5));
    assert_eq!(points(&of("P").points[4]), [[3.0, 1.0, 0.0]]);
    assert_eq!(points(&of("Q").points[4]).len(), 3);
    assert!(points(&of("f").lines[3]).iter().filter(|p| p[0].is_finite()).all(|p| (p[1] - p[0] * p[0]).abs() < 1e-4));
    let l = Sheet::new(&["S=⦃(x,y)∣x^2+y^2≤a⦄", "@viewprobe((0,0),1,S)"]).param("a", 1.0).read(1).unwrap();
    assert_eq!((l.used, l.used_params), (vec!["S".to_string()], vec!["a".to_string()]));
    assert_eq!(l.kind, "部品の見本");
    assert!(Sheet::new(&["@viewprobe((0,0),1,S)"]).error(0).contains("図形 S がありません"));
    let _ = figure;
}

#[test]
fn asking_for_samples() {
    graph_core::definitions("f(x)=a x^2\na_(n)=n^2");
    let r = graph_core::view_answer("samples", "0,2,5", "f(x)=a x^2", "a", &[3.0, 0.0]).unwrap();
    assert_eq!(r.data, [0.0, 0.75, 3.0, 6.75, 12.0]);
    assert_eq!(r.head, "{\"kind\":\"function\",\"from\":0,\"to\":2,\"n\":5}");
    graph_core::definitions("a_(n)=n^2");
    let r = graph_core::view_answer("samples", "2,6,100", "a_(n)=n^2", "", &[]).unwrap();
    assert_eq!((r.data.as_slice(), r.head.as_str()), (&[4.0, 9.0, 16.0, 25.0, 36.0][..], "{\"kind\":\"sequence\",\"from\":2,\"to\":6,\"n\":5}"));
    // 音の 2 秒分（88,200 点）も 1 回で
    let r = graph_core::view_answer("samples", "0,2,88201", "y=sin(2π 441 x)", "", &[]).unwrap();
    assert!(r.data.len() == 88201 && r.data[50].abs() < 1e-6 && (r.data[25] - 1.0).abs() < 1e-6);
    assert!(graph_core::view_answer("samples", "0,1,5", "x^2+y^2=1", "", &[]).unwrap_err().contains("1 変数の関数"));
    assert!(graph_core::view_answer("samples", "0,1,5", "z=x y", "", &[]).is_err());
}

#[test]
fn names_are_reserved_but_the_users_definition_wins() {
    for (row, name) in [
        ("f(x)={fit}(P,a x+b)", "fit"), ("y={interp}(P)(x)", "interp"), ("{spline}(P)", "spline"), ("{bezier}(P)", "bezier"), ("{hull}(P)", "hull"),
        ("{voronoi}(P)", "voronoi"), ("{delaunay}(P)", "delaunay"), ("{act}(S,f)", "act"), ("{frame}(c,a)", "frame"),
        ("{spectrum}(f)", "spectrum"), ("{table}(c,12,12)", "table"), ("@table(c,12,12)", "table"), ("{cells}(S,h)", "cells"),
    ] {
        // まだ無い機能は「準備中です」、できた機能は自分の答えか自分の誤り。どちらでも「決めていない名前」にはならない
        if let Err(e) = Sheet::new(&["P=[(0,1),(1,2)]", row]).read(1) {
            assert!(!e.contains(&format!("'{name}'")) && (!e.contains("準備中") || e == format!("{name} は準備中です")), "{row}: {e}");
        }
    }
    // 分布は ∼ の右だけ（FV1 ができるまでは「準備中」）
    for row in ["X∼{Exp}(2)", "X_(k)∼N(0,1)"] {
        if let Err(e) = Sheet::new(&[row]).read(0) {
            assert!(e.contains("準備中"), "{row}: {e}");
        }
    }
    // 分布の名前は ∼ の右だけ（中身のテストは view_random.rs）
    assert!(Sheet::new(&["X∼{Exp}(2)"]).kind(0).contains("Exp(2)"));
    assert!(Sheet::new(&["y={Exp}(2)"]).read(0).is_err());
    // 利用者の定義・スライダーが勝つ
    let sheet = Sheet::new(&["{fit}(x)=x^2", "y={fit}(3)", "{table}(x)=x+1", "y={table}(x)", "{fit}(2)"]);
    assert_eq!(sheet.graph(1, &[0.0]), [9.0]);
    assert_eq!(sheet.graph(3, &[4.0]), [5.0]);
    assert!(sheet.read(4).is_ok());
    assert_eq!(Sheet::new(&["y={table}(x+1)"]).param("table", 2.0).graph(0, &[4.0]), [10.0]);
    // 1 行にそれだけを書く命令を、式の中に書いた
    assert!(Sheet::new(&["y=2{act}(S,f)"]).error(0).contains("1 行にそれだけ"));
}

#[test]
fn probabilities_reach_the_engine() {
    // latexToText が P(X ≤ 1)・P(X ≤ 1, Y ≤ 1)・P(X ≤ 1 ∣ Y > 0)・𝔼[X²]・𝕍[X] から作る文は、どれも読める（値のテストは view_random.rs）
    for row in [
        "@prob(@cases(1,X<=1;0))", "y= @prob(@cases(1,(X<=1)∧(Y<=1);0))", "4 @prob(@cases(1,U^(2)+V^(2)<=1;0))",
        "@prob(@cases(1,X<=1;0),@cases(1,Y>0;0))", "y= @prob(@cases(1,X>x;0))", "@mean(X^(2))", "y=x @var(X)",
    ] {
        let l = Sheet::new(&["X,Y∼N(0,1)", "U,V∼U(0,1)", row]).read(2);
        assert!(l.is_ok(), "{row}: {:?}", l.err());
    }
    // 自分の関数 P(x) は、今までどおり
    assert_eq!(Sheet::new(&["P(x)=x^2", "y=P(x)"]).graph(1, &[3.0]), [9.0]);
}

#[test]
fn integer_ranges_that_end_at_a_letter() {
    // latexToText が {(k, k²) ∣ k ∈ {0, …, n−1}} から作る文（番号の終わりがスライダー。前は「数で書いてください」の誤り）
    let sheet = Sheet::new(&["⦃(k,k^(2))∣(k∈ℤ)∧(0<=k<=n-1)⦄"]).param("n", 4.0);
    let l = sheet.read(0).unwrap();
    assert_eq!(l.used_params, ["n"], "{}", l.kind);
    // 足すのは、下のボタン「元の点を見る」（views/fibres.rs）だけ
    let s = sheet.over(0);
    assert!(s.points.is_empty() && s.lines.is_empty() && s.labels.is_empty() && s.notes.is_empty() && s.actions.len() == 1, "今までの集合の道で描く: {}", l.kind);
}

#[test]
fn the_star_between_values_is_a_product() {
    // 数・スライダー・値どうしは積で、どう読んだかを 1 行で出す（関数の名前どうしは畳み込み。FV8 の view_signal.rs）
    let sheet = Sheet::new(&["f(x)=x+1", "g(x)=2x", "y=2⊛x", "y=f(x)⊛g(x)", "y=a⊛f(x)", "y=z^∗"]).param("a", 3.0).param("z", 1.0);
    for (k, want) in [(2, 6.0), (3, 24.0), (4, 12.0)] {
        assert_eq!(sheet.graph(k, &[3.0]), [want], "{k}");
        assert!(sheet.kind(k).contains("∗ は積と読みました"), "{}", sheet.kind(k));
    }
    assert!(!sheet.kind(5).contains("積と読みました"));
}

#[test]
fn the_letter_i_is_an_index_in_a_definition() {
    let sheet = Sheet::new(&["c(i,j)=mod(i j,7)", "y=c(2,3)", "y=c(3,5)x", "d(i)=i^2+1", "y=d(3)", "y=i^2"]);
    assert_eq!(sheet.graph(1, &[0.0]), [6.0]);
    assert_eq!(sheet.graph(2, &[2.0]), [2.0]);
    assert_eq!(sheet.graph(4, &[0.0]), [10.0]);
    // ほかの行の i は虚数単位のまま
    assert_eq!(sheet.graph(5, &[0.0]), [-1.0]);
    // 同じ名前をほかの行が定義していれば、f(i) = … は今までどおり虚数単位での値
    let sheet = Sheet::new(&["f(z)=z^2", "f(i)=-1", "y=f(3)"]);
    assert_eq!(sheet.graph(2, &[0.0]), [9.0]);
}

#[test]
fn rows_without_a_context_do_not_draw() {
    // 絵の要らない頼み（POI の相手の行など）: 種類の文だけ
    use graph_core::equation::{compile_with, Space};
    let Plot::Scene(s) = compile_with("@viewprobe((1,2),5)", &Default::default(), &Space::standard()).unwrap() else { panic!() };
    assert!(s.lines.is_empty() && s.kind == "部品の見本");
    assert!(views::has("fit") && !views::has("orbit") && !views::has("sin"));
}
