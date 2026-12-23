//! ∃・∀ を条件の中で（`docs/plan-relations.md` の RL3）: 条件の途中・集合の中・入れ子・否定の下の ∃・∀ を、
//! 代入・中間値の定理・等分点の最小と最大で消す。式は latex.ts が変えた後の、計算エンジンの文字で書く
//! （`\exists a\in[0,1],` は `@exists(a,0,1) `、`\exists a\in\mathbb R,` は `@exists(a) `）。
//!
//! 領域は、論理式を表示範囲 [-3, 3]² の 33 × 33 点（z = 0.5）で直接確かめた答え（∃・∀ は手で解いた形）と、境目から離れた点で比べる

use graph_core::equation::{compile, Plot};
use graph_core::eval::{Params, Program};
use graph_core::expand::{install, kind_label, notes, Defs};
use num_complex::Complex64 as C;

/// 表示範囲 [-3, 3]² の 33 × 33 点（z = 0.5）
fn grid() -> Vec<[f64; 3]> {
    (0..33 * 33).map(|k| [-3.0 + 6.0 * (k % 33) as f64 / 32.0, -3.0 + 6.0 * (k / 33) as f64 / 32.0, 0.5]).collect()
}

fn eval(p: &Program, pts: &[[f64; 3]]) -> Vec<f64> {
    let cols: [Vec<f64>; 3] = [0, 1, 2].map(|c| pts.iter().map(|q| q[c]).collect());
    let mut out = vec![C::new(0.0, 0.0); pts.len()];
    p.eval_batch(&[&cols[0], &cols[1], &cols[2]], &mut out);
    out.iter().map(|v| v.re).collect()
}

/// 不等式の領域の G = max_j G_j（≤ 0 が中）を点の並びで。注記も返す
fn region(src: &str, defs: &str, pts: &[[f64; 3]]) -> (Vec<f64>, Vec<String>) {
    let _d = install(Defs::parse(defs, &Params::new()));
    match compile(src) {
        Ok(Plot::System { cuts, eqs, .. }) if eqs.is_empty() && !cuts.is_empty() => {
            let all: Vec<Vec<f64>> = cuts.iter().map(|c| eval(c, pts)).collect();
            ((0..pts.len()).map(|k| all.iter().map(|g| g[k]).fold(f64::NEG_INFINITY, f64::max)).collect(), notes())
        }
        Ok(p) => panic!("{src} が不等式の領域にならない（{}）", p.kind_label()),
        Err(e) => panic!("{src}: {e}"),
    }
}

/// 領域が、答え `truth` と境目から離れた点（`near` が偽の点）で一致すること。確かめた点の数を返す
fn agrees(src: &str, defs: &str, truth: impl Fn(f64, f64) -> bool, near: impl Fn(f64, f64) -> bool) -> (usize, Vec<String>) {
    let pts = grid();
    let (g, notes) = region(src, defs, &pts);
    let mut checked = 0;
    for (p, v) in pts.iter().zip(&g) {
        if near(p[0], p[1]) {
            continue;
        }
        checked += 1;
        assert_eq!(*v <= 0.0, truth(p[0], p[1]), "{src}: {p:?} で G = {v}");
    }
    (checked, notes)
}

/// 論理式の ∃・∀ を、範囲を細かく分けた点で直接確かめる（`steps` 等分）
fn ex(lo: f64, hi: f64, steps: usize, f: impl Fn(f64) -> bool) -> bool {
    (0..=steps).any(|k| f(lo + (hi - lo) * k as f64 / steps as f64))
}

fn fa(lo: f64, hi: f64, steps: usize, f: impl Fn(f64) -> bool) -> bool {
    (0..=steps).all(|k| f(lo + (hi - lo) * k as f64 / steps as f64))
}

fn error_of(src: &str, defs: &str) -> String {
    let _d = install(Defs::parse(defs, &Params::new()));
    compile(src).err().unwrap_or_default()
}

