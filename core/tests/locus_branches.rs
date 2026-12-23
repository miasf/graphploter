//! 交点で決まる点の枝の追跡（`docs/plan-locus-complex-integral.md` の L7）。
//!
//! `@meet` に円・2 次曲線（等式）を書けるようにし、交点が 2 つある点の軌跡を、R5 の `branch::follow` で枝ごとに追って、
//! 枝が合流する所（重解）で 2 本の折れ線を 1 本につなぐ。完了の条件は「単位円と直線 $y = t$ の交点 2 つが、$t = \pm 1$ で
//! つながった 1 つの円として描ける」（[`circle_and_line_close_at_the_tangents`]）。

use graph_core::eval::{Params, Program};
use graph_core::parser::{parse, Expr};
use graph_core::{definitions, plot, MeshResult};
use num_complex::Complex64 as C;

/// 表示範囲（x・y・z とも −3〜3）の幅
const WIDTH: f64 = 6.0;
/// 軌跡の方程式のビット（文書 6 の L4）
const EQUATION: u32 = 4096;

/// 画面と同じ入口で 2D 表示に描く（`t` の範囲の欄は `range`）
fn run(src: &str, defs: &str, range: [f64; 2]) -> MeshResult {
    run_flags(src, defs, range, 0)
}

fn run_flags(src: &str, defs: &str, range: [f64; 2], flags: u32) -> MeshResult {
    if let Err(e) = compile_error(src, defs) {
        panic!("{src}: {e}");
    }
    definitions(defs);
    plot(
        src, &[-3.0, 3.0, -3.0, 3.0, -3.0, 3.0], 40, 24, "t", &range, "", &[], "", 3, &[0, 1, 2], &[0.0; 3], &[f64::NAN; 6], "", &[], 16,
        &[0.0; 10], &[0.0; 5], 0.0, 0, false, true, 1, false, flags,
    )
    .unwrap_or_else(|_| panic!("{src} が描けない"))
}

/// 行の誤り（無ければ Ok）
fn compile_error(src: &str, defs: &str) -> Result<(), String> {
    let _d = graph_core::expand::install(graph_core::expand::Defs::parse(defs, &Default::default()));
    graph_core::equation::compile(src).map(|_| ())
}

/// 描いた折れ線（NaN で切った頂点の列ごと）と、頂点ごとの媒介変数の値
fn chains(m: &MeshResult) -> Vec<Vec<([f64; 2], f64)>> {
    let pos = m.positions();
    let ts = m.locus_ts();
    assert_eq!(pos.len() / 3, ts.len(), "頂点と媒介変数の値の数");
    let mut out = Vec::new();
    let mut cur = Vec::new();
    for (p, &t) in pos.chunks(3).zip(&ts) {
        if p[0].is_finite() && p[1].is_finite() {
            cur.push(([p[0] as f64, p[1] as f64], t as f64));
        } else if !cur.is_empty() {
            out.push(std::mem::take(&mut cur));
        }
    }
    if !cur.is_empty() {
        out.push(cur);
    }
    out
}

/// 頂点が円 (cx, cy, r) の上にあるか: ずれの最大（表示範囲の幅に対する比）
fn off_circle(chain: &[([f64; 2], f64)], cx: f64, cy: f64, r: f64) -> f64 {
    chain.iter().map(|(p, _)| ((p[0] - cx).hypot(p[1] - cy) - r).abs()).fold(0.0, f64::max) / WIDTH
}

/// 見落とし: 円の 2000 点のそれぞれから、描いた頂点までの距離の最大（幅に対する比）
fn circle_miss(all: &[([f64; 2], f64)], cx: f64, cy: f64, r: f64) -> f64 {
    (0..2000)
        .map(|k| {
            let a = std::f64::consts::TAU * k as f64 / 2000.0;
            let q = [cx + r * a.cos(), cy + r * a.sin()];
            all.iter().map(|(p, _)| (p[0] - q[0]).hypot(p[1] - q[1])).fold(f64::INFINITY, f64::min)
        })
        .fold(0.0, f64::max)
        / WIDTH
}

