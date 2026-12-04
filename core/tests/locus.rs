//! 軌跡の物差し（`docs/plan-locus-complex-integral.md` の L0）と、図形の関数（L1）。
//!
//! L0 の表は、各ステップ（L2: `@locus`、L3: 条件で決まる軌跡、L4: 方程式、L5: 除く所、L6: 包絡線・通過領域）の完了の条件。
//! まだ書けない行は `#[ignore = "ステップ"]` を付けてあり、そのステップで外す。

use graph_core::eval::{Params, Program};
use graph_core::parser::parse;
use graph_core::{definitions, plot, MeshResult};
use num_complex::Complex64 as C;
use std::f64::consts::PI;

/// 表示範囲（x・y・z とも −3〜3）。曲線の比べ方の幅はこの幅
const WIDTH: f64 = 6.0;

/// 画面と同じ入口で描く。`t` の範囲は `range`
fn run(src: &str, defs: &str, range: [f64; 2]) -> Result<MeshResult, String> {
    run_with(src, defs, range, &[], false)
}

/// スライダー（名前と実数の値）と 2D 表示を付けて描く
fn run_with(src: &str, defs: &str, range: [f64; 2], sliders: &[(&str, f64)], flat: bool) -> Result<MeshResult, String> {
    definitions(defs);
    let names = sliders.iter().map(|s| s.0).collect::<Vec<_>>().join(",");
    let values: Vec<f64> = sliders.iter().flat_map(|s| [s.1, 0.0]).collect();
    plot(
        src, &[-3.0, 3.0, -3.0, 3.0, -3.0, 3.0], 40, 24, "t", &range, &names, &values, "", 3, &[0, 1, 2], &[0.0; 3],
        &[f64::NAN; 6], "", &[], 16, &[0.0; 10], &[0.0; 5], 0.0, 0, false, flat, 1, false, 0,
    )
    .map_err(|_| format!("{src} が描けない"))
}

/// 描いた頂点の (x, y)
fn points(m: &MeshResult) -> Vec<[f64; 2]> {
    m.positions().chunks(3).map(|p| [p[0] as f64, p[1] as f64]).filter(|p| p[0].is_finite() && p[1].is_finite()).collect()
}

/// 描いた頂点が正解の曲線の上にあるか: |truth(p)| / |∇truth(p)|（勾配は中心差分）の最大を、表示範囲の幅で割った値
fn on_curve(pts: &[[f64; 2]], truth: fn(f64, f64) -> f64) -> f64 {
    let h = 1e-6;
    pts.iter()
        .map(|&[x, y]| {
            let g = ((truth(x + h, y) - truth(x - h, y)) / (2.0 * h)).hypot((truth(x, y + h) - truth(x, y - h)) / (2.0 * h));
            truth(x, y).abs() / g.max(1e-12)
        })
        .fold(0.0, f64::max)
        / WIDTH
}

/// 見落とし: 正解の曲線の点のそれぞれから、描いた頂点までの距離の最大（表示範囲の幅に対する比）
fn coverage(pts: &[[f64; 2]], truth_pts: &[[f64; 2]]) -> f64 {
    truth_pts
        .iter()
        .map(|q| pts.iter().map(|p| (p[0] - q[0]).hypot(p[1] - q[1])).fold(f64::INFINITY, f64::min))
        .fold(0.0, f64::max)
        / WIDTH
}

/// 方程式の比べ方（L4 で使う）: 両方の多項式（計算エンジンの文字列。x, y の式）を、決まった 24 個の点で計算し、
/// 比が一定（定数倍の違いだけ）なら同じ
#[allow(dead_code)]
fn same_poly(got: &str, want: &str) -> bool {
    let prog = |s: &str| Program::compile_with(&parse(s).expect("式が読めない"), &["x", "y"], &Params::new()).expect("式が計算できない");
    let (a, b) = (prog(got), prog(want));
    let xs: Vec<f64> = (0..24).map(|k| -2.3 + 0.37 * k as f64).collect();
    let ys: Vec<f64> = (0..24).map(|k| 1.7 - 0.29 * ((k * 7) % 24) as f64).collect();
    let (mut va, mut vb) = (vec![C::new(0.0, 0.0); 24], vec![C::new(0.0, 0.0); 24]);
    a.eval_batch(&[&xs, &ys], &mut va);
    b.eval_batch(&[&xs, &ys], &mut vb);
    let k = va.iter().zip(&vb).find(|(_, q)| q.re.abs() > 1e-6).map(|(p, q)| p.re / q.re);
    let Some(k) = k else { return false };
    va.iter().zip(&vb).all(|(p, q)| (p.re - k * q.re).abs() <= 1e-9 * (1.0 + p.re.abs()))
}

