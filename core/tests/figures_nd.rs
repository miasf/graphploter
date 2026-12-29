//! 4 次元以上の図形の、教科書の書き方（名前を付けた集合・複素数の成分・ほかの文字の点・大きい番号・極端な倍率）。
//!
//! 図は画面と同じ入口（`plot`）で作り、同じ図形を座標で書いた行・手計算の値と比べる

use graph_core::equation::{rot_dims, Space};
use graph_core::eval::Params;
use graph_core::{definitions, mesh, plot, view_settings};
use num_complex::Complex64;

struct Page {
    rows: Vec<String>,
    dims: usize,
    slice: Vec<f64>,
    params: Vec<(&'static str, f64)>,
    /// 回転（2 つの座標の番号と角）
    turns: Vec<(usize, usize, f64)>,
}

struct Seen {
    kind: String,
    used: String,
    triangles: usize,
    positions: Vec<f32>,
}

impl Seen {
    fn points(&self) -> impl Iterator<Item = [f64; 3]> + '_ {
        self.positions.chunks_exact(3).filter(|p| p[0].is_finite()).map(|p| [p[0] as f64, p[1] as f64, p[2] as f64])
    }
    /// 原点からの距離の範囲
    fn radii(&self) -> (f64, f64) {
        self.points().map(|p| p.iter().map(|c| c * c).sum::<f64>().sqrt()).fold((f64::INFINITY, 0.0), |(a, b), r| (a.min(r), b.max(r)))
    }
}

fn page(dims: usize, rows: &[&str]) -> Page {
    Page { rows: rows.iter().map(|r| r.to_string()).collect(), dims, slice: vec![], params: vec![], turns: vec![] }
}

impl Page {
    fn at(mut self, k: usize, c: f64) -> Page {
        self.slice.resize(self.dims, 0.0);
        self.slice[k] = c;
        self
    }
    fn turn(mut self, i: usize, j: usize, a: f64) -> Page {
        self.turns.push((i, j, a));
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
        let _defs = graph_core::generic::install(&self.rows.join("\n"), &mut own, &params)?;
        let space = Space::basic(self.dims, [0, 1, 2], self.slices());
        graph_core::views::look(&own[0], &params, &space, [-3.0, 3.0, -3.0, 3.0, -3.0, 3.0], false, "line=true").map(|l| l.kind)
    }
    fn draw(&self) -> Seen {
        let src = &self.rows[self.rows.len() - 1];
        if let Err(e) = self.kind() {
            panic!("{src}: {e}");
        }
        mesh::set_fixed_timing(true);
        definitions(&self.rows.join("\n"));
        view_settings("line=true");
        let n = self.dims;
        let m = rot_dims(n);
        let names: Vec<&str> = self.params.iter().map(|p| p.0).collect();
        let values: Vec<f64> = self.params.iter().flat_map(|p| [p.1, 0.0]).collect();
        let ranges: Vec<f64> = (0..7).flat_map(|_| [0.0, std::f64::consts::TAU]).collect();
        let mut rotation = vec![0.0; m * (m - 1) / 2];
        for (k, (i, j)) in (0..m).flat_map(|i| (i + 1..m).map(move |j| (i, j))).enumerate() {
            rotation[k] = self.turns.iter().find(|t| (t.0, t.1) == (i, j)).map_or(0.0, |t| t.2);
        }
        let r = plot(
            src, &[-3.0, 3.0, -3.0, 3.0, -3.0, 3.0], 60, 60, "t,u,v,t1,t2,t3,t4", &ranges, &names.join(","), &values, "", n as u32, &[0, 1, 2], &self.slices(),
            &vec![f64::NAN; 2 * n], "", &[], 16, &rotation, &vec![0.0; m], 0.0, 0, false, false, 1, false, 0,
        )
        .unwrap_or_else(|_| panic!("{src} が描けない"));
        let positions = r.positions();
        Seen { kind: r.kind(), used: r.used_params(), triangles: r.indices().len() / 3, positions }
    }
}

fn near(what: &str, got: f64, want: f64, tol: f64) {
    assert!((got - want).abs() <= tol, "{what}: {got}（答えは {want}）");
}

