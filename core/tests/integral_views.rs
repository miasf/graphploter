//! 積分の見せ方（計画 `docs/plan-integral-views.md`）の物差し。
//! IV1: 累積関数 $F(x) = \int_a^x f(t)\,dt$ の値・上端についての微分・定義されない所（#167）

use graph_core::equation::{compile_with, eval_constant, Plot, Space};

fn close(src: &str, want: f64, tol: f64) {
    match eval_constant(src) {
        Ok(v) => assert!((v - want).abs() <= tol, "{src}: {v}（正しくは {want}）"),
        Err(e) => panic!("{src}: {e}（正しくは {want}）"),
    }
}

/// 値なし（誤りか NaN）
fn undefined(src: &str) {
    if let Ok(v) = eval_constant(src) {
        assert!(!v.is_finite(), "{src}: {v} を返した（値なしのはず）");
    }
}

/// 曲線 `y = …` を 2D 表示で描いたときの、有限な頂点 (x, y)
fn curve(src: &str) -> Vec<[f32; 2]> {
    let dom = [-5.0, 5.0, -5.0, 5.0, -1.0, 1.0];
    let m = graph_core::plot(
        src, &dom, 40, 24, "t", &[0.0, 10.0], "", &[], "", 3, &[0, 1, 2], &[0.0; 3], &[f64::NAN; 6], "", &[], 16, &[0.0; 10], &[0.0; 5], 0.0, 0,
        false, true, 1, false, 0,
    )
    .unwrap_or_else(|_| panic!("{src} が描けない"));
    m.positions().chunks(3).filter(|p| p[0].is_finite() && p[1].is_finite()).map(|p| [p[0], p[1]]).collect()
}

/// 端に座標のある積分の値（x に数を入れたもの）と、上端についての微分（連鎖律も）
#[test]
fn cumulative_values() {
    close("@int(t,0,π)(sin t)", 2.0, 1e-9);
    close("@int(t,0,-2)(sin t)", 1.0 - 2f64.cos(), 1e-9);
    close("@int(t,0,-2)(sin t)", 1.4161468365, 1e-9);
    close("@at(@diff(x) ( @int(t,0,x)(sin t)),x,1)", 1f64.sin(), 1e-8);
    close("@at(@diff(x) ( @int(t,0,x^(2))(sin t)),x,1)", 2.0 * 1f64.sin(), 1e-8);
    // 上端 < 下端（∫_1^0 = −∫_0^1）
    close("@int(t,1,0)(t)", -0.5, 1e-12);
}

/// 定義されない所: 区間の中・端に、積分できない極がある
#[test]
fn cumulative_holes() {
    for x in ["-1", "-0.5", "0"] {
        undefined(&format!("@int(t,1,{x})(((1)/(t)))"));
    }
    close("@int(t,1,0.5)(((1)/(t)))", -std::f64::consts::LN_2, 1e-9);
    close("@int(t,0,1.5)(tan t)", 2.6487836540, 1e-8);
    undefined("@int(t,0,2)(tan t)");
}

