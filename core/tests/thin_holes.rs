//! 不等式だけで決めた立体・領域の中の、格子の間に落ちる細い穴・薄いすき間・小さな島（`core/src/thin.rs`）。
//!
//! 体積・面積は、描いた三角形（面と、表示範囲の端のふた）から求め、同じ格子で描いた「穴の無い形」との差を、手計算の値と比べる。
//! 例ごとに、違う大きさの穴の値（間違った主張）とは合わないことも見る

use graph_core::{mesh, plot, system, thin, MeshResult};
use std::f64::consts::PI;

type P = [f64; 3];

const R: f64 = 3.0;

fn run(src: &str, slider: Option<(&str, f64)>, flat: bool) -> MeshResult {
    mesh::set_fixed_timing(true);
    let (names, values) = slider.map_or(("", vec![]), |(n, v)| (n, vec![v, 0.0]));
    plot(
        src, &[-R, R, -R, R, -R, R], 100, 80, "", &[], names, &values, "", 3, &[0, 1, 2], &[0.0; 3], &[f64::NAN; 6], "", &[], 16, &[0.0; 10], &[0.0; 5],
        0.0, 0, false, flat, 1, false, 0,
    )
    .unwrap_or_else(|_| panic!("{src} が描けない"))
}

/// 面とふた（表示範囲の端）を合わせた (点, 三角形, 種類の文)
fn closed(src: &str, slider: Option<(&str, f64)>) -> (Vec<P>, Vec<[usize; 3]>, String) {
    let mut m = run(src, slider, false);
    let mut faces = mesh::Mesh { positions: m.positions(), indices: m.indices(), ..Default::default() };
    // ふたは面から対角線の 1e-4 倍だけ内側に作るので、同じ所で切る
    let lim = R - 2.0 * R * 3f64.sqrt() * 1e-4;
    for a in 0..3 {
        for s in [-1.0, 1.0] {
            system::trim_mesh(&mut faces, &mut |pts: &[P]| pts.iter().map(|q| s * q[a] - lim).collect(), 30);
        }
    }
    let kind = m.kind();
    let caps = m.take_field().expect("ふたの元").caps(-1, 0.0, false, 0, 100).unwrap();
    let mut p = Vec::new();
    let mut t = Vec::new();
    for (pos, idx) in [(faces.positions, faces.indices), (caps.positions(), caps.indices())] {
        let base = p.len();
        p.extend(pos.chunks_exact(3).map(|c| [c[0] as f64, c[1] as f64, c[2] as f64]));
        t.extend(idx.chunks_exact(3).map(|k| [0, 1, 2].map(|i| base + k[i] as usize)));
    }
    (p, t, kind)
}

fn volume(src: &str, slider: Option<(&str, f64)>) -> f64 {
    let (p, t, _) = closed(src, slider);
    t.iter()
        .map(|t| {
            let [a, b, c] = t.map(|i| p[i]);
            (a[0] * (b[1] * c[2] - b[2] * c[1]) - a[1] * (b[0] * c[2] - b[2] * c[0]) + a[2] * (b[0] * c[1] - b[1] * c[0])) / 6.0
        })
        .sum()
}

fn area(src: &str) -> f64 {
    area_where(src, |_| true)
}

fn area_where(src: &str, on: impl Fn([f64; 2]) -> bool) -> f64 {
    let m = run(src, None, true);
    let p = m.positions();
    let at = |k: u32| [p[3 * k as usize] as f64, p[3 * k as usize + 1] as f64];
    m.indices()
        .chunks_exact(3)
        .filter(|t| on(at(t[0])))
        .map(|t| {
            let [a, b, c] = [at(t[0]), at(t[1]), at(t[2])];
            0.5 * ((b[0] - a[0]) * (c[1] - a[1]) - (c[0] - a[0]) * (b[1] - a[1])).abs()
        })
        .sum()
}

/// 穴のある形と無い形の差が `want` に合い、`want` の 0.7 倍・1.4 倍（違う大きさの穴）・0（穴が無い）には合わないか
fn removed(bad: &mut Vec<String>, what: &str, got: f64, want: f64, rel: f64) {
    let fits = |w: f64| (got - w).abs() <= rel * want.abs();
    println!("{what}: {got:.6}（手計算 {want:.6}、{:+.2} %）", 100.0 * (got / want - 1.0));
    if !fits(want) || fits(0.7 * want) || fits(1.4 * want) || fits(0.0) {
        bad.push(format!("{what}: {got}（正しい値 {want}）"));
    }
}

const BALL: &str = "x^2+y^2+z^2 <= 4";
const CUBE: &str = "abs(x) <= 2, abs(y) <= 2, abs(z) <= 2";

