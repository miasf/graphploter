//! 点の並びへの当てはめと、点から作る図形（文書 25 の FV2）のテスト。中身は `core/src/views/data.rs`、計算の芯のテストは `core/fieldnum/`。
//! 書き方の見本は `core/tests/view_probe.rs`、図を文の並びで書く道具 `Sheet` は `core/tests/common/view.rs`。流すのは
//! `cd core && cargo nextest run --cargo-profile fasttest -E 'binary(view_data)' < /dev/null`
//!
//! 正解は手計算か、別の計算（分数の正規方程式・1 次でない文字 1 つを黄金分割で探す Python）で求めたもの
#[path = "common/view.rs"]
mod view;

use graph_core::equation::Plot;
use graph_core::scene::{Act, Write};
use view::{points, Sheet};

const P: &str = "P=[(0,1),(1,2),(3,2),(4,5)]";

/// 点の並びの定義の行
fn list(name: &str, p: impl IntoIterator<Item = (f64, f64)>) -> String {
    format!("{name}=[{}]", p.into_iter().map(|(x, y)| format!("({x:?},{y:?})")).collect::<Vec<_>>().join(","))
}

/// 2 行目（1）の式の、x ごとの値が `want` と `tol` 以内
fn close(got: &[f64], want: &[f64], tol: f64) {
    assert_eq!(got.len(), want.len());
    assert!(got.iter().zip(want).all(|(g, w)| (g - w).abs() <= tol), "{got:?}\n{want:?}");
}

/// ボタン「決まった値をスライダーにする」の行（名前 → 値）
fn decided(s: &Sheet, k: usize) -> Vec<(String, f64)> {
    let over = s.over(k);
    let Some(Act::AddRows(rows)) = over.actions.first().map(|a| a.what.clone()) else { panic!("ボタンが無い: {over:?}") };
    rows.iter().map(|r| r.split_once('=').map(|(n, v)| (n.to_string(), v.parse().unwrap())).unwrap()).collect()
}

fn is_decided(s: &Sheet, k: usize, want: &[(&str, f64)], tol: f64) {
    let got = decided(s, k);
    assert!(got.len() == want.len() && got.iter().zip(want).all(|(g, w)| g.0 == w.0 && (g.1 - w.1).abs() <= tol), "{got:?}\n{want:?}");
}

/// 図 `rows` の中での、数の式 `text` の値（y = 0x + 式 の行にして読む）
fn number(rows: &[&str], text: &str) -> f64 {
    let row = format!("y=0x+{text}");
    let rows: Vec<&str> = rows.iter().copied().chain([row.as_str()]).collect();
    Sheet::new(&rows).graph(rows.len() - 1, &[1.0])[0]
}

/// k 行目の曲線の、媒介変数 `ts` での成分
fn curve(s: &Sheet, k: usize, c: usize, ts: &[f64]) -> Vec<f64> {
    let Plot::Curve { sets, vars } = s.read(k).unwrap().plot else { panic!("曲線でない") };
    assert_eq!((sets.len(), vars.len()), (1, 1));
    let mut out = vec![0.0; ts.len()];
    sets[0][c].eval_batch_real(&[ts], &mut out);
    out
}

// ---------------------------------------------------------------------------
// 当てはめ
// ---------------------------------------------------------------------------

#[test]
fn a_line_through_its_points_is_exact() {
    let p = list("P", [-2.0, 0.0, 1.0, 3.5, 7.0].map(|x| (x, 2.0 * x + 1.0)));
    let s = Sheet::new(&[&p, "f(x)= {fit} (P,ax+b)"]);
    is_decided(&s, 1, &[("a", 2.0), ("b", 1.0)], 1e-12);
    close(&s.graph(1, &[-10.0, 0.3, 100.0]), &[-19.0, 1.6, 201.0], 1e-11);
    let over = s.over(1);
    assert_eq!(over.notes, ["a = 2、b = 1", "ずれ: どの点も式の上にあります"]);
    // 決める文字は「決めていない名前」の誤りにならず、使ったスライダーにも数えない
    let look = s.read(1).unwrap();
    assert_eq!((look.def.as_deref(), look.used_params.len()), (Some("f"), 0));
    assert!(look.used.contains(&"P".to_string()));
    assert_eq!(look.kind, "f の定義（y = f(x)）");
}

