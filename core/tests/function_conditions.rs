//! 決めていない関数の公式を、条件の行 $f'=g$・$f''(x)=-f(x)$・$F'(x)=f(x)$ の下で読む。合成 $(f\circ g)'$・$(f(ax+b))'$ と、教科書の不定積分の表。
//! 前は、条件の行を見ずに $(f^2+g^2)'=0$ を「一般には偽」とし、$\int2xe^{x^2}dx=e^{x^2}+C$ を、大きな値の丸めを跳びと数えて「偽」としていた

#[path = "common/view.rs"]
mod view;

use view::Sheet;

fn kind(lines: &[&str]) -> String {
    match Sheet::new(lines).set("line", true).read(lines.len() - 1) {
        Ok(l) => l.kind,
        Err(e) => format!("誤り: {e}"),
    }
}

fn check(good: bool, rows: &[&[&str]]) {
    let right = |k: &str| if good { k.starts_with("成り立つ（真）") || k.contains("（真）") } else { k.contains("（偽）") };
    let bad: Vec<String> = rows.iter().map(|r| (r, kind(r))).filter(|(_, k)| !right(k)).map(|(r, k)| format!("{r:?}: {k}")).collect();
    assert!(bad.is_empty(), "{} のはず:\n{}", if good { "真" } else { "偽" }, bad.join("\n"));
}

#[test]
fn rules_that_hold() {
    check(
        true,
        &[
            &["A(x)= @int(t,0,x)(f(t))", "A'(x)=f(x)"],
            &["A(x)= @int(t,0,x)(f(t))", "A(0)=0"],
            &["p(x)=f(x)^(2)", "p'(x)=2f(x)f'(x)"],
            &["( sqrt(f))'=((f')/(2 sqrt(f)))"],
            &["(((1)/(f)))'=-((f')/(f^(2)))"],
            &["(f∘g)'(x)=f'(g(x))g'(x)"],
            &["(f∘g∘h)'(x)=f'(g(h(x)))g'(h(x))h'(x)"],
            &["(fgh)'=f'gh+fg'h+fgh'"],
            &["(f^(g))'=f^(g)(g' ln f+((gf')/(f)))"],
            &["( arctan f)'=((f')/(1+f^(2)))"],
            &["(f^(n))'=nf^(n-1)f'"],
            &["@diff(x) (xf(x))=f(x)+xf'(x)"],
            &["@diff(x,2) (xf(x))=2f'(x)+xf''(x)"],
            &["@diff(x) (f(x)g'(x)-f'(x)g(x))=f(x)g''(x)-f''(x)g(x)"],
            &["(e^(x)f(x))'=e^(x)(f(x)+f'(x))"],
            &["(e^(-ax)f(x))'=e^(-ax)(f'(x)-af(x))"],
            &["(f(ax+b))'=af'(ax+b)"],
            &["@int(x)(f'(x)) =f(x)+C"],
            &["@int(x)(f'(x)g(x)) =f(x)g(x)- @int(x)(f(x)g'(x))"],
            &["F'(x)=f(x)", "@int(x)(f(g(x))g'(x)) =F(g(x))+C"],
            &["@int(x)(((f'(x))/(f(x)))) = ln abs(f(x))+C"],
            &["@int(x)(f(x)f'(x)) =((f(x)^(2))/(2))+C"],
            &["@int(x)(e^(x)(f(x)+f'(x))) =e^(x)f(x)+C"],
            &["@int(x)(cf(x)) =c @int(x)(f(x))"],
            &["@int(x)((f(x)+g(x))) = @int(x)(f(x)) + @int(x)(g(x))"],
            &["f'(x)=g(x)", "g'(x)=-f(x)", "(f(x)^(2)+g(x)^(2))'=0"],
            &["f'=g", "g'=-f", "(f^(2)+g^(2))'=0"],
            &["F'(x)=f(x)", "@diff(x) F(g(x))=f(g(x))g'(x)"],
            &["F'(x)=f(x)", "@int(x,a,b)(f(x)) =F(b)-F(a)"],
            &["F'(x)=f(x)", "@int(x,a,b)(f(g(x))g'(x)) =F(g(b))-F(g(a))"],
            &["f''(x)=-f(x)", "@diff(x) (f(x)^(2)+f'(x)^(2))=0"],
            &["f'(x)=2f(x)", "@diff(x) (e^(-2x)f(x))=0"],
            &["f'(x)=f(x)(1-f(x))", "f''(x)=f(x)(1-f(x))(1-2f(x))"],
            &["(f(2t))'=2f'(2t)"],
            &["(f∘g)'=(f'∘g)g'"],
            &["@int(x)(2xe^(x^(2))) =e^(x^(2))+C"],
            &["f'(x)=g(x)", "@int(x)(f(x)g(x)) =((f(x)^(2))/(2))+C"],
            &["f''+f=0", "(f^(2)+f'^(2))'=0"],
            &["@lap f=0", "@div (f @grad g-g @grad f)=f @lap g-g @lap f"],
        ],
    );
}

