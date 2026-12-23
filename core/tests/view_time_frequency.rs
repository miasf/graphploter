//! 時間と周波数の図・尺度の図・自己相関（文書 30 の DF8）のテスト。中身は `core/src/views/time_frequency.rs`、計算の芯は
//! `core/fieldnum/src/timefreq.rs`（芯だけのテストはその中）。正解は手計算で出す。流すのは
//! `cd core && cargo nextest run --cargo-profile fasttest -E 'binary(view_time_frequency)' < /dev/null`
#[path = "common/view.rs"]
mod view;

use std::f64::consts::{PI, TAU};

use graph_core::equation::Plot;
use graph_core::scene::{Act, Cells, MiniSeries, Role, Scene, Write};
use view::{points, Sheet};

/// 横 `x`・縦 `y` の表示範囲の図 1 枚
fn sheet(rows: &[&str], x: [f64; 2], y: [f64; 2]) -> Sheet {
    let mut s = Sheet::new(rows);
    s.view = [x[0], x[1], y[0], y[1], -10.0, 10.0];
    s
}

fn cells(s: &Scene) -> &Cells {
    s.cells.as_ref().unwrap_or_else(|| panic!("色の図が無い: {:?}", s.notes))
}

/// 横 `x` の列の（縦の座標, 値, 確かさ）
fn column(s: &Scene, x: f64) -> Vec<[f64; 3]> {
    let r = &cells(s).raster;
    let i = ((x - r.rect[0]) / (r.rect[1] - r.rect[0]) * r.w as f64).floor().clamp(0.0, r.w as f64 - 1.0) as usize;
    (0..r.h).map(|j| [r.center(i, j).1, f64::from(r.data[2 * (j * r.w + i)]), f64::from(r.data[2 * (j * r.w + i) + 1])]).collect()
}

/// 横 `x` の列の、いちばん強い所（縦の座標, 値）
fn top(s: &Scene, x: f64) -> (f64, f64) {
    column(s, x).iter().fold((f64::NAN, f64::NEG_INFINITY), |m, v| if v[1] > m.1 { (v[0], v[1]) } else { m })
}

/// 1 マスの高さ
fn pixel(s: &Scene) -> f64 {
    let r = &cells(s).raster;
    (r.rect[3] - r.rect[2]) / r.h as f64
}

#[track_caller]
fn near(got: f64, want: f64, tol: f64) {
    assert!((got - want).abs() <= tol, "{got} と {want}（許す差 {tol}）");
}

#[track_caller]
fn says(s: &Scene, text: &str) {
    assert!(s.notes.iter().any(|n| n.contains(text)), "「{text}」が無い: {:#?}", s.notes);
}

fn graph<'a>(s: &'a Scene, title: &str) -> &'a MiniSeries {
    s.graphs.iter().find(|g| g.title.contains(title)).unwrap_or_else(|| panic!("「{title}」のグラフが無い: {:?} {:?}", s.graphs.iter().map(|g| &g.title).collect::<Vec<_>>(), s.notes))
}

/// グラフの 1 本目の、横 `x` の値
fn value(g: &MiniSeries, x: f64) -> f64 {
    let k = (0..g.xs.len()).min_by(|&a, &b| (g.xs[a] - x).abs().total_cmp(&(g.xs[b] - x).abs())).unwrap();
    near(g.xs[k], x, 0.02 * (g.xs[g.xs.len() - 1] - g.xs[0]));
    g.series[0].ys[k]
}

// ---- 時間と周波数の図 ----

#[test]
fn rows_are_untouched_until_asked() {
    // ⚙ を入れなければ、何も重ねない。入れても、種類の文・定義の名前は同じ
    for row in ["y= sin (6 x)", "f(x)=x^(2)", "a_(n)=(-1)^(n)", "L=[1,2,4,2,1]", "X_(k)∼N(0,1)"] {
        let s = Sheet::new(&[row]);
        let plain = s.read(0).unwrap();
        assert!(plain.over.is_none() && !matches!(&plain.plot, Plot::Scene(s) if s.cells.is_some()), "{row}");
        let on = s.set("tfMap", "stft").set("tfAcf", true).read(0).unwrap();
        assert_eq!((on.kind, on.def), (plain.kind, plain.def), "{row}");
    }
}

