//! 数の集合の計算と、割る側が詰まった商（文書 27 の NQ5）のテスト: aℤ+b とその所属・演算、平面の格子、詰まる集合、t∈ℚ の像、ℝ/ℚ・ℝ/(ℤ+√2ℤ)。
//! 答えは手で計算した値。届く文は `latexToText` の出力（`web/src/lib/latexSets.test.ts` が同じ文を留めている）
#[path = "common/view.rs"]
mod view;

use graph_core::scene::{Layer, Part, Role, Scene, Target, P3};
use view::{points, Sheet};

fn sheet(rows: &[&str], half: f64) -> Sheet {
    let mut s = Sheet::new(rows);
    s.view = [-half, half, -half, half, -half, half];
    s
}

fn drawn(l: &Layer) -> bool {
    l.name != "閉包" && !matches!(l.role, Role::Open | Role::Closed)
}

/// 描いた点（端の印を除く）。小さい順
fn dots(s: &Scene) -> Vec<P3> {
    let mut v: Vec<P3> = s.points.iter().filter(|l| drawn(l)).flat_map(points).filter(|p| p[0].is_finite()).collect();
    v.sort_by(|a, b| a.partial_cmp(b).unwrap());
    v
}

/// 数直線の上の点（ほかの座標は 0）
fn xs(s: &Scene) -> Vec<f64> {
    dots(s)
        .iter()
        .map(|p| {
            assert_eq!((p[1], p[2]), (0.0, 0.0));
            p[0] + 0.0
        })
        .collect()
}

fn on_line(rows: &[&str], half: f64) -> Vec<f64> {
    xs(&sheet(rows, half).scene(rows.len() - 1))
}

fn text(s: &Sheet, k: usize) -> String {
    format!("{} {}", s.kind(k), s.scene(k).notes.join(" "))
}

fn truth(rows: &[&str]) -> bool {
    let kind = sheet(rows, 5.0).kind(rows.len() - 1);
    assert!(kind.contains("成り立"), "{rows:?}: {kind}");
    !kind.contains("成り立たない")
}

fn close(a: &[f64], b: &[f64]) -> bool {
    a.len() == b.len() && a.iter().zip(b).all(|(a, b)| (a - b).abs() < 1e-12 * (1.0 + b.abs()))
}

// ---------------------------------------------------------------------------
// 1. aℤ + b
// ---------------------------------------------------------------------------

#[test]
fn stretched_and_shifted_integers() {
    for (row, half, want) in [
        ("2ℤ", 5.0, vec![-4.0, -2.0, 0.0, 2.0, 4.0]),
        ("-2ℤ", 5.0, vec![-4.0, -2.0, 0.0, 2.0, 4.0]),
        ("3ℤ+1", 5.0, vec![-5.0, -2.0, 1.0, 4.0]),
        ("1+3ℤ", 5.0, vec![-5.0, -2.0, 1.0, 4.0]),
        ("3ℤ-2", 5.0, vec![-5.0, -2.0, 1.0, 4.0]),
        ("ℤ+((1)/(4))", 2.0, vec![-1.75, -0.75, 0.25, 1.25]),
        ("((1)/(2))ℤ", 1.0, vec![-1.0, -0.5, 0.0, 0.5, 1.0]),
        ("2*ℤ", 3.0, vec![-2.0, 0.0, 2.0]),
        // 2 倍してから足す = 足してから 2 倍
        ("2(3ℤ+1)", 8.0, vec![-4.0, 2.0, 8.0]),
        ("6ℤ+2", 8.0, vec![-4.0, 2.0, 8.0]),
        // 分数のままなので 1/3 の倍数の 1 は、ちょうど 1
        ("((1)/(3))ℤ", 1.0, vec![-1.0, -2.0 / 3.0, -1.0 / 3.0, 0.0, 1.0 / 3.0, 2.0 / 3.0, 1.0]),
    ] {
        assert_eq!(on_line(&[row], half), want, "{row}");
        let s = sheet(&[row], half).solid().scene(0);
        assert_eq!(xs(&s), want, "3D {row}");
    }
    let near = |row: &str, half: f64, want: &[f64]| assert!(close(&on_line(&[row], half), want), "{row}: {:?}", on_line(&[row], half));
    let (p, r) = (std::f64::consts::PI, 2f64.sqrt());
    near("pi ℤ", 7.0, &[-2.0 * p, -p, 0.0, p, 2.0 * p]);
    near("sqrt(2)ℤ+1", 3.0, &[1.0 - 2.0 * r, 1.0 - r, 1.0, 1.0 + r]);
}

/// 名前が名前を何度も使う定義の並びでも、行の見分けは名前を 1 回ずつだけたどる（前は使う回数のかけ算で増えて、終わらなかった）
#[test]
fn long_chains_of_names_are_read_once() {
    let mut rows = vec!["N=2ℤ∩3ℤ".to_string(), "A=(⦃1,2⦄)".into()];
    for w in "ABCDEFGHJKLM".chars().collect::<Vec<_>>().windows(2) {
        rows.push(format!("{}=({p}∪{p}∪{p}∪{p}∪{p})", w[1], p = w[0]));
    }
    rows.push("N".into());
    let rows: Vec<&str> = rows.iter().map(String::as_str).collect();
    assert_eq!(on_line(&rows, 7.0), [-6.0, 0.0, 6.0]);
}

