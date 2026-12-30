//! 数値では合っているのに等しいと示せなかった、広義積分・級数・極限・数列の等式を、画面が渡す形のまま、真と偽の対で確かめる。
//! 答えは手計算（項別積分・メリン変換・望遠鏡の形・一般項・差の評価）。

#[path = "common/view.rs"]
mod view;

use view::Sheet;

fn kind(rows: &[&str]) -> String {
    let (sliders, rows): (Vec<&str>, Vec<&str>) = rows.iter().partition(|r| r.starts_with('$'));
    let mut sheet = Sheet::new(&rows).set("line", true);
    for s in sliders {
        let (name, v) = s[1..].split_once('=').unwrap();
        sheet = sheet.param(name, v.parse().unwrap());
    }
    sheet.read(rows.len() - 1).map(|l| l.kind).unwrap_or_else(|e| format!("誤り: {e}"))
}

#[track_caller]
fn judged(truth: bool, rows: &[&str]) {
    let k = kind(rows);
    assert!(k.starts_with(if truth { "成り立つ（真）" } else { "成り立たない（偽）" }), "{rows:?}\n  {k}");
}

#[track_caller]
fn check(yes: &[&str], no: &[&str]) {
    yes.iter().for_each(|r| judged(true, &[r]));
    no.iter().for_each(|r| judged(false, &[r]));
}

/// 真とは言わない（値の無い所・決められないもの）
#[track_caller]
fn not_true(rows: &[&str]) {
    let k = kind(rows);
    assert!(!k.starts_with("成り立つ（真）"), "{rows:?}\n  {k}");
}

/// 対数と有理関数の積は、ベキ級数の項ごとに
#[test]
fn logarithms_times_rational_functions() {
    check(
        &[
            "@int(x,0,1)(((ln x)/(1+x))) =-((pi ^(2))/(12))",
            "@int(x,0,1)(((ln x)/(1-x))) =-((pi ^(2))/(6))",
            "@int(x,0,1)((ln x)^(2)/(1+x))=(3 zeta(3))/2",
            "@int(x,0,1)((ln x)/(1-x^(2)))=-(pi^(2))/8",
            "@int(x,0,1)((x ln x)/(1+x^(2)))=-(pi^(2))/48",
            "@int(t,0,1)(ln(t)ln(1-t))=2-(pi^(2))/6",
            "@int(x,0,1)((ln(1+x))/x)=(pi^(2))/12",
            "@int(x,0,1)((ln x)/(1+x^(2)))=-catalan",
            "@int(x,1,∞)((ln x)/(x^(2)+x))=(pi^(2))/12",
        ],
        &[
            "@int(x,0,1)(((ln x)/(1+x))) =-((pi ^(2))/(11))",
            "@int(x,0,1)(((ln x)/(1-x))) =-((pi ^(2))/(12))",
            "@int(x,0,1)((ln x)^(2)/(1+x))=zeta(3)",
            "@int(t,0,1)(ln(t)ln(1-t))=2-(pi^(2))/5",
        ],
    );
}

/// フレネル積分・ディリクレ積分とその累乗
#[test]
fn oscillating_integrals() {
    check(
        &[
            "@int(x,0,∞)(cos x^(2)) =((1)/(2)) sqrt(((pi)/(2)))",
            "@int(x,0,∞)(sin (x^(2))) =((1)/(2)) sqrt(((pi)/(2)))",
            "@int(u,0,∞)(cos(3u^(2)))=1/2 sqrt(pi/6)",
            "@int(x,0,∞)(cos(x)/sqrt(x))=sqrt(pi/2)",
            "@int(x,-∞,∞)(cos(x^(2)))=sqrt(pi/2)",
            "@int(x,0,∞)(((sin ^(2)x)/(x^(2)))) =((pi)/(2))",
            "@int(x,0,∞)((sin x)^(3)/x^(3))=(3pi)/8",
            "@int(x,0,∞)((sin x)^(4)/x^(4))=pi/3",
            "@int(x,0,∞)((1-cos x)/x^(2))=pi/2",
            "@int(x,0,∞)((cos(x)-cos(3x))/x)=ln(3)",
            "@int(x,0,∞)((sin(x)-x cos(x))/x^(3))=pi/4",
        ],
        &[
            "@int(x,0,∞)(cos x^(2)) = sqrt(((pi)/(2)))",
            "@int(x,0,∞)(((sin ^(2)x)/(x^(2)))) =((pi)/(3))",
            "@int(x,0,∞)((sin x)^(3)/x^(3))=pi/2",
            "@int(x,0,∞)((cos(x)-cos(3x))/x)=ln(2)",
        ],
    );
    // 0 のそばで発散する積分に、値を作らない
    not_true(&["@int(x,0,∞)((cos x)/x)=0"]);
    not_true(&["@int(x,0,∞)((sin x)/x^(2))=1"]);
}

