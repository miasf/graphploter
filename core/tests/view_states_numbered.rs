//! 番号の付いた連立の微分方程式（`core/src/views/states/numbered.rs`）のテスト。
//! 行の文は `latexToText` の出力。正解は手計算の閉じた形か、ここに書いた別の計算で出す
#[path = "common/view.rs"]
mod view;

use graph_core::scene::Scene;
use view::Sheet;

fn notes(s: &Scene) -> String {
    s.notes.join(" / ")
}

/// 線の層 `l` を切れ目で分けた、成分ごとの（t, 値）
fn curves(s: &Scene, l: usize) -> Vec<Vec<[f64; 2]>> {
    let mut out = vec![Vec::new()];
    for p in s.lines[l].points.chunks_exact(3) {
        if p[0].is_nan() {
            out.push(Vec::new());
        } else {
            out.last_mut().unwrap().push([p[0], p[1]]);
        }
    }
    out.retain(|c| !c.is_empty());
    out
}

#[track_caller]
fn follows(c: &[[f64; 2]], want: impl Fn(f64) -> f64, tol: f64) {
    assert!(c.len() > 20, "{} 点", c.len());
    for [t, v] in c {
        assert!((v - want(*t)).abs() <= tol, "t = {t}: {v} と {}", want(*t));
    }
}

/// 数の行の値
fn number_with(rows: &[&str], k: usize, params: &[(&str, f64)]) -> f64 {
    let params: graph_core::eval::Params = params.iter().map(|(n, v)| (n.to_string(), num_complex::Complex64::new(*v, 0.0))).collect();
    let mut own = [rows[k].to_string()];
    let _defs = graph_core::generic::install(&rows.join("\n"), &mut own, &params).unwrap_or_else(|e| panic!("{e}"));
    graph_core::equation::eval_constant_with(&own[0], &params).unwrap_or_else(|e| panic!("{}: {e}", rows[k])).0
}

// ---- 1. それぞれが自分だけで決まる式 ----

#[test]
fn each_component_decays_at_its_own_rate() {
    // 3 つの書き方（x_i′・x_i′(t)・dx_i/dt）と、範囲の書き方
    for rows in [
        ["x_(i)'=-i x_(i)", "x_(i)(0)=1, i=[1,…],n"],
        ["x_(i)'(t)=-ix_(i)(t)", "x_(i)(0)=1, i=[1,2,…],n"],
        ["@diff(t) x_(i) =-ix_(i)", "x_(i)(0)=1,1<=i<=n"],
        ["@diff(t) x_(i)(t) =-ix_(i)(t)", "x_(i)(0)=1, (i∈ℤ)∧(1<=i<=n)"],
        ["x_(i)'=-i x_(i), i=[1,…],n", "x_(i)(0)=1"],
    ] {
        let s = Sheet::new(&rows).param("n", 4.0).scene(0);
        let c = curves(&s, 0);
        assert_eq!(c.len(), 4, "{rows:?}");
        for (k, c) in c.iter().enumerate() {
            let rate = (k + 1) as f64;
            follows(c, |t| (-rate * t).exp(), 1e-9);
        }
        // 色は番号
        assert_eq!(s.lines[0].range, Some((1.0, 4.0)));
        assert!(s.kind.contains("x₁ 〜 x₄"), "{}", s.kind);
        assert!(notes(&s).contains("誤差の目安"), "{}", notes(&s));
    }
}

#[test]
fn names_letters_and_numbers_may_change() {
    // 別の名前・番号の文字・範囲の始まり・時間の範囲・同じ行に全部
    let s = Sheet::new(&["{theta}_(k)'=-{theta}_(k)/(k+1), {theta}_(k)(0)=k, k=[2,…],m, 0<=t<=5"]).param("m", 6.0).scene(0);
    let c = curves(&s, 0);
    assert_eq!(c.len(), 5);
    follows(&c[0], |t| 2.0 * (-t / 3.0).exp(), 1e-9);
    follows(&c[4], |t| 6.0 * (-t / 7.0).exp(), 1e-9);
    assert_eq!(c[0].last().unwrap()[0], 5.0);
    // 番号と同じ名前のスライダーがあっても、範囲が書いてあれば番号
    let s = Sheet::new(&["y_(j)'=a-jy_(j), y_(j)(0)=0, j=[1,…,3]", "y_(j)(0)=0"]).param("j", 9.0).param("a", 2.0);
    assert!(s.read(0).is_ok(), "{:?}", s.read(0).err());
    let c = curves(&Sheet::new(&["y_(j)'=a-jy_(j), y_(j)(0)=0, 1<=j<=3"]).param("j", 9.0).param("a", 2.0).scene(0), 0);
    follows(&c[2], |t| 2.0 / 3.0 * (1.0 - (-3.0 * t).exp()), 1e-9);
}

