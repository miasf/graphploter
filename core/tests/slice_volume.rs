//! ためた格子から切る（文書 10 の SL5。道 3）と、表示していない座標の速い道（SL5 の 5）。
//!
//! - `slice_volume(n, z0, z1)` を呼んだ次の 2D の plot は、値の塗り（3 変数の関数・`w = f` の値・陰関数の F の値・3 重積分の図）の代わりに、
//!   設定の箱を各軸 n 点に分けた格子の z0 ≤ z < z1 の層の値を返す（メッシュ・色の範囲・GLSL は作らない）。3 重積分の図は値と領域の G の 2 チャンネル
//! - 止めたときの差: 96³ の格子から（画面と同じ 3 重線形補間で）切り出した色と、正確な値の色の差が、箱の中の 99 % の画素で 2/255 以下
//!   （密度・重い積分の式。色は viridis の多項式 → 線形 → sRGB で、画面と同じ計算。等値線は数えない）。32³・64³ の差も出す（0 章に書く数）
//! - 隠れた座標の列（`gpu2d_hidden`・`gpu3d_hidden`）: 断面の値を σ′ にした 1 次式の定数項が、σ で作った定数項 + (σ′ − σ) m と同じ

use graph_core::{definitions, equation, flat_position, hidden_style, home_box, plot, slice_volume, MeshResult};

const DOM: [f64; 6] = [-3.0, 3.0, -3.0, 3.0, -3.0, 3.0];
const DENSITY: &str = "1-(x^2+y^2+z^2)/4";
/// 重い式（文書 10 の SL5 の完了の条件）: `\int_0^1 \cos(t(x^2+y^2+z^2))\,dt`
const HEAVY: &str = "@int(t,0,1)(cos(t*(x^2+y^2+z^2)))";
/// 3 重積分の図の行（scalar_slices.rs と同じ）
const TRIPLE: &str = "@cases((1-((x^(2)+y^(2)+z^(2))/(4))), x^(2)+y^(2)+z^(2)<=4) =0";

struct Opt {
    dims: u32,
    flat: bool,
    /// 2D の切り口（投影なら偽。値の塗りはどちらでも断面の値）
    cut: bool,
    pos: f64,
    hidden: Vec<f64>,
    slice: Vec<f64>,
    rotation: Option<(usize, f64)>,
    /// slice_volume の (n, z0, z1)
    volume: Option<(u32, u32, u32)>,
}

fn opt() -> Opt {
    Opt { dims: 3, flat: true, cut: false, pos: 0.0, hidden: vec![], slice: vec![], rotation: None, volume: None }
}

fn run(src: &str, o: &Opt) -> MeshResult {
    definitions("");
    let n = o.dims as usize;
    let rd = equation::rot_dims(n);
    let mut rotation = vec![0.0; rd * (rd - 1) / 2];
    if let Some((k, a)) = o.rotation {
        rotation[k] = a;
    }
    let mut slice = vec![0.0; n];
    for (k, v) in o.slice.iter().enumerate() {
        slice[k] = *v;
    }
    if !o.hidden.is_empty() {
        hidden_style(o.hidden.clone());
    }
    home_box(&DOM);
    flat_position(o.pos);
    if let Some((n, z0, z1)) = o.volume {
        slice_volume(n, z0, z1);
    }
    plot(
        src,
        &DOM,
        150,
        80,
        "",
        &[],
        "",
        &[],
        "",
        o.dims,
        &[0, 1, 2],
        &slice,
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
        o.cut,
        0,
    )
    .unwrap_or_else(|_| panic!("{src}: 誤り"))
}

/// 格子の 1 辺 n 点の i 番目の座標（箱 [−3, 3]）
fn at(i: usize, n: usize) -> f64 {
    DOM[0] + (DOM[1] - DOM[0]) * i as f64 / (n - 1) as f64
}

fn density(p: [f64; 3]) -> f64 {
    1.0 - (p[0] * p[0] + p[1] * p[1] + p[2] * p[2]) / 4.0
}

/// ∫₀¹ cos(t r²) dt = sin(r²) / r²
fn heavy(p: [f64; 3]) -> f64 {
    let r2 = p[0] * p[0] + p[1] * p[1] + p[2] * p[2];
    if r2 < 1e-12 {
        1.0
    } else {
        r2.sin() / r2
    }
}

/// 格子を作る（全部の層）
fn grid(src: &str, n: u32, o: Opt) -> (Vec<f32>, Vec<u32>) {
    let mut m = run(src, &Opt { volume: Some((n, 0, n)), ..o });
    let info = m.slice_volume_info();
    (m.take_slice_volume(), info)
}