/// 文字を残した積分。符号の範囲が違えば偽
#[test]
fn integrals_for_every_letter() {
    check(
        &[
            "@forall(a∈(0,∞)) @int(x,0,∞)(((sin a x)/(x))) =((pi)/(2))",
            "@forall(a∈(-∞,0)) @int(x,0,∞)((sin(a x))/x)=-pi/2",
            "@forall(a∈(0,∞)) @int(x,0,∞)((sin(a x))^(2)/x^(2))=(pi a)/2",
            "@forall(b∈(0,∞)) @int(t,0,∞)((1-cos(b t))/t^(2))=(pi b)/2",
            "@forall(c∈(0,∞)) @int(x,0,∞)(cos(c x^(2)))=1/2 sqrt(pi/(2c))",
            "@forall(r∈(0,∞)) @intset((x,y),x^(2)+y^(2)<=r^(2); {d_x},{d_y})((3+x+y^(2))) =3 pi r^(2)+((pi r^(4))/(4))",
            "@forall(r∈(0,∞)) @intset((x,y),x^(2)+y^(2)<=r^(2); {d_x},{d_y})(x^(2)+y^(2))=(pi r^(4))/2",
            "@forall(a∈(0,∞)) @intset((x,y),x^(2)+4y^(2)<=a^(2); {d_x},{d_y})(1)=(pi a^(2))/2",
            "@forall(a) @int(x,0,∞)((sin(a x))^(2)/x^(2))=(pi/2)abs(a)",
            "@forall(a) @int(x,0,∞)((sin(a x))/x)=(pi/2)sign(a)",
            "@forall(a∈(0,∞)) @forall(b∈(0,∞)) @int(x,0,∞)((cos(a x)-cos(b x))/x)=ln(b/a)",
        ],
        &[
            "@forall(a) @int(x,0,∞)(((sin a x)/(x))) =((pi)/(2))",
            "@forall(a∈[0,∞)) @int(x,0,∞)((sin(a x))/x)=pi/2",
            "@forall(a∈(-∞,0)) @int(x,0,∞)((sin(a x))/x)=pi/2",
            "@forall(a∈(0,∞)) @int(x,0,∞)((sin(a x))^(2)/x^(2))=pi/2",
            "@forall(a) @int(x,0,∞)((sin(a x))^(2)/x^(2))=(pi a)/2",
            "@forall(r∈(0,∞)) @intset((x,y),x^(2)+y^(2)<=r^(2); {d_x},{d_y})((3+x+y^(2))) =3 pi r^(2)+((pi r^(4))/(2))",
            "@forall(r∈(0,∞)) @intset((x,y),x^(2)+y^(2)<=r^(2); {d_x},{d_y})(x^(2)+y^(2))=pi r^(4)",
            "@forall(a∈(0,∞)) @intset((x,y),x^(2)+4y^(2)<=a^(2); {d_x},{d_y})(1)=pi a^(2)",
        ],
    );
}

#[test]
fn telescoping_arctangents() {
    check(
        &[
            "@sum(n,1,∞) arctan ((1)/(n^(2)+n+1))=((pi)/(4))",
            "@sum(k,0,∞) arctan(1/(k^(2)+k+1))=pi/2",
            "@sum(n,1,∞) arctan(2/n^(2))=(3pi)/4",
            "@sum(n,1,∞) arctan(1/(2n^(2)))=pi/4",
            "@sum(k,1,∞) arctan((2k)/(k^(4)+k^(2)+2))=pi/4",
            "@lim(n,∞) @sum(k,1,n) arctan ((1)/(k^(2)+k+1))=((pi)/(4))",
        ],
        &[
            "@sum(n,1,∞) arctan ((1)/(n^(2)+n+1))=((pi)/(3))",
            // 和は 3π/4。tan だけを見ると −π/4・3π/4 の区別が付かない
            "@sum(n,1,∞) arctan(2/n^(2))=pi/4",
            "@sum(n,1,∞) arctan(2/n^(2))=-pi/4",
            "@lim(n,∞) @sum(k,1,n) arctan(2/k^(2))=pi",
        ],
    );
}

#[test]
fn reciprocal_binomials_and_zeta_values() {
    check(
        &[
            "@sum(n,1,∞) ((1)/(n^(2) nCr(2n,n)))=((pi ^(2))/(18))",
            "@sum(n,1,∞) 1/(n nCr(2n,n))=pi/(3sqrt(3))",
            "@sum(n,0,∞) 1/nCr(2n,n)=4/3+(2pi sqrt(3))/27",
            "@sum(n,1,∞) ((-1)^(n+1))/(n^(2) nCr(2n,n))=2(ln((1+sqrt(5))/2))^(2)",
            "@sum(n,1,∞) 2^(n)/(n^(2) nCr(2n,n))=(pi^(2))/8",
            "@sum(k,1,∞) (k!)^(2)/(k^(2)(2k)!)=(pi^(2))/18",
            "@sum(n,0,∞) ((n!^(2))/((2n+1)!))=((2 pi)/(3 sqrt(3)))",
            "@sum(n,1,∞) 1/((2n+1)nCr(2n,n))=(2pi)/(3sqrt(3))-1",
            "@sum(n,2,∞) ( zeta (n)-1)=1",
            "@sum(k,1,∞) (zeta(2k)-1)=3/4",
            "@sum(n,2,∞) (-1)^(n)(zeta(n)-1)=1/2",
            "@sum(k,1,∞) zeta(2k)/4^(k)=1/2",
        ],
        &[
            "@sum(n,1,∞) ((1)/(n^(2) nCr(2n,n)))=((pi ^(2))/(17))",
            "@sum(n,1,∞) 1/(n nCr(2n,n))=pi/6",
            "@sum(n,0,∞) ((n!^(2))/((2n+1)!))=((2 pi)/(3 sqrt(2)))",
            "@sum(n,2,∞) ( zeta (n)-1)=2",
            "@sum(k,1,∞) (zeta(2k)-1)=1",
        ],
    );
    not_true(&["@sum(n,2,∞) zeta(n)=1"]);
}

/// 部分積の極限は、無限積と同じ値
#[test]
fn limits_of_partial_products() {
    check(
        &[
            "@prod(k,1,∞) (1+((1)/(k^(2))))=((sinh pi)/(pi))",
            "@lim(n,∞) @prod(k,1,n) (1+((1)/(k^(2))))=((sinh pi)/(pi))",
            "@lim(n,∞) @prod(k,2,n) (1-1/k^(2))=1/2",
            "@lim(N,∞) @prod(k,1,N) (1+4/k^(2))=sinh(2pi)/(2pi)",
        ],
        &["@prod(k,1,∞) (1+((1)/(k^(2))))=((cosh pi)/(pi))", "@lim(n,∞) @prod(k,1,n) (1+((1)/(k^(2))))=((cosh pi)/(pi))", "@lim(n,∞) @prod(k,2,n) (1-1/k^(2))=1/3"],
    );
}