// ---- 2. 端のつながった連立 ----

const RING: [&str; 3] = ["x_(i)'=x_(i+1)-x_(i-1), i=[1,…],n", "x_0=x_(n), x_(n+1)=x_1", "x(0)=e_1"];

#[test]
fn a_ring_keeps_its_sums() {
    let s = Sheet::new(&RING).param("n", 5.0).scene(0);
    let c = curves(&s, 0);
    assert_eq!(c.len(), 5);
    for j in 0..c[0].len() {
        let sum: f64 = c.iter().map(|c| c[j][1]).sum();
        let square: f64 = c.iter().map(|c| c[j][1] * c[j][1]).sum();
        assert!((sum - 1.0).abs() < 1e-9 && (square - 1.0).abs() < 1e-9, "{sum} {square}");
    }
    // 別の計算: 離散フーリエ変換で x_k(t) = (1/5) Σ_m cos(2π m (k−1)/5 + 2 t sin(2π m/5))
    let tau = std::f64::consts::TAU;
    for (k, c) in c.iter().enumerate() {
        follows(c, |t| (0..5).map(|m| (tau * (m * k) as f64 / 5.0 + 2.0 * t * (tau * m as f64 / 5.0).sin()).cos()).sum::<f64>() / 5.0, 1e-8);
    }
    let n = notes(&s);
    assert!(n.contains("Σ x_i は 1 のまま変わりません（ずれは ") && n.contains("Σ x_i² は 1 のまま変わりません（ずれは "), "{n}");
    // 足す式にすると変わるので、言わない
    let s = Sheet::new(&["x_(i)'=x_(i+1)+x_(i-1), i=[1,…],n, 0<=t<=3", RING[1], RING[2]]).param("n", 5.0).scene(0);
    assert!(!notes(&s).contains("変わりません"), "{}", notes(&s));
}

#[test]
fn ways_to_close_the_ring_agree() {
    let want = number_with(&[RING[0], RING[1], RING[2], "x_3(2)"], 3, &[("n", 5.0)]);
    for edge in ["x_(i+n)=x_(i)", "x_0(t)=x_(n)(t), x_(n+1)(t)=x_1(t)"] {
        for start in ["x(0)=(1,0,0,0,0)", "x(0)=(1,0,…,0)", "{vec_x} (0)= {vec_e}_1", "x_1(0)=1, x_(i)(0)=0,i>=2", "x_(i)(0)= @cdiff(i*1)", "x_(i)(0)=0 (i=2,…,n), x_1(0)=1"] {
            let got = number_with(&[RING[0], edge, start, "x_3(2)"], 3, &[("n", 5.0)]);
            assert!((got - want).abs() < 1e-9, "{edge} {start}: {got} と {want}");
        }
    }
}

// ---- 3. 端を止めたばねの列 ----

const SPRINGS: [&str; 4] = ["x_0=x_(n+1)=0", "x_(i)''=x_(i+1)-2x_(i)+x_(i-1)", "x_(i)(0)= sin ((pi i)/(n+1))", "x_(i)'(0)=0"];

#[test]
fn springs_swing_in_their_mode() {
    for n in [3.0, 8.0] {
        let s = Sheet::new(&SPRINGS).param("n", n).scene(1);
        let c = curves(&s, 0);
        assert_eq!(c.len(), n as usize);
        let step = std::f64::consts::PI / (n + 1.0);
        let w = 2.0 * (step / 2.0).sin();
        for (k, c) in c.iter().enumerate() {
            follows(c, |t| (w * t).cos() * (step * (k + 1) as f64).sin(), 1e-8);
        }
        assert!(notes(&s).contains(&format!("端の x₀ と x{} の間の i = 1, …, {n} と読みました", if n == 3.0 { "₄" } else { "₉" })), "{}", notes(&s));
    }
    // 条件の行は、絵の場所を言うだけ
    for k in [0, 2, 3] {
        assert!(Sheet::new(&SPRINGS).param("n", 3.0).kind(k).contains("番号つきの式の行"));
    }
}

