//! 変数の属する所の宣言 $(z,w)\in\mathbb C^2$（docs/plan-complex-nd.md の CN6）。
//!
//! 図は画面と同じ入口（`plot`）で作り、箱の端・体積・点の座標を手計算の値と比べる。
//! 1 つ目の組（`undeclared_*`）は、宣言の無い一覧の読みを固定したもの。宣言の機能を足す前の版で通ることを確かめてある

use graph_core::equation::{rot_dims, Space};
use graph_core::eval::Params;
use graph_core::{definitions, mesh, plot, view_settings};
use num_complex::Complex64;

#[derive(Clone)]
struct Page {
    /// 一覧の行。見るのは最後の行
    rows: Vec<String>,
    params: Vec<(&'static str, f64)>,
    dims: usize,
    slice: Vec<f64>,
    flat: bool,
    /// 座標 3（4 番目）を重ねる範囲
    range: Option<[f64; 2]>,
}

#[derive(Debug)]
struct Seen {
    kind: String,
    lo: [f64; 3],
    hi: [f64; 3],
    volume: f64,
    triangles: usize,
    /// 描いた点（面なら頂点、曲線・点の行ならその点）
    points: Vec<[f64; 3]>,
    used: String,
}

fn page(rows: &[&str]) -> Page {
    Page { rows: rows.iter().map(|r| r.to_string()).collect(), params: vec![], dims: 4, slice: vec![], flat: false, range: None }
}

impl Page {
    fn dims(mut self, n: usize) -> Page {
        self.dims = n;
        self
    }
    /// 4 番目の座標の断面の値
    fn at(mut self, c: f64) -> Page {
        self.slice = vec![0.0, 0.0, 0.0, c];
        self
    }
    fn flat(mut self) -> Page {
        self.flat = true;
        self
    }
    fn stacked(mut self, lo: f64, hi: f64) -> Page {
        self.range = Some([lo, hi]);
        self
    }
    fn param(mut self, n: &'static str, v: f64) -> Page {
        self.params.push((n, v));
        self
    }
    fn slices(&self) -> Vec<f64> {
        let mut s = self.slice.clone();
        s.resize(self.dims, 0.0);
        s
    }
    fn kind(&self) -> Result<String, String> {
        let params: Params = self.params.iter().map(|(n, v)| (n.to_string(), Complex64::new(*v, 0.0))).collect();
        let mut own = [self.rows[self.rows.len() - 1].clone()];
        graph_core::equation::set_flat_view(self.flat);
        let _defs = graph_core::generic::install(&self.rows.join("\n"), &mut own, &params)?;
        let mut space = Space::basic(self.dims, [0, 1, 2], self.slices());
        if let Some([lo, hi]) = self.range {
            space.ranges[3] = Some((lo, hi));
        }
        graph_core::views::look(&own[0], &params, &space, [-3.0, 3.0, -3.0, 3.0, -3.0, 3.0], self.flat, "").map(|l| l.kind)
    }
    fn draw(&self) -> Seen {
        let src = &self.rows[self.rows.len() - 1];
        if let Err(e) = self.kind() {
            panic!("{src}: {e}");
        }
        mesh::set_fixed_timing(true);
        definitions(&self.rows.join("\n"));
        view_settings("");
        let n = self.dims;
        let m = rot_dims(n);
        let names: Vec<&str> = self.params.iter().map(|p| p.0).collect();
        let values: Vec<f64> = self.params.iter().flat_map(|p| [p.1, 0.0]).collect();
        let mut ranges = vec![f64::NAN; 2 * n];
        if let Some([lo, hi]) = self.range {
            ranges[6..8].copy_from_slice(&[lo, hi]);
        }
        let view = [-3.0, 3.0, -3.0, 3.0, -3.0, 3.0];
        let r = plot(
            src, &view, 100, 60, "t,u,v", &[0.0, 1.0, 0.0, 1.0, 0.0, 1.0], &names.join(","), &values, "", n as u32, &[0, 1, 2], &self.slices(), &ranges, "", &[], 16,
            &vec![0.0; m * (m - 1) / 2], &vec![0.0; m], 0.0, 0, false, self.flat, 1, false, 0,
        )
        .unwrap_or_else(|_| panic!("{src} が描けない"));
        let (pos, idx) = (r.positions(), r.indices());
        let at = |i: usize| -> [f64; 3] { std::array::from_fn(|k| f64::from(pos[3 * i + k])) };
        let mut points: Vec<[f64; 3]> = if idx.is_empty() { (0..pos.len() / 3).map(at).collect() } else { idx.iter().map(|i| at(*i as usize)).collect() };
        points.retain(|p| p.iter().all(|c| c.is_finite()));
        let (mut lo, mut hi) = ([f64::INFINITY; 3], [f64::NEG_INFINITY; 3]);
        for p in &points {
            for k in 0..3 {
                lo[k] = lo[k].min(p[k]);
                hi[k] = hi[k].max(p[k]);
            }
        }
        let volume = idx.chunks_exact(3).map(|f| {
            let (a, b, c) = (at(f[0] as usize), at(f[1] as usize), at(f[2] as usize));
            (a[0] * (b[1] * c[2] - b[2] * c[1]) - a[1] * (b[0] * c[2] - b[2] * c[0]) + a[2] * (b[0] * c[1] - b[1] * c[0])) / 6.0
        });
        Seen { kind: r.kind(), lo, hi, volume: volume.sum(), triangles: idx.len() / 3, points, used: r.used_params() }
    }
}

fn near(what: &str, got: f64, want: f64, tol: f64) {
    assert!((got - want).abs() <= tol, "{what}: {got}（答えは {want}）");
}

fn boxed(what: &str, s: &Seen, lo: [f64; 3], hi: [f64; 3], tol: f64) {
    for k in 0..3 {
        near(what, s.lo[k], lo[k], tol);
        near(what, s.hi[k], hi[k], tol);
    }
}

const R2: &str = "[-∞,∞]×[-∞,∞]";
/// 表示範囲の端（陰関数の格子は、範囲の少し外まで作る）
const EDGE: f64 = 3.05;

// ---- 宣言の無い一覧（宣言の機能を足す前の読み。変えない）----

#[test]
fn undeclared_w_is_the_fourth_coordinate() {
    let s = page(&["x^(2)+y^(2)+z^(2)+w^(2)=1"]).draw();
    assert_eq!(s.kind, "陰関数");
    boxed("S³ の断面", &s, [-1.0; 3], [1.0; 3], 2e-3);
    near("球の体積", s.volume, 4.0 * std::f64::consts::PI / 3.0, 0.02);
    let s = page(&["x^(2)+y^(2)+z^(2)+w^(2)=1"]).at(0.6).draw();
    boxed("w = 0.6", &s, [-0.8; 3], [0.8; 3], 2e-3);
    assert_eq!(page(&["x^(2)+y^(2)+z^(2)+w^(2)=1"]).dims(3).kind(), Err("w を使うには、次元を 4 以上にしてください".into()));
    // z・w は実数: |z|² + |w|² = 1 は z = ±1 の 2 枚（w = 0）、zw = 1 は w = 0 で空
    let s = page(&["abs(z)^(2)+ abs(w)^(2)=1"]).draw();
    boxed("|z|²+|w|²=1", &s, [-EDGE, -EDGE, -1.0], [EDGE, EDGE, 1.0], 2e-3);
    assert_eq!(page(&["zw=1"]).draw().kind, "陰関数（この断面は、表示範囲の中では空です）");
    let s = page(&["zw=1"]).at(0.5).draw();
    boxed("zw=1, w=0.5", &s, [-EDGE, -EDGE, 2.0], [EDGE, EDGE, 2.0], 2e-3);
}

#[test]
fn undeclared_w_equals_z_squared() {
    let s = page(&["w=z^(2)"]).at(2.25).draw();
    assert_eq!(s.kind, "陰関数");
    boxed("w = z²", &s, [-EDGE, -EDGE, -1.5], [EDGE, EDGE, 1.5], 2e-3);
    let s = page(&["w^(2)=z^(3)-z"]).draw();
    assert_eq!(s.kind, "陰関数");
    boxed("w² = z³ − z（w = 0）", &s, [-EDGE, -EDGE, -1.0], [EDGE, EDGE, 1.0], 2e-3);
}

#[test]
fn undeclared_numbered_w() {
    // w₁ は w、w₂ は 5 番目
    let s = page(&["w_1+x=1"]).at(0.5).draw();
    boxed("w₁ + x = 1", &s, [0.5, -EDGE, -EDGE], [0.5, EDGE, EDGE], 2e-3);
    assert_eq!(page(&["w_1+w_2=1"]).kind(), Err("w2 を使うには、次元を 5 以上にしてください".into()));
    let mut p = page(&["w_1+w_2+x=1"]).dims(5);
    p.slice = vec![0.0, 0.0, 0.0, 0.25, 0.5];
    boxed("w₁ + w₂ + x = 1", &p.draw(), [0.25, -EDGE, -EDGE], [0.25, EDGE, EDGE], 2e-3);
}

#[test]
fn undeclared_complexified_sheet() {
    // x + iw・y + iw₂ を書いた 6 次元のシート
    let s = page(&["(x+i*w)^2+y^2=1"]).dims(6).draw();
    boxed("円柱", &s, [-1.0, -1.0, -EDGE], [1.0, 1.0, EDGE], 5e-3);
    let s = page(&["(x+i*w)^2+(y+i*w_2)^2=1"]).dims(6).at(0.3).draw();
    assert_eq!(s.kind, "複素数の陰関数（Re F = Im F = 0 の曲線）");
    // x·0.3 + y·0 = 0 → x = 0、y² = 1 + 0.09
    let y = 1.09f64.sqrt();
    boxed("虚部 0.3 の断面", &s, [0.0, -y, -EDGE], [0.0, y, EDGE], 2e-3);
}

#[test]
fn undeclared_statements() {
    let says = |row: &str, want: &str| assert_eq!(page(&[row]).kind().unwrap_or_else(|e| e), want, "{row}");
    says(&format!("(1,2)∈{R2}"), "成り立つ（真）");
    says("i∈ℝ", "成り立たない（偽）");
    says("(1,i)∈ℂ^(2)", "成り立つ（真）");
    says("(1,i)∈ℝ×ℂ", "成り立つ（真）");
    says("(1,i)∈ℂ×ℝ", "成り立たない（偽）");
    says("x∈ℚ", "有理数の集合 ℚ は描けません（どの区間にも詰まっていて、線や面になりません）");
    says("x∈ℝ", "不等式の領域");
    let s = page(&["z∈⦃1,2⦄"]).draw();
    assert_eq!(s.kind, "z = f(x, y) × 2");
    boxed("z ∈ {1, 2}", &s, [-3.0, -3.0, 1.0], [3.0, 3.0, 2.0], 1e-6);
    // 決まった文字が 1 つでもあれば、所属の文
    let a = page(&["(a,2)∈ℂ^(2)"]).param("a", 1.0);
    assert_eq!(a.kind(), Ok("成り立つ（真）（a = 1 のとき）".into()));
    // x ∈ ℝ⁵ は番号の座標の宣言（numbered.rs）
    assert!(page(&["x∈ℝ^(5)"]).dims(5).kind().unwrap().starts_with("座標のベクトル x ∈ ℝ^5"));
}
