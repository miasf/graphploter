//! 体積の図の、1 本の視線の上の値（合計・一番大きい値・その場所・重心）。答えはどれも手計算。
//! 視線は 点 o・向き d・始めと終わり [s0, s1]（実の長さ）で渡す

use graph_core::{definitions, view_answer, view_settings};
use std::f64::consts::PI;

struct Ray {
    o: [f64; 3],
    d: [f64; 3],
    span: [f64; 2],
}

/// 点 o を通る、z の正の向きの視線
fn up(x: f64, y: f64, span: [f64; 2]) -> Ray {
    Ray { o: [x, y, 0.0], d: [0.0, 0.0, 1.0], span }
}

struct Place<'a> {
    dims: usize,
    axes: [usize; 3],
    slice: &'a [f64],
    rotation: &'a [(usize, f64)],
    look: &'a str,
    region: &'a str,
}

const PLAIN: Place = Place { dims: 3, axes: [0, 1, 2], slice: &[0.0; 3], rotation: &[], look: "", region: "" };

#[derive(Debug, Clone)]
struct Got {
    head: String,
    data: Vec<f32>,
}

fn try_ask(rows: &[&str], sliders: &[(&str, f64)], r: &Ray, p: &Place) -> Result<Got, String> {
    definitions(&rows.join("\n"));
    view_settings("");
    let m = p.dims.max(5);
    let mut rot = vec![0.0; m * (m - 1) / 2];
    p.rotation.iter().for_each(|(k, a)| rot[*k] = *a);
    let join = |v: &[f64]| v.iter().map(|x| x.to_string()).collect::<Vec<_>>().join(",");
    let axes: Vec<f64> = p.axes.iter().map(|a| *a as f64).collect();
    let args = [join(&r.o), join(&r.d), join(&r.span), p.dims.to_string(), join(&axes), join(p.slice), join(&rot), join(&vec![0.0; m]), p.look.into(), p.region.into()].join(";");
    let names: Vec<&str> = sliders.iter().map(|s| s.0).collect();
    let values: Vec<f64> = sliders.iter().flat_map(|s| [s.1, 0.0]).collect();
    view_answer("raydepth", &args, rows[0], &names.join(","), &values).map(|a| Got { head: a.head, data: a.data })
}

fn ask(row: &str, r: &Ray) -> Got {
    try_ask(&[row], &[], r, &PLAIN).unwrap_or_else(|e| panic!("{row}: {e}"))
}

impl Got {
    fn after(&self, key: &str) -> &str {
        self.head.split_once(&format!("\"{key}\":")).unwrap_or_else(|| panic!("{key}: {}", self.head)).1
    }
    fn number(&self, key: &str) -> Option<f64> {
        self.after(key).split([',', '}', ']']).next().unwrap().parse().ok()
    }
    /// [[a,b],…] の並び
    fn spans(&self, key: &str) -> Vec<[f64; 2]> {
        let text = self.after(key);
        let end = if text.starts_with("[]") { 2 } else { text.find("]]").unwrap() + 2 };
        let v: Vec<f64> = text[..end].split(['[', ']', ',']).filter_map(|s| s.parse().ok()).collect();
        v.chunks(2).map(|c| [c[0], c[1]]).collect()
    }
    /// 正・負の部分の（大きさ, 重心）
    fn part(&self, key: &str) -> Option<(f64, f64)> {
        let text = self.after(key);
        (!text.starts_with("null")).then(|| {
            let v: Vec<f64> = text.split(['{', '}', ':', ',']).filter_map(|s| s.parse().ok()).take(2).collect();
            (v[0], v[1])
        })
    }
    fn sure(&self) -> bool {
        self.after("sure").starts_with("true")
    }
    #[track_caller]
    fn total(&self, want: f64) {
        let got = self.number("total").unwrap_or_else(|| panic!("{}", self.head));
        let error = self.number("error").unwrap();
        assert!((got - want).abs() <= error + 1e-15 && error < 1e-9 * want.abs().max(1.0), "{got} ± {error}（{want} のはず） {}", self.head);
    }
    #[track_caller]
    fn max(&self, want: f64, at: &[[f64; 2]]) {
        let got = self.number("value").unwrap_or_else(|| panic!("{}", self.head));
        assert!((got - want).abs() < 1e-12 * want.abs().max(1.0), "{got}（{want} のはず）");
        let spans = self.spans("at");
        assert!(spans.len() == at.len() && spans.iter().flatten().zip(at.iter().flatten()).all(|(a, b)| (a - b).abs() < 1e-6), "{spans:?}（{at:?} のはず）");
    }
}