fn dist(p: [f64; 2], q: [f64; 2]) -> f64 {
    (p[0] - q[0]).hypot(p[1] - q[1])
}

const CIRCLE_LINE: &str = "Q=@meet(x^2+y^2=1, y=t)";

/// 完了の条件: 単位円と直線 y = t の交点 2 つの軌跡は、t = ±1（接する所。2 つの交点が合流して無くなる）でつながった 1 つの円。
/// 切れ目が無く、閉じていて、頂点は円の上（f32 の桁）、t = ±1 の点 (0, ±1) を通る
#[test]
fn circle_and_line_close_at_the_tangents() {
    for (src, defs, range) in [
        ("@locus(Q, t)", CIRCLE_LINE, [-2.0, 2.0]),
        // 範囲がちょうど ±1（端で合流する）・引数の範囲・実数全体・LaTeX から変えた形
        ("@locus(Q, t)", CIRCLE_LINE, [-1.0, 1.0]),
        ("@locus(Q, t, -1.5, 1.5)", CIRCLE_LINE, [0.0, 1.0]),
        ("@locus(Q, t, t∈ℝ)", CIRCLE_LINE, [0.0, 1.0]),
        ("@locus (Q,t)", "Q= @meet (x^(2)+y^(2)=1,y=t)", [-2.0, 2.0]),
        // 点の式を直接
        ("@locus(@meet(x^2+y^2=1, y=t), t)", "", [-2.0, 2.0]),
        // 直線を 2 点で
        ("@locus(Q, t)", "Q=@meet((0,t),(1,t),x^2+y^2=1)", [-2.0, 2.0]),
    ] {
        let m = run(src, defs, range);
        let cs = chains(&m);
        assert_eq!(cs.len(), 1, "{src} {range:?}: 折れ線が {} 本", cs.len());
        let c = &cs[0];
        assert!(c.len() > 100, "{src}: 頂点が少ない（{}）", c.len());
        assert!(dist(c[0].0, c[c.len() - 1].0) < 1e-12, "{src}: 閉じていない {:?} {:?}", c[0], c[c.len() - 1]);
        let off = off_circle(c, 0.0, 0.0, 1.0);
        assert!(off < 1e-6, "{src}: 円からのずれ {off}");
        let miss = circle_miss(c, 0.0, 0.0, 1.0);
        assert!(miss < 5e-3, "{src}: 見落とし {miss}");
        // 合流した所（重解）の点 (0, ±1) と、そこでの t = ±1
        for s in [1.0, -1.0] {
            let (p, t) = c.iter().copied().min_by(|a, b| dist(a.0, [0.0, s]).total_cmp(&dist(b.0, [0.0, s]))).unwrap();
            assert!(dist(p, [0.0, s]) < 1e-5, "{src}: (0, {s}) を通らない {p:?}");
            assert!((t - s).abs() < 1e-6, "{src}: (0, {s}) の t = {t}");
        }
    }
}

/// 接しない範囲（|t| ≤ 0.5）では、右と左の 2 本の弧のまま（つながない）
#[test]
fn without_tangents_two_arcs_stay_apart() {
    let cs = chains(&run("@locus(Q, t)", CIRCLE_LINE, [-0.5, 0.5]));
    assert_eq!(cs.len(), 2, "{} 本", cs.len());
    for c in &cs {
        assert!(off_circle(c, 0.0, 0.0, 1.0) < 1e-6);
        // 1 本は x > 0 だけ、もう 1 本は x < 0 だけ（枝を取り違えない）
        let right = c[0].0[0] > 0.0;
        assert!(c.iter().all(|(p, _)| (p[0] > 0.0) == right), "弧が y 軸をまたぐ");
        let (t0, t1) = (c[0].1.min(c[c.len() - 1].1), c[0].1.max(c[c.len() - 1].1));
        assert!((t0 + 0.5).abs() < 1e-6 && (t1 - 0.5).abs() < 1e-6, "t {t0}〜{t1}");
    }
}

