//! 文書 3 の K0（`plan-math-notation.md` の N9）: ふつうのグラフの頂点を、表示範囲の中心からの相対座標で送る。
//!
//! - ふつうの表示範囲（中心が 0 に近い）では基準点 $\mathbf o = \mathbf 0$ で、頂点が今と 1 ビットも変わらない
//!   （[`normal_views_keep_bits`]: 2026-12-11 の本線 6aaa5d6 で作った指紋 `tests/data/k0_bits.txt` と比べる）

use graph_core::{definitions, plot, MeshResult};

/// 2 つのメッシュを比べるので、時間で描き方を変えない。描けない式は Err（ネイティブでは JsError を作ると panic するので、受け止める）
fn draw(src: &str, defs: &str, flat: bool, domain: &[f64; 6]) -> Result<MeshResult, String> {
    std::panic::catch_unwind(|| draw_raw(src, defs, flat, domain)).map_err(|_| format!("{src} が描けない"))
}

fn draw_raw(src: &str, defs: &str, flat: bool, domain: &[f64; 6]) -> MeshResult {
    graph_core::mesh::set_fixed_timing(true);
    definitions(defs);
    plot(
        src,
        domain,
        40,
        24,
        "t",
        &[0.0, 5.0],
        "",
        &[],
        "",
        3,
        &[0, 1, 2],
        &[0.0; 3],
        &[f64::NAN; 6],
        "",
        &[],
        16,
        &[0.0; 10],
        &[0.0; 5],
        0.0,
        0,
        false,
        flat,
        1,
        false,
        0,
    )
    .unwrap_or_else(|_| panic!("{src} が描けない"))
}

