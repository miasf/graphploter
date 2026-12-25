//! ε と δ（文書 30 の DF3。`core/src/views/neighborhood.rs`）のテスト。答えは手で計算したもの。
//! 行の文は `latexToText` の出力
#[path = "common/view.rs"]
mod view;

use graph_core::scene::{Role, Scene};
use view::{points, Sheet};

/// ⚙ を入れた最後の行の絵
fn scene(rows: &[&str], eps: f64) -> Scene {
    with(rows, eps, &[])
}

fn sheet(rows: &[&str], eps: f64, settings: &[(&str, &str)]) -> Sheet {
    settings.iter().fold(Sheet::new(rows).set("nbhd", true).set("nbeps", eps), |s, (k, v)| s.set(k, v))
}

fn with(rows: &[&str], eps: f64, settings: &[(&str, &str)]) -> Scene {
    sheet(rows, eps, settings).over(rows.len() - 1)
}

fn told(s: &Scene) -> String {
    s.notes.join(" ／ ")
}

/// 注の中の「頭 = 数」の数
#[track_caller]
fn number(s: &Scene, head: &str) -> f64 {
    let all = told(s);
    let rest = all.split(&format!("{head} = ")).nth(1).unwrap_or_else(|| panic!("「{head} = 」が無い: {all}"));
    rest.chars().take_while(|c| c.is_ascii_digit() || *c == '.').collect::<String>().parse().unwrap_or_else(|_| panic!("数でない: {all}"))
}

const DELTA: &str = "使える最大の δ";
const N: &str = "使える最小の N";
const PROVEN: &str = "区間演算で確かめました";

#[track_caller]
fn delta(rows: &[&str], eps: f64, settings: &[(&str, &str)], want: f64) {
    let s = with(rows, eps, settings);
    let d = number(&s, DELTA);
    assert!((d - want).abs() <= 1e-4 * want, "{rows:?}: δ = {d}、答えは {want}（{}）", told(&s));
    assert!(told(&s).contains(PROVEN), "{rows:?}: {}", told(&s));
}

#[test]
fn delta_of_limits() {
    use std::f64::consts::{E, FRAC_PI_6, PI};
    // (行, ε, δ)
    let table: &[(&str, f64, f64)] = &[
        // x² < 4 + ε のほうが先に外れる
        ("@lim(x,2) x^(2)", 0.5, 4.5f64.sqrt() - 2.0),
        ("@lim(x,2) x^(2)", 0.01, 4.01f64.sqrt() - 2.0),
        ("@lim(x,1) 2x", 0.5, 0.25),
        ("@lim(x,-3) (5-4x)", 0.1, 0.025),
        // 約せる: x + 2
        ("@lim(x,2) ((x^(2)-4)/(x-2))", 0.3, 0.3),
        // 1/x: 1 < 1/x + ε の左側が先（x = 1/(1+ε)）
        ("@lim(x,1) ((1)/(x))", 0.5, 1.0 / 3.0),
        ("@lim(x,0) sin x", 0.5, FRAC_PI_6),
        ("@lim(x,0) e^(x)", 1.0, 2f64.ln()),
        ("@lim(x,0) abs(x)", 0.2, 0.2),
        // 片側: √x < ε は x < ε²
        ("@lim(x,0,1) sqrt(x)", 0.5, 0.25),
        // 左側だけ: ⌊x⌋ は 1 のまま、x < 1 で 0 になる
        ("@lim(x,2,-1) floor(x)", 0.5, 1.0),
        // x sin(1/x): 初めに 2/π に届くのは x = 2/π
        ("@lim(x,0) x sin(((1)/(x)))", 2.0 / PI, 2.0 / PI),
        ("@lim(x,1) ln x", 1.0, 1.0 - 1.0 / E),
        ("@lim(x,0) x^(3)", 0.001, 0.1),
    ];
    for (row, eps, want) in table {
        delta(&[row], *eps, &[], *want);
    }
    // 名前の関数・スライダーの点
    let s = Sheet::new(&["f(x)=x^(2)", "@lim(x,a) f(x)"]).param("a", 3.0).set("nbhd", true).set("nbeps", 1.0).over(1);
    assert!((number(&s, DELTA) - (10f64.sqrt() - 3.0)).abs() < 1e-4, "{}", told(&s));
}

