//! 同じ真偽の、もっと簡単な文に直してから決める ∀・∃ の文（真と偽を対で）
#[path = "common/view.rs"]
mod view;
use view::Sheet;

fn kind(rows: &[&str]) -> String {
    let l = Sheet::new(rows).set("line", true).read(rows.len() - 1).unwrap_or_else(|e| panic!("{rows:?}: {e}"));
    l.kind.clone()
}

#[track_caller]
fn judged(truth: bool, rows: &[&str]) {
    let k = kind(rows);
    assert!(k.starts_with(if truth { "成り立つ（真）" } else { "成り立たない（偽）" }), "{rows:?}\n  {k}");
}

/// $2^x$・$4^x$ は、正の 1 文字 $u=2^x$ の多項式に
#[test]
fn powers_as_one_positive_letter() {
    judged(true, &["@forall(x) 4^(x)-2^(x+1)+1>=0"]);
    judged(false, &["@forall(x) 4^(x)-2^(x+1)+1>0"]);
    judged(true, &["@forall(x) (2^(x)>8⇔x>3)"]);
    judged(false, &["@forall(x) (2^(x)>8⇔x>2)"]);
    // 底が 1 より小さいと、大小が逆
    judged(true, &["@forall(x) ((1/2)^(x)>8⇔x<-3)"]);
    judged(false, &["@forall(x) ((1/2)^(x)>8⇔x>-3)"]);
    judged(true, &["@forall(t) (e^(2t)-3e^(t)+2=0⇔t=0∨t=ln(2))"]);
    judged(false, &["@forall(t) (e^(2t)-3e^(t)+2=0⇔t=0∨t=ln(3))"]);
    judged(false, &["@exists(x) 9^(x)-3^(x)+1=0"]);
}

/// 比だけで決まる整数の文（√2 が無理数であることの書き方）
#[test]
fn homogeneous_integer_statements() {
    judged(true, &["@forall(p∈ℕ) @forall(q∈ℕ) p^(2)≠2q^(2)"]);
    judged(false, &["@forall(p∈ℕ) @forall(q∈ℕ) p^(2)≠4q^(2)"]);
    judged(true, &["¬(@exists(p∈ℤ) @exists(q∈ℤ) (q≠0∧(p)/(q)=sqrt(2)))"]);
    judged(true, &["¬(@exists(a∈ℕ) @exists(b∈ℕ) (gcd(a,b)=1∧a^(2)=3b^(2)))"]);
    judged(true, &["@exists(a∈ℕ) @exists(b∈ℕ) (gcd(a,b)=1∧a^(2)=9b^(2))"]);
    judged(true, &["@forall(p∈ℤ) @forall(q∈ℤ) (p^(2)=2q^(2)⇒p=0∧q=0)"]);
    judged(false, &["@forall(p∈ℤ) @forall(q∈ℤ) (p^(2)=4q^(2)⇒p=0∧q=0)"]);
    judged(true, &["@forall(p∈ℤ) @forall(q∈ℕ) p^(3)≠2q^(3)"]);
    judged(false, &["@forall(p∈ℤ) @forall(q∈ℕ) p^(3)≠-8q^(3)"]);
}

/// 0 以上の数の分数乗。どの点でも値のある式だけの等式は、恒等式の計算で
#[test]
fn fractional_powers_of_absolute_values() {
    judged(true, &["@forall(x) (abs(x)^(3))^(2/3)=x^(2)"]);
    judged(false, &["@forall(x) (abs(x)^(3))^(1/3)=x"]);
    judged(true, &["@forall(t) (abs(cos(t)^(3)))^(2/3)+(abs(sin(t)^(3)))^(2/3)=1"]);
    judged(false, &["@forall(t) (abs(cos(t)^(3)))^(2/3)+(abs(sin(t)^(3)))^(2/3)=2"]);
}

/// max・min は、どちらが大きいかで分ける
#[test]
fn maxima_are_split_into_cases() {
    judged(true, &["@forall(x) max(0,x)<=ln(1+e^(x))"]);
    judged(false, &["@forall(x) max(0,x)<=ln(1+e^(x))-1/2"]);
    judged(true, &["@forall(x) @forall(y) min(x,y)<=(x+y)/2"]);
    judged(false, &["@forall(x) @forall(y) max(x,y)<=(x+y)/2"]);
}

/// 導関数と対数の差のくり返しが、元の式に戻って終わらなくなっていた
#[test]
fn slopes_that_return_to_the_same_expression_end() {
    judged(true, &["@forall(x∈[0,∞)) ln(1+e^(x))<=x+ln(2)"]);
    judged(false, &["@forall(x∈[0,∞)) ln(1+e^(x))<=x+1/2"]);
}