/// 1 点に集中する核: 内側の点・端の点（半分）・外の点（0）
#[test]
fn concentrating_kernels() {
    check(
        &[
            "@lim(n,∞) @int(x,-1,1)(ne^(-n^(2)(x-((1)/(3)))^(2))) = sqrt(pi)",
            "@lim(n,∞) @int(x,0,1)(n e^(-n x)cos(x))=1",
            "@lim(n,∞) @int(x,0,1)(n/(1+n^(2)x^(2))e^(x))=pi/2",
            "@lim(n,∞) @int(x,-1,2)(n e^(-n^(2)x^(2))cos(x))=sqrt(pi)",
            "@lim(n,∞) @int(x,0,2)(n e^(-n^(2)x^(2))(3+x))=(3sqrt(pi))/2",
            "@lim(n,∞) @int(x,2,3)(n e^(-n^(2)x^(2)))=0",
            "@lim(h,0,1) @int(x,-∞,∞)(h/(pi(x^(2)+h^(2)))cos(x))=1",
        ],
        &[
            "@lim(n,∞) @int(x,-1,1)(ne^(-n^(2)(x-((1)/(3)))^(2))) =0",
            "@lim(n,∞) @int(x,0,1)(n e^(-n x)cos(x))=0",
            "@lim(n,∞) @int(x,0,1)(n e^(-n^(2)x^(2)))=sqrt(pi)",
            "@lim(n,∞) @int(x,0,1)(n/(1+n^(2)x^(2))e^(x))=pi",
        ],
    );
}

/// 小さい円の上の平均
#[test]
fn averages_over_shrinking_discs() {
    check(
        &[
            "@lim(r,0) ((1)/(pi r^(2))) @intset((x,y),x^(2)+y^(2)<=r^(2); {d_x},{d_y})((3+x+y^(2))) =3",
            "@lim(r,0) (1/(pi r^(2))) @intset((x,y),(x-1)^(2)+(y-2)^(2)<=r^(2); {d_x},{d_y})(x y)=2",
            "@lim(r,0) (1/(pi r^(2))) @intset((x,y),x^(2)+y^(2)<=r^(2); {d_x},{d_y})(e^(x)cos(y))=1",
        ],
        &[
            "@lim(r,0) ((1)/(pi r^(2))) @intset((x,y),x^(2)+y^(2)<=r^(2); {d_x},{d_y})((3+x+y^(2))) =4",
            "@lim(r,0) (1/(pi r^(2))) @intset((x,y),(x-1)^(2)+(y-2)^(2)<=r^(2); {d_x},{d_y})(x y)=0",
            "@lim(r,0) (1/r) @intset((x,y),x^(2)+y^(2)<=r^(2); {d_x},{d_y})(1)=1",
        ],
    );
}

#[test]
fn radius_of_convergence() {
    for (rule, radius, wrong) in [("((2^(n))/(n))", "((1)/(2))", "2"), ("n^(2)/3^(n)", "3", "1/3"), ("(-1)^(n)n/5^(n)", "5", "1")] {
        let rule = format!("a_(n)={rule}");
        let row = |v: &str| format!("((1)/(@limsup(n,∞) surd(abs(a_(n)),n)))={v}");
        judged(true, &[&rule, &row(radius)]);
        judged(false, &[&rule, &row(wrong)]);
    }
}

/// 番号を直に使う漸化式は、一般項で
#[test]
fn recurrences_with_the_index() {
    let first = "a_(n+1)=((n)/(n+1))a_(n)";
    let sum = "a_(n+1)=(n/(n+1))a_(n)+1";
    let product = "b_(k)=((2k-1)/(2k))b_(k-1)";
    for (rule, start, row, truth) in [
        (first, "$a1=1", "@lim(n,∞) a_(n)=0", true),
        (first, "$a1=1", "@lim(n,∞) a_(n)=1", false),
        (first, "$a1=3", "@lim(n,∞) n a_(n)=3", true),
        (first, "$a1=3", "@lim(n,∞) n a_(n)=1", false),
        (first, "$a1=1", "@forall(n∈ℕ) a_(n)=((1)/(n))", true),
        (first, "$a1=1", "@forall(n∈ℕ) a_(n)=((1)/(n+1))", false),
        // a_n = (n+1)/2
        (sum, "$a1=1", "@lim(n,∞) a_(n)/n=1/2", true),
        (sum, "$a1=1", "@lim(n,∞) a_(n)/n=1", false),
        // b_k = C(2k,k)/4^k ~ 1/√(πk)
        (product, "$b0=1", "@lim(k,∞) b_(k)=0", true),
        (product, "$b0=1", "@lim(k,∞) sqrt(k)b_(k)=1/sqrt(pi)", true),
        (product, "$b0=1", "@lim(k,∞) b_(k)=1", false),
        // n = 3 で 0 になり、その先もずっと 0
        ("a_(n+1)=((n-3)/(n+1))a_(n)", "$a1=1", "@lim(n,∞) a_(n)=0", true),
        ("a_(n+1)=((n-3)/(n+1))a_(n)", "$a1=1", "@lim(n,∞) a_(n)=1", false),
    ] {
        judged(truth, &[rule, start, row]);
    }
}

/// 差の一般項のいちばん大きい項で、十分先を。前のほうは 1 つずつ
#[test]
fn inequalities_of_linear_recurrences() {
    let fibonacci = "F_(n+2)=F_(n+1)+F_(n)";
    for (row, truth) in [
        ("@forall(n∈ℕ) F_(n)<=2^(n-1)", true),
        ("@forall(n∈ℕ) F_(n)<2^(n-1)", false),
        ("@forall(n∈ℕ) F_(n)>=n-1", true),
        ("@forall(n∈ℕ) F_(n)<=n", false),
        // n = 4 で 3 = 2·4 − 5
        ("@forall(n∈ℕ) F_(n)>=2n-5", true),
        ("@forall(n∈ℕ) F_(n)>2n-5", false),
        ("@forall(n∈ℕ) F_(n)>=2n-4", false),
        ("@forall(n∈ℕ) n>=13 ⇒ F_(n)>n^(2)", true),
        ("@forall(n∈ℕ) n>=12 ⇒ F_(n)>n^(2)", false),
        ("@forall(n∈ℕ) F_(n)^(2)<=3^(n)", true),
    ] {
        judged(truth, &[fibonacci, "$F1=1", "$F2=1", row]);
    }
    let other = "u_(n+1)=3u_(n)-2";
    judged(true, &[other, "$u1=2", "@forall(n∈ℕ) u_(n)>=2^(n)"]);
    judged(false, &[other, "$u1=2", "@forall(n∈ℕ) u_(n)>2^(n)"]);
    // 1, 1, 0, −1, −1, 0 をくり返す
    let turning = "G_(n+2)=G_(n+1)-G_(n)";
    judged(true, &[turning, "$G1=1", "$G2=1", "@forall(n∈ℕ) G_(n)<=1"]);
    judged(false, &[turning, "$G1=1", "$G2=1", "@forall(n∈ℕ) G_(n)>=0"]);
}

