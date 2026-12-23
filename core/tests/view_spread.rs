//! 分布の見せ方と、分位・中央値・経験分布（文書 30 の DF1）のテスト。中身は `core/src/views/spread.rs`、計算の芯のテストは
//! `core/fieldnum/src/spread.rs`。流すのは `cd core && cargo nextest run --cargo-profile fasttest -E 'binary(view_spread)' < /dev/null`
#[path = "common/view.rs"]
mod view;

use graph_core::scene::{Act, Layer, Role, Scene};
use view::{points, Sheet};

/// 行 `rows` のあるときの、式の値（`y = 式` の高さ）
fn value(rows: &[&str], e: &str) -> f64 {
    let row = format!("y={e}");
    let all: Vec<&str> = rows.iter().copied().chain([row.as_str()]).collect();
    Sheet::new(&all).graph(rows.len(), &[0.0])[0]
}

#[track_caller]
fn near(a: f64, b: f64, by: f64) {
    assert!((a - b).abs() <= by, "{a} と {b}");
}

fn error(rows: &[&str], e: &str) -> String {
    let all: Vec<&str> = rows.iter().copied().chain([e]).collect();
    Sheet::new(&all).error(rows.len())
}

/// 層の有限の点の、座標 k の最小と最大
fn span(l: &Layer, k: usize) -> (f64, f64) {
    points(l).iter().map(|p| p[k]).filter(|v| v.is_finite()).fold((f64::INFINITY, f64::NEG_INFINITY), |(a, b), v| (a.min(v), b.max(v)))
}

fn area(l: &Layer) -> f64 {
    l.points.chunks_exact(9).map(|p| 0.5 * ((p[3] - p[0]) * (p[7] - p[1]) - (p[6] - p[0]) * (p[4] - p[1])).abs()).sum()
}

fn notes(s: &Scene) -> String {
    s.notes.join("\n")
}

fn named<'a>(s: &'a Scene, name: &str) -> &'a Layer {
    s.lines.iter().chain(&s.points).find(|l| l.name == name).unwrap_or_else(|| panic!("層 {name} が無い: {:?}", s.lines.iter().map(|l| &l.name).collect::<Vec<_>>()))
}

// ---------------------------------------------------------------------------
// 値
// ---------------------------------------------------------------------------

/// 分布そのものの分位は、標本でなく正確
#[test]
fn quantiles_of_laws_are_exact() {
    let ln2 = 2f64.ln();
    let cases: [(&str, f64, f64); 22] = [
        ("X∼N(0,1)", 0.975, 1.959963984540054),
        ("X∼N(0,1)", 1e-10, -6.361340902404056),
        ("X∼N(3,4)", 0.5, 3.0),
        ("X∼N(3,4)", 0.8413447460685429, 5.0),
        ("X∼U(-1,3)", 0.25, 0.0),
        ("X∼U(-1,3)", 0.0, -1.0),
        ("X∼U(-1,3)", 1.0, 3.0),
        ("X∼ {Exp} (2)", 0.5, 0.5 * ln2),
        // 形 1 のガンマは指数分布、形 3・尺度 2 は自由度 6 のカイ二乗分布
        ("X∼ {Gamma} (1,2)", 0.5, 2.0 * ln2),
        ("X∼ {Gamma} (3,2)", 0.95, 12.591587243743977),
        // 累積 x²・1 − (1 − x)²
        ("X∼ {Beta} (2,1)", 0.25, 0.5),
        ("X∼ {Beta} (1,2)", 0.75, 0.5),
        ("X∼ {Beta} (2,2)", 0.5, 0.5),
        ("X∼ {Bin} (10,0.5)", 0.5, 5.0),
        // 1/4・3/4・1
        ("X∼ {Bin} (2,0.5)", 0.7, 1.0),
        ("X∼ {Bin} (2,0.5)", 0.75, 1.5),
        // e⁻¹ = 0.368、2e⁻¹ = 0.736
        ("X∼ {Poisson} (1)", 0.3, 0.0),
        ("X∼ {Poisson} (1)", 0.5, 1.0),
        ("X∼(1,2,3,4,5,6)", 0.5, 3.5),
        ("X∼(1,2,3,4,5,6)", 0.4, 3.0),
        ("X∼f", 0.5, 1.6783469900166608),
        ("X∼f", 0.0, 0.0),
    ];
    // f = x e^(−x)（x ≥ 0）: 形 2 のガンマ。中央値は (1 + m)e^(−m) = 1/2 の解
    let f = "f(x)=x*e^(-x) @indicator( @cases(1, 0<=x; 0) )";
    for (law, p, want) in cases {
        let got = value(&[law, f], &format!("{{quantile}}(X,{p})"));
        let by = if law == "X∼f" { 1e-6 } else { 1e-9 * want.abs().max(1.0) };
        assert!((got - want).abs() <= by, "{law} の {p}: {got} と {want}");
    }
    // 大きな母数でも値がある
    near(value(&["X∼ {Poisson} (500)"], "{median}(X)"), 500.0, 0.0);
    near(value(&["X∼ {Gamma} (400,1)"], "{median}(X)"), 400.0 - 1.0 / 3.0, 1e-3);
    let s = Sheet::new(&["X∼N(0,1)", "y={median}(X)"]);
    assert!(s.kind(1).contains("正確な値"), "{}", s.kind(1));
    // 値だけの行と、名前を付けた行
    let s = Sheet::new(&["X∼N(0,1)", "m={quantile}(X,0.975)", "m+1", "{median}(X)", "y=m", "{std}(X^(2))"]);
    assert!(s.kind(1).starts_with("m の定義（値 1.95996"), "{}", s.kind(1));
    near(s.graph(4, &[0.0])[0], 1.959963984540054, 1e-9);
    assert!(s.kind(3).starts_with("値 0") && s.kind(5).starts_with("値 1."), "{} {}", s.kind(3), s.kind(5));
}