/// 平均は x = 2・y = 2.5。a = 8/10、b = 0.9。ずれは 0.1, 0.3, −1.3, 0.9、2 乗の和 2.6、R² = 1 − 2.6/9
#[test]
fn a_line_near_its_points_shows_the_distances() {
    let s = Sheet::new(&[P, "f(x)= {fit} (P,ax+b)"]);
    is_decided(&s, 1, &[("a", 0.8), ("b", 0.9)], 1e-12);
    let over = s.over(1);
    assert!(over.notes[1].contains("0.8062") && over.notes[1].contains("1.3（(3, 2)）") && over.notes[1].contains("R² = 0.7111"), "{:?}", over.notes);
    // 点から式まで、縦に
    let line = points(&over.lines[0]);
    assert_eq!(line.len(), 12);
    for (q, (x, y)) in line.chunks(3).zip([(0.0, 1.0), (1.0, 2.0), (3.0, 2.0), (4.0, 5.0)]) {
        assert_eq!(q[0], [x, y, 0.0]);
        assert!(q[1][0] == x && (q[1][1] - (0.8 * x + 0.9)).abs() < 1e-12 && q[2][0].is_nan());
    }
    assert_eq!(points(&over.points[0]), [[0.0, 1.0, 0.0], [1.0, 2.0, 0.0], [3.0, 2.0, 0.0], [4.0, 5.0, 0.0]]);
    assert_eq!(Sheet::new(&[P, "g(x)= {spline} (P)"]).over(1).points[0].len(), 4);
    assert!(s.clone().set("points", false).over(1).points.is_empty());
    close(&over.graphs[0].series[0].ys, &[0.1, 0.3, -1.3, 0.9], 1e-12);
    // ⚙ で消せる
    let off = s.clone().set("residual", false).set("graph", false).over(1);
    assert!(off.lines.is_empty() && off.graphs.is_empty() && !off.notes.is_empty());
    // y = …・引数の無い定義でも同じ
    close(&Sheet::new(&[P, "y= {fit} (P,ax+b)"]).graph(1, &[0.0, 5.0]), &[0.9, 4.9], 1e-12);
    assert_eq!(Sheet::new(&[P, "y= {fit} (P,ax+b)"]).over(1).lines.len(), 1);
}

#[test]
fn the_result_is_a_function() {
    let rows = [P, "f(x)= {fit} (P,ax+b)", "h= {fit} (P,ax+b)"];
    for (text, want) in [("f(3)", 3.3), ("f'(1)", 0.8), ("@int(x,0,2)(f(x))", 3.4), ("h(3)", 3.3), (" {fit} (P,ax+b)(3)", 3.3), (" {fit} (P,ax+b)(3)^(2)", 10.89)] {
        assert!((number(&rows, text) - want).abs() < 1e-9, "{text}: {}", number(&rows, text));
    }
    let s = Sheet::new(&[P, "f(x)= {fit} (P,ax+b)", "h= {fit} (P,ax+b)", "y=h(x)-f(x)"]);
    close(&s.graph(3, &[-3.0, 2.0]), &[0.0, 0.0], 1e-12);
    s.read(2).unwrap();
}

#[test]
fn growth_with_a_constant_is_found_to_six_digits() {
    let p = list("P", (0..20).map(|k| 0.25 * k as f64).map(|x| (x, 3.0 * (-0.7 * x).exp() + 1.5)));
    let s = Sheet::new(&[&p, "f(x)= {fit} (P,ae^(bx)+c)"]);
    is_decided(&s, 1, &[("a", 3.0), ("b", -0.7), ("c", 1.5)], 1e-6);
    assert_eq!(s.over(1).notes.len(), 2, "{:?}", s.over(1).notes);
}

/// 1 次でない式。点に誤差があるときの正解は、別の計算（1 次でない文字 1 つを黄金分割で、残りを正規方程式で）
#[test]
fn curved_models_match_another_calculation() {
    let s = Sheet::new(&[P, "f(x)= {fit} (P,ax^(n))", "g(x)=pe^(q x)", "k(x)= {fit} (P,g(x))", "m(x)= {fit} (P,g)"]);
    is_decided(&s, 1, &[("a", 1.3302567), ("n", 0.8271933)], 1e-5);
    is_decided(&s, 3, &[("p", 0.8857234), ("q", 0.4086544)], 1e-5);
    is_decided(&s, 4, &[("p", 0.8857234), ("q", 0.4086544)], 1e-5);
    assert!(s.over(1).notes[2].contains("ほかにもっと良い値"));
    // ばねの揺れ（サンプル）。位相・符号の書き方は 1 つに決まる
    let ys = [1.9, 2.6, 2.0, 0.4, -0.8, -0.7, 0.6, 2.1, 2.6, 1.7, 0.1, -0.9, -0.5];
    let p = list("P", ys.iter().enumerate().map(|(k, y)| (0.5 * k as f64, *y)));
    let s = Sheet::new(&[&p, "f(x)= {fit} (P,A sin ( {omega} x+ phi )+c)"]);
    is_decided(&s, 1, &[("A", 1.7822896), (r"\omega", 1.8472429), (r"\phi", 0.6140263), ("c", 0.8430530)], 1e-5);
}

