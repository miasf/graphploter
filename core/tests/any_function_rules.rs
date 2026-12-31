//! 決めていない関数の微分の公式（積・商・合成・ライプニッツ・ダランベールの解）。どの関数でも成り立つ行と、少しだけ違う行（反例つき）。
//! 前は $f(x-2t)$ を定数との積と読んで、$\partial_t^2f(x-2t)=\partial_x^2f(x-2t)$ を「真」としていた

#[path = "common/view.rs"]
mod view;

use view::Sheet;

fn kind(lines: &[&str]) -> String {
    match Sheet::new(lines).set("line", true).read(lines.len() - 1) {
        Ok(l) => l.kind,
        Err(e) => format!("誤り: {e}"),
    }
}

fn check(want: &str, rows: &[&[&str]]) {
    let bad: Vec<String> = rows.iter().map(|r| (r, kind(r))).filter(|(_, k)| !k.starts_with(want)).map(|(r, k)| format!("{r:?}: {k}")).collect();
    assert!(bad.is_empty(), "{want} のはず:\n{}", bad.join("\n"));
}

#[test]
fn rules_for_any_function() {
    check(
        "成り立つ（真）",
        &[
            &["(fg)'=f'g+fg'"],
            &["(f(x)g(x))'=f'(x)g(x)+f(x)g'(x)"],
            &["@diff(x) (f(x)g(x))=f'(x)g(x)+f(x)g'(x)"],
            &["@diff(x) ((f(x))/(g(x)))=((f'(x)g(x)-f(x)g'(x))/(g(x)^(2)))"],
            &["(((f)/(g)))'=((f'g-fg')/(g^(2)))"],
            &["@diff(x) f(g(x))=f'(g(x))g'(x)"],
            &["@diff(x) f(x^(2))=2xf'(x^(2))"],
            &["@diff(x,2) f(2x)=4f''(2x)"],
            &["(fg)''=f''g+2f'g'+fg''"],
            &["@diff(x) f(x)^(3)=3f(x)^(2)f'(x)"],
            &["@diff(x) e^(f(x))=f'(x)e^(f(x))"],
            &["@diff(x) ln f(x)=((f'(x))/(f(x)))"],
            &["@diff(x) sin (f(x))= cos (f(x))f'(x)"],
            &["@diff(t,2) f(x-2t)=4 @diff(x,2) f(x-2t)"],
            &["@diff(t,2) f(x-ct)=c^(2) @diff(x,2) f(x-ct)"],
            &["@diff(t) f(x-2t)=-2f'(x-2t)"],
            &["@forall(x) @forall(t) @diff(t,2) ((f(x-t)+f(x+t))/(2))= @diff(x,2) ((f(x-t)+f(x+t))/(2))"],
            &["u(x,t)=f(x-2t)+g(x+2t)", "@diff(t,2) u =4 @diff(x,2) u"],
            &["u(x,t)=f(x-2t)+g(x+2t)", "u_(tt)=4u_(xx)"],
            &["u(x,t)=f(x-2t)+g(x+2t)", "@forall(x) @forall(t) u_(tt)(x,t)=4u_(xx)(x,t)"],
            &["u(x,t)=f(x-2t)", "u_(t)+2u_(x)=0"],
            &["z=f(x^(2)+y^(2))", "y @diff(x) z -x @diff(y) z =0"],
            &["y @diff(x) f(x^(2)+y^(2))=x @diff(y) f(x^(2)+y^(2))"],
            &["z=xf(((y)/(x)))", "x @diff(x) z +y @diff(y) z =z"],
            &["h(x)=f(x)g(x)", "h'(x)=f'(x)g(x)+f(x)g'(x)"],
            &["@diff(x,2) f(x)=f''(x)"],
        ],
    );
}

