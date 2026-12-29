//! 3 変数の関数の値を断面で塗る（文書 10 の SL3）。
//!
//! `=` の無い、表示中の 3 つの座標を全部使う式（密度 `1 - (x^2+y^2+z^2)/4` など）は「3 変数の関数」: 3D では伝達関数の格子
//! （今の見せ方 3 と同じ値）、2D では断面（縦の座標 = 位置 c。投影・切り口によらない）の上の値の塗り。
//! 色の範囲は設定の箱（`home_box`）の 32³ の格子の値の 1 %・99 % の所で、c・画面の範囲によらない（2.6）。
//! 4 次元の `w = f(x, y, z)` の「断面の塗り分け」「伝達関数」・陰関数の F の値（3 重積分の図）も、2D では同じ値の塗り。

use graph_core::{definitions, equation, flat_position, hidden_style, home_box, plot, MeshResult};

const DOM: [f64; 6] = [-3.0, 3.0, -3.0, 3.0, -3.0, 3.0];
const DENSITY: &str = "1-(x^2+y^2+z^2)/4";
/// `\iiint_{x^2+y^2+z^2\le 4}\left(1-\frac{x^2+y^2+z^2}{4}\right)dV` の図の行（web の integralDisplay が作る式を latexToText にしたもの）
const TRIPLE: &str = "@cases((1-((x^(2)+y^(2)+z^(2))/(4))), x^(2)+y^(2)+z^(2)<=4) =0";

struct Opt {
    dims: u32,
    flat: bool,
    slice: bool,
    pos: f64,
    /// hidden_style の値（空なら呼ばない）
    hidden: Vec<f64>,
    /// 設定の箱（None なら呼ばない）
    home: Option<[f64; 6]>,
    domain: [f64; 6],
    resolution: u32,
    rotation: Option<(usize, f64)>,
}

fn opt() -> Opt {
    Opt { dims: 3, flat: true, slice: true, pos: 0.0, hidden: vec![], home: Some(DOM), domain: DOM, resolution: 150, rotation: None }
}

fn run(src: &str, o: &Opt) -> Result<MeshResult, String> {
    definitions("");
    let n = o.dims as usize;
    let rd = equation::rot_dims(n);
    let mut rotation = vec![0.0; rd * (rd - 1) / 2];
    if let Some((k, a)) = o.rotation {
        rotation[k] = a;
    }
    std::panic::catch_unwind(|| {
        if !o.hidden.is_empty() {
            hidden_style(o.hidden.clone());
        }
        if let Some(h) = o.home {
            home_box(&h);
        }
        flat_position(o.pos);
        plot(
            src,
            &o.domain,
            o.resolution,
            80,
            "",
            &[],
            "",
            &[],
            "",
            o.dims,
            &[0, 1, 2],
            &vec![0.0; n],
            &vec![f64::NAN; 2 * n],
            "",
            &[],
            16,
            &rotation,
            &vec![0.0; rd],
            0.0,
            0,
            false,
            o.flat,
            1,
            o.slice,
            0,
        )
    })
    .map_err(|_| format!("{src}: panic"))?
    .map_err(|_| format!("{src}: 誤り"))
}

/// 頂点の値（complex の 1 つ目）
fn values(m: &MeshResult) -> Vec<f64> {
    m.complex_values().chunks_exact(3).map(|c| c[0] as f64).collect()
}

/// 三角形に使われている頂点の (x, y)
fn used_xy(m: &MeshResult) -> Vec<[f64; 2]> {
    let p = m.positions();
    m.indices().iter().map(|&i| [p[3 * i as usize] as f64, p[3 * i as usize + 1] as f64]).collect()
}

fn max_of(v: &[f64]) -> f64 {
    v.iter().copied().fold(f64::NEG_INFINITY, f64::max)
}