/// 曲線の道（変数の端の積分を点ごとに求める）でも、区間の中の極で発散する所は描かない（#167 で見つけた誤り）
#[test]
fn cumulative_curves_skip_poles() {
    graph_core::definitions("");
    // 1/t: x ≤ 0 では、1 から x までの間に t = 0 がある（今までは x = −1 の点が 1 つ出ていた）
    let pts = curve("y= @int(t,1,x)(((1)/(t)))");
    assert!(pts.iter().any(|p| p[0] > 2.0), "x > 0 は描く");
    let bad: Vec<_> = pts.iter().filter(|p| p[0] <= 0.0).collect();
    assert!(bad.is_empty(), "x ≤ 0 に有限な頂点がある: {:?}", &bad[..bad.len().min(5)]);
    for p in pts.iter().filter(|p| p[0] > 0.2) {
        assert!((p[1] as f64 - (p[0] as f64).ln()).abs() < 1e-3, "ln x からずれた点 {p:?}");
    }
    // 1/(t − 2)²: x ≥ 2 は描かない
    let pts = curve("y= @int(t,0,x)(((1)/((t-2)^(2))))");
    assert!(pts.iter().any(|p| p[0] < 1.0), "x < 2 は描く");
    assert!(pts.iter().all(|p| p[0] < 2.0), "x ≥ 2 に有限な頂点がある");
    // tan: x = ±π/2 を越えた所は描かない
    let pts = curve("y= @int(t,0,x)(tan t)");
    assert!(pts.iter().any(|p| (p[0] - 1.0).abs() < 0.1), "x = 1 の近くは描く");
    assert!(pts.iter().all(|p| (p[0] as f64).abs() < std::f64::consts::FRAC_PI_2), "|x| ≥ π/2 に有限な頂点がある");
    // 積分できる特異点（1/√|t|）は、極として扱わない（越えた所は、点ごとの和の誤差の見積もりで描くかが決まる）
    let mut f = |ts: &[f64], out: &mut [f64]| {
        for (o, t) in out.iter_mut().zip(ts) {
            *o = 1.0 / t.abs().sqrt();
        }
    };
    assert!(graph_core::quad::end_check(&mut f, 0.0, 1.0, 1.0).is_none() && graph_core::quad::end_check(&mut f, 0.0, -1.0, 1.0).is_none(), "1/√|t| は積分できる");
    let pts = curve("y= @int(t,1,x)(((1)/(sqrt(abs(t)))))");
    assert!(pts.iter().any(|p| p[0] > 3.0), "1/√|t| の x > 0 は描く");
    for p in &pts {
        let (x, y) = (p[0] as f64, p[1] as f64);
        let want = if x >= 0.0 { 2.0 * x.sqrt() - 2.0 } else { -2.0 - 2.0 * (-x).sqrt() };
        assert!((y - want).abs() < 1e-3, "1/√|t| の点 {p:?}（正しくは {want}）");
    }
    // 極の無い sin は全体を描く
    let pts = curve("y= @int(t,0,x)(sin t)");
    assert!(pts.iter().any(|p| p[0] < -4.5) && pts.iter().any(|p| p[0] > 4.5), "sin は全体を描く");
}

/// 陽関数としての値（x の点ごと）も同じ
#[test]
fn cumulative_explicit_values() {
    let sp = Space::standard();
    let ps = Default::default();
    let Ok(Plot::Explicit { prog, .. }) = compile_with("y= @int(t,1,x)(((1)/(t)))", &ps, &sp) else { panic!("陽関数にならない") };
    let xs = [-2.0, -1.0, -0.5, 0.0, 0.5, 2.0];
    let zs = vec![0.0; xs.len()];
    let mut out = vec![num_complex::Complex64::new(0.0, 0.0); xs.len()];
    prog.eval_batch(&[&xs, &zs], &mut out);
    for (x, v) in xs.iter().zip(&out) {
        let v = if v.im == 0.0 { v.re } else { f64::NAN };
        if *x <= 0.0 {
            assert!(!v.is_finite(), "x = {x}: {v}（値なしのはず）");
        } else {
            assert!((v - x.ln()).abs() < 1e-6, "x = {x}: {v}");
        }
    }
}

/// 曲面 `z = …` を 3D 表示（表示範囲 ±5）で描いたときの、頂点の高さの最大と三角形の数
fn surface3d(src: &str) -> (f32, usize) {
    let dom = [-5.0, 5.0, -5.0, 5.0, -5.0, 5.0];
    let m = graph_core::plot(
        src, &dom, 40, 24, "t", &[0.0, 10.0], "", &[], "", 3, &[0, 1, 2], &[0.0; 3], &[f64::NAN; 6], "", &[], 16, &[0.0; 10], &[0.0; 5], 0.0, 0,
        false, false, 1, false, 0,
    )
    .unwrap_or_else(|_| panic!("{src} が描けない"));
    let top = m.positions().chunks(3).map(|p| p[2]).filter(|z| z.is_finite()).fold(f32::MIN, f32::max);
    (top, m.indices().len() / 3)
}

