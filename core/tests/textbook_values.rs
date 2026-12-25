//! 教科書の文と値（文書 33 の「残りの組 1（文と値）」）。答えは手計算。文は `latexToText` の出力の形。

#[path = "common/sets.rs"]
mod sets;

use graph_core::eval::Params;
use graph_core::exact::{convert::set_written, Outcome};
use sets::Sets;

/// 式で書いたスライダーの行と、定義の行のあるシート
struct Sheet {
    sets: Sets,
    written: String,
}

fn sheet(sliders: &[&str], defs: &[&str]) -> Sheet {
    let mut sets = defs.iter().fold(Sets::new().set("line=true"), |s, d| s.def(d));
    let mut params = Params::new();
    for row in sliders {
        let (name, body) = row.split_once('=').unwrap();
        let v = graph_core::equation::eval_constant_complex(body, &params).unwrap();
        params.insert(name.into(), v);
        sets = sets.slider(name, v.re);
    }
    Sheet { sets, written: sliders.join("\n") }
}

impl Sheet {
    fn read(&self, row: &str) -> Result<String, String> {
        set_written(&self.written);
        let out = self.sets.read(row);
        set_written("");
        out
    }

    #[track_caller]
    fn answer(&self, row: &str) -> &'static str {
        match self.read(row) {
            Ok(k) if k.starts_with("成り立つ（真）") => "真",
            Ok(k) if k.starts_with("成り立たない（偽）") => "偽",
            Ok(k) if k.contains("決められません") => "?",
            other => panic!("{row}: 文の答えでない: {other:?}"),
        }
    }

    #[track_caller]
    fn truths(&self, yes: &[&str], no: &[&str]) {
        for (rows, want) in [(yes, "真"), (no, "偽")] {
            for row in rows {
                assert_eq!(self.answer(row), want, "{} ; {row}: {:?}", self.written, self.read(row));
            }
        }
    }
}

// ---------------------------------------------------------------- 1 代数の数の所属

#[test]
fn a_slider_written_as_a_formula_keeps_its_number() {
    for (row, rational) in [
        ("a=sqrt(4)", true),
        ("a=sqrt(2)*sqrt(8)", true),
        ("a=(sqrt(2)+1)*(sqrt(2)-1)", true),
        ("a=sqrt(9)/7", true),
        ("a=sqrt(2)", false),
        ("a=sqrt(2)+1", false),
        ("a=surd(5,3)", false),
        ("a=π/3", false),
    ] {
        let s = sheet(&[row], &[]);
        let (yes, no) = (["a∈ℚ", "a+1/3∈ℚ", "¬(a∉ℚ)"], ["¬(a∈ℚ)", "a∈ℝ∖ℚ"]);
        if rational { s.truths(&yes[..2], &no) } else { s.truths(&no, &yes[..2]) }
    }
    // ほかの名前・ほかのスライダーを使う式
    let s = sheet(&["p=sqrt(3)", "q=p*sqrt(12)", "r=p+1"], &[]);
    s.truths(&["q∈ℚ", "q∈ℤ", "p^2∈ℕ", "r-p∈ℤ", "¬(r∈ℚ)"], &["p∈ℚ", "r∈ℚ", "¬(q∈ℤ)", "p∈ℤ"]);
}

#[test]
fn a_moved_slider_is_only_a_decimal() {
    // 動かした後の行は小数。元の数は分からない
    let mut s = sheet(&["a=sqrt(2)"], &[]);
    s.written = "a=1.4142135623730951".into();
    assert_eq!(s.answer("a∈ℚ"), "?");
    s.written = String::new();
    assert_eq!(s.answer("a∈ℚ"), "?");
    // 値の合わない式は使わない
    s.written = "a=sqrt(3)".into();
    assert_eq!(s.answer("a∈ℚ"), "?");
    // 動かしたスライダーを使う式も
    let mut s = sheet(&["b=sqrt(2)", "a=2*b"], &[]);
    s.written = "a=2*b".into();
    assert_eq!(s.answer("a∈ℚ"), "?");
}

#[test]
fn a_written_slider_is_compared_exactly() {
    let s = sheet(&["a=sqrt(2)", "b=10^(-12)", "c=@sum(k,1,∞) 1/k^2"], &[]);
    s.truths(&["a^2=2", "a^2<2+b", "@forall(x∈ℝ) x^2+a^2>=2", "6 c=π^2", "a^2=2∧a>1"], &["a^2=2+10^(-12)", "a^2<2", "@forall(x∈ℝ) x^2+a^2>=2+10^(-12)", "6 c=π^2+10^(-12)", "a^2=2∧a<1"]);
}

