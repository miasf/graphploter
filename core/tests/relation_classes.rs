//! 同値類 [a]_R と類ごとの塗り分け（`docs/plan-relations.md` の QT0。文書 13）。
//! 式は latex.ts が変えた後の、計算エンジンの文字（`[a]_{\sim}` は `@class(a,∼)`、`\sim` は `∼`、`\iff` は `⇔`）で書く

use graph_core::equation::compile;
use graph_core::eval::Params;
use graph_core::expand::{def_line, install, kind_label, Defs};
use graph_core::relation::class;

const SIM: &str = "x∼y⇔x-y∈ℤ";
const CIRCLES: &str = "(x,y)∼(u,v)⇔x^(2)+y^(2)=u^(2)+v^(2)";

/// 画面と同じ入口（2D 表示、表示範囲 ±5）で描いた結果
fn plot(src: &str, defs: &str) -> graph_core::MeshResult {
    graph_core::definitions(defs);
    graph_core::plot(src, &[-5.0, 5.0, -5.0, 5.0, -5.0, 5.0], 150, 80, "t", &[0.0, 5.0], "", &[], "", 3, &[0, 1, 2], &[0.0; 3], &[f64::NAN; 6], "", &[], 16, &[0.0; 10], &[0.0; 5], 0.0, 0, false, true, 1, false, 0)
        .unwrap_or_else(|_| panic!("{src} が描けない"))
}

/// 描いた頂点の (x, y)
fn points(m: &graph_core::MeshResult) -> Vec<(f64, f64)> {
    m.positions().chunks_exact(3).filter(|c| c.iter().all(|v| v.is_finite())).map(|c| (c[0] as f64, c[1] as f64)).collect()
}

/// 情報の行の数（[`class::ClassInfo::flatten`]）を読む: (状態, a, 範囲, 点, 区間, 塗り分け)
#[allow(clippy::type_complexity)]
fn info(v: &[f64]) -> (u8, Vec<f64>, (f64, f64), Vec<f64>, Vec<(f64, f64)>, u8) {
    let k = v[1] as usize;
    let a = v[2..2 + k].to_vec();
    let mut i = 2 + k;
    let range = (v[i], v[i + 1]);
    let n = v[i + 2] as usize;
    i += 3;
    let pts = v[i..i + n].to_vec();
    i += n;
    let m = v[i] as usize;
    let ivs = (0..m).map(|j| (v[i + 1 + 2 * j], v[i + 2 + 2 * j])).collect();
    (v[0] as u8, a, range, pts, ivs, v[i + 1 + 2 * m] as u8)
}

/// x ∼ y ⇔ x − y ∈ ℤ、a = 0.3: [−5, 5] の中の [a] の点は 10 個で、どれも 0.3 + k と 10⁻⁹ 以内。数直線の上に点で描く
#[test]
fn classes_of_real_numbers() {
    let m = plot("@class(0.3,∼)", SIM);
    let (status, a, range, pts, ivs, paint) = info(&m.class_info());
    assert_eq!((status, a, range, paint), (1, vec![0.3], (-5.0, 5.0), 2));
    assert!(ivs.is_empty());
    assert_eq!(pts.len(), 10, "{pts:?}");
    for (k, p) in pts.iter().enumerate() {
        let want = 0.3 + (k as f64 - 5.0);
        assert!((p - want).abs() <= 1e-9, "{p} と {want}");
    }
    assert!(m.kind().contains("同値類 [0.3]"), "{}", m.kind());
    let drawn = points(&m);
    assert!(!drawn.is_empty() && drawn.iter().all(|(x, y)| *y == 0.0 && ((x - 0.3) - (x - 0.3).round()).abs() < 1e-6), "{drawn:?}");
    // 定義の行 C = [a] も同じ点を描き、定義の行になる
    let m = plot("C=@class(0.3,∼)", SIM);
    assert_eq!(info(&m.class_info()).3.len(), 10);
    let _d = install(Defs::parse(&format!("{SIM}\nC=@class(0.3,∼)"), &Params::new()));
    compile("C=@class(0.3,∼)").unwrap();
    assert_eq!(def_line().as_deref(), Some("C"));
    drop(_d);
    // 点 a をパラメータにしても同じ（スライダー a = −1.25）
    let mut params = Params::new();
    params.insert("a".into(), num_complex::Complex64::new(-1.25, 0.0));
    let _d = install(Defs::parse(SIM, &params));
    let c = class::analyze(&graph_core::parser::Expr::Var("a".into()), "∼", &params, (-5.0, 5.0), [-5.0, 5.0, -5.0, 5.0]).unwrap();
    assert_eq!(c.shown_points().len(), 10);
    assert!(c.shown_points().iter().all(|p| ((p + 1.25) - (p + 1.25).round()).abs() <= 1e-9));
    // a を「使った」に数える（描く点の式に a が残らないので。数えないと a を動かしても画面が計算し直さない）
    assert!(graph_core::expand::used_params().contains(&"a".to_string()), "{:?}", graph_core::expand::used_params());
}