/// 値の色の曲線（flags 512）を描いたときの、点の列（3 つずつ。続きの間に NaN）と、点ごとの値（3 つずつの 1 つ目）
fn value_curve(src: &str, flat: bool) -> (Vec<f32>, Vec<f32>) {
    let dom = [-5.0, 5.0, -5.0, 5.0, -5.0, 5.0];
    let m = graph_core::plot(
        src, &dom, 40, 24, "t", &[0.0, 10.0], "", &[], "", 3, &[0, 1, 2], &[0.0; 3], &[f64::NAN; 6], "", &[], 16, &[0.0; 10], &[0.0; 5], 0.0, 0,
        false, flat, 1, false, 512,
    )
    .unwrap_or_else(|_| panic!("{src} が描けない"));
    assert!(m.curve(), "{src} が曲線で返らない");
    (m.positions(), m.complex_values())
}

/// 点の列を、NaN で区切られた続きに分ける（続きごとの点の番号）
fn runs_of(p: &[f32]) -> Vec<Vec<usize>> {
    let mut out: Vec<Vec<usize>> = vec![Vec::new()];
    for k in 0..p.len() / 3 {
        if p[3 * k..3 * k + 3].iter().all(|v| v.is_finite()) {
            out.last_mut().unwrap().push(k);
        } else if !out.last().unwrap().is_empty() {
            out.push(Vec::new());
        }
    }
    out.retain(|r| !r.is_empty());
    out
}

/// IV4（6 章）: 幕は値の色の曲線の節の列から画面が作る。続きの分け方が変わっても気づけるよう、半円の節を折れ線でつないだ長さと、
/// 台形で足した幕の面積を確かめる（節の位置は曲線の上、値は節ごと）
#[test]
fn curtain_nodes_of_value_curve() {
    graph_core::definitions("");
    for flat in [false, true] {
        let (p, v) = value_curve("⦃( cos u, sin u,(( cos u)^(2)+( sin u)))∣0<=u<= pi⦄", flat);
        assert_eq!(v.len(), p.len(), "点ごとに値がある");
        let runs = runs_of(&p);
        let at = |k: usize| [p[3 * k] as f64, p[3 * k + 1] as f64, p[3 * k + 2] as f64];
        let dist = |a: [f64; 3], b: [f64; 3]| ((a[0] - b[0]).powi(2) + (a[1] - b[1]).powi(2) + (a[2] - b[2]).powi(2)).sqrt();
        // 隣の続きは端を 1 つ共有する（続きの中の向きは逆のことがある: 続きごとに u の大きいほうから小さいほうへ並ぶ）
        for w in runs.windows(2) {
            let (a0, a1, b0, b1) = (at(w[0][0]), at(*w[0].last().unwrap()), at(w[1][0]), at(*w[1].last().unwrap()));
            let gap = [dist(a1, b0), dist(a1, b1), dist(a0, b0), dist(a0, b1)].into_iter().fold(f64::INFINITY, f64::min);
            assert!(gap < 1e-6, "隣の続きが端を共有しない: {gap}");
        }
        let (mut length, mut area) = (0.0, 0.0);
        for r in &runs {
            for w in r.windows(2) {
                let l = dist(at(w[0]), at(w[1]));
                length += l;
                area += 0.5 * (v[3 * w[0]] as f64 + v[3 * w[1]] as f64) * l;
            }
        }
        let nodes: usize = runs.iter().map(|r| r.len()).sum();
        eprintln!("半円（flat = {flat}）: 節 {nodes} 個・続き {} 本、長さ {length}、面積 {area}", runs.len());
        assert!((length - std::f64::consts::PI).abs() < 1e-5, "長さ {length}（π のはず）");
        assert!((area - (std::f64::consts::FRAC_PI_2 + 2.0)).abs() < 1e-4, "面積 {area}（π/2 + 2 のはず）");
        assert!(p.chunks(3).filter(|q| q[2].is_finite()).all(|q| q[2] == 0.0), "平面の曲線の節は z = 0");
    }
    // 画面に出す曲線の長さ L の式（latex.ts の IntegralView.curtain.length を変換したもの。latex.test.ts と同じ文字列）
    close("@int(t,0,pi)(abs( @diff(t) ( cos t, sin t)))", std::f64::consts::PI, 1e-9);
    close("@int(t,0,2 pi)(abs( @diff(t) ( cos t, sin t)))", 2.0 * std::f64::consts::PI, 1e-9);
    // IV5: 値の行の「曲線の長さ L」。楕円 (2cos t, sin t) の周の長さ（第 2 種の完全楕円積分 8E(√3/2) = 9.6884482205…）
    close("@int(t,0,2 pi)(abs( @diff(t) (2 cos t, sin t)))", 9.688448220547675, 1e-6);
}

