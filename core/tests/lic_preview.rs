//! LIC・FTLE の試作（文書 4 `docs/plan-visual-extras.md` の B2）。
//!
//! 完了の条件（筋の向き・ずらしても模様が泳がない・場が 0 の所・時間）はふつうのテスト。
//! 判断に使う絵は `#[ignore]` のテストで書く:
//!
//! ```sh
//! LIC_OUT=/tmp/lic cargo test --release --test lic_preview -- --ignored
//! ```
//!
//! BMP（圧縮しない。依存を増やさず、ブラウザで開ける）を `LIC_OUT`（既定は `target/lic-preview`）に書く。

use graph_core::equation::compile_vars;
use graph_core::eval::{Params, Program};
use graph_core::lic::{self, FieldGrid};
use std::f64::consts::PI;
use std::time::Instant;

const LENGTH: usize = 20;

/// 場の式（変数は x, y と、3 つ目に断面の値で固定する文字）
fn field(srcs: [&str; 2], third: &str) -> Vec<Program> {
    let vars = ["x", "y", third];
    srcs.iter().map(|s| compile_vars(s, &vars, &Params::new()).unwrap_or_else(|e| panic!("{s}: {e}"))).collect()
}

fn vortex() -> Vec<Program> {
    field(["-y", "x"], "z")
}

fn run(progs: &[Program], rect: [f64; 4], w: usize, h: usize, slice: f64) -> (FieldGrid, Vec<f32>) {
    let g = lic::sample_field(progs, rect, w, h, slice, lic::pad_for(LENGTH));
    let img = lic::lic(&g, LENGTH);
    (g, img)
}

/// 相関係数
fn corr(a: &[f64], b: &[f64]) -> f64 {
    let n = a.len() as f64;
    let (ma, mb) = (a.iter().sum::<f64>() / n, b.iter().sum::<f64>() / n);
    let (mut sab, mut saa, mut sbb) = (0.0, 0.0, 0.0);
    for (x, y) in a.iter().zip(b) {
        sab += (x - ma) * (y - mb);
        saa += (x - ma) * (x - ma);
        sbb += (y - mb) * (y - mb);
    }
    sab / (saa * sbb).sqrt()
}

#[test]
fn streaks_follow_the_flow() {
    // 渦 (-y, x)・512²・[-2, 2]²。x ≈ 1.2・|y| ≤ 0.1 の帯（流れが縦向き。|y| が大きいと流れが傾き、縦にずらした画素が同じ流線から外れる）で、縦に 3 画素ずらした相関は高く、横に 3 画素ずらした相関は低い
    let n = 512;
    let (_, img) = run(&vortex(), [-2.0, 2.0, -2.0, 2.0], n, n, 0.0);
    let px = |x: f64| ((x + 2.0) / 4.0 * n as f64) as usize;
    let (mut a, mut up, mut side) = (Vec::new(), Vec::new(), Vec::new());
    for j in px(-0.1)..px(0.1) {
        for i in px(1.1)..px(1.3) {
            a.push(img[j * n + i] as f64);
            up.push(img[(j + 3) * n + i] as f64);
            side.push(img[j * n + i + 3] as f64);
        }
    }
    let (cv, ch) = (corr(&a, &up), corr(&a, &side));
    assert!(cv >= 0.5, "縦 {cv:.3}・横 {ch:.3}");
    assert!(ch <= 0.2, "縦 {cv:.3}・横 {ch:.3}");
}