#[test]
fn removable_points_are_proven() {
    // sin x / x と 1 の差が ε になるのは 1 − x²/6 + x⁴/120 ≈ 1 − ε
    let s = scene(&["@lim(x,0) ((sin x)/(x))"], 0.1);
    let d = number(&s, DELTA);
    assert!((d.sin() / d - 0.9).abs() < 1e-4 && told(&s).contains(PROVEN), "{}", told(&s));
    let s = scene(&["@lim(x,0) ((1-cos x)/(x^(2)))"], 0.01);
    let d = number(&s, DELTA);
    assert!(((1.0 - d.cos()) / (d * d) - 0.49).abs() < 1e-5 && told(&s).contains(PROVEN), "{}", told(&s));
}

#[test]
fn every_delta_works_for_constants_and_wide_bands() {
    for (row, eps) in [("@lim(x,4) 7", 0.001), ("@lim(x,0) sin x", 1.5)] {
        let s = scene(&[row], eps);
        assert!(told(&s).contains("どんな δ でも使えます") && told(&s).contains(PROVEN), "{row}: {}", told(&s));
    }
}

#[test]
fn no_delta_when_the_limit_is_missing_or_wrong() {
    // 左右で違う・振動する・L が違う
    for (row, set) in [
        ("@lim(x,0) sign(x)", None),
        ("@lim(x,0) sin(((1)/(x)))", None),
        ("@lim(x,2) x^(2)", Some(("nbval", "5"))),
    ] {
        let s = with(&[row], 0.4, set.as_slice());
        assert!(told(&s).contains("どんな δ でも外れます"), "{row}: {}", told(&s));
        // 振動は数値で調べた範囲の答え、跳びと L の違いは区間演算で言える
        assert_eq!(told(&s).contains(PROVEN), !row.contains("sin"), "{row}: {}", told(&s));
        let marks = s.points.iter().find(|l| l.role == Role::Warn).unwrap_or_else(|| panic!("{row}: 反例の印が無い"));
        // 印は近づく先のすぐ近くにもある
        let a = if set.is_some() { 2.0 } else { 0.0 };
        assert!(points(marks).iter().any(|p| (p[0] - a).abs() < 0.1), "{row}");
    }
    // L が 0.1 違っても、ε が大きければ δ はある: |x² − 4.1| < 0.5 ⇔ 3.6 < x² < 4.6
    let s = with(&["@lim(x,2) x^(2)"], 0.5, &[("nbval", "4.1")]);
    assert!((number(&s, DELTA) - (2.0 - 3.6f64.sqrt())).abs() < 1e-4, "{}", told(&s));
    assert!(told(&s).contains("ε を 0.1 以下にすると"), "{}", told(&s));
    // 跳びの片側だけ
    let s = with(&["@lim(x,1) floor(x)"], 0.4, &[("nbval", "1")]);
    assert!(told(&s).contains("外れるのは左側だけ"), "{}", told(&s));
}

#[test]
fn limits_at_infinity_and_infinite_values() {
    // 1/x < ε ⇔ x > 1/ε。2 + 1/x も同じ
    for (row, eps, want) in [("@lim(x,∞) ((1)/(x))", 0.5, 2.0), ("@lim(x,∞) ((2x+1)/(x))", 0.25, 4.0), ("@lim(x,∞) e^(-x)", 0.1, 10f64.ln())] {
        let s = scene(&[row], eps);
        let m = told(&s).split("x > ").nth(1).and_then(|t| t.split(' ').next()?.parse::<f64>().ok()).unwrap_or_else(|| panic!("{}", told(&s)));
        assert!((m - want).abs() < 1e-3 && told(&s).contains(PROVEN), "{row}: {}", told(&s));
    }
    let s = scene(&["@lim(x,-∞) e^(x)"], 0.1);
    assert!(told(&s).contains("x < −2.3026 なら") && told(&s).contains(PROVEN), "{}", told(&s));
    // 値が ∞: 1/x² > K ⇔ |x| < 1/√K。−∞: ln x < −K ⇔ x < e^{−K}
    delta(&["@lim(x,0) ((1)/(x^(2)))"], 0.5, &[("nbbig", "4")], 0.5);
    delta(&["@lim(x,0,1) ln x"], 0.5, &[("nbbig", "2")], (-2f64).exp());
    // x² > 9 は x > 3 から
    let s = with(&["@lim(x,∞) x^(2)"], 0.5, &[("nbbig", "9")]);
    assert!(told(&s).contains("x > 3 なら") && told(&s).contains(PROVEN), "{}", told(&s));
}