/// IV3: 持ち上げを使う行の高さの切り詰め（integral_view_style の tall）。次の plot には効かない
#[test]
fn lift_widens_height_clamp() {
    graph_core::definitions("");
    let (top0, tris0) = surface3d("z=x^(2)+y^(2)-3");
    assert!((top0 - 15.0).abs() < 0.01, "設定なしの最大は 15（箱の上の端 + 箱の高さ）: {top0}");
    graph_core::integral_view_style(16.0, false);
    let (top, tris) = surface3d("z=x^(2)+y^(2)-3");
    assert!((top - 47.0).abs() < 0.01, "tall = 16 の最大は本当の最大 47: {top}");
    assert!(tris >= 3000, "tall = 16 の三角形は 3,000 個以上: {tris}（設定なしは {tris0}）");
    // 次の plot には効かない
    let (top1, tris1) = surface3d("z=x^(2)+y^(2)-3");
    assert!((top1 - 15.0).abs() < 0.01 && tris1 == tris0, "設定は 1 回だけ効く: {top1}, {tris1}");
    // 広げた所は細かくしない（表示範囲の高さの中だけ細かくする）ので、三角形はふつうの数倍まで
    let (_, plain) = surface3d("z=((x^(2))/(5))+((y)/(2))");
    graph_core::integral_view_style(16.0, false);
    let (_, wide) = surface3d("z=((x^(2))/(5))+((y)/(2))");
    eprintln!("x²+y²−3: {tris0} → {tris}、x²/5 + y/2: {plain} → {wide}");
    assert!(wide <= 4 * plain, "x²/5 + y/2 の三角形が増えすぎる: {plain} → {wide}");
}

/// 像集合の曲面を 3D 表示（表示範囲 ±5）で値の色（flags 512）で描いたときの、位置・入力側の位置（take_target）・色の値・三角形
fn source_surface(src: &str) -> (Vec<f32>, Vec<f32>, Vec<f32>, Vec<u32>) {
    let dom = [-5.0, 5.0, -5.0, 5.0, -5.0, 5.0];
    let mut m = graph_core::plot(
        src, &dom, 40, 24, "t", &[0.0, 10.0], "", &[], "", 3, &[0, 1, 2], &[0.0; 3], &[f64::NAN; 6], "", &[], 16, &[0.0; 10], &[0.0; 5], 0.0, 0,
        false, false, 1, false, 512,
    )
    .unwrap_or_else(|_| panic!("{src} が描けない"));
    assert!(!m.curve(), "{src} が曲面で返らない");
    let target = m.take_target();
    (m.positions(), target, m.complex_values(), m.indices())
}

