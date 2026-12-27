//! 値の塗りを画素ごとに（文書 10 の SL4。道 1）。
//!
//! 3 変数の関数・4 次元の `w = f(x, y, z)` の値・陰関数の F の値（3 重積分の図も）の 2D の値の塗りは、式が GLSL に移せれば、
//! メッシュに加えて画素ごとに塗る GLSL（`gpu2d_glsl`。先頭に `#define G_VALUE 1`、`gpu2d_info` の 4 つ目が 1）を返す。
//! 断面の位置 c は uniform の `uPos` で渡すので、GLSL・1 次式は c・投影と切り口によらない（位置を動かしても作り直さない）。
//! 3 重積分の図 `cases(f, 領域)` は、値 f と領域の不等式に分ける（不等式の数 = 条件の数）。
//! 画素の色が Rust の値と合うことは `tools/gpu-sl4`（`npm run test:gpu`）で確かめる。

use graph_core::{definitions, equation, flat_position, hidden_style, home_box, plot, MeshResult};

const DOM: [f64; 6] = [-3.0, 3.0, -3.0, 3.0, -3.0, 3.0];
const DENSITY: &str = "1-(x^2+y^2+z^2)/4";
/// `\iiint_{x^2+y^2+z^2\le 4}\left(1-\frac{x^2+y^2+z^2}{4}\right)dV` の図の行（scalar_slices.rs と同じ）
const TRIPLE: &str = "@cases((1-((x^(2)+y^(2)+z^(2))/(4))), x^(2)+y^(2)+z^(2)<=4) =0";
const GYROID: &str = "sin(x) cos(y) + sin(y) cos(z) + sin(z) cos(x) = 0";
/// 見せ方 5（陰関数の F の値）
const F_VALUE: [f64; 8] = [5.0, 4.0, f64::NAN, f64::NAN, f64::NAN, f64::NAN, f64::NAN, f64::NAN];