/// 除く所
#[allow(dead_code)]
enum Excl {
    Point(f64, f64),
    /// 除く部分の条件
    Part(fn(f64, f64) -> bool),
}

/// 表の 1 行
#[allow(dead_code)]
struct Case {
    /// 問題
    what: &'static str,
    /// 描く行（計算エンジンの文字列）と定義の行
    src: &'static str,
    defs: &'static str,
    /// 媒介変数 t の範囲
    range: [f64; 2],
    /// 正解の方程式（x, y の多項式 = 0。計算エンジンの文字列）
    equation: &'static str,
    /// 正解の陰関数（0 になる所が曲線）
    truth: fn(f64, f64) -> f64,
    excluded: &'static [Excl],
}

const MID_DEFS: &str = "A=(2,0)\nP=(cos(t),sin(t))\nM=(A+P)/2";

fn cases() -> Vec<Case> {
    vec![
        Case {
            what: "A(2,0)、P が単位円の上、AP の中点 M",
            src: "M",
            defs: MID_DEFS,
            range: [0.0, 2.0 * PI],
            equation: "(x-1)^2+y^2-1/4",
            truth: |x, y| (x - 1.0).powi(2) + y * y - 0.25,
            excluded: &[],
        },
        Case {
            what: "同じ。ただし 0 < t < π",
            src: "@locus(M, t, 0, pi)",
            defs: MID_DEFS,
            range: [0.0, PI],
            equation: "(x-1)^2+y^2-1/4",
            truth: |x, y| (x - 1.0).powi(2) + y * y - 0.25,
            // y ≤ 0 の部分（端の 2 点 (1/2, 0)・(3/2, 0) を含む）
            excluded: &[Excl::Part(|_, y| y <= 0.0)],
        },
        Case {
            what: "((1−s²)/(1+s²), 2s/(1+s²))、s ∈ ℝ",
            src: "((1-t^2)/(1+t^2), 2t/(1+t^2))",
            defs: "",
            range: [-60.0, 60.0],
            equation: "x^2+y^2-1",
            truth: |x, y| x * x + y * y - 1.0,
            excluded: &[Excl::Point(-1.0, 0.0)],
        },
        Case {
            what: "(t², t⁴)",
            src: "(t^2, t^4)",
            defs: "",
            range: [-1.5, 1.5],
            equation: "y-x^2",
            truth: |x, y| y - x * x,
            excluded: &[Excl::Part(|x, _| x < 0.0)],
        },
        Case {
            what: "放物線 y = x² + 2ax + a の頂点（a が動く）",
            src: "@locus(V, a, -3, 3)",
            defs: "V=(-a, a-a^2)",
            range: [-3.0, 3.0],
            equation: "y+x^2+x",
            truth: |x, y| y + x * x + x,
            excluded: &[],
        },
        Case {
            what: "PA : PB = 2 : 1（A(0,0)、B(3,0)）",
            src: "⦃P∣abs(P-A)=2abs(P-B)⦄",
            defs: "A=(0,0)\nB=(3,0)",
            range: [0.0, 1.0],
            equation: "(x-4)^2+y^2-4",
            truth: |x, y| (x - 4.0).powi(2) + y * y - 4.0,
            excluded: &[],
        },
        Case {
            what: "直線 y = 2ax − a² の包絡線",
            src: "@envelope(y = 2a x - a^2, a)",
            defs: "",
            range: [-3.0, 3.0],
            equation: "y-x^2",
            truth: |x, y| y - x * x,
            excluded: &[],
        },
    ]
}

fn case(what: &str) -> Case {
    cases().into_iter().find(|c| c.what.starts_with(what)).unwrap_or_else(|| panic!("{what} の行が無い"))
}