/// ∀ の中で引数を略した微分
#[test]
fn omitted_arguments_inside_a_statement() {
    let field = "E(x,y,z)=(((x,y,z))/((x^(2)+y^(2)+z^(2))^(3/2)))";
    judged(true, &[field, "@forall((x,y,z)∈[-∞,∞]×[-∞,∞]×[-∞,∞]∖⦃(0,0,0)⦄) @div E=0"]);
    judged(false, &[field, "@forall((x,y,z)∈[-∞,∞]×[-∞,∞]×[-∞,∞]∖⦃(0,0,0)⦄) @div E=1"]);
    judged(true, &["g(x)=sin(x)", "@forall(x) g''+g=0"]);
    judged(false, &["g(x)=sin(x)", "@forall(x) g''-g=0"]);
    judged(true, &["u(t,x)=sin(x-2t)", "@forall(t) @forall(x) u_(tt)=4u_(xx)"]);
    judged(false, &["u(t,x)=sin(x-2t)", "@forall(t) @forall(x) u_(tt)=u_(xx)"]);
    judged(true, &["h(x,y)=x^(2)+y^(2)", "@forall(x) @forall(y) @lap h=4"]);
    judged(false, &["h(x,y)=x^(2)+y^(2)", "@forall(x) @forall(y) @lap h=5"]);
}

/// 倍精度に収まらない桁の数は、同じ数と見ない
#[test]
fn digits_beyond_f64_stay_different() {
    for row in ["@forall(x) max(x,0)*0+1.00000000000000001=1", "@forall(x) (2^(x)>1.00000000000000001⇔x>0)", "@forall(x) x*0+1.00000000000000001=1", "@forall(p∈ℕ) @forall(q∈ℕ) (p=1.00000000000000001q⇔p=q)"] {
        assert!(!kind(&[row]).starts_with("成り立つ（真）"), "{row}");
    }
}

/// 数値で求めた根を、π/6 と厳密に比べない。周期のある関数の最大は 1 周期で
#[test]
fn numeric_roots_and_periodic_extrema() {
    judged(true, &["⦃x∣x∈[0,2π)∧sin(2x)=cos(x)⦄=⦃π/6,π/2,5π/6,3π/2⦄"]);
    judged(false, &["⦃x∣x∈[0,2π)∧sin(2x)=cos(x)⦄=⦃π/6,π/2,5π/6⦄"]);
    judged(true, &["⦃x∣x∈[0,2π)∧2sin(x)^(2)-3sin(x)+1=0⦄=⦃π/6,π/2,5π/6⦄"]);
    judged(true, &["@max(x∈ℝ) (sin(x)+cos(x))=sqrt(2)"]);
    judged(false, &["@max(x∈ℝ) (sin(x)+cos(x))=2"]);
}

/// $N(t)=N_0e^{-\lambda t}$ の $N_0$ は、N の成分ではなく別の数。文字だけの「ならば」は、どの値でもの主張
#[test]
fn initial_values_and_letters() {
    let decay = "N(t)=N_0e^(-{lambda} t)";
    judged(true, &[decay, "@forall({lambda}∈(0,∞)) @forall(N_0∈(0,∞)) N((ln(2))/({lambda}))=N_0/2"]);
    judged(false, &[decay, "@forall({lambda}∈(0,∞)) @forall(N_0∈(0,∞)) N(1/({lambda}))=N_0/2"]);
    judged(true, &["v=(3,4)", "v_1+v_2=7"]);
    judged(true, &["{alpha}+{beta}=3∧{alpha}{beta}=2⇒{alpha}^(2)+{beta}^(2)=5"]);
    judged(false, &["{alpha}+{beta}=3∧{alpha}{beta}=2⇒{alpha}^(2)+{beta}^(2)=9"]);
}

/// 対数だけの文は $u=\ln x$ の文に
#[test]
fn logarithms_as_one_letter() {
    judged(true, &["@forall(x∈(0,∞)) (ln(x)>1⇔x>e)"]);
    judged(false, &["@forall(x∈(0,∞)) (ln(x)>1⇔x>2)"]);
    judged(true, &["@forall(x∈(0,∞)) (ln(x)^(2)-3ln(x)+2=0⇔x=e∨x=e^(2))"]);
    judged(false, &["@forall(x∈(0,∞)) (ln(x)^(2)-3ln(x)+2=0⇔x=1∨x=2)"]);
    judged(true, &["@forall(x∈(0,∞)) (@logbase(2) x+@logbase(4) x=3⇔x=4)"]);
    judged(false, &["@forall(x∈(0,∞)) (@logbase(2) x+@logbase(4) x=3⇔x=8)"]);
    // 底が 1 より小さいと、大小が逆
    judged(true, &["@forall(x∈(0,∞)) (@logbase(1/2) x>3⇔x<1/8)"]);
    judged(false, &["@forall(x∈(0,∞)) (@logbase(1/2) x>3⇔x>1/8)"]);
}