/// (0, 1) を通る傾き t の直線と単位円: 交点は (0, 1)（動かない）と、円を 1 周近く動く点。t = 0 で接して 2 つが重なるが、
/// 値は無くならずに通り過ぎる。動く点の枝は (0, 1) を（向きがなめらかに続くように）通り抜け、動かない点とは別の折れ線
#[test]
fn branches_pass_through_a_tangency() {
    let cs = chains(&run("@locus(Q, t)", "Q=@meet(x^2+y^2=1, y-1=t x)", [-2.0, 2.0]));
    assert_eq!(cs.len(), 2, "{} 本", cs.len());
    let moving = cs.iter().find(|c| c.iter().any(|(p, _)| p[0] > 0.5)).expect("動く点の枝");
    assert!(moving.iter().any(|(p, _)| p[0] < -0.5), "動く点の枝が (0, 1) で切れている");
    assert!(off_circle(moving, 0.0, 0.0, 1.0) < 1e-6);
    // 動く点は t の順に並ぶ（t = 0 で折り返さない）
    assert!(moving.windows(2).all(|w| w[1].1 >= w[0].1 - 1e-9) || moving.windows(2).all(|w| w[1].1 <= w[0].1 + 1e-9), "t の順でない");
    let fixed = cs.iter().find(|c| !std::ptr::eq(*c, moving)).unwrap();
    assert!(fixed.iter().all(|(p, _)| dist(*p, [0.0, 1.0]) < 1e-6), "動かない点の枝 {:?}", &fixed[..3]);
}

/// いつも接する直線（半径 |t| の円と y = t。2 つの交点がいつも重なって追えない）も、点 (0, t) の線分として描く（何も描かないことはない）
#[test]
fn always_tangent_line_is_still_drawn() {
    let cs = chains(&run("@locus(Q, t)", "Q=@meet(x^2+y^2=t^2, y=t)", [-1.0, 1.0]));
    assert!(!cs.is_empty(), "何も描かない");
    for c in &cs {
        assert!(c.iter().all(|(p, t)| p[0].abs() < 1e-9 && (p[1] - t).abs() < 1e-6), "(0, t) でない {:?}", &c[..2]);
    }
    let all: Vec<_> = cs.iter().flatten().collect();
    assert!(all.iter().any(|(p, _)| p[1] < -0.99) && all.iter().any(|(p, _)| p[1] > 0.99), "端まで描かない");
}

/// 枝の追跡そのもの: 2 つの値 (|t|, t)・(−|t|, t)（並びの番号のままだと V の字 2 つ）は、t = 0 で交わって通り過ぎる。
/// 前の値に一番近い値を選んでなめらかにつなぐので、2 本の直線 x = y・x = −y になる
#[test]
fn crossing_values_follow_straight_branches() {
    let prog = |s: &str| Program::compile_with(&parse(s).unwrap(), &["t"], &Params::new()).unwrap();
    let sets = vec![vec![prog("abs(t)"), prog("t")], vec![prog("-abs(t)"), prog("t")]];
    let (shape, ts) = graph_core::locus::branches::curve(&sets, (-1.0, 1.0), 400, 6e-4).expect("追える");
    assert_eq!(shape.points.len() / 2, ts.len());
    let mut lines = Vec::new();
    let mut cur: Vec<[f64; 2]> = Vec::new();
    for p in shape.points.chunks(2).chain(std::iter::once(&[f64::NAN, f64::NAN][..])) {
        if p[0].is_finite() {
            cur.push([p[0], p[1]]);
        } else if !cur.is_empty() {
            lines.push(std::mem::take(&mut cur));
        }
    }
    assert_eq!(lines.len(), 2, "{} 本", lines.len());
    for l in &lines {
        let up = l.iter().all(|p| (p[0] - p[1]).abs() < 1e-9);
        let down = l.iter().all(|p| (p[0] + p[1]).abs() < 1e-9);
        assert!(up || down, "直線でない（V の字）: {:?} … {:?}", l[0], l[l.len() - 1]);
        // 端から端まで（y = −1 から 1）
        let (lo, hi) = l.iter().fold((f64::INFINITY, f64::NEG_INFINITY), |(a, b), p| (a.min(p[1]), b.max(p[1])));
        assert!(lo < -0.999 && hi > 0.999, "y {lo}〜{hi}");
    }
}