/// 1 次式と、独立な正規分布の和も正確
#[test]
fn quantiles_of_linear_quantities() {
    let z = 1.959963984540054;
    let rows = ["X,W∼N(0,1)", "T∼ {Exp} (1)", "Y=2X+1", "S=X+W", "D=X-X+3"];
    near(value(&rows, "{quantile}(Y,0.975)"), 1.0 + 2.0 * z, 1e-9);
    near(value(&rows, "{quantile}(-3X,0.975)"), 3.0 * z, 1e-9);
    // 1 − T の p 分位は 1 − (T の 1 − p 分位)
    near(value(&rows, "{quantile}(1-T,0.25)"), 1.0 - 4f64.ln(), 1e-12);
    near(value(&rows, "{quantile}(S,0.975)"), 2f64.sqrt() * z, 1e-9);
    near(value(&rows, "{iqr}(X)"), 1.3489795003921634, 1e-9);
    near(value(&rows, "{std}(Y)"), 2.0, 1e-12);
    near(value(&rows, "{std}(T)"), 1.0, 1e-12);
}

/// ほかの量は標本から（±の幅つき）
#[test]
fn quantiles_from_samples() {
    // |X| の中央値は、正規分布の 3/4 分位 0.6745
    let s = Sheet::new(&["X∼N(0,1)", "y={median}(abs(X))"]);
    near(s.graph(1, &[0.0])[0], 0.6744897501960817, 0.03);
    assert!(s.kind(1).contains("標本 10,000 個から。±0.01"), "{}", s.kind(1));
    // 座標との足し算
    let at = Sheet::new(&["X∼N(0,1)", "y={median}(X^(2)+x)"]).graph(1, &[0.0, 5.0]);
    near(at[1] - at[0], 5.0, 1e-9);
    near(at[0], 0.454936423119572, 0.03);
    // 掛け算で混ざった量は、点ごとの標本から（文書 30 の DF2。前は誤りだった）
    near(Sheet::new(&["X∼N(0,1)", "y={median}(X^(2)x)"]).graph(1, &[2.0])[0], 2.0 * 0.454936423119572, 0.1);
    assert!(error(&["X∼N(0,1)"], "y={ecdf}(X^(2)x,1)").contains("座標"));
    near(value(&["X∼N(0,1)"], "{std}(X^(2))"), 2f64.sqrt(), 0.1);
}

