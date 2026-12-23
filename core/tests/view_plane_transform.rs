//! 2 変数のフーリエ変換・ラドン変換（文書 30 の DF9）のテスト。中身は `core/src/views/plane_transform.rs`、計算の芯は
//! `core/fieldnum/src/plane_transform.rs`（芯だけのテストはその中）。正解は手計算で出す。流すのは
//! `cd core && cargo nextest run --cargo-profile fasttest -E 'binary(view_plane_transform)' < /dev/null`
#[path = "common/view.rs"]
mod view;

use std::f64::consts::{PI, TAU};

use graph_core::equation::Plot;
use graph_core::scene::{Image, Role, Scene, Write};
use view::Sheet;

/// 周波数の図を入れた図 1 枚（調べる正方形は原点のまわり ±half）
fn waves(rows: &[&str], half: f64) -> Sheet {
    Sheet::new(rows).set("pfMode", "fourier").set("pfX", 0).set("pfY", 0).set("pfH", half)
}

/// 直線の積分の図
fn lines(rows: &[&str], half: f64, degrees: f64, offset: f64) -> Sheet {
    Sheet::new(rows).set("pfMode", "radon").set("pfX", 0).set("pfY", 0).set("pfH", half).set("pfT", degrees).set("pfS", offset)
}

fn image<'a>(s: &'a Scene, name: &str) -> &'a Image {
    s.images.iter().find(|m| m.name == name).unwrap_or_else(|| panic!("小窓の図 {name} が無い: {:?}", s.notes))
}

/// 小窓の図の、点 (x, y) のマスの値
fn read(m: &Image, x: f64, y: f64) -> f64 {
    let place = |v: f64, a: f64, b: f64, n: usize| ((v - a) / (b - a) * n as f64).floor() as usize;
    f64::from(m.data[place(y, m.rect[2], m.rect[3], m.h) * m.w + place(x, m.rect[0], m.rect[1], m.w)])
}

/// 大きさの図の値（dB）を、0 dB の値 `top` から元の大きさに
fn size(s: &Scene, u: f64, v: f64, top: f64) -> f64 {
    top * 10f64.powf(read(image(s, "size"), u, v) / 20.0)
}

/// 本体に重ねた、戻した図の値
fn back(s: &Scene, x: f64, y: f64) -> f64 {
    let r = &s.cells.as_ref().unwrap_or_else(|| panic!("戻した図が無い: {:?}", s.notes)).raster;
    let place = |v: f64, a: f64, b: f64, n: usize| ((v - a) / (b - a) * n as f64).floor() as usize;
    f64::from(r.data[place(y, r.rect[2], r.rect[3], r.h) * r.w + place(x, r.rect[0], r.rect[1], r.w)])
}

/// 戻した図が、どのマスでも `want` に近いか
#[track_caller]
fn same(s: &Scene, tol: f64, want: impl Fn(f64, f64) -> f64) {
    let r = &s.cells.as_ref().unwrap_or_else(|| panic!("戻した図が無い: {:?}", s.notes)).raster;
    for j in 0..r.h {
        for i in 0..r.w {
            let (x, y) = r.center(i, j);
            let got = f64::from(r.data[j * r.w + i]);
            assert!((got - want(x, y)).abs() <= tol, "({x}, {y}) で {got} と {}", want(x, y));
        }
    }
}

#[track_caller]
fn near(got: f64, want: f64, tol: f64) {
    assert!((got - want).abs() <= tol, "{got} と {want}（許す差 {tol}）");
}

fn note<'a>(s: &'a Scene, text: &str) -> &'a str {
    s.notes.iter().find(|n| n.contains(text)).unwrap_or_else(|| panic!("「{text}」が無い: {:#?}", s.notes))
}

/// 直線の上の積分の値（注の文から）
fn total(s: &Scene) -> f64 {
    let t = note(s, "の上の積分 = ").split("の上の積分 = ").nth(1).unwrap();
    t.trim_end_matches("（直線は範囲の外を通っています）").replace('−', "-").parse().unwrap_or_else(|_| panic!("数でない: {t}"))
}