/// 印の無い行・印のある行・行の文は、同じ絵（前は誤りだったので）
#[test]
fn the_row_mark_does_not_matter() {
    for row in ["2ℤ", "2ℤ∩3ℤ", "ℤ+iℤ", "ℤ+ sqrt(2)ℤ"] {
        let (a, b) = (sheet(&[row], 6.0), sheet(&[row], 6.0).set("line", true));
        assert_eq!((dots(&a.scene(0)), a.kind(0)), (dots(&b.scene(0)), b.kind(0)), "{row}");
    }
}

#[test]
fn natural_numbers_go_one_way() {
    for (row, want) in [
        ("2ℕ", vec![2.0, 4.0, 6.0]),
        ("-2ℕ", vec![-6.0, -4.0, -2.0]),
        ("2(ℤ∩(0,∞))", vec![2.0, 4.0, 6.0]),
        ("2(ℤ∩[0,∞))+1", vec![1.0, 3.0, 5.0, 7.0]),
        ("3ℕ-10", vec![-7.0, -4.0, -1.0, 2.0, 5.0]),
    ] {
        assert_eq!(on_line(&[row], 7.0), want, "{row}");
    }
}

#[test]
fn a_slider_stretches_the_row() {
    let at = |a: f64, row: &str| {
        let s = sheet(&[row], 3.0).param("a", a);
        assert_eq!(s.read(0).unwrap().used_params, ["a"]);
        xs(&s.scene(0))
    };
    assert_eq!(at(1.5, "aℤ"), [-3.0, -1.5, 0.0, 1.5, 3.0]);
    assert_eq!(at(-1.5, "aℤ"), [-3.0, -1.5, 0.0, 1.5, 3.0]);
    assert_eq!(at(0.0, "aℤ"), [0.0]);
    assert_eq!(at(0.0, "aℤ+2"), [2.0]);
    assert_eq!(at(0.0, "aℕ"), [0.0]);
    assert_eq!(at(1.0, "a(ℤ∩(0,∞))"), [1.0, 2.0, 3.0]);
    assert_eq!(at(0.1, "aℤ+1").len(), 61);
    assert!(at(0.1, "aℤ+1").contains(&0.3), "0.1 は 1/10 のまま");
}

/// 遠く・拡大でも正しい所。画面の 1 画素より詰まるときは ℤ と同じ塗りの線
#[test]
fn zooming_keeps_the_points_exact() {
    let mut s = sheet(&["7ℤ+3"], 1.0);
    s.view = [1e9 - 10.0, 1e9 + 10.0, -1.0, 1.0, -1.0, 1.0];
    // 10⁹ = 7·142857142 + 6
    assert_eq!(xs(&s.scene(0)), [1e9 - 10.0, 1e9 - 3.0, 1e9 + 4.0]);
    let s = sheet(&["2ℤ"], 1e5);
    let (scene, whole) = (s.scene(0), sheet(&["ℤ"], 1e5).set("line", true).scene(0));
    assert!(dots(&scene).is_empty() && scene.lines.len() == 1 && text(&s, 0).contains("拡大すると分かれます"), "{}", text(&s, 0));
    assert_eq!(points(&scene.lines[0]).len(), points(&whole.lines[0]).len());
}

#[test]
fn definitions_and_membership() {
    assert_eq!(on_line(&["A=2ℤ", "A"], 5.0), [-4.0, -2.0, 0.0, 2.0, 4.0]);
    assert_eq!(on_line(&["A=2ℤ"], 5.0), [-4.0, -2.0, 0.0, 2.0, 4.0]);
    let s = sheet(&["A=2ℤ"], 5.0).read(0).unwrap();
    assert_eq!(s.def.as_deref(), Some("A"));
    for (rows, want) in [
        (&["4∈2ℤ"] as &[&str], true),
        (&["3∈2ℤ"], false),
        (&["3∉2ℤ"], true),
        (&["A=2ℤ", "4∈A"], true),
        (&["A=2ℤ", "5∈A"], false),
        (&["7∈3ℤ+1"], true),
        (&["-5∈3ℤ+1"], true),
        (&["((7)/(4))∈ℤ+((3)/(4))"], true),
        (&["sqrt(18)∈ sqrt(2)ℤ"], true),
        (&["3∈ sqrt(2)ℤ"], false),
        // 10²⁰ + 1 は奇数（小数では 10²⁰ と区別できない）
        (&["10^(20)+1∈2ℤ"], false),
        (&["10^(20)+1∈2ℤ+1"], true),
        (&["10^(20)∈2ℤ"], true),
        (&["-2∈2ℕ"], false),
        (&["6∈2ℤ∩3ℤ"], true),
        (&["8∈2ℤ∩3ℤ"], false),
        (&["2+3i∈ℤ+iℤ"], true),
        (&["2+((1)/(2))i∈ℤ+iℤ"], false),
        (&["1+2 sqrt(2)∈ℤ+ sqrt(2)ℤ"], true),
        (&["((1)/(2))∈ℤ+ sqrt(2)ℤ"], false),
    ] {
        assert_eq!(truth(rows), want, "{rows:?}");
    }
    // スライダーの値で変わる
    let s = |v: f64| sheet(&["A=aℤ", "6∈A"], 5.0).param("a", v);
    assert!(!s(3.0).kind(1).contains("ない") && s(4.0).kind(1).contains("ない") && s(0.0).kind(1).contains("ない"));
    assert!(s(3.0).read(1).unwrap().used_params.contains(&"a".to_string()));
}