fn near(a: f64, b: f64) -> bool {
    (a - b).abs() < 1e-9 * b.abs().max(1.0)
}

const ROOT_PI: f64 = 1.772_453_850_905_516;

#[test]
fn one_round_hill() {
    // 中心を通ればどの向きでも √π、中心から 1 ずれれば e⁻¹√π
    let g = "exp(-(x^(2)+y^(2)+z^(2)))";
    let got = ask(g, &up(0.0, 0.0, [-6.5, 6.5]));
    got.total(ROOT_PI);
    got.max(1.0, &[[0.0, 0.0]]);
    assert!(got.sure() && near(got.part("plus").unwrap().1, 0.0) && got.part("minus").is_none(), "{}", got.head);
    let u = 1.0 / 3f64.sqrt();
    ask(g, &Ray { o: [-u, -u, -u], d: [u, u, u], span: [-6.5, 6.5] }).max(1.0, &[[1.0, 1.0]]);
    let off = ask(g, &up(1.0, 0.0, [-6.5, 6.5]));
    off.total((-1.0f64).exp() * ROOT_PI);
    off.max((-1.0f64).exp(), &[[0.0, 0.0]]);
}

#[test]
fn sliders_and_named_functions() {
    // a e^{−b²(z−c)²}: 合計 a√π/b = 3√π/2、頂上 z = c
    let rows = ["g(x,y,z)", "g(u,v,q)=a exp(-b^(2)((q-c)^(2)+u^(2)+v^(2)))"];
    let got = try_ask(&rows, &[("a", 3.0), ("b", 2.0), ("c", 0.75)], &up(0.0, 0.0, [-5.0, 5.0]), &PLAIN).unwrap();
    got.total(1.5 * ROOT_PI);
    got.max(3.0, &[[0.75, 0.75]]);
}

#[test]
fn a_thin_shell_between_the_samples_is_found() {
    // 半径 2・厚みの目安 0.001 の殻: 中心を通ると 2 回横切る。1 回で 0.001√π
    let got = ask("exp(-((sqrt(x^(2)+y^(2)+z^(2))-2)/0.001)^(2))", &up(0.0, 0.0, [-5.0, 5.0]));
    got.total(0.002 * ROOT_PI);
    got.max(1.0, &[[-2.0, -2.0], [2.0, 2.0]]);
    assert!(got.sure(), "{}", got.head);
    // グラフの点にも山が残っている
    assert!(got.data.chunks(2).any(|p| (p[0] - 7.0).abs() < 1e-3 && p[1] > 0.99));
}

#[test]
fn a_shell_written_with_inequalities() {
    // 1.999 ≤ r ≤ 2: 中心では 2 × 0.001、中心から p では 2(√(4−p²) − √(1.999²−p²))
    let shell = "1.999^(2)≤x^(2)+y^(2)+z^(2)≤4";
    let got = ask(shell, &up(0.0, 0.0, [-5.0, 5.0]));
    got.total(0.002);
    assert_eq!(got.spans("pieces").len(), 2, "{}", got.head);
    let p = 1.2f64;
    ask(shell, &up(p, 0.0, [-5.0, 5.0])).total(2.0 * ((4.0 - p * p).sqrt() - (1.999f64.powi(2) - p * p).sqrt()));
}

#[test]
fn two_hills_in_a_line_have_the_same_maximum_as_one() {
    // 2 つの玉 z = ±3。並ぶ向きと、1 つだけを通る向きで、一番大きい値は同じ（e⁻³⁶ = 2×10⁻¹⁶）。合計は 2 倍違う
    let two = "exp(-(x^(2)+y^(2)+(z-3)^(2)))+exp(-(x^(2)+y^(2)+(z+3)^(2)))";
    let line = ask(two, &up(0.0, 0.0, [-9.5, 9.5]));
    let side = ask(two, &Ray { o: [0.0, 0.0, 3.0], d: [1.0, 0.0, 0.0], span: [-9.5, 9.5] });
    line.max(1.0, &[[-3.0, -3.0], [3.0, 3.0]]);
    side.max(1.0, &[[0.0, 0.0]]);
    line.total(2.0 * ROOT_PI);
    side.total(ROOT_PI * (1.0 + (-36.0f64).exp()));
    // 片方を少し高くすると、同点ではない
    let uneven = "exp(-(x^(2)+y^(2)+(z-3)^(2)))+1.000001exp(-(x^(2)+y^(2)+(z+3)^(2)))";
    ask(uneven, &up(0.0, 0.0, [-9.5, 9.5])).max(1.000001, &[[-3.0, -3.0]]);
}

