//! 式から描くフラクタル（文書 3 `docs/plan-fractal-hyperbolic.md`）の物差し。
//! F0: 脱出時間の基準の実装（CPU）・`@escape(z_0, N)`・座標を使う初項 `z_0 = x + iy`・大きな添字の誤り
//! F2: 2D の画素ごとの脱出時間の図（GLSL の組み立て・スライダーの uniform・予備の画像・1 点の値）

use graph_core::eval::Params;
use graph_core::fractal::{degree, escape_at, escape_raster, escape_rule_of_line, EscapeRule};
use num_complex::Complex64;

const MANDELBROT: &str = "z_(n+1) = z_(n)^2 + x + i y";

fn params(list: &[(&str, f64)]) -> Params {
    list.iter().map(|(k, v)| (k.to_string(), Complex64::new(*v, 0.0))).collect()
}

/// 定義の行 `defs` を入れて、行 `line`（`@escape(…)`）の規則を作る
fn rule(line: &str, defs: &str, list: &[(&str, f64)]) -> Result<EscapeRule, String> {
    let p = params(list);
    let _d = graph_core::expand::install(graph_core::expand::Defs::parse(defs, &p));
    escape_rule_of_line(line, &p)
}

/// 行をコンパイルした結果（誤りの文か、説明）
fn compile(line: &str, defs: &str, list: &[(&str, f64)]) -> Result<String, String> {
    let p = params(list);
    let _d = graph_core::expand::install(graph_core::expand::Defs::parse(defs, &p));
    graph_core::equation::compile_with(line, &p, &graph_core::equation::Space::standard())?;
    Ok(graph_core::expand::kind_label().unwrap_or_default())
}

fn mandelbrot(n: u32) -> EscapeRule {
    rule(&format!("@escape(z_0, {n})"), MANDELBROT, &[("z0", 0.0)]).unwrap()
}

#[test]
fn mandelbrot_points() {
    let m = mandelbrot(1000);
    assert_eq!(m.max_iter, 1000);
    // 脱出しない点
    for (x, y) in [(-1.0, 0.0), (-0.1, 0.1), (0.25, 0.0)] {
        assert_eq!(escape_at(&m, x, y, 1000, 2.0, 0), -1.0, "c = {x} + {y}i");
    }
    // c = 0.26 は 30 回、c = 1 は z₁ = 1、z₂ = 2、z₃ = 5 で 3 回
    assert_eq!(escape_at(&m, 0.26, 0.0, 1000, 2.0, 0), 30.0);
    assert_eq!(escape_at(&m, 1.0, 0.0, 1000, 2.0, 0), 3.0);
    // 初項そのものが外（|z₀| > R）なら 0 回
    let far = rule("@escape(z_0, 10)", MANDELBROT, &[("z0", 3.0)]).unwrap();
    assert_eq!(escape_at(&far, 0.0, 0.0, 10, 2.0, 0), 0.0);
}

#[test]
fn start_written_as_index() {
    // z_(0)（添字を括弧で書いた形）と z_0（字句では z0）は同じ
    let a = mandelbrot(100);
    let b = rule("@escape(z_(0), 100)", MANDELBROT, &[("z0", 0.0)]).unwrap();
    for c in [0.26, 0.3, -2.1, 0.5] {
        assert_eq!(escape_at(&a, c, 0.1, 100, 2.0, 0), escape_at(&b, c, 0.1, 100, 2.0, 0));
    }
    // 回数をスライダーで書ける
    let n = rule("@escape(z_0, N)", MANDELBROT, &[("z0", 0.0), ("N", 50.0)]).unwrap();
    assert_eq!(n.max_iter, 50);
}