#[test]
fn columns_far_from_zero_keep_their_digits() {
    // 年の 2 次式 3(x − 2000)² − 5(x − 2000) + 7
    let p = list("P", (0..21).map(f64::from).map(|k| (2000.0 + k, 3.0 * k * k - 5.0 * k + 7.0)));
    let s = Sheet::new(&[&p, "f(x)= {fit} (P,ax^(2)+bx+c)"]);
    close(&s.graph(1, &[2000.0, 2010.0, 2021.0]), &[7.0, 257.0, 1225.0], 1e-6);
}

#[test]
fn sliders_are_kept_and_the_rest_is_decided() {
    // a = 2 に止めると b = 平均(y − 2x) = 2.5 − 4
    let s = Sheet::new(&[P, "f(x)= {fit} (P,ax+b)"]).param("a", 2.0);
    is_decided(&s, 1, &[("b", -1.5)], 1e-12);
    assert_eq!(s.read(1).unwrap().used_params, ["a"]);
    // 全部がスライダーなら、その値での曲線とずれだけ
    let s = s.param("b", 1.0);
    close(&s.graph(1, &[3.0]), &[7.0], 1e-12);
    assert!(s.over(1).notes[0].contains("決める文字はありません") && s.over(1).actions.is_empty());
    // 点の中のスライダー: 値を変えると、当てはめも、使ったスライダーも変わる（(1, c) の c）
    let q = "P=[(0,1),(1,c),(3,2),(4,5)]";
    for (c, a, b) in [(2.0, 0.8, 0.9), (3.0, 0.7, 1.35)] {
        for k in [1, 2] {
            let s = Sheet::new(&[q, "f(x)= {fit} (P,ax+b)", "y=f(x)"]).param("c", c);
            close(&s.graph(k, &[0.0, 1.0]), &[b, a + b], 1e-12);
            assert_eq!(s.read(k).unwrap().used_params, ["c"], "{k} 行目");
        }
    }
    // 1 次でない式の、覚えた答えの鍵にもスライダーが入る
    let grown = |c: f64| Sheet::new(&["P=[(0,1),(1,c),(2,9)]", "f(x)= {fit} (P,ae^(bx)+d)"]).param("c", c).param("d", 0.0).graph(1, &[1.0])[0];
    let (three, two) = (grown(3.0), grown(2.0));
    assert!((three - 3.0).abs() < 1e-6 && (two - 3.0).abs() > 0.1 && grown(3.0) == three, "{three} {two}");
}

/// 定義を変えれば、答えも変わる（覚えた結果の鍵に、展開した式が入っている）
#[test]
fn a_changed_definition_is_not_answered_from_memory() {
    let at_one = |g: &str| Sheet::new(&["P=[(0,1),(1,2),(2,5)]", g, "f(x)= {fit} (P,g(x))"]).graph(2, &[1.0])[0];
    let first = at_one("g(x)=ae^(bx)");
    let other = at_one("g(x)=a(x+1)^(b)");
    assert!((first - other).abs() > 1e-3 && at_one("g(x)=ae^(bx)") == first);
}

/// z = 2x − 3y + 0.5
#[test]
fn a_plane_is_fitted_to_points_in_space() {
    let p: Vec<String> = (0..4).flat_map(|x| (0..3).map(move |y| format!("({x},{y},{:?})", 2.0 * f64::from(x) - 3.0 * f64::from(y) + 0.5))).collect();
    let p = format!("P=[{}]", p.join(","));
    let s = Sheet::new(&[&p, "f(x,y)= {fit} (P,ax+by+c)"]).solid();
    is_decided(&s, 1, &[("a", 2.0), ("b", -3.0), ("c", 0.5)], 1e-12);
    assert!((number(&[&p, "f(x,y)= {fit} (P,ax+by+c)"], "f(5,7)") + 10.5).abs() < 1e-11);
    // 別の計算と: サンプルの平面
    let q = "P=[(0,0,1),(3,0,2.5),(0,3,-1),(3,3,1.5),(-3,1,-1.5),(1,-3,3),(-2,-2,1)]";
    let s = Sheet::new(&[q, "g(x,y)= {fit} (P,ax+by+c)", "z= {fit} (P,ax+by+c)"]).solid();
    is_decided(&s, 1, &[("a", 0.6067924528), ("b", -0.5332075472), ("c", 0.9075471698)], 1e-9);
    let line = points(&s.over(1).lines[0]);
    assert!(line[0] == [0.0, 0.0, 1.0] && (line[1][2] - 0.9075471698).abs() < 1e-9);
    assert_eq!(s.over(2).lines.len(), 1);
    assert!(s.set("residual", "false").over(1).lines.is_empty());
}