/// 一様収束: 上からの評価で真、点の列 x_n で偽
#[test]
fn uniform_convergence_by_bounds() {
    for (rule, row, truth) in [
        ("f_(n)(x)=sqrt(x^(2)+1/n^(2))", "f_(n) は ℝ で abs(x) に一様収束する", true),
        ("f_(n)(x)=sqrt(x^(2)+1/n^(2))", "f_(n) は ℝ で abs(x)+1 に一様収束する", false),
        ("f_(n)(x)=sqrt(x^(2)+1/n^(2))", "@lim(n,∞) @sup(x∈ℝ) abs(f_(n)(x)-abs(x))=0", true),
        ("f_(n)(x)=sqrt(x^(2)+1/n^(2))", "@lim(n,∞) @sup(x∈ℝ) abs(f_(n)(x)-abs(x))=1", false),
        ("f_(n)(x)=sqrt(x^(2)+1/n^(2))", "@unif((f_(n)),(abs(x)))", true),
        ("g_(k)(t)=sqrt(t^(2)+4/k^(2))", "g_(k) は [-1,1] で abs(t) に一様収束する", true),
        ("f_(n)(x)=sin(x+1/n)", "f_(n) は ℝ で sin(x) に一様収束する", true),
        ("f_(n)(x)=sin(x+x/n)", "f_(n) は [0,2] で sin(x) に一様収束する", true),
        ("f_(n)(x)=cos(x/n)", "f_(n) は [-3,3] で 1 に一様収束する", true),
        ("f_(n)(x)=cos(x/n)", "f_(n) は ℝ で 1 に一様収束する", false),
        ("f_(n)(x)=1/(nx)", "f_(n) は (0,1) で一様収束する", false),
        ("f_(n)(x)=1/(nx)", "f_(n) は 0<x<1 で 0 に一様収束する", false),
        ("f_(n)(x)=1/(nx)", "f_(n) は [1/2,∞) で一様収束する", true),
        ("f_(n)(x)=(1+x/n)^(n)", "f_(n) は [0,1] で e^(x) に一様収束する", true),
        ("f_(n)(x)=(1+x/n)^(n)", "f_(n) は [-1,2] で e^(x) に一様収束する", true),
        ("f_(n)(x)=(1+x/n)^(n)", "f_(n) は ℝ で e^(x) に一様収束する", false),
        ("f_(n)(x)=(1+x/n)^(n)", "f_(n) は [0,∞) で e^(x) に一様収束する", false),
        ("f_(n)(x)=(1+x/n)^(n)", "f_(n) は [0,1] で e^(2x) に一様収束する", false),
        ("f_(n)(x)=(1-x/n)^(n)", "f_(n) は [0,1] で e^(-x) に一様収束する", true),
        ("f_(n)(x)=arctan(nx)", "f_(n) は ℝ で一様収束する", false),
        ("f_(n)(x)=arctan(nx)", "f_(n) は (0,∞) で一様収束する", false),
        ("f_(n)(x)=arctan(nx)", "f_(n) は [1,∞) で一様収束する", true),
        ("f_(n)(x)=arctan(nx)", "f_(n) は ℝ で各点収束する", true),
        ("f_(n)(x)=tanh(nx)", "f_(n) は [1,2] で一様収束する", true),
        ("f_(n)(x)=tanh(nx)", "f_(n) は (0,1) で一様収束する", false),
    ] {
        judged(truth, &[rule, row]);
    }
}

/// 符号で行き先の変わる極限。右辺の場合分け・sgn・絶対値とも比べる
#[test]
fn pointwise_limits_with_signs() {
    check(
        &[
            "@forall(x∈(0,∞)) @lim(n,∞) arctan (nx)=((pi)/(2))",
            "@forall(x∈(-∞,0)) @lim(n,∞) arctan (nx)=-((pi)/(2))",
            "@forall(x) @lim(n,∞) arctan nx= @cases(((pi)/(2)), x>0; 0, x=0; -((pi)/(2)), x<0)",
            "@forall(x) @lim(n,∞) arctan nx=((pi)/(2)) sign x",
            "@forall(x) @lim(n,∞) tanh(n x)=sign(x)",
            "@forall(x∈(1,∞)) @lim(n,∞) arctan(n(x-1))=pi/2",
            "@forall(t) @lim(n,∞) t arctan(n t)=(pi/2)abs(t)",
            "@forall(x∈(0,∞)) @lim(n,∞) n(pi/2-arctan(n x))=1/x",
        ],
        &[
            "@forall(x) @lim(n,∞) arctan nx=((pi)/(2))",
            "@forall(x∈[0,∞)) @lim(n,∞) arctan nx=((pi)/(2))",
            "@forall(x) @lim(n,∞) arctan(n x)=@cases(pi/2, x>0; 1, x=0; -pi/2, x<0)",
            "@forall(x) @lim(n,∞) arctan(n x)=@cases(pi/2, x>=0; -pi/2, x<0)",
            "@forall(x∈(0,∞)) @lim(n,∞) arctan(n(x-1))=pi/2",
            "@forall(t) @lim(n,∞) t arctan(n t)=(pi/2)t",
            "@forall(x∈(0,∞)) @lim(n,∞) n(pi/2-arctan(n x))=0",
        ],
    );
}