#[test]
fn wrong_rules_get_an_example() {
    check(
        "一般には成り立たない（偽）。反例: ",
        &[
            &["(fg)'=f'g'"],
            &["@diff(x) (f(x)g(x))=f'(x)g'(x)"],
            &["@diff(x) ((f(x))/(g(x)))=((f'(x)g(x)+f(x)g'(x))/(g(x)^(2)))"],
            &["@diff(x) f(g(x))=f'(g(x))"],
            &["@diff(x) f(x^(2))=f'(x^(2))"],
            &["@diff(x,2) f(2x)=2f''(2x)"],
            &["(fg)''=f''g+f'g'+fg''"],
            &["@diff(t,2) f(x-2t)= @diff(x,2) f(x-2t)"],
            &["@diff(t) f(x-2t)=2f'(x-2t)"],
            &["@forall(x) @forall(t) @diff(t,2) ((f(x-2t)+f(x+2t))/(2))= @diff(x,2) ((f(x-2t)+f(x+2t))/(2))"],
            &["u(x,t)=f(x-2t)+g(x+2t)", "@diff(t,2) u = @diff(x,2) u"],
            &["u(x,t)=f(x-2t)+g(x+2t)", "u_(tt)=2u_(xx)"],
            &["u(x,t)=f(x-2t)", "u_(t)-2u_(x)=0"],
            &["z=f(x^(2)+y^(2))", "y @diff(x) z +x @diff(y) z =0"],
            &["z=xf(((y)/(x)))", "x @diff(x) z +y @diff(y) z =2z"],
            &["h(x)=f(x)g(x)", "h'(x)=f'(x)g'(x)"],
        ],
    );
}

/// 関数を求める方程式かもしれない等式に、公式としての真偽を言わない
#[test]
fn equations_for_a_function() {
    for row in ["f'(x)=2f(x)", "@diff(x) f(x)=2f(x)", "@diff(x) (x^(2)f'(x))=-f(x)", "u'(t)=-2u(t), u(0)=1"] {
        let k = kind(&[row]);
        assert!(!k.starts_with("一般には") && !k.starts_with("成り立つ"), "{row}: {k}");
    }
    // 決めた関数は、その関数で比べる
    assert!(kind(&["f(x)=x^(2)", "g(x)=x", "(fg)'=f'g+fg'"]).starts_with("成り立つ（真）"));
}