// ---- 行を選ぶ ----

#[test]
fn rows_are_untouched_until_asked() {
    for row in ["z=x^(2)-y^(2)", "f(x,y)=e^(-x^(2)-y^(2))", "x^(2)+y^(2)<=1", "A=⦃(x,y)∣x^(2)+y^(2)<=1⦄", "A=⦃(x,y)∣((x,y)∈([0,2]×[0,1]))⦄"] {
        let s = Sheet::new(&[row]);
        let plain = s.read(0).unwrap();
        assert!(plain.over.is_none_or(|s| s.images.is_empty()), "{row}");
        for mode in ["fourier", "radon"] {
            let on = s.clone().set("pfMode", mode).set("pfH", 3).read(0).unwrap();
            assert_eq!((&on.kind, &on.def), (&plain.kind, &plain.def), "{row}");
            assert!(!on.over.unwrap().images.is_empty(), "{row}");
        }
    }
}

#[test]
fn other_rows_say_why_not() {
    for row in ["y=x^(2)", "( cos t, sin t)", "x^(2)+y^(2)=1"] {
        let s = waves(&[row], 4.0).over(0);
        assert!(s.images.is_empty() && s.cells.is_none(), "{row}");
        note(&s, "2 変数の関数");
    }
}

#[test]
fn used_sliders_and_definitions_are_counted() {
    let s = waves(&["f(x,y)=g(x)*e^(-y^(2))", "g(x)=e^(-a x^(2))"], 6.0).param("a", 2.0).param("b", 1.0);
    let l = s.read(0).unwrap();
    assert!(l.used_params.contains(&"a".into()) && !l.used_params.contains(&"b".into()), "{:?}", l.used_params);
    assert!(l.used.contains(&"g".into()), "{:?}", l.used);
}

// ---- フーリエ変換 ----

#[test]
fn a_gaussian_and_its_width() {
    // e^{-π(x²+y²)/a²} の変換は a² e^{-πa²(u²+v²)}。a = 2 なら真ん中が 4
    let s = waves(&["f(x,y)=e^(-pi (x^(2)+y^(2))/a^(2))"], 8.0).param("a", 2.0).over(0);
    note(&s, "いちばん強い (0, 0) の 4");
    for (u, v) in [(0.25f64, 0.0f64), (0.0, 0.5), (0.25, -0.375)] {
        near(size(&s, u, v, 4.0), 4.0 * (-4.0 * PI * (u * u + v * v)).exp(), 1e-6);
        near(read(image(&s, "phase"), u, v), 0.0, 1e-5);
    }
    assert!(s.notes.iter().all(|n| !n.contains('⚠')), "{:?}", s.notes);
}

#[test]
fn a_box_is_a_product_of_two_sincs() {
    // [−1, 1] × [−1/2, 1/2] の変換は 2 sinc(2u)・sinc(v)（sinc t = sin πt / πt）。どちらの集合の書き方でも
    let sinc = |t: f64| if t == 0.0 { 1.0 } else { (PI * t).sin() / (PI * t) };
    for row in ["abs(x)<=1,abs(y)<=1/2", "A=⦃(x,y)∣((x,y)∈([-1,1]×[-1/2,1/2]))⦄", "⦃(x,y)∣-1<=x∧x<=1∧abs(y)<0.5⦄"] {
        let s = waves(&[row], 4.0).over(0);
        note(&s, "いちばん強い (0, 0) の 2。");
        for (u, v) in [(0.25, 0.0), (0.0, 0.5), (0.75, 1.5), (-1.25, 0.25)] {
            near(size(&s, u, v, 2.0), (2.0 * sinc(2.0 * u) * sinc(v)).abs(), 2e-3);
        }
        // 裏返る所（値が負）の位相は π
        near(read(image(&s, "phase"), 0.75, 0.0).abs(), PI, 1e-3);
        near(read(image(&s, "phase"), 0.25, 0.0), 0.0, 1e-3);
    }
}