/// 集合の中の ∃ は代入で消え、放物線の 0 ≤ x ≤ 1 の部分（注記なし）
#[test]
fn exists_in_a_set_is_substituted() {
    // \{(x,y)\mid\exists t\in[0,1],x=t\land y=t^2\}: ∃ の無い同じ集合と同じ種類の図形（3D の平面の集合は像集合の道）
    let src = "⦃(x,y)∣@exists(t,0,1) x=t∧y=t^(2)⦄";
    let _d = install(Defs::parse("", &Params::new()));
    let kind = compile(src).map(|p| p.kind_label());
    assert!(notes().is_empty(), "{:?}", notes());
    assert_eq!(kind, compile("⦃(x,y)∣0<=x∧x<=1∧y=x^(2)⦄").map(|p| p.kind_label()));
    // 所属の条件にすると、等式 y = x² と不等式 0 ≤ x ≤ 1 の連立
    for src in ["(x,y)∈⦃(x,y)∣@exists(t,0,1) x=t∧y=t^(2)⦄", "(x,y)∈⦃(x,y)∣@exists(t,0,1) (x,y)=(t,t^(2))⦄"] {
        let _d = install(Defs::parse("", &Params::new()));
        let p = compile(src);
        let Ok(Plot::System { eqs, cuts, .. }) = p else { panic!("{src} が等式と不等式の連立にならない: {:?}", p.map(|p| p.kind_label())) };
        assert!(notes().is_empty(), "{:?}", notes());
        assert_eq!((eqs.len(), cuts.len()), (1, 2), "{src}");
        // 放物線の上の点: x ∈ [0, 1] は等式 0・不等式 ≤ 0、外は不等式のどれかが正
        let on: Vec<[f64; 3]> = [-0.5, 0.0, 0.3, 0.7, 1.0, 1.5].iter().map(|&x| [x, x * x, 0.5]).collect();
        let f = eval(&eqs[0], &on);
        assert!(f.iter().all(|v| v.abs() < 1e-12), "{f:?}");
        let g: Vec<Vec<f64>> = cuts.iter().map(|c| eval(c, &on)).collect();
        let inside: Vec<bool> = (0..on.len()).map(|k| g.iter().all(|c| c[k] <= 0.0)).collect();
        assert_eq!(inside, [false, true, true, true, true, false], "{src}");
        // 放物線から離れた点は等式が 0 でない
        assert!(eval(&eqs[0], &[[0.5, 1.0, 0.5]])[0].abs() > 0.5);
    }
}

/// x > 0 ∧ (∃a ∈ [0, 1], y < a x) は x > 0 かつ y < x（a について 1 次なので正確。注記なし）
#[test]
fn exists_inside_a_conjunction() {
    let (n, notes) = agrees("x>0∧( @exists(a,0,1) y<ax)", "", |x, y| x > 0.0 && ex(0.0, 1.0, 1000, |a| y < a * x), |x, y| x.abs() < 0.05 || (y - x).abs() < 0.05);
    assert!(n > 900, "{n}");
    assert!(notes.is_empty(), "{notes:?}");
    // 括弧の無い ∃ の作用域は行の終わりまで: x > 0 ∧ ∃a (y < a x ∨ y > 2)
    let (n, _) = agrees(
        "x>0∧ @exists(a,0,1) y<ax∨y>2",
        "",
        |x, y| x > 0.0 && ex(0.0, 1.0, 1000, |a| y < a * x || y > 2.0),
        |x, y| x.abs() < 0.05 || (y - x).abs() < 0.05 || (y - 2.0).abs() < 0.05,
    );
    assert!(n > 800, "{n}");
}