/// 結果の配列。座標（画面の横・奥・縦の 3 つずつ）の配列と、そうでない配列に分ける
struct Arrays {
    /// 3 つずつの座標の配列（基準点を引いて送るもの）
    coords: Vec<(&'static str, Vec<f32>)>,
    /// 座標でない配列（法線・三角形の番号・色の値など。基準点によらない）
    other: Vec<(&'static str, Vec<f32>)>,
    /// f64 の配列（注目する点・画像の範囲・GPU の 1 次式など）
    wide: Vec<(&'static str, Vec<f64>)>,
}

fn arrays(mut m: MeshResult) -> Arrays {
    let indices: Vec<f32> = m.indices().iter().map(|&i| f32::from_bits(i)).collect();
    let coords = vec![
        ("positions", m.take_positions()),
        ("lod_positions", m.take_lod_positions()),
        ("outline", m.take_outline()),
        ("outline_dashed", m.take_outline_dashed()),
        ("extra", m.take_extra()),
        ("target", m.take_target()),
        ("outline_target", m.take_outline_target()),
        ("extra_target", m.take_extra_target()),
        ("holes", m.take_holes()),
        ("holes_target", m.take_holes_target()),
        ("marks", m.take_marks()),
        ("marks_target", m.take_marks_target()),
        ("limit_point", m.take_limit_point()),
        ("limit_source", m.take_limit_source()),
        ("geodesic", m.take_geodesic()),
    ];
    let other = vec![
        ("indices", indices),
        ("normals", m.take_normals()),
        ("grid_coords", m.take_grid_coords()),
        ("complex", m.take_complex_values()),
        ("outline_values", m.take_outline_values()),
        ("fractal_raster", m.take_fractal_raster()),
        ("raster", m.take_raster()),
    ];
    let wide = vec![
        ("transform", m.transform()),
        ("gpu2d_affine", m.gpu2d_affine()),
        ("gpu3d_affine", m.gpu3d_affine()),
        ("raster_info", m.raster_info()),
        ("fractal_raster_info", m.fractal_raster_info()),
    ];
    Arrays { coords, other, wide }
}

/// 色々な種類の図形（3D・2D）。(式, ほかの行, 2D か)
const CORPUS: &[(&str, &str, bool)] = &[
    ("z = x^2 + y^2", "", false),
    ("z = x y", "", false),
    ("z = x^2/(x^2+y^2)", "", false),
    ("z = floor(x) + y", "", false),
    ("z = sqrt(x + i y)", "", false),
    ("x^2 + y^2 + z^2 = 4", "", false),
    ("x^2+y^2+z^2<=4", "", false),
    ("z ≥ 0, x^2 + y^2 + z^2 ≤ 4", "", false),
    ("x + y + z = 1", "", false),
    ("⦃(cos t, sin t, t)∣0 <= t <= 1⦄", "", false),
    ("⦃(u, v, u v)∣0 <= u <= 1, 0 <= v <= 1⦄", "", false),
    ("⦃(x,y,z)∣x^2+z^2<=1, 0<=-y<=x^3+z^3⦄", "", false),
    ("x'=-y, y'=x, x(0)=1, y(0)=0", "", false),
    ("y'+y=x, y(0)=1", "", false),
    ("(-y + z, x, 0)", "", false),
    ("@mlim((x,y),(0,0)) (x y)/(x^2+y^2)", "", false),
    ("z = ±x ± y", "", false),
    ("e^(i x) = y + i z", "", false),
    ("z = x^2 + y^2, z ≠ 0", "", false),
    ("x ≠ 0, x^2+y^2+z^2 ≤ 1", "", false),
    ("(x + i y)^2 - z = 0", "", false),
    ("z = sin(x)/x + y", "", false),
    ("y = x^2", "", true),
    ("y = tan(x)/x", "", true),
    ("y = sin(x)/x", "", true),
    ("y = 1/x", "", true),
    ("x^2 + y^2 = 1", "", true),
    ("x^2+y^2<=1", "", true),
    ("y=±sqrt(1-x^2)", "", true),
    ("x = cos(2y)", "", true),
    ("y'=y, y(0)=[0.5,1,2]", "", true),
    ("x'=y, y'=-sin(x)-0.5y", "", true),
    ("(-y, x)", "", true),
    ("@envelope((x-a)^2 + y^2 = 1, a)", "", true),
    ("@conformal(z^2)", "", true),
    ("@epicycles(e^(i t) + 0.2e^(5i t), 3, 1)", "", true),
    ("y = @fourier(x, 3, 2)", "", true),
    ("⦃(1/n,0)∣n∈ℕ⦄", "", true),
    ("@cl(⦃(x,sin(1/x))∣0<x<=1⦄)", "", true),
    ("@lim(x,0) abs(x)/x", "", true),
    ("@hline(0, 0.5)", "", true),
    ("@hpolygon(0, 0.5, 0.5 i)", "", true),
    ("@apollonius(3)", "", true),
    ("@ifs(f, g, h)", "f(x, y) = (x/2, y/2)\ng(x, y) = ((x + 1)/2, y/2)\nh(x, y) = ((x + 1/2)/2, (y + sqrt(3)/2)/2)", true),
    ("@escape(z_0, 100)", "z_(n+1) = z_(n)^2 - 1\nz_0 = x + i y", true),
    ("@hcircle(0.2, 0.5)", "", true),
    (r#"@lsystem("F", "F=F+F--F+F", 60^(°), 3)"#, "", true),
    ("z = x^2 + y^2", "", true),
    ("x^2+y^2+z^2=4", "", true),
    ("⦃(cos t, sin t)∣0<=t<=2 pi⦄", "", true),
    ("y = abs(x) + floor(x)", "", true),
    ("y < x^2, y > -1", "", true),
];

const NORMAL: [f64; 6] = [-3.0, 3.0, -3.0, 3.0, -3.0, 3.0];

/// 配列の並びの指紋（FNV-1a 64 ビット。ビットの並びをそのまま）
fn fnv(bytes: impl IntoIterator<Item = u8>, mut h: u64) -> u64 {
    for b in bytes {
        h ^= u64::from(b);
        h = h.wrapping_mul(0x100_0000_01b3);
    }
    h
}

/// 頂点の番号で引く配列（並びに意味がある）。ほかの座標の配列は、NaN で区切った線の集まり
fn indexed(name: &str) -> bool {
    matches!(name, "positions" | "lod_positions" | "target")
}

/// NaN で区切った線（3 つずつの点の列）を、線ごとにビットの並びで並べ替えた形。境目の線などは、作る順が
/// HashMap の順（プロセスごとに違う）で変わるので、並びによらない形で比べる
fn canonical_lines(v: &[f32]) -> Vec<u32> {
    let mut lines: Vec<Vec<u32>> = Vec::new();
    let mut cur: Vec<u32> = Vec::new();
    for p in v.chunks(3) {
        if p.iter().all(|x| x.is_nan()) {
            lines.push(std::mem::take(&mut cur));
        } else {
            cur.extend(p.iter().map(|x| x.to_bits()));
        }
    }
    lines.push(cur);
    lines.sort();
    lines.into_iter().flat_map(|mut l| {
        l.push(u32::MAX);
        l
    }).collect()
}

fn fingerprint(a: &Arrays) -> u64 {
    let mut h = 0xcbf2_9ce4_8422_2325u64;
    for (name, v) in a.coords.iter().chain(&a.other) {
        h = fnv(name.bytes(), h);
        h = fnv((v.len() as u64).to_le_bytes(), h);
        let bits: Vec<u32> = if a.coords.iter().any(|(n, _)| n == name) && !indexed(name) { canonical_lines(v) } else { v.iter().map(|x| x.to_bits()).collect() };
        h = fnv(bits.iter().flat_map(|x| x.to_le_bytes()), h);
    }
    for (name, v) in &a.wide {
        h = fnv(name.bytes(), h);
        h = fnv(v.iter().flat_map(|x| x.to_bits().to_le_bytes()), h);
    }
    h
}

/// 指紋を作った Windows（MSVC の数学関数）と Linux（glibc）とで、sin・cos・exp などの最後のビットが違う式。
/// CI（Linux）ではこの行を比べない（2026-12-11。K0 から公開の検査がここで落ちていた）
const OS_LIBM: &[&str] = &["@epicycles(e^(i t) + 0.2e^(5i t), 3, 1)", "@hpolygon(0, 0.5, 0.5 i)"];

fn golden_path() -> std::path::PathBuf {
    std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/data/k0_bits.txt")
}

/// 完了の条件: 中心が 0 の表示範囲では、頂点（とほかの配列）がビットまで今と同じ。
/// 指紋は K0 を入れる前の本線 6aaa5d6 で作った（`K0_BITS_WRITE=1` で書き直す。メッシュを変える変更をしたときだけ）
#[test]
fn normal_views_keep_bits() {
    let mut lines = Vec::new();
    for (src, defs, flat) in CORPUS {
        let h = match draw(src, defs, *flat, &NORMAL) {
            Ok(m) => format!("{:016x}", fingerprint(&arrays(m))),
            Err(_) => "ERR".to_string(),
        };
        lines.push(format!("{}\t{}\t{}", if *flat { "2D" } else { "3D" }, h, src));
    }
    let text = lines.join("\n") + "\n";
    if std::env::var("K0_BITS_WRITE").is_ok() {
        std::fs::write(golden_path(), &text).unwrap();
        return;
    }
    let want = std::fs::read_to_string(golden_path()).unwrap().replace("\r\n", "\n");
    let bad: Vec<String> = want.lines().zip(text.lines())
        .filter(|(a, b)| a != b && (cfg!(windows) || !OS_LIBM.iter().any(|s| a.ends_with(s))))
        .map(|(a, b)| format!("前: {a}\n今: {b}")).collect();
    assert!(bad.is_empty() && want.lines().count() == text.lines().count(), "ビットが変わった:\n{}", bad.join("\n"));
    // 跳びの端の ○●（文書 25 の FV20）を ⚙ で外した図は、入れる前の指紋のまま
    graph_core::view_settings("jumps=false");
    let off = draw("y = abs(x) + floor(x)", "", true, &NORMAL).unwrap_or_else(|_| panic!("描けない"));
    assert_eq!(format!("{:016x}", fingerprint(&arrays(off))), "ab0ef61c5f86cb23", "跳びの丸を外した図のビットが変わった");
}

// ---- 基準点の決まり ----

/// ふつうの表示範囲では基準点は 0 で、pos32 は `as f32` とビットまで同じ
#[test]
fn normal_views_have_zero_origin() {
    use graph_core::origin::{axis, choose, pos32, Scope};
    assert_eq!(choose(&NORMAL, false), [0.0; 3]);
    assert_eq!(choose(&[-2.5, 1.0, -1.25, 1.25, -2.0, 2.0], true), [0.0; 3]);
    // 中心が幅の 1000 倍まではずらさない（1000 倍を超えたら中心）
    assert_eq!(axis(999.5, 1000.5), 0.0);
    assert_eq!(axis(1000.0 - 0.5e-3, 1000.0 + 0.5e-3), 1000.0);
    assert_eq!(axis(-1e6 - 5e-4, -1e6 + 5e-4), -1e6);
    assert_eq!(axis(f64::NAN, 1.0), 0.0);
    assert_eq!(axis(1e6, 1e6), 0.0, "幅 0 はずらさない");
    // 2D 表示の縦（平面の高さ）はいつも 0
    assert_eq!(choose(&[1e6, 1e6 + 1e-3, -1.0, 1.0, 1e6, 1e6 + 1e-3], true), [1e6, 0.0, 0.0]);
    // 中心は 10^(⌈log₁₀ w⌉ + 1) の倍数に丸める（格子線の間隔の倍数にする）
    assert_eq!(axis(1234.5, 1234.75), 1230.0);
    // 幅は f64 で 1.00000000006e-4 と 10⁻⁴ を少し超えるので、q = 10⁻²
    assert_eq!(axis(-98765.4321 - 5e-5, -98765.4321 + 5e-5), -98765.43);
    let _o = Scope::enter([0.0; 3]);
    for v in [0.0, -0.0, 1.0, -3.25, 1e-40, 3.4e38, 1e39, f64::INFINITY, f64::NEG_INFINITY, 0.1, 1e6 + 1e-3, std::f64::consts::PI] {
        for k in 0..3 {
            assert_eq!(pos32(v, k).to_bits(), (v as f32).to_bits(), "{v}");
        }
    }
    assert!(pos32(f64::NAN, 0).is_nan());
}

// ---- 中心が大きく幅が小さい表示範囲（完了の条件） ----

/// 中心 (cx, cy, cz)・幅 w の箱
fn far_box(cx: f64, cy: f64, cz: f64, w: f64) -> [f64; 6] {
    [cx - w / 2.0, cx + w / 2.0, cy - w / 2.0, cy + w / 2.0, cz - w / 2.0, cz + w / 2.0]
}

/// 有限の頂点（基準点を足して f64 に戻したもの）
fn vertices(m: &MeshResult) -> Vec<[f64; 3]> {
    let o = m.origin();
    m.positions().chunks(3).filter(|p| p.iter().all(|v| v.is_finite())).map(|p| [0, 1, 2].map(|k| f64::from(p[k]) + o[k])).collect()
}

fn distinct(xs: impl Iterator<Item = f64>) -> usize {
    let mut v: Vec<u64> = xs.map(f64::to_bits).collect();
    v.sort_unstable();
    v.dedup();
    v.len()
}

/// 完了の条件: `y = (x - 1000000)^2`（2D・幅 10⁻³）の頂点の横の座標が全部違い、曲線の高さの誤差が幅の 10⁻⁴ 以下
#[test]
fn far_center_2d_curve() {
    let w = 1e-3;
    let m = draw("y = (x - 1000000)^2", "", true, &far_box(1e6, 0.0, 0.0, w)).unwrap();
    assert_eq!(m.origin(), [1e6, 0.0, 0.0]);
    let v = vertices(&m);
    assert!(v.len() >= 50, "頂点が {}", v.len());
    // 線分の両端で同じ点を 2 回持つので、違う横の座標の数は点の数の半分以上
    let xs = distinct(v.iter().map(|p| p[0]));
    let mut uniq: Vec<[u64; 2]> = v.iter().map(|p| [p[0].to_bits(), p[1].to_bits()]).collect();
    uniq.sort_unstable();
    uniq.dedup();
    assert_eq!(xs, uniq.len(), "横の座標が同じ頂点がある（つぶれた）");
    assert!(xs >= 50, "横の座標が {xs} 通り");
    let lo = v.iter().map(|p| p[0]).fold(f64::INFINITY, f64::min);
    let hi = v.iter().map(|p| p[0]).fold(f64::NEG_INFINITY, f64::max);
    assert!(hi - lo > 0.9 * w, "横に広がっていない: {lo}〜{hi}");
    let err = v.iter().map(|p| (p[1] - (p[0] - 1e6).powi(2)).abs()).fold(0.0, f64::max);
    eprintln!("2D: 頂点 {}・横の座標 {xs} 通り・高さの誤差 {:.2e} 幅", v.len(), err / w);
    assert!(err <= 1e-4 * w, "高さの誤差 {err}");
    // 中心が縦にも大きい（両方の座標をずらす）
    let m = draw("y = (x - 1000000)^2 + 1000000", "", true, &far_box(1e6, 1e6, 0.0, w)).unwrap();
    assert_eq!(m.origin(), [1e6, 1e6, 0.0]);
    let v = vertices(&m);
    assert!(distinct(v.iter().map(|p| p[0])) >= 50);
    let err = v.iter().map(|p| (p[1] - (p[0] - 1e6).powi(2) - 1e6).abs()).fold(0.0, f64::max);
    assert!(err <= 1e-4 * w, "高さの誤差 {err}");
}

/// 完了の条件: 3D の `z = (x - 10^6)^2 + y^2` も同じ
#[test]
fn far_center_3d_surface() {
    let w = 1e-3;
    let m = draw("z = (x - 10^6)^2 + y^2", "", false, &far_box(1e6, 0.0, 0.0, w)).unwrap();
    assert_eq!(m.origin(), [1e6, 0.0, 0.0]);
    let v = vertices(&m);
    assert!(v.len() >= 41 * 41, "頂点が {}", v.len());
    assert!(distinct(v.iter().map(|p| p[0])) >= 41, "横の座標が {} 通り", distinct(v.iter().map(|p| p[0])));
    let err = v.iter().map(|p| (p[2] - (p[0] - 1e6).powi(2) - p[1].powi(2)).abs()).fold(0.0, f64::max);
    eprintln!("3D: 頂点 {}・横の座標 {} 通り・高さの誤差 {:.2e} 幅", v.len(), distinct(v.iter().map(|p| p[0])), err / w);
    assert!(err <= 1e-4 * w, "高さの誤差 {err}");
    // 縦も遠い（3 つともずらす）
    let m = draw("z = (x - 10^6)^2 + (y + 10^6)^2 + 10^6", "", false, &far_box(1e6, -1e6, 1e6, w)).unwrap();
    assert_eq!(m.origin(), [1e6, -1e6, 1e6]);
    let v = vertices(&m);
    assert!(distinct(v.iter().map(|p| p[1])) >= 41);
    let err = v.iter().map(|p| (p[2] - (p[0] - 1e6).powi(2) - (p[1] + 1e6).powi(2) - 1e6).abs()).fold(0.0, f64::max);
    assert!(err <= 1e-4 * w, "高さの誤差 {err}");
}

/// GPU の描き方（画素ごと・光線）は式の座標を f32 で計算するので、基準点をずらした表示範囲ではメッシュに回し、⚙ に理由を出す
#[test]
fn far_center_skips_gpu() {
    let w = 1e-3;
    let near = draw("(x - 1)^2 + y^2 = 1", "", true, &NORMAL).unwrap();
    assert!(!near.gpu2d_glsl().is_empty(), "ふつうの表示範囲では画素ごとに描ける");
    let far = draw("(x - 1000000)^2 + y^2 = 10^(-8)", "", true, &far_box(1e6, 0.0, 0.0, w)).unwrap();
    assert!(far.gpu2d_glsl().is_empty());
    assert_eq!(far.gpu_reason(), graph_core::origin::GPU_REASON);
    assert!(vertices(&far).len() >= 20, "メッシュで描く");
    let near = draw("x^2 + y^2 + z^2 = 4", "", false, &NORMAL).unwrap();
    assert!(!near.gpu3d_glsl().is_empty(), "ふつうの表示範囲では光線で描ける");
    let far = draw("(x - 10^6)^2 + y^2 + z^2 = 10^(-7)", "", false, &far_box(1e6, 0.0, 0.0, w)).unwrap();
    assert!(far.gpu3d_glsl().is_empty());
    assert_eq!(far.gpu_reason(), graph_core::origin::GPU_REASON);
    assert!(vertices(&far).len() >= 20, "メッシュで描く");
    // GPU の描き方の無い式には理由を出さない
    let far = draw("y = (x - 1000000)^2", "", true, &far_box(1e6, 0.0, 0.0, w)).unwrap();
    assert_eq!(far.gpu_reason(), "");
}

// ---- 引き忘れ探し（基準点を無理にずらして、同じ図形がずらした分だけ動くか） ----

/// 線（NaN で区切った点の列）の並びによらない形: 各線を (点の列) にして、点を丸めた値で並べ替える
fn sorted_lines(v: &[f32], shift: [f64; 3]) -> Vec<Vec<f64>> {
    let mut lines: Vec<Vec<f64>> = Vec::new();
    let mut cur: Vec<f64> = Vec::new();
    for p in v.chunks(3) {
        if p.iter().all(|x| x.is_nan()) {
            lines.push(std::mem::take(&mut cur));
        } else {
            cur.extend((0..p.len()).map(|k| f64::from(p[k]) - shift[k]));
        }
    }
    lines.push(cur);
    let key = |l: &Vec<f64>| l.iter().map(|x| if x.is_finite() { (x * 1e3).round() as i64 } else { i64::MAX }).collect::<Vec<_>>();
    lines.sort_by_key(key);
    lines
}

fn close(a: f64, b: f64) -> bool {
    (a.is_nan() && b.is_nan()) || a == b || (a - b).abs() <= 2e-5 * a.abs().max(b.abs()).max(1.0)
}

/// 基準点を o にずらして描いたもの b が、ずらさずに描いたもの a から o を引いた形と同じか。違う所の説明を返す
fn leaks(a: &Arrays, b: &Arrays, o: [f64; 3]) -> Vec<String> {
    let mut out = Vec::new();
    for ((name, va), (_, vb)) in a.coords.iter().zip(&b.coords) {
        if va.len() != vb.len() {
            out.push(format!("{name}: 長さ {} → {}", va.len(), vb.len()));
            continue;
        }
        if indexed(name) {
            if let Some(i) = (0..va.len()).find(|&i| !close(f64::from(va[i]) - o[i % 3], f64::from(vb[i]))) {
                out.push(format!("{name}[{i}]: {} − {} ≠ {}", va[i], o[i % 3], vb[i]));
            }
        } else {
            let (la, lb) = (sorted_lines(va, o), sorted_lines(vb, [0.0; 3]));
            if let Some((x, y)) = la.iter().zip(&lb).find(|(x, y)| x.len() != y.len() || x.iter().zip(y.iter()).any(|(p, q)| !close(*p, *q))) {
                out.push(format!("{name}: 線 {:?} ≠ {:?}", &x[..x.len().min(6)], &y[..y.len().min(6)]));
            }
        }
    }
    for ((name, va), (_, vb)) in a.other.iter().zip(&b.other) {
        if va.len() != vb.len() {
            out.push(format!("{name}: 長さ {} → {}", va.len(), vb.len()));
        } else if *name == "normals" {
            // 法線は頂点の f32 の丸めで変わることがある: 表示範囲の箱で切った縁の細い三角形（y = 6.9·10⁻¹¹ の頂点は、
            // 0 からでは別の点でも、−1.5 からでは −1.5 に丸まって三角形がつぶれる）。箱の面の上の頂点は除き、ほかは向きが変わらないこと
            let pos = &a.coords[0].1;
            let on_box = |v: usize| (0..3).any(|k| (f64::from(pos[3 * v + k]).abs() - 3.0).abs() < 1e-4);
            if let Some(i) = (0..va.len()).find(|&i| (va[i] - vb[i]).abs() > 0.05 && !(va[i].is_nan() && vb[i].is_nan()) && !on_box(i / 3)) {
                out.push(format!("{name}[{i}]: {} ≠ {}", va[i], vb[i]));
            }
        } else if *name == "grid_coords" {
            // 格子用の座標は、成分ごとに座標（基準点を引く）か、媒介変数・値（引かない）
            if let Some(i) = (0..va.len()).find(|&i| !close(f64::from(va[i]), f64::from(vb[i])) && !close(f64::from(va[i]) - o[i % 3], f64::from(vb[i]))) {
                out.push(format!("{name}[{i}]: {} ≠ {}", va[i], vb[i]));
            }
        } else if *name != "indices" {
            if let Some(i) = (0..va.len()).find(|&i| !close(f64::from(va[i]), f64::from(vb[i]))) {
                out.push(format!("{name}[{i}]: {} ≠ {}", va[i], vb[i]));
            }
        } else if va.iter().zip(vb).any(|(x, y)| x.to_bits() != y.to_bits()) {
            out.push("indices が違う".into());
        }
    }
    for ((name, va), (_, vb)) in a.wide.iter().zip(&b.wide) {
        if va.len() != vb.len() || va.iter().zip(vb).any(|(x, y)| !close(*x, *y)) {
            out.push(format!("{name}: {va:?} ≠ {vb:?}"));
        }
    }
    out
}

/// 完了の条件（漏れ探し）: いろいろな種類の図形を、基準点を無理に (2.5, −1.5, 0.75) にして描くと、
/// f32 の座標の配列は全部ちょうどその分だけずれ、ほかの配列は変わらない
#[test]
fn forced_origin_shifts_every_coordinate() {
    let o = [2.5, -1.5, 0.75];
    let mut bad = Vec::new();
    for (src, defs, flat) in CORPUS {
        graph_core::origin::force(None);
        let Ok(a) = draw(src, defs, *flat, &NORMAL) else { continue };
        graph_core::origin::force(Some(o));
        let b = draw(src, defs, *flat, &NORMAL);
        graph_core::origin::force(None);
        let b = b.unwrap_or_else(|e| panic!("ずらすと描けない: {e}"));
        let ob = if *flat { [o[0], o[1], 0.0] } else { o };
        assert_eq!(b.origin(), ob, "{src}");
        let l = leaks(&arrays(a), &arrays(b), ob);
        if !l.is_empty() {
            bad.push(format!("{} {src}:\n  {}", if *flat { "2D" } else { "3D" }, l.join("\n  ")));
        }
    }
    assert!(bad.is_empty(), "基準点を引き忘れた所:\n{}", bad.join("\n"));
}

/// 回転だけ変えて描き直す形（`Shape::project`）と、切り口のふた（`CapSource::caps`）も、基準点の分だけずれる
#[test]
fn forced_origin_in_reprojection_and_caps() {
    let o = [2.5, -1.5, 0.75];
    let mut bad = Vec::new();
    let (mut shapes, mut caps) = (0, 0);
    for (src, defs, flat) in CORPUS {
        let ob = if *flat { [o[0], o[1], 0.0] } else { o };
        let pair = |forced: Option<[f64; 3]>| {
            graph_core::origin::force(forced);
            let m = draw(src, defs, *flat, &NORMAL);
            let out = m.map(|mut m| {
                let shape = m.take_shape().and_then(|s| std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| s.project(&NORMAL, 3, &[0, 1, 2], &[0.0; 10], &[0.0; 5], 0.0).unwrap())).ok());
                let cap = m.take_field().map(|f| f.caps(2, 0.25, true, 24, 16).unwrap());
                (shape, cap)
            });
            graph_core::origin::force(None);
            out
        };
        let (Ok(a), Ok(b)) = (pair(None), pair(Some(o))) else { continue };
        if let (Some(x), Some(y)) = (a.0, b.0) {
            shapes += 1;
            assert_eq!(y.origin(), ob, "{src}");
            let l = leaks(&arrays(x), &arrays(y), ob);
            if !l.is_empty() {
                bad.push(format!("{src} を描き直した形:\n  {}", l.join("\n  ")));
            }
        }
        if let (Some(x), Some(y)) = (a.1, b.1) {
            caps += 1;
            assert_eq!(y.origin(), ob, "{src}");
            let l = leaks(&arrays(x), &arrays(y), ob);
            if !l.is_empty() {
                bad.push(format!("{src} の切り口のふた:\n  {}", l.join("\n  ")));
            }
        }
    }
    eprintln!("描き直した形 {shapes} 個・切り口のふた {caps} 個");
    assert!(shapes >= 4 && caps >= 5, "調べた数が少ない: 形 {shapes}・ふた {caps}");
    assert!(bad.is_empty(), "基準点を引き忘れた所:\n{}", bad.join("\n"));
}
