//! リーマン和（文書 28 の RL4。`core/src/views/riemann.rs`）のテスト: 命令まで届くこと・値・絵・本来の形を出す・入れる・今までの読みが変わらないこと。
//! 答えは手で計算したもの（文書 28 の 2.5a・2.8 と、ここで足した例）
#[path = "common/view.rs"]
mod view;

use graph_core::parser::{parse_with, Expr};
use graph_core::scene::{Act, Role, Scene, Write};
use view::{points, Sheet};

const F: &str = "f(x)=x^(2)";
const DELTA: &str = "{Delta} =[0,0.3,0.5,1]";
const ZETA: &str = "{zeta}_(k)∈[x_(k-1),x_(k)]";
const Q: &str = "f(x)= @indicator( @cases(1, x∈ℚ; 0) )";

fn read(text: &str) -> (String, Vec<Expr>) {
    let names: Vec<String> = ["f", "g", "Delta%partition", "x%node"].iter().map(|n| n.to_string()).collect();
    match parse_with(text, &names).unwrap_or_else(|e| panic!("{text}: {e}")) {
        Expr::Op { op, args } => (op, args),
        Expr::Binder { op, var, args, body } => (op, std::iter::once(Expr::Var(var)).chain(args).chain([*body]).collect()),
        e => panic!("{text} は命令でない: {e:?}"),
    }
}

fn close(a: f64, b: f64) {
    assert!((a - b).abs() < 1e-9 * b.abs().max(1.0), "{a} のはずが {b}");
}

/// 行 `y=式` の値（最後の行）
fn value(rows: &[&str], text: &str, sets: &[(&str, &str)]) -> f64 {
    let y = format!("y={text}");
    let rows: Vec<&str> = rows.iter().copied().chain([y.as_str()]).collect();
    let s = sets.iter().fold(Sheet::new(&rows), |s, (k, v)| s.set(k, v));
    s.graph(rows.len() - 1, &[0.0])[0]
}

/// 注の全部（1 行ずつ）
fn notes(s: &Scene) -> String {
    s.notes.join("\n")
}

fn has(s: &Scene, text: &str) {
    assert!(notes(s).contains(text), "「{text}」が無い:\n{}", notes(s));
}

fn action<'a>(s: &'a Scene, label: &str) -> &'a Act {
    &s.actions.iter().find(|a| a.label.contains(label)).unwrap_or_else(|| panic!("ボタン {label} が無い: {:?}", s.actions)).what
}

#[test]
fn every_notation_reaches_its_command() {
    for (text, want, n) in [
        ("R(f, {Delta} , {zeta} )", "rsum", 4),
        ("R(f, {Delta} )", "rsum", 3),
        ("R(f, {Delta} , {zeta} ;g)", "rsum", 5),
        ("S(f, {Delta} , {zeta} )", "rsum", 4),
        ("S(f, {Delta} )", "upsum", 3),
        ("U( sin , {Delta}_1 )", "upsum", 3),
        ("U(x^(2), {Delta}_(n) )", "upsum", 3),
        ("conj(S) (f, {Delta} )", "upsum", 3),
        ("L(f, {partition} ([0,1],4))", "downsum", 3),
        ("s(f, {Delta} )", "downsum", 3),
        ("{under_S} (f, {Delta} )", "downsum", 3),
        ("@upint(x,0,1)(x^(2))", "upint", 4),
        ("@lowint(x,0,1)(x,x^(2))", "lowint", 4),
        ("@infpart U(f, {Delta} )", "infpart", 1),
        ("@suppart L(f, {Delta} )", "suppart", 1),
        ("@stieltjes(x,0,1)(x,x^(2))", "stieltjes", 4),
        ("@int(g,0,1)(f)", "stieltjes", 4),
        ("@variation(f,0,1)", "variation", 3),
        ("V_0^(2 pi)( sin )", "variation", 3),
        ("V_(a)^(b)(f)", "variation", 3),
        ("{omega}_(f)([0,1])", "oscillation", 2),
        ("{omega}_(f)(x)", "oscillation", 2),
    ] {
        let (op, args) = read(text);
        assert_eq!((op.as_str(), args.len()), (want, n), "{text}");
    }
    // g だけを書いたときの代表点は空の文、sin は x の式
    assert!(matches!(&read("R(f, {Delta} ;g)").1[3], Expr::Text(t) if t.is_empty()));
    assert!(matches!(&read("U( sin , {Delta} )").1[1], Expr::Call(..)));
}

