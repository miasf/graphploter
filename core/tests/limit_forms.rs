//! 極限の書き方の広さ（文書 2 `docs/plan-analysis.md` の X7）: 近づく先・中身に座標を置いた極限を、座標の関数として描く。
//! 画面と同じ入口（`graph_core::plot`）で描いて、説明・描かない点の数を確かめ、値は式の命令列（f64）で格子の点ごとに比べる
//! （頂点の座標は f32 なので、10⁻⁸ の比較には使えない）

use graph_core::eval::{Params, Program};
use graph_core::{definitions, equation, expand, plot, MeshResult};
use num_complex::Complex64 as C;

/// 再生・ドラッグ中の印（`lib.rs` の FLAG_NO_REFINE）
const NO_REFINE: u32 = 1;

/// 表示範囲 [−3, 3]³・細かさ 40（3D の曲面は 1 辺 41 点）で描く。`flat` は 2D 表示
fn run(src: &str, defs: &str, params: &[(&str, f64)], flat: bool, flags: u32) -> MeshResult {
    definitions(defs);
    let names: Vec<&str> = params.iter().map(|p| p.0).collect();
    let values: Vec<f64> = params.iter().flat_map(|p| [p.1, 0.0]).collect();
    plot(
        src, &[-3.0, 3.0, -3.0, 3.0, -3.0, 3.0], 40, 24, "t", &[0.0, 5.0], &names.join(","), &values, "", 3, &[0, 1, 2], &[0.0; 3],
        &[f64::NAN; 6], "", &[], 16, &[0.0; 10], &[0.0; 5], 0.0, 0, false, flat, 1, false, flags,
    )
    .ok()
    .unwrap_or_else(|| panic!("{src} が描けない"))
}

/// 時間で描き方を変えずに描く（2 つのメッシュ・頂点の数を比べるテスト）
fn fixed(src: &str, defs: &str, params: &[(&str, f64)], flat: bool, flags: u32) -> MeshResult {
    graph_core::mesh::set_fixed_timing(true);
    run(src, defs, params, flat, flags)
}

/// 式の行を、描くときと同じ命令列にする（陽関数の行だけ）
fn compile(src: &str, defs: &str, params: &[(&str, f64)], flat: bool) -> Result<Program, String> {
    let ps: Params = params.iter().map(|(n, v)| (n.to_string(), C::new(*v, 0.0))).collect();
    let _d = expand::install(expand::Defs::parse(defs, &ps));
    equation::set_flat_view(flat);
    let p = equation::compile_with(src, &ps, &equation::Space::standard());
    equation::set_flat_view(false);
    match p? {
        equation::Plot::Explicit { prog, .. } => Ok(prog),
        _ => Err(format!("{src} が陽関数にならない")),
    }
}

fn program(src: &str, defs: &str, flat: bool) -> Program {
    compile(src, defs, &[], flat).unwrap_or_else(|e| panic!("{src}: {e}"))
}

/// 点 (xs[i], ys[i]) での値（実数でなければ NaN）
fn values(prog: &Program, xs: &[f64], ys: &[f64]) -> Vec<f64> {
    let mut out = vec![C::default(); xs.len()];
    prog.eval_batch(&[xs, ys], &mut out);
    out.into_iter().map(|z| if z.im == 0.0 { z.re } else { f64::NAN }).collect()
}

/// 2D の陽関数の曲線が最初に計算する 401 点（`mesh.rs` の `explicit_curve_grid`）
fn curve_grid() -> Vec<f64> {
    (0..=400).map(|k| -3.0 + 6.0 * f64::from(k) / 400.0).collect()
}

/// 3D の陽関数の曲面の最初の格子（1 辺 41 点。`mesh.rs` の `explicit_base_grid`: 範囲を少し縮めた格子）
fn surface_grid() -> (Vec<f64>, Vec<f64>) {
    let (lo, hi) = (-3.0 + 1.3e-7 * 6.0, 3.0 - 0.7e-7 * 6.0);
    let g: Vec<f64> = (0..=40).map(|k| lo + (hi - lo) * f64::from(k) / 40.0).collect();
    let xs = g.iter().flat_map(|_| g.iter().copied()).collect();
    let ys = g.iter().flat_map(|&y| g.iter().map(move |_| y)).collect();
    (xs, ys)
}

/// 曲線の値が `want` から `tol`（`rel` なら相対。0 の近くは絶対 10⁻¹²）以内
fn assert_curve(src: &str, defs: &str, want: impl Fn(f64) -> f64, tol: f64, rel: bool) {
    let xs = curve_grid();
    let got = values(&program(src, defs, true), &xs, &vec![0.0; xs.len()]);
    for (x, v) in xs.iter().zip(got) {
        let w = want(*x);
        let bound = if rel { tol * w.abs() + 1e-12 } else { tol };
        assert!((v - w).abs() <= bound, "{src}: x = {x} で {v}（期待 {w}）");
    }
}

/// [点の数, 極限が無い点, 判定できない点, 近づく先が実数にならない点]
fn counts(m: &MeshResult) -> [f64; 4] {
    m.pointwise().try_into().unwrap_or_else(|_| panic!("点ごとの極限の数が無い: {:?}", m.pointwise()))
}

