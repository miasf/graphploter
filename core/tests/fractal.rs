//! 式から描くフラクタル（文書 3 `docs/plan-fractal-hyperbolic.md`）の物差し。
//! F0: 脱出時間の基準の実装（CPU）・`@escape(z_0, N)`・座標を使う初項 `z_0 = x + iy`・大きな添字の誤り
//! F2: 2D の画素ごとの脱出時間の図（GLSL の組み立て・スライダーの uniform・予備の画像・1 点の値）
//! I4: 次元を測る（ボックス計数・相似次元）
//! F5: 反復の写像で点の群を動かす（基準の軌道・動きの見せ方の CPU の道）
//! F6: 一般化ニュートン法と収束の図（緩和係数 a・2 変数のニュートン法・converge）
//! F7: 漸化式の広げ方（組の状態・2 項の漸化式・定義の行を描かない・臨界点の案内）
//! F8: 色の付け方（塗り方の値: 周期・罠・縞・偏角の 2 色・領域の種類・1 次の収束でも続く回数）
//! I3: 3D のフラクタル（メンガーのスポンジの体積・メッシュ、マンデルバルブの距離の見積もりが大きすぎないこと、光線 1 本）
//! I2: 用意したフラクタル（サンプルの群「フラクタル」の式が、スライダーの下端・上端で描けること。L システムの 1 歩の長さ・n の上限を外したこと）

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
    let m = mandelbrot(1000);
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
    let usage = "escape は z_{n+1} = (z_n の式) か (z_n・z_{n-1} の式) の形の漸化式で使えます";
    let err = |line: &str, defs: &str, list: &[(&str, f64)]| rule(line, defs, list).err().unwrap_or_default();
    // 3 つ前の項・添字 n・場合分け・1 つおきの規則（2 つ前の項は F7 から使える: 状態は (z_n, z_{n−1})）
    assert_eq!(err("@escape(z_0, 10)", "z_(n+3) = z_(n+2)^2 + z_(n)", &[("z0", 0.0), ("z1", 0.0), ("z2", 0.0)]), usage);
    assert!(rule("@escape(z_0, 10)", "z_(n+2) = z_(n+1)^2 + z_(n)", &[("z0", 0.0), ("z1", 0.0)]).unwrap().wide.is_some());
    assert_eq!(err("@escape(z_0, 10)", "z_(n+1) = z_(n)^2 + 1/n", &[("z0", 0.0)]), usage);
    assert_eq!(err("@escape(z_0, 10)", "z_(2n) = z_(n)^2 + x", &[("z0", 0.0)]), usage);
    assert_eq!(err("@escape(z_0, 10)", "z_(n) = n^2", &[]), usage);
    // 初項が無い・回数の範囲・数列でない
    assert!(err("@escape(z_0, 10)", MANDELBROT, &[]).contains("初項 z_0 を定義してください"));
    assert!(err("@escape(z_0, 0)", MANDELBROT, &[("z0", 0.0)]).contains("1 以上の整数"));
    // 回数に上限は付けない（文書 3 の K4）。32 ビットの整数に入らない回数だけ誤り
    assert_eq!(rule("@escape(z_0, 200000)", MANDELBROT, &[("z0", 0.0)]).unwrap().max_iter, 200_000);
    assert_eq!(rule("@escape(z_0, 4294967295)", MANDELBROT, &[("z0", 0.0)]).unwrap().max_iter, u32::MAX);
    assert!(err("@escape(z_0, 4294967296)", MANDELBROT, &[("z0", 0.0)]).contains("4294967295 までです"));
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
    let m = mandelbrot(1000);
    let t = std::time::Instant::now();
    let r = escape_raster(&m, [-2.5, 1.0, -1.3125, 1.3125], 800, 600, 256, 256.0, 2);
    let ms = t.elapsed().as_secs_f64() * 1000.0;
    let inside = r.nu.iter().filter(|&&v| v < 0.0).count();
    println!("800 × 600・N = 256: {ms:.0} ms（脱出しない画素 {inside}）");
    assert!(ms < 2000.0, "{ms} ms");
}

// ---- I0: L システム ----

use graph_core::equation::{compile_with, Plot, Space};
use graph_core::lsystem::{expand as lsystem_expand, lsystem_of_line, segment_count, turtle, LSystem, MAX_LEN, MAX_SEGMENTS};

const KOCH: &str = r#"@lsystem("F", "F=F+F--F+F", 60^(°), n)"#;
const DRAGON: &str = r#"@lsystem("FX", "X=X+YF+,Y=-FX-Y", 90°, n)"#;
const HILBERT: &str = r#"@lsystem("A", "A=+BF-AFA-FB+,B=-AF+BFB+FA-", 90^(°), n)"#;

/// 行を描いた折れ線の点（NaN で切ったもの）
fn lsystem_points(line: &str, list: &[(&str, f64)]) -> Result<Vec<[f64; 3]>, String> {
    let p = params(list);
    let _d = graph_core::expand::install(graph_core::expand::Defs::parse(line, &p));
    match compile_with(line, &p, &Space::standard())? {
        Plot::Points { points, line: true, .. } => Ok(points),
        _ => Err("線にならない".into()),
    }
}

/// 折れ線の線分（端の点を 10⁻⁶ で丸めた組。向きは問わない）
fn segments(pts: &[[f64; 3]]) -> Vec<((i64, i64), (i64, i64))> {
    let key = |p: &[f64; 3]| ((p[0] * 1e6).round() as i64, (p[1] * 1e6).round() as i64);
    pts.windows(2)
        .filter(|w| !w[0][0].is_nan() && !w[1][0].is_nan())
        .map(|w| {
            let (a, b) = (key(&w[0]), key(&w[1]));
            if a < b { (a, b) } else { (b, a) }
        })
        .collect()
}

#[test]
fn koch_curve() {
    let pts = lsystem_points(KOCH, &[("n", 4.0)]).unwrap();
    assert_eq!(segment_count(&pts), 256);
    // 1 本の折れ線（切れ目なし）で、両端の距離は 3⁴ = 81
    assert!(pts.iter().all(|p| p[0].is_finite() && p[1].is_finite() && p[2] == 0.0));
    let (a, b) = (pts[0], pts[pts.len() - 1]);
    let d = ((b[0] - a[0]).powi(2) + (b[1] - a[1]).powi(2)).sqrt();
    assert!((d - 81.0).abs() < 1e-9, "{d}");
    assert_eq!(graph_core::expand::kind_label().unwrap_or_default(), "L システム（4 回・線分 256 本）");
    // n はスライダー。n = 0 は初めの文字列 F そのもの（線分 1 本）
    assert_eq!(segment_count(&lsystem_points(KOCH, &[("n", 2.0)]).unwrap()), 16);
    assert_eq!(segment_count(&lsystem_points(KOCH, &[("n", 0.0)]).unwrap()), 1);
}

#[test]
fn dragon_curve() {
    let pts = lsystem_points(DRAGON, &[("n", 10.0)]).unwrap();
    let segs = segments(&pts);
    assert_eq!(segs.len(), 1024);
    // 同じ線分を 2 回通らない（角では接するが、辺は重ならない）
    let mut sorted = segs.clone();
    sorted.sort();
    sorted.dedup();
    assert_eq!(sorted.len(), 1024);
}

#[test]
fn hilbert_curve() {
    let pts = lsystem_points(HILBERT, &[("n", 5.0)]).unwrap();
    // 切れ目の無い 1 本の折れ線で、32 × 32 の格子の点を 1 回ずつ通る
    assert_eq!(pts.len(), 1024);
    let mut cells: Vec<(i64, i64)> = pts
        .iter()
        .map(|p| {
            let (x, y) = (p[0].round(), p[1].round());
            assert!((p[0] - x).abs() < 1e-9 && (p[1] - y).abs() < 1e-9, "格子の点でない {p:?}");
            (x as i64, y as i64)
        })
        .collect();
    cells.sort();
    cells.dedup();
    assert_eq!(cells.len(), 1024);
    let (x0, x1) = (cells.iter().map(|c| c.0).min().unwrap(), cells.iter().map(|c| c.0).max().unwrap());
    let (y0, y1) = (cells.iter().map(|c| c.1).min().unwrap(), cells.iter().map(|c| c.1).max().unwrap());
    assert_eq!((x1 - x0, y1 - y0), (31, 31));
}

#[test]
fn branches_and_moves() {
    // [ ] で枝分かれ（戻ると線を切る）、f は進むだけ、| は向きを反対に
    let ls = LSystem::new("F[+F]F", "", std::f64::consts::FRAC_PI_2).unwrap();
    let pts = turtle(&lsystem_expand(&ls, 3, MAX_LEN).unwrap(), ls.angle, MAX_SEGMENTS).unwrap();
    assert_eq!(segment_count(&pts), 3);
    assert_eq!(pts.iter().filter(|p| p[0].is_nan()).count(), 1);
    assert!((pts.last().unwrap()[0] - 2.0).abs() < 1e-12);
    let ls = LSystem::new("FfF|F", "", 1.0).unwrap();
    let pts = turtle(&ls.axiom, ls.angle, MAX_SEGMENTS).unwrap();
    assert_eq!(segment_count(&pts), 3);
    // 最後の F は向きを反対にして 1 歩戻る: x = 3 → 2
    let last = pts.last().unwrap();
    assert!((last[0] - 2.0).abs() < 1e-12 && last[1].abs() < 1e-12, "{last:?}");
    // 数えた長さ・線分は、作った文字列と同じ
    let ls = LSystem::new("FX", "X=X+YF+,Y=-FX-Y", 1.0).unwrap();
    let s = lsystem_expand(&ls, 7, MAX_LEN).unwrap();
    assert_eq!(ls.counts(7), (s.len() as u64, s.iter().filter(|&&c| c == b'F').count() as u64));
}

