//! 宣言した複素数を媒介変数にした図形 $\sigma\in\mathbb C$ ; $Q(\sigma)=(\sigma,\sigma^2)$（core/src/declare/source.rs）。
//!
//! 画面と同じ入口（`plot`）で描き、頂点ごとに、覚えている元の σ の値（`source_values`）を手で書いた式に入れて、頂点の座標と比べる。
//! 範囲は、σ の平面での三角形の面積の和を、手計算の面積と比べる

use graph_core::equation::Space;
use graph_core::eval::Params;
use graph_core::{definitions, mesh, pick_onto, pick_vars, plot, view_settings};
use num_complex::Complex64 as C;
use std::f64::consts::PI;

const VIEW: [f64; 6] = [-5.0, 5.0, -5.0, 5.0, -5.0, 5.0];

struct Seen {
    kind: String,
    at: Vec<[f64; 3]>,
    /// 頂点の元の σ
    from: Vec<C>,
    faces: Vec<[usize; 3]>,
}

fn params(sliders: &[(&str, f64)]) -> Params {
    sliders.iter().map(|(n, v)| (n.to_string(), C::new(*v, 0.0))).collect()
}

/// 行の種類の文か誤り。見るのは最後の行
fn kind(rows: &[&str], sliders: &[(&str, f64)], dims: usize) -> Result<String, String> {
    let params = params(sliders);
    let mut own = [rows[rows.len() - 1].to_string()];
    let _defs = graph_core::generic::install(&rows.join("\n"), &mut own, &params)?;
    let space = Space::basic(dims, [0, 1, 2], vec![0.0; dims]);
    let look = graph_core::views::look(&own[0], &params, &space, VIEW, false, "")?;
    Ok(format!("{}（{}）", look.kind, graph_core::expand::notes().join("）（")))
}

fn draw(rows: &[&str], sliders: &[(&str, f64)], dims: usize, axes: [u32; 3]) -> Seen {
    if let Err(e) = kind(rows, sliders, dims) {
        panic!("{rows:?}: {e}");
    }
    mesh::set_fixed_timing(true);
    definitions(&rows.join("\n"));
    view_settings("");
    let names: Vec<&str> = sliders.iter().map(|p| p.0).collect();
    let values: Vec<f64> = sliders.iter().flat_map(|p| [p.1, 0.0]).collect();
    let m = graph_core::equation::rot_dims(dims);
    let r = plot(
        rows[rows.len() - 1], &VIEW, 60, 40, "t,u,v", &[0.0, 1.0, 0.0, 1.0, 0.0, 1.0], &names.join(","), &values, "", dims as u32, &axes, &vec![0.0; dims], &vec![f64::NAN; 2 * dims], "", &[], 16,
        &vec![0.0; m * (m - 1) / 2], &vec![0.0; m], 0.0, 0, false, false, 1, false, 0,
    )
    .unwrap_or_else(|_| panic!("{rows:?} が描けない"));
    let three = |v: &[f32]| std::array::from_fn(|k| f64::from(v[k]));
    Seen {
        kind: r.kind(),
        at: r.positions().chunks_exact(3).map(three).collect(),
        from: r.source_values().chunks_exact(2).map(|v| C::new(f64::from(v[0]), f64::from(v[1]))).collect(),
        faces: r.indices().chunks_exact(3).map(|t| [t[0] as usize, t[1] as usize, t[2] as usize]).collect(),
    }
}

impl Seen {
    /// 使っている頂点の、座標と式の値の一番大きいずれ
    fn off(&self, axes: [u32; 3], f: &dyn Fn(C) -> Vec<f64>) -> f64 {
        assert_eq!(self.at.len(), self.from.len(), "{}", self.kind);
        let used: std::collections::BTreeSet<usize> = self.faces.iter().flatten().copied().collect();
        assert!(used.len() > 100, "{}: 頂点 {} 個", self.kind, used.len());
        let worst = used
            .iter()
            .map(|&k| {
                let v = f(self.from[k]);
                // σ を f32 に丸めたずれ（10⁻⁶ まで）で、式の値が動く大きさは許す（極のすぐ脇では大きい）
                let moved = [C::new(1e-6, 0.0), C::new(0.0, 1e-6)].map(|d| f(self.from[k] + d));
                let slack = moved.iter().flat_map(|w| w.iter().zip(&v).map(|(a, b)| (a - b).abs())).fold(0.0, f64::max);
                let off = |a: usize| ((self.at[k][a] - v.get(axes[a] as usize).copied().unwrap_or(0.0)).abs() - slack).max(0.0) / (1.0 + self.at[k][a].abs());
                ((0..3).map(off).fold(0.0, f64::max), k)
            })
            .fold((0.0, 0), |a, b| if b.0 > a.0 { b } else { a });
        if worst.0 > 1e-4 {
            eprintln!("一番ずれる頂点 {}: σ = {}, 座標 {:?}, 式 {:?}", worst.1, self.from[worst.1], self.at[worst.1], f(self.from[worst.1]));
        }
        worst.0
    }