/// 数の並び・有限集合・数列の項
#[test]
fn values_of_data() {
    let rows = ["L=[1,2,4,8]", "M=[2,4,4,4,5,5,7,9]", "A=⦃1,2,5⦄", "b_(n)=((1)/(n))", "B=⦃b_(n)∣1<=n<=5⦄"];
    let v = |e: &str| value(&rows, e);
    near(v("{median}(L)"), 3.0, 1e-15);
    near(v("{quantile}(L,0.25)"), 1.75, 1e-15);
    near(v("{iqr}(L)"), 5.0 - 1.75, 1e-15);
    near(v("{mean}(M)"), 5.0, 1e-15);
    near(v("@mean(M)"), 5.0, 1e-15);
    near(v("{var}(M)"), 4.0, 1e-15);
    near(v("{std}(M)"), 2.0, 1e-15);
    near(v("{median}([5,1,3])"), 3.0, 0.0);
    near(v("{median}(1,2,2,5)"), 2.0, 0.0);
    near(v("{median}(A)"), 2.0, 0.0);
    near(v("{mean}(A)"), 8.0 / 3.0, 1e-15);
    near(v("{median}((1,2,5))"), 2.0, 0.0);
    near(v("{median}(B)"), 1.0 / 3.0, 1e-15);
    near(v("{median}( ⦃b_(n)∣1<=n<=5⦄ )"), 1.0 / 3.0, 1e-15);
    near(v("{median}([b_1,b_2,b_3])"), 0.5, 1e-15);
    near(v("{quantile}( ⦃b_(n)∣1<=n<=5⦄ ,0)"), 0.2, 1e-15);
    near(v("{std}( ⦃1,3⦄∪⦃5⦄ )"), (8f64 / 3.0).sqrt(), 1e-15);
    near(v("{mean}( ⦃b_(n)∣1<=n<=2⦄ )"), 0.75, 1e-15);
    // 1 ≤ k ≤ 9 の平方
    near(v("{median}( ⦃k^(2)∣(k∈ℤ)∧(1<=k<=9)⦄ )"), 25.0, 0.0);
    // 並びから作った並び 1, 4, 16, 64（前の作りでは分散が黙って 0）
    near(v("{median}(L^(2))"), 10.0, 1e-13);
    near(v("{mean}(2L+1)"), 8.5, 1e-13);
    near(v("{var}(2M)"), 16.0, 1e-13);
    near(v("{ecdf}(L,2)"), 0.5, 0.0);
    near(v("{ecdf}([0.1,0.2,0.3],0.1+0.2)"), 1.0, 0.0);
    near(v("{ecdf}(L,0.99)"), 0.0, 0.0);
    // 漸化式の項 1, 2, 4, 8, 16
    let c = Sheet::new(&["c_(n+1)=2c_(n)", "y={median}( ⦃c_(n)∣1<=n<=5⦄ )", "y={mean}([c_1,c_2,c_3])"]).param("c1", 1.0);
    assert_eq!(c.graph(1, &[0.0]), [4.0]);
    near(c.graph(2, &[0.0])[0], 7.0 / 3.0, 1e-15);
    let c = Sheet::new(&["c_(n+1)=2c_(n)"]).param("c1", 1.0).set("show", "box").set("terms", 5).scene(0);
    assert_eq!(span(named(&c, "中央値"), 0), (4.0, 4.0));
    // 集合の同じ値は 1 つ
    let s = Sheet::new(&["A=⦃1,2,2,5⦄", "y={median}(A)"]);
    assert_eq!(s.graph(1, &[0.0]), [2.0]);
    let s = Sheet::new(&["y={median}((1,1,1,5))"]);
    assert_eq!(s.graph(0, &[0.0]), [3.0]);
    assert!(s.kind(0).contains("1 つに数えました"), "{}", s.kind(0));
    // 新しく打った集合の形
    near(value(&["A=(⦃1,2,5⦄)"], "{median}(A)"), 2.0, 0.0);
}