#[test]
fn a_shift_changes_only_the_phase() {
    let plain = waves(&["x^(2)+y^(2)<=1"], 4.0).over(0);
    let moved = waves(&["(x-a)^(2)+y^(2)<=1"], 4.0).param("a", 1.0).over(0);
    for (u, v) in [(0.125, 0.0), (0.25, 0.25), (0.0, 0.375)] {
        near(read(image(&plain, "size"), u, v), read(image(&moved, "size"), u, v), 0.02);
        // 位相は −2πu·a だけ進む
        let turn = read(image(&moved, "phase"), u, v) - read(image(&plain, "phase"), u, v) + TAU * u;
        near((turn / TAU).round() * TAU, turn, 1e-3);
    }
}

#[test]
fn a_turn_turns_the_picture() {
    // 横に長い楕円を 90° 回した楕円: 大きさの図も 90° 回る
    let wide = waves(&["x^(2)/4+y^(2)<=1"], 6.0).over(0);
    let tall = waves(&["x^(2)+y^(2)/4<=1"], 6.0).over(0);
    let k = 1.0 / 12.0;
    for (u, v) in [(3.0 * k, 0.0), (2.0 * k, 5.0 * k), (0.0, 4.0 * k)] {
        near(read(image(&wide, "size"), u, v), read(image(&tall, "size"), -v, u), 0.02);
    }
    // 長い向きのほうが、周波数では狭い
    assert!(read(image(&wide, "size"), 2.0 * k, 0.0) < read(image(&wide, "size"), 0.0, 2.0 * k) - 1.0);
}

#[test]
fn a_plane_wave_is_a_pair_of_points() {
    // cos 2π(3x + 4y)/5·... : 周波数 (3/4, 1) に、面積 64 の半分。波長は 1/(5/4) = 0.8
    let s = waves(&["z= cos (2 pi (3x/4+y))"], 4.0).over(0);
    note(&s, "いちばん強い (0.75, 1) の 32（波長 0.8）");
    near(read(image(&s, "size"), -0.75, -1.0), 0.0, 1e-9);
    assert!(read(image(&s, "size"), 0.75, 0.875) < -200.0);
    assert!(s.notes.iter().all(|n| !n.contains('⚠')), "周期が合う波に、端の跡は無い: {:?}", s.notes);
}

#[test]
fn the_cut_is_told_apart_from_the_picture() {
    // 横に傾いた図は、左右の端だけが跳ぶ（横の軸の筋）
    let s = waves(&["z=x"], 4.0).over(0);
    let t = note(&s, "⚠");
    assert!(t.contains("左右の端") && t.contains("横の軸") && !t.contains("上下") && t.contains("切り取った跡"), "{t}");
    assert_eq!(image(&s, "cut").data, [1.0, 0.0]);
    // 周期の合わない斜めの波は十字。窓を掛けると、筋も知らせも消える
    let row = ["z= sin (2 pi (0.3x+0.7y))"];
    let raw = waves(&row, 4.0).over(0);
    assert!(note(&raw, "⚠").contains("十字"));
    let calm = waves(&row, 4.0).set("pfWindow", "hann").over(0);
    assert!(calm.notes.iter().all(|n| !n.contains('⚠')), "{:?}", calm.notes);
    note(&calm, "窓はハン");
    let far = |s: &Scene| read(image(s, "size"), 0.25, -0.75).max(read(image(s, "size"), -0.75, 0.625));
    assert!(far(&calm) < far(&raw) - 20.0, "{} {}", far(&calm), far(&raw));
    // 範囲の中に収まる円板には出ない。はみ出す円板には出る
    assert!(waves(&["x^(2)+y^(2)<=1"], 4.0).over(0).notes.iter().all(|n| !n.contains('⚠')));
    note(&waves(&["y<=x"], 4.0).over(0), "⚠");
}

#[test]
fn passing_everything_gives_the_picture_back() {
    let s = waves(&["z=x y+ sin (3x)"], 3.0).over(0);
    same(&s, 1e-5, |x, y| x * y + (3.0 * x).sin());
    note(&s, "元の図と同じ");
    // 窓を掛けていれば、窓を掛けた図が戻る（ハン窓の真ん中は 1、端は 0）
    let s = waves(&["z=5"], 4.0).set("pfWindow", "hann").over(0);
    same(&s, 1e-5, |x, y| 5.0 * 0.25 * (1.0 + (PI * x / 4.0).cos()) * (1.0 + (PI * y / 4.0).cos()));
}

