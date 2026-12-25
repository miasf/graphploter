//! 行の説明の文（文書 33 の TI13）のテスト。答えは手計算。
//! 式は計算エンジンの文。新しく打った行（⚙ の `line=true`）と、保存した行の両方で見る
#[path = "common/sets.rs"]
mod sets;

use sets::Sets;

fn saved() -> Sets {
    Sets::new()
}

/// 新しく打った行
fn typed() -> Sets {
    Sets::new().set("line=true")
}

/// 新しく打った行と保存した行の、種類の文の頭
#[track_caller]
fn starts(row: &str, want: &str) {
    for s in [typed(), saved()] {
        let k = s.read(row).unwrap_or_else(|e| panic!("{row} が誤り: {e}"));
        assert!(k.starts_with(want), "{row}: {k}");
    }
}

#[track_caller]
fn says(s: &Sets, row: &str, want: &str) {
    let k = s.read(row).unwrap_or_else(|e| panic!("{row} が誤り: {e}"));
    assert!(k.contains(want), "{row}: {k}");
}

/// 右下の厳密値（無ければ空）
fn exact(defs: &[&str], row: &str) -> String {
    graph_core::exact_eval(row, &defs.join("\n"), "", &[], "", 0.0).latex()
}

// ---------------------------------------------------------------------------
// 要素の数
// ---------------------------------------------------------------------------

#[test]
fn finite_sets_of_numbers_are_counted() {
    // 固有値 1・3（det(A − lI) = (2 − l)² − 1）
    for s in [typed(), saved()] {
        let s = s.def("A=⟦2,1;1,2⟧").def("I=⟦1,0;0,1⟧");
        says(&s, "⦃l∣(l∈ℝ)∧(@det (A-lI)=0)⦄", "有限集合（2 個: 1, 3）");
    }
    starts("⦃x∣x^2=0⦄", "有限集合（1 個: 0）");
    starts("⦃x∣x^3-x=0⦄", "有限集合（3 個: −1, 0, 1）");
    starts("⦃x∣x^4-5x^2+4=0⦄", "有限集合（4 個: −2, −1, 1, 2）");
    starts("⦃x∣abs(x-1)=2⦄", "有限集合（2 個: −1, 3）");
    // 表示範囲（±5）の外の要素も数える
    starts("⦃x∣x^2=100⦄", "有限集合（2 個: −10, 10）");
    // 不等式でも 1 点だけのことがある（保存した行は、開閉・長さを調べないので今までどおり）
    says(&typed(), "⦃x∣x^2<=0⦄", "有限集合（1 個: 0）");
    starts("⦃x∣x^2=-1⦄", "空集合");
}

#[test]
fn elements_are_written_exactly_or_marked_as_decimals() {
    starts("⦃x∣x^2=2⦄", "有限集合（2 個: −√2, √2）");
    starts("⦃x∣9x^2=1⦄", "有限集合（2 個: −1/3, 1/3）");
    // cos x = x の解 0.7390851… は、小数でしか分からない
    starts("⦃x∣cos(x)=x⦄", "有限集合（1 個: ≈ 0.7391）");
}

#[test]
fn whole_numbers_and_divisors_are_counted() {
    starts("⦃n∣(n∈ℕ)∧(n^2<20)⦄", "有限集合（4 個: 1, 2, 3, 4）");
    starts("⦃d∣(d∈ℕ)∧(d∣12)⦄", "有限集合（6 個: 1, 2, 3, 4, 6, 12）");
    starts("⦃d∣(d∈ℕ)∧(@exists(k∈ℕ) 12=dk)⦄", "有限集合（6 個: 1, 2, 3, 4, 6, 12）");
    starts("⦃d∣(d∈ℕ)∧(@exists(k∈ℤ) 7=dk)⦄", "有限集合（2 個: 1, 7）");
    // 1000 = 2³·5³ の約数は 16 個。絵も全部を描き（前は k ≤ 102 の分だけで、1・2・4・5・8 が無かった）、途中までという注は出さない
    let far = Sets::new().half(1100.0);
    let row = "⦃d∣(d∈ℕ)∧(@exists(k∈ℕ) 1000=dk)⦄";
    let g = far.shape(row);
    assert_eq!(g.xs(), [1.0, 2.0, 4.0, 5.0, 8.0, 10.0, 20.0, 25.0, 40.0, 50.0, 100.0, 125.0, 200.0, 250.0, 500.0, 1000.0]);
    assert!(g.kind.contains("16 個") && !g.kind.contains("入っていない"), "{}", g.kind);
    // 整数の約数は、負のものも（文書 26 の D8 を 2026-12-24 に改めた）
    starts("⦃d∣(d∈ℤ)∧(d∣7)⦄", "有限集合（4 個: −7, −1, 1, 7）");
    // ほかの条件も一緒に調べる: 12 の約数のうち 5 より小さいもの
    starts("⦃d∣(d∈ℕ)∧(d∣12)∧(d<5)⦄", "有限集合（4 個: 1, 2, 3, 4）");
    // 1 から 30 までの 30 個のうち、初めの 8 個を並べる
    starts("⦃n∣(n∈ℕ)∧(n<=30)⦄", "有限集合（30 個: 1, 2, 3, 4, 5, 6, 7, 8, …）");
    // スライダーの N の約数（28 の約数は 6 個、7 は 2 個）
    for (n, want) in [(28.0, "6 個: 1, 2, 4, 7, 14, 28"), (7.0, "2 個: 1, 7")] {
        says(&typed().slider("N", n), "⦃d∣(d∈ℕ)∧(d∣N)⦄", want);
    }
}

