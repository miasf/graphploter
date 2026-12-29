//! 自分で決めた経路に沿った極限（issue 127。`core/src/views/approach.rs`）のテスト。答えは手で計算したもの。
//! 行の文は `latexToText` の出力
#[path = "common/view.rs"]
mod view;

use graph_core::scene::{Role, Scene};
use view::{points, Sheet};

fn sheet(row: &str, paths: &str) -> Sheet {
    Sheet::new(&[row]).set("paths", paths)
}

fn told(s: &Scene) -> String {
    s.notes.join(" ／ ")
}

/// 経路 k（1 から）の注
#[track_caller]
fn along(s: &Scene, k: usize) -> String {
    let head = format!("経路 {k}: ");
    s.notes.iter().find_map(|n| n.strip_prefix(&head)).unwrap_or_else(|| panic!("経路 {k} が無い: {}", told(s))).to_string()
}

const F: &str = "@mlim((x,y),(0,0)) ((x y)/(x^(2)+y^(2)))";
const G: &str = "@mlim((x,y),(0,0)) ((x^(2) y)/(x^(4)+y^(2)))";

#[test]
fn values_along_paths() {
    // (行, 経路, 経路ごとの値, 極限なしか)
    let table: &[(&str, &str, &[&str], bool)] = &[
        (F, "(t,0);;(t,t)", &["$0$", r"$\frac{1}{2}$"], true),
        // 傾き 3: 3/(1+9)
        (F, "y=3x;;x=3y", &[r"$\frac{3}{10}$", r"$\frac{3}{10}$"], false),
        (F, "y=x;;y=-x", &[r"$\frac{1}{2}$", r"$- \frac{1}{2}$"], true),
        // 直線ではすべて 0、放物線では 1/2
        (G, "y=x;;y=-2x;;x=0", &["$0$", "$0$", "$0$"], false),
        (G, "y=x;;(t,t^(2))", &["$0$", r"$\frac{1}{2}$"], true),
        (G, "y=2x^(2)", &[r"$\frac{2}{5}$"], false),
        // 名前が違っても・点が原点でなくても（(1+t, 2+t²) は、倍精度では別の経路に乗る）
        ("@mlim((u,v),(1,2)) (((u-1)^(2) (v-2))/((u-1)^(4)+(v-2)^(2)))", "(1+t,2+t^(2));;(1+t,2+t)", &[r"$\frac{1}{2}$", "$0$"], true),
        ("@mlim((u,v),(1,2)) (((u-1)^(2) (v-2))/((u-1)^(4)+(v-2)^(2)))", "v=2+(u-1)^(2)", &[r"$\frac{1}{2}$"], false),
        // 続いている関数はどこを通っても同じ
        ("@mlim((x,y),(0,0)) (x^(2)+y^(2))", "(t,sin t);;(t^(3),t);;y=x^(5)", &["$0$", "$0$", "$0$"], false),
        ("@mlim((x,y),(0,0)) ((x^(2) y)/(x^(2)+y^(2)))", "(t,t);;y=x^(2)", &["$0$", "$0$"], false),
        // 3 変数
        ("@mlim((x,y,z),(0,0,0)) ((x y+z^(2))/(x^(2)+y^(2)+z^(2)))", "(t,t,0);;(0,0,t);;(t,0,0)", &[r"$\frac{1}{2}$", "$1$", "$0$"], true),
    ];
    for (row, paths, want, none) in table {
        let s = sheet(row, paths).over(0);
        for (k, w) in want.iter().enumerate() {
            assert_eq!(along(&s, k + 1).replace(' ', ""), w.replace(' ', ""), "{row} ／ {paths}: {}", told(&s));
        }
        assert_eq!(s.notes[0].starts_with("極限なし"), *none, "{row} ／ {paths}: {}", told(&s));
        assert_eq!(s.notes[0].contains("まだ言えません"), !none, "{row} ／ {paths}: {}", told(&s));
    }
}