#[test]
fn difference_quotients_draw_the_derivative() {
    // 2D: lim_{t→x} (sin t − sin x)/(t − x) = cos x。x ≈ ±π/2（極限が 0 に近い所）も穴にしない
    let m = fixed("@lim(t,x) (sin(t)-sin(x))/(t-x)", "", &[], true, 0);
    assert!(m.curve(), "曲線で描く");
    assert!(m.kind().contains("点ごとの極限"), "説明: {}", m.kind());
    assert_eq!(counts(&m), [401.0, 0.0, 0.0, 0.0], "{}", m.kind());
    assert_curve("@lim(t,x) (sin(t)-sin(x))/(t-x)", "", f64::cos, 1e-8, false);

    // f(x) = x³ の差分商の極限は、記号微分の f' と相対 10⁻⁸ で同じ
    let defs = "f(x) = x^3";
    let derivative = program("y = f'(x)", defs, true);
    let xs = curve_grid();
    let zeros = vec![0.0; xs.len()];
    let want = values(&derivative, &xs, &zeros);
    let got = values(&program("@lim(h,0) (f(x+h)-f(x))/h", defs, true), &xs, &zeros);
    for ((x, v), w) in xs.iter().zip(got).zip(want) {
        assert!((v - w).abs() <= 1e-8 * w.abs() + 1e-12, "x = {x} で {v}（f' は {w}）");
    }
    let m = fixed("@lim(h,0) (f(x+h)-f(x))/h", defs, &[], true, 0);
    assert_eq!(counts(&m), [401.0, 0.0, 0.0, 0.0], "{}", m.kind());

    // 3D: lim_{h→0} ((x+h)² y − x² y)/h = 2xy（曲面の最初の格子 41 × 41 点）
    let src = "z = @lim(h,0) ((x+h)^2 y - x^2 y)/h";
    let m = fixed(src, "", &[], false, 0);
    assert!(!m.curve() && !m.positions().is_empty());
    assert!(m.kind().starts_with("z = f(x, y)（点ごとの極限"), "説明: {}", m.kind());
    assert_eq!(counts(&m), [1681.0, 0.0, 0.0, 0.0], "{}", m.kind());
    let (xs, ys) = surface_grid();
    for ((x, y), v) in xs.iter().zip(&ys).zip(values(&program(src, "", false), &xs, &ys)) {
        assert!((v - 2.0 * x * y).abs() <= 1e-8, "({x}, {y}) で {v}");
    }
}

#[test]
fn pointwise_limits_in_the_body() {
    // lim_{t→0} sin(xt)/t = x
    assert_curve("@lim(t,0) sin(x t)/t", "", |x| x, 1e-12, false);
    // lim_{t→x} (t² − x²)/(t − x) = 2x
    assert_curve("@lim(t,x) (t^2-x^2)/(t-x)", "", |x| 2.0 * x, 1e-8, false);
    // 式の中に組み込める（y = 1 + lim…・z = y + lim…）
    assert_curve("y = 1 + @lim(t,0) sin(x t)/t", "", |x| 1.0 + x, 1e-12, false);
    let src = "z = y + @lim(t,0) sin(x t)/t";
    let (xs, ys) = surface_grid();
    for ((x, y), v) in xs.iter().zip(&ys).zip(values(&program(src, "", false), &xs, &ys)) {
        assert!((v - (x + y)).abs() <= 1e-12, "({x}, {y}) で {v}");
    }
    // 入れ子: 中の極限の近づく先が外の極限の変数を使う（lim_{u→2t} u = 2t。中と外の変数を取り違えると t になる）
    assert_curve("@lim(t,x) (@lim(u,2 t) u)", "", |x| 2.0 * x, 1e-9, false);
    // 定義の中の極限（g(s) = lim_{u→s} u²）に、外の極限の変数を入れる: lim_{t→x} g(2t) = 4x²
    assert_curve("@lim(t,x) g(2 t)", "g(s) = @lim(u,s) u^2", |x| 4.0 * x * x, 1e-8, true);
    // 右からだけ: lim_{t→0⁺} (sqrt(t) + x) = x（左側は定義されないが、右からの極限はある）
    assert_curve("@lim(t,0,1) (sqrt(t) + x)", "", |x| x, 1e-9, false);
    // 陰関数に書いても描ける（メッシュの道。区間演算・GPU は使わない）: x² + (lim sin(yt)/t)² = 4 は半径 2 の円
    let m = fixed("x^2 + (@lim(t,0) sin(y t)/t)^2 = 4", "", &[], true, 0);
    let p = m.positions();
    assert!(p.len() > 30);
    for v in p.chunks_exact(3).filter(|v| v[0].is_finite()) {
        let r = f64::from(v[0]).hypot(f64::from(v[1]));
        assert!((r - 2.0).abs() < 1e-3, "円の上にない点 ({}, {})", v[0], v[1]);
    }
    // 中身に、極限の変数を使う積分は、まだ書けない（言葉で知らせる）
    let e = compile("@lim(h,0) (@int(t,x,x+h) cos(t))/h", "", &[], true).unwrap_err();
    assert!(e.contains("まだ書けません"), "{e}");
}

#[test]
fn pointwise_sequences() {
    // (1 + x/n)^n → e^x（|x| ≤ 3 で相対 10⁻⁶）
    assert_curve("@lim(n,∞) (1+x/n)^n", "", f64::exp, 1e-6, true);
    let m = fixed("@lim(n,∞) (1+x/n)^n", "", &[], true, 0);
    assert_eq!(counts(&m), [401.0, 0.0, 0.0, 0.0], "{}", m.kind());

    // x^n: |x| ≤ 0.999 で 0（0.9^4096 ≈ 10⁻¹⁸⁸ のような値も 0 と見る）、x = 1 で 1、|x| > 1 と x = −1 は描かない（収束の境目 |x| ≈ 1 の近くは比べない）
    let prog = program("@lim(n,∞) x^n", "", true);
    let xs = [-3.0, -2.0, -1.5, -1.01, -1.0, -0.999, -0.9, -0.5, 0.0, 0.5, 0.9, 0.999, 1.0, 1.01, 1.5, 2.0, 3.0];
    let got = values(&prog, &xs, &[0.0; 17]);
    for (x, v) in xs.iter().zip(got) {
        match x.abs() {
            a if a < 1.0 => assert!(v.abs() <= 1e-12, "x = {x} で {v}"),
            _ if *x == 1.0 => assert_eq!(v, 1.0),
            _ => assert!(v.is_nan(), "x = {x} で {v}（描かない）"),
        }
    }
    // 格子の 401 点のうち、|x| > 1 の 268 点（x = ±1 は格子に乗らない）は極限が無い（x > 1 は +∞、x < −1 は符号が入れ替わって大きくなる）
    let m = fixed("@lim(n,∞) x^n", "", &[], true, 0);
    assert_eq!(counts(&m), [401.0, 268.0, 0.0, 0.0], "{}", m.kind());
    assert!(m.kind().contains("格子の 401 点のうち、極限が無い点 268 個は描かない"), "説明: {}", m.kind());
}