/// 名前を付けた 4 次元の集合は、平面の点どうしの関係でなく、断面で描く図形
#[test]
fn a_named_set_in_four_dimensions_is_a_figure() {
    let s = "S=⦃(x,y,z,w)∣((x,y,z,w)∈ℝ^(4))∧(x^(2)+y^(2)+z^(2)+w^(2)=1)⦄";
    let k = page(3, &[s]).kind().unwrap();
    assert!(k.contains("次元を 4 にしてください") && !k.contains("関係"), "{k}");
    for (w, r) in [(0.0, 1.0), (0.6, 0.8), (-0.8, 0.6)] {
        let d = page(4, &[s]).at(3, w).draw();
        let (lo, hi) = d.radii();
        near("小さい半径", lo, r, 1e-3);
        near("大きい半径", hi, r, 1e-3);
    }
    // ほかの文字の 4 つ組は、今までどおり関係。4 次元の図形として見る道も言う
    let k = page(3, &["P=⦃(x,y,u,v)∣x<=u∧y<=v⦄"]).kind().unwrap();
    assert!(k.contains("平面の点どうしの関係") && k.contains("次元を 4 にしてください"), "{k}");
}

/// 断面を動かしたら計算し直す: 断面の値だけで決まる条件の文字も、使った文字に入る
#[test]
fn conditions_on_the_section_alone_are_noted_as_used() {
    for (row, names) in [("x^2+y^2+z^2<=1,w∈ℤ", &["w"][..]), ("x^2+y^2+z^2<=1,w>=0", &["w"]), ("x^2+y^2+z^2<=1,w<=a", &["w", "a"]), ("x^2+y^2+z^2<=1,z>=0", &[])] {
        let used = page(4, &[row]).param("a", 2.0).draw().used;
        let used: Vec<&str> = used.split(',').collect();
        for n in ["w", "a"] {
            assert_eq!(used.contains(&n), names.contains(&n), "{row} の {n}: {used:?}");
        }
    }
}

/// 成分に式のある 4 つ組の集まりは、名前を付けても点の集まり。関係とは言わず、次元を案内する
#[test]
fn a_named_family_of_four_components_is_a_set_of_points() {
    let p = "P=⦃(i,2i,k,-k)∣(i∈ℤ)∧(0<=i<n)∧(k∈ℤ)∧(0<=k<3)⦄";
    let bare = &p[2..];
    for row in [p, bare] {
        let k = page(3, &[row]).param("n", 4.0).kind().unwrap();
        assert!(k.contains("点の集合") && k.contains("次元を 4 にしてください") && !k.contains("関係"), "{row}: {k}");
    }
    // 次元を 4 にすれば、点の影が描ける
    let d = page(4, &[p]).param("n", 2.0).draw();
    assert!(d.kind.contains("点の族（6 個）"), "{}", d.kind);
}

/// 複素数の成分の組は、実部と虚部の座標の曲線
#[test]
fn complex_components_become_two_coordinates() {
    // ℂ² の結び目 (e^{2it}, e^{3it})/√2: (x, y) は半径 1/√2 の円、z = cos 3t/√2。4 次元の長さは 1
    let e = page(3, &["(e^(2i t),e^(3i t))/sqrt(2)"]).kind().unwrap_err();
    assert!(e.contains("次元を 4 にしてください"), "{e}");
    let d = page(4, &["(e^(2i t),e^(3i t))/sqrt(2)"]).draw();
    let n = d.points().count();
    assert!(n > 100, "点が {n} 個だけ");
    let half = std::f64::consts::FRAC_1_SQRT_2;
    for p in d.points() {
        near("(x, y) の半径", p[0].hypot(p[1]), half, 1e-3);
        // x + iy = e^{2it}/√2 なら、z² ·2 = cos² 3t = (1 + cos 6t)/2
        let a = 3.0 * p[1].atan2(p[0]);
        near("z", 2.0 * p[2] * p[2], 0.5 * (1.0 + a.cos()), 1e-2);
    }
    // ℝ × ℂ: らせん (t, cos t, sin t)
    for p in page(3, &["(t,e^(i t))"]).draw().points() {
        near("らせん", (p[1] - p[0].cos()).hypot(p[2] - p[0].sin()), 0.0, 1e-3);
    }
    // 値が実数の成分は、i を書いても 1 つの座標のまま
    let d = page(3, &["(cos t,e^(i t)*e^(-i t),sin t)"]).draw();
    assert!(d.points().count() > 100 && d.points().all(|p| (p[1] - 1.0).abs() < 1e-6), "{}", d.kind);
}