#[test]
fn driven_and_mirrored_edges() {
    // 端が時間の式: x₀ = sin t、x₁′ = x₀ なら x₁ = 1 − cos t
    let c = curves(&Sheet::new(&["x_(i)'=x_(i-1), i=[1,…,2]", "x_0= sin t", "x_(i)(0)=0"]).scene(0), 0);
    follows(&c[0], |t| 1.0 - t.cos(), 1e-8);
    follows(&c[1], |t| t - t.sin(), 1e-8);
    // 端がスライダーの行 x₀ = 2 のとき
    let c = curves(&Sheet::new(&["x_(i)'=x_(i-1)-x_(i), i=[1,…,2]", "x_(i)(0)=0"]).param("x0", 2.0).scene(0), 0);
    follows(&c[0], |t| 2.0 * (1.0 - (-t).exp()), 1e-8);
    // 熱が逃げない端 x₀ = x₁, x_{n+1} = x_n: 和が変わらない
    let s = Sheet::new(&["u_(i)'=u_(i+1)-2u_(i)+u_(i-1)", "u_0=u_1,u_(n+1)=u_(n)", "u_(i)(0)=i, i=[1,…],n"]).param("n", 6.0).scene(0);
    assert!(notes(&s).contains("Σ u_i は 21 のまま"), "{}", notes(&s));
}

// ---- 4. ほかの行で使う ----

#[test]
fn other_rows_use_the_solution() {
    let rows = ["x_(i)'=-i x_(i)", "x_(i)(0)=1, i=[1,…],n", "x_2(1)", "@sum(i,1,n) x_(i)(1)^(2)", "x_(a)(0.5)+1", "y=x_2(x)", "y=@sum(i,1,n) x_(i)(x)^(2)", "x_1(-1)"];
    let p = [("n", 4.0), ("a", 3.0)];
    assert!((number_with(&rows, 2, &p) - (-2f64).exp()).abs() < 1e-10);
    let want: f64 = (1..=4).map(|k| (-2.0 * k as f64).exp()).sum();
    assert!((number_with(&rows, 3, &p) - want).abs() < 1e-10);
    assert!((number_with(&rows, 4, &p) - 1.0 - (-1.5f64).exp()).abs() < 1e-10);
    assert!((number_with(&rows, 7, &p) - 1f64.exp()).abs() < 1e-9);
    let sheet = Sheet::new(&rows).param("n", 4.0).param("a", 3.0);
    let xs = [0.0, 0.3, 1.0, 2.7, 29.0];
    for (x, y) in xs.iter().zip(sheet.graph(5, &xs)) {
        assert!((y - (-2.0 * x).exp()).abs() < 1e-8, "{x} {y}");
    }
    for (x, y) in xs.iter().zip(sheet.graph(6, &xs)) {
        let want: f64 = (1..=4).map(|k| (-2.0 * k as f64 * x).exp()).sum();
        assert!((y - want).abs() < 1e-8, "{x} {y} {want}");
    }
    // 計算した時間の外は、値なし
    assert!(sheet.graph(5, &[-1.0, 31.0]).iter().all(|v| v.is_nan()));
    let l = sheet.read(5).unwrap();
    assert!(l.used.contains(&"x".to_string()) && l.used_params.contains(&"n".to_string()), "{:?} {:?}", l.used, l.used_params);
    assert!(l.kind.contains("数値解"), "{}", l.kind);
}

#[test]
fn a_row_of_components_only_is_a_graph_over_time() {
    let rows = [RING[0], RING[1], RING[2], "@sum(i,1,n) x_(i)(t)^(2)", "x_2(t)", "y=x_2(t)"];
    let sheet = Sheet::new(&rows).param("n", 5.0);
    let c = curves(&sheet.scene(3), 0);
    follows(&c[0], |_| 1.0, 1e-9);
    let main = curves(&sheet.scene(0), 0);
    for k in [4, 5] {
        let c = curves(&sheet.scene(k), 0);
        assert!((c[0].last().unwrap()[1] - main[1].last().unwrap()[1]).abs() < 1e-12);
    }
}

#[test]
fn the_plain_coordinate_x_is_untouched() {
    let rows = ["x_(i)'=-x_(i), i=[1,…],3", "x_(i)(0)=1", "y=x^(2)"];
    assert_eq!(Sheet::new(&rows).graph(2, &[3.0]), [9.0]);
}

// ---- 5. 決まった刻みの解き方 ----

