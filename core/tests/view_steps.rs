//! 反復の歩み（文書 25 の FV4。`core/src/views/steps.rs`）と、写像の定義の中の ∇f（`expand.rs`）のテスト。
//! 正解は手計算（1 次の写像の閉じた形）か、ここに書き直した別の計算で出す
#[path = "common/view.rs"]
mod view;

use graph_core::equation::{compile_with, Plot, Space};
use graph_core::eval::Params;
use graph_core::expand::{install, Defs};
use graph_core::scene::{Part, Role, Scene, Target, Write, P3};
use view::{points, Sheet};

const VALLEY: &str = "f(x,y)=((x^(2)+10y^(2))/(2))";

/// 歩みの点（`k` 本目の方法）
fn dots(s: &Scene, k: usize) -> Vec<P3> {
    points(s.points.iter().filter(|l| l.role == Role::Main).nth(k).expect("点の層"))
}

#[track_caller]
fn near(got: &[P3], want: &[P3], tol: f64) {
    assert_eq!(got.len(), want.len());
    for (k, (g, w)) in got.iter().zip(want).enumerate() {
        for c in 0..3 {
            assert!((g[c] - w[c]).abs() <= tol * w[c].abs().max(1e-3), "{k} 歩目: {g:?} と {w:?}");
        }
    }
}

fn notes(s: &Scene) -> String {
    s.notes.join(" / ")
}

// ---- 文書 25 の FV4 の節の数値 ----

#[test]
fn descent_in_a_narrow_valley() {
    // ∇f = (x, 10y)。1 歩は x ↦ (1 − h)x, y ↦ (1 − 10h)y なので、p_k = (4(1 − h)^k, (1 − 10h)^k)
    let s = Sheet::new(&[VALLEY, "{descent} (f,(4,1),0.1,20)"]).scene(1);
    let want: Vec<P3> = (0..=20).map(|k| [4.0 * 0.9f64.powi(k), if k == 0 { 1.0 } else { 0.0 }, 0.0]).collect();
    near(&dots(&s, 0), &want, 1e-12);
    assert_eq!((s.kind.as_str(), s.feature), ("勾配降下の歩み（20 歩）", "steps"));
    assert_eq!((dots(&s, 0)[1][0], s.labels[0].text.as_str()), (3.6, "0"));
    // h = 0.18: y の倍率は −0.8（符号が変わり続ける = ジグザグ）
    let s = Sheet::new(&[VALLEY, "{descent} (f,(4,1),h,20)"]).param("h", 0.18).scene(1);
    let want: Vec<P3> = (0..=20).map(|k| [4.0 * 0.82f64.powi(k), (-0.8f64).powi(k), 0.0]).collect();
    near(&dots(&s, 0), &want, 1e-12);
    // 小さなグラフは f(p_k) = (16·0.82^{2k} + 10·0.8^{2k})/2
    let ys = &s.graphs[0].series[0].ys;
    for (k, y) in ys.iter().enumerate() {
        let w = (16.0 * 0.82f64.powi(2 * k as i32) + 10.0 * 0.8f64.powi(2 * k as i32)) / 2.0;
        assert!((y - w).abs() <= 1e-12 * w, "{k}");
    }
    assert_eq!((ys.len(), s.graphs[0].log), (21, [false, false]));
    assert!(notes(&s).contains("この先") && notes(&s).contains("(0, 0) に収束"), "{}", notes(&s));
}

#[test]
fn a_step_that_is_too_long_diverges() {
    // y の倍率は 1 − 10·0.21 = −1.1。|p| が 4×10¹² を超えるのは 1.1^k > 4×10¹² の初めの k
    let k = (1..).find(|k| 1.1f64.powi(*k) > 4e12).unwrap();
    let s = Sheet::new(&[VALLEY, "{descent} (f,(4,1),0.21,20)"]).scene(1);
    assert!(notes(&s).contains(&format!("この先 {k} 歩目で発散")), "{k}: {}", notes(&s));
    let want: Vec<P3> = (0..=20).map(|k| [4.0 * 0.79f64.powi(k), (-1.1f64).powi(k), 0.0]).collect();
    near(&dots(&s, 0), &want, 1e-11);
    // 書いた歩数の中で発散したら、そこまでを描いて印を付ける
    let s = Sheet::new(&[VALLEY, "{descent} (f,(4,1),0.21,1000)"]).scene(1);
    assert_eq!(dots(&s, 0).len(), k as usize);
    assert!(notes(&s).starts_with(&format!("{k} 歩目で発散")), "{}", notes(&s));
    assert!(s.points.iter().any(|l| l.role == Role::Warn));
    assert_eq!(s.kind, format!("勾配降下の歩み（1000 歩のうち {} 歩目まで）", k - 1));
    // 境目 h = 0.2 の手前は収束、ちょうどなら y は ±1 を行き来する
    assert!(notes(&Sheet::new(&[VALLEY, "{descent} (f,(4,1),0.199,20)"]).scene(1)).contains("収束"));
    assert!(notes(&Sheet::new(&[VALLEY, "{descent} (f,(0,1),0.2,20)"]).scene(1)).contains("周期 2"));
}