/// 集合の演算は、整数の計算で
#[test]
fn intersections_and_differences() {
    let odd = vec![-9.0, -7.0, -5.0, -3.0, -1.0, 1.0, 3.0, 5.0, 7.0, 9.0];
    for (rows, want) in [
        (&["2ℤ∩3ℤ"] as &[&str], vec![-6.0, 0.0, 6.0]),
        (&["3ℤ∩2ℤ"], vec![-6.0, 0.0, 6.0]),
        (&["2ℤ∖6ℤ"], vec![-10.0, -8.0, -4.0, -2.0, 2.0, 4.0, 8.0, 10.0]),
        (&["ℤ∖2ℤ"], odd.clone()),
        (&["2ℤ+1"], odd.clone()),
        (&["2ℤ∩[-3,3]"], vec![-2.0, 0.0, 2.0]),
        (&["2ℤ∩(-2,3]"], vec![0.0, 2.0]),
        (&["4ℤ∪6ℤ"], vec![-8.0, -6.0, -4.0, 0.0, 4.0, 6.0, 8.0]),
        (&["2ℤ∩(2ℤ+1)"], vec![]),
        (&["(3ℤ+1)∩(4ℤ+2)"], vec![-2.0, 10.0]),
        (&["A=2ℤ", "A∩3ℤ"], vec![-6.0, 0.0, 6.0]),
        (&["A=2ℤ", "B=3ℤ", "A∩B"], vec![-6.0, 0.0, 6.0]),
        (&["A=2ℤ", "B=3ℤ", "C=A∩B", "C"], vec![-6.0, 0.0, 6.0]),
        (&["A=2ℤ", "B=A+1", "B∩3ℤ"], vec![-9.0, -3.0, 3.0, 9.0]),
        (&["A=2ℤ", "B=A+1", "B"], odd.clone()),
        (&["B=2ℤ∩3ℤ", "B"], vec![-6.0, 0.0, 6.0]),
        (&["A=2ℤ", "A+1"], odd.clone()),
        (&["A=2ℤ", "3A"], vec![-6.0, 0.0, 6.0]),
        (&["2ℕ∩3ℤ"], vec![6.0]),
        (&["⦃1,2,3,4⦄∩2ℤ"], vec![2.0, 4.0]),
        (&["2ℤ△3ℤ"], vec![-10.0, -9.0, -8.0, -4.0, -3.0, -2.0, 2.0, 3.0, 4.0, 8.0, 9.0, 10.0]),
    ] {
        assert_eq!(on_line(rows, 10.0), want, "{rows:?}");
    }
    // 分数の間隔: 1/2 と 1/3 の倍数の両方 = 整数
    assert_eq!(on_line(&["((1)/(2))ℤ∩((1)/(3))ℤ"], 2.0), [-2.0, -1.0, 0.0, 1.0, 2.0]);
    // √2 の倍数と整数は 0 だけ
    assert_eq!(on_line(&["ℤ∩ sqrt(2)ℤ"], 5.0), [0.0]);
    assert!(close(&on_line(&["2 pi ℤ∩3 pi ℤ"], 20.0), &[-6.0 * std::f64::consts::PI, 0.0, 6.0 * std::f64::consts::PI]));
    // 101ℤ と 103ℤ は詰まって見えても、共通部分は 10403 おきに分かれる
    assert_eq!(on_line(&["101ℤ∩103ℤ"], 3e4), [-20806.0, -10403.0, 0.0, 10403.0, 20806.0]);
    // 詰まって見えるときも、空のものは空、空でないものは線
    assert!(dots(&sheet(&["2ℤ∩(2ℤ+1)"], 1e5).scene(0)).is_empty() && sheet(&["2ℤ∩(2ℤ+1)"], 1e5).scene(0).lines.is_empty());
    assert_eq!(sheet(&["2ℤ∖6ℤ"], 1e5).scene(0).lines.len(), 1);
    // 数直線から抜くと、○
    let s = sheet(&["ℝ∖2ℤ"], 3.0).scene(0);
    let mut open: Vec<f64> = s.points.iter().filter(|l| l.role == Role::Open).flat_map(points).map(|p| p[0]).collect();
    open.sort_by(f64::total_cmp);
    assert_eq!((open, dots(&s).len()), (vec![-2.0, 0.0, 2.0], 0));
}

