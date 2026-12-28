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
        Seen { kind: r.kind(), lo, hi, volume: volume.sum(), points, used: r.used_params() }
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
    assert_eq!(page(&["zw=1"]).draw().kind, "陰関数（この断面は、表示範囲の中では空です）（ほかの断面には点があります）");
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
    // 3 次元の表示では、複素数 z・w の文として答える（図は無い）
    assert!(page(&["w^(2)=z^(3)-z"]).dims(3).kind().unwrap().starts_with("いつでも成り立つ式ではありません（偽）。反例: w = "));
    boxed("w² = z³ − z（w = 0）", &s, [-EDGE, -EDGE, -1.0], [EDGE, EDGE, 1.0], 2e-3);
}

/// 座標の名前だけの式は、次元が足りれば図形。3 次元のシートでは、答えの後ろで案内する
#[test]
fn a_row_of_coordinates_only_tells_the_dimension() {
    let hint = "図形として見るには、次元を 4 にしてください";
    for row in ["w^(2)=1", "w^(2)=z", "abs(w-1/3)=0", "max(0,abs(w)-1)=0"] {
        let k = page(&[row]).dims(3).kind().unwrap();
        assert!(k.starts_with("いつでも成り立つ式ではありません（偽）。反例: ") && k.contains(hint), "{row}: {k}");
        let k = page(&[row]).kind().unwrap();
        assert!(!k.contains("いつでも") && !k.contains("次元を"), "{row}: {k}");
    }
    // 宣言した文字・スライダーの文字・複素数の式では言わない
    for rows in [&["w∈ℂ", "w^(2)=1"][..], &["w∈ℝ", "w^(2)=1"][..], &["abs(conj(w))=2"][..], &["z^(2)=1"][..]] {
        if let Ok(k) = page(rows).dims(3).kind() {
            assert!(!k.contains("次元を"), "{rows:?}: {k}");
        }
    }
    let k = page(&["w^(2)=1"]).dims(3).param("w", 1.0).kind();
    assert!(k.as_ref().map_or(true, |k| !k.contains("次元を")), "{k:?}");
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

// ---- 段 1: 宣言が 1 つの一覧 ----

const C2: &str = "(z,w)∈ℂ^(2)";
const BALL: f64 = 4.0 * std::f64::consts::PI / 3.0;

fn c(re: f64, im: f64) -> Complex64 {
    Complex64::new(re, im)
}

fn fails(p: &Page, words: &[&str]) {
    let e = p.kind().expect_err(&p.rows.join(" ; "));
    for w in words {
        assert!(e.contains(w), "{}: 「{e}」に「{w}」がない", p.rows.join(" ; "));
    }
}

/// 図の点（Re z, Im z, Re w、断面の値 Im w）が、どれも式を満たすか
fn satisfies(p: &Page, f: impl Fn(Complex64, Complex64) -> Complex64) {
    let s = p.draw();
    assert!(s.points.len() > 40, "{:?}: 点が {} 個", p.rows, s.points.len());
    let hidden = p.slices().get(3).copied().unwrap_or(0.0);
    for q in &s.points {
        let v = f(c(q[0], q[1]), c(q[2], hidden));
        assert!(v.norm() < 0.03, "{:?}: 点 {q:?} で {v}", p.rows);
    }
}

#[test]
fn declaration_rows_say_what_they_fix() {
    let says = |row: &str, want: &str| assert_eq!(page(&[row]).kind().unwrap_or_else(|e| e), want, "{row}");
    says(C2, "z, w は複素数。この一覧の行で使います");
    says("(z,w)∈ℂ×ℂ", "z, w は複素数。この一覧の行で使います");
    says("(z,w)∈(ℂ×ℂ)", "z, w は複素数。この一覧の行で使います");
    says("z,w∈ℂ", "z, w は複素数。この一覧の行で使います");
    says("z∈ℂ", "z は複素数。この一覧の行で使います");
    says("(x,y,z,w)∈ℝ^(4)", "x, y, z, w は実数。この一覧の行で使います");
    says(&format!("(x,y)∈{R2}"), "x, y は実数。この一覧の行で使います");
    says("(z,t)∈ℂ×ℝ", "z は複素数、t は実数。この一覧の行で使います");
    says("z∈ℂ, t∈ℝ", "z は複素数、t は実数。この一覧の行で使います");
    says(&format!("(x,y,z)∈{R2}×ℂ"), "z は複素数、x, y は実数。この一覧の行で使います");
    says("(z_1,z_2)∈ℂ^(2)", "z₁, z₂ は複素数。この一覧の行で使います");
    says("( {zeta} , {eta} )∈ℂ^(2)", "ζ, η は複素数。この一覧の行で使います");
    // 似ているが宣言でない・合わない行
    says("(1,z)∈ℂ^(2)", "不等式の領域");
    says("(z,w)∈ℂ^(3)", "(z, w) ∈ ℂ³ は、文字が 2 個、台の成分が 3 個で合いません");
    says("(z,w,v)∈ℂ^(2)", "(z, w, v) ∈ ℂ² は、文字が 3 個、台の成分が 2 個で合いません");
    assert!(page(&["(z,w)∈ℚ×ℚ"]).kind().unwrap_or_else(|e| e).find("宣言").is_none());
    // スライダーの付いた累乗・決まった文字
    assert_eq!(page(&["(z,w)∈ℂ^(n)"]).param("n", 2.0).kind(), Ok("z, w は複素数。この一覧の行で使います".into()));
    assert!(page(&["(a,b)∈ℂ^(2)"]).param("a", 1.0).param("b", 2.0).kind().unwrap().starts_with("成り立つ（真）"));
    assert!(!page(&["(a,z)∈ℂ^(2)"]).param("a", 1.0).kind().unwrap().contains("使います"));
    assert!(!page(&["b=2+i", "(b,z)∈ℂ^(2)"]).kind().unwrap_or_else(|e| e).contains("使います"));
}

#[test]
fn sphere_in_c2() {
    let row = "abs(z)^(2)+ abs(w)^(2)=1";
    let s = page(&[C2, row]).draw();
    assert!(s.kind.starts_with("陰関数（宣言 (z, w) ∈ ℂ²: x = Re z, y = Im z, z = Re w, w = Im w。実の等式 1 つなので、ふつう 3 次元の図形"), "{}", s.kind);
    boxed("Im w = 0", &s, [-1.0; 3], [1.0; 3], 2e-3);
    near("体積", s.volume, BALL, 0.02);
    let s = page(&[C2, row]).at(0.6).draw();
    boxed("Im w = 0.6", &s, [-0.8; 3], [0.8; 3], 2e-3);
    assert!(page(&[C2, row]).at(1.2).draw().kind.contains("空"), "|Im w| > 1 では空");
    // 名前・台の書き方・行の順・数を変えて
    for (d, r, size) in [
        ("(z,w)∈ℂ×ℂ", "abs(z)^(2)+ abs(w)^(2)=4", 2.0),
        ("(a,b)∈ℂ^(2)", "abs(a)^(2)+ abs(b)^(2)=2.25", 1.5),
        ("(z_1,z_2)∈ℂ^(2)", "abs(z_1)^(2)+ abs(z_2)^(2)=1", 1.0),
        ("( {zeta} , {eta} )∈ℂ^(2)", "abs( {zeta} )^(2)+ abs( {eta} )^(2)=1", 1.0),
        ("z∈ℂ, w∈ℂ", "z* conj(z) +w* conj(w)=1", 1.0),
        ("z,w∈ℂ", "abs(z)^(2)=1- abs(w)^(2)", 1.0),
    ] {
        let s = page(&[d, r]).draw();
        assert!(s.kind.starts_with("陰関数（宣言"), "{r}: {}", s.kind);
        boxed(r, &s, [-size; 3], [size; 3], 5e-3);
        let s = page(&[r, d, r]).draw();
        boxed(r, &s, [-size; 3], [size; 3], 5e-3);
    }
    // 影: 隠れた Im w を範囲で重ねる
    let s = page(&[C2, row]).stacked(-1.0, 1.0).draw();
    assert!(s.kind.starts_with("範囲で重ねた立体"), "{}", s.kind);
    near("影の体積", s.volume, BALL, 0.05);
}

#[test]
fn complex_curves_in_c2() {
    for at in [0.0, 0.5] {
        satisfies(&page(&[C2, "w^(2)=z^(3)-z"]).at(at), |z, w| w * w - z * z * z + z);
        satisfies(&page(&[C2, "zw=1"]).at(at), |z, w| z * w - 1.0);
        satisfies(&page(&[C2, "w=z^(2)"]).at(at), |z, w| w - z * z);
        satisfies(&page(&[C2, "w=e^(z)"]).at(at), |z, w| w - z.exp());
        satisfies(&page(&[C2, "w= sin(z)"]).at(at), |z, w| w - z.sin());
        satisfies(&page(&[C2, "(z-1)(w+i)=2i"]).at(at), |z, w| (z - 1.0) * (w + c(0.0, 1.0)) - c(0.0, 2.0));
        satisfies(&page(&[C2, " conj(z) w=1"]).at(at), |z, w| z.conj() * w - 1.0);
        satisfies(&page(&[C2, "w=1/(z-1)"]).at(at), |z, w| w * (z - 1.0) - 1.0);
    }
    let k = page(&[C2, "w^(2)=z^(3)-z"]).kind().unwrap();
    assert!(k.starts_with("連立方程式の曲線（宣言") && k.contains("実の等式 2 つなので、ふつう 2 次元"), "{k}");
    // 文字の順を逆に宣言すると、軸も逆: x = Re w, y = Im w, z = Re z
    let s = page(&["(w,z)∈ℂ^(2)", "w=z^(2)"]).draw();
    assert!(s.kind.contains("x = Re w, y = Im w, z = Re z, w = Im z"), "{}", s.kind);
    for p in &s.points {
        near("w = z²（Im z = 0）", p[0], p[2] * p[2], 0.02);
        near("w = z²（Im z = 0）", p[1], 0.0, 0.02);
    }
    // 組の等式は点
    let s = page(&[C2, "(z,w)=(1+2i,-1)"]).draw();
    assert!(s.kind.contains("ふつう点"), "{}", s.kind);
    boxed("(1+2i, −1)", &s, [1.0, 2.0, -1.0], [1.0, 2.0, -1.0], 1e-6);
    // 断面に乗らない点: 解が無いとは言わない。Im w を合わせれば見える
    let p = page(&[C2, "z=2, w=i"]);
    let s = p.draw();
    assert!(s.points.is_empty() && s.kind.starts_with("連立方程式の点（この断面は、表示範囲の中では空です）"), "{}", s.kind);
    boxed("(2, i)", &p.at(1.0).draw(), [2.0, 0.0, 0.0], [2.0, 0.0, 0.0], 1e-6);
}

#[test]
fn real_coordinates_keep_the_old_reading() {
    // ℝ⁴ の宣言は、宣言の無い一覧とまったく同じ図・同じ文
    for row in ["x^(2)+y^(2)+z^(2)+w^(2)=1", "abs(z)^(2)+ abs(w)^(2)=1", "zw=1", "w=z^(2)", "w^(2)=z^(3)-z", "x^(2)+w<=1", "z∈⦃1,2⦄"] {
        for d in ["(x,y,z,w)∈ℝ^(4)", "(w,z,y,x)∈ℝ^(4)", "x,y,z,w∈ℝ"] {
            let (a, b) = (page(&[row]).at(0.5).draw(), page(&[d, row]).at(0.5).draw());
            assert_eq!((a.kind, a.points), (b.kind, b.points), "{d}: {row}");
        }
    }
}

#[test]
fn real_letters_are_not_judged_as_complex_numbers() {
    // 実数と宣言した w の等式を、w = 0.7 + 0.9i を反例にして偽と言わない（図には次元 4 が要る）
    for d in ["(x,y,z,w)∈ℝ^(4)", "w∈ℝ", "x,y,z,w∈ℝ"] {
        for row in ["w^(2)=1", "w^(2)=2w", "(w-1)(w-2)=0"] {
            fails(&page(&[d, row]).dims(3), &["w を使うには、次元を 4 以上に"]);
            page(&[d, row]).at(1.0).kind().unwrap();
        }
        // いつも成り立つ式は、次元が足りなくても真
        let k = page(&[d, "(w+1)^(2)=w^(2)+2w+1"]).dims(3).kind().unwrap();
        assert!(k.starts_with("成り立つ（真）"), "{d}: {k}");
    }
    // 宣言が無ければ、今までどおり
    assert!(page(&["w^(2)=1"]).dims(3).kind().unwrap().contains("偽"));
}

#[test]
fn a_range_in_another_row_bounds_the_declared_letter() {
    let d = "(z,t)∈ℂ×ℝ";
    // らせん: t は 3 番目の座標
    let s = page(&[d, "@within(t)0<=t<=2", "z=e^(it)"]).dims(3).draw();
    near("下の端", s.lo[2], 0.0, 1e-3);
    near("上の端", s.hi[2], 2.0, 1e-3);
    assert!(s.kind.contains("範囲の行 0 ≤ t ≤ 2 の中だけ"), "{}", s.kind);
    // 行の後ろに書いたときと同じ点
    let same = page(&[d, "z=e^(it), 0<=t<=2"]).dims(3).draw();
    assert_eq!(s.points, same.points);
    // t を使わない式には掛けない
    let (a, b) = (page(&[d, "@within(t)0<=t<=2", "abs(z)=1"]).dims(3).draw(), page(&[d, "abs(z)=1"]).dims(3).draw());
    assert_eq!((a.kind, a.points), (b.kind, b.points));
    // どの t でも成り立つ等式は、範囲があっても「真」
    assert!(page(&[d, "@within(t)0<=t<=2", "abs(e^(it))=1"]).dims(3).kind().unwrap().starts_with("成り立つ（真）"));
}

#[test]
fn products_of_real_and_complex() {
    // (z, t) ∈ ℂ × ℝ は 3 次元なので、断面でなく図の全体
    for (d, r, size) in [
        ("(z,t)∈ℂ×ℝ", "abs(z)^(2)+t^(2)=1", 1.0),
        ("(z,t)∈ℂ×ℝ", "abs(z)^(2)+t^(2)=4", 2.0),
        ("(t,z)∈ℝ×ℂ", "abs(z)^(2)+t^(2)=1", 1.0),
        ("(w,s)∈ℂ×ℝ", "w conj(w) +s^(2)=1", 1.0),
        ("z∈ℂ, t∈ℝ", "abs(z)^(2)+t^(2)=1", 1.0),
    ] {
        let s = page(&[d, r]).dims(3).draw();
        assert!(s.kind.starts_with("陰関数（宣言") && s.kind.contains("ふつう 2 次元"), "{r}: {}", s.kind);
        boxed(r, &s, [-size; 3], [size; 3], 5e-3);
        near(r, s.volume, BALL * size.powi(3), 0.05 * size.powi(3));
    }
    // 楕円体は、軸の順が分かる: t の軸だけ半分
    let s = page(&["(z,t)∈ℂ×ℝ", "abs(z)^(2)+4t^(2)=1"]).dims(3).draw();
    boxed("t は 3 番目", &s, [-1.0, -1.0, -0.5], [1.0, 1.0, 0.5], 3e-3);
    let s = page(&["(t,z)∈ℝ×ℂ", "abs(z)^(2)+4t^(2)=1"]).dims(3).draw();
    boxed("t は 1 番目", &s, [-0.5, -1.0, -1.0], [0.5, 1.0, 1.0], 3e-3);
    // らせん面でない: t = |z|² は放物面、z = e^{it} はらせん
    let s = page(&["(z,t)∈ℂ×ℝ", "t= abs(z)^(2)"]).dims(3).draw();
    assert!(s.points.iter().all(|p| (p[2] - p[0] * p[0] - p[1] * p[1]).abs() < 0.05), "放物面");
    let s = page(&["(z,t)∈ℂ×ℝ", "z=e^(it)"]).dims(3).draw();
    assert!(s.points.len() > 40 && s.points.iter().all(|p| (p[0] - p[2].cos()).abs() < 0.02 && (p[1] - p[2].sin()).abs() < 0.02), "らせん");
    // ℝ² × ℂ
    let s = page(&[&format!("(x,y,z)∈{R2}×ℂ"), "x^(2)+y^(2)+4 abs(z)^(2)=1"]).draw();
    boxed("ℝ²×ℂ", &s, [-1.0, -1.0, -0.5], [1.0, 1.0, 0.5], 3e-3);
}

#[test]
fn needs_enough_dimensions() {
    fails(&page(&[C2, "zw=1"]).dims(3), &["(z, w) ∈ ℂ²", "4 つの実の座標", "次元を 4 以上にしてください"]);
    fails(&page(&["(z_1,z_2,z_3)∈ℂ^(3)", "z_1+z_2=1"]), &["次元を 6 以上にしてください"]);
    assert!(page(&["(z_1,z_2,z_3)∈ℂ^(3)", "abs(z_1)^(2)+ abs(z_2)^(2)+ abs(z_3)^(2)=1"]).dims(6).kind().unwrap().contains("ふつう 5 次元"));
    fails(&page(&["(a,b,c,d,f,g)∈ℂ^(6)", "a=b"]), &["実の座標が 12 個"]);
    // 大きい次元の表示では、余りの座標は使わない
    let s = page(&[C2, "abs(z)^(2)+ abs(w)^(2)=1"]).dims(5).draw();
    boxed("5 次元の表示", &s, [-1.0; 3], [1.0; 3], 2e-3);
}

#[test]
fn one_complex_letter_lives_in_the_plane() {
    let z = |r: &str| page(&["z∈ℂ", r]).dims(3);
    // 空間では、柱でなく xy 平面の上の図
    let s = z("abs(z)=1").draw();
    boxed("|z| = 1", &s, [-1.0, -1.0, 0.0], [1.0, 1.0, 0.0], 5e-3);
    boxed("|z| = 1（2D）", &z("abs(z)=1").flat().draw(), [-1.0, -1.0, 0.0], [1.0, 1.0, 0.0], 5e-3);
    let s = z("abs(z-i)<=1").draw();
    boxed("円板", &s, [-1.0, 0.0, 0.0], [1.0, 2.0, 0.0], 0.03);
    for (r, lo, hi) in [("z^(2)=1", [-1.0, 0.0, 0.0], [1.0, 0.0, 0.0]), ("z^(2)=-4", [0.0, -2.0, 0.0], [0.0, 2.0, 0.0]), ("z^(4)=1", [-1.0, -1.0, 0.0], [1.0, 1.0, 0.0]), ("z=1+i", [1.0, 1.0, 0.0], [1.0, 1.0, 0.0])] {
        boxed(r, &z(r).draw(), lo, hi, 1e-6);
        boxed(r, &z(r).flat().draw(), lo, hi, 1e-6);
    }
    let s = z(" Re z=1").draw();
    boxed("Re z = 1", &s, [1.0, -EDGE, 0.0], [1.0, EDGE, 0.0], 5e-3);
}

#[test]
fn inequalities_need_real_sides() {
    let s = page(&[C2, "abs(z)^(2)+ abs(w)^(2)<=1"]).draw();
    assert!(s.kind.starts_with("不等式の領域") && s.kind.contains("ふつう 4 次元"), "{}", s.kind);
    near("球", s.volume, BALL, 0.02);
    // かつ ∧ とカンマは同じ
    let (a, b) = (page(&[C2, "abs(z)<1∧ abs(w)<2"]).draw(), page(&[C2, "abs(z)<1, abs(w)<2"]).draw());
    assert_eq!((&a.kind, a.points.len()), (&b.kind, b.points.len()));
    boxed("二重円板", &a, [-1.0, -1.0, -2.0], [1.0, 1.0, 2.0], 5e-3);
    assert!(page(&[C2, "0< Re z<1"]).kind().unwrap().starts_with("不等式の領域"));
    fails(&page(&[C2, "z<1"]), &["大小がありません", "(z, w) ∈ ℂ²"]);
    fails(&page(&[C2, "zw>=0"]), &["大小がありません"]);
    fails(&page(&[C2, "z+ conj(w) <1"]), &["大小がありません"]);
    // 実数になることが式から分かる辺は、よい
    assert!(page(&[C2, "z+ conj(z) <1"]).kind().unwrap().starts_with("不等式の領域"));
    assert!(page(&["(z,t)∈ℂ×ℝ", "t<1"]).dims(3).kind().unwrap().starts_with("不等式の領域"));
}

#[test]
fn identities_are_still_judged() {
    let kind = |r: &str| page(&[C2, r]).kind().unwrap_or_else(|e| e);
    for r in ["z* conj(z) = abs(z)^(2)", "e^(iz)= cos z+i sin z", " conj( conj(z) ) =z"] {
        assert_eq!(kind(r), page(&["z∈ℂ", r]).kind().unwrap(), "{r}");
        assert!(kind(r).starts_with("成り立つ（真）"), "{r}: {}", kind(r));
    }
    // 1 か所だけ変えた式は、恒等式でなく図になる
    for r in ["z* conj(z) = abs(z)", "e^(iz)= cos z-i sin z", " conj(z) =z"] {
        assert!(kind(r).contains("宣言 (z, w) ∈ ℂ²"), "{r}: {}", kind(r));
    }
    assert!(kind("z=z+1").starts_with("成り立たない（偽）"), "{}", kind("z=z+1"));
}

#[test]
fn definitions_and_sliders_with_a_declaration() {
    // 関数の定義の行はそのまま。その関数を使う等式は、宣言の読み
    let f = "f(z)=z^(2)+1";
    assert_eq!(page(&[C2, f]).kind(), page(&[f]).kind());
    satisfies(&page(&[C2, f, "w=f(z)"]), |z, w| w - z * z - 1.0);
    satisfies(&page(&[C2, f, "f(z)=w"]), |z, w| w - z * z - 1.0);
    let s = page(&[C2, "abs(z)^(2)+ abs(w)^(2)=r^(2)"]).param("r", 1.5).draw();
    boxed("スライダー r", &s, [-1.5; 3], [1.5; 3], 5e-3);
    assert!(s.used.split(',').any(|p| p == "r"), "{}", s.used);
    // 名前の決まっていない文字は、今までどおり足りないと言う
    fails(&page(&[C2, "abs(z)^(2)+ abs(w)^(2)=k"]), &["変数 'k'"]);
    // スライダーのある文字は宣言できないので、w の行は元の読み
    let s = page(&["(a,w)∈ℂ^(2)", "x^(2)+y^(2)+z^(2)+w^(2)=1"]).param("a", 1.0).draw();
    assert_eq!(s.kind, "陰関数");
    // 宣言した文字の間の等式 η = ζ² は、η の定義でなく曲線
    satisfies(&page(&["( {zeta} , {eta} )∈ℂ^(2)", "{eta} = {zeta} ^(2)"]), |z, w| w - z * z);
    satisfies(&page(&["( {zeta} , {eta} )∈ℂ^(2)", "{eta} = {zeta} ^(2)", "{eta} {zeta} =1"]), |z, w| w * z - 1.0);
}

#[test]
fn says_what_is_missing() {
    fails(&page(&[C2, "x+ abs(z)=1"]), &["x は宣言 (z, w) ∈ ℂ² に入っていません"]);
    fails(&page(&["z∈ℂ", "w=z^(2)"]), &["w は宣言 z ∈ ℂ に入っていません"]);
    fails(&page(&[C2, "z∈⦃1,2⦄"]), &["この形の行は"]);
    fails(&page(&[C2, "z≠0"]), &["この形の行は"]);
    // 関わらない行は、そのまま
    for r in ["y=x^(2)", "f(x)=x+1", "(1,2)∈ℂ^(2)", "i∈ℝ", "⦃z∣ abs(z)<1⦄", "x^(2)+y^(2)=1"] {
        assert_eq!(page(&[C2, r]).kind(), page(&[r]).kind(), "{r}");
    }
}

#[test]
fn inequalities_that_always_hold_are_judged_first() {
    let kind = |r: &str, n: usize| page(&[C2, r]).dims(n).kind().unwrap_or_else(|e| e);
    // 三角不等式は、宣言の無い一覧と同じ「真」（3 次元の表示でも、図のための次元を求めない）
    for r in ["abs(z+w)<=abs(z)+abs(w)", "abs(z)-abs(w)<=abs(z-w)"] {
        assert!(page(&[r]).dims(3).kind().unwrap().starts_with("成り立つ（真）"), "{r}: 元の答え");
        assert_eq!(kind(r, 3), page(&[r]).dims(3).kind().unwrap(), "{r}");
    }
    // 向き・定数を変えた、いつもは成り立たない式は、図（次元が要る）
    for r in ["abs(z+w)>=abs(z)+abs(w)", "abs(z)<=100", "abs(z)^(2)+ abs(w)^(2)<=1000000"] {
        assert!(kind(r, 3).contains("次元を 4 以上にしてください"), "{r}: {}", kind(r, 3));
        assert!(kind(r, 4).contains("宣言 (z, w) ∈ ℂ²"), "{r}: {}", kind(r, 4));
    }
    // いつも成り立つが、判定の道が知らない式は「真」と言わず、領域を描く
    assert!(kind("abs(z)^(2)+1>0", 4).contains("宣言 (z, w) ∈ ℂ²") || kind("abs(z)^(2)+1>0", 4).starts_with("成り立つ（真）"));
}

// ---- 段 2: 宣言が 2 つ以上の一覧 ----

#[test]
fn clashing_declarations_are_refused() {
    let r4 = "(x,y,z,w)∈ℝ^(4)";
    for own in ["zw=1", C2, r4] {
        fails(&page(&[C2, r4, own]), &["食い違っています", "(z, w) ∈ ℂ²", "(x, y, z, w) ∈ ℝ⁴", "メモの行"]);
    }
    // 食い違う文字を使わない行は、関わらない
    assert_eq!(page(&[C2, r4, "x^(2)+y^(2)=1"]).kind(), Ok("陰関数".into()));
    // 種類は同じでも空間が違えば、|z| = 1 の図は決まらない。片方にしか無い文字を使えば決まる
    let zt = "(z,t)∈ℂ×ℝ";
    fails(&page(&[C2, zt, "abs(z)=1"]), &["どちらの空間に描くかが決まりません"]);
    assert!(page(&[C2, zt, "abs(z)^(2)+t^(2)=1"]).kind().unwrap().contains("宣言 (z, t) ∈ ℂ × ℝ:"));
    assert!(page(&[C2, zt, "zw=1"]).kind().unwrap().contains("宣言 (z, w) ∈ ℂ²:"));
    // 同じ宣言を 2 回書いても、食い違わない
    assert!(page(&[C2, "(z,w)∈ℂ×ℂ", "zw=1"]).kind().unwrap().contains("宣言 (z, w) ∈ ℂ²:"));
    // 1 つずつの宣言は、行の使う文字だけを合わせる
    assert!(page(&["z∈ℂ", "w∈ℂ", "abs(z)=1"]).dims(3).kind().unwrap().contains("宣言 z ∈ ℂ:"));
    assert!(page(&["z∈ℂ", "w∈ℂ", "zw=1"]).kind().unwrap().contains("宣言 z ∈ ℂ、w ∈ ℂ: x = Re z, y = Im z, z = Re w, w = Im w"));
}

#[test]
fn the_chosen_group_is_named() {
    let k = page(&["@declared(楕円曲線)(z,w)∈ℂ^(2)", "zw=1"]).kind().unwrap();
    assert!(k.contains("宣言 (z, w) ∈ ℂ²（「楕円曲線」のまとまり）: x = Re z"), "{k}");
    assert_eq!(page(&["@declared(楕円曲線)(z,w)∈ℂ^(2)", C2]).kind(), Ok("z, w は複素数。このまとまりの行で使います".into()));
    // 実数のまとまりは、元の図のまま、使った宣言を書く
    let (a, b) = (page(&["zw=1"]).at(0.5).draw(), page(&["@declared(実数)(x,y,z,w)∈ℝ^(4)", "zw=1"]).at(0.5).draw());
    assert_eq!(a.points, b.points);
    assert!(b.kind.contains("「実数」のまとまり"), "{}", b.kind);
}

// ---- 整数・有理数の文字（(n, x) ∈ ℤ × ℝ）----

/// 線・点の行の、n = 縦の値ごとの横の端
fn rungs(s: &Seen) -> Vec<(i64, f64, f64)> {
    let mut out: std::collections::BTreeMap<i64, (f64, f64)> = Default::default();
    for p in &s.points {
        assert!((p[1] - p[1].round()).abs() < 1e-4, "n = {} は整数でない", p[1]);
        let e = out.entry(p[1].round() as i64).or_insert((p[0], p[0]));
        *e = (e.0.min(p[0]), e.1.max(p[0]));
    }
    out.into_iter().map(|(n, (a, b))| (n, a, b)).collect()
}

#[test]
fn whole_letters_draw_only_whole_values() {
    let want: Vec<(i64, f64, f64)> = (-2..=2).map(|n: i64| (n, -((5 - n * n) as f64).sqrt(), ((5 - n * n) as f64).sqrt())).collect();
    for d in ["(n,x)∈ℤ×ℝ", "(x,n)∈ℝ×ℤ", "(n,x)∈ℤ×[-∞,∞]"] {
        for row in ["x^(2)+n^(2)<=5", "5>=n^(2)+x^(2)"] {
            let s = page(&[d, row]).dims(3).flat().draw();
            let got = rungs(&s);
            assert_eq!(got.len(), 5, "{d}; {row}: {got:?}");
            for (g, w) in got.iter().zip(&want) {
                assert_eq!(g.0, w.0);
                near("左の端", g.1, w.1, 1e-2);
                near("右の端", g.2, w.2, 1e-2);
            }
            assert!(s.kind.contains("宣言 "), "{}", s.kind);
        }
    }
    // 集合で書いたのと同じ図
    let set = page(&["⦃(x,n)∣((x,n)∈ℝ×ℤ)∧(x^(2)+n^(2)<=5)⦄"]).dims(3).flat().draw();
    assert_eq!(page(&["(n,x)∈ℤ×ℝ", "x^(2)+n^(2)<=5"]).dims(3).flat().draw().points, set.points);
    // 名前・式を変えて。自然数は 1 から
    let s = page(&["(k,x)∈ℕ×ℝ", "x^(2)+k^(2)<=5"]).dims(3).flat().draw();
    assert_eq!(rungs(&s).iter().map(|r| r.0).collect::<Vec<_>>(), [1, 2]);
    // 範囲の行・並べた条件
    let s = page(&["(n,x)∈ℤ×ℝ", "@within(n)0<=n<=1", "x^(2)+n^(2)<=5"]).dims(3).flat().draw();
    assert_eq!(rungs(&s).iter().map(|r| r.0).collect::<Vec<_>>(), [0, 1]);
    let s = page(&["(n,x)∈ℤ×ℝ", "x^(2)+n^(2)<=5, n>=1"]).dims(3).flat().draw();
    assert_eq!(rungs(&s).iter().map(|r| r.0).collect::<Vec<_>>(), [1, 2]);
}

#[test]
fn pairs_of_whole_numbers_are_points() {
    for (d, count) in [("(m,n)∈ℤ×ℤ", 21), ("(m,n)∈ℤ^(2)", 21), ("(m,n)∈ℕ×ℕ", 3)] {
        let set = d.split_once('∈').unwrap().1.replace("ℤ^(2)", "ℤ×ℤ");
        let same = page(&[&format!("⦃(m,n)∣((m,n)∈{set})∧(m^(2)+n^(2)<=5)⦄")]).dims(3).flat().draw();
        let s = page(&[d, "m^(2)+n^(2)<=5"]).dims(3).flat().draw();
        assert_eq!(s.points, same.points, "{d}");
        let mut at: Vec<(i64, i64)> = s.points.iter().map(|p| (p[0].round() as i64, p[1].round() as i64)).collect();
        at.sort_unstable();
        at.dedup();
        assert_eq!(at.len(), count, "{d}: {at:?}");
    }
}

#[test]
fn whole_declarations_say_what_they_do() {
    assert_eq!(page(&["(n,x)∈ℤ×ℝ"]).kind(), Ok("n は整数、x は実数。この一覧の行で使います".into()));
    assert_eq!(page(&["(m,n)∈ℕ^(2)"]).kind(), Ok("m, n は自然数。この一覧の行で使います".into()));
    // 有理数は、実数の図を黙って描かない
    fails(&page(&["(q,x)∈ℚ×ℝ", "x^(2)+q^(2)<=5"]), &["q は有理数", "描いていません", "ℚ を ℝ"]);
    fails(&page(&["(n,z)∈ℤ×ℂ", "abs(z)<=n"]), &["複素数と整数"]);
    fails(&page(&["(n,x)∈ℤ×ℝ", "y<=nx"]), &["y は宣言", "入っていません"]);
}

#[test]
fn rows_that_are_not_whole_declarations_stay() {
    // 座標だけの組は格子点の図、決まった文字のある組は所属の文、1 文字は条件
    let lattice = page(&["(x,y)∈ℤ×ℤ"]).dims(3).flat();
    assert!(!lattice.kind().unwrap().contains("使います"), "{:?}", lattice.kind());
    assert!(page(&["(1,2)∈ℤ×ℝ"]).kind().unwrap().contains("真"));
    assert!(page(&["(1/2,2)∈ℤ×ℝ"]).kind().unwrap().contains("偽"));
    assert!(page(&["(n,2)∈ℤ×ℝ"]).param("n", 3.0).kind().unwrap().contains("真"));
    // 宣言の文字を使わない行・宣言に無い座標だけの式の図は同じ
    for row in ["y=x^(2)", "x^(2)+y^(2)=4", "y^(2)=4"] {
        let (a, b) = (page(&["(n,x)∈ℤ×ℝ", row]).dims(3).flat().draw(), page(&[row]).dims(3).flat().draw());
        assert_eq!((a.kind, a.points), (b.kind, b.points), "{row}");
    }
    // 格子点の行があっても、ほかの行の円板はそのまま
    let (a, b) = (page(&["(x,y)∈ℤ×ℤ", "x^(2)+y^(2)<=5"]).dims(3).flat().draw(), page(&["x^(2)+y^(2)<=5"]).dims(3).flat().draw());
    assert_eq!((a.kind, a.points), (b.kind, b.points));
}

// ---- 短い書き方の宣言（ベクトル Z ∈ ℂⁿ・組の中の e）と、写像の値の等式 ----

/// $Z\in\mathbb C^2$ は、$(p,q)\in\mathbb C^2$ と同じ図
#[test]
fn vectors_are_tuples_of_their_components() {
    let tuple = "(p,q)∈ℂ^(2)";
    for (short, long) in [
        ("@sum(j,1,2) Z_(j)^(2)=1", "p^(2)+q^(2)=1"),
        ("@norm(Z)=1", "abs(p)^(2)+abs(q)^(2)=1"),
        ("Z_(1)Z_(2)=1", "pq=1"),
        ("@sum(j,1,2) jZ_(j)=1", "p+2q=1"),
    ] {
        let (a, b) = (page(&["Z∈ℂ^(2)", short]).at(0.5).draw(), page(&[tuple, long]).at(0.5).draw());
        assert!(!b.points.is_empty(), "{long}");
        for k in 0..3 {
            near(short, a.lo[k], b.lo[k], 0.01);
            near(short, a.hi[k], b.hi[k], 0.01);
        }
    }
    assert_eq!(page(&["Z∈ℂ^(2)"]).kind(), Ok("Z₁, Z₂ は複素数。この一覧の行で使います".into()));
    // 描けない大きさは、要る実の座標の数を言う
    fails(&page(&["Z∈ℂ^(6)", "@sum(j,1,6) Z_(j)^(2)=1"]), &["ℂ⁶", "12 個"]);
    fails(&page(&["Z∈ℂ^(100)", "@sum(j,1,100) abs(Z_(j))^(2)=1"]), &["200 個"]);
}

/// 組に書いた e は文字、書いていない e はネイピア数
#[test]
fn e_in_a_tuple_is_a_letter() {
    let s = page(&["(c,d,e)∈ℝ^(3)", "c^(2)+d^(2)+e^(2)=4"]).dims(3).draw();
    boxed("半径 2 の球面", &s, [-2.0; 3], [2.0; 3], 0.02);
    let s = page(&["(a,b,c,d,e,f)∈ℝ^(6)", "a^(2)+b^(2)+c^(2)-d^(2)-e^(2)-f^(2)=1"]).dims(6).at(1.0).draw();
    boxed("d = 1 の断面は半径 √2", &s, [-(2f64.sqrt()); 3], [2f64.sqrt(); 3], 0.02);
    let s = page(&["(c,d)∈ℝ^(2)", "c^(2)+d^(2)=e"]).dims(3).flat().draw();
    near("c² + d² = e", s.hi[0], std::f64::consts::E.sqrt(), 0.01);
}

/// 別の行で決めた写像の値の等式は、その値になる点の全部
#[test]
fn fibres_of_a_defined_map() {
    let s = page(&["t∈ℂ", "P(t)=t conj(t)", "P(t)=4"]).dims(3).draw();
    boxed("|t|² = 4", &s, [-2.0, -2.0, 0.0], [2.0, 2.0, 0.0], 0.02);
    // e^t = 1 は、範囲 |Im t| ≤ 3 では t = 0 だけ
    let s = page(&["t∈ℂ", "P(t)=exp(t)", "P(t)=1"]).dims(3).draw();
    boxed("eᵗ = 1", &s, [0.0; 3], [0.0; 3], 1e-6);
    // 決める行は、定義のまま
    let kind = page(&["t∈ℂ", "P(t)=t conj(t)"]).dims(3).kind().unwrap();
    assert!(!kind.contains("写像の値"), "{kind}");
}

/// 宣言した文字が左辺の等式は、その文字の関数の定義でなく、座標の間の方程式（u·z = |z|² と読んで、違う図を描いていた）
#[test]
fn equations_solved_for_a_declared_letter() {
    // (z, u) ∈ ℂ×ℝ: x = Re z, y = Im z, z = u
    let all = |rows: &[&str], off: &dyn Fn([f64; 3]) -> f64| {
        let s = page(rows).dims(3).draw();
        assert!(s.points.len() > 100, "{rows:?}: {}", s.kind);
        let worst = s.points.iter().map(|&p| off(p).abs()).fold(0.0, f64::max);
        assert!(worst < 0.02, "{rows:?}: {worst}（{}）", s.kind);
    };
    all(&["(z,u)∈ℂ×ℝ", "u=abs(z)^2/4"], &|[x, y, u]| u - (x * x + y * y) / 4.0);
    all(&["(z,u)∈ℂ×ℝ", "u=Re(z)"], &|[x, _, u]| u - x);
    all(&["(z,s)∈ℂ×ℝ", "s=abs(z)"], &|[x, y, s]| s - x.hypot(y));
    all(&["(x,y,u)∈ℝ^(3)", "u=(x^2+y^2)/4"], &|[x, y, u]| u - (x * x + y * y) / 4.0);
    all(&["(x,y,s)∈ℝ^(3)", "s=x^2/4"], &|[x, _, s]| s - x * x / 4.0);
    // 使う行があっても、同じ等式のまま（断面 q = z² の Im q = 0 は、x = 0 か y = 0）
    let s = page(&["(z,q)∈ℂ^(2)", "q=z^2/4"]).at(0.0).draw();
    assert!(!s.points.is_empty() && s.points.iter().all(|p| (p[0] * p[1]).abs() < 0.05 && (p[2] - (p[0] * p[0] - p[1] * p[1]) / 4.0).abs() < 0.05), "{}", s.kind);
    // 宣言が無ければ、今までどおり名前の付いた式
    let s = page(&["u=(x^2+y^2)/4"]).dims(3).draw();
    assert!(s.kind.contains("u の定義"), "{}", s.kind);
}