#[test]
fn low_and_high_parts_add_up() {
    // 1 + cos(2π x/2) + 2 cos(2π·2y): 低いほうは初めの 2 つ、高いほうは最後の 1 つ
    let row = ["f(x,y)=1+ cos (pi x)+2 cos (4 pi y)"];
    let low = waves(&row, 4.0).set("pfPass", "low").set("pfR", 1).over(0);
    same(&low, 1e-5, |x, _| 1.0 + (PI * x).cos());
    note(&low, "低いほうだけ");
    // エネルギーは 1 と 1/2 と 2 → 1.5/3.5 = 42.9%
    note(&low, "42.9% が残る");
    let high = waves(&row, 4.0).set("pfPass", "high").set("pfR", 1).over(0);
    same(&high, 1e-5, |_, y| 2.0 * (4.0 * PI * y).cos());
    // 入れかえれば、低いほう
    same(&waves(&row, 4.0).set("pfPass", "high").set("pfR", 1).set("pfSwap", true).over(0), 1e-5, |x, _| 1.0 + (PI * x).cos());
    // なだらかな縁でも、低いほうと高いほうの和は元の図
    let soft = |p: &str| waves(&row, 4.0).set("pfPass", p).set("pfR", 0.5).set("pfSoft", true).over(0);
    let (a, b) = (soft("low"), soft("high"));
    for (x, y) in [(0.3, 0.7), (-2.0, 1.1), (3.9, -3.9)] {
        let c = back(&a, x, y) + back(&b, x, y);
        let r = &a.cells.as_ref().unwrap().raster;
        let at = |v: f64| -4.0 + (((v + 4.0) / 8.0 * r.w as f64).floor() + 0.5) * 8.0 / r.w as f64;
        near(c, 1.0 + (PI * at(x)).cos() + 2.0 * (4.0 * PI * at(y)).cos(), 1e-4);
    }
}

#[test]
fn rings_strips_and_spots() {
    let row = ["z=1+ cos (pi x)+2 cos (4 pi y)"];
    same(&waves(&row, 4.0).set("pfPass", "ring").set("pfQ", 0.25).set("pfR", 1).over(0), 1e-5, |x, _| (PI * x).cos());
    // 縦（90°）の帯: 横の波だけが消える
    same(&waves(&row, 4.0).set("pfPass", "strip").set("pfA", 90).set("pfW", 0.2).over(0), 1e-5, |_, y| 1.0 + 2.0 * (4.0 * PI * y).cos());
    same(&waves(&row, 4.0).set("pfPass", "spot").set("pfU", 0).set("pfV", -2).set("pfP", 0.2).over(0), 1e-5, |_, y| 2.0 * (4.0 * PI * y).cos());
    // 決めていない大きさは、覚えさせる
    let s = waves(&row, 4.0).set("pfPass", "ring").over(0);
    assert!(["pfR", "pfQ"].iter().all(|k| s.keep.iter().any(|(n, _)| n == k)), "{:?}", s.keep);
    assert!(s.keep.iter().any(|(k, v)| k == "pfH" && v == "4"));
}

#[test]
fn a_low_pass_blurs_a_set() {
    // 円板の低いほうだけ: 縁がにじみ、面積（0 の周波数 = 値の合計）は変わらない
    let s = waves(&["x^(2)+y^(2)<=1"], 4.0).set("pfPass", "low").set("pfR", 1).over(0);
    let r = &s.cells.as_ref().unwrap().raster;
    let area: f64 = r.data.iter().map(|v| f64::from(*v)).sum::<f64>() * (8.0 / r.w as f64).powi(2);
    near(area, PI, 2e-3);
    assert!(back(&s, 0.98, 0.0) > 0.2 && back(&s, 0.98, 0.0) < 0.8);
}

