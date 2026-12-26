//! たくさんの独立な乱数 $X_1,\dots,X_n$ と、その最大・最小、独立の行 $X\perp Y$、場合の分かれる確率（views/random/ の family・cells・apart）。
//! 答えは手計算。成り立つ例と、当てはまらない例（独立でない・決められない・標本になる）を対に置く。

#[path = "common/sets.rs"]
mod sets;

use graph_core::equation::Plot;
use sets::Sets;

fn sheet(defs: &[&str], sliders: &[(&str, f64)]) -> Sets {
    let s = defs.iter().fold(Sets::new(), |s, d| s.def(d));
    sliders.iter().fold(s, |s, (n, v)| s.slider(n, *v))
}

/// 値の行の種類の文
#[track_caller]
fn kind(s: &Sets, row: &str) -> String {
    s.read(row).unwrap_or_else(|e| panic!("{row}: {e}"))
}

/// 行に出る数 `2.65×10⁻⁵`・`−0.5` を、読める数の文に
fn plain(t: &str) -> String {
    let sup = |c: char| "⁰¹²³⁴⁵⁶⁷⁸⁹".chars().position(|d| d == c).map_or(if c == '⁻' { '-' } else { c }, |k| char::from(b'0' + k as u8));
    t.replace('−', "-").replace("×10", "e").chars().map(sup).collect()
}

/// 正確な値（標本でなく）
#[track_caller]
fn exact(defs: &[&str], sliders: &[(&str, f64)], row: &str, value: f64) {
    let got = settled(defs, sliders, row, value);
    assert!(got.contains("正確"), "{defs:?} {row}: {got}");
}

/// 標本でない値（正確か、密度の積分から）
#[track_caller]
fn settled(defs: &[&str], sliders: &[(&str, f64)], row: &str, value: f64) -> String {
    let got = kind(&sheet(defs, sliders), row);
    let shown: f64 = got.strip_prefix("値 ").and_then(|t| t.split('（').next()).map(plain).and_then(|t| t.parse().ok()).unwrap_or_else(|| panic!("{row}: {got}"));
    assert!((shown - value).abs() <= 1e-5 * value.abs().max(1e-3), "{defs:?} {row}: {got} ≠ {value}");
    assert!(!got.contains('±') && (got.contains("正確") || got.contains("密度の積分から")), "{defs:?} {row}: {got}");
    got
}

/// 定義の行と一緒に読んだ式の値
#[track_caller]
fn number(defs: &[&str], sliders: &[(&str, f64)], e: &str) -> f64 {
    let params = sliders.iter().map(|(n, v)| (n.to_string(), (*v).into())).collect();
    let mut rows = [e.to_string()];
    let _defs = graph_core::generic::install(&defs.join("\n"), &mut rows, &params).unwrap();
    graph_core::equation::eval_constant_with(&rows[0], &params).unwrap_or_else(|m| panic!("{e}: {m}")).0
}

const RUN: &str = "X_1,…,X_(n)∼U(0,1)";
const TOP: &str = "M= @max(i∈ℤ∩[1,n]) X_(i)";
const LOW: &str = "L= @min(i∈ℤ∩[1,n]) X_(i)";

fn p(cond: &str) -> String {
    format!("@prob(@cases(1,{cond};0))")
}

#[test]
fn a_run_is_a_declaration() {
    for (row, n) in [(RUN, 3.0), ("X_1,X_2,…,X_(n)∼U(0,1)", 5.0), ("X_1,…,X_5∼U(0,1)", 1.0), ("X_(1),…,X_(n)∼U(0,1)", 2.0)] {
        let got = kind(&sheet(&[], &[("n", n)]), row);
        assert!(got.contains("X の定義（U(0, 1)"), "{row}: {got}");
    }
    // 1 つずつ使うと、独立な別々の乱数
    exact(&[RUN], &[("n", 3.0)], &p("X_1<=((1)/(4))"), 0.25);
    exact(&[RUN], &[("n", 3.0)], "{Cov} (X_1,X_2)", 0.0);
    exact(&["Y_1,…,Y_(m)∼N(2,9)"], &[("m", 4.0)], "E[ @sum(j,1,m) Y_(j)]", 8.0);
    // 並びの外の番号
    let e = sheet(&[RUN], &[("n", 3.0)]).error("X_5+1");
    assert!(e.contains("X_1 から X_n（n = 3）") && e.contains("X_5"), "{e}");
    // 名前の違う並び・番号の飛んだ並びは、宣言でない
    for bad in ["X_1,…,Y_(n)∼U(0,1)", "X_1,X_3,…,X_(n)∼U(0,1)"] {
        assert!(sheet(&[], &[("n", 3.0)]).read(bad).is_err(), "{bad}");
    }
}