#[test]
fn rational_solutions_are_counted() {
    starts("⦃x∣(x∈ℚ)∧(x^2=4)⦄", "有限集合（2 個: −2, 2）");
    // √2 は有理数でない
    starts("⦃x∣(x∈ℚ)∧(x^2=2)⦄", "空集合");
}

#[test]
fn points_of_the_plane_are_counted() {
    starts("⦃(x,y)∣x^2+y^2=0⦄", "有限集合（1 個: (0, 0)）");
    starts("⦃(x,y)∣x^2+y^2=1, y=x⦄", "有限集合（2 個: (−√2/2, −√2/2), (√2/2, √2/2)）");
    // 曲線は有限集合でない
    let k = typed().read("⦃(x,y)∣x^2+y^2=1⦄").unwrap();
    assert!(!k.contains("有限集合"), "{k}");
}

#[test]
fn sets_not_known_to_be_finite_stay_as_they_were() {
    for s in [typed(), saved()] {
        // 解の式が分かる（文書 33 の「残りの組 3」）
        let k = s.read("⦃x∣sin(x)=0⦄").unwrap();
        assert!(k.starts_with("限りなく続く集合（x = πn"), "{k}");
    }
    for row in ["⦃((1)/(n))∣n∈ℕ⦄", "⦃x∣x^2<=4⦄", "⦃n^2∣n∈ℕ⦄", "⦃(cos(t),sin(t))∣0<=t<=2pi⦄"] {
        for s in [typed(), saved()] {
            let k = s.read(row).unwrap();
            assert!(k.contains("像集合") && !k.contains("有限集合") && !k.contains("空集合"), "{row}: {k}");
        }
    }
}

#[test]
fn the_same_point_is_counted_once() {
    // k = 0, …, 8 の 9 個の番号でも、4 等分の点は 4 個（(cos 2π, sin 2π) は丸めで (1, −2·10⁻¹⁶) になる）
    let ring = "⦃(cos(2pi k/4),sin(2pi k/4))∣(k∈ℤ)∧(0<=k<=8)⦄";
    starts(ring, "有限集合（4 個: (−1, 0), (0, −1), (0, 1), (1, 0)）");
    says(&typed(), &format!("abs({ring})=4"), "成り立つ（真）");
    // 近くても違う点は、別の点
    starts("⦃x∣(x=0)∨(x=10^(-10))⦄", "有限集合（2 個");
}

#[test]
fn an_element_named_i_is_not_the_imaginary_unit() {
    // i² − i（0 < i < 3）は [−1/4, 6) を動く（前は「長さ 0」・「空集合」）。長さ 6 + 1/4
    let k = typed().read("⦃i^2-i∣i∈(0,3)⦄").unwrap();
    assert!(!k.contains("空集合") && !k.contains("長さ 0"), "{k}");
    // 0 で割り切れる整数は 0 だけだが、計算では値が無い。空集合とは言わない
    let k = typed().read("⦃n∣(n∈ℤ)∧(0∣n)⦄").unwrap();
    assert!(!k.contains("空集合"), "{k}");
}

#[test]
fn the_number_of_branches_is_not_written() {
    // |x| > 1 は条件の枝 2 つで描くが、集合は 1 つ
    for row in ["⦃x∣x^2>1⦄", "⦃x∣(x<0)∨(x>1)⦄"] {
        let k = saved().read(row).unwrap();
        assert!(!k.contains('×'), "{row}: {k}");
    }
}