#[test]
fn both_sides_of_one_path() {
    // x/|x| は右から 1、左から −1
    let s = sheet("@mlim((x,y),(0,0)) ((x)/(sqrt(x^(2)+y^(2))))", "(t,0)").over(0);
    assert!(along(&s, 1).contains("0⁺ で $1$") && along(&s, 1).contains("0⁻ で $-1$") && s.notes[0].starts_with("極限なし"), "{}", told(&s));
    // √t は t > 0 だけ
    let s = sheet(F, "(t,sqrt(t))").over(0);
    assert_eq!(along(&s, 1), "$0$", "{}", told(&s));
}

#[test]
fn oscillation_and_infinity() {
    let s = sheet("@mlim((x,y),(0,0)) sin(((1)/(x^(2)+y^(2))))", "(t,0)").over(0);
    assert!(along(&s, 1).contains("振動") && s.notes[0].starts_with("極限なし"), "{}", told(&s));
    let s = sheet("@mlim((x,y),(0,0)) ((1)/(x^(2)+y^(2)))", "(t,0);;(t,t)").over(0);
    assert!(along(&s, 1).contains("+∞") && !s.notes[0].starts_with("極限なし"), "{}", told(&s));
}

#[test]
fn sliders_and_functions_work_in_paths() {
    let s = Sheet::new(&["f(x,y)=((x y)/(x^(2)+y^(2)))", "h(s)=2s", "@mlim((x,y),(0,0)) f(x,y)"]).param("m", 2.0).set("paths", "y=m x;;(t,h(t))").over(2);
    for k in [1, 2] {
        assert!(along(&s, k) == r"$\frac{2}{5}$", "{}", told(&s));
    }
}

/// ▶ の途中の半端な傾きでは、何十桁の分数でなく近似値を書く。違うことは、厳密値で確かめてある
#[test]
fn long_fractions_are_rounded() {
    let slope = 1.0 / 3.0 + 0.017_283_9;
    let s = sheet(F, "(t,m t);;(t,0)").param("m", slope).over(0);
    let want = slope / (1.0 + slope * slope);
    let got: f64 = along(&s, 1).strip_prefix("≈ ").unwrap_or_else(|| panic!("{}", told(&s))).parse().unwrap();
    assert!((got - want).abs() < 1e-9 && s.notes[0].contains("式の計算で確かめました"), "{}", told(&s));
    // 短い分数は、そのまま: m = −3/2 なら −6/13
    let s = sheet(F, "(t,m t)").param("m", -1.5).over(0);
    assert_eq!(along(&s, 1).replace(' ', ""), r"$-\frac{6}{13}$", "{}", told(&s));
}

#[test]
fn wrong_paths_say_why() {
    for (paths, want) in [
        ("(1+t,t)", "へ行きません"),
        ("(0,0)", "点から動きません"),
        ("(t,t,t)", "形で書いてください"),
        ("(t,q)", "文字 q は使えません"),
        ("y=y+x", "だけを使ってください"),
        ("(((t", "読めません"),
    ] {
        let s = sheet(F, paths).over(0);
        assert!(along(&s, 1).contains(want), "{paths}: {}", told(&s));
        assert!(s.lines.is_empty());
    }
    // 読めない経路があっても、ほかは比べる。番号は書いた順のまま
    let s = sheet(F, "(t,q);;(t,0);;(t,t)").over(0);
    assert!(s.notes[0].contains("経路 2 では $0$") && s.notes[0].contains("経路 3"), "{}", told(&s));
}