#[test]
fn usual_readings_stay() {
    // 分割の無い図の R(1, 2)・L(3)・V_0^2(1 + 1) は掛け算
    let at = |t: &str, name: &str| Sheet::new(&[DELTA, t]).param(name, 2.0).graph(1, &[0.0])[0];
    assert_eq!(at("y=L(3)", "L"), 6.0);
    assert_eq!(at("y=V_0^(2)(1+1)", "V0"), 8.0);
    assert_eq!(at("y={omega} (3)", "omega"), 6.0);
    // 自分で決めた関数 U・R
    assert_eq!(Sheet::new(&["U(x)=x+1", DELTA, "y=U(2)"]).graph(2, &[0.0]), [3.0]);
    // 同じ名前の関数があっても、dx・ds の積分と、中身に文字がある ∫ g dg は今までどおり: 1/3・1/2
    let v = |rows: &[&str]| Sheet::new(rows).graph(rows.len() - 1, &[0.0])[0];
    assert!((v(&[F, "y=@int(x,0,1)(f(x))"]) - 1.0 / 3.0).abs() < 1e-12);
    assert!((v(&["g(x)=2x", "y=@int(g,0,1)(g)"]) - 0.5).abs() < 1e-12);
    // 共役
    assert_eq!(Sheet::new(&["y=conj(S)(3)"]).param("S", 2.0).graph(0, &[0.0]), [6.0]);
}

/// 名前 R のスライダーがあれば、R(…) はリーマン和にしない。ふつうの Σ には何も重ねない
#[test]
fn sliders_and_plain_sums_are_left_alone() {
    assert!(Sheet::new(&[F, DELTA, "R(f,{Delta})"]).param("R", 2.0).read(2).map_or(true, |l| l.over.is_none()));
    for text in ["@sum(k,1,5) k^(2)", "@sum(k,1,10) ((1)/(k))", "@sum(k,1,4) ((k)/(4))", "@sum(k,1,5) f(k)", "@sum(k,1,3) f(k)((1)/(2))", "@sum(k,1,n) ((1)/(n))"] {
        let l = Sheet::new(&[F, text]).param("n", 5.0).read(1).unwrap();
        assert!(l.over.is_none(), "{text}: {:?}", l.over);
    }
}

// ---------------------------------------------------------------- 1. 値

#[test]
fn values_of_tagged_sums() {
    let z = "{zeta} =[0.1,0.4,0.9]";
    // 0.01·0.3 + 0.16·0.2 + 0.81·0.5
    close(value(&[F, DELTA, z], "R(f, {Delta} , {zeta} )", &[]), 0.44);
    close(value(&[F, DELTA, z], "S(f, {Delta} , {zeta} )", &[]), 0.44);
    // ζ を省くと左端
    close(value(&[F, DELTA], "R(f, {Delta} )", &[]), 0.143);
    // 選び方: 右端・真ん中（0.15²·0.3 + 0.4²·0.2 + 0.75²·0.5）
    close(value(&[F, DELTA, ZETA], "R(f, {Delta} , {zeta} )", &[("@zeta pick", "right")]), 0.577);
    close(value(&[F, DELTA, ZETA], "R(f, {Delta} , {zeta} )", &[("@zeta pick", "middle")]), 0.32);
    // x の式・式の中・直に書いた分割: 4 等分の右端 15/32・真ん中 21/64
    close(value(&[ZETA, "{Delta} ={partition} ([0,1],4)"], "2R(x^(2), {Delta} , {zeta} )", &[("@zeta pick", "right")]), 0.9375);
    close(value(&[ZETA, "{Delta} ={partition} ([0,1],4)"], "R(x^(2), {Delta} , {zeta} )", &[("@zeta pick", "middle")]), 0.328125);
    // 数列で決めた代表点 ζ_k = (x_{k-1} + x_k)/2
    close(value(&[F, DELTA, "{zeta}_(k)=((x_(k-1)+x_(k))/(2))"], "R(f, {Delta} , {zeta} )", &[]), 0.32);
    // sin を [0, π] の 2 等分の右端: (π/2)(1 + 0)
    close(value(&["{Delta} ={partition} ([0,pi],2)", ZETA], "R( sin , {Delta} , {zeta} )", &[("@zeta pick", "right")]), std::f64::consts::FRAC_PI_2);
    // 定数 5 は 5(b − a)
    close(value(&["{Delta} =[1,2,4]"], "R(5, {Delta} )", &[]), 15.0);
    // 負の値: 1 − x を [0, 1, 3] の右端で 0·1 + (−2)·2
    close(value(&["{Delta} =[0,1,3]", ZETA], "R(1-x, {Delta} , {zeta} )", &[("@zeta pick", "right")]), -4.0);
}