    /// σ の平面での面積
    fn area(&self) -> f64 {
        self.faces.iter().map(|t| {
            let [a, b, c] = t.map(|k| self.from[k]);
            ((b - a).re * (c - a).im - (b - a).im * (c - a).re).abs() / 2.0
        }).sum()
    }

    fn sizes(&self) -> (f64, f64) {
        self.faces.iter().flatten().map(|&k| self.from[k].norm()).fold((f64::INFINITY, 0.0), |(a, b), v| (a.min(v), b.max(v)))
    }

    /// 点 s の上に面が張られているか（σ の平面で）
    fn covers(&self, s: C) -> bool {
        self.faces.iter().any(|t| {
            let p = t.map(|k| self.from[k] - s);
            let side = |a: C, b: C| a.re * b.im - a.im * b.re;
            let v = [side(p[0], p[1]), side(p[1], p[2]), side(p[2], p[0])];
            v.iter().all(|x| *x > 0.0) || v.iter().all(|x| *x < 0.0)
        })
    }
}

fn near(what: &str, got: f64, want: f64, tol: f64) {
    assert!((got - want).abs() <= tol, "{what}: {got}（答えは {want}）");
}

/// 複素数の並び → 実部・虚部の並び
fn split(v: &[C]) -> Vec<f64> {
    v.iter().flat_map(|z| [z.re, z.im]).collect()
}

const XYZ: [u32; 3] = [0, 1, 2];
/// 4 つ目の座標（虚部）も見る軸
const XYW: [u32; 3] = [0, 1, 3];

// ---- 指示の表 ----

#[test]
fn the_graph_of_a_square_is_a_surface_in_four_dimensions() {
    let rows = ["sigma ∈ℂ", "Q( sigma )=( sigma , sigma ^(2))"];
    for axes in [XYZ, XYW] {
        let s = draw(&rows, &[], 4, axes);
        assert!(s.off(axes, &|z| split(&[z, z * z])) < 1e-5);
        near("|Re σ|, |Im σ| ≤ 2", s.area(), 16.0, 1e-3);
        assert!(s.kind.contains("曲面") && s.kind.contains("x = Re σ, y = Im σ, z = Re(σ²), w = Im(σ²)"), "{}", s.kind);
    }
    // 実数の t の曲線とは別の図
    assert!(kind(&["t∈ℝ", "Q(t)=(t,t^(2))"], &[], 4).unwrap().contains("曲線"));
    // 3 次元のままなら、要る次元を言う
    let e = kind(&rows, &[], 3).unwrap_err();
    assert!(e.contains("次元を 4 以上にしてください"), "{e}");
}