/// 密度を 2D（設定の箱 [−3, 3]³）で: 頂点の値の最大が 1 − c²/4（c = 0 で 1、c = 1 で 0.75）。色の範囲は c によらない
#[test]
fn density_2d_values_and_fixed_range() {
    let mut ranges = vec![];
    for slice in [true, false] {
        for (pos, want) in [(0.0, 1.0), (1.0, 0.75), (-1.9, 1.0 - 1.9f64 * 1.9 / 4.0)] {
            let m = run(DENSITY, &Opt { pos, slice, ..opt() }).unwrap();
            assert!(m.value_paint(), "値の塗り");
            assert!(m.uses_vertical(), "位置で頼み直す");
            assert!(m.kind().starts_with("3 変数の関数"), "{}", m.kind());
            let v = values(&m);
            assert_eq!(v.len() * 3, m.positions().len());
            assert!((max_of(&v) - want).abs() <= 1e-6, "切り口 {slice}・位置 {pos}: 最大 {}（正解 {want}）", max_of(&v));
            // 格子用の座標の 3 つ目も値（等値線）
            let g = m.grid_coords();
            assert!(g.chunks_exact(3).zip(&v).all(|(g, &v)| g[2] as f64 == v));
            // 頂点は平面の上（縦 0）
            assert!(m.positions().chunks_exact(3).all(|p| p[2] == 0.0));
            ranges.push(m.value_range());
        }
    }
    let r0 = ranges[0].clone();
    assert_eq!(r0.len(), 2);
    assert!(r0[0] < r0[1]);
    for r in &ranges {
        assert_eq!(r, &r0, "色の範囲が位置・描き方で変わった");
    }
    // 設定の箱 [−3, 3]³ の値は 1 − r²/4（r² は 0〜27）: 1 % の所は −27/4 に近く、99 % の所は 1 に近い
    assert!(r0[0] < -4.0 && r0[0] > -6.75, "{r0:?}");
    assert!(r0[1] > 0.8 && r0[1] < 1.0, "{r0:?}");
}

/// 色の範囲は画面（計算する範囲）によらず、設定の箱から決まる
#[test]
fn range_follows_the_home_box_not_the_view() {
    let a = run(DENSITY, &opt()).unwrap().value_range();
    let b = run(DENSITY, &Opt { domain: [-0.5, 0.5, -0.5, 0.5, -3.0, 3.0], ..opt() }).unwrap().value_range();
    assert_eq!(a, b);
    let c = run(DENSITY, &Opt { home: Some([-1.0, 1.0, -1.0, 1.0, -1.0, 1.0]), ..opt() }).unwrap().value_range();
    assert_ne!(a, c, "設定の箱を変えたら色の範囲も変わる");
}

/// 3 重積分の図の 2D: 塗った所の半径が √(4 − c²)（頂点の半径の最大で 1 % 以内）。c = 2.5 では何も無い
#[test]
fn triple_integral_2d_disk() {
    // 見せ方 5（陰関数の F の値）・枚数 4・座標の範囲は無し
    let hidden = vec![5.0, 4.0, f64::NAN, f64::NAN, f64::NAN, f64::NAN, f64::NAN, f64::NAN];
    for slice in [true, false] {
        for c in [0.0, 1.0, 1.9] {
            let m = run(TRIPLE, &Opt { pos: c, slice, hidden: hidden.clone(), ..opt() }).unwrap();
            assert!(m.value_paint());
            let r = (4.0 - c * c as f64).sqrt();
            let pts = used_xy(&m);
            assert!(!pts.is_empty(), "c = {c}: 何も無い");
            let rmax = pts.iter().map(|p| p[0].hypot(p[1])).fold(0.0, f64::max);
            assert!((rmax - r).abs() <= 0.01 * r, "c = {c}: 半径の最大 {rmax}（正解 {r}）");
            // 値は 1 − (r² + c²)/4 で、0 以上 1 − c²/4 以下
            let v = values(&m);
            assert!(v.iter().all(|&v| v >= -1e-6 && v <= 1.0 - c * c / 4.0 + 1e-6));
            // 色の範囲は ±q（F の値。3D の見せ方 5 と同じ決め方）
            let q = m.value_range();
            assert!(q[0] == -q[1] && q[1] > 0.0, "{q:?}");
        }
        let m = run(TRIPLE, &Opt { pos: 2.5, slice, hidden: hidden.clone(), ..opt() }).unwrap();
        assert!(m.indices().is_empty() && m.positions().is_empty(), "c = 2.5 に塗った所がある");
    }
}