// ---------------------------------------------------------------- 2 文の中の無限和・極限・積分

const SUM: &str = "@sum(k,1,∞) 1/k^2";
const LIMIT: &str = "@lim(n,∞) (1+((1)/(n)))^(n)";
const AREA: &str = "@int(x,0,∞) e^(-x^2)";

#[test]
fn a_constant_series_limit_or_integral_has_its_exact_value() {
    let s = sheet(&[], &[]);
    for (e, v, w) in [(SUM, "π^2/6", "π^2/8"), (LIMIT, "e", "e^2/3"), (AREA, "sqrt(π)/2", "sqrt(π)/3")] {
        let near = format!("{v}+10^(-12)");
        s.truths(&[&format!("({e})={v}"), &format!("({e})<{near}"), &format!("({e})≠{near}")], &[&format!("({e})={near}"), &format!("({e})={w}"), &format!("({e})<{v}"), &format!("({e})≠{v}")]);
        // ∧・∨・⇒ でつないだ文
        s.truths(
            &[&format!("({e})={v}∧1<2"), &format!("({e})={near}∨1<2"), &format!("¬(({e})={near})"), &format!("({e})={near}⇒1>2")],
            &[&format!("({e})={v}∧1>2"), &format!("({e})={near}∧1<2"), &format!("({e})={near}∨1>2"), &format!("({e})={v}⇒1>2")],
        );
        // ∀・∃ の中
        s.truths(
            &[&format!("@forall(t∈ℝ) t^2+({e})>={v}"), &format!("@exists(t∈ℝ) t^2+({e})={near}")],
            &[&format!("@forall(t∈ℝ) t^2+({e})>={near}"), &format!("@exists(t∈ℝ) t^2+({e})={v}-10^(-12)")],
        );
    }
}

#[test]
fn a_statement_joined_without_coordinates_has_an_answer() {
    let s = sheet(&[], &[]);
    s.truths(&["1<2∧2<3", "sqrt(2)∉ℚ∧1<2", "sqrt(2)∈ℚ∨π>3", "¬(2<1)", "2<1⇒3<1"], &["1<2∧3<2", "sqrt(2)∈ℚ∧1<2", "sqrt(2)∈ℚ∨π<3", "¬(1<2)", "1<2⇒3<1"]);
    // 座標・決めていない名前のある行は、今までどおり
    assert!(!s.read("x>1∧y<2").unwrap().contains("成り立"));
    assert!(s.read("A∧B").unwrap().contains("命題論理"));
}

// ---------------------------------------------------------------- 6 無限の範囲の文

#[test]
fn a_telescoping_sum_is_settled_for_every_number() {
    let s = sheet(&[], &[]);
    // Σ1/(k(k+1)) = 1 − 1/(n+1)、Σ1/(k(k+2)) = 3/4 − …、Σ1/(4k²−1) = 1/2 − 1/(2(2n+1))
    for (t, top) in [("1/(k (k+1))", "1"), ("1/(k (k+2))", "3/4"), ("1/(4 k^2-1)", "1/2"), ("(1/k-1/(k+1))", "1"), ("1/(k (k+1) (k+2))", "1/4"), ("(2 k+1)/(k^2 (k+1)^2)", "1")] {
        let sum = format!("(@sum(k,1,n) {t})");
        s.truths(
            &[&format!("@forall(n∈ℕ) {sum}<{top}"), &format!("@exists(n∈ℕ) {sum}>{top}-10^(-6)"), &format!("@forall(n∈ℕ) {sum}≠{top}")],
            &[&format!("@forall(n∈ℕ) {sum}<{top}-10^(-6)"), &format!("@exists(n∈ℕ) {sum}>={top}"), &format!("@forall(n∈ℕ) {sum}<99/100*({top})")],
        );
    }
    // 名前・始まりを変えて: Σ_{j=3}^{m} 1/((j−1)j) = 1/2 − 1/m
    s.truths(&["@forall(m∈ℕ) (@sum(j,3,m) 1/((j-1) j))<1/2", "@forall(m∈ℤ) (@sum(j,3,m) 1/((j-1) j))>=0"], &["@forall(m∈ℕ) (@sum(j,3,m) 1/((j-1) j))<1/2-10^(-7)", "@forall(m∈ℕ) (@sum(j,3,m) 1/((j-1) j))=1/2-1/m"]);
    // ε–N
    s.truths(&["@forall(r∈(0,∞)) @exists(N∈ℕ) @forall(n∈ℕ∩[N,∞)) abs((@sum(k,1,n) 1/(k (k+1)))-1)<r"], &["@forall(r∈(0,∞)) @exists(N∈ℕ) @forall(n∈ℕ∩[N,∞)) abs((@sum(k,1,n) 1/(k (k+1)))-2)<r"]);
}