#[test]
fn shifting_the_view_moves_the_pattern() {
    // 表示範囲を 7 画素ぶん右へずらすと、重なる所で同じ値（模様が泳がない）。画像の端の画素も余白の分だけ外までたどるので、重なる所の全部で比べる
    let (n, d) = (256usize, 7usize);
    let dx = 4.0 / n as f64;
    let p = field(["y", "-sin(x)-0.2*y"], "z");
    let (_, a) = run(&p, [-2.0, 2.0, -2.0, 2.0], n, n, 0.0);
    let (_, b) = run(&p, [-2.0 + d as f64 * dx, 2.0 + d as f64 * dx, -2.0, 2.0], n, n, 0.0);
    let mut worst = 0.0f32;
    for j in 0..n {
        for i in d..n {
            worst = worst.max((a[j * n + i] - b[j * n + i - d]).abs());
        }
    }
    assert!(worst <= 1e-5, "最大の差 {worst:e}");
    // 原点にそろえていない範囲（端数のある位置）でも同じ
    let (_, a) = run(&p, [-1.93, 2.07, -2.0, 2.0], n, n, 0.0);
    let (_, b) = run(&p, [-1.93 + d as f64 * dx, 2.07 + d as f64 * dx, -2.0, 2.0], n, n, 0.0);
    let mut worst = 0.0f32;
    for j in 0..n {
        for i in d..n {
            worst = worst.max((a[j * n + i] - b[j * n + i - d]).abs());
        }
    }
    assert!(worst <= 1e-5, "端数のある位置で 最大の差 {worst:e}");
}

#[test]
fn zero_field_keeps_the_noise() {
    // 渦の中心（場が 0）の画素: NaN にならず、その画素の雑音のまま。512² の [-2, 2]² では原点は画素の角なので、中心が原点になる奇数の画素数にする
    let n = 513;
    let (_, img) = run(&vortex(), [-2.0, 2.0, -2.0, 2.0], n, n, 0.0);
    assert!(img.iter().all(|v| v.is_finite()));
    let c = n / 2;
    // 画素の中心が原点のとき、中心は平面の格子の升の角に乗るので、どちらの升になるかは丸めで決まる（4 つのどれか）
    let v = img[c * n + c];
    assert!([(-1, -1), (-1, 0), (0, -1), (0, 0)].iter().any(|&(i, j)| v == lic::lattice_noise(i, j)), "{v}");
    // 定数 0 の場は全部が雑音のまま
    let zero = field(["0", "0"], "z");
    let (_, img) = run(&zero, [0.0, 1.0, 0.0, 1.0], 16, 16, 0.0);
    for j in 0..16 {
        for i in 0..16 {
            assert_eq!(img[j * 16 + i], lic::lattice_noise(i as i64, j as i64));
        }
    }
}

#[test]
fn noise_is_white() {
    // 雑音は [0, 1) で平均 1/2、となりどうしの相関がほぼ 0
    let v: Vec<f64> = (0..65536).map(|k| lic::lattice_noise(k % 256 - 128, k / 256 - 128) as f64).collect();
    assert!(v.iter().all(|x| (0.0..1.0).contains(x)));
    let m = v.iter().sum::<f64>() / v.len() as f64;
    assert!((m - 0.5).abs() < 0.01, "{m}");
    let c = corr(&v[..65535], &v[1..]);
    assert!(c.abs() < 0.02, "{c}");
}

/// 時間の条件はリリースの組み立てで（CI のデバッグの組み立てでは遅い）
#[test]
#[cfg_attr(debug_assertions, ignore)]
#[cfg_attr(not(feature = "timing"), ignore = "時間を測るテスト。区切りで cargo test --release --features timing")]
fn lic_time() {
    let p = field(["y", "-sin(x)-0.2*y"], "z");
    let rect = [-2.0 * PI, 2.0 * PI, -3.0, 3.0];
    let _ = run(&p, rect, 512, 512, 0.0);
    // 機械の揺れを除くため、3 回の最短
    let ms = (0..3)
        .map(|_| {
            let start = Instant::now();
            let _ = run(&p, rect, 512, 512, 0.0);
            start.elapsed().as_secs_f64() * 1e3
        })
        .fold(f64::INFINITY, f64::min);
    // 計画は 200 ms。この機械では最短 170 ms 前後だが、揺れて 200 ms を超えることがあるので、上限は 300 ms（計画 4 の 0 章）
    assert!(ms < 300.0, "{ms:.1} ms");
}