#[test]
fn points_without_limits_are_holes() {
    // 振動・発散する中身は、どの点も描かない（外挿でそろって見える値を拾わない）。x(t − x) sin(1/(t − x)) のように 0 に近づくものは描く
    let xs = curve_grid();
    let zeros = vec![0.0; xs.len()];
    for src in ["@lim(h,0) (sin(1/h)/h + x)", "@lim(t,0) (sin(1/t) + x)", "@lim(h,0) (1/h + x)", "@lim(t,x) 1/(t-x)"] {
        assert!(values(&program(src, "", true), &xs, &zeros).iter().all(|v| v.is_nan()), "{src}");
        let [n, none, unknown, bad] = counts(&fixed(src, "", &[], true, 0));
        assert_eq!((n, none + unknown, bad), (401.0, 401.0, 0.0), "{src}");
    }
    assert_curve("@lim(t,x) sin(1/(t-x)) (t-x) + x", "", |x| x, 1e-9, false);
}

#[test]
fn binding_follows_d15() {
    // 左に出る文字だけを束縛する: lim_{t→x} の x は座標、lim_{x→1} の x は束縛（今と同じ 1 つの数）
    let m = fixed("@lim(x,1) x^2", "", &[], true, 0);
    assert!((m.limit_values()[7] - 1.0).abs() < 1e-9);
    assert!(m.pointwise().is_empty());
    // lim_{x→x} は誤り
    let e = compile("@lim(x,x) x^2", "", &[], true).unwrap_err();
    assert!(e.contains("近づく先にも使っています"), "{e}");
    // 座標でも定義でもない名前は、今までどおり誤り
    assert!(compile("@lim(t,0) q t + x", "", &[], true).is_err());
    // 数列の添字に座標を使うと、数列の極限にしない
    assert!(compile("@lim(n,∞) n x", "", &[], true).is_ok());
}

#[test]
fn scalar_limits_are_unchanged() {
    // 近づく先にスライダーを使う式: 結果パネル（左右の極限・値）は今までどおり
    let m = fixed("@lim(t,a) t^2", "", &[("a", 1.5)], true, 0);
    let r = m.limit_values();
    assert_eq!([r[0], r[1], r[2], r[4]], [1.5, 0.0, 1.0, 1.0]);
    assert!([r[3], r[5], r[6], r[7]].iter().all(|v| (v - 2.25).abs() < 1e-9), "{r:?}");
    assert!(m.pointwise().is_empty());
    assert_eq!(m.used_params(), "a");
    // 座標を使わない極限 + 座標: 今と同じメッシュ
    let a = fixed("z = @lim(t,0) sin(t)/t + x", "", &[], false, 0);
    let b = fixed("z = 1 + x", "", &[], false, 0);
    assert_eq!(a.positions(), b.positions());
    assert_eq!(a.indices(), b.indices());
    assert!(a.pointwise().is_empty());
}

#[test]
fn dragging_draws_only_the_first_grid() {
    // 再生・ドラッグ中は、最初の 401 点だけ（細かくしない）
    let m = fixed("@lim(t,x) (sin(t)-sin(x))/(t-x)", "", &[], true, NO_REFINE);
    assert_eq!(m.positions().len() / 3, 401);
    assert_eq!(counts(&m)[0], 401.0);
    let m = fixed("z = @lim(h,0) ((x+h)^2 y - x^2 y)/h", "", &[], false, NO_REFINE);
    assert_eq!(counts(&m), [1681.0, 0.0, 0.0, 0.0]);
}

/// 多変数の極限の点ごと（文書 2 の X7 の 5。X0 の `@mlim` で書ける）: 全微分の定義の式は、どの点でも 0 に近づいて見える
#[test]
fn multivariable_pointwise_after_x0() {
    let src = "z = @mlim((h,k),(0,0)) (sin(x+h) cos(y+k) - sin(x) cos(y) - h cos(x) cos(y) + k sin(x) sin(y))/sqrt(h^2+k^2)";
    let m = run(src, "", &[], false, 0);
    let (xs, ys) = surface_grid();
    let prog = program(src, "", false);
    assert!(values(&prog, &xs, &ys).iter().all(|v| v.abs() < 1e-6));
    assert_eq!(counts(&m)[1..], [0.0, 0.0, 0.0]);
}

/// 時間: 2D の曲線 100 ms・3D の曲面（1 辺 41 点）300 ms 以内（文書 2 の X7 の完了の条件）。
/// 画面と同じく時間で描き方を変える（set_fixed_timing を立てない）
#[test]
#[cfg_attr(not(feature = "timing"), ignore = "時間を測るテスト。区切りで cargo test --release --features timing")]
fn pointwise_limits_are_fast() {
    graph_core::mesh::set_fixed_timing(false);
    let cases = [
        ("@lim(t,x) (sin(t)-sin(x))/(t-x)", "", true, 100.0),
        ("@lim(h,0) (f(x+h)-f(x))/h", "f(x) = x^3", true, 100.0),
        ("@lim(n,∞) (1+x/n)^n", "", true, 100.0),
        ("@lim(t,0) sin(x t)/t", "", true, 100.0),
        ("@lim(n,∞) x^n", "", true, 100.0),
        ("z = @lim(h,0) ((x+h)^2 y - x^2 y)/h", "", false, 300.0),
        ("z = @lim(t,x) (sin(t)-sin(x))/(t-x)", "", false, 300.0),
    ];
    for (src, defs, flat, limit) in cases {
        // 1 回目は式の組み立てと覚えた点の無い状態。3 回の中の最短
        let best = (0..3)
            .map(|_| {
                let t = std::time::Instant::now();
                let m = run(src, defs, &[], flat, 0);
                assert!(!m.positions().is_empty());
                t.elapsed().as_secs_f64() * 1e3
            })
            .fold(f64::INFINITY, f64::min);
        assert!(best <= limit, "{src}: {best:.1} ms（上限 {limit} ms）");
    }
}



// ---- ベクトルの極限（文書 2 の X6。D13）----

/// 行をコンパイルしたときの誤り（描けるなら None）
fn line_error(src: &str, defs: &str) -> Option<String> {
    let ps = Params::new();
    let _d = expand::install(expand::Defs::parse(defs, &ps));
    equation::compile_with(src, &ps, &equation::Space::standard()).err()
}