/// 平らな側（入力側の位置）の三角形ごとの、面積の和と（色の値の平均 × 面積）の和
fn flat_sums(target: &[f32], values: &[f32], indices: &[u32]) -> (f64, f64) {
    let (mut area, mut weighted) = (0.0, 0.0);
    for t in indices.chunks_exact(3) {
        let p = |k: u32| [target[3 * k as usize] as f64, target[3 * k as usize + 1] as f64];
        let (a, b, c) = (p(t[0]), p(t[1]), p(t[2]));
        let s = 0.5 * ((b[0] - a[0]) * (c[1] - a[1]) - (b[1] - a[1]) * (c[0] - a[0])).abs();
        let mean = t.iter().map(|&k| values[3 * k as usize] as f64).sum::<f64>() / 3.0;
        area += s;
        weighted += mean * s;
    }
    (area, weighted)
}

/// IV8: 面積分の曲面を (u, v) の平面へ広げる。integral_view_style の keep_source で、像集合の曲面の頂点ごとの入力側の位置 (u, v, 0)
/// を移した先に入れる（次の plot には効かない）。色を面積の伸び J = |r_u × r_v| にすると、平らな側で足して球の面積 4π、
/// f · J（f = z²）で面積分の値 4π/3
#[test]
fn surface_flatten_keeps_source() {
    graph_core::definitions("");
    let sphere = "( sin u cos v, sin u sin v, cos u";
    let range = "∣0<=u<= pi ,0<=v<=2 pi⦄";
    let cross = "( @diff(u) ( sin u cos v, sin u sin v, cos u))×( @diff(v) ( sin u cos v, sin u sin v, cos u))";
    let f = format!("⦃{sphere},(( cos u)^(2))){range}");
    // 設定を呼ばなければ target は空（今と同じ）
    let (_, plain, _, _) = source_surface(&f);
    assert!(plain.is_empty(), "設定なしで target がある: {}", plain.len());
    graph_core::integral_view_style(0.0, true);
    let (pos, target, values, indices) = source_surface(&f);
    assert_eq!(target.len(), pos.len(), "target の長さが位置と同じ");
    assert!(!indices.is_empty());
    // 全部の頂点で、target の (u, v) を式に入れた点が位置と 10⁻⁵ 以内（target の z は 0）
    let mut worst = 0.0f64;
    for (p, q) in pos.chunks_exact(3).zip(target.chunks_exact(3)) {
        let (u, v) = (q[0] as f64, q[1] as f64);
        let r = [u.sin() * v.cos(), u.sin() * v.sin(), u.cos()];
        let d = (0..3).map(|a| (r[a] - p[a] as f64).abs()).fold(0.0, f64::max);
        worst = worst.max(d);
        assert_eq!(q[2], 0.0, "target の z は 0");
    }
    assert!(worst < 1e-5, "target の (u, v) の点と位置の差 {worst}");
    let (area, _) = flat_sums(&target, &values, &indices);
    let rect = 2.0 * std::f64::consts::PI.powi(2);
    eprintln!("球: 頂点 {}・三角形 {}、平らな側の面積 {area}（2π² = {rect}）", pos.len() / 3, indices.len() / 3);
    assert!((area - rect).abs() < 1e-3, "平らな側の面積 {area}（2π² のはず）");
    // 次の plot には効かない
    let (_, again, _, _) = source_surface(&f);
    assert!(again.is_empty(), "設定は 1 回だけ効く");
    // 色を J にすると、平らな側で（色の値 × 面積）を足して球の面積 4π
    graph_core::integral_view_style(0.0, true);
    let (_, target, values, indices) = source_surface(&format!("⦃{sphere}, abs({cross})){range}"));
    let (_, j) = flat_sums(&target, &values, &indices);
    eprintln!("J の和 {j}（4π = {}）", 4.0 * std::f64::consts::PI);
    assert!((j - 4.0 * std::f64::consts::PI).abs() < 1e-2, "J の和 {j}（4π のはず）");
    // f · J（f = z²）で 4π/3
    graph_core::integral_view_style(0.0, true);
    let (_, target, values, indices) = source_surface(&format!("⦃{sphere},((( cos u)^(2)))* abs({cross})){range}"));
    let (_, fj) = flat_sums(&target, &values, &indices);
    eprintln!("f · J の和 {fj}（4π/3 = {}）", 4.0 * std::f64::consts::PI / 3.0);
    assert!((fj - 4.0 * std::f64::consts::PI / 3.0).abs() < 1e-2, "f · J の和 {fj}（4π/3 のはず）");
    close(
        "@intset((u,v),0<=u<= pi ,0<=v<=2 pi)((( cos u)^(2))* abs(( @diff(u) ( sin u cos v, sin u sin v, cos u))×( @diff(v) ( sin u cos v, sin u sin v, cos u))))",
        4.0 * std::f64::consts::PI / 3.0,
        1e-6,
    );
}