#[test]
fn continuity_of_functions_at_a_point() {
    delta(&["y=x^(2)"], 0.5, &[("nbat", "2")], 4.5f64.sqrt() - 2.0);
    delta(&["g(t)=3t+1"], 0.6, &[("nbat", "-1")], 0.2);
    // 1/x の a = 0.5: 値 2。2 + ε = 1/x の側が先
    delta(&["f(x)=x^(2)", "y=((1)/(f(x)))"], 1.0, &[("nbat", "1")], 1.0 - 0.5f64.sqrt());
    // 跳びの上: ⌊x⌋ は a = 1 で不連続
    let s = with(&["y=floor(x)"], 0.5, &[("nbat", "1")]);
    assert!(told(&s).contains("どんな δ でも外れます"), "{}", told(&s));
    // ε が跳びより大きければ δ はある（0 ≤ ⌊x⌋ ≤ 2 は 0 ≤ x < 3 なので、左へ 1）
    delta(&["y=floor(x)"], 1.5, &[("nbat", "1")], 1.0);
    // 定義されない点
    let s = with(&["y=((1)/(x))"], 0.5, &[("nbat", "0")]);
    assert!(told(&s).contains("定義されていない"), "{}", told(&s));
    // 点 a はつかめる
    let s = with(&["y=x^(2)"], 0.5, &[("nbat", "2")]);
    assert_eq!(s.handles.len(), 1);
    assert_eq!(s.handles[0].at, [2.0, 4.0, 0.0]);
}

/// 帯に入る x の全部: 離れた所も
#[test]
fn preimage_has_every_part() {
    // |x² − 4| < 1 ⇔ √3 < |x| < √5。a = 2 の側と、−2 の側
    let s = scene(&["@lim(x,2) x^(2)"], 1.0);
    let line = s.lines.iter().find(|l| l.name == "帯に入る x の全部").expect("逆像の線");
    let ends: Vec<f64> = points(line).iter().map(|p| p[0]).filter(|x| x.is_finite()).collect();
    let (a, b) = (3f64.sqrt(), 5f64.sqrt());
    assert_eq!(ends.len(), 4, "{ends:?}");
    for (x, want) in ends.iter().zip([-b, -a, a, b]) {
        assert!((x - want).abs() < 1e-6, "{ends:?}");
    }
}

#[test]
fn least_index_of_sequences() {
    // 1/n < ε ⇔ n > 1/ε
    for (rows, eps, want) in [
        (&["@lim(n,∞) ((1)/(n))"][..], 0.3, 4.0),
        (&["@lim(n,∞) ((1)/(n))"][..], 0.0001, 10001.0),
        (&["a_(n)=((1)/(n))", "@lim(n,∞) a_(n)"][..], 0.15, 7.0),
        // (−1)ⁿ/n
        (&["@lim(n,∞) (((-1)^(n))/(n))"][..], 0.3, 4.0),
        // n/(n+1): 差は 1/(n+1)
        (&["a_(n)=((n)/(n+1))"][..], 0.3, 3.0),
        (&["@lim(n,∞) ((sin n)/(n^(2)))"][..], 2.0, 1.0),
    ] {
        let s = scene(rows, eps);
        assert_eq!(number(&s, N), want, "{rows:?}: {}", told(&s));
        assert!(told(&s).contains(PROVEN), "{rows:?}: {}", told(&s));
    }
    // 漸化式: a_1 = 1、半分ずつ → 1/2^{n−1} < 0.1 は n ≥ 5。数値だけ
    let s = sheet(&["a_(n+1)=((a_(n))/(2))"], 0.1, &[]).param("a1", 1.0).over(0);
    assert_eq!(number(&s, N), 5.0, "{}", told(&s));
    assert!(told(&s).contains("証明ではありません"), "{}", told(&s));
    // 主張の行 2 + 1/n → 2
    let s = scene(&["@tends((2+((1)/(n))),(2))"], 0.5);
    assert_eq!(number(&s, N), 3.0, "{}", told(&s));
    // 値が ∞: n² > 50 は 8 から
    let s = with(&["@lim(n,∞) n^(2)"], 0.5, &[("nbbig", "50")]);
    assert_eq!(number(&s, N), 8.0, "{}", told(&s));
    // 極限が無い
    let s = scene(&["@lim(n,∞) (-1)^(n)"], 0.5);
    assert!(told(&s).contains("どんな N でも外れる項が残ります"), "{}", told(&s));
    assert!(s.points.iter().any(|l| l.role == Role::Warn));
}