/// ベクトルの極限の結果（`MeshResult::vector_limit` を読んだもの）
struct Vector {
    vars: usize,
    failed: i64,
    /// 成分ごとの (状態, 値)。状態は 0 判定できない, 1 有限, 2 発散, 3 振動, 4 違う値
    parts: Vec<(u8, f64)>,
    /// 結論の文と、成分ごとの理由の文
    texts: Vec<String>,
}

fn vector(m: &MeshResult) -> Vector {
    let f = m.vector_limit();
    assert!(!f.is_empty(), "ベクトルの極限の結果が無い（{}）", m.kind());
    let n = f[0] as usize;
    let at = 1 + n + 2;
    let count = f[at] as usize;
    let parts = (0..count).map(|i| (f[at + 2 + 6 * i] as u8, f[at + 3 + 6 * i])).collect();
    let texts = m.vector_limit_texts().split('\n').map(String::from).collect();
    Vector { vars: n, failed: f[at + 1] as i64, parts, texts }
}

/// 値の欄（V0）の組（`[形 2, 個数 1, 長さ, numeric, 全部の個数, (re, im) × 長さ]`）。組でなければ None
fn shown_tuple(m: &MeshResult) -> Option<Vec<f64>> {
    let v = m.values();
    (v.len() >= 5 && v[0] == 2.0).then(|| {
        assert_eq!(v[3], 1.0, "数値の手続きを通った値（≈）");
        v[5..].chunks_exact(2).map(|c| c[0]).collect()
    })
}

fn assert_close(got: &[f64], want: &[f64], tol: f64, what: &str) {
    assert_eq!(got.len(), want.len(), "{what}: {got:?}");
    for (g, w) in got.iter().zip(want) {
        assert!((g - w).abs() <= tol, "{what}: {got:?}（期待 {want:?}）");
    }
}

#[test]
fn vector_bodies_one_variable() {
    // (sin t / t, (1 − cos t)/t) → (1, 0)。値の欄は「≈ (1, 0)」
    let m = run("@lim(t,0) ((sin(t))/t, (1-cos(t))/t)", "", &[], false, 0);
    assert_eq!(m.kind(), "ベクトルの極限");
    let r = vector(&m);
    assert_eq!((r.vars, r.failed), (1, -1));
    assert_eq!(r.parts.iter().map(|p| p.0).collect::<Vec<_>>(), [1, 1]);
    assert_close(&shown_tuple(&m).expect("値の欄"), &[1.0, 0.0], 1e-9, "t → 0");
    assert_eq!(r.texts[0], "", "全部の成分が収束するときは結論の誤りの文が無い");
    // 図: 曲線 t ↦ F(t)（点線）と、極限の点 (1, 0) の白丸
    let mut m = m;
    assert!(m.take_limit_source().len() > 300);
    let holes = m.take_holes();
    assert_eq!(holes.len(), 3);
    assert!((holes[0] - 1.0).abs() < 1e-6 && holes[1].abs() < 1e-6 && holes[2] == 0.0, "{holes:?}");

    // t → ∞ の 3 成分 (1/t, e^{−t}, t/(t + 1)) → (0, 0, 1)
    let m = run("@lim(t,∞) (1/t, e^(-t), t/(t+1))", "", &[], false, 0);
    assert_close(&shown_tuple(&m).expect("値の欄"), &[0.0, 0.0, 1.0], 1e-9, "t → ∞");
    assert_eq!(vector(&m).failed, -1);

    // (t, 1/t): 2 つ目の成分が発散するので、極限は無い（値なし）
    let m = run("@lim(t,0) (t, 1/t)", "", &[], true, 0);
    let r = vector(&m);
    assert_eq!(r.failed, 1);
    assert_eq!(r.parts[0], (1, 0.0));
    assert_eq!(r.parts[1].0, 2);
    assert_eq!(r.texts[0], "2 つ目の成分が発散するので、極限はありません");
    assert!(shown_tuple(&m).is_none() && m.values().is_empty(), "{:?}", m.values());
    // 式の中に組み込むと、その文の誤り
    let e = line_error("@lim(t,0) (t, 1/t) + (1, 1)", "").expect("誤り");
    assert!(e.contains("2 つ目の成分が発散する"), "{e}");
}

#[test]
fn vector_names_and_functions() {
    // 値が組の関数 F(t) と、組み込んだ式（極限の組 + 組）
    let m = run("@lim(t,0) F(t)", "F(t) = (sin(t)/t, t^2 + 2)", &[], true, 0);
    assert_close(&shown_tuple(&m).expect("値の欄"), &[1.0, 2.0], 1e-9, "F(t)");
    let m = run("@lim(t,0) ((sin(t))/t, t) + (1, 1)", "", &[], true, 0);
    assert_close(&shown_tuple(&m).expect("値の欄"), &[2.0, 1.0], 1e-9, "組み込み");
    // 片側（t → 0⁺）: (|t|/t, t) → (1, 0)。両側では 1 つ目の成分の左右が違う
    let m = run("@lim(t,0,1) ((abs(t))/t, t)", "", &[], true, 0);
    assert_close(&shown_tuple(&m).expect("値の欄"), &[1.0, 0.0], 1e-9, "片側");
    let r = vector(&run("@lim(t,0) ((abs(t))/t, t)", "", &[], true, 0));
    assert_eq!((r.failed, r.parts[0].0), (0, 4));
    assert_eq!(r.texts[0], "1 つ目の成分の左極限と右極限が違うので、極限はありません");
    // 振動（sin(1/t)）
    let r = vector(&run("@lim(t,0) (t, sin(1/t))", "", &[], true, 0));
    assert_eq!(r.texts[0], "2 つ目の成分が振動するので、極限はありません");
    // 座標を使うベクトルの極限は、まだ書けない
    let e = line_error("@lim(t,0) (t x, t)", "").expect("誤り");
    assert!(e.contains("座標を使うベクトルの極限"), "{e}");
}

