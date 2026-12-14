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
    run_flags(src, defs, range, sliders, flat, 0)
}

/// `plot` の `flags` も付けて描く（ビット 12 = 4096 は軌跡の方程式、ビット 0 = 1 は動かしている間）
fn run_flags(src: &str, defs: &str, range: [f64; 2], sliders: &[(&str, f64)], flat: bool, flags: u32) -> Result<MeshResult, String> {
    definitions(defs);
    let names = sliders.iter().map(|s| s.0).collect::<Vec<_>>().join(",");
    let values: Vec<f64> = sliders.iter().flat_map(|s| [s.1, 0.0]).collect();
    plot(
        src, &[-3.0, 3.0, -3.0, 3.0, -3.0, 3.0], 40, 24, "t", &range, &names, &values, "", 3, &[0, 1, 2], &[0.0; 3],
        &[f64::NAN; 6], "", &[], 16, &[0.0; 10], &[0.0; 5], 0.0, 0, false, flat, 1, false, flags,
    )
    .map_err(|_| format!("{src} が描けない"))
}

/// 軌跡の方程式のビット（文書 6 の L4）
const EQUATION: u32 = 4096;
/// 動かしている間のビット（細かくしない）
const MOVING: u32 = 1;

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

/// L6: 包絡線。直線の族は、接点（F = 0 と ∂F/∂a = 0 の解）の軌跡として描く（a は書かなければ実数全体）
#[test]
fn envelope_of_lines() {
    let c = case("直線 y = 2ax");
    check_curve(&c, None);
    let m = run(c.src, c.defs, c.range).unwrap();
    // 表示範囲（y ≤ 3）の中の y = x² を見落とさない
    let truth: Vec<[f64; 2]> = (0..=400).map(|k| -1.7 + 3.4 * k as f64 / 400.0).map(|x| [x, x * x]).collect();
    assert!(coverage_by_segments(&m, &truth) < 1e-3, "{}", coverage_by_segments(&m, &truth));
    assert!(m.kind().starts_with("包絡線"), "{}", m.kind());
    assert_eq!(m.params(), "", "範囲の欄は出さない");
    // スライダー a がまだ無くても a を使う名前に入れる（画面は、後から a のスライダーを足したら描き直して今の点を出す）
    assert!(m.used_params().split(',').any(|n| n == "a"), "{}", m.used_params());
    // 方程式（L4 と同じ道）と除く所（実数全体なので無い）
    let m = run_flags(c.src, c.defs, c.range, &[], false, EQUATION).unwrap();
    assert_eq!(m.locus_equation_state(), 1, "{}", m.locus_equation_note());
    assert!(same_poly(&m.locus_equation_text(), c.equation), "{}", m.locus_equation_text());
    assert!(m.locus_excluded_text().is_empty(), "{}", m.locus_excluded_text());
    // LaTeX から変えた形（`@envelope (…)` と空白を挟む）と、a のスライダーがあるときの今の点（接点 (a, a²)）
    let m = run_with("@envelope (y=2a x-a^2,a)", "", [0.0, 1.0], &[("a", 0.5)], true).unwrap();
    let now = m.locus_now();
    assert!((now[0] - 0.5).abs() < 1e-12 && (now[1] - 0.25).abs() < 1e-12, "{now:?}");
}

/// L6: 範囲を書いた包絡線は、その範囲の接点だけ。除く所は軌跡と同じ道で「ただし … の部分」
#[test]
fn envelope_with_range() {
    let m = run_flags("@envelope(y = 2a x - a^2, a, 0 <= a <= 1)", "", [0.0, 1.0], &[], false, EQUATION).unwrap();
    let pts = points(&m);
    assert!(pts.len() > 20);
    assert!(pts.iter().all(|p| p[0] >= -1e-6 && p[0] <= 1.0 + 1e-6), "接点の x は 0〜1");
    assert!(on_curve(&pts, |x, y| y - x * x) < 1e-6);
    assert_eq!(m.locus_equation_state(), 1);
    assert!(m.locus_excluded_text().contains("部分"), "{}", m.locus_excluded_text());
}

/// L6: 三角関数の直線の族 x cos a + y sin a = 1 の包絡線は単位円。直線でない族（円の族）は、消去した多項式の陰関数
#[test]
fn envelope_of_other_families() {
    let m = run_flags("@envelope(x cos(a) + y sin(a) = 1, a)", "", [0.0, 1.0], &[], false, EQUATION).unwrap();
    assert!(on_curve(&points(&m), |x, y| x * x + y * y - 1.0) < 1e-6);
    assert!(coverage(&points(&m), &circle(0.0, 0.0, 1.0, 0.0, 2.0 * PI)) < 5e-3);
    assert!(same_poly(&m.locus_equation_text(), "x^2+y^2-1"), "{}", m.locus_equation_text());
    // 三角関数だけの周期的な族は、実数全体ではなく 1 周期（0 ≤ a ≤ 2π）で描く（同じ円を何周もしない）
    assert!(m.locus_ts().iter().filter(|t| t.is_finite()).all(|&t| (-1e-6..=2.0 * PI as f32 + 1e-5).contains(&t)));
    // 円 (x − a)² + y² = 1 の族: y = ±1
    let m = run_flags("@envelope((x-a)^2 + y^2 = 1, a)", "", [0.0, 1.0], &[], false, EQUATION).unwrap();
    assert!(m.kind().starts_with("包絡線"), "{}", m.kind());
    let pts = points(&m);
    assert!(pts.len() > 20);
    assert!(on_curve(&pts, |_, y| y * y - 1.0) < 1e-4);
    assert_eq!(m.locus_equation_state(), 1);
    assert!(same_poly(&m.locus_equation_text(), "y^2-1"), "{}", m.locus_equation_text());
    // 方程式のビットが無ければ、方程式は出さない（⚙ の「方程式を求める」がオフ）
    let m = run("@envelope((x-a)^2 + y^2 = 1, a)", "", [0.0, 1.0]).unwrap();
    assert_eq!(m.locus_equation_state(), 0);
}