/// 格子の点の値が式の値（f32）。メッシュ・色の範囲は作らない。頼みはその 1 回だけ効く
#[test]
fn grid_holds_function_values() {
    let n = 9u32;
    let mut m = run(DENSITY, &Opt { volume: Some((n, 0, n)), ..opt() });
    assert_eq!(m.slice_volume_info(), vec![n, 1, 0, n]);
    assert!(m.value_paint());
    assert!(m.positions().is_empty() && m.indices().is_empty(), "格子の頼みでメッシュを作った");
    assert!(m.value_range().is_empty(), "格子の頼みで色の範囲を計算した");
    assert!(m.gpu2d_glsl().is_empty(), "格子の頼みで GLSL を作った");
    let v = m.take_slice_volume();
    let nn = n as usize;
    assert_eq!(v.len(), nn * nn * nn);
    for z in 0..nn {
        for y in 0..nn {
            for x in 0..nn {
                let want = density([at(x, nn), at(y, nn), at(z, nn)]) as f32;
                let got = v[(z * nn + y) * nn + x];
                assert!((got - want).abs() <= 1e-6, "({x}, {y}, {z}): {got}（正解 {want}）");
            }
        }
    }
    assert!(m.take_slice_volume().is_empty(), "2 回目は空");
    // 次の plot はふつうの値の塗り（頼みが残らない）
    let m = run(DENSITY, &opt());
    assert!(m.slice_volume_info().is_empty());
    assert!(!m.positions().is_empty());
    assert_eq!(m.value_range().len(), 2);
}

/// 格子は断面の位置によらない（位置は鍵に入らない）。値の塗りでない式は何も返さない。3D では効かない
#[test]
fn grid_ignores_position_and_other_plots() {
    let a = grid(DENSITY, 8, opt()).0;
    for o in [Opt { pos: 1.7, ..opt() }, Opt { cut: true, pos: -0.4, ..opt() }] {
        let b = grid(DENSITY, 8, o).0;
        assert!(a.iter().zip(&b).all(|(x, y)| x.to_bits() == y.to_bits()), "位置・切り口で格子が変わった");
    }
    let (v, info) = grid("x^2+y^2=1", 8, opt());
    assert!(v.is_empty() && info.is_empty(), "値の塗りでない式で格子を返した");
    let (v, info) = grid(DENSITY, 8, Opt { flat: false, ..opt() });
    assert!(v.is_empty() && info.is_empty(), "3D で格子を返した");
}

/// 3 重積分の図: チャンネル 0 は値（領域の外でも）、1 は G = r² − 4（G ≤ 0 が中身）。層を分けて作ってつなぐと、1 回で作ったものとビットまで同じ
#[test]
fn triple_integral_two_channels_and_slabs() {
    let hidden = vec![5.0, 4.0, f64::NAN, f64::NAN, f64::NAN, f64::NAN, f64::NAN, f64::NAN];
    let n = 10u32;
    let nn = n as usize;
    let (full, info) = grid(TRIPLE, n, Opt { hidden: hidden.clone(), ..opt() });
    assert_eq!(info, vec![n, 2, 0, n]);
    assert_eq!(full.len(), nn * nn * nn * 2);
    for z in 0..nn {
        for y in 0..nn {
            for x in 0..nn {
                let p = [at(x, nn), at(y, nn), at(z, nn)];
                let k = ((z * nn + y) * nn + x) * 2;
                let r2 = p[0] * p[0] + p[1] * p[1] + p[2] * p[2];
                assert!((full[k] - density(p) as f32).abs() <= 1e-6, "値 {p:?}");
                assert!((full[k + 1] - (r2 - 4.0) as f32).abs() <= 1e-5, "G {p:?}: {}", full[k + 1]);
            }
        }
    }
    let mut joined = Vec::new();
    for (z0, z1) in [(0, 3), (3, 7), (7, 10)] {
        let mut m = run(TRIPLE, &Opt { hidden: hidden.clone(), volume: Some((n, z0, z1)), ..opt() });
        assert_eq!(m.slice_volume_info(), vec![n, 2, z0, z1]);
        joined.extend(m.take_slice_volume());
    }
    assert_eq!(joined.len(), full.len());
    assert!(joined.iter().zip(&full).all(|(a, b)| a.to_bits() == b.to_bits()), "分けて作った層が 1 回で作ったものと違う");
}