#[test]
fn the_domain_is_the_written_one() {
    let area = |span: &str, body: &str| {
        let rows = ["sigma ∈ℂ".to_string(), format!("@within(sigma){span}"), format!("Q( sigma )={body}")];
        let s = draw(&rows.iter().map(String::as_str).collect::<Vec<_>>(), &[], 4, XYZ);
        (s.area(), s.sizes(), s)
    };
    let square = "( sigma , sigma ^(2))";
    let (a, (_, r), _) = area("abs( sigma )<=2", square);
    near("円板", a, 4.0 * PI, 0.02);
    near("円板の端", r, 2.0, 1e-5);
    let (a, (lo, hi), s) = area("1<= abs( sigma )<=2", square);
    near("環", a, 3.0 * PI, 0.02);
    near("環の内", lo, 1.0, 1e-5);
    near("環の外", hi, 2.0, 1e-5);
    assert!(!s.covers(C::new(0.1, 0.2)) && s.covers(C::new(1.2, 0.5)));
    // 帯: |Re σ| ≤ 2 は自分で決めた範囲で、そう書く
    let (a, _, s) = area("0<= Im sigma <= pi", "( sigma ,e^(sigma))");
    near("帯", a, 4.0 * PI, 1e-3);
    assert!(s.kind.contains("|Re σ| ≤ 2 だけを描いています"), "{}", s.kind);
    // 書き方が違っても同じ円板
    for same in ["( Re sigma )^(2)+( Im sigma )^(2)<=4", "sigma * conj( sigma )<=4", "abs( sigma )^(2)<=4", "2>= abs( sigma )", "abs( sigma )<2"] {
        near(same, area(same, square).0, 4.0 * PI, 0.02);
    }
    // 半円板・上半平面の一部・縦の線を 2 回通る形（面積は手計算）
    near("半円板", area("abs( sigma )<=2, Im sigma >=0", square).0, 2.0 * PI, 0.02);
    near("中心の違う円板", area("abs( sigma -1)<=1", square).0, PI, 0.01);
    near("扇形", area("abs( sigma )<=2,0<= arg( sigma )<= pi/3", square).0, 2.0 * PI / 3.0, 0.01);
    near("ひし形", area("abs( Re sigma )+ abs( Im sigma )<=1", square).0, 2.0, 0.05);
}

#[test]
fn every_letter_gives_the_same_figure() {
    let want = draw(&["sigma ∈ℂ", "@within(sigma)abs( sigma )<=2", "Q( sigma )=( sigma , sigma ^(2))"], &[], 4, XYW);
    for n in ["tau", "{zeta}", "{lambda}", "t", "u_1", "z", "w", "u"] {
        let rows = [format!("{n} ∈ℂ"), format!("@within({n})abs({n})<=2"), format!("Q({n})=({n},{n}^(2))")];
        let got = draw(&rows.iter().map(String::as_str).collect::<Vec<_>>(), &[], 4, XYW);
        assert_eq!(got.at, want.at, "{n}");
    }
    // 引数の名前の付かない組だけの行も
    assert_eq!(draw(&["sigma ∈ℂ", "@within(sigma)abs( sigma )<=2", "( sigma , sigma ^(2))"], &[], 4, XYW).at, want.at);
}

#[test]
fn a_complex_and_a_real_parameter_make_three() {
    let rows = ["(s,r)∈ℂ×ℝ", "Q(s,r)=(s,rs)"];
    let k = kind(&rows, &[], 4).unwrap();
    assert!(k.contains("実 3 つの媒介変数（Re s, Im s, r）の立体で、実 4 次元"), "{k}");
    // r = 0 と r = 1 の面は、(s, 0) と (s, s)
    let flat = draw(&["(s,r)∈ℂ×ℝ", "@within(r)0<=r<=1", "Q(s,r)=(s,rs)"], &[], 4, XYZ);
    let (lo, hi) = flat.at.iter().fold((f64::INFINITY, f64::NEG_INFINITY), |(a, b), p| (a.min(p[2] - p[0].max(0.0)), b.max(p[2] - p[0].min(0.0))));
    assert!(lo > -2.001 && hi < 2.001, "{lo} {hi}");
    assert!(flat.at.iter().all(|p| p[2] * (p[2] - p[0]) <= 1e-5), "z = r x, 0 ≤ r ≤ 1");
}

#[test]
fn a_real_component_takes_one_axis() {
    let s = draw(&["sigma ∈ℂ", "Q( sigma )=( Re sigma , Im sigma , abs( sigma ))"], &[], 3, XYZ);
    assert!(s.off(XYZ, &|z| vec![z.re, z.im, z.norm()]) < 1e-5);
    assert!(s.kind.contains("実 3 次元"), "{}", s.kind);
    // σ σ̄ は実数
    let s = draw(&["sigma ∈ℂ", "Q( sigma )=( sigma , sigma * conj( sigma ))"], &[], 3, XYZ);
    assert!(s.off(XYZ, &|z| vec![z.re, z.im, z.norm_sqr()]) < 1e-5);
}