// ---------------------------------------------------------------------------
// 補間・ベジエ
// ---------------------------------------------------------------------------

/// 11 個の等間隔の点を通る 10 次の式。係数は `web/src/lib/samples/numerics.ts` のルンゲの例（手で求めたもの）
#[test]
fn the_polynomial_through_eleven_points_matches_its_coefficients() {
    let p = list("P", (0..11).map(|k| -1.0 + 0.2 * f64::from(k)).map(|x| (x, 1.0 / (1.0 + 25.0 * x * x))));
    let xs: Vec<f64> = (0..=100).map(|k| -1.0 + 0.02 * f64::from(k)).collect();
    let want: Vec<f64> = xs.iter().map(|x| x * x).map(|q| 1.0 + q * (-29800.0 + q * (218100.0 + q * (-674375.0 + q * (875000.0 - 390625.0 * q)))) / 1768.0).collect();
    for row in ["p(x)= {interp} (P)", "y= {interp} (P)", "y= {interp} (P)(x)", "y= {interp} (P,x)"] {
        close(&Sheet::new(&[&p, row]).graph(1, &xs), &want, 1e-8);
    }
    assert!(Sheet::new(&[&p, "p(x)= {interp} (P)"]).over(1).notes[0].contains("10 次以下"));
}

#[test]
fn interpolation_goes_through_the_points_and_is_a_function() {
    let s = Sheet::new(&["P=[(3,2),(0,1),(4,5),(1,2)]", "p(x)= {interp} (P)"]);
    // ニュートンの差分商: 1 + x − x(x−1)/3 + x(x−1)(x−3)/3
    let want = |x: f64| 1.0 + x - x * (x - 1.0) / 3.0 + x * (x - 1.0) * (x - 3.0) / 3.0;
    let xs = [0.0, 1.0, 3.0, 4.0, -1.0, 2.5, 6.0];
    close(&s.graph(1, &xs), &xs.map(want), 1e-12);
    // p′(0) = 1 + 1/3 + 1、∫₀¹ p
    let rows = ["P=[(3,2),(0,1),(4,5),(1,2)]", "p(x)= {interp} (P)", "h= {interp} (P)"];
    assert!((number(&rows, "p'(0)") - 7.0 / 3.0).abs() < 1e-12);
    let area = 1.0 + 0.5 - (1.0 / 3.0 - 0.5) / 3.0 + (0.25 - 4.0 / 3.0 + 1.5) / 3.0;
    assert!((number(&rows, "@int(x,0,1)(p(x))") - area).abs() < 1e-12);
    for text in ["h(2.5)", " {interp} (P)(2.5)", " {interp} (P,2.5)"] {
        assert!((number(&rows, text) - want(2.5)).abs() < 1e-12, "{text}");
    }
    // 後ろの括弧は積でなく引数。その後のべきは、値のべき
    assert!((number(&rows, " {interp} (P)(2.5)^(2)") - want(2.5).powi(2)).abs() < 1e-12);
    // 点 1 つ・同じ点が重なっても
    close(&Sheet::new(&["P=[(3,2),(3,2)]", "p(x)= {interp} (P)"]).graph(1, &[7.0]), &[2.0], 0.0);
}