/// 文字の残る積分を、ガンマ・ベータ・累乗の公式と相似変換 x = aᵏu で。値の無い文字の値があれば偽
#[test]
fn integrals_with_letters_in_closed_form() {
    check(
        &[
            "@forall(a∈(0,∞)) @int(x,-∞,∞)(1/(x^2+a^2))=pi/a",
            "@forall(a∈(0,∞)) @int(x,-∞,∞)(1/(x^2+a))=pi/sqrt(a)",
            "@forall(a∈(0,∞)) @int(x,0,a)(sqrt(a^2-x^2))=(pi a^2)/4",
            "@forall(a∈(0,∞)) @int(x,0,∞)(x^(a-1)e^(-x))=gamma(a)",
            "@forall(a∈(0,∞)) @int(x,0,∞)(x^(a)e^(-x))=agamma(a)",
            "@forall(n∈ℕ) @int(x,0,∞)(x^(n)e^(-x))=n!",
            "@forall(n∈ℕ) @int(x,1,2)(x^(n))=(2^(n+1)-1)/(n+1)",
            "@forall(m∈ℕ) @forall(n∈ℕ) @int(x,0,1)(x^(m)(1-x)^(n))=((m!n!)/((m+n+1)!))",
            "@forall(x∈(-1,1)) @sum(n,0,∞) x^(n)=1/(1-x)",
        ],
        &[
            "@forall(a∈(0,∞)) @int(x,-∞,∞)(1/(x^2+a))=pi/a",
            "@forall(a∈(0,∞)) @int(x,0,a)(sqrt(a^2-x^2))=(pi a^2)/2",
            "@forall(a∈(0,∞)) @int(x,0,∞)(x^(a-1)e^(-x))=gamma(a+1)",
            "@forall(n∈ℕ) @int(x,0,∞)(x^(n)e^(-x))=(n-1)!",
            "@forall(m∈ℕ) @forall(n∈ℕ) @int(x,0,1)(x^(m)(1-x)^(n))=((m!n!)/((m+n)!))",
            "@forall(a∈(0,∞)) @int(x,0,1)(x/(a-1))=1/(2(a-1))",
            "@forall(a∈(0,∞)) (1/(a-1))@int(x,0,1)(x^(a-1))=1/(a(a-1))",
            "@forall(x∈[-1,1)) @sum(n,0,∞) x^(n)=1/(1-x)",
        ],
    );
}

/// ベキ級数の展開を、微分方程式と x = 0 での値から。収束する範囲の端は、交代級数のときだけ
#[test]
fn power_series_for_every_x() {
    check(
        &[
            "@forall(x) @sum(n,0,∞) ((-1)^(n)x^(2n+1))/((2n+1)!)=sin(x)",
            "@forall(x) @sum(n,0,∞) (x^(2n))/((2n)!)=cosh(x)",
            "@forall(x) @sum(n,1,∞) (x^(n))/(n!)=e^(x)-1",
            "@forall(x∈(-1,1]) @sum(n,1,∞) ((-1)^(n+1)x^(n))/(n)=ln(1+x)",
            "@forall(x∈[-1,1)) @sum(n,1,∞) (x^(n))/(n)=-ln(1-x)",
            "@forall(x∈[-1,1]) @sum(n,0,∞) ((-1)^(n)x^(2n+1))/(2n+1)=arctan(x)",
            "@forall(s∈(1,∞)) @sum(n,1,∞) 1/(n^(s))=zeta(s)",
        ],
        &[
            "@forall(x) @sum(n,0,∞) ((-1)^(n)x^(2n+1))/((2n+1)!)=cos(x)",
            "@forall(x) @sum(n,1,∞) (x^(n))/(n!)=e^(x)",
            "@forall(x∈[-1,1]) @sum(n,1,∞) ((-1)^(n+1)x^(n))/(n)=ln(1+x)",
            "@forall(x∈[-1,1]) @sum(n,1,∞) (x^(n))/(n)=-ln(1-x)",
        ],
    );
}

/// 振動のある積分・ウォリスの積分と、番号の残る導関数の公式
#[test]
fn waves_wallis_and_derivative_rules() {
    check(
        &[
            "@forall(k) @int(x,-∞,∞)((cos(k x))/(x^2+1))=pi e^(-abs(k))",
            "@forall(a∈(0,∞)) @int(x,-∞,∞)((cos(x))/(x^2+a^2))=(pi e^(-a))/a",
            "@forall(n∈ℕ) @int(x,0,((pi)/(2)))(sin(x)^(2n))=(((2n)!)/(4^(n)(n!)^(2)))*(pi/2)",
            "@forall(n∈ℕ) @diff(x) x^(n)=n x^(n-1)",
            "@forall(n∈ℕ) (x^(n))'=n x^(n-1)",
            "@forall(a∈(0,∞)) @diff(x) a^(x)=a^(x)ln(a)",
        ],
        &[
            "@forall(k) @int(x,-∞,∞)((cos(k x))/(x^2+1))=pi e^(-k)",
            "@forall(n∈ℕ) @int(x,0,((pi)/(2)))(sin(x)^(2n))=((2n)!)/(4^(n)(n!)^(2))",
            "@forall(n∈ℕ) @diff(x) x^(n)=n x^(n+1)",
            "@forall(a∈(0,∞)) @diff(x) a^(x)=a^(x)",
        ],
    );
}

/// 対数・累乗・指数・階乗の、増え方の順番（指数に文字が残る極限）
#[test]
fn orders_of_growth_with_letters() {
    check(
        &[
            "@forall(a∈(0,∞)) @lim(x,∞) (ln(x))/(x^(a))=0",
            "@forall(a∈(0,∞)) @lim(x,0,1) x^(a)ln(x)=0",
            "@forall(a∈(1,∞)) @lim(n,∞) n/(a^(n))=0",
            "@forall(a∈(0,1)) @lim(n,∞) n^(3)a^(n)=0",
            "@forall(k∈ℕ) @lim(x,∞) (x^(k))/(e^(x))=0",
        ],
        &[
            "@forall(a∈[0,∞)) @lim(x,∞) (ln(x))/(x^(a))=0",
            "@forall(a) @lim(x,∞) x^(-a)=0",
            "@forall(a∈(0,∞)) @lim(n,∞) n/(a^(n))=0",
            "@forall(k∈ℕ) @lim(x,∞) (e^(x))/(x^(k))=0",
            "@forall(x) @lim(n,∞) sin(n x)=0",
        ],
    );
    not_true(&["@forall(a∈(0,∞)) @lim(x,∞) (x^(-a))/(a-1)=0"]);
}