/// 3D: 3 変数の関数は、今の 4 次元の `w = …` の伝達関数（見せ方 3）と同じ格子の値（ビットまで）
#[test]
fn volume_matches_hidden_transfer_function() {
    let mut a = run(DENSITY, &Opt { flat: false, slice: false, ..opt() }).unwrap();
    assert!(a.kind().starts_with("3 変数の関数の伝達関数"), "{}", a.kind());
    assert!(a.value_paint());
    let hidden = vec![3.0, 5.0, f64::NAN, f64::NAN, f64::NAN, f64::NAN, f64::NAN, f64::NAN, -5.0, 5.0];
    let mut b = run(&format!("w={DENSITY}"), &Opt { dims: 4, flat: false, slice: false, hidden, ..opt() }).unwrap();
    assert!(b.kind().contains("伝達関数"), "{}", b.kind());
    assert_eq!(a.volume_n(), b.volume_n());
    assert!(a.volume_n() >= 24);
    let (va, vb) = (a.take_volume(), b.take_volume());
    assert_eq!(va.len(), vb.len());
    assert!(va.iter().zip(&vb).all(|(x, y)| x.to_bits() == y.to_bits()), "格子の値がビットまで同じでない");
    // 色の範囲は設定の箱の 1 %〜99 %（2D と同じ数）
    let flat = run(DENSITY, &opt()).unwrap();
    assert_eq!(a.value_range(), flat.value_range());
}

/// 書き方（D4）: 3 つの座標を全部使う = の無い式だけが 3 変数の関数。2 つまでなら今までどおり（縦の座標を使えば誤り）
#[test]
fn notation() {
    for o in [opt(), Opt { flat: false, slice: false, ..opt() }] {
        assert!(run("x+z", &o).is_err(), "x + z は「= を付けてください」のまま");
        assert!(run("y z", &o).is_err());
        let m = run("x^2+y^2", &o).unwrap();
        assert!(!m.value_paint(), "x² + y² は z = x² + y²");
        let m = run("x y z", &o).unwrap();
        assert!(m.value_paint(), "x y z は 3 変数の関数");
    }
    assert!(run("x y z + [1, 2]", &opt()).is_err(), "リストは使えない");
}

/// 4 次元の `w = f(x, y, z)` の「伝達関数」「断面の塗り分け」は、2D では断面の値の塗り（色の範囲は式の w の範囲の欄）
#[test]
fn hidden_field_paints_in_2d() {
    for mode in [2.0, 3.0] {
        let hidden = vec![mode, 5.0, f64::NAN, f64::NAN, f64::NAN, f64::NAN, f64::NAN, f64::NAN, -5.0, 5.0];
        for c in [0.0, 1.0] {
            let m = run(&format!("w={DENSITY}"), &Opt { dims: 4, pos: c, hidden: hidden.clone(), ..opt() }).unwrap();
            assert!(m.value_paint(), "見せ方 {mode}: {}", m.kind());
            assert_eq!(m.value_range(), vec![-5.0, 5.0]);
            assert!((max_of(&values(&m)) - (1.0 - c * c / 4.0)).abs() <= 1e-6);
        }
    }
    // 見せ方を付けない（断面）なら今までどおり
    let m = run(&format!("w={DENSITY}"), &Opt { dims: 4, ..opt() }).unwrap();
    assert!(!m.value_paint());
}