#[test]
fn a_pole_leaves_a_hole() {
    let one = |z: C| 1.0 / z;
    let cases: [(&str, fn(C) -> C, &[C]); 5] = [
        ("1/ sigma", one, &[C::new(0.0, 0.0)]),
        ("((1)/(sigma -0.313-0.271i))", |z| 1.0 / (z - C::new(0.313, 0.271)), &[C::new(0.313, 0.271)]),
        ("sigma ^(-2)", |z| 1.0 / (z * z), &[C::new(0.0, 0.0)]),
        ("((1)/(sigma ^(2)+1))", |z| 1.0 / (z * z + 1.0), &[C::new(0.0, 1.0), C::new(0.0, -1.0)]),
        ("tan( sigma )", |z| z.tan(), &[C::new(PI / 2.0, 0.0), C::new(-PI / 2.0, 0.0)]),
    ];
    for (text, f, poles) in cases {
        for axes in [XYZ, XYW] {
            let s = draw(&["sigma ∈ℂ", &format!("Q( sigma )=( sigma ,{text})")], &[], 4, axes);
            assert!(s.off(axes, &|z| split(&[z, f(z)])) < 1e-3, "{text}: {}", s.off(axes, &|z| split(&[z, f(z)])));
            for p in poles {
                assert!(!s.covers(*p), "{text} の {p}");
                // 極のすぐ脇の面が、面に無い近くの点（向かい合う遠い 2 点の真ん中）を通らない
                for t in &s.faces {
                    let z = t.map(|k| s.from[k]);
                    if z.iter().all(|z| (z - p).norm() < 0.03) {
                        let middle = (0..3).map(|k| ((f(z[k]) + f(z[(k + 1) % 3])) / 2.0).norm()).fold(f64::INFINITY, f64::min);
                        assert!(middle > 8.0, "{text} の {p}: {z:?} の辺の真ん中が {middle}");
                    }
                }
            }
            assert!(s.covers(C::new(1.3, 1.1)));
            assert!(s.kind.contains("穴を残しています"), "{}", s.kind);
        }
    }
    // 円板でも、中心の極は穴
    let s = draw(&["sigma ∈ℂ", "@within(sigma)abs( sigma )<=2", "Q( sigma )=( sigma ,1/ sigma )"], &[], 4, XYZ);
    assert!(!s.covers(C::new(1e-9, 1e-9)));
    // 値が大きくならない 0/0 は、極と言わない
    assert!(!kind(&["sigma ∈ℂ", "Q( sigma )=( sigma ,((sin( sigma ))/( sigma )))"], &[], 4).unwrap().contains("無限大"));
    // 範囲の外の極
    assert!(!kind(&["sigma ∈ℂ", "@within(sigma)1<= abs( sigma )<=2", "Q( sigma )=( sigma ,1/ sigma )"], &[], 4).unwrap().contains("無限大"));
}

/// $F=(\sigma-\frac{\sigma^3}3,\ i(\sigma+\frac{\sigma^3}3),\ \sigma^2)$
const F: &str = "F( sigma )=( sigma -((sigma ^(3))/(3)),i( sigma +((sigma ^(3))/(3))), sigma ^(2))";

#[test]
fn the_real_part_of_a_turned_curve() {
    let i = C::new(0.0, 1.0);
    let f = |z: C| [z - z.powu(3) / 3.0, i * (z + z.powu(3) / 3.0), z * z];
    let row = "G( sigma )= Re (e^(ia)F( sigma ))";
    let mut last = Vec::new();
    for a in [0.0, 0.7, PI / 2.0] {
        let s = draw(&["sigma ∈ℂ", F, row], &[("a", a)], 3, XYZ);
        assert!(s.off(XYZ, &|z| f(z).iter().map(|w| ((i * a).exp() * w).re).collect()) < 1e-5, "a = {a}");
        assert_ne!(s.at, last);
        last = s.at;
    }
    // F の行は、使われているので、次元が足りなくても誤りにしない
    let k = kind(&["sigma ∈ℂ", row, F], &[("a", 0.0)], 3).unwrap();
    assert!(k.contains("定義") && k.contains("次元を 6 以上"), "{k}");
}