/// 球を貫くまっすぐな穴・曲がった穴
#[test]
fn a_thin_hole_through_a_ball() {
    let mut bad = Vec::new();
    let whole = volume(BALL, None);
    // 中心から d 離れた細い穴（半径 r）の体積は、ほぼ πr² × 弦の長さ
    let hole = |r: f64, d2: f64| PI * r * r * 2.0 * (4.0 - d2).sqrt();
    // 斜めの穴: z ごとの切り口は半径 0.02 の円。中心線 x = 0.31 + 0.3z, y = 0.17 が球の中にある z の長さをかける
    let (a, b, c) = (1.09f64, 0.186f64, 0.0961 + 0.0289 - 4.0f64);
    for (cut, want) in [
        ("(x-0.31)^2+(y-0.17)^2 >= 0.0004", hole(0.02, 0.31f64.powi(2) + 0.17f64.powi(2))),
        ("x^2+y^2 >= 10^(-4)", hole(0.01, 0.0)),
        ("(y+0.52)^2+(z-0.23)^2 >= 0.000025", hole(0.005, 0.52f64.powi(2) + 0.23f64.powi(2))),
        ("sqrt((x+0.4)^2+(z-0.11)^2) >= 0.013", hole(0.013, 0.4f64.powi(2) + 0.11f64.powi(2))),
        ("(x-0.31-0.3z)^2+(y-0.17)^2 >= 0.0004", PI * 0.0004 * (b * b - 4.0 * a * c).sqrt() / a),
        // 輪の形の穴（トーラス）: 2π²Rr²
        ("(sqrt(x^2+y^2)-1)^2+z^2 >= 0.0004", 2.0 * PI * PI * 0.0004),
    ] {
        // 穴のまわりだけ頂点が球の上へ寄るので、球の張り方の差（1 か所 2×10⁻⁵ ほど）も許す
        removed(&mut bad, cut, whole - volume(&format!("{BALL}, {cut}"), None), want, 0.03 + 4e-5 / want);
    }
    assert!(bad.is_empty(), "{bad:#?}");
}

/// 球・箱を切る薄いすき間
#[test]
fn a_thin_gap_through_a_solid() {
    let mut bad = Vec::new();
    // 球の面の張り方は、周りだけの格子で少し変わるので、差がそれより大きい厚さで
    let whole = volume(BALL, None);
    for (cut, want) in [("abs(x-0.3) >= 0.001", 0.002 * PI * (4.0 - 0.09)), ("(y-0.123)^2 >= 0.0001", 0.02 * PI * (4.0 - 0.123 * 0.123))] {
        removed(&mut bad, cut, whole - volume(&format!("{BALL}, {cut}"), None), want, 0.06);
    }
    // 箱の面は平らで、体積がちょうど 64
    for (cut, want) in [
        ("abs(x-0.3) >= 0.001", 0.032),
        ("abs(z+0.71) >= 0.0005", 0.016),
        ("(y-0.123)^2 >= 0.000004", 0.064),
        // 斜めのすき間 |x − 0.4y − 0.2| < 0.002: y ごとの幅は 0.004
        ("abs(x-0.4y-0.2) >= 0.002", 16.0 * 0.004),
        ("(x-0.4y-0.2)^2 >= 0.0000001", 16.0 * 2.0 * 1e-7f64.sqrt()),
        // 曲がったすき間: x ごとの幅は 0.002
        ("abs(z-0.3sin(x)) >= 0.001", 0.032),
        ("(x-0.31)^2+(y-0.17)^2 >= 0.0004", 0.0016 * PI),
        ("(x-0.31)^2+(y-0.17)^2 >= 10^(-5)", 4e-5 * PI),
    ] {
        removed(&mut bad, &format!("箱: {cut}"), 64.0 - volume(&format!("{CUBE}, {cut}"), None), want, 0.05);
    }
    assert!(bad.is_empty(), "{bad:#?}");
}

/// 不等式 1 本だけの領域: 面はほとんど隠れていて、残りは表示範囲の端のふた
#[test]
fn a_thin_hole_in_the_whole_box() {
    let mut bad = Vec::new();
    // 表示範囲の端のふた（1 枚 6 × 6）は、端から少し内側にある。6 枚の三角錐の体積の和
    let side = 6.0;
    let whole = 72.0 * (R - 2.0 * R * 3f64.sqrt() * 1e-4);
    for (src, want) in [
        ("(x-0.31)^2+(y-0.17)^2 >= 0.0004", 0.0004 * PI * side),
        ("x^2+y^2 >= 10^(-4)", 1e-4 * PI * side),
        ("(y-1.2)^2+(z+0.4)^2 >= 0.0001", 1e-4 * PI * side),
        ("abs(x-0.3) >= 0.001", 0.002 * side * side),
        ("(x-0.3)^2 >= 0.000001", 0.002 * side * side),
    ] {
        removed(&mut bad, src, whole - volume(src, None), want, 0.03);
    }
    assert!(bad.is_empty(), "{bad:#?}");
}