#[test]
fn rules_that_fail() {
    check(
        false,
        &[
            &["A(x)= @int(t,0,x)(f(t))", "A'(x)=f'(x)"],
            &["p(x)=f(x)^(2)", "p'(x)=2f(x)"],
            &["(((1)/(f)))'=((f')/(f^(2)))"],
            &["(f∘g)'(x)=f'(x)g'(x)"],
            &["(fgh)'=f'g'h'"],
            &["(f^(n))'=nf^(n-1)"],
            &["@diff(x,2) (xf(x))=f'(x)+xf''(x)"],
            &["(e^(-ax)f(x))'=e^(-ax)(f'(x)+af(x))"],
            &["(f(ax+b))'=f'(ax+b)"],
            &["@int(x)(f'(x)g(x)) =f(x)g(x)+ @int(x)(f(x)g'(x))"],
            &["@int(x)(f(x)f'(x)) =f(x)^(2)+C"],
            &["@int(x)(f(x)g(x)) = @int(x)(f(x)) @int(x)(g(x))"],
            &["f'(x)=g(x)", "g'(x)=-f(x)", "(f(x)^(2)+g(x)^(2))'=1"],
            &["f'(x)=g(x)", "g'(x)=-f(x)", "(f(x)^(2)-g(x)^(2))'=0"],
            &["F'(x)=f(x)", "@diff(x) F(g(x))=f(g(x))"],
            &["F'(x)=f(x)", "@int(x,a,b)(f(x)) =F(a)-F(b)"],
            &["f''(x)=-f(x)", "@diff(x) (f(x)^(2)-f'(x)^(2))=0"],
            &["f'(x)=2f(x)", "@diff(x) (e^(-x)f(x))=0"],
            &["f'(x)=g(x)", "@int(x)(f(x)g(x)) =f(x)^(2)+C"],
        ],
    );
}