/// 等間隔の点が多いと、丸めの誤差の見積もりを出す。見積もりは、点の値を最後の桁だけ変えたときの動きより小さくない
#[test]
fn the_error_of_a_high_degree_is_told() {
    let runge = |n: i32| list("P", (0..n).map(|k| -1.0 + 2.0 * f64::from(k) / f64::from(n - 1)).map(|x| (x, 1.0 / (1.0 + 25.0 * x * x))));
    let note = |n: i32| Sheet::new(&[&runge(n), "p(x)= {interp} (P)"]).over(1).notes;
    assert_eq!(note(11).len(), 1);
    assert!(note(61).len() == 2 && note(61)[1].contains("丸めの誤差") && note(61)[1].contains("spline"), "{:?}", note(61));
    // 60 個のチェビシェフ点なら、誤差は出ない
    let p = list("P", (0..60).map(|k| ((2 * k + 1) as f64 * std::f64::consts::PI / 120.0).cos()).map(|x| (x, x.exp())));
    let s = Sheet::new(&[&p, "p(x)= {interp} (P)"]);
    close(&s.graph(1, &[-0.95, 0.123, 0.99]), &[-0.95f64, 0.123, 0.99].map(f64::exp), 1e-13);
    // 点から離れると、大きい項の打ち消しで桁が無くなる: 黙って違う曲線を描かず、値なしにして知らせる
    let notes = s.over(1).notes;
    assert!(notes.len() == 2 && notes[1].contains("x < −1.") && notes[1].contains("x > 1.") && notes[1].contains("描きません"), "{notes:?}");
    assert!(s.graph(1, &[-3.0, 3.0]).iter().all(|v| v.is_nan()));
}

/// 分数の計算: 2 階の微分は 0, −9/4, 15/4, 0。値は −3/8（左の外は直線）・105/64・13/8・209/64・69/8（右の外は直線）、∫₀⁴ = 135/16
#[test]
fn the_spline_matches_the_fractions() {
    let s = Sheet::new(&["P=[(4,5),(1,2),(3,2),(0,1)]", "g(x)= {spline} (P)", "y= {spline} (P)", "y=g'(x)", "y=g''(x)"]);
    let xs = [-1.0, 0.0, 0.5, 1.0, 2.0, 3.0, 3.5, 4.0, 5.0];
    let want = [-0.375, 1.0, 105.0 / 64.0, 2.0, 1.625, 2.0, 209.0 / 64.0, 5.0, 8.625];
    close(&s.graph(1, &xs), &want, 1e-12);
    close(&s.graph(2, &xs), &want, 1e-12);
    // つなぎ目の両側で、傾きも曲がりもそろう
    for k in [3, 4] {
        for x in [0.0, 1.0, 3.0, 4.0] {
            let v = s.graph(k, &[x - 1e-9, x + 1e-9]);
            assert!((v[0] - v[1]).abs() < 1e-7, "{k} 行目 x = {x}: {v:?}");
        }
    }
    close(&s.graph(4, &[0.5, 1.0 + 1e-12, 2.0, -3.0]), &[-1.125, -2.25, 0.75, 0.0], 1e-9);
    let rows = ["P=[(4,5),(1,2),(3,2),(0,1)]", "g(x)= {spline} (P)", "h= {spline} (P)"];
    assert!((number(&rows, "@int(x,0,4)(g(x))") - 135.0 / 16.0).abs() < 1e-6, "{}", number(&rows, "@int(x,0,4)(g(x))"));
    assert!((number(&rows, "g'(1)") - 0.25).abs() < 1e-12);
    assert!((number(&rows, "h(2)") - 1.625).abs() < 1e-12);
}

/// 制御点 (0,0), (1,2), (3,0): B(t) = (2t(1−t) + 3t², 4t(1−t))
#[test]
fn the_bezier_curve_matches_its_formula() {
    let s = Sheet::new(&["P=[(0,0),(1,2),(3,0)]", "B(t)= {bezier} (P)", " {bezier} (P)", "C= {bezier} (P)"]);
    let ts = [0.0, 0.25, 0.5, 1.0];
    for (c, want) in [ts.map(|t| 2.0 * t * (1.0 - t) + 3.0 * t * t), ts.map(|t| 4.0 * t * (1.0 - t))].iter().enumerate() {
        for k in 1..=3 {
            close(&curve(&s, k, c, &ts), want, 1e-15);
        }
    }
    // 0 ≤ t ≤ 1 だけを描き、制御点を結ぶ線を重ねる
    let mesh = s.mesh(1);
    let xs: Vec<f32> = mesh.positions().chunks(3).map(|p| p[0]).filter(|x| x.is_finite()).collect();
    assert!(xs.iter().all(|x| (-0.1..=3.1).contains(x)) && !xs.is_empty(), "{xs:?}");
    assert_eq!(points(&s.over(1).lines[0]), [[0.0, 0.0, 0.0], [1.0, 2.0, 0.0], [3.0, 0.0, 0.0]]);
    assert!(s.clone().set("polygon", false).over(1).lines.is_empty());
    let rows = ["P=[(0,0),(1,2),(3,0)]", "B(t)= {bezier} (P)", "C= {bezier} (P)"];
    assert!((number(&rows, "abs(B(0.5))") - (1.25f64 * 1.25 + 1.0).sqrt()).abs() < 1e-14);
    assert!((number(&rows, "abs(C(0.5))") - (1.25f64 * 1.25 + 1.0).sqrt()).abs() < 1e-14);
}