#[test]
fn vector_variable_limits() {
    // lim_{𝐱→(0,0)} f(𝐱)、f(x, y) = xy/(x² + y²): X0 と同じ経路で「存在しない」
    let defs = "f(x,y) = (x y)/(x^2+y^2)";
    let m = run("@mlim({vec_x},(0,0)) f({vec_x})", defs, &[], false, 0);
    assert_eq!(m.kind(), "多変数の極限");
    assert_eq!(m.multi_limit_vars(), "x,y");
    let f = m.multi_limit();
    assert_eq!(f[3], 2.0, "違う値の経路");
    assert!(m.multi_limit_paths().contains("y = x（x > 0）"));
    assert!(m.values().is_empty());
    // 近づく先が \mathbf 0（エンジンには 0）: 成分の数は f の引数の数から
    let m = run("@mlim({vec_x},0) f({vec_x})", defs, &[], false, 0);
    assert_eq!(m.multi_limit_vars(), "x,y");
    // 近づく先がベクトルの名前
    let m = run("@mlim({vec_x},{vec_a}) f({vec_x})", "f(x,y) = x^2 + y\n{vec_a} = (1, 2)", &[], false, 0);
    assert!((m.multi_limit()[4] - 3.0).abs() < 1e-9, "{:?}", &m.multi_limit()[..6]);

    // lim_{𝐱→(0,0,0)} sin‖𝐱‖/‖𝐱‖ → 1 に近づいて見える
    let m = run("@mlim({vec_x},(0,0,0)) ((sin @norm({vec_x}))/(@norm({vec_x})))", "", &[], false, 0);
    assert_eq!(m.multi_limit_vars(), "x,y,z");
    let f = m.multi_limit();
    assert_eq!(f[4], 1.0, "近づいて見える");
    assert!((f[5] - 1.0).abs() < 1e-9);
    // 中身がほかに x を使うなら、変数の名前は x₁, x₂
    let m = run("@mlim({vec_x},(0,0)) (@norm({vec_x}) + x)", "", &[("x", 1.0)], false, 0);
    assert_eq!(m.multi_limit_vars(), "x₁,x₂");
    // 成分の数が決まらない
    let e = line_error("@mlim({vec_x},0) ((sin @norm({vec_x}))/(@norm({vec_x})))", "").expect("誤り");
    assert!(e.contains("成分の数が決まりません"), "{e}");
    let e = line_error("@mlim({vec_x},{vec_b}) @norm({vec_x})", "").expect("誤り");
    assert!(e.contains("定義されていません"), "{e}");
}

#[test]
fn vector_bodies_several_variables() {
    // (sin x / x, x y²/(x² + y²)) → (1, 0) に近づいて見える
    let m = run("@mlim((x,y),(0,0)) ((sin(x))/x, (x y^2)/(x^2+y^2))", "", &[], false, 0);
    assert_eq!(m.kind(), "ベクトルの極限");
    let r = vector(&m);
    assert_eq!((r.vars, r.failed), (2, -1));
    assert_close(&shown_tuple(&m).expect("値の欄"), &[1.0, 0.0], 1e-9, "多変数");
    // 図は無い（パネルだけ）
    let mut m = m;
    assert!(m.take_limit_source().is_empty() && m.take_holes().is_empty());

    // (x, xy/(x² + y²)): 2 つ目の成分が経路で違う値（存在しない）。理由に経路と値
    let m = run("@mlim((x,y),(0,0)) (x, (x y)/(x^2+y^2))", "", &[], false, 0);
    let r = vector(&m);
    assert_eq!(r.failed, 1);
    assert_eq!(r.parts[1].0, 4);
    assert_eq!(r.texts[0], "2 つ目の成分が経路によって違う値に近づくので、極限はありません");
    assert!(r.texts[2].contains("y = x（x > 0） に沿うと 0.5"), "{}", r.texts[2]);
    assert!(m.values().is_empty());
}

// ---- → の左が式の極限（文書 2 の X5。D12・D15）----

/// → の左が式の極限の結果（`MeshResult::preimage_limit` を読んだもの）
struct Preimage {
    /// 判定（0 判定できない, 1 値, 2 違う値, 3 極限が無い行き先, 4 発散）と値
    verdict: u8,
    value: f64,
    /// 行き先ごとの (種類 (0 点・1 +∞・−1 −∞), 点, 使う側 (−1・0 両側・1), 状態, 値)。状態は 0 判定できない, 1 有限, 2 発散, 3 振動, 4 違う値
    branches: Vec<(i8, Vec<f64>, i8, u8, f64)>,
    /// 結論の文（値があれば空）
    conclusion: String,
    /// 行き先が多すぎて打ち切ったときの知らせ（無ければ空）
    truncated: String,
    /// 行き先ごとの文（「x → 1⁻」「(x, y) → (1, 1)」）
    dests: Vec<String>,
}

fn preimage(m: &MeshResult) -> Preimage {
    let f = m.preimage_limit();
    assert!(!f.is_empty(), "→ の左が式の極限の結果が無い（{}）", m.kind());
    let n = f[0] as usize;
    let at = 1 + n + 1;
    let count = f[at + 4] as usize;
    let size = n + 8;
    let branches = (0..count)
        .map(|i| {
            let o = at + 5 + size * i;
            (f[o] as i8, f[o + 1..o + 1 + n].to_vec(), f[o + 1 + n] as i8, f[o + 2 + n] as u8, f[o + 3 + n])
        })
        .collect();
    let texts: Vec<String> = m.preimage_limit_texts().split('\n').map(String::from).collect();
    assert_eq!(texts.len(), 2 + 2 * count, "文の数: {texts:?}");
    let dests = (0..count).map(|i| texts[2 + 2 * i].clone()).collect();
    Preimage { verdict: f[at] as u8, value: f[at + 1], branches, conclusion: texts[0].clone(), truncated: texts[1].clone(), dests }
}

/// 値の欄（V0）の数（`[形 1, 個数 1, 長さ 1, numeric, 全部の個数, re, im]`）。数でなければ None
fn shown_number(m: &MeshResult) -> Option<f64> {
    let v = m.values();
    (v.len() == 7 && v[0] == 1.0).then(|| {
        assert_eq!(v[3], 1.0, "数値の手続きを通った値（≈）");
        v[5]
    })
}

/// 行き先の点（1 変数）
fn dest_points(r: &Preimage) -> Vec<f64> {
    r.branches.iter().filter(|b| b.0 == 0).map(|b| b.1[0]).collect()
}

