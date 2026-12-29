//! 複素数の等式の零点の集合を、実部と虚部に分けて見る行（`views/complex_zeros.rs`）。答えは手計算で:
//! $z=x+iu,\ w=y+iv$ とおくと $z^2+w^2=c$ は $x^2+y^2-u^2-v^2=c,\ xu+yv=0$ なので、$q=(u,v)\perp p=(x,y)$・$\lVert q\rVert^2=\lVert p\rVert^2-c$

use graph_core::equation::{Plot, Space};
use graph_core::eval::Params;
use graph_core::scene::{Layer, Role, Scene, P3};
use graph_core::views::{look, Look};
use num_complex::Complex64;

struct Page {
    rows: Vec<String>,
    params: Params,
    settings: Vec<String>,
    dims: usize,
    axes: [usize; 3],
    half: f64,
}

/// 宣言の行と、見る行
fn page(rows: &[&str]) -> Page {
    Page { rows: rows.iter().map(|r| r.replace('{', "⦃").replace('}', "⦄")).collect(), params: Params::new(), settings: Vec::new(), dims: 4, axes: [0, 1, 2], half: 3.0 }
}

fn zw(row: &str) -> Page {
    page(&["(z,w)∈ℂ^(2)", row])
}

impl Page {
    fn set(mut self, key: &str, v: impl ToString) -> Page {
        self.settings.push(format!("{key}={}", v.to_string()));
        self
    }
    fn mode(self, m: &str) -> Page {
        self.set("cz", m)
    }
    fn param(mut self, n: &str, v: f64) -> Page {
        self.params.insert(n.into(), Complex64::new(v, 0.0));
        self
    }
    fn axes(mut self, a: [usize; 3]) -> Page {
        self.axes = a;
        self
    }
    fn dims(mut self, n: usize) -> Page {
        self.dims = n;
        self
    }
    fn look(&self) -> Look {
        graph_core::mesh::set_fixed_timing(true);
        let k = self.rows.len() - 1;
        let mut own = [self.rows[k].clone()];
        let _defs = graph_core::generic::install(&self.rows.join("\n"), &mut own, &self.params).unwrap();
        let h = self.half;
        look(&own[0], &self.params, &Space::basic(self.dims, self.axes, vec![0.0; self.dims]), [-h, h, -h, h, -h, h], false, &self.settings.join("\n")).unwrap_or_else(|e| panic!("{:?}: {e}", self.rows))
    }
    fn scene(&self) -> Scene {
        match self.look().plot {
            Plot::Scene(s) => *s,
            p => panic!("{:?}: 図が替わっていない: {}", self.rows, p.kind_label()),
        }
    }
}

fn spots(l: &Layer) -> Vec<P3> {
    l.points.chunks_exact(3).map(|p| [p[0], p[1], p[2]]).filter(|p| p[0].is_finite()).collect()
}

fn fill<'a>(s: &'a Scene, name: &str) -> &'a Layer {
    s.fills.iter().find(|l| l.name.contains(name)).unwrap_or_else(|| panic!("{name} の塗りが無い: {:?}", s.fills.iter().map(|l| &l.name).collect::<Vec<_>>()))
}

fn area(l: &Layer) -> f64 {
    spots(l).chunks_exact(3).map(|t| {
        let [u, v] = [1, 2].map(|k| [0, 1, 2].map(|a| t[k][a] - t[0][a]));
        let c = [u[1] * v[2] - u[2] * v[1], u[2] * v[0] - u[0] * v[2], u[0] * v[1] - u[1] * v[0]];
        0.5 * c.iter().map(|x| x * x).sum::<f64>().sqrt()
    }).sum()
}

fn section(s: &Scene) -> Vec<P3> {
    s.lines.iter().filter(|l| l.name.contains("実の断面")).flat_map(spots).collect()
}