#[test]
fn discs_of_two_variables() {
    // x² + y² < ε ⇔ 半径 √ε。x²y/(x²+y²) = r cos²θ sinθ の最大は 2/(3√3) r
    for (row, eps, want) in [
        ("@mlim((x,y),(0,0)) (x^(2)+y^(2))", 0.25, 0.5),
        ("@mlim((x,y),(0,0)) ((x^(2)y)/(x^(2)+y^(2)))", 0.5, 0.5 * 1.5 * 3f64.sqrt()),
        // x + y の最大は √2 r
        ("@mlim((x,y),(1,2)) (x+y)", 1.0, 0.5f64.sqrt()),
        ("@mlim((x,y),(0,0)) sin(x y)", 0.5, (std::f64::consts::PI / 3.0).sqrt()),
    ] {
        let s = scene(&[row], eps);
        assert!((number(&s, DELTA) - want).abs() < 1e-3 * want, "{row}: 答えは {want}（{}）", told(&s));
        assert!(told(&s).contains(PROVEN), "{row}: {}", told(&s));
    }
    // 極限が無い: 道によって違う・放物線の道でだけ 1/2
    for row in ["@mlim((x,y),(0,0)) ((x y)/(x^(2)+y^(2)))", "@mlim((x,y),(0,0)) ((x^(2)y)/(x^(4)+y^(2)))"] {
        let s = with(&[row], 0.3, &[("nbval", "0")]);
        assert!(told(&s).contains("どんな δ でも外れます"), "{row}: {}", told(&s));
        assert!(s.points.iter().any(|l| l.role == Role::Warn));
    }
    // 放物線の上の値はちょうど 1/2: ε = 1/2 では、数値だけでは決めない
    let s = with(&["@mlim((x,y),(0,0)) ((x^(2)y)/(x^(4)+y^(2)))"], 0.5, &[("nbval", "0")]);
    assert!(told(&s).contains("数値では決められません") || told(&s).contains("どんな δ でも外れます"), "{}", told(&s));
    // 関数の行の連続
    let s = with(&["z=x^(2)+y^(2)"], 1.0, &[("nbat", "0"), ("nbaty", "0")]);
    assert!((number(&s, DELTA) - 1.0).abs() < 1e-4, "{}", told(&s));
    let s = with(&["f(u,v)=u v"], 0.5, &[("nbat", "0"), ("nbaty", "0")]);
    assert!((number(&s, DELTA) - 1.0).abs() < 1e-3, "{}", told(&s));
    // 3D でも描ける（円は上と下の 2 つ）
    let s = sheet(&["z=x^(2)+y^(2)"], 1.0, &[("nbat", "0"), ("nbaty", "0")]).solid().over(0);
    assert!(s.check().is_ok() && !s.fills.is_empty());
}

const UNIFORM: &str = "x によらない δ";