/// L6: 包絡線が無い族は、理由のエラー
#[test]
fn envelope_errors() {
    use graph_core::equation::{compile_with, Space};
    let space = Space::standard();
    let err = |src: &str| match compile_with(src, &Params::new(), &space) {
        Ok(_) => panic!("{src} がエラーにならない"),
        Err(e) => e,
    };
    assert!(err("@envelope(y = x + a, a)").contains("平行"));
    assert!(err("@envelope(y = a x, a)").contains("点 (0, 0)"));
    assert!(err("@envelope(y = 2x, a)").contains("使っていません"));
    assert!(err("@envelope(y = 2a x)").contains("envelope(F, a)"));
}

/// 正解の通過領域（0 ≤ a ≤ 1 の直線 y = 2ax − a² を 10⁴ 本重ねた図）に点が入るか: F(p, a_k) の符号が変わる（か 0）
fn stacked(x: f64, y: f64) -> bool {
    let (mut lo, mut hi) = (f64::INFINITY, f64::NEG_INFINITY);
    for k in 0..=10_000 {
        let a = k as f64 / 10_000.0;
        let f = y - 2.0 * a * x + a * a;
        lo = lo.min(f);
        hi = hi.max(f);
    }
    lo <= 0.0 && hi >= 0.0
}

/// L6 の完了の条件: 0 ≤ a ≤ 1 での通過領域の境目が y = x²（0 ≤ x ≤ 1）、y = 0、y = 2x − 1。
/// 境目の線の点は、a を 10⁴ 等分して重ねた図の境目から 10⁻⁶（表示範囲の幅に対する比）以内で、境目の正解の曲線の上にある。
/// 正解の境目を見落とさず、領域の中の y = 0（0 < x < 1/2）には線を引かない。塗りは、重ねた図と（境目の近くを除いて）同じ
#[test]
fn passing_region_boundary() {
    let mut m = run_with("@exists(a, 0, 1) y = 2a x - a^2", "", [0.0, 1.0], &[], true).unwrap();
    assert!(m.kind().contains("通過領域"), "{}", m.kind());
    let line: Vec<[f64; 2]> = m.take_outline().chunks(3).map(|p| [p[0] as f64, p[1] as f64]).collect();
    let pts: Vec<[f64; 2]> = line.iter().copied().filter(|p| p[0].is_finite()).collect();
    assert!(pts.len() > 100, "境目の点が少ない（{}）", pts.len());
    // 境目の正解（境目になる部分だけ）までの距離
    let truth = |p: [f64; 2]| -> f64 {
        let [x, y] = p;
        let mut d = f64::INFINITY;
        if (-1e-6..=1.0 + 1e-6).contains(&x) {
            d = d.min((y - x * x).abs() / (1.0 + 4.0 * x * x).sqrt());
        }
        if x <= 1e-6 || x >= 0.5 - 1e-6 {
            d = d.min(y.abs());
        }
        if x <= 0.5 + 1e-6 || x >= 1.0 - 1e-6 {
            d = d.min((y - 2.0 * x + 1.0).abs() / 5f64.sqrt());
        }
        d
    };
    let off = pts.iter().map(|&p| truth(p)).fold(0.0, f64::max) / WIDTH;
    assert!(off < 1e-6, "境目の正解からのずれ {off}");
    // 重ねた図の境目: 点のまわり 10⁻⁶ × 幅 の 8 方向に、入る点と入らない点の両方がある
    let r = 1e-6 * WIDTH;
    for &p in pts.iter().step_by(3) {
        let ins: Vec<bool> = (0..8).map(|k| {
            let t = k as f64 * PI / 4.0;
            stacked(p[0] + r * t.cos(), p[1] + r * t.sin())
        }).collect();
        assert!(ins.iter().any(|&b| b) && ins.iter().any(|&b| !b), "{p:?} が重ねた図の境目から離れている");
    }
    // 見落とし: 正解の境目の点から、境目の線までの距離
    let mut want: Vec<[f64; 2]> = Vec::new();
    want.extend((0..=200).map(|k| k as f64 / 200.0).map(|x| [x, x * x]));
    want.extend((0..=200).map(|k| -3.0 + 3.0 * k as f64 / 200.0).map(|x| [x, 0.0]));
    want.extend((0..=200).map(|k| 0.5 + 2.5 * k as f64 / 200.0).map(|x| [x, 0.0]));
    want.extend((0..=200).map(|k| -1.0 + 1.5 * k as f64 / 200.0).map(|x| [x, 2.0 * x - 1.0]));
    want.extend((0..=200).map(|k| 1.0 + 1.0 * k as f64 / 200.0).map(|x| [x, 2.0 * x - 1.0]));
    let to_line = |q: [f64; 2]| -> f64 {
        line.windows(2)
            .filter(|w| w.iter().all(|p| p[0].is_finite()))
            .map(|w| {
                let (a, b) = (w[0], w[1]);
                let (dx, dy) = (b[0] - a[0], b[1] - a[1]);
                let l2 = dx * dx + dy * dy;
                let s = if l2 > 0.0 { (((q[0] - a[0]) * dx + (q[1] - a[1]) * dy) / l2).clamp(0.0, 1.0) } else { 0.0 };
                (a[0] + s * dx - q[0]).hypot(a[1] + s * dy - q[1])
            })
            .fold(f64::INFINITY, f64::min)
    };
    let miss = want.iter().map(|&q| to_line(q)).fold(0.0, f64::max) / WIDTH;
    assert!(miss < 1e-3, "見落とし {miss}（境目の角も丸めない）");
    // 領域の中の y = 0（0 < x < 1/2）は境目ではない: 線までの距離が、本当の境目までの距離とほぼ同じ
    for k in 1..20 {
        let x = 0.5 * k as f64 / 20.0;
        let d = truth([x, 0.0]);
        assert!(to_line([x, 0.0]) > 0.9 * d, "({x}, 0) に線がある（{} / {d}）", to_line([x, 0.0]));
    }
    // 塗り: 格子の点が、塗った三角形の中にあるかが、重ねた図と同じ（境目から 0.05 以内は除く）
    let pos: Vec<[f64; 2]> = m.positions().chunks(3).map(|p| [p[0] as f64, p[1] as f64]).collect();
    let idx = m.indices();
    let in_fill = |q: [f64; 2]| {
        idx.chunks(3).any(|t| {
            let [a, b, c] = [pos[t[0] as usize], pos[t[1] as usize], pos[t[2] as usize]];
            let side = |p: [f64; 2], u: [f64; 2], v: [f64; 2]| (v[0] - u[0]) * (p[1] - u[1]) - (v[1] - u[1]) * (p[0] - u[0]);
            let (s1, s2, s3) = (side(q, a, b), side(q, b, c), side(q, c, a));
            side(c, a, b).abs() > 1e-12 && ((s1 >= 0.0 && s2 >= 0.0 && s3 >= 0.0) || (s1 <= 0.0 && s2 <= 0.0 && s3 <= 0.0))
        })
    };
    let mut tested = 0;
    for i in 0..40 {
        for j in 0..40 {
            let q = [-2.9 + 5.8 * i as f64 / 39.0, -2.9 + 5.8 * j as f64 / 39.0];
            if truth(q) < 0.05 {
                continue;
            }
            assert_eq!(in_fill(q), stacked(q[0], q[1]), "{q:?} の塗り");
            tested += 1;
        }
    }
    assert!(tested > 1000);
}