/// 見せ方を選ぶ前: 今までの図のままで、選べる印だけが付く。印は、複素数 2〜3 個の等式 1 本の行だけ
#[test]
fn the_choices_are_offered() {
    let marked = |p: Page| match p.look() {
        Look { over: Some(s), .. } => s.knobs.iter().any(|k| k.key == "cz"),
        Look { plot: Plot::Scene(s), .. } => s.knobs.iter().any(|k| k.key == "cz"),
        _ => false,
    };
    assert!(marked(zw("z^(2)+w^(2)=1")));
    assert!(marked(zw("w=conj(z)")));
    assert!(marked(zw("z conj(z)+w conj(w)=1")));
    assert!(marked(page(&["{(a,b)∣((a,b)∈ℂ^(2))∧(a^(2)+b^(2)=1)}"])));
    assert!(marked(page(&["(z_1,z_2,z_3)∈ℂ^(3)", "z_1^(2)+z_2^(2)+z_3^(2)=1"]).dims(6)));
    // 実数の行・宣言の行・不等式
    assert!(!marked(page(&["x^(2)+y^(2)+z^(2)+w^(2)=1"])));
    assert!(!marked(page(&["(z,w)∈ℂ^(2)"])));
    assert!(!marked(zw("abs(z)^(2)+abs(w)^(2)<=1")));
}

/// 実の断面: z² + w² = 1 は円、−1 は空（それでも複素の点はある）
#[test]
fn real_sections() {
    let s = zw("z^(2)+w^(2)=1").mode("cut").scene();
    assert!(s.notes[0].contains("円（中心 (0, 0)、半径 1）"), "{:?}", s.notes);
    // 軸は Re z, Im z, Re w
    let p = section(&s);
    assert!(p.len() > 100 && p.iter().all(|p| (p[0].hypot(p[2]) - 1.0).abs() < 1e-6 && p[1] == 0.0));
    let s = zw("z^(2)+w^(2)=-1").mode("cut").scene();
    assert!(s.notes[0].contains("実の断面: 空（式で確かめた）") && s.notes[1].contains("(z, w) = "), "{:?}", s.notes);
    assert!(section(&s).is_empty());
    // z² + w² = 0 は、実では原点だけ
    let s = zw("z^(2)+w^(2)=0").mode("cut").scene();
    assert!(s.points.iter().flat_map(spots).any(|p| p == [0.0; 3]), "{:?}", s.notes);
    // 重なった直線 (z − w)² = 0 を見落とさない
    let s = zw("(z-w)^(2)=0").mode("cut").scene();
    assert!(section(&s).len() > 100 && section(&s).iter().all(|p| (p[0] - p[2]).abs() < 1e-6));
    // 係数が複素数: z² + i w² = 1 の実の点は (±1, 0) だけ
    let s = zw("z^(2)+i w^(2)=1").mode("cut").scene();
    let mut p: Vec<P3> = s.points.iter().flat_map(spots).collect();
    p.sort_by(|a, b| a[0].total_cmp(&b[0]));
    assert!(p.len() == 2 && (p[0][0] + 1.0).abs() < 1e-6 && (p[1][0] - 1.0).abs() < 1e-6 && p[0][2].abs() < 1e-6, "{p:?}");
    // 多項式でない式も描き、空とは言い切らない
    let s = zw("w=e^(z)").mode("cut").scene();
    assert!(section(&s).iter().all(|p| (p[2] - p[0].exp()).abs() < 1e-6) && s.notes[0].contains("確かめていない"), "{:?}", s.notes);
}