#[test]
fn a_statement_follows_its_slider() {
    // 1 − 1/(n+1) < c: c = 0.8 なら n = 4 で初めて外れ、c = 1 なら真
    for (c, want) in [(0.8, "成り立たない（偽）（c = 0.8 のとき）。反例: n = 4"), (1.0, "成り立つ（真）（c = 1 のとき）")] {
        let mut s = sheet(&[], &[]);
        s.sets = s.sets.slider("c", c);
        let row = "@forall(n∈ℕ) @sum(k,1,n) ((1)/(k(k+1)))<c";
        assert!(s.read(row).unwrap().starts_with(want), "{:?}", s.read(row));
        assert_eq!(s.sets.used_sliders(row).unwrap(), ["c"]);
        assert_eq!(s.sets.used_sliders("1<2∧c<2").unwrap(), ["c"]);
    }
}

#[test]
fn a_sum_that_does_not_telescope_stays_open() {
    let s = sheet(&[], &[]);
    // 閉じた形の無い和は、比べる和ではさめるものだけ言い切る（文書 33 の「残りの組 3」）。項の符号が決まらない和は言い切らない
    s.truths(&["@forall(n∈ℕ) (@sum(k,1,n) 1/k^2)<2"], &["@forall(n∈ℕ) (@sum(k,1,n) 1/k^2)<8/5"]);
    assert_eq!(s.answer("@forall(n∈ℕ) (@sum(k,1,n) sin(k)/k^2)<2"), "?");
    // 分母が 0 になる番号のある和
    assert_ne!(s.answer("@forall(n∈ℕ) (@sum(k,1,n) 1/((k-3) (k-4)))<100"), "真");
    assert_ne!(s.answer("@forall(n∈ℕ) (@sum(k,1,n) (k-3)/((k-3) k (k+1)))<1"), "真");
}


// ---------------------------------------------------------------- 3 座標の字の複素数・4 要素の数・5 成分の名前

impl Sheet {
    /// 数の行の値（実部・虚部）
    #[track_caller]
    fn value(&self, row: &str) -> (f64, f64) {
        let v = self.sets.mesh(row).values();
        assert_eq!(v.len(), 7, "{row}: 数 1 つの行でない {v:?}");
        (v[5], v[6])
    }

    #[track_caller]
    fn values(&self, rows: &[(&str, (f64, f64))]) {
        for (row, want) in rows {
            let got = self.value(row);
            assert!((got.0 - want.0).hypot(got.1 - want.1) < 1e-9, "{row}: {got:?}（正しくは {want:?}）");
        }
    }
}