/// 1 行の曲線を確かめる（描いた点が正解の曲線の上にあること。`truth_pts` があれば見落としも）
fn check_curve(c: &Case, truth_pts: Option<&[[f64; 2]]>) {
    check_curve_within(c, truth_pts, 1e-6)
}

/// 条件で描く行（陰関数の描き方）は、今の陰関数の描き方の精度（表示範囲の幅の 1e-4 ほど）で比べる
fn check_curve_within(c: &Case, truth_pts: Option<&[[f64; 2]]>, tol: f64) {
    let m = run(c.src, c.defs, c.range).unwrap();
    let pts = points(&m);
    assert!(pts.len() > 50, "{}: 頂点が少ない（{}）", c.what, pts.len());
    // 頂点は f32 なので、ずれの目安は計画の 1e-9 ではなく f32 の桁（表示範囲の幅の 1e-6）
    let off = on_curve(&pts, c.truth);
    assert!(off < tol, "{}: 正解の曲線からのずれ {off}", c.what);
    if let Some(t) = truth_pts {
        // 見落としは頂点までの距離で見るので、頂点の間隔（陰関数の描き方は粗い）の分だけゆるめる
        let miss = coverage(&pts, t);
        assert!(miss < if tol > 1e-6 { 1.5e-2 } else { 5e-3 }, "{}: 見落とし {miss}", c.what);
    }
}

fn circle(cx: f64, cy: f64, r: f64, from: f64, to: f64) -> Vec<[f64; 2]> {
    (0..=2000).map(|k| from + (to - from) * k as f64 / 2000.0).map(|t| [cx + r * t.cos(), cy + r * t.sin()]).collect()
}

// ---- 今の状態で通る行 ----

/// 1 行目: 定義の行 M = (A + P)/2 を M で描く
#[test]
fn midpoint_on_circle_by_definition() {
    check_curve(&case("A(2,0)"), Some(&circle(1.0, 0.0, 0.5, 0.0, 2.0 * PI)));
}

/// 3 行目・4 行目の曲線（媒介変数表示で今も描ける。除く所は L5）
#[test]
fn parametric_rows_draw_on_the_curve() {
    check_curve(&case("((1−s²)"), None);
    check_curve(&case("(t², t⁴)"), Some(&(0..=500).map(|k| 1.2 * k as f64 / 500.0).map(|x| [x, x * x]).collect::<Vec<_>>()));
}

/// 方程式の比べ方そのものの確かめ（定数倍は同じ、違う式は違う）
#[test]
fn same_poly_compares_up_to_a_factor() {
    assert!(same_poly("4(x-1)^2+4y^2-1", "(x-1)^2+y^2-1/4"));
    assert!(!same_poly("x^2+y^2-1", "(x-1)^2+y^2-1/4"));
}

// ---- L1: 図形の関数 ----

/// L1 の完了の条件: M = @mid(A, P) で 1 行目が描ける
#[test]
fn midpoint_by_geometry_function() {
    let mut c = case("A(2,0)");
    c.defs = "A=(2,0)\nP=(cos(t),sin(t))\nM= @mid (A,P)";
    check_curve(&c, Some(&circle(1.0, 0.0, 0.5, 0.0, 2.0 * PI)));
}

/// 定数の式の値（組は成分ごと）
fn value(src: &str, defs: &str) -> Vec<f64> {
    let _d = graph_core::expand::install(graph_core::expand::Defs::parse(defs, &Default::default()));
    let e = graph_core::expand::expand(&parse(src).unwrap(), &Default::default()).unwrap_or_else(|e| panic!("{src}: {e}"));
    let items = match e {
        graph_core::parser::Expr::Tuple(items) => items,
        e => vec![e],
    };
    items
        .iter()
        .map(|it| {
            let p = Program::compile_with(it, &[], &Params::new()).unwrap();
            let mut o = [C::new(0.0, 0.0)];
            p.eval_batch(&[], &mut o);
            o[0].re
        })
        .collect()
}

fn near(got: &[f64], want: &[f64], what: &str) {
    assert_eq!(got.len(), want.len(), "{what}: 成分の数 {got:?}");
    for (g, w) in got.iter().zip(want) {
        assert!((g - w).abs() <= 1e-12 * (1.0 + w.abs()), "{what}: {got:?}（正解 {want:?}）");
    }
}