#[test]
fn two_sources_of_one_image_point_are_told_apart() {
    let rows = ["sigma ∈ℂ", "@within(sigma)abs( sigma )<=1.5", "Q( sigma )=( sigma ^(2), sigma ^(4))"];
    let s = draw(&rows, &[], 4, XYZ);
    assert!(s.off(XYZ, &|z| split(&[z * z, z.powu(4)])) < 1e-5);
    assert!(s.kind.contains("元の σ がふつう 2 つ（σ と −σ）"), "{}", s.kind);
    // 同じ点に来る 2 つの頂点の、元の値は ±σ
    let p = s.from.iter().position(|z| (z - C::new(0.9, 0.7)).norm() < 0.05).unwrap();
    let twin = s.from.iter().position(|z| (z + s.from[p]).norm() < 1e-5).expect("−σ の頂点");
    assert!((0..3).all(|k| (s.at[p][k] - s.at[twin][k]).abs() < 1e-4));
    // 3 つ・範囲によって 1 つ・1 つだけ
    assert!(kind(&["sigma ∈ℂ", "@within(sigma)abs( sigma )<=2", "Q( sigma )=( sigma ^(3), sigma ^(6))"], &[], 4).unwrap().contains("ふつう 3 個"));
    for one in ["( sigma ^(2), sigma ^(3))", "( sigma , sigma ^(2))"] {
        assert!(!kind(&["sigma ∈ℂ", &format!("Q( sigma )={one}")], &[], 4).unwrap().contains("元の σ"), "{one}");
    }
    assert!(!kind(&["sigma ∈ℂ", "@within(sigma)abs( sigma -2)<=1", rows[2]], &[], 4).unwrap().contains("元の σ"), "−σ が範囲の外");
}

#[test]
fn an_integral_over_a_real_letter_with_a_complex_one() {
    for (rows, want) in [
        (vec!["z∈ℂ", "h(z)=@int(r,0,1)((r+z))", "h(1+2i)"], C::new(1.5, 2.0)),
        (vec!["z∈ℂ", "h(z)=@int(r,0,1)((r+z))", "h(i)-1/2"], C::new(0.0, 1.0)),
        (vec!["z∈ℂ", "r∈ℝ", "h(z)=@int(r,0,1)(e^(rz))", "h(i pi)"], C::new(0.0, 2.0 / PI)),
    ] {
        let mut own = [rows[rows.len() - 1].to_string()];
        let _d = graph_core::generic::install(&rows.join("\n"), &mut own, &Params::new()).unwrap();
        let got = graph_core::equation::eval_constant_complex(&own[0], &Params::new()).unwrap();
        assert!((got - want).norm() < 1e-9, "{rows:?}: {got}");
    }
}

// ---- 自分の例: 正しい式と間違った式の対 ----

type Map = fn(C) -> Vec<f64>;