#[test]
fn newton_that_never_arrives() {
    // x³ − 5x: 1 ↦ 1 − (−4)/(−2) = −1 ↦ 1 ↦ …
    let want: Vec<P3> = (0..=20).map(|k| [if k % 2 == 0 { 1.0 } else { -1.0 }, 0.0, 0.0]).collect();
    let own = Sheet::new(&["f(x)=x^(3)-5x", "G(x)=x-((f(x))/(f'(x)))", "@orbit (G,1,20)", "@orbit (f,1,20)"]);
    let s = own.scene(2);
    assert_eq!(dots(&s, 0), want);
    assert_eq!(s.kind, "反復の歩み（20 歩）");
    assert!(notes(&s).contains("周期 2"), "{}", notes(&s));
    // ⚙「方法」のニュートン法なら、f のまま書ける
    let s = own.clone().set("method", "newton").scene(3);
    assert_eq!(dots(&s, 0), want);
    assert!(s.kind.starts_with("ニュートン法の歩み") && notes(&s).contains("周期 2"), "{} {}", s.kind, notes(&s));
    // 初めの点を少し変えると、根 √5 に着く
    let s = Sheet::new(&["f(x)=x^(3)-5x", "@orbit (f,2,20)"]).set("method", "newton").scene(1);
    assert!((dots(&s, 0)[20][0] - 5f64.sqrt()).abs() < 1e-14 && notes(&s).contains("収束"));
}

// ---- 今までの行が前と同じ ----

#[test]
fn the_old_orbits_are_untouched() {
    let start: Params = [("a0", 8.0), ("b0", 0.0)].iter().map(|(n, v)| (n.to_string(), num_complex::Complex64::new(*v, 0.0))).collect();
    let plot = |rows: &[&str], r: &str| {
        let params = start.clone();
        let mut all = rows.to_vec();
        all.push(r);
        let _d = install(Defs::parse(&all.join("\n"), &params));
        match compile_with(r, &params, &Space::standard()) {
            Ok(Plot::Points { points, .. }) => points.into_iter().filter(|p| p[0].is_finite()).collect::<Vec<_>>(),
            Ok(p) => panic!("{r}: {}", p.kind_label()),
            Err(e) => panic!("{r}: {e}"),
        }
    };
    // 直角の回転の行列（最後の点はもう 1 度入っている）
    let turn = plot(&["M=⟦0,-1;1,0⟧"], "@orbit (M,(1,0),5)");
    assert_eq!(turn, [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [-1.0, 0.0, 0.0], [0.0, -1.0, 0.0], [1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 1.0, 0.0]]);
    // a: 8, 4, 2, 1 と b: 0, 1, 2, 3 の連立の軌道
    let two = ["a_(n+1)=a_(n)/2", "b_(n+1)=b_(n)+1"];
    assert_eq!(plot(&two, "@orbit (a_0,b_0,3)"), [[8.0, 0.0, 0.0], [4.0, 1.0, 0.0], [2.0, 2.0, 0.0], [1.0, 3.0, 0.0], [1.0, 3.0, 0.0]]);
    // 1 本なら数直線の上の弧（13 点ずつ）と、最後の点
    let one = plot(&two, "@orbit (a_0,3)");
    assert_eq!((one.len(), one[0], one[12], *one.last().unwrap()), (3 * 13 + 1, [8.0, 0.0, 0.0], [4.0, 0.0, 0.0], [1.0, 0.0, 0.0]));
    // 1 つ目が行列・数列のときの種類の文も今までどおり
    assert_eq!(Sheet::new(&["M=⟦0,-1;1,0⟧", "@orbit (M,(1,0),5)"]).kind(1), "数列の軌道（2 次元・5 回の反復）");
}

/// 式を展開して、点 (x, y, z) = `at` での成分の値
fn expanded(rows: &[&str], text: &str, at: [f64; 3]) -> Vec<f64> {
    let params: Params = ["x", "y", "z"].iter().zip(at).map(|(n, v)| (n.to_string(), num_complex::Complex64::new(v, 0.0))).collect();
    let none = Params::new();
    let _d = install(Defs::parse(&rows.join("\n"), &none));
    let e = graph_core::parser::parse_with(text, &graph_core::expand::names()).unwrap();
    let e = graph_core::expand::expand(&e, &none).unwrap_or_else(|m| panic!("{text}: {m}"));
    let items = if let graph_core::parser::Expr::Tuple(items) = e { items } else { vec![e] };
    items
        .iter()
        .map(|e| {
            let mut out = [0.0];
            graph_core::eval::Program::compile_with(e, &[], &params).unwrap().eval_batch_real(&[], &mut out);
            out[0]
        })
        .collect()
}