/// 96³ の格子の大きさ（文書 10 の SL5 の完了の条件: 1 チャンネルで 3.5 MB、2 チャンネルで 7 MB）
#[test]
fn grid_size_96() {
    let (v, info) = grid(DENSITY, 96, opt());
    assert_eq!(info, vec![96, 1, 0, 96]);
    let mb = (v.len() * 4) as f64 / (1024.0 * 1024.0);
    assert!((mb - 3.375).abs() < 0.01, "{mb} MB");
    let hidden = vec![5.0, 4.0, f64::NAN, f64::NAN, f64::NAN, f64::NAN, f64::NAN, f64::NAN];
    let (v, _) = grid(TRIPLE, 96, Opt { hidden, ..opt() });
    let mb = (v.len() * 4) as f64 / (1024.0 * 1024.0);
    assert!((mb - 6.75).abs() < 0.01, "{mb} MB");
}

// ---- 止めたときの差（画面のシェーダーと同じ計算） ----

/// sliceVolumeMaterial.ts の vTri（定義されない点を除いて重みを正規化する 3 重線形補間）の値
fn tri(lo: [f32; 4], hi: [f32; 4], f: [f64; 3]) -> Option<f64> {
    let wxy = [(1.0 - f[0]) * (1.0 - f[1]), f[0] * (1.0 - f[1]), (1.0 - f[0]) * f[1], f[0] * f[1]];
    let (mut w, mut s) = (0.0, 0.0);
    for k in 0..4 {
        if lo[k].abs() < 1e30 {
            w += wxy[k] * (1.0 - f[2]);
            s += wxy[k] * (1.0 - f[2]) * lo[k] as f64;
        }
        if hi[k].abs() < 1e30 {
            w += wxy[k] * f[2];
            s += wxy[k] * f[2] * hi[k] as f64;
        }
    }
    (w >= 0.5).then(|| s / w)
}

/// 格子（箱 DOM、1 辺 n 点、1 チャンネル）を点 p で読む（シェーダーと同じ。箱の外は None）
fn sample(v: &[f32], n: usize, p: [f64; 3]) -> Option<f64> {
    let mut i0 = [0usize; 3];
    let mut f = [0.0; 3];
    for a in 0..3 {
        let u = (p[a] - DOM[2 * a]) / (DOM[2 * a + 1] - DOM[2 * a]);
        if !(0.0..=1.0).contains(&u) {
            return None;
        }
        let g = u * (n - 1) as f64;
        let i = (g.floor() as usize).min(n - 2);
        i0[a] = i;
        f[a] = g - i as f64;
    }
    let c = |x: usize, y: usize, z: usize| v[((i0[2] + z) * n + i0[1] + y) * n + i0[0] + x];
    tri([c(0, 0, 0), c(1, 0, 0), c(0, 1, 0), c(1, 1, 0)], [c(0, 0, 1), c(1, 0, 1), c(0, 1, 1), c(1, 1, 1)], f)
}

/// valueColor.ts の viridis（多項式 → 0〜1 に切る → 2.2 乗で線形）→ three.js の出力（線形 → sRGB）。0〜255 の数
fn color(v: f64, range: [f64; 2]) -> [f64; 3] {
    let span = range[1] - range[0];
    let t = if span > 0.0 { ((v - range[0]) / span).clamp(0.0, 1.0) } else { 0.5 };
    const C: [[f64; 3]; 7] = [
        [0.2777273272234177, 0.005407344544966578, 0.3340998053353061],
        [0.1050930431085774, 1.404613529898575, 1.384590162594685],
        [-0.3308618287255563, 0.214847559468213, 0.09509516302823659],
        [-4.634230498983486, -5.799100973351585, -19.33244095627987],
        [6.228269936347081, 14.17993336680509, 56.69055260068105],
        [4.776384997670288, -13.74514537774601, -65.35303263337234],
        [-5.435455855934631, 4.645852612178535, 26.3124352495832],
    ];
    let mut out = [0.0; 3];
    for (k, o) in out.iter_mut().enumerate() {
        let mut s = C[6][k];
        for j in (0..6).rev() {
            s = C[j][k] + t * s;
        }
        let lin = s.clamp(0.0, 1.0).powf(2.2);
        let srgb = if lin <= 0.0031308 { lin * 12.92 } else { 1.055 * lin.powf(1.0 / 2.4) - 0.055 };
        *o = srgb * 255.0;
    }
    out
}