/// IV7: 2 重積分の薄切りの断面積 $A(x_0)$（`latex.ts` の `IntegralSection.area` が作る式。`latex.test.ts` の IV7 と同じ形）
#[test]
fn section_areas() {
    // ∫_0^1 ∫_0^x xy dy dx: A(x) = ∫_0^x x y dy = x³/2。進み具合 0.5 で 0.0625、65 点で x³/2 と 1e-9 以内（負の x も）
    close("@int(y,0,0.5)((0.5)y)", 0.0625, 1e-12);
    close("@int(y,0,(-0.25))((-0.25)y)", -0.25f64.powi(3) / 2.0, 1e-12);
    for k in 0..=64 {
        let x = k as f64 / 64.0;
        close(&format!("@int(y,0,{x})(({x})y)"), x.powi(3) / 2.0, 1e-9);
    }
    // 体積 = A を x で積分した値（塗りの面積。x₀ = 1 で 1/8）
    close("@int(x,0,1)(@int(y,0,x)(xy))", 0.125, 1e-12);
    // 長方形の上の x + y（集合のまま）: A(x) = 2x + 2
    for k in 0..=64 {
        let x = k as f64 / 64.0;
        close(&format!("@intset(y,0<=y<=2; {{d_y}})(({x})+y)"), 2.0 * x + 2.0, 1e-9);
    }
    // 集合で書いた領域 x² ≤ y ≤ x: 端の形でも集合のまま（x > 1 は空で 0。∫_c^d なら符号が逆の値になる）
    close("@intset(y,(0.5)^(2)<=y<=(0.5); {d_y})((0.5)y)", 0.5 * (0.25 - 0.0625) / 2.0, 1e-12);
    close("@intset(y,(1.5)^(2)<=y<=(1.5); {d_y})((1.5)y)", 0.0, 1e-12);
    // 端が数の空の集合は 0（逆向きの積分にしない）。上下の端の定積分 ∫_2^1 は今までどおり向きのまま
    close("@intset(y,2<=y<=1; {d_y})(1)", 0.0, 1e-12);
    close("@intset((x,y),0<=x<=1,2<=y<=1; {d_x},{d_y})(1)", 0.0, 1e-12);
    close("@int(y,2,1)(1)", -1.0, 1e-12);
    close("@intset(y,1<=y<=2; {d_y})(1)", 1.0, 1e-12);
    // 文書 12 の IV7 の「最初に確かめる」: 条件が端の形でない集合（1 ≤ x ≤ y, y ≤ 3）も、x に数を入れた 1 変数の集合の積分は計算できる
    // （画面は、進み具合の位置が断面にならないので断面積を出さない: x の範囲の端に y がある）
    close("@intset(y,1<=2<=y,y<=3; {d_y})(2y)", 5.0, 1e-9);
    close("@intset(y,1<=0.5<=y,y<=3; {d_y})(2y)", 0.0, 1e-12);
}