#[test]
fn definition_rows_say_the_same() {
    says(&typed(), "S=⦃d∣(d∈ℕ)∧(d∣12)⦄", "S の定義（有限集合（6 個: 1, 2, 3, 4, 6, 12））");
    says(&typed().def("S=⦃x∣x^2=9⦄"), "S", "有限集合（2 個: −3, 3）");
}

// ---------------------------------------------------------------------------
// 要素の数の等式
// ---------------------------------------------------------------------------

#[test]
fn numbers_of_elements_are_compared() {
    let truth = |s: &Sets, row: &str, want: bool| says(s, row, if want { "成り立つ（真）" } else { "成り立たない（偽）" });
    for s in [typed(), saved()] {
        truth(&s, "abs(⦃1,2,3⦄)=3", true);
        truth(&s, "abs(⦃1,2,3⦄)=4", false);
        truth(&s, "3=abs(⦃1,2,3⦄)", true);
        // 同じ要素は 1 つ
        truth(&s, "abs(⦃1,1,2⦄)=2", true);
        truth(&s, "{count}(⦃1,2,3⦄)=3", true);
        truth(&s, "abs(∅)=0", true);
        truth(&s, "abs(⦃x∣x^2=2⦄)=2", true);
        truth(&s, "abs(⦃1,2⦄∪⦃2,3⦄)=3", true);
        truth(&s, "abs(⦃d∣(d∈ℕ)∧(d∣12)⦄)=6", true);
        // |A ∪ B| = 4 = 2 + 3 − 1
        let s = s.def("A=(⦃1,2⦄)").def("B=(⦃2,3,4⦄)");
        truth(&s, "abs(A∪B)=abs(A)+abs(B)-abs(A∩B)", true);
        truth(&s, "abs(A∪B)=abs(A)+abs(B)", false);
        truth(&s.clone().def("S=⦃d∣(d∈ℕ)∧(d∣12)⦄"), "abs(S)=6", true);
    }
}

#[test]
fn sets_not_known_to_be_finite_are_not_compared() {
    for row in ["abs(ℕ)=3", "abs([0,1])=1", "abs(⦃x∣0<x<1⦄)=1"] {
        let e = typed().error(row);
        assert!(e.contains("有限集合と分からない"), "{row}: {e}");
    }
    // 座標で動く集合の個数はグラフ
    assert!(typed().read("y={count}(⦃t∣(t∈⦃1,2,5⦄)∧(t>x)⦄)").is_ok());
    // ふつうの絶対値の等式は今までどおり
    assert!(typed().read("abs(x)=3").is_ok());
    says(&typed(), "abs(-3)=3", "成り立つ（真）");
}

// ---------------------------------------------------------------------------
// 導関数の式
// ---------------------------------------------------------------------------

#[test]
fn derivatives_are_written_out() {
    // d/dx |x| = x/|x|、d/dx x^x = x^x (ln x + 1)
    for row in ["@diff(x) abs(x)", "abs(x)'", "y=abs(x)'"] {
        assert_eq!(exact(&[], row), r"\frac{x}{\left|x\right|}", "{row}");
    }
    for row in ["@diff(x) x^(x)", "(x^(x))'", "y=(x^x)'"] {
        assert_eq!(exact(&[], row), r"x^{x}\left(\ln x+1\right)", "{row}");
    }
    assert_eq!(exact(&["f(x)=x^x"], "f'(x)"), r"x^{x}\left(\ln x+1\right)");
    // 2 階: (x³)″ = 6x
    assert_eq!(exact(&[], "(x^3)''"), "6x");
    // 描く値も同じ: |x|′ は x > 0 で 1、x < 0 で −1
    says(&typed(), "abs(-2)+0=2", "成り立つ（真）");
    assert!(typed().read("y=abs(x)'").is_ok());
}

#[test]
fn primes_are_not_read_where_the_variable_is_unclear() {
    // y は x の関数かもしれない（(y²)′ = 2yy′）ので、2y とは読まない
    for row in ["(y^2)'=x", "(x y)'=1"] {
        assert!(typed().read(row).is_err(), "{row}");
    }
}

// ---------------------------------------------------------------------------
// 図形の命令
// ---------------------------------------------------------------------------