#[test]
fn one_wave_is_one_line() {
    // 3 sin(2π·4x): どの時刻でも、周波数 4 に大きさ 3
    let s = sheet(&["y=3 sin (2 pi *4x)"], [0.0, 10.0], [0.0, 8.0]).set("tfMap", "stft").set("tfScale", "linear").set("tfWidth", 2);
    let scene = s.over(0);
    for x in [0.3, 2.0, 5.0, 9.7] {
        let (f, a) = top(&scene, x);
        near(f, 4.0, pixel(&scene));
        near(a, 3.0, 0.02);
    }
    // 関数は図の外の値も使えるので、薄い所は無い
    assert!(column(&scene, 0.02).iter().all(|v| v[2] == 1.0));
    assert_eq!(cells(&scene).raster.rect, [0.0, 10.0, 0.0, 8.0]);
    says(&scene, "ハン窓・幅 2");
    // 選んでいなければ、真ん中の時刻のいちばん強い所
    near(scene.handles[0].at[0], 5.0, 1e-9);
    near(scene.handles[0].at[1], 4.0, pixel(&scene));
}

#[test]
fn decibels_from_the_peak_or_from_one() {
    // 大きさ 10 と 1 の 2 つの波: 差は 20 dB
    let row = "y=10 sin (2 pi *2x)+ sin (2 pi *6x)";
    let s = sheet(&[row], [0.0, 8.0], [0.0, 8.0]).set("tfMap", "stft").set("tfWidth", 4);
    let at = |s: &Scene, f: f64| column(s, 4.0).iter().filter(|v| (v[0] - f).abs() < 0.1).fold(f64::NEG_INFINITY, |m, v| m.max(v[1]));
    let max = s.clone().over(0);
    near(at(&max, 2.0), 0.0, 0.05);
    near(at(&max, 6.0), -20.0, 0.1);
    assert_eq!((max.cell_style.range, max.cell_style.unit), (Some((-60.0, 0.0)), " dB"));
    // 暗い所は −60 dB で切る
    assert!(column(&max, 4.0).iter().all(|v| v[1] >= -60.0));
    says(&max, "0 dB は図の中でいちばん強い所（大きさ 10");
    let one = s.set("tfZero", "one").set("tfFloor", 40).over(0);
    near(at(&one, 2.0), 20.0, 0.05);
    near(at(&one, 6.0), 0.0, 0.1);
    says(&one, "0 dB は大きさ 1");
    says(&one, "40 dB 下");
}

#[test]
fn a_chirp_climbs_with_its_slope() {
    // sin(2π x²) の時刻ごとの周波数は 2x。スライダー c を入れた sin(2πc x²) は 2cx
    let s = sheet(&["y= sin (2 pi c x^(2))"], [0.0, 10.0], [0.0, 20.0]).set("tfMap", "stft").set("tfWidth", 1);
    for c in [1.0, 0.5] {
        let scene = s.clone().param("c", c).over(0);
        let (a, b) = (top(&scene, 2.0).0, top(&scene, 8.0).0);
        near((b - a) / 6.0, 2.0 * c, 0.05);
        near(b, 16.0 * c, 0.2);
    }
}

#[test]
fn width_trades_time_for_frequency() {
    // 5 と 5.5 の波: 差 0.5 が見分けられるのは、ハン窓の山の幅 2/W が 0.5 より小さいとき（W > 4）
    let two = |w: f64| {
        let s = sheet(&["y= sin (2 pi *5x)+ sin (2 pi *5.5x)"], [0.0, 16.0], [4.0, 6.5]).set("tfMap", "stft").set("tfScale", "linear").set("tfWidth", w).over(0);
        // うなりの真ん中（2 つがそろう時刻 8）での、間の谷の深さ
        let c = column(&s, 8.05);
        let at = |f: f64| c.iter().min_by(|a, b| (a[0] - f).abs().total_cmp(&(b[0] - f).abs())).unwrap()[1];
        at(5.25) / at(5.0)
    };
    assert!(two(10.0) < 0.2, "{}", two(10.0));
    assert!(two(1.0) > 0.95, "{}", two(1.0));
    // 四角: 横 W/2・縦 2/W（ハン窓）で、面積はいつも 1
    for w in [0.5, 2.0, 6.0] {
        let s = sheet(&["y= sin (2 pi *5x)"], [0.0, 16.0], [0.0, 10.0]).set("tfMap", "stft").set("tfWidth", w).set("tfT", 8).set("tfF", 5).over(0);
        let tile = s.lines.iter().find(|l| l.role == Role::Result).unwrap();
        let p = points(tile);
        near(p[1][0] - p[0][0], w / 2.0, 1e-9);
        near(p[2][1] - p[1][1], 2.0 / w, 1e-9);
        near(0.5 * (p[0][0] + p[1][0]), 8.0, 1e-9);
        near(0.5 * (p[1][1] + p[2][1]), 5.0, 1e-9);
    }
}