/// 直積・2 乗・補集合・種類の文
#[test]
fn products_and_complements() {
    let points = |row: &str| dots(&sheet(&[row], 6.0).scene(0));
    let grid = |a: i32, b: i32| -> Vec<P3> {
        (-6..=6).flat_map(|x| (-6..=6).map(move |y| (x, y))).filter(|(x, y)| x % a == 0 && y % b == 0).map(|(x, y)| [f64::from(x), f64::from(y), 0.0]).collect()
    };
    assert_eq!(points("2ℤ×3ℤ"), grid(2, 3));
    assert_eq!(points("2(ℤ×ℤ)"), grid(2, 2));
    let s = sheet(&["(2ℤ)^(c)"], 3.0).scene(0);
    assert_eq!(s.points.iter().filter(|l| l.role == Role::Open).map(|l| points_of(l)).sum::<usize>(), 3);
    for (row, want) in [("2ℤ∩3ℤ", "6ℤ"), ("(3ℤ+1)∩(4ℤ+2)", "12ℤ+10"), ("2ℤ∩(2ℤ+1)", "空集合"), ("ℤ+ sqrt(2)ℤ", "ℤ+√2ℤ")] {
        let kind = sheet(&[row], 6.0).kind(0);
        assert!(kind.contains(want), "{row}: {kind}");
    }
}

fn points_of(l: &Layer) -> usize {
    points(l).len()
}

/// 手で書いた条件（余り）と、全部の窓の整数で比べる
#[test]
fn set_operations_agree_with_remainders() {
    type Rule = fn(i64) -> bool;
    let rules: [(&str, Rule); 6] = [
        ("(2ℤ∪5ℤ)∖3ℤ", |n| (n % 2 == 0 || n % 5 == 0) && n % 3 != 0),
        ("4ℤ+1∪6ℤ+3", |n| n.rem_euclid(4) == 1 || n.rem_euclid(6) == 3),
        ("(4ℤ+1)∩(6ℤ+3)", |n| n.rem_euclid(12) == 9),
        ("ℤ∖(2ℤ∪3ℤ∪5ℤ)", |n| n % 2 != 0 && n % 3 != 0 && n % 5 != 0),
        ("(2ℤ△3ℤ)∩[-7,20)", |n| ((n % 2 == 0) != (n % 3 == 0)) && (-7..20).contains(&n)),
        ("(6ℤ∩10ℤ)∪(15ℤ∖2ℤ)", |n| n % 30 == 0 || (n % 15 == 0 && n % 2 != 0)),
    ];
    for (row, rule) in rules {
        let want: Vec<f64> = (-40..=40).filter(|n| rule(*n)).map(|n| n as f64).collect();
        assert_eq!(on_line(&[row], 40.0), want, "{row}");
    }
}

/// 文字の名前を替えても同じ。A が数・行列なら、今までの読みのまま
#[test]
fn names_do_not_matter() {
    for n in ["a", "k", "m", "c"] {
        let row = format!("{n}ℤ+1");
        assert_eq!(xs(&sheet(&[&row], 5.0).param(n, 3.0).scene(0)), [-5.0, -2.0, 1.0, 4.0], "{n}");
        let row = format!("{n}ℤ∩2ℤ");
        assert_eq!(xs(&sheet(&[&row], 7.0).param(n, 3.0).scene(0)), [-6.0, 0.0, 6.0], "{n}");
    }
    for d in ["A", "B", "S"] {
        let rows = [format!("{d}=3ℤ"), format!("{d}∩2ℤ")];
        assert_eq!(on_line(&[&rows[0], &rows[1]], 7.0), [-6.0, 0.0, 6.0]);
    }
    // スライダーの A
    let s = sheet(&["A+1"], 5.0).param("A", 2.0);
    assert!(!s.kind(0).contains("間隔"), "{}", s.kind(0));
}

// ---------------------------------------------------------------------------
// 2. 平面の格子
// ---------------------------------------------------------------------------

fn lattice(a: [f64; 2], b: [f64; 2], half: f64) -> Vec<[f64; 2]> {
    let mut v = Vec::new();
    for m in -60..=60 {
        for n in -60..=60 {
            let p = [m as f64 * a[0] + n as f64 * b[0], m as f64 * a[1] + n as f64 * b[1]];
            if p.iter().all(|x| x.abs() <= half + 1e-9) {
                v.push(p);
            }
        }
    }
    v
}

fn same_points(s: &Scene, want: &[[f64; 2]], what: &str) {
    let got = dots(s);
    assert_eq!(got.len(), want.len(), "{what}");
    assert!(want.iter().all(|w| got.iter().any(|g| (g[0] - w[0]).abs() < 1e-9 && (g[1] - w[1]).abs() < 1e-9 && g[2] == 0.0)), "{what}: {got:?}");
}