/// 制御点が多くて二項係数が倍精度に収まらなくても、直線の上の等間隔の点なら直線
#[test]
fn a_bezier_curve_with_many_points_stays_finite() {
    let n = 1500;
    let p = list("P", (0..=n).map(|k| f64::from(k) / f64::from(n)).map(|x| (x, 2.0 * x)));
    let s = Sheet::new(&[&p, "B(t)= {bezier} (P)"]);
    let ts = [0.0, 0.1, 0.5, 0.77, 1.0];
    close(&curve(&s, 1, 0, &ts), &ts, 1e-10);
}

// ---------------------------------------------------------------------------
// 点・数の並び
// ---------------------------------------------------------------------------

#[test]
fn a_list_of_numbers_can_be_named() {
    let rows = ["L=[1,2,4]", "M=[1,3,…,9]", "K=[c,2c]"];
    let s = Sheet::new(&rows).param("c", 5.0);
    assert_eq!(s.kind(0), "L の定義（数の並び（3 個））");
    assert_eq!(s.kind(1), "M の定義（数の並び（5 個））");
    assert_eq!(s.read(2).unwrap().used_params, ["c"]);
    for (text, want) in [("L_1", 1.0), ("L_3", 4.0), ("L_(2)", 2.0), ("M_4", 7.0), ("@sum(k,1,3) L_(k)", 7.0), ("L_(L_2+1)", 4.0)] {
        assert_eq!(number(&rows[..2], text), want, "{text}");
    }
    for (row, want) in [("y=L_4", "3 個の並びなので、4 番目は"), ("y=L_0", "0 番目は"), ("y=L_(1.5)", "整数")] {
        let e = Sheet::new(&["L=[1,2,4]", row]).error(1);
        assert!(e.contains(want), "{row}: {e}");
    }
    // 式の中では、その場に書いた並びと同じ（曲線 3 本）
    let look = |rows: &[&str]| Sheet::new(rows).kind(rows.len() - 1);
    assert_eq!(look(&["L=[1,2,4]", "y=L x"]), look(&["y=[1,2,4]x"]));
}

/// 今までの並びの行の読み方は変わらない
#[test]
fn other_rows_with_lists_are_read_as_before() {
    // 点の並びは、今までどおり点を描く定義
    assert_eq!(Sheet::new(&[P]).kind(0), "P の定義");
    assert_eq!(Sheet::new(&[P, "P"]).kind(1), "点 × 4");
    assert_eq!(Sheet::new(&["y=[1,2,3]x"]).kind(0), "y = f(x, z) × 3");
    // 同じ名前のスライダーがあれば、名前はスライダーのまま（数の並びの定義にしない）
    assert!(Sheet::new(&["y=a x", "a=[1,2,3]"]).param("a", 2.0).graph(0, &[3.0]) == [6.0]);
    // 波括弧の並びはベクトルのまま、極座標の r・座標を使う並びは定義にしない
    assert_eq!(Sheet::new(&["S=⦃1,2,3⦄"]).kind(0), "S の定義（ベクトル）");
    for row in ["r=[1,2,3]", "x=[1,2,3]", "A=[x,2x]"] {
        let kind = Sheet::new(&[row]).read(0).map(|l| l.kind).unwrap_or_else(|e| e);
        assert!(!kind.contains("数の並び"), "{row}: {kind}");
    }
}