#[test]
fn a_large_step_makes_euler_wild() {
    // x_i′ = −i x_i のオイラー法は 1 歩ごとに (1 − h i) 倍。h = 0.6 なら i = 4 で −1.4 倍
    let rows = ["x_(i)'=-i x_(i), i=[1,…],n, 0<=t<=6", "x_(i)(0)=1"];
    let s = Sheet::new(&rows).param("n", 4.0).set("euler", true).set("h", 0.6).scene(0);
    let c = curves(&s, 1);
    assert_eq!(s.lines[1].name, "オイラー");
    for (i, c) in c.iter().enumerate() {
        assert_eq!(c.len(), 11);
        for (k, [t, v]) in c.iter().enumerate() {
            let want = (1.0 - 0.6 * (i + 1) as f64).powi(k as i32);
            assert!((t - 0.6 * k as f64).abs() < 1e-12 && (v - want).abs() < 1e-9 * want.abs().max(1.0), "{i} {k}: {v} {want}");
        }
    }
    let n = notes(&s);
    assert!(n.contains("オイラー（h = 0.6）は、ふだんの解き方から、いちばん大きくて 28.9"), "{n}");
    // 細かい刻みなら、ずれは小さい
    let s = Sheet::new(&rows).param("n", 4.0).set("euler", true).set("h", 0.001).scene(0);
    let far = curves(&s, 1)[3].iter().map(|[t, v]| (v - (-4.0 * t).exp()).abs()).fold(0.0, f64::max);
    assert!(far < 1e-3, "{far}");
}

#[test]
fn half_implicit_steps_keep_the_springs() {
    let s = Sheet::new(&SPRINGS).param("n", 6.0).set("euler", true).set("symplectic", true).set("h", 0.2).set("watch", "@sum(i,1,n) x_(i)'^(2)+@sum(i,0,n) (x_(i+1)-x_(i))^(2)").scene(1);
    let far = |k: usize| s.graphs[0].series[k].ys.iter().fold(0.0f64, |m, v| m.max((v - s.graphs[0].series[k].ys[0]).abs()));
    assert!(far(0) < 1e-8 && far(1) > 0.5 && far(2) < 0.1, "{} {} {}", far(0), far(1), far(2));
}

// ---- 6. 式の形 ----

#[test]
fn sums_over_all_and_over_earlier_numbers() {
    // 平均へ引き合う: 和は変わらず、差は e^{−t} 倍
    let c = curves(&Sheet::new(&["x_(i)'=((1)/(n)) @sum(j,1,n) (x_(j)-x_(i)), i=[1,…],n", "x_(i)(0)=i"]).param("n", 5.0).scene(0), 0);
    for (k, c) in c.iter().enumerate() {
        follows(c, |t| 3.0 + (k as f64 - 2.0) * (-t).exp(), 1e-8);
    }
    // 上の端が番号の和（番号ごとに形が変わる）: x₁′ = 0、x₂′ = x₁、x₃′ = x₁ + x₂
    let c = curves(&Sheet::new(&["x_(i)'= @sum(j,1,i-1) x_(j), i=[1,…,3], 0<=t<=3", "x_(i)(0)=1"]).scene(0), 0);
    follows(&c[1], |t| 1.0 + t, 1e-9);
    follows(&c[2], |t| 1.0 + 2.0 * t + t * t / 2.0, 1e-8);
}

#[test]
fn two_names_and_single_equations() {
    // 2 つの名前（x_i = cos(i t)、y_i = −i sin(i t)）
    let s = Sheet::new(&["x_(i)'=y_(i), y_(i)'=-i^(2)x_(i), i=[1,…,3]", "x_(i)(0)=1", "y_(i)(0)=0"]).scene(0);
    let (x, y) = (curves(&s, 0), curves(&s, 1));
    follows(&x[2], |t| (3.0 * t).cos(), 1e-7);
    follows(&y[1], |t| -2.0 * (2.0 * t).sin(), 1e-7);
    // 端の式だけ別に書く
    let c = curves(&Sheet::new(&["x_(i)'=x_(i-1)-x_(i), i=[2,…,3]", "x_1'=-x_1", "x_1(0)=1,x_2(0)=0,x_3(0)=0"]).scene(0), 0);
    follows(&c[1], |t| t * (-t).exp(), 1e-9);
    follows(&c[2], |t| t * t / 2.0 * (-t).exp(), 1e-9);
}

// ---- 7. 決まらないものは断る ----