#[test]
fn mandelbrot_area() {
    // 256 × 256 画素の [−2, 0.5] × [−1.25, 1.25]、N = 1000・R = 2 で、脱出しない画素の数 × 画素の面積（計画を書くときに C で数えた値 1.5083）
    let m = mandelbrot(1000);
    let r = escape_raster(&m, [-2.0, 0.5, -1.25, 1.25], 256, 256, 1000, 2.0, 0);
    let inside = r.nu.iter().filter(|&&v| v < 0.0).count();
    let area = inside as f64 * (2.5 / 256.0) * (2.5 / 256.0);
    println!("脱出しない画素 {inside}、面積 {area:.5}");
    assert!((area - 1.5083).abs() < 0.002, "面積 {area}");
    // 上下に対称（実軸に対して。画素の中心は実軸をはさんで対称に並ぶ）
    let flipped = (0..256).all(|j| (0..256).all(|i| r.nu[j * 256 + i] == r.nu[(255 - j) * 256 + i]));
    assert!(flipped, "上下に対称でない");
}

#[test]
fn raster_layout() {
    // 画素 (i, j) は nu[j * w + i]、j = 0 が下端の行。値は画素の中心の escape_at と同じ
    let m = mandelbrot(64);
    let rect = [-2.0, 1.0, -1.0, 1.5];
    let (w, h) = (7, 5);
    let r = escape_raster(&m, rect, w, h, 64, 256.0, 2);
    assert_eq!(r.nu.len(), w * h);
    for j in 0..h {
        for i in 0..w {
            let x = rect[0] + (i as f64 + 0.5) * (rect[1] - rect[0]) / w as f64;
            let y = rect[2] + (j as f64 + 0.5) * (rect[3] - rect[2]) / h as f64;
            assert_eq!(f64::from(r.nu[j * w + i]), escape_at(&m, x, y, 64, 256.0, 2), "({i}, {j})");
        }
    }
}

#[test]
fn smooth_count_stays_near_the_integer_count() {
    // R = 256・d = 2 の ν は、整数の回数 n（同じ R）から [n − 0.01, n + 1] に入る（2.2 の式。|z_n| ≤ R² + |c| なので）
    let m = mandelbrot(256);
    let r_int = escape_raster(&m, [-2.5, 1.0, -1.3, 1.3], 64, 48, 256, 256.0, 0);
    let r_smooth = escape_raster(&m, [-2.5, 1.0, -1.3, 1.3], 64, 48, 256, 256.0, 2);
    let mut outside = 0;
    for (&n, &nu) in r_int.nu.iter().zip(&r_smooth.nu) {
        if n < 0.0 {
            assert_eq!(nu, -1.0);
            continue;
        }
        outside += 1;
        assert!(nu >= n - 0.01 && nu <= n + 1.0, "n = {n}・ν = {nu}");
    }
    assert!(outside > 1000);
}

#[test]
fn degrees() {
    let d = |rule_line: &str| {
        let r = rule("@escape(z_0, 10)", rule_line, &[("z0", 0.0)]).unwrap();
        degree(&r.step)
    };
    assert_eq!(d(MANDELBROT), 2);
    assert_eq!(d("z_(n+1) = z_(n)^3 + x + i y"), 3);
    assert_eq!(d("z_(n+1) = z_(n)^2 + 0.5 z_(n)^5 + x + i y"), 5);
    assert_eq!(d("z_(n+1) = exp(z_(n)) + x + i y"), 0);
}