#[test]
fn values_from_rational_and_irrational_points() {
    // ζ = 1/4, 1/3, 2/3
    let want = 0.3 / 16.0 + 0.2 / 9.0 + 0.5 * 4.0 / 9.0;
    close(value(&[F, DELTA, ZETA], "R(f, {Delta} , {zeta} )", &[("@zeta pick", "rational")]), want);
    for (pick, want) in [("rational", 1.0), ("irrational", 0.0)] {
        close(value(&[Q, DELTA, ZETA], "R(f, {Delta} , {zeta} )", &[("@zeta pick", pick)]), want);
    }
    // 等分の数を変えても、どの小区間からも選べる（12 等分の [2/3, 3/4] で、端の 3/4 に当たって誤りだった）
    for n in 1..=40 {
        let d = format!("{{Delta}} ={{partition}} ([0,1],{n})");
        for (pick, want) in [("rational", 1.0), ("irrational", 0.0)] {
            close(value(&[Q, &d, ZETA], "R(f, {Delta} , {zeta} )", &[("@zeta pick", pick)]), want);
        }
    }
    // f(1/3) の 1/3 は、丸めた小数でなく分数として
    close(value(&[Q], "f(((1)/(3)))+f( sqrt (2)/3)", &[]), 1.0);
    // 𝟏_ℚ の上の和・下の和はいつも 1・0
    close(value(&[Q, DELTA], "U(f, {Delta} )", &[]), 1.0);
    close(value(&[Q, DELTA], "L(f, {Delta} )", &[]), 0.0);
    // 定義せずに書いた 𝟏_ℚ
    close(value(&[DELTA], "U( {one_Q} , {Delta} )", &[]), 1.0);
}

#[test]
fn values_of_upper_and_lower_sums() {
    close(value(&[F, DELTA], "U(f, {Delta} )", &[]), 0.577);
    close(value(&[F, DELTA], "L(f, {Delta} )", &[]), 0.143);
    close(value(&[F, DELTA], "conj(S) (f, {Delta} )", &[]), 0.577);
    close(value(&[F, DELTA], "{under_S} (f, {Delta} )", &[]), 0.143);
    // 中で山になる x(1 − x)、[0, 1] を割らない: 上 1/4・下 0
    close(value(&["{Delta} =[0,1]"], "U(x(1-x), {Delta} )", &[]), 0.25);
    close(value(&["{Delta} =[0,1]"], "L(x(1-x), {Delta} )", &[]), 0.0);
    // x² を [−1, 2] の 3 等分: 上 1 + 1 + 4 = 6、下 0 + 0 + 1 = 1
    close(value(&[F, "{Delta} ={partition} ([-1,2],3)"], "U(f, {Delta} )", &[]), 6.0);
    close(value(&[F, "{Delta} ={partition} ([-1,2],3)"], "L(f, {Delta} )", &[]), 1.0);
    // 1/√x の [0, 1] の上の和は ∞
    assert_eq!(Sheet::new(&["{Delta} ={partition} ([0,1],4)", "U(((1)/( sqrt (x))), {Delta} )"]).over(1).notes.iter().filter(|n| n.contains("∞") || n.contains("infty")).count().min(1), 1);
}

#[test]
fn values_of_stieltjes_sums() {
    // f = x、g = x²、[0, 0.5, 1] の右端: 0.5·0.25 + 1·0.75 = 0.875
    let d = "{Delta} =[0,0.5,1]";
    close(value(&[d, ZETA, "g(x)=x^(2)"], "R(x, {Delta} , {zeta} ;g)", &[("@zeta pick", "right")]), 0.875);
    // 跳びのある g = ⌊x⌋: [0, 1.5, 2] の左端で 0·1 + 1.5·1
    close(value(&["{Delta} =[0,1.5,2]", "g(x)= floor (x)"], "R(x, {Delta} ;g)", &[]), 1.5);
}

/// 区間の数に上限が無い: 100 万等分の右端 (n+1)(2n+1)/(6n²)、書き並べた分割でない等比
#[test]
fn many_cells() {
    let n = 1e6;
    let rows = ["f(x)=x^(2)", "{Delta} ={partition} ([0,1],1000000)", ZETA];
    let v = value(&rows, "R(f, {Delta} , {zeta} )", &[("@zeta pick", "right")]);
    close(v, (n + 1.0) * (2.0 * n + 1.0) / (6.0 * n * n));
    let s = rows.iter().chain(&["R(f, {Delta} , {zeta} )"]).copied().collect::<Vec<_>>();
    let s = Sheet::new(&s).set("@zeta pick", "right").over(3);
    assert!(s.fills[0].points.len() / 18 <= 4000);
}