#[test]
fn signs_have_separate_centers() {
    // z を −3〜5 で: 正 25/2（重心 10/3）・負 9/2（重心 −2）・合計 8
    let got = ask("0x+0y+z", &up(0.3, 0.1, [-3.0, 5.0]));
    got.total(8.0);
    got.max(5.0, &[[5.0, 5.0]]);
    let (p, m) = (got.part("plus").unwrap(), got.part("minus").unwrap());
    assert!(near(p.0, 12.5) && near(p.1, 10.0 / 3.0) && near(m.0, 4.5) && near(m.1, -2.0), "{p:?} {m:?}");
    // 打ち消して合計 0 でも、両方の重心はある（合計 0 は「すべて 0」ではない）
    let got = ask("0x+0y+sin(z)", &up(0.0, 0.0, [0.0, 2.0 * PI]));
    got.total(0.0);
    assert!(near(got.part("plus").unwrap().1, PI / 2.0) && near(got.part("minus").unwrap().1, 1.5 * PI));
    // 全部負: 正の部分は無い
    let got = ask("0x+0y-1-z^(2)", &up(0.0, 0.0, [-1.0, 1.0]));
    got.total(-2.0 - 2.0 / 3.0);
    assert!(got.part("plus").is_none());
    got.max(-1.0, &[[0.0, 0.0]]);
}

#[test]
fn all_zero_has_no_center() {
    let got = ask("0x y z", &up(1.0, 1.0, [-2.0, 2.0]));
    got.total(0.0);
    assert!(got.part("plus").is_none() && got.part("minus").is_none(), "{}", got.head);
    // どこも同じ値なので、一番大きい所は全部
    got.max(0.0, &[[-2.0, 2.0]]);
}

#[test]
fn a_flat_top_is_a_whole_interval() {
    // min(1, 2 − |z|): −1〜1 で 1。台形の面積 3
    let got = ask("0x+0y+min(1,2-abs(z))", &up(0.0, 0.0, [-2.0, 2.0]));
    got.total(3.0);
    let at = got.spans("at");
    assert!(at.len() == 1 && (at[0][0] + 1.0).abs() < 1e-9 && (at[0][1] - 1.0).abs() < 1e-9, "{at:?}");
}

#[test]
fn undefined_parts_are_not_zero() {
    // √(1−r²): 半円の面積 π/2。値のある間は −1〜1 だけ
    let got = ask("sqrt(1-x^(2)-y^(2)-z^(2))", &up(0.0, 0.0, [-3.0, 3.0]));
    got.total(PI / 2.0);
    let p = got.spans("pieces");
    assert!(p.len() == 1 && near(p[0][0], -1.0) && near(p[0][1], 1.0), "{p:?}");
    // 全部負の値で、外側に値が無いとき、一番大きい値を 0 と言わない
    let got = ask("sqrt(1-x^(2)-y^(2)-z^(2))-5", &up(0.0, 0.0, [-3.0, 3.0]));
    got.max(-4.0, &[[0.0, 0.0]]);
    // 1 点も通らない視線
    let got = ask("sqrt(1-x^(2)-y^(2)-z^(2))", &up(2.0, 0.0, [-3.0, 3.0]));
    assert!(got.spans("pieces").is_empty() && got.after("max").starts_with("null"), "{}", got.head);
}

#[test]
fn poles_have_no_total() {
    let f = "1/(x^(2)+y^(2)+z^(2))";
    let got = ask(f, &up(0.0, 0.0, [-5.0, 5.0]));
    assert!(got.number("total").is_none() && got.after("trouble").starts_with("\"diverges\"") && got.after("unbounded").starts_with("true"), "{}", got.head);
    // 1 だけ離れた視線では 2 arctan 5
    let got = ask(f, &up(1.0, 0.0, [-5.0, 5.0]));
    got.total(2.0 * 5f64.atan());
    got.max(1.0, &[[0.0, 0.0]]);
    // すぐ横（10⁻³）を通る視線は、有限の細い山: 10³ · 2 arctan(5·10³)
    ask(f, &up(1e-3, 0.0, [-5.0, 5.0])).total(2e3 * 5e3f64.atan());
}

#[test]
fn an_equation_gives_the_difference_of_the_sides() {
    // s² − 4 を −3〜3 で: 18 − 24
    let got = ask("x^(2)+y^(2)+z^(2)=4", &up(0.0, 0.0, [-3.0, 3.0]));
    got.total(-6.0);
    assert!(got.head.starts_with("{\"what\":\"sides\""));
}