/// 格子の絵と正確な絵の色の差（0〜255 の最大の成分）が 2 以下の画素の割合と、差の最大。
/// 画素は箱の横・奥の長方形を w × w に分けた点の中心、断面の位置は格子の点に乗らない 4 つ
fn agreement(v: &[f32], n: usize, f: fn([f64; 3]) -> f64, range: [f64; 2], w: usize) -> (f64, f64) {
    let (mut good, mut total, mut worst) = (0usize, 0usize, 0.0f64);
    for c in [0.0, 0.37, -1.23, 2.51] {
        for j in 0..w {
            for i in 0..w {
                let p = [DOM[0] + (DOM[1] - DOM[0]) * (i as f64 + 0.5) / w as f64, DOM[2] + (DOM[3] - DOM[2]) * (j as f64 + 0.5) / w as f64, c];
                let Some(g) = sample(v, n, p) else { continue };
                let (a, b) = (color(g, range), color(f(p), range));
                let d = (0..3).map(|k| (a[k] - b[k]).abs()).fold(0.0, f64::max);
                worst = worst.max(d);
                total += 1;
                if d <= 2.0 {
                    good += 1;
                }
            }
        }
    }
    (good as f64 / total as f64, worst)
}

/// 止めたときの差（文書 10 の SL5 の完了の条件）: 96³ の格子の絵と正確な絵の色の差が、箱の中の 99 % の画素で 2/255 以下。
/// 色の範囲は正確な 1 枚の範囲（計算エンジンが設定の箱で決めたもの）。32³・64³ の差も出す（`--nocapture` で見る）
#[test]
fn grid_colors_match_exact_picture() {
    for (src, f) in [(DENSITY, density as fn([f64; 3]) -> f64), (HEAVY, heavy as fn([f64; 3]) -> f64)] {
        let r = run(src, &opt()).value_range();
        assert_eq!(r.len(), 2, "{src}: 色の範囲");
        let range = [r[0], r[1]];
        for n in [32u32, 64, 96] {
            let (v, info) = grid(src, n, opt());
            assert_eq!(info, vec![n, 1, 0, n], "{src}");
            let (frac, worst) = agreement(&v, n as usize, f, range, 300);
            println!("{src}: {n}³ の格子: 色の差が 2/255 以下の画素 {:.2} %、差の最大 {worst:.2}/255（色の範囲 {range:?}）", frac * 100.0);
            if n == 96 {
                assert!(frac >= 0.99, "{src}: 96³ で 2/255 以下の画素が {:.2} %", frac * 100.0);
            }
        }
    }
}

// ---- 表示していない座標の速い道（SL5 の 5） ----

/// 列 hidden（座標ごとに [j, σ_j, m_j0, …]）で、断面の値を slice にしたときの定数項の足し分
fn offsets(hidden: &[f64], slice: &[f64], dims: usize) -> Vec<f64> {
    let mut out = vec![0.0; dims];
    for c in hidden.chunks_exact(dims + 2) {
        let j = c[0] as usize;
        let d = slice[j] - c[1];
        for k in 0..dims {
            out[k] += d * c[2 + k];
        }
    }
    out
}

/// 4 次元の陰関数の 2D の切り口・3D の光線: w を σ′ にした 1 次式 = w = σ で作った 1 次式の定数項 + (σ′ − σ) m（回転があっても）。
/// 列は w だけ（表示中の座標は入らない）
#[test]
fn hidden_columns_shift_the_affine_constant() {
    let src = "x^2+y^2+z^2+w^2=4";
    // 回転なし・x と w の平面の回転（rot_dims(4) の組の 3 つ目が (0, 3)）・y と w
    for rotation in [None, Some((2usize, 0.4)), Some((4usize, -0.7))] {
        for flat in [true, false] {
            let o = |w: f64| Opt { dims: 4, flat, cut: flat, slice: vec![0.0, 0.0, 0.0, w], rotation, ..opt() };
            let a = run(src, &o(0.3));
            let (affine, hidden) = if flat { (a.gpu2d_affine(), a.gpu2d_hidden()) } else { (a.gpu3d_affine(), a.gpu3d_hidden()) };
            assert_eq!(affine.len(), 16, "flat {flat}: 1 次式が無い");
            assert_eq!(hidden.len(), 6, "flat {flat}: 列は w の 1 つ（4 + 2 個）: {hidden:?}");
            assert_eq!(hidden[0], 3.0);
            assert_eq!(hidden[1], 0.3);
            for w in [-1.1, 0.0, 0.3, 1.7] {
                let b = run(src, &o(w));
                let want = if flat { b.gpu2d_affine() } else { b.gpu3d_affine() };
                let d = offsets(&hidden, &[0.0, 0.0, 0.0, w], 4);
                for k in 0..4 {
                    for c in 0..3 {
                        assert_eq!(affine[4 * k + c], want[4 * k + c], "A は断面の値によらない");
                    }
                    let got = affine[4 * k + 3] + d[k];
                    assert!((got - want[4 * k + 3]).abs() <= 1e-12, "flat {flat}・回転 {rotation:?}・w {w}: b_{k} {got}（正解 {}）", want[4 * k + 3]);
                }
            }
        }
    }
}