#[test]
fn mistakes_are_explained() {
    // 分割の誤りが先
    assert!(Sheet::new(&[F, "{Delta} =[0,1,0.5]", "y=U(f, {Delta} )"]).error(2).contains("増えていません"));
    // 区間の外の代表点は知らせる（値は出す）: ζ_2 = 0.9 は [0.3, 0.5] の外
    let s = Sheet::new(&[F, DELTA, "{zeta} =[0.1,0.9,0.95]", "R(f, {Delta} , {zeta} )"]).over(3);
    has(&s, "0.9 は [0.3, 0.5] の外です");
    // 個数が合わない
    let e = Sheet::new(&[F, DELTA, "{zeta} =[0.1,0.4]", "y=R(f, {Delta} , {zeta} )"]).error(3);
    assert!(e.contains("2 個") && e.contains("3 個"), "{e}");
    // 決める行の無い ζ・f
    let s = Sheet::new(&[F, DELTA, "R(f, {Delta} , {zeta} )"]).scene(2);
    assert!(s.problem.as_ref().unwrap().contains("ζ"));
    assert!(matches!(action(&s, "ζ"), Act::AddRows(r) if r[0].contains("\\in")));
    assert!(Sheet::new(&[DELTA, "y=R(f, {Delta} )"]).error(1).contains("f"));
    // 2 変数の f
    let e = Sheet::new(&["f(x,y)=x y", DELTA, "y=R(f, {Delta} )"]).error(2);
    assert!(e.contains("2 変数"), "{e}");
}

// ---------------------------------------------------------------- 2. 絵

#[test]
fn bars_and_points() {
    let s = Sheet::new(&["f(x)=1-x", "{Delta} =[0,1,3]", ZETA, "R(f, {Delta} , {zeta} )"]).set("@zeta pick", "middle").over(3);
    // 高さ 1/2 と −1 の短冊が、別の色で
    let bars: Vec<_> = s.fills.iter().filter(|l| l.role == Role::Main).collect();
    assert_eq!(bars.len(), 2);
    assert_ne!(bars[0].tone, bars[1].tone);
    assert_eq!(points(bars[0]).iter().map(|p| p[1]).fold(f64::MIN, f64::max), 0.5);
    assert_eq!(points(bars[1]).iter().map(|p| p[1]).fold(f64::MAX, f64::min), -1.0);
    assert_eq!(points(&s.points[0]), [[0.5, 0.5, 0.0], [2.0, -1.0, 0.0]]);
    // 規則で選んだ点はつかめない。自分で選ぶなら、ζ の行の ⚙ の割合に書き込む
    assert!(s.handles.is_empty());
    let s = Sheet::new(&["f(x)=1-x", "{Delta} =[0,1,3]", ZETA, "R(f, {Delta} , {zeta} )"]).set("@zeta at.2", 0.25).over(3);
    assert_eq!(points(&s.points[0])[1], [1.5, -0.5, 0.0]);
    assert_eq!(s.handles[1].write[0], Write::ShareOf("zeta".into(), "at.2".into(), 1.0, 3.0));
    assert_eq!(s.handles[1].write[1], Write::None);
}

#[test]
fn upper_and_lower_band_is_drawn() {
    let rows = [F, DELTA, ZETA, "R(f, {Delta} , {zeta} )"];
    assert!(!Sheet::new(&rows).over(3).fills.iter().any(|l| l.name.contains("上の和")));
    let s = Sheet::new(&rows).set("band", "true").over(3);
    let band = s.fills.iter().find(|l| l.name.contains("上の和")).unwrap();
    // 3 つ目の区間の帯は 0.25 から 1
    let last: Vec<f64> = points(band)[12..].iter().map(|p| p[1]).collect();
    assert_eq!((last.iter().copied().fold(f64::MAX, f64::min), last.iter().copied().fold(f64::MIN, f64::max)), (0.25, 1.0));
}

#[test]
fn small_graph_gathers_to_the_integral() {
    let s = Sheet::new(&[F, "{Delta} ={partition} ([0,1],2)", ZETA, "R(f, {Delta} , {zeta} )"]).set("@zeta pick", "right").over(3);
    let g = &s.graphs[0];
    // 横は |Δ| = 1/2, 1/4, …
    assert_eq!(g.xs[..3], [0.5, 0.25, 0.125]);
    let of = |name: &str| &g.series.iter().find(|s| s.name.contains(name)).unwrap_or_else(|| panic!("{name}: {:?}", g.series)).ys;
    // 2 等分の右端 5/8、4 等分 15/32
    close(of("右端")[0], 0.625);
    close(of("右端")[1], 0.46875);
    close(of("上の和")[1], 0.46875);
    close(of("下の和")[0], 0.125);
    close(of("∫")[0], 1.0 / 3.0);
    // ∫ との差
    has(&s, "との差");
}

// ---------------------------------------------------------------- 3. 本来の形を出す

