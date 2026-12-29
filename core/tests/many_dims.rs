//! 4 次元以上の教科書の書き方（番号の座標・座標平面の回転・単位ベクトル・頂点の集合）と、影・断面の区別。
//!
//! 図は画面と同じ入口（`plot`）で作り、箱の端・体積・点の数を、手計算の値と比べる。
//! 立方体 [-1,1]⁴ を xw で α 回すと、影の x の半幅は cos α + sin α、w = 0 の断面の半幅は 1/cos α（α ≤ 45°）。
//! 0° と 45° では 2 つの値が同じになるので、20° と 35° で見る

use graph_core::equation::{rot_dims, Space};
use graph_core::eval::Params;
use graph_core::{definitions, mesh, plot, view_settings};
use num_complex::Complex64;

const OUTLINE: u32 = 1 << 15;
const SECTION: u32 = 1 << 16;
/// 4 次元の xw の組の番号
const XW: usize = 2;

#[derive(Clone)]
struct Page {
    rows: Vec<String>,
    params: Vec<(&'static str, f64)>,
    dims: usize,
    slice: Vec<f64>,
    /// xw の角度（度）
    turn: f64,
    flags: u32,
    t: [f64; 2],
    settings: &'static str,
    flat: bool,
    /// 範囲で重ねる座標（番号・小さい端・大きい端）
    over: Vec<(usize, f64, f64)>,
}

/// 図を測ったもの
#[derive(Debug)]
struct Seen {
    kind: String,
    lo: [f64; 3],
    hi: [f64; 3],
    volume: f64,
    triangles: usize,
    /// 描いた点・線の頂点と、分野ごとの絵のデータの数
    drawn: usize,
    positions: Vec<f32>,
    /// 頂点の値（色）。頂点ごとに 3 つの並びの 1 つ目
    values: Vec<f32>,
}

fn page(rows: &[&str]) -> Page {
    Page { rows: rows.iter().map(|r| r.to_string()).collect(), params: vec![], dims: 4, slice: vec![], turn: 0.0, flags: 0, t: [-1.0, 1.0], settings: "", flat: false, over: vec![] }
}

impl Page {
    fn dims(mut self, n: usize) -> Page {
        self.dims = n;
        self
    }
    fn w(mut self, c: f64) -> Page {
        self.slice = vec![0.0, 0.0, 0.0, c];
        self
    }
    fn turn(mut self, deg: f64) -> Page {
        self.turn = deg;
        self
    }
    fn flags(mut self, f: u32) -> Page {
        self.flags = f;
        self
    }
    fn set(mut self, s: &'static str) -> Page {
        self.settings = s;
        self
    }
    /// 座標 k を a 〜 b の範囲で重ねる
    fn over(mut self, k: usize, a: f64, b: f64) -> Page {
        self.over.push((k, a, b));
        self
    }
    /// 新しく打った行（集合の読み方がこちら）
    fn typed(self) -> Page {
        self.set("line=true")
    }
    fn param(mut self, n: &'static str, v: f64) -> Page {
        self.params.push((n, v));
        self
    }
    fn space(&self) -> Space {
        let mut s = Space::basic(self.dims, [0, 1, 2], self.slices());
        s.rotation[XW] = self.turn.to_radians();
        for &(k, a, b) in &self.over {
            s.ranges[k] = Some((a, b));
        }
        s
    }
    fn slices(&self) -> Vec<f64> {
        let mut s = self.slice.clone();
        s.resize(self.dims, 0.0);
        s
    }

    /// 最後の行の種類の文か、誤りの文
    fn kind(&self) -> Result<String, String> {
        let params: Params = self.params.iter().map(|(n, v)| (n.to_string(), Complex64::new(*v, 0.0))).collect();
        let mut own = [self.rows[self.rows.len() - 1].clone()];
        let _defs = graph_core::generic::install(&self.rows.join("\n"), &mut own, &params)?;
        graph_core::views::look(&own[0], &params, &self.space(), [-3.0, 3.0, -3.0, 3.0, -3.0, 3.0], self.flat, self.settings).map(|l| l.kind)
    }

