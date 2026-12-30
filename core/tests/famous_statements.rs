//! 名前のある 1 行の定理（$e$ への単調な近づき・立方数の和・$x^n/n!\to0$ など）を、画面が渡す形のまま、真と偽の対で確かめる
#[path = "common/view.rs"]
mod view;

use view::Sheet;

fn kind(row: &str) -> String {
    Sheet::new(&[row]).set("line", true).read(0).map(|l| l.kind).unwrap_or_else(|e| format!("誤り: {e}"))
}

fn check(yes: &[&str], no: &[&str]) {
    for row in yes {
        let k = kind(row);
        assert!(k.starts_with("成り立つ（真）"), "{row}: {k}");
    }
    for row in no {
        let k = kind(row);
        assert!(k.starts_with("成り立たない（偽）"), "{row}: {k}");
    }
}


/// $(1+\frac1n)^n$ は増えながら $e$ に近づき、$(1+\frac1n)^{n+1}$ は減りながら近づく
#[test]
fn powers_that_tend_to_e() {
    check(
        &[
            "@forall(n∈ℕ) (1+1/n)^(n)<e",
            "@forall(n∈ℕ) (1+1/n)^(n+1)>e",
            "@forall(n∈ℕ) (1+1/n)^(n)<(1+1/(n+1))^(n+1)",
            "@forall(x∈(0,∞)) (1+1/x)^(x)<e",
            "@forall(x∈(0,∞)) x ln(1+1/x)<1",
            "@forall(x∈[1,∞)) ln(1+1/x)<1/x",
        ],
        &[
            "@forall(n∈ℕ) (1+1/n)^(n)<2.7",
            "@forall(n∈ℕ) (1+1/n)^(n)>e",
            "@forall(n∈ℕ) (1+1/n)^(n)>(1+1/(n+1))^(n+1)",
            "@forall(x∈(0,∞)) (1+1/x)^(x)>e",
            "@forall(x∈(0,∞)) x ln(1+1/x)<0.9",
        ],
    );
}

/// 和の 2 乗は、帰納法の仮定だけでは決まらないので、和を閉じた形に直す
#[test]
fn squares_of_sums() {
    check(
        &[
            "@forall(n∈ℕ) @sum(k,1,n) k^(3)=(@sum(k,1,n) k)^(2)",
            "@forall(n∈ℕ) (@sum(k,1,n) k)^(2)=(n^(2)(n+1)^(2))/4",
            "@forall(n∈ℕ) (@sum(k,1,n) k)^(2)>=@sum(k,1,n) k^(2)",
        ],
        &[
            "@forall(n∈ℕ) @sum(k,1,n) k^(2)=(@sum(k,1,n) k)^(2)",
            "@forall(n∈ℕ) (@sum(k,1,n) k)^(2)=(n^(2)(n+1)^(2))/4+n-1",
            "@forall(n∈ℕ) (@sum(k,1,n) k)^(2)<=@sum(k,1,n) k^(2)",
        ],
    );
}

/// 範囲の無い ∀x は実数全体（画面の $\forall x\in\mathbb R$ は、この形で届く）
#[test]
fn limits_at_every_real_number() {
    check(
        &[
            "@forall(x) @lim(n,∞) ((x^(n))/(n!))=0",
            "@forall(x) @lim(n,∞) (1+x/n)^(n)=e^(x)",
            "@forall(x) @lim(n,∞) (x/n)=0",
            "@forall(x) @lim(n,∞) ((n x)/(n+1))=x",
            "@forall(x) @lim(n,∞) (sin(n x)/n)=0",
            "@forall(x∈(-1,1)) @lim(n,∞) x^(n)=0",
        ],
        &[
            "@forall(x) @lim(n,∞) (1+x/n)^(n)=e^(-x)",
            "@forall(x) @lim(n,∞) ((n x)/(n+1))=2x",
            "@forall(x) @lim(n,∞) (sin(n x)/n)=1",
            "@forall(x) @lim(n,∞) x^(n)=0",
        ],
    );
    // 振れ幅が縮まない項を、0 に近づくとは言わない
    for row in ["@forall(x) @lim(n,∞) sin(n x)=0", "@forall(x) @lim(n,∞) ((n sin(n x))/(n+1))=0"] {
        let k = kind(row);
        assert!(!k.starts_with("成り立つ（真）"), "{row}: {k}");
    }
}

