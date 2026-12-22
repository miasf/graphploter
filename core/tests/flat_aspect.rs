//! 2D 表示の縦の倍率（文書 25 の FV23a。`graph_core::aspect`・`flat_aspect`）: 矢じり・矢印の間隔・画像の画素・流線の弦が、
//! 縦を伸ばした画面で決まる。1 なら今までとビットまで同じ。

use graph_core::{aspect, equation, field_style, flat_aspect, plot, raster::raster_size};

/// 横 0〜100・縦 0〜5 の 2D で場を描く（画面の幅 100、矢印は横あたり `count` 本）。(頂点, 流線)
fn draw(f: &str, count: u32, stream: u32, up: f64) -> (Vec<f32>, Vec<f32>) {
    field_style(count, true, stream, 100.0, false);
    flat_aspect(up);
    let dom = [0.0, 100.0, 0.0, 5.0, -1.0, 1.0];
    let rd = equation::rot_dims(3);
    let m = plot(
        f, &dom, 150, 80, "u,v", &[0.0, 1.0, 0.0, 1.0], "", &[], "", 3, &[0, 1, 2], &[0.0; 3], &[f64::NAN; 6], "", &[], 16,
        &vec![0.0; rd * (rd - 1) / 2], &vec![0.0; rd], 0.0, 0, false, true, 1, true, 0,
    );
    let mut m = m.unwrap_or_else(|_| panic!("{f}: 誤り"));
    (m.take_positions(), m.take_outline())
}

/// 矢印 1 本の 8 頂点（軸の帯 4 つ・先・左の羽・切れ込み・右の羽）を、縦を `up` 倍した座標で
fn arrows(p: &[f32], up: f64) -> Vec<Vec<[f64; 2]>> {
    p.chunks(24).map(|a| a.chunks(3).map(|v| [v[0] as f64, v[1] as f64 * up]).collect()).collect()
}

fn dist(a: [f64; 2], b: [f64; 2]) -> f64 {
    (a[0] - b[0]).hypot(a[1] - b[1])
}

#[test]
fn arrowheads_keep_their_shape() {
    // 場 (1, 0.05) は、縦を 20 倍にした画面で 45 度。間隔は横 10・縦 0.5（画面で横と同じ 10）なので 10 × 10 本
    let (p, _) = draw("(1,0.05+0x)", 10, 0, 20.0);
    let all = arrows(&p, 20.0);
    assert_eq!(all.len(), 100);
    for a in &all {
        let (tail, tip) = ([0.5 * (a[0][0] + a[1][0]), 0.5 * (a[0][1] + a[1][1])], a[4]);
        let d = [tip[0] - tail[0], tip[1] - tail[1]];
        assert!((d[0] - d[1]).abs() < 1e-3, "45 度: {d:?}");
        // 長さは間隔 10 の 0.7 倍
        assert!((d[0].hypot(d[1]) - 7.0).abs() < 1e-3);
        // 矢じりは左右対称
        assert!((dist(a[5], tip) - dist(a[7], tip)).abs() < 1e-3);
    }
    // 計算が終わると 1 に戻る（次の計算には効かない）
    assert_eq!(aspect::get(), 1.0);
}

#[test]
fn a_tall_range_shrinks_the_other_way() {
    // 縦 0〜5 を 1/10 に縮めた画面では、縦の間隔は 100（横 10 の 10 倍）で、範囲 5 には升の中心が無い
    let (p, _) = draw("(1,1+0x)", 10, 0, 0.1);
    assert!(p.is_empty());
}

#[test]
fn one_is_the_same_as_before() {
    let f = "(y,cos(x))";
    let one = draw(f, 18, 6, 1.0);
    // 読めない倍率は 1
    for up in [f64::NAN, 0.0, -3.0, f64::INFINITY] {
        assert_eq!(draw(f, 18, 6, up), one);
    }
}

#[test]
fn streamlines_are_smooth_on_the_stretched_screen() {
    // (1, cos x / 2) の流線は y = sin x / 2 + c。縦を 20 倍にした画面（100 × 100）で、隣どうしの点は対角線の 1/300（0.47）ほど
    // （1 歩の両端の距離で割るので、曲がった所は少し長い。倍率を見ないで解くと 6 ほど）
    let (_, line) = draw("(1,cos(x)/2)", 10, 4, 20.0);
    let pts: Vec<[f64; 2]> = line.chunks(3).map(|v| [v[0] as f64, v[1] as f64]).collect();
    assert!(pts.len() > 1000);
    let mut c = f64::NAN;
    for w in pts.windows(2) {
        if !w[0][0].is_finite() || !w[1][0].is_finite() {
            c = f64::NAN;
            continue;
        }
        let gap = dist([w[0][0], 20.0 * w[0][1]], [w[1][0], 20.0 * w[1][1]]);
        assert!(gap < 1.5, "{gap}");
        let now = w[0][1] - w[0][0].sin() / 2.0;
        if c.is_nan() {
            c = now;
        }
        assert!((now - c).abs() < 1e-2, "y = sin x / 2 + c から {}", now - c);
    }
}

#[test]
fn pixels_are_square_on_the_screen() {
    let rect = [0.0, 100.0, 0.0, 5.0];
    assert_eq!(raster_size(rect, (800, 800), false), (400, 20));
    aspect::set(20.0);
    assert_eq!(raster_size(rect, (800, 800), false), (400, 400));
    aspect::set(1.0);
}
