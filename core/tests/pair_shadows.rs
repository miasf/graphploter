//! 宣言した複素数の等式（実の等式 2 本の連立）の「範囲で重ねる」影。
//!
//! 座標 1 つを動かした跡は面、2 つ以上は条件の式。頂点は、消した座標を使わない式に入れて確かめる

use graph_core::equation::{coord_name, rot_dims, Space};
use graph_core::eval::Params;
use graph_core::{definitions, mesh, plot, view_settings};
use num_complex::Complex64 as C;

const ALL: [f64; 2] = [f64::NEG_INFINITY, f64::INFINITY];

struct Page<'a> {
    rows: &'a [&'a str],
    dims: usize,
    axes: [usize; 3],
    /// 動かす座標と範囲
    over: &'a [(usize, [f64; 2])],
}

struct Seen {
    kind: String,
    points: Vec<[f64; 3]>,
}

impl Page<'_> {
    fn draw(&self) -> Result<Seen, String> {
        let row = self.rows[self.rows.len() - 1];
        let view = [-3.0, 3.0, -3.0, 3.0, -3.0, 3.0];
        let params = Params::default();
        let mut own = [row.to_string()];
        {
            let _defs = graph_core::generic::install(&self.rows.join("\n"), &mut own, &params)?;
            let mut space = Space::basic(self.dims, self.axes, vec![0.0; self.dims]);
            space.param_ranges = self.over.iter().map(|(k, r)| (coord_name(*k), r[0], r[1])).collect();
            graph_core::views::look(&own[0], &params, &space, view, false, "")?;
        }
        mesh::set_fixed_timing(true);
        definitions(&self.rows.join("\n"));
        view_settings("");
        let m = rot_dims(self.dims);
        // 画面と同じく、行ごとの範囲（ℝ 全体は ±∞）は重ねる名前で渡す
        let names: Vec<String> = self.over.iter().map(|o| coord_name(o.0)).collect();
        let spans: Vec<f64> = self.over.iter().flat_map(|o| o.1).collect();
        let axes = self.axes.map(|a| a as u32);
        let r = plot(
            row, &view, 100, 60, "t,u,v", &[0.0, 1.0, 0.0, 1.0, 0.0, 1.0], "", &[], "", self.dims as u32, &axes, &vec![0.0; self.dims], &vec![f64::NAN; 2 * self.dims], &names.join(","), &spans, 16,
            &vec![0.0; m * (m - 1) / 2], &vec![0.0; m], 0.0, 0, false, false, 1, false, 0,
        )
        .map_err(|_| format!("{row} が描けない"))?;
        let (pos, idx) = (r.positions(), r.indices());
        let points = idx.iter().map(|&i| std::array::from_fn(|k| f64::from(pos[3 * i as usize + k]))).collect();
        Ok(Seen { kind: r.kind(), points })
    }
}

const C2: &str = "(x,y)∈ℂ^(2)";
const C3: &str = "(x,y,z)∈ℂ^(3)";

/// $x^2+y^2=1$ の $\operatorname{Im}y$ を動かした跡は、$\operatorname{Re}y=\pm\operatorname{Re}\sqrt{1-x^2}$ の面
#[test]
fn one_moving_coordinate_leaves_a_surface() {
    for (row, value, width) in [
        ("x^(2)+y^(2)=1", (|x: C| (C::new(1.0, 0.0) - x * x).sqrt()) as fn(C) -> C, 0.02),
        ("y=x^(2)", |x: C| x * x, 0.02),
        ("xy=1", |x: C| x.inv(), 0.05),
    ] {
        for range in [[-3.0, 3.0], ALL] {
            let s = Page { rows: &[C2, row], dims: 4, axes: [0, 1, 2], over: &[(3, range)] }.draw().unwrap_or_else(|e| panic!("{row}: {e}"));
            // y = x² は、w が等式 1 本にしか無いので、消した式の面
            assert!(row.starts_with('y') || s.kind.contains("w を動かした跡の面"), "{row}: {}", s.kind);
            assert!(s.points.len() > 2000, "{row}: {}", s.points.len());
            let mut sides = [0, 0];
            for p in &s.points {
                let y = value(C::new(p[0], p[1]));
                let gap = (p[2].abs() - y.re.abs()).abs();
                assert!(gap < width, "{row}: {p:?}、Re y = {}", y.re);
                sides[usize::from(p[2] > 0.0)] += 1;
            }
            assert!(sides[0] > 500 && sides[1] > 500, "{row}: {sides:?}");
        }
    }
}