/// 楕円・楕円体の上の積分を、座標ごとに伸ばして。n 乗根の極限も
#[test]
fn regions_stretched_by_letters() {
    check(
        &[
            "@forall(a∈(0,∞)) @forall(b∈(0,∞)) @intset((x,y),(x^2)/(a^2)+(y^2)/(b^2)<=1; {d_x},{d_y})(1)=pi a b",
            "@forall(a∈(0,∞)) @forall(b∈(0,∞)) @intset((x,y),(x^2)/(a^2)+(y^2)/(b^2)<=1; {d_x},{d_y})(x^2)=(pi a^(3) b)/4",
            "@forall(a∈(0,∞)) @intset((x,y),x^2+y^2<=a; {d_x},{d_y})(1)=pi a",
            "@forall(a∈(0,∞)) @lim(n,∞) surd(a,n)=1",
        ],
        &[
            "@forall(a∈(0,∞)) @forall(b∈(0,∞)) @intset((x,y),(x^2)/(a^2)+(y^2)/(b^2)<=1; {d_x},{d_y})(1)=2pi a b",
            "@forall(a∈(0,∞)) @intset((x,y),x^2+y^2<=a; {d_x},{d_y})(1)=pi a^2",
            "@forall(a∈[0,∞)) @lim(n,∞) surd(a,n)=1",
        ],
    );
}

/// 大きい二項係数を、小数の丸めで違う値にしない（2^53 の近くで「偽」と言っていた）
#[test]
fn large_binomials_are_exact() {
    check(
        &[
            "@forall(n∈ℕ) @forall(k∈ℕ) k<=n⇒ nCr(n+1,k) = nCr(n,k) + nCr(n,k-1)",
            "@forall(n∈ℕ) @forall(k∈ℕ) k<=n⇒ nCr(n,k) = nCr(n,n-k)",
            "@forall(n∈ℕ) @forall(k∈ℕ) k<=n⇒k nCr(n,k) =n nCr(n-1,k-1)",
        ],
        &["@forall(n∈ℕ) @forall(k∈ℕ) k<=n⇒ nCr(n+1,k) = nCr(n,k) + nCr(n,k+1)"],
    );
    not_true(&["@forall(n∈ℕ) nCr(n+1,20) = nCr(n,20) + nCr(n,19)+1"]);
}

/// 複素数の値の等式。範囲の外の番号を「調べた」と数えない
#[test]
fn complex_values_at_every_index() {
    check(
        &[
            "@forall(n∈ℤ) e^(i pi n)=(-1)^(n)",
            "@forall(n∈ℤ) e^(2 i pi n)=1",
            "@forall(n∈ℕ) i^(2n)=(-1)^(n)",
            "@forall(n∈ℤ) cos (pi n)=(-1)^(n)",
            "@forall(n∈ℤ∩[2,∞)) @sum(k,0,n-1) e^((2pi i k)/(n))=0",
            "@forall(n∈ℤ∩[2,∞)) @sum(k,1,n) cos((2pi k)/(n))=0",
            // 「ならば」の前提が偽の組を、反例にしない
            "@unique(x) (x-2)/x=0",
        ],
        &[
            "@forall(n∈ℕ) @sum(k,1,n) e^(ik)=0",
            "@forall(n∈ℕ) @sum(k,1,n) i^(k)=0",
            "@forall(n∈ℕ) @sum(k,0,n-1) e^((2pi i k)/(n))=0",
            "@forall(n∈ℤ) e^(i pi n)=1",
            "@forall(n∈ℕ) i^(n)=(-1)^(n)",
        ],
    );
}

/// 対数の和を積の対数に直して。逆三角関数の恒等式も
#[test]
fn logarithms_and_inverse_functions() {
    check(
        &[
            "@forall(x∈(0,∞)) @forall(y∈(0,∞)) ln((x+y)/2)>=(ln(x)+ln(y))/2",
            "@forall(x∈(-1,1)) arctan(x/sqrt(1-x^2))=arcsin(x)",
        ],
        &[
            "@forall(x∈(0,∞)) @forall(y∈(0,∞)) ln((x+y)/2)>(ln(x)+ln(y))/2",
            "@forall(x∈(-1,1)) arctan(x/sqrt(1-x^2))=arccos(x)",
        ],
    );
}

/// 正規分布の密度の積分・平均・分散・積率母関数。実数全体の積分の平行移動も
#[test]
fn normal_densities_with_letters() {
    let bell = "1/(sqrt(2pi) sigma) e^(-((x-mu)^2)/(2 sigma^2))";
    let all = |body: &str, value: &str| format!("@forall(mu∈ℝ) @forall(sigma∈(0,∞)) @int(x,-∞,∞)({body})={value}");
    let (one, mean, spread) = (all(bell, "1"), all(&format!("x {bell}"), "mu"), all(&format!("(x-mu)^2 {bell}"), "sigma^2"));
    let (bad, off) = (all(bell, "sigma"), all(&format!("x {bell}"), "sigma"));
    check(
        &[
            &one,
            &mean,
            &spread,
            "@forall(t∈ℝ) @int(x,-∞,∞)(1/sqrt(2pi) e^(t x) e^(-(x^2)/2))=e^((t^2)/2)",
            "@forall(t∈ℝ) @int(x,-∞,∞)(1/sqrt(2pi) cos(t x) e^(-(x^2)/2))=e^(-(t^2)/2)",
            "@forall(a∈ℝ) @int(x,-∞,∞)(1/(1+(x-a)^2))=pi",
        ],
        &[&bad, &off, "@forall(t∈ℝ) @int(x,-∞,∞)(1/sqrt(2pi) e^(t x) e^(-(x^2)/2))=e^(t^2)"],
    );
}