const FOUR: [&str; 4] = [F, "{Delta} ={partition} ([0,1],4)", ZETA, "R(f, {Delta} , {zeta} )"];

#[test]
fn the_long_form_is_shown() {
    let s = Sheet::new(&FOUR).set("@zeta pick", "right").over(3);
    has(&s, r"R\left(f,\Delta,\zeta\right)=\sum_{k=1}^{4}f\left(\zeta_{k}\right)\left(x_{k}-x_{k-1}\right)");
    has(&s, r"=\sum_{k=1}^{4}\left(\frac{k}{4}\right)^{2}\cdot \frac{1}{4}");
    has(&s, r"\frac{15}{32}");
    has(&s, "0.46875");
    // 真ん中・左端の一般項
    has(&Sheet::new(&FOUR).set("@zeta pick", "middle").over(3), r"\left(\frac{2k-1}{8}\right)^{2}\cdot \frac{1}{4}");
    has(&Sheet::new(&FOUR).set("@zeta pick", "left").over(3), r"\left(\frac{k-1}{4}\right)^{2}\cdot \frac{1}{4}");
    // [1, 3] の 4 等分の右端: 1 + k/2、幅 1/2
    let s = Sheet::new(&[F, "{Delta} ={partition} ([1,3],4)", ZETA, "R(f, {Delta} , {zeta} )"]).set("@zeta pick", "right").over(3);
    has(&s, r"\left(1+\frac{k}{2}\right)^{2}\cdot \frac{1}{2}");
}

#[test]
fn the_closed_form_keeps_the_slider_n() {
    let rows = [F, "{Delta} ={partition} ([0,1],n)", ZETA, "R(f, {Delta} , {zeta} )"];
    let s = Sheet::new(&rows).param("n", 4.0).set("@zeta pick", "right").over(3);
    has(&s, r"\sum_{k=1}^{n}\left(\frac{k}{n}\right)^{2}\cdot \frac{1}{n}");
    let t = notes(&s);
    assert!(t.contains(r"\left(n+1\right)\left(2n+1\right)") && t.contains("6n^{2}"), "{t}");
    has(&s, r"\frac{15}{32}");
}

#[test]
fn points_without_a_rule_are_listed() {
    let s = Sheet::new(&[F, DELTA, ZETA, "R(f, {Delta} , {zeta} )"]).set("@zeta pick", "rational").over(3);
    has(&s, r"\mathbb{Q}\cap \left[x_{k-1},x_{k}\right]");
    has(&s, r"\left(\frac{1}{4},\frac{1}{3},\frac{2}{3}\right)");
    has(&s, r"\left(\frac{1}{4}\right)^{2}\cdot 0.3");
    let s = Sheet::new(&[F, DELTA, "{zeta} =[0.1,0.4,0.9]", "R(f, {Delta} , {zeta} )"]).over(3);
    has(&s, r"\zeta=\left(0.1,0.4,0.9\right)");
    has(&s, r"0.1^{2}\cdot 0.3+0.4^{2}\cdot 0.2+0.9^{2}\cdot 0.5");
    has(&s, "0.44");
}

#[test]
fn upper_sums_show_the_supremum() {
    let s = Sheet::new(&[F, "{Delta} ={partition} ([0,1],4)", "U(f, {Delta} )"]).over(2);
    has(&s, r"\sum_{k=1}^{4}\sup_{x\in\left[x_{k-1},x_{k}\right]}f\left(x\right)");
    // 上がるだけの関数なので、sup は右端の値
    has(&s, r"\sum_{k=1}^{4}f\left(x_{k}\right)");
    has(&s, r"\frac{15}{32}");
    // 山のある関数では置き換えない
    let s = Sheet::new(&["{Delta} ={partition} ([0,1],3)", "U(x(1-x), {Delta} )"]).over(1);
    assert!(!notes(&s).contains(r"\right)\left(x_{k}-x_{k-1}\right)=") , "{}", notes(&s));
}

#[test]
fn the_long_form_can_be_copied_and_added() {
    let s = Sheet::new(&FOUR).set("@zeta pick", "right").over(3);
    let Act::AddRows(r) = action(&s, "この形を行にする") else { panic!() };
    assert_eq!(r, &[r"\sum_{k=1}^{4}f\left(\zeta_{k}\right)\left(x_{k}-x_{k-1}\right)"]);
    let Act::AddRows(r) = action(&s, "一般項の形を行にする") else { panic!() };
    assert_eq!(r, &[r"\sum_{k=1}^{4}\left(\frac{k}{4}\right)^{2}\cdot \frac{1}{4}"]);
    let Act::Copy(t) = action(&s, "コピー") else { panic!() };
    assert!(t.starts_with(r"R\left(f,\Delta,\zeta\right)=\sum"));
}