/// 有限の範囲では、$\lvert\operatorname{Im}y\rvert\le L$ の点だけ
#[test]
fn the_range_cuts_the_surface() {
    let s = Page { rows: &[C2, "x^(2)+y^(2)=1"], dims: 4, axes: [0, 1, 2], over: &[(3, [-0.5, 0.5])] }.draw().unwrap();
    assert!(s.points.len() > 500);
    for p in &s.points {
        let x = C::new(p[0], p[1]);
        let y = (C::new(1.0, 0.0) - x * x).sqrt();
        assert!(y.im.abs() < 0.53, "{p:?}: Im y = {}", y.im);
    }
}

/// $\mathbb C^3$ の $x^2+y^2+z^2=1$: 実部を出して虚部を全部動かすと $\lvert p\rvert\ge1$、
/// $x$ と $\operatorname{Re}y$ を出して残りを全部動かすと（$z$ がいつも解けるので）全体
#[test]
fn several_moving_coordinates_become_conditions() {
    let row = "x^(2)+y^(2)+z^(2)=1";
    let real = Page { rows: &[C3, row], dims: 6, axes: [0, 2, 4], over: &[(1, ALL), (3, ALL), (5, ALL)] }.draw().unwrap_or_else(|e| panic!("{e}"));
    let radius = |p: &[f64; 3]| p.iter().map(|v| v * v).sum::<f64>().sqrt();
    let least = real.points.iter().map(radius).fold(f64::INFINITY, f64::min);
    assert!((least - 1.0).abs() < 0.02, "内の半径 {least}（{}）", real.kind);
    let whole = |rows: &[&str], over: &[(usize, [f64; 2])]| Page { rows, dims: 6, axes: [0, 1, 2], over }.draw().unwrap_or_else(|e| panic!("{e}")).kind;
    assert!(whole(&[C3, row], &[(3, ALL), (4, ALL), (5, ALL)]).contains("すべての点"));
    assert!(whole(&[C3, row], &[(4, ALL), (5, ALL)]).contains("すべての点"));
}

/// 断面だけが空なのか、どこにも点が無いのか。複素数の宣言の行は、実数の式としてでなく判定する
#[test]
fn empty_sections_say_whether_others_have_points() {
    // 軸は Re x, Re y, Im y。Im x = 0 で止めた断面
    let kind = |rows: &[&str], axes: [usize; 3]| Page { rows, dims: 4, axes, over: &[] }.draw().unwrap_or_else(|e| panic!("{e}")).kind;
    let k = kind(&[C2, "x^(2)=-1"], [0, 2, 3]);
    assert!(k.contains("空です") && k.contains("ほかの断面には点があります"), "{k}");
    // |x|² + |y|² = −1 は、どこにも無い
    let k = kind(&[C2, "abs(x)^(2)+abs(y)^(2)=-1"], [0, 1, 2]);
    assert!(!k.contains("ほかの断面には"), "{k}");
    // 実数の行: w² = x² + y² + z² + 1 は w = 0 だけ空、x² + y² + z² + w² = −1 はどこにも無い
    let k = kind(&["w^(2)=x^(2)+y^(2)+z^(2)+1"], [0, 1, 2]);
    assert!(k.contains("ほかの断面には点があります"), "{k}");
    let k = kind(&["x^(2)+y^(2)+z^(2)+w^(2)=-1"], [0, 1, 2]);
    assert!(!k.contains("ほかの断面には"), "{k}");
}