#[test]
fn julia_with_coordinate_start() {
    // 初項に座標 z_0 = x + iy（D2）・c = −1 のジュリア集合
    let defs = "z_(n+1) = z_(n)^2 - 1\nz_0 = x + i y";
    let j = rule("@escape(z_0, 200)", defs, &[]).unwrap();
    // 0 → −1 → 0 → … は脱出しない。2 → 3 は 1 回目で脱出
    assert_eq!(escape_at(&j, 0.0, 0.0, 200, 2.0, 0), -1.0);
    assert_eq!(escape_at(&j, 2.0, 0.0, 200, 2.0, 0), 1.0);
    assert_eq!(escape_at(&j, 0.0, 3.0, 200, 2.0, 0), 0.0);
    // c をスライダーにしても同じ
    let jc = rule("@escape(z_0, 200)", "z_(n+1) = z_(n)^2 + c\nz_0 = x + i y", &[("c", -1.0)]).unwrap();
    assert_eq!(escape_at(&jc, 0.0, 0.0, 200, 2.0, 0), -1.0);
    assert_eq!(escape_at(&jc, 2.0, 0.0, 200, 2.0, 0), 1.0);
    // 初項の行そのものは描かず、説明は「初項（座標を使う）」
    assert_eq!(compile("z_0 = x + i y", defs, &[]).unwrap(), "初項 z_0（座標を使う）");
    assert_eq!(compile("z_(0) = x + i y", defs, &[]).unwrap(), "初項 z_0（座標を使う）");
    // 項を式に展開する道（|z_5| = 2 の陰関数）でも、座標の初項を使う
    assert!(compile("abs(z_(5)) = 2", defs, &[]).is_ok());
    // 軌道は 1 点から始めるので、座標の初項は使えない
    let e = compile("@orbit(z_0, 10)", defs, &[]).unwrap_err();
    assert!(e.contains("座標を使っています"), "{e}");
}

#[test]
fn escape_line_kind() {
    let k = compile("@escape(z_0, 1000)", MANDELBROT, &[("z0", 0.0)]).unwrap();
    assert!(k.starts_with("脱出時間（z の漸化式・1000 回まで・次数 2）"), "{k}");
    let k = compile("@escape(z_0, 100)", "z_(n+1) = exp(z_(n)) + x + i y", &[("z0", 0.0)]).unwrap();
    assert!(k.contains("次数なし"), "{k}");
}

#[test]
fn escape_errors() {
    let usage = "escape は z_{n+1} = (z_n の式) の形の漸化式で使えます";
    let err = |line: &str, defs: &str, list: &[(&str, f64)]| rule(line, defs, list).err().unwrap_or_default();
    // 2 つ前の項・添字 n・場合分け・1 つおきの規則
    assert_eq!(err("@escape(z_0, 10)", "z_(n+2) = z_(n+1)^2 + z_(n)", &[("z0", 0.0), ("z1", 0.0)]), usage);
    assert_eq!(err("@escape(z_0, 10)", "z_(n+1) = z_(n)^2 + 1/n", &[("z0", 0.0)]), usage);
    assert_eq!(err("@escape(z_0, 10)", "z_(2n) = z_(n)^2 + x", &[("z0", 0.0)]), usage);
    assert_eq!(err("@escape(z_0, 10)", "z_(n) = n^2", &[]), usage);
    // 初項が無い・回数の範囲・数列でない
    assert!(err("@escape(z_0, 10)", MANDELBROT, &[]).contains("初項 z_0 を定義してください"));
    assert!(err("@escape(z_0, 0)", MANDELBROT, &[("z0", 0.0)]).contains("1〜100000"));
    assert!(err("@escape(w_0, 10)", MANDELBROT, &[("z0", 0.0)]).contains("数列 w の定義"));
    assert!(err("@escape(z_0)", MANDELBROT, &[("z0", 0.0)]).contains("初項と最大の回数"));
    // 初項より後の項から始めてもよい（z₁ = z₀² + c は式になる）
    let r = rule("@escape(z_1, 1000)", MANDELBROT, &[("z0", 0.0)]).unwrap();
    assert_eq!(escape_at(&r, 1.0, 0.0, 1000, 2.0, 0), 2.0);
}