#[test]
fn windows_have_their_own_tiles() {
    let area = |w: &str| {
        let s = sheet(&["y= cos (2 pi *5x)"], [0.0, 16.0], [0.0, 10.0]).set("tfMap", "stft").set("tfWidth", 3).set("tfWindow", w).over(0);
        let p = points(s.lines.iter().find(|l| l.role == Role::Result).unwrap());
        (p[1][0] - p[0][0]) * (p[2][1] - p[1][1])
    };
    near(area("rect"), 1.2067, 1e-3);
    near(area("hann"), 1.0, 1e-9);
    // いちばん小さいのはガウス: 4 ln 2/π
    near(area("gauss"), 4.0 * 2f64.ln() / PI, 1e-9);
}

#[test]
fn an_interval_has_faded_ends() {
    // 区間 2〜8 だけを調べる: 幅 2 の窓は、2〜3 と 7〜8 ではみ出す
    let s = sheet(&["y= sin (2 pi *4x)"], [0.0, 10.0], [0.0, 8.0]).set("tfMap", "stft").set("tfWidth", 2).set("tfFrom", 2).set("tfTo", 8).over(0);
    let r = &cells(&s).raster;
    assert_eq!([r.rect[0], r.rect[1]], [2.0, 8.0]);
    for (x, sure) in [(2.5, 0.0), (2.95, 0.0), (3.1, 1.0), (5.0, 1.0), (6.9, 1.0), (7.1, 0.0)] {
        assert!(column(&s, x).iter().all(|v| v[2] == sure), "{x}");
    }
    says(&s, "窓が信号の端からはみ出しています");
    let edge = s.lines.iter().find(|l| l.name.contains("端の影響")).unwrap();
    let xs: Vec<f64> = points(edge).iter().map(|p| p[0]).filter(|x| x.is_finite()).collect();
    assert!(xs.iter().all(|x| (x - 3.0).abs() < 1e-9 || (x - 7.0).abs() < 1e-9) && xs.iter().any(|x| *x < 4.0) && xs.iter().any(|x| *x > 6.0));
}

#[test]
fn sequences_stop_at_one_half() {
    // (−1)ⁿ は、見えるいちばん高い周波数 1/2。cos(2πn/8) は 1/8
    let s = |row: &str| sheet(&[row], [0.0, 60.0], [-1.0, 5.0]).set("tfMap", "stft").set("tfUnit", 0.1).set("tfWidth", 16).set("tfScale", "linear").over(0);
    let scene = s("a_(n)=(-1)^(n)");
    assert_eq!(cells(&scene).raster.rect[3], 5.0);
    near(top(&scene, 30.0).0 * 0.1, 0.5, 0.003);
    near(top(&scene, 30.0).1, 1.0, 0.02);
    let scene = s("a_(n)= cos ((2 pi n)/(8))");
    near(top(&scene, 30.0).0 * 0.1, 0.125, 0.003);
    // 番号 0 より前は無いので、初めの窓半分は薄い。後ろは、画面の外の項も使う
    assert_eq!([column(&scene, 3.0)[5][2], column(&scene, 20.0)[5][2], column(&scene, 59.0)[5][2]], [0.0, 1.0, 1.0]);
    // 縦の目盛りを決めていなければ、画面の高さに合わせて覚える
    let auto = sheet(&["a_(n)=(-1)^(n)"], [0.0, 60.0], [-1.0, 5.0]).set("tfMap", "stft").over(0);
    assert_eq!(auto.keep.iter().find(|k| k.0 == "tfUnit").unwrap().1, "0.2");
    assert!(auto.labels.iter().any(|l| l.text == "0.1"));
}