/// 影: z² + w² = 1 の実部は円の外側の全部。−1 は全体。虚部の射影は逆
#[test]
fn shadows() {
    let square = 36.0;
    let disk = std::f64::consts::PI;
    for (c, re, im) in [("1", square - disk, square), ("-1", square, square - disk), ("4", square - 4.0 * disk, square)] {
        let row = format!("z^(2)+w^(2)={c}");
        let s = zw(&row).mode("re").scene();
        assert!((area(fill(&s, "実部の射影")) - re).abs() < 0.02, "{row} {} {re}", area(fill(&s, "実部の射影")));
        // 虚部の射影は、Im z と Im w を軸に出して見る
        let s = zw(&row).mode("im").axes([0, 1, 3]).scene();
        assert!((area(fill(&s, "虚部の射影")) - im).abs() < 0.02, "{row} {} {im}", area(fill(&s, "虚部の射影")));
        assert!(spots(fill(&s, "虚部の射影")).iter().all(|p| p[0] == 0.0));
    }
    let s = zw("z^(2)+w^(2)=1").mode("re").scene();
    assert!(s.notes[0].contains("x² + y² ≥ 1") && s.notes[0].contains("式で決めた"), "{:?}", s.notes);
    // |z|² + |w|² = 1 は、断面が同じ円でも影は円板
    let s = zw("z conj(z)+w conj(w)=1").mode("re").scene();
    assert!((area(fill(&s, "実部の射影")) - disk).abs() < 0.02);
    // 1 次式の影は線（面積は無い）
    let s = zw("z+w=1").mode("re").scene();
    let line: Vec<P3> = s.lines.iter().filter(|l| l.name.contains("実部の射影")).flat_map(spots).collect();
    assert!(line.len() > 50 && line.iter().all(|p| (p[0] + p[2] - 1.0).abs() < 1e-6));
    // 式にできない影は、標本からと言う
    let s = zw("z^(4)+w^(4)=1").mode("re").scene();
    assert!(s.notes[0].contains("標本") && s.notes[0].contains("近似") && !s.notes[0].contains("式で決めた"), "{:?}", s.notes);
    assert!(area(fill(&s, "実部の射影")) > 1.0);
}

/// 大きさ: √(r² − 1)（r ≥ 1）と √(r² + 1)。書き方・文字・係数を変えても同じ
#[test]
fn sizes() {
    let check = |p: Page, want: &dyn Fn(f64) -> Option<f64>, limit: f64| {
        let s = p.scene();
        let l = fill(&s, "虚部の大きさ");
        let v = spots(l);
        assert!(v.len() == l.values.len() && v.len() > 1000);
        for (p, c) in v.iter().zip(&l.values) {
            let w = want(p[0].hypot(p[2])).unwrap_or_else(|| panic!("{p:?} に解は無いはず"));
            assert!((w - f64::from(*c)).abs() < 2e-3 && w <= limit + 1e-3, "{p:?}: {c} {w}");
        }
        assert_eq!(l.range, Some((0.0, limit)));
        s
    };
    let one = |r: f64| (r > 1.0 - 1e-4).then(|| (r * r - 1.0).max(0.0).sqrt());
    let minus = |r: f64| Some((r * r + 1.0).sqrt());
    let s = check(zw("z^(2)+w^(2)=1").mode("size").set("czl", 2), &one, 2.0);
    assert!(s.notes[0].contains("√(x² + y² − 1)") && s.notes[0].contains("式で求めた"), "{:?}", s.notes);
    // 図の点 (2, 0) では √3
    assert!(s.notes[1].contains("(2, 0): 1.73205"), "{:?}", s.notes);
    let s = check(zw("z^(2)+w^(2)=-1").mode("size").set("czl", 3), &minus, 3.0);
    assert!(s.notes[0].contains("√(x² + y² + 1)"), "{:?}", s.notes);
    check(zw("z^(2)+w^(2)=c").param("c", 1.0).mode("size").set("czl", 2), &one, 2.0);
    check(page(&["(a,b)∈ℂ^(2)", "3a^(2)=3-3b^(2)"]).mode("size").set("czl", 2), &one, 2.0);
    check(page(&["{(a,b)∣((a,b)∈ℂ^(2))∧(a^(2)+b^(2)=1)}"]).mode("size").set("czl", 2), &one, 2.0);
    check(zw("i z^(2)+i w^(2)=i").mode("size").set("czl", 2), &one, 2.0);
    // |z|² + |w|² = 1 は √(1 − r²)。標本から探した近似
    let s = check(zw("z conj(z)+w conj(w)=1").mode("size").set("czl", 2), &|r| (r < 1.0 + 1e-4).then(|| (1.0 - r * r).max(0.0).sqrt()), 2.0);
    assert!(s.notes[0].contains("近似") && !s.notes[0].contains("式で求めた"), "{:?}", s.notes);
    // zw = 1 の (1/2, 1) は √((1 − 1/2)(1/4 + 1)/(1/2)) = √1.25
    let s = zw("z w=1").mode("size").set("czx", 0.5).set("czu", 1).scene();
    assert!(s.notes[1].contains("(0.5, 1): 1.11803"), "{:?}", s.notes);
    let s = zw("z w=1").mode("size").set("czx", 2).set("czu", 1).scene();
    assert!(s.notes[1].contains("解は無い"), "{:?}", s.notes);
    // 標本の行では、見つからないことを「無い」と言わない
    let s = zw("z^(4)+w^(4)=1").mode("size").set("czx", 0.1).set("czu", 0.1).set("czl", 0.2).scene();
    assert!(s.notes[1].contains("無いとは言えない"), "{:?}", s.notes);
}