#[test]
fn geometry_functions_match_hand_formulas() {
    let defs = "A=(1,2)\nB=(5,-1)\nC=(2,6)\nP=(4,4)";
    near(&value("@mid(A,B)", defs), &[3.0, 0.5], "中点");
    // 内分 1:3 は (3A + B)/4、外分 3:1 は n = −1
    near(&value("@divide(A,B,1,3)", defs), &[(3.0 + 5.0) / 4.0, (6.0 - 1.0) / 4.0], "内分");
    near(&value("@divide(A,B,3,-1)", defs), &[(-1.0 + 15.0) / 2.0, (-2.0 - 3.0) / 2.0], "外分");
    near(&value("@centroid(A,B,C)", defs), &[8.0 / 3.0, 7.0 / 3.0], "重心");
    near(&value("@dist(A,B)", defs), &[5.0], "距離");
    near(&value("abs(A-B)", defs), &[5.0], "|A − B|");
    // 垂線の足: 直線 AB の向き (4, −3)、AP = (3, 2)、AP·AB = 6、|AB|² = 25
    let foot = [1.0 + 4.0 * 6.0 / 25.0, 2.0 - 3.0 * 6.0 / 25.0];
    near(&value("@foot(P,A,B)", defs), &foot, "垂線の足");
    near(&value("@reflect(P,A,B)", defs), &[2.0 * foot[0] - 4.0, 2.0 * foot[1] - 4.0], "直線についての対称点");
    near(&value("@reflect(P,A)", defs), &[-2.0, 0.0], "点についての対称点");
    // A の周りに 90° 回すと、P − A = (3, 2) は (−2, 3)
    near(&value("@rotate(P,A,pi/2)", defs), &[-1.0, 5.0], "回転");
    // 直線 y = x と y = −x + 4 の交点 (2, 2)
    near(&value("@meet((0,0),(1,1),(0,4),(4,0))", ""), &[2.0, 2.0], "2 直線の交点");
    // 直角三角形 (0,0), (4,0), (0,3): 外心は斜辺の中点、垂心は直角の頂点、内心は (r, r)、r = (3 + 4 − 5)/2 = 1
    let t = "O=(0,0)\nX=(4,0)\nY=(0,3)";
    near(&value("@circumcenter(O,X,Y)", t), &[2.0, 1.5], "外心");
    near(&value("@orthocenter(O,X,Y)", t), &[0.0, 0.0], "垂心");
    near(&value("@incenter(O,X,Y)", t), &[1.0, 1.0], "内心");
    // 3 次元: 外心は 3 点から等しい距離で、3 点の平面の中
    let s = "U=(1,0,0)\nV=(0,2,0)\nW=(0,0,3)";
    let cc = value("@circumcenter(U,V,W)", s);
    let d = |p: [f64; 3]| ((cc[0] - p[0]).powi(2) + (cc[1] - p[1]).powi(2) + (cc[2] - p[2]).powi(2)).sqrt();
    assert!((d([1.0, 0.0, 0.0]) - d([0.0, 2.0, 0.0])).abs() < 1e-12 && (d([1.0, 0.0, 0.0]) - d([0.0, 0.0, 3.0])).abs() < 1e-12, "3 次元の外心 {cc:?}");
    assert!((cc[0] / 1.0 + cc[1] / 2.0 + cc[2] / 3.0 - 1.0).abs() < 1e-12, "3 次元の外心が平面の外 {cc:?}");
    near(&value("@mid(U,V)", s), &[0.5, 1.0, 0.0], "3 次元の中点");
    // ∠APB（L3 で使う 3 つの点の形）
    near(&value("@angle((1,0),(0,0),(0,1))", ""), &[PI / 2.0], "∠APB");
}

/// 平行な 2 直線の交点は値が無い（NaN）
#[test]
fn parallel_lines_have_no_meeting_point() {
    let v = value("@meet((0,0),(1,1),(0,1),(1,2))", "");
    assert!(v.iter().all(|c| !c.is_finite()), "{v:?}");
}

/// 同じ名前の利用者の定義が先
#[test]
fn user_definition_wins_over_geometry_function() {
    near(&value("@mid(3)", "{mid}(x)=10x"), &[30.0], "利用者の mid");
}