/// スライダーの入った並び・割合。使ったスライダーに数える
#[test]
fn sliders_are_followed() {
    let s = Sheet::new(&["L=[a,2a,6]", "y={quantile}(L,p)"]).param("a", 1.0).param("p", 0.5);
    assert_eq!(s.graph(1, &[0.0]), [2.0]);
    let used = s.read(1).unwrap().used_params;
    assert!(used.contains(&"a".to_string()) && used.contains(&"p".to_string()), "{used:?}");
    assert_eq!(s.clone().param("a", 2.0).graph(1, &[0.0]), [4.0]);
    let s = Sheet::new(&["X∼N(m,1)", "y={median}(X)"]).param("m", 1.5);
    assert_eq!(s.graph(1, &[0.0]), [1.5]);
    // 同じ名前のスライダーがあれば、今までどおり掛け算
    let s = Sheet::new(&["y={median}(x)"]).param("median", 3.0);
    assert_eq!(s.graph(0, &[2.0]), [6.0]);
    // 同じ名前の関数があれば、そちら
    let s = Sheet::new(&["{median}(x)=x+1", "y={median}(4)"]);
    assert_eq!(s.graph(1, &[0.0]), [5.0]);
}

/// 曲線・積分・微分の中で使える
#[test]
fn curves_and_integrals() {
    let rows = ["X∼N(0,1)", "T∼ {Exp} (1)", "L=[1,2,4]", "q(p)={quantile}(T,p)", "F(x)={ecdf}(L,x)", "U∼U(0,4)"];
    let g = |e: &str, xs: &[f64]| {
        let all: Vec<&str> = rows.iter().copied().chain([e]).collect();
        Sheet::new(&all).graph(rows.len(), xs)
    };
    let y = g("y={quantile}(X,x)", &[0.5, 0.975, 1.5, -0.1]);
    near(y[0], 0.0, 0.0);
    near(y[1], 1.959963984540054, 1e-9);
    assert!(y[2].is_nan() && y[3].is_nan());
    near(g("y=q(x)", &[0.75])[0], 4f64.ln(), 1e-12);
    // q′(p) = 1/(1 − p)
    near(g("y=q'(x)", &[0.75])[0], 4.0, 1e-9);
    assert_eq!(g("y={ecdf}(L,x)", &[0.5, 1.0, 3.9, 4.0]), [0.0, 1.0 / 3.0, 2.0 / 3.0, 1.0]);
    assert_eq!(g("y=F(x)", &[2.0])[0], 2.0 / 3.0);
    // 分位を割合で積分すると平均
    near(g("y= @int(p,0,1)({quantile}(U,p))", &[0.0])[0], 2.0, 1e-6);
    near(g("y= @int(p,0,1)({quantile}(L,p))", &[0.0])[0], 2.25, 1e-3);
    // 経験分布の微分は、黙って 0 にしない
    for e in ["y=F'(x)", "y= @diff(x)({quantile}(L,x))"] {
        assert!(error(&rows, e).contains("微分できません"), "{}", error(&rows, e));
    }
    // 標本の経験分布は、本当の累積の近くの段
    let v = g("y={ecdf}(X,x)", &[0.0, 1.0]);
    near(v[0], 0.5, 0.06);
    near(v[1], 0.8413, 0.05);
    near(v[0] * 10_000.0, (v[0] * 10_000.0).round(), 1e-8);
    // (X の分位, T の分位) の曲線
    assert!(Sheet::new(&["X∼N(0,1)", "T∼ {Exp} (1)", "({quantile}(X,t),{quantile}(T,t))"]).read(2).is_ok());
}

#[test]
fn mistakes_are_told() {
    let e = |t: &str| error(&["X∼N(0,1)", "L=[1,2]", "P=[(0,1),(1,2)]", "I=[0,1]", "J=⦃x∣0<x<1⦄"], t);
    for (row, words) in [
        ("y={quantile}(X,2)", "0 から 1 の間"),
        ("y={quantile}(X)", "quantile(X, p)"),
        ("y={quantile}(X,1)", "有限になりません"),
        ("y={ecdf}(L)", "ecdf(X, x)"),
        ("y={median}(J)", "有限個"),
        ("y={median}(P)", "数"),
        ("y={median}(3)", "乱数 X"),
        ("y={median}(q)", "q"),
        ("y={median}(ln(X))", "値の無い標本"),
        ("y={median}((X,X))", "成分ごと"),
        ("y={median}(L+X)", "成分ごと"),
    ] {
        let got = e(row);
        assert!(got.contains(words), "{row}: {got}");
        assert!(!got.contains('#'), "{row}: {got}");
    }
}