#[test]
fn large_subscripts_are_errors() {
    // z₁₀₀₀ を式に展開すると、式の木が深くなりすぎる（後の段の再帰でスタックがあふれる）。誤りの文にして、落ちない
    let e = compile("abs(z_(1000)) < 2", MANDELBROT, &[("z0", 0.0)]).unwrap_err();
    assert_eq!(e, "添字が大きすぎます（500 まで。くり返しの図は escape を使ってください）");
    assert!(compile("abs(z_(501)) < 2", MANDELBROT, &[("z0", 0.0)]).is_err());
    assert!(compile("abs(z_(500)) < 2", MANDELBROT, &[("z0", 0.0)]).is_ok());
    // 数になる項は今までどおり（深さの上限は記号の項だけ）
    assert!(compile("y = a_(1500) + x", "a_(n+1) = a_(n) + 1", &[("a1", 2.0)]).is_ok());
}

#[test]
fn mandelbrot_edge_sample_still_draws() {
    // 群「数列」のサンプル「マンデルブロ集合の縁 |z₂₀| = 2（2D）」: 陰関数の曲線として今までどおり描ける
    graph_core::definitions("z_(n+1)=z_(n)^2+x+i y");
    let m = graph_core::plot(
        "abs(z_(20)) = 2", &[-2.0, 2.0, -2.0, 2.0, -2.0, 2.0], 80, 24, "t", &[0.0, 5.0], "z0", &[0.0, 0.0], "", 3, &[0, 1, 2],
        &[0.0; 3], &[f64::NAN; 6], "", &[], 16, &[0.0; 10], &[0.0; 5], 0.0, 0, false, true, 1, false, 0,
    )
    .unwrap_or_else(|_| panic!("描けない"));
    assert_eq!(m.kind(), "陰関数の曲線");
    assert!(m.positions().len() > 300, "頂点 {}", m.positions().len() / 3);
}

/// 800 × 600 画素・N = 256 で 2 秒以内（ネイティブ。時間だけを測るので、ふだんは飛ばす。CLAUDE.md）
#[test]
#[cfg_attr(not(feature = "timing"), ignore = "timing")]
fn escape_raster_is_fast() {
    let m = mandelbrot(256);
    let t = std::time::Instant::now();
    let r = escape_raster(&m, [-2.5, 1.0, -1.3125, 1.3125], 800, 600, 256, 256.0, 2);
    let ms = t.elapsed().as_secs_f64() * 1000.0;
    let inside = r.nu.iter().filter(|&&v| v < 0.0).count();
    println!("800 × 600・N = 256: {ms:.0} ms（脱出しない画素 {inside}）");
    assert!(ms < 2000.0, "{ms} ms");
}

// ---- F2: 2D の画素ごとの脱出時間の図（GLSL の組み立て・予備の画像・1 点の値） ----

/// 定義の行 `defs` を入れて、行 `line` の GPU の GLSL を作る（`complex` は複素数のスライダーの名前）
fn f2_gpu(line: &str, defs: &str, list: &[(&str, f64, f64)], complex: &[&str]) -> Result<graph_core::fractal::EscapeGpu, String> {
    let p: Params = list.iter().map(|(k, re, im)| (k.to_string(), Complex64::new(*re, *im))).collect();
    let _d = graph_core::expand::install(graph_core::expand::Defs::parse(defs, &p));
    let complex: Vec<String> = complex.iter().map(|s| s.to_string()).collect();
    graph_core::fractal::escape_gpu_of_line(line, &p, &complex)
}

/// 2D 表示（flat）で行 `source` を描く（脱出半径は `radius`。0 なら既定）
fn f2_plot(source: &str, defs: &str, names: &str, values: &[f64], complex: &str, flat: bool, radius: f64) -> graph_core::MeshResult {
    graph_core::definitions(defs);
    if radius > 0.0 {
        graph_core::fractal_style(radius);
    }
    graph_core::plot(
        source, &[-2.5, 1.0, -1.25, 1.25, -2.0, 2.0], 80, 24, "t", &[0.0, 5.0], names, values, complex, 3, &[0, 1, 2],
        &[0.0; 3], &[f64::NAN; 6], "", &[], 16, &[0.0; 10], &[0.0; 5], 0.0, 0, false, flat, 1, false, 0,
    )
    .unwrap_or_else(|_| panic!("描けない: {source}"))
}