/// 離れた小さい球・細い棒・薄い板（島）
#[test]
fn small_islands_stay() {
    let mut bad = Vec::new();
    let base = volume("x^2+y^2+z^2 <= 1", None);
    for (island, want) in [
        ("(x-2.02)^2+(y-2.02)^2+z^2 <= 0.0001", 4e-6 / 3.0 * PI),
        ("(x-2.02)^2+(y-1.31)^2 <= 0.0001", 6e-4 * PI),
        ("abs(z-2.345) <= 0.001", 0.072),
    ] {
        removed(&mut bad, island, volume(island, None), want, 0.05);
        // 大きい球と一緒でも残る（球の体積そのものは、周りだけの格子で作り直すかで少し変わるので、島のまわりだけを測る）
        let (p, t, _) = closed(&format!("x^2+y^2+z^2 <= 1 ∨ {island}"), None);
        let out = t.iter().filter(|t| t.iter().all(|&i| p[i].iter().map(|x| x * x).sum::<f64>() > 1.2)).count();
        if out < 12 {
            bad.push(format!("{island}: 島が無い"));
        }
        assert!(base > 4.0);
    }
    assert!(bad.is_empty(), "{bad:#?}");
}

/// 足した頂点は式に乗っていて、穴の中に面が残らない
#[test]
fn rims_lie_on_the_equation() {
    for (cut, r) in [("(x-0.31)^2+(y-0.17)^2 >= 0.0004", 0.02), ("(x-0.31)^2+(y-0.17)^2 >= 0.000004", 0.002)] {
        let (p, t, kind) = closed(&format!("{BALL}, {cut}"), None);
        assert!(!kind.contains("落として"), "{kind}");
        let far = |q: &P| (q[0] - 0.31).hypot(q[1] - 0.17);
        let used: std::collections::BTreeSet<usize> = t.iter().flatten().copied().collect();
        let near: Vec<f64> = used.iter().map(|&k| far(&p[k])).filter(|d| *d < 1.5 * r).collect();
        let on = near.iter().filter(|d| (**d - r).abs() < 2e-5).count();
        let least = near.iter().copied().fold(f64::INFINITY, f64::min);
        println!("半径 {r}: 縁の頂点 {on} 個（近くの頂点 {}）、いちばん内側 {least}", near.len());
        assert!(on >= 100, "縁の頂点が少ない: {on}");
        assert!(least > r - 2e-5, "穴の中に頂点がある: {least}");
        // 三角形が穴の中を通らない（重心も穴の外。弦のたわみは半径の 3 % まで）
        for t in &t {
            let c = [0, 1, 2].map(|k| t.iter().map(|&i| p[i][k]).sum::<f64>() / 3.0);
            assert!(far(&c) > 0.96 * r, "{c:?} {}", far(&c));
        }
    }
}

/// 2D の塗り
#[test]
fn thin_holes_in_flat_regions() {
    let mut bad = Vec::new();
    let disk = "x^2+y^2 <= 4";
    let whole = area(disk);
    for (cut, want) in [
        ("(x-0.31)^2+(y-0.17)^2 >= 0.0004", PI * 0.0004),
        ("(x-0.31)^2+(y-0.17)^2 >= 0.00001", PI * 0.00001),
        ("x^2+y^2 >= 10^(-4)", PI * 1e-4),
        ("abs(x-0.3) >= 0.001", 0.004 * 3.91f64.sqrt()),
        ("abs(y-0.2x) >= 0.0003", 0.0006 / 1.04f64.sqrt() * 4.0),
        ("4(x-0.7)^2+(y+0.3)^2 >= 0.00004", PI * 0.00002),
    ] {
        removed(&mut bad, cut, whole - area(&format!("{disk}, {cut}")), want, 0.03);
    }
    removed(&mut bad, "小さい円板", area("(x-0.31)^2+(y-0.17)^2 <= 0.00001"), PI * 1e-5, 0.03);
    let far = area_where("(x^2+y^2-1)*((x-2.02)^2+(y-2.02)^2-0.00001) <= 0", |p| p[0] + p[1] > 3.0);
    removed(&mut bad, "離れた円板", far, PI * 1e-5, 0.03);
    assert!(bad.is_empty(), "{bad:#?}");
}