#[test]
fn lsystem_too_large_is_an_error_quickly() {
    // コッホ曲線の n = 15（線分 4¹⁵ ≈ 10⁹ 本）は、作る前に数えて誤りにする（固まらない）
    let t = std::time::Instant::now();
    let e = lsystem_points(KOCH, &[("n", 15.0)]).unwrap_err();
    assert_eq!(e, "L システムの線が多すぎます（n を小さく）");
    assert!(t.elapsed().as_secs_f64() < 1.0, "{:?}", t.elapsed());
    // 線分 4⁹ = 262,144 本は描ける・4¹⁰ は上限 50 万本を超える
    assert_eq!(segment_count(&lsystem_points(KOCH, &[("n", 9.0)]).unwrap()), 262_144);
    assert!(lsystem_points(KOCH, &[("n", 10.0)]).is_err());
    // 線を引かない文字だけが増えても、長さの上限 400 万で止める
    assert!(lsystem_points(r#"@lsystem("X", "X=XXXX", 90°, 12)"#, &[]).unwrap_err().contains("多すぎます"));
}

#[test]
fn lsystem_errors() {
    let err = |line: &str| lsystem_points(line, &[]).unwrap_err();
    // n の上限 15 は外した（文書 3 の I2。lsystem_step_and_no_cap_on_n）。整数でない・負は誤り
    assert!(err(r#"@lsystem("F", "F=F+F", 60°, 1.5)"#).contains("0 以上の整数"));
    assert!(err(r#"@lsystem("F", "F=F+F", 60°, -1)"#).contains("0 以上の整数"));
    assert!(err(r#"@lsystem("F", "FF=F+F", 60°, 2)"#).contains("1 文字=置き換える文字列"));
    assert!(err(r#"@lsystem("F", "F+F", 60°, 2)"#).contains("1 文字=置き換える文字列"));
    assert!(err(r#"@lsystem("F", "F=F,F=G", 60°, 2)"#).contains("F の規則が 2 つ"));
    assert!(err(r#"@lsystem("F]", "", 60°, 0)"#).contains("対応する ["));
    assert!(err(r#"@lsystem("", "F=F", 60°, 0)"#).contains("初めの文字列が空"));
    assert!(err(r#"@lsystem("Fあ", "", 60°, 0)"#).contains("使えない文字"));
    assert!(err(r#"@lsystem(F, "F=F", 60°, 0)"#).contains("文字列で書いて"));
    assert!(err(r#"@lsystem("F", "F=F", "60", 0)"#).contains("数で書いて"));
    assert!(err(r#"@lsystem("F", "F=F", 60°)"#).contains("lsystem(\"F\""));
    // 規則の末尾の , と空白は気にしない・規則が無くてもよい
    assert_eq!(segment_count(&lsystem_points(r#"@lsystem("F", " F = F+F , ", 60°, 3)"#, &[]).unwrap()), 8);
    assert_eq!(segment_count(&lsystem_points(r#"@lsystem("FF", "", 60°, 3)"#, &[]).unwrap()), 2);
    // 角度はパラメータで書ける
    let (ls, n) = lsystem_of_line(r#"@lsystem("F", "F=F+F", a°, 2)"#, &params(&[("a", 30.0)])).unwrap();
    assert!((ls.angle - std::f64::consts::PI / 6.0).abs() < 1e-15 && n == 2);
}

#[test]
fn strings_only_in_lsystem() {
    // 文字列は lsystem の引数の外では使えない
    for line in [r#"y = "F""#, r#""F""#, r#"y = sin("F")"#, r#"f(x) = "F""#] {
        let e = compile(line, "", &[]).unwrap_err();
        assert!(e.contains("文字列はここでは使えません"), "{line}: {e}");
    }
    assert!(compile(r#"y = "F"#, "", &[]).unwrap_err().contains("閉じる \""));
    // 規則の中の = を、定義の行と読まない（画面は描く行も定義の一覧に入れて渡す）
    let line = r#"@lsystem("F", "F=F+F--F+F", 60°, 1)"#;
    let p = params(&[]);
    let defs = graph_core::expand::Defs::parse(&format!("g(x) = x^2\n{line}"), &p);
    assert_eq!(defs.names(), vec!["g".to_string()]);
}

#[test]
fn degrees_in_ordinary_expressions() {
    // 度 30^(°)・30°（LaTeX の 30^{\circ}）は 30·π/180（D4）
    for src in ["sin 30^(°)", "sin(30°)", "sin(30^°)"] {
        let e = graph_core::parser::parse(src).unwrap();
        let p = params(&[]);
        let prog = graph_core::eval::Program::compile_with(&graph_core::expand::expand(&e, &p).unwrap(), &[], &p).unwrap();
        let mut o = [Complex64::new(0.0, 0.0)];
        prog.eval_batch(&[], &mut o);
        assert!((o[0].re - 0.5).abs() < 1e-15 && o[0].im == 0.0, "{src}: {}", o[0]);
    }
}

#[test]
fn lsystem_through_plot() {
    // 画面と同じ道（definitions に描く行も入れる・2D 表示）で、点と線になる
    let line = r#"@lsystem("F", "F=F+F--F+F", 60^(°), 3)"#;
    graph_core::definitions(line);
    let m = graph_core::plot(
        line, &[-2.0, 2.0, -2.0, 2.0, -2.0, 2.0], 80, 24, "t", &[0.0, 5.0], "", &[], "", 3, &[0, 1, 2],
        &[0.0; 3], &[f64::NAN; 6], "", &[], 16, &[0.0; 10], &[0.0; 5], 0.0, 0, false, true, 1, false, 0,
    )
    .unwrap_or_else(|_| panic!("描けない"));
    assert!(m.kind().starts_with("L システム（3 回・線分 64 本）"), "{}", m.kind());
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
    // GPU に移せない式は、表示範囲の予備の画像（CPU の基準の実装。約 400 × 300 画素を上限に、約 1 秒に収まる画素の数。F4 で時間で決めるようにした）
    let defs = "z_(n+1)=erf(z_(n))*z_(n)+x+i y";
    let mut m = f2_plot("@escape(z_0, 30)", defs, "z0", &[0.0, 0.0], "", true, 0.0);
    assert!(m.fractal_glsl().is_empty());
    assert!(m.kind().contains("粗い画像で描きます"), "{}", m.kind());
    let info = m.fractal_raster_info();
    let (w, h) = (info[0] as usize, info[1] as usize);
    assert_eq!(&info[2..], &[-2.5, 1.0, -1.25, 1.25]);
    assert!(w * h <= 122_000 && w * h >= 300 && (w as f64 / h as f64 - 3.5 / 2.5).abs() < 0.1, "{w} × {h}");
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

// ---- I1: IFS（写像の並びの点群） ----

use graph_core::ifs::{chaos_game, ifs_of_line, level_points, similarity_ratios, Ifs, SEED};

/// シェルピンスキーの三角形の頂点 v₀ = (0, 0)・v₁ = (1, 0)・v₂ = (1/2, √3/2) と、写像 p ↦ (p + v_k)/2
const SIERPINSKI: &str = "f(x, y) = (x/2, y/2)\ng(x, y) = ((x + 1)/2, y/2)\nh(x, y) = ((x + 1/2)/2, (y + sqrt(3)/2)/2)";
/// バーンズリーのシダ（茎の写像 f₁ は行列式 0）
const FERN: &str = "f_1(x, y) = (0, 0.16 y)\nf_2(x, y) = (0.85 x + 0.04 y, -0.04 x + 0.85 y + 1.6)\nf_3(x, y) = (0.2 x - 0.26 y, 0.23 x + 0.22 y + 1.6)\nf_4(x, y) = (-0.15 x + 0.28 y, 0.26 x + 0.24 y + 0.44)";

/// 定義の行 `defs` を入れて、行 `line` の写像の並びと深さを作る
fn ifs(line: &str, defs: &str, list: &[(&str, f64)]) -> Result<(Ifs, Option<u32>), String> {
    let p = params(list);
    let _d = graph_core::expand::install(graph_core::expand::Defs::parse(defs, &p));
    ifs_of_line(line, &p)
}

/// 行を描いた点（画面と同じく、定義の一覧に描く行も入れる）
fn ifs_points(line: &str, defs: &str, list: &[(&str, f64)]) -> Result<Vec<[f64; 3]>, String> {
    let p = params(list);
    let _d = graph_core::expand::install(graph_core::expand::Defs::parse(&format!("{defs}\n{line}"), &p));
    match compile_with(line, &p, &Space::standard())? {
        Plot::Points { points, line: false, .. } => Ok(points),
        _ => Err("点にならない".into()),
    }
}

const SQRT3_2: f64 = 0.866_025_403_784_438_6;

/// 三角形 v₀ v₁ v₂ の中か（重心座標が −eps 以上）
fn in_triangle(p: &[f64; 3], eps: f64) -> bool {
    let b2 = p[1] / SQRT3_2;
    let b1 = p[0] - 0.5 * b2;
    let b0 = 1.0 - b1 - b2;
    b0 >= -eps && b1 >= -eps && b2 >= -eps && p[2] == 0.0
}

#[test]
fn sierpinski_depth() {
    let pts = ifs_points("@ifs(f, g, h, 6)", SIERPINSKI, &[]).unwrap();
    assert_eq!(pts.len(), 729);
    assert_eq!(graph_core::expand::kind_label().unwrap_or_default(), "IFS（写像 3 個・深さ 6・729 点）");
    // 始点は f の不動点 v₀。深さ 6 の点は Σ v_{i_k}/2^k（729 個の小さな三角形の v₀ の角）
    let v = [[0.0, 0.0], [1.0, 0.0], [0.5, SQRT3_2]];
    let mut want: Vec<[f64; 2]> = vec![[0.0, 0.0]];
    for _ in 0..6 {
        want = want.iter().flat_map(|p| v.iter().map(move |q| [(p[0] + q[0]) / 2.0, (p[1] + q[1]) / 2.0])).collect();
    }
    let key = |p: [f64; 2]| ((p[0] * 1e9).round() as i64, (p[1] * 1e9).round() as i64);
    let mut a: Vec<_> = pts.iter().map(|p| key([p[0], p[1]])).collect();
    a.sort();
    a.dedup();
    assert_eq!(a.len(), 729, "重なった点がある");
    for p in &pts {
        let d = want.iter().map(|q| (p[0] - q[0]).hypot(p[1] - q[1])).fold(f64::INFINITY, f64::min);
        assert!(d < 1e-12, "{p:?} は頂点から {d}");
    }
    // 深さ 0 は始点だけ。深さはスライダーで書ける
    assert_eq!(ifs_points("@ifs(f, g, h, 0)", SIERPINSKI, &[]).unwrap().len(), 1);
    assert_eq!(ifs_points("@ifs(f, g, h, n)", SIERPINSKI, &[("n", 3.0)]).unwrap().len(), 27);
}

#[test]
fn sierpinski_chaos_game() {
    let pts = ifs_points("@ifs(f, g, h)", SIERPINSKI, &[]).unwrap();
    assert_eq!(pts.len(), 100_000);
    assert_eq!(graph_core::expand::kind_label().unwrap_or_default(), "IFS（写像 3 個・カオス・ゲーム 100000 点）");
    assert!(pts.iter().all(|p| in_triangle(p, 1e-9)), "三角形の外の点がある");
    // 真ん中の穴（頂点が辺の中点の三角形の内側）には入らない
    let hole = |p: &[f64; 3]| {
        let q = [2.0 * (p[0] - 0.25), 2.0 * p[1], 0.0];
        // 真ん中の逆さの三角形は、上下を返すと v₀ v₁ v₂ の半分
        let r = [q[0], SQRT3_2 - q[1], 0.0];
        in_triangle(&r, -1e-3)
    };
    assert_eq!(pts.iter().filter(|p| hole(p)).count(), 0);
    // 3 つの写像がほぼ同じ割合で選ばれる（行列式が同じ）: 3 つの角の小さな三角形に 1/3 ずつ
    let low_left = pts.iter().filter(|p| p[0] + p[1] / (2.0 * SQRT3_2) < 0.5 && p[1] < SQRT3_2 / 2.0).count();
    assert!((low_left as f64 / 1e5 - 1.0 / 3.0).abs() < 0.01, "{low_left}");
}

#[test]
fn chaos_game_is_reproducible() {
    let a = ifs_points("@ifs(f_1, f_2, f_3, f_4)", FERN, &[]).unwrap();
    let b = ifs_points("@ifs(f_1, f_2, f_3, f_4)", FERN, &[]).unwrap();
    assert_eq!(a.len(), b.len());
    assert!(a.iter().zip(&b).all(|(p, q)| p.iter().zip(q).all(|(x, y)| x.to_bits() == y.to_bits())), "同じ式で点が違う");
    // 種を変えると違う列
    let (f, _) = ifs("@ifs(f, g, h)", SIERPINSKI, &[]).unwrap();
    let c = chaos_game(&f, 2000, SEED).unwrap();
    let d = chaos_game(&f, 2000, SEED + 1).unwrap();
    assert_ne!(c, d);
}

#[test]
fn fern_weights() {
    let (f, depth) = ifs("@ifs(f_1, f_2, f_3, f_4)", FERN, &[]).unwrap();
    assert_eq!((f.len(), f.dim, depth), (4, 2, None));
    // 選ぶ重みはヤコビ行列式の絶対値に比例（0、0.7241、0.1038、0.1088）。茎の f₁ も最小 1% は選ぶ
    let w = f.weights();
    let raw = [0.01, 0.7241 / 0.9367, 0.1038 / 0.9367, 0.1088 / 0.9367];
    let s: f64 = raw.iter().sum();
    for (a, b) in w.iter().zip(raw) {
        assert!((a - b / s).abs() < 1e-6, "{w:?}");
    }
    // 茎（x = 0、0 ≤ y ≤ 0.16 × 10）の点もある。シダは −2.2 < x < 2.7、0 ≤ y < 10 に収まる
    let pts = chaos_game(&f, 100_000, SEED).unwrap();
    let stem = pts.iter().filter(|p| p[0] == 0.0).count();
    assert!(stem > 500 && stem < 1500, "{stem}");
    assert!(pts.iter().all(|p| p[0] > -2.2 && p[0] < 2.7 && p[1] >= 0.0 && p[1] < 10.0));
}

#[test]
fn one_and_three_dimensions() {
    // カントール集合（1 次元。横の座標に置く）: 深さ 5 で 32 点、どれも 3⁵ 倍すると整数で、3 進の 1 の桁が無い
    let cantor = "f(x) = x/3\ng(x) = x/3 + 2/3";
    let pts = ifs_points("@ifs(f, g, 5)", cantor, &[]).unwrap();
    assert_eq!(pts.len(), 32);
    assert_eq!(graph_core::expand::kind_label().unwrap_or_default(), "IFS（1 次元・写像 2 個・深さ 5・32 点）");
    for p in &pts {
        assert!(p[1] == 0.0 && p[2] == 0.0);
        let k = p[0] * 243.0;
        assert!((k - k.round()).abs() < 1e-9, "{p:?}");
        let mut k = k.round() as i64;
        for _ in 0..5 {
            assert_ne!(k % 3, 1, "{p:?}");
            k /= 3;
        }
    }
    // シェルピンスキーの四面体（3 次元）: カオス・ゲームの点が四面体の中
    let tetra = "a(x, y, z) = (x/2, y/2, z/2)\nb(x, y, z) = ((x + 1)/2, y/2, z/2)\nc(x, y, z) = (x/2, (y + 1)/2, z/2)\nd(x, y, z) = (x/2, y/2, (z + 1)/2)";
    let pts = ifs_points("@ifs(a, b, c, d)", tetra, &[]).unwrap();
    assert_eq!(graph_core::expand::kind_label().unwrap_or_default(), "IFS（3 次元・写像 4 個・カオス・ゲーム 100000 点）");
    assert!(pts.iter().all(|p| p.iter().all(|&v| v >= -1e-12) && p.iter().sum::<f64>() <= 1.0 + 1e-12));
    assert_eq!(ifs_points("@ifs(a, b, c, d, 4)", tetra, &[]).unwrap().len(), 256);
}

#[test]
fn similarity() {
    let (f, _) = ifs("@ifs(f, g, h)", SIERPINSKI, &[]).unwrap();
    let r = similarity_ratios(&f).unwrap();
    assert!(r.iter().all(|r| (r - 0.5).abs() < 1e-9), "{r:?}");
    // 回転を含む相似（1/√2 倍して 45° 回す）・鏡映も相似。縮小率 1/√2
    let rot = "f(x, y) = ((x - y)/2, (x + y)/2)\ng(x, y) = ((x + y)/2 + 1/2, (x - y)/2)";
    let (f, _) = ifs("@ifs(f, g)", rot, &[]).unwrap();
    let r = similarity_ratios(&f).unwrap();
    assert!(r.iter().all(|r| (r - std::f64::consts::FRAC_1_SQRT_2).abs() < 1e-9), "{r:?}");
    // シダ（縦横で縮み方が違う）・非線形の写像は相似でない
    let (f, _) = ifs("@ifs(f_1, f_2, f_3, f_4)", FERN, &[]).unwrap();
    assert!(similarity_ratios(&f).is_none());
    let (f, _) = ifs("@ifs(f, g)", "f(x, y) = (x/2, y/2)\ng(x, y) = (x^2/2 + 1/2, y/2)", &[]).unwrap();
    assert!(similarity_ratios(&f).is_none());
    // 1 次元のカントール集合は 1/3
    let (f, _) = ifs("@ifs(f, g)", "f(x) = x/3\ng(x) = 2/3 - x/3", &[]).unwrap();
    assert_eq!(similarity_ratios(&f).map(|r| r.iter().map(|v| (v * 3.0).round()).collect::<Vec<_>>()), Some(vec![1.0, 1.0]));
}

#[test]
fn ifs_errors() {
    let err = |line: &str, defs: &str, list: &[(&str, f64)]| ifs_points(line, defs, list).unwrap_err();
    // 深さの点が多すぎる（3¹³ > 10⁶）は、作る前に誤り（すぐ返る）
    let t = std::time::Instant::now();
    assert_eq!(err("@ifs(f, g, h, 13)", SIERPINSKI, &[]), "IFS の点が多すぎます（深さ n を小さく）");
    assert!(t.elapsed().as_secs_f64() < 0.5);
    assert_eq!(ifs_points("@ifs(f, g, h, 12)", SIERPINSKI, &[]).unwrap().len(), 531_441);
    assert!(err("@ifs(f, g, h, 1.5)", SIERPINSKI, &[]).contains("0〜64 の整数"));
    assert!(err("@ifs(f, g, h, -1)", SIERPINSKI, &[]).contains("0〜64 の整数"));
    // 引数の数の違う写像が混ざる
    assert!(err("@ifs(f, k)", "f(x, y) = (x/2, y/2)\nk(x) = x/3", &[]).contains("そろっていません"));
    // 値の数が引数と違う
    assert!(err("@ifs(f)", "f(x, y) = x/2", &[]).contains("2 個の組"));
    // 定義していない名前
    // 最後の名前は、深さのスライダーにもなる（画面はこの文でスライダーを足すボタンを出す）
    assert!(err("@ifs(f, g, q)", SIERPINSKI, &[]).starts_with("変数 'q' はここでは使えません（IFS の深さ n ならスライダーに"));
    assert!(err("@ifs(f, q, h)", SIERPINSKI, &[]).contains("q が関数として定義されていません"));
    assert!(err("@ifs(2)", SIERPINSKI, &[]).contains("ifs(f, g, h)"));
    // 縮まない写像は始点が求まらない
    assert!(err("@ifs(f)", "f(x, y) = (3 x + 1, y)", &[]).contains("始点が求まりません"));
}

#[test]
fn ifs_parameters() {
    // 写像の中のパラメータ（スライダー）も使える。r = 1/3 で 2 つの写像 → カントール集合の深さ 2 は 4 点
    let defs = "f(x) = r x\ng(x) = r x + 1 - r";
    let pts = ifs_points("@ifs(f, g, 2)", defs, &[("r", 1.0 / 3.0)]).unwrap();
    let mut xs: Vec<f64> = pts.iter().map(|p| (p[0] * 9.0).round()).collect();
    xs.sort_by(f64::total_cmp);
    assert_eq!(xs, vec![0.0, 2.0, 6.0, 8.0]);
    // 合成 h = f ∘ g も写像にできる
    let pts = ifs_points("@ifs(f, k, 1)", "f(x) = x/3\ng(x) = x/3 + 2/3\nk = f ∘ g", &[]).unwrap();
    assert_eq!(pts.len(), 2);
}

#[test]
fn ifs_through_plot() {
    // 画面と同じ道（definitions に描く行も入れる・2D 表示）。点の数は ifs_style（次の plot の 1 回だけ）
    let line = "@ifs(f, g, h)";
    let run = || {
        graph_core::definitions(&format!("{SIERPINSKI}\n{line}"));
        graph_core::plot(
            line, &[-2.0, 2.0, -2.0, 2.0, -2.0, 2.0], 80, 24, "t", &[0.0, 5.0], "", &[], "", 3, &[0, 1, 2],
            &[0.0; 3], &[f64::NAN; 6], "", &[], 16, &[0.0; 10], &[0.0; 5], 0.0, 0, false, true, 1, false, 0,
        )
        .unwrap_or_else(|_| panic!("描けない"))
    };
    graph_core::ifs_style(5000);
    assert_eq!(run().kind(), "IFS（写像 3 個・カオス・ゲーム 5000 点）");
    assert_eq!(run().kind(), "IFS（写像 3 個・カオス・ゲーム 100000 点）");
    // 上限は置かない（2026-12-11 に利用者が決めた。前は 100 万で切っていた）
    graph_core::ifs_style(1_500_000);
    assert_eq!(run().kind(), "IFS（写像 3 個・カオス・ゲーム 1500000 点）");
}

/// カオス・ゲームの 10 万点で 100 ms 以内（ネイティブ。時間だけを測るので、ふだんは飛ばす。CLAUDE.md）
#[test]
#[cfg_attr(not(feature = "timing"), ignore = "timing")]
fn chaos_game_is_fast() {
    let (f, _) = ifs("@ifs(f_1, f_2, f_3, f_4)", FERN, &[]).unwrap();
    let t = std::time::Instant::now();
    let pts = chaos_game(&f, 100_000, SEED).unwrap();
    let ms = t.elapsed().as_secs_f64() * 1000.0;
    println!("シダの 10 万点: {ms:.1} ms");
    assert_eq!(pts.len(), 100_000);
    assert!(ms < 100.0, "{ms} ms");
}

// ---- F3: ニュートン法の図（根を探す・基準の実装・GLSL・押した点の値） ----

use graph_core::fractal::{newton_at, newton_gpu_of_line, newton_raster, newton_roots, newton_rule_of_line, newton_values, NewtonRule};

const CUBIC: &str = "f(z) = z^3 - 1";

/// 定義の行 `defs` を入れて、行 `line`（`@newton(…)`）の規則を作る
fn f3_rule(line: &str, defs: &str, list: &[(&str, f64)]) -> Result<NewtonRule, String> {
    let p = params(list);
    let _d = graph_core::expand::install(graph_core::expand::Defs::parse(defs, &p));
    newton_rule_of_line(line, &p)
}

/// 2D 表示（flat）で行 `source` を描く（表示範囲 [−2, 2]²）
fn f3_plot(source: &str, defs: &str, names: &str, values: &[f64], flat: bool) -> graph_core::MeshResult {
    graph_core::definitions(&format!("{defs}\n{source}"));
    graph_core::plot(
        source, &[-2.0, 2.0, -2.0, 2.0, -2.0, 2.0], 80, 24, "t", &[0.0, 5.0], names, values, "", 3, &[0, 1, 2],
        &[0.0; 3], &[f64::NAN; 6], "", &[], 16, &[0.0; 10], &[0.0; 5], 0.0, 0, false, flat, 1, false, 0,
    )
    .unwrap_or_else(|_| panic!("描けない: {source}"))
}

/// 1 の 3 乗根（偏角の順: e^{−2πi/3}, 1, e^{2πi/3}）
fn cube_roots_of_unity() -> [Complex64; 3] {
    let w = Complex64::from_polar(1.0, 2.0 * std::f64::consts::PI / 3.0);
    [w.conj(), Complex64::new(1.0, 0.0), w]
}

#[test]
fn newton_cubic_roots() {
    // f(z) = z³ − 1 の根は 3 つ（1・e^{±2πi/3}。誤差 10⁻¹⁰）。並びは偏角の順
    let r = f3_rule("@newton(f, 50)", CUBIC, &[]).unwrap();
    assert_eq!(r.rule.max_iter, 50);
    // 1 の引き込みの中を拡大した [0.9, 1.1]² でも 3 つ（表示範囲によらない [−4, 4]² の始点も使う。拡大で色相の割り当てが変わらない）
    for rect in [[-2.0, 2.0, -2.0, 2.0], [-0.1, 0.1, -0.1, 0.1], [0.5, 3.0, -1.0, 1.0], [0.9, 1.1, -0.1, 0.1], [99.0, 101.0, -1.0, 1.0]] {
        let roots = newton_roots(&r, rect);
        assert_eq!(roots.len(), 3, "{rect:?}: {roots:?}");
        for (got, want) in roots.iter().zip(cube_roots_of_unity()) {
            assert!((got - want).norm() < 1e-10, "{rect:?}: {got} ≠ {want}");
        }
        assert_eq!(roots[1].im, 0.0, "実軸の上の根の虚部は 0 にそろえる");
    }
    // 重根はまとめる: (z − 1)³ (z + 1) の根は 2 つ
    let r = f3_rule("@newton(f, 100)", "f(z) = (z - 1)^3 (z + 1)", &[]).unwrap();
    let roots = newton_roots(&r, [-2.0, 2.0, -2.0, 2.0]);
    assert_eq!(roots.len(), 2, "{roots:?}");
    assert!((roots[0] - 1.0).norm() < 1e-4 && (roots[1] + 1.0).norm() < 1e-10, "{roots:?}");
    // 根が 16 個を超えたら、表示範囲の中心に近い順に 16 個（sin z の根 kπ）
    let r = f3_rule("@newton(f, 50)", "f(z) = sin(z)", &[]).unwrap();
    let roots = newton_roots(&r, [-100.0, 100.0, -1.0, 1.0]);
    assert_eq!(roots.len(), 16, "{roots:?}");
    for z in &roots {
        let k = z.re / std::f64::consts::PI;
        assert!((k - k.round()).abs() < 1e-9 && k.abs() <= 8.0 + 1e-9 && z.im == 0.0, "{z}");
    }
    // 根の無い関数（e^z）は空
    let r = f3_rule("@newton(f, 50)", "f(z) = exp(z)", &[]).unwrap();
    assert!(newton_roots(&r, [-2.0, 2.0, -2.0, 2.0]).is_empty());
}

#[test]
fn newton_positive_reals_reach_one() {
    // 実軸の上の正の始点は全部 1 に着く（ニュートン法の z ↦ (2z³ + 1)/(3z²) は正の実軸を正の実軸に移し、1 に収束する）
    let r = f3_rule("@newton(f, 100)", CUBIC, &[]).unwrap();
    let roots = newton_roots(&r, [-2.0, 2.0, -2.0, 2.0]);
    let xs: Vec<f64> = (1..=2000).map(|k| f64::from(k) * 0.01).chain([1e-3, 1e-2, 1e3]).collect();
    let ys = vec![0.0; xs.len()];
    let v = newton_values(&r.rule, &roots, &xs, &ys, 100);
    for (k, x) in xs.iter().enumerate() {
        assert_eq!(v.root[k], 1, "x = {x}: 根 {} に {} 回", v.root[k], v.count[k]);
    }
    // 始点がちょうど根なら k = 0・ν = 0。1 の近くは少ない回数で着く
    let k1 = xs.iter().position(|&x| x == 1.0).unwrap();
    assert_eq!((v.count[k1], v.nu[k1]), (0, 0.0));
    let k2 = xs.iter().position(|&x| (x - 2.0).abs() < 1e-12).unwrap();
    assert!((3..=6).contains(&v.count[k2]), "x = 2: {} 回", v.count[k2]);
    assert!(v.nu[k2] <= v.count[k2] as f32 && v.nu[k2] >= v.count[k2] as f32 - 1.0);
}

#[test]
fn newton_picture_has_threefold_symmetry() {
    // 図が 120° 回転で同じ: 画素の中心 q と、q を 120° 回した点の根の番号が、根を 120° 回した対応（i ↦ i + 1）になっている割合が 99 % 以上
    let r = f3_rule("@newton(f, 100)", CUBIC, &[]).unwrap();
    let roots = newton_roots(&r, [-2.0, 2.0, -2.0, 2.0]);
    let (w, h) = (240, 240);
    let raster = newton_raster(&r.rule, &roots, [-2.0, 2.0, -2.0, 2.0], w, h, 100);
    let (c, s) = ((2.0 * std::f64::consts::PI / 3.0).cos(), (2.0 * std::f64::consts::PI / 3.0).sin());
    let mut xs = Vec::new();
    let mut ys = Vec::new();
    for j in 0..h {
        for i in 0..w {
            let (x, y) = (-2.0 + (i as f64 + 0.5) * 4.0 / w as f64, -2.0 + (j as f64 + 0.5) * 4.0 / h as f64);
            xs.push(c * x - s * y);
            ys.push(s * x + c * y);
        }
    }
    let turned = newton_values(&r.rule, &roots, &xs, &ys, 100);
    let mut same = 0;
    let mut reached = 0;
    for k in 0..w * h {
        let a = raster.nu[2 * k] as i32;
        if a >= 0 {
            reached += 1;
        }
        let want = if a < 0 { -1 } else { (a + 1) % 3 };
        if turned.root[k] == want {
            same += 1;
        }
    }
    let rate = f64::from(same) / (w * h) as f64;
    println!("120° 回した画素の根の番号の対応: {:.3} %（着いた画素 {reached} / {}）", rate * 100.0, w * h);
    assert!(rate >= 0.99, "{rate}");
    assert!(reached as usize > w * h * 99 / 100, "ほとんどの画素が根に着く: {reached}");
}

#[test]
fn newton_cycles_do_not_reach_a_root() {
    // f(z) = z³ − 2z + 2: 0 の近くの始点は 0 → 1 → 0 → … の周期 2 に捕まって根に着かない（内側の色）
    let r = f3_rule("@newton(f, 50)", "f(z) = z^3 - 2z + 2", &[]).unwrap();
    let roots = newton_roots(&r, [-2.0, 2.0, -2.0, 2.0]);
    assert_eq!(roots.len(), 3, "{roots:?}");
    let v = newton_values(&r.rule, &roots, &[0.0, 0.01, 1.0], &[0.0, 0.0, 0.0], 50);
    assert_eq!(v.root, [-1, -1, -1]);
    assert_eq!(v.count, [-1, -1, -1]);
    // f′ = 0 の点（z³ − 1 の 0）は、値が有限でなくなるので着かない
    let r = f3_rule("@newton(f, 50)", CUBIC, &[]).unwrap();
    let v = newton_values(&r.rule, &cube_roots_of_unity(), &[0.0], &[0.0], 50);
    assert_eq!(v.root, [-1]);
}

#[test]
fn newton_gpu_keeps_sliders_as_uniforms() {
    // f(z) = z³ − a: スライダー a は uniform。a を変えても GLSL は同じ。fStart は z₀ = q
    let p = |a: f64| params(&[("a", a)]);
    let gpu = |a: f64| {
        let _d = graph_core::expand::install(graph_core::expand::Defs::parse("f(z) = z^3 - a", &p(a)));
        newton_gpu_of_line("@newton(f, 50)", &p(a), &[]).unwrap()
    };
    let (g1, g2) = (gpu(1.0), gpu(2.0));
    assert_eq!(g1.glsl, g2.glsl);
    assert_eq!(g1.params, ["a"]);
    assert_eq!(g2.values, [2.0]);
    assert!(g1.glsl.contains("vec2 fStart(vec2 q)") && g1.glsl.contains("vec2 fStep(vec2 z, vec2 q)"), "{}", g1.glsl);
    assert!(g1.glsl.contains("ニュートン法"), "{}", g1.glsl);
    // 根はスライダーの値で変わる（a = 8 なら 2・2e^{±2πi/3}）
    let r = f3_rule("@newton(f, 50)", "f(z) = z^3 - a", &[("a", 8.0)]).unwrap();
    let roots = newton_roots(&r, [-3.0, 3.0, -3.0, 3.0]);
    for (got, want) in roots.iter().zip(cube_roots_of_unity()) {
        assert!((got - 2.0 * want).norm() < 1e-10, "{got}");
    }
    // 回数 N もスライダーにできる（GLSL に入らない）
    let r = f3_rule("@newton(f, N)", CUBIC, &[("N", 30.0)]).unwrap();
    assert_eq!(r.rule.max_iter, 30);
}

#[test]
fn newton_errors() {
    let err = |line: &str, defs: &str| compile(line, defs, &[]).unwrap_err();
    assert!(err("@newton(g, 50)", CUBIC).contains("ニュートン法の g が関数として定義されていません"));
    assert!(err("@newton(f, 50)", "f(x, y) = x + y").contains("1 変数の関数にしてください（引数が 2 個あります）"));
    assert!(err("@newton(f, 50)", "f(z) = conj(z) - 1").contains("conj は使えません"));
    assert!(err("@newton(f, 50)", "f(z) = abs(z) - 1").contains("abs は使えません"));
    assert!(err("@newton(f, 50)", "f(z) = z^3 - x").contains("座標 x・y は使えません"));
    assert!(err("@newton(f, 50)", "f(z) = 3").contains("定数の関数には根がありません"));
    assert!(err("@newton(f, 2.5)", CUBIC).contains("ニュートン法の回数は整数にしてください"));
    assert!(err("@newton(f, 0)", CUBIC).contains("ニュートン法の回数は 1 以上の整数にしてください"));
    assert!(err("@newton(f, 4294967296)", CUBIC).contains("ニュートン法の回数は 4294967295 までです"));
    assert!(err("@newton(f)", CUBIC).contains("newton(f, 50) のように"));
    assert!(err("@newton(z^3 - 1, 50)", CUBIC).contains("newton(f, 50) のように"));
}

#[test]
fn newton_plot_in_2d_and_3d() {
    // 2D: [1, N, ε, 0, 根の数, 根の Re, Im, …]・GLSL・根の点・説明
    let m = f3_plot("@newton(f, 50)", CUBIC, "", &[], true);
    let info = m.fractal_info();
    assert_eq!(&info[..5], &[1.0, 50.0, 1e-4, 0.0, 3.0]);
    for (k, want) in cube_roots_of_unity().iter().enumerate() {
        assert!((Complex64::new(info[5 + 2 * k], info[6 + 2 * k]) - want).norm() < 1e-10, "{info:?}");
    }
    assert!(m.fractal_glsl().contains("vec2 fStep(vec2 z, vec2 q)"));
    assert!(m.fractal_raster_info().is_empty());
    assert_eq!(m.kind(), "ニュートン法（f(z) = 0・50 回まで・根 3 個）");
    // 3D: 描かずに説明
    let m = f3_plot("@newton(f, 50)", CUBIC, "", &[], false);
    assert!(m.fractal_info().is_empty());
    assert!(m.kind().contains("ニュートン法の図は 2D 表示で描きます"), "{}", m.kind());
    // 脱出時間の行は今までどおり [0, N, R, d]
    let m = f3_plot("@escape(z_0, 100)", MANDELBROT, "z0", &[0.0, 0.0], true);
    assert_eq!(m.fractal_info(), [0.0, 100.0, 256.0, 2.0]);
}

#[test]
fn newton_plot_fallback_image() {
    // GPU に移せない関数（誤差関数）は予備の画像。画素ごとに [根の番号, ν] の 2 つで、基準の実装と同じ
    let defs = "f(z) = erf(z) - 0.5";
    let mut m = f3_plot("@newton(f, 30)", defs, "", &[], true);
    assert!(m.fractal_glsl().is_empty());
    assert!(m.kind().contains("粗い画像で描きます"), "{}", m.kind());
    let info = m.fractal_raster_info();
    let (w, h) = (info[0] as usize, info[1] as usize);
    let roots: Vec<Complex64> = m.fractal_info()[5..].chunks(2).map(|c| Complex64::new(c[0], c[1])).collect();
    assert!(!roots.is_empty());
    let nu = m.take_fractal_raster();
    assert_eq!(nu.len(), 2 * w * h);
    let r = f3_rule("@newton(f, 30)", defs, &[]).unwrap();
    assert_eq!(nu, newton_raster(&r.rule, &roots, [-2.0, 2.0, -2.0, 2.0], w, h, 30).nu);
}

#[test]
fn newton_pick_value() {
    // 押した点: [k, ν, N, 根の Re, Im]。z₀ = 2 は 1 に着く。z₀ = 0（f′ = 0）は着かない
    let r = f3_rule("@newton(f, 50)", CUBIC, &[]).unwrap();
    let (root, k, nu) = newton_at(&r, 2.0, 0.0).unwrap();
    assert_eq!(root, Complex64::new(1.0, 0.0));
    let v = newton_values(&r.rule, &cube_roots_of_unity(), &[2.0], &[0.0], 50);
    assert_eq!((k as i32, nu as f32), (v.count[0], v.nu[0]));
    graph_core::definitions(CUBIC);
    let got = graph_core::newton_pick("@newton(f, 50)", "", &[], 2.0, 0.0);
    assert_eq!(got, [f64::from(k), nu, 50.0, 1.0, 0.0]);
    graph_core::definitions(CUBIC);
    assert_eq!(graph_core::newton_pick("@newton(f, 50)", "", &[], 0.0, 0.0), [-1.0, -1.0, 50.0]);
    // 回数が足りなければ着かない（z₀ = 1000 は 1 回で 1/3 ほどにしか縮まない）
    graph_core::definitions(CUBIC);
    assert_eq!(graph_core::newton_pick("@newton(f, 3)", "", &[], 1000.0, 0.0), [-1.0, -1.0, 3.0]);
    // newton の行でなければ空
    graph_core::definitions(CUBIC);
    assert!(graph_core::newton_pick("x + y", "", &[], 0.0, 0.0).is_empty());
}

// ---- I4: 次元を測る（ボックス計数・相似次元） ----

use graph_core::boxdim::{box_dimension_points, box_dimension_segments, escape_dimension, escape_size, moran, BoxDim};

/// シェルピンスキーのカーペット（[0, 1]² を 3 × 3 に分けて真ん中を除いた 8 個の写像）
const CARPET: &str = "a_1(x, y) = (x/3, y/3)\na_2(x, y) = ((x + 1)/3, y/3)\na_3(x, y) = ((x + 2)/3, y/3)\na_4(x, y) = (x/3, (y + 1)/3)\na_5(x, y) = ((x + 2)/3, (y + 1)/3)\na_6(x, y) = (x/3, (y + 2)/3)\na_7(x, y) = ((x + 1)/3, (y + 2)/3)\na_8(x, y) = ((x + 2)/3, (y + 2)/3)";
/// ジュリア集合 $c = 0$（単位円の内側が脱出しない。境目は円）
const JULIA0: &str = "z_(n+1) = z_(n)^2\nz_0 = x + i y";

/// 測った次元が `want` から `tol` 以内（段の数・決定係数も見る）
fn dimension_near(name: &str, d: Result<BoxDim, String>, want: f64, tol: f64) -> BoxDim {
    let d = d.unwrap_or_else(|e| panic!("{name}: {e}"));
    println!("{name}: D = {:.4}（正しい次元 {want:.4}、差 {:+.4}）・{} 段・R² = {:.5}", d.d, d.d - want, d.levels, d.r2);
    assert!((d.d - want).abs() <= tol, "{name}: {d:?}");
    assert!(d.levels >= 4 && d.r2 > 0.99, "{name}: {d:?}");
    d
}

#[test]
fn i4_koch_curve() {
    let pts = lsystem_points(KOCH, &[("n", 7.0)]).unwrap();
    dimension_near("コッホ曲線 n = 7", box_dimension_segments(&pts, 2), 4f64.ln() / 3f64.ln(), 0.03);
}

#[test]
fn i4_hilbert_curve() {
    let pts = lsystem_points(HILBERT, &[("n", 7.0)]).unwrap();
    dimension_near("ヒルベルト曲線 n = 7", box_dimension_segments(&pts, 2), 2.0, 0.05);
}

#[test]
fn i4_sierpinski_triangle() {
    let (s, _) = ifs("@ifs(f, g, h)", SIERPINSKI, &[]).unwrap();
    let pts = chaos_game(&s, 1_000_000, SEED).unwrap();
    let want = 3f64.ln() / 2f64.ln();
    dimension_near("シェルピンスキーの三角形（カオス・ゲーム 100 万点）", box_dimension_points(&pts, 2), want, 0.05);
    // 相似次元（モランの式）: 縮小率 1/2 が 3 つ
    let s = moran(&similarity_ratios(&s).unwrap()).unwrap();
    assert!((s - want).abs() < 1e-12, "{s}");
}

#[test]
fn i4_sierpinski_carpet() {
    let pts = ifs_points("@ifs(a_1, a_2, a_3, a_4, a_5, a_6, a_7, a_8, 5)", CARPET, &[]).unwrap();
    assert_eq!(pts.len(), 32_768);
    dimension_near("シェルピンスキーのカーペット（深さ 5）", box_dimension_points(&pts, 2), 8f64.ln() / 3f64.ln(), 0.05);
}

#[test]
fn i4_cantor_set() {
    let pts = ifs_points("@ifs(f, g, 12)", "f(x) = x/3\ng(x) = x/3 + 2/3", &[]).unwrap();
    assert_eq!(pts.len(), 4096);
    dimension_near("カントール集合（深さ 12）", box_dimension_points(&pts, 1), 2f64.ln() / 3f64.ln(), 0.03);
}

#[test]
fn i4_circle_as_escape_boundary() {
    // ジュリア集合 c = 0 の境目（単位円）。F2 の既定の表示範囲で、画像は 1024 × 1024
    let j = rule("@escape(z_0, 100)", JULIA0, &[]).unwrap();
    assert_eq!(escape_size(100), 1024);
    dimension_near("円（ジュリア集合 c = 0 の境目）", escape_dimension(&j, [-2.5, 1.0, -1.25, 1.25], 1024, 100, 256.0), 1.0, 0.05);
    // 境目の無い範囲（全部が外）は誤り
    let e = escape_dimension(&j, [3.0, 4.0, 3.0, 4.0], 64, 100, 256.0).unwrap_err();
    assert!(e.contains("境目がありません"), "{e}");
}

#[test]
fn i4_apollonian_gasket() {
    // Y2 の (−1, 2, 2, 3) の深さ 8（円 2 + 2 · 3⁸ 個）。正しい次元は 1.30568…
    let p = params(&[]);
    let _d = graph_core::expand::install(graph_core::expand::Defs::parse("", &p));
    let Plot::Points { points, line: true, .. } = compile_with("@apollonius(8)", &p, &Space::standard()).unwrap() else { panic!("線にならない") };
    dimension_near("アポロニウスのガスケット（深さ 8）", box_dimension_segments(&points, 2), 1.3057, 0.05);
}

#[test]
fn i4_small_pictures_are_errors() {
    // 線分 4 本のコッホ曲線は、箱の段が足りない
    let pts = lsystem_points(KOCH, &[("n", 1.0)]).unwrap();
    let e = box_dimension_segments(&pts, 2).unwrap_err();
    assert!(e.starts_with("細かさが足りません"), "{e}");
    // 点が 1 か所・点が無い
    assert!(box_dimension_points(&[[1.0, 2.0, 0.0]; 10], 2).unwrap_err().contains("1 か所"));
    assert!(box_dimension_points(&[[f64::NAN; 3]], 2).unwrap_err().contains("点がありません"));
    // 縮まない写像があれば相似次元は無い
    assert_eq!(moran(&[0.5, 1.5]), None);
}

/// 2D 表示で行 `line`（定義の行 `defs` も入れる）を `flags` で描く
fn i4_plot(line: &str, defs: &str, domain: [f64; 4], flags: u32) -> graph_core::MeshResult {
    graph_core::definitions(&format!("{defs}\n{line}"));
    graph_core::plot(
        line, &[domain[0], domain[1], domain[2], domain[3], -2.0, 2.0], 80, 24, "t", &[0.0, 5.0], "", &[], "", 3, &[0, 1, 2],
        &[0.0; 3], &[f64::NAN; 6], "", &[], 16, &[0.0; 10], &[0.0; 5], 0.0, 0, false, true, 1, false, flags,
    )
    .unwrap_or_else(|_| panic!("描けない: {line}"))
}

const DIMENSION: u32 = 2048;

#[test]
fn i4_through_plot() {
    // ビット 2048 が無ければ、測らない（図形は同じ）。測れる図形かどうかは分かる
    let off = i4_plot("@ifs(f, g, h)", SIERPINSKI, [-2.0, 2.0, -2.0, 2.0], 0);
    let on = i4_plot("@ifs(f, g, h)", SIERPINSKI, [-2.0, 2.0, -2.0, 2.0], DIMENSION);
    assert!(off.dimension_available() && on.dimension_available());
    assert!(off.dimension().is_empty());
    assert_eq!(off.kind(), on.kind());
    let bits = |m: &graph_core::MeshResult| m.positions().iter().map(|v| v.to_bits()).collect::<Vec<_>>();
    assert_eq!(bits(&off), bits(&on));
    // [D, 段の数, R², 箱の小さい方, 大きい方, 相似次元, 画素数]
    let v = on.dimension();
    assert_eq!(v.len(), 7, "{v:?}");
    assert!((v[0] - 1.585).abs() < 0.05 && v[1] >= 4.0 && v[3] < v[4] && v[6] == 0.0, "{v:?}");
    assert!((v[5] - 3f64.ln() / 2f64.ln()).abs() < 1e-12, "{v:?}");
    assert!(on.dimension_note().is_empty());
    // シダは相似変換でないので、相似次元は出さない（ボックス計数だけ）
    let fern = i4_plot("@ifs(f_1, f_2, f_3, f_4)", FERN, [-3.0, 3.0, 0.0, 10.0], DIMENSION).dimension();
    assert!(fern[0].is_finite() && fern[5].is_nan(), "{fern:?}");
    // 測れないときは D が NaN で理由（線分 4 本のコッホ曲線）
    let small = i4_plot(r#"@lsystem("F", "F=F+F--F+F", 60^(°), 1)"#, "", [-2.0, 6.0, -2.0, 6.0], DIMENSION);
    assert!(small.dimension()[0].is_nan() && small.dimension_note().starts_with("細かさが足りません"), "{:?}", small.dimension_note());
    // 2D の曲線（陰関数の円）はメッシュの折れ線で 1
    let circle = i4_plot("x^2 + y^2 = 1", "", [-2.0, 2.0, -2.0, 2.0], DIMENSION);
    assert!(circle.dimension_available());
    let v = circle.dimension();
    assert!((v[0] - 1.0).abs() < 0.05, "{v:?} {}", circle.dimension_note());
    let sine = i4_plot("y = sin(3x)", "", [-3.0, 3.0, -2.0, 2.0], DIMENSION).dimension();
    assert!((sine[0] - 1.0).abs() < 0.05, "{sine:?}");
    // 表示範囲に比べて小さな円は、メッシュが表示範囲の画素ほどの細かさなので測らず、拡大を勧める
    let small = i4_plot("x^2 + y^2 = 0.01", "", [-5.0, 5.0, -5.0, 5.0], DIMENSION);
    assert!(small.dimension()[0].is_nan() && small.dimension_note().contains("拡大してください"), "{:?} {}", small.dimension(), small.dimension_note());
    // 2D の脱出時間の図（ジュリア集合 c = 0）は境目の画素で 1。画像は 1024 × 1024
    let julia = i4_plot("@escape(z_0, 100)", JULIA0, [-2.5, 1.0, -1.25, 1.25], DIMENSION);
    assert!(julia.dimension_available());
    let v = julia.dimension();
    assert!((v[0] - 1.0).abs() < 0.05 && v[6] == 1024.0 && v[5].is_nan(), "{v:?} {}", julia.dimension_note());
    // 数列の点 (n, aₙ) は測らない
    let seq = i4_plot("a_(n) = 1/n", "", [-1.0, 20.0, -1.0, 2.0], DIMENSION);
    assert!(!seq.dimension_available() && seq.dimension().is_empty(), "{}", seq.kind());
}


#[test]
fn i4_small_boundary_in_wide_view() {
    // 表示範囲が広く、マンデルブロ集合が小さく見えるときも、境目の次元は同じくらい（粗い段を数えない）。画面の既定の 2D 表示で 0.615 と出ていた
    let m = mandelbrot(100);
    let near = escape_dimension(&m, [-2.5, 1.0, -1.25, 1.25], 1024, 100, 256.0).unwrap();
    let wide = escape_dimension(&m, [-6.0, 6.0, -5.0, 5.0], 1024, 100, 256.0).unwrap();
    println!("マンデルブロ集合の境目: {:.4}（{} 段）・広い表示範囲 {:.4}（{} 段）", near.d, near.levels, wide.d, wide.levels);
    assert!(near.d > 1.0 && wide.d > 1.0 && (near.d - wide.d).abs() < 0.15, "{near:?} {wide:?}");
    // 円も、表示範囲の中で小さく見えるとき 1
    let j = rule("@escape(z_0, 100)", JULIA0, &[]).unwrap();
    dimension_near("小さく見える円", escape_dimension(&j, [-5.0, 5.0, -5.0, 5.0], 1024, 100, 256.0), 1.0, 0.05);
}

// ---- F4: マンデルブロ集合の点 c のジュリア集合（小窓） ----
//
// 小窓に使える行の判定（fractal_julia）、ジュリア集合の版の基準の実装（julia_raster。test:gpu の比べの元）、
// F2 の予備の画像の画素の数を時間で決めること（escape_fallback）

use graph_core::fractal::{escape_fallback, fallback_size, julia_raster, julia_ready_of_line, julia_values, NEWTON_FALLBACK_MS};

/// 完了の条件の 3 つの c（文書 3 の F4）
const F4_CS: [(f64, f64); 3] = [(-1.0, 0.0), (-0.123, 0.745), (0.285, 0.01)];

#[test]
fn julia_window_only_for_mandelbrot_shape() {
    let plot = |defs: &str| f2_plot("@escape(z_0, 100)", defs, "z0", &[0.0, 0.0], "", true, 0.0);
    // マンデルブロ集合の形（初項は座標を使わず、規則が座標を使う）: マンデルブロ・マルチブロ・トリコーン・バーニング・シップ・z² + cz
    for defs in [
        MANDELBROT,
        "z_(n+1) = z_(n)^3 + x + i y",
        "z_(n+1) = conj(z_(n))^2 + x + i y",
        "z_(n+1) = (abs(Re(z_(n))) + i abs(Im(z_(n))))^2 + x + i y",
        "z_(n+1) = z_(n)^2 + (x + i y) z_(n)",
    ] {
        let m = plot(defs);
        assert!(m.fractal_julia(), "{defs}");
        assert!(!m.fractal_glsl().is_empty(), "{defs}");
    }
    // 初項が座標を使う行（ジュリア集合そのもの）・座標を使わない規則には出さない
    let julia = f2_plot("@escape(z_0, 100)", "z_(n+1)=z_(n)^2+c\nz_0=x+i y", "c", &[-0.8, 0.156], "c", true, 0.0);
    assert!(!julia.fractal_julia());
    assert!(!plot("z_(n+1) = z_(n)^2 - 1").fractal_julia());
    // GPU に移せない規則（粗い画像で描く）にも出さない
    assert!(!plot("z_(n+1)=erf(z_(n))*z_(n)+x+i y").fractal_julia());
    // 3D 表示・ニュートン法の図は、脱出時間の図そのものが無い
    assert!(!f2_plot("@escape(z_0, 100)", MANDELBROT, "z0", &[0.0, 0.0], "", false, 0.0).fractal_julia());
    graph_core::definitions("f(z) = z^3 - 1");
    let newton = graph_core::plot(
        "@newton(f, 30)", &[-2.0, 2.0, -2.0, 2.0, -2.0, 2.0], 80, 24, "t", &[0.0, 5.0], "", &[], "", 3, &[0, 1, 2], &[0.0; 3], &[f64::NAN; 6], "", &[], 16,
        &[0.0; 10], &[0.0; 5], 0.0, 0, false, true, 1, false, 0,
    )
    .unwrap_or_else(|_| panic!("描けない"));
    assert!(!newton.fractal_julia() && !newton.fractal_info().is_empty());
    // 判定そのもの（GPU に移せるかは見ない）: 座標と同じ名前のスライダーは座標ではない
    let ready = |defs: &str, list: &[(&str, f64)]| {
        let p = params(list);
        let _d = graph_core::expand::install(graph_core::expand::Defs::parse(defs, &p));
        julia_ready_of_line("@escape(z_0, 100)", &p).unwrap()
    };
    assert!(ready(MANDELBROT, &[("z0", 0.0)]));
    assert!(ready("z_(n+1)=erf(z_(n))*z_(n)+x+i y", &[("z0", 0.0)]));
    assert!(!ready("z_(n+1) = z_(n)^2 + x", &[("z0", 0.0), ("x", 0.3)]), "x がスライダーなら座標を使っていない");
}

#[test]
fn julia_raster_matches_the_julia_line() {
    // マンデルブロ集合の規則の座標を c に決め、初項を画素にした図 = ジュリア集合の行（z_{n+1} = z_n² + c・z_0 = x + iy）の図
    let m = mandelbrot(300);
    let d = degree(&m.step);
    let rect = [-2.0, 2.0, -1.5, 1.5];
    for (re, im) in F4_CS {
        let c = Complex64::new(re, im);
        let jr = rule("@escape(z_0, 300)", "z_(n+1) = z_(n)^2 + c\nz_0 = x + i y", &[]).ok();
        // c は複素数の定数なので、スライダーで渡す
        let p: Params = [("c".to_string(), c)].into_iter().collect();
        let _d = graph_core::expand::install(graph_core::expand::Defs::parse("z_(n+1) = z_(n)^2 + c\nz_0 = x + i y", &p));
        let line = escape_rule_of_line("@escape(z_0, 300)", &p).unwrap();
        drop(jr);
        for degree in [0, d] {
            let a = julia_raster(&m, c, rect, 96, 72, 300, 256.0, degree);
            let b = escape_raster(&line, rect, 96, 72, 300, 256.0, degree);
            assert_eq!(a.nu, b.nu, "c = {c}・次数 {degree}");
        }
    }
    // 1 点の値も同じ数え方: c = −1 で z₀ = 0 は脱出しない（0 は J₋₁ の中）、z₀ = 2 は R = 2 で n = 1（z₁ = 3）
    let c = Complex64::new(-1.0, 0.0);
    assert_eq!(julia_values(&m, c, &[0.0, 2.0], &[0.0, 0.0], 300, 2.0, 0), [-1.0, 1.0]);
}

#[test]
fn julia_window_is_a_map_at_the_critical_point() {
    // z² + c の臨界点は 0（初項 z_0 = 0）。c がマンデルブロ集合の中なら、J_c の中に 0 が入り（脱出しない）、外なら 0 も脱出する
    let m = mandelbrot(1000);
    for (re, im) in F4_CS.iter().copied().chain([(0.25, 0.0)]) {
        let inside = escape_at(&m, re, im, 1000, 2.0, 0) < 0.0;
        let zero = julia_values(&m, Complex64::new(re, im), &[0.0], &[0.0], 1000, 2.0, 0)[0];
        assert_eq!(inside, zero < 0.0, "c = {re} + {im}i");
    }
    let outside = Complex64::new(0.5, 0.0);
    assert!(julia_values(&m, outside, &[0.0], &[0.0], 1000, 2.0, 0)[0] >= 0.0);
    // 中の c（−1）は塗りつぶしたジュリア集合に画素が残り、外の c（0.5。粉のようにばらばら）はほとんど残らない
    let count = |c: Complex64| julia_raster(&m, c, [-2.0, 2.0, -1.5, 1.5], 160, 120, 300, 2.0, 0).nu.iter().filter(|&&v| v < 0.0).count();
    assert!(count(Complex64::new(-1.0, 0.0)) > 1000);
    assert!(count(outside) < 20, "{}", count(outside));
}

#[test]
fn escape_fallback_fits_in_about_a_second() {
    // F2 の予備の画像（GPU に移せない規則）: 脱出しない画素が多い表示範囲・大きな N では、約 12 万画素だと何秒もかかる。
    // F3 の newton_fallback と同じく、縦横 1/4 で時間を測って約 1 秒に収まる画素の数にする（縦横の比は保つ）
    let r = rule("@escape(z_0, 4000)", "z_(n+1) = erf(z_(n)) * 0 + z_(n)^2 + x + i y", &[("z0", 0.0)]).unwrap();
    let rect = [-1.6, 0.4, -0.75, 0.75];
    let (fw, fh) = fallback_size(rect);
    let t0 = std::time::Instant::now();
    let raster = escape_fallback(&r, rect, 4000, 256.0, 2);
    let ms = t0.elapsed().as_secs_f64() * 1e3;
    assert!(raster.w * raster.h < fw * fh / 2, "{} × {}（上限 {fw} × {fh}）・{ms:.0} ms", raster.w, raster.h);
    assert!((raster.w as f64 / raster.h as f64 - fw as f64 / fh as f64).abs() < 0.1, "{} × {}", raster.w, raster.h);
    assert_eq!(raster.rect, rect);
    assert_eq!(raster.nu, escape_raster(&r, rect, raster.w, raster.h, 4000, 256.0, 2).nu);
    // 時間（目安 1 秒の 2.5 倍まで。CPU が混んでいると延びるので、timing の印のときだけ確かめる）
    if cfg!(feature = "timing") {
        assert!(ms < 2.5 * NEWTON_FALLBACK_MS, "{ms:.0} ms");
    }
    // 軽い規則は今までどおり約 12 万画素
    let light = rule("@escape(z_0, 2)", "z_(n+1)=z_(n)^2+x+i y", &[("z0", 0.0)]).unwrap();
    let raster = escape_fallback(&light, [-2.5, 1.0, -1.25, 1.25], 2, 256.0, 0);
    assert_eq!((raster.w, raster.h), fallback_size([-2.5, 1.0, -1.25, 1.25]));
}

// ---- F5: 反復の写像で点の群を動かす（動きの見せ方） ----

use graph_core::fractal::{default_iterate_box, iterate_gpu_of_line, iterate_grid, iterate_path, iterate_positions, iterate_rule_of_line, IterMap, IterShape};

/// 定義の行 `defs` を入れて、行 `@iterate(…)` の写像を作る
fn iter_map(line: &str, defs: &str, list: &[(&str, f64)]) -> Result<IterMap, String> {
    let p = params(list);
    let _d = graph_core::expand::install(graph_core::expand::Defs::parse(defs, &p));
    iterate_rule_of_line(line, &p)
}

/// ニュートン法の行を反復の写像にする（ニュートン法の動きの見せ方）
fn newton_map(line: &str, defs: &str) -> (IterMap, graph_core::fractal::NewtonRule) {
    let p = params(&[]);
    let _d = graph_core::expand::install(graph_core::expand::Defs::parse(defs, &p));
    let nr = newton_rule_of_line(line, &p).unwrap();
    (IterMap::from_rule(&nr.rule, IterShape::Complex), nr)
}

const HENON: &str = "h(x, y) = (1 - 1.4 x^2 + y, 0.3 x)";

#[test]
fn f5_iterate_line_reads_complex_and_plane_maps() {
    assert_eq!(compile("@iterate(g, 40)", "g(z) = z^2 - 1", &[]).unwrap(), "反復の写像（g(z)・40 回まで）");
    assert_eq!(compile("@iterate(h, 30)", HENON, &[]).unwrap(), "反復の写像（平面の写像 h(x, y)・30 回まで）");
    // 回数はスライダーでもよい
    assert_eq!(compile("@iterate(g, N)", "g(z) = z^2 + a", &[("N", 12.0), ("a", 0.5)]).unwrap(), "反復の写像（g(z)・12 回まで）");
    let m = iter_map("@iterate(h, 30)", HENON, &[]).unwrap();
    assert_eq!((m.shape, m.dim(), m.max_iter), (IterShape::Plane, 2, 30));
    let m = iter_map("@iterate(g, 40)", "g(z) = z^2 - 1", &[]).unwrap();
    assert_eq!((m.shape, m.dim(), m.max_iter), (IterShape::Complex, 2, 40));
    // 誤り
    let err = |line: &str, defs: &str| iter_map(line, defs, &[]).unwrap_err();
    assert!(err("@iterate(g, 40)", "").contains("反復の写像 g が関数として定義されていません"), "{}", err("@iterate(g, 40)", ""));
    assert!(err("@iterate(k, 40)", "k(a, b, c) = a").contains("引数が 3 個あります"));
    assert!(err("@iterate(h, 40)", "h(x, y) = (x, y, 1)").contains("2 つの組にしてください（値が 3 個です）"));
    assert!(err("@iterate(h, 40)", "h(x, y) = x + y").contains("2 つの組にしてください"));
    assert!(err("@iterate(g, 40)", "g(z) = (z, z)").contains("1 つの数にしてください"));
    assert!(err("@iterate(g, 40)", "g(z) = z^2 + x").contains("座標 x・y は使えません"));
    assert!(err("@iterate(g, 0)", "g(z) = z^2").contains("反復の回数は 1 以上"));
    assert!(err("@iterate(g, 2.5)", "g(z) = z^2").contains("反復の回数は整数"));
    assert!(err("@iterate(g)", "g(z) = z^2").contains("iterate(g, 40) のように"));
    // 3D 表示では描かずに説明
    let p = params(&[]);
    let _d = graph_core::expand::install(graph_core::expand::Defs::parse("g(z) = z^2 - 1", &p));
    let mut space = graph_core::equation::Space::standard();
    space.flat_slice = false;
    graph_core::equation::set_flat_view(false);
    let _ = graph_core::fractal::take_scene();
    graph_core::equation::compile_with("@iterate(g, 40)", &p, &space).unwrap();
    assert!(graph_core::fractal::take_scene().is_none());
}

#[test]
fn f5_iterate_path_matches_hand_iteration() {
    // g(z) = z² − 1 を q = 0.5 + 0.5i から: 複素数で手で回した値とビットまで同じ
    let m = iter_map("@iterate(g, 10)", "g(z) = z^2 - 1", &[]).unwrap();
    let path = iterate_path(&m, 0.5, 0.5, 10);
    assert_eq!(path.len(), 11);
    let mut z = Complex64::new(0.5, 0.5);
    for (k, s) in path.iter().enumerate() {
        assert_eq!(s.len(), 2);
        assert!((s[0] - z.re).abs() <= 1e-15 * z.norm().max(1.0) && (s[1] - z.im).abs() <= 1e-15 * z.norm().max(1.0), "k = {k}: {s:?} と {z}");
        z = z * z - 1.0;
    }
    // エノン写像 (x, y) ↦ (1 − 1.4x² + y, 0.3x): 実数で手で回した値と同じ
    let m = iter_map("@iterate(h, 20)", HENON, &[]).unwrap();
    let path = iterate_path(&m, 0.1, -0.2, 20);
    let (mut x, mut y) = (0.1_f64, -0.2_f64);
    for (k, s) in path.iter().enumerate() {
        assert!((s[0] - x).abs() < 1e-13 && (s[1] - y).abs() < 1e-13, "k = {k}: {s:?} と ({x}, {y})");
        (x, y) = (1.0 - 1.4 * (x * x) + y, 0.3 * x);
    }
    // スライダーは定数に畳む: g(z) = z² + a（a = −1）は z² − 1 と同じ
    let m = iter_map("@iterate(g, 10)", "g(z) = z^2 + a", &[("a", -1.0)]).unwrap();
    let a = iterate_path(&m, 0.5, 0.5, 10);
    let b = iterate_path(&iter_map("@iterate(g, 10)", "g(z) = z^2 - 1", &[]).unwrap(), 0.5, 0.5, 10);
    assert_eq!(a, b);
    // ニュートン法の規則（固定の見せ方と同じ命令列）: z³ − 1 の点は根へ動く
    let (m, _) = newton_map("@newton(f, 40)", CUBIC);
    let path = iterate_path(&m, 0.6, 0.1, 40);
    assert_eq!(&path[0][..], &[0.6, 0.1]);
    let end = Complex64::new(path[40][0], path[40][1]);
    assert!(cube_roots_of_unity().iter().any(|r| (end - r).norm() < 1e-12), "{end}");
}

#[test]
fn f5_points_that_blow_up_stay_hidden() {
    // g(z) = 1/z を 0 から: z₁ は有限でない。1/∞ = 0 のように有限に戻る式でも、以後ずっと NaN（描かない）
    let m = iter_map("@iterate(g, 5)", "g(z) = 1/z", &[]).unwrap();
    let path = iterate_path(&m, 0.0, 0.0, 5);
    assert_eq!(&path[0][..], &[0.0, 0.0]);
    for s in &path[1..] {
        assert!(s.iter().all(|v| v.is_nan()), "{path:?}");
    }
    // ほかの点は巻き込まれない（q = 2 は 2 ↔ 1/2 の周期 2）
    let path = iterate_path(&m, 2.0, 0.0, 4);
    assert_eq!(path.iter().map(|s| s[0]).collect::<Vec<_>>(), [2.0, 0.5, 2.0, 0.5, 2.0]);
    // マンデルブロ集合の外の点（脱出時間の規則）は値があふれた後 NaN
    let r = mandelbrot(300);
    let mm = IterMap::from_rule(&r, IterShape::Complex);
    let path = iterate_path(&mm, 2.0, 2.0, 300);
    assert!(path[300].iter().all(|v| v.is_nan()));
    assert!(path[3].iter().all(|v| v.is_finite()));
}

#[test]
fn f5_escape_rules_move_the_orbit() {
    // マンデルブロ集合の形（z₀ = 0・規則の座標 = 並べた点 q）: どの点も 0 から始まり、z₁ = q
    let mm = IterMap::from_rule(&mandelbrot(50), IterShape::Complex);
    let path = iterate_path(&mm, -0.5, 0.25, 3);
    assert_eq!(&path[0][..], &[0.0, 0.0]);
    assert_eq!(&path[1][..], &[-0.5, 0.25]);
    let z1 = Complex64::new(-0.5, 0.25);
    let z2 = z1 * z1 + z1;
    assert!((path[2][0] - z2.re).abs() < 1e-15 && (path[2][1] - z2.im).abs() < 1e-15);
    // ジュリア集合の形（z₀ = q）: 始めの点そのものから
    let jr = rule("@escape(z_0, 50)", "z_(n+1) = z_(n)^2 - 1\nz_0 = x + i y", &[]).unwrap();
    let jm = IterMap::from_rule(&jr, IterShape::Complex);
    let path = iterate_path(&jm, 0.3, -0.4, 2);
    assert_eq!(&path[0][..], &[0.3, -0.4]);
    let z = Complex64::new(0.3, -0.4);
    let z1 = z * z - 1.0;
    assert!((path[1][0] - z1.re).abs() < 1e-15 && (path[1][1] - z1.im).abs() < 1e-15);
}

#[test]
fn f5_newton_points_reach_roots_like_the_fixed_picture() {
    // 完了の条件: z³ − 1 の正方形 [−1, 1]² の点のうち、t = N = 40 で根から 10⁻⁶ 以内にあるものの割合が、
    // 固定の見せ方で「着いた」と塗る画素の割合と ±1 % で一致
    let (m, nr) = newton_map("@newton(f, 40)", CUBIC);
    let rect = [-1.0, 1.0, -1.0, 1.0];
    let (xs, ys) = iterate_grid(rect, 256, 256);
    let roots = newton_roots(&nr, rect);
    assert_eq!(roots.len(), 3);
    let pos = iterate_positions(&m, &xs, &ys, 40).unwrap();
    let n = xs.len();
    let last = &pos[2 * 40 * n..];
    let near = (0..n)
        .filter(|&i| {
            let z = Complex64::new(f64::from(last[2 * i]), f64::from(last[2 * i + 1]));
            roots.iter().any(|r| (z - r).norm() < 1e-6)
        })
        .count();
    let fixed = newton_values(&nr.rule, &roots, &xs, &ys, 40);
    let reached = fixed.root.iter().filter(|&&r| r >= 0).count();
    let (a, b) = (near as f64 / n as f64, reached as f64 / n as f64);
    println!("z³ − 1・[−1, 1]²・256²・t = 40: 根から 10⁻⁶ 以内 {:.2} %・固定の見せ方で着いた {:.2} %", a * 100.0, b * 100.0);
    assert!((a - b).abs() <= 0.01, "動き {:.4}・固定 {:.4}", a, b);
    assert!(a > 0.95, "{a}");
    // 点 i の並び（j·nx + c、j = 0 が下端の行）と、t = 0 の位置は始めの点そのもの
    assert_eq!((xs[0], ys[0]), (-1.0 + 1.0 / 256.0, -1.0 + 1.0 / 256.0));
    assert_eq!((xs[256], ys[256]), (-1.0 + 1.0 / 256.0, -1.0 + 3.0 / 256.0));
    for i in [0, 1, 256, n - 1] {
        assert_eq!((f64::from(pos[2 * i]), f64::from(pos[2 * i + 1])), (f64::from(xs[i] as f32), f64::from(ys[i] as f32)));
    }
}

#[test]
fn f5_default_box_is_the_square_in_the_view() {
    assert_eq!(default_iterate_box([-4.0, 4.0, -2.0, 2.0]), [-2.0, 2.0, -2.0, 2.0]);
    assert_eq!(default_iterate_box([0.0, 1.0, 10.0, 13.0]), [0.0, 1.0, 11.0, 12.0]);
}

#[test]
fn f5_positions_report_when_there_is_no_room() {
    // 決めたこと 3: 点の数は減らさない。入れる場所が取れなければ誤り（画面は前の数に戻して理由を出す）
    let m = iter_map("@iterate(g, 10)", "g(z) = z^2 - 1", &[]).unwrap();
    let xs = vec![0.0; 1 << 20];
    let err = iterate_positions(&m, &xs, &xs, u32::MAX).unwrap_err();
    assert!(err.starts_with("点の軌道を入れる場所が取れません（1048576 点 × "), "{err}");
}

#[test]
fn f5_iterate_glsl_keeps_sliders_as_uniforms() {
    // 1 回の反復の GLSL は F2 と同じ fStart・fStep。スライダーは uniform（値を変えても GLSL は同じ）
    let gl = |defs: &str, a: f64| {
        let p = params(&[("a", a)]);
        let _d = graph_core::expand::install(graph_core::expand::Defs::parse(defs, &p));
        iterate_gpu_of_line("@iterate(g, 40)", &p, &[]).unwrap()
    };
    let a = gl("g(z) = z^2 + a", -1.0);
    let b = gl("g(z) = z^2 + a", 0.25);
    assert_eq!(a.glsl, b.glsl);
    assert_eq!((a.params.clone(), a.values.clone(), b.values.clone()), (vec!["a".to_string()], vec![-1.0], vec![0.25]));
    assert!(a.glsl.contains("vec2 fStep(vec2 z, vec2 q)") && a.glsl.contains("vec2 fStart(vec2 q)"));
    // 平面の写像も同じ形（Re X + i Re Y に詰める）
    let p = params(&[]);
    let _d = graph_core::expand::install(graph_core::expand::Defs::parse(HENON, &p));
    let h = iterate_gpu_of_line("@iterate(h, 40)", &p, &[]).unwrap();
    assert!(h.glsl.contains("vec2 fStep(vec2 z, vec2 q)"));
    // GLSL に移せない関数は誤り（画面は CPU の道）
    let p = params(&[]);
    let _d = graph_core::expand::install(graph_core::expand::Defs::parse("g(z) = z^2 - 1 + 0 erf(z)", &p));
    assert!(iterate_gpu_of_line("@iterate(g, 40)", &p, &[]).is_err());
}

fn f5_plot(line: &str, defs: &str, motion: Option<(&[f64], u32, u32)>) -> graph_core::MeshResult {
    graph_core::definitions(&format!("{defs}\n{line}"));
    if let Some((rect, nx, ny)) = motion {
        graph_core::iterate_style(true, rect, nx, ny);
    }
    graph_core::plot(
        line, &[-2.0, 2.0, -1.0, 1.0, -2.0, 2.0], 80, 24, "t", &[0.0, 5.0], "", &[], "", 3, &[0, 1, 2],
        &[0.0; 3], &[f64::NAN; 6], "", &[], 16, &[0.0; 10], &[0.0; 5], 0.0, 0, false, true, 1, false, 0,
    )
    .unwrap_or_else(|_| panic!("描けない: {line}"))
}

#[test]
fn f5_plot_hands_over_the_motion() {
    // GPU で描ける行: 種類 2・GLSL あり・前もって計算した軌道なし
    let mut m = f5_plot("@iterate(g, 40)", "g(z) = z^2 - 1", None);
    assert_eq!(m.fractal_info(), [2.0, 40.0, 0.0, 0.0]);
    assert!(m.fractal_glsl().contains("fStep"));
    assert!(m.fractal_motion_info().is_empty() && m.take_fractal_motion().is_empty());
    // GLSL に移せない行（CPU の道）: 範囲を渡さなければ表示範囲 [−2, 2] × [−1, 1] に入る正方形 [−1, 1]²。並びは iterate_positions
    let defs = "g(z) = z^2 - 1 + 0 erf(z)";
    let mut m = f5_plot("@iterate(g, 6)", defs, Some((&[], 8, 4)));
    assert!(m.fractal_glsl().is_empty());
    assert_eq!(m.fractal_motion_info(), [8.0, 4.0, 6.0, -1.0, 1.0, -1.0, 1.0, 0.0]);
    let data = m.take_fractal_motion();
    assert_eq!(data.len(), 2 * 32 * 7);
    let (xs, ys) = iterate_grid([-1.0, 1.0, -1.0, 1.0], 8, 4);
    let map = iter_map("@iterate(g, 6)", defs, &[]).unwrap();
    let want = iterate_positions(&map, &xs, &ys, 6).unwrap();
    assert_eq!(data.len(), want.len());
    assert!(data.iter().zip(&want).all(|(a, b)| a == b || (a.is_nan() && b.is_nan())));
    // 範囲と数は利用者の値のまま（長方形・表示範囲の外も）
    let m = f5_plot("@iterate(g, 6)", defs, Some((&[3.0, 7.0, -1.0, 0.0], 5, 3)));
    assert_eq!(m.fractal_motion_info(), [5.0, 3.0, 6.0, 3.0, 7.0, -1.0, 0.0, 0.0]);
    // その 1 回だけ効く: 次の plot は固定の見せ方（脱出時間の行は予備の画像）
    let line = "@escape(z_0, 30)";
    let esc = "z_(n+1) = z_(n)^2 - 1 + 0 erf(z_(n))\nz_0 = x + i y";
    let m = f5_plot(line, esc, Some((&[], 4, 4)));
    assert_eq!(m.fractal_motion_info()[..3], [4.0, 4.0, 30.0]);
    assert!(m.fractal_raster_info().is_empty());
    let m = f5_plot(line, esc, None);
    assert!(m.fractal_motion_info().is_empty());
    assert_eq!(m.fractal_raster_info().len(), 6);
    // ニュートン法の行（CPU の道）は、軌道の後ろに点ごとの行き着く根の番号（固定の見せ方の newton_values と同じ）
    let nd = "f(z) = z^3 - 1 + 0 erf(z)";
    let mut m = f5_plot("@newton(f, 30)", nd, Some((&[-1.0, 1.0, -1.0, 1.0], 6, 6)));
    let info = m.fractal_motion_info();
    assert_eq!(info[7], 1.0);
    let data = m.take_fractal_motion();
    assert_eq!(data.len(), 2 * 36 * 31 + 36);
    let roots: Vec<f32> = data[2 * 36 * 31..].to_vec();
    assert!(roots.iter().all(|&r| (-1.0..3.0).contains(&r) && r.fract() == 0.0), "{roots:?}");
    assert!(roots.iter().filter(|&&r| r >= 0.0).count() >= 30, "{roots:?}");
}


// ---- F6: 一般化ニュートン法と収束の図（緩和係数 a・2 変数のニュートン法・converge） ----

use graph_core::fractal::{
    converge_at, converge_gpu_of_line, converge_raster, converge_rule_of_line, converge_targets, converge_values, motion_path, MotionStyle,
};

/// 2D 表示（flat）で行 `source` を描く。`curves` は 2 変数のニュートン法の曲線を重ねるか（newton_style）
fn f6_plot(source: &str, defs: &str, names: &str, values: &[f64], curves: bool) -> graph_core::MeshResult {
    graph_core::newton_style(curves);
    f3_plot(source, defs, names, values, true)
}

/// 表示範囲 rect を w × h 画素に分けた画素の中心
fn f6_pixels(rect: [f64; 4], w: usize, h: usize) -> (Vec<f64>, Vec<f64>) {
    let [x0, x1, y0, y1] = rect;
    let mut xs = Vec::with_capacity(w * h);
    let mut ys = Vec::with_capacity(w * h);
    for j in 0..h {
        for i in 0..w {
            xs.push(x0 + (i as f64 + 0.5) * (x1 - x0) / w as f64);
            ys.push(y0 + (j as f64 + 0.5) * (y1 - y0) / h as f64);
        }
    }
    (xs, ys)
}

#[test]
fn f6_relaxation_keeps_attracting_roots() {
    // a = 1.7（|1 − a| = 0.7）・0.7 + 0.9i（|1 − a| ≈ 0.949）: 根は a = 1 と同じ 3 つ（a を入れた規則が引き付ける）
    for a in ["1.7", "0.7 + 0.9i"] {
        let r = f3_rule(&format!("@newton(f, 50, {a})"), CUBIC, &[]).unwrap();
        let roots = newton_roots(&r, [-2.0, 2.0, -2.0, 2.0]);
        assert_eq!(roots.len(), 3, "a = {a}: {roots:?}");
        for (got, want) in roots.iter().zip(cube_roots_of_unity()) {
            assert!((got - want).norm() < 1e-10, "a = {a}: {got} ≠ {want}");
        }
        // 1 次の収束: 1 の近くの点も 1 回では着かず、何回もかかる（a = 1 なら 2 次の収束で数回。|1 − a| ≈ 0.949 では 100 回を超える）
        let v = newton_values(&r.rule, &roots, &[1.3], &[0.0], 1000);
        let v1 = newton_values(&f3_rule("@newton(f, 50)", CUBIC, &[]).unwrap().rule, &roots, &[1.3], &[0.0], 50);
        assert_eq!(v.root[0], 1, "a = {a}");
        assert!(v.count[0] > v1.count[0] + 3, "a = {a}: {} 回（a = 1 は {} 回）", v.count[0], v1.count[0]);
    }
    // a = 2.5（|1 − a| = 1.5）・a = 2（|1 − a| = 1。中立）: 単根は引き付けないので根が無く、「根に着く点がありません」
    for (a, rho) in [("2.5", "1.5"), ("2", "1")] {
        let r = f3_rule(&format!("@newton(f, 50, {a})"), CUBIC, &[]).unwrap();
        assert!(newton_roots(&r, [-2.0, 2.0, -2.0, 2.0]).is_empty(), "a = {a}");
        let m = f6_plot(&format!("@newton(f, 50, {a})"), CUBIC, "", &[], true);
        let kind = m.kind();
        assert!(kind.contains(&format!("根に着く点がありません（|1 − a| = {rho} ≥ 1）")), "{kind}");
        assert!(kind.contains("単根は点を引き付けません"), "{kind}");
        assert_eq!(m.fractal_info()[4], 0.0);
    }
    // 説明: a を書いた行は「a = 1.7」と 1 次の収束の一言。a を書かない行は今までどおり（F3）
    let kind = f6_plot("@newton(f, 50, 1.7)", CUBIC, "", &[], true).kind();
    assert!(kind.starts_with("ニュートン法（f(z) = 0・50 回まで・a = 1.7・根 3 個）"), "{kind}");
    assert!(kind.contains("|1 − a| = 0.7 倍になる 1 次の収束"), "{kind}");
    let kind = f6_plot("@newton(f, 50, 0.7 + 0.9i)", CUBIC, "", &[], true).kind();
    assert!(kind.contains("a = 0.7 + 0.9i"), "{kind}");
    assert_eq!(f6_plot("@newton(f, 50)", CUBIC, "", &[], true).kind(), "ニュートン法（f(z) = 0・50 回まで・根 3 個）");
}

#[test]
fn f6_double_root_converges_twice_as_fast_with_a_two() {
    // (z − 1)²(z + 1): 2 重根 1 では g′(1) = 1 − a/2。a = 1 は 1 次の収束（1/2 倍ずつ）、a = 2 は 2 次の収束に戻る（重根の修正ニュートン法）
    let defs = "f(z) = (z - 1)^2 (z + 1)";
    let starts: [(f64, f64); 6] = [(1.5, 0.3), (2.0, 0.0), (3.0, 0.0), (0.5, 0.2), (1.2, -0.1), (1.0, 0.8)];
    let (xs, ys): (Vec<f64>, Vec<f64>) = starts.iter().copied().unzip();
    let count = |a: &str| {
        let r = f3_rule(&format!("@newton(f, 200, {a})"), defs, &[]).unwrap();
        let roots = newton_roots(&r, [-2.0, 2.0, -2.0, 2.0]);
        let one = roots.iter().position(|z| (z - 1.0).norm() < 1e-4).expect("根 1");
        let v = newton_values(&r.rule, &roots, &xs, &ys, 200);
        assert!(v.root.iter().all(|&k| k == one as i32), "a = {a}: {:?}", v.root);
        v.count.iter().map(|&k| f64::from(k)).sum::<f64>()
    };
    let (k1, k2) = (count("1"), count("2"));
    println!("(z − 1)²(z + 1) の z = 1 への回数の合計: a = 1 で {k1}・a = 2 で {k2}");
    assert!(k2 <= k1 / 2.0, "a = 2: {k2}、a = 1: {k1}");
    // a = 2.5: 単根 −1 は引き付けない（|1 − a| = 1.5）が、2 重根 1 は引き付ける（|1 − a/2| = 0.25）
    let r = f3_rule("@newton(f, 200, 2.5)", defs, &[]).unwrap();
    let roots = newton_roots(&r, [-2.0, 2.0, -2.0, 2.0]);
    assert_eq!(roots.len(), 1, "{roots:?}");
    assert!((roots[0] - 1.0).norm() < 1e-4);
}

#[test]
fn f6_relaxation_slider_is_a_uniform() {
    // 緩和係数のスライダー a は uniform（値を変えても GLSL は同じ）。複素数のスライダーなら a・a.im の 2 つ
    let gpu = |a: (f64, f64), complex: &[&str]| {
        let p: Params = [("a".to_string(), Complex64::new(a.0, a.1))].into_iter().collect();
        let _d = graph_core::expand::install(graph_core::expand::Defs::parse(CUBIC, &p));
        let complex: Vec<String> = complex.iter().map(|s| s.to_string()).collect();
        newton_gpu_of_line("@newton(f, 50, a)", &p, &complex).unwrap()
    };
    let (g1, g2) = (gpu((1.7, 0.0), &[]), gpu((0.5, 0.0), &[]));
    assert_eq!(g1.glsl, g2.glsl);
    assert_eq!((g1.params.as_slice(), g2.values.as_slice()), (["a".to_string()].as_slice(), [0.5].as_slice()));
    let (c1, c2) = (gpu((0.7, 0.9), &["a"]), gpu((1.2, -0.3), &["a"]));
    assert_eq!(c1.glsl, c2.glsl);
    assert_eq!(c1.params, ["a", "a.im"]);
    assert_eq!(c2.values, [1.2, -0.3]);
    // a を書かない行の GLSL は F3 と同じ（a = 1 を掛けない）。a = 1 と書いた行も同じ規則
    let p = params(&[]);
    let _d = graph_core::expand::install(graph_core::expand::Defs::parse(CUBIC, &p));
    let plain = newton_gpu_of_line("@newton(f, 50)", &p, &[]).unwrap();
    assert!(!plain.glsl.contains("uParam"), "{}", plain.glsl);
    let r = f3_rule("@newton(f, 50, a)", CUBIC, &[("a", 1.7)]).unwrap();
    assert_eq!(r.relax, Complex64::new(1.7, 0.0));
    assert_eq!(newton_roots(&r, [-2.0, 2.0, -2.0, 2.0]).len(), 3);
}

#[test]
fn f6_newton_errors() {
    let err = |line: &str, defs: &str| compile(line, defs, &[]).unwrap_err();
    assert!(err("@newton(f, 50, 0)", CUBIC).contains("緩和係数 a は 0 以外にしてください"));
    assert!(err("@newton(f, 50, x)", CUBIC).contains("緩和係数 a は、数とスライダーだけで書いてください"));
    assert!(err("@newton(f, 50, 1, 2)", CUBIC).contains("newton(f, 50) のように"));
    let two = "X(x, y) = x^2 + y - 1\nY(x, y) = y^2 - x";
    assert!(err("@newton((X, W), 50)", two).contains("2 変数のニュートン法の W が関数として定義されていません"));
    assert!(err("@newton((X, f), 50)", &format!("{two}\n{CUBIC}")).contains("2 変数のニュートン法の f は 2 変数の関数にしてください（引数が 1 個あります）"));
    assert!(err("@newton(X, 50)", two).contains("1 変数の関数にしてください（引数が 2 個あります）。2 変数なら newton((X, Y), 50)"));
    assert!(err("@newton((X, Y), 50)", "X(a, b) = a + b\nY(a, b) = a - y").contains("座標 x・y は使えません"));
    assert!(err("@newton((X, Y), 50)", "X(a, b) = 1\nY(a, b) = 2").contains("定数の関数には根がありません"));
}

#[test]
fn f6_two_variable_newton_matches_one_variable() {
    // (x³ − 3xy² − 1, 3x²y − y³) は z³ − 1 の実部・虚部（正則）なので、J⁻¹(X, Y) = f/f′ で、根も塗りも 1 変数の z³ − 1 と同じ
    let two = "X(x, y) = x^3 - 3x y^2 - 1\nY(x, y) = 3x^2 y - y^3";
    let rect = [-2.0, 2.0, -1.5, 1.5];
    let r2 = f3_rule("@newton((X, Y), 50)", two, &[]).unwrap();
    let r1 = f3_rule("@newton(f, 50)", CUBIC, &[]).unwrap();
    let roots2 = newton_roots(&r2, rect);
    let roots1 = newton_roots(&r1, rect);
    assert_eq!(roots2.len(), 3, "{roots2:?}");
    for (a, b) in roots2.iter().zip(&roots1) {
        assert!((a - b).norm() < 1e-10, "{a} ≠ {b}");
    }
    let (xs, ys) = f6_pixels(rect, 160, 120);
    let v2 = newton_values(&r2.rule, &roots2, &xs, &ys, 50);
    let v1 = newton_values(&r1.rule, &roots1, &xs, &ys, 50);
    let same = v1.root.iter().zip(&v2.root).filter(|(a, b)| a == b).count();
    let rate = same as f64 / xs.len() as f64;
    println!("2 変数と 1 変数の z³ − 1 の根の番号の一致: {:.3} %", rate * 100.0);
    assert!(rate >= 0.99, "{rate}");
    // 緩和係数も同じ形（a = 0.7 + 0.9i）
    let r2 = f3_rule("@newton((X, Y), 50, 0.7 + 0.9i)", two, &[]).unwrap();
    let r1 = f3_rule("@newton(f, 50, 0.7 + 0.9i)", CUBIC, &[]).unwrap();
    let v2 = newton_values(&r2.rule, &roots1, &xs, &ys, 50);
    let v1 = newton_values(&r1.rule, &roots1, &xs, &ys, 50);
    let same = v1.root.iter().zip(&v2.root).filter(|(a, b)| a == b).count();
    assert!(same as f64 / xs.len() as f64 >= 0.99, "{same}");
    // 書き方の空白（画面の \operatorname{newton}\left(\left(X,Y\right),40\right) は @newton ((X,Y),40) で来る）
    assert!(compile("@newton ((X,Y),40)", two, &[]).unwrap().starts_with("ニュートン法（X = Y = 0・2 変数・40 回まで"));
}

#[test]
fn f6_two_variable_roots_are_the_curve_intersections() {
    // (x² + y − 1, y² − x): 根の数は X = 0 と Y = 0 の交点の数と同じ。交点は x = y²、y⁴ + y − 1 = 0 の実数の解（符号の変わり目で数える）
    let two = "X(x, y) = x^2 + y - 1\nY(x, y) = y^2 - x";
    let quartic = |y: f64| y.powi(4) + y - 1.0;
    let crossings = (0..20_000).filter(|&k| {
        let (a, b) = (-10.0 + k as f64 * 1e-3, -10.0 + (k + 1) as f64 * 1e-3);
        quartic(a).signum() != quartic(b).signum()
    });
    let crossings = crossings.count();
    let r = f3_rule("@newton((X, Y), 50)", two, &[]).unwrap();
    let roots = newton_roots(&r, [-2.0, 2.0, -2.0, 2.0]);
    assert_eq!(roots.len(), crossings, "{roots:?}");
    assert_eq!(roots.len(), 2);
    for z in &roots {
        let (x, y) = (z.re, z.im);
        assert!((x * x + y - 1.0).abs() < 1e-10 && (y * y - x).abs() < 1e-10, "{z}");
    }
    // 2D の図: 曲線 X = 0・Y = 0 と根の点を重ねる（既定）。⚙ で切ると重ねない。どちらも画素ごとの図は同じ
    let m = f6_plot("@newton((X, Y), 50)", two, "", &[], true);
    assert!(m.kind().starts_with("ニュートン法（X = Y = 0・2 変数・50 回まで・根 2 個）"), "{}", m.kind());
    let with = m.positions().len();
    assert!(with > 100, "曲線の点 {with}");
    assert_eq!(m.fractal_info()[4], 2.0);
    let m = f6_plot("@newton((X, Y), 50)", two, "", &[], false);
    assert!(m.positions().is_empty());
    assert_eq!(m.fractal_info()[4], 2.0);
    // その 1 回だけ効く: 次は既定（重ねる）
    let m = f3_plot("@newton((X, Y), 50)", two, "", &[], true);
    assert_eq!(m.positions().len(), with);
    // det J = 0 の点（(x² + y − 1, y² − x) では 4xy + 1 = 0 の上）は値が有限でなくなり、着かない
    let v = newton_values(&r.rule, &roots, &[0.5], &[-0.5], 50);
    assert_eq!(v.root, [-1]);
}

const NOVA: &str = "z_(n+1) = z_(n) - (z_(n)^3 - 1)/(3 z_(n)^2) - 0.4\nz_0 = x + i y";

#[test]
fn f6_converge_finds_points_and_cycles() {
    // Nova（a = 1・c = −0.4）: 不動点は z³ + 1.2z² − 1 = 0 の解（g′ = 2c/z）。複素数の 2 つは引き付け、実数の 1 つ（≈ 0.72）は |g′| > 1 で、
    // その周りに周期 2 の軌道がある
    let p = params(&[]);
    let _d = graph_core::expand::install(graph_core::expand::Defs::parse(NOVA, &p));
    let cr = converge_rule_of_line("@converge(z_0, 100)", &p).unwrap();
    assert!(!cr.own);
    let at = converge_targets(&cr.rule, [-2.0, 2.0, -2.0, 2.0]);
    assert_eq!(at.periods, [1, 1, 2], "{at:?}");
    assert_eq!(at.group, [0, 1, 2, 2]);
    let g = |z: Complex64| z - (z * z * z - 1.0) / (3.0 * z * z) - 0.4;
    for z in &at.points[..2] {
        assert!((g(*z) - z).norm() < 1e-8, "不動点 {z}");
        assert!((2.0 * -0.4 / z).norm() < 1.0, "引き付ける {z}");
        assert!((z.powi(3) + 1.2 * z * z - 1.0).norm() < 1e-8);
    }
    let (a, b) = (at.points[2], at.points[3]);
    assert!((g(a) - b).norm() < 1e-7 && (g(b) - a).norm() < 1e-7 && (a - b).norm() > 0.1, "周期 2: {a}, {b}");
    // 押した点: 収束先と回数（基準の実装と同じ）
    let hit = converge_at(&cr, 0.5, 0.5).unwrap();
    let v = converge_values(&cr.rule, &at.points, false, &[0.5], &[0.5], 100);
    assert_eq!((hit.count as i32, hit.period), (v.count[0], at.periods[at.group[v.root[0] as usize] as usize]));
    graph_core::definitions(NOVA);
    let got = graph_core::converge_pick("@converge(z_0, 100)", "", &[], 0.5, 0.5);
    assert_eq!(got[..4], [f64::from(hit.count), hit.nu, 100.0, f64::from(hit.period)]);
    // 周期 2 の軌道だけの漸化式（z² − 1: 0 → −1 → 0）
    let defs = "z_(n+1) = z_(n)^2 - 1\nz_0 = x + i y";
    let _d = graph_core::expand::install(graph_core::expand::Defs::parse(defs, &p));
    let cr = converge_rule_of_line("@converge(z_0, 100)", &p).unwrap();
    let at = converge_targets(&cr.rule, [-2.0, 2.0, -2.0, 2.0]);
    assert_eq!(at.points, [Complex64::new(0.0, 0.0), Complex64::new(-1.0, 0.0)]);
    assert_eq!((at.group.as_slice(), at.periods.as_slice()), ([0, 0].as_slice(), [2].as_slice()));
    // 飛んでいく点（2 → 3 → 8 → …）は着かない
    let v = converge_values(&cr.rule, &at.points, false, &[2.0], &[0.0], 100);
    assert_eq!(v.root, [-1]);
}

#[test]
fn f6_converge_with_coordinates_in_the_rule() {
    // Nova のマンデルブロ集合の形（z₀ = 1・c = x + iy）: 収束先が点ごとに違うので |z_{n+1} − z_n| < ε で着いたとみなす（番号 0）
    let defs = "z_(n+1) = z_(n) - (z_(n)^3 - 1)/(3 z_(n)^2) + x + i y";
    let p = params(&[("z0", 1.0)]);
    let _d = graph_core::expand::install(graph_core::expand::Defs::parse(defs, &p));
    let cr = converge_rule_of_line("@converge(z_0, 100)", &p).unwrap();
    assert!(cr.own);
    let v = converge_values(&cr.rule, &[], true, &[-0.3, 0.0], &[0.0, 0.0], 100);
    assert_eq!(v.root, [0, 0]);
    // c = 0 は z₀ = 1 がちょうど不動点（1 回目の変化が 0）なので k = 0
    assert_eq!(v.count[1], 0);
    let hit = converge_at(&cr, -0.3, 0.0).unwrap();
    assert_eq!((hit.count as i32, hit.period), (v.count[0], 1));
    let z = hit.point;
    assert!((z - (z.powi(3) - 1.0) / (3.0 * z * z) - 0.3 - z).norm() < 1e-3, "{z}");
    let m = f6_plot("@converge(z_0, 100)", defs, "z0", &[1.0, 0.0], true);
    assert!(m.kind().starts_with("収束（z の漸化式・100 回まで・収束先は点ごと）"), "{}", m.kind());
    assert_eq!(m.fractal_info()[..5], [3.0, 100.0, 1e-4, 1.0, 0.0]);
}

#[test]
fn f6_converge_plot_and_errors() {
    // 2D: [3, N, ε, 点ごとか, m, 点の Re, Im …, 軌道の番号 …]・GLSL・収束先の点・説明
    let m = f6_plot("@converge(z_0, 100)", NOVA, "", &[], true);
    let info = m.fractal_info();
    assert_eq!(info[..5], [3.0, 100.0, 1e-4, 0.0, 4.0]);
    assert_eq!(info[13..], [0.0, 1.0, 2.0, 2.0]);
    assert!(m.fractal_glsl().contains("vec2 fStep(vec2 z, vec2 q)") && m.fractal_glsl().contains("収束"));
    assert_eq!(m.kind(), "収束（z の漸化式・100 回まで・収束先 点 2 個・周期 2 の軌道 1 個）");
    assert_eq!(m.positions().len() / 9, 4);
    // 3D: 描かずに説明
    let m = f3_plot("@converge(z_0, 100)", NOVA, "", &[], false);
    assert!(m.fractal_info().is_empty());
    assert!(m.kind().contains("収束の図は 2D 表示で描きます"), "{}", m.kind());
    // GPU に移せない規則は予備の画像（[番号, ν]。基準の実装と同じ）
    let defs = "z_(n+1) = z_(n) - (z_(n)^3 - 1)/(3 z_(n)^2) - 0.4 + 0 erf(z_(n))\nz_0 = x + i y";
    let mut m = f6_plot("@converge(z_0, 40)", defs, "", &[], true);
    assert!(m.fractal_glsl().is_empty());
    let ri = m.fractal_raster_info();
    let (w, h) = (ri[0] as usize, ri[1] as usize);
    let info = m.fractal_info();
    let pts: Vec<Complex64> = info[5..5 + 2 * info[4] as usize].chunks(2).map(|c| Complex64::new(c[0], c[1])).collect();
    let nu = m.take_fractal_raster();
    let p = params(&[]);
    let _d = graph_core::expand::install(graph_core::expand::Defs::parse(defs, &p));
    let cr = converge_rule_of_line("@converge(z_0, 40)", &p).unwrap();
    assert_eq!(nu, converge_raster(&cr.rule, &pts, false, [-2.0, 2.0, -2.0, 2.0], w, h, 40).nu);
    // GLSL はスライダーを uniform に（c を動かしても作り直さない）
    let p = params(&[("c", -0.4)]);
    let _d = graph_core::expand::install(graph_core::expand::Defs::parse("z_(n+1) = z_(n) - (z_(n)^3 - 1)/(3 z_(n)^2) + c\nz_0 = x + i y", &p));
    let g = converge_gpu_of_line("@converge(z_0, 100)", &p, &[]).unwrap();
    assert_eq!(g.params, ["c"]);
    // 誤り
    let err = |line: &str, defs: &str| compile(line, defs, &[]).unwrap_err();
    assert!(err("@converge(z_0)", NOVA).contains("converge(z_0, 50) のように"));
    assert!(err("@converge(z_0, 0)", NOVA).contains("converge の回数は 1 以上"));
    // 3 つ前の項は使えない（2 つ前の項は F7 から使える）
    assert!(err("@converge(z_0, 50)", "z_(n+1) = z_(n) + z_(n-2)\nz_0 = x\nz_1 = y\nz_2 = x").contains("converge は z_{n+1} = (z_n の式) か (z_n・z_{n-1} の式) の形の漸化式で使えます"));
    assert!(err("@converge(w_0, 50)", NOVA).contains("数列 w の定義を追加してください"));
}

#[test]
fn f6_motion_works_with_relaxation_and_converge() {
    // 動きの見せ方（F5）も a 付きの規則で動く: 1 回の反復は z − a f/f′。CPU の道の行き着く根の番号は固定の見せ方と同じ
    let defs = "f(z) = z^3 - 1 + 0 erf(z)";
    let mut m = f5_plot("@newton(f, 30, 1.7)", defs, Some((&[-1.0, 1.0, -1.0, 1.0], 6, 6)));
    let data = m.take_fractal_motion();
    assert_eq!(data.len(), 2 * 36 * 31 + 36);
    let r = f3_rule("@newton(f, 30, 1.7)", defs, &[]).unwrap();
    let (xs, ys) = iterate_grid([-1.0, 1.0, -1.0, 1.0], 6, 6);
    let want = iterate_positions(&IterMap::from_rule(&r.rule, IterShape::Complex), &xs, &ys, 30).unwrap();
    assert!(data[..want.len()].iter().zip(&want).all(|(a, b)| a == b || (a.is_nan() && b.is_nan())));
    // 1 回目の位置は z₀ − 1.7 (z₀³ − 1)/(3z₀²)
    let z0 = Complex64::new(xs[7], ys[7]);
    let z1 = z0 - 1.7 * (z0.powi(3) - 1.0) / (3.0 * z0 * z0);
    assert!((f64::from(data[2 * 36 + 14]) - z1.re).abs() < 1e-5 && (f64::from(data[2 * 36 + 15]) - z1.im).abs() < 1e-5);
    // 収束の図も動きの見せ方に使える（行き着く先の番号つき）
    let rule = {
        let p = params(&[]);
        let _d = graph_core::expand::install(graph_core::expand::Defs::parse(NOVA, &p));
        converge_rule_of_line("@converge(z_0, 20)", &p).unwrap().rule
    };
    let at = converge_targets(&rule, [-2.0, 2.0, -2.0, 2.0]);
    let style = MotionStyle { motion: true, rect: Some([-1.0, 1.0, -1.0, 1.0]), nx: 4, ny: 4 };
    let path = motion_path(&rule, IterShape::Complex, Some(&at.points), &style, [-2.0, 2.0, -2.0, 2.0]).unwrap();
    assert_eq!(path.data.len(), 2 * 16 * 21 + 16);
    let gpu = f5_plot("@converge(z_0, 40)", NOVA, Some((&[], 8, 8)));
    assert!(gpu.fractal_glsl().contains("fStep") && gpu.fractal_motion_info().is_empty());
}

// ---- F7: 漸化式の広げ方（組の状態・定義の行・臨界点） ----

/// 2D 表示で定義の行 `source` を描く。`fractal` はフラクタルの行だけが使う定義の名前（画面が渡す fractal_defs）
fn f7_def_plot(source: &str, defs: &str, fractal: &str) -> graph_core::MeshResult {
    graph_core::fractal_defs(fractal);
    f3_plot(source, defs, "", &[], true)
}

#[test]
fn f7_fractal_rows_report_the_definitions_they_use() {
    // 画面は、フラクタルの行の「使った定義」（used_defs）から、描かない定義の名前を決める
    let m = f3_plot("@newton(f, 40)", CUBIC, "", &[], true);
    assert!(m.used_defs().split(',').any(|n| n == "f"), "{}", m.used_defs());
    let two = "X(x, y) = x^2 + y - 1\nY(x, y) = y^2 - x";
    let m = f3_plot("@newton((X, Y), 50)", two, "", &[], true);
    let used: Vec<String> = m.used_defs().split(',').map(String::from).collect();
    assert!(used.contains(&"X".to_string()) && used.contains(&"Y".to_string()), "{used:?}");
    // 漸化式の中で使った関数（バーニングシップの B）も、脱出時間の行の使った定義に入る
    let defs = "B(z) = abs(Re(z)) + i abs(Im(z))\nz_(n+1) = B(z_(n))^2 + x + i y";
    let m = f2_plot("@escape(z_0, 50)", defs, "z0", &[0.0, 0.0], "", true, 0.0);
    assert!(m.used_defs().split(',').any(|n| n == "B"), "{}", m.used_defs());
    let m = f3_plot("@iterate(g, 20)", "g(z) = z^2 - 1", "", &[], true);
    assert!(m.used_defs().split(',').any(|n| n == "g"), "{}", m.used_defs());
}

#[test]
fn f7_definitions_used_by_fractals_are_not_drawn() {
    // f(z) = z³ − 1 と newton(f, 40) だけの画面: 定義の行は曲線を描かない（線 0 本）
    let m = f7_def_plot("f(z) = z^3 - 1", "", "f");
    assert!(m.positions().is_empty(), "{} 個の座標", m.positions().len());
    assert_eq!(m.kind(), "f の定義（フラクタルの行で使う定義）");
    assert_eq!(m.def_name(), "f");
    // その 1 回だけ効く: 次は今までどおり y = f(x) を描く（ほかの行からも使われている・フラクタルの行が無い）
    let m = f7_def_plot("f(z) = z^3 - 1", "", "");
    assert!(m.curve() && !m.positions().is_empty());
    assert_eq!(m.kind(), "f の定義（y = f(x)）");
    // 2 変数のニュートン法の X・Y: 2D で z = X(x, y) の面が図全体を覆わない（面 0 枚）
    let two = "Y(x, y) = y^2 - x";
    let m = f7_def_plot("X(x, y) = x^2 + y - 1", two, "X,Y");
    assert!(m.positions().is_empty() && m.indices().is_empty() && m.raster_info().is_empty(), "{}", m.kind());
    assert_eq!(m.kind(), "X の定義（フラクタルの行で使う定義）");
    let m = f7_def_plot("X(x, y) = x^2 + y - 1", two, "");
    assert!(!m.positions().is_empty() || !m.raster_info().is_empty(), "フラクタルの行が無ければ今までどおり面: {}", m.kind());
    // iterate の平面の写像 g(x, y) = (y, −x)（座標の引数・組の値はベクトル場の矢印になる）も描かない
    let m = f7_def_plot("g(x, y) = (y, -x)", "", "g");
    assert!(m.positions().is_empty() && m.kind() == "g の定義（フラクタルの行で使う定義）", "{}", m.kind());
}

#[test]
fn f7_complex_valued_definitions_are_not_drawn() {
    // 複素数の値の定義は、フラクタルの行から使われていなくても y = f(x) を描かない（2026-12-11 に利用者が決めた）
    for def in ["B(z) = abs(Re(z)) + i abs(Im(z))", "h(z) = e^(i z)", "k(z) = conj(z)^2", "q(z) = z^2 + i", "r(z) = arg(z)"] {
        let m = f7_def_plot(def, "", "");
        let name = &def[..1];
        assert!(m.positions().is_empty(), "{def}: {} 個の座標", m.positions().len());
        assert_eq!(m.kind(), format!("{name} の定義（複素数の値）"), "{def}");
    }
    // 複素数のスライダー c を使う定義も
    graph_core::fractal_defs("");
    graph_core::definitions("s(z) = z^2 + c");
    let m = graph_core::plot(
        "s(z) = z^2 + c", &[-2.0, 2.0, -2.0, 2.0, -2.0, 2.0], 80, 24, "t", &[0.0, 5.0], "c", &[0.3, 0.2], "c", 3, &[0, 1, 2],
        &[0.0; 3], &[f64::NAN; 6], "", &[], 16, &[0.0; 10], &[0.0; 5], 0.0, 0, false, true, 1, false, 0,
    )
    .unwrap_or_else(|_| panic!("描けない"));
    assert!(m.positions().is_empty() && m.kind() == "s の定義（複素数の値）", "{}", m.kind());
    // 実数の値の定義は今までどおり描く（abs(x + i) は作りから実数）
    for def in ["f(x) = x^2", "m(x) = abs(x + i)", "p(x, y) = x y"] {
        let m = f7_def_plot(def, "", "");
        assert!(!m.positions().is_empty() || !m.raster_info().is_empty(), "{def}: {}", m.kind());
        assert!(!m.kind().contains("複素数の値"), "{def}: {}", m.kind());
    }
}

/// 組の状態のバーニングシップの形 (u, v) ↦ (−|u|u − v² + x, 2uv + y)（文書 3 の F7 の完了の条件 1）
pub const F7_PAIR: &str = "u_(n+1) = -abs(u_(n)) u_(n) - v_(n)^2 + x\nv_(n+1) = 2 u_(n) v_(n) + y";
/// 同じ写像を実部・虚部で書き直した 1 本の複素数の漸化式
pub const F7_ONE: &str = "z_(n+1) = -abs(Re(z_(n))) Re(z_(n)) - Im(z_(n))^2 + x + i (2 Re(z_(n)) Im(z_(n)) + y)";
/// 割線法 z_{n+1} = z_n − f(z_n)(z_n − z_{n−1}) / (f(z_n) − f(z_{n−1}))（f(z) = z³ − 1。初項は z_0 = q・z_1 = q + 0.01）
pub const F7_SECANT: &str = "f(z) = z^3 - 1\nz_(n+1) = z_(n) - f(z_(n)) (z_(n) - z_(n-1)) / (f(z_(n)) - f(z_(n-1)))\nz_0 = x + i y\nz_1 = x + i y + 0.01";

#[test]
fn f7_pair_escape_matches_the_complex_rewrite() {
    // 組 (u_n, v_n) の脱出の回数が、実部・虚部で書き直した 1 本の式と画素ごとに同じ（CPU）
    let pair = rule("@escape(u_0, v_0, 100)", F7_PAIR, &[("u0", 0.0), ("v0", 0.0)]).unwrap();
    let one = rule("@escape(z_0, 100)", F7_ONE, &[("z0", 0.0)]).unwrap();
    assert!(pair.wide.is_none() && pair.dim() == 2, "実数の 2 本の組は 1 レーンに詰める");
    let (dp, d1) = (graph_core::fractal::rule_degree(&pair), graph_core::fractal::rule_degree(&one));
    assert_eq!(dp, d1);
    assert_eq!(dp, 2);
    let rect = [-2.5, 1.5, -2.0, 1.0];
    let a = escape_raster(&pair, rect, 200, 150, 100, 2.0, dp);
    let b = escape_raster(&one, rect, 200, 150, 100, 2.0, d1);
    let same = a.nu.iter().zip(&b.nu).filter(|(p, q)| p.to_bits() == q.to_bits()).count();
    assert_eq!(same, a.nu.len(), "ν がビットまで同じ画素 {same} / {}", a.nu.len());
    let inside = a.nu.iter().filter(|&&v| v < 0.0).count();
    assert!(inside > 1000 && inside < 20_000, "内側の画素 {inside}");
    // 行の説明・ジュリア集合の小窓（1 レーンなので出せる）
    assert_eq!(compile("@escape(u_0, v_0, 100)", F7_PAIR, &[("u0", 0.0), ("v0", 0.0)]).unwrap(), "脱出時間（組 (u, v) の漸化式・100 回まで・次数 2）");
    let p = params(&[("u0", 0.0), ("v0", 0.0)]);
    let _d = graph_core::expand::install(graph_core::expand::Defs::parse(F7_PAIR, &p));
    assert_eq!(graph_core::fractal::julia_ready_of_line("@escape(u_0, v_0, 100)", &p), Ok(true));
    // GPU の GLSL は 1 レーンの fStart・fStep のまま
    let g = graph_core::fractal::escape_gpu_of_line("@escape(u_0, v_0, 100)", &p, &[]).unwrap();
    assert!(g.glsl.contains("vec2 fStep(vec2 z, vec2 q)") && !g.glsl.contains("F_STATE4"));
}

#[test]
fn f7_three_and_four_sequences_use_a_vec4_state() {
    // 3 本・4 本の組は 2 レーン（vec4）。増えた成分が 0 のままなら、マンデルブロ集合と画素ごとに同じ回数
    let three = "a_(n+1) = a_(n)^2 - b_(n)^2 + x\nb_(n+1) = 2 a_(n) b_(n) + y\nc_(n+1) = c_(n) / 2";
    let four = format!("{three}\nd_(n+1) = d_(n) + c_(n)");
    let m = mandelbrot(60);
    let rect = [-2.0, 0.6, -1.2, 1.2];
    let want = escape_raster(&m, rect, 120, 90, 60, 2.0, 0);
    for (line, defs) in [("@escape(a_0, b_0, c_0, 60)", three.to_string()), ("@escape(a_0, b_0, c_0, d_0, 60)", four.clone())] {
        let r = rule(line, &defs, &[("a0", 0.0), ("b0", 0.0), ("c0", 0.0), ("d0", 0.0)]).unwrap();
        assert!(r.wide.is_some() && r.dim() == 4, "{line}");
        let got = escape_raster(&r, rect, 120, 90, 60, 2.0, 0);
        assert_eq!(got.nu, want.nu, "{line}");
    }
    // 脱出の判定は状態のユークリッドの長さ: c_0 = 3 なら、z₀ = 0 でも |s₀| = 3 > 2 で n = 0
    let r = rule("@escape(a_0, b_0, c_0, 60)", three, &[("a0", 0.0), ("b0", 0.0), ("c0", 3.0)]).unwrap();
    assert_eq!(escape_at(&r, -1.0, 0.0, 60, 2.0, 0), 0.0);
    // 次数: 4 次元の向きでも傾きがそろう（a, b の 2 乗の写像）とは限らないので、0 か 2
    let p = params(&[("a0", 0.0), ("b0", 0.0), ("c0", 0.0), ("d0", 0.0)]);
    let _d = graph_core::expand::install(graph_core::expand::Defs::parse(&four, &p));
    let g = graph_core::fractal::escape_gpu_of_line("@escape(a_0, b_0, c_0, d_0, 60)", &p, &[]).unwrap();
    assert!(g.glsl.contains("#define F_STATE4") && g.glsl.contains("vec4 iStep(vec4 s, vec2 q)") && g.glsl.contains("vec4 iStart(vec2 q)"), "{}", g.glsl);
    assert!(!g.glsl.contains("vec2 fStep("), "vec4 の状態では fStep を作らない");
    assert_eq!(graph_core::fractal::julia_ready_of_line("@escape(a_0, b_0, c_0, d_0, 60)", &p), Ok(false));
    let kind = compile("@escape(a_0, b_0, c_0, d_0, 60)", &four, &[("a0", 0.0), ("b0", 0.0), ("c0", 0.0), ("d0", 0.0)]).unwrap();
    assert!(kind.starts_with("脱出時間（組 (a, b, c, d) の漸化式・60 回まで"), "{kind}");
}

#[test]
fn f7_tuple_errors() {
    let p = &[("u0", 0.0), ("v0", 0.0)];
    // 5 本以上
    let five = "a_(n+1) = a_(n)\nb_(n+1) = b_(n)\nc_(n+1) = c_(n)\nd_(n+1) = d_(n)\ng_(n+1) = g_(n)";
    let e = compile("@escape(a_0, b_0, c_0, d_0, g_0, 10)", five, &[("a0", 0.0), ("b0", 0.0), ("c0", 0.0), ("d0", 0.0), ("g0", 0.0)]).unwrap_err();
    assert!(e.contains("4 本の漸化式まで"), "{e}");
    // 同じ数列が 2 回
    let e = compile("@escape(u_0, u_0, 10)", F7_PAIR, p).unwrap_err();
    assert!(e.contains("同じ数列 u が 2 回"), "{e}");
    // 組の外の 2 つ前の項
    let e = compile("@escape(u_0, v_0, 10)", "u_(n+1) = u_(n-1) + x\nv_(n+1) = v_(n)", p).unwrap_err();
    assert!(e.contains("組の状態は"), "{e}");
    // 2 項の漸化式で、初項が 1 つしか無い
    let e = compile("@converge(z_0, 50)", "f(z) = z^3 - 1\nz_(n+1) = z_(n) - f(z_(n)) (z_(n) - z_(n-1)) / (f(z_(n)) - f(z_(n-1)))\nz_0 = x + i y", &[]).unwrap_err();
    assert!(e.contains("初項が 2 つ要ります（z_0 と z_1 を定義してください）"), "{e}");
}

#[test]
fn f7_secant_method_reaches_the_roots() {
    // 割線法（前の 2 項を使う漸化式。状態は (z_n, z_{n−1})）で z³ − 1 の根に着く（F6 の 3 の完了の条件）
    let cr = {
        let p = params(&[]);
        let _d = graph_core::expand::install(graph_core::expand::Defs::parse(F7_SECANT, &p));
        converge_rule_of_line("@converge(z_0, 50)", &p).unwrap()
    };
    assert!(cr.rule.wide.is_some() && !cr.own);
    let at = converge_targets(&cr.rule, [-2.0, 2.0, -2.0, 2.0]);
    assert_eq!(at.periods, vec![1, 1, 1], "{at:?}");
    for (got, want) in at.points.iter().zip(cube_roots_of_unity()) {
        assert!((got - want).norm() < 1e-9, "{got} ≠ {want}");
    }
    // 表示範囲の 128² 点の 90 % 以上が根に着き（50 回では 94.5 %）、正の実軸の点は 1 に着く
    let (xs, ys) = f6_pixels([-2.0, 2.0, -2.0, 2.0], 128, 128);
    let v = converge_values(&cr.rule, &at.points, false, &xs, &ys, 50);
    let hit = v.root.iter().filter(|&&r| r >= 0).count();
    assert!(hit * 100 >= 90 * xs.len(), "着いた点 {hit} / {}", xs.len());
    let v = converge_values(&cr.rule, &at.points, false, &[0.5, 1.5, 3.0], &[0.0, 0.0, 0.0], 50);
    assert_eq!(v.root, [1, 1, 1], "{v:?}");
    // 押した点の値（止まった点は不動点。割線法は止まった次の回に 0/0 になるので、その前で止める）
    let a = converge_at(&cr, 1.5, 0.2).unwrap();
    assert!((a.point - Complex64::new(1.0, 0.0)).norm() < 1e-9 && a.period == 1, "{a:?}");
    // 2D の図の説明と GLSL（vec4 の状態）
    let m = f3_plot("@converge(z_0, 50)", F7_SECANT, "", &[], true);
    assert_eq!(m.kind(), "収束（z の 2 項の漸化式・50 回まで・収束先 点 3 個）");
    let p = params(&[]);
    let _d = graph_core::expand::install(graph_core::expand::Defs::parse(F7_SECANT, &p));
    let g = converge_gpu_of_line("@converge(z_0, 50)", &p, &[]).unwrap();
    assert!(g.glsl.contains("#define F_STATE4") && g.glsl.contains("vec4 iStep"), "{}", g.glsl);
}

#[test]
fn f7_tuple_converge_and_motion() {
    // 組の状態の収束の図: 実数の 2 本の組 (u, v) のニュートン法（z³ − 1 の実部・虚部）は、1 変数の z³ − 1 と同じ根
    let two = "u_(n+1) = (2 (u_(n)^3 - 3 u_(n) v_(n)^2) + 1) / (3 (u_(n)^2 + v_(n)^2)^2) (u_(n)^2 - v_(n)^2) + (2 (3 u_(n)^2 v_(n) - v_(n)^3)) / (3 (u_(n)^2 + v_(n)^2)^2) (2 u_(n) v_(n))\n\
               v_(n+1) = (2 (3 u_(n)^2 v_(n) - v_(n)^3)) / (3 (u_(n)^2 + v_(n)^2)^2) (u_(n)^2 - v_(n)^2) - (2 (u_(n)^3 - 3 u_(n) v_(n)^2) + 1) / (3 (u_(n)^2 + v_(n)^2)^2) (2 u_(n) v_(n))\n\
               u_0 = x\nv_0 = y";
    let p = params(&[]);
    let _d = graph_core::expand::install(graph_core::expand::Defs::parse(two, &p));
    let cr = converge_rule_of_line("@converge(u_0, v_0, 40)", &p).unwrap();
    assert!(cr.rule.wide.is_none());
    let at = converge_targets(&cr.rule, [-2.0, 2.0, -2.0, 2.0]);
    assert_eq!(at.points.len(), 3, "{at:?}");
    for (got, want) in at.points.iter().zip(cube_roots_of_unity()) {
        assert!((got - want).norm() < 1e-9, "{got} ≠ {want}");
    }
    // 2 レーンの規則も、点の群を動かす見せ方（F5）の軌道は同じ形（描く位置はレーン 0）
    let sp = {
        let p = params(&[]);
        let _d = graph_core::expand::install(graph_core::expand::Defs::parse(F7_SECANT, &p));
        converge_rule_of_line("@converge(z_0, 50)", &p).unwrap()
    };
    let map = IterMap::from_rule(&sp.rule, IterShape::Complex);
    assert_eq!(map.dim(), 4);
    // 着いた後も 0/0 で消えずに根に留まる（EscapeRule::hold）
    let path = iterate_path(&map, 1.5, 0.2, 30);
    let last = path.last().unwrap();
    assert!((last[0] - 1.0).abs() < 1e-9 && last[1].abs() < 1e-9, "{last:?}");
    // 状態の成分 2・3 は z_{n−1}
    assert_eq!(path[3][2..], path[2][..2]);
}

#[test]
fn f7_iterate_with_sequences() {
    // iterate(u_0, v_0, N): 漸化式の組で書いたエノン写像は、平面の写像 g(x, y) = (1 − 1.4x² + y, 0.3x) と同じ点の動き（CPU の道で比べる）
    let pair = "u_(n+1) = 1 - 1.4 u_(n)^2 + v_(n) + 0 erf(u_(n))\nv_(n+1) = 0.3 u_(n)\nu_0 = x\nv_0 = y";
    let mut m = f5_plot("@iterate(u_0, v_0, 8)", pair, Some((&[], 6, 5)));
    assert_eq!(m.kind(), "反復の写像（組 (u, v) の漸化式・8 回まで）（GPU に移せない関数を使うので、点の軌道を CPU で前もって計算します）");
    assert_eq!(m.fractal_info()[0], 2.0);
    let data = m.take_fractal_motion();
    let (xs, ys) = iterate_grid([-1.0, 1.0, -1.0, 1.0], 6, 5);
    let map = iter_map("@iterate(g, 8)", "g(x, y) = (1 - 1.4 x^2 + y + 0 erf(x), 0.3 x)", &[]).unwrap();
    let want = iterate_positions(&map, &xs, &ys, 8).unwrap();
    assert_eq!(data.len(), want.len());
    assert!(data.iter().zip(&want).all(|(a, b)| a == b || (a - b).abs() <= 1e-6 * a.abs().max(1.0) || (a.is_nan() && b.is_nan())));
    // GPU に移せる式は GLSL を渡す（2 項の漸化式の割線法は vec4 の状態）
    let m = f5_plot("@iterate(z_0, 30)", F7_SECANT, None);
    assert!(m.fractal_glsl().contains("vec4 iStep") && m.kind() == "反復の写像（z の 2 項の漸化式・30 回まで）", "{}", m.kind());
    // 関数の形は今までどおり
    let m = f5_plot("@iterate(g, 40)", "g(z) = z^2 - 1", None);
    assert!(m.fractal_glsl().contains("vec2 fStep"));
}

/// 脱出時間の行の臨界点の案内（fractal_critical）の候補 [LaTeX, 文, 度数, 中心の値か]
fn f7_critical(defs: &str, z0: f64) -> (String, Vec<Vec<String>>) {
    // 座標を使う初項の行があれば、初項のスライダー z0 は無い（スライダーが座標の初項より先に読まれるため）
    let m = if defs.contains("z_0 =") {
        f2_plot("@escape(z_0, 50)", defs, "", &[], "", true, 0.0)
    } else {
        f2_plot("@escape(z_0, 50)", defs, "z0", &[z0, 0.0], "", true, 0.0)
    };
    let s = m.fractal_critical();
    let mut lines = s.lines();
    let head = lines.next().unwrap_or_default().to_string();
    (head, lines.map(|l| l.split('\t').map(String::from).collect()).collect())
}

#[test]
fn f7_critical_point_hints() {
    // z² + cz（c = x + iy）: 臨界点は −c/2。初項 z_0 = 0 は違うので、候補を出す
    let (head, c) = f7_critical("z_(n+1) = z_(n)^2 + (x + i y) z_(n)", 0.0);
    assert_eq!(head, "z\t0");
    assert_eq!(c, [["-\\frac{x+iy}{2}", "-(x + iy)/2", "1", "0"]]);
    // z³ − 3z + c: ±1
    let (_, c) = f7_critical("z_(n+1) = z_(n)^3 - 3 z_(n) + x + i y", 0.0);
    assert_eq!(c, [["-1", "-1", "1", "0"], ["1", "1", "1", "0"]]);
    // z⁶/6 − 0.8z⁵ + z⁴ + c: R′ = z³ (z − 2)² なので 0（重なり 3）と 2（重なり 2）
    let sextic = "z_(n+1) = z_(n)^6 / 6 - 0.8 z_(n)^5 + z_(n)^4 + x + i y";
    let (_, c) = f7_critical(sextic, 0.5);
    assert_eq!(c, [["0", "0", "3", "0"], ["2", "2", "2", "0"]]);
    // 初項がどれかの臨界点なら案内しない（z_0 = 0・2）
    assert!(f7_critical(sextic, 0.0).1.is_empty());
    assert!(f7_critical(sextic, 2.0).1.is_empty());
    assert!(f7_critical(MANDELBROT, 0.0).1.is_empty());
    // 座標を使う初項が臨界点 −c/2 なら案内しない
    assert!(f7_critical("z_(n+1) = z_(n)^2 + (x + i y) z_(n)\nz_0 = -(x + i y)/2", 0.0).1.is_empty());
    // マンデルブロ集合 z² + c で初項が 0 でなければ 0
    assert_eq!(f7_critical(MANDELBROT, 0.3).1, [["0", "0", "1", "0"]]);
    // 案内しない形: z で微分できない（バーニングシップ）・多項式でない（e^z + c）・ジュリア集合の形（規則が座標を使わない）
    assert!(f7_critical(F7_ONE, 0.3).1.is_empty());
    assert!(f7_critical("z_(n+1) = exp(z_(n)) + x + i y", 0.3).1.is_empty());
    assert!(f7_critical("z_(n+1) = z_(n)^2 - 1\nz_0 = x + i y", 0.0).1.is_empty());
    // c の 1 次式でない臨界点（z³ − 3c² z + c の ±c は 1 次式。z³ − 3 c³ z の臨界点 ±c^{3/2} は 1 次式でない）は中心の c での値
    let (_, c) = f7_critical("z_(n+1) = z_(n)^3 - 3 (x + i y)^2 z_(n) + x + i y", 0.0);
    // 中心 c₀ = −0.75 では +c が −0.75・−c が 0.75（実部の順）
    assert_eq!(c, [["x+iy", "(x + iy)", "1", "0"], ["-\\left(x+iy\\right)", "-(x + iy)", "1", "0"]]);
    let (_, c) = f7_critical("z_(n+1) = z_(n)^3 - 3 (x + i y)^3 z_(n) + 1", 0.0);
    assert_eq!(c.len(), 2, "{c:?}");
    assert!(c.iter().all(|r| r[3] == "1"), "{c:?}");
}

// ---- F8: 色の付け方を増やす（塗り方の値の基準の実装） ----

use graph_core::fractal::{
    escape_colors, escape_values, newton_colors, trap_seed, InnerPaint, OuterPaint, Paint, TrapShape, REGION_CONV, REGION_IN, REGION_OUT, REGION_UND,
};

#[test]
fn f8_count_paint_keeps_the_escape_values() {
    // 塗り方が今まで（回数）なら、記録の ν は escape_values と同じ。脱出しない点は内側
    let m = mandelbrot(200);
    let xs: Vec<f64> = (0..400).map(|k| -2.2 + 3.0 * f64::from(k) / 400.0).collect();
    let ys: Vec<f64> = (0..400).map(|k| -1.2 + 2.4 * f64::from((k * 37) % 400) / 400.0).collect();
    let nu = escape_values(&m, &xs, &ys, 200, 256.0, 2);
    let rec = escape_colors(&m, &xs, &ys, 200, 256.0, 2, &Paint::default());
    for (k, r) in rec.iter().enumerate() {
        if nu[k] < 0.0 {
            assert_eq!(r[0], REGION_IN, "点 {k}");
        } else {
            assert_eq!((r[0], r[1]), (REGION_OUT, nu[k]), "点 {k}");
        }
    }
}

#[test]
fn f8_mandelbrot_interior_periods() {
    // 周期が分かっている成分の中心: 主カージオイド c = 0（周期 1）・左の円 c = −1（周期 2）・上の大きな芽 c = −0.1226 + 0.7449i（周期 3）・
    // c = −1.3107（周期 4）。成分の中の中心から少しずれた点も同じ周期
    let m = mandelbrot(1000);
    let paint = Paint { inner: InnerPaint::Period, ..Paint::default() };
    let pts = [(0.0, 0.0, 1.0), (0.1, 0.1, 1.0), (-1.0, 0.0, 2.0), (-1.05, 0.05, 2.0), (-0.1226, 0.7449, 3.0), (-0.11, 0.76, 3.0), (-1.3107, 0.0, 4.0)];
    let xs: Vec<f64> = pts.iter().map(|p| p.0).collect();
    let ys: Vec<f64> = pts.iter().map(|p| p.1).collect();
    let rec = escape_colors(&m, &xs, &ys, 1000, 2.0, 2, &paint);
    for (k, (x, y, p)) in pts.iter().enumerate() {
        assert_eq!((rec[k][0], rec[k][2]), (REGION_IN, *p as f32), "c = {x} + {y}i");
    }
    // 外の点は外側のまま
    let out = escape_colors(&m, &[0.5], &[0.0], 1000, 2.0, 2, &paint);
    assert_eq!(out[0][0], REGION_OUT);
    // 周期の切り替えの前後で、内側の |z_N|・偏角も出る
    let modulus = escape_colors(&m, &[-1.0], &[0.0], 1000, 2.0, 2, &Paint { inner: InnerPaint::Modulus, ..Paint::default() });
    // c = −1 の z は 0 → −1 → 0 → …。N = 1000（偶数）で z_N = 0
    assert_eq!(modulus[0], [REGION_IN, -1.0, 0.0, 0.0]);
    let arg = escape_colors(&m, &[-1.0], &[0.0], 999, 2.0, 2, &Paint { inner: InnerPaint::Arg, ..Paint::default() });
    assert!((f64::from(arg[0][2]) - std::f64::consts::PI).abs() < 1e-6, "{:?}", arg[0]);
}

#[test]
fn f8_period_not_found_is_undetermined() {
    // c = −1.9 は実軸の上のカオス的な軌道（有界で、周期軌道に吸い込まれない）。64 回までの周期は見つからない
    let m = mandelbrot(200);
    let rec = escape_colors(&m, &[-1.9], &[0.0], 200, 2.0, 2, &Paint { inner: InnerPaint::Period, ..Paint::default() });
    assert_eq!(rec[0][0], REGION_UND, "{:?}", rec[0]);
    // 境目の放物的な点 c = 0.25 は z → 1/2 へ 1/n の速さで近づく。N = 50 でも 1 回の動きが 10⁻³ 未満なので、周期 1 と決まる（PERIOD_TOL の粗さ）
    let m = mandelbrot(50);
    let rec = escape_colors(&m, &[0.25], &[0.0], 50, 2.0, 2, &Paint { inner: InnerPaint::Period, ..Paint::default() });
    assert_eq!((rec[0][0], rec[0][2]), (REGION_IN, 1.0), "{:?}", rec[0]);
}

#[test]
fn f8_orbit_trap_distances() {
    let m = mandelbrot(200);
    let paint = Paint { outer: OuterPaint::Trap, ..Paint::default() };
    // c = 0.3 の軌道は 0, 0.3, 0.39, 0.4521, … と増えて飛んでいく。z₀ は入れないので、罠の点 0 との距離の最小は |z₁| = 0.3
    let r = escape_colors(&m, &[0.3], &[0.0], 200, 256.0, 2, &paint);
    assert_eq!(r[0][0], REGION_OUT);
    assert!((f64::from(r[0][2]) - 0.3).abs() < 1e-7, "{:?}", r[0]);
    // 罠の点 d = 0.4: |z₂ − 0.4| = |0.39 − 0.4| = 0.01 が最小
    let r = escape_colors(&m, &[0.3], &[0.0], 200, 256.0, 2, &Paint { trap_point: Complex64::new(0.4, 0.0), ..paint });
    assert!((f64::from(r[0][2]) - 0.01).abs() < 1e-6, "{:?}", r[0]);
    // 線の罠: c = 0.3 は実軸の上なので、実軸との距離は 0。虚軸との距離は |z₁| = 0.3。十字は近い方
    for (shape, want) in [(TrapShape::Real, 0.0), (TrapShape::Imag, 0.3), (TrapShape::Cross, 0.0)] {
        let r = escape_colors(&m, &[0.3], &[0.0], 200, 256.0, 2, &Paint { trap: shape, ..paint });
        assert!((f64::from(r[0][2]) - want).abs() < 1e-7, "{shape:?}: {:?}", r[0]);
    }
}

#[test]
fn f8_stripe_and_binary() {
    let m = mandelbrot(200);
    let xs: Vec<f64> = (0..300).map(|k| -2.2 + 3.0 * f64::from(k) / 300.0).collect();
    let ys: Vec<f64> = (0..300).map(|k| 0.05 + 1.1 * f64::from((k * 7) % 300) / 300.0).collect();
    let stripe = escape_colors(&m, &xs, &ys, 200, 256.0, 2, &Paint { outer: OuterPaint::Stripe, ..Paint::default() });
    let mut outside = 0;
    for r in &stripe {
        if r[0] == REGION_OUT {
            outside += 1;
            assert!((0.0..=1.0).contains(&r[2]), "{r:?}");
        }
    }
    assert!(outside > 100);
    // 偏角の 2 色: 脱出した z_n の虚部の符号（c = 3i は z₁ = 3i で脱出（R = 2）→ 1、c = −3i → 0）
    let b = escape_colors(&m, &[0.0, 0.0], &[3.0, -3.0], 200, 2.0, 2, &Paint { outer: OuterPaint::Binary, ..Paint::default() });
    assert_eq!((b[0][2], b[1][2]), (1.0, 0.0));
    // 縞の値は回数の境で続く: 実軸の上の隣り合う点（脱出の回数が 1 違う所）で、差が小さい
    let xs: Vec<f64> = (0..2000).map(|k| 0.26 + 0.5 * f64::from(k) / 2000.0).collect();
    let ys = vec![1e-3; xs.len()];
    let s = escape_colors(&m, &xs, &ys, 200, 1e6, 2, &Paint { outer: OuterPaint::Stripe, stripe: 1.0, ..Paint::default() });
    let jumps = s.windows(2).filter(|w| w[0][0] == REGION_OUT && w[1][0] == REGION_OUT).map(|w| (w[0][2] - w[1][2]).abs()).fold(0.0_f32, f32::max);
    assert!(jumps < 0.05, "縞の値の跳び {jumps}");
}

#[test]
fn f8_trap_seed_is_the_orbit_of_zero() {
    // ジュリア集合 z² − 1（初項が座標）: 0 → −1 → 0 → …。1,000 回（偶数）で 0
    let julia = rule("@escape(z_0, 100)", "z_(n+1) = z_(n)^2 - 1\nz_0 = x + i y", &[]).unwrap();
    assert_eq!(trap_seed(&julia), Some(Complex64::new(0.0, 0.0)));
    // c = −0.12 + 0.75i（兎）: 吸引的な周期 3 の軌道の点
    let rabbit = rule("@escape(z_0, 100)", "z_(n+1) = z_(n)^2 - 0.12 + 0.75 i\nz_0 = x + i y", &[]).unwrap();
    let s = trap_seed(&rabbit).unwrap();
    let g = |z: Complex64| z * z + Complex64::new(-0.12, 0.75);
    assert!((g(g(g(s))) - s).norm() < 1e-9, "{s}");
    // マンデルブロ集合の形（規則が座標を使う）・飛んでいく軌道は None
    assert_eq!(trap_seed(&mandelbrot(100)), None);
    let away = rule("@escape(z_0, 100)", "z_(n+1) = z_(n)^2 + 1\nz_0 = x + i y", &[]).unwrap();
    assert_eq!(trap_seed(&away), None);
}

#[test]
fn f8_newton_other_orbit_and_divergence() {
    // z³ − 2z + 2 のニュートン法: 0 の近くの点は周期 2 の軌道 0 ↔ 1 に吸い込まれる（根には着かない）
    let nr = f8_newton("f(z) = z^3 - 2z + 2", "@newton(f, 60)");
    let roots = newton_roots(&nr, [-2.0, 2.0, -2.0, 2.0]);
    assert_eq!(roots.len(), 3);
    let xs = [0.01, 1.0, -1.77, 0.05];
    let ys = [0.0, 0.01, 0.0, -0.02];
    let plain = newton_colors(&nr.rule, &roots, false, &xs, &ys, 60, &Paint::default());
    let vals = newton_values(&nr.rule, &roots, &xs, &ys, 60);
    for k in 0..xs.len() {
        // 領域を見分けないときは、今までの値（着いた根・ν）と同じ
        if vals.root[k] >= 0 {
            assert_eq!((plain[k][0], plain[k][1], plain[k][2]), (REGION_CONV, vals.nu[k], vals.root[k] as f32));
        } else {
            assert_eq!(plain[k][0], REGION_UND);
        }
    }
    let regions = newton_colors(&nr.rule, &roots, false, &xs, &ys, 60, &Paint { regions: true, ..Paint::default() });
    assert_eq!((regions[0][0], regions[0][2]), (REGION_IN, 2.0), "{:?}", regions[0]);
    assert_eq!((regions[1][0], regions[1][2]), (REGION_IN, 2.0), "{:?}", regions[1]);
    assert_eq!(regions[2][0], REGION_CONV, "実の根 −1.77 の近く");
    assert_eq!((regions[3][0], regions[3][2]), (REGION_IN, 2.0));
    // 発散: e^z のニュートン法 z − 1 は左へ 1 ずつ進むだけで発散しない。z² + 1 の … ではなく、規則が飛んでいく漸化式で見る
    let cr = {
        let p = params(&[]);
        let _d = graph_core::expand::install(graph_core::expand::Defs::parse("z_(n+1) = z_(n)^2\nz_0 = x + i y", &p));
        converge_rule_of_line("@converge(z_0, 100)", &p).unwrap()
    };
    let at = converge_targets(&cr.rule, [-2.0, 2.0, -2.0, 2.0]);
    let r = newton_colors(&cr.rule, &at.points, cr.own, &[0.5, 1.5, 1.0], &[0.0, 0.0, 0.0], 100, &Paint { regions: true, ..Paint::default() });
    assert_eq!(r[0][0], REGION_CONV, "0 に着く");
    // 1.5 → 2.25 → 5.06 → 25.6 → 656 → 4.3e5 → 1.85e11（6 回目で 10⁶ を超える）
    assert_eq!((r[1][0], r[1][1]), (REGION_OUT, 6.0), "{:?}", r[1]);
    // 1 はちょうど不動点（反発的。収束先の一覧に無い）: 周期 1 で根から離れているので「ほかの軌道」
    assert_eq!((r[2][0], r[2][2]), (REGION_IN, 1.0), "{:?}", r[2]);
}

fn f8_newton(defs: &str, line: &str) -> graph_core::fractal::NewtonRule {
    let p = params(&[]);
    let _d = graph_core::expand::install(graph_core::expand::Defs::parse(defs, &p));
    newton_rule_of_line(line, &p).unwrap()
}

#[test]
fn f8_speed_counts_are_continuous_for_linear_convergence() {
    // Nova z − (z³ − 1)/(3z²) − 0.4: 不動点で g′ ≠ 0 の 1 次の収束。2 次の式の ν は回数 k の少し下に寄って段になるが、ν₁ は段の間でも続く。
    // 吸い込まれる点 r のすぐ近く（境目の無い所）の線の上で比べる
    let p = params(&[]);
    let _d = graph_core::expand::install(graph_core::expand::Defs::parse(NOVA, &p));
    let cr = converge_rule_of_line("@converge(z_0, 100)", &p).unwrap();
    let at = converge_targets(&cr.rule, [-2.0, 2.0, -2.0, 2.0]);
    let r = at.points[0];
    let xs: Vec<f64> = (0..3000).map(|k| r.re + 0.02 + 0.2 * f64::from(k) / 3000.0).collect();
    let ys = vec![r.im; xs.len()];
    let rec = newton_colors(&cr.rule, &at.points, false, &xs, &ys, 100, &Paint::default());
    let mut steps = 0.0_f32;
    let mut jump = 0.0_f32;
    for w in rec.windows(2) {
        assert!(w[0][0] == REGION_CONV && w[0][2] == 0.0, "{:?}", w[0]);
        steps = steps.max((w[0][1] - w[1][1]).abs());
        jump = jump.max((w[0][3] - w[1][3]).abs());
    }
    for r in &rec {
        // ν₁ は [k − 1, k]（k = ⌈ν⌉）
        assert!(r[3] <= r[1].ceil() + 1e-3 && r[3] >= r[1].ceil() - 1.0 - 1e-3, "{r:?}");
    }
    assert!(steps > 0.5, "2 次の式の ν は段で跳ぶ: {steps}");
    assert!(jump < 0.05, "ν₁ の隣の画素との差の最大 {jump}");
}

#[test]
fn f8_ifs_point_shades() {
    // IFS の点の色の位置（文書 3 の F8）: 写像の番号の並び s ← (s + k/(m−1))/2。カントール集合では左の写像 f が 0、右の g が 1 なので、
    // 色の位置は x と同じ順に並ぶ（どちらも番号の並びの辞書式の順）
    let cantor = "f(x) = x/3\ng(x) = x/3 + 2/3";
    let pts = ifs_points("@ifs(f, g, 6)", cantor, &[]).unwrap();
    let sh = graph_core::ifs::take_shades();
    assert_eq!(sh.len(), pts.len());
    let mut by_x: Vec<(f64, f32)> = pts.iter().map(|p| p[0]).zip(sh.iter().copied()).collect();
    by_x.sort_by(|a, b| a.0.total_cmp(&b.0));
    assert!(by_x.windows(2).all(|w| w[1].1 > w[0].1), "深さの点の色が x の順でない");
    // 左端（全部 f）は 0.5 · 2⁻⁶、右端（全部 g）は 1 − 0.5 · 2⁻⁶
    assert!((by_x[0].1 - 0.5 / 64.0).abs() < 1e-6 && (by_x[63].1 - (1.0 - 0.5 / 64.0)).abs() < 1e-6, "{:?}", (by_x[0], by_x[63]));
    // 取り出すのは 1 回だけ
    assert!(graph_core::ifs::take_shades().is_empty());
    // カオス・ゲームも同じ順（100 回の助走の後なので、並びの違いは 2⁻¹⁰⁰ より小さい所だけ）
    let pts = ifs_points("@ifs(f, g)", cantor, &[]).unwrap();
    let sh = graph_core::ifs::take_shades();
    assert_eq!(sh.len(), pts.len());
    assert!(sh.iter().all(|&s| (0.0..=1.0).contains(&s)));
    let mut by_x: Vec<(f64, f32)> = pts.iter().map(|p| p[0]).zip(sh.iter().copied()).collect();
    by_x.sort_by(|a, b| a.0.total_cmp(&b.0));
    assert!(by_x.windows(2).all(|w| w[1].1 >= w[0].1 - 1e-6), "カオス・ゲームの点の色が x の順でない");
    // シェルピンスキーの三角形: 点の数と同じ数で、写像ごとの小さな三角形に k/2 のまわりの色（最後の写像 k の重みが 1/2 なので [k/4, k/4 + 1/2]）
    let pts = ifs_points("@ifs(f, g, h)", SIERPINSKI, &[]).unwrap();
    let sh = graph_core::ifs::take_shades();
    assert_eq!(sh.len(), pts.len());
    let (f, _) = ifs("@ifs(f, g, h)", SIERPINSKI, &[]).unwrap();
    let (p2, s2) = graph_core::ifs::chaos_game_shaded(&f, 3000, SEED).unwrap();
    assert_eq!(chaos_game(&f, 3000, SEED).unwrap(), p2, "色の位置を付けても点は同じ");
    assert_eq!(s2.len(), 3000);
    let lo = s2.iter().cloned().fold(1.0f32, f32::min);
    let hi = s2.iter().cloned().fold(0.0f32, f32::max);
    assert!(lo < 0.05 && hi > 0.95, "色の位置が 0〜1 に広がらない: {lo}〜{hi}");
}

// ---- I3: 3D のフラクタル（距離の見積もり・光線 1 本・メンガーのメッシュ） ----

use graph_core::fractal3d::{
    mandelbulb_distance, mandelbulb_inside, march, menger_distance, menger_inside, menger_mesh, menger_triangles, Shape3, MAX_STEPS,
};

/// 決まった乱数（0〜1）
struct Lcg(u64);
impl Lcg {
    fn next(&mut self) -> f64 {
        self.0 = self.0.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
        (self.0 >> 11) as f64 / (1u64 << 53) as f64
    }
}

#[test]
fn i3_menger_volume() {
    // 100³ 点（[-1, 1]³ の小さな立方体の中心）のうち、距離の見積もりが 0 以下の割合 × 8 が、体積 8 (20/27)ⁿ と 2% 以内。
    // 距離の符号は、3 進の桁で数えた中・外（menger_inside）とも全部の点で同じ
    const M: usize = 100;
    for n in 0..=3 {
        let mut count = 0usize;
        let mut differ = 0usize;
        for i in 0..M {
            for j in 0..M {
                for k in 0..M {
                    let p = [i, j, k].map(|v| (v as f64 + 0.5) * 2.0 / M as f64 - 1.0);
                    let inside = menger_distance(p, n) <= 0.0;
                    count += usize::from(inside);
                    differ += usize::from(inside != menger_inside(p, n));
                }
            }
        }
        let vol = 8.0 * count as f64 / (M * M * M) as f64;
        let exact = 8.0 * (20.0f64 / 27.0).powi(n as i32);
        println!("メンガー n = {n}: 推定 {vol:.4}・正しい値 {exact:.4}（差 {:+.2}%）", 100.0 * (vol / exact - 1.0));
        assert!((vol / exact - 1.0).abs() < 0.02, "n = {n}: {vol} と {exact}");
        assert_eq!(differ, 0, "n = {n}: 距離の符号と 3 進の桁の数え方が食い違う点");
    }
}

#[test]
fn i3_menger_distance_not_too_large() {
    // 外の点の距離の見積もりが、実際に一番近い立方体（深さ n の残った小さな立方体）までの距離を超えない（光線が面を飛び越えない）。
    // 正確ではなく、十字の穴との最大を取るので小さめになる（差は最大 0.1。光線の歩数が増えるだけ）。
    // 深さ 2（立方体 400 個）で、箱 [-1.5, 1.5]³ の乱数の点 2,000 個
    let n = 2;
    let m = 9usize;
    let h = 2.0 / m as f64;
    let mut cubes = Vec::new();
    for i in 0..m {
        for j in 0..m {
            for k in 0..m {
                let c = [i, j, k].map(|v| -1.0 + (v as f64 + 0.5) * h);
                if menger_inside(c, n) {
                    cubes.push(c);
                }
            }
        }
    }
    assert_eq!(cubes.len(), 400);
    let mut rng = Lcg(7);
    let mut checked = 0;
    let mut worst = 0.0f64;
    while checked < 2000 {
        let p = [0, 1, 2].map(|_| 3.0 * rng.next() - 1.5);
        let de = menger_distance(p, n);
        if de <= 0.0 {
            continue;
        }
        let truth = cubes
            .iter()
            .map(|c| {
                let d = [0, 1, 2].map(|k| ((p[k] - c[k]).abs() - h / 2.0).max(0.0));
                (d[0] * d[0] + d[1] * d[1] + d[2] * d[2]).sqrt()
            })
            .fold(f64::INFINITY, f64::min);
        // 見積もりは本当の距離を超えない（光線が面を飛び越えない）
        assert!(de <= truth + 1e-12, "{p:?}: 見積もり {de} > 本当の距離 {truth}");
        worst = worst.max(truth - de);
        checked += 1;
    }
    println!("メンガー n = 2 の外の 2,000 点: 本当の距離 − 見積もり の最大 {worst:.3e}");
}

#[test]
fn i3_menger_mesh() {
    // 三角形の数 4·20ⁿ + 8·8ⁿ（見える面 2·20ⁿ + 4·8ⁿ）と、閉じた面の体積（発散定理）が 8 (20/27)ⁿ
    for n in 0..=3 {
        let m = menger_mesh(n);
        assert_eq!(m.indices.len() as u64 / 3, menger_triangles(n), "n = {n}");
        let p = |i: u32| [0, 1, 2].map(|k| f64::from(m.positions[3 * i as usize + k]));
        let mut vol = 0.0;
        for t in m.indices.chunks(3) {
            let (a, b, c) = (p(t[0]), p(t[1]), p(t[2]));
            vol += (a[0] * (b[1] * c[2] - b[2] * c[1]) - a[1] * (b[0] * c[2] - b[2] * c[0]) + a[2] * (b[0] * c[1] - b[1] * c[0])) / 6.0;
        }
        let exact = 8.0 * (20.0f64 / 27.0).powi(n as i32);
        assert!((vol - exact).abs() < 1e-5, "n = {n}: 体積 {vol}・{exact}");
    }
    assert_eq!(menger_triangles(3), 36_096);
    assert_eq!(menger_triangles(4), 672_768);
}

/// 点 p から向き u に進んで、初めてマンデルバルブ（N 回で脱出しない点）に入る距離（`limit` までに入らなければ None）。
/// `step` ずつ進んで入った区間を見つけ、二分法で 40 回詰める
fn bulb_entry(p: [f64; 3], u: [f64; 3], power: f64, iters: u32, step: f64, limit: f64) -> Option<f64> {
    let at = |t: f64| [p[0] + t * u[0], p[1] + t * u[1], p[2] + t * u[2]];
    let mut a = 0.0;
    while a < limit {
        let b = a + step;
        if mandelbulb_inside(at(b), power, iters) {
            let (mut lo, mut hi) = (a, b);
            for _ in 0..40 {
                let mid = 0.5 * (lo + hi);
                if mandelbulb_inside(at(mid), power, iters) {
                    hi = mid;
                } else {
                    lo = mid;
                }
            }
            return Some(hi);
        }
        a = b;
    }
    None
}

#[test]
fn i3_mandelbulb_distance_not_too_large() {
    // p = 8・N = 10 の表面の近く（見積もり 0.002〜0.05）の外の点 1,000 個で、見積もり ≤ 本当の表面までの距離。
    // 本当の距離は、球の上にほぼ均等に並べた 400 の向きに進んで初めて入る距離（二分法）の最小
    let (power, iters) = (8.0, 10);
    let dirs: Vec<[f64; 3]> = (0..400)
        .map(|k| {
            let z = 1.0 - 2.0 * (k as f64 + 0.5) / 400.0;
            let r = (1.0 - z * z).sqrt();
            let a = k as f64 * std::f64::consts::PI * (3.0 - 5f64.sqrt());
            [r * a.cos(), r * a.sin(), z]
        })
        .collect();
    let mut rng = Lcg(11);
    let mut ratios = Vec::new();
    while ratios.len() < 1000 {
        let p = [0, 1, 2].map(|_| 2.4 * rng.next() - 1.2);
        if mandelbulb_inside(p, power, iters) {
            continue;
        }
        let de = mandelbulb_distance(p, power, iters).0;
        if !(0.002..=0.05).contains(&de) {
            continue;
        }
        // 見積もりの 3 倍までに入らなければ、比は 1/3 以下
        let truth = dirs.iter().filter_map(|&u| bulb_entry(p, u, power, iters, de / 16.0, 3.0 * de)).fold(3.0 * de, f64::min);
        ratios.push(de / truth);
    }
    ratios.sort_by(f64::total_cmp);
    let max = ratios[ratios.len() - 1];
    println!("マンデルバルブ p = 8・N = 10 の 1,000 点: 見積もり ÷ 本当の距離 の中央 {:.3}・最大 {max:.3}", ratios[500]);
    assert!(max <= 1.0, "見積もりが本当の距離より大きい点がある（最大 {max}）");
}

#[test]
fn i3_ray() {
    // 深さ 1 のメンガー: (0.5, 0.5, 5) から真下へは上の面 z = 1 に当たる（t = 4、法線 +z）。(0, 0, 5) から真下は真ん中の穴を通り抜ける
    let sponge = Shape3::Menger { depth: 1 };
    let pixel = 1e-3;
    let h = march(&sponge, [0.5, 0.5, 5.0], [0.0, 0.0, -1.0], 0.0, 10.0, pixel, MAX_STEPS).expect("当たる");
    assert!((h.t - 4.0).abs() < pixel * 4.0, "t = {}", h.t);
    assert!((h.normal[2] - 1.0).abs() < 1e-6, "{:?}", h.normal);
    assert!(march(&sponge, [0.0, 0.0, 5.0], [0.0, 0.0, -1.0], 0.0, 10.0, pixel, MAX_STEPS).is_none());
    // 深さ 0 は立方体そのもので、真ん中も当たる
    assert!(march(&Shape3::Menger { depth: 0 }, [0.0, 0.0, 5.0], [0.0, 0.0, -1.0], 0.0, 10.0, pixel, MAX_STEPS).is_some());
    // マンデルバルブ: 外から原点へ向かう光線は当たり、当たった点は表面のすぐ外（距離が 1 画素以内）
    let bulb = Shape3::Mandelbulb { power: 8.0, iters: 10 };
    let o = [0.3, 0.4, 3.0];
    let len = (0.09f64 + 0.16 + 9.0).sqrt();
    let d = o.map(|v| -v / len);
    let h = march(&bulb, o, d, 0.0, 10.0, pixel, MAX_STEPS).expect("当たる");
    assert!(bulb.distance(h.point) < pixel * h.t, "{:?}", h);
    assert!(h.steps > 0 && h.steps < MAX_STEPS);
    // 画面の WASM の入口（de_ray）も同じ（[t, 歩数, 点 3, 法線 3, 脱出までの回数]）
    let r = graph_core::de_ray(&bulb.info(), &o, &d.map(|v| 2.0 * v), 0.0, 5.0, pixel);
    assert_eq!(r.len(), 9);
    assert!((r[0] * 2.0 - h.t).abs() < 1e-9, "{} と {}", r[0], h.t);
    assert!(r[8] < 10.0);
}

#[test]
fn i3_lines() {
    // 行の説明・誤り・スライダー（文書 3 の I3）
    assert_eq!(compile("@menger(3)", "", &[]).unwrap(), "メンガーのスポンジ（深さ 3・立方体 8,000 個）");
    assert_eq!(compile("@mandelbulb(8, 10)", "", &[]).unwrap(), "マンデルバルブ（p = 8・10 回）");
    assert_eq!(compile("@mandelbulb(a, 12)", "", &[("a", 2.5)]).unwrap(), "マンデルバルブ（p = 2.5・12 回）");
    assert_eq!(compile("@menger(n)", "", &[("n", 2.0)]).unwrap(), "メンガーのスポンジ（深さ 2・立方体 400 個）");
    assert!(compile("@menger(1.5)", "", &[]).unwrap_err().contains("整数"));
    assert!(compile("@menger(-1)", "", &[]).unwrap_err().contains("0 以上"));
    assert!(compile("@mandelbulb(1, 10)", "", &[]).unwrap_err().contains("1 より大きく"));
    assert!(compile("@mandelbulb(8, 0)", "", &[]).unwrap_err().contains("1 以上"));
    assert!(compile("@menger(1, 2)", "", &[]).unwrap_err().contains("menger(n)"));
    // 決まっていない名前は、画面がスライダーを足すボタンを出す誤り
    let e = compile("@menger(n)", "", &[]).unwrap_err();
    assert!(e.contains("変数 'n' はここでは使えません"), "{e}");
    // 上限は付けない（深い深さ・多い回数も描ける。重さは知らせだけ）
    assert!(compile("@menger(30)", "", &[]).is_ok());
    assert!(compile("@mandelbulb(8, 100000)", "", &[]).is_ok());
}

#[test]
fn i3_through_plot() {
    // 画面と同じ道: 3D 表示ならメンガーのメッシュ（深さ 2: 三角形 4·400 + 8·64）と fractal3d_info、2D 表示では描かずに説明だけ
    let run = |line: &str, flat: bool| {
        graph_core::definitions(line);
        graph_core::plot(
            line, &[-2.0, 2.0, -2.0, 2.0, -2.0, 2.0], 80, 24, "t", &[0.0, 5.0], "", &[], "", 3, &[0, 1, 2],
            &[0.0; 3], &[f64::NAN; 6], "", &[], 16, &[0.0; 10], &[0.0; 5], 0.0, 0, false, flat, 1, false, 0,
        )
        .unwrap_or_else(|_| panic!("描けない"))
    };
    let m = run("@menger(2)", false);
    assert_eq!(m.fractal3d_info(), vec![0.0, 2.0, 0.0, 1.2]);
    assert_eq!(m.indices().len(), 3 * (4 * 400 + 8 * 64));
    let m = run("@mandelbulb(8, 10)", false);
    let info = m.fractal3d_info();
    assert_eq!(info[..3], [1.0, 8.0, 10.0]);
    // 箱は 1.1 · 2^{1/7} ≈ 1.215（バルブが収まる大きさ）
    assert!((info[3] - 1.1 * 2f64.powf(1.0 / 7.0)).abs() < 1e-12, "{info:?}");
    assert!(m.indices().is_empty());
    // 深さ 5 はメッシュを作らない（三角形 1,306 万個）。光線は描ける
    let m = run("@menger(5)", false);
    assert_eq!(m.fractal3d_info()[1], 5.0);
    assert!(m.indices().is_empty());
    assert!(m.kind().contains("三角形が約 1,306 万個になるので作らず"), "{}", m.kind());
    let m = run("@menger(6)", false);
    assert!(m.kind().contains("三角形が約 2.6 億個になるので作らず"), "{}", m.kind());
    let m = run("@menger(2)", true);
    assert!(m.fractal3d_info().is_empty());
    assert!(m.indices().is_empty());
}

// ---- I2: 用意したフラクタル（サンプルの群「フラクタル」。web/src/lib/samples.ts と同じ式を、latex.ts の変換の結果の文字列で） ----

/// サンプル 1 つ: 描く行 `line` と、ほかの行（定義・初項。`rows`）、スライダー（名前・下端・上端。複素数なら実部・虚部とも）と決まった値
struct I2Sample {
    name: &'static str,
    rows: &'static [&'static str],
    line: &'static str,
    slider: Option<(&'static str, f64, f64)>,
    complex: Option<(&'static str, f64, f64)>,
    fixed: &'static [(&'static str, f64)],
    flat: bool,
    /// 表示範囲（サンプルの view の xy。3D は ±half）
    view: [f64; 6],
    /// カオス・ゲームの点の数（⚙。0 なら既定）
    points: u32,
    /// 次元を測る（⚙。フラグ 2048）
    dimension: bool,
}

const I2_SIERPINSKI: &[&str] = &[
    "S_1(x,y)=(((x)/(2)),((y)/(2)))",
    "S_2(x,y)=(((x+1)/(2)),((y)/(2)))",
    "S_3(x,y)=(((x+((1)/(2)))/(2)),((y+((sqrt(3))/(2)))/(2)))",
];
const I2_CARPET: &[&str] = &[
    "a_1(x,y)=(((x)/(3)),((y)/(3)))",
    "a_2(x,y)=(((x+1)/(3)),((y)/(3)))",
    "a_3(x,y)=(((x+2)/(3)),((y)/(3)))",
    "a_4(x,y)=(((x)/(3)),((y+1)/(3)))",
    "a_5(x,y)=(((x+2)/(3)),((y+1)/(3)))",
    "a_6(x,y)=(((x)/(3)),((y+2)/(3)))",
    "a_7(x,y)=(((x+1)/(3)),((y+2)/(3)))",
    "a_8(x,y)=(((x+2)/(3)),((y+2)/(3)))",
];
const I2_FERN: &[&str] = &[
    "f_1(x,y)=(0,0.16y)",
    "f_2(x,y)=(0.85x+0.04y,-0.04x+0.85y+1.6)",
    "f_3(x,y)=(0.2x-0.26y,0.23x+0.22y+1.6)",
    "f_4(x,y)=(-0.15x+0.28y,0.26x+0.24y+0.44)",
];
const I2_MANDELBROT: &[&str] = &["z_(n+1)=z_(n)^(2)+x+iy"];
const I2_JULIA: &[&str] = &["z_(n+1)=z_(n)^(2)+c", "z_0=x+iy"];
const I2_CUBIC: &[&str] = &["f(z)=z^(3)-1"];

const fn xy(x0: f64, x1: f64, y0: f64, y1: f64, h: f64) -> [f64; 6] {
    [x0, x1, y0, y1, -h, h]
}

const fn s2(
    name: &'static str,
    rows: &'static [&'static str],
    line: &'static str,
    slider: Option<(&'static str, f64, f64)>,
    fixed: &'static [(&'static str, f64)],
    view: [f64; 6],
) -> I2Sample {
    I2Sample { name, rows, line, slider, complex: None, fixed, flat: true, view, points: 0, dimension: false }
}

/// 群「フラクタル」の I2 のサンプル（深い拡大の名所は K4 のテストが見る）。並びは samples.ts と同じ
const I2_SAMPLES: &[I2Sample] = &[
    s2("コッホ雪片", &[], r#"@lsystem ("F--F--F", "F=F+F--F+F", 60^(°), n, 3^(-n))"#, Some(("n", 0.0, 7.0)), &[], xy(-0.2, 1.2, -1.0, 0.45, 1.0)),
    s2("シェルピンスキーの三角形（IFS）", I2_SIERPINSKI, "@ifs (S_1,S_2,S_3,n)", Some(("n", 0.0, 8.0)), &[], xy(-0.1, 1.1, -0.1, 0.97, 1.0)),
    s2(
        "シェルピンスキーの矢じり曲線",
        &[],
        r#"@lsystem ("F", "F=G-F-G,G=F+G+F", 60^(°)*(-1)^(n), n, 2^(-n))"#,
        Some(("n", 0.0, 8.0)),
        &[],
        xy(-0.1, 1.1, -0.1, 0.97, 1.0),
    ),
    s2("シェルピンスキーのカーペット", I2_CARPET, "@ifs (a_1,a_2,a_3,a_4,a_5,a_6,a_7,a_8,n)", Some(("n", 0.0, 5.0)), &[], xy(-0.1, 1.1, -0.1, 1.1, 1.0)),
    s2("カントール集合", &["k_1(x)=((x)/(3))", "k_2(x)=((x)/(3))+((2)/(3))"], "@ifs (k_1,k_2,n)", Some(("n", 0.0, 12.0)), &[], xy(-0.1, 1.1, -0.35, 0.35, 1.0)),
    s2("ドラゴン曲線", &[], r#"@lsystem ("FX", "X=X+YF+,Y=-FX-Y", 90^(°), n, 2^(-((n)/(2))))"#, Some(("n", 0.0, 16.0)), &[], xy(-1.3, 1.3, -1.3, 1.3, 1.3)),
    s2("ヒルベルト曲線", &[], r#"@lsystem ("A", "A=+BF-AFA-FB+,B=-AF+BFB+FA-", 90^(°), n, 2^(-n))"#, Some(("n", 1.0, 8.0)), &[], xy(-0.1, 1.1, -0.1, 1.1, 1.0)),
    s2("バーンズリーのシダ", I2_FERN, "@ifs (f_1,f_2,f_3,f_4)", None, &[], xy(-3.0, 3.5, -0.5, 10.5, 5.0)),
    s2("マンデルブロ集合", I2_MANDELBROT, "@escape (z_0,N)", Some(("N", 50.0, 2000.0)), &[("z0", 0.0)], xy(-2.5, 1.0, -1.25, 1.25, 2.0)),
    I2Sample {
        name: "ジュリア集合",
        rows: I2_JULIA,
        line: "@escape (z_0,N)",
        slider: Some(("N", 50.0, 2000.0)),
        complex: Some(("c", -1.5, 1.5)),
        fixed: &[],
        flat: true,
        view: xy(-1.8, 1.8, -1.2, 1.2, 2.0),
        points: 0,
        dimension: false,
    },
    s2("マンデルブロ集合の点 c とジュリア集合", I2_MANDELBROT, "@escape (z_0,300)", None, &[("z0", 0.0)], xy(-2.5, 1.0, -1.25, 1.25, 2.0)),
    s2("ニュートン法 z³ − 1", I2_CUBIC, "@newton (f,N)", Some(("N", 10.0, 100.0)), &[], xy(-2.0, 2.0, -1.5, 1.5, 2.0)),
    s2("ニュートン法の点が根へ動く", I2_CUBIC, "@newton (f,20)", None, &[], xy(-2.0, 2.0, -1.5, 1.5, 2.0)),
    s2("一般化ニュートン法", I2_CUBIC, "@newton (f,100,a)", Some(("a", 0.1, 1.9)), &[], xy(-2.0, 2.0, -1.5, 1.5, 2.0)),
    s2("2 変数のニュートン法", &["X(x,y)=x^(2)+y-1", "Y(x,y)=y^(2)-x"], "@newton ((X,Y),40)", None, &[], xy(-4.0, 3.0, -3.0, 3.0, 4.0)),
    s2("Nova", &["q_(n+1)=q_(n)-((q_(n)^(3)-1)/(3q_(n)^(2)))-0.4", "q_0=x+iy"], "@converge (q_0,100)", None, &[], xy(-2.0, 2.0, -1.5, 1.5, 2.0)),
    s2(
        "割線法",
        &["f(z)=z^(3)-1", "s_(n+1)=s_(n)-((f(s_(n))(s_(n)-s_(n-1)))/(f(s_(n))-f(s_(n-1))))", "s_0=x+iy", "s_1=x+iy+0.01"],
        "@converge (s_0,60)",
        None,
        &[],
        xy(-2.0, 2.0, -1.5, 1.5, 2.0),
    ),
    s2(
        "バーニング・シップ",
        &["u_(n+1)=u_(n)^(2)-v_(n)^(2)+x", "v_(n+1)=-2 abs(u_(n)v_(n))+y"],
        "@escape (u_0,v_0,200)",
        None,
        &[("u0", 0.0), ("v0", 0.0)],
        xy(-2.3, 1.3, -1.1, 2.0, 2.0),
    ),
    I2Sample {
        name: "ジュリア集合を軌道の罠で塗る",
        rows: I2_JULIA,
        line: "@escape (z_0,300)",
        slider: None,
        complex: Some(("c", -1.5, 1.5)),
        fixed: &[],
        flat: true,
        view: xy(-1.6, 1.6, -1.1, 1.1, 2.0),
        points: 0,
        dimension: false,
    },
    s2("マンデルブロ集合を縞の平均で塗る", I2_MANDELBROT, "@escape (z_0,500)", None, &[("z0", 0.0)], xy(-2.5, 1.0, -1.25, 1.25, 2.0)),
    I2Sample {
        name: "次元を測る",
        rows: I2_SIERPINSKI,
        line: "@ifs (S_1,S_2,S_3)",
        slider: None,
        complex: None,
        fixed: &[],
        flat: true,
        view: xy(-0.1, 1.1, -0.1, 0.97, 1.0),
        points: 1_000_000,
        dimension: true,
    },
    I2Sample {
        name: "メンガーのスポンジ",
        rows: &[],
        line: "@menger (n)",
        slider: Some(("n", 0.0, 5.0)),
        complex: None,
        fixed: &[],
        flat: false,
        view: [-1.2, 1.2, -1.2, 1.2, -1.2, 1.2],
        points: 0,
        dimension: false,
    },
    I2Sample {
        name: "マンデルバルブ",
        rows: &[],
        line: "@mandelbulb (p,10)",
        slider: Some(("p", 2.0, 12.0)),
        complex: None,
        fixed: &[],
        flat: false,
        view: [-1.5, 1.5, -1.5, 1.5, -1.5, 1.5],
        points: 0,
        dimension: false,
    },
];

/// サンプル `s` を、スライダーの値 `v`（複素数のスライダーは実部・虚部とも `w`）で画面と同じ道（plot）で描く。描けなければ誤りの文
fn i2_plot(s: &I2Sample, v: Option<f64>, w: Option<f64>) -> Result<graph_core::MeshResult, String> {
    let mut list: Vec<(String, f64, f64)> = s.fixed.iter().map(|(k, x)| (k.to_string(), *x, 0.0)).collect();
    if let (Some((name, _, _)), Some(v)) = (s.slider, v) {
        list.push((name.to_string(), v, 0.0));
    }
    let mut complex = String::new();
    if let (Some((name, _, _)), Some(w)) = (s.complex, w) {
        list.push((name.to_string(), w, w));
        complex = name.to_string();
    }
    let names = list.iter().map(|(k, _, _)| k.as_str()).collect::<Vec<_>>().join(",");
    let values: Vec<f64> = list.iter().flat_map(|(_, re, im)| [*re, *im]).collect();
    let defs = s.rows.iter().copied().chain([s.line]).collect::<Vec<_>>().join("\n");
    // plot の誤りは JsError で、ネイティブでは文を読めないので、先に同じ定義・パラメータでコンパイルして文を確かめる
    {
        let p: Params = list.iter().map(|(k, re, im)| (k.clone(), Complex64::new(*re, *im))).collect();
        let _d = graph_core::expand::install(graph_core::expand::Defs::parse(&defs, &p));
        compile_with(s.line, &p, &Space::standard())?;
    }
    graph_core::definitions(&defs);
    if s.points > 0 {
        graph_core::ifs_style(s.points);
    }
    let flags = if s.dimension { 2048 } else { 0 };
    graph_core::plot(
        s.line, &s.view, 80, 24, "t", &[0.0, 5.0], &names, &values, &complex, 3, &[0, 1, 2], &[0.0; 3], &[f64::NAN; 6], "", &[], 16, &[0.0; 10], &[0.0; 5], 0.0, 0,
        false, s.flat, 1, false, flags,
    )
    .map_err(|_| format!("{}: plot が誤り", s.name))
}

/// スライダーの下端・上端（と決まった値）の組
fn i2_ends(s: &I2Sample) -> Vec<(Option<f64>, Option<f64>)> {
    let a: Vec<Option<f64>> = match s.slider {
        Some((_, lo, hi)) => vec![Some(lo), Some(hi)],
        None => vec![None],
    };
    let b: Vec<Option<f64>> = match s.complex {
        Some((_, lo, hi)) => vec![Some(lo), Some(hi)],
        None => vec![None],
    };
    a.iter().flat_map(|x| b.iter().map(move |y| (*x, *y))).collect()
}

#[test]
fn i2_samples_plot_at_slider_ends() {
    graph_core::mesh::set_fixed_timing(true);
    for s in I2_SAMPLES {
        for (v, w) in i2_ends(s) {
            let m = i2_plot(s, v, w).unwrap_or_else(|e| panic!("{} の {v:?} {w:?}: {e}", s.name));
            let kind = m.kind();
            assert!(!kind.is_empty(), "{} の {v:?}: 説明が空", s.name);
            // 描いたものがある: 線・点・メッシュか、フラクタルの GPU の材料（脱出時間・ニュートン法・収束）か、3D のフラクタルの光線
            let drew = !m.positions().is_empty() || !m.fractal_info().is_empty() || !m.fractal3d_info().is_empty();
            assert!(drew, "{} の {v:?} {w:?}: 何も描かない（{kind}）", s.name);
        }
    }
}

#[test]
fn i2_sample_details() {
    graph_core::mesh::set_fixed_timing(true);
    let by = |name: &str| I2_SAMPLES.iter().find(|s| s.name == name).unwrap();
    // L システムは 1 歩の長さで、n によらず同じ大きさ: コッホ雪片は 1 辺 1 の三角形の外へ高さ √3/6 の出っ張り（n ≥ 1）
    for n in [1.0, 4.0, 7.0] {
        let m = i2_plot(by("コッホ雪片"), Some(n), None).unwrap();
        let p = m.positions();
        let (mut y0, mut y1, mut x0, mut x1) = (f64::INFINITY, f64::NEG_INFINITY, f64::INFINITY, f64::NEG_INFINITY);
        for c in p.chunks(3).filter(|c| c[0].is_finite()) {
            let (x, y) = (f64::from(c[0]), f64::from(c[1]));
            x0 = x0.min(x);
            x1 = x1.max(x);
            y0 = y0.min(y);
            y1 = y1.max(y);
        }
        assert!(x0.abs() < 1e-6 && (x1 - 1.0).abs() < 1e-6, "n = {n}: x {x0}〜{x1}");
        assert!((y0 + 3f64.sqrt() / 2.0).abs() < 1e-6 && (y1 - 3f64.sqrt() / 6.0).abs() < 1e-6, "n = {n}: y {y0}〜{y1}");
    }
    // 矢じり曲線は (−1)ⁿ · 60° で、n の偶奇によらず上側（0 ≤ y ≤ √3/2）
    for n in [5.0, 6.0] {
        let m = i2_plot(by("シェルピンスキーの矢じり曲線"), Some(n), None).unwrap();
        let ys: Vec<f64> = m.positions().chunks(3).filter(|c| c[0].is_finite()).map(|c| f64::from(c[1])).collect();
        assert!(ys.iter().all(|&y| (-1e-6..=3f64.sqrt() / 2.0 + 1e-6).contains(&y)), "n = {n}");
    }
    // ドラゴン曲線の n = 16（表の上端。I0 の n ≤ 15 を外した）: 線分 2¹⁶ 本
    assert!(i2_plot(by("ドラゴン曲線"), Some(16.0), None).unwrap().kind().starts_with("L システム（16 回・線分 65536 本）"));
    // カーペットの深さ 5 は 8⁵ 点、カントール集合の深さ 12 は 2¹² 点
    assert!(i2_plot(by("シェルピンスキーのカーペット"), Some(5.0), None).unwrap().kind().contains("32768 点"));
    assert!(i2_plot(by("カントール集合"), Some(12.0), None).unwrap().kind().contains("4096 点"));
    // 次元を測る: 100 万点のボックス計数と相似次元（log 3 / log 2）
    let m = i2_plot(by("次元を測る"), None, None).unwrap();
    assert_eq!(m.kind(), "IFS（写像 3 個・カオス・ゲーム 1000000 点）");
    let d = m.dimension();
    assert!(d.len() == 7 && (d[0] - 3f64.ln() / 2f64.ln()).abs() < 0.03, "{d:?}");
    assert!((d[5] - 3f64.ln() / 2f64.ln()).abs() < 1e-9, "相似次元 {d:?}");
    // 3D は fractal3d_info（光線の材料）
    assert_eq!(i2_plot(by("メンガーのスポンジ"), Some(5.0), None).unwrap().fractal3d_info()[..2], [0.0, 5.0]);
    assert_eq!(i2_plot(by("マンデルバルブ"), Some(2.0), None).unwrap().fractal3d_info()[..3], [1.0, 2.0, 10.0]);
}

/// スライダーの上端で 1 秒以内に描ける（ネイティブ。時間だけを測るので、ふだんは飛ばす。CLAUDE.md）
#[test]
#[cfg_attr(not(feature = "timing"), ignore = "timing")]
fn i2_samples_are_fast_at_the_top() {
    graph_core::mesh::set_fixed_timing(true);
    for s in I2_SAMPLES {
        let (v, w) = (s.slider.map(|x| x.2), s.complex.map(|x| x.2));
        let t = std::time::Instant::now();
        i2_plot(s, v, w).unwrap_or_else(|e| panic!("{e}"));
        let ms = t.elapsed().as_secs_f64() * 1000.0;
        println!("{}（{v:?}）: {ms:.0} ms", s.name);
        assert!(ms < 1000.0, "{}: {ms} ms", s.name);
    }
}

#[test]
fn lsystem_step_and_no_cap_on_n() {
    // 5 つ目の引数は 1 歩の長さ（式・スライダーも使える）。コッホ曲線を 3⁻ⁿ で描くと、両端の距離はいつも 1
    for n in [0.0, 3.0, 6.0] {
        let pts = lsystem_points(r#"@lsystem("F", "F=F+F--F+F", 60°, n, 3^(-n))"#, &[("n", n)]).unwrap();
        let (a, b) = (pts[0], pts[pts.len() - 1]);
        assert!(((b[0] - a[0]).hypot(b[1] - a[1]) - 1.0).abs() < 1e-9, "n = {n}");
    }
    assert!(lsystem_points(r#"@lsystem("F", "F=F+F", 60°, 2, 0)"#, &[]).unwrap_err().contains("1 歩の長さは 0 でない数"));
    assert!(lsystem_points(r#"@lsystem("F", "F=F+F", 60°, 2, "a")"#, &[]).unwrap_err().contains("文字列ではなく数"));
    // 回数 n に上限は付けない（I0 の 0〜15 を外した）。n = 16 のドラゴン曲線は描ける
    assert_eq!(segment_count(&lsystem_points(DRAGON, &[("n", 16.0)]).unwrap()), 65_536);
    // 伸びない規則・入れ替わる規則で n がとても大きくても、計算の量の上限ですぐ誤りになる（固まらない）
    let t = std::time::Instant::now();
    for line in [r#"@lsystem("F", "F=X,X=F", 60°, 1000000000)"#, r#"@lsystem("F", "", 60°, 4000000000)"#, r#"@lsystem("F", "", 60°, 10^20)"#] {
        assert!(lsystem_points(line, &[]).unwrap_err().contains("多すぎます"), "{line}");
    }
    assert!(t.elapsed().as_secs_f64() < 1.0, "{:?}", t.elapsed());
    // 伸びない規則でも、計算の量に収まる n は描ける（入れ替わる規則の n = 1001 は X、線分 0 本）
    assert_eq!(segment_count(&lsystem_points(r#"@lsystem("F", "F=X,X=F", 60°, 1001)"#, &[]).unwrap()), 0);
    assert_eq!(segment_count(&lsystem_points(r#"@lsystem("F", "F=X,X=F", 60°, 1000)"#, &[]).unwrap()), 1);
}

#[test]
fn mandelbrot_gpu_recognizes_only_the_standard_step() {
    for (step, expected) in [
        ("z_(n)^2 + x + i y", true),
        ("(x + y i) + z_(n) * z_(n)", true),
        ("z_(n)^3 + x + i y", false),
        ("z_(n)^2 + x - i y", false),
        ("z_(n)^2 + x + i y + a", false),
        ("z_(n)^2 + x + i y + x", false),
        ("z_(n)^2 + a", false),
    ] {
        let defs = format!("z_(n+1) = {step}");
        let gpu = f2_gpu("@escape(z_0, 2000)", &defs, &[("z0", 0.0, 0.0), ("a", 0.0, 0.0)], &[]).unwrap();
        assert_eq!(gpu.glsl.contains("#define F_MANDELBROT"), expected, "{step}");
    }
}