#[test]
fn lattices_in_the_plane() {
    let square = lattice([1.0, 0.0], [0.0, 1.0], 2.0);
    assert_eq!(square.len(), 25);
    for row in ["ℤ+iℤ", "iℤ+ℤ", "ℤ @gauss(i)", "ℤ+(1+i)ℤ", "(1,0)ℤ+(0,1)ℤ", "ℤ(1,0)+ℤ(0,1)"] {
        same_points(&sheet(&[row], 2.0).scene(0), &square, row);
        same_points(&sheet(&[row], 2.0).solid().scene(0), &square, row);
    }
    let hexagon = lattice([1.0, 0.0], [0.5, 0.75f64.sqrt()], 3.0);
    same_points(&sheet(&["(1,0)ℤ+(((1)/(2)),((sqrt(3))/(2)))ℤ"], 3.0).scene(0), &hexagon, "三角格子");
    // 3 本でも、有理数の比なら 1 つの格子: (1,0), (0,1), (1/2,1/2)
    let more = lattice([0.5, 0.5], [0.5, -0.5], 2.0);
    same_points(&sheet(&["(1,0)ℤ+(0,1)ℤ+(((1)/(2)),((1)/(2)))ℤ"], 2.0).scene(0), &more, "3 本");
    // ずらす・伸ばす
    let moved: Vec<[f64; 2]> = (-2..=1).flat_map(|x| (-2..=2).map(move |y| [x as f64 + 0.5, y as f64])).collect();
    same_points(&sheet(&["ℤ+iℤ+((1)/(2))"], 2.0).scene(0), &moved, "ずらす");
    same_points(&sheet(&["2ℤ+2iℤ"], 2.0).scene(0), &lattice([2.0, 0.0], [0.0, 2.0], 2.0), "2 倍");
    // 1 方向だけ
    same_points(&sheet(&["iℤ"], 2.0).scene(0), &[[0.0, -2.0], [0.0, -1.0], [0.0, 0.0], [0.0, 1.0], [0.0, 2.0]], "iℤ");
    // 詰まりすぎれば塗り
    let s = sheet(&["ℤ+iℤ"], 1e5);
    assert!(dots(&s.scene(0)).is_empty() && s.scene(0).fills.len() == 1, "{}", text(&s, 0));
}

#[test]
fn a_complex_slider_moves_the_lattice() {
    use graph_core::expand::{install, Defs};
    let read = |re: f64, im: f64| {
        let params = [("tau".to_string(), num_complex::Complex64::new(re, im))].into_iter().collect();
        let _d = install(Defs::parse("ℤ+ tau ℤ", &params));
        let l = graph_core::views::look("ℤ+ tau ℤ", &params, &graph_core::equation::Space::standard(), [-3.0, 3.0, -3.0, 3.0, -3.0, 3.0], true, "").unwrap();
        assert_eq!(l.used_params, ["tau"]);
        match l.plot {
            graph_core::equation::Plot::Scene(s) => *s,
            p => panic!("{}", p.kind_label()),
        }
    };
    same_points(&read(0.5, 1.0), &lattice([1.0, 0.0], [0.5, 1.0], 3.0), "τ = 1/2 + i");
    // 実数の τ = 1/2 は、数直線の (1/2)ℤ
    assert_eq!(xs(&read(0.5, 0.0)).len(), 13);
}

/// 割る側としての読みは今のまま
#[test]
fn divisors_are_read_as_before() {
    assert!(sheet(&["ℂ/(ℤ+iℤ)"], 5.0).solid().kind(0).contains("トーラス"));
    assert!(sheet(&["ℝ/2ℤ"], 5.0).kind(0).contains("周の長さ 2 の円"));
    assert!(sheet(&["ℤ/2ℤ"], 5.0).kind(0).contains("2 個の類"));
    assert!(!sheet(&["ℤ/2"], 5.0).error(0).is_empty());
}

// ---------------------------------------------------------------------------
// 3. 数直線の上で詰まる集合
// ---------------------------------------------------------------------------

#[test]
fn rational_ratios_become_one_step() {
    let sixth: Vec<f64> = (-6..=6).map(|k| k as f64 / 6.0).collect();
    for row in ["((1)/(2))ℤ+((1)/(3))ℤ", "((1)/(3))ℤ+((1)/(2))ℤ", "((1)/(6))ℤ"] {
        assert_eq!(on_line(&[row], 1.0), sixth, "{row}");
    }
    assert!(text(&sheet(&["((1)/(2))ℤ+((1)/(3))ℤ"], 1.0), 0).contains("間隔 1/6"));
    assert_eq!(on_line(&["4ℤ+6ℤ+1"], 5.0), [-5.0, -3.0, -1.0, 1.0, 3.0, 5.0]);
    // √8 = 2√2 なので √2 の倍数
    let r = 2f64.sqrt();
    assert!(close(&on_line(&[" sqrt(8)ℤ+ sqrt(2)ℤ"], 3.0), &[-2.0 * r, -r, 0.0, r, 2.0 * r]));
    let s = sheet(&["ℤ+aℤ"], 1.0).param("a", 0.75);
    assert_eq!(xs(&s.scene(0)).len(), 9);
}