#[test]
fn a_recurrence_and_its_partner_names() {
    // x_{n+1} = −x_n。初めの項がスライダー
    let s = sheet(&["x_(n+1)=-x_(n)"], [0.0, 40.0], [0.0, 5.0]).param("x0", 2.0).set("tfMap", "stft").set("tfUnit", 0.1).set("tfScale", "linear").over(0);
    near(top(&s, 25.0).0 * 0.1, 0.5, 0.003);
    near(top(&s, 25.0).1, 2.0, 0.05);
}

#[test]
fn lists_are_signals() {
    // 周期 4 の並び 32 個: 周波数 1/4。番号は 1 から。並びの点も出す
    let list = format!("L=[{}]", ["0,1,0,-1"; 8].join(","));
    let s = sheet(&[&list], [0.0, 33.0], [-1.0, 5.0]).set("tfMap", "stft").set("tfUnit", 0.1).set("tfWidth", 12);
    let scene = s.scene(0);
    let r = &cells(&scene).raster;
    assert_eq!((r.w, r.rect[0], r.rect[1]), (32, 0.5, 32.5));
    near(top(&scene, 16.0).0 * 0.1, 0.25, 0.005);
    let dots = points(&scene.points[0]);
    assert_eq!((dots.len(), dots[1]), (32, [2.0, 1.0, 0.0]));
    // 3 個でも止まらない
    sheet(&["L=[1,2,4]"], [0.0, 5.0], [0.0, 5.0]).set("tfMap", "stft").set("tfAcf", true).scene(0);
}

#[test]
fn curves_choose_a_component() {
    // (cos 2π·3t, sin 2π·5t): 縦の成分は 5、横の成分は 3。横の軸は t
    let s = sheet(&["( cos (2 pi *3t), sin (2 pi *5t))"], [0.0, 10.0], [-8.0, 8.0]).set("tfMap", "stft").set("tfWidth", 2);
    near(top(&s.clone().over(0), 5.0).0, 5.0, 0.08);
    near(top(&s.clone().set("tfPart", "x").over(0), 5.0).0, 3.0, 0.08);
    // 反対まわりの円 (cos, −sin) を x + iy で見ると、周波数は負
    let turn = sheet(&["(2 cos (2 pi *3t),-2 sin (2 pi *3t))"], [0.0, 10.0], [-8.0, 8.0]).set("tfMap", "stft").set("tfWidth", 2).set("tfPart", "xy").set("tfScale", "linear").over(0);
    near(top(&turn, 5.0).0, -3.0, 0.08);
    near(top(&turn, 5.0).1, 2.0, 0.02);
}

#[test]
fn a_wave_outside_the_picture_is_announced() {
    let s = sheet(&["y= sin (2 pi *440x)"], [0.0, 4.0], [0.0, 3.0]).set("tfMap", "stft").over(0);
    says(&s, "図の外の周波数 440");
    let unit = match &s.actions[0].what {
        Act::Set(k, v) if k == "tfUnit" => v.parse::<f64>().unwrap(),
        a => panic!("{a:?}"),
    };
    // 波が図の外にあるだけなら、標本の間隔は十分
    assert!(!s.notes.iter().any(|n| n.contains("図が変わり続けます")), "{:?}", s.notes);
    // 押した後は、図の中に入る
    let s = sheet(&["y= sin (2 pi *440x)"], [0.0, 4.0], [0.0, 3.0]).set("tfMap", "stft").set("tfUnit", unit).over(0);
    near(top(&s, 2.0).0 * unit, 440.0, unit * pixel(&s));
    // 計算する範囲は画面の 1.5 倍ほどなので、上の端に近すぎない
    assert!(top(&s, 2.0).0 < 0.62 * 3.0, "{}", top(&s, 2.0).0);
    assert!(s.actions.is_empty());
}

