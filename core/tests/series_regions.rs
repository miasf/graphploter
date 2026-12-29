//! 級数の収束する範囲: 式の下のボタン「収束する範囲」（⚙ の `psband`）の図と、範囲を書かない $\sum_n$。答えは手計算
//!
//! 範囲は、集合に名前の付いた書き方（区間）・定義のとおりの $\{x\mid\sum a_nx^n\text{ が収束}\}$・図の文の 3 通りで見る

#[path = "common/view.rs"]
mod view;

use graph_core::equation::Plot;
use graph_core::scene::{Act, Role, Scene};
use view::{points, Sheet};

fn kind(lines: &[&str]) -> String {
    match Sheet::new(lines).read(lines.len() - 1) {
        Ok(l) => l.kind,
        Err(e) => format!("誤り: {e}"),
    }
}

fn judged(truth: bool, lines: &[&str]) {
    let k = kind(lines);
    let want = if truth { "成り立つ（真）" } else { "成り立たない（偽）" };
    assert!(k.starts_with(want), "{lines:?}: {k}");
}

/// ボタンを押した図（`draw` は ⚙ の psdraw）
fn band(row: &str, draw: &str) -> Scene {
    let s = Sheet::new(&[row]).set("pscircle", true).set("psband", true).set("psdraw", draw);
    let l = s.read(0).unwrap_or_else(|e| panic!("{row}: {e}"));
    l.over.unwrap_or_else(|| match l.plot {
        Plot::Scene(s) => *s,
        p => panic!("{row}: {}", p.kind_label()),
    })
}

/// 帯の左右の端（無ければ None）
fn span(s: &Scene) -> Option<[f64; 2]> {
    let l = s.fills.iter().find(|l| l.name == "収束する範囲")?;
    let xs: Vec<f64> = points(l).iter().map(|p| p[0]).collect();
    Some([xs.iter().copied().fold(f64::INFINITY, f64::min), xs.iter().copied().fold(f64::NEG_INFINITY, f64::max)])
}

fn ends(s: &Scene, role: Role) -> Vec<f64> {
    s.points.iter().filter(|l| l.role == role).flat_map(points).map(|p| p[0]).collect()
}

/// 級数・帯・含む端・含まない端・集合の書き方（真）・まちがった集合
#[test]
fn bands_and_ends() {
    for (sum, want, closed, open, truth, wrong) in [
        ("@sum(n,0,∞) x^(n)", [-1.0, 1.0], vec![], vec![-1.0, 1.0], "(-1,1)", "[-1,1)"),
        ("@sum(n,1,∞) x^(n)/n", [-1.0, 1.0], vec![-1.0], vec![1.0], "[-1,1)", "[-1,1]"),
        ("@sum(n,1,∞) x^(n)/n^(2)", [-1.0, 1.0], vec![-1.0, 1.0], vec![], "[-1,1]", "(-1,1)"),
        ("@sum(n,0,∞) (x-1)^(n)/3^(n)", [-2.0, 4.0], vec![], vec![-2.0, 4.0], "(-2,4)", "[-2,4]"),
        ("@sum(k,1,∞) (-1)^(k)*(x+2)^(k)/(k*2^(k))", [-4.0, 0.0], vec![0.0], vec![-4.0], "(-4,0]", "[-4,0]"),
        ("@sum(m,1,∞) x^(2m)/m", [-1.0, 1.0], vec![], vec![-1.0, 1.0], "(-1,1)", "[-1,1]"),
        ("@sum(n,1,∞) n*x^(n)/5^(n)", [-5.0, 5.0], vec![], vec![-5.0, 5.0], "(-5,5)", "[-5,5)"),
    ] {
        for row in [sum.to_string(), format!("y={sum}"), format!("g(x)={sum}")] {
            let s = band(&row, "sum");
            let got = span(&s).unwrap_or_else(|| panic!("{row}: 帯が無い"));
            assert!((got[0] - want[0]).abs() < 1e-9 && (got[1] - want[1]).abs() < 1e-9, "{row}: {got:?}");
            assert_eq!((ends(&s, Role::Closed), ends(&s, Role::Open)), (closed.clone(), open.clone()), "{row}");
        }
        judged(true, &[&format!("⦃x∣{sum} が収束⦄={truth}")]);
        judged(false, &[&format!("⦃x∣{sum} が収束⦄={wrong}")]);
    }
}

/// どこでも・1 点だけ
#[test]
fn everywhere_and_one_point() {
    let s = band("@sum(n,0,∞) x^(n)/n!", "sum");
    assert_eq!(span(&s), Some([-10.0, 10.0]));
    let s = band("y=@sum(n,0,∞) n!*x^(n)", "sum");
    assert!(span(&s).is_none() && ends(&s, Role::Closed) == [0.0], "{:?}", s.notes);
    judged(true, &["⦃x∣@sum(n,0,∞) n!*x^(n) が収束⦄=⦃0⦄"]);
    judged(false, &["⦃x∣@sum(n,0,∞) n!*x^(n) が収束⦄=∅"]);
}