#[test]
fn preimage_one_variable() {
    // lim_{2x→1} x² = 1/4（行き先 x → ½。両側）
    let m = run("@mlim((2x),(1)) x^2", "", &[], true, 0);
    assert_eq!(m.kind(), "極限（→ の左が式）");
    let r = preimage(&m);
    assert_eq!(r.branches.len(), 1);
    assert_eq!((r.branches[0].0, r.branches[0].2), (0, 0), "点 ½ の両側");
    assert_eq!(r.branches[0].1, [0.5]);
    assert_eq!(r.dests, ["x → 0.5"]);
    assert_eq!((r.verdict, r.conclusion.as_str(), r.truncated.as_str()), (1, "", ""));
    assert!((r.value - 0.25).abs() < 1e-9, "{}", r.value);
    assert!((shown_number(&m).expect("値の欄") - 0.25).abs() < 1e-9);

    // lim_{2x→0} sin 2x / 2x = 1
    let m = run("@mlim((2x),(0)) (sin(2x))/(2x)", "", &[], true, 0);
    assert!((shown_number(&m).expect("値の欄") - 1.0).abs() < 1e-9);

    // lim_{x²→1} x³: x → 1 で 1、x → −1 で −1（存在しない。値なし）
    let m = run("@mlim((x^2),(1)) x^3", "", &[], true, 0);
    let r = preimage(&m);
    assert_eq!(dest_points(&r), [1.0, -1.0]);
    assert_eq!(r.verdict, 2);
    assert!(r.conclusion.starts_with("極限は存在しません"), "{}", r.conclusion);
    assert!(r.conclusion.contains("x → 1 で 1") && r.conclusion.contains("x → −1 で −1"), "{}", r.conclusion);
    assert!(m.values().is_empty(), "{:?}", m.values());

    // lim_{x²→1} (x² + 1) = 2（どちらの行き先でも 2）
    let m = run("@mlim((x^2),(1)) (x^2+1)", "", &[], true, 0);
    assert_eq!(dest_points(&preimage(&m)), [1.0, -1.0]);
    assert!((shown_number(&m).expect("値の欄") - 2.0).abs() < 1e-9);

    // lim_{x²→0} |x|/x: 接するだけの解 x = 0 を見落とさない。左右で −1 と 1（存在しない）
    let m = run("@mlim((x^2),(0)) (abs(x))/x", "", &[], true, 0);
    let r = preimage(&m);
    assert_eq!(dest_points(&r), [0.0]);
    assert_eq!((r.branches[0].2, r.branches[0].3), (0, 4), "両側で、左右が違う");
    assert!(r.conclusion.contains("x → 0⁻ で −1") && r.conclusion.contains("x → 0⁺ で 1"), "{}", r.conclusion);
    assert!(m.values().is_empty());
    // 接するだけの解（点が格子に乗らない）: (x − 1/3)² → 0 は x → 1/3
    let r = preimage(&run("@mlim(((x-1/3)^2),(0)) x", "", &[], true, 0));
    assert_eq!(r.branches.len(), 1);
    assert!((r.branches[0].1[0] - 1.0 / 3.0).abs() < 1e-12 && (r.value - 1.0 / 3.0).abs() < 1e-9, "{:?}", r.branches);

    // lim_{x²→1⁻} x: x² < 1 の側から。x → 1⁻ で 1、x → −1⁺ で −1
    let m = run("@mlim((x^2),(1),-1) x", "", &[], true, 0);
    let r = preimage(&m);
    let sides: Vec<(f64, i8)> = r.branches.iter().map(|b| (b.1[0], b.2)).collect();
    assert_eq!(sides, [(1.0, -1), (-1.0, 1)]);
    assert_eq!(r.dests, ["x → 1⁻", "x → −1⁺"]);
    assert!(r.conclusion.contains("x → 1⁻ で 1") && r.conclusion.contains("x → −1⁺ で −1"), "{}", r.conclusion);
    // 右から（g → a⁺）: √x → 0 は x → 0⁺ だけ（左は定義されない）
    let m = run("@mlim((sqrt(x)),(0)) (sin(x))/x", "", &[], true, 0);
    let r = preimage(&m);
    assert_eq!((r.branches.len(), r.branches[0].2), (1, 1));
    assert!((shown_number(&m).expect("値の欄") - 1.0).abs() < 1e-9);
    // 行き先が無い（x² < 0 にはならない）
    let e = line_error("@mlim((x^2),(0),-1) x", "").expect("誤り");
    assert!(e.contains("見つかりません"), "{e}");
}

#[test]
fn preimage_at_infinity_and_many() {
    // lim_{e^x→0} x e^x = 0（行き先 x → −∞ だけ）
    let m = run("@mlim((e^x),(0)) x e^x", "", &[], true, 0);
    let r = preimage(&m);
    assert_eq!(r.branches.iter().map(|b| b.0).collect::<Vec<_>>(), [-1], "{:?}", r.dests);
    assert_eq!(r.dests, ["x → −∞"]);
    assert!(shown_number(&m).expect("値の欄").abs() < 1e-9);

    // lim_{1/x→0⁺} x sin(1/x) = 1（行き先 x → +∞ だけ。x → −∞ では 1/x < 0）
    let m = run("@mlim((1/x),(0),1) x sin(1/x)", "", &[], true, 0);
    let r = preimage(&m);
    assert_eq!(r.branches.iter().map(|b| b.0).collect::<Vec<_>>(), [1], "{:?}", r.dests);
    assert!((shown_number(&m).expect("値の欄") - 1.0).abs() < 1e-9);

    // lim_{sin x→0} cos x: x = kπ で ±1（存在しない）。行き先が多すぎるので打ち切ったと知らせる
    let m = run("@mlim((sin(x)),(0)) cos(x)", "", &[], true, 0);
    let r = preimage(&m);
    assert_eq!(r.verdict, 2);
    assert!(r.conclusion.starts_with("極限は存在しません"), "{}", r.conclusion);
    assert!(r.truncated.starts_with("近づく点が多すぎます"), "{}", r.truncated);
    assert!(r.branches.len() <= 64 && r.branches.len() >= 3);
    for b in &r.branches {
        let k = (b.1[0] / std::f64::consts::PI).round();
        assert!((b.1[0] - k * std::f64::consts::PI).abs() < 1e-9, "x = kπ: {}", b.1[0]);
        assert!((b.4 - if k as i64 % 2 == 0 { 1.0 } else { -1.0 }).abs() < 1e-9);
    }
    assert!(m.values().is_empty());
}