// ---- L5: 除く所 ----

/// 除く所のデータ（`locus_excluded` の [種類, n, 点…]）: 孤立した点・部分（点線の点の列）・白抜きの丸
struct Excluded {
    points: Vec<[f64; 2]>,
    parts: Vec<Vec<[f64; 2]>>,
    holes: Vec<[f64; 2]>,
    text: String,
}

fn excluded_of(m: &MeshResult) -> Excluded {
    let d = m.locus_excluded();
    let mut out = Excluded { points: Vec::new(), parts: Vec::new(), holes: Vec::new(), text: m.locus_excluded_text() };
    let mut k = 0;
    while k < d.len() {
        let (kind, n) = (d[k], d[k + 1] as usize);
        let pts: Vec<[f64; 2]> = d[k + 2..k + 2 + 2 * n].chunks(2).map(|c| [c[0], c[1]]).collect();
        match kind as u32 {
            0 => out.points.extend(pts),
            1 => out.parts.push(pts),
            _ => out.holes.extend(pts),
        }
        k += 2 + 2 * n;
    }
    out
}

/// 軌跡の行を、方程式と除く所を付けて描く（範囲の欄は `range`）
fn excluded_run(src: &str, defs: &str, range: [f64; 2]) -> Excluded {
    let m = run_flags(src, defs, range, &[], false, EQUATION).unwrap();
    assert_eq!(m.locus_equation_state(), 1, "{src}: {}", m.locus_equation_note());
    excluded_of(&m)
}

fn has_point(ps: &[[f64; 2]], q: [f64; 2]) -> bool {
    ps.iter().any(|p| (p[0] - q[0]).abs() <= 1e-9 && (p[1] - q[1]).abs() <= 1e-9)
}

/// 点から部分（折れ線の列）までの距離
fn to_parts(q: [f64; 2], parts: &[Vec<[f64; 2]>]) -> f64 {
    parts
        .iter()
        .map(|p| {
            let flat: Vec<f32> = p.iter().flat_map(|v| [v[0] as f32, v[1] as f32, 0.0]).collect();
            if p.len() == 1 { (p[0][0] - q[0]).hypot(p[0][1] - q[1]) } else { to_polyline(q, &flat) }
        })
        .fold(f64::INFINITY, f64::min)
}

/// L5 の完了の条件: L0 の表の「除く所」の列（軌跡の行の 1〜5 行目。6 行目（条件の行）は軌跡の行でないので除く所は無く、
/// 7・8 行目は L6）。点は 10⁻⁹ 以内、部分は、点線のどの点も条件をみたし（端の境目は 10⁻⁹ の許し）、条件をみたす正解の曲線の点
/// （表示範囲の中）は点線から 10⁻³ 以内（見落としが無い）。表の「s ∈ ℝ」と、(t², t⁴)・頂点の行の「t（a）が動く」は、範囲を実数全体にして書く
#[test]
fn excluded_parts() {
    let lower: Vec<[f64; 2]> = circle(1.0, 0.0, 0.5, PI, 2.0 * PI);
    let left: Vec<[f64; 2]> = (0..=400).map(|k| -1.7 + 1.7 * k as f64 / 400.0).filter(|x| *x < -1e-3).map(|x| [x, x * x]).collect();
    let rows: [(&str, &str, &[[f64; 2]], &str); 5] = [
        ("A(2,0)", "@locus(M, t)", &[], ""),
        ("同じ。ただし", "@locus(M, t, 0<t<pi)", &lower, "ただし $y > 0$ の部分"),
        ("((1−s²)", "@locus(((1-t^2)/(1+t^2), 2t/(1+t^2)), t, -∞<t<∞)", &[], "ただし点 $(-1, 0)$ を除く"),
        ("(t², t⁴)", "@locus((t^2, t^4), t, t∈ℝ)", &left, "ただし $x \\ge 0$ の部分"),
        ("放物線", "@locus(V, a, -∞, ∞)", &[], ""),
    ];
    for (what, src, truth, text) in rows {
        let c = case(what);
        let ex = excluded_run(src, c.defs, c.range);
        assert_eq!(ex.text, text, "{}", c.what);
        if c.excluded.is_empty() {
            assert!(ex.points.is_empty() && ex.parts.is_empty() && ex.holes.is_empty(), "{}: 除く所が無いはず {:?} {:?}", c.what, ex.points, ex.parts.len());
        }
        for e in c.excluded {
            match e {
                Excl::Point(x, y) => {
                    assert!(has_point(&ex.points, [*x, *y]), "{}: 点 ({x}, {y}) が無い {:?}", c.what, ex.points);
                    assert!(ex.parts.is_empty() && ex.points.len() == 1, "{}: ほかの除く所がある", c.what);
                    assert!(has_point(&ex.holes, [*x, *y]), "{}: 白抜きの丸が無い", c.what);
                }
                Excl::Part(cond) => {
                    assert!(!ex.parts.is_empty() && ex.points.is_empty(), "{}: 部分が無い", c.what);
                    for part in &ex.parts {
                        for q in part {
                            let ok = [(0.0, 0.0), (1e-9, 0.0), (-1e-9, 0.0), (0.0, 1e-9), (0.0, -1e-9)].iter().any(|d| cond(q[0] + d.0, q[1] + d.1));
                            assert!(ok, "{}: 点線の点 {q:?} が条件をみたさない", c.what);
                            assert!((c.truth)(q[0], q[1]).abs() < 1e-9 * (1.0 + q[0].abs() + q[1].abs()).powi(4), "{}: 点線の点 {q:?} が曲線の上に無い", c.what);
                        }
                    }
                    for q in truth {
                        let d = to_parts(*q, &ex.parts);
                        assert!(d <= 1e-3, "{}: 正解の除く部分の点 {q:?} が点線から {d} 離れている", c.what);
                    }
                }
            }
        }
    }
    // 2 行目の端の 2 点 (1/2, 0)・(3/2, 0) は除く（点線に含まれ、白抜きの丸を置く）
    let ex = excluded_run("@locus(M, t, 0<t<pi)", MID_DEFS, [0.0, 1.0]);
    assert!(has_point(&ex.holes, [0.5, 0.0]) && has_point(&ex.holes, [1.5, 0.0]) && ex.holes.len() == 2, "{:?}", ex.holes);
    // (t², t⁴) の原点は届く（白抜きの丸は無い）
    assert!(excluded_run("@locus((t^2, t^4), t, t∈ℝ)", "", [0.0, 1.0]).holes.is_empty());
}