#[test]
fn the_gradient_has_two_components_only_beside_a_plane_vector() {
    // f = x²y + y²: ∇f = (2xy, x² + 2y)。(2, 3) で (12, 10)
    let rows = ["f(x,y)=x^2 y+y^2", "g(x,y,z)=x y z", "V=@grad f"];
    let at = [2.0, 3.0, 5.0];
    let v = |t: &str| expanded(&rows, t, at);
    // 単独・3 成分の相手: 今までどおり 3 成分
    for t in ["@grad f", "@grad f(x,y)", "@grad (x^2 y+y^2)", "V"] {
        assert_eq!(v(t), [12.0, 10.0, 0.0], "{t}");
    }
    assert_eq!(v("(1,2,4)+@grad f(x,y)"), [13.0, 12.0, 4.0]);
    assert_eq!(v("@grad g"), [15.0, 10.0, 6.0]);
    // 2 成分の相手（前は誤り）
    for t in ["(1,2)+@grad f(x,y)", "(1,2)+@grad f", "@grad f(x,y)+(1,2)", "(1,2)+@grad (x^2 y+y^2)", "(1,2)+V", "(1,2)+2 @grad f(x,y)-@grad f(x,y)"] {
        assert_eq!(v(t), [13.0, 12.0], "{t}");
    }
    assert_eq!(v("⟦0,1;1,0⟧ @grad f(x,y)"), [10.0, 12.0]);
    // 定義の無い名前を 0 とみない
    let _d = install(Defs::parse("", &Params::new()));
    let e = graph_core::parser::parse("(1,2)+@grad q").unwrap();
    assert!(graph_core::expand::expand(&e, &Params::new()).unwrap_err().contains("関数 q がありません"));
    drop(_d);
    // 3 変数の関数は 2 成分にしない（黙って z の向きを捨てない）
    let _d = install(Defs::parse(&rows.join("\n"), &Params::new()));
    for t in ["(1,2)+@grad g", "(1,2)+@grad g(x,y,1)", "(1,2)+@grad (x z)"] {
        let e = graph_core::parser::parse_with(t, &graph_core::expand::names()).unwrap();
        assert!(graph_core::expand::expand(&e, &Params::new()).unwrap_err().contains("2 成分"), "{t}");
    }
}

#[test]
fn the_gradient_inside_a_definition() {
    // 前は、定義の引数で微分できずに、黙って (0, 0, 0) になっていた
    let rows = [
        "f(x,y)=x^2 y+y^2", "g(x,y,z)=x y z", "F(x,y,z)=@grad g(x,y,z)", "G(x,y)=(x,y)-0.5 @grad f(x,y)", "H(x,y)=(x,y)-0.5 @grad f", "L(a,b)=a^2 b+b^2",
        "N(a,b)=(a,b)-0.5 @grad L(a,b)", "K(t)=@grad f(t,2t)", "U(x,y)=@grad (x^2 y)", "W(y,x)=@grad f(x,y)", "S(t)=@grad (x^2+y^2)",
    ];
    let v = |t: &str| expanded(&rows, t, [7.0, 8.0, 9.0]);
    assert_eq!(v("F(1,2,3)"), [6.0, 3.0, 2.0]);
    for name in ["G", "H", "N"] {
        assert_eq!(v(&format!("{name}(2,3)")), [2.0 - 6.0, 3.0 - 5.0], "{name}");
    }
    // 曲線の上の勾配 (∇f)(t, 2t) = (4t², t² + 4t)
    assert_eq!(v("K(3)"), [36.0, 21.0, 0.0]);
    assert_eq!(v("U(2,3)"), [12.0, 4.0, 0.0]);
    // 引数の順ではなく、名前の x, y で微分する。W(3, 2) は x = 2, y = 3
    assert_eq!(v("W(3,2)"), [12.0, 10.0, 0.0]);
    // 引数に無い x, y はそのまま
    assert_eq!(v("S(1)"), [14.0, 16.0, 0.0]);
}