#[test]
fn preimage_several_variables() {
    // lim_{(x+y, x−y)→(2,0)} xy: 行き先 (1, 1) で 1 に近づいて見える
    let m = run("@mlim((x+y,x-y),(2,0)) x y", "", &[], false, 0);
    assert_eq!(m.kind(), "極限（→ の左が式）");
    let r = preimage(&m);
    assert_eq!(r.branches.len(), 1);
    assert_eq!(r.branches[0].1, [1.0, 1.0]);
    assert_eq!(r.dests, ["(x, y) → (1, 1)"]);
    assert_eq!(r.verdict, 1);
    assert!((shown_number(&m).expect("値の欄") - 1.0).abs() < 1e-9);

    // lim_{(x², y)→(1,0)} (x + y): (1, 0) で 1、(−1, 0) で −1（存在しない）
    let m = run("@mlim((x^2,y),(1,0)) (x+y)", "", &[], false, 0);
    let r = preimage(&m);
    let mut points: Vec<Vec<f64>> = r.branches.iter().map(|b| b.1.clone()).collect();
    points.sort_by(|a, b| a[0].total_cmp(&b[0]));
    assert_eq!(points, [vec![-1.0, 0.0], vec![1.0, 0.0]]);
    assert_eq!(r.verdict, 2);
    assert!(r.conclusion.contains("(x, y) → (1, 0) で 1") && r.conclusion.contains("(x, y) → (−1, 0) で −1"), "{}", r.conclusion);
    assert!(m.values().is_empty());

    // 解が線の上に並ぶ（x + y = 0）: 点に決まらない
    let e = line_error("@mlim((x+y,2x+2y),(0,0)) x", "").expect("誤り");
    assert!(e.contains("線の上に並ぶ"), "{e}");
    // 無限遠への近づき方（e^x → 0）はまだ使えない
    let e = line_error("@mlim((e^x,y),(0,0)) y", "").expect("誤り");
    assert!(e.contains("無限遠"), "{e}");
    // 3 変数: (x + y, y + z, z + x) → (2, 2, 2) は (1, 1, 1)
    let r = preimage(&run("@mlim((x+y,y+z,z+x),(2,2,2)) (x y z)", "", &[], false, 0));
    assert_eq!(r.branches.len(), 1);
    assert!(r.branches[0].1.iter().all(|v| (v - 1.0).abs() < 1e-12), "{:?}", r.branches[0].1);
    assert!((r.value - 1.0).abs() < 1e-9);
}

#[test]
fn preimage_binding_follows_d15() {
    // 左のパラメータは束縛しない: a = 2 なら lim_{ax→1} x² = 1/4
    let m = run("@mlim((a x),(1)) x^2", "", &[("a", 2.0)], true, 0);
    assert!((shown_number(&m).expect("値の欄") - 0.25).abs() < 1e-9);
    assert_eq!(m.used_params(), "a");
    // 左の文字がパラメータだけ: 近づける変数が決まらない
    let ps = graph_core::eval::Params::from([("a".to_string(), C::new(2.0, 0.0))]);
    let e = equation::compile_with("@mlim((2a),(1)) x", &ps, &equation::Space::standard()).err().expect("誤り");
    assert!(e.contains("近づける変数が決まりません"), "{e}");
    // 変数の数と成分の数が違う: 量が近づく極限（文書 28 の RL3）。双曲線 xy = 1 のそばで x は限りなく大きくも小さくもなる
    // （時間の区切りで途中の判定にならないように、時間で描き方を変えない）
    let m = fixed("@mlim((x y),(1)) x", "", &[], true, 0);
    assert_eq!(m.kind(), "極限なし（近づき方で −∞ から +∞ まで）");
    // 近づく先に極限の変数は使えない
    let e = line_error("@mlim((2x),(x)) x", "").expect("誤り");
    assert!(e.contains("近づく先にも使っています"), "{e}");
    // 式の中に組み込める（1 + lim = 1.25）。存在しないときは、その文の誤り
    let m = run("1 + @mlim((2x),(1)) x^2", "", &[], true, 0);
    assert!((shown_number(&m).expect("値の欄") - 1.25).abs() < 1e-9);
    let e = line_error("1 + @mlim((x^2),(1)) x^3", "").expect("誤り");
    assert!(e.contains("存在しません"), "{e}");
    // 変数の名前 1 つ・名前の組は今までどおり（@mlim((x),(1)) は 1 変数の極限と同じ値）
    let m = run("@mlim((x),(1)) x^2", "", &[], true, 0);
    assert!((shown_number(&m).expect("値の欄") - 1.0).abs() < 1e-9);
    let m = run("@mlim((x,y),(0,0)) (x y)/(x^2+y^2)", "", &[], false, 0);
    assert_eq!(m.kind(), "多変数の極限");
}

/// 時間: 1 変数 50 ms・多変数 500 ms 以内（文書 2 の X5 の完了の条件。3 回の中の最短）
#[test]
#[cfg_attr(not(feature = "timing"), ignore = "時間を測るテスト。区切りで cargo test --release --features timing")]
fn preimage_limits_are_fast() {
    graph_core::mesh::set_fixed_timing(false);
    let cases = [
        ("@mlim((2x),(1)) x^2", true, 50.0),
        ("@mlim((x^2),(1)) x^3", true, 50.0),
        ("@mlim((x^2),(0)) (abs(x))/x", true, 50.0),
        ("@mlim((e^x),(0)) x e^x", true, 50.0),
        ("@mlim((1/x),(0),1) x sin(1/x)", true, 50.0),
        ("@mlim((sin(x)),(0)) cos(x)", true, 50.0),
        ("@mlim((x+y,x-y),(2,0)) x y", false, 500.0),
        ("@mlim((x^2,y),(1,0)) (x+y)", false, 500.0),
        ("@mlim((x+y,y+z,z+x),(2,2,2)) (x y z)", false, 500.0),
    ];
    for (src, flat, limit) in cases {
        let best = (0..3)
            .map(|_| {
                let t = std::time::Instant::now();
                let m = run(src, "", &[], flat, 0);
                assert!(!m.preimage_limit().is_empty());
                t.elapsed().as_secs_f64() * 1e3
            })
            .fold(f64::INFINITY, f64::min);
        eprintln!("{src}: {best:.1} ms");
        assert!(best <= limit, "{src}: {best:.1} ms（上限 {limit} ms）");
    }
}