/// 交点を使った点（中点）も 2 つの値: A(2, 0) と交点の中点は、中心 (1, 0)・半径 1/2 の 1 つの円。
/// 円どうしの交点（根軸と円の交点）も同じ。定義の行そのものは誤りにならない
#[test]
fn points_made_from_meeting_points() {
    let defs = "A=(2,0)\nQ=@meet(x^2+y^2=1, y=t)\nM=@mid(A,Q)";
    let cs = chains(&run("@locus(M, t)", defs, [-2.0, 2.0]));
    assert_eq!(cs.len(), 1, "{} 本", cs.len());
    assert!(off_circle(&cs[0], 1.0, 0.0, 0.5) < 1e-6);
    assert!(circle_miss(&cs[0], 1.0, 0.0, 0.5) < 5e-3);
    for row in ["Q=@meet(x^2+y^2=1, y=t)", "M=@mid(A,Q)", "A=(2,0)"] {
        compile_error(row, defs).unwrap_or_else(|e| panic!("{row}: {e}"));
    }
    // 単位円と、中心 (t, 0) の単位円（t = ±2 で外から接し、t = 0 で重なる）
    let cs = chains(&run("@locus(Q, t)", "Q=@meet(x^2+y^2=1, (x-t)^2+y^2=1)", [-3.0, 3.0]));
    assert_eq!(cs.len(), 1, "{} 本", cs.len());
    assert!(off_circle(&cs[0], 0.0, 0.0, 1.0) < 1e-6);
    assert!(circle_miss(&cs[0], 0.0, 0.0, 1.0) < 5e-3);
}

/// 放物線 y = x² と、(0, −1) を通る傾き t の直線: |t| < 2 では交わらず、t = ±2 で接する。t ∈ [2, 4] の 2 つの交点は (1, 1) でつながる
#[test]
fn parabola_and_lines_through_a_point() {
    let cs = chains(&run("@locus(Q, t)", "Q=@meet(y=x^2, y+1=t x)", [-4.0, 4.0]));
    assert_eq!(cs.len(), 2, "{} 本", cs.len());
    for c in &cs {
        assert!(c.iter().all(|(p, _)| (p[1] - p[0] * p[0]).abs() < 1e-5 * (1.0 + p[1].abs())), "放物線の上にない");
        let s = c[0].0[0].signum();
        // 接点 (±1, 1) を通り、t = ±2
        let (p, t) = c.iter().copied().min_by(|a, b| dist(a.0, [s, 1.0]).total_cmp(&dist(b.0, [s, 1.0]))).unwrap();
        assert!(dist(p, [s, 1.0]) < 1e-5 && (t - 2.0 * s).abs() < 1e-6, "{p:?} t = {t}");
    }
}