// ---------------------------------------------------------------------------
// 見せ方
// ---------------------------------------------------------------------------

/// ⚙ を選ばなければ、今までの絵のまま
#[test]
fn defaults_stay() {
    let s = Sheet::new(&["X∼N(0,1)", "L=[1,2,4]", "A=⦃1,2,5⦄"]);
    assert_eq!(s.scene(0).lines[0].name, "ヒストグラム");
    assert_eq!(s.kind(1), "L の定義（数の並び（3 個））");
    assert!(s.scene(1).lines.is_empty());
    assert!(!s.kind(2).contains("ヒストグラム"));
}

#[test]
fn smooth_density_of_a_sample() {
    let s = Sheet::new(&["X∼N(0,1)"]).set("show", "smooth").scene(0);
    near(area(&s.fills[0]), 1.0, 0.01);
    let top = span(named(&s, "滑らかな密度"), 1).1;
    near(top, 0.3989, 0.05);
    // 自動の幅は 0.9·(ほぼ 1)·1000^(−1/5) ≒ 0.226
    assert!(notes(&s).contains("標本 1,000 個。滑らかにする幅 0.2"), "{}", notes(&s));
    assert!(s.frames.is_some() && s.lines.iter().any(|l| l.name == "正確な密度"));
    let s = Sheet::new(&["X∼N(0,1)"]).set("show", "smooth").set("band", 2).scene(0);
    assert!(notes(&s).contains("滑らかにする幅 2（"), "{}", notes(&s));
    // 分散 1 + 4 の正規分布の高さ
    near(span(named(&s, "滑らかな密度"), 1).1, 0.3989 / 5f64.sqrt(), 0.01);
}

#[test]
fn stairs_of_data() {
    let s = Sheet::new(&["L=[4,1,2,2]"]).set("show", "ecdf").scene(0);
    let at = |r: Role| points(s.points.iter().find(|l| l.role == r).unwrap());
    assert_eq!(at(Role::Closed), [[1.0, 0.25, 0.0], [2.0, 0.75, 0.0], [4.0, 1.0, 0.0]]);
    assert_eq!(at(Role::Open), [[1.0, 0.0, 0.0], [2.0, 0.25, 0.0], [4.0, 0.75, 0.0]]);
    assert!(notes(&s).contains("データ 4 個"));
    assert!(s.actions.is_empty());
    // 標本が多ければ丸は無く、正確な累積が重なる
    let s = Sheet::new(&["X∼N(0,1)"]).set("show", "ecdf").scene(0);
    assert!(s.points.is_empty());
    let exact = points(named(&s, "正確な分布"));
    assert!(exact.iter().any(|p| p[0] == 0.0 && (p[1] - 0.5).abs() < 1e-12));
}

/// 箱ひげの値と、ひげの決まり
#[test]
fn boxes_and_whiskers() {
    let sheet = Sheet::new(&["L=[1,2,3,4,5,6,7,8,100]"]).set("show", "box");
    let s = sheet.scene(0);
    assert_eq!(s.kind, "箱ひげ図（データ 9 個）");
    assert_eq!(span(&s.fills[0], 0), (3.0, 7.0));
    assert_eq!(span(&s.lines[0], 0), (1.0, 8.0));
    assert_eq!(span(named(&s, "中央値"), 0), (5.0, 5.0));
    // 外の点 100。段は横軸の下（中心 −0.5）
    assert_eq!(points(&s.points[0]), [[100.0, -0.5, 0.0]]);
    let n = notes(&s);
    assert!(n.contains("1.5 倍") && n.contains("外の点 1 個") && n.contains("中央値 5") && n.contains("3 〜 7"), "{n}");
    assert_eq!(s.labels[0].text, "L");
    // 100 は表示範囲の外なので、合わせるボタン
    assert!(s.actions.iter().any(|a| matches!(a.what, Act::Zoom(z) if z[3] > 40.0)));
    let s = sheet.clone().set("whisker", "ends").scene(0);
    assert_eq!(span(&s.lines[0], 0), (1.0, 100.0));
    assert!(s.points.is_empty() && notes(&s).contains("最小から最大まで"));
    let s = sheet.clone().set("fence", 30).scene(0);
    assert!(s.points.is_empty() && notes(&s).contains("30 倍"));
    // 段の高さと始まり
    let s = sheet.set("lane", 3).set("tall", 2).scene(0);
    assert_eq!(points(&s.points[0]), [[100.0, -4.0, 0.0]]);
}