/// 範囲の書き方（端を含むか・片側・∈ ℝ・逆向き）と、範囲が有限のときの除く所（範囲の外の部分も、正確な端の値で書く）
#[test]
fn excluded_with_ranges() {
    let text = |src: &str, defs: &str| excluded_run(src, defs, [0.0, 2.0 * PI]).text;
    // 閉じた半円: 端は届く（白抜きの丸は無い）
    let ex = excluded_run("@locus(M, t, 0, pi)", MID_DEFS, [0.0, 1.0]);
    assert_eq!(ex.text, "ただし $y \\ge 0$ の部分");
    assert!(ex.holes.is_empty(), "{:?}", ex.holes);
    // 同じ半円を、ほかの書き方で
    assert_eq!(text("@locus(M, t, pi > t > 0)", MID_DEFS), "ただし $y > 0$ の部分");
    // LaTeX から変えた形（web の latex.ts の答え。<= と空白入りの pi）
    assert_eq!(text("@locus (M,t,0<t< pi )", MID_DEFS), "ただし $y > 0$ の部分");
    assert_eq!(text("@locus (M,t, pi >t>0)", MID_DEFS), "ただし $y > 0$ の部分");
    assert_eq!(text("@locus (M,t,0<=t< pi )", MID_DEFS), "ただし $y \\ge 0$ の部分（点 $(\\frac{1}{2}, 0)$ を除く）");
    assert_eq!(text("@locus ((t^(2),t^(4)),t,t>=0)", ""), "ただし $x \\ge 0$ の部分");
    assert_eq!(text("@locus (((1-s^(2))/(1+s^(2)),(2 s)/(1+s^(2))),s,-∞<s<∞)", ""), "ただし点 $(-1, 0)$ を除く");
    assert_eq!(text("@locus (((1-s^(2))/(1+s^(2)),(2 s)/(1+s^(2))),s,s∈ℝ)", ""), "ただし点 $(-1, 0)$ を除く");
    // 片方の端だけ含む半円は、y ≥ 0 から含まない端 (1/2, 0) を除いた所。含まない端だけに白抜きの丸
    let ex = excluded_run("@locus(M, t, 0 ≤ t < pi)", MID_DEFS, [0.0, 1.0]);
    assert_eq!(ex.text, "ただし $y \\ge 0$ の部分（点 $(\\frac{1}{2}, 0)$ を除く）");
    assert!(has_point(&ex.holes, [0.5, 0.0]) && ex.holes.len() == 1, "{:?}", ex.holes);
    // 1 周の開区間は、始めの 1 点を除く
    let ex = excluded_run("@locus(M, t, 0<t<2pi)", MID_DEFS, [0.0, 1.0]);
    assert_eq!(ex.text, "ただし点 $(\\frac{3}{2}, 0)$ を除く");
    assert!(has_point(&ex.points, [1.5, 0.0]));
    // 1 周を超える・半開区間の 1 周は、除く所なし
    assert_eq!(text("@locus(M, t, 0 ≤ t < 2pi)", MID_DEFS), "");
    assert_eq!(text("@locus(M, t, -1, 7)", MID_DEFS), "");
    // 範囲が有限: (t², t⁴) は 0 ≤ x ≤ 9/4、頂点は −3 ≤ x ≤ 3、s ∈ [−60, 60] は (−1, 0) の近くの短い弧
    assert_eq!(text("@locus((t^2, t^4), t, -1.5, 1.5)", ""), "ただし $0 \\le x \\le \\frac{9}{4}$ の部分");
    assert_eq!(text("@locus(V, a, -3, 3)", "V=(-a, a-a^2)"), "ただし $-3 \\le x \\le 3$ の部分");
    assert_eq!(text("@locus(((1-t^2)/(1+t^2), 2t/(1+t^2)), t, -60, 60)", ""), "ただし $x \\ge -\\frac{3599}{3601}$ の部分");
    // 片側の範囲: t ≥ 0 の (t², t⁴) は除く所なし…ではなく、x ≥ 0 の部分（t < 0 の像は同じ枝なので、除くのは x < 0）
    assert_eq!(text("@locus((t^2, t^4), t, t ≥ 0)", ""), "ただし $x \\ge 0$ の部分");
    assert_eq!(text("@locus((t, t^2), t, t > 1)", ""), "ただし $x > 1$ の部分");
    // 指数関数・双曲線関数: e^t > 0、cosh t ≥ 1
    assert_eq!(text("@locus((e^t, e^(-t)), t, t∈ℝ)", ""), "ただし $x > 0$ の部分");
    assert_eq!(text("@locus((cosh(t), sinh(t)), t, -∞, ∞)", ""), "ただし $x \\ge 1$ の部分");
    // 座標 1 つで書けない部分は点線だけ
    assert_eq!(text("@locus((cos(t), sin(t)), t, 0, pi/2)", ""), "ただし点線の部分を除く");
    // 書き方の誤り
    let err = |src: &str| {
        let _d = graph_core::expand::install(graph_core::expand::Defs::parse(MID_DEFS, &Default::default()));
        match graph_core::equation::compile(src) {
            Err(e) => e,
            Ok(_) => panic!("{src} が誤りにならない"),
        }
    };
    assert!(err("@locus(M, t, 0<s<1)").contains("動かす文字"));
    assert!(err("@locus(M, t, 1<t<0)").contains("始め < 終わり"));
}