#[test]
fn a_complex_number_can_have_the_name_of_a_coordinate() {
    // |3+4i| = 5、(3+4i)² = −7+24i、z z̄ = 25
    let s = sheet(&[], &["z=3+4i"]);
    s.values(&[("abs(z)", (5.0, 0.0)), ("conj(z)", (3.0, -4.0)), ("z conj(z)", (25.0, 0.0)), ("Re z", (3.0, 0.0)), ("Im (z)", (4.0, 0.0)), ("z^(2)", (-7.0, 24.0)), ("z", (3.0, 4.0)), ("2z+1", (7.0, 8.0))]);
    s.truths(&["abs(z)=5", "z^(2)=-7+24i", "z conj(z)=25", "abs(z)<6"], &["abs(z)=4", "abs(z)=5+10^(-12)", "z=3-4i∧1<2", "abs(z-2)=1"]);
    // 定義の行は、右辺の値の点
    assert!(s.read("z=3+4i").unwrap().contains("複素平面の点"), "{:?}", s.read("z=3+4i"));
    assert_eq!(s.sets.used("abs(z)").unwrap(), ["z"]);
    // 名前・形を変えて
    sheet(&[], &["w=1-2i"]).values(&[("abs(w)^(2)", (5.0, 0.0)), ("w-conj(w)", (0.0, -4.0))]);
    sheet(&[], &["x=2i", "y=1+i"]).values(&[("abs(x)", (2.0, 0.0)), ("x y", (-2.0, 2.0))]);
    sheet(&[], &["z=e^(i pi/3)"]).values(&[("z^(3)", (-1.0, 0.0))]);
    // スライダーで虚部が 0 になっても、読みは変わらない
    for (b, want) in [(4.0, 5.0), (0.0, 3.0)] {
        let mut s = sheet(&[], &["z=3+b i"]);
        s.sets = s.sets.slider("b", b);
        s.values(&[("abs(z)", (want, 0.0))]);
    }
    // 別の座標の字を束縛する集合の中でも（半径 5 の円）
    let circle = sheet(&[], &["z=3+4i"]).sets.half(8.0).shape("⦃w∣(w∈ℂ)∧(abs(w)=abs(z))⦄");
    assert!((circle.solid - 10.0 * std::f64::consts::PI).abs() < 0.2, "{circle:?}");
    // ほかの定義の中でも
    sheet(&[], &["z=3+4i", "f(s)=s z"]).values(&[("f(2)", (6.0, 8.0))]);
    sheet(&[], &["z=3+4i", "f(z)=z^(2)"]).values(&[("f(2)", (4.0, 0.0)), ("f(z)", (-7.0, 24.0))]);
}

#[test]
fn a_coordinate_stays_a_coordinate() {
    let rows = ["z=x^(2)+y^(2)", "x^(2)+y^(2)+z^(2)=4", "abs(z)=x", "⦃z∣(z∈ℂ)∧(abs(z)=5)⦄", "@forall(z∈ℂ) abs(z)>=0", "@sum(z,1,3) z", "y=x"];
    let (plain, named) = (sheet(&[], &[]), sheet(&[], &["z=3+4i"]));
    for row in rows {
        assert_eq!(plain.read(row), named.read(row), "{row}");
    }
    // 値が実数の行・曲面の行は、名前を付けた行ではない
    for def in ["z=3", "z=x^(2)+y^(2)", "z=x+i y", "z=abs(3+4i)", "z=t"] {
        assert_eq!(plain.read("abs(z)"), sheet(&[], &[def]).read("abs(z)"), "{def}");
        assert_eq!(plain.read(def), sheet(&[], &[def]).read(def), "{def}");
    }
}

#[test]
fn the_size_of_a_listed_set_counts_its_elements() {
    let s = sheet(&[], &["A=(⦃1,2,2⦄)", "v=(3,4)"]);
    s.values(&[("abs(A)", (2.0, 0.0)), ("abs(⦃1,2,3⦄)", (3.0, 0.0)), ("abs(⦃1,sqrt(4),2⦄)", (2.0, 0.0)), ("abs(v)", (5.0, 0.0)), ("abs(-3)", (3.0, 0.0))]);
    s.truths(&["abs(⦃1,2,3⦄)=3", "abs(A)=2", "abs(v)=5"], &["abs(⦃1,2,3⦄)=4", "abs(A)=3", "abs(v)=2"]);
}

#[test]
fn the_components_of_w_are_its_numbers() {
    for def in ["w=(3,4)", "w= ⟦3;4⟧"] {
        let s = sheet(&[], &[def]);
        s.values(&[("w_1", (3.0, 0.0)), ("w_2", (4.0, 0.0)), ("w_1+w_2", (7.0, 0.0)), ("w_1^(2)+w_2^(2)", (25.0, 0.0)), ("2w_1w_2", (24.0, 0.0))]);
        s.truths(&["w_1+w_2=7", "w_1w_2=12", "w_1<w_2∧w_2<5"], &["w_1+w_2=8", "w_1=w_2∧1<2"]);
        assert!(s.read("w_3").is_err());
    }
    sheet(&[], &["w=(3,4,5)", "f(s)=s w_3"]).values(&[("w_3", (5.0, 0.0)), ("f(2)", (10.0, 0.0))]);
    // 自分で決めた値があれば、そちら
    let s = sheet(&[], &["w=(3,4)", "w_1=7"]);
    s.values(&[("w_1", (7.0, 0.0)), ("w_1+w_2", (11.0, 0.0)), ("w_1=7", (7.0, 0.0))]);
    // ベクトルの w が無ければ、4 次元目からの座標のまま
    let plain = sheet(&[], &[]);
    for row in ["w_1", "w_2+1", "w_1=7"] {
        assert_eq!(plain.read(row), sheet(&[], &["v=(3,4)"]).read(row));
        assert!(plain.read(row).unwrap_err().contains("次元"));
    }
}