/// 定積分の公式（端の入れ替え・線形性・基本定理・部分積分・置換・くり返しの積分）。前は $\int_{-a}^af(x)\,dx=0$ を、f を定数と読んで「真」としていた
#[test]
fn integral_laws() {
    check(
        "成り立つ（真）",
        &[
            &["@int(x,a,b)(f(x)) =- @int(x,b,a)(f(x))"],
            &["@int(x,a,b)(f(x)) = @int(x,a,c)(f(x)) + @int(x,c,b)(f(x))"],
            &["@int(x,a,b)((2f(x)-3g(x))) =2 @int(x,a,b)(f(x)) -3 @int(x,a,b)(g(x))"],
            &["@int(x,a,b)(f'(x)) =f(b)-f(a)"],
            &["@int(x,a,b)(f'(x)) = @evaldiff(f(x),a,b)"],
            &["@int(x,a,b)(f(x)g'(x)) = @evaldiff(f(x)g(x),a,b) - @int(x,a,b)(f'(x)g(x))"],
            &["@int(x,a,b)(f'(x)g(x)) + @int(x,a,b)(f(x)g'(x)) =f(b)g(b)-f(a)g(a)"],
            &["@int(x,a,b)(f(g(x))g'(x)) = @int(u,g(a),g(b))(f(u))"],
            &["@int(x,0,1)(f(1-x)) = @int(x,0,1)(f(x))"],
            &["@int(x,a,b)(f(a+b-x)) = @int(x,a,b)(f(x))"],
            &["@int(x,-a,a)(f(x)) = @int(x,0,a)((f(x)+f(-x)))"],
            &["@int(x,0,1)(f(2x)) =((1)/(2)) @int(x,0,2)(f(x))"],
            &["@int(x,0,1)(2xf(x^(2))) = @int(x,0,1)(f(x))"],
            &["@diff(x) @int(t,a,x)(f(t)) =f(x)"],
            &["@diff(x) @int(t,x,b)(f(t)) =-f(x)"],
            &["@diff(x) @int(t,0,x^(2))(f(t)) =2xf(x^(2))"],
            &["@diff(x) @int(t,x,x^(2))(f(t)) =2xf(x^(2))-f(x)"],
            &["@int(x,a,b)(f(x)f'(x)) =((f(b)^(2)-f(a)^(2))/(2))"],
            &["@intset((x,y),0<=x<=1,0<=y<=1; {d_x},{d_y})(f(x)f(y)) =( @int(x,0,1)(f(x)) )^(2)"],
            &["@intset((x,y),0<=x<=1,0<=y<=1; {d_x},{d_y})(f(x)g(y)) = @int(x,0,1)(f(x)) @int(y,0,1)(g(y))"],
            &["@forall(a) @forall(b) @int(x,a,b)(f'(x)) =f(b)-f(a)"],
            &["@int(y,0,1)(@int(x,0,1)(f(x)g(y))) = @int(t,0,1)(f(t)) @int(t,0,1)(g(t))"],
        ],
    );
    check(
        "一般には成り立たない（偽）。反例: ",
        &[
            &["@int(x,a,b)(f(x)) = @int(x,b,a)(f(x))"],
            &["@int(x,a,b)(f(x)) = @int(x,a,c)(f(x)) + @int(x,b,c)(f(x))"],
            &["@int(x,a,b)((2f(x)-3g(x))) =2 @int(x,a,b)(f(x)) +3 @int(x,a,b)(g(x))"],
            &["@int(x,a,b)(f(x)g(x)) = @int(x,a,b)(f(x)) @int(x,a,b)(g(x))"],
            &["@int(x,a,b)(f'(x)) =f(a)-f(b)"],
            &["@int(x,a,b)(f(x)g'(x)) = @evaldiff(f(x)g(x),a,b) + @int(x,a,b)(f'(x)g(x))"],
            &["@int(x,a,b)(f(g(x))g'(x)) = @int(u,a,b)(f(u))"],
            &["@int(x,0,1)(f(1-x)) =- @int(x,0,1)(f(x))"],
            &["@int(x,-a,a)(f(x)) =0"],
            &["@int(x,-a,a)(f(x)) =2 @int(x,0,a)(f(x))"],
            &["@int(x,0,1)(f(2x)) =2 @int(x,0,2)(f(x))"],
            &["@diff(x) @int(t,0,x^(2))(f(t)) =f(x^(2))"],
            &["@intset((x,y),0<=x<=1,0<=y<=1; {d_x},{d_y})(f(x)g(y)) = @int(x,0,1)(f(x)g(x))"],
            &["@int(y,0,1)(@int(x,0,1)(f(x+y))) = @int(x,0,1)(f(x))"],
            &["@int(y,0,1)(@int(x,0,1)(f(x)g(y))) = @int(t,0,1)(f(t)g(t))"],
        ],
    );
}

/// 決めていない $f(k)$ を、積 $f\cdot k$ と読んで真偽を言わない
#[test]
fn values_are_not_products() {
    assert!(Sheet::new(&["f(0)=0"]).set("line", true).read(0).is_err());
    let sum = |right: &str| kind(&[&format!("@sum(k,1,n) f(k)={right}")]);
    assert!(sum("((n(n+1))/(2))f(1)").contains("（偽）"));
    assert!(kind(&["@sum(k,1,n) (f(k)-f(k-1))=f(n)-f(0)"]).starts_with("成り立つ（真）"));
    assert!(kind(&["@sum(k,1,n) (f(k)-f(k-1))=f(n)-f(1)"]).contains("（偽）"));
    // 括弧の無い f もあれば、数の文字
    assert!(kind(&["f(a+b)=fa+fb"]).starts_with("成り立つ（真）"));
}