/// 回転: 値は回した後の画面の座標で計算する（xz を 90° 回すと、縦の座標 = c の平面の上の値は、元の式の x = ±c の平面の値）
#[test]
fn rotated_scalar() {
    // f = x + y² + z²/100 を、(x, z) の組（添字 1）で 90° 回す
    let src = "x+y^2+z^2/100";
    let m = run(src, &Opt { pos: 1.0, rotation: Some((1, std::f64::consts::FRAC_PI_2)), ..opt() }).unwrap();
    let p = m.positions();
    let v = values(&m);
    // 画面の (qx, qy, 1) は、元の座標で x = ±1（向きは回転の決め方による）・y = qy・z = ∓qx
    let fits = |sign: f64| {
        p.chunks_exact(3).zip(&v).all(|(q, &v)| {
            let (qx, qy) = (q[0] as f64, q[1] as f64);
            let want = sign + qy * qy + (qx * qx) / 100.0;
            (v - want).abs() <= 1e-4 * want.abs().max(1.0)
        })
    };
    assert!(fits(1.0) || fits(-1.0), "回した後の値が合わない");
}

/// 時間: 密度の 2D の塗り（細かさ 150）が 3 ms 以内（文書 10 の 1.2 の回り道で 1.5 ms）。PC が忙しいと落ちることがある
#[test]
#[cfg_attr(not(feature = "timing"), ignore = "時間を測るテスト。区切りで cargo test --release --features timing")]
fn density_paint_is_fast() {
    let best = (0..7)
        .map(|_| {
            let t = std::time::Instant::now();
            run(DENSITY, &Opt { pos: 1.0, ..opt() }).unwrap();
            t.elapsed().as_secs_f64() * 1e3
        })
        .fold(f64::INFINITY, f64::min);
    println!("密度の 2D の塗り（細かさ 150）: {best:.2} ms");
    assert!(best <= 3.0, "{best:.2} ms");
}

/// 狭い所にだけ山・谷がある式は、色の範囲に頂上が入る（1 %〜99 % のままだと、上の端が 0.004 で、山の中が 1 色に見える）
#[test]
fn range_reaches_the_top_of_a_lone_peak() {
    let wide = [-10.0, 10.0, -10.0, 10.0, -6.0, 6.0];
    let range = |src: &str| run(src, &Opt { home: Some(wide), domain: wide, ..opt() }).unwrap().value_range();
    let near = |r: Vec<f64>, want: [f64; 2]| assert!((r[0] - want[0]).abs() < 1e-3 && (r[1] - want[1]).abs() < 1e-3, "{r:?} でなく {want:?}");
    near(range("exp(-(x^2+y^2+z^2))"), [0.0, 1.0]);
    near(range("3-2exp(-((x-1.3)^2+(y+2)^2+z^2))"), [1.0, 3.0]);
    // 山と谷の両方（1/√(2e)）
    let h = (0.5 / std::f64::consts::E).sqrt();
    near(range("x exp(-(x^2+y^2+z^2))"), [-h, h]);
    // 近づくほど大きくなる所・縁で一番大きい式・値がゆるやかに変わる式は、今までどおり
    for src in ["1/(x^2+y^2+z^2)", "1/((x-0.1)^2+y^2+z^2)^2", "exp(x+y+z)", "x^2+y^2+z^2", "1-(x^2+y^2+z^2)/4"] {
        let r = range(src);
        let mut v = Vec::new();
        let f = |x: f64, y: f64, z: f64| match src {
            "1/(x^2+y^2+z^2)" => 1.0 / (x * x + y * y + z * z),
            "1/((x-0.1)^2+y^2+z^2)^2" => ((x - 0.1).powi(2) + y * y + z * z).powi(-2),
            "exp(x+y+z)" => (x + y + z).exp(),
            "x^2+y^2+z^2" => x * x + y * y + z * z,
            _ => 1.0 - (x * x + y * y + z * z) / 4.0,
        };
        let at = |k: usize, d: f64| -d + 2.0 * d * k as f64 / 31.0;
        for k in 0..32usize.pow(3) {
            v.push(f(at(k % 32, 10.0), at(k / 32 % 32, 10.0), at(k / 1024, 6.0)));
        }
        v.sort_by(f64::total_cmp);
        let q = |p: f64| v[((v.len() - 1) as f64 * p).round() as usize];
        assert!((r[0] - q(0.01)).abs() <= 1e-6 * q(0.01).abs().max(1e-9) && (r[1] - q(0.99)).abs() <= 1e-6 * q(0.99).abs(), "{src}: {r:?} でなく {:?}", (q(0.01), q(0.99)));
    }
}