/// $P(\max\le a)=F(a)^n$、$P(\min\le a)=1-(1-F(a))^n$
#[test]
fn extremes_come_from_the_distribution_function() {
    for n in [1.0, 2.0, 3.0, 10.0, 100.0] {
        let s = [("n", n)];
        exact(&[RUN, TOP], &s, &p("M<=((9)/(10))"), 0.9f64.powf(n));
        exact(&[RUN, TOP], &s, &p("M>((9)/(10))"), 1.0 - 0.9f64.powf(n));
        exact(&[RUN, LOW], &s, &p("L<=((1)/(10))"), 1.0 - 0.9f64.powf(n));
        exact(&[RUN, LOW], &s, &p("L>=((1)/(10))"), 0.9f64.powf(n));
    }
    // 名前・分布・式を変えて
    exact(&["T_1,…,T_(m)∼ {Exp} (1)", "W= @min(j∈ℤ∩[1,m]) T_(j)"], &[("m", 4.0)], &p("W>((1)/(2))"), (-2.0f64).exp());
    exact(&["X_(k)∼⦃1,2,3,4,5,6⦄", "M= @max(i∈ℤ∩[1,3]) X_(i)"], &[], &p("M<=4"), (4.0f64 / 6.0).powi(3));
    exact(&["X_(k)∼⦃1,2,3,4,5,6⦄", "M= @max(i∈ℤ∩[1,3]) X_(i)"], &[], &p("M=6"), 1.0 - (5.0f64 / 6.0).powi(3));
    exact(&[RUN, "M=2 @max(i∈ℤ∩[1,n]) X_(i)-1"], &[("n", 3.0)], &p("M<=0"), 0.125);
    exact(&[RUN, "M= @max(i∈ℤ∩[1,n]) (3-X_(i))"], &[("n", 2.0)], &p("M<=((5)/(2))"), 0.25);
    // 番号ごとに分布が違う: P(X_1 ≤ 1)P(X_2 ≤ 1) = 1 · 1/2
    exact(&["X_(k)∼U(0,k)", "M= @max(i∈ℤ∩[1,3]) X_(i)"], &[], &p("M<=1"), 1.0 / 6.0);
    // 最大と最小の両方: 全部が 1/4 と 3/4 の間
    exact(&[RUN, TOP, LOW], &[("n", 3.0)], &p("((1)/(4))<=L,M<=((3)/(4))"), 0.125);
}

#[test]
fn the_distribution_function_is_a_curve() {
    let top = format!("F(a)= {}", p("M<=a"));
    let low = format!("G(a)= {}", p("L<=a"));
    for n in [3.0, 6.0] {
        for a in [-0.5, 0.0, 0.25, 0.5, 0.75, 1.0, 1.5f64] {
            let c = a.clamp(0.0, 1.0);
            let at = |e: &str| number(&[RUN, TOP, LOW, &top, &low], &[("n", n), ("b", a)], e);
            assert!((at("F(b)") - c.powf(n)).abs() < 1e-12, "{n} {a}");
            assert!((at("G(b)") - 1.0 + (1.0 - c).powf(n)).abs() < 1e-12, "{n} {a}");
        }
    }
    let s = sheet(&[RUN, TOP, &top], &[("n", 3.0)]);
    for row in [top.clone(), format!("y= {}", p("M<=x"))] {
        let got = kind(&s, &row);
        assert!(got.contains("正確な値です") && !got.contains("標本 "), "{got}");
    }
}

/// 正確に求められない量は、標本の値と言う
#[test]
fn other_statistics_are_sampled_and_say_so() {
    let s = sheet(&[RUN, TOP, LOW, "S= @sum(i,1,n) X_(i)"], &[("n", 3.0)]);
    for row in [p("S<=1"), p("M-L<=((1)/(2))")] {
        let got = kind(&s, &row);
        assert!(got.contains('±') && got.contains("標本") && !got.contains("正確"), "{row}: {got}");
    }
    exact(&[RUN], &[("n", 3.0)], "E[((1)/(n)) @sum(i,1,n) X_(i)]", 0.5);
    // 番号の範囲に終わりが無い・空・決まらない
    assert!(sheet(&["X_(k)∼U(0,1)"], &[]).error("M= @max(i∈ℕ) X_(i)").contains("終わり"));
    assert!(sheet(&["X_(k)∼U(0,1)"], &[("n", 0.0)]).error(TOP).contains("1 つもありません"));
    assert!(sheet(&["X_(k)∼U(0,1)"], &[]).error(TOP).contains("'n'"));
}