#[test]
fn points_can_be_written_in_other_ways() {
    // 数の並びは番号が横。(1,2),(2,4),(3,6)
    is_decided(&Sheet::new(&["L=[2,4,6]", "f(x)= {fit} (L,ax+b)"]), 1, &[("a", 2.0), ("b", 0.0)], 1e-12);
    // 点の名前の並び・直に書いた並び・波括弧
    for p in [" [A,B,C]", " [(0,1),(1,3),(2,5)]"] {
        is_decided(&Sheet::new(&["A=(0,1)", "B=(1,3)", "C=(2,5)", &format!("f(x)= {{fit}} ({p},ax+b)")]), 3, &[("a", 2.0), ("b", 1.0)], 1e-12);
    }
    is_decided(&Sheet::new(&["P=⦃(0,1),(1,3),(2,5)⦄", "f(x)= {fit} (P,ax+b)"]), 1, &[("a", 2.0), ("b", 1.0)], 1e-12);
    // 点が 1 つだけの並びは、画面の変換からガウス記号の形で届く
    let one = ["P= @gauss((3,2))", "p(x)= {interp} (P)", "f(x)= {fit} (P,ax)", "g(x)= {spline} (P)"];
    let s = Sheet::new(&one);
    assert!(s.kind(0).starts_with("P の定義"), "{}", s.kind(0));
    close(&s.graph(1, &[7.0]), &[2.0], 0.0);
    is_decided(&s, 2, &[("a", 2.0 / 3.0)], 1e-11);
    assert!(s.error(3).contains("違う点が 2 つ以上"));
    // 点の並びの 1 つの点
    assert_eq!(Sheet::new(&[P, "P_1"]).kind(1), "点");
}

/// つかめる点は、行の中の数か、スライダーに書き戻す
#[test]
fn points_can_be_grabbed() {
    let s = Sheet::new(&["P=[(0,-1.5),(c,2),(c+1,3),(2c,c^2)]", "f(x)= {fit} ([(0,1),(2,4)],ax+b)"]).param("c", 0.5);
    let h = s.over(0).handles;
    assert_eq!(h.iter().map(|h| h.at).collect::<Vec<_>>(), [[0.0, -1.5, 0.0], [0.5, 2.0, 0.0], [1.5, 3.0, 0.0]]);
    assert_eq!(h[0].write, [Write::Number(0), Write::Number(1), Write::None]);
    assert_eq!(h[1].write, [Write::Param("c".into()), Write::Number(2), Write::None]);
    // 式で書いた成分は動かない
    assert_eq!(h[2].write, [Write::None, Write::Number(4), Write::None]);
    let h = s.over(1).handles;
    assert_eq!((h.len(), h[1].at, h[1].write.clone()), (2, [2.0, 4.0, 0.0], [Write::Number(2), Write::Number(3), Write::None]));
}

// ---------------------------------------------------------------------------
// 誤り
// ---------------------------------------------------------------------------

#[test]
fn mistakes_are_explained() {
    let cases: &[(&[&str], &str)] = &[
        (&["f(x)= {fit} (Q,ax+b)"], "点の並び Q がありません（Q = [(0, 1)"),
        (&["P=x^2", "f(x)= {fit} (P,ax+b)"], "点の並び"),
        (&["g(x)=x^2", "f(x)= {fit} (g,ax+b)"], "g は点の並びではありません"),
        (&[P, "f(x)= {fit} (P)"], "fit(P, ax + b) の形"),
        (&[P, "f(x)= {spline} (P,1,2)"], "spline(P) の形"),
        (&["P=[(1,2)]", "f(x)= {fit} (P,ax+b)"], "点が足りません: a, b の 2 個を決めるには、x の違う点が 2 つ以上要ります（P には 1 つ）"),
        (&["P=[(1,2),(1,3)]", "f(x)= {fit} (P,ax+b)"], "x の違う点が 2 つ以上"),
        (&[P, "f(x)= {fit} (P,(a+b)x)"], "a, b が 1 通りに決まりません"),
        (&["P=[(1,2)]", "f(x)= {spline} (P)"], "違う点が 2 つ以上"),
        (&["P=[(1,2)]", "f(t)= {bezier} (P)"], "制御点が 2 つ以上"),
        (&["P=[(1,2),(1,3),(2,5)]", "f(x)= {interp} (P)"], "x = 1 の点が 2 つあり、値が 2 と 3 で違います"),
        (&["P=[(1,2),(1,3),(2,5)]", "f(x)= {spline} (P)"], "x = 1 の点が 2 つあり"),
        (&["P=[(0,1),(1,2,3)]", "f(x)= {fit} (P,ax+b)"], "成分の数がそろっていません（1 番目は 2 個、2 番目は 3 個）"),
        (&["P=[(0,1,2),(1,2,3)]", "f(x)= {spline} (P)"], "2 成分にしてください"),
        (&["P=[(0,1),2]", "f(x)= {spline} (P)"], "点と数が混ざっています"),
        (&["P=[(0,1),(c,2)]", "f(x)= {spline} (P)"], "変数 'c' はここでは使えません（P の 2 番目の点"),
        (&["P=[(0,1),(y,2)]", "f(x)= {spline} (P)"], "座標の文字 y は使えません"),
        (&["P=[(0,1),(1/0,2)]", "f(x)= {spline} (P)"], "2 番目の点の値がありません"),
        (&[P, "f(x)= {fit} (P,ay+b)"], "文字にそろえて"),
        (&[P, "f(x)= {fit} (P,ax+by)"], "y は使えません"),
        (&[P, "f(x)= {fit} (P,a ln (x)+b)"], "P の 1 番目の点（(0, 1)）で、当てはめる式の値がありません"),
        (&[P, "f(x)= {fit} (P,(a,b))"], "値が 1 つの数"),
        (&[P, "f(x)= {fit} (P,@sum(k,1,n) x^(k))"], "値が決まる前の n"),
    ];
    for (rows, want) in cases {
        let e = Sheet::new(rows).error(rows.len() - 1);
        assert!(e.contains(want), "{rows:?}: {e}");
        assert!(!e.contains('#') && !e.contains("準備中") && !e.contains("内部"), "{rows:?}: {e}");
        // 決める文字 a, b は、スライダーを足す提案（「変数 'a' は…」）にならない
        assert!(!e.contains("変数 'a'") && !e.contains("変数 'b'"), "{rows:?}: {e}");
    }
}