#[test]
fn irrational_ratios_fill_the_line() {
    for row in ["ℤ+ sqrt(2)ℤ", " sqrt(2)ℤ+ℤ", "ℤ+ pi ℤ", "ℤ @gauss(sqrt(2))", " sqrt(2)ℤ+ sqrt(3)ℤ", "ℤ+(1+ sqrt(5))ℤ"] {
        let s = sheet(&[row], 4.0);
        let scene = s.scene(0);
        let all = text(&s, 0);
        assert!(all.contains("稠密") && all.contains("どんな区間にも"), "{row}: {all}");
        // 後ろに閉包の線、手前に係数の小さい点
        assert!(scene.lines.iter().any(|l| l.name == "閉包" && l.role == Role::Faint), "{row}");
        let v = xs(&scene);
        assert!(v.len() > 20 && v.windows(2).all(|w| w[0] < w[1]), "{row}: {}", v.len());
    }
    // 描いた点は、係数が上限までの m + n√2 の全部
    let s = sheet(&["ℤ+ sqrt(2)ℤ"], 4.0).set("q", 3).scene(0);
    let mut want: Vec<f64> = (-3..=3).flat_map(|m| (-3..=3).map(move |n| m as f64 + n as f64 * 2f64.sqrt())).filter(|v| v.abs() <= 4.0).collect();
    want.sort_by(f64::total_cmp);
    assert!(close(&xs(&s), &want), "{:?}", xs(&s));
    grows(&s, |k| (-k..=k).flat_map(|m| (-k..=k).map(move |n| m as f64 + n as f64 * 2f64.sqrt())).filter(|v| v.abs() <= 4.0).count());
}

/// ▶ のコマは 1, 2, …, N で、k 番目は上限 k の点だけ（層の初めから何個か）
fn grows(s: &Scene, count: impl Fn(i64) -> usize) {
    let f = s.frames.as_ref().expect("▶");
    assert_eq!(f.at, f.times.len() - 1);
    let track = f.tracks.iter().find(|t| matches!(t.target, Target::Points(_)) && t.part == Part::Shown).expect("点の数のコマ");
    for (k, t) in f.times.iter().enumerate() {
        assert_eq!((track.data[2 * k], track.data[2 * k + 1] as usize), (0.0, count(*t as i64)), "{t}");
    }
}

#[test]
fn undecided_ratios_are_not_claimed() {
    // sin 1 が有理数でないことは、式の形からは分からない（としておく）
    let s = sheet(&["ℤ+sin(1)ℤ"], 4.0);
    let t = text(&s, 0);
    assert!(t.contains("判定できません") && !t.contains("稠密です") && !dots(&s.scene(0)).is_empty(), "{t}");
    // 0.5 + 0.5 = 1 のような小数は、分数のまま
    assert_eq!(on_line(&["0.5ℤ+0.3ℤ"], 0.5), [-0.5, -0.4, -0.3, -0.2, -0.1, 0.0, 0.1, 0.2, 0.3, 0.4, 0.5]);
}

#[test]
fn three_generators_in_the_plane_may_crowd() {
    let s = sheet(&["ℤ+iℤ+ sqrt(2)ℤ"], 3.0);
    let t = text(&s, 0);
    assert!(t.contains("格子ではありません") && !dots(&s.scene(0)).is_empty(), "{t}");
}

// ---------------------------------------------------------------------------
// 4. 有理数を動かす像
// ---------------------------------------------------------------------------

const CIRCLE: &str = "⦃(((1-t^(2))/(1+t^(2))),((2t)/(1+t^(2))))∣t∈ℚ⦄";

fn gcd(a: i128, b: i128) -> i128 {
    if b == 0 { a.abs() } else { gcd(b, a % b) }
}

#[test]
fn rational_points_on_the_circle() {
    let s = sheet(&[CIRCLE], 2.0).set("q", 1).scene(0);
    assert_eq!(dots(&s), [[0.0, -1.0, 0.0], [0.0, 1.0, 0.0], [1.0, 0.0, 0.0]]);
    let row = CIRCLE.replace("t∈ℚ", "t∈ℚ,-1<=t<=1");
    let s = sheet(&[&row], 2.0).set("q", 7).scene(0);
    // 分数のまま: t = p/q の点は ((q² − p²)/(q² + p²), 2pq/(q² + p²))
    let mut want: Vec<P3> = Vec::new();
    for q in 1..=7i128 {
        for p in (-q..=q).filter(|p| gcd(*p, q) == 1) {
            let (a, b, c) = (q * q - p * p, 2 * p * q, q * q + p * p);
            assert_eq!(a * a + b * b, c * c);
            want.push([a as f64 / c as f64, b as f64 / c as f64, 0.0]);
        }
    }
    want.sort_by(|a, b| a.partial_cmp(b).unwrap());
    assert_eq!(dots(&s), want);
    grows(&s, |n| (1..=n as i128).map(|q| (-q..=q).filter(|p| gcd(*p, q) == 1).count()).sum());
    let t = text(&sheet(&[CIRCLE], 2.0), 0);
    assert!(t.contains("分母") && t.contains("まで") && t.contains("稠密"), "{t}");
    // 薄い曲線は円の上
    let line = s.lines.iter().find(|l| l.role == Role::Faint).expect("薄い曲線");
    assert!(points(line).iter().filter(|p| p[0].is_finite()).all(|p| (p[0] * p[0] + p[1] * p[1] - 1.0).abs() < 1e-12));
    // 名前を替えても同じ
    let other = CIRCLE.replace('t', "s");
    assert_eq!(dots(&sheet(&[&other], 2.0).set("q", 5).scene(0)), dots(&sheet(&[CIRCLE], 2.0).set("q", 5).scene(0)));
}