/// 文字のままの計算が成り立たない、例外の 1 点（主な項の係数が 0 になる所、値の無い所）を見落とさない
#[test]
fn exceptional_points_of_limits() {
    check(
        &[
            "@forall(x∈(0,1]) @lim(n,∞) ((n x)/(1+n x))=1",
            "@forall(x∈(0,∞)) @lim(n,∞) ((n+x)/(n x+1))=1/x",
            "@forall(x) @lim(n,∞) ((n x+1)/(n+x^(2)))=x",
            "@forall(x) @lim(n,∞) sqrt(x^(2)+1/n^(2))=abs(x)",
            "@forall(a∈(0,∞)) @lim(x,a) (1/x)=1/a",
        ],
        &[
            "@forall(x∈[0,1]) @lim(n,∞) ((n x)/(1+n x))=1",
            "@forall(t) @lim(n,∞) ((n t^(2))/(n t^(2)+1))=1",
            "@forall(t∈(-1,1)) @lim(n,∞) (n/(n t+1))=1/t",
            "@forall(t) @lim(n,∞) e^(-n t^(2))=0",
        ],
    );
    // 値の無い所のある等式を、真と言わない
    for row in [
        "@forall(a) @lim(x,a) (1/x)=1/a",
        "@forall(a∈(-1,1)) @lim(x,a) (1/x)=1/a",
        "@forall(t) @lim(n,∞) ((t+1/n)/t)=1",
        "@forall(t) @lim(n,∞) (ln(t)+1/n)=ln(t)",
        "@forall(t) @lim(n,∞) sqrt(t+1/n)=sqrt(t)",
        "@forall(x) @lim(n,∞) ((n x^(2)-n)/(n x-n))=x+1",
    ] {
        let k = kind(row);
        assert!(!k.starts_with("成り立つ（真）"), "{row}: {k}");
    }
}

/// 凸でない集合の反例は、2 点とその中点を全部書く
#[test]
fn midpoints_outside_a_set() {
    let judge = |set: &str| Sheet::new(&[set, "@forall(p∈C) @forall(q∈C) @forall(t∈[0,1]) (1-t)p+t q∈C"]).set("line", true).read(1).map(|l| l.kind).unwrap_or_else(|e| e);
    for set in ["C=⦃(x,y)∣1<=x^(2)+y^(2)<=4⦄", "C=⦃(x,y)∣y<=x^(2)⦄"] {
        let k = judge(set);
        assert!(k.starts_with("成り立たない（偽）") && ["p =", "q =", "t ="].iter().all(|w| k.contains(w)), "{set}: {k}");
    }
    let k = judge("C=⦃(x,y)∣y>=x^(2)⦄");
    assert!(k.starts_with("成り立つ（真）"), "{k}");
}

/// 番号の入った積分の等式。倍精度の丸めで、大きい番号の偽の反例（n = 52 など）を出さない
#[test]
fn integrals_with_an_index() {
    check(
        &[
            "@forall(n∈ℕ) @int(x,0,1)(x^(n))=1/(n+1)",
            "@forall(n∈ℕ) @int(x,0,3)(x^(n))=(3^(n+1))/(n+1)",
            "@forall(n∈ℕ) @int(x,1,2)(n x^(n-1))=2^(n)-1",
        ],
        &["@forall(n∈ℕ) @int(x,0,1)(x^(n))=1/(n+2)", "@forall(n∈ℕ) @int(x,1,2)(x^(n))=(2^(n+1))/(n+1)", "@forall(n∈ℤ) @int(x,1,2)(x^(n))=(2^(n+1)-1)/(n+1)"],
    );
    let k = kind("@forall(n∈ℕ) @int(x,1,2)(x^(n))=(2^(n+1)-1)/(n+1)");
    assert!(!k.starts_with("成り立たない"), "{k}");
}