/// 0 かどうかの検査は、文字の仮定に合う点だけで（b = 0 では ln 0 どうしが打ち消し合う）
#[test]
fn logarithms_of_quotients_after_integrals() {
    check(
        &[
            "@forall(a∈(0,∞)) @forall(b∈(0,∞)) @int(x,a,b)(1/x)=ln(b/a)",
            "@forall(k∈ℝ) (e^(k x))'=k e^(k x)",
        ],
        &["@forall(a∈(0,∞)) @forall(b∈(0,∞)) @int(x,a,b)(1/x)=ln(a/b)", "@forall(k∈ℝ) (sin(k x))'=cos(k x)"],
    );
}

/// 最大・最小と 1 変数の不等式は、臨界点と端での値で
#[test]
fn extremes_from_critical_points() {
    check(
        &[
            "@max(x,0,∞) x e^(-x)=1/e",
            "@max(x,-∞,∞) x e^(-x^2)=1/sqrt(2e)",
            "@max(x,1,∞) ln(x)/x=1/e",
            "@max(x,0,∞) x^2 e^(-x)=4/e^2",
            "@min(x,-∞,∞) (e^x-2x)=2-2ln(2)",
            "@forall(x∈[1,∞)) ln(x)/x<=1/e",
            "@forall(x) x e^(-x^2)<=1/sqrt(2e)",
            "@forall(x∈(0,∞)) ln(x)<=x-1",
        ],
        &["@max(x,-∞,∞) x e^(-x^2)=1/e", "@min(x,-∞,∞) (e^x-2x)=2", "@forall(x∈(0,∞)) ln(x)<=x-2", "@forall(x) x^3+1>=0"],
    );
    // 等号の成り立つ点がある不等式の < 。下限が −∞ の式
    not_true(&["@forall(x) x e^(-x^2)<1/sqrt(2e)"]);
    not_true(&["@forall(x∈[1,∞)) ln(x)/x<1/e"]);
    not_true(&["@forall(x) x+3>=0"]);
}

/// ∀ を書かない級数の等式は、収束する範囲のどの x でも等しいか
#[test]
fn power_series_without_a_quantifier() {
    for row in [
        "sin(x)=@sum(n,0,∞) ((-1)^n x^(2n+1))/((2n+1)!)",
        "@sum(n,0,∞) x^n=1/(1-x)",
        "@sum(n,0,∞) (2x)^n=1/(1-2x)",
        "@sum(n,0,∞) (-1)^n x^(2n)=1/(1+x^2)",
        "ln(1+x)=@sum(n,1,∞) ((-1)^(n-1) x^n)/n",
    ] {
        judged(true, &[row]);
    }
    for row in ["sin(x)=@sum(n,0,∞) (x^(2n+1))/((2n+1)!)", "@sum(n,0,∞) x^n=1/(1+x)"] {
        let k = kind(&[row]);
        assert!(k.contains("恒等式としては偽"), "{row}\n  {k}");
    }
    // 片側が数だけの等式は、点を求める方程式
    let k = kind(&["@sum(n,0,∞) x^n=2"]);
    assert!(!k.contains("恒等式"), "{k}");
}

/// 行列の積 B(A)^T の右肩は、括弧の行列だけに付く。矢印で書いた写像の f(a)=f(b) は、数の等しさ
#[test]
fn transposed_factors_and_values_of_maps() {
    let both = |s: &str| format!("@forall(A∈M_2(ℝ)) @forall(B∈M_2(ℝ)) {s}");
    let (yes, more, no) = (both("(AB)^(T)=(B)^(T) (A)^(T)"), both("(A+B)(A)^(T)=A A^(T)+B A^(T)"), both("(AB)^(T)=(A)^(T) (B)^(T)"));
    check(&[&yes, &more, "@forall(A∈M_2(ℝ)) A(A)^(T)=A A^(T)"], &[&no]);
    let map = |rule: &str| format!("@arrow f=⦃(x,y)∣((x,y)∈ℝ×ℝ)∧(y={rule})⦄");
    judged(true, &[&map("x^(3)"), "@forall(a) @forall(b) (f(a)=f(b)⇒a=b)"]);
    judged(false, &[&map("x^(2)"), "@forall(a) @forall(b) (f(a)=f(b)⇒a=b)"]);
    judged(true, &[&map("2x"), "@forall(x) @forall(y) f(x+y)=f(x)+f(y)"]);
    judged(false, &[&map("2x+1"), "@forall(x) @forall(y) f(x+y)=f(x)+f(y)"]);
    judged(true, &[&map("x^(2)"), "f([0,2])=[0,4]"]);
}

/// 解の並び x = 1, 2・複号と、∀ を書かない同値の答え
#[test]
fn lists_of_solutions_are_alternatives() {
    for (good, bad) in [
        ("@forall(x∈ℝ) (x^(2)-3x+2=0⇔x=1,2)", "@forall(x∈ℝ) (x^(2)-3x+2=0⇔x=1,3)"),
        ("@forall(x∈ℝ) (x^(2)=4⇒x=±2)", "@forall(x∈ℝ) (x^(2)=4⇒x=±3)"),
        ("x^(2)-3x+2=0⇔x=1,2", "x^(2)-3x+2=0⇔x=1,3"),
        ("x+y=3∧x*y=2⇔(x,y)=(1,2),(2,1)", "x+y=3∧x*y=2⇔(x,y)=(1,2),(3,0)"),
    ] {
        assert!(kind(&[good]).contains("（真）"), "{good}: {}", kind(&[good]));
        assert!(kind(&[bad]).contains("（偽）"), "{bad}: {}", kind(&[bad]));
    }
}