#[test]
fn rational_images_with_conditions() {
    // 0 ≤ t ≤ 1 の分母 4 まで: 0, 1/4, 1/3, 1/2, 2/3, 3/4, 1
    let want: Vec<P3> = [0.0, 0.25, 1.0 / 3.0, 0.5, 2.0 / 3.0, 0.75, 1.0].map(|t: f64| [t, 0.0, 0.0]).to_vec();
    let parabola = |s: &Sheet| {
        let got = dots(&s.scene(0));
        assert_eq!(got.iter().map(|p| [p[0], 0.0, 0.0]).collect::<Vec<_>>(), want);
        assert!(got.iter().all(|p| (p[1] - p[0] * p[0]).abs() < 1e-15));
    };
    for row in ["⦃(t,t^(2))∣t∈ℚ,0<=t<=1⦄", "⦃(t,t^(2))∣t∈ℚ∩[0,1]⦄", "⦃(t,t^(2))∣(t∈ℚ)∧(0<=t<=1)⦄"] {
        parabola(&sheet(&[row], 2.0).set("q", 4));
    }
    // 数直線の像: t² は ±t で同じ点（1 つにする）
    let s = sheet(&["⦃t^(2)∣t∈ℚ,-1<=t<=1⦄"], 2.0).set("q", 4).scene(0);
    assert_eq!(xs(&s), [0.0, 1.0 / 16.0, 1.0 / 9.0, 0.25, 4.0 / 9.0, 9.0 / 16.0, 1.0]);
    assert_eq!(s.points.iter().filter(|l| drawn(l)).map(|l| points(l).iter().filter(|p| p[0].is_finite()).count()).sum::<usize>(), 7);
    // ℚ∩[0,1] だけの行
    assert_eq!(xs(&sheet(&["ℚ∩[0,1]"], 2.0).set("line", true).set("q", 3).scene(0)), [0.0, 1.0 / 3.0, 0.5, 2.0 / 3.0, 1.0]);
    // 表示範囲の外へ出る t は調べない・スライダー
    let s = sheet(&["⦃(t,c t)∣t∈ℚ⦄"], 2.0).param("c", 0.5).set("q", 1);
    assert_eq!(dots(&s.scene(0)), [[-2.0, -1.0, 0.0], [-1.0, -0.5, 0.0], [0.0, 0.0, 0.0], [1.0, 0.5, 0.0], [2.0, 1.0, 0.0]]);
    assert_eq!(s.read(0).unwrap().used_params, ["c"]);
    // 条件が 1 点だけなら、稠密とは言わない
    let s = sheet(&["⦃(t,1)∣t∈ℚ,t^(2)=((1)/(4))⦄"], 2.0);
    assert!(!text(&s, 0).contains("稠密"), "{}", text(&s, 0));
    assert_eq!(dots(&s.scene(0)), [[-0.5, 1.0, 0.0], [0.5, 1.0, 0.0]]);
    // 名前の行・複素数の像（1 の累乗根）
    let s = sheet(&["S=⦃(t,1)∣t∈ℚ,0<=t<=1⦄", "S"], 2.0).set("q", 2);
    assert_eq!(dots(&s.scene(1)).len(), 3);
    let s = sheet(&["⦃e^(2 pi it)∣t∈ℚ,0<=t<=1⦄"], 2.0).set("q", 4).scene(0);
    assert_eq!(dots(&s).len(), 6, "0 と 1 は同じ点: 1, −1, ω, ω², i, −i");
}

#[test]
fn irrational_images_are_only_described() {
    for row in ["⦃(t,t^(2))∣t∉ℚ⦄", "⦃(t,t^(2))∣t∈ℝ∖ℚ⦄"] {
        let s = sheet(&[row], 3.0);
        let scene = s.scene(0);
        assert!(dots(&scene).is_empty() && scene.lines.iter().all(|l| l.role == Role::Faint) && scene.lines.len() == 1, "{row}");
        assert!(text(&s, 0).contains("稠密"), "{}", text(&s, 0));
    }
    let s = sheet(&["ℝ∖ℚ"], 3.0).set("line", true);
    assert!(text(&s, 0).contains("稠密") && dots(&s.scene(0)).is_empty(), "{}", text(&s, 0));
}

/// t → ∞ で行き先の決まらない像は、曲線を途中で止めて、そう書く。成り立つ有理数が無ければ、そう書く
#[test]
fn wandering_and_empty_images() {
    let s = sheet(&["⦃(cos(t),sin(t))∣t∉ℚ⦄"], 2.0);
    assert!(s.scene(0).lines[0].len() < 20_000 && text(&s, 0).contains("16 まで"), "{} {}", s.scene(0).lines[0].len(), text(&s, 0));
    let s = sheet(&["⦃(t,1)∣t∈ℚ,t^(2)=2⦄"], 2.0);
    assert!(dots(&s.scene(0)).is_empty() && text(&s, 0).contains("ありません") && !text(&s, 0).contains("稠密"));
}