/// 定義のまま、行の点ごとに確かめる: 塗った所は ∃(u,v) が真、塗っていない所は偽（量化の式を、行の判定に聞く）
#[test]
fn the_written_definition_agrees() {
    let truth = |row: &str| {
        let p = page(&[row]);
        let k = p.look().kind;
        if k.starts_with("成り立つ（真）") { Some(true) } else if k.starts_with("成り立たない（偽）") { Some(false) } else { None }
    };
    let at = |row: &str, x: f64, y: f64| {
        let s = zw(row).mode("size").set("czx", x).set("czu", y).set("czl", 20).scene();
        !s.notes[1].contains("解は無い")
    };
    for (row, c) in [("z^(2)+w^(2)=1", "1"), ("z^(2)+w^(2)=-1", "-1")] {
        for (x, y) in [("2", "0"), ("0.5", "0.5"), ("1", "1"), ("0", "0"), ("-1.5", "0.25")] {
            let said = truth(&format!("@exists(u) @exists(v) (({x})+i u)^(2)+(({y})+i v)^(2)={c}"));
            let seen = at(row, x.parse().unwrap(), y.parse().unwrap());
            assert_eq!(said, Some(seen), "{row} ({x}, {y})");
        }
    }
}

/// 接ベクトル: 正則なら it も接する。z z̄ + w w̄ = 1 と w = z̄ では、そうならない
#[test]
fn tangent_directions() {
    let s = zw("z^(2)+w^(2)=1").mode("way").scene();
    assert!(s.arrows.len() == 2 && s.arrows[1].role == Role::Result && s.notes[2].contains("t も it も接する"), "{:?}", s.notes);
    let over = |row: &str, angle: f64| zw(row).mode("way").set("cza", angle).look().over.expect("今までの図に重ねる");
    let quarter = std::f64::consts::FRAC_PI_2;
    let s = over("z conj(z)+w conj(w)=1", quarter);
    assert!(s.notes[2].contains("実 3 次元） のうち".replace(' ', "").as_str()) || s.notes[2].contains("実 3 次元"), "{:?}", s.notes);
    assert!(s.arrows[1].role == Role::Warn && s.notes[2].contains("実 2 次元だけ") && s.notes[2].contains("のうち 1 が"), "{:?}", s.notes);
    // 同じ点でも、it も接ベクトルはある
    assert_eq!(over("z conj(z)+w conj(w)=1", 0.0).arrows[1].role, Role::Result);
    let s = over("w=conj(z)", 0.3);
    assert!(s.arrows[1].role == Role::Warn && s.notes[2].contains("実 0 次元だけ"), "{:?}", s.notes);
    // 書き方を変えても同じ
    let s = over("abs(z)^(2)+abs(w)^(2)=1", quarter);
    assert!(s.notes[2].contains("実 2 次元だけ"), "{:?}", s.notes);
    // ∇F = 0 の点では出さない。すぐ隣の枝の上では出す
    let zero = |p: Page| p.set("czx", 0).set("czy", 0).set("czu", 0).set("czv", 0).scene();
    let s = zero(zw("z^(2)=w^(2)").mode("way"));
    assert!(s.arrows.is_empty() && s.notes[2].contains("∇F が 0"), "{:?}", s.notes);
    let s = zero(zw("z^(2)=w^(2)+w").mode("way"));
    assert_eq!(s.arrows.len(), 2, "{:?}", s.notes);
    // 文の数は、どの場合も同じ
    assert_eq!(s.notes.len(), 3);
}