#[test]
fn own_examples_agree_with_the_right_formula_only() {
    // (範囲, 成分, 正しい式, 間違った式, σ の面積)
    let cases: [(&str, &str, Map, Map, f64); 17] = [
        ("abs(p)<=1", "(p,p^(3))", |z| split(&[z, z.powu(3)]), |z| split(&[z, z.powu(2)]), PI),
        ("abs(p)<=1", "(p,conj(p))", |z| split(&[z, z.conj()]), |z| split(&[z, z]), PI),
        ("abs(p)<=1", "(ip,p)", |z| split(&[C::new(-z.im, z.re), z]), |z| split(&[z, z]), PI),
        ("abs(p)<=1", "(p,abs(p)^(2))", |z| vec![z.re, z.im, z.norm_sqr()], |z| vec![z.re, z.im, z.norm()], PI),
        ("abs(p-1)<=1/2", "(p,1/p)", |z| split(&[z, 1.0 / z]), |z| split(&[z, 1.0 / z.conj()]), PI / 4.0),
        ("abs(p+i)<=1", "(p,p^(2)-1)", |z| split(&[z, z * z - 1.0]), |z| split(&[z, z * z + 1.0]), PI),
        ("0<= Re p<=1,0<= Im p<=2", "(p,exp(p))", |z| split(&[z, z.exp()]), |z| split(&[z, C::new(z.re.exp(), 0.0)]), 2.0),
        ("0<= Re p<=1,0<= Im p<=2", "(sin(p),cos(p))", |z| split(&[z.sin(), z.cos()]), |z| split(&[z.cos(), z.sin()]), 2.0),
        ("0<= Im p<=1", "(p,p+conj(p))", |z| vec![z.re, z.im, 2.0 * z.re], |z| vec![z.re, z.im, 2.0 * z.im], 4.0),
        ("1/2<= abs(p)<=1", "(p,p/ abs(p))", |z| split(&[z, z / z.norm()]), |z| split(&[z, z]), 0.75 * PI),
        ("abs(p)<=1, Re p>=0", "(p^(2),p)", |z| split(&[z * z, z]), |z| split(&[z, z * z]), PI / 2.0),
        ("abs(p)<=1,abs(p-1)<=1", "(p,2p)", |z| split(&[z, 2.0 * z]), |z| split(&[z, 3.0 * z]), 2.0 * PI / 3.0 - 0.75_f64.sqrt()),
        ("abs(p-1)<=abs(p+1),abs(p)<=1", "(p,p^(2))", |z| split(&[z, z * z]), |z| split(&[z, -z * z]), PI / 2.0),
        ("abs(p)<=1, Im p>= Re p", "(p,(1+i)p)", |z| split(&[z, C::new(1.0, 1.0) * z]), |z| split(&[z, C::new(1.0, -1.0) * z]), PI / 2.0),
        ("abs(p)>=1,abs( Re p)<=1/2,0< Im p<=2", "(p,-1/p)", |z| split(&[z, -1.0 / z]), |z| split(&[z, 1.0 / z]), 2.0 - 0.956_611_477_5),
        ("abs(p)<=b", "(p,bp)", |z| split(&[z, 1.5 * z]), |z| split(&[z, z]), 2.25 * PI),
        ("abs(p)<=1", "( Re p, Im (p^(2)), arg(p+3))", |z| vec![z.re, 2.0 * z.re * z.im, (z + 3.0).arg()], |z| vec![z.re, (z * z).re, 0.0], PI),
    ];
    for (span, body, right, wrong, area) in cases {
        let dims = right(C::new(0.3, 0.4)).len();
        let rows = ["p∈ℂ".to_string(), format!("@within(p){span}"), format!("S(p)={body}")];
        let rows: Vec<&str> = rows.iter().map(String::as_str).collect();
        let axes = if dims == 3 { XYZ } else { XYW };
        let s = draw(&rows, &[("b", 1.5)], dims, axes);
        assert!(s.off(axes, &right) < 1e-4, "{span} {body}: {}", s.off(axes, &right));
        // 4 つの座標のどれかで違う
        let other = if dims == 3 { XYZ } else { [2, 1, 3] };
        let t = draw(&rows, &[("b", 1.5)], dims, other);
        assert!(s.off(axes, &wrong).max(t.off(other, &wrong)) > 1e-2, "間違った式: {span} {body}");
        near(&format!("{span} の面積"), s.area(), area, 0.012 * area.max(1.0));
    }
}

#[test]
fn a_circle_or_a_line_of_parameters_is_a_curve() {
    for (span, right) in [("abs( sigma )=1", 1.0), ("abs( sigma )=1,0<= arg( sigma )<= pi", 1.0)] {
        let s = draw(&["sigma ∈ℂ", &format!("@within(sigma){span}"), "Q( sigma )=( sigma , sigma ^(2))"], &[], 4, XYZ);
        assert!(s.kind.contains("曲線"), "{}", s.kind);
        for p in s.at.iter().filter(|p| p[0].is_finite()) {
            near(span, p[0].hypot(p[1]), right, 1e-5);
            near("Re σ²", p[2], p[0] * p[0] - p[1] * p[1], 1e-5);
        }
    }
    let s = draw(&["sigma ∈ℂ", "@within(sigma) Im sigma =1", "Q( sigma )=( sigma , sigma ^(2))"], &[], 4, XYZ);
    assert!(s.at.iter().filter(|p| p[0].is_finite()).all(|p| (p[1] - 1.0).abs() < 1e-6 && (p[2] - p[0] * p[0] + 1.0).abs() < 1e-5));
}

#[test]
fn a_slider_named_like_a_parameter_keeps_its_value() {
    for n in ["t", "u", "v", "t_1", "a"] {
        let name = n.replace('_', "");
        let s = draw(&["sigma ∈ℂ", &format!("Q( sigma )=( sigma ,{n}* sigma ^(2))")], &[(&name, 0.5)], 4, XYW);
        assert!(s.off(XYW, &|z| split(&[z, 0.5 * z * z])) < 1e-5, "{n}");
    }
}