/// 和の中でも、点が消えない
#[test]
fn a_union_keeps_the_rational_points() {
    let s = sheet(&["⦃(t,0)∣t∈ℚ,0<=t<=1⦄∪⦃(0,2)⦄"], 3.0).set("q", 2);
    let m = s.mesh(0);
    assert!(!m.positions().is_empty(), "{}", m.kind());
}

// ---------------------------------------------------------------------------
// 5. 割る側が詰まった商
// ---------------------------------------------------------------------------

/// 点の層（色の番号, 名前, 点）
fn layers(s: &Scene) -> Vec<(u8, String, Vec<f64>)> {
    s.points.iter().map(|l| (l.tone, l.name.clone(), points(l).iter().filter(|p| p[0].is_finite()).map(|p| p[0]).collect())).collect()
}

#[test]
fn dense_quotients_show_two_classes() {
    for row in ["ℝ/ℚ", "ℝ/(ℤ+sqrt(2)ℤ)", "ℝ/(ℤ+ sqrt(2)ℤ)", "((ℝ)/(ℚ))"] {
        for view in ["", "domain", "cover"] {
            let s = sheet(&[row], 3.0).set("view", view);
            let scene = s.scene(0);
            let t = text(&s, 0);
            assert!(t.contains("基本の領域") && t.contains("貼った形") && t.contains("ありません") && t.contains("詰まって"), "{row}: {t}");
            let list = layers(&scene);
            assert_eq!(list.len(), 2, "{row}");
            assert!(list[0].0 != list[1].0 && list[0].1 != list[1].1, "違う色・違う名前");
            assert!(list.iter().all(|l| l.2.len() > 10 && l.2.contains(&0.0) == (l.0 == list[0].0)), "{row}");
            assert!(!list[0].2.iter().any(|a| list[1].2.iter().any(|b| (a - b).abs() < 1e-9)), "2 つの類は交わらない");
            assert!(scene.frames.is_some() && scene.fills.is_empty(), "{row}");
        }
    }
    // [0] は分母 2 までの有理数
    let s = sheet(&["ℝ/ℚ"], 1.0).set("q", 2).scene(0);
    let mut zero = layers(&s)[0].2.clone();
    zero.sort_by(f64::total_cmp);
    assert_eq!(zero, [-1.0, -0.5, 0.0, 0.5, 1.0]);
    // 有理数の比なら、今までどおりの円
    assert!(sheet(&["ℝ/(ℤ+((1)/(2))ℤ)"], 3.0).kind(0).contains("周の長さ 0.5 の円"));
}

#[test]
fn classes_are_compared_from_the_form() {
    for (row, want) in [
        ("[0]_(ℝ/ℚ)=[sqrt(2)]_(ℝ/ℚ)", "違う類"),
        ("[((1)/(2))]_(ℝ/ℚ)=[0]_(ℝ/ℚ)", "同じ類"),
        ("[sqrt(2)+((1)/(3))]_(ℝ/ℚ)=[sqrt(2)]_(ℝ/ℚ)", "同じ類"),
        ("[sqrt(2)]_(ℝ/ℚ)=[sqrt(3)]_(ℝ/ℚ)", "違う類"),
        ("[pi]_(ℝ/ℚ)=[0]_(ℝ/ℚ)", "違う類"),
        ("[sin(1)]_(ℝ/ℚ)=[0]_(ℝ/ℚ)", "判定できません"),
        ("[3+2 sqrt(2)]_(ℝ/(ℤ+sqrt(2)ℤ))=[0]_(ℝ/(ℤ+sqrt(2)ℤ))", "同じ類"),
        ("[((1)/(2))]_(ℝ/(ℤ+sqrt(2)ℤ))=[0]_(ℝ/(ℤ+sqrt(2)ℤ))", "違う類"),
        ("[((sqrt(2))/(2))]_(ℝ/(ℤ+sqrt(2)ℤ))=[0]_(ℝ/(ℤ+sqrt(2)ℤ))", "違う類"),
        ("[sqrt(3)]_(ℝ/(ℤ+sqrt(2)ℤ))=[0]_(ℝ/(ℤ+sqrt(2)ℤ))", "違う類"),
    ] {
        let s = sheet(&[row], 3.0);
        let kind = s.kind(0);
        assert!(kind.contains(want), "{row}: {kind}");
        assert_eq!(layers(&s.scene(0)).len(), if want == "同じ類" { 1 } else { 2 }, "{row}");
    }
    let s = sheet(&["T=ℝ/ℚ", "@class(((1)/(2)),T)"], 3.0);
    assert!(s.kind(1).contains("の類"), "{}", s.kind(1));
    assert!(layers(&s.scene(1))[0].2.contains(&0.5));
}