/// 書いた解のほかに解が無いこと（ロルの定理）。重解と、書き漏らした解
#[test]
fn no_other_solutions() {
    judged(true, &["@forall(x∈(0,∞)) (2ln(x)=ln(x+2)⇔x=2)"]);
    judged(false, &["@forall(x∈(0,∞)) (2ln(x)=ln(x+2)⇔x=3)"]);
    judged(true, &["@forall(x) (e^(x)=1+x⇔x=0)"]);
    judged(true, &["@forall(x) (x e^(x)=e⇔x=1)"]);
    judged(true, &["@forall(x) (e^(x)=1+(e-1)x⇔x=0∨x=1)"]);
    for row in ["@forall(x) (e^(x)=1+(e-1)x⇔x=0)", "@forall(x) (e^(x)=1+2x⇔x=0)"] {
        assert!(!kind(&[row]).starts_with("成り立つ（真）"), "{row}");
    }
}

/// $a\sin\theta+b\cos\theta+d$ の最大・最小は $d\pm\sqrt{a^2+b^2}$
#[test]
fn one_wave_extrema() {
    judged(true, &["@max(x∈ℝ) (3sin(x)+4cos(x))=5"]);
    judged(false, &["@max(x∈ℝ) (3sin(x)+4cos(x))=7"]);
    judged(true, &["@min(x∈ℝ) (3sin(2x)+4cos(2x)+1)=-4"]);
    judged(false, &["@min(x∈ℝ) (3sin(2x)+4cos(2x)+1)=-5"]);
    // 角の違う波は、この公式では言わない
    judged(false, &["@max(x∈ℝ) (3sin(x)+4cos(2x))=5"]);
}

/// $n\mid6$ の $n$ に 0 は入らない（0 で割る余りは、値が無い）
#[test]
fn zero_divides_only_zero() {
    judged(true, &["⦃n∣n∈ℤ∧n∣6⦄=⦃-6,-3,-2,-1,1,2,3,6⦄"]);
    judged(false, &["⦃n∣n∈ℤ∧n∣6⦄=⦃0,-6,-3,-2,-1,1,2,3,6⦄"]);
    judged(false, &["⦃n∣n∈ℤ∧n∣6⦄=⦃-6,-3,-2,-1,1,2,3⦄"]);
    judged(true, &["⦃n∣n∈ℤ∧n∣12∧n∣18⦄=⦃-6,-3,-2,-1,1,2,3,6⦄"]);
}

/// 収束しないことの、定義の文 $\neg\exists L\,\forall\varepsilon\,\exists N\,\forall n\ge N$
#[test]
fn not_convergent_by_definition() {
    let tail = "@forall({varepsilon}∈(0,∞)) @exists(N∈ℕ) @forall(n∈ℤ∩[N,∞)) abs(a_(n)-L)<{varepsilon}";
    for (seq, truth) in [("a_(n)=(-1)^(n)", true), ("a_(n)=1/n", false), ("a_(n)=n^(2)", true)] {
        judged(truth, &[seq, &format!("¬(@exists(L∈ℝ) {tail})")]);
        judged(!truth, &[seq, &format!("@exists(L∈ℝ) {tail}")]);
    }
    judged(true, &["a_(n)=(-1)^(n)", "@forall(L∈ℝ) @exists({varepsilon}∈(0,∞)) @forall(N∈ℕ) @exists(n∈ℤ∩[N,∞)) abs(a_(n)-L)>={varepsilon}"]);
}

/// 逆関数の別の書き方: 括弧つき・名前を付ける・合成の逆
#[test]
fn ways_to_write_an_inverse() {
    judged(true, &["f(x)=x^(3)", "@forall(x) (f^(-1))(f(x))=x"]);
    judged(false, &["f(x)=x^(3)", "@forall(x) (f^(-1))(f(x))=2x"]);
    judged(true, &["f(x)=x^(3)", "g=f^(-1)", "g(8)=2"]);
    judged(false, &["f(x)=x^(3)", "g=f^(-1)", "g(8)=3"]);
    let maps = ["f(x)=2x+1", "g(x)=x+3"];
    judged(true, &[maps[0], maps[1], "@forall(x) (g∘f)^(-1)(x)=f^(-1)(g^(-1)(x))"]);
    judged(false, &[maps[0], maps[1], "@forall(x) (g∘f)^(-1)(x)=g^(-1)(f^(-1)(x))"]);
}

