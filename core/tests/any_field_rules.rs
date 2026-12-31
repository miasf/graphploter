//! 決めていないスカラー場・ベクトル場の ∇・Δ・div・rot の公式、多変数の連鎖律、差の商の極限、積分記号の下の微分。
//! どの関数でも成り立つ行と、少しだけ違う行（反例つき）。前は $\nabla(fg)=f\nabla g-g\nabla f$ の f, g を定数と読んで「真」としていた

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
    let bad: Vec<String> = rows.iter().map(|r| (r, kind(r))).filter(|(_, k)| !k.starts_with(want)).map(|(r, k)| format!("{r}: {k}")).collect();
    assert!(bad.is_empty(), "{want} のはず:\n{}", bad.join("\n"));
}

#[test]
fn rules_for_any_field() {
    check(
        "成り立つ（真）",
        &[
            "@grad (fg)=f @grad g+g @grad f",
            "@rot ( @grad f)=0",
            "@rot @grad f= 0",
            "@div ( @rot {vec_F} )=0",
            "@div (f {vec_F} )= @grad f* {vec_F} +f @div {vec_F}",
            "@rot (f {vec_F} )= @grad f× {vec_F} +f @rot {vec_F}",
            "@rot ( @rot {vec_F} )= @grad ( @div {vec_F} )- @lap {vec_F}",
            "@lap (fg)=f @lap g+2 @grad f* @grad g+g @lap f",
            "@diff(x) @diff(y) f(x,y) = @diff(y) @diff(x) f(x,y)",
            "f_(xy)(x,y)=f_(yx)(x,y)",
            "@diff( t) f(x,y)=f_(x)(x,y)x'+f_(y)(x,y)y'",
            "@diff(x) f(x+y,x-y)=f_(x)(x+y,x-y)+f_(y)(x+y,x-y)",
            "@lim(h,0) ((f(x+h)-f(x))/(h))=f'(x)",
            "@lim(h,0) ((f(a+h)-f(a))/(h))=f'(a)",
            "@lim(h,0) ((f(a+h)-f(a-h))/(2h))=f'(a)",
            "@lim(h,0) ((f(a+2h)-f(a))/(h))=2f'(a)",
            "@lim(h,0) ((f(x+h)-2f(x)+f(x-h))/(h^(2)))=f''(x)",
            "@lim(x,a) ((f(x)-f(a))/(x-a))=f'(a)",
            "@lim(x,a) ((xf(a)-af(x))/(x-a))=f(a)-af'(a)",
            "@diff(x) @int(t,0,x)(f(x,t)) =f(x,x)+ @int(t,0,x)(@diff(x) f(x,t))",
            "@diff(t) f(p(t),q(t))=f_(x)(p(t),q(t))p'(t)+f_(y)(p(t),q(t))q'(t)",
            "@diff(t) f(t,2t)=f_(x)(t,2t)+2f_(y)(t,2t)",
            "f_(xy)=f_(yx)",
            "@diff(x) @diff(y) f = @diff(y) @diff(x) f",
            "@diff(r) f(r cos theta ,r sin theta )=f_(x)(r cos theta ,r sin theta ) cos theta +f_(y)(r cos theta ,r sin theta ) sin theta",
            "@diff( x) F(x,y)=F_(x)(x,y)+F_(y)(x,y)y'",
            "@diff(x) @int(t,0,x)(f(x,t)) =f(x,x)+ @int(t,0,x)(@diff(x) f(x,t))",
            "@diff(x) @int(t,0,1)(f(x,t)) = @int(t,0,1)(@diff(x) f(x,t))",
            "@diff( t) (x^(2)+y^(2))=2xx'+2yy'",
            "@diff( t) (xy)=x'y+xy'",
            "@grad (cf)=c @grad f",
            "@grad (f+g)= @grad f+ @grad g",
            "@grad (f^(2))=2f @grad f",
            "@div @grad f= @lap f",
            "@div ( @grad f× @grad g)=0",
            "@div ( {vec_F} × {vec_G} )= {vec_G} *( @rot {vec_F} )- {vec_F} *( @rot {vec_G} )",
            "@div ( @rot F)=0",
        ],
    );
}

#[test]
fn wrong_rules_get_an_example() {
    check(
        "一般には成り立たない（偽）。反例: ",
        &[
            "@grad (fg)=f @grad g-g @grad f",
            "@div ( @rot {vec_F} )=1",
            "@div (f {vec_F} )=f @div {vec_F}",
            "@rot (f {vec_F} )= @grad f× {vec_F} -f @rot {vec_F}",
            "@lap (fg)=f @lap g+ @grad f* @grad g+g @lap f",
            "@diff( t) f(x(t),y(t))=f_(x)(x(t),y(t))+f_(y)(x(t),y(t))",
            "@lim(h,0) ((f(a+h)-f(a-h))/(h))=f'(a)",
            "@lim(x,a) ((f(x)-f(a))/(x-a))=f(a)",
            "@diff(t) f(p(t),q(t))=f_(x)(p(t),q(t))p'(t)-f_(y)(p(t),q(t))q'(t)",
            "@diff(t) f(t,2t)=f_(x)(t,2t)+f_(y)(t,2t)",
            "@diff(r) f(r cos theta ,r sin theta )=f_(x)(r cos theta ,r sin theta ) sin theta +f_(y)(r cos theta ,r sin theta ) cos theta",
            "@diff(x) @int(t,0,2x)(f(x,t)) =f(x,2x)+ @int(t,0,2x)(@diff(x) f(x,t))",
            "@diff( t) (x^(2)+y^(2))=2xx'-2yy'",
            "@div ( {vec_F} × {vec_G} )= {vec_G} *( @rot {vec_F} )+ {vec_F} *( @rot {vec_G} )",
        ],
    );
}

/// 関数を求める方程式には、真偽を言わない
#[test]
fn equations_for_a_field_are_not_judged() {
    for row in ["@lap f=0", "f_(xx)+f_(yy)=0", "f_(xy)=2f_(yx)", "f_(x)=2x", "u_(x)=v_(y)", "@grad f=(2x,2y)", "@lap u=-1"] {
        let k = kind(row);
        assert!(!k.contains("成り立つ（真）") && !k.contains("（偽）"), "{row}: {k}");
    }
}