/// ∃a ∃b (x = a ∧ y = b) は単位正方形。¬∃a (x = a) は x < 0 か x > 1
#[test]
fn nested_and_negated_exists() {
    let near = |x: f64, y: f64| x.abs() < 0.05 || (x - 1.0).abs() < 0.05 || y.abs() < 0.05 || (y - 1.0).abs() < 0.05;
    let (n, notes) = agrees("@exists(a,0,1) @exists(b,0,1) x=a∧y=b", "", |x, y| (0.0..=1.0).contains(&x) && (0.0..=1.0).contains(&y), near);
    assert!(n > 800 && notes.is_empty(), "{n} {notes:?}");
    let (n, notes) = agrees("¬ @exists(a,0,1) x=a", "", |x, _| !(0.0..=1.0).contains(&x), near);
    assert!(n > 800 && notes.is_empty(), "{n} {notes:?}");
    // 正確に消せる段は入れ子の数に入れない: ∃a ∃b ∃c (x = a ∧ y = b ∧ z = c) は単位立方体（z = 0.5 の断面は単位正方形）
    let (n, notes) = agrees("@exists(a,0,1) @exists(b,0,1) @exists(c,0,1) x=a∧y=b∧z=c", "", |x, y| (0.0..=1.0).contains(&x) && (0.0..=1.0).contains(&y), near);
    assert!(n > 800 && notes.is_empty(), "{n} {notes:?}");
    // 行の先頭の ∃ の中の ∀（入れ子）: ∃a (x > 0 ∧ ∀b ∈ [0, 1], y > b) は x > 0 かつ y > 1
    let (n, _) = agrees("@exists(a,0,1) x > 0 ∧ @forall(b,0,1) y > b", "", |x, y| ex(0.0, 1.0, 100, |_| x > 0.0 && fa(0.0, 1.0, 1000, |b| y > b)), near);
    assert!(n > 800, "{n}");
}

/// ∀ を条件の中で: ∀a ∈ [0, 1], y > a x は y > max(0, x)。≠ は ¬∃ にして代入で消す
#[test]
fn forall_inside_conditions() {
    let near = |x: f64, y: f64| x.abs() < 0.05 || y.abs() < 0.05 || (y - x).abs() < 0.05 || (x - 1.0).abs() < 0.05;
    let (n, notes) = agrees("x<-1∨ @forall(a,0,1) y>ax", "", |x, y| x < -1.0 || fa(0.0, 1.0, 1000, |a| y > a * x), near);
    assert!(n > 800 && notes.is_empty(), "{n} {notes:?}");
    // ∀a ∈ [0, 1], x ≠ a ∧ y > 0 は (x < 0 ∨ x > 1) ∧ y > 0
    let (n, _) = agrees("y<-2∨ @forall(a,0,1) x≠a∧y>0", "", |x, y| y < -2.0 || ((x < 0.0 || x > 1.0) && y > 0.0), |x, y| near(x, y) || (y + 2.0).abs() < 0.05);
    assert!(n > 800, "{n}");
    // ∀ の中の a を含む等式も、同じ意味の ∀ の無い条件に直す（文書 31 の LF4）: どの a でも y = a となる y は無い
    let (n, notes) = agrees("x<-1∨ @forall(a,0,1) y=a", "", |x, _| x < -1.0, |x, _| (x + 1.0).abs() < 0.05);
    assert!(n > 900 && notes.is_empty(), "{n} {notes:?}");
}

/// 範囲の無い ∃（a ∈ ℝ）・端が無限の範囲: 代入で消せればそのまま、等分点なら表示範囲で探して注記に範囲を出す（D10）
#[test]
fn ranges_without_ends() {
    // ∃a ∈ ℝ, y = a² + x は y ≥ x（代入。注記なし）
    let (n, notes) = agrees("@exists(a) y=a^(2)+x", "", |x, y| y >= x, |x, y| (y - x).abs() < 0.05);
    assert!(n > 900 && notes.is_empty(), "{n} {notes:?}");
    // ∃a ∈ [0, ∞), y = a は y ≥ 0
    let (n, notes) = agrees("x>-5∧( @exists(a,0,∞) y=a)", "", |_, y| y >= 0.0, |_, y| y.abs() < 0.05);
    assert!(n > 900 && notes.is_empty(), "{n} {notes:?}");
    // ∃a ∈ ℝ, y > (x − a)² + 1 は y > 1（多項式の不等式なので、a を正確に消す。文書 31 の LF4）
    let (n, notes) = agrees("x>-5∧( @exists(a) y>(x-a)^(2)+1)", "", |x, y| ex(-10.0, 10.0, 20000, |a| y > (x - a).powi(2) + 1.0), |_, y| (y - 1.0).abs() < 0.05);
    assert!(n > 900 && notes.is_empty(), "{n} {notes:?}");
    // 多項式でない式は、表示範囲で探す（範囲を注記に出す）
    let low = |x: f64| (0..4000).map(|i| f64::from(i) * 0.005 - 10.0).map(|a| (x - a).powi(2) + a.sin()).fold(f64::INFINITY, f64::min);
    let (n, notes) = agrees("x>-5∧( @exists(a) y>(x-a)^(2)+sin(a))", "", |x, y| y > low(x), |x, y| (y - low(x)).abs() < 0.1);
    assert!(n > 800, "{n}");
    assert!(notes.iter().any(|s| s.contains("∃ は a の範囲を表示範囲の [")), "{notes:?}");
}