/// $f,g$ 以外の名前も、$p(x)$・$p(0)$ の形でだけ使っていれば関数。$a(b+c)=ab+ac$ の a は数の文字
#[test]
fn other_names() {
    for row in [
        "@int(t,a,b)(s'(t)) =s(b)-s(a)",
        "@sum(k,1,n) (p(k)+q(k))= @sum(k,1,n) p(k)+ @sum(k,1,n) q(k)",
        "@diff(x) (p(x)q(x))=p'(x)q(x)+p(x)q'(x)",
        "(uv)'=u'v+uv'",
        "(((u)/(v)))'=((u'v-uv')/(v^(2)))",
        "(cf)'=cf'",
        "(af+bg)'=af'+bg'",
        "(uvw)'=u'vw+uv'w+uvw'",
        "@diff(t) (((1)/(2))mv(t)^(2))=mv(t)v'(t)",
        "@diff(t) (r(t)^(2))=2r(t)r'(t)",
        "a(b+c)=ab+ac",
        "a(b-c)+b(c-a)+c(a-b)=0",
        "f(a+b)=fa+fb",
        "phi (12)=4",
        "@sum(k,1,n) k(k+1)=((n(n+1)(n+2))/(3))",
        "m(a+b)-n(a+b)=(m-n)(a+b)",
        "p(1-p)=p-p^(2)",
    ] {
        let k = kind(&[row]);
        assert!(k.contains("（真）"), "{row}: {k}");
    }
    for row in [
        "@int(t,-a,a)(v(t)) =0",
        "@int(x,-a,a)(p(x)) =0",
        "@int(x,-a,a)(P(x)) =0",
        "@int(t,a,b)(s'(t)) =s(a)-s(b)",
        "@sum(k,1,n) p(k)=((n(n+1))/(2))p(1)",
        "@diff(x) (p(x)q(x))=p'(x)q'(x)",
        "(uv)'=u'v'",
        "(((u)/(v)))'=((u'v+uv')/(v^(2)))",
        "(af+bg)'=af'-bg'",
        "phi (12)=5",
    ] {
        let k = kind(&[row]);
        assert!(k.contains("（偽）"), "{row}: {k}");
    }
    assert!(kind(&["@sum(k,1,n) p(k)=((n(n+1))/(2))p(1)"]).contains("p(2) = 7"));
    // H(x) は階段関数
    assert!(kind(&["@diff(x) H(x-2)= dirac (x-2)"]).contains("（真）"));
}

/// 差分の公式（$f$・$a_n$ は決めていない）。$\sum_{k=a}^{b-1}\Delta f(k)=f(b)-f(a)$ は、番号をずらして a=1 とし、b についての帰納法
#[test]
fn differences_of_any_sequence() {
    let judged = |yes: bool, rows: &[&str]| {
        for row in rows {
            let k = kind(&[row]);
            assert!(k.contains(if yes { "（真）" } else { "（偽）" }), "{row}: {k}");
        }
    };
    judged(true, &[
        "@lap f(n)=f(n+1)-f(n)",
        "@grad f(n)=f(n)-f(n-1)",
        "@lap a_(n)=a_(n+1)-a_(n)",
        "@findiff(2) f(n)=f(n+2)-2f(n+1)+f(n)",
        "@lap (f(n)g(n))=f(n+1) @lap g(n)+g(n) @lap f(n)",
        "@lap (a_(n)b_(n))=a_(n+1) @lap b_(n)+b_(n) @lap a_(n)",
        "@sum(k,a,b-1) @lap f(k)=f(b)-f(a)",
        "@sum(k,m,n)(a_(k+1)-a_(k))=a_(n+1)-a_(m)",
        "@sum(k,a,b-1) f(k) @lap g(k)=f(b)g(b)-f(a)g(a)- @sum(k,a,b-1) g(k+1) @lap f(k)",
    ]);
    judged(false, &[
        "@lap f(n)=f(n)-f(n-1)",
        "@findiff(2) f(n)=f(n+2)-f(n+1)+f(n)",
        "@lap (f(n)g(n))=f(n) @lap g(n)+g(n) @lap f(n)",
        "@sum(k,a,b-1) @lap f(k)=f(b)-f(a+1)",
        "@sum(k,a,b-1) f(k) @lap g(k)=f(b)g(b)-f(a)g(a)- @sum(k,a,b-1) g(k) @lap f(k)",
    ]);
}