#[test]
fn independence() {
    let s = sheet(&["X,Z∼U(0,1)", "B∼ {Bernoulli} (1/3)", "G,H∼N(0,1)", "C,D∼⦃0,1⦄", "K,W∼⦃-1,1⦄"], &[]);
    for (row, yes) in [
        // 別々に引いた乱数
        ("B⟂(X,Z)", true),
        ("(X,Z)⟂B", true),
        ("X⟂Z", true),
        ("X^(2)+1⟂ sin (Z)", true),
        ("X⟂Z⟂B", true),
        ("X⟂3", true),
        // 同じ乱数から作った量
        ("X⟂X+Z", false),
        ("X⟂X", false),
        ("X-Z⟂X+Z", false),
        ("B⟂(X,B)", false),
        ("X⟂Z⟂X+Z", false),
        ("X⟂X^(2)", false),
        // 正規分布の 1 次式は、共分散が 0 なら独立（一様分布では独立でない）
        ("G-H⟂G+H", true),
        ("G⟂G+H", false),
        ("G-2H⟂2G+H", true),
        ("G-H⟂G+2H", false),
        // X と X² は、共分散が 0 でも独立でない
        ("G⟂G^(2)", false),
        // 硬貨: 積は、それぞれと独立（3 つ全体では独立でない）
        ("K⟂KW", true),
        ("K⟂W⟂KW", false),
        ("C⟂CD", false),
        // 打ち消し合って残らない
        ("X⟂X+Z-X", true),
    ] {
        let got = kind(&s, row);
        assert!(got.contains(if yes { "独立です（真）" } else { "独立ではありません（偽）" }), "{row}: {got}");
    }
    // 混ざった量 Y = BX + (1 − B)Z は X と独立でない（共分散 1/36）
    let s = s.def("Y=BX+(1-B)Z");
    assert!(kind(&s, "X⟂Y").contains("（偽）") && kind(&s, "X⟂Y").contains("0.0277778"));
    // 最大は、その中の 1 つと独立でない。別の並びの最大とは独立
    let s = s.def("Q_(k)∼U(0,1)").def("M= @max(i∈ℤ∩[1,3]) Q_(i)").def("L= @min(i∈ℤ∩[1,3]) Q_(i)").def("R= @max(i∈ℤ∩[4,6]) Q_(i)");
    for (row, yes) in [("Q_1⟂M", false), ("M⟂L", false), ("M⟂R", true), ("Q_4⟂M", true)] {
        assert!(kind(&s, row).contains(if yes { "（真）" } else { "（偽）" }), "{row}: {}", kind(&s, row));
    }
    // 決められないものは、断る
    let e = s.error("X⟂Z∣X+Z");
    assert!(e.contains("条件つきの独立"), "{e}");
    let e = s.error("X⟂ cos (2pi X+2pi Z)");
    assert!(e.contains("決められません"), "{e}");
}

/// 乱数の無い ⟂ は、今までどおり（内積が 0）
#[test]
fn perpendicular_vectors_stay() {
    let s = sheet(&["X∼U(0,1)"], &[]);
    assert_eq!(kind(&s, "(x,y)⟂(1,2)"), kind(&Sets::new(), "(x,y)⟂(1,2)"));
    assert!(matches!(s.plot("(x,y)⟂(1,2)"), Ok(p) if !matches!(p, Plot::Scene(_))));
}