// ---- まだ書けない行（各ステップで外す） ----

/// L2: `@locus(M, t, 0, π)` が半円を描く（範囲の欄が 0〜2π でも、引数の範囲を使う）
#[test]
fn locus_half_circle() {
    let mut c = case("同じ。ただし");
    c.range = [0.0, 2.0 * PI];
    check_curve(&c, Some(&circle(1.0, 0.0, 0.5, 0.0, PI)));
    // 下半分（y < 0）は描かない
    let pts = points(&run(c.src, c.defs, c.range).unwrap());
    assert!(pts.iter().all(|p| p[1] >= -1e-6), "下半分を描いている");
}

/// L2: 放物線の頂点の軌跡
#[test]
fn locus_of_vertex() {
    check_curve(&case("放物線"), None);
}

// ---- L2: 軌跡の行 ----

/// L2: 1 行目を `@locus(M, t)` で（範囲は範囲の欄）。2D 表示でも同じ曲線
#[test]
fn locus_uses_range_field() {
    let mut c = case("A(2,0)");
    c.src = "@locus(M, t)";
    check_curve(&c, Some(&circle(1.0, 0.0, 0.5, 0.0, 2.0 * PI)));
    let m = run_with(c.src, c.defs, c.range, &[], true).unwrap();
    let pts = points(&m);
    assert!(on_curve(&pts, c.truth) < 1e-6 && coverage(&pts, &circle(1.0, 0.0, 0.5, 0.0, 2.0 * PI)) < 5e-3, "2D の曲線");
    assert_eq!(m.params(), "t", "範囲の欄を出す");
    // 引数で範囲を書いたら、範囲の欄は出さない
    assert_eq!(run("@locus(M, t, 0, pi)", MID_DEFS, [0.0, 1.0]).unwrap().params(), "");
}

/// 点から折れ線（頂点の列。NaN は切れ目）までの距離
fn to_polyline(p: [f64; 2], line: &[f32]) -> f64 {
    let v: Vec<[f64; 2]> = line.chunks(3).map(|q| [q[0] as f64, q[1] as f64]).collect();
    let mut best = f64::INFINITY;
    for w in v.windows(2) {
        let (a, b) = (w[0], w[1]);
        if !(a[0].is_finite() && b[0].is_finite()) {
            continue;
        }
        let (dx, dy) = (b[0] - a[0], b[1] - a[1]);
        let l2 = dx * dx + dy * dy;
        let s = if l2 > 0.0 { (((p[0] - a[0]) * dx + (p[1] - a[1]) * dy) / l2).clamp(0.0, 1.0) } else { 0.0 };
        best = best.min((p[0] - a[0] - s * dx).hypot(p[1] - a[1] - s * dy));
    }
    best
}

/// L2 の完了の条件: スライダー t を ▶ で 1 周させたときの今の点（残像）が、曲線の折れ線から 1 画素（表示範囲の幅の 1/1000）以内。
/// 2D 表示と 3D 表示の両方
#[test]
fn trail_lies_on_the_curve() {
    for flat in [false, true] {
        for (src, defs) in [("@locus(M, t)", MID_DEFS), ("@locus(M, t)", "A=(2,0)\nP=(cos(t),sin(t))\nM= @mid (A,P)")] {
            // 曲線はスライダーの値によらない
            let curve = run_with(src, defs, [0.0, 2.0 * PI], &[("t", 0.3)], flat).unwrap().positions();
            // ▶ は最小値から最大値まで 4 秒（60 コマ / 秒で 240 コマ）。間引いて 97 コマ
            for k in 0..=96 {
                let t = 2.0 * PI * k as f64 / 96.0;
                let m = run_with(src, defs, [0.0, 2.0 * PI], &[("t", t)], flat).unwrap();
                let now = m.locus_now();
                assert_eq!(now.len(), 4, "今の点が無い");
                assert!((now[3] - t).abs() < 1e-12, "今の点の媒介変数 {}", now[3]);
                // 今の点は M(t) = ((2 + cos t)/2, sin t / 2)
                assert!((now[0] - (2.0 + t.cos()) / 2.0).abs() < 1e-12 && (now[1] - t.sin() / 2.0).abs() < 1e-12, "今の点 {now:?}");
                if flat {
                    assert_eq!(now[2], 0.0);
                }
                let d = to_polyline([now[0], now[1]], &curve);
                assert!(d <= WIDTH / 1000.0, "t = {t}: 残像の点が曲線から {d} 離れている（2D: {flat}）");
            }
        }
    }
}