#[test]
fn what_cannot_be_drawn_says_why() {
    for (rows, why) in [
        (vec!["sigma ∈ℂ", "Q( sigma )=( sigma ,t)"], "t の属する所が決まっていません"),
        (vec!["sigma ∈ℂ", "Q( sigma )=( sigma ,x)"], "x の属する所が決まっていません"),
        (vec!["(n,s)∈ℤ×ℂ", "Q(n,s)=(s,s+n)"], "整数の文字です"),
        (vec!["(s,r)∈ℂ×ℝ", "Q(s,r)=(s,r/s)"], "s = 0 で値が無限大になる"),
        (vec!["sigma ∈ℂ", "@within(sigma) sigma <=1", "Q( sigma )=( sigma , sigma ^(2))"], "複素数には大小がありません"),
        (vec!["sigma ∈ℂ", "@within(sigma)abs( sigma )<=1,abs( sigma )>=2", "Q( sigma )=( sigma , sigma ^(2))"], "当てはまる点がありません"),
        (vec!["sigma ∈ℂ", "@within(sigma)abs( sigma )<=-1", "Q( sigma )=( sigma , sigma ^(2))"], "当てはまる点がありません"),
        (vec!["@declared(a)t∈ℂ", "@declared(b)t∈ℝ", "Q(t)=(t,t^(2))"], "食い違っています"),
    ] {
        let e = kind(&rows, &[], 6).expect_err(rows[rows.len() - 1]);
        assert!(e.contains(why), "{rows:?}: {e}");
    }
    // 決まっていないスライダーは、今までどおり名前を言う（画面の「スライダーを追加」）
    let e = kind(&["sigma ∈ℂ", "Q( sigma )=( sigma ,a sigma )"], &[], 4).unwrap_err();
    assert!(e.contains("変数 'a'"), "{e}");
}

#[test]
fn rows_that_are_not_images_of_complex_letters_do_not_change() {
    // 実数・数の値の関数・宣言の無い行・スライダーの σ
    for (rows, sliders, want) in [
        (vec!["t∈ℝ", "Q(t)=(t,t^(2))"], vec![], "曲線"),
        (vec!["z∈ℂ", "f(z)=z^(2)"], vec![], "f の定義"),
        (vec!["Q( sigma )=( sigma , sigma ^(2))"], vec![], "曲線 Q(t)"),
        (vec!["z∈ℂ", "P(u,v)=(u,v,uv)"], vec![], "曲面 P(u, v)"),
        (vec!["sigma ∈ℂ", "( sigma , sigma ^(2))"], vec![("sigma", 1.0)], ""),
    ] {
        let k = kind(&rows, &sliders, 4).unwrap();
        assert!(k.contains(want) && !k.contains("Re"), "{rows:?}: {k}");
    }
}

#[test]
fn a_picked_point_reads_the_complex_parameter() {
    let rows = ["sigma ∈ℂ", "@within(sigma)abs( sigma )<=2", "Q( sigma )=( Re sigma , Im sigma , abs( sigma )^(2))"];
    definitions(&rows.join("\n"));
    let got = pick_onto(rows[2], "", &[], "t,u,v", &[0.0, 1.0, 0.0, 1.0, 0.0, 1.0], 3, &[0, 1, 2], &[0.0; 3], &[0.0; 10], &[0.0; 5], 0.0, false, 10.0, &[1.0, -0.5, 1.25], 0.05);
    assert_eq!(pick_vars(), "Re σ,Im σ");
    assert_eq!(got.len(), 6, "{got:?}");
    near("Re σ", got[4], 1.0, 1e-3);
    near("Im σ", got[5], -0.5, 1e-3);
}

#[test]
fn a_letter_without_some_points_is_declared_for_the_figure() {
    let s = draw(&["sigma ∈ℂ∖⦃0⦄", "Q( sigma )=( sigma ,1/ sigma )"], &[], 4, XYW);
    assert!(s.off(XYW, &|z| split(&[z, 1.0 / z])) < 1e-3);
    assert!(s.kind.contains("σ = 0 は除いた点です"), "{}", s.kind);
    // 値のある点でも、除いた所には面を張らない
    let s = draw(&["sigma ∈ℂ∖⦃1,i⦄", "Q( sigma )=( sigma , sigma ^(2))"], &[], 4, XYZ);
    assert!(!s.covers(C::new(1.0, 0.0)) && !s.covers(C::new(0.0, 1.0)) && s.covers(C::new(0.5, 0.31)));
    near("2 点を除いた長方形", s.area(), 16.0, 1e-2);
    let s = draw(&["sigma ∈ℂ", "@within(sigma) sigma ≠0", "Q( sigma )=( sigma , sigma ^(2))"], &[], 4, XYZ);
    assert!(!s.covers(C::new(0.0, 0.0)));
}