#[test]
fn the_chosen_moment_is_shown() {
    // 5 より前は周波数 2、後は 6。選んだ時刻のスペクトルの山が変わる
    let row = "y= @cases( sin (2 pi *2x),x<5; sin (2 pi *6x))";
    for (t, f) in [(2.0, 2.0), (8.0, 6.0)] {
        let s = sheet(&[row], [0.0, 10.0], [0.0, 8.0]).set("tfMap", "stft").set("tfWidth", 2).set("tfT", t).set("tfF", 4).over(0);
        let g = graph(&s, "スペクトル");
        near(value(g, f), 1.0, 0.03);
        assert!(value(g, 8.0 - f) < 0.05);
        let g = graph(&s, "のまわり");
        // 窓の真ん中では元の値のまま、窓の外では 0
        near(g.series[1].ys[300], g.series[0].ys[300], 1e-9);
        assert_eq!(g.series[1].ys[0], 0.0);
        // つかんで動かすと、⚙ の値に書く。たたいても同じ
        assert_eq!(s.handles[0].at, [t, 4.0, 0.0]);
        assert_eq!(s.handles[0].write[..2], [Write::Setting("tfT".into()), Write::Setting("tfF".into())]);
        assert_eq!(s.cell_style.pick, Some(["tfT".into(), "tfF".into()]));
    }
}

#[test]
fn thin_lines_and_short_clicks_survive() {
    // 1 マスが周波数 6 ほど・窓の線の幅が 0.5: 線は消えず、高さも 1
    let s = sheet(&["y= sin (2 pi *440x)"], [0.0, 8.0], [0.0, 3.0]).set("tfMap", "stft").set("tfUnit", 500).set("tfWidth", 4).set("tfScale", "linear").over(0);
    near(top(&s, 4.0).0 * 500.0, 440.0, 500.0 * pixel(&s));
    near(top(&s, 4.0).1, 1.0, 0.02);
    near(s.graphs[1].series[0].ys.iter().fold(0.0, |m: f64, v| m.max(*v)), 1.0, 0.02);
    // 1 列の幅 0.083 より短い 0.01 の窓・尺度でも、時刻 3.02 だけの短い音が出る
    let click = "y=e^(-(1000(x-3.02))^(2))";
    for (map, y) in [("stft", [0.0, 100.0]), ("cwt", [-12.0, 0.0])] {
        let s = sheet(&[click], [0.0, 20.0], y).set("tfMap", map).set("tfWidth", 0.01).set("tfWave", "mexican").over(0);
        assert!(top(&s, 3.02).1 > -1.0, "{map}: {:?}", top(&s, 3.02));
    }
}

// ---- 尺度の図 ----

#[test]
fn scales_answer_to_frequencies() {
    // cos(2πx): モルレー（ω₀ = 6）は尺度 6/2π = 0.955、メキシカンハットは √2/2π = 0.225 がいちばん強い
    let s = sheet(&["y=2 cos (2 pi x)"], [0.0, 12.0], [-4.0, 3.0]).set("tfMap", "cwt").set("tfScale", "linear");
    let scene = s.clone().over(0);
    near(top(&scene, 6.0).0, (6.0 / TAU).log2(), pixel(&scene));
    near(top(&scene, 6.3).1, 2.0, 0.02);
    says(&scene, "モルレー（中の波の速さ ω₀ = 6）");
    assert!(scene.labels.iter().any(|l| l.text == "尺度 1/2（周波数 1.91）"), "{:?}", scene.labels.iter().map(|l| &l.text).collect::<Vec<_>>());
    // 12 個の波なら 12/2π
    let more = s.clone().set("tfCycles", 12).over(0);
    near(top(&more, 6.0).0, (12.0 / TAU).log2(), pixel(&more));
    // メキシカンハットは波の山（x = 6）で 2、山と谷の間（x = 6.25）で 0 に近い
    let hat = s.set("tfWave", "mexican").over(0);
    near(top(&hat, 6.0).0, (2f64.sqrt() / TAU).log2(), 2.0 * pixel(&hat));
    near(top(&hat, 6.0).1, 2.0, 0.06);
    assert!(top(&hat, 6.25).1 < 0.35);
}

#[test]
fn a_chirp_moves_down_in_scale() {
    // 周波数 2x に応える尺度は 6/(2π·2x)
    let s = sheet(&["y= sin (2 pi x^(2))"], [0.0, 10.0], [-6.0, 2.0]).set("tfMap", "cwt").over(0);
    for x in [2.0, 4.0, 8.0] {
        near(top(&s, x).0, (6.0 / (TAU * 2.0 * x)).log2(), 0.12);
    }
}