#[test]
fn escape_gpu_keeps_sliders_as_uniforms() {
    // ジュリア集合: 複素数のスライダー c は uniform の 2 つ（実部・虚部）。c を動かしても GLSL は同じ
    let julia = "z_(n+1) = z_(n)^2 + c\nz_0 = x + i y";
    let a = f2_gpu("@escape(z_0, 100)", julia, &[("c", -0.8, 0.156)], &["c"]).unwrap();
    let b = f2_gpu("@escape(z_0, 100)", julia, &[("c", 0.285, 0.01)], &["c"]).unwrap();
    let on_axis = f2_gpu("@escape(z_0, 100)", julia, &[("c", -1.0, 0.0)], &["c"]).unwrap();
    assert_eq!(a.glsl, b.glsl);
    assert_eq!(a.glsl, on_axis.glsl, "実軸の上に来ても、複素数のスライダーは 2 つのまま");
    assert_eq!(a.params, ["c", "c.im"]);
    assert_eq!(a.values, [-0.8, 0.156]);
    assert_eq!(b.values, [0.285, 0.01]);
    assert!(a.glsl.contains("uniform float uParam[2];"), "{}", a.glsl);
    assert!(a.glsl.contains("vec2 fStart(vec2 q)") && a.glsl.contains("vec2 fStep(vec2 z, vec2 q)"));
    // マンデルブロ集合: 初項のスライダー z0（実数）は 1 つ。回数のスライダー N は GLSL に入らない（uniform の回数の上限）
    let m1 = f2_gpu("@escape(z_0, N)", MANDELBROT, &[("z0", 0.0, 0.0), ("N", 50.0, 0.0)], &[]).unwrap();
    let m2 = f2_gpu("@escape(z_0, N)", MANDELBROT, &[("z0", 0.5, 0.0), ("N", 500.0, 0.0)], &[]).unwrap();
    assert_eq!(m1.glsl, m2.glsl);
    assert_eq!(m1.params, ["z0"]);
    assert_eq!(m2.values, [0.5]);
    // スライダーを使わない規則（定数の c・座標の初項）には uniform が無い
    let c = f2_gpu("@escape(z_0, 100)", "z_(n+1) = z_(n)^2 - 1\nz_0 = x + i y", &[], &[]).unwrap();
    assert!(c.params.is_empty() && !c.glsl.contains("uParam"), "{}", c.glsl);
}

#[test]
fn escape_gpu_rejects_special_functions() {
    // GPU に移せない関数（誤差関数）は Err（plot は予備の画像で描く）
    let e = f2_gpu("@escape(z_0, 50)", "z_(n+1) = erf(z_(n)) + x + i y", &[("z0", 0.0, 0.0)], &[]).unwrap_err();
    assert!(e.contains("GPU の描き方では使えません"), "{e}");
}