#[test]
fn divergence_curl_and_laplacian_inside_a_definition() {
    // 前は、∇ と同じ理由で黙って 0 になっていた
    let rows = [
        "F(x,y,z)=(x^2,y^2,z^2)", "D(x,y,z)=@div F(x,y,z)", "A(x,y,z)=@div F", "R(x,y)=(-y^2,x^2)", "C(x,y)=@rot R(x,y)", "f(x,y)=x^2 y+y^3",
        "Q(x,y)=@lap f(x,y)", "V(x,y,z)=(y z,2 x z,3 x y)", "T(x,y,z)=@rot V(x,y,z)", "P(a,b)=@lap f(a,b)", "M(t)=@div F(t,2t,3t)", "S(t)=@div (x^2,y^2)",
        "W(y,x)=@rot R(x,y)",
    ];
    let v = |t: &str| expanded(&rows, t, [7.0, 8.0, 9.0]);
    // ∇·F = 2x + 2y + 2z
    assert_eq!(v("D(1,2,3)"), [12.0]);
    assert_eq!(v("A(1,2,3)"), [12.0]);
    // ∇×R = 2x + 2y（引数の順でなく、名前の x, y で微分する）
    assert_eq!(v("C(1,2)"), [6.0]);
    assert_eq!(v("W(2,1)"), [6.0]);
    // ∇²f = 2y + 6y
    assert_eq!(v("Q(1,2)"), [16.0]);
    assert_eq!(v("P(1,2)"), [16.0]);
    // ∇×V = (3x − 2x, y − 3y, 2z − z)
    assert_eq!(v("T(1,2,3)"), [1.0, -4.0, 3.0]);
    // 曲線の上の発散 (∇·F)(t, 2t, 3t) = 12t。引数に無い x, y はそのまま
    assert_eq!(v("M(5)"), [60.0]);
    assert_eq!(v("S(1)"), [30.0]);
    // 点での値と、方向微分（前は D_u f(x, y) も 0）。D_{(3,4)} f = (3 · 2xy + 4(x² + 3y²)) / 5
    let rows = [
        "F(x,y,z)=(x^2,y^2,z^2)", "f(x,y)=x^2 y+y^3", "E(x,y,z)=@at(@div F,x,1,y,2,z,3)", "Y(t)=t @at(@div F,x,1,y,2,z,3)",
        "G(x,y)=@ddir((3,4)) f(x,y)", "H(x,y)=@ddir((3,4)) f", "K(a,b)=@ddir((3,4)) f(a,b)", "B(x,y)=@at(@ddir((3,4)) f,x,1,y,2)",
    ];
    let v = |t: &str| expanded(&rows, t, [7.0, 8.0, 9.0]);
    assert_eq!(v("E(5,5,5)"), [12.0]);
    assert_eq!(v("Y(2)"), [24.0]);
    for t in ["G(1,2)", "H(1,2)", "K(1,2)", "B(5,5)"] {
        let d = v(t)[0];
        assert!((d - 64.0 / 5.0).abs() < 1e-12, "{t} = {d}");
    }
    // 定義の外は今までどおり
    assert_eq!(v("@div F"), [48.0]);
    assert_eq!(v("@lap f(x,y)"), [64.0]);
}

// ---- 絵の中身 ----

#[test]
fn every_part_of_the_picture() {
    let sheet = Sheet::new(&["f(x,y)=x^2+y^2", "{descent} (f,(4,-1),0.25,6)"]);
    let l = sheet.read(1).unwrap();
    assert_eq!(l.used, ["f"]);
    let s = sheet.scene(1);
    // (4, −1)/2^k
    near(&dots(&s, 0), &(0..=6).map(|k| [4.0 / 2f64.powi(k), -1.0 / 2f64.powi(k), 0.0]).collect::<Vec<_>>(), 1e-15);
    // ▶: 1 コマ 1 歩。初めに出す絵は最後のコマ（全部の歩み）
    let f = s.frames.as_ref().unwrap();
    assert_eq!((f.times.len(), f.at, f.name.as_str()), (7, 6, "歩"));
    let line = s.lines.iter().position(|l| l.role == Role::Main).unwrap();
    let shown = |t: Target| f.tracks.iter().find(|q| q.target == t && q.part == Part::Shown).unwrap().data.clone();
    assert_eq!(shown(Target::Lines(line)), (0..7).flat_map(|k| [0.0, k as f64 + 1.0]).collect::<Vec<_>>());
    assert_eq!(f.texts[1], "1 歩目 (2, −0.5)、f = 4.25");
    // たたくと出る札は点ごと
    assert_eq!(s.points[0].tags.len(), 7);
    // 初めの点をつかむと、行の 4 と 1 が変わる
    assert_eq!(s.handles[0].at, [4.0, -1.0, 0.0]);
    assert_eq!(s.handles[0].write, [Write::Number(0), Write::Number(1), Write::None]);
    // 等高線: 線分の両端の f が同じ高さ（格子の幅 1/8 の補間のずれまで）。12 本
    let rings = s.lines.iter().find(|l| l.role == Role::Aux).unwrap();
    let at = |p: &P3| p[0] * p[0] + p[1] * p[1];
    let mut levels: Vec<f64> = Vec::new();
    for q in points(rings).chunks(3) {
        assert!(q[2][0].is_nan() && (at(&q[0]) - at(&q[1])).abs() < 0.01, "{q:?}");
        if !levels.iter().any(|v| (v - at(&q[0])).abs() < 0.05) {
            levels.push(at(&q[0]));
        }
    }
    assert_eq!(levels.len(), 12);
    // ⚙ で消せる
    let s = sheet.clone().set("contours", false).set("numbers", false).set("graph", "step").set("log", true).scene(1);
    assert!(s.lines.iter().all(|l| l.role == Role::Main) && s.labels.is_empty());
    let g = &s.graphs[0];
    assert!((g.series[0].ys[0] - 17f64.sqrt() / 2.0).abs() < 1e-15 && g.series[0].ys[6].is_nan() && g.log == [false, true]);
    // 点を線で結ばない（点と ▶ だけが残る）
    let s = sheet.clone().set("contours", false).set("links", false).scene(1);
    let shown: Vec<Target> = s.frames.as_ref().unwrap().tracks.iter().filter(|t| t.part == Part::Shown).map(|t| t.target).collect();
    assert!(s.lines.is_empty() && !s.points.is_empty() && shown.iter().all(|t| matches!(t, Target::Points(_))));
    // 3D の表示では、面の上（z = f）に描き、等高線もその高さに
    let s = sheet.clone().solid().scene(1);
    assert_eq!(dots(&s, 0)[1], [2.0, -0.5, 4.25]);
    let up = points(s.lines.iter().find(|l| l.role == Role::Aux).unwrap());
    assert!(up.iter().filter(|p| p[0].is_finite()).all(|p| (p[2] - at(p)).abs() < 0.01));
    // 画面と同じ入口
    let mut r = sheet.mesh(1);
    assert!(r.scene_head().contains("\"feature\":\"steps\"") && !r.take_scene_data().is_empty() && r.unfinished().is_empty());
}