/// 穴の半径をスライダーで動かしても、大きさが続いて変わり、種類の文は変わらない
#[test]
fn a_slider_moves_the_radius() {
    let mut bad = Vec::new();
    let src = format!("{CUBE}, (x-0.31)^2+(y-0.17)^2 >= a^2");
    let mut kinds = Vec::new();
    for r in [0.004, 0.011, 0.024, 0.034] {
        let want = 4.0 * PI * r * r;
        removed(&mut bad, &format!("a = {r}"), 64.0 - volume(&src, Some(("a", r))), want, 0.03);
        kinds.push(closed(&src, Some(("a", r))).2);
    }
    assert!(kinds.iter().all(|k| *k == kinds[0]), "{kinds:?}");
    assert!(bad.is_empty(), "{bad:#?}");
}

/// 細い所の無い式では、点も三角形も 1 ビットも変わらない
#[test]
fn ordinary_solids_keep_every_bit() {
    let bits = |src: &str, flat: bool, on: bool| {
        thin::set_on(on);
        let mut m = run(src, None, flat);
        // 切り口は、細い所の無い形だけ見る
        let caps = m.take_field().map(|f| f.caps(2, 0.25, true, 60, 60).unwrap());
        thin::set_on(true);
        let bits = |v: Vec<f32>| v.iter().map(|v| v.to_bits()).collect::<Vec<u32>>();
        (bits(m.positions()), m.indices(), bits(caps.map_or(vec![], |c| c.positions())), m.kind())
    };
    let mut bad = Vec::new();
    for src in [
        BALL, "x^2+y^2 <= 1, 0 <= z <= x^3+y^3", "x^2+y^2+z^2 <= 4, x^2+y^2 >= 1", "x^2+y^2 <= z^2, abs(z) <= 2", "0 <= x*y <= x, x^2+y^2+z^2 <= 5",
        "z <= sin(x)*cos(y), z >= -1", "x^2+y^2 <= 1, y^2+z^2 <= 1", "x^2+y^2+z^2 <= 4, x+y+z <= 1, x >= -1",
        "x^2+y^2 >= 0", "z^2 >= 0, x^2+y^2+z^2 <= 1", "(sqrt(x^2+y^2)-2)^2+z^2 <= 0.25, z <= 0.1", "max(abs(x),abs(y),abs(z)) <= 1.5", "z <= sqrt(x), x+y <= 2",
    ] {
        for flat in [false, true] {
            let (a, b) = (bits(src, flat, false), bits(src, flat, true));
            if a != b {
                bad.push(format!("{src}（2D: {flat}）: 面 {} ふた {} 文 {}", a.0 == b.0 && a.1 == b.1, a.2 == b.2, a.3 == b.3));
            }
        }
    }
    assert!(bad.is_empty(), "{bad:#?}");
}

/// 手間の上限に当たったら、黙って落とさずに書く。ふつうの式では書かない
#[test]
fn says_when_it_may_have_missed_something() {
    let note = "落としているかもしれません";
    let kind = run("x^2+y^2+z^2 <= 8, sin(97x)*sin(97y)*sin(97z) <= 0.9999", None, false).kind();
    assert!(kind.contains(note), "{kind}");
    for src in [BALL, "x^2+y^2 >= 0", "x^2+y^2+z^2 <= 4, x^2+y^2 >= 10^(-4)", "z <= sin(3x)*cos(3y), z >= -2"] {
        assert!(!run(src, None, false).kind().contains(note), "{src}");
    }
}

/// 穴の無いふつうの立体での、細い所を探す手間（前と後の時間の比。測るだけ）
#[test]
#[cfg_attr(not(feature = "timing"), ignore = "時間だけを測る")]
fn ordinary_solids_are_not_slower() {
    let (mut before, mut after) = (0.0, 0.0);
    for src in [
        BALL, "x^2+y^2 <= 1, 0 <= z <= x^3+y^3", "x^2+y^2+z^2 <= 4, x^2+y^2 >= 1", "x^2+y^2 <= z^2, abs(z) <= 2", "x^2+y^2 <= 1, y^2+z^2 <= 1",
        "(sqrt(x^2+y^2)-2)^2+z^2 <= 0.25, z <= 0.1", "z <= sin(x)*cos(y), z >= -1", "x^2+y^2+z^2 <= 4, x+y+z <= 1, x >= -1", "max(abs(x),abs(y),abs(z)) <= 1.5, x+y+z <= 3",
    ] {
        let mut best = [f64::INFINITY; 2];
        for _ in 0..15 {
            for on in [false, true] {
                thin::set_on(on);
                let t = std::time::Instant::now();
                run(src, None, false);
                best[on as usize] = best[on as usize].min(t.elapsed().as_secs_f64() * 1e3);
            }
        }
        println!("{:6.2} → {:6.2} ms（{:+.1} %） {src}", best[0], best[1], 100.0 * (best[1] / best[0] - 1.0));
        before += best[0];
        after += best[1];
    }
    println!("合計 {before:.1} → {after:.1} ms（{:+.1} %）", 100.0 * (after / before - 1.0));
}