/// 孤立した点（実数の媒介変数では届かない、方程式の実数の点）: (t² + 1, t(t² + 1)) の y² = x³ − x² の原点
#[test]
fn isolated_point_of_the_equation() {
    let ex = excluded_run("@locus((t^2+1, t(t^2+1)), t, t∈ℝ)", "", [0.0, 1.0]);
    assert_eq!(ex.text, "ただし点 $(0, 0)$ を除く");
    assert!(has_point(&ex.points, [0.0, 0.0]) && has_point(&ex.holes, [0.0, 0.0]));
    // 結び目（2 つの t で同じ点）は届く: (t² − 1, t(t² − 1)) の原点は t = ±1
    let ex = excluded_run("@locus((t^2-1, t(t^2-1)), t, t∈ℝ)", "", [0.0, 1.0]);
    assert_eq!(ex.text, "");
    // t ∈ [0, 2] では t = −1 の側の枝は届かないが、原点は t = 1 で届く（白抜きの丸を置かない）
    let ex = excluded_run("@locus((t^2-1, t(t^2-1)), t, 0, 2)", "", [0.0, 1.0]);
    assert!(!ex.parts.is_empty() && !has_point(&ex.holes, [0.0, 0.0]), "{:?}", ex.holes);
}

/// 動かしている間は覚えた答え（方程式と同じ）。点線と白抜きの丸も出す。空間の曲線は調べない
#[test]
fn excluded_while_moving_and_in_space() {
    let defs = "A=(2,0)\nP=(cos(t),sin(t))\nM=(A+P)/2";
    let m = run_flags("@locus(M, t, 0<t<pi)", defs, [0.0, 1.0], &[("t", 0.3)], true, EQUATION).unwrap();
    assert_eq!(m.locus_excluded_text(), "ただし $y > 0$ の部分");
    let lines = m.locus_excluded_lines();
    assert!(lines.len() > 30 && lines.chunks(3).filter(|p| p[0].is_finite()).all(|p| p[1] <= 1e-6 && p[2] == 0.0), "2D の点線");
    let m = run_flags("@locus(M, t, 0<t<pi)", defs, [0.0, 1.0], &[("t", 1.3)], true, EQUATION | MOVING).unwrap();
    assert_eq!(m.locus_excluded_text(), "ただし $y > 0$ の部分");
    assert!(!m.locus_excluded_lines().is_empty());
    let m = run_flags("@locus(M, t, 0<t<pi)", "A=(0,0,2)\nP=(cos(t),sin(t),0)\nM= @mid (A,P)", [0.0, 1.0], &[], false, EQUATION).unwrap();
    assert_eq!(m.locus_equation_state(), 1);
    assert!(m.locus_excluded_text().is_empty() && m.locus_excluded().is_empty());
}

/// 範囲が実数全体の曲線を描く（t = tan τ）。円の s ∈ ℝ は (−1, 0) のすぐ近くまで描く
#[test]
fn infinite_range_draws_the_curve() {
    let c = case("((1−s²)");
    let m = run("@locus(((1-t^2)/(1+t^2), 2t/(1+t^2)), t, -∞<t<∞)", "", [0.0, 1.0]).unwrap();
    let pts = points(&m);
    assert!(on_curve(&pts, c.truth) < 1e-6);
    assert!(coverage(&pts, &circle(0.0, 0.0, 1.0, 0.0, 2.0 * PI)) < 5e-3);
    assert_eq!(m.params(), "", "範囲の欄は出さない");
    // (t², t⁴) は直線に近い所の頂点が粗い（t = tan τ の刻み）ので、頂点ではなく線分までの距離で見る
    let m = run("@locus((t^2, t^4), t, t∈ℝ)", "", [0.0, 1.0]).unwrap();
    let truth: Vec<[f64; 2]> = (0..=200).map(|k| 1.7 * k as f64 / 200.0).map(|x| [x, x * x]).collect();
    assert!(on_curve(&points(&m), |x, y| y - x * x) < 1e-6);
    assert!(coverage_by_segments(&m, &truth) < 1e-3, "{}", coverage_by_segments(&m, &truth));
}

/// 見落とし（線分までの距離）: 正解の点から、描いた線（NaN で切れる頂点の列）の線分までの距離の最大を、表示範囲の幅で割った値
fn coverage_by_segments(m: &MeshResult, truth_pts: &[[f64; 2]]) -> f64 {
    let v: Vec<[f64; 2]> = m.positions().chunks(3).map(|p| [p[0] as f64, p[1] as f64]).collect();
    let seg = |a: [f64; 2], b: [f64; 2], q: [f64; 2]| {
        let (dx, dy) = (b[0] - a[0], b[1] - a[1]);
        let l2 = dx * dx + dy * dy;
        let s = if l2 > 0.0 { (((q[0] - a[0]) * dx + (q[1] - a[1]) * dy) / l2).clamp(0.0, 1.0) } else { 0.0 };
        (a[0] + s * dx - q[0]).hypot(a[1] + s * dy - q[1])
    };
    truth_pts
        .iter()
        .map(|&q| {
            v.windows(2)
                .filter(|w| w.iter().all(|p| p[0].is_finite() && p[1].is_finite()))
                .map(|w| seg(w[0], w[1], q))
                .fold(f64::INFINITY, f64::min)
        })
        .fold(0.0, f64::max)
        / WIDTH
}