/// 端での言い分け: 行き来・振れ幅・∞ へ・条件収束・絶対収束
#[test]
fn ends_are_told_apart() {
    for (row, left, right) in [
        ("@sum(n,0,∞) x^(n)", "くり返して", "+∞ へ"),
        ("@sum(n,1,∞) x^(n)/n", "条件収束", "+∞ へ"),
        ("@sum(n,1,∞) x^(n)/n^(2)", "絶対収束", "絶対収束"),
        ("@sum(n,1,∞) n*x^(n)", "振れ幅が 0 に縮まず", "+∞ へ"),
        ("@sum(n,0,∞) (x-1)^(n)/3^(n)", "くり返して", "+∞ へ"),
    ] {
        let s = band(row, "sum");
        let e: Vec<&String> = s.notes.iter().filter(|n| n.starts_with("端 ")).collect();
        assert!(e.len() == 2 && e[0].contains(left) && e[1].contains(right), "{row}: {e:?}");
    }
}

/// 部分和は、重ねるまで描かない。ボタンは同じ所で「重ねる」「外す」が入れ替わる
#[test]
fn partial_sums_wait_for_the_button() {
    for row in ["@sum(n,1,∞) x^(n)/n", "y=@sum(n,0,∞) x^(n)"] {
        let (off, on) = (band(row, "sum"), band(row, "both"));
        let has = |s: &Scene| s.lines.iter().any(|l| l.name.starts_with("部分和"));
        assert!(!has(&off) && off.frames.is_none(), "{row}");
        assert!(has(&on) && on.frames.is_some(), "{row}");
        assert_eq!((off.actions[0].label.as_str(), &off.actions[0].what), ("部分和を重ねる", &Act::Set("psdraw".into(), "both".into())));
        assert_eq!((on.actions[0].label.as_str(), &on.actions[0].what), ("部分和を外す", &Act::Set("psdraw".into(), "sum".into())));
    }
    // 値だけの行にも、和の曲線 y = Σ を描く
    let l = Sheet::new(&["@sum(n,1,∞) x^(n)/n"]).set("pscircle", true).set("psband", true).read(0).unwrap();
    assert!(matches!(l.plot, Plot::Explicit { axis: 1, .. }), "{}", l.kind);
}

/// 複素数の級数は収束円。円の中の塗りだけで、部分和の色は重ねたときだけ
#[test]
fn complex_series_have_a_disc() {
    let row = "@sum(n,1,∞) (z-i)^(n)/(n*2^(n))";
    let (off, on) = (band(row, "sum"), band(row, "both"));
    let l = off.fills.iter().find(|l| l.name == "収束する範囲").expect("塗り");
    for p in points(l) {
        assert!(p[0].hypot(p[1] - 1.0) < 2.0 + 1e-9);
    }
    assert!(off.cells.is_none() && off.frames.is_none() && off.lines.iter().any(|l| l.name.starts_with("収束円")));
    assert!(on.cells.is_some() && on.frames.is_some());
    // 周の上で発散するのは z = 2 + i だけ
    let open: Vec<_> = off.points.iter().filter(|l| l.role == Role::Open).flat_map(points).collect();
    assert!(open.len() == 1 && (open[0][0] - 2.0).abs() < 1e-9 && (open[0][1] - 1.0).abs() < 1e-9, "{open:?}");
}

/// 決められない級数には帯を描かず、今までの説明のまま
#[test]
fn undecided_series_stay() {
    let row = "y=@sum(n,1,∞) sin(n*x)/n";
    let s = Sheet::new(&[row]);
    let l = s.clone().set("pscircle", true).set("psband", true).read(0).unwrap();
    assert!(l.kind.contains("打ち切り") && l.kind == s.kind(0), "{}", l.kind);
    assert!(l.over.is_none_or(|o| o.fills.is_empty() && o.lines.is_empty()));
}

/// 範囲を書かない Σ: べき級数だけ 0（番号だけの分母が 0 になるなら 1）から ∞ までと読み、注に書く
#[test]
fn sums_without_a_range() {
    for (bare, full, from) in [
        ("@sumset(n; ⊤) (x-1)^(n)/3^(n)", "@sum(n,0,∞) (x-1)^(n)/3^(n)", "n = 0"),
        ("@sumset(k; ⊤) x^(k)/k", "@sum(k,1,∞) x^(k)/k", "k = 1"),
        ("@sumset(n; ⊤) x^(n)/(n+1)", "@sum(n,0,∞) x^(n)/(n+1)", "n = 0"),
    ] {
        let (a, b) = (kind(&[&format!("y={bare}")]), kind(&[&format!("y={full}")]));
        let head = b.split('（').next().unwrap();
        assert!(a.starts_with(head) && a.contains(&format!("{from} から ∞")), "{a}");
        let range = |k: &str| k.split("収束する範囲は ").nth(1).map(|t| t.split('。').next().unwrap().to_string());
        assert!(range(&a).is_some() && range(&a) == range(&b), "{a} / {b}");
        judged(true, &[&format!("⦃x∣{bare} が収束⦄=⦃x∣{full} が収束⦄")]);
    }
    // 別の行の関数でも: Σ 1/n² = π²/6
    assert_eq!(graph_core::exact_eval("f(1)", "f(x)=@sumset(n; ⊤) x^(n)/n^(2)", "", &[], "", 0.0).latex(), "\\frac{\\pi^{2}}{6}");
    // 行列の縮約・べきでない和は、今までのまま
    assert_eq!(kind(&["A=⟦1,2;3,4⟧", "@sumset(k; ⊤) A_(1k)A_(k1)=7"]).split('（').next(), Some("成り立つ"));
    assert!(kind(&["y=@sumset(n; ⊤) sin(n*x)"]).starts_with("誤り"));
}