#[test]
fn preimage_definition_arguments() {
    // 定義の引数は → の左の式の中でも引数（極限の変数にしない。2026-12-09 の決定）: F(a) = lim_{ax→1} x² の F(2) は 1/4（x → 1/2）
    let defs = "F(a)=@mlim((a x),(1)) x^2";
    let m = run("F(2)", defs, &[], true, 0);
    assert!((shown_number(&m).expect("値の欄") - 0.25).abs() < 1e-9);
    let m = run("1 + F(4)", defs, &[], true, 0);
    assert!((shown_number(&m).expect("値の欄") - 1.0625).abs() < 1e-9);
    // 同じ名前のスライダー a = 5 があっても引数が優先（使ったパラメータに a は入らない）
    let m = run("F(2)", defs, &[("a", 5.0)], true, 0);
    assert!((shown_number(&m).expect("値の欄") - 0.25).abs() < 1e-9);
    assert_eq!(m.used_params(), "");
    // 引数のほかのスライダーは今までどおりパラメータ: F(b) = lim_{abx→1} x² で b = 2 なら F(2) = 1/16
    let m = run("F(2)", "F(a)=@mlim((a b x),(1)) x^2", &[("b", 2.0)], true, 0);
    assert!((shown_number(&m).expect("値の欄") - 0.0625).abs() < 1e-9);
    assert_eq!(m.used_params(), "b");
    // 近づく先・中身に引数: F(a) = lim_{x²→a} x² は F(4) = 4。存在しないときは、その文の誤り
    let m = run("F(4)", "F(a)=@mlim((x^2),(a)) x^2", &[], true, 0);
    assert!((shown_number(&m).expect("値の欄") - 4.0).abs() < 1e-9);
    let e = line_error("F(4)", "F(a)=@mlim((x^2),(a)) x^3").expect("誤り");
    assert!(e.contains("存在しません"), "{e}");
    // 多変数: F(a) = lim_{(ax+y, x−y)→(2,0)} xy の F(1) は 1（行き先 (1, 1)）
    let m = run("F(1)", "F(a)=@mlim((a x+y,x-y),(2,0)) (x y)", &[], false, 0);
    assert!((shown_number(&m).expect("値の欄") - 1.0).abs() < 1e-6);
    // 定義の中で使う: Q(b) = F(b) + 1 の Q(2) は 1.25
    let m = run("Q(2)", "F(a)=@mlim((a x),(1)) x^2\nQ(b)=F(b)+1", &[], true, 0);
    assert!((shown_number(&m).expect("値の欄") - 1.25).abs() < 1e-9);
    // 引数が数でない（定義の行の y = F(x)）: 座標を使う形はまだ書けない。内部の名前 #0 は見せない
    let e = line_error("F(x)", defs).expect("誤り");
    assert!(e.contains("まだ書けません") && e.contains("F(2)") && !e.contains('#'), "{e}");
    // → の左の文字が引数だけ: 近づける変数が決まらない
    let e = line_error("F(2)", "F(a)=@mlim((2a),(1)) x").expect("誤り");
    assert!(e.contains("近づける変数が決まりません"), "{e}");
    // 引数と同じ名前を内側で束縛すれば、その中では引数でない（Σ の添字 a は、定義の外で書いたときと同じ扱い）
    let inside = line_error("F(5)", "F(a)=@sum(a,1,2) @mlim((a x),(1)) x");
    assert_eq!(inside, line_error("@sum(a,1,2) @mlim((a x),(1)) x", ""));
    // → の左が変数だけ・ふつうの定義は今までどおり
    let m = run("G(2)", "G(a)=@lim(x,a) x^2", &[("a", 5.0)], true, 0);
    assert!((shown_number(&m).expect("値の欄") - 4.0).abs() < 1e-9);
    let m = run("H(2)", "H(a)=a^2+1", &[], true, 0);
    assert_eq!(m.values()[5], 5.0);
}

/// 左右の値の差がとても小さくても、誤差の見積もりより十分大きければ「一致しません」（#357）
#[test]
fn two_sided_limit_with_tiny_jump_does_not_exist() {
    for src in ["@lim(x,0)(10^(-10) sign(x))", "@lim(x,0)(10^(-15) sign(x))", "@lim(x,1)(10^(-12) floor(x))", "@lim(x,0)(10^(-10) (x+sign(x)))"] {
        let r = graph_core::equation::eval_constant(src);
        assert!(matches!(&r, Err(e) if e.contains("一致しません")), "{src}: {r:?}");
    }
    // 逆向き: 左右が丸めだけ違う（なめらかな式の外挿の値）ものは「一致しません」にしない
    for (src, want) in [
        ("@lim(x,0)(sin(x)/x)", 1.0),
        ("@lim(x,0)((e^x-1)/x)", 1.0),
        ("@lim(x,0)((1-cos(x))/x^2)", 0.5),
        ("@lim(x,0)(x sin(1/x))", 0.0),
        ("@lim(x,0)((1+x)^(1/x))", std::f64::consts::E),
        ("@lim(x,0)(ln(1+x)/x)", 1.0),
        ("@lim(x,0)(tan(x)/x)", 1.0),
        ("@lim(x,0)((sqrt(1+x)-1)/x)", 0.5),
        ("@lim(x,0)(10^(-10) + x)", 1e-10),
        ("@lim(x,0)(10^(-10) cos(x))", 1e-10),
        ("@lim(x,2)((x^2-4)/(x-2))", 4.0),
        ("@lim(x,1)(ln(x)/(x-1))", 1.0),
    ] {
        let v = graph_core::equation::eval_constant(src).unwrap_or_else(|e| panic!("{src}: {e}"));
        assert!((v - want).abs() <= 1e-8 * want.abs().max(1.0), "{src}: {v}（正しくは {want}）");
    }
}