#[test]
fn the_methods_are_drawn_together() {
    let s = Sheet::new(&[VALLEY, "{descent} (f,(4,1),0.05,8)"]).set("momentum", true).set("beta", 0.5).set("newton", true).set("coordinate", true).scene(1);
    // 慣性つき: 別に書いた 1 次元ずつの漸化式 p_{k+1} = p_k + β(p_k − p_{k−1}) − h c p_k
    let heavy = |c: f64, p0: f64| {
        let mut p = vec![p0, p0 - 0.05 * c * p0];
        while p.len() < 9 {
            let k = p.len();
            p.push(p[k - 1] + 0.5 * (p[k - 1] - p[k - 2]) - 0.05 * c * p[k - 1]);
        }
        p
    };
    let want: Vec<P3> = heavy(1.0, 4.0).into_iter().zip(heavy(10.0, 1.0)).map(|(x, y)| [x, y, 0.0]).collect();
    near(&dots(&s, 1), &want, 1e-12);
    // ニュートン法: 2 次の式なら 1 歩で底
    assert_eq!(dots(&s, 2)[..3], [[4.0, 1.0, 0.0], [0.0; 3], [0.0; 3]]);
    // 座標ごと: x と y を交互に（x の倍率 0.95、y の倍率 0.5）
    let want: Vec<P3> = (0..=8).map(|k: i32| [4.0 * 0.95f64.powi((k + 1) / 2), 0.5f64.powi(k / 2), 0.0]).collect();
    near(&dots(&s, 3), &want, 1e-12);
    // 色と名前・小さなグラフの系列の順が同じ
    let lines: Vec<(u8, &str)> = s.lines.iter().filter(|l| l.role == Role::Main).map(|l| (l.tone, l.name.as_str())).collect();
    assert_eq!(lines, [(0, "勾配降下"), (1, "慣性つき"), (2, "ニュートン法"), (3, "座標ごと")]);
    assert_eq!(s.graphs[0].series.iter().map(|q| q.name.as_str()).collect::<Vec<_>>(), ["勾配降下", "慣性つき", "ニュートン法", "座標ごと"]);
    assert!(notes(&s).contains("ニュートン法: 1 歩目で (0, 0) に収束"), "{}", notes(&s));
    // どれも切ったら勾配降下、1 つだけなら種類の文もその方法
    assert!(Sheet::new(&[VALLEY, "{descent} (f,(4,1),0.05,8)"]).set("gradient", false).kind(1).starts_with("勾配降下"));
    assert!(Sheet::new(&[VALLEY, "{descent} (f,(4,1),0.05,8)"]).set("gradient", false).set("newton", true).kind(1).starts_with("ニュートン法の歩み"));
    // 鞍点 x² − y² へ着いたら、そう言う
    let s = Sheet::new(&["f(x,y)=x^2-y^2", "{descent} (f,(1,1),0.1,5)"]).set("newton", true).scene(1);
    assert!(notes(&s).contains("極小点ではありません"), "{}", notes(&s));
}