// ---- 判断に使う絵 ----

fn out_dir() -> std::path::PathBuf {
    let d = std::env::var("LIC_OUT").map(Into::into).unwrap_or_else(|_| std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("target/lic-preview"));
    std::fs::create_dir_all(&d).unwrap();
    d
}

/// 24 ビットの BMP（行 0 が下。画素は [r, g, b] の 0〜1）
fn write_bmp(name: &str, w: usize, h: usize, px: &[[f32; 3]]) {
    let row = (w * 3 + 3) / 4 * 4;
    let size = 54 + row * h;
    let mut b = Vec::with_capacity(size);
    b.extend_from_slice(b"BM");
    b.extend_from_slice(&(size as u32).to_le_bytes());
    b.extend_from_slice(&0u32.to_le_bytes());
    b.extend_from_slice(&54u32.to_le_bytes());
    b.extend_from_slice(&40u32.to_le_bytes());
    b.extend_from_slice(&(w as i32).to_le_bytes());
    b.extend_from_slice(&(h as i32).to_le_bytes());
    b.extend_from_slice(&1u16.to_le_bytes());
    b.extend_from_slice(&24u16.to_le_bytes());
    b.extend_from_slice(&[0u8; 24]);
    let to = |v: f32| (v.clamp(0.0, 1.0) * 255.0).round() as u8;
    for j in 0..h {
        for i in 0..w {
            let [r, g, bl] = px[j * w + i];
            b.extend_from_slice(&[to(bl), to(g), to(r)]);
        }
        b.resize(b.len() + row - w * 3, 0);
    }
    let path = out_dir().join(name);
    std::fs::write(&path, b).unwrap();
    eprintln!("{}", path.display());
}

/// LIC の濃さを、平均 ± 2.5σ が黒〜白になるように広げる（平均すると色の幅が狭くなるため。画面でも B3 で同じことをする）
fn stretch(img: &[f32]) -> Vec<[f32; 3]> {
    let n = img.len() as f64;
    let m = img.iter().map(|&v| v as f64).sum::<f64>() / n;
    let s = (img.iter().map(|&v| (v as f64 - m).powi(2)).sum::<f64>() / n).sqrt();
    img.iter()
        .map(|&v| {
            let g = (0.5 + (v as f64 - m) / (5.0 * s)) as f32;
            [g, g, g]
        })
        .collect()
}

#[test]
#[ignore]
fn lic_pictures() {
    let cases: [(&str, [&str; 2], &str, f64, [f64; 4], usize, usize); 5] = [
        ("lic-vortex.bmp", ["-y", "x"], "z", 0.0, [-2.0, 2.0, -2.0, 2.0], 512, 512),
        // 横長の範囲なので、画素が正方形になる高さ（512 · 6 / 4π ≈ 245）
        ("lic-pendulum.bmp", ["y", "-sin(x)-0.2*y"], "z", 0.0, [-2.0 * PI, 2.0 * PI, -3.0, 3.0], 512, 245),
        // 計画どおりの断面。ただし z = 27 では (10(y − x), x − y) = (y − x)(10, −1) で、どこも同じ向き（y = x の上で 0）なので、流れの絵として見るものが無い
        ("lic-lorenz-z27.bmp", ["10*(y-x)", "x*(28-z)-y"], "z", 27.0, [-25.0, 25.0, -25.0, 25.0], 512, 512),
        // その代わりに、極限周期のある場（ファン・デル・ポール μ = 1）
        ("lic-vanderpol.bmp", ["y", "(1-x^2)*y-x"], "z", 0.0, [-4.0, 4.0, -4.0, 4.0], 512, 512),
        ("lic-double-gyre.bmp", ["-pi*0.1*sin(pi*x)*cos(pi*y)", "pi*0.1*cos(pi*x)*sin(pi*y)"], "t", 0.0, [0.0, 2.0, 0.0, 1.0], 512, 256),
    ];
    for (name, srcs, third, slice, rect, w, h) in cases {
        let start = Instant::now();
        let (_, img) = run(&field(srcs, third), rect, w, h, slice);
        eprintln!("{name}: {:.0} ms", start.elapsed().as_secs_f64() * 1e3);
        write_bmp(name, w, h, &stretch(&img));
    }
}

