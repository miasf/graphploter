//! 行に分けて書いた媒介変数の曲線・曲面（`core/src/declare/joint.rs`）。どの行を合わせるかは画面の仕事（web/src/lib/jointRows.test.ts）。
//!
//! 図は画面と同じ入口（`plot`）で作り、描いた点の 4 つの座標を、手計算の式の値と比べる

use graph_core::equation::{rot_dims, Space};
use graph_core::eval::Params;
use graph_core::{definitions, mesh, plot, view_settings};
use num_complex::Complex64 as C;

const TAU: f64 = std::f64::consts::TAU;

struct Drawn {
    kind: String,
    /// 描いた点の座標（表示していない座標も）
    points: Vec<Vec<f64>>,
}

fn kind(src: &str, defs: &[&str], params: &[(&'static str, f64)], dims: usize) -> Result<String, String> {
    let given: Params = params.iter().map(|(n, v)| (n.to_string(), C::new(*v, 0.0))).collect();
    let mut own = [src.to_string()];
    let _defs = graph_core::generic::install(&defs.join("\n"), &mut own, &given)?;
    graph_core::views::look(&own[0], &given, &Space::basic(dims, [0, 1, 2], vec![0.0; dims]), [-3.0, 3.0, -3.0, 3.0, -3.0, 3.0], false, "").map(|l| l.kind)
}

/// 座標 `dims` 個の空間に描いた点。範囲は t・u・v の順
fn draw(src: &str, defs: &[&str], params: &[(&'static str, f64)], dims: usize, ranges: [[f64; 2]; 3]) -> Drawn {
    let kind = kind(src, defs, params, dims).unwrap_or_else(|e| panic!("{src}: {e}"));
    mesh::set_fixed_timing(true);
    let m = rot_dims(dims);
    let names: Vec<&str> = params.iter().map(|p| p.0).collect();
    let values: Vec<f64> = params.iter().flat_map(|p| [p.1, 0.0]).collect();
    // 座標を 3 つずつ、軸を替えて描く（点の並びは同じ）
    let look = |axes: [u32; 3]| -> Vec<[f64; 3]> {
        // 定義は、頼むたびに渡す（画面と同じ）
        definitions(&defs.join("\n"));
        view_settings("");
        let r = plot(
            src, &[-3.0, 3.0, -3.0, 3.0, -3.0, 3.0], 100, 60, "t,u,v", ranges.as_flattened(), &names.join(","), &values, "", dims as u32, &axes, &vec![0.0; dims],
            &vec![f64::NAN; 2 * dims], "", &[], 16, &vec![0.0; m * (m - 1) / 2], &vec![0.0; m], 0.0, 0, false, false, 1, false, 0,
        )
        .unwrap_or_else(|_| panic!("{src} が描けない"));
        r.positions().chunks_exact(3).map(|p| std::array::from_fn(|k| f64::from(p[k]))).collect()
    };
    let near = look([0, 1, 2]);
    let mut points: Vec<Vec<f64>> = near.iter().map(|p| p.to_vec()).collect();
    for k in 3..dims {
        let far = look([0, 1, k as u32]);
        assert_eq!(far.len(), near.len(), "{src}: 軸を替えると点の数が変わる");
        points.iter_mut().zip(&far).for_each(|(p, q)| p.push(q[2]));
    }
    Drawn { kind, points }
}

impl Drawn {
    /// 値の決まる点（線の切れ目は NaN）
    fn known(&self) -> impl Iterator<Item = &Vec<f64>> {
        self.points.iter().filter(|p| p.iter().all(|c| c.is_finite()))
    }
}

const FULL: [[f64; 2]; 3] = [[0.0, TAU]; 3];

/// t の範囲だけを決めた範囲
fn along(lo: f64, hi: f64) -> [[f64; 2]; 3] {
    [[lo, hi], [0.0, 1.0], [0.0, 1.0]]
}

fn close(what: &str, p: &[f64], want: &[f64], tol: f64) {
    assert_eq!(p.len(), want.len(), "{what}");
    let size = 1.0 + want.iter().fold(0.0f64, |a, b| a.max(b.abs()));
    assert!(p.iter().zip(want).all(|(a, b)| (a - b).abs() <= tol * size), "{what}: 点 {p:?}（答えは {want:?}）");
}

/// どの点も w = f(z)、z は `on` を満たす
fn graph(src: &str, d: &Drawn, on: impl Fn(C) -> f64, f: impl Fn(C) -> C) {
    assert!(d.known().count() > 40, "{src}: 点が {} 個", d.known().count());
    for p in d.known() {
        let z = C::new(p[0], p[1]);
        assert!(on(z).abs() < 1e-4, "{src}: z = {z}");
        let w = f(z);
        // 点は f32 で届くので、|w| の大きい極の近くでは、z の丸めの分 |w| だけゆるめる
        close(src, p, &[z.re, z.im, w.re, w.im], 1e-4 * (1.0 + w.norm()));
    }
}

/// 座標 k が lo から hi まで、すき間なく続く
fn unbroken(d: &Drawn, k: usize, lo: f64, hi: f64) {
    let mut at: Vec<f64> = d.known().map(|p| p[k]).collect();
    at.sort_by(f64::total_cmp);
    assert!((at[0] - lo).abs() < 1e-4 && (at[at.len() - 1] - hi).abs() < 1e-4, "{} 〜 {}", at[0], at[at.len() - 1]);
    let gap = at.windows(2).map(|w| w[1] - w[0]).fold(0.0, f64::max);
    assert!(gap < 0.06 * (hi - lo), "すき間 {gap}");
}

#[test]
fn circle_and_its_square() {
    let joint = "@joint(z,2,2e^(i t);w,2,z^(2))";
    let d = draw(joint, &[], &[], 4, FULL);
    graph(joint, &d, |z| z.norm() - 2.0, |z| z * z);
    // 1 行の組と、点まで同じ図
    let one = draw("(2cos(t),2sin(t),4cos(2t),4sin(2t))", &[], &[], 4, FULL);
    assert_eq!(d.points.len(), one.points.len());
    for (p, q) in d.known().zip(one.known()) {
        close("1 行の組", p, q, 1e-5);
    }
    // 1 周する
    for want in [[2.0, 0.0, 4.0, 0.0], [0.0, 2.0, -4.0, 0.0], [-2.0, 0.0, 4.0, 0.0]] {
        assert!(d.known().any(|p| p.iter().zip(want).all(|(a, b)| (a - b).abs() < 0.3)), "{want:?} の近くに点が無い");
    }
    assert!(d.kind.contains("曲線") && d.kind.contains("x = Re z, y = Im z, z = Re w, w = Im w"), "{}", d.kind);
}

#[test]
fn order_names_and_directions() {
    // 行の並びが逆（座標の並びは宣言のとおり）
    let d = draw("@joint(w,2,z^(2);z,2,2e^(i t))", &[], &[], 4, FULL);
    for p in d.known() {
        let z = C::new(p[2], p[3]);
        close("(w, z)", p, &[(z * z).re, (z * z).im, z.re, z.im], 2e-4);
    }
    assert!(d.kind.contains("x = Re w"), "{}", d.kind);
    // 名前・式
    let src = "@joint({zeta},2,3e^(-i t);{eta},2,{zeta}^(3)-1)";
    graph(src, &draw(src, &[], &[], 4, FULL), |z| z.norm() - 3.0, |z| z * z * z - 1.0);
    // 3 つの文字（6 次元）: z₂ = z₁²、z₃ = z₁z₂ = z₁³
    let d = draw("@joint(z_1,2,e^(i t);z_2,2,z_1^(2);z_3,2,z_1 z_2)", &[], &[], 6, FULL);
    for p in d.known() {
        let z = C::new(p[0], p[1]);
        let (a, b) = (z * z, z * z * z);
        close("3 つ", p, &[z.re, z.im, a.re, a.im, b.re, b.im], 2e-4);
    }
    // 実数の座標だけなら、座標の割り当ては書かない
    let d = draw("@joint(x,1,cos(t);y,1,sin(t))", &[], &[], 3, FULL);
    d.known().for_each(|p| close("円", &[p[0].hypot(p[1]), p[2]], &[1.0, 0.0], 1e-5));
    assert!(!d.kind.contains("x = x"), "{}", d.kind);
    // 複素数と実数: z = e^{2it}、s = t/4 なら z = e^{8is}
    let d = draw("@joint(z,2,e^(2i t);s,1,t/4)", &[], &[], 3, FULL);
    for p in d.known() {
        close("らせん", p, &[(8.0 * p[2]).cos(), (8.0 * p[2]).sin(), p[2]], 2e-4);
    }
}

#[test]
fn a_fast_turn_is_not_a_jump() {
    // z = t + i/3、w = 1/z = (t − i/3)/(t² + 1/9): t = 0 で −3i
    let joint = "@joint(z,2,t+i/3;w,2,1/z)";
    let d = draw(joint, &[], &[], 4, along(-2.0, 2.0));
    graph(joint, &d, |z| z.im - 1.0 / 3.0, |z| 1.0 / z);
    let lowest = d.known().map(|p| p[3]).fold(f64::INFINITY, f64::min);
    assert!((lowest + 3.0).abs() < 0.02, "Im w の最小は {lowest}");
    unbroken(&d, 0, -2.0, 2.0);
    assert_eq!(pieces(&d), 1);
    // もっと速い所: w は −20i まで行く
    let d = draw("@joint(z,2,t+i/20;w,2,1/z)", &[], &[], 4, along(-2.0, 2.0));
    assert!(d.known().any(|p| p[3] < -19.0));
    unbroken(&d, 0, -2.0, 2.0);
    assert_eq!(pieces(&d), 1);
}

/// 点が 2 つ以上つながった線（切れ目の NaN で分ける）
fn lines(d: &Drawn) -> Vec<&[Vec<f64>]> {
    d.points.split(|p| p.iter().any(|c| !c.is_finite())).filter(|s| s.len() > 1).collect()
}

/// 線の本数
fn pieces(d: &Drawn) -> usize {
    lines(d).len()
}

#[test]
fn a_pole_stays_open() {
    let inverse = |z: C| 1.0 / z;
    let square = |z: C| 1.0 / (z * z);
    let cases: [(&str, usize, &dyn Fn(C) -> C); 3] = [("@joint(z,2,t;w,2,1/z)", 0, &inverse), ("@joint(z,2,i t;w,2,1/z)", 1, &inverse), ("@joint(z,2,t;w,2,1/z^(2))", 0, &square)];
    for (src, k, f) in cases {
        let d = draw(src, &[], &[], 4, along(-2.0, 2.0));
        graph(src, &d, |z| z.re * z.im, f);
        // 画面から遠い所の、つながっていない点（1 行の組でも同じ）は数えない
        assert_eq!(pieces(&d), 2, "{src}");
        // どちらの線も、t = 0 の片側だけ
        for s in lines(&d) {
            assert!(s.iter().all(|p| p[k] > 0.0) || s.iter().all(|p| p[k] < 0.0), "{src}");
        }
    }
}

#[test]
fn two_parameters_make_a_surface() {
    let disc = [[0.0, 1.0], [0.0, 1.0], [0.0, TAU]];
    let src = "@joint(z,2,u e^(i v);w,2,z^(3))";
    let d = draw(src, &[], &[], 4, disc);
    assert!(d.kind.contains("曲面"), "{}", d.kind);
    graph(src, &d, |z| (z.norm() - 1.0).max(0.0), |z| z * z * z);
    // 縁まで: |z| = 1
    let far = d.known().map(|p| p[0].hypot(p[1])).fold(0.0, f64::max);
    assert!((far - 1.0).abs() < 1e-4, "{far}");
    // 端が別の媒介変数の範囲（v ≤ u の形）も、@at で包んで
    let bent = "@at(@joint(z,2,u+i v;w,2,z^(2)),v,@cases((0)+((u)-(0))*v,(0)<=(u)))";
    let d = draw(bent, &[], &[], 4, [[0.0, 1.0]; 3]);
    graph(bent, &d, |z| if z.im <= z.re + 1e-6 { 0.0 } else { 1.0 }, |z| z * z);
}

#[test]
fn definitions_sliders_and_branches() {
    let src = "@joint(z,2,a e^(i t);w,2,f(z))";
    graph(src, &draw(src, &["f(z)=z^(2)+1"], &[("a", 1.5)], 4, FULL), |z| z.norm() - 1.5, |z| z * z + 1.0);
    // √z は主値。負の実数の上では虚数
    let src = "@joint(z,2,t;w,2,sqrt(z))";
    graph(src, &draw(src, &[], &[], 4, along(0.0, 1.0)), |z| z.im, |z| z.sqrt());
    let d = draw(src, &[], &[], 4, along(-1.0, -0.25));
    d.known().for_each(|p| close(src, p, &[p[0], 0.0, 0.0, (-p[0]).sqrt()], 1e-4));
    let src = "@joint(z,2,t+i/2;w,2,conj(z))";
    graph(src, &draw(src, &[], &[], 4, along(-1.0, 1.0)), |z| z.im - 0.5, |z| z.conj());
    // 式の上で実部と虚部に分けられない形（場合分け）
    let src = "@joint(z,2,2e^(i t);w,2,@cases(z^(2),Re(z)>0;-1))";
    graph(src, &draw(src, &[], &[], 4, FULL), |z| z.norm() - 2.0, |z| if z.re > 0.0 { z * z } else { C::new(-1.0, 0.0) });
}

#[test]
fn refusals() {
    let fails = |src: &str, dims: usize, words: &[&str]| {
        let e = kind(src, &[], &[], dims).expect_err(src);
        words.iter().for_each(|w| assert!(e.contains(w), "{src}: 「{e}」に「{w}」が無い"));
    };
    fails("@joint(z,2,2e^(i t);w,2,z^(2))", 3, &["z, w を合わせた図", "4 つの実の座標", "次元を 4 以上にしてください"]);
    fails("@joint(z,2,w+t;w,2,z^(2))", 4, &["z と w", "決まりません"]);
    fails("@joint(z,2,e^(i t);s,1,i t)", 3, &["s は実数と宣言", "実数になりません"]);
    fails("@joint(z,2,b e^(i t);w,2,z^(2))", 4, &["変数 'b' はここでは使えません"]);
}