/// 辺に値の無い点があれば、その点を反例に
#[test]
fn sides_without_a_value() {
    check(
        &["@forall(x∈(1,∞)) (x^(2)-1)/(x-1)=x+1", "@forall(x∈(0,∞)) ln(x^(2))=2ln(x)", "@forall(r∈(1,∞)) @sum(k,0,5) r^(k)=(1-r^(6))/(1-r)"],
        &["@forall(x) x/x=1", "@forall(x) (x^(2)-1)/(x-1)=x+1", "@forall(x) ln(x^(2))=2ln(x)", "@forall(x) tan(x)cos(x)=sin(x)", "@forall(r) @sum(k,0,5) r^(k)=(1-r^(6))/(1-r)"],
    );
    check(
        &["@forall(x∈ℝ) @forall(y∈(0,∞)) (x/y) y=x", "@forall(n∈ℕ) nCr(n,2)=(n(n-1))/2", "@forall(n∈ℕ) nCr(n+1,2)=nCr(n,2)+n"],
        &["@forall(x) @forall(y) (x/y) y=x", "@forall(x) @forall(y) ln(x y)=ln(x)+ln(y)", "@forall(v∈[-∞,∞]×[-∞,∞]) abs(((v)/(abs(v))))=1", "@forall(n∈ℕ) nCr(n+1,2)=nCr(n,2)+n+1"],
    );
    let k = kind("@forall(x) (x^(2)-1)/(x-1)=x+1");
    assert!(k.contains("x = 1") && k.contains("値がありません"), "{k}");
}

/// 差の微分が 0 で 1 点で等しければ、区間の全部で等しい。区間がつながっていなければ使えない
#[test]
fn constant_differences() {
    check(
        &["@forall(x∈(0,∞)) atan(x)+atan(1/x)=π/2", "@forall(x∈(-∞,0)) atan(x)+atan(1/x)=-π/2", "@forall(x∈[-1,1]) asin(x)+acos(x)=π/2", "@forall(x∈(-1,∞)) atan((1-x)/(1+x))=π/4-atan(x)"],
        &["@forall(x∈(-∞,0)) atan(x)+atan(1/x)=π/2", "@forall(x) atan((1-x)/(1+x))=π/4-atan(x)", "@forall(x∈[-1,1]) asin(x)+acos(x)=π"],
    );
}

/// 逆三角関数の等式（差の導関数が 0）・0 以上の 2 つの数の不等式・分母の 0 で切れる方程式・「p は素数」を仮定に書いた文
#[test]
fn constant_gaps_quadrants_poles_and_prime_letters() {
    for row in [
        "@forall(x) 2atan(e^x)-pi/2=atan(sinh(x))",
        "@forall(x) atan(e^x)+atan(e^(-x))=pi/2",
        "@forall(t) 2atan(tanh(t/2))=atan(sinh(t))",
        "@forall(x) @forall(y) @forall(z) ln(1+abs(x-z))≤ln(1+abs(x-y))+ln(1+abs(y-z))",
        "@forall(x) @forall(y) @forall(z) 1-e^(-abs(x-z))≤1-e^(-abs(x-y))+1-e^(-abs(y-z))",
        "@forall(s∈[0,∞)) @forall(t∈[0,∞)) e^(s+t)≥e^s+e^t-1",
        "@forall(s∈[0,∞)) @forall(t∈[0,∞)) ln(1+s+t)≤ln(1+s)+t",
        "@exists(x) (x^2+1)/x=2",
        "@exists(x) (x^2-1)/(x-1)=3",
        "@exists(x) (e^x)/x=3",
        "@forall(p) (isprime (p)=1⇒p≥2)",
        "@exists(p) (isprime (p)=1∧p<3)",
    ] {
        let kind = Sheet::new(&[row]).set("line", true).kind(0);
        assert!(kind.starts_with("成り立つ（真）"), "{row}: {kind}");
    }
    for row in [
        "@forall(x) 2atan(e^x)-pi/2=atan(sinh(2x))",
        "@forall(x) atan(e^x)+atan(e^(-x))=pi/3",
        "@forall(x) @forall(y) @forall(z) ln(1+abs(x-z)^2)≤ln(1+abs(x-y)^2)+ln(1+abs(y-z)^2)",
        "@forall(s∈[0,∞)) @forall(t∈[0,∞)) e^(s+t)≥e^s+e^t",
        "@forall(s∈[0,∞)) @forall(t∈[0,∞)) ln(1+s+t)≤ln(1+s)+t/2",
        "@exists(x) 1/x=0",
        "@exists(x) (x^2+1)/x=1",
        // 分子の解 x = 1 では、分母も 0
        "@exists(x) (x^2-1)/(x-1)=2",
        "@exists(x) (e^x)/x=1",
        "@forall(p) (isprime (p)=1⇒p≥3)",
        "@exists(p) (isprime (p)=1∧p<2)",
    ] {
        let kind = Sheet::new(&[row]).set("line", true).kind(0);
        assert!(kind.starts_with("成り立たない（偽）"), "{row}: {kind}");
    }
}

