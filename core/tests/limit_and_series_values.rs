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