// ---- L4: 軌跡の方程式 ----

/// 多項式（計算エンジンの文字列。x, y の式）の値
fn poly_value(p: &Program, x: f64, y: f64) -> f64 {
    let mut o = [C::new(0.0, 0.0)];
    p.eval_batch(&[&[x][..], &[y][..]], &mut o);
    o[0].re
}

fn poly_program(src: &str) -> Program {
    Program::compile_with(&parse(src).unwrap_or_else(|e| panic!("{src}: {e:?}")), &["x", "y"], &Params::new()).unwrap()
}

/// 点 (x, y) から、0 になる所までの距離の見積もり |f| / |∇f|（勾配は中心差分）
fn distance_to_zero(f: &dyn Fn(f64, f64) -> f64, x: f64, y: f64) -> f64 {
    let h = 1e-6;
    let g = ((f(x + h, y) - f(x - h, y)) / (2.0 * h)).hypot((f(x, y + h) - f(x, y - h)) / (2.0 * h));
    f(x, y).abs() / g.max(1e-12)
}

/// 多項式の曲線（0 になる所）の、表示範囲 [−3, 3]² の中の点: 横の線・縦の線（それぞれ 97 本）の上で符号が変わる所を二分法で詰める
fn zero_set(f: &dyn Fn(f64, f64) -> f64) -> Vec<[f64; 2]> {
    let mut out = Vec::new();
    for line in 0..97 {
        // 線の位置は、曲線の特別な点（接する所・尖点）に乗らないよう、少しずらす
        let c = -3.0 + 6.0 * (line as f64 + 0.3713) / 97.0;
        for horizontal in [true, false] {
            let at = |s: f64| if horizontal { f(s, c) } else { f(c, s) };
            let n = 2000;
            for k in 0..n {
                let (mut a, mut b) = (-3.0 + 6.0 * k as f64 / n as f64, -3.0 + 6.0 * (k + 1) as f64 / n as f64);
                let (fa, fb) = (at(a), at(b));
                if fa == 0.0 || fa.signum() == fb.signum() {
                    continue;
                }
                for _ in 0..80 {
                    let m = 0.5 * (a + b);
                    if at(m).signum() == fa.signum() { a = m } else { b = m }
                }
                let s = 0.5 * (a + b);
                out.push(if horizontal { [s, c] } else { [c, s] });
            }
        }
    }
    out
}

/// L4 の完了の条件: L0 の方程式の列（L3 の条件の行・L6 の包絡線の行を除く）が、定数倍を除いて一致。
/// 出した多項式に、元の媒介変数の曲線の点（40 点）が 10⁻⁹ 以内で乗る。余分な成分が無い（多項式の曲線の点が、どれも正解の曲線の上）。
/// 1・3・4 行目は軌跡の行 `@locus` に書き直す（方程式は軌跡の行だけで求める）
#[test]
fn locus_equations() {
    type Param = fn(f64) -> (f64, f64);
    let mid: Param = |t| ((2.0 + t.cos()) / 2.0, t.sin() / 2.0);
    let rows: [(&str, &str, Param, [f64; 2]); 5] = [
        ("A(2,0)", "@locus(M, t)", mid, [0.0, 2.0 * PI]),
        ("同じ。ただし", "@locus(M, t, 0, pi)", mid, [0.0, PI]),
        ("((1−s²)", "@locus(((1-t^2)/(1+t^2), 2t/(1+t^2)), t)", |s| ((1.0 - s * s) / (1.0 + s * s), 2.0 * s / (1.0 + s * s)), [-60.0, 60.0]),
        ("(t², t⁴)", "@locus((t^2, t^4), t)", |t| (t * t, t.powi(4)), [-1.5, 1.5]),
        ("放物線", "@locus(V, a, -3, 3)", |a| (-a, a - a * a), [-3.0, 3.0]),
    ];
    for (what, src, param, range) in rows {
        let c = case(what);
        let t0 = std::time::Instant::now();
        let m = run_flags(src, c.defs, c.range, &[], false, EQUATION).unwrap();
        let with_equation = t0.elapsed().as_secs_f64() * 1e3;
        assert_eq!(m.locus_equation_state(), 1, "{}: {}", c.what, m.locus_equation_note());
        let got = m.locus_equation_text();
        assert!(same_poly(&got, c.equation), "{}: {got}（正解 {}）", c.what, c.equation);
        let p = poly_program(&got);
        let f = |x: f64, y: f64| poly_value(&p, x, y);
        // 元の媒介変数の曲線の点（範囲の中の 40 点）が、出した多項式の曲線から 1e-9 以内
        for k in 0..40 {
            let t = range[0] + (range[1] - range[0]) * (k as f64 + 0.5) / 40.0;
            let (x, y) = param(t);
            let d = distance_to_zero(&f, x, y);
            assert!(d <= 1e-9, "{}: t = {t} の点 ({x}, {y}) が方程式から {d} 離れている", c.what);
        }
        // 余分な成分が無い: 多項式の曲線（表示範囲の中）の点が、どれも正解の曲線から 1e-9 以内（乗りすぎる成分を見逃さない）
        let zs = zero_set(&f);
        assert!(zs.len() > 50, "{}: 方程式の曲線の点が少ない（{}）", c.what, zs.len());
        for z in &zs {
            let d = distance_to_zero(&|x, y| (c.truth)(x, y), z[0], z[1]);
            assert!(d <= 1e-9, "{}: 方程式の曲線の点 {z:?} が正解の曲線から {d} 離れている（余分な成分）", c.what);
        }
        // 消去の時間（同じ行を方程式なしで描く時間との差）は 200 ms 以内
        let t1 = std::time::Instant::now();
        run_flags(src, c.defs, c.range, &[], false, 0).unwrap();
        let plain = t1.elapsed().as_secs_f64() * 1e3;
        assert!(with_equation - plain < 200.0, "{}: 消去に {} ms", c.what, with_equation - plain);
    }
}