#[test]
fn degenerate_pictures() {
    // どこも 0・空集合・値の無い点
    note(&waves(&["z=0"], 4.0).over(0), "どこも 0");
    note(&waves(&["x^(2)+y^(2)<-1"], 4.0).over(0), "どこも 0");
    note(&waves(&["z= sqrt (x)"], 4.0).over(0), "値の無い 32,768 マスは 0");
    // 3D 表示・動かす前: 戻した図は小窓に
    let s = waves(&["z=e^(-x^(2)-y^(2))"], 4.0).solid().over(0);
    assert!(s.cells.is_none());
    near(read(image(&s, "back"), 0.05, 0.05), 1.0, 0.02);
}

// ---- ラドン変換 ----

#[test]
fn a_disk_gives_its_chords() {
    // 半径 r の円板: 2√(r² − s²)（角度によらない）。外なら 0
    let r = 1.5;
    for (degrees, s) in [(0.0, 0.0), (37.0, 0.9), (90.0, -1.2), (200.0, 1.49), (45.0, 2.0)] {
        let scene = lines(&["x^(2)+y^(2)<=r^(2)"], 4.0, degrees, s).param("r", r).over(0);
        near(total(&scene), 2.0 * (r * r - s * s).max(0.0f64).sqrt(), 1e-4);
    }
    // 小窓の図も
    let scene = lines(&["x^(2)+y^(2)<=2.25"], 4.0, 0.0, 0.0).over(0);
    let gram = image(&scene, "radon");
    for degrees in [0.0, 30.0, 135.0] {
        near(read(gram, degrees, 0.01), 3.0, 0.02);
        near(read(gram, degrees, 1.2), 1.8, 0.05);
        near(read(gram, degrees, 2.0), 0.0, 1e-9);
    }
}

#[test]
fn a_square_has_a_tent() {
    // [−1,1]² を 45° の直線で切る長さは 2(√2 − |s|)、軸に平行なら 2。媒介変数でない書き方（凸包）でも同じ
    let hull = "{hull}([(-1,-1),(1,-1),(1,1),(-1,1)])";
    for row in ["abs(x)<=1,abs(y)<=1", hull] {
        let on = |d: f64, s: f64| {
            let l = lines(&[row], 3.0, d, s).read(0).unwrap();
            let scene = match (l.plot, l.over) {
                (Plot::Scene(s), None) => *s,
                (_, Some(s)) => s,
                _ => panic!("絵が無い"),
            };
            total(&scene)
        };
        near(on(45.0, 0.4), 2.0 * (2f64.sqrt() - 0.4), 1e-3);
        near(on(90.0, 0.4), 2.0, 1e-3);
        near(on(0.0, 1.2), 0.0, 1e-9);
    }
}

#[test]
fn gaussians_and_moved_pictures() {
    // e^{-π|p−a|²} は e^{-π(s − a·n)²}
    for (d, s) in [(0.0f64, 0.0f64), (60.0, 1.0), (150.0, -0.5)] {
        let n = d.to_radians();
        let scene = lines(&["z=e^(-pi ((x-1)^(2)+(y+1/2)^(2)))"], 5.0, d, s).over(0);
        near(total(&scene), (-PI * (s - n.cos() + 0.5 * n.sin()).powi(2)).exp(), 1e-5);
    }
    // 真ん中をずらした正方形では、距離は真ん中から
    let scene = Sheet::new(&["(x-3)^(2)+(y-1)^(2)<=1"]).set("pfMode", "radon").set("pfX", 3).set("pfY", 1).set("pfH", 2).set("pfT", 20).set("pfS", 0.6).over(0);
    near(total(&scene), 1.6, 1e-4);
    note(&scene, "(x − 3) cos θ + (y − 1) sin θ = s");
}