#[test]
fn picture_follows_the_surface() {
    let s = sheet(G, "y=x;;(t,t^(2))").solid().over(0);
    assert_eq!(s.lines.len(), 2);
    for p in points(&s.lines[1]).iter().filter(|p| p[0].is_finite()) {
        assert!((p[1] - p[0] * p[0]).abs() < 1e-9 && (p[2] - 0.5).abs() < 1e-9, "{p:?}");
    }
    let ends = s.points.iter().find(|l| l.role == Role::Open).expect("行き先の丸");
    let mut z: Vec<f64> = points(ends).iter().map(|p| p[2]).collect();
    z.sort_by(f64::total_cmp);
    assert!(z.len() == 2 && z[0].abs() < 1e-12 && (z[1] - 0.5).abs() < 1e-12, "{z:?}");
    let f = s.frames.as_ref().expect("▶");
    assert!(f.times.windows(2).all(|w| w[1] < w[0]) && f.times[f.times.len() - 1] > 0.0);
    // 2D では平面の上（下に等高線を敷く）
    let s = sheet(G, "y=x;;(t,t^(2))").over(0);
    assert_eq!(s.lines.len(), 3);
    assert!(points(&s.lines[1]).iter().filter(|p| p[0].is_finite()).all(|p| p[2] == 0.0));
}

/// 2D の等高線: xy/(x²+y²) = c は原点を通る直線。どの線の上でも、値の色は、その点の関数の値
#[test]
fn contours_under_the_paths() {
    let f = |p: &[f64; 3]| p[0] * p[1] / (p[0] * p[0] + p[1] * p[1]);
    let s = sheet(F, "(t,0)").over(0);
    let line = s.lines.iter().find(|l| l.name.starts_with("等高線")).expect("等高線");
    let pts = points(line);
    assert_eq!(pts.len(), line.values.len());
    let mut levels: Vec<i64> = Vec::new();
    for (p, c) in pts.iter().zip(&line.values).filter(|(p, _)| p[0].is_finite()) {
        // 升の 1 辺 1/8 の中を直線でつなぐ。原点の近くは粗い
        if p[0].hypot(p[1]) > 2.0 {
            assert!((f(p) - *c as f64).abs() < 2e-3, "{p:?} の値 {} と色 {c}", f(p));
        }
        levels.push((*c as f64 * 100.0).round() as i64);
    }
    levels.sort_unstable();
    levels.dedup();
    assert!(levels.len() >= 5 && levels.contains(&0) && levels.contains(&40) && levels.contains(&-40), "{levels:?}");
    // 3D と、値がどこも同じ関数には無い
    assert!(sheet(F, "(t,0)").solid().over(0).lines.iter().all(|l| !l.name.starts_with("等高線")));
    assert!(sheet("@mlim((x,y),(0,0)) (x^(0) y^(0))", "(t,t)").over(0).lines.iter().all(|l| !l.name.starts_with("等高線")));
}

#[test]
fn no_setting_no_change() {
    assert!(Sheet::new(&[F]).read(0).expect("読める").over.is_none());
    assert!(sheet(F, " ;; ").read(0).expect("読める").over.is_none());
    // ほかの行の種類には何もしない
    assert!(sheet("y=x^(2)", "(t,t)").read(0).expect("読める").over.is_none());
}

/// 道の色は 1 番から順で、下のグラフの線と同じ。決まった経路の線は、自分の経路を置いた行では描かない
#[test]
fn own_paths_replace_the_usual_ones() {
    let s = sheet(G, "(t,q);;y=x;;(t,t^(2))").solid();
    let scene = s.over(0);
    assert_eq!(scene.lines.iter().map(|l| l.tone).collect::<Vec<_>>(), [1, 2]);
    assert_eq!(scene.graphs[0].series.iter().map(|l| l.name.as_str()).collect::<Vec<_>>(), ["", "経路 2", "経路 3"]);
    let labels: Vec<_> = scene.labels.iter().map(|l| l.at).collect();
    assert!(labels.len() == 2 && (0..3).any(|k| (labels[0][k] - labels[1][k]).abs() > 0.1), "{labels:?}");
    assert!(s.mesh(0).take_multi_paths().is_empty());
    // 無い・読めない経路だけなら、今までどおり
    assert!(!Sheet::new(&[G]).solid().mesh(0).take_multi_paths().is_empty());
    assert!(!sheet(G, "(t,q)").solid().mesh(0).take_multi_paths().is_empty());
}