/// 点を x でない文字で書いた集合の、番号の付いた成分と「どの i でも」
#[test]
fn a_point_of_any_letter_has_numbered_components() {
    // 4 単体: 5 つの座標が 0 以上で、和が 1。(z, w, w₂) = (0, 0, 0) なら x + y = 1 … 3D の断面は x + y + z = 1 の三角形
    for p in ["p", "a", "x"] {
        let row = format!("⦃{p}∣({p}∈ℝ^(5))∧({p}_(i)>=0∧@sum(i,1,5) {p}_(i)=1)⦄");
        let d = page(5, &[&row]).draw();
        assert!(d.triangles > 0, "{row}: {}", d.kind);
        for q in d.points() {
            near(&row, q.iter().sum(), 1.0, 2e-2);
            assert!(q.iter().all(|c| *c > -2e-2), "{row}: {q:?}");
        }
        // p₅ = 1/2 なら、残りの和は 1/2
        for q in page(5, &[&row]).at(4, 0.5).draw().points() {
            near(&row, q.iter().sum(), 0.5, 2e-2);
        }
    }
    // k がスライダーの名前なら「どの番号でも」とは読まない（その番号の成分だけの図は、まだ描けないと言う）
    let one = page(3, &["⦃p∣(p∈ℝ^(3))∧(p_(k)>=0∧@norm(p)<=1)⦄"]).param("k", 3.0).kind();
    assert!(one.is_err(), "{one:?}");
}

/// 次元の上限より大きい番号: 使う番号だけを座標にし、残りは 0 で切る
#[test]
fn large_numbers_use_the_coordinates_that_appear() {
    let d = page(3, &["@sum(i,1,100) x_(i)^(2)=1"]).draw();
    let (lo, hi) = d.radii();
    near("100 次元の球面の断面", lo, 1.0, 1e-3);
    near("100 次元の球面の断面", hi, 1.0, 1e-3);
    assert!(d.kind.contains("97 個の座標は 0"), "{}", d.kind);
    // 4 次元の表示なら、4 つ目も動かせる
    let (_, hi) = page(4, &["@sum(i,1,100) x_(i)^(2)=1"]).at(3, 0.6).draw().radii();
    near("x₄ = 0.6", hi, 0.8, 1e-3);
    // 書いた番号だけ: x₁ と x₁₀₀ の円（ほかの座標は自由なので筒）
    let d = page(3, &["x_1^(2)+x_100^(2)=1"]).draw();
    assert!(d.kind.contains("x₁ = x, x₁₀₀ = y"), "{}", d.kind);
    for p in d.points() {
        near("筒", p[0].hypot(p[1]), 1.0, 5e-3);
    }
    assert!(d.points().any(|p| p[2] > 2.5) && d.points().any(|p| p[2] < -2.5), "ほかの座標が止まっている");
    // 式が違えば形も違う
    let (_, hi) = page(3, &["@sum(i,1,50) x_(i)^(2)=4"]).draw().radii();
    near("半径 2", hi, 2.0, 2e-3);
    // 11 個以上の番号を 1 つずつ書いた式は、描けないと言う
    let many = (1..=11).map(|k| format!("x_{k}")).collect::<Vec<_>>().join("+");
    assert!(page(3, &[&format!("{many}=1")]).kind().is_err());
}

/// 全体に小さい（大きい）数を掛けた等式は、同じ図形。小さい値と、恒等式・桁落ちを取り違えない
#[test]
fn a_scaled_equation_is_the_same_figure() {
    for c in ["10^(-20)", "10^(-300)", "10^(20)", "10^(60)", "1/7"] {
        let (lo, hi) = page(3, &[&format!("{c}*(x^(2)+y^(2)+z^(2)-1)=0")]).draw().radii();
        near(c, lo, 1.0, 1e-3);
        near(c, hi, 1.0, 1e-3);
    }
    let d = page(3, &["10^(-20)*x^(2)+10^(-20)*y^(2)+10^(-20)*z^(2)=10^(-20)"]).draw();
    near("項ごとに掛けた式", d.radii().1, 1.0, 1e-3);
    // 本当の恒等式は、倍率を掛けても恒等式
    for row in ["sin(x)^(2)+cos(x)^(2)=1", "10^(-20)*((x+y)^(2)-x^(2)-2x*y-y^(2))=0"] {
        let d = page(3, &[row]).draw();
        assert!(d.triangles == 0 && d.kind.contains("恒等式"), "{row}: {}（{} 個）", d.kind, d.triangles);
    }
}