#[test]
fn textbook_antiderivatives() {
    check(
        true,
        &[
            &["@int(x)(x^(n)) =((x^(n+1))/(n+1))+C"],
            &["@int(x)(e^(ax)) =((e^(ax))/(a))+C"],
            &["@int(x)(a^(x)) =((a^(x))/(ln a))+C"],
            &["@int(x)(ln x) =x ln x-x+C"],
            &["@int(x)(tan x) =- ln abs( cos x)+C"],
            &["@int(x)(sec x) = ln abs( sec x+ tan x)+C"],
            &["@int(x)(csc x) =- ln abs( csc x+ cot x)+C"],
            &["@int(x)(sec ^(2)x) = tan x+C"],
            &["@int(x)(cot x) = ln abs( sin x)+C"],
            &["@int(x)(((1)/(x^(2)+a^(2)))) =((1)/(a)) arctan ((x)/(a))+C"],
            &["@int(x)(((1)/(sqrt(x^(2)+1)))) = ln (x+ sqrt(x^(2)+1))+C"],
            &["@int(x)(((1)/(sqrt(x^(2)+1)))) = arsinh x+C"],
            &["@int(x)(((1)/(x^(2)-1))) =((1)/(2)) ln abs(((x-1)/(x+1)))+C"],
            &["@int(x)(sqrt(1-x^(2))) =((1)/(2))(x sqrt(1-x^(2))+ arcsin x)+C"],
            &["@int(x)(sin ^(2)x) =((x)/(2))-((sin 2x)/(4))+C"],
            &["@int(x)(xe^(x)) =(x-1)e^(x)+C"],
            &["@int(x)(xe^(-x^(2))) =-((1)/(2))e^(-x^(2))+C"],
            &["@int(x)(2xe^(x^(2))) =e^(x^(2))+C"],
            &["@int(x)(4x^(3)e^(x^(4))) =e^(x^(4))+C"],
            &["@int(x)(x^(2)e^(x^(3))) =((1)/(3))e^(x^(3))+C"],
            &["@int(x)(e^(e^(x))e^(x)) =e^(e^(x))+C"],
            &["@int(x)(e^(x) sin x) =((e^(x)( sin x- cos x))/(2))+C"],
            &["@int(x)(e^(ax) cos bx) =((e^(ax)(a cos bx+b sin bx))/(a^(2)+b^(2)))+C"],
            &["@int(x)(((ln x)/(x))) =((( ln x)^(2))/(2))+C"],
            &["@int(x)(((1)/(x ln x))) = ln abs( ln x)+C"],
            &["@int(x)(arctan x) =x arctan x-((1)/(2)) ln (1+x^(2))+C"],
            &["@int(x)(arcsin x) =x arcsin x+ sqrt(1-x^(2))+C"],
            &["@int(x)(((x)/(x^(2)+1))) =((1)/(2)) ln (x^(2)+1)+C"],
            &["@int(x)(sin x cos x) =((sin ^(2)x)/(2))+C"],
            &["@int(x)(sin x cos x) =-((cos 2x)/(4))+C"],
            &["@int(x)(sin ^(3)x) =((cos ^(3)x)/(3))- cos x+C"],
            &["@int(x)(tan ^(2)x) = tan x-x+C"],
            &["@int(x)(((1)/(1+e^(x)))) =x- ln (1+e^(x))+C"],
            &["@int(x)(((1)/(sqrt(x)))) =2 sqrt(x)+C"],
            &["@int(x)(abs(x)) =((x abs(x))/(2))+C"],
            &["@int(x)(((1)/(sin x cos x))) = ln abs( tan x)+C"],
            &["@int(x)(((1)/(1+ cos x))) = tan ((x)/(2))+C"],
            &["@int(x)(cosh x) = sinh x+C"],
            &["@int(x)(tanh x) = ln ( cosh x)+C"],
            &["@int(x)(x sin x) = sin x-x cos x+C"],
            &["@int(x)(x^(2) ln x) =((x^(3))/(3)) ln x-((x^(3))/(9))+C"],
            &["@int(x)(((x^(3))/(x^(2)+1))) =((x^(2))/(2))-((1)/(2)) ln (x^(2)+1)+C"],
            &["@int(x)(100x^(99)) =x^(100)+C"],
            &["@int(x)(((1)/(x^(3)+x))) = ln abs(x)-((1)/(2)) ln (x^(2)+1)+C"],
        ],
    );
    check(
        false,
        &[
            &["@int(x)(ln x) =x ln x+C"],
            &["@int(x)(tan x) = ln abs( cos x)+C"],
            &["@int(x)(((1)/(x^(2)+a^(2)))) = arctan ((x)/(a))+C"],
            &["@int(x)(((1)/(x^(2)-1))) =((1)/(2)) ln abs(((x+1)/(x-1)))+C"],
            &["@int(x)(sin ^(2)x) =((x)/(2))+((sin 2x)/(4))+C"],
            &["@int(x)(2xe^(x^(2))) =2e^(x^(2))+C"],
            &["@int(x)(abs(x)) =((x^(2))/(2))+C"],
        ],
    );
}

/// 条件から決まらないこと・u の決まっていない置換積分には、真偽を言わない
#[test]
fn undecided_rows_are_not_judged() {
    for rows in [
        &["f(0)=1", "f'(x)=f(x)", "f''(x)=-f(x)"][..],
        &["@int(x)(2xe^(x^(2)))= @int(u)(e^(u))"],
        &["@int(x)(f(ax+b))=((1)/(a)) @int(u)(f(u))"],
        &["@lap f=0", "@div (f @grad f)= @grad f* @grad f"],
        &["@lim(x,a) f(x)=f(a)"],
        &["f'(x)=g(x)"],
    ] {
        let k = kind(rows);
        assert!(!k.contains("（真）") && !k.contains("（偽）"), "{rows:?}: {k}");
    }
}