/// 式の下に出す形: 「= 0」の式と、平方完成した形（円）・y = …（放物線）
#[test]
fn equation_latex_forms() {
    let m = run_flags("@locus(M, t)", MID_DEFS, [0.0, 2.0 * PI], &[], true, EQUATION).unwrap();
    assert_eq!(m.locus_equation(), "4x^2+4y^2-8x+3=0\n\\left(x-1\\right)^2+y^2=\\frac{1}{4}");
    let m = run_flags("@locus(V, a, -3, 3)", "V=(-a, a-a^2)", [0.0, 1.0], &[], true, EQUATION).unwrap();
    assert_eq!(m.locus_equation(), "x^2+x+y=0\ny=-x^2-x");
    // 2D 表示でも 3D 表示でも同じ（座標の名前で書く）
    let m = run_flags("@locus(M, t)", MID_DEFS, [0.0, 2.0 * PI], &[], false, EQUATION).unwrap();
    assert!(m.locus_equation().starts_with("4x^2+4y^2-8x+3=0"));
}

/// ⚙ の「方程式を求める」（ビット 12）がオフなら求めない。動かしている間（ビット 0）は覚えている答えだけ。
/// スライダーの値（有限桁の小数）は分数のまま使う
#[test]
fn equation_only_when_stopped() {
    let m = run_flags("@locus(M, t)", MID_DEFS, [0.0, 2.0 * PI], &[("t", 0.3)], false, 0).unwrap();
    assert_eq!(m.locus_equation_state(), 0);
    assert!(m.locus_equation().is_empty());
    let defs = "A=(a,0)\nP=(cos(t),sin(t))\nM=(A+P)/2";
    // 動かしている間で、まだ求めていない式（a = 2.5）は「まだ」
    let m = run_flags("@locus(M, t)", defs, [0.0, 2.0 * PI], &[("a", 2.5), ("t", 0.3)], false, EQUATION | MOVING).unwrap();
    assert_eq!(m.locus_equation_state(), 3);
    // 止まったら求める: 中心 (5/4, 0)、半径 1/2 の円 (x − 5/4)² + y² = 1/4 → 16x² + 16y² − 40x + 21 = 0
    let m = run_flags("@locus(M, t)", defs, [0.0, 2.0 * PI], &[("a", 2.5), ("t", 0.3)], false, EQUATION).unwrap();
    assert_eq!(m.locus_equation_state(), 1);
    assert_eq!(m.locus_equation_text(), "16*x^2+16*y^2-40*x+21");
    // 動かす文字 t のスライダーを ▶ で動かしている間も、同じ式・同じ a なら覚えている答えを出す（方程式が消えない）
    let m = run_flags("@locus(M, t)", defs, [0.0, 2.0 * PI], &[("a", 2.5), ("t", 1.7)], false, EQUATION | MOVING).unwrap();
    assert_eq!(m.locus_equation_state(), 1);
    assert_eq!(m.locus_equation_text(), "16*x^2+16*y^2-40*x+21");
    // a を動かしている間は「まだ」
    let m = run_flags("@locus(M, t)", defs, [0.0, 2.0 * PI], &[("a", 2.6), ("t", 1.7)], false, EQUATION | MOVING).unwrap();
    assert_eq!(m.locus_equation_state(), 3);
    // ▶ で動かした後の a（一番短い小数の表記が 17 桁。分母 10⁴ までの分数でも書けない）も、その小数を分数にして使う
    let a = 2.9087654321098765;
    let m = run_flags("@locus(M, t)", defs, [0.0, 2.0 * PI], &[("a", a), ("t", 1.7)], false, EQUATION).unwrap();
    assert_eq!(m.locus_equation_state(), 1, "{}", m.locus_equation_note());
    let p = poly_program(&m.locus_equation_text());
    let f = |x: f64, y: f64| poly_value(&p, x, y);
    for k in 0..40 {
        let th = 0.1 + k as f64 * 0.157;
        let (x, y) = ((a + th.cos()) / 2.0, th.sin() / 2.0);
        assert!(distance_to_zero(&f, x, y) < 1e-9, "{}: ({x}, {y})", m.locus_equation_text());
    }
    // 足し算の誤差が付いた値（2.9047 + 9 × 10⁻¹⁵）は 2.9047 と読む: (x − 29047/20000)² + y² = 1/4
    let m = run_flags("@locus(M, t)", defs, [0.0, 2.0 * PI], &[("a", 2.904700000000009), ("t", 1.7)], false, EQUATION).unwrap();
    assert_eq!(m.locus_equation_text(), "400000000*x^2+400000000*y^2-1161880000*x+743728209");
    // ▶ で往復した後の値（2.8785 − 6 × 10⁻¹²。Chrome で見た値）は 2.8785: (x − 5757/4000)² + y² = 1/4
    let m = run_flags("@locus(M, t)", defs, [0.0, 2.0 * PI], &[("a", 2.8784999999940437), ("t", 1.7)], false, EQUATION).unwrap();
    assert_eq!(m.locus_equation_text(), "16000000*x^2+16000000*y^2-46056000*x+29143049");
    // 分母 10⁴ を超える小数に誤差が付いた値（1.07505 + 3 × 10⁻¹⁶。Chrome で見た値）は 1.07505: (x − 21501/40000)² + y² = 1/4
    let m = run_flags("@locus(M, t)", defs, [0.0, 2.0 * PI], &[("a", 1.0750500000000003), ("t", 1.7)], false, EQUATION).unwrap();
    assert_eq!(m.locus_equation_text(), "1600000000*x^2+1600000000*y^2-1720080000*x+62293001");
}

/// 求められない式は理由を出す（曲線は今までどおり描く）
#[test]
fn equation_not_found_has_reason() {
    for (src, reason) in [
        ("@locus((t, e^t), t)", "混ざった"),
        ("@locus((cos(t), sin(sqrt(2) t)), t)", "1 次式"),
        ("@locus((t, abs(t)), t, -1, 1)", "関数の中"),
        ("@locus((cos(t+1), sin(t)), t)", "有理数でない"),
    ] {
        let m = run_flags(src, "", [0.0, 2.0 * PI], &[], false, EQUATION).unwrap();
        assert_eq!(m.locus_equation_state(), 2, "{src}");
        assert!(m.locus_equation_note().contains(reason), "{src}: {}", m.locus_equation_note());
        assert!(points(&m).len() > 50, "{src}: 曲線を描いていない");
    }
}