/// 交点の値（点の行ではなく式の値）: 直線どうしは今までと同じ 1 点、円との交点は 2 つの点のリスト、放物線の軸に平行な直線は 1 点
#[test]
fn meet_values() {
    let eval = |src: &str| -> Vec<Vec<f64>> {
        let _d = graph_core::expand::install(graph_core::expand::Defs::parse("", &Default::default()));
        let e = graph_core::expand::expand(&parse(src).unwrap(), &Default::default()).unwrap_or_else(|e| panic!("{src}: {e}"));
        let pts = match e {
            Expr::List(items, ..) => items,
            e => vec![e],
        };
        pts.iter()
            .map(|p| {
                let Expr::Tuple(items) = p else { panic!("{src}: 点でない {p:?}") };
                items
                    .iter()
                    .map(|it| {
                        let mut o = [C::new(0.0, 0.0)];
                        Program::compile_with(it, &[], &Params::new()).unwrap().eval_batch(&[], &mut o);
                        // 実数でない値は「無い」
                        if o[0].im.abs() > 1e-12 { f64::NAN } else { o[0].re }
                    })
                    .collect()
            })
            .collect()
    };
    let near = |got: Vec<Vec<f64>>, want: &[[f64; 2]], what: &str| {
        assert_eq!(got.len(), want.len(), "{what}: {got:?}");
        for w in want {
            assert!(got.iter().any(|g| (g[0] - w[0]).abs() < 1e-12 && (g[1] - w[1]).abs() < 1e-12), "{what}: {got:?}（正解 {want:?}）");
        }
    };
    near(eval("@meet(y=2x+0.5, y=-x)"), &[[-1.0 / 6.0, 1.0 / 6.0]], "直線の等式どうし");
    near(eval("@meet((0,0.5),(1,2.5), y=-x)"), &[[-1.0 / 6.0, 1.0 / 6.0]], "2 点の直線と等式の直線");
    near(eval("@meet(x^2+y^2=1, y=0.6)"), &[[0.8, 0.6], [-0.8, 0.6]], "円と直線");
    near(eval("@meet(x^2+y^2=1, (x-1)^2+y^2=1)"), &[[0.5, 0.75f64.sqrt()], [0.5, -(0.75f64.sqrt())]], "円どうし");
    near(eval("@meet(y=x^2, x=0.5)"), &[[0.5, 0.25]], "放物線と軸に平行な直線");
    near(eval("@meet(x^2/4+y^2=1, y=x)"), &[[0.8f64.sqrt(), 0.8f64.sqrt()], [-(0.8f64.sqrt()), -(0.8f64.sqrt())]], "楕円と直線");
    // 交わらなければ点が無い（どの点も、実数でない成分がある）
    assert!(eval("@meet(x^2+y^2=1, y=2)").iter().all(|p| p.iter().any(|v| v.is_nan())));
}

/// 書けない曲線・形は理由の誤り
#[test]
fn meet_errors() {
    for (src, word) in [
        ("@locus(@meet(y=x^3, x=t), t)", "2 次式"),
        ("@locus(@meet(x^2/4+y^2=1, x^2-y^2=t), t)", "円どうし"),
        ("@locus(@meet(x^2+y^2<1, y=t), t)", "等式"),
        ("@locus(@meet(x^2+y^2=1), t)", "曲線を 2 つ"),
        ("@locus(@meet(x^2+y^2=1, (x-0)^2+y^2=4), t)", "中心が同じ"),
        ("@locus(@meet(x^2+y^2+z^2=1, y=t), t)", "x, y の等式"),
    ] {
        let e = compile_error(src, "").expect_err(src);
        assert!(e.contains(word), "{src}: {e}");
    }
}

/// 方程式（L4）は求めないが、理由を出す
#[test]
fn equation_note_for_meeting_points() {
    let m = run_flags("@locus(Q, t)", CIRCLE_LINE, [-2.0, 2.0], EQUATION);
    assert!(m.locus_equation_note().contains("交点が 2 つ"), "{}", m.locus_equation_note());
}

/// 時間（release。`cargo test --release --features timing`）: 円と直線の交点の軌跡は 1 回 20 ms 未満
#[test]
#[cfg_attr(not(feature = "timing"), ignore = "時間だけを測るテスト（--features timing で流す）")]
fn branch_locus_is_fast() {
    run("@locus(Q, t)", CIRCLE_LINE, [-2.0, 2.0]);
    let t0 = std::time::Instant::now();
    for _ in 0..10 {
        run("@locus(Q, t)", CIRCLE_LINE, [-2.0, 2.0]);
    }
    let ms = t0.elapsed().as_secs_f64() * 100.0;
    assert!(ms < 20.0, "{ms} ms");
}