/// 利用者の同じ名前の関数が勝つ
#[test]
fn a_function_of_the_same_name_wins() {
    let s = Sheet::new(&[" {fit} (x)=x^(2)", "y= {fit} (3)+x", " {spline} (x)=2x", "y= {spline} (x)"]);
    close(&s.graph(1, &[1.0]), &[10.0], 0.0);
    close(&s.graph(3, &[1.5]), &[3.0], 0.0);
}

// ---------------------------------------------------------------------------
// 点が多いとき・時間の区切り
// ---------------------------------------------------------------------------

#[test]
fn many_points_are_all_used() {
    // 2,000 個: 当てはめは厳密に、スプラインは点を通る
    let p = list("P", (0..2000).map(|k| f64::from(k) * 0.01).map(|x| (x, x.sin())));
    let s = Sheet::new(&[&p, "f(x)= {fit} (P,a sin (x)+b)", "g(x)= {spline} (P)"]);
    is_decided(&s, 1, &[("a", 1.0), ("b", 0.0)], 1e-12);
    // （両端は 2 階の微分を 0 にするので、端の近くだけ少しずれる）
    let xs = [0.013, 7.777, 15.503];
    close(&s.graph(2, &xs), &xs.map(f64::sin), 1e-7);
}

/// 1 回の頼みの時間が来たら、途中の答えと「どこまで」を返し、続きの頼みで最後まで進む。
/// 持ち時間は前の段（点を読む・式の展開）にかかった時間より短くならない（timing::job）ので、当てはめが前の段よりずっと長い式で確かめる
#[test]
fn a_long_fit_goes_on_in_slices() {
    let p = list("P", (0..300).map(|k| f64::from(k) * 0.1).map(|x| (x, 2.5 * (1.7 * x + 0.6).sin() + 1.2 * (0.45 * x).cos() + 0.4 + 0.01 * (37.0 * x).sin())));
    let s = Sheet::new(&[&p, "f(x)= {fit} (P,A sin (bx+c)+D cos (kx)+d)"]);
    let whole = decided(&s, 1);
    graph_core::timing::set_work_slice(1.0);
    // 機械が混んでいると、前の段にかかった時間の分だけ持ち時間が延びて、1 回で終わることがある（timing::job）。そのときは初めから
    for _ in 0..20 {
        graph_core::timing::forget_all();
        if fit_in_slices(&s, &whole) {
            graph_core::timing::set_work_slice(f64::NAN);
            return;
        }
    }
    panic!("いつも 1 回で終わった");
}

/// 頼みをくり返して最後まで。答えと知らせを確かめる（1 回で終わったなら false）
fn fit_in_slices(s: &Sheet, whole: &[(String, f64)]) -> bool {
    let mut told = Vec::new();
    for _ in 0..5000 {
        let _slice = graph_core::timing::begin_slice();
        let now = decided(s, 1);
        let rest = graph_core::timing::take_unfinished();
        if rest.is_empty() {
            assert_eq!(now, whole);
            if told.is_empty() {
                return false;
            }
            assert!(told.first().is_some_and(|t: &String| t.contains("当てはめ") && t.contains("通りまで")), "{told:?}");
            return true;
        }
        told.push(rest);
    }
    panic!("終わらない: {:?}", told.last());
}