/// 指数法則・ド・モアブルの定理・正の数の平均の不等式・1 点を抜いた対数の底・極限の後ろに残った文字
#[test]
fn laws_every_textbook_starts_with() {
    let positive = |v: &str, s: &str| v.chars().map(|c| format!("@forall({c}∈(0,∞)) ")).collect::<String>() + s;
    let mut good: Vec<String> = [
        "@forall(m∈ℕ) @forall(n∈ℕ) @forall(a) a^(m)*a^(n)=a^(m+n)",
        "@forall(n∈ℕ) @forall(a) @forall(b) (a b)^(n)=a^(n)*b^(n)",
        "@forall(n∈ℤ) @forall(x) (cos(x)+i*sin(x))^(n)=cos(n x)+i*sin(n x)",
        "@forall(n∈ℕ) @forall(x) (e^(i x))^(n)=e^(i n x)",
        "@lim(n,∞) sqrt(n^2+n)-n=1/2",
        "@lim(n,∞) n-sqrt(n^2+n)=-1/2",
        "@lim(n,∞) 1/n+@lim(n,∞) n/(n+1)=1",
    ]
    .map(String::from)
    .into();
    good.extend([
        positive("abc", "(a+b+c)/3≥surd(abc,3)"),
        positive("abc", "a/(b+c)+b/(c+a)+c/(a+b)≥3/2"),
        positive("abc", "(a+b+c)*(1/a+1/b+1/c)≥9"),
        positive("abc", "((a≠1)∧(b≠1))⇒ @logbase(a) b * @logbase(b) c = @logbase(a) c"),
    ]);
    for row in &good {
        let kind = Sheet::new(&[row]).set("line", true).kind(0);
        assert!(kind.starts_with("成り立つ（真）"), "{row}: {kind}");
    }
    let mut bad: Vec<String> = [
        "@forall(m∈ℕ) @forall(n∈ℕ) @forall(a) a^(m)*a^(n)=a^(m n)",
        "@forall(n∈ℕ) @forall(a) @forall(b) (a+b)^(n)=a^(n)+b^(n)",
        "@forall(n∈ℕ) @forall(x) (cos(x)+i*sin(x))^(n)=cos(n x)-i*sin(n x)",
        "@lim(n,∞) sqrt(n^2+n)-n=0",
    ]
    .map(String::from)
    .into();
    bad.extend([positive("abc", "a/(b+c)+b/(c+a)+c/(a+b)≥8/5"), positive("ab", "((a≠1)∧(b≠1))⇒ @logbase(a) b = @logbase(b) a")]);
    for row in &bad {
        let kind = Sheet::new(&[row]).set("line", true).kind(0);
        assert!(kind.starts_with("成り立たない（偽）"), "{row}: {kind}");
    }
}