#[test]
fn scales_fade_near_the_ends() {
    // 数列は番号 0 から: 尺度 s の端の影響は、0 − 1/2 から √2 s まで
    let s = sheet(&["a_(n)= sin (n)"], [0.0, 100.0], [0.0, 6.0]).set("tfMap", "cwt").over(0);
    for x in [6.0, 20.0, 60.0] {
        let c = column(&s, x);
        let edge = c.iter().find(|v| v[2] == 0.0).map_or(f64::INFINITY, |v| v[0]);
        near(edge, ((x + 0.5) / 2f64.sqrt()).log2(), 0.1);
    }
    assert!(s.lines.iter().any(|l| l.name.contains("端の影響")));
    says(&s, "尺度の √2 倍");
    // sin n の周波数 1/2π に応える尺度は 6
    near(top(&s, 60.0).0, 6f64.log2(), 0.05);
}

#[test]
fn the_tile_of_a_scale() {
    // モルレーの四角: 横は 2.355 s、縦は周波数の幅 2.355/(2πs)
    let s = sheet(&["y= cos (2 pi x)"], [0.0, 20.0], [-4.0, 4.0]).set("tfMap", "cwt").set("tfT", 10).set("tfS", 1).over(0);
    let p = points(s.lines.iter().find(|l| l.role == Role::Result).unwrap());
    near(p[1][0] - p[0][0], 2.0 * 2.354_82, 1e-3);
    let frequency = |y: f64| 6.0 / (TAU * 2f64.powf(y));
    near(frequency(p[0][1]) - frequency(p[2][1]), 2.354_82 / (TAU * 2.0), 1e-3);
    let g = graph(&s, "応え");
    assert!(g.log[0]);
    near(value(g, 0.955), 1.0, 0.05);
}

// ---- 相関 ----

#[test]
fn an_alternating_sequence_correlates_with_itself() {
    // 項 100 個の (−1)ⁿ: r_k = (−1)^k (100 − k)/100。重なりで割れば (−1)^k
    let s = sheet(&["a_(n)=(-1)^(n)"], [0.0, 60.0], [-2.0, 2.0]).set("tfAcf", true).set("tfN", 100);
    let scene = s.clone().over(0);
    let g = graph(&scene, "自己相関");
    assert_eq!(g.xs[..4], [0.0, 1.0, 2.0, 3.0]);
    for k in 0..=20 {
        near(g.series[0].ys[k], if k % 2 == 0 { 1.0 } else { -1.0 } * (100 - k) as f64 / 100.0, 1e-9);
    }
    // 目安の線は ±2/√100
    near(g.series[1].ys[0], 0.2, 1e-12);
    near(g.series[2].ys[5], -0.2, 1e-12);
    says(&scene, "±2/√N = ±0.2");
    says(&scene, "多すぎます");
    let over = s.set("tfDivide", "overlap").over(0);
    near(graph(&over, "自己相関").series[0].ys[7], -1.0, 1e-9);
}

#[test]
fn white_noise_has_no_memory() {
    // 関係の無い乱数: k ≥ 1 の相関は、ほぼ ±2/√N の中（2,000 個・k = 1〜200 なら外は 10 個ほど）
    let s = sheet(&["X_(k)∼N(0,1)"], [0.0, 60.0], [-2.0, 2.0]).set("tfAcf", true).set("tfN", 2000).set("tfLag", 200);
    for seed in [1, 2, 3] {
        let scene = s.clone().set("seed", seed).scene(0);
        let g = graph(&scene, "自己相関");
        near(g.series[0].ys[0], 1.0, 1e-9);
        let out = g.series[0].ys[1..].iter().filter(|r| r.abs() > 2.0 / 2000f64.sqrt()).count();
        assert!(out <= 24, "種 {seed}: {out} 個");
        says(&scene, "関係の無い乱数でも、これくらいは外に出ます");
    }
    // 種を変えると、違う列になる
    let first = |seed: i32| graph(&s.clone().set("seed", seed).scene(0), "自己相関").series[0].ys[1];
    assert_ne!(first(1), first(2));
}