// ---- FTLE の試作（B1 の前なので、固定刻みの RK4。絵の判断だけに使う。B4 で B1 の解法に置き換える）----

const A: f64 = 0.1;
const EPS: f64 = 0.25;
const OMEGA: f64 = 2.0 * PI / 10.0;

/// ダブルジャイア
fn gyre(x: f64, y: f64, t: f64) -> (f64, f64) {
    let s = EPS * (OMEGA * t).sin();
    let phi = s * x * x + (1.0 - 2.0 * s) * x;
    let dphi = 2.0 * s * x + 1.0 - 2.0 * s;
    (-PI * A * (PI * phi).sin() * (PI * y).cos(), PI * A * (PI * phi).cos() * (PI * y).sin() * dphi)
}

/// (x, y) を場 `v` で t0 から t0 + T まで流した先（RK4・刻み h）
fn flow(v: &dyn Fn(f64, f64, f64) -> (f64, f64), mut x: f64, mut y: f64, t0: f64, big_t: f64, h: f64) -> (f64, f64) {
    let n = (big_t.abs() / h).ceil() as usize;
    let h = big_t / n as f64;
    let mut t = t0;
    for _ in 0..n {
        let k1 = v(x, y, t);
        let k2 = v(x + 0.5 * h * k1.0, y + 0.5 * h * k1.1, t + 0.5 * h);
        let k3 = v(x + 0.5 * h * k2.0, y + 0.5 * h * k2.1, t + 0.5 * h);
        let k4 = v(x + h * k3.0, y + h * k3.1, t + h);
        x += h / 6.0 * (k1.0 + 2.0 * k2.0 + 2.0 * k3.0 + k4.0);
        y += h / 6.0 * (k1.1 + 2.0 * k2.1 + 2.0 * k3.1 + k4.1);
        t += h;
    }
    (x, y)
}

/// 画素ごとの FTLE（画素の中心の (w + 2)(h + 2) 点を流し、となりとの中心差分で流れの写像の微分を作る）
fn ftle(v: &dyn Fn(f64, f64, f64) -> (f64, f64), rect: [f64; 4], w: usize, h: usize, big_t: f64) -> Vec<f64> {
    let (dx, dy) = ((rect[1] - rect[0]) / w as f64, (rect[3] - rect[2]) / h as f64);
    let (nx, ny) = (w + 2, h + 2);
    let mut end = vec![(0.0, 0.0); nx * ny];
    for j in 0..ny {
        for i in 0..nx {
            let x = rect[0] + (i as f64 - 0.5) * dx;
            let y = rect[2] + (j as f64 - 0.5) * dy;
            end[j * nx + i] = flow(v, x, y, 0.0, big_t, 0.04);
        }
    }
    let mut out = Vec::with_capacity(w * h);
    for j in 1..=h {
        for i in 1..=w {
            let (r, l, u, d) = (end[j * nx + i + 1], end[j * nx + i - 1], end[(j + 1) * nx + i], end[(j - 1) * nx + i]);
            let (a, b) = ((r.0 - l.0) / (2.0 * dx), (u.0 - d.0) / (2.0 * dy));
            let (c, e) = ((r.1 - l.1) / (2.0 * dx), (u.1 - d.1) / (2.0 * dy));
            // コーシー・グリーンのテンソル DΦᵀDΦ の最大の固有値
            let (p, q, s) = (a * a + c * c, a * b + c * e, b * b + e * e);
            let lam = 0.5 * (p + s) + (0.25 * (p - s) * (p - s) + q * q).sqrt();
            out.push(lam.ln() / (2.0 * big_t.abs()));
        }
    }
    out
}