/// 平面 (x, y) ∼ (u, v) ⇔ x² + y² = u² + v²、a = (1, 1): [a] は半径 √2 の円。塗り分けで同じ円の上の値が 10⁻⁹ 以内で同じ
#[test]
fn classes_of_points_of_the_plane() {
    let m = plot("@class((1,1),∼)", CIRCLES);
    let (status, a, _, pts, _, paint) = info(&m.class_info());
    assert_eq!((status, a, paint), (1, vec![1.0, 1.0], 1));
    assert!(pts.is_empty());
    let drawn = points(&m);
    assert!(drawn.len() > 50 && drawn.iter().all(|(x, y)| (x.hypot(*y) - 2f64.sqrt()).abs() < 1e-3), "{}", drawn.len());
    assert!(m.kind().contains("同値類 [(1, 1)]"), "{}", m.kind());
    // 塗り分けの u（核の形 x² + y²）は、同じ円の上で 10⁻⁹ 以内で同じ
    let params = Params::new();
    let _d = install(Defs::parse(CIRCLES, &params));
    let c = class::analyze(&graph_core::parser::Expr::Tuple(vec![graph_core::parser::Expr::Num(1.0), graph_core::parser::Expr::Num(1.0)]), "∼", &params, (-5.0, 5.0), [-5.0, 5.0, -5.0, 5.0]).unwrap();
    for r in [0.5, 2f64.sqrt(), 3.0] {
        let ts: Vec<f64> = (0..64).map(|k| k as f64 * std::f64::consts::TAU / 64.0).collect();
        let xs: Vec<f64> = ts.iter().map(|t| r * t.cos()).collect();
        let ys: Vec<f64> = ts.iter().map(|t| r * t.sin()).collect();
        let u = class::invariant_values(&c, &params, &[&xs, &ys]).unwrap();
        assert!(u.iter().all(|v| (v - r * r).abs() <= 1e-9), "r = {r}: {u:?}");
    }
    // 画像: 正方形の範囲で、x と y を入れ替えた画素（同じ半径）は同じ値
    let r = class::paint(&c, &params, [-5.0, 5.0, -5.0, 5.0], (400, 400)).unwrap();
    assert_eq!(r.info()[0], 4.0);
    assert_eq!(r.w, r.h);
    for (i, j) in [(3, 50), (10, 120), (77, 4)] {
        let (p, q) = ((j * r.w + i) * 2, (i * r.w + j) * 2);
        assert_eq!(r.data[p], r.data[q]);
        assert!(r.data[p + 1].is_nan());
    }
}

/// 同値関係でない関係の [a] も描くが、説明に「類ではありません」。[0.3]_≤ は [0.3, 5] の線分
#[test]
fn not_an_equivalence() {
    let m = plot("@class(0.3,≤)", "");
    let (status, _, _, pts, ivs, paint) = info(&m.class_info());
    assert_eq!((status, paint), (2, 0));
    assert!(pts.is_empty());
    assert_eq!(ivs.len(), 1);
    assert!((ivs[0].0 - 0.3).abs() < 1e-6 && (ivs[0].1 - 5.0).abs() < 1e-9, "{ivs:?}");
    assert!(m.kind().contains("≤ は同値関係でないので、[a] は類ではありません"), "{}", m.kind());
    // 定義した関係でも（|x − y| ≤ 1 は推移律 ✗）
    let m = plot("@class(0,R)", "R= ⦃(x,y)∣abs(x-y)<=1⦄");
    assert_eq!(info(&m.class_info()).0, 2);
    assert!(m.kind().contains("R は同値関係でないので"), "{}", m.kind());
}