#[test]
fn a_moving_sum_of_noise_remembers_one_step() {
    // b_n = X_n + X_{n+1}: 相関は k = 1 で 1/2、k ≥ 2 で 0
    let rows = ["X_(k)∼N(0,1)", "b_(n)=X_(n)+X_(n+1)"];
    let s = sheet(&rows, [0.0, 60.0], [-2.0, 2.0]).set("tfAcf", true).set("tfN", 4000).over(1);
    let g = graph(&s, "自己相関");
    near(g.series[0].ys[1], 0.5, 0.05);
    near(g.series[0].ys[2], 0.0, 0.07);
}

#[test]
fn a_random_walk_and_a_decaying_memory() {
    // a_{n+1} = 0.8 a_n + X_{n+1}: 相関は 0.8^k
    let rows = ["X_(k)∼N(0,1)", "a_0=0", "a_(n+1)=0.8a_(n)+X_(n+1)"];
    let s = sheet(&rows, [0.0, 60.0], [-4.0, 4.0]).set("tfAcf", true).set("tfN", 4000).set("tfMap", "stft");
    let scene = s.over(2);
    let g = graph(&scene, "自己相関");
    for k in 1..4 {
        near(g.series[0].ys[k], 0.8f64.powi(k as i32), 0.08);
    }
    // 乱数の行の絵（道すじ）も残る
    assert!(scene.cells.is_some() && scene.notes.iter().any(|n| n.starts_with("道すじ")));
}

#[test]
fn waves_repeat_after_a_period() {
    // sin(2πx/3) の自己相関は cos(2πk/3)。周期の目安は 3
    let s = sheet(&["f(x)= sin ((2 pi x)/(3))"], [0.0, 30.0], [-2.0, 2.0]).set("tfAcf", true).over(0);
    let g = graph(&s, "自己相関");
    for lag in [0.0, 0.75, 1.5, 3.0, 6.0] {
        near(value(g, lag), (TAU * lag / 3.0).cos(), 0.05);
    }
    assert_eq!(g.series.len(), 1);
    says(&s, "いちばん高い山は、ずらし 3（相関 1）");
}

#[test]
fn a_late_copy_is_found() {
    // g(x) = f(x − 2) は 2 だけ遅れる。逆に見れば 2 だけ先
    let rows = ["f(x)=e^(-(x)^(2))", "g(x)=f(x-2)", "h(x)=-f(x+1)"];
    let s = |k: usize, with: &str| sheet(&rows, [-10.0, 10.0], [-2.0, 2.0]).set("tfWith", with).over(k);
    let peak = |s: &Scene| {
        let g = s.graphs.iter().find(|g| g.title.contains("相互相関")).unwrap();
        let k = (0..g.xs.len()).max_by(|&a, &b| g.series[0].ys[a].abs().total_cmp(&g.series[0].ys[b].abs())).unwrap();
        (g.xs[k], g.series[0].ys[k])
    };
    let scene = s(0, "g");
    near(peak(&scene).0, 2.0, 0.03);
    says(&scene, "g は、この行より 2 だけ遅れて");
    near(peak(&s(1, "f(x)")).0, -2.0, 0.03);
    says(&s(1, "f"), "f は、この行より 2 だけ先に");
    // 上下が逆の写し
    let turned = s(0, "h");
    near(peak(&turned).0, -1.0, 0.03);
    assert!(peak(&turned).1 < 0.0);
    says(&turned, "上下が逆");
    // 使った行に数える（相手の式を直したら、計算し直す）
    assert!(sheet(&rows, [-10.0, 10.0], [-2.0, 2.0]).set("tfWith", "g").read(0).unwrap().used.contains(&"g".to_string()));
}

#[test]
fn a_shifted_sequence_is_found() {
    let rows = ["X_(k)∼N(0,1)", "a_(n)=X_(n+5)", "b_(n)=X_(n+2)", "Z_(k)∼U(0,1)", "L=[1,2,1,2]"];
    let s = |with: &str| sheet(&rows, [0.0, 50.0], [-2.0, 2.0]).set("tfWith", with).set("tfN", 1000).over(1);
    // a_n = b_{n+3} なので、b は a より 3 だけ遅れる
    for name in ["b", "b_n", "b_(n)"] {
        says(&s(name), "ずらし 3（相関 0.99");
    }
    says(&s("X"), "5 だけ遅れて");
    // 種類の違う信号・無い名前は、わけを言う（行は描ける）
    says(&s("q"), "q の行がありません");
    let f = sheet(&["f(x)=x", "L=[1,2,1,2]"], [0.0, 5.0], [0.0, 5.0]).set("tfWith", "L").over(0);
    says(&f, "L は番号ごとの値で、この行は関数");
}