/// $P(\lfloor nX\rfloor=\lfloor nY\rfloor)=\frac13+\frac23\cdot\frac1n$
#[test]
fn mixtures_and_steps() {
    let mix = ["X,Z∼U(0,1)", "B∼ {Bernoulli} (1/3)", "Y=BX+(1-B)Z"];
    let same = p("floor(nX)= floor(nY)");
    for n in [1.0, 2.0, 3.0, 7.0, 100.0, 1000.0] {
        exact(&mix, &[("n", n)], &same, 1.0 / 3.0 + 2.0 / 3.0 / n);
    }
    // 独立な 2 つが同じ升に入る確率 1/n
    exact(&["X,Z∼U(0,1)"], &[("m", 4.0)], &p("floor(mX)= floor(mZ)"), 0.25);
    // 硬貨で選んだ一様分布: 1/2 · 1/4 + 1/2 · 1
    settled(&["U∼U(0,1)", "V∼U(0,4)", "B∼ {Ber} (1/2)", "Y=BU+(1-B)V"], &[], &p("Y<=1"), 0.625);
    // 天井・四捨五入・違う幅: ⌊2X⌋ + ⌊2Z⌋ = 1 は 1/2、⌈3X⌉ = 1 は 1/3、⌊2X⌋ = ⌊4X⌋ は X < 1/4
    settled(&["X,Z∼U(0,1)"], &[], &p("floor(2X)+ floor(2Z)=1"), 0.5);
    settled(&["X∼U(0,1)"], &[], &p("ceil(3X)=1"), 1.0 / 3.0);
    settled(&["X∼U(0,1)"], &[], &p("floor(2X)= floor(4X)"), 0.25);
    // 指数分布の整数部分は幾何分布: P(⌊T⌋ = 0) = 1 − 1/e
    settled(&["T∼ {Exp} (1)"], &[], &p("floor(T)=0"), 1.0 - (-1.0f64).exp());
    // 数列 D_n も正確な値
    let row = format!("D_(n)= {same}");
    let got = kind(&sheet(&mix, &[]).def(&row), &row);
    assert!(got.contains("正確な値です") && !got.contains("標本 "), "{got}");
    // 段の中に 2 つの乱数があるものは、標本から（数と誤差を書く）
    let got = kind(&sheet(&["X,Z∼U(0,1)", "V∼U(0,1)"], &[]), &p("floor(3X+Z)= floor(3V)"));
    assert!(got.contains('±') && got.contains("標本 10,000 個から") && !got.contains("正確"), "{got}");
}

/// 確率で決めた数列の、番号の値の主張 $D_{64}=1/3+1/96$ は、ふつうの数列と同じく真偽を言う。右辺の形・番号の桁・同じ番号の主張が
/// ほかにあるか・その番号のスライダーがあるかによらない
#[test]
fn values_of_a_sequence_of_probabilities() {
    let mix = ["X,Z∼U(0,1)", "B∼ {Bernoulli} (1/3)", "Y=BX+(1-B)Z"];
    let same = format!("D_(n)= {}", p("floor(nX)= floor(nY)"));
    let small = format!("D_(n)= {}", p("X<=1/n"));
    let half = format!("C_(k)=2 {}+1", p("Z>1/k"));
    let rows = |own: &[&str]| -> Vec<String> { mix.iter().chain(own).map(|s| s.to_string()).collect() };
    for (def, claims) in [
        (&same, &[("D_4=1/2", true), ("D_4=1/3", false), ("D_64=1/3+1/96", true), ("D_64=1/3+1/97", false), ("D_64=11/32", true)][..]),
        (&small, &[("D_4=1/4", true), ("D_4=1/3", false), ("D_50=1/50", true), ("D_50=1/51", false), ("D_4=1/6+1/12", true), ("D_4=2D_8", true), ("D_4=D_5", false)]),
        (&half, &[("C_5=2+3/5", true), ("C_5=2", false), ("C_10=14/5", true)]),
    ] {
        for (k, (row, sure)) in claims.iter().enumerate() {
            let want = if *sure { "成り立つ（真）" } else { "成り立たない（偽）" };
            // 1 行だけ・ほかの主張と並べて・先の主張がその番号のスライダーになっている一覧
            let alone = sheet(&[], &[("n", 4.0)]);
            let alone = rows(&[def]).iter().fold(alone, |s, d| s.def(d));
            let beside = claims.iter().enumerate().filter(|(j, _)| *j != k).fold(alone.clone(), |s, (_, c)| s.def(c.0));
            let name = row.split('=').next().unwrap().replace('_', "");
            let slider = alone.clone().slider(&name, 0.3);
            for s in [alone, beside, slider] {
                let got = kind(&s, row);
                assert!(got.contains(want), "{row}: {got}");
            }
        }
    }
}

/// 標本ごとに違う量の条件・定義は、今までどおり
#[test]
fn conditions_on_samples_are_not_claims() {
    let s = sheet(&["X_(k)∼U(0,1)", "S_(n)= @sum(k,1,n) X_(k)", "Y=X_1+1"], &[("n", 4.0)]);
    for row in ["X_1<=1", "S_5<=1", "X_1=1/2+1/4", "Y<=2"] {
        assert!(!s.read(row).is_ok_and(|k| k.contains("真") || k.contains("偽")), "{row}");
    }
    assert!(s.error("S_5<=1").contains("乱数の条件だけの行"));
    assert!(kind(&s, "S_4=2+1/2").contains("定義（乱数）"));
}