#[test]
fn geometry_commands_have_exact_values() {
    let at = |op: &str| exact(&[], &format!("@{op}((0,0),(4,0),(1,3))"));
    // 重心 (5/3, 1)、外心 (2, 1)（(2,1) から 3 点への距離は √5）、垂心 = 3G − 2O = (1, 1)
    assert_eq!(at("centroid"), r"\left(\frac{5}{3},1\right)");
    assert_eq!(at("circumcenter"), r"\left(2,1\right)");
    assert_eq!(at("orthocenter"), r"\left(1,1\right)");
    assert_eq!(exact(&[], "@dist((0,0),(1,3))"), r"\sqrt{10}");
    assert_eq!(exact(&[], "@mid((0,0),(1,3))"), r"\left(\frac{1}{2},\frac{3}{2}\right)");
    // 原点から直線 x + y/2 = 1 に下ろした足 (4/5, 2/5)、対称点は 2 倍
    assert_eq!(exact(&[], "@foot((0,0),(1,0),(0,2))"), r"\left(\frac{4}{5},\frac{2}{5}\right)");
    assert_eq!(exact(&[], "@reflect((0,0),(1,0),(0,2))"), r"\left(\frac{8}{5},\frac{4}{5}\right)");
    assert_eq!(exact(&[], "@rotate((1,0),(0,0),pi/3)"), r"\left(\frac{1}{2},\frac{\sqrt{3}}{2}\right)");
    // 命令と定義の行が同じ分数
    let abc = ["A=(0,0)", "B=(1,0)", "C=(0,1)"];
    assert_eq!(exact(&abc, "@centroid(A,B,C)"), exact(&abc, "(A+B+C)/3"));
    assert_eq!(exact(&abc, "@centroid(A,B,C)"), r"\left(\frac{1}{3},\frac{1}{3}\right)");
}

// ---------------------------------------------------------------------------
// 上限・下限の正確な値
// ---------------------------------------------------------------------------

#[test]
fn bounds_are_written_exactly() {
    let s = typed();
    says(&s, "@supof(⦃x∣x^2<2⦄)", "sup S = √2 ≈ 1.414214 · max S は無い");
    says(&s, "@infof(⦃x∣x^2<2⦄)", "inf S = −√2 ≈ −1.414214");
    says(&s, "@supof(⦃x∣x^2<=1/9⦄)", "sup S = 1/3 ≈ 0.333333 · max S = 1/3 ≈ 0.333333");
    // 黄金比（x² = x + 1 の大きいほうの解）
    says(&s, "@supof(⦃x∣x^2<=x+1⦄)", "= (1+√5)/2 ≈ 1.618034");
    says(&s.clone().def("B=⦃x∣x^2<8⦄"), "@supof(B)", "sup B = 2√2 ≈ 2.828427");
    // コーシー・シュワルツ: x + y ≤ √2·√(x² + y²)
    says(&s, "@supof(⦃x+y∣x^2+y^2<=1⦄)", "sup S = √2 ≈ 1.414214");
    says(&s, "@supof(⦃x+y∣x^2+y^2<=4⦄)", "sup S = 2√2 ≈ 2.828427");
    // きりのよい数は今までどおり
    says(&s, "@supof(⦃((n)/(n+1))∣n∈ℕ⦄)", "sup S = 1 · max S は無い");
    assert_eq!(exact(&[], "@supof(⦃x∣x^2<2⦄)"), r"\sqrt{2}");
    assert_eq!(exact(&["B=⦃x∣x^2<8⦄"], "@supof(B)"), r"2\sqrt{2}");
    assert_eq!(exact(&[], "@supof(⦃x∣x^2<2⦄)+1"), r"1+\sqrt{2}");
    assert_eq!(exact(&[], "@supof(⦃x+y∣x^2+y^2<=1⦄)"), r"\sqrt{2}");
    assert_eq!(exact(&[], "@supof(⦃2,5,3⦄)"), "5");
}

#[test]
fn bounds_known_only_as_decimals_are_marked() {
    // x⁵ = x + 1 の実数解 1.1673… は、根号で書けない
    let s = typed();
    says(&s, "@supof(⦃x∣x^5<=x+1⦄)", "sup S ≈ 1.167304");
    assert_eq!(exact(&[], "@supof(⦃x∣x^5<=x+1⦄)"), "");
}

#[test]
fn attained_bounds_are_the_maximum() {
    // ∛2 は x³ ≤ 2 に入り、x³ < 2 に入らない（前は、丸めた ∛2 を調べて、どちらも「無い」）
    let s = typed();
    says(&s, "@supof(⦃x∣x^3<=2⦄)", "max S = ");
    says(&s, "@supof(⦃x∣x^3<2⦄)", "max S は無い");
    says(&s, "@supof(⦃x∣x^5<=x+1⦄)", "max S ≈ 1.167304");
}