#[test]
fn correlations_can_be_drawn() {
    let s = sheet(&["a_(n)=(-1)^(n)"], [0.0, 60.0], [-2.0, 2.0]).set("tfAcf", true).set("tfN", 100).set("tfDraw", true).over(0);
    let dots = points(&s.points[0]);
    assert_eq!(dots[0], [0.0, 1.0, 0.0]);
    near(dots[1][1], -0.99, 1e-9);
    assert!(s.lines.iter().any(|l| l.name == "±2/√N"));
}

// ---- 困った形 ----

#[test]
fn quiet_reasons() {
    // 描けないわけは注に出て、行そのものは描ける
    let s = sheet(&["y=3"], [0.0, 10.0], [0.0, 8.0]).set("tfAcf", true).set("tfMap", "stft").over(0);
    says(&s, "値がどれも同じ");
    // 定数 3 は周波数 0 に大きさ 3
    near(top(&s, 5.0).0, 0.0, 0.1);
    says(&sheet(&["x^(2)+y^(2)=1"], [0.0, 10.0], [0.0, 8.0]).set("tfMap", "stft").over(0), "1 変数の関数");
    says(&sheet(&["y=0"], [0.0, 10.0], [0.0, 8.0]).set("tfMap", "cwt").over(0), "この範囲の信号は 0 です");
    says(&sheet(&["y= sin (x)"], [0.0, 10.0], [-8.0, -1.0]).set("tfMap", "stft").over(0), "周波数がありません");
    says(&sheet(&["y= sin (x)"], [0.0, 10.0], [0.0, 8.0]).set("tfMap", "cwt").set("tfCycles", 1).over(0), "4 〜 200");
    says(&sheet(&["y= sin (x)"], [0.0, 10.0], [0.0, 8.0]).solid().set("tfMap", "stft").over(0), "2D 表示にすると");
    says(&sheet(&["Y∼N(0,1)"], [0.0, 10.0], [0.0, 8.0]).set("tfMap", "stft").scene(0), "番号の付いた乱数");
    // 値の無い所は 0 として数を言う
    let root = sheet(&["y= sqrt ( sin (2 pi x))"], [0.0, 10.0], [0.0, 8.0]).set("tfMap", "stft").over(0);
    says(&root, "は 0 として計算しました");
    near(top(&root, 5.0).0, 0.0, 1.2);
}

#[test]
fn unusual_names_and_same_name_sliders() {
    // スライダー k・b があっても、番号の文字・ほかの行に影響しない
    let s = sheet(&["{gamma}_(k)= cos ((2 pi k)/(5))"], [0.0, 60.0], [0.0, 6.0]).param("k", 3.0).set("tfMap", "stft").set("tfUnit", 0.1);
    near(top(&s.over(0), 30.0).0 * 0.1, 0.2, 0.004);
    let f = sheet(&["f(x)= sin (2 pi b x)"], [0.0, 10.0], [0.0, 8.0]).param("b", 3.0).param("k", 7.0).set("tfMap", "stft");
    let look = f.read(0).unwrap();
    assert!(look.used_params.contains(&"b".to_string()) && !look.used_params.contains(&"k".to_string()));
    near(top(&f.over(0), 5.0).0, 3.0, 0.05);
}

#[test]
fn declared_noise_is_drawn_in_order() {
    // 宣言の行は、分布の棒の代わりに番号の順の点。平らなスペクトル
    let s = sheet(&["X_(k)∼U(-1,1)"], [0.0, 64.0], [-1.0, 6.0]).set("tfMap", "stft").scene(0);
    assert!(s.fills.iter().all(|l| l.is_empty()) && !s.fills.is_empty() && s.frames.is_none());
    // 選んだ時刻は、番号の上
    assert_eq!(s.handles[0].at[0].fract(), 0.0);
    let dots = points(&s.points[0]);
    assert!(dots[0][0] == 1.0 && dots.iter().all(|p| p[1].abs() <= 1.0));
    assert_eq!(cells(&s).raster.rect[0], 0.5);
}