#[test]
fn inequalities_count_the_length_inside() {
    let ball = "x^(2)+y^(2)+z^(2)≤4";
    ask(ball, &up(1.0, 0.0, [-5.0, 5.0])).total(2.0 * 3f64.sqrt());
    // 箱の外は数えない
    ask(ball, &up(0.0, 0.0, [0.5, 5.0])).total(1.5);
    // 立方体を対角線に: 2√3
    let u = 1.0 / 3f64.sqrt();
    ask("abs(x)≤1,abs(y)≤1,abs(z)≤1", &Ray { o: [0.0; 3], d: [u, u, u], span: [-4.0, 4.0] }).total(2.0 * 3f64.sqrt());
}

#[test]
fn a_function_on_a_region() {
    // 球の中だけの 1 + z²: 2 + 2/3
    let got = ask("@cases(1+z^(2),x^(2)+y^(2)+z^(2)≤1)=0", &up(0.0, 0.0, [-5.0, 5.0]));
    got.total(2.0 + 2.0 / 3.0);
    got.max(2.0, &[[-1.0, -1.0], [1.0, 1.0]]);
}

#[test]
fn the_shape_of_the_range_cuts_the_line() {
    let ball = Place { region: "x^(2)+y^(2)+z^(2)<=1", ..PLAIN };
    let got = try_ask(&["0x+0y+1+z^(2)"], &[], &up(0.0, 0.0, [-5.0, 5.0]), &ball).unwrap();
    got.total(2.0 + 2.0 / 3.0);
    // 穴のあいた範囲では 2 つに分かれる
    let hole = Place { region: "1<=x^(2)+y^(2)+z^(2) and x^(2)+y^(2)+z^(2)<=4", ..PLAIN };
    if let Ok(got) = try_ask(&["0x+0y+0z+1"], &[], &up(0.0, 0.0, [-5.0, 5.0]), &hole) {
        assert_eq!(got.spans("pieces").len(), 2);
    }
}

#[test]
fn hidden_coordinates_and_rotations() {
    // w = x² + y² + z² の値を −1〜2 で: 1/3 + 8/3 = 3
    let w = Place { dims: 4, slice: &[0.0; 4], look: "w", ..PLAIN };
    try_ask(&["w=x^(2)+y^(2)+z^(2)"], &[], &up(0.0, 0.0, [-1.0, 2.0]), &w).unwrap().total(3.0);
    // 4 変数の関数を w = 2 の断面で: 2 + z² を −1〜1
    let at = Place { dims: 4, slice: &[0.0, 0.0, 0.0, 2.0], ..PLAIN };
    try_ask(&["f(x,y,z,w)", "f(x,y,z,w)=w+z^(2)+x+y"], &[], &up(0.0, 0.0, [-1.0, 1.0]), &at).unwrap().total(4.0 + 2.0 / 3.0);
    // xy の向きに 90° 回した x²（+ yz。z = 0 の視線では 0）は、表示中の y の向きに変わる: ∫₀³ s² ds = 9
    let turned = Place { rotation: &[(0, PI / 2.0)], ..PLAIN };
    let got = try_ask(&["x^(2)+y z"], &[], &Ray { o: [0.0; 3], d: [0.0, 1.0, 0.0], span: [0.0, 3.0] }, &turned).unwrap();
    got.total(9.0);
}

#[test]
fn steps_and_special_functions() {
    // ⌊z⌋ を 0〜3 で 0 + 1 + 2
    ask("0x+0y+floor(z)", &up(0.0, 0.0, [0.0, 3.0])).total(3.0);
    // 特殊関数。奇関数なので 0
    let got = ask("0x+0y+erf(z)", &up(0.0, 0.0, [-2.0, 2.0]));
    got.total(0.0);
}

#[test]
fn rows_without_values_say_so() {
    let line = up(0.0, 0.0, [-1.0, 1.0]);
    assert!(try_ask(&["(cos(t),sin(t),t)"], &[], &line, &PLAIN).is_err());
    assert!(try_ask(&["x+y+z"], &[], &up(0.0, 0.0, [1.0, 1.0]), &PLAIN).is_err());
}