/// 等分点で近似する ∃ の 2 段の入れ子は、等分の数を半分にして描く。3 段以上は誤り
#[test]
fn nested_sampling_depth() {
    // max_{a, b ∈ [0, 1]} sin(4a) cos(3b) = 1（a = π/8, b = 0）なので、y < x + 1
    let truth = |x: f64, y: f64| ex(0.0, 1.0, 200, |a| ex(0.0, 1.0, 200, |b| y < (4.0 * a).sin() * (3.0 * b).cos() + x));
    let (n, notes) = agrees("x>-5∧( @exists(a,0,1) @exists(b,0,1) y<sin(4a)cos(3b)+x)", "", truth, |x, y| (y - x - 1.0).abs() < 0.1);
    assert!(n > 900, "{n}");
    assert!(notes.iter().any(|s| s.contains("12 等分")), "{notes:?}");
    let e = error_of("x>-5∧( @exists(a,0,1) @exists(b,0,1) @exists(c,0,1) y<sin(4a)+cos(3b)+sin(5c)+x)", "");
    assert!(e.contains("入れ子は 2 段まで"), "{e}");
}

/// 座標と同じ名前の ∃ の変数は、束縛の名前（文書 26 の SN3）: ∃y ∈ [0, 1], x < y は x < 1 で、平面の y は何でもよい
#[test]
fn coordinate_names_are_bound() {
    let (n, _) = agrees("x>0∧ @exists(y,0,1) x<y", "", |x, _| x > 0.0 && x < 1.0, |x, _| x.abs() < 0.05 || (x - 1.0).abs() < 0.05);
    assert!(n > 900, "{n}");
}

/// 解けない等式は、分かる誤り
#[test]
fn errors() {
    let e = error_of("x>0∧ @exists(a,0,1) y=sin(ax)", "");
    assert!(e.contains("∃a の中の等式が a について解けません"), "{e}");
    // 端が座標の範囲（文書 26 の SN7）: x > 0 で、∃a ∈ [0, x], y < a は y < x
    let (n, _) = agrees("x>0∧ @exists(a,0,x) y<a", "", |x, y| x > 0.0 && y < x, |x, y| x.abs() < 0.05 || (y - x).abs() < 0.05);
    assert!(n > 900, "{n}");
    // 式の値の位置の ∃ は誤り
    let e = error_of("y=@exists(a,0,1) a", "");
    assert!(e.contains("条件（等式・不等式・集合の条件）の中に書いてください"), "{e}");
}