// ---------------------------------------------------------------- 4. 任意の ζ

#[test]
fn any_choice_gives_a_range() {
    let any = |rows: &[&str]| Sheet::new(rows).set("@zeta pick", "any").scene(rows.len() - 1);
    has(&any(&[F, DELTA, ZETA, "R(f, {Delta} , {zeta} )"]), r"0.143\le R\left(f,\Delta,\zeta\right)\le 0.577");
    has(&any(&[Q, DELTA, ZETA, "R(f, {Delta} , {zeta} )"]), r"0\le R\left(f,\Delta,\zeta\right)\le 1");
    // 分割を細かくすれば 1 つの値に決まるか（判定は darboux::integrable）
    has(&any(&[F, DELTA, ZETA, "R(f, {Delta} , {zeta} )"]), "リーマン積分できる（値 0.333333");
    let s = any(&[Q, DELTA, ZETA, "R(f, {Delta} , {zeta} )"]);
    has(&s, "リーマン積分できない");
    has(&s, "差 1");
    has(&any(&["{Delta} =[1,2,4]", ZETA, "R(5, {Delta} , {zeta} )"]), "どの選び方でも");
    // x の n 等分: 1/2 ± 1/(2n)。n = 100 でも
    has(&any(&["{Delta} ={partition} ([0,1],100)", ZETA, "R(x, {Delta} , {zeta} )"]), r"0.495\le ");
    // 本来の形で書いても同じ
    has(&any(&[F, DELTA, ZETA, "@sum(k,1,n) f({zeta}_(k)) @lap x_(k)"]), r"0.143\le ");
    // sup_ζ・inf_ζ
    let v = |t: &str| value(&[F, DELTA, ZETA], t, &[]);
    close(v("@choicesup({zeta}) R(f, {Delta} , {zeta} )"), 0.577);
    close(v("@choiceinf({zeta}) R(f, {Delta} , {zeta} )"), 0.143);
    // 場合分けの多い 𝟏_ℚ（区間 10 個）
    close(value(&[Q, "{Delta} ={partition} ([0,1],10)", ZETA], "@choicesup({zeta}) R(f, {Delta} , {zeta} )", &[]), 1.0);
}

// ---------------------------------------------------------------- 5. 本来の形を入れる

/// Σ の行に重ねた短冊の数（読み取らなければ None）
fn bars(s: &Sheet, k: usize) -> Option<usize> {
    let l = s.read(k).unwrap();
    l.over.map(|s| s.fills.iter().filter(|l| l.role == Role::Main).map(|l| l.points.len() / 18).sum())
}

#[test]
fn sums_with_names_are_read() {
    for text in ["f({zeta}_(k)) @lap x_(k)", "f({zeta}_(k))(x_(k)-x_(k-1))", "(x_(k)-x_(k-1))*f({zeta}_(k))", "{zeta}_(k)^(2) @lap x_(k)", "f(x_(k)) @lap x_(k)", "x_(k-1)^(2) @lap x_(k)", "f(((x_(k-1)+x_(k))/(2))) @lap x_(k)"] {
        let s = Sheet::new(&[F, DELTA, ZETA, &format!("@sum(k,1,3) {text}")]).set("@zeta pick", "right");
        assert_eq!(bars(&s, 3), Some(3), "{text}");
    }
    // 値は今までの Σ のまま、一般項・厳密値も
    let s = Sheet::new(&[F, "{Delta} ={partition} ([0,1],4)", ZETA, "@sum(k,1,n) f({zeta}_(k)) @lap x_(k)"]).set("@zeta pick", "right").over(3);
    has(&s, r"\left(\frac{k}{4}\right)^{2}\cdot \frac{1}{4}");
    has(&s, r"\frac{15}{32}");
    // 途中までの和は、リーマン和と言わない
    assert_eq!(bars(&Sheet::new(&[F, DELTA, "@sum(k,1,2) f(x_(k)) @lap x_(k)"]), 2), None);
    // 幅と代表点の番号が合わない: ζ_1 は [x_1, x_2] の外
    let s = Sheet::new(&[F, DELTA, ZETA, "@sum(k,1,2) f({zeta}_(k))(x_(k+1)-x_(k))"]).over(3);
    assert!(s.fills.is_empty());
    has(&s, "代表点が区間の外です");
}