#[test]
fn the_mask_is_the_distance_to_the_edge() {
    definitions("1");
    view_settings("");
    let got = view_answer("sightmask", "21;-2,2,-2,2,-2,2;0,1,2;0,0,0;x^(2)+y^(2)+z^(2)<=1", "1", "", &[]).unwrap().data;
    let at = |x: usize, y: usize, z: usize| got[(z * 21 + y) * 21 + x];
    // (1.2, 0, 0) は縁の 0.2 外、(0.8, 0, 0) は 0.2 内
    assert!((at(16, 10, 10) - 0.2).abs() < 0.03 && (at(14, 10, 10) + 0.2).abs() < 0.03, "{} {}", at(16, 10, 10), at(14, 10, 10));
    assert!(at(10, 10, 10) < -0.29 && at(0, 0, 0) > 0.29);
}

/// 正しい主張と、よくある間違いの対。(式, 視線, 正しい合計, 間違った合計)
#[test]
fn right_and_wrong_claims() {
    let e = std::f64::consts::E;
    let slant = |k: f64| Ray { o: [0.0; 3], d: [k, k, k], span: [-2.0, 2.0] };
    let cases: Vec<(&str, Ray, f64, f64)> = vec![
        // 軸の目盛りでなく、実の長さで足す: 対角線の上の x² は s²/3
        ("x^(2)+0y+0z", slant(1.0), 16.0 / 9.0, 16.0 / 3.0),
        // 向きの長さを変えても同じ
        ("x^(2)+0y+0z", slant(7.0), 16.0 / 9.0, 16.0 / 3.0),
        // 点の間に落ちる細い山（幅 10⁻³）
        ("exp(-10^(6)(x^(2)+y^(2)+(z-0.123)^(2)))", up(0.0, 0.0, [-5.0, 5.0]), 1e-3 * ROOT_PI, 0.0),
        // 積分できる特異点: ∫ln|z| = −2
        ("ln(sqrt(x^(2)+y^(2)+z^(2)))", up(0.0, 0.0, [-1.0, 1.0]), -2.0, 0.0),
        // 速い振動: ∫₀^π sin²(40z) = π/2
        ("0x+0y+sin(40z)^(2)", up(0.0, 0.0, [0.0, PI]), PI / 2.0, PI),
        ("0x+0y+abs(z)", up(0.0, 0.0, [-1.0, 3.0]), 5.0, 4.0),
        ("0x+0y+exp(z)", up(0.0, 0.0, [0.0, 1.0]), e - 1.0, e),
        ("0x+0y+z exp(-z)", up(0.0, 0.0, [0.0, 1.0]), 1.0 - 2.0 / e, 1.0 - 1.0 / e),
        // 視線の横の位置で決まる値
        ("x y+0z", up(2.0, 3.0, [0.0, 4.0]), 24.0, 6.0),
        // 円柱・円錐・ドーナツの中を通る長さ
        ("x^(2)+0y+z^(2)≤1", up(0.6, 0.0, [-5.0, 5.0]), 1.6, 2.0),
        ("x^(2)+y^(2)≤z^(2)", up(1.0, 0.0, [-3.0, 3.0]), 4.0, 6.0),
        ("(sqrt(x^(2)+y^(2))-2)^(2)+z^(2)≤1", Ray { o: [0.0; 3], d: [1.0, 0.0, 0.0], span: [-5.0, 5.0] }, 4.0, 6.0),
    ];
    for (row, ray, right, wrong) in cases {
        let got = ask(row, &ray);
        let (total, error) = (got.number("total").unwrap_or_else(|| panic!("{row}: {}", got.head)), got.number("error").unwrap());
        assert!((total - right).abs() <= error + 1e-14 && error < 1e-6, "{row}: {total} ± {error}（{right} のはず）");
        assert!((total - wrong).abs() > error + 1e-14, "{row}: {wrong} も通ってしまう");
    }
}

/// 限りなく大きくなる点: 片側だけの極・正負の極・2 次の極
#[test]
fn unbounded_values_are_not_given_a_number() {
    for (row, span) in [("0x+0y+1/z", [0.0, 1.0]), ("0x+0y+tan(z)", [0.0, 3.0]), ("0x+0y+1/(z-0.3)^(2)", [-1.0, 1.0])] {
        let got = ask(row, &up(0.0, 0.0, span));
        assert!(got.number("total").is_none() && got.after("max").starts_with("null") && got.after("unbounded").starts_with("true"), "{row}: {}", got.head);
    }
    // 下へだけ限りなく: 一番大きい値はある（端の 0）
    let got = ask("ln(sqrt(x^(2)+y^(2)+z^(2)))", &up(0.0, 0.0, [-1.0, 1.0]));
    got.max(0.0, &[[-1.0, -1.0], [1.0, 1.0]]);
}