/// 局所座標: 円では w = 0 の 2 点で w を z で書けず、z = 0 の 2 点で z を w で書けない
#[test]
fn which_letter_solves() {
    let s = zw("z^(2)+w^(2)=1").mode("solve").scene();
    assert_eq!(s.fills.len(), 2);
    assert!(s.notes[1].contains("∂F/∂w = 0") && s.notes[1].contains("(1, 0)") && s.notes[1].contains("(−1, 0)") && s.notes[1].contains("全部"), "{:?}", s.notes);
    assert!(s.notes[2].contains("(0, 1)") && s.notes[3].contains("無い"), "{:?}", s.notes);
    // 両方の網の頂点は、どちらも曲線の上（見えている 3 つの座標で: 残りの Im w は 2 本の等式から決まる）
    assert!(s.lines.iter().filter(|l| l.name.contains("の網")).count() == 2);
    // 交わる 2 直線の原点は、どちらでも書けない
    let s = zw("z w=0").mode("solve").scene();
    assert!(s.notes[3].contains("(0, 0)") && s.notes[1].contains("無限個: z = 0"), "{:?}", s.notes);
    // w = z²: いつも w を z で書ける。z を w で書けないのは原点
    let s = zw("w=z^(2)").mode("solve").scene();
    assert!(s.notes[1].contains("無い（式で確かめた）") && s.notes[2].contains("(0, 0)"), "{:?}", s.notes);
    let s = zw("w=conj(z)").mode("solve").scene();
    assert!(s.fills.is_empty() && s.notes.len() == 4 && s.notes[0].contains("出しません"));
}

/// 無限遠: 通る点・重なり・窓ごとの座標。0 で割る窓には値を出さない
#[test]
fn infinity() {
    let far = |row: &str, w: usize| zw(row).mode("far").set("czw", w).scene();
    let s = far("z w=1", 1);
    assert!(s.kind.contains("宣言 窓 (w/z, 1/z): x = Re(w/z), y = Im(w/z), z = Re(1/z), w = Im(1/z)"), "{}", s.kind);
    let t = &s.notes[1];
    assert!(t.contains("[1 : 0 : 0]") && t.contains("[0 : 1 : 0]") && t.contains("[1 : w/z : 1/z] では (0, 0)") && t.contains("[z/w : 1 : 1/w] には無い") && t.contains("[z : w : 1] には無い"), "{t}");
    // この窓に見えるのは [1:0:0] の 1 点だけ
    assert_eq!(s.points.iter().map(|l| spots(l).len()).sum::<usize>(), 1);
    // 窓 z = 1 の曲線は、手で割り算した a = b²（a = w/z, b = 1/z）
    let line: Vec<P3> = s.lines.iter().filter(|l| l.name.contains("実数")).flat_map(spots).collect();
    assert!(line.len() > 50 && line.iter().all(|p| (p[0] - p[2] * p[2]).abs() < 1e-6 && p[1] == 0.0));
    // 元の座標の窓には、無限遠の点は無い
    let s = far("z w=1", 3);
    assert!(s.points.iter().all(Layer::is_empty) && s.notes[0].contains("無限遠の点は無い"), "{:?}", s.notes);
    let t = far("z^(2)-w^(2)=1", 1).notes[1].clone();
    assert!(t.contains("[1 : 1 : 0]") && t.contains("[1 : −1 : 0]"), "{t}");
    // w = z² は [0:1:0] で無限遠の直線に接する。決めなければ、その点の見える窓
    let s = zw("w=z^(2)").mode("far").scene();
    assert!(s.notes[0].contains("[z/w : 1 : 1/w]") && s.notes[1].contains("[0 : 1 : 0]") && s.notes[1].contains("2 重") && s.notes[1].contains("接する"), "{:?}", s.notes);
    // 円は、実の断面が有界でも、複素の [1 : ±i : 0] を通る
    let t = far("z^(2)+w^(2)=1", 1).notes[1].clone();
    assert!(t.contains("[1 : i : 0]") && t.contains("[1 : −i : 0]"), "{t}");
    let s = far("w=e^(z)", 1);
    assert!(s.fills.is_empty() && s.notes[0].contains("決められません"));
}