#[test]
fn uniform_continuity() {
    let set = |lo: &'static str, hi: &'static str, ends: &'static str| [("nbuni", "true"), ("nblo", lo), ("nbhi", hi), ("nbends", ends)];
    // [0, 3] の x²: いちばん狭いのは右の端の組 (3 − δ, 3)。δ = 3 − √(9 − ε)
    let s = with(&["y=x^(2)"], 0.5, &set("0", "3", "cc"));
    let d = number(&s, UNIFORM);
    assert!((d - (3.0 - 8.5f64.sqrt())).abs() < 3e-4 && s.notes[0].contains(PROVEN), "{}", told(&s));
    assert_eq!(s.graphs.len(), 1);
    // 直線は、どこでも ε/3。数直線の全体でも
    let s = with(&["y=3x"], 0.6, &set("0", "0", "ii"));
    assert!((number(&s, UNIFORM) - 0.2).abs() < 1e-3 && s.notes[0].contains(PROVEN), "{}", told(&s));
    // sin x は全体で一様連続。値の差 0.5 は、0 をはさむ ±asin(1/4) の組
    let s = with(&["y=sin x"], 0.5, &set("0", "0", "ii"));
    assert!((number(&s, UNIFORM) - 2.0 * 0.25f64.asin()).abs() < 2e-3, "{}", told(&s));
    // √x は [0, ∞) で一様連続: いちばん狭いのは 0 の所の ε²
    let s = with(&["y=sqrt(x)"], 0.5, &set("0", "0", "ci"));
    assert!((number(&s, UNIFORM) - 0.25).abs() < 1e-3, "{}", told(&s));
    // 一様連続でない: x²（全体）・1/x（0 の近く）・sin(1/x)・跳び
    for (row, s, place) in [
        ("y=x^(2)", set("0", "0", "ii"), "∞ で 0 に"),
        ("y=((1)/(x))", set("0", "1", "oc"), "x → 0⁺ で 0 に"),
        ("y=sin(((1)/(x)))", set("0", "1", "oc"), "x → 0⁺ で 0 に"),
        ("y=floor(x)", set("0.5", "1.5", "cc"), "x → 1 で 0 に"),
    ] {
        let s = with(&[row], 0.5, &s);
        assert!(s.notes[0].contains("x によらない δ がありません") && s.notes[0].contains(place), "{row}: {}", told(&s));
    }
}

const COMMON: &str = "x によらない N";

#[test]
fn uniform_convergence() {
    // x/n は [0, 1] で一様: N(x) は x/n < ε から。x = 1 がいちばん遅く、n > 1/ε
    let s = scene(&["@unif((((x)/(n))),(0),x,0,1)"], 0.3);
    assert_eq!(number(&s, COMMON), 4.0, "{}", told(&s));
    assert!(told(&s).contains(PROVEN), "{}", told(&s));
    // sin(nx)/n は表示範囲の全部で |·| ≤ 1/n
    let s = scene(&["@unif(((sin(n x))/(n)),(0))"], 0.25);
    assert!(number(&s, COMMON) == 5.0 && told(&s).contains(PROVEN), "{}", told(&s));
    // xⁿ は [0, 1) で一様でない（1 の近くで N → ∞）
    let s = with(&["@tends((x^(n)),(0),x,0,1)"], 0.5, &[("nbends", "co")]);
    assert!(told(&s).contains("x によらない N がありません") && told(&s).contains("x → 1⁻ で ∞ に"), "{}", told(&s));
    // [0, 1/2] に縮めれば一様: 2^{−n} < 0.1 は n ≥ 4
    let s = with(&["@tends((x^(n)),(0),x,0,1)"], 0.1, &[("nblo", "0"), ("nbhi", "0.5")]);
    assert_eq!(number(&s, COMMON), 4.0, "{}", told(&s));
    // 名前の列。x = 1 では、いつまでも 1
    let s = sheet(&["f_(n)(x)=x^(n)", "@unif((f_(n)(x)),(0),x,0,1)"], 0.5, &[]).scene(1);
    assert!(told(&s).contains("x = 1 では、どんな N でも外れます"), "{}", told(&s));
    // ▶ とグラフ
    assert!(s.frames.is_some() && s.graphs.len() == 1);
}