/// 点の名前の行 x ∈ {0,1}⁵ は、その集合の図（1 成分の x ∈ [0, 1] は今までどおり座標 x の条件）
#[test]
fn a_point_in_a_product_is_the_product() {
    let k = page(3, &["x∈⦃0,1⦄^(5)"]).kind().unwrap();
    assert!(k.contains("32 個の点") && k.contains("次元を 5 に"), "{k}");
    // 立方体の 8 つの頂点
    let d = page(3, &["x∈⦃0,1⦄×⦃0,1⦄×⦃0,1⦄"]).draw();
    let mut seen: Vec<[i32; 3]> = d.points().map(|p| [p[0].round() as i32, p[1].round() as i32, p[2].round() as i32]).collect();
    seen.sort_unstable();
    seen.dedup();
    assert_eq!(seen.len(), 8, "{}: {seen:?}", d.kind);
    // 名前に値があれば、真偽の文のまま
    let k = page(3, &["x=(2,0)", "x∈⦃0,1⦄×⦃0,1⦄"]).kind();
    assert!(k.as_ref().map_or(true, |k| k.contains("偽") || !k.contains("個の点")), "{k:?}");
}

/// 境の面が無い断面: 全部入るのか、空なのか。「見つからない」とは言わない
#[test]
fn sections_without_a_boundary_say_whether_everything_is_inside() {
    let whole = "この断面は、すべての点が入ります";
    for (row, w, say) in [
        // w だけの不等式は、断面の値で決まる
        ("w^(2)<1", 0.0, whole),
        ("w^(2)<1", 2.0, "この断面は空です"),
        ("w^(2)<=0", 0.0, whole),
        ("w^(2)<=0", 0.5, "この断面は空です"),
        ("-w^(2)<0", 0.0, "この断面は空です"),
        ("-w^(2)<0", 1.0, whole),
        ("(1)/(w-0.01)<0", 0.0, whole),
        ("(1)/(w-0.01)<0", 1.0, "この断面は空です"),
        ("w^(2)=1", 1.0, whole),
        ("w^(2)=1", 0.0, "この断面は空です"),
        ("(w-1)(w-2)=0", 2.0, whole),
        ("(1)/(w)=0", 0.0, "この断面は空です"),
        ("w>0, w<2", 1.0, whole),
        ("w>0, w<2", 2.0, "この断面は空です"),
        // 範囲の全部で成り立つ
        ("x^(2)+y^(2)+z^(2)+w^(2)>0", 1.0, whole),
        ("x^(2)+y^(2)+z^(2)+w^(2)<1000", 0.0, whole),
        // 原点だけが外
        ("x^(2)+y^(2)+z^(2)+w^(2)>0", 0.0, "調べた点はすべて入ります"),
    ] {
        let s = page(4, &[row]).at(3, w).draw();
        assert!(s.kind.contains(say), "{row}, w = {w}: {}", s.kind);
        assert_eq!(s.triangles, 0, "{row}");
        // 断面を動かしたら計算し直すように、w を使ったと答える
        assert!(s.used.split(',').any(|n| n == "w"), "{row}: {}", s.used);
    }
    // 境の面があれば、今までどおり描く。空の断面は空
    assert!(page(4, &["x^(2)+y^(2)+z^(2)+w^(2)>1"]).at(3, 0.0).draw().triangles > 100);
    assert!(page(4, &["x^(2)+y^(2)+z^(2)+w^(2)<1"]).at(3, 2.0).draw().kind.contains("空です"));
}