#[test]
fn maps_of_one_two_and_three_components() {
    // エノン写像を別に計算して比べる
    let s = Sheet::new(&["G(x,y)=(1-1.4x^(2)+y,0.3x)", "@orbit (G,(0,0),50)"]).scene(1);
    let mut p = [0.0f64, 0.0];
    for q in dots(&s, 0) {
        assert!((q[0] - p[0]).abs() < 1e-6 && (q[1] - p[1]).abs() < 1e-6);
        p = [1.0 - 1.4 * p[0] * p[0] + p[1], 0.3 * p[0]];
    }
    assert!(notes(&s).contains("どれとも決まりません"), "{}", notes(&s));
    // 行列で写して長さを 1 にする: 固有値 3 の向き (1, 1)/√2 へ
    let s = Sheet::new(&["A=⟦2,1;1,2⟧", "G(x,y)=((A(x,y))/(abs(A(x,y))))", "@orbit (G,(1,-0.5),60)"]).scene(2);
    let q = dots(&s, 0)[60];
    assert!((q[0] - 0.5f64.sqrt()).abs() < 1e-14 && (q[1] - 0.5f64.sqrt()).abs() < 1e-14 && notes(&s).contains("収束"), "{q:?} {}", notes(&s));
    // 2 変数の連立方程式 x² + y² = 4, xy = 1 のニュートン法（⚙「方法」）
    let s = Sheet::new(&["F(x,y)=(x^2+y^2-4,x y-1)", "@orbit (F,(2,1),12)"]).set("method", "newton").scene(1);
    let q = dots(&s, 0)[12];
    assert!((q[0] * q[0] + q[1] * q[1] - 4.0).abs() < 1e-14 && (q[0] * q[1] - 1.0).abs() < 1e-14);
    // 点をまるごと受ける写像 G(𝐱) = A𝐱/2（引数 1 つ）
    let s = Sheet::new(&["A=⟦0,-1;1,0⟧", "G({vec_x})=A {vec_x}/2", "@orbit (G,(4,0),3)"]);
    assert_eq!(dots(&s.scene(2), 0), [[4.0, 0.0, 0.0], [0.0, 2.0, 0.0], [-1.0, 0.0, 0.0], [0.0, -0.5, 0.0]]);
    let mut used = s.read(2).unwrap().used;
    used.sort_unstable();
    assert_eq!(used, ["A", "G"]);
    // 3 成分: 順ぐりの入れ替えは周期 3
    let s = Sheet::new(&["G(x,y,z)=(y,z,x)", "@orbit (G,(1,2,3),7)"]).solid().scene(1);
    assert_eq!(dots(&s, 0)[..4], [[1.0, 2.0, 3.0], [2.0, 3.0, 1.0], [3.0, 1.0, 2.0], [1.0, 2.0, 3.0]]);
    assert!(notes(&s).contains("周期 3（"), "{}", notes(&s));
    // 1 成分: 数直線の弧（1 歩 13 点と切れ目）。▶ は弧ごとに増える
    let s = Sheet::new(&["g(x)=x/2+1", "@orbit (g,0,3)"]).scene(1);
    assert_eq!(dots(&s, 0).iter().map(|p| p[0]).collect::<Vec<_>>(), [0.0, 1.0, 1.5, 1.75]);
    assert_eq!((s.lines[0].len(), s.graphs[0].title.as_str()), (3 * 14, "座標"));
    assert_eq!(s.frames.as_ref().unwrap().tracks[0].data, [0.0, 0.0, 0.0, 14.0, 0.0, 28.0, 0.0, 42.0]);
    // 複素数の写像 z ↦ z² + i: 0, i, −1 + i, −i, −1 + i（2 歩目から周期 2）
    let s = Sheet::new(&["G(z)=z^(2)+i", "@orbit (G,0,6)"]).scene(1);
    assert_eq!(dots(&s, 0)[..5], [[0.0, 0.0, 0.0], [0.0, 1.0, 0.0], [-1.0, 1.0, 0.0], [0.0, -1.0, 0.0], [-1.0, 1.0, 0.0]]);
    assert!(notes(&s).contains("2 歩目から周期 2"), "{}", notes(&s));
    assert_eq!(s.frames.as_ref().unwrap().texts[2], "2 歩目 −1 + 1i");
    // 複素数の初めの点と、z³ = 1 のニュートン法
    let s = Sheet::new(&["F(z)=z^(3)-1", "@orbit (F,-1+i,30)"]).set("method", "newton").scene(1);
    let q = dots(&s, 0)[30];
    assert!((q[0] + 0.5).abs() < 1e-14 && (q[1] - 0.75f64.sqrt()).abs() < 1e-14, "{q:?}");
}