/// スライダーが無ければ今の点は出さない。あれば、そのスライダーを使ったパラメータに数える（値が変わったら描き直す）
#[test]
fn now_point_only_with_slider() {
    let m = run("@locus(M, t)", MID_DEFS, [0.0, 2.0 * PI]).unwrap();
    assert!(m.locus_now().is_empty());
    let m = run_with("@locus(M, t)", MID_DEFS, [0.0, 2.0 * PI], &[("t", 1.0)], false).unwrap();
    assert!(m.used_params().split(',').any(|n| n == "t"), "{}", m.used_params());
    // 動かす文字 a がスライダーでもある（放物線の頂点）
    let m = run_with("@locus(V, a, -3, 3)", "V=(-a, a-a^2)", [0.0, 1.0], &[("a", 0.5)], false).unwrap();
    let now = m.locus_now();
    assert!((now[0] + 0.5).abs() < 1e-12 && (now[1] - 0.25).abs() < 1e-12, "{now:?}");
    check_curve(&case("放物線"), None);
}

/// 作図の線の組の名前（"AP" など）
fn segment_names(m: &MeshResult) -> Vec<String> {
    let names: Vec<String> = m.locus_names().split(',').map(String::from).collect();
    m.locus_segments().chunks(2).map(|s| format!("{}{}", names[s[0] as usize], names[s[1] as usize])).collect()
}

/// L2 の完了の条件: 作図の線の組が mid(A, P) で {AP}、meet(A, B, C, D) で {AB, CD}
#[test]
fn construction_segments_follow_the_definition() {
    let m = run_with("@locus(M, t)", "A=(2,0)\nP=(cos(t),sin(t))\nM= @mid (A,P)", [0.0, 2.0 * PI], &[("t", PI / 2.0)], false).unwrap();
    assert_eq!(segment_names(&m), ["AP"]);
    assert_eq!(m.locus_names(), "A,P");
    // 作図の点は t の今の値（π/2）で: A(2, 0)、P(0, 1)。線分 AP の端も同じ
    let named = m.locus_named();
    let want = [2.0, 0.0, 0.0, 0.0, 1.0, 0.0];
    assert!(named.iter().zip(want).all(|(g, w)| (*g as f64 - w).abs() < 1e-6), "{named:?}");
    assert!(m.construction().iter().zip(want).all(|(g, w)| (*g as f64 - w).abs() < 1e-6), "{:?}", m.construction());
    // 2 直線の交点: AB と CD
    let defs = "A=(-2,0)\nB=(1,t)\nC=(0,-2)\nD=(1,1)\nM= @meet (A,B,C,D)";
    let m = run("@locus(M, t, -2, 2)", defs, [0.0, 1.0]).unwrap();
    assert_eq!(segment_names(&m), ["AB", "CD"]);
    // 2 点の差 P − A は AP（定義の中の定義にも入る）
    let m = run("@locus(M, t)", "A=(1,0)\nP=(cos(t),sin(t))\nQ=A+2(P-A)\nM=Q", [0.0, 2.0 * PI]).unwrap();
    assert_eq!(m.locus_names(), "Q,A,P");
    assert_eq!(segment_names(&m), ["AP"]);
    // 中点を (A + P)/2 と書けば点だけ（結ぶ線は図形の関数・差から決める）
    let m = run("@locus(M, t)", MID_DEFS, [0.0, 2.0 * PI]).unwrap();
    assert_eq!(m.locus_names(), "A,P");
    assert!(segment_names(&m).is_empty());
    // 三角形の重心は 3 辺
    let m = run("@locus(G, t)", "A=(0,0)\nB=(2,0)\nC=(cos(t),1+sin(t))\nG= @centroid (A,B,C)", [0.0, 2.0 * PI]).unwrap();
    assert_eq!(segment_names(&m), ["AB", "BC", "CA"]);
}