#[test]
fn violins_and_rain() {
    let rows = ["X∼U(0,1)"];
    let s = Sheet::new(&rows).set("show", "violin").scene(0);
    // 胴は上下に対称で、段の中
    let (lo, hi) = span(&s.fills[0], 1);
    near(lo + hi, -1.0, 1e-9);
    assert!(lo > -1.0 && hi < 0.0);
    let s = Sheet::new(&rows).set("show", "rain").scene(0);
    let dots = s.points.iter().find(|l| l.len() == 1000).expect("粒");
    let (lo, hi) = span(dots, 1);
    assert!(lo > -1.0 && hi < -0.6, "{lo} {hi}");
    assert!(notes(&s).contains("標本 1,000 個") && notes(&s).contains("滑らかにする幅"));
    // 同じ値だけでも止まらない
    for show in ["bars", "smooth", "ecdf", "box", "violin", "rain"] {
        let s = Sheet::new(&["L=[2,2,2]"]).set("show", show).scene(0);
        assert!(!s.lines.is_empty(), "{show}");
        assert!(s.lines.iter().chain(&s.points).chain(&s.fills).flat_map(|l| &l.points).all(|v| !v.is_infinite()));
    }
}

/// 組の行: 相手を縦に並べる。乱数・データ・集合を混ぜてもよい
#[test]
fn several_side_by_side() {
    let rows = ["X∼N(0,1)", "Y=X^(2)", "L=[1,2,4]", "A=⦃1,5⦄", "(X,Y,L,A)", "(L,A)"];
    let s = Sheet::new(&rows).set("show", "box").scene(4);
    assert_eq!(s.labels.iter().map(|l| l.text.as_str()).collect::<Vec<_>>(), ["X", "Y", "L", "A"]);
    let mids: Vec<f64> = s.fills.iter().map(|l| span(l, 1)).map(|(a, b)| 0.5 * (a + b)).collect();
    assert_eq!(mids, [-0.5, -1.5, -2.5, -3.5]);
    assert_eq!(s.fills.iter().map(|l| l.tone).collect::<Vec<_>>(), [0, 1, 2, 3]);
    let s = Sheet::new(&rows).set("show", "smooth").scene(5);
    assert_eq!(s.fills.len(), 2);
    assert!(notes(&s).contains("L: データ 3 個") && notes(&s).contains("A: データ 2 個"), "{}", notes(&s));
    // 作った式の成分・分位を比べる図も混ぜられる
    let s = Sheet::new(&["X∼N(0,1)", "L=[1,2,4]", "(2X,L)"]).set("show", "qq").scene(2);
    assert_eq!((s.points[0].len(), s.kind.contains("標本 1,000 個・データ 3 個")), (3, true), "{}", s.kind);
    let s = Sheet::new(&["L=[1,2,4]", "(L,L^(2))"]).set("show", "box").scene(1);
    assert_eq!(s.labels.iter().map(|l| l.text.as_str()).collect::<Vec<_>>(), ["L", "L²"]);
    // 選ばなければ、組は今までどおり散布図
    assert_eq!(Sheet::new(&["X,Y∼N(0,1)", "(X,Y)"]).scene(1).points[0].name, "標本");
}