/// ∃ を含む名前の集合: ∈・関係・座標の無い所属・合成（中間の点の ∃）
#[test]
fn named_sets_with_quantifiers() {
    let defs = "R=⦃(x,y)∣@exists(a,0,1) y<ax⦄";
    let (n, _) = agrees("(x,y)∈R∧x>0", defs, |x, y| x > 0.0 && ex(0.0, 1.0, 1000, |a| y < a * x), |x, y| x.abs() < 0.05 || (y - x).abs() < 0.05);
    assert!(n > 900, "{n}");
    // 座標の無い所属は、成り立つかを説明に出す: ∃a ∈ [0, 1], 1 < 2a は真、3 < 2a は偽
    for (src, truth) in [("(2,1)∈R", "成り立つ（真）"), ("(2,3)∈R", "成り立たない（偽）")] {
        let _d = install(Defs::parse(defs, &Params::new()));
        assert!(compile(src).is_ok(), "{src}");
        assert_eq!(kind_label().as_deref(), Some(truth), "{src}");
    }
    // 合成: ∃q ((x, q) ∈ F ∧ (q, y) ∈ G) は y = x² + 1（代入。範囲は要らない）
    let defs = "F=⦃(x,y)∣y=x^(2)⦄\nG=⦃(x,y)∣y=x+1⦄";
    let _d = install(Defs::parse(defs, &Params::new()));
    let pts: Vec<[f64; 3]> = [-1.5, 0.0, 0.7, 2.0].iter().map(|&x| [x, x * x + 1.0, 0.5]).collect();
    match compile("@exists(q) (x,q)∈F∧(q,y)∈G") {
        Ok(Plot::System { eqs, cuts, .. }) if eqs.len() == 1 && cuts.is_empty() => {
            assert!(eval(&eqs[0], &pts).iter().all(|v| v.abs() < 1e-12));
            assert!(eval(&eqs[0], &[[0.0, 0.0, 0.5]])[0].abs() > 0.5);
        }
        Ok(p) => assert_eq!(p.kind_label(), compile("y=x^(2)+1").map(|p| p.kind_label()).unwrap_or_default()),
        Err(e) => panic!("{e}"),
    }
}

/// 行の先頭の ∃ で、RL0 の道では描けなかったかたまり（a を含む等式 2 本など）は、代入で消す
#[test]
fn line_start_shapes_rl0_could_not_draw() {
    // ∃a ∈ [0, 1], x = a ∧ y² = a は 0 ≤ x ≤ 1 の横向きの放物線 y² = x
    let _d = install(Defs::parse("", &Params::new()));
    for src in ["@exists(a,0,1) x = a ∧ y^2 = a", "@exists(a,0,1) x = a, y^2 = a"] {
        let Ok(Plot::System { eqs, cuts, .. }) = compile(src) else { panic!("{src}") };
        assert_eq!((eqs.len(), cuts.len()), (1, 2), "{src}");
        let on: Vec<[f64; 3]> = [0.2_f64, 0.8].iter().map(|&x| [x, x.sqrt(), 0.5]).collect();
        assert!(eval(&eqs[0], &on).iter().all(|v| v.abs() < 1e-12), "{src}");
    }
    // ∃a ∈ [0, 1], x ≠ a ∧ y > 0 は y > 0（x と違う a は必ずある。文書 31 の LF4）
    let (n, notes) = agrees("@exists(a,0,1) x ≠ a ∧ y > 0", "", |_, y| y > 0.0, |_, y| y.abs() < 0.05);
    assert!(n > 900 && notes.is_empty(), "{n} {notes:?}");
    // a を含まない ≠ は、そのまま残る: ∃a (x ≠ 0 ∧ y < a) は x ≠ 0 かつ y < 1
    let (n, _) = agrees("@exists(a,0,1) x≠0∧y<a", "", |x, y| ex(0.0, 1.0, 1000, |a| x != 0.0 && y < a), |x, y| x.abs() < 0.05 || (y - 1.0).abs() < 0.05);
    assert!(n > 900, "{n}");
}

/// 行の先頭の ∃ の中の、a を含まない不等式との「かつ」は、外へ出して正確に（$\min_a \max(c, h) = \max(c, \min_a h)$。注記なし）
#[test]
fn line_start_free_conjuncts_are_exact() {
    let near = |x: f64, y: f64| (x * x + y * y - 1.0).abs() < 0.1 || y.abs() < 0.05;
    let truth = |x: f64, y: f64| ex(0.0, 1.0, 1000, |a| x * x + y * y <= a && y > 0.0);
    let (n, notes) = agrees("@exists(a,0,1) x^2+y^2≤a∧y>0", "", truth, near);
    assert!(n > 900, "{n}");
    assert!(notes.is_empty(), "{notes:?}");
}