/// 二項分布の期待値・分散と、微分した二項定理（∀ の有無のどちらでも。$x=-1$ でも両辺は続いている）
#[test]
fn moments_of_the_binomial_theorem() {
    let mean = "@sum(k,0,n) k nCr(n,k) p^(k)(1-p)^(n-k)";
    let slope = "@sum(k,0,n) k nCr(n,k) x^(k)";
    judged(true, &[&format!("{mean}=n p")]);
    judged(false, &[&format!("{mean}=n(1-p)")]);
    judged(false, &[&format!("{mean}=n p+0^(n)")]);
    judged(true, &[&format!("@forall(n∈ℕ) @forall(x) {slope}=n x (1+x)^(n-1)")]);
    judged(false, &[&format!("@forall(n∈ℕ) @forall(x) {slope}=n (1+x)^(n-1)")]);
    // n = −1 では、和は 0 で右辺は 0 でない
    judged(false, &[&format!("@forall(n∈ℤ) @forall(x) {slope}=n x (1+x)^(n-1)")]);
}

/// 関数どうしの計算 $(f+g)(x)$ は、点ごとの値
#[test]
fn operations_between_functions() {
    let maps = ["f(x)=x+1", "g(x)=x-1"];
    for (truth, row) in [
        (true, "@forall(x) (f+g)(x)=2x"),
        (false, "@forall(x) (f+g)(x)=2x*x"),
        (true, "@forall(t) (f*g)(t)=t^(2)-1"),
        (false, "@forall(t) (f*g)(t)=t^(2)+1"),
        (true, "@forall(x) (2f-g)(x)=x+3"),
        (true, "@forall(x∈ℝ∖⦃1⦄) ((f)/(g))(x)=(f(x))/(g(x))"),
        (false, "@forall(x∈ℝ∖⦃1⦄) ((f)/(g))(x)=(g(x))/(f(x))"),
    ] {
        judged(truth, &[maps[0], maps[1], row]);
    }
}

/// $\cot$・$\sec$・$\csc$ は $\cos$ と $\sin$ の比
#[test]
fn reciprocal_trigonometric_functions() {
    judged(true, &["@forall(t∈(0,π)) cot(t)=(cos(t))/(sin(t))"]);
    judged(false, &["@forall(t∈(0,π)) cot(t)=(sin(t))/(cos(t))"]);
    judged(true, &["@forall(t∈(0,π)) (cos(t))/(-sin(t))=-cot(t)"]);
    judged(true, &["@forall(t∈(-π/2,π/2)) sec(t)^(2)=1+tan(t)^(2)"]);
    judged(false, &["@forall(t∈(-π/2,π/2)) sec(t)^(2)=tan(t)^(2)"]);
    judged(true, &["@forall(t∈(0,π)) csc(t)^(2)=1+cot(t)^(2)"]);
}

/// 臨界点が無理数の最大・最小と、狭い不等号のちょうど等しくなる点
#[test]
fn extrema_at_irrational_points() {
    judged(true, &["@max(x∈(0,∞)) ln(x)/x^(2)=1/(2e)"]);
    judged(false, &["@max(x∈(0,∞)) ln(x)/x^(2)=1/e"]);
    judged(true, &["@min(x∈(0,∞)) x^(x)=e^(-1/e)"]);
    judged(false, &["@min(x∈(0,∞)) x^(x)=1/e"]);
    judged(true, &["@max(x∈(0,∞)) x^(1/x)=e^(1/e)"]);
    judged(true, &["@forall(x) x e^(-x^(2))<=1/sqrt(2e)"]);
    judged(false, &["@forall(x) x e^(-x^(2))<1/sqrt(2e)"]);
}

/// 決めた関数で書いたアステロイドの関係
#[test]
fn astroid_through_its_components() {
    let curve = ["x(t)=cos(t)^(3)", "y(t)=sin(t)^(3)"];
    judged(true, &[curve[0], curve[1], "@forall(t) abs(x(t))^(2/3)+abs(y(t))^(2/3)=1"]);
    judged(false, &[curve[0], curve[1], "@forall(t) abs(x(t))+abs(y(t))=1"]);
}
