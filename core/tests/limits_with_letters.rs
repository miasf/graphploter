//! 文字・決めていない関数・積分の入った極限の等式と、最後の項で決まる並び $2+4+\cdots+2^n$。
//! 前は $\lim_{h\to0}\frac1h(f(x+h)-f(x))$ の $\frac10\cdot0$ を 0 とし、$a^x$ の a に負の数を入れて「偽」としていた

#[path = "common/view.rs"]
mod view;

use view::Sheet;

fn kind(line: &str) -> String {
    match Sheet::new(&[line]).set("line", true).read(0) {
        Ok(l) => l.kind,
        Err(e) => format!("誤り: {e}"),
    }
}

fn check(want: &str, rows: &[&str]) {
    let bad: Vec<String> = rows.iter().map(|r| (r, kind(r))).filter(|(_, k)| !k.contains(want)).map(|(r, k)| format!("{r}: {k}")).collect();
    assert!(bad.is_empty(), "{want} のはず:\n{}", bad.join("\n"));
}

#[test]
fn limits_that_hold() {
    check(
        "（真）",
        &[
            "@lim(x,0) ((sin x)/(x))=1",
            "@lim(x,0) ((1- cos x)/(x^(2)))=((1)/(2))",
            "@lim(x,0) ((tan x-x)/(x^(3)))=((1)/(3))",
            "@lim(x,0) ((sin x-x)/(x^(3)))=-((1)/(6))",
            "@lim(x,0) ((e^(x)-1)/(x))=1",
            "@lim(x,0) ((a^(x)-1)/(x))= ln a",
            "@lim(x,0) ((ln (1+x))/(x))=1",
            "@lim(x,0) (1+x)^(1/x)=e",
            "@lim(x,0) (1+ax)^(1/x)=e^(a)",
            "@lim(x,∞) (1+((a)/(x)))^(bx)=e^(ab)",
            "@lim(x,0) (((1+x)^(a)-1)/(x))=a",
            "@lim(x,∞) ((ln x)/(x^(a)))=0",
            "@forall(a∈(0,∞)) @lim(x,∞) ((ln x)/(x^(a)))=0",
            "@forall(a∈(0,∞)) @lim(x,∞) x^(a)e^(-x)=0",
            "@lim(x,∞) x^(1/x)=1",
            "@lim(x,0,1) x^(x)=1",
            "@lim(x,0,1) x ln x=0",
            "@forall(a∈(0,∞)) @lim(x,0,1) x^(a) ln x=0",
            "@lim(x,a) ((x^(n)-a^(n))/(x-a))=na^(n-1)",
            "@lim(x,a) ((sin x- sin a)/(x-a))= cos a",
            "@lim(h,0) ((sin (x+h)- sin x)/(h))= cos x",
            "@lim(h,0) ((sqrt(x+h)- sqrt(x))/(h))=((1)/(2 sqrt(x)))",
            "@lim(h,0) ((((1)/(x+h))-((1)/(x)))/(h))=-((1)/(x^(2)))",
            "@lim(x,∞) ( sqrt(x^(2)+x)-x)=((1)/(2))",
            "@lim(x,∞) ( sqrt(x^(2)+ax)- sqrt(x^(2)+bx))=((a-b)/(2))",
            "@lim(x,-∞) ((x)/(sqrt(x^(2)+1)))=-1",
            "@lim(x,0) x sin ((1)/(x))=0",
            "@lim(x,∞) x sin ((1)/(x))=1",
            "@lim(x,0) ((sin ax)/(sin bx))=((a)/(b))",
            "@lim(x,0) ((arctan x)/(x))=1",
            "@lim(x,0) ((x- arctan x)/(x^(3)))=((1)/(3))",
            "@lim(x,1) ((x^(m)-1)/(x^(n)-1))=((m)/(n))",
            "@lim(x,0) (((1)/(sin x))-((1)/(x)))=0",
            "@lim(x,0) (((1)/(x^(2)))-((1)/(sin ^(2)x)))=-((1)/(3))",
            "@lim(x,0) ( cos x)^(1/x^(2))=e^(-1/2)",
            "@lim(x,((pi)/(2))) ( sin x)^(tan x)=1",
            "@lim(n,∞) surd(n,n)=1",
            "@lim(n,∞) ((n!)/(n^(n)))=0",
            "@lim(n,∞) ((surd(n!,n))/(n))=((1)/(e))",
            "@lim(n,∞) ((a^(n))/(n!))=0",
            "@lim(n,∞) n( surd(a,n)-1)= ln a",
            "@lim(n,∞) @sum(k,1,n) ((1)/(n+k))= ln 2",
            "@lim(n,∞) ((1)/(n)) @sum(k,1,n) sin ((k pi)/(n))=((2)/(pi))",
            "@lim(n,∞) ((n!)/(sqrt(2 pi n)(n/e)^(n)))=1",
            "@lim(n,∞) cos ((x)/(2)) cos ((x)/(4))… cos ((x)/(2^(n)))=((sin x)/(x))",
            "@lim(n,∞) @prod(k,1,n) cos ((x)/(2^(k)))=((sin x)/(x))",
            "@lim(x,0) ((1)/(x)) @int(t,0,x)(cos t^(2)) =1",
            "@lim(x,0) ((@int(t,0,x)(sin t^(2)))/(x^(3)))=((1)/(3))",
            "@lim(h,0) ((1)/(h))(f(x+h)-f(x))=f'(x)",
            "@lim(h,0) (f(x+h)-f(x))h^(-1)=f'(x)",
            "@lim(h,0) (((f(x+h))/(h))-((f(x))/(h)))=f'(x)",
            "@lim(h,0) ((sin h)/(h))f(x+h)=f(x)",
            "@lim(x,a) ((sqrt(x)- sqrt(a))/(x-a))=((1)/(2 sqrt(a)))",
            "1+4+…+n^(2)=((n(n+1)(2n+1))/(6))",
            "2+4+…+2^(n)=2^(n+1)-2",
            "2+4+…+2n=n(n+1)",
        ],
    );
}