/// 境の値の断面: 端を含むか含まないかで、空・全部・1 点に分かれる。示せないときは言い切らない
#[test]
fn a_section_at_the_edge_depends_on_the_end() {
    let (empty, whole, point) = ("この断面は空です", "この断面は、すべての点が入ります", "この断面は 1 点 (0, 0, 0) だけ");
    let ball = "x^(2)+y^(2)+z^(2)+w^(2)";
    let taxi = "abs(x)+abs(y)+abs(z)+abs(w)";
    for (row, w, say) in [
        (format!("{ball}<1"), 1.0, empty),
        (format!("{ball}<=1"), 1.0, point),
        (format!("{ball}=1"), 1.0, point),
        (format!("{ball}>=1"), 1.0, whole),
        // 原点だけが外。全部とは言わない
        (format!("{ball}>1"), 1.0, "調べた点はすべて入ります"),
        (format!("1>{ball}"), -1.0, empty),
        (format!("1<={ball}"), -1.0, whole),
        (format!("{ball}<0.36"), 0.6, empty),
        (format!("{ball}>=0.36"), 0.6, whole),
        (format!("{taxi}<1"), 1.0, empty),
        (format!("{taxi}<=1"), 1.0, point),
        (format!("{taxi}>=1"), 1.0, whole),
        // 連立は、1 つでも空なら空
        (format!("{ball}<1, x<2"), 1.0, empty),
        (format!("{ball}>=1, w>0"), 1.0, whole),
    ] {
        for turn in [0.0, 0.7] {
            // 菱形の立体は、回すと形が変わる
            if turn != 0.0 && !row.contains("x^(2)") || turn != 0.0 && row.contains(',') {
                continue;
            }
            let s = page(4, &[&row]).at(3, w).turn(0, 3, turn).draw();
            assert!(s.kind.contains(say), "{row}, w = {w}, {turn}: {}", s.kind);
            assert_eq!(s.triangles, 0, "{row}, w = {w}, {turn}: {}", s.kind);
            assert!(s.used.split(',').any(|n| n == "w"), "{row}: {}", s.used);
        }
    }
    // 空・全部と言ってはいけない、すぐ隣の値
    for (row, w) in [(format!("{ball}<1"), 0.999), (format!("{ball}>=1"), 0.999), (format!("{ball}<1.0001"), 1.0), (format!("{ball}>=1.0001"), 1.0)] {
        for turn in [0.0, 0.7] {
            let k = page(4, &[&row]).at(3, w).turn(0, 3, turn).draw().kind;
            assert!(!k.contains("空です") && !k.contains("すべての点が入ります"), "{row}, w = {w}, {turn}: {k}");
        }
    }
    // 3 次元の図形も
    for (row, say) in [("x^(2)+y^(2)+z^(2)<0", "空です"), ("x^(2)+y^(2)+z^(2)>=0", "すべての点が入ります"), ("x^(2)+y^(2)+z^(2)<=0", "1 点 (0, 0, 0) だけ")] {
        let k = page(3, &[row]).draw().kind;
        assert!(k.contains(say), "{row}: {k}");
    }
}

/// 回した図形の 1 点の断面と、本当に小さい断面
#[test]
fn a_point_and_a_tiny_ball_are_told_apart() {
    let ball = "x^(2)+y^(2)+z^(2)+w^(2)";
    for turn in [0.0, 0.4, 0.7, std::f64::consts::FRAC_PI_2] {
        let k = |row: &str, w: f64| page(4, &[row]).at(3, w).turn(0, 3, turn).draw().kind;
        for (row, w) in [(format!("{ball}=1"), 1.0), (format!("{ball}<=1"), 1.0), (format!("{ball}<=0.25"), -0.5)] {
            let k = k(&row, w);
            assert!(k.contains("1 点 (0, 0, 0) だけ"), "{row}, {turn}: {k}");
        }
        // w = 1 の断面が半径 10⁻⁵・10⁻⁷ の球
        for d in [10, 14] {
            for rel in ["=", "<=", "<"] {
                let k = k(&format!("{ball}{rel}1+10^(-{d})"), 1.0);
                assert!(!k.contains("1 点") && !k.contains("空です"), "{rel} 10^-{d}, {turn}: {k}");
            }
        }
    }
    // 軸の長さの違う図形を回したとき。w の端の値は丸めた数なので、丸めの範囲でと言う
    let a = 0.6f64;
    let end = (a.cos().powi(2) + 4.0 * a.sin().powi(2)).sqrt();
    let s = page(4, &["(x^(2))/(4)+y^(2)+z^(2)+w^(2)=1"]).at(3, end).turn(0, 3, a).draw();
    assert!(s.kind.contains("丸めの範囲で 1 点"), "{}", s.kind);
    let s = page(4, &["(x^(2))/(4)+y^(2)+z^(2)+w^(2)=1"]).at(3, end - 1e-12).turn(0, 3, a).draw();
    assert!(!s.kind.contains("1 点") && !s.kind.contains("空です"), "{}", s.kind);
}