/// 空間の曲線は連立（どの式にも曲線が乗る）。z が一定なら z = 1 も
#[test]
fn space_locus_equation() {
    let m = run_flags("@locus(M, t)", "A=(0,0,2)\nP=(cos(t),sin(t),0)\nM= @mid (A,P)", [0.0, 2.0 * PI], &[], false, EQUATION).unwrap();
    assert_eq!(m.locus_equation_state(), 1, "{}", m.locus_equation_note());
    let text = m.locus_equation_text();
    let lines: Vec<&str> = text.lines().collect();
    assert!(lines.contains(&"4*x^2+4*y^2-1") && lines.contains(&"z-1"), "{text}");
    assert!(m.locus_equation().contains(",\\quad "), "{}", m.locus_equation());
}

/// 重い式（次数の高いリサージュ曲線）でも、1 秒ほどで打ち切る（求められたら正しい式）
#[test]
fn heavy_equation_stops() {
    for src in ["@locus((cos(3t), sin(2t)), t)", "@locus((cos(7t), sin(11t)), t)", "@locus((cos(t)+cos(5t)/3, sin(t)-sin(5t)/3), t)"] {
        let t0 = std::time::Instant::now();
        let m = run_flags(src, "", [0.0, 2.0 * PI], &[], false, EQUATION).unwrap();
        let ms = t0.elapsed().as_secs_f64() * 1e3;
        assert!(ms < 3000.0, "{src}: {ms} ms");
        let state = m.locus_equation_state();
        assert!(state == 1 || state == 2, "{src}: {state}");
        if state == 1 {
            // 曲線の点が乗る（cos 3t、sin 2t は (cos 3t, sin 2t)）
            let p = poly_program(m.locus_equation_text().lines().next().unwrap());
            let (a, b): (f64, f64) = match src {
                s if s.contains("3t") => (3.0, 2.0),
                s if s.contains("7t") => (7.0, 11.0),
                _ => (0.0, 0.0),
            };
            if a > 0.0 {
                for k in 0..30 {
                    let t = 0.1 + 0.2 * k as f64;
                    let d = distance_to_zero(&|x, y| poly_value(&p, x, y), (a * t).cos(), (b * t).sin());
                    assert!(d <= 1e-6, "{src}: t = {t} で {d}");
                }
            }
        }
        eprintln!("{src}: {ms:.0} ms 状態 {state} {}", m.locus_equation_note());
    }
}


/// 除く所の時間（方程式と合わせた 1 回目。ネイティブ）。L5_TIME を付けると内訳も出す
#[test]
#[cfg_attr(not(feature = "timing"), ignore = "時間だけ測る（--features timing）")]
fn excluded_time() {
    for (src, defs) in [
        ("@locus(M, t, 0<t<pi)", MID_DEFS),
        ("@locus((cos(t)^3, sin(t)^3), t, 0<t<pi)", ""),
        ("@locus((cos(3t), sin(2t)), t, 0, pi)", ""),
        ("@locus(((1+cos(t))cos(t), (1+cos(t))sin(t)), t, 0<t<pi)", ""),
        ("@locus((t^2+1, t(t^2+1)), t, t∈ℝ)", ""),
        ("@locus((cos(2t), sin(3t)), t, 0, 1)", ""),
    ] {
        let t0 = std::time::Instant::now();
        let ex = excluded_run(src, defs, [0.0, 1.0]);
        eprintln!("{src}: {:.1} ms「{}」", t0.elapsed().as_secs_f64() * 1e3, ex.text);
    }
}

/// 水平な半直線が横切る境界までの距離。内壁と外壁が同じ格子に入っても両方が必要。
fn radial_hits(m: &MeshResult, z: f64, angle: f64) -> Vec<f64> {
    let (s, c) = angle.sin_cos();
    let pos = m.positions();
    let mut hits = Vec::new();
    for tri in m.indices().chunks_exact(3) {
        let [a, b, d] = [0, 1, 2].map(|i| {
            let j = tri[i] as usize * 3;
            let (x, y) = (pos[j] as f64, pos[j + 1] as f64);
            [c * x + s * y, c * y - s * x, pos[j + 2] as f64 - z]
        });
        let cross = |p: [f64; 3], q: [f64; 3]| p[1] * q[2] - p[2] * q[1];
        let (u, v, w) = (cross(b, d), cross(d, a), cross(a, b));
        let det = u + v + w;
        if det != 0.0 && [u, v, w].iter().all(|t| t * det >= 0.0) {
            let r = (u * a[0] + v * b[0] + w * d[0]) / det;
            if r > 0.0 {
                hits.push(r);
            }
        }
    }
    hits.sort_by(f64::total_cmp);
    hits.dedup_by(|a, b| (*a - *b).abs() < 1e-6);
    hits
}

#[test]
fn swept_sphere_walls() {
    for (src, z, inner) in [
        ("@exists(a,0,1) x^2+y^2+(z-a)^2=1", 0.5, 0.75_f64.sqrt()),
        ("@exists(a,0,0.4) 1=x^2+y^2+(z-a)^2", 0.2, 0.96_f64.sqrt()),
        ("@exists(a,0,3) x^2+y^2+(z-a)^2=1", 1.5, 0.0),
        ("@exists(a,0.9,1) x^2+y^2+z^2=a", 0.0, 0.9_f64.sqrt()),
    ] {
        let m = run(src, "", [0.0, 1.0]).unwrap();
        for i in 0..48 {
            let hits = radial_hits(&m, z, (i as f64 + 0.17) * PI / 24.0);
            assert_eq!(hits.len(), if inner > 0.0 { 2 } else { 1 }, "{src} {i}: {hits:?}");
            assert!((hits.last().unwrap() - 1.0).abs() < 0.04, "{src} {hits:?}");
            if inner > 0.0 {
                assert!((hits[0] - inner).abs() < 0.07, "{src} {hits:?}");
            }
        }
    }
}