/// 値の q の割合が入る所
fn quantile(v: &[f64], q: f64) -> f64 {
    let mut s: Vec<f64> = v.iter().copied().filter(|x| x.is_finite()).collect();
    s.sort_by(|a, b| a.partial_cmp(b).unwrap());
    s[((s.len() - 1) as f64 * q) as usize]
}

/// 濃さ 0〜1: 真ん中の値より下は 0、値の 99 % が入る所で 1。間は 2 乗（分かれる線の尾根だけが濃く出る）
fn ridge(v: &[f64]) -> Vec<f32> {
    let (lo, hi) = (quantile(v, 0.5), quantile(v, 0.99));
    v.iter().map(|&x| (((x - lo) / (hi - lo)).clamp(0.0, 1.0) as f32).powi(2)).collect()
}

#[test]
fn ftle_known_values() {
    // 試作の FTLE の式の確かめ（1.2 と同じ正解）: 鞍点 (x, −y) は 1、ずれ (y, 0) は ½ ln σ²/T（σ² = (2 + T² + T√(T² + 4))/2）、回転 (−y, x) は 0
    let rect = [-1.0, 1.0, -1.0, 1.0];
    let t = 2.0;
    let mid = |v: &[f64]| v[4 * 8 + 4];
    let saddle = ftle(&|x, y, _| (x, -y), rect, 8, 8, t);
    assert!((mid(&saddle) - 1.0).abs() < 1e-6, "{}", mid(&saddle));
    let shear = ftle(&|_, y, _| (y, 0.0), rect, 8, 8, t);
    let s2: f64 = (2.0 + t * t + t * (t * t + 4.0f64).sqrt()) / 2.0;
    assert!((mid(&shear) - s2.ln() / (2.0 * t)).abs() < 1e-6, "{}", mid(&shear));
    let rot = ftle(&|x, y, _| (-y, x), rect, 8, 8, t);
    assert!(mid(&rot).abs() < 1e-6, "{}", mid(&rot));
    // 後ろ向きでも、鞍点は 1（向きを逆にすると x と y が入れ替わるだけ）
    let back = ftle(&|x, y, _| (x, -y), rect, 8, 8, -t);
    assert!((mid(&back) - 1.0).abs() < 1e-6, "{}", mid(&back));
}

#[test]
#[ignore]
fn ftle_picture() {
    // ダブルジャイア（A = 0.1・ε = 0.25・ω = 2π/10・T = 15）。前向きを赤、後ろ向きを青
    let (w, h) = (512, 256);
    let rect = [0.0, 2.0, 0.0, 1.0];
    let start = Instant::now();
    let fwd = ftle(&gyre, rect, w, h, 15.0);
    let bwd = ftle(&gyre, rect, w, h, -15.0);
    eprintln!("FTLE {w}×{h}・前後: {:.0} ms", start.elapsed().as_secs_f64() * 1e3);
    let (f, b) = (ridge(&fwd), ridge(&bwd));
    let px: Vec<[f32; 3]> = f.iter().zip(&b).map(|(&f, &b)| [1.0 - b, (1.0 - f - b).max(0.0), 1.0 - f]).collect();
    write_bmp("ftle-double-gyre.bmp", w, h, &px);
    // 前向きだけ・後ろ向きだけも
    let red: Vec<[f32; 3]> = f.iter().map(|&a| [1.0, 1.0 - a, 1.0 - a]).collect();
    let blue: Vec<[f32; 3]> = b.iter().map(|&a| [1.0 - a, 1.0 - a, 1.0]).collect();
    write_bmp("ftle-double-gyre-forward.bmp", w, h, &red);
    write_bmp("ftle-double-gyre-backward.bmp", w, h, &blue);
}