#[test]
fn limits_that_fail() {
    check(
        "（偽）",
        &[
            "@lim(x,∞) (1+((a)/(x)))^(bx)=e^(a+b)",
            "@lim(x,a) ((x^(n)-a^(n))/(x-a))=na^(n)",
            "@lim(x,0) x sin ((1)/(x))=1",
            "@lim(h,0) ((1)/(h))(f(x+h)-f(x))=0",
            "@lim(x,a) (x-a)((1)/(x-a))=0",
            "@lim(x,0) ((1)/(x)) @int(t,0,x)(e^(-t^(2))) =0",
            "@lim(x,a) ((sqrt(x)- sqrt(a))/(x-a))=((1)/(sqrt(a)))",
            "2+4+…+2^(n)=2^(n+1)",
        ],
    );
}

/// 広義積分の書き方 $\lim_{\varepsilon\to+0}\int_\varepsilon^1$ を、代入で「偽」としない
#[test]
fn improper_integrals_by_limits() {
    check(
        "（真）",
        &["@int(x,0,1)(((1)/(sqrt(x)))) = @lim({varepsilon},0,1) @int(x,{varepsilon},1)(((1)/(sqrt(x))))", "@lim(t,0) @int(x,t,1)(x) =((1)/(2))", "@lim(h,0,1) ((f(x+h)-f(x))/(h))=f'(x)"],
    );
    let k = kind("@lim(t,0,1) @int(x,t,1)(ln x) =-1");
    assert!(!k.contains("（偽）"), "{k}");
}

/// 微分できない点・決まらない極限・関数の値を、代入で済ませない
#[test]
fn undecided_limits() {
    for row in [
        "@lim(h,0) ((f(x+h)-f(x))/(abs(h)))=f'(x)",
        "@lim(h,0) ((f(x+h)-f(x))/(h^(2)))=f''(x)",
        "@lim(x,a) f(x) floor(x)=f(a) floor(a)",
        "@lim(x,a) ((abs(x)- abs(a))/(x-a))=1",
        "@lim(h,0) f(2x+h)=2f(x)",
    ] {
        let k = kind(row);
        assert!(!k.contains("（真）") && !k.contains("（偽）"), "{row}: {k}");
    }
    // 相乗平均は、a, b > 0 と範囲を言って真
    let k = kind("@lim(x,0) (((a^(x)+b^(x))/(2)))^(1/x)= sqrt(ab)");
    assert!(k.contains("（真）") && k.contains("a > 0、b > 0"), "{k}");
}

/// 決めていない大文字 2 つの積は行列。積の順を変えた極限を、数の極限と読んで「真」としない
#[test]
fn capital_letters_keep_their_order() {
    check("（真）", &["@lim(t,0) (((X+tH)^(2)-X^(2))/(t))=XH+HX", "@lim(t,0) (((P+tQ)^(2)-P^(2))/(t))=PQ+QP", "@lim(t,0) (((x+th)^(2)-x^(2))/(t))=2xh"]);
    check("（偽）", &["@lim(t,0) (((X+tH)^(2)-X^(2))/(t))=2XH", "@lim(t,0) (((A+tB)^(2)-A^(2))/(t))=2AB"]);
    // 数と読んだ公式には、断りを付ける
    check("A・B が数なら成り立ちますが、行列なら", &["(A+B)^(2)=A^(2)+2AB+B^(2)"]);
}

/// 数の点での値だけの等式は、f への条件（どの f でも成り立つかの文ではない）
#[test]
fn a_value_at_a_point_is_a_condition() {
    check("誤り", &["@lim(h,0) ((f(1+h)-f(1))/(h))=2"]);
    check("（真）", &["@lim(h,0) ((f(1+h)-f(1))/(h))=f'(1)"]);
}

/// 偽の説明に出す左右の値は、厳密な差と合う（前は $\gamma$ の 14 桁目を違えて「左 0.57721566490152…」）
#[test]
fn shown_values_agree_with_the_exact_difference() {
    let k = kind("@lim(n,∞) ( @sum(k,1,n) ((1)/(k))- ln n)=0.5772156649015329");
    assert!(k.contains("（偽）") && k.contains("×10⁻¹⁷") && k.contains("左 0.57721566490153") && !k.contains("0.57721566490152"), "{k}");
}