/// 曲線の頂点ごとの媒介変数の値（N4 で使う）: 頂点と同じ数で、その値の点がその頂点
#[test]
fn curve_vertices_carry_their_parameter() {
    for flat in [false, true] {
        let m = run_with("@locus(M, t)", MID_DEFS, [0.0, 2.0 * PI], &[], flat).unwrap();
        let (pos, ts) = (m.positions(), m.locus_ts());
        assert_eq!(pos.len(), 3 * ts.len());
        assert!(ts.first() == Some(&0.0) && (*ts.last().unwrap() as f64 - 2.0 * PI).abs() < 1e-6);
        for (p, &t) in pos.chunks(3).zip(&ts) {
            let t = t as f64;
            assert!((p[0] as f64 - (2.0 + t.cos()) / 2.0).abs() < 1e-5 && (p[1] as f64 - t.sin() / 2.0).abs() < 1e-5, "t = {t}: {p:?}");
        }
    }
}

/// 3 次元の点の軌跡（3D 表示）と、書き方の誤り
#[test]
fn locus_in_space_and_errors() {
    let m = run("@locus(M, t)", "A=(0,0,2)\nP=(cos(t),sin(t),0)\nM= @mid (A,P)", [0.0, 2.0 * PI]).unwrap();
    let pos = m.positions();
    assert!(pos.chunks(3).filter(|p| p[0].is_finite()).all(|p| (p[2] - 1.0).abs() < 1e-6 && ((p[0] as f64).hypot(p[1] as f64) - 0.5).abs() < 1e-5));
    // 誤りは計算エンジンの内側の関数で見る（WASM の外では JsError を作れない）
    let err = |src: &str| {
        let _d = graph_core::expand::install(graph_core::expand::Defs::parse(MID_DEFS, &Default::default()));
        match graph_core::equation::compile(src) {
            Err(e) => e,
            Ok(_) => panic!("{src} が誤りにならない"),
        }
    };
    assert!(err("@locus(M)").contains("locus(M, t)"));
    assert!(err("@locus(M, x)").contains("座標"));
    assert!(err("@locus(3, t)").contains("組"));
}

/// L3: アポロニウスの円
#[test]
fn apollonius_circle() {
    // 表示範囲（x ≤ 3）に入る弧だけを見落としの物差しにする
    let arc: Vec<[f64; 2]> = circle(4.0, 0.0, 2.0, 0.0, 2.0 * PI).into_iter().filter(|p| p[0] <= 2.95 && p[1].abs() <= 2.95).collect();
    check_curve_within(&case("PA : PB"), Some(&arc), 1e-4);
}

/// L3: ∠APB = π/2（A(−1,0)、B(1,0)）は単位円
#[test]
fn right_angle_circle() {
    let m = run("⦃P∣@angle(A,P,B)=pi/2⦄", "A=(-1,0)\nB=(1,0)", [0.0, 1.0]).unwrap();
    let pts = points(&m);
    let off = on_curve(&pts, |x, y| x * x + y * y - 1.0);
    assert!(off < 1e-4, "{off}");
    let miss = coverage(&pts, &circle(0.0, 0.0, 1.0, 0.0, 2.0 * PI));
    assert!(miss < 1.5e-2, "見落とし {miss}");
}

/// L6: 包絡線
#[test]
#[ignore = "L6"]
fn envelope_of_lines() {
    check_curve(&case("直線 y = 2ax"), None);
}

/// L4: 方程式（`MeshResult` の軌跡の方程式を、`same_poly` で表の equation と比べる）。
/// L5: 除く所（表の excluded と、点は 1e-9 以内、部分は条件をみたす点だけ）。
/// L6: 0 ≤ a ≤ 1 での通過領域の境目が y = x²（0 ≤ x ≤ 1）、y = 0、y = 2x − 1
#[test]
#[ignore = "L4・L5・L6（方程式・除く所・通過領域。画面への道ができてから書く）"]
fn equations_and_excluded_parts() {
    for c in cases() {
        // L4 で MeshResult の locus_equation を読んで same_poly(got, c.equation) を確かめる
        let _ = (c.equation, c.excluded.len());
    }
    unimplemented!("L4・L5 の getter ができてから書く");
}