/// ⚙ を入れていない行・ほかの形の行は、今までどおり
#[test]
fn other_rows_are_left_alone() {
    let s = Sheet::new(&["@lim(x,2) x^(2)"]);
    assert!(s.read(0).unwrap().over.is_none());
    for row in ["x^(2)+y^(2)=1", "a=3", "(1,2)", "y>x"] {
        let on = Sheet::new(&[row]).set("nbhd", true);
        assert!(on.read(0).unwrap().over.is_none_or(|o| o.feature != "neighborhood"), "{row}");
        assert_eq!(on.kind(0), Sheet::new(&[row]).kind(0), "{row}");
    }
    // 入れても、もとの種類の文は変わらない
    for row in ["@lim(x,2) x^(2)", "y=x^(2)", "f(x)=sin x"] {
        assert_eq!(Sheet::new(&[row]).set("nbhd", true).kind(0), Sheet::new(&[row]).kind(0), "{row}");
    }
}

/// 使えない相手は、理由を注に出して、もとの図は残す
#[test]
fn unsupported_rows_say_why() {
    let s = scene(&["@lim(x,0) ((1)/(x)) @int(t,0,x)(cos(t))"], 0.5);
    let d = number(&s, DELTA);
    // 積分の中身は区間演算で囲めないので、数値だけ: sin δ / δ = 1/2
    assert!((d.sin() / d - 0.5).abs() < 1e-4 && told(&s).contains("証明ではありません"), "{}", told(&s));
    let s = scene(&["@lim(x,0) ((1)/(x)) @int(t,0,x)((1)/(1+t^(2)))"], 0.5);
    let d = number(&s, DELTA);
    // 囲めない値を「確かめた」と言わない: arctan δ / δ = 1/2
    assert!((d.atan() / d - 0.5).abs() < 1e-4 && told(&s).contains("証明ではありません"), "{}", told(&s));
    let s = scene(&["@lim(x,0) (x,x^(2))"], 0.5);
    assert!(told(&s).contains("ε と δ:"), "{}", told(&s));
}

/// 自分で選んだ δ の円板（issue 127）: 使えるか、円板の中で外れる点があるか
#[test]
fn own_radius_of_the_disc() {
    let bowl = "@mlim((x,y),(0,0)) (x^(2)+y^(2))";
    // (行, ε, δ, 使えるか)
    for (row, eps, delta, good) in [
        // δ = √ε はちょうど使える
        (bowl, 0.25, 0.5, true),
        (bowl, 0.09, 0.3, true),
        (bowl, 0.25, 0.2, true),
        (bowl, 0.25, 0.6, false),
        (bowl, 0.09, 0.31, false),
        ("@mlim((u,v),(1,2)) ((u-1)^(2)+(v-2)^(2))", 0.25, 0.5, true),
        ("@mlim((u,v),(1,2)) ((u-1)^(2)+(v-2)^(2))", 0.25, 0.7, false),
        // 平面 2x + y は、距離の √5 倍まで
        ("@mlim((x,y),(0,0)) (2x+y)", 1.0, 0.44, true),
        ("@mlim((x,y),(0,0)) (2x+y)", 1.0, 0.46, false),
        // 極限が無ければ、どんな δ でも
        ("@mlim((x,y),(0,0)) ((x y)/(x^(2)+y^(2)))", 0.3, 0.01, false),
    ] {
        let s = with(&[row], eps, &[("nbdel", &delta.to_string())]);
        let all = told(&s);
        assert_eq!(all.contains("は使えます"), good, "{row} ε = {eps}: {all}");
        assert_eq!(all.contains("大きすぎます"), !good, "{row} ε = {eps}: {all}");
        assert!(s.lines.iter().any(|l| l.name == "選んだ δ の円板"));
        assert_eq!(s.points.iter().any(|l| l.name == "選んだ δ で外れる点"), !good, "{row}");
    }
    // 選ばなければ、今までの絵のまま。0 以下は数えない
    for set in [vec![], vec![("nbdel", "0")], vec![("nbdel", "-1")]] {
        assert!(!told(&with(&[bowl], 0.25, &set)).contains("選んだ δ"));
    }
}