#[test]
fn descent_in_other_forms() {
    // 1 変数: グラフの上の点 (x, f(x)) を下りる。x² なら x ↦ 0.5x
    let s = Sheet::new(&["f(x)=x^2", "{descent} (f,2,0.25,3)"]).scene(1);
    assert_eq!(dots(&s, 0), [[2.0, 4.0, 0.0], [1.0, 1.0, 0.0], [0.5, 0.25, 0.0], [0.25, 0.0625, 0.0]]);
    let g = points(&s.lines[0]);
    assert!(g.len() > 1000 && g.iter().all(|p| (p[1] - p[0] * p[0]).abs() < 1e-12));
    // 式をそのまま・名前の点・3 変数
    let direct = Sheet::new(&["{descent} (x^2+y^2,(4,-1),0.25,6)"]).scene(0);
    assert_eq!(dots(&direct, 0)[1], [2.0, -0.5, 0.0]);
    let named = Sheet::new(&["f(x,y)=x^2+y^2", "P=(4,a)", "{descent} (f,P,0.25,6)"]).param("a", -1.0);
    assert_eq!(dots(&named.scene(2), 0)[1], [2.0, -0.5, 0.0]);
    let l = named.read(2).unwrap();
    assert_eq!((l.used, l.used_params), (vec!["P".to_string(), "f".to_string()], vec!["a".to_string()]));
    let s = Sheet::new(&["f(x,y,z)=x^2+y^2+z^2", "{descent} (f,(1,2,3),0.25,2)"]).solid().scene(1);
    assert_eq!(dots(&s, 0), [[1.0, 2.0, 3.0], [0.5, 1.0, 1.5], [0.25, 0.5, 0.75]]);
    // 2.3 の点の残差の和 L(a, b)（直線 ax + b と点 (1, 1), (2, 3), (3, 5)）: 底は a = 2, b = −1
    let s = Sheet::new(&["L(a,b)=@sum(k,1,3) (a k+b-(2k-1))^(2)", "{descent} (L,(0,0),0.05,2000)"]).scene(1);
    let q = *dots(&s, 0).last().unwrap();
    assert!((q[0] - 2.0).abs() < 1e-12 && (q[1] + 1.0).abs() < 1e-12, "{q:?}");
    // G に書いた勾配降下と、descent が同じ歩み
    let s = Sheet::new(&[VALLEY, "G(x,y)=(x,y)-h @grad f(x,y)", "@orbit (G,(4,1),20)", "{descent} (f,(4,1),h,20)"]).param("h", 0.18);
    near(&dots(&s.scene(2), 0), &dots(&s.scene(3), 0), 1e-13);
    assert_eq!(s.read(2).unwrap().used_params, ["h"]);
    // 上る向き
    assert!(notes(&Sheet::new(&["{descent} (-x^2-y^2,(4,1),-0.1,9)"]).scene(0)).contains("増える向き"));
}

#[test]
fn a_slider_as_the_starting_point() {
    let s = Sheet::new(&["G(x,y)=(y,x)", "@orbit (G,(a,2),n)"]).param("a", 5.0).param("n", 3.0);
    let l = s.read(1).unwrap();
    assert_eq!((l.used.clone(), l.used_params), (vec!["G".to_string()], vec!["a".to_string(), "n".to_string()]));
    assert_eq!(s.scene(1).handles[0].write, [Write::Param("a".into()), Write::Number(0), Write::None]);
    assert_eq!(dots(&s.scene(1), 0).len(), 4);
}

// ---- 書き間違い（日本語で、直し方が分かる） ----

#[test]
fn mistakes_say_what_to_fix() {
    let defs = ["f(x,y)=x^2+y^2", "G(x,y)=(y,x)", "g(x)=x/2", "T(x,y)=(x,y,1)", "B(x,y)=(x,q y)", "s(x)=abs(x)", "P=[(0,1),(1,2)]"];
    for (row, want) in [
        ("@orbit (Q,(4,1),20)", "写像 Q がありません"),
        ("@orbit (G,4,20)", "引数が 2 個ですが、初めの点は 1 成分"),
        ("@orbit (s,(4,1),20)", "s は引数が 1 個ですが、初めの点は 2 成分"),
        ("@orbit (G,(4,1))", "orbit(G, 初めの点, 歩数)"),
        ("@orbit (G,4,1,20)", "orbit(G, 初めの点, 歩数)"),
        ("@orbit (G,(4,1),2.5)", "0 以上の整数"),
        ("@orbit (G,(4,1),-3)", "0 以上の整数"),
        ("@orbit (G,(4,x),20)", "数とスライダーだけ"),
        ("@orbit (G,(1,2,3,4),20)", "1〜3 成分"),
        ("@orbit (f,(4,1),20)", "f の値は 1 成分ですが、点は 2 成分"),
        ("@orbit (T,(4,1),20)", "T の値は 3 成分ですが、点は 2 成分"),
        ("@orbit (B,(4,1),20)", "変数 'q' はここでは使えません（スライダーの行を足すか"),
        ("@orbit (G(x,y),(4,1),20)", "写像の名前 G だけ"),
        ("@orbit ( phi ,(4,1),20)", "写像の名前には使えません"),
        ("@orbit (cos,1,20)", "G(x) = cos(x)"),
        ("@orbit (G,P,20)", "点 1 つ"),
        ("{descent} (f,(4,1),20)", "descent(f, 初めの点, 歩幅, 歩数)"),
        ("{descent} (Q,(4,1),0.1,20)", "関数 Q がありません（Q(x, y) = …"),
        ("{descent} (G,(4,1),0.1,20)", "orbit(G, 点, 歩数)"),
        ("{descent} (f,4,0.1,20)", "引数が 2 個ですが、初めの点は 1 成分"),
        ("{descent} (f,(4,1),0,20)", "歩幅が 0"),
        ("{descent} (f,(4,1),0.1,0.5)", "0 以上の整数"),
        ("{descent} (f,(4,i),0.1,5)", "実数"),
        ("{descent} (x^2+y^2,4,0.1,20)", "式に y がありますが、初めの点は 1 成分"),
    ] {
        let mut all = defs.to_vec();
        all.push(row);
        let e = Sheet::new(&all).error(7);
        assert!(e.contains(want), "{row}: {e}");
    }
    // 定義域の外・0 での割り算は、そこまで描いて言う: 5 → √(5 − 2) → √(√3 − 2) が無い
    let s = Sheet::new(&["g(x)=sqrt(x-2)", "@orbit (g,5,10)"]).scene(1);
    assert_eq!(dots(&s, 0).len(), 2);
    assert!(notes(&s).contains("2 歩目の値がありません"), "{}", notes(&s));
    let s = Sheet::new(&["g(x)=1/x", "@orbit (g,0,10)"]).scene(1);
    assert!(dots(&s, 0).len() == 1 && notes(&s).contains("1 歩目の値がありません"), "{}", notes(&s));
    // 傾きの無い所からのニュートン法（x² + y³ の (1, 0): ヘッセ行列が (2, 0; 0, 0)）
    let s = Sheet::new(&["{descent} (x^2+y^3,(1,0),0.1,5)"]).set("gradient", false).set("newton", true).scene(0);
    assert!(notes(&s).contains("1 歩目へ進めません"), "{}", notes(&s));
    // 初めから底・1 点だけ
    let s = Sheet::new(&["f(x,y)=x^2+y^2", "{descent} (f,(0,0),0.1,0)"]).scene(1);
    assert!(dots(&s, 0).len() == 1 && notes(&s).contains("動きません"), "{}", notes(&s));
}