/// 文字だけの公式。正しいものは式の計算で示し、偽の公式は別々の値の反例を出す
#[test]
fn formulas_in_letters_only() {
    for (good, bad) in [
        ("tan(a+b)=(tan(a)+tan(b))/(1-tan(a)tan(b))", "tan(a+b)=(tan(a)+tan(b))/(1+tan(a)tan(b))"),
        ("1+(tan(theta))^(2)=1/(cos(theta))^(2)", "1+(tan(theta))^(2)=1/(sin(theta))^(2)"),
        ("@int(x,{alpha},{beta})((x-{alpha})(x-{beta}))=-(({beta}-{alpha})^(3))/6", "@int(x,{alpha},{beta})((x-{alpha})(x-{beta}))=(({beta}-{alpha})^(3))/6"),
        ("(a+b)^(2)=a^(2)+2a*b+b^(2)", "a^(2)+b^(2)=(a+b)^(2)"),
    ] {
        assert!(kind(&[good]).contains("成り立つ（真）"), "{good}: {}", kind(&[good]));
        assert!(kind(&[bad]).contains("（偽）"), "{bad}: {}", kind(&[bad]));
    }
}

/// 1 段の漸化式の一般項を、帰納法で。途中の番号で値が無くなる規則は「すべてで」と言わない
#[test]
fn general_terms_by_one_step() {
    let told = |rule: &str, term: &str| kind(&[rule, term]);
    for (rule, term) in [
        ("a_(1)=1, a_(n+1)=(a_(n))/(a_(n)+1)", "a_(n)=1/n"),
        ("a_(1)=2, a_(n+1)=2-1/(a_(n))", "a_(n)=(n+1)/n"),
        ("a_(1)=1, a_(n+1)=(n)/(n+1)a_(n)", "a_(n)=1/n"),
        ("a_(0)=1, a_(n+1)=2a_(n)+1", "a_(n)=2^(n+1)-1"),
    ] {
        assert!(told(rule, term).contains("どの番号でも同じ（真）"), "{rule} / {term}: {}", told(rule, term));
    }
    assert!(told("a_(1)=1, a_(n+1)=(a_(n))/(a_(n)+1)", "a_(n)=1/(n+1)").contains("違う数列"));
    let hole = told("a_(1)=1, a_(n+1)=a_(n)(n-40)/(n-40)", "a_(n)=1");
    assert!(!hole.contains("（真）"), "{hole}");
}

/// 合成の値 (g∘f)(x) は、∀・∃ の文の中でも g(f(x))
#[test]
fn composed_values_in_statements() {
    let rows = |last: &'static str| ["f(x)=x+1", "g(x)=x^(2)", last];
    judged(true, &rows("@forall(x∈ℝ) (g∘f)(x)=(x+1)^(2)"));
    judged(false, &rows("@forall(x∈ℝ) (g∘f)(x)=(f∘g)(x)"));
    judged(true, &rows("@exists(x∈ℝ) (g∘f)(x)=(f∘g)(x)"));
    judged(false, &rows("@exists(x∈ℝ) (g∘f)(x)=-1"));
}

/// n 乗根の中の指数の和は、いちばん大きい底が決める。漸化式の極限は不動点だけ
#[test]
fn limits_by_the_largest_base_and_fixed_points() {
    judged(true, &["@lim(n,∞) surd(2^(n)+3^(n),n)=3"]);
    judged(false, &["@lim(n,∞) surd(2^(n)+3^(n),n)=5"]);
    judged(true, &["@lim(x,∞) ln(2^(x)+5^(x))/x=ln(5)"]);
    judged(true, &["@lim(x,-∞) (2^(x)+3^(x))^(1/x)=2"]);
    judged(true, &["a_(1)=1, a_(n+1)=sqrt(2+a_(n))", "@lim(n,∞) a_(n)=2"]);
    judged(false, &["a_(1)=1, a_(n+1)=sqrt(2+a_(n))", "@lim(n,∞) a_(n)=3"]);
}

/// 楕円の点から 2 つの焦点までの距離の和（根号の中が、正の式の完全平方）
#[test]
fn distances_to_the_foci() {
    let curve = "P(t)=(5cos(t),3sin(t))";
    judged(true, &[curve, "@forall(t∈ℝ) abs(P(t)-(-4,0))+abs(P(t)-(4,0))=10"]);
    judged(false, &[curve, "@forall(t∈ℝ) abs(P(t)-(-4,0))+abs(P(t)-(4,0))=9"]);
}

/// 床関数の級数は有限個の和（100! の素因数 5 の数）
#[test]
fn whole_parts_of_a_geometric_sequence() {
    judged(true, &["@sum(k,1,∞) floor((100)/(5^(k)))=24"]);
    judged(false, &["@sum(k,1,∞) floor((100)/(5^(k)))=25"]);
}

/// 冪集合の 2^A と、両辺が区間の等式。リストの 2^A は成分ごとの累乗のまま
#[test]
fn power_sets_and_open_rays() {
    judged(true, &["A=⦃1,2⦄", "2^(A)=⦃∅,⦃1⦄,⦃2⦄,⦃1,2⦄⦄"]);
    judged(false, &["A=⦃1,2⦄", "2^(A)=⦃∅,⦃1⦄,⦃2⦄⦄"]);
    judged(true, &["A=⦃1,2,3⦄", "abs(2^(A))=8"]);
    judged(true, &["(0,∞)=(0,∞)"]);
    judged(false, &["(0,∞)=[0,∞)"]);
    judged(true, &["(0,1]=(0,1]"]);
    judged(false, &["(0,1]=(0,1)"]);
    // 画面の A=[1,2] は、x∈[1,2] の集合の形で届く
    for list in ["A=[1,2]", "A=⦃x∣x∈([1,2])⦄"] {
        assert_eq!(kind(&[list, "y=2^(A)x"]), "y = f(x, z) × 2");
    }
}

/// 2 値のエントロピーの最大（導関数が対数の 1 次式）
#[test]
fn entropy_is_largest_at_one_half() {
    let h = "H(p)=-p @logbase(2) p-(1-p)@logbase(2) (1-p)";
    judged(true, &[h, "@forall(p∈(0,1)) H(p)<=1"]);
    judged(true, &[h, "@max(p∈(0,1)) H(p)=1"]);
    judged(false, &[h, "@max(p∈(0,1)) H(p)=2"]);
    not_true(&[h, "@forall(p∈(0,1)) H(p)<1"]);
    judged(true, &["@forall(x∈(0,∞)) x ln(x)>=-1/e"]);
}