/// 実数の台の周期の塗り分け: 横軸の下の帯で、x と x + 1 の色（cos 2πu, sin 2πu）が同じ
#[test]
fn periodic_paint_on_the_line() {
    graph_core::class_style(true, &[-5.0, 5.0, -5.0, 5.0], 800, 800);
    let mut m = plot("@class(0.3,∼)", SIM);
    let ri = m.raster_info();
    assert_eq!(ri[0], 4.0);
    let (w, h) = (ri[1] as usize, ri[2] as usize);
    assert_eq!(h, 1);
    // 帯は横軸のすぐ下
    assert!(ri[6] == 0.0 && ri[5] < 0.0 && ri[5] > -1.0, "{ri:?}");
    let data = m.take_raster();
    let dx = (ri[4] - ri[3]) / w as f64;
    let per = (1.0 / dx).round() as usize;
    // 1 の幅が画素のちょうど整数倍のときだけ比べる
    if ((1.0 / dx) - per as f64).abs() < 1e-9 {
        for i in [0, 7, 100] {
            assert!((data[2 * i] - data[2 * (i + per)]).abs() < 1e-5 && (data[2 * i + 1] - data[2 * (i + per) + 1]).abs() < 1e-5);
        }
    }
    for k in 0..w {
        let (c, s) = (data[2 * k] as f64, data[2 * k + 1] as f64);
        assert!((c.hypot(s) - 1.0).abs() < 1e-5);
    }
    // 頼まなければ画像は無い（数は返す）
    let m = plot("@class(0.3,∼)", SIM);
    assert!(m.raster_info().is_empty());
    assert!(!m.class_info().is_empty());
}

/// 誤り: 定義していない関係・a の成分の数の違い・式の値の位置
#[test]
fn errors() {
    let _d = install(Defs::parse("", &Params::new()));
    let e = compile("@class(0.3,Q)").err().unwrap_or_default();
    assert!(e.contains("定義した関係の名前") && e.contains("[F]_a^b"), "{e}");
    drop(_d);
    let _d = install(Defs::parse(CIRCLES, &Params::new()));
    let e = compile("@class(0.3,∼)").err().unwrap_or_default();
    assert!(e.contains("成分の数"), "{e}");
    let e = compile("y=@class(0.3,∼)").err().unwrap_or_default();
    assert!(e.contains("式の値としては使えません"), "{e}");
    let _ = kind_label();
}

/// 区間の類（⌊x⌋ = ⌊y⌋ の [0.3] は [0, 1)）・条件の中の所属・点の名前の a
#[test]
fn intervals_memberships_and_named_points() {
    let m = plot("@class(0.3,∼)", "x∼y⇔floor(x)=floor(y)");
    let (status, _, _, pts, ivs, paint) = info(&m.class_info());
    assert_eq!((status, paint), (1, 1));
    assert!(pts.is_empty(), "{pts:?}");
    assert_eq!(ivs.len(), 1);
    assert!(ivs[0].0.abs() < 1e-6 && (ivs[0].1 - 1.0).abs() < 1e-6, "{ivs:?}");
    let drawn = points(&m);
    assert!(drawn.iter().all(|(x, y)| *y == 0.0 && (-1e-6..=1.0 + 1e-6).contains(x)) && drawn.len() >= 2, "{drawn:?}");
    // 条件の中の所属（円の上の点）
    let _d = install(Defs::parse(CIRCLES, &Params::new()));
    assert!(compile("(x,y)∈@class((1,1),∼)").is_ok());
    drop(_d);
    // 点の名前 P = (1, 1)
    let m = plot("@class(P,∼)", &format!("{CIRCLES}\nP=(1,1)"));
    assert_eq!(info(&m.class_info()).1, vec![1.0, 1.0]);
    assert!(points(&m).iter().all(|(x, y)| (x.hypot(*y) - 2f64.sqrt()).abs() < 1e-3));
}