// ---- 長い歩み ----

#[test]
fn long_walks_have_no_limit_and_are_done_in_slices() {
    // 無理数の角の回転: 半径が変わらない。▶ は 1 コマで何歩か進む
    let sheet = Sheet::new(&["G(x,y)=(x cos(1)-y sin(1),x sin(1)+y cos(1))", "@orbit (G,(1,0),300000)"]);
    let s = sheet.scene(1);
    let p = dots(&s, 0);
    assert_eq!(p.len(), 300_001);
    assert!((p[300_000][0] - 300_000f64.cos()).abs() < 1e-9 && (p[300_000][1] - 300_000f64.sin()).abs() < 1e-9);
    let f = s.frames.as_ref().unwrap();
    assert!(f.times.len() <= 2001 && *f.times.last().unwrap() == 300_000.0 && notes(&s).contains("1 コマで 151 歩"), "{} {}", f.times.len(), notes(&s));
    // 画面の頼み: 時間で区切って「どこまで」を知らせ、同じ頼みを続けると最後まで進む
    graph_core::timing::forget_all();
    graph_core::timing::set_work_slice(20.0);
    let ask = || {
        graph_core::definitions("G(x,y)=(x cos(1)-y sin(1),x sin(1)+y cos(1))");
        graph_core::plot(
            "@orbit (G,(1,0),300000)", &[-2.0, 2.0, -2.0, 2.0, -2.0, 2.0], 60, 40, "", &[], "", &[], "", 3, &[0, 1, 2], &[0.0; 3], &[f64::NAN; 6], "", &[], 16, &[0.0; 10],
            &[0.0; 5], 0.0, 0, false, true, 1, true, 0,
        )
        .unwrap_or_else(|_| panic!("描けない"))
    };
    let first = ask();
    assert!(first.unfinished().starts_with("歩み ") && first.unfinished().ends_with("歩まで"), "{}", first.unfinished());
    let last = (0..500).map(|_| ask()).find(|r| r.unfinished().is_empty()).expect("最後まで進む");
    assert!(last.kind().contains("（300000 歩）"), "{}", last.kind());
}

#[test]
fn changing_a_definition_starts_over() {
    // 覚えた歩みの鍵に、定義の中身が入っている（同じ行の文でも、G が変われば別の歩み）
    let row = "@orbit (G,(1,0),2)";
    assert_eq!(dots(&Sheet::new(&["G(x,y)=(y,x)", row]).scene(1), 0)[1], [0.0, 1.0, 0.0]);
    assert_eq!(dots(&Sheet::new(&["G(x,y)=(2x,y)", row]).scene(1), 0)[1], [2.0, 0.0, 0.0]);
}

#[test]
fn rows_that_need_no_picture() {
    let _d = install(Defs::parse("G(x,y)=(y,x)\n@orbit (G,(1,0),2)", &Params::new()));
    let Plot::Scene(s) = compile_with("@orbit (G,(1,0),2)", &Params::new(), &Space::standard()).unwrap() else { panic!() };
    assert!(s.lines.is_empty() && s.kind == "反復の歩み");
}