/// 複素数 3 つ: 球 z₁² + z₂² + z₃² = 1 の断面は球面、影は外側、大きさは √(r² − 1)
#[test]
fn three_letters() {
    let sphere = |m: &str| page(&["(z_1,z_2,z_3)∈ℂ^(3)", "z_1^(2)+z_2^(2)+z_3^(2)=1"]).dims(6).axes([0, 2, 4]).mode(m);
    let s = sphere("cut").scene();
    let p = spots(fill(&s, "実の断面"));
    assert!(p.len() > 1000 && p.iter().all(|p| (p.iter().map(|x| x * x).sum::<f64>() - 1.0).abs() < 1e-5));
    let s = sphere("size").set("czx", 1).set("czu", 2).set("czs", 2).set("czl", 5).scene();
    assert!(s.notes[0].contains("√(p₁² + p₂² + p₃² − 1)") && s.notes[1].contains("2.82843"), "{:?}", s.notes);
    for l in s.fills.iter().filter(|l| !l.values.is_empty()) {
        for (p, c) in spots(l).iter().zip(&l.values) {
            assert!((p.iter().map(|x| x * x).sum::<f64>() - 1.0 - f64::from(*c).powi(2)).abs() < 1e-2);
        }
    }
    let s = sphere("re").scene();
    assert!(s.fills.iter().filter(|l| l.name == "実部の射影").count() == 3 && s.notes[0].contains("≥ 1"), "{:?}", s.notes);
    assert_eq!(sphere("way").look().over.unwrap().arrows.len(), 2);
    assert!(sphere("far").scene().notes[1].contains("z₁² + z₂² + z₃² = 0"));
}

/// 文の数は、スライダーの値で変わらない
#[test]
fn the_number_of_notes_is_fixed() {
    for m in ["cut", "re", "im", "size", "way", "solve", "far"] {
        let n: Vec<usize> = [-1.0, 0.0, 0.5, 2.0].iter().map(|c| zw("z^(2)+w^(2)=c").param("c", *c).mode(m).scene().notes.len()).collect();
        assert!(n.iter().all(|k| *k == n[0]), "{m}: {n:?}");
    }
}

fn judged(row: &str) -> Option<bool> {
    let k = page(&[row]).look().kind;
    if k.starts_with("成り立つ（真）") { Some(true) } else if k.starts_with("成り立たない（偽）") { Some(false) } else { panic!("{row}: {k}") }
}