#[derive(Clone)]
struct Opt {
    dims: u32,
    flat: bool,
    slice: bool,
    pos: f64,
    hidden: Vec<f64>,
    /// パラメータの名前（カンマ区切り）と値（実部・虚部の組）
    params: (&'static str, Vec<f64>),
    rotation: Option<(usize, f64)>,
}

fn opt() -> Opt {
    Opt { dims: 3, flat: true, slice: true, pos: 0.0, hidden: vec![], params: ("", vec![]), rotation: None }
}

fn run(src: &str, o: &Opt) -> MeshResult {
    definitions("");
    let n = o.dims as usize;
    let rd = equation::rot_dims(n);
    let mut rotation = vec![0.0; rd * (rd - 1) / 2];
    if let Some((k, a)) = o.rotation {
        rotation[k] = a;
    }
    if !o.hidden.is_empty() {
        hidden_style(o.hidden.clone());
    }
    home_box(&DOM);
    flat_position(o.pos);
    plot(
        src,
        &DOM,
        150,
        80,
        "",
        &[],
        o.params.0,
        &o.params.1,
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
    .unwrap_or_else(|_| panic!("{src}: 誤り"))
}

/// 値の塗りの GLSL が、位置・投影と切り口によらず同じで、値の塗りの印が付いている。[値の関数, 不等式の数] を確かめ、GLSL を返す
fn same_glsl(src: &str, base: &Opt, cuts: u32) -> String {
    let m0 = run(src, base);
    assert!(m0.value_paint(), "{src}: 値の塗りでない（{}）", m0.kind());
    let g0 = m0.gpu2d_glsl();
    assert!(g0.starts_with("#define G_VALUE 1\n"), "{src}: 値の塗りの GLSL でない: {}", &g0[..g0.len().min(200)]);
    assert!(g0.contains("uniform float uPos;"), "{src}");
    assert_eq!(m0.gpu2d_info(), vec![1, cuts, 0, 1], "{src}");
    assert!(m0.gpu_reason().is_empty(), "{src}: {}", m0.gpu_reason());
    for slice in [true, false] {
        for pos in [0.0, 1.0, 1.7, -2.5] {
            let m = run(src, &Opt { slice, pos, ..base.clone() });
            assert_eq!(m.gpu2d_glsl(), g0, "{src}: 切り口 {slice}・位置 {pos} で GLSL が変わった（作り直しになる）");
            assert_eq!(m.gpu2d_affine(), m0.gpu2d_affine(), "{src}: 1 次式が位置で変わった");
            assert_eq!(m.gpu2d_info(), m0.gpu2d_info());
            // メッシュ（裏の点・カーソルの下の値）は今までどおり、位置の値
            assert!(m.value_paint() && !m.indices().is_empty() || pos.abs() > 2.0, "{src}: メッシュが無い");
        }
    }
    g0
}

/// 密度・sin(x) cos(y) z（3 変数の関数）: 画素ごとに塗る式。GLSL は c によらない
#[test]
fn scalar_functions_get_a_value_layer() {
    let g = same_glsl(DENSITY, &opt(), 0);
    // 元の座標の式（回転・断面・パラメータを uniform）
    assert!(g.contains("uniform vec3 uPA[G_N];"), "{g}");
    same_glsl("sin(x) cos(y) z", &opt(), 0);
}

/// パラメータは uniform（スライダーを動かしても GLSL は同じ）
#[test]
fn parameters_are_uniforms() {
    let a = run("a x y z", &Opt { params: ("a", vec![1.0, 0.0]), ..opt() });
    let b = run("a x y z", &Opt { params: ("a", vec![2.5, 0.0]), ..opt() });
    assert_eq!(a.gpu2d_info(), vec![1, 0, 0, 1]);
    assert_eq!(a.gpu2d_glsl(), b.gpu2d_glsl());
    assert_eq!(a.gpu2d_params(), "a");
    assert_eq!((a.gpu2d_values(), b.gpu2d_values()), (vec![1.0], vec![2.5]));
}

/// 陰関数の F の値（見せ方 5）: ジャイロイドの F を値として塗る（曲線の GLSL ではない）
#[test]
fn gyroid_f_value() {
    let base = Opt { hidden: F_VALUE.to_vec(), ..opt() };
    same_glsl(GYROID, &base, 0);
    // 見せ方を付けなければ、今までどおり曲線（値の塗りの印は付かない）
    let m = run(GYROID, &opt());
    assert!(!m.value_paint());
    assert_eq!(m.gpu2d_info(), vec![1, 0, 0, 0]);
    assert!(!m.gpu2d_glsl().contains("G_VALUE"));
}

/// 3 重積分の図 `cases(f, x² + y² + z² ≤ 4)`: 値 f と、領域の不等式 1 本に分ける
#[test]
fn triple_integral_splits_value_and_region() {
    let base = Opt { hidden: F_VALUE.to_vec(), ..opt() };
    let g = same_glsl(TRIPLE, &base, 1);
    assert!(g.contains("#define G_CUTS 1\n"), "{g}");
    // 条件の数だけ不等式（0 ≤ x ≤ 1 は 2 本。3 つで 6 本）
    let m = run("@cases(x y z, 0<=x<=1, 0<=y<=x, 0<=z<=y) =0", &base);
    assert_eq!(m.gpu2d_info(), vec![1, 6, 0, 1]);
    // 場合が 2 つある式は、場合分けのまま（GLSL に移せないので画素ごとには塗らない。メッシュで塗る）
    let m = run("@cases(x y z, x<=0; 1) =0", &base);
    assert!(m.value_paint());
    assert!(m.gpu2d_glsl().is_empty());
    assert!(!m.gpu_reason().is_empty(), "移せない理由が出る");
}

/// 4 次元の w = f(x, y, z) の伝達関数・断面の塗り分けの 2D の値の塗り（式は表示中の座標。縦は uPos）
#[test]
fn hidden_field_value_layer() {
    for mode in [2.0, 3.0] {
        let hidden = vec![mode, 5.0, f64::NAN, f64::NAN, f64::NAN, f64::NAN, f64::NAN, f64::NAN, -5.0, 5.0];
        let g = same_glsl(&format!("w={DENSITY}"), &Opt { dims: 4, hidden, ..opt() }, 0);
        assert!(g.contains("p[2] = uPos;"), "{g}");
    }
}

/// GLSL に移せない式（besselJ）は、今までどおりメッシュだけ（理由が出る）
#[test]
fn unsupported_stays_mesh() {
    let m = run("besselJ(0, sqrt(x^2+y^2+z^2)) + 0 x y z", &opt());
    assert!(m.value_paint());
    assert!(m.gpu2d_glsl().is_empty() && m.gpu2d_info().is_empty());
    assert!(!m.gpu_reason().is_empty());
}

/// 回転: 元の座標の式と 1 次式（回転は 1 次式に入り、GLSL は同じ）
#[test]
fn rotation_goes_to_the_affine_map() {
    let a = run(DENSITY, &opt());
    let b = run(DENSITY, &Opt { rotation: Some((1, 0.7)), ..opt() });
    assert_eq!(a.gpu2d_glsl(), b.gpu2d_glsl());
    assert_ne!(a.gpu2d_affine(), b.gpu2d_affine());
}

/// 3D は値の格子。切り欠きの断面を画素ごとに塗るために、2D と同じ GLSL も返す。陰関数の F の値の格子には付けない
#[test]
fn faces_in_3d_use_the_same_formula() {
    let solid = Opt { flat: false, slice: false, ..opt() };
    let m = run(DENSITY, &solid);
    assert!(m.volume_n() > 0);
    assert_eq!(m.gpu2d_glsl(), run(DENSITY, &opt()).gpu2d_glsl());
    // GLSL に移せない式は、格子だけ
    let slow = run("besselJ(0, sqrt(x^2+y^2+z^2)) + 0 x y z", &solid);
    assert!(slow.volume_n() > 0 && slow.gpu2d_glsl().is_empty());
}