#[test]
fn an_equation_with_an_integral_reads_the_declared_letter() {
    let k = |right: &str| kind(&["z∈ℂ", &format!("@int(r,0,1)((r+z)) ={right}")], &[], 3);
    let yes = k("((1)/(2))+z").unwrap();
    assert!(yes.starts_with("成り立つ（真）") && yes.contains("どの z でも"), "{yes}");
    // 名前を付けた関数を通しても同じ
    let named = kind(&["z∈ℂ", "h(z)=@int(r,0,1)((r+z))", "h(z)=((1)/(2))+z"], &[], 3).unwrap();
    assert!(named.starts_with("成り立つ（真）") && named.contains("どの z でも"), "{named}");
    let wrong = kind(&["z∈ℂ", "h(z)=@int(r,0,1)((r+z))", "h(z)=((1)/(3))+z"], &[], 3).unwrap();
    assert!(!wrong.contains("（真）"), "{wrong}");
    // 解のある等式は、真とも偽とも言わず、点を描く: ∫ = 0 は z = −1/2
    let zero = draw(&["z∈ℂ", "@int(r,0,1)((r+z)) =0"], &[], 3, XYZ);
    assert!(!zero.at.is_empty() && zero.at.iter().filter(|p| p[0].is_finite()).all(|p| (p[0] + 0.5).abs() < 1e-3 && p[1].abs() < 1e-3), "{} {:?}", zero.kind, zero.at);
    for no in ["((1)/(3))+z", "((1)/(2))+conj(z)", "((1)/(2))+ Re z"] {
        let got = k(no).unwrap_or_else(|e| e);
        assert!(!got.contains("成り立つ（真）"), "{no}: {got}");
    }
    // 実数では真でも、複素数では偽
    let got = kind(&["z∈ℂ", "@int(r,0,1)(ln(e^(z))) =z"], &[], 3).unwrap_or_else(|e| e);
    assert!(!got.contains("成り立つ（真）"), "{got}");
}

#[test]
fn a_set_written_in_one_line_is_the_same_surface() {
    let s = draw(&["⦃( sigma , sigma ^(2))∣( sigma ∈ℂ)∧(abs( sigma )<=2)⦄"], &[], 4, XYW);
    assert!(s.off(XYW, &|z| split(&[z, z * z])) < 1e-5);
    near("円板", s.area(), 4.0 * PI, 0.02);
    // 行の後ろの条件・宣言と、縦に並べた組
    for row in ["Q( sigma )= (@cases(sigma,abs( sigma )<=2),@cases(sigma ^(2),abs( sigma )<=2))", "Q( sigma )=( sigma , sigma ^(2)), sigma ∈ℂ,abs( sigma )<=2", "Q( sigma )= ⟦sigma;sigma ^(2)⟧, sigma ∈ℂ, abs( sigma )<=2"] {
        let t = draw(&["sigma ∈ℂ", row], &[], 4, XYW);
        assert_eq!(t.at, s.at, "{row}");
    }
}

/// 実数だけの宣言と、名前の無い組: a, b の動く図（z = ab の上。範囲は −2 〜 2）
#[test]
fn real_letters_move_an_unnamed_tuple() {
    let rows = ["(a,b)∈ℝ^(2)", "(a,b,a*b)"];
    let s = draw(&rows, &[], 3, [0, 1, 2]);
    assert!(s.at.len() > 100 && s.at.iter().all(|p| (p[2] - p[0] * p[1]).abs() < 1e-4), "{}", s.kind);
    let far = s.at.iter().map(|p| p[0].abs().max(p[1].abs())).fold(0.0, f64::max);
    assert!((far - 2.0).abs() < 1e-6, "{far}");
    // 1 つずつの宣言 a ∈ ℝ は「元を 1 つ選ぶ」行、u, v の組は範囲の欄のある図のまま
    for rows in [["(u,v)∈ℝ^(2)", "(u,v,u*v)"], ["(x,y)∈ℝ^(2)", "(1,2,3)"]] {
        assert!(!kind(&rows, &[], 3).unwrap_or_default().contains("宣言"), "{rows:?}");
    }
}