#[test]
fn escape_plot_returns_glsl_in_2d() {
    let defs = "z_(n+1)=z_(n)^2+x+i y";
    let m = f2_plot("@escape(z_0, 100)", defs, "z0", &[0.0, 0.0], "", true, 0.0);
    // [種類, N, R, d]。脱出半径の既定は 256（D3）
    assert_eq!(m.fractal_info(), [0.0, 100.0, 256.0, 2.0]);
    assert!(m.fractal_glsl().contains("vec2 fStep(vec2 z, vec2 q)"));
    assert_eq!(m.fractal_params(), "z0");
    assert!(m.fractal_raster_info().is_empty(), "GPU で描ける式に予備の画像は作らない");
    assert!(m.kind().starts_with("脱出時間（z の漸化式・100 回まで・次数 2）"), "{}", m.kind());
    assert!(!m.kind().contains("まだできません"), "{}", m.kind());
    // 脱出半径（fractal_style。その 1 回だけ効く）
    let m = f2_plot("@escape(z_0, 100)", defs, "z0", &[0.0, 0.0], "", true, 2.0);
    assert_eq!(m.fractal_info()[2], 2.0);
    let m = f2_plot("@escape(z_0, 100)", defs, "z0", &[0.0, 0.0], "", true, 0.0);
    assert_eq!(m.fractal_info()[2], 256.0);
    // 3D 表示では描かずに説明
    let m = f2_plot("@escape(z_0, 100)", defs, "z0", &[0.0, 0.0], "", false, 0.0);
    assert!(m.fractal_info().is_empty());
    assert!(m.kind().contains("脱出時間の図は 2D 表示で描きます"), "{}", m.kind());
    // ジュリア集合（複素数のスライダー c）: GLSL は c によらず、値だけが変わる
    let julia = "z_(n+1)=z_(n)^2+c\nz_0=x+i y";
    let a = f2_plot("@escape(z_0, 200)", julia, "c", &[-0.8, 0.156], "c", true, 0.0);
    let b = f2_plot("@escape(z_0, 200)", julia, "c", &[0.3, 0.5], "c", true, 0.0);
    assert_eq!(a.fractal_glsl(), b.fractal_glsl());
    assert_eq!(a.fractal_params(), "c,c.im");
    assert_eq!(b.fractal_values(), [0.3, 0.5]);
}

#[test]
fn escape_plot_fallback_image() {
    // GPU に移せない式は、表示範囲の予備の画像（CPU の基準の実装。約 400 × 300 画素）
    let defs = "z_(n+1)=erf(z_(n))*z_(n)+x+i y";
    let mut m = f2_plot("@escape(z_0, 30)", defs, "z0", &[0.0, 0.0], "", true, 0.0);
    assert!(m.fractal_glsl().is_empty());
    assert!(m.kind().contains("粗い画像で描きます"), "{}", m.kind());
    let info = m.fractal_raster_info();
    let (w, h) = (info[0] as usize, info[1] as usize);
    assert_eq!(&info[2..], &[-2.5, 1.0, -1.25, 1.25]);
    assert!((w * h).abs_diff(120_000) < 2_000 && (w as f64 / h as f64 - 3.5 / 2.5).abs() < 0.02, "{w} × {h}");
    let nu = m.take_fractal_raster();
    assert_eq!(nu.len(), w * h);
    // 画素の値は基準の実装と同じ
    let r = rule("@escape(z_0, 30)", defs, &[("z0", 0.0)]).unwrap();
    let d = degree(&r.step);
    let raster = escape_raster(&r, [-2.5, 1.0, -1.25, 1.25], w, h, 30, 256.0, d);
    assert_eq!(nu, raster.nu);
}

#[test]
fn escape_pick_value() {
    // カーソルの下の点: [n, ν, N]。c = 1・R = 2 は n = 3（F0 と同じ数え方）、c = −1 は脱出しない
    graph_core::definitions(MANDELBROT);
    let v = graph_core::escape_pick("@escape(z_0, 1000)", "z0", &[0.0, 0.0], 1.0, 0.0, 2.0);
    assert_eq!(v[0], 3.0);
    assert_eq!(v[2], 1000.0);
    assert!((v[1] - escape_at(&mandelbrot(1000), 1.0, 0.0, 1000, 2.0, 2)).abs() < 1e-6, "{v:?}");
    graph_core::definitions(MANDELBROT);
    assert_eq!(graph_core::escape_pick("@escape(z_0, 1000)", "z0", &[0.0, 0.0], -1.0, 0.0, 256.0), [-1.0, -1.0, 1000.0]);
    // escape の行でなければ空
    graph_core::definitions(MANDELBROT);
    assert!(graph_core::escape_pick("x + y", "z0", &[0.0, 0.0], 0.0, 0.0, 256.0).is_empty());
}