/// 影の定義をそのまま書いた集合の等しさ。真と偽を対に、文字・係数・符号・虚部の制限を変えて
#[test]
fn shadows_written_out_are_equal_to_their_formulas() {
    let set = |v: &str, cond: &str| format!("{{({v})∣(({v})∈ℝ^(2))∧({cond})}}");
    let re = |c: &str| set("x,y", &format!("@exists(u) @exists(v) (x+i u)^(2)+(y+i v)^(2)={c}"));
    let im = |c: &str| set("u,v", &format!("@exists(x) @exists(y) (x+i u)^(2)+(y+i v)^(2)={c}"));
    let cases = [
        (re("1"), "{(x,y)∣x^2+y^2>=1}", "{(x,y)∣x^2+y^2<=1}"),
        (re("4"), "{(x,y)∣x^2+y^2>=4}", "{(x,y)∣x^2+y^2>=1}"),
        (im("-1"), "{(u,v)∣u^2+v^2>=1}", "{(u,v)∣u^2+v^2=1}"),
        (set("x,y", "@exists(v) @exists(u) (x-1+i u)^(2)+(y+i v)^(2)=1"), "{(x,y)∣(x-1)^2+y^2>=1}", "{(x,y)∣(x+1)^2+y^2>=1}"),
        (set("a,b", "@exists(s) @exists(r) (a+i s)^(2)+(b+i r)^(2)=1∧s^(2)+r^(2)<=3"), "{(a,b)∣1<=a^2+b^2<=4}", "{(a,b)∣1<=a^2+b^2<=3}"),
        (set("x,y", "@exists(u) @exists(v) y+i v=(x+i u)^(2)"), "{(x,y)∣y<=x^2}", "{(x,y)∣y>=x^2}"),
    ];
    for (own, yes, no) in &cases {
        assert_eq!(judged(&format!("{own}={yes}")), Some(true), "{own} = {yes}");
        assert_eq!(judged(&format!("{own}={no}")), Some(false), "{own} = {no}");
    }
    // 図も、見える範囲の中だけの近似とは言わない
    let k = page(&[&re("1")]).look().kind;
    assert!(!k.contains("範囲を表示範囲の"), "{k}");
}

/// 複素数の点の全部を動く主張。真と偽を対に
#[test]
fn claims_over_complex_points() {
    let all = |cond: &str, then: &str| format!("@forall((z,w)∈ℂ^(2)) {cond}⇒{then}");
    let size = "( Re z)^(2)+( Re w)^(2)";
    let depth = "( Im z)^(2)+( Im w)^(2)";
    let (one, minus) = ("z^(2)+w^(2)=1", "z^(2)+w^(2)=-1");
    for (row, want) in [
        (all(one, &format!("{size}>=1")), true),
        (all(one, &format!("{size}>=2")), false),
        (all(one, &format!("{size}>1")), false),
        (all(one, &format!("{depth}={size}-1")), true),
        (all(one, &format!("{depth}={size}+1")), false),
        (all(minus, &format!("{depth}>=1")), true),
        (all(minus, &format!("{size}>=1")), false),
        (all(minus, &format!("{depth}={size}+1")), true),
        (all("z w=1", "( Re z)( Re w)<=1"), true),
        (all("z w=1", "( Re z)( Re w)<=1/2"), false),
        (all("w=z^(2)", " Re w<=( Re z)^(2)"), true),
        (all("w=z^(2)", " Re w>=( Re z)^(2)"), false),
        ("@forall((a,b)∈ℂ^(2)) a^(2)+b^(2)=4⇒( Re a)^(2)+( Re b)^(2)>=4".into(), true),
        ("@forall((a,b)∈ℂ^(2)) a^(2)+b^(2)=4⇒( Re a)^(2)+( Re b)^(2)>=5".into(), false),
        ("@exists((z,w)∈ℂ^(2)) z^(2)+w^(2)=1∧( Re z)^(2)+( Re w)^(2)<1".into(), false),
        ("@exists((z,w)∈ℂ^(2)) z^(2)+w^(2)=1∧( Re z)^(2)+( Re w)^(2)<=1".into(), true),
        ("@exists((z,w)∈ℂ^(2)) z^(2)+w^(2)=-1∧ Im z=0∧ Im w=0".into(), false),
        ("@exists((z,w)∈ℂ^(2)) z^(2)+w^(2)=-1".into(), true),
    ] {
        assert_eq!(judged(&row), Some(want), "{row}");
    }
}