#[test]
fn even_sums_of_a_function_are_read() {
    let read = |t: &str| Sheet::new(&[F, t]).param("n", 4.0).param("a", 1.0).param("b", 3.0).over(1);
    // (書いた形, 区間, 初めの代表点)
    for (text, ends, first) in [
        ("((1)/(n)) @sum(k,1,n) f(((k)/(n)))", (0.0, 1.0), 0.25),
        ("@sum(k,0,n-1) f(((k)/(n)))((1)/(n))", (0.0, 1.0), 0.0),
        ("@sum(k,1,n) f(((k-1)/(n)))((1)/(n))", (0.0, 1.0), 0.0),
        ("@sum(k,1,n) f(((2k-1)/(2n)))((1)/(n))", (0.0, 1.0), 0.125),
        ("@sum(k,1,n) f(a+((k(b-a))/(n)))((b-a)/(n))", (1.0, 3.0), 1.5),
        ("@sum(k,0,n-1) f(a+((k(b-a))/(n)))((b-a)/(n))", (1.0, 3.0), 1.0),
        ("@sum(k,1,4) f(((k)/(4)))((1)/(4))", (0.0, 1.0), 0.25),
        ("@sum(k,1,4) f(1+((k-1)/(4)))((1)/(4))", (1.0, 2.0), 1.0),
    ] {
        let s = read(text);
        let xs: Vec<f64> = s.fills.iter().filter(|l| l.role == Role::Main).flat_map(points).map(|p| p[0]).collect();
        close(xs.iter().copied().fold(f64::MAX, f64::min), ends.0);
        close(xs.iter().copied().fold(f64::MIN, f64::max), ends.1);
        close(points(&s.points[0])[0][0], first);
    }
    // 値は今までの Σ のまま
    close(value(&[F], "@sum(k,1,4) f(((k)/(4)))((1)/(4))", &[]), 0.46875);
}

#[test]
fn sums_without_a_function_are_only_suggested() {
    let sheet = |t: &str| Sheet::new(&[t]).param("n", 4.0);
    let s = sheet("@sum(k,1,n) (((k)/(n)))^(2)((1)/(n))");
    let o = s.over(0);
    assert!(o.fills.is_empty());
    has(&o, r"$\left[0,1\right]$ の $x^{2}$ のリーマン和とも読めます");
    assert!(matches!(action(&o, "短冊を描く"), Act::Set(k, v) if k == "read" && v == "true"));
    let drawn = s.clone().set("read", "true").over(0);
    assert_eq!(bars(&s.clone().set("read", "true"), 0), Some(4));
    // 押しても、注の行・ボタンの数・凡例が変わらない（ボタンの場所が動かない）
    assert_eq!((drawn.notes, drawn.actions.len(), drawn.graphs.len()), (o.notes.clone(), o.actions.len(), 0));
    assert!(drawn.fills.iter().chain(&drawn.points).all(|l| l.name.is_empty()));
    // n/(n² + k²) は 1/(1 + x²)
    has(&sheet("@sum(k,1,n) ((n)/(n^(2)+k^(2)))").over(0), r"$\frac{1}{1+x^{2}}$");
    // 数で書いた個数
    has(&sheet("@sum(k,1,5) (((k)/(5)))^(2)((1)/(5))").over(0), "$x^{2}$");
    // √(k/n)/n の左端
    has(&sheet("@sum(k,0,n-1) sqrt (((k)/(n)))((1)/(n))").over(0), r"$\sqrt{x}$");
}

#[test]
fn limits_of_sums_show_the_integral() {
    let s = Sheet::new(&["@lim(n,∞) @sum(k,1,n) (((k)/(n)))^(2)((1)/(n))"]).over(0);
    has(&s, r"=\int_{0}^{1}x^{2}\,dx=\frac{1}{3}");
    let s = Sheet::new(&["@lim(n,∞) @sum(k,1,n) ((n)/(n^(2)+k^(2)))"]).over(0);
    has(&s, r"\int_{0}^{1}\frac{1}{1+x^{2}}\,dx=\frac{\pi}{4}");
    // 極限の変数 n は、スライダーに数えない
    let l = Sheet::new(&["@lim(n,∞) @sum(k,1,n) a (((k)/(n)))^(2)((1)/(n))"]).param("a", 2.0).read(0).unwrap();
    assert_eq!(l.used_params, ["a"]);
}