#[test]
fn the_line_and_its_handles() {
    let s = lines(&["x^(2)+y^(2)<=1"], 4.0, 30.0, 0.5).over(0);
    // 直線の端は、正方形の縁の上で、式 x cos 30° + y sin 30° = 1/2 を満たす
    let line = s.lines.iter().find(|l| l.role == Role::Result).unwrap();
    for p in line.points.chunks_exact(3) {
        near(p[0] * 30f64.to_radians().cos() + p[1] * 0.5, 0.5, 1e-9);
        near(p[0].abs().max(p[1].abs()), 4.0, 1e-9);
    }
    // つかめる点: 足は (cos, sin)/2。向きに 0.1 動かすと距離が 0.1、直線に沿って動かしても変わらない
    let slope = |k: usize, key: &str| match &s.handles[k].write[0] {
        Write::Slide { key: k, slope, .. } if k == key => *slope,
        w => panic!("{w:?}"),
    };
    let a = slope(0, "pfS");
    near(a[0], 30f64.to_radians().cos(), 1e-12);
    near(a[1], 0.5, 1e-12);
    // 角度の点: 角度を 1° 増やした直線の上の点へ動かすと、値が約 1 増える
    let at = |d: f64| {
        let t = d.to_radians();
        [0.5 * t.cos() - 2.4 * t.sin(), 0.5 * t.sin() + 2.4 * t.cos()]
    };
    let (p, q, b) = (at(30.0), at(31.0), slope(1, "pfT"));
    near(s.handles[1].at[0], p[0], 1e-12);
    near(b[0] * (q[0] - p[0]) + b[1] * (q[1] - p[1]), 1.0, 1e-3);
}

#[test]
fn the_projection_graph() {
    let s = lines(&["x^(2)+y^(2)<=4"], 4.0, 70.0, 1.0).over(0);
    let g = &s.graphs[0];
    for (x, y) in g.xs.iter().zip(&g.series[0].ys) {
        if x.abs() < 1.8 || x.abs() > 2.1 {
            near(*y, 2.0 * (4.0 - x * x).max(0.0).sqrt(), 0.05);
        }
    }
    // 投影の下の面積は、もとの面積 4π
    near(g.series[0].ys.iter().sum::<f64>() * (g.xs[1] - g.xs[0]), 4.0 * PI, 0.02);
}

#[test]
fn more_angles_rebuild_the_picture() {
    let s = lines(&["z=e^(-(x-1)^(2)-y^(2))"], 4.0, 0.0, 0.0).set("pfBack", "ramp").over(0);
    let f = s.frames.as_ref().unwrap();
    assert_eq!((f.times[0], f.times[f.times.len() - 1], f.at), (1.0, 180.0, f.times.len() - 1));
    let off: Vec<f64> = f.texts.iter().map(|t| t.split("ずれ ").nth(1).unwrap().trim_end_matches('%').parse().unwrap()).collect();
    assert!(off[0] > 10.0 && off[off.len() - 1] < 0.5, "{off:?}");
    // 角度が増えると、ずれは（ほぼ）減っていく
    assert!(off.windows(2).all(|w| w[1] <= w[0] * 1.05 + 0.02), "{off:?}");
    near(back(&s, 1.0, 0.0), 1.0, 0.02);
    near(back(&s, -2.0, 2.0), 0.0, 0.01);
}

#[test]
fn without_a_filter_it_stays_blurred() {
    // 円板（半径 1）をそのまま足し戻すと、真ん中は ∫₀^π 2 dθ = 2π。円の外でも 0 にならず、遠い所 R では 面積/R
    let s = lines(&["x^(2)+y^(2)<=1"], 4.0, 0.0, 0.0).set("pfBack", "plain").over(0);
    near(back(&s, 0.01, 0.01), TAU, 0.05);
    near(back(&s, 3.0, 0.0), PI / 3.0, 0.05);
    note(&s, "1/r でぼかした");
    // フィルターありなら、外は 0・中は 1
    let s = lines(&["x^(2)+y^(2)<=1"], 4.0, 0.0, 0.0).set("pfBack", "ramp").over(0);
    near(back(&s, 0.01, 0.01), 1.0, 0.02);
    near(back(&s, 3.0, 0.0), 0.0, 0.02);
}

#[test]
fn a_cut_figure_is_told() {
    note(&lines(&["y<=x"], 4.0, 0.0, 0.0).over(0), "端で切れています");
    assert!(lines(&["x^(2)+y^(2)<=1"], 4.0, 0.0, 0.0).over(0).notes.iter().all(|n| !n.contains('⚠')));
    note(&lines(&["z=1"], 1.0, 0.0, 3.0).over(0), "範囲の外を通っています");
}