// ---------------------------------------------------------------- 7 厳密値

#[track_caller]
fn latex(defs: &[&str], row: &str) -> String {
    let params = Params::new();
    let mut rows = [row.to_string()];
    let all: Vec<&str> = defs.iter().copied().chain([row]).collect();
    let _d = graph_core::generic::install(&all.join("\n"), &mut rows, &params).unwrap();
    let r = graph_core::exact::evaluate(&rows[0], &params);
    assert!(matches!(r.outcome, Outcome::Found(_)), "{defs:?} ; {row}: {:?}", r.outcome);
    r.latex
}

#[test]
fn the_area_of_a_named_region_is_exact() {
    let area = |d: &str, body: &str| latex(&[d], &format!("@intset((x,y),(x,y)∈D; {{d_A}})({body})"));
    // 半径 2 の円板 4π・三角形 1/2・放物線と直線の間 ∫₋₁² (x+2−x²) dx = 9/2
    assert_eq!(area("D=⦃(x,y)∣x^(2)+y^(2)<=4⦄", "1"), "4\\pi");
    assert_eq!(area("D=⦃(x,y)∣x^(2)+y^(2)<9⦄", "1"), "9\\pi");
    assert_eq!(area("D=⦃(x,y)∣(x>=0, y>=0, x+y<=1)⦄", "1"), "\\frac{1}{2}");
    assert_eq!(area("D=⦃(x,y)∣x^(2)<=y<=x+2⦄", "1"), "\\frac{9}{2}");
    assert_eq!(area("D=⦃(a,b)∣a^(2)<=b<=1⦄", "1"), "\\frac{4}{3}");
    // 中身のある積分・直積・共通部分
    assert_eq!(area("D=⦃(x,y)∣x^(2)+y^(2)<=4⦄", "x^(2)"), "4\\pi");
    assert_eq!(area("D=[0,1]×[0,3]", "x y"), "\\frac{9}{4}");
    assert_eq!(latex(&["D=⦃(x,y)∣x^(2)+y^(2)<=4⦄", "E=⦃(x,y)∣y>=0⦄"], "@intset((x,y),(x,y)∈D∩E; {d_A})(1)"), "2\\pi");
    // 定義の行も
    assert_eq!(latex(&["D=⦃(x,y)∣x^(2)+y^(2)<=4⦄"], "S= @intset((x,y),(x,y)∈D; {d_A})(1)"), "4\\pi");
}

#[test]
fn a_definition_row_has_the_exact_value_of_its_right_side() {
    // 三角形 (0,0)・(4,0)・(1,3): 垂心は x = 1 と、(0,0) から QR に下ろした y = x の交点 (1,1)。重心 (5/3, 1)
    let points = ["P=(0,0)", "Q=(4,0)", "R=(1,3)"];
    assert_eq!(latex(&points, "H= @orthocenter (P,Q,R)"), "\\left(1,1\\right)");
    assert_eq!(latex(&points, "G=((P+Q+R)/(3))"), "\\left(\\frac{5}{3},1\\right)");
    assert_eq!(latex(&["v=(1,2)"], "n=((v)/(abs(v)))"), latex(&["v=(1,2)"], "((v)/(abs(v)))"));
    // A = (1 2; 3 4; 5 6) の (AᵀA)⁻¹Aᵀ = 1/24 (−32 −8 16; 26 8 −10)
    let a = ["A= ⟦1,2;3,4;5,6⟧"];
    let want = "\\begin{pmatrix}-\\frac{4}{3} & -\\frac{1}{3} & \\frac{2}{3}\\\\\\frac{13}{12} & \\frac{1}{3} & -\\frac{5}{12}\\end{pmatrix}";
    for row in ["(A^(T)A)^(-1)A^(T)", "{pinv} (A)", "B=(A^(T)A)^(-1)A^(T)", "B= {pinv} (A)"] {
        assert_eq!(latex(&a, row), want, "{row}");
    }
    // 名前の付いた成分・複素数
    assert_eq!(latex(&["w=(3,4)"], "w_1+w_2"), "7");
    assert_eq!(latex(&["z=3+4i"], "abs(z)"), "5");
}