/// 今の代表点の取り方と、それをどこで決めているかが、いつも 1 行で分かる
#[test]
fn the_way_of_choosing_is_always_told() {
    let told = |rows: &[&str], pick: Option<&str>| {
        let mut all = vec!["f(x)=x^(2)", "{Delta}=[0,0.2,0.5,0.7,1]"];
        all.extend(rows);
        let s = Sheet::new(&all);
        let s = match pick {
            Some(p) => s.set("@zeta pick", p),
            None => s,
        };
        // 任意の行だけは、機能の絵（値の範囲）
        let scene = if pick == Some("any") { s.scene(all.len() - 1) } else { s.over(all.len() - 1) };
        scene.notes.iter().find_map(|n| n.strip_prefix("代表点の取り方: ").map(String::from)).unwrap_or_else(|| panic!("{rows:?}: {:?}", scene.notes))
    };
    let (sum, zeta) = ("R(f, {Delta} , {zeta} )", "{zeta}_(k)∈[x_(k-1),x_(k)]");
    // 選ぶ行
    for (pick, name) in [("left", "左端"), ("middle", "真ん中"), ("right", "右端"), ("random", "乱数"), ("rational", "有理数から"), ("any", "任意"), ("hand", "手で動かす")] {
        assert_eq!(told(&[zeta, sum], Some(pick)), format!("{name}（ζₖ ∈ … の行で選びます）"));
    }
    // 式で決まっている（規則が割合なら、その名前で言う）
    for (rule, name) in [("x_(k-1)", "左端"), ("x_(k)", "右端"), ("(x_(k-1)+x_(k))/(2)", "真ん中"), ("x_(k-1)+(x_(k)-x_(k-1))/(4)", "割合 0.25"), ("x_(k)^(2)+0*k", "式のとおり")] {
        assert_eq!(told(&[&format!("{{zeta}}_(k)={rule}"), sum], None), format!("{name}（ζₖ = … の行で決まっています）"), "{rule}");
    }
    // 選ぶ行と式の両方があれば、式のほう
    assert_eq!(told(&[zeta, "{zeta}_(k)=(x_(k-1)+x_(k))/(2)", sum], None), "真ん中（ζₖ = … の行で決まっています）");
    // 書いていない・1 つずつ書いた
    assert_eq!(told(&["R(f, {Delta} )"], None), "左端（代表点を書いていないので）");
    assert_eq!(told(&["{zeta}=[0.2,0.3,0.7,0.8]", sum], None), "1 つずつ書いた点");
}

/// 小片の形（文書 30 の DF14）: 同じ立体を筒と円板で足すと同じ体積に近づき、パップス＝ギュルダンの答えとも合う。描いた形の大きさは項と等しい
#[test]
fn solids_add_up_to_the_same_volume() {
    use std::f64::consts::PI;
    let cut = |ends: &str, n: usize| format!("{{Delta}} ={{partition}} ([{ends}],{n})");
    let sum = |rows: &[&str], ends: &str, term: &str| {
        let d = cut(ends, 200);
        let rows: Vec<&str> = rows.iter().copied().chain([d.as_str(), ZETA]).collect();
        value(&rows, &format!("R({term}, {{Delta}} , {{zeta}} )"), &[("@zeta pick", "middle")])
    };
    let near = |a: f64, b: f64| assert!((a - b).abs() < 2e-3 * b, "{a} のはずが {b}");
    // y = 1 − x² を y 軸のまわりに: 筒（x を刻む）と円板（高さを刻む）
    near(sum(&[], "0,1", "2*pi*x*(1-x^(2))"), PI / 2.0);
    near(sum(&[], "0,1", "pi*(1-x)"), PI / 2.0);
    // 半径 1 の円を、軸から 2 の所で回したドーナツ: 円の面積 × 中心の動く道のり
    near(sum(&["f(x)=2+sqrt(1-x^(2))", "g(x)=2-sqrt(1-x^(2))"], "-1,1", "pi*(f(x)^(2)-g(x)^(2))"), PI * 4.0 * PI);

    // 扇形の面積の合計は、和の値
    let rows = ["{Delta} ={partition} ([0,2*pi],12)", "R((1+cos(t))^(2)/2, {Delta} )"];
    let s = Sheet::new(&rows).set("shape", "sector").over(1);
    has(&s, "扇形");
    let p = points(&s.fills[0]);
    let area: f64 = p.chunks(3).map(|t| ((t[1][0] - t[0][0]) * (t[2][1] - t[0][1]) - (t[2][0] - t[0][0]) * (t[1][1] - t[0][1])).abs() / 2.0).sum();
    let total: f64 = (0..12).map(|k| (1.0 + (k as f64 * PI / 6.0).cos()).powi(2) / 2.0 * PI / 6.0).sum();
    assert!((area - total).abs() < 5e-3 * total, "{area} と {total}");

    // 円板の半径は、切り口の面積 πf(ζ)² の f(ζ)
    let s = Sheet::new(&["{Delta} =[0,1,3]", "R(pi*(x+1)^(2), {Delta} )"]).set("shape", "disk").solid().over(1);
    let far = points(&s.fills[0]).iter().map(|p| (p[1] * p[1] + p[2] * p[2]).sqrt()).fold(0.0, f64::max);
    assert!((far - 2.0).abs() < 1e-3, "{far}");
}