#[test]
fn missing_things_are_said() {
    let e = |rows: &[&str]| Sheet::new(rows).param("n", 4.0).error(0);
    // 番号の範囲
    let m = e(&["x_(i)'=-i x_(i)", "x_1(0)=1"]);
    assert!(m.contains("番号 i の範囲が決まっていません"), "{m}");
    // 端の外の番号
    let m = e(&["x_(i)'=x_(i+1)-x_(i-1), i=[1,…],n", "x(0)=e_1"]);
    assert!(m.contains("x₀ の値が決まっていません") || m.contains("x₅ の値が決まっていません"), "{m}");
    let m = e(&["x_(i)'=x_(i+1)-x_(i-1), i=[1,…],n", "x_0=0", "x(0)=e_1"]);
    assert!(m.contains("x₅ の値が決まっていません"), "{m}");
    // 初めの値が足りない・2 通り・番号の外
    let m = e(&["x_(i)'=-x_(i), i=[1,…],n", "x_1(0)=1"]);
    assert!(m.contains("x₂(0) が決まっていません"), "{m}");
    let m = e(&["x_(i)'=-x_(i), i=[1,…],n", "x_(i)(0)=0", "x_1(0)=1"]);
    assert!(m.contains("x₁(0) が 2 通り"), "{m}");
    let m = e(&["x_(i)'=-x_(i), i=[1,…],n", "x(0)=(1,2)"]);
    assert!(m.contains("2 個ありますが") && m.contains("4 個"), "{m}");
    // 端の条件と式が重なる・くり返しの幅が合わない
    let m = e(&["x_(i)'=-x_(i), i=[1,…],n", "x_4=0"]);
    assert!(m.contains("x₄ は、式でも端の条件でも"), "{m}");
    let m = e(&["x_(i)'=x_(i+1), i=[1,…],n", "x_(i+3)=x_(i)"]);
    assert!(m.contains("くり返しの幅 3"), "{m}");
    // n が無い: 画面がスライダーを足せる文
    let m = Sheet::new(&["x_(i)'=-x_(i), i=[1,…],n"]).error(0);
    assert!(m.contains("変数 'n' はここでは使えません"), "{m}");
    let m = e(&["x_(i)'=-kx_(i), i=[1,…],n"]);
    assert!(m.contains("変数 'k' はここでは使えません"), "{m}");
    // 時刻のずれ・とびとびの番号・空の範囲
    let m = e(&["x_(i)'=-x_(i)(t-1), i=[1,…],n"]);
    assert!(m.contains("時刻のずれた"), "{m}");
    let m = e(&["x_(i)'=-x_(i), i=[1,3,…],n"]);
    assert!(m.contains("1 つずつ増える"), "{m}");
    let m = e(&["x_(i)'=-x_(i)", "x_(i)'=x_(i)", "x_(i)(0)=1, i=[1,…],n"]);
    assert!(m.contains("式が 2 つ"), "{m}");
    let m = e(&["x_(i)'=-x_(i), 5<=i<=n"]);
    assert!(m.contains("番号が 1 つもありません"), "{m}");
}

#[test]
fn missing_values_in_other_rows_are_said() {
    let rows = ["x_(i)'=-i x_(i), i=[1,…,4], 0<=t<=10", "x_(i)(0)=1", "x_7(1)", "x_2(20)", "x_(1.5)(1)", "2x_2"];
    let e = |k: usize| Sheet::new(&rows).error(k);
    assert!(e(2).contains("x₇ はありません（番号は 1 から 4 です）"), "{}", e(2));
    assert!(e(3).contains("の外です"), "{}", e(3));
    assert!(e(4).contains("整数"), "{}", e(4));
    assert!(e(5).contains("時刻を付けて"), "{}", e(5));
    // 発散した後の時刻の値は無い: x′ = x² は t = 1 で発散
    let rows = ["x_(i)'=x_(i)^(2), i=[1,…,2]", "x_(i)(0)=1", "x_1(2)"];
    assert!(Sheet::new(&rows).error(2).contains("止まります"), "{}", Sheet::new(&rows).error(2));
}