/// 1 次の等式で決まる座標を先に消し、残り 1 つを動かした跡の面にする。消した座標の範囲と、書いた不等式は、面を切り取る
#[test]
fn linear_equations_go_first_and_ranges_cut() {
    // x² + y² + z² = 1, z = −x−y ⇒ y = (−x ± √(2−3x²))/2。座標は Re x, Im x, Re y。動かすのは Im y, Re z, Im z
    let quadric = "x^(2)+y^(2)+z^(2)=1,x+y+z=0";
    let roots = |x: C| [1.0, -1.0].map(|s| (-x + s * (C::new(2.0, 0.0) - 3.0 * x * x).sqrt()) / 2.0);
    for (range, limit) in [(ALL, f64::INFINITY), ([-6.0, 6.0], 6.0), ([-0.5, 1.0], 1.0)] {
        let s = Page { rows: &[C3, quadric], dims: 6, axes: [0, 1, 2], over: &[(3, ALL), (4, range), (5, ALL)] }.draw().unwrap_or_else(|e| panic!("{range:?}: {e}"));
        assert!(s.kind.contains("を動かした跡の面"), "{}", s.kind);
        assert!(s.points.len() > 1000, "{range:?}: {}", s.points.len());
        let mut reach = [f64::INFINITY, f64::NEG_INFINITY];
        for p in &s.points {
            let x = C::new(p[0], p[1]);
            let near = roots(x).into_iter().min_by(|a, b| (a.re - p[2]).abs().total_cmp(&(b.re - p[2]).abs())).unwrap();
            // 重根の近く（√ の傾きが大きい所）だけ、丸めのずれが広がる
            assert!((near.re - p[2]).abs() < 2e-3, "{range:?}: {p:?} {near}");
            let z = -x.re - p[2];
            reach = [reach[0].min(z), reach[1].max(z)];
        }
        assert!(reach[1] <= limit + 1e-5 && reach[0] >= range[0] - 1e-5, "{range:?}: {reach:?}");
        if range == [-0.5, 1.0] {
            assert!((reach[0] + 0.5).abs() < 1e-5 && (reach[1] - 1.0).abs() < 1e-5, "{reach:?}");
        }
    }
    // 多項式でない等式でも: e^x + e^y = 1, z = x + y ⇒ Re y = ln|1 − e^x|
    let s = Page { rows: &[C3, "e^(x)+e^(y)=1,z=x+y"], dims: 6, axes: [0, 1, 2], over: &[(3, [-3.0, 3.0]), (4, [-6.0, 6.0]), (5, [-6.0, 6.0])] }.draw().unwrap();
    assert!(s.points.len() > 1000, "{}", s.kind);
    for p in &s.points {
        let want = (C::new(1.0, 0.0) - C::new(p[0], p[1]).exp()).norm().ln();
        assert!((want - p[2]).abs() < 1e-3 * (1.0 + (-want).exp()), "{p:?} {want}");
    }
    // 書いた不等式 |x| ≤ 3/2 の縁は、円の上
    let s = Page { rows: &[C2, "x^(2)+y^(2)=1,abs(x)<=3/2"], dims: 4, axes: [0, 1, 2], over: &[(3, ALL)] }.draw().unwrap();
    let far = s.points.iter().map(|p| p[0].hypot(p[1])).fold(0.0, f64::max);
    let rim = s.points.iter().filter(|p| (p[0].hypot(p[1]) - 1.5).abs() < 1e-5).count();
    assert!((far - 1.5).abs() < 1e-5 && rim > 100, "{far} {rim}（{}）", s.kind);
}

/// 等式が 4 本以上の連立の点（座標 3 つより多い）: 全部を満たす点だけ
#[test]
fn more_equations_than_coordinates() {
    let points = |rows: &[&str], dims: usize| {
        let row = rows[rows.len() - 1];
        definitions(&rows.join("\n"));
        view_settings("");
        mesh::set_fixed_timing(true);
        let m = rot_dims(dims);
        let r = plot(
            row, &[-3.0, 3.0, -3.0, 3.0, -3.0, 3.0], 100, 60, "t,u,v", &[0.0, 1.0, 0.0, 1.0, 0.0, 1.0], "", &[], "", dims as u32, &[0, 1, 2], &vec![0.0; dims], &vec![f64::NAN; 2 * dims], "", &[], 16,
            &vec![0.0; m * (m - 1) / 2], &vec![0.0; m], 0.0, 0, false, false, 1, false, 0,
        )
        .unwrap_or_else(|_| panic!("{row} が描けない"));
        let mut at: Vec<[f64; 3]> = r.positions().chunks_exact(3).filter(|p| p[0].is_finite()).map(|p| std::array::from_fn(|k| f64::from(p[k]))).collect();
        at.dedup();
        (at, r.kind())
    };
    // 点 (1, −1, 1/2) を通る 4 つの球面
    let spheres = "x^(2)+y^(2)+z^(2)=9/4,(x-1)^(2)+y^(2)+z^(2)=5/4,x^(2)+(y+2)^(2)+z^(2)=9/4,x^(2)+y^(2)+(z-1)^(2)=9/4";
    let (at, kind) = points(&[spheres], 3);
    assert!(!at.is_empty() && at.iter().all(|p| [1.0, -1.0, 0.5].iter().zip(p).all(|(a, b)| (a - b).abs() < 1e-5)), "{kind}: {at:?}");
    // 1 つの半径だけ違えば、点は無い
    let (at, kind) = points(&[&spheres.replace("=5/4", "=6/4")], 3);
    assert!(at.is_empty() && !kind.contains("だけ"), "{kind}: {at:?}");
    // ℂ³ の曲線の、実の断面でない所: Im y = Re z = Im z = 0 で x²+y² = 1, x+y = 0 ⇒ x = ±1/√2
    let (at, kind) = points(&[C3, "x^(2)+y^(2)+z^(2)=1,x+y+z=0"], 6);
    let r = 0.5f64.sqrt();
    assert!(at.iter().all(|p| (p[0].abs() - r).abs() < 1e-5 && p[1].abs() < 1e-5 && (p[0] + p[2]).abs() < 1e-5), "{kind}: {at:?}");
    assert!([r, -r].iter().all(|x| at.iter().any(|p| (p[0] - x).abs() < 1e-5)), "{kind}: {at:?}");
}