    /// 最後の行の図
    fn draw(&self) -> Seen {
        let src = &self.rows[self.rows.len() - 1];
        if let Err(e) = self.kind() {
            panic!("{src}: {e}");
        }
        mesh::set_fixed_timing(true);
        definitions(&self.rows.join("\n"));
        view_settings(self.settings);
        let n = self.dims;
        let m = rot_dims(n);
        let mut rotation = vec![0.0; m * (m - 1) / 2];
        rotation[XW] = self.turn.to_radians();
        let names: Vec<&str> = self.params.iter().map(|p| p.0).collect();
        let values: Vec<f64> = self.params.iter().flat_map(|p| [p.1, 0.0]).collect();
        let ranges: Vec<f64> = (0..7).flat_map(|_| self.t).collect();
        let mut over = vec![f64::NAN; 2 * n];
        for &(k, a, b) in &self.over {
            (over[2 * k], over[2 * k + 1]) = (a, b);
        }
        let view = [-3.0, 3.0, -3.0, 3.0, -3.0, 3.0];
        let mut r = plot(
            src, &view, 100, 60, "t,u,v,t1,t2,t3,t4", &ranges, &names.join(","), &values, "", n as u32, &[0, 1, 2], &self.slices(), &over, "", &[], 16, &rotation,
            &vec![0.0; m], 0.0, 0, false, self.flat, 1, false, self.flags,
        )
        .unwrap_or_else(|_| panic!("{src} が描けない"));
        let (pos, idx) = (r.positions(), r.indices());
        let values = r.complex_values();
        let extra = r.take_extra();
        let scene = r.take_scene_data();
        let (mut lo, mut hi) = ([f64::INFINITY; 3], [f64::NEG_INFINITY; 3]);
        let mut drawn = scene.len() / 3;
        let mut eat = |p: &[f32]| {
            if p.iter().all(|c| c.is_finite()) {
                for a in 0..3 {
                    lo[a] = lo[a].min(f64::from(p[a]));
                    hi[a] = hi[a].max(f64::from(p[a]));
                }
                true
            } else {
                false
            }
        };
        if idx.is_empty() {
            drawn += pos.chunks_exact(3).filter(|p| eat(p)).count();
        }
        drawn += extra.chunks_exact(3).filter(|p| eat(p)).count();
        scene.chunks_exact(3).for_each(|p| {
            eat(p);
        });
        let mut volume = 0.0;
        for f in idx.chunks_exact(3) {
            let p = |i: usize| -> [f64; 3] { std::array::from_fn(|k| f64::from(pos[3 * f[i] as usize + k])) };
            let (a, b, c) = (p(0), p(1), p(2));
            (0..3).for_each(|i| {
                eat(&pos[3 * f[i] as usize..3 * f[i] as usize + 3]);
            });
            volume += (a[0] * (b[1] * c[2] - b[2] * c[1]) - a[1] * (b[0] * c[2] - b[2] * c[0]) + a[2] * (b[0] * c[1] - b[1] * c[0])) / 6.0;
        }
        Seen { kind: r.kind(), lo, hi, volume, triangles: idx.len() / 3, drawn, positions: pos, values }
    }
}

fn near(what: &str, got: f64, want: f64, tol: f64) {
    assert!((got - want).abs() <= tol, "{what}: {got}（答えは {want}）");
}

/// 同じ図か（箱の端と体積）
fn same(what: &str, a: &Seen, b: &Seen) {
    for k in 0..3 {
        near(what, a.lo[k], b.lo[k], 2e-3);
        near(what, a.hi[k], b.hi[k], 2e-3);
    }
    // 同じ図形でも、√ の付いた式と二乗の式では、格子の補間の誤差が少し違う
    near(what, a.volume, b.volume, 1e-2_f64.max(2e-3 * b.volume.abs()));
}

// ---------------------------------------------------------------------------
// 1. 番号の座標
// ---------------------------------------------------------------------------

#[test]
fn numbered_coordinates_are_the_coordinates_in_order() {
    // (番号の書き方, 座標の書き方)
    let pairs = [
        (&["@sum(j,1,4) x_(j)^(2)=1"][..], "x^(2)+y^(2)+z^(2)+w^(2)=1"),
        (&["@sum(k,1,4) x_(k)^(2)<=2"], "x^(2)+y^(2)+z^(2)+w^(2)<=2"),
        (&["x_1^(2)+x_2^(2)+…+x_4^(2)=1"], "x^(2)+y^(2)+z^(2)+w^(2)=1"),
        (&["x_1^(2)+…+x_4^(2)=1"], "x^(2)+y^(2)+z^(2)+w^(2)=1"),
        (&["x_1x_2+x_2x_3+…+x_3x_4=1"], "x y+y z+z w=1"),
        (&["x_1+x_2+x_3+x_4=1"], "x+y+z+w=1"),
        (&["x_1-2x_3>=x_4"], "x-2z>=w"),
        (&["@sum(j,1,3) (x_(j)-x_(j+1))^(2)=1"], "(x-y)^(2)+(y-z)^(2)+(z-w)^(2)=1"),
        (&["@max(j∈ℤ∩[1,4]) abs(x_(j))<=1"], "max (abs(x),abs(y),abs(z),abs(w))<=1"),
        (&["@max(j; j=1,…,4) abs(x_(j))<=1"], "max (abs(x),abs(y),abs(z),abs(w))<=1"),
        (&["max (abs(x_1),…,abs(x_4))<=1"], "max (abs(x),abs(y),abs(z),abs(w))<=1"),
        (&["@min(i∈ℤ∩[1,3]) x_(i)>=0"], "min (x,y,z)>=0"),
        (&["x∈ℝ^(4)", "abs(x)^(2)=1"], "x^(2)+y^(2)+z^(2)+w^(2)=1"),
        (&["x∈ℝ^(4)", "@norm(x) =1"], "x^(2)+y^(2)+z^(2)+w^(2)=1"),
        (&["(x_1,…,x_4)∈ℝ^(4)", "@dot(x,x) =1"], "x^(2)+y^(2)+z^(2)+w^(2)=1"),
        (&["x∈ℝ^(4)", "@choicemax(j) abs(x_(j))<=1"], "max (abs(x),abs(y),abs(z),abs(w))<=1"),
        (&["x∈ℝ^(4)", "@lpnorm(x,1) <=1"], "abs(x)+abs(y)+abs(z)+abs(w)<=1"),
        (&["x∈ℝ^(4)", "@sumset(j; ⊤) x_(j)=1"], "x+y+z+w=1"),
        (&["abs(x)<=1,x_1>=0,x∈ℝ^(4)"], "x^(2)+y^(2)+z^(2)+w^(2)<=1,x>=0"),
        (&["f(x_1,x_2)=x_1^(2)+x_2^(2)", "f(x_1,x_2)=1"], "x^(2)+y^(2)=1"),
    ];
    for (rows, plain) in pairs {
        let (a, b) = (page(rows).w(0.25).draw(), page(&[plain]).w(0.25).draw());
        assert!(a.triangles > 0, "{rows:?}: 図が無い（{}）", a.kind);
        same(rows[rows.len() - 1], &a, &b);
        assert!(a.kind.contains("x₁ = x, x₂ = y"), "{rows:?}: 割り当ての説明が無い（{}）", a.kind);
    }
}

/// 宣言した x は、掛け算・集合の中でもベクトル（黙って数の x と読むと、平面・区間になる）
#[test]
fn a_declared_vector_is_a_vector_everywhere() {
    let d = "x∈ℝ^(4)";
    let pairs = [
        (&[d, "x*(1,1,1,1)=1"][..], "x+y+z+w=1"),
        (&[d, "(1,2,0,1)*x=1"], "x+2y+w=1"),
        (&[d, "a=(1,2,0,1)", "a*x=1"], "x+2y+w=1"),
        (&[d, "@dot((0,0,1,1),x) =1"], "z+w=1"),
        (&[d, "x*x=1"], "x^(2)+y^(2)+z^(2)+w^(2)=1"),
        (&[d, "abs(x-(1,0,0,0))=1"], "(x-1)^(2)+y^(2)+z^(2)+w^(2)=1"),
        (&[d, "abs(x-e_1)=1"], "(x-1)^(2)+y^(2)+z^(2)+w^(2)=1"),
        (&[d, "abs(x-e_4)=1"], "x^(2)+y^(2)+z^(2)+(w-1)^(2)=1"),
        (&[d, "⦃x∣abs(x)<=1⦄"], "x^(2)+y^(2)+z^(2)+w^(2)<=1"),
        (&[d, "S=⦃x∣abs(x)<=1⦄", "S"], "x^(2)+y^(2)+z^(2)+w^(2)<=1"),
        (&["S=⦃x∣(x∈ℝ^(4))∧(abs(x)<=1)⦄", "S"], "x^(2)+y^(2)+z^(2)+w^(2)<=1"),
        (&["⦃x∣(x∈ℝ^(4))∧(@choicemax(j) abs(x_(j))<=1)⦄"], "max (abs(x),abs(y),abs(z),abs(w))<=1"),
        (&["⦃x∣(x∈ℝ^(4))∧(@max(j∈ℤ∩[1,4]) abs(x_(j))<=1)⦄"], "max (abs(x),abs(y),abs(z),abs(w))<=1"),
        // 画面は ℝ^3 を [-∞,∞] の直積で送る
        (&["x∈[-∞,∞]×[-∞,∞]×[-∞,∞]", "abs(x)<=1"], "x^(2)+y^(2)+z^(2)<=1"),
        (&["x∈[-∞,∞]×[-∞,∞]", "abs(x)=1"], "x^(2)+y^(2)=1"),
    ];
    for (rows, plain) in pairs {
        let (a, b) = (page(rows).typed().w(0.25).draw(), page(&[plain]).typed().w(0.25).draw());
        assert!(a.triangles > 0, "{rows:?}: 図が無い（{}）", a.kind);
        same(&format!("{rows:?}"), &a, &b);
    }
    // 宣言が無ければ、{x ∣ |x| ≤ 1} は数直線の区間のまま
    assert!(page(&["⦃x∣abs(x)<=1⦄"]).typed().kind().unwrap().contains("数直線"));
    // 説明の割り当ては、使った座標まで
    for row in ["@sumset(i; 1<=i<j<=4) x_(i)x_(j)=1", "@sum(i,1,3) x_(i)x_(i+1)=1"] {
        assert!(page(&[row]).kind().unwrap().contains("x₄ = w"), "{row}");
    }
}

#[test]
fn five_and_six_dimensions_use_the_later_coordinates() {
    // w = 0.6, w₂ = 0: 半径 0.8
    let mut p = page(&["@sum(j,1,5) x_(j)^(2)=1"]).dims(5);
    p.slice = vec![0.0, 0.0, 0.0, 0.6, 0.0];
    near("5 次元の球", p.draw().hi[0], 0.8, 2e-3);
    p.slice = vec![0.0, 0.0, 0.0, 0.0, 0.6];
    near("w₂ の側", p.draw().hi[0], 0.8, 2e-3);
    let mut p = page(&["n=6", "@sum(j,1,n) x_(j)^(2)=1"]).dims(6).param("n", 6.0);
    p.slice = vec![0.0, 0.0, 0.0, 0.48, 0.0, 0.36];
    near("6 次元の球", p.draw().hi[0], 0.8, 2e-3);
}

#[test]
fn other_meanings_of_x_are_kept() {
    // x が数列・ベクトル・スライダーの名前なら、番号の座標とは読まない
    assert!(page(&["x_(n)=n", "x_1+x_2"]).kind().is_ok_and(|k| !k.contains("座標を番号")));
    // 並び x=(1,2,3) の x_1+x_2 は、その項の和 3
    assert!(page(&["x=(1,2,3)", "x_1+x_2=1"]).kind().is_ok_and(|k| k.starts_with("成り立たない（偽）")));
    for rows in [&["x_1=3", "x_1+x_2=1"][..], &["x_1+y=1"], &["x_0+x_1=1"]] {
        assert!(page(rows).kind().is_err(), "{rows:?}");
    }
    let e = page(&["x_1+x_2=1"]).param("x1", 2.0).kind().unwrap_err();
    assert!(e.contains("x2"), "{e}");
    // 宣言した一覧の x_1 = 0.5 は、スライダーでなく超平面。ほかの行の x₁ も座標のまま
    let rows = ["x∈ℝ^(4)", "x_1=0.5"];
    let s = page(&rows).draw();
    assert!((s.lo[0] - 0.5).abs() < 1e-6 && (s.hi[0] - 0.5).abs() < 1e-6 && s.hi[1] > 2.9, "{s:?}");
    same("ほかの行", &page(&["x∈ℝ^(4)", "x_1=0.5", "x_1+x_2=1"]).draw(), &page(&["x+y=1"]).draw());
    // 宣言があっても、x がふつうの座標の行は変わらない
    for plain in ["y=x^(2)", "x=1", "y=abs(x)"] {
        same(plain, &page(&["x∈ℝ^(4)", plain]).draw(), &page(&[plain]).draw());
    }
    // 宣言が無ければ、|x| = 1 は今までどおり平面 x = ±1
    near("|x| = 1", page(&["abs(x)=1"]).draw().hi[1], 3.0, 0.1);
}

#[test]
fn what_is_missing_is_said() {
    let err = |rows: &[&str]| page(rows).kind().unwrap_err();
    assert!(err(&["@choicemax(j) abs(x_(j))=1"]).contains("範囲"));
    assert!(err(&["abs(x)<=1,x_1>=0"]).contains("x ∈ ℝ^4"));
    assert!(err(&["(x_1,x_2,x_3,x_4)∈ℝ^(5)"]).contains("合いません"));
    // 11 次元からは、見る空間の次元で描く（many_axes.rs）。上限は 100
    assert!(page(&["x∈ℝ^(12)"]).kind().unwrap().contains("次元を 12 以上にしてください"));
    assert!(err(&["x∈ℝ^(101)"]).contains("100 まで"));
    // 次元の上限より大きい番号の和は、今の次元の分だけを座標にして、残りは 0 で切る（何をしたかを言う）
    assert!(page(&["@sum(j,1,12) x_(j)=1"]).kind().unwrap().contains("残りの 8 個の座標は 0"));
    // 次元が足りないときは、1 回で足りる次元を言う（画面のボタンがこの文を読む）
    let e = page(&["@sum(j,1,5) x_(j)^(2)=1"]).dims(3).kind().unwrap_err();
    assert!(e.contains("次元を 5 以上にしてください"), "{e}");
    let e = page(&["x^(2)+w^(2)+w_2^(2)=1"]).dims(3).kind().unwrap_err();
    assert!(e.contains("次元を 5 以上にしてください"), "{e}");
    let k = page(&["x∈ℝ^(5)"]).dims(3).kind().unwrap();
    assert!(k.contains("次元を 5 以上にしてください"), "{k}");
    assert!(!page(&["x∈ℝ^(4)"]).kind().unwrap().contains("次元を"));
}

/// x・y と一緒に w のある等式・不等式は 4 次元の図形。次元 3 のままでも「偽」と言わず、次元を言う
#[test]
fn a_row_with_x_and_w_asks_for_more_dimensions() {
    for (row, need) in [
        ("max (abs(x),abs(y),abs(z),abs(w))=1", 4),
        ("max (abs(x),abs(y),abs(z),abs(w))<=1", 4),
        ("abs(x)+abs(y)+abs(z)+abs(w)<=2", 4),
        ("abs(x)+abs(y)+abs(z)+abs(w)=2", 4),
        ("3>abs(y)+2abs(w)", 4),
        ("abs(x)+abs(w)>=0.01", 4),
        ("sqrt(x^2+y^2)=abs(w)", 4),
        ("abs(x)+abs(w_2)=1", 5),
        ("abs(x-w)<=1", 4),
    ] {
        let e = page(&[row]).dims(3).kind().unwrap_err();
        assert!(e.contains(&format!("次元を {need} 以上にしてください")), "{row}: {e}");
        let k = page(&[row]).dims(need).kind().unwrap();
        assert!(!k.contains("偽") && !k.contains("成り立"), "{row}: {k}");
    }
    // 文字のまま示せる恒等式・三角不等式と、z・w だけの行の真偽は今のまま
    for (row, want) in [
        ("abs(zw)=abs(z)abs(w)", "真"),
        ("abs(z+w)<=abs(z)+abs(w)", "真"),
        ("abs(xw)=abs(x)abs(w)", "真"),
        ("abs(x+w)<=abs(x)+abs(w)", "真"),
        ("abs(z+w)=abs(z)+abs(w)", "偽"),
        ("abs(zw)=abs(z)+abs(w)", "偽"),
        ("abs(z+w)<abs(z)+abs(w)", "偽"),
        ("conj(zw)=conj(z)w", "偽"),
    ] {
        let k = page(&[row]).dims(3).kind().unwrap();
        assert!(k.contains(want), "{row}: {k}");
    }
}

// ---------------------------------------------------------------------------
// 3. 影と断面
// ---------------------------------------------------------------------------

/// 立方体の 4 つの書き方（断面になるもの）
const CUBES: [&[&str]; 4] = [
    &["max (abs(x),abs(y),abs(z),abs(w))<=1"],
    &["⦃(x,y,z,w)∣(abs(x)<=1)∧(abs(y)<=1)∧(abs(z)<=1)∧(abs(w)<=1)⦄"],
    &["[-1,1]×[-1,1]×[-1,1]×[-1,1]"],
    &["x∈ℝ^(4)", "@choicemax(j) abs(x_(j))=1"],
];

#[test]
fn a_turned_cube_has_different_shadow_and_section() {
    for deg in [20.0f64, 35.0] {
        let a = deg.to_radians();
        let (shadow, section) = (a.cos() + a.sin(), 1.0 / a.cos());
        assert!(shadow - section > 0.1, "見分けられる角度で試す");
        let cube = page(&["(t_1,t_2,t_3,t_4)"]).turn(deg);
        // 影: 標本の面でも、外側の境界でも
        for flags in [0, OUTLINE] {
            let s = cube.clone().flags(flags).draw();
            near("影の x", s.hi[0], shadow, 1e-3);
            near("影の y", s.hi[1], 1.0, 1e-3);
        }
        near("影の体積", cube.clone().flags(OUTLINE).draw().volume, 8.0 * shadow, 0.02);
        // 断面: 媒介変数・不等式・集合・直積・番号の書き方で同じ
        let cut = cube.clone().flags(SECTION).draw();
        near("断面の x（媒介変数）", cut.hi[0], section, 1e-3);
        near("断面の体積（媒介変数）", cut.volume, 8.0 * section, 0.02);
        for rows in CUBES {
            let s = page(rows).typed().turn(deg).draw();
            near(rows[rows.len() - 1], s.hi[0], section, 2e-3);
            near(rows[rows.len() - 1], s.volume.abs(), 8.0 * section, 0.05);
        }
    }
}

#[test]
fn a_ball_shrinks_to_a_point_and_vanishes() {
    let forms = ["x^(2)+y^(2)+z^(2)+w^(2)=1", "x^(2)+y^(2)+z^(2)+w^(2)<=1", "@sum(j,1,4) x_(j)^(2)=1", "⦃(x,y,z,w)∣x^(2)+y^(2)+z^(2)+w^(2)<=1⦄"];
    for f in forms {
        for c in [0.0f64, 0.6, -0.8] {
            let r = (1.0 - c * c).sqrt();
            let s = page(&[f]).w(c).draw();
            near(f, s.hi[0], r, 3e-3);
            near(f, s.volume.abs(), 4.0 / 3.0 * std::f64::consts::PI * r.powi(3), 0.02);
        }
        for c in [1.0, -1.0] {
            let s = page(&[f]).w(c).draw();
            assert!(s.triangles == 0 && s.drawn > 0, "{f} w = {c}: 点が描かれていない {s:?}");
            assert!((0..3).all(|k| s.lo[k].abs() < 1e-6 && s.hi[k].abs() < 1e-6), "{f}: 点の位置 {s:?}");
            assert!(s.kind.contains("1 点 (0, 0, 0)"), "{f}: {}", s.kind);
        }
        let s = page(&[f]).w(1.25).draw();
        assert!(s.triangles == 0 && s.drawn == 0 && s.kind.contains("空です"), "{f}: {}", s.kind);
    }
    // 端を含まない球の w = 1 の断面に、点は無い
    let s = page(&["x^(2)+y^(2)+z^(2)+w^(2)<1"]).w(1.0).draw();
    assert!(s.drawn == 0 && !s.kind.contains("1 点"), "{}", s.kind);
    // 空と、描けない（誤り）は別の文
    assert!(page(&["x^(2)+y^(2)+z^(2)+w^(2)=1"]).dims(3).kind().unwrap_err().contains("次元を"));
    // もう点を描いた行に「見つかりません」と言わない
    let s = page(&["x=1,y=2,z=0.5"]).draw();
    assert!(s.drawn > 0 && !s.kind.contains("見つかりません"), "{}", s.kind);
    // 中身のある断面には何も足さない
    assert!(!page(&["x^(2)+y^(2)+z^(2)+w^(2)<=1"]).w(0.5).draw().kind.contains("断面"));
}

#[test]
fn the_shadow_of_the_sphere_is_a_full_ball() {
    // 球面の点（3 つの角）の影は半径 1 の球の中を埋める。w = 0.6 の断面は、半径 0.8 の球面
    let rows = ["(cos t_1,sin t_1 cos t_2,sin t_1 sin t_2 cos t_3,sin t_1 sin t_2 sin t_3)"];
    let mut p = page(&rows);
    p.t = [0.0, std::f64::consts::TAU];
    near("影の半径", p.draw().hi[0], 1.0, 1e-3);
    let ball = p.flags(OUTLINE).draw();
    near("影は詰まった球", ball.volume, 4.0 / 3.0 * std::f64::consts::PI, 0.05);
    let cut = page(&["x^(2)+y^(2)+z^(2)+w^(2)=1"]).w(0.6).draw();
    assert!(cut.positions.chunks_exact(3).all(|p| (p.iter().map(|c| c * c).sum::<f32>().sqrt() - 0.8).abs() < 1e-2), "断面は球面だけ");
}

// ---------------------------------------------------------------------------
// 4. 座標平面の回転
// ---------------------------------------------------------------------------

/// 不等式を範囲で重ねた影 {p ∣ ∃h (p, h) ∈ X}。体積と端を手計算の値と、同じ形の 3 次元の式と比べる
#[test]
fn inequalities_have_filled_shadows() {
    let ball = 4.0 * std::f64::consts::PI / 3.0;
    let k = |deg: f64| deg.to_radians().cos() + deg.to_radians().sin();
    for (rows, dims, turn, range, volume, reach) in [
        (&["x^2+y^2+z^2+w^2<=1"][..], 4, 0.0, [-3.0, 3.0], ball, 1.0),
        (&["1>x^2+y^2+z^2+w^2"], 4, 33.0, [-3.0, 3.0], ball, 1.0),
        // 範囲が w = 0 を含まなければ、影は小さい球
        (&["x^2+y^2+z^2+w^2<=1"], 4, 0.0, [0.6, 3.0], 0.512 * ball, 0.8),
        (&["x^2+y^2+z^2+w^2<=1,w>=0.6"], 4, 0.0, [-3.0, 3.0], 0.512 * ball, 0.8),
        (&["abs(x)+abs(y)+abs(z)+abs(w)<=2"], 4, 0.0, [-3.0, 3.0], 32.0 / 3.0, 2.0),
        // 折れ目 w = 0 が等分点に乗らない範囲でも同じ
        (&["abs(x)+abs(y)+abs(z)+abs(w)<=2"], 4, 0.0, [-0.7, 2.9], 32.0 / 3.0, 2.0),
        (&["abs(x)+abs(y)+abs(z)+abs(w)<=2"], 4, 0.0, [0.5, 2.9], 4.5, 1.5),
        (&["max(abs(x),abs(y),abs(z),abs(w))<=1"], 4, 20.0, [-3.0, 3.0], 8.0 * k(20.0), k(20.0)),
        (&["x>=-1,x<=1,y>=-1,y<=1,z>=-1,z<=1,w>=-1,w<=1"], 4, 35.0, [-3.0, 3.0], 8.0 * k(35.0), k(35.0)),
        (&["x>=0,y>=0,z>=0,w>=0,x+y+z+w<=1"], 4, 0.0, [-3.0, 3.0], 1.0 / 6.0, 1.0),
        // 放物面の内側を w で動かす: w = 1 の球がいちばん大きい
        (&["x^2+y^2+z^2<=w,w<=1"], 4, 0.0, [-3.0, 3.0], ball, 1.0),
        (&["x^2+y^2+z^2+w^2+w_2^2<=1"], 5, 0.0, [-3.0, 3.0], ball, 1.0),
    ] {
        let mut p = page(rows).dims(dims).turn(turn).over(3, range[0], range[1]);
        if dims == 5 {
            p = p.over(4, range[0], range[1]);
        }
        let seen = p.draw();
        near(&format!("{rows:?} の体積"), seen.volume, volume, 0.012 * volume.max(1.0));
        near(&format!("{rows:?} の端"), seen.hi[0], reach, 0.01);
        assert!(!seen.kind.contains("近似"), "{}", seen.kind);
    }
    // 定義のとおり（空間の集合・∃ の文）に書いても同じ影
    let shadow = page(&["max(abs(x),abs(y),abs(z),abs(w))<=1"]).turn(20.0).over(3, -3.0, 3.0).draw();
    let set = page(&["⦃(x,y,z,w)∣(abs(x)<=1)∧(abs(y)<=1)∧(abs(z)<=1)∧(abs(w)<=1)⦄"]).turn(20.0).over(3, -3.0, 3.0).draw();
    same("集合で書いた立方体", &shadow, &set);
    let shadow = page(&["abs(x)+abs(y)+abs(z)+abs(w)<=2"]).over(3, -0.7, 2.9).draw();
    let said = page(&["@exists(w,-0.7,2.9) abs(x)+abs(y)+abs(z)+abs(w)<=2"]).draw();
    same("∃ で書いた影", &shadow, &said);
    // 影と、同じ図形の断面は別のもの
    let cut = page(&["x^2+y^2+z^2+w^2<=1"]).w(0.6).draw();
    near("断面", cut.volume, 0.512 * ball, 0.05);
}

/// 影が空・縮む・決められないとき
#[test]
fn shadows_that_are_empty_or_refused() {
    for (row, range) in [("x^2+y^2+z^2+w^2<=1", [2.0, 3.0]), ("x^2+y^2+z^2+w^2<=-1", [-3.0, 3.0]), ("abs(x)+abs(w)<=1,abs(y)<=1,w>=1.5", [-3.0, 3.0])] {
        assert_eq!(page(&[row]).over(3, range[0], range[1]).draw().triangles, 0, "{row}");
    }
    // 重ねる文字を使わない行は、そのまま
    same("w を使わない", &page(&["x^2+y^2+z^2<=1"]).over(3, -3.0, 3.0).draw(), &page(&["x^2+y^2+z^2<=1"]).draw());
    // 等式と不等式が同じ w で成り立つかは、最小・最大では決まらない
    let e = page(&["x^2+y^2+z^2+w^2<=1,x=w+w^3"]).over(3, -3.0, 3.0).kind().unwrap_err();
    assert!(e.contains("断面にしてください"), "{e}");
}

/// 等式の連立の影: 重ねる文字を、片方の式から解く・差し引いて消す・整数を 1 つずつ入れる
#[test]
fn shadows_of_systems_of_equations() {
    let ball = 4.0 * std::f64::consts::PI / 3.0;
    let wide = |rows: &[&str], lo: f64, hi: f64| page(rows).over(3, lo, hi).draw();
    // w = x + y + z と解ける: 影は球面のまま（−3 ≦ x+y+z ≦ 3 に全部入る）。範囲が狭ければ、球面の一部
    let s = wide(&["x+y+z=w,x^2+y^2+z^2=1"], -3.0, 3.0);
    near("球面の端", s.hi[0], 1.0, 0.01);
    near("球面の体積", s.volume.abs(), ball, 0.05);
    let part = wide(&["x+y+z=w,x^2+y^2+z^2=1"], 0.0, 3.0);
    assert!(part.positions.chunks_exact(3).all(|p| p[0] + p[1] + p[2] > -0.05) && part.hi[0] > 0.98, "半分だけ");
    assert!(part.triangles > 100 && part.triangles < s.triangles * 3 / 4);
    // 1 次式の傾きが 1 でなくても・両方の式に w があっても
    let e = wide(&["x-y=2w+1,x^2+y^2+z^2+w^2=4"], -3.0, 3.0);
    let same_set = page(&["x^2+y^2+z^2+((x-y-1)/2)^2=4"]).draw();
    same("解いて入れた式", &e, &same_set);
    // どちらも w の 1 次式でないが、差し引けば消える: x²+w² = 1, y²+w² = 1 は |x| = |y|
    let d = wide(&["x^2+w^2=1,y^2+w^2=1"], -3.0, 3.0);
    assert!(d.triangles > 50 && d.positions.chunks_exact(3).all(|p| (p[0].abs() - p[1].abs()).abs() < 0.02 && p[0].abs() < 1.02));
    // 式の上で消せない等式 2 本は、w を動かした跡の面: どの点も、w を消した式に乗り、w の範囲の外の点は無い
    // （xw = 1, yw = 1, |w| ≦ 3 の影は、平面 x = y の全体でなく |x| ≧ 1/3 だけ）
    let on = |row: &str, off: &dyn Fn(f64, f64) -> f64, least: f64| {
        let m = wide(&[row], -3.0, 3.0);
        assert!(m.triangles > 100, "{row}: {}", m.triangles);
        let far = m.positions.chunks_exact(3).map(|p| off(p[0] as f64, p[1] as f64).abs()).fold(0.0, f64::max);
        assert!(far < 0.02, "{row}: 式からのずれ {far}");
        let near = m.positions.chunks_exact(3).map(|p| (p[0] as f64).abs()).fold(f64::INFINITY, f64::min);
        assert!((near - least).abs() < 0.03, "{row}: |x| の最小 {near}（答えは {least}）");
    };
    on("x*w=1,y*w=1", &|x, y| x - y, 1.0 / 3.0);
    on("x= sin(w),y= cos(2w)", &|x, y| y - 1.0 + 2.0 * x * x, 0.0);
    // y = 2 − 1/x² は、表示範囲の下の端 y = −3 で |x| = 1/√5
    on("x*w=1,y+w^2=2", &|x, y| (y - 2.0) * x * x + 1.0, 0.2f64.sqrt());
    // 等式と不等式: w = x の点だけが残る
    let v = wide(&["w=x,x^2+y^2+z^2+w^2<=1"], -3.0, 3.0);
    near("楕円体の体積", v.volume, ball / 2f64.sqrt(), 0.02);
    near("楕円体の端", v.hi[0], 0.5f64.sqrt(), 0.01);
    // w の無い関係は、そのまま
    let half = wide(&["w=x,x^2+y^2+z^2<=1,z>=0"], -3.0, 3.0);
    near("半分の球", half.volume, ball / 2.0, 0.03);
    near("半分の球の下", half.lo[2], 0.0, 0.01);
    // 解が範囲に無い・矛盾する: 空。同じ式を 2 つ: 1 本と同じ
    for (rows, lo, hi) in [("x+y+z=w,x^2+y^2+z^2=1", 2.0, 3.0), ("x+y=w,x+y=w+1", -3.0, 3.0), ("x^2+y^2+z^2=w^2,x^2+y^2+z^2=w^2+1", -3.0, 3.0)] {
        assert_eq!(wide(&[rows], lo, hi).triangles, 0, "{rows}");
    }
    // 少しだけ違う式は、同じと言わない（傾きだけ比例する。x² + y² + z² = w と、右の定数だけ違う式）
    assert_eq!(wide(&["x^2+y^2+z^2=w,2x^2+2y^2+2z^2=2w+0.001"], -1.0, 1.0).triangles, 0);
    near("同じ式 2 本は、1 本の影（w の範囲から半径 1 の球）と同じ", wide(&["x^2+y^2+z^2=w,2x^2+2y^2+2z^2=2w"], -1.0, 1.0).volume, ball, 0.03);
    // 消せない連立は、断る（空とは言わない）
    for row in ["x=w^3+w,x^2+y^2+z^2+w^2<=1", "x= sin(w),y>= cos(2w)"] {
        let e = page(&[row]).over(3, -3.0, 3.0).kind().unwrap_err();
        assert!(e.contains("断面にしてください"), "{row}: {e}");
    }
}

/// 整数の条件: 断面は整数の w でだけ、影は範囲の中に整数があるときだけ
#[test]
fn hidden_integers_in_sections_and_shadows() {
    let ball = 4.0 * std::f64::consts::PI / 3.0;
    let row = "x^2+y^2+z^2<=1,w∈ℤ";
    for w in [-2.0, 0.0, 1.0, 5.0] {
        near(&format!("w = {w}"), page(&[row]).w(w).draw().volume, ball, 0.05);
    }
    for w in [-0.5, 0.25, 0.999, 1.0001] {
        let s = page(&[row]).w(w).draw();
        assert!(s.triangles == 0 && s.drawn == 0 && s.kind.contains("空"), "w = {w}: {}", s.kind);
    }
    near("影", page(&[row]).over(3, -5.0, 5.0).draw().volume, ball, 0.05);
    near("端の整数も入る", page(&[row]).over(3, 0.5, 1.0).draw().volume, ball, 0.05);
    let none = page(&[row]).over(3, 0.2, 0.8).draw();
    assert!(none.triangles == 0 && none.kind.contains("空"), "{}", none.kind);
    // 大きさが w で変わる: 整数の w の中で一番大きい球（w = 1 で半径 √2。範囲は 1.9 まで）
    let r = page(&["x^2+y^2+z^2<=1+w,w∈ℤ"]).over(3, -0.5, 1.9).draw();
    near("一番大きい球", r.hi[0], 2f64.sqrt(), 0.01);
    // 等式: 平面 x = 0, 1, 2 が 3 枚
    let p = page(&["x=w,w∈ℤ"]).over(3, -0.5, 2.5).draw();
    assert!(p.triangles > 0 && p.positions.chunks_exact(3).all(|p| (p[0] - p[0].round()).abs() < 0.02 && (-0.1..2.1).contains(&p[0])));
    near("一番右の平面", p.hi[0], 2.0, 0.01);
    // 整数の条件だけ: すべての点の上に整数の w がある（範囲に整数が無ければ空）
    let all = page(&["w∈ℤ"]).over(3, -5.0, 5.0).draw();
    assert!(all.kind.contains("すべての点が入ります"), "{}", all.kind);
    let none = page(&["w∈ℤ"]).over(3, 0.2, 0.8).draw();
    assert!(none.kind.contains("空です"), "{}", none.kind);
}

/// 5 次元の、小数で書いた 2 つの隠れ軸: 0.6² + 0.8² = 1 の所で 1 点、少しでも外なら空
#[test]
fn decimal_sections_of_five_dimensions() {
    let at = |row: &str, w2: f64| {
        let mut p = page(&[row]).dims(5);
        p.slice = vec![0.0, 0.0, 0.0, 0.6, w2];
        p.draw().kind
    };
    let (closed, open, out) = ("x^2+y^2+z^2+w^2+w_2^2<=1", "x^2+y^2+z^2+w^2+w_2^2<1", "x^2+y^2+z^2+w^2+w_2^2>=1");
    for w2 in [0.8, -0.8] {
        assert!(at(closed, w2).contains("1 点 (0, 0, 0) だけ"), "{}", at(closed, w2));
        assert!(at(open, w2).contains("空です"), "{}", at(open, w2));
        assert!(at(out, w2).contains("すべての点が入ります"), "{}", at(out, w2));
    }
    for w2 in [0.81, -0.8000001, 1.0] {
        assert!(at(closed, w2).contains("空"), "{w2}: {}", at(closed, w2));
    }
    for w2 in [-0.79, 0.0, 0.5, 0.7999999] {
        assert!(!at(closed, w2).contains("空"), "{w2}: {}", at(closed, w2));
    }
}

/// 断面が表示範囲（−3 〜 3）の外にあるときは、空と言わない
#[test]
fn sections_outside_the_view_are_not_called_empty() {
    let away = "max(abs(x-w),abs(y),abs(z))<=1";
    for (row, w) in [(away, 5.0), (away, -8.0), ("(x-w)^2+y^2+z^2=1", 6.0), ("x+y+z>=w", 20.0)] {
        let s = page(&[row]).w(w).draw();
        assert!(s.triangles == 0 && s.kind.contains("この断面は、表示範囲の外にあります"), "{row} w={w}: {}", s.kind);
    }
    // 中にあるときと、本当に空のとき
    assert!(page(&[away]).w(3.5).draw().triangles > 0);
    for (row, w) in [("x^2+y^2+z^2+w^2<=1", 2.0), ("(x-10)^2+y^2+z^2+w^2=1", 3.0), ("z*w=1", 0.0)] {
        let k = page(&[row]).w(w).draw().kind;
        assert!(k.contains("空") && !k.contains("外にあります"), "{row} w={w}: {k}");
    }
}

#[test]
fn coordinate_rotations_are_matrices() {
    // 真の等式と、偽の等式を同じ数
    let truths = [
        "R_(xy)(1)R_(yz)(1)≠R_(yz)(1)R_(xy)(1)",
        "R_(xy)(1)R_(zw)(2)=R_(zw)(2)R_(xy)(1)",
        "R_(xw)(1)R_(xw)(2)=R_(xw)(3)",
        "R_(wx)(1)=R_(xw)(-1)",
        "R_(14)(1)=R_(xw)(1)",
        "R_(x_1x_4)(1)=R_(1,4)(1)",
        "R_(12)(((pi)/(2)))=⟦0,-1;1,0⟧",
        "R_(xw)(1)e_1=(cos(1),0,0,sin(1))",
        "R_(xw)(1)e_4=(-sin(1),0,0,cos(1))",
        "@det(R_(yw)(2)) =1",
    ];
    let lies = [
        "R_(xy)(1)R_(yz)(1)=R_(yz)(1)R_(xy)(1)",
        "R_(xy)(1)R_(zw)(2)≠R_(zw)(2)R_(xy)(1)",
        "R_(xw)(1)R_(xw)(2)=R_(xw)(2)",
        "R_(wx)(1)=R_(xw)(1)",
        "R_(14)(1)=R_(zw)(1)",
        "R_(x_1x_4)(1)=R_(1,4)(-1)",
        "R_(12)(((pi)/(2)))=⟦0,1;-1,0⟧",
        "R_(xw)(1)e_1=(cos(1),0,0,-sin(1))",
        "R_(xw)(1)e_4=(sin(1),0,0,cos(1))",
        "@det(R_(yw)(2)) =-1",
    ];
    for t in truths {
        let k = page(&[t]).kind().unwrap_or_else(|e| panic!("{t}: {e}"));
        assert!(k.contains("（真）"), "{t}: {k}");
    }
    for t in lies {
        let k = page(&[t]).kind().unwrap_or_else(|e| panic!("{t}: {e}"));
        assert!(k.contains("（偽）"), "{t}: {k}");
    }
}

#[test]
fn rotations_agree_with_the_display_and_with_definitions() {
    // 点の曲線を式で回したものと、表示の設定で回したもの
    let curve = "( cos t, sin t, cos 2t, sin 2t)";
    let mut turned = page(&[&format!("R_(xw)(20^(°)){curve}")]);
    let mut shown = page(&[curve]).turn(20.0);
    turned.t = [0.0, 6.0];
    shown.t = [0.0, 6.0];
    let (a, b) = (turned.draw(), shown.draw());
    assert_eq!(a.positions.len(), b.positions.len());
    assert!(a.positions.iter().zip(&b.positions).all(|(p, q)| (p - q).abs() < 1e-5 || !p.is_finite()));
    // 定義の行と、教科書の定義のまま書いた行列
    let rows = ["M=R_(xw)(1)", "M(1,2,3,4)=(cos(1)-4sin(1),2,3,sin(1)+4cos(1))"];
    assert!(page(&rows).kind().unwrap().contains("（真）"));
    let rows = ["M=R_(xy)(1)", "M(1,0,0,0)"];
    near("小さい平面の回転も、掛ける相手の大きさに", page(&rows).draw().hi[0], 1f64.cos(), 1e-6);
    // 自分で決めた R は、そちら
    assert!(page(&["R_(n)=n^(2)", "R_(3)"]).draw().hi[2] > 2.9);
    assert!(page(&["R=2", "R_(xw)(1)"]).kind().is_err());
    assert!(page(&["R_(xx)(1)"]).kind().unwrap_err().contains("平面になりません"));
}

// ---------------------------------------------------------------------------
// 5. 4 つ以上の成分の点
// ---------------------------------------------------------------------------

#[test]
fn curves_with_four_components_show_the_rest_as_color() {
    let rows = ["p(t)=( cos t, sin t, cos 2t, 2 sin 2t)"];
    let mut p = page(&rows);
    p.t = [0.0, std::f64::consts::TAU];
    let plain = p.draw();
    assert!(plain.drawn > 100 && !plain.kind.contains("色は"), "{}", plain.kind);
    let colored = p.clone().set("hiddenColor=true").draw();
    assert!(colored.kind.contains("色は w の値: 紫 −2 〜 黄 2"), "{}", colored.kind);
    same("色を付けても形は同じ", &plain, &colored);
    assert!(plain.values.is_empty());
    // 点ごとの値が、本当に w = 2 sin 2t か（x = cos t, y = sin t から 2 sin 2t = 4xy）
    assert_eq!(colored.values.len(), colored.positions.len());
    for (p, v) in colored.positions.chunks_exact(3).zip(colored.values.chunks_exact(3)) {
        assert!((v[0] - 4.0 * p[0] * p[1]).abs() < 1e-4, "{p:?} の値 {v:?}");
    }
    // 曲面も: (cos u, sin u, cos v, sin v) の w = sin v は z² + w² = 1
    let mut torus = page(&["(cos u,sin u,cos v,sin v)"]).set("hiddenColor=true");
    torus.t = [0.0, std::f64::consts::TAU];
    let s = torus.draw();
    assert_eq!(s.values.len(), s.positions.len());
    assert!(s.positions.chunks_exact(3).zip(s.values.chunks_exact(3)).all(|(p, v)| (p[2] * p[2] + v[0] * v[0] - 1.0).abs() < 1e-4));
    // 回した後の w の値: xw を 90° 回すと、w は元の x（−1〜1）
    let turned = p.clone().turn(90.0).set("hiddenColor=true").draw();
    assert!(turned.kind.contains("紫 −1 〜 黄 1"), "{}", turned.kind);
    // 3 次元の表示では付けない
    assert!(!page(&["( cos t, sin t, t)"]).dims(3).set("hiddenColor=true").draw().kind.contains("色は"));
}

// ---------------------------------------------------------------------------
// 6. 単位ベクトルと頂点の集合
// ---------------------------------------------------------------------------

#[test]
fn unit_vectors_and_vertices_are_points() {
    // (集合, 点の数)
    let sets = [
        ("⦃±e_(i)∣1<=i<=4⦄", 8),
        ("⦃±e_(k)∣k∈⦃1,2,4⦄⦄", 6),
        ("⦃e_(i)-e_(j)∣(1<=i<=4)∧(1<=j<=4)∧(i≠j)⦄", 12),
        ("⦃±e_(i)±e_(j)∣1<=i<j<=4⦄", 24),
        ("⦃±e_(i)∣i=1,…,4⦄", 8),
        ("⦃±e_1,…,±e_4⦄", 8),
        ("⦃e_1,…,e_4⦄", 4),
        ("⦃(±1,±1,±1,±1)⦄", 16),
        ("⦃(±1,0,0,∓1)⦄", 2),
        ("⦃±1⦄^(4)", 16),
        ("⦃0,±1⦄^(4)", 81),
        ("⦃-1,1⦄×⦃-1,1⦄×⦃-1,1⦄×⦃-1,1⦄", 16),
        ("⦃(1,0,0,0),(0,1,0,0)⦄∪⦃(0,0,0,1),(1,0,0,0)⦄", 3),
        ("⦃0,1⦄×⦃0,1⦄×⦃0,1⦄×⦃0,1⦄∖⦃(0,0,0,0)⦄", 15),
    ];
    for (s, n) in sets {
        let d = page(&[s]).typed().draw();
        assert!(d.kind.contains(&format!("{n} 個")) && d.drawn == n, "{s}: {} / 描いた点 {}", d.kind, d.drawn);
        // 名前を付けても同じ
        let named = page(&[&format!("A={s}"), "A"]).typed().draw();
        assert!(named.drawn == n, "A={s}: {}", named.kind);
    }
    // 条件の「かつ」は外積ではない。番号の条件を変えても
    assert_eq!(page(&["⦃e_(i)+e_(j)∣(1<=i)∧(i<j)∧(j<=5)⦄"]).typed().dims(5).draw().drawn, 10);
    // 回した頂点: x の半幅は cos 20°
    let turned = page(&["⦃R_(xw)(20^(°))e_(i)∣1<=i<=4⦄"]).typed().draw();
    assert_eq!(turned.drawn, 4);
    near("回した単位ベクトル", turned.hi[0], 20f64.to_radians().cos(), 1e-6);
    near("回した単位ベクトル", turned.lo[0], -20f64.to_radians().sin(), 1e-6);
    // スライダーは点に残る
    let p = page(&["⦃a e_(i)∣1<=i<=4⦄"]).typed();
    near("a = 2", p.clone().param("a", 2.0).draw().hi[0], 2.0, 1e-6);
    near("a = 0.5", p.param("a", 0.5).draw().hi[0], 0.5, 1e-6);
}

#[test]
fn membership_of_vertex_sets() {
    let a = "A= ⦃±e_(i)∣1<=i<=4⦄";
    for (p, yes) in [("(0,0,-1,0)", true), ("e_2", true), ("(0,1,-1,0)", false), ("(0,0,0,2)", false)] {
        let k = page(&[a, &format!("{p}∈A")]).typed().kind().unwrap();
        assert!(k.contains(if yes { "（真）" } else { "（偽）" }), "{p}: {k}");
    }
}

#[test]
fn too_many_points_are_refused_with_the_count() {
    let three = ["⦃0,1,2⦄"; 8].join("×");
    let e = page(&[&three]).typed().dims(8).kind().unwrap_err();
    assert!(e.contains("6561 個") && e.contains("4096"), "{e}");
    assert!(page(&["⦃±e_(i)∣i>=1⦄"]).typed().kind().unwrap_err().contains("範囲"));
    // 次元が足りなければ、点の数と、要る次元を言う
    let k = page(&["⦃±e_(i)∣1<=i<=4⦄"]).typed().dims(3).kind().unwrap();
    assert!(k.contains("8 個の点") && k.contains("次元を 4 にしてください"), "{k}");
}

/// 前から読めていた書き方（クラウドの全体のテストで、読み替えが先に取ってしまったもの）
#[test]
fn earlier_readings_are_not_taken() {
    // 終わりの無い列挙の ±
    assert!(page(&["A=(⦃0,±1,±2,…⦄)", "-7∈A"]).kind().unwrap().contains("（真）"));
    // {0,1}³ の e₁ は、⊕ で足すビット
    assert!(!page(&["f(x,y,z)=x∧y", "⦃v∣(v∈⦃0,1⦄^(3))∧(f(v)≠f(v⊕e_1))⦄"]).kind().unwrap_or_default().contains("単位ベクトル"));
    // 書き方の誤りの位置は、書いた行のまま
    assert_eq!(page(&["x_1+(x_2=1"]).kind(), page(&["q_1+(q_2=1"]).kind());
    // 微分方程式の状態 x₁・微分形式 dx₁
    assert!(page(&["x_1'=-@sum(k,1,2) x_(k),x_2'=1"]).kind().unwrap_err().contains("添字"));
    assert!(page(&["@intset([0,1]^(4); {form})(dx_1∧dx_2)"]).kind().unwrap_err().contains("範囲は 4 次元"));
}

#[test]
fn a_vector_equation_is_not_solved_as_a_number() {
    let solved = |src: &str, defs: &str| graph_core::exact_eval(src, defs, "", &[], "", 0.0).latex();
    assert!(solved("abs(x)=1", "abs(x)=1").contains("1"), "宣言が無ければ、数の方程式");
    for src in ["abs(x)=1", "abs(x)^(2)=1", "x_1=1"] {
        assert_eq!(solved(src, &format!("x∈ℝ^(4)\n{src}")), "", "{src}");
    }
}

#[test]
fn units_of_other_features_are_kept() {
    // 外積の e₁∧e₂ と、スライダーの e₁
    assert!(page(&["e_1∧e_2"]).kind().unwrap().contains("外積"));
    assert!(page(&["e_1+1"]).param("e1", 2.0).kind().is_ok_and(|k| !k.contains("単位ベクトル")));
}

// ---------------------------------------------------------------------------
// 因数の多い積
// ---------------------------------------------------------------------------

/// 番号の付いた積で書いた陰関数も、4 次元では w を座標と読んで、因数ごとの面で描く。
/// 前は「どの w でも成り立つか」を調べる文と読んで、20 個の因数の積の展開が終わらなかった
#[test]
fn products_of_many_factors_are_drawn_factor_by_factor() {
    let ball = |r2: f64| 4.0 / 3.0 * std::f64::consts::PI * r2.max(0.0).powf(1.5);
    let row = "@prod(k,1,20) (x^2+y^2+z^2+w^2-k/4)=0";
    for w in [0.0, 1.2] {
        let s = page(&[row]).w(w).draw();
        // 半径 √(k/4 − w²) の球面が重なる（頂点は格子の点なので、小さい球ほど体積は少し小さい）
        let want: f64 = (1..=20).map(|k| ball(f64::from(k) / 4.0 - w * w)).sum();
        assert!(s.kind.starts_with("陰関数"), "{}", s.kind);
        near("積の断面", s.volume.abs(), want, 0.02 * want);
    }
    // 外側の球面の半径は √5
    let s = page(&[row]).draw();
    (0..3).for_each(|a| near("外側の球", s.hi[a], 5f64.sqrt(), 1e-2));
    // 3 次元で w を決めていなければ、今までどおり w を文字と読む
    assert!(page(&["@prod(k,1,2) (x^2+w^2-k)=0"]).dims(3).kind().map_or(true, |k| !k.starts_with("陰関数")));
    // x, y, z も入った式は、因数が多くてもすぐに、短い式と同じ「w は使えません」（次元を上げるボタンが出る）の案内になる
    let started = std::time::Instant::now();
    let long = page(&[row]).dims(3).kind().unwrap_err();
    assert_eq!(long, page(&["x^2+y^2+z^2+w^2=1"]).dims(3).kind().unwrap_err());
    assert!(started.elapsed().as_secs() < 20, "{:?}", started.elapsed());
    // どの値でも成り立つ等式は、今までどおり恒等式と答える
    let same = page(&["@sum(k,1,3) (x+y+k*w)=3x+3y+6w"]).dims(3).kind().unwrap();
    assert!(same.contains("成り立つ（真）"), "{same}");
}

/// $x_4=\cdots=x_{100}=a$ は、残りの座標をまとめて a にした所で切る行。$\sum x_j^2=1$ の切り口は半径 $\sqrt{1-97a^2}$ の球面
#[test]
fn many_coordinates_are_cut_at_one_value() {
    let tie = "x_4=…=x_100=a";
    let at = |row: &str, a: f64| page(&[tie, row]).dims(3).param("a", a);
    for a in [0.0, 0.05, 0.1] {
        let s = at("@sum(j,1,100) x_(j)^(2)=1", a).draw();
        let r = (1.0 - 97.0 * a * a).sqrt();
        for k in 0..3 {
            near("球の半径", s.hi[k], r, 0.02);
            near("球の半径", s.lo[k], -r, 0.02);
        }
    }
    // 97 × 0.11² > 1 なら空
    assert_eq!(at("@sum(j,1,100) x_(j)^(2)=1", 0.11).draw().drawn, 0);
    let kind = at("@sum(j,1,100) x_(j)^(2)=1", 0.1).kind().unwrap();
    assert!(kind.contains("x₄ = … = x₁₀₀ = a") && !kind.contains("残りの"), "{kind}");
    // 宣言 x ∈ ℝ¹⁰⁰ のある |x| = 1 も同じ
    let s = page(&["x∈ℝ^(100)", tie, "abs(x)=1"]).dims(3).param("a", 0.1).draw();
    near("|x| = 1", s.hi[0], 0.03f64.sqrt(), 0.02);
    // 切る番号が一部なら、残りは今までどおり 0（x₄ = x₅ = 0.5 なら 半径² = 1/2）
    let s = page(&["x_4=…=x_5=0.5", "@sum(j,1,12) x_(j)^(2)=1"]).dims(3).draw();
    near("一部", s.hi[0], 0.5f64.sqrt(), 0.02);
    // 値の無い文字は、いつもの案内
    assert!(page(&[tie]).kind().unwrap_err().contains("変数 'a'"));
    // 番号の飛んだ並び・切る行の無い一覧は、今までどおり
    assert!(page(&["x_4=x_6=…=x_10=a"]).param("a", 1.0).kind().is_err());
}