/// 集合の行・新しく打った形・式だけの行・数列の行
#[test]
fn rows_of_data() {
    let rows = ["A=⦃1,2,5⦄", "B=(⦃1,2,5⦄)", "⦃1,2,5⦄", "L=[1,2,4]", "L", "b_(n)=((1)/(n))", "⦃b_(n)∣1<=n<=5⦄", "[1,2,4]"];
    let s = Sheet::new(&rows).set("show", "box");
    for (k, median) in [(0, 2.0), (1, 2.0), (2, 2.0), (3, 2.0), (4, 2.0), (6, 1.0 / 3.0), (7, 2.0)] {
        near(span(named(&s.scene(k), "中央値"), 0).0, median, 1e-15);
    }
    assert_eq!(s.read(0).unwrap().def.as_deref(), Some("A"));
    assert_eq!(s.read(3).unwrap().def.as_deref(), Some("L"));
    // 数列の行は、初項から 100 項
    assert!(s.kind(5).contains("データ 100 個"), "{}", s.kind(5));
    near(span(named(&s.clone().set("terms", 5).scene(5), "中央値"), 0).0, 1.0 / 3.0, 1e-15);
    // 相手でない行は、今までどおり
    let s = Sheet::new(&["y=x^(2)", "x^(2)+y^(2)=1", "a=3"]).set("show", "box");
    for k in 0..2 {
        assert!(!s.kind(k).contains("箱"), "{}", s.kind(k));
    }
}

/// 分位を比べる図
#[test]
fn quantile_against_quantile() {
    // 同じ割合の値どうし: L と 2L + 1 は直線 y = 2x + 1
    let s = Sheet::new(&["L=[1,2,4,8]", "M=[17,3,5,9]", "(L,M)"]).set("show", "qq").scene(2);
    assert_eq!(points(&s.points[0]), [[1.0, 3.0, 0.0], [2.0, 5.0, 0.0], [4.0, 9.0, 0.0], [8.0, 17.0, 0.0]]);
    let line = points(named(&s, "y = x"));
    assert!(line.iter().all(|p| p[0] == p[1]) && line[0][0] < 1.0 && line[1][0] > 17.0);
    // 個数が違えば、少ないほうの個数
    let s = Sheet::new(&["(L,M)", "L=[0,1,2,3,4]", "M=[10,20,30]"]).set("show", "qq").scene(0);
    assert_eq!(points(&s.points[0]), [[0.0, 10.0, 0.0], [2.0, 20.0, 0.0], [4.0, 30.0, 0.0]]);
    // 宣言した分布と、その標本: 直線の近く
    let s = Sheet::new(&["X∼N(1,4)"]).set("show", "qq").scene(0);
    let p = points(&s.points[0]);
    assert_eq!(p.len(), 1000);
    assert!(p[100..900].iter().all(|p| (p[0] - p[1]).abs() < 0.5));
    // 理論の分布を選ぶ: 3 個の値の割合は 1/6・1/2・5/6。U の平均 2、標準偏差 √(2/3) → 幅 ±√2
    let s = Sheet::new(&["L=[1,2,3]"]).set("show", "qq").set("versus", "uniform").scene(0);
    let x: Vec<f64> = points(&s.points[0]).iter().map(|p| p[0]).collect();
    near(x[0], 2.0 - 2f64.sqrt() * 2.0 / 3.0, 1e-12);
    near(x[1], 2.0, 1e-12);
    assert!(notes(&s).contains("U("), "{}", notes(&s));
}

/// 理論の分布の線
#[test]
fn theory_lines() {
    // 平均 5・分散 4
    let l = "M=[2,4,4,4,5,5,7,9]";
    let s = Sheet::new(&[l]).set("show", "bars").set("versus", "normal").scene(0);
    let c = points(named(&s, "N(5, 4)"));
    near(c.iter().map(|p| p[1]).fold(0.0, f64::max), 0.19947114020071635, 1e-12);
    let s = Sheet::new(&[l]).set("show", "ecdf").set("versus", "exp").scene(0);
    let c = points(named(&s, "Exp(0.2)"));
    assert!(c.iter().any(|p| (p[1] - (1.0 - (-0.2 * p[0]).exp())).abs() < 1e-12 && p[0] > 1.0));
    // 今までの棒の絵にも
    let s = Sheet::new(&["X∼ {Exp} (1)"]).set("versus", "normal").scene(0);
    assert!(s.lines.iter().any(|l| l.name.starts_with("N(")) && s.lines[0].name == "ヒストグラム");
    assert!(Sheet::new(&["L=[-1,-2]"]).set("show", "bars").set("versus", "exp").error(0).contains("指数分布"));
}