/// 単位ベクトルの 1 次の式
#[test]
fn starts_may_combine_unit_vectors() {
    let at = |start: &str, k: usize| number_with(&["x_(i)'=-x_(i), i=[1,…,3]", start, &format!("x_{k}(0)")], 2, &[("a", 5.0)]);
    for (start, want) in [("x(0)=2e_2", [0.0, 2.0, 0.0]), ("x(0)=e_1-ae_3", [1.0, 0.0, -5.0]), ("x(0)=-e_1+0.5e_2", [-1.0, 0.5, 0.0]), ("x(0)=0", [0.0; 3])] {
        assert_eq!([1, 2, 3].map(|k| at(start, k)), want, "{start}");
    }
    let e = |start: &str| Sheet::new(&["x_(i)'=-x_(i), i=[1,…,3]", start]).error(0);
    assert!(e("x(0)=e_4").contains("e₄ は、3 個"), "{}", e("x(0)=e_4"));
    for start in ["x(0)=1", "x(0)=e_1^(2)", "x(0)=e_1e_2"] {
        assert!(e(start).contains("のような 3 個の並びか"), "{start}: {}", e(start));
    }
}

/// ほかの時刻の値の等式は、条件でなく、解の値を確かめる行
#[test]
fn a_value_at_another_time_is_a_claim() {
    let rows = ["x_(i)'=-i x_(i), i=[1,…,4]", "x_(i)(0)=1", "x_2(1)=0.2", "x_2(1)=e^(-2)", "x_2(1)<0.2"];
    let s = Sheet::new(&rows);
    assert_eq!(curves(&s.scene(0), 0).len(), 4);
    let (wrong, right, less) = (s.kind(2), s.kind(3), s.kind(4));
    assert!(wrong.contains("偽") && !wrong.contains("真"), "{wrong}");
    // 数値解なので、等しいとは言い切らない
    assert!(right.contains("数値では決められません"), "{right}");
    assert!(less.contains("真"), "{less}");
}

#[test]
fn unwritten_starts_are_said_to_be_provisional() {
    let s = Sheet::new(&["x_(i)''=-x_(i), i=[1,…,3]"]).scene(0);
    let n = notes(&s);
    assert!(n.contains("仮に x_i(0) = 1") && n.contains("仮に x_i′(0) = 0"), "{n}");
}

/// ほかの読み方の行は、番号つきの連立にしない
#[test]
fn other_rows_keep_their_reading() {
    // 座標の系・名前の自由な系・数列
    assert!(Sheet::new(&["x'=y,y'=-x"]).kind(0).contains("微分方程式"));
    let s = Sheet::new(&["x_1'=x_2,x_2'=-x_1,x_1(0)=1,x_2(0)=0"]).scene(0);
    assert!(s.kind.starts_with("微分方程式の系: 状態 x₁, x₂"), "{}", s.kind);
    assert!(!Sheet::new(&["a_(n+1)=a_(n)/2,a_1=1"]).kind(0).contains("番号つきの連立"));
    // 式の行が無ければ、x_0 = … はそのまま
    let rows = ["a_(n)=2^(-n)", "a_3"];
    assert_eq!(number_with(&rows, 1, &[]), 0.125);
}

// ---- 8. たくさんの成分 ----

#[test]
fn a_thousand_components() {
    let rows = ["x_0=x_(n+1)=0", "x_(i)''=x_(i+1)-2x_(i)+x_(i-1)", "x_(i)(0)= sin ((3pi i)/(n+1))", "x_(i)'(0)=0"];
    let sheet = Sheet::new(&rows).param("n", 1000.0);
    let s = sheet.scene(1);
    let c = curves(&s, 0);
    assert_eq!(c.len(), 60);
    assert!(notes(&s).contains("1000 本のうち 60 本を"), "{}", notes(&s));
    let step = 3.0 * std::f64::consts::PI / 1001.0;
    let w = 2.0 * (step / 2.0).sin();
    // 1 本目は番号 1、最後は番号 1000
    follows(&c[0], |t| (w * t).cos() * step.sin(), 1e-8);
    follows(&c[59], |t| (w * t).cos() * (1000.0 * step).sin(), 1e-8);
}

#[test]
fn long_work_is_cut_and_continued() {
    // 時間で区切っても、続きの頼みで同じ答えになる
    let rows = ["x_(i)'=@sum(j,1,n) sin (x_(j)-x_(i)), i=[1,…],n, 0<=t<=2", "x_(i)(0)=i/n"];
    let sheet = Sheet::new(&rows).param("n", 60.0);
    graph_core::mesh::set_fixed_timing(true);
    let want = curves(&sheet.scene(0), 0);
    assert_eq!(want.len(), 60);
    // 差は縮んでいく
    let gap = |c: &[Vec<[f64; 2]>]| c[59].last().unwrap()[1] - c[0].last().unwrap()[1];
    assert!(gap(&want).abs() < 1e-6, "{}", gap(&want));
}