#[test]
fn the_square_follows_the_first_view() {
    // 決めていなければ、見えている範囲（頼みの範囲の 1/1.5）の、原点のまわりの正方形を覚えさせる
    let mut s = Sheet::new(&["y<=x"]).set("pfMode", "fourier");
    s.view = [-9.0, 9.0, -6.0, 6.0, -10.0, 10.0];
    let keep = |s: &Sheet| s.over(0).keep.iter().map(|(k, v)| format!("{k}={v}")).collect::<Vec<_>>().join(" ");
    assert!(keep(&s).starts_with("pfX=0 pfY=0 pfH=4"), "{}", keep(&s));
    s.view = [97.0, 103.0, 17.0, 23.0, -10.0, 10.0];
    assert!(keep(&s).starts_with("pfX=100 pfY=20 pfH=2"), "{}", keep(&s));
    // 図が見えている範囲の真ん中だけにあれば、その 2 倍ほどの正方形
    let mut s = Sheet::new(&["x^(2)+y^(2)<=1"]).set("pfMode", "radon");
    s.view = [-30.0, 30.0, -30.0, 30.0, -10.0, 10.0];
    let half: f64 = s.over(0).keep.iter().find(|(k, _)| k == "pfH").unwrap().1.parse().unwrap();
    assert!((2.0..3.0).contains(&half), "{half}");
    assert!(total(&s.over(0)) > 1.0);
}

#[test]
fn a_function_with_a_condition_is_zero_outside() {
    // z = 3 の、円板の中だけ: 直線の上の積分は 3 × 弦の長さ
    let s = lines(&["z=3,x^(2)+y^(2)<=1"], 3.0, 10.0, 0.6).over(0);
    near(total(&s), 3.0 * 1.6, 1e-3);
    // 数で書いた関数にも、変わる条件（スライダー）にも
    let s = lines(&["z=x,x>=0,x<=a,abs(y)<=1"], 3.0, 90.0, 0.5).param("a", 2.0).over(0);
    near(total(&s), 2.0, 1e-3);
}

#[test]
fn the_picture_replaces_the_fill_of_a_drawn_figure() {
    // 機能が描く行（凸包）: 戻した図を出す間は塗りの中身を空に、線は残す
    let s = waves(&["{hull}([(-1,-1),(1,-1),(1,1),(-1,1)])"], 4.0).scene(0);
    assert!(s.cells.is_some() && s.fills.iter().all(|l| l.is_empty()) && s.lines.len() > 1);
    note(&s, "いちばん強い (0, 0) の 4。");
}

#[test]
fn another_plane_gets_nothing_over_it() {
    // 横が y・縦が z の表示: x と y の図は重ねられないので、小窓だけに出す
    use graph_core::{equation::Space, eval::Params, expand::{install, Defs}, views::look};
    let params = Params::new();
    let _defs = install(Defs::parse("x^(2)+y^(2)<=1", &params));
    for mode in ["pfMode=fourier", "pfMode=radon\npfBack=ramp"] {
        let space = Space::basic(3, [1, 2, 0], vec![0.0; 3]);
        let s = look("x^(2)+y^(2)<=1", &params, &space, [-5.0, 5.0, -5.0, 5.0, -5.0, 5.0], true, &format!("{mode}\npfX=0\npfY=0\npfH=3")).unwrap().over.unwrap();
        assert!(s.cells.is_none() && s.lines.is_empty() && s.handles.is_empty() && s.frames.is_none());
        note(&s, "小窓に出しています（xy 平面");
        assert!(image(&s, "back").data.len() > 1000);
    }
}

#[test]
fn it_is_packed_for_the_screen() {
    let m = waves(&["x^(2)+y^(2)<=1"], 4.0).mesh(0);
    let head = m.scene_head();
    assert!(head.contains("\"images\":[{\"name\":\"size\"") && head.contains("\"over\":true"), "{}", &head[..400.min(head.len())]);
}
