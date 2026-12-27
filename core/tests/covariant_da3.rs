//! 共変微分・リー微分・余微分・密度・擬微分の、名前と式と次元を変えた例（正しい主張と間違った主張の対）。答えは手計算。
//! 点検の行は `derivative_audit_dk2.rs`。読み方は `core/src/derivatives/`（`covariant`・`fields`・`spectral`・`measures`・`notations`）。

#![allow(dead_code)]

use graph_core::equation::{eval_constant_with, Space};
use graph_core::eval::Params;
use num_complex::Complex64;

/// どの読みで調べるか: 保存した行・新しく打った行（⚙ の `line` の印つき）・両方
#[derive(Clone, Copy)]
enum Mode {
    Saved,
    Typed,
    Both,
}
use Mode::*;

/// 正しい答え: 真・偽・この数・値が無い（断るか、∞ に発散と言う）
#[derive(Clone, Copy, Debug)]
enum Want {
    Yes,
    No,
    Is(f64),
    Nothing,
}
use Want::*;

/// (読み, ほかの行（`$q=0.3` はスライダー）, 見る行, 正しい答え)
type Row<'a> = (Mode, &'a [&'a str], &'a str, Want);

/// 種類の文か誤りの文と、数の値
fn read(line: bool, others: &[&str], row: &str) -> (Result<String, String>, Option<f64>) {
    let mut params = Params::new();
    let mut rows = Vec::new();
    for d in others {
        match d.strip_prefix('$').and_then(|s| s.split_once('=')) {
            Some((n, v)) => {
                params.insert(n.into(), Complex64::new(v.parse().unwrap(), 0.0));
            }
            None => rows.push(*d),
        }
    }
    rows.push(row);
    let mut own = [row.to_string()];
    let _defs = match graph_core::generic::install(&rows.join("\n"), &mut own, &params) {
        Ok(d) => d,
        Err(e) => return (Err(e), None),
    };
    let value = eval_constant_with(&own[0], &params).ok().map(|v| v.0).filter(|v| v.is_finite());
    let settings = if line { "line=true" } else { "" };
    let look = graph_core::views::look(&own[0], &params, &Space::standard(), [-10.0, 10.0, -10.0, 10.0, -10.0, 10.0], true, settings);
    (look.map(|l| l.kind), value)
}

fn right(got: &(Result<String, String>, Option<f64>), want: Want) -> bool {
    let starts = |heads: &[&str]| got.0.as_ref().is_ok_and(|k| heads.iter().any(|h| k.starts_with(h)));
    // 値を取り違えたままの「偽」は、正しい答えに数えない
    let strange = got.0.as_ref().is_ok_and(|k| k.contains("（左 ∞"));
    match want {
        Yes => starts(&["成り立つ（真）", "ほとんど至る所で成り立つ（真）"]),
        No => starts(&["成り立たない（偽）", "一般には成り立たない", "ほとんど至る所では成り立たない（偽）"]) && !strange,
        Is(v) => got.0.is_ok() && got.1.is_some_and(|g| (g - v).abs() < 1e-6 * (1.0 + v.abs())),
        // 名前が決まっていないから断るのは、値が無いと答えたことにならない
        Nothing => got.1.is_none() && got.0.as_ref().map_or_else(|e| !e.contains("定義されていません") && !e.contains("数値では決められません"), |k| k.contains("発散") || k.contains("値は決まりません")),
    }
}

/// 全部の行を調べて、違うものを並べて落ちる
#[track_caller]
fn check(rows: &[Row]) {
    let wrong = std::thread::scope(|s| {
        let work = || {
            let mut wrong = Vec::new();
            for &(mode, others, row, want) in rows {
                let lines: &[bool] = match mode {
                    Saved => &[false],
                    Typed => &[true],
                    Both => &[false, true],
                };
                for &line in lines {
                    let got = read(line, others, row);
                    if !right(&got, want) {
                        wrong.push(format!("{others:?} ; {row}（{}）\n    正しい答え {want:?}、出た答え {got:?}", if line { "打った行" } else { "保存した行" }));
                    }
                }
            }
            wrong
        };
        // 深い式のため、画面の計算担当と同じくスタックを広げる
        std::thread::Builder::new().stack_size(64 << 20).spawn_scoped(s, work).unwrap().join().unwrap()
    });
    assert!(wrong.is_empty(), "{} 個が違う:\n{}", wrong.len(), wrong.join("\n"));
}

/// 接続: 円柱・双曲・球・斜めの計量
#[test]
fn connections() {
    check(&[
        (Both, &["ds^(2)=dr^(2)+r^(2)d theta ^(2)+dz^(2)"], "{Gamma}_(theta theta)^(r)=-r", Yes),
        (Both, &["ds^(2)=dr^(2)+r^(2)d theta ^(2)+dz^(2)"], "{Gamma}_(theta z)^(r)=-r", No),
        (Both, &["g= ⟦1,0;0,sin ^(2) theta⟧"], "{Gamma}_(phi phi)^(theta)=- sin theta cos theta", Yes),
        (Both, &["g= ⟦1,0;0,sin ^(2) theta⟧"], "{Gamma}_(phi phi)^(theta)= sin theta cos theta", No),
        (Both, &["g= ⟦1,0;0,sin ^(2) theta⟧"], "{Gamma}_(theta phi)^(phi)=((cos theta)/(sin theta))", Yes),
        (Both, &["g(u,v)= ⟦1,u;u,1+u^(2)⟧"], "{Gamma}_(11)^(2)=1", Yes),
        (Both, &["g(u,v)= ⟦1,u;u,1+u^(2)⟧"], "{Gamma}_(11)^(2)=u", No),
        (Both, &["$a=2", "g= ⟦a,0;0,a r^(2)⟧"], "{Gamma}_(theta theta)^(r)=-r", Yes),
        (Both, &["$a=2", "g= ⟦a,0;0,a r^(2)⟧"], "{Gamma}_(theta theta)^(r)=-ar", No),
        (Both, &["g= ⟦1,0;0,r^(2)⟧"], "{Gamma}_(theta theta)^(r)(3,1)", Is(-3.0)),
        (Both, &["g= ⟦1,0;0,r^(2)⟧"], "{Gamma}_(r theta)^(theta)(4,1)=((1)/(4))", Yes),
    ]);
}

/// 添字の式
#[test]
fn index_equations() {
    check(&[
        (Both, &["g= ⟦1,0;0,r^(2)⟧", "V(r, theta )=(r, theta )"], "@bdiff(i) V^(j)= @diff(i) V^(j)+{Gamma}_(ik)^(j)V^(k)", Yes),
        (Both, &["g= ⟦1,0;0,r^(2)⟧", "V(r, theta )=(r, theta )"], "@bdiff(i) V^(j)= @diff(i) V^(j)-{Gamma}_(ik)^(j)V^(k)", No),
        (Both, &["g= ⟦1,0;0,r^(2)⟧", "V(r, theta )=(r, theta )"], "@bdiff(i) V^(j)= @diff(i) V^(j)", No),
        (Both, &["g= ⟦1,0;0,r^(2)⟧", "V(r, theta )=(r, theta )"], "@bdiff(i) V^(i)=3", Yes),
        (Both, &["g= ⟦1,0;0,r^(2)⟧", "V(r, theta )=(r, theta )"], "@bdiff(i) V^(i)=2", No),
        (Both, &["g= ⟦1,0;0,r^(2)⟧"], "{Gamma}_(ij)^(k)={Gamma}_(ji)^(k)", Yes),
        (Both, &["g= ⟦1,0;0,r^(2)⟧"], "@diff(k) g_(ij)=0", No),
        (Both, &[], "{Gamma}_(ij)^(k)=((1)/(2)) @sum(l,1,2) g^(kl)( @diff(i) g_(jl)+ @diff(j) g_(il)+ @diff(l) g_(ij))", No),
        (Both, &["g=((dx^(2)+dy^(2))/(y^(2)))"], "R_(xy)=0", Yes),
        (Both, &["g=((dx^(2)+dy^(2))/(y^(2)))"], "R_(ij)=-g_(ij)", Yes),
        (Both, &["g=((dx^(2)+dy^(2))/(y^(2)))"], "R_(ij)=g_(ij)", No),
    ]);
}

/// 曲線
#[test]
fn along_curves() {
    check(&[
        (Both, &["g= ⟦1,0;0,sin ^(2) theta⟧", "c(t)=(((pi)/(4)),t)"], "((D)/(dt))c'(t)=0", No),
        (Both, &["g= ⟦1,0;0,sin ^(2) theta⟧", "c(t)=(((pi)/(4)),t)"], "((D)/(dt))c'(t)=(-((1)/(2)),0)", Yes),
        (Both, &["g= ⟦1,0;0,sin ^(2) theta⟧", "c(t)=(t,1)"], "((D)/(dt))c'(t)=0", Yes),
        (Both, &["g= ⟦1,0;0,r^(2)⟧", "c(t)=(1,t)"], "((D)/(dt))c'(t)=(-1,0)", Yes),
        (Both, &["g= ⟦1,0;0,r^(2)⟧", "c(t)=(1,t)"], "((D)/(dt))c'(t)=(1,0)", No),
    ]);
}

/// 場
#[test]
fn fields_on_functions() {
    check(&[
        (Both, &["A(x,y,z)=(y,z,x)", "B(x,y,z)=(x^(2),1,z)"], "@bdiff(A) B=(2xy,0,x)", Yes),
        (Both, &["A(x,y,z)=(y,z,x)", "B(x,y,z)=(x^(2),1,z)"], "@bdiff(A) B=(2xy,0,z)", No),
        (Both, &["A(x,y)=(y,1)", "h(x,y)=x^(3)"], "A(h)=3x^(2)y", Yes),
        (Both, &["A(x,y)=(y,1)", "h(x,y)=x^(3)"], "A(h)=3x^(2)", No),
        (Both, &["A(x,y)=(y,1)", "h(x,y)=x^(3)"], "Ah=3x^(2)y", Yes),
        (Both, &["A=y @diff(x) + @diff(y)", "h(x,y)=x^(3)"], "Ah=3x^(2)y", Yes),
        (Both, &["A=y @diff(x) + @diff(y)", "B=x @diff(y)"], "[A,B]=y @diff(y) -x @diff(x)", Yes),
        (Both, &["A=y @diff(x) + @diff(y)", "B=x @diff(y)"], "[A,B]=y @diff(y) +x @diff(x)", No),
        (Both, &["A(x,y)=(y,1)", "B(x,y)=(0,x)"], "[A,B](2,3)=(-2,3)", Yes),
        (Both, &["A(x,y)=(y,1)", "B(x,y)=(0,x)"], "[A,B](2,3)=(2,3)", No),
        (Both, &["{eta} =y dx", "{psi}_(s)(x,y)=(x+s,y e^(s))"], "@lim(s,0) (({psi}_(s)^(∗) {eta} - {eta})/(s))=y dx", Yes),
        (Both, &["{eta} =y dx", "{psi}_(s)(x,y)=(x+s,y e^(s))"], "@lim(s,0) (({psi}_(s)^(∗) {eta} - {eta})/(s))=x dy", No),
        (Both, &["{eta} =y dx", "A(x,y)=(x,y)", "B(x,y)=(1,x)"], "d {eta} (A,B)=A( {eta} (B))-B( {eta} (A))- {eta} ([A,B])", Yes),
        (Both, &["{eta} =y dx", "A(x,y)=(x,y)", "B(x,y)=(1,x)"], "d {eta} (A,B)=A( {eta} (B))-B( {eta} (A))", No),
    ]);
}

/// 作用素
#[test]
fn operators_by_symbols() {
    check(&[
        (Both, &[], "abs(D) cos (4x+1)=4 cos (4x+1)", Yes),
        (Both, &[], "abs(D) cos (4x+1)=2 cos (4x+1)", No),
        (Both, &[], "(- {Delta} )^(((1)/(2))) (2 sin (2x)+ cos (7x))=4 sin (2x)+7 cos (7x)", Yes),
        (Both, &[], "(- {Delta} )^(((1)/(2))) (2 sin (2x)+ cos (7x))=2 sin (2x)+7 cos (7x)", No),
        (Both, &[], "(4- {Delta} )^(-1) sin (3x)=(( sin (3x))/(13))", Yes),
        (Both, &[], "(4- {Delta} )^(-1) sin (3x)=(( sin (3x))/(-5))", No),
        (Both, &[], "(- {Delta} )^(((1)/(2))) cos (3x+4y)=5 cos (3x+4y)", Yes),
        (Both, &[], "(- {Delta} )^(((1)/(2))) cos (3x+4y)=7 cos (3x+4y)", No),
        (Both, &["v(x)=xe^(-x^(2))"], "( abs(D)v)(0)=0", Yes),
        (Both, &["v(x)=xe^(-x^(2))"], "abs(D)( abs(D)v)=-v''", Yes),
        (Both, &["v(x)=e^(-3x^(2))"], "abs(D)v(0)=2 sqrt(3/pi)", Yes),
        (Both, &["v(x)=e^(-3x^(2))"], "abs(D)v(0)= sqrt(3/pi)", No),
        (Both, &["v(x)=x^(3)"], "[D,x^(2)]v=2xv", Yes),
        (Both, &["v(x)=x^(3)"], "[D,x^(2)]v=xv", No),
        (Both, &[], "abs(D) ln x= ln x", Nothing),
        (Both, &[], "@int({auto},0,∞)(((d {eta})/(1+ {eta} ^(2))))", Is(1.5707963267948966)),
        (Both, &[], "@int({auto},0,1)( {omega} ^(2) d {omega})", Is(0.3333333333333333)),
    ]);
}

/// 測度
#[test]
fn measures_and_densities() {
    check(&[
        (Both, &["d nu =3s^(2) ds"], "nu ([0,2])", Is(8.0)),
        (Both, &["d nu =(2+x) dx"], "@lim(h,0,1) ((nu ([1,1+h]))/(h))=3", Yes),
        (Both, &["d nu =(2+x) dx"], "@lim(h,0,1) ((nu ([1,1+h]))/(h))=2", No),
        (Both, &["d nu =(2+x) dx"], "@forall(b,0,3) nu ([0,b])=2b+((b^(2))/(2))", Yes),
        (Both, &["d nu =(2+x) dx"], "@forall(b,0,3) nu ([0,b])=2b", No),
        (Both, &["d nu =2x dx"], "@forall(b,-1,1) nu ([0,b])=b^(2)", No),
        (Both, &["d mu =e^(x) dx", "d nu =(1+x^(2)) d mu"], "@rnd(nu,{lambda}) = @rnd(nu,mu) @rnd(mu,{lambda})", Yes),
        (Both, &["d mu =e^(x) dx", "d nu =(1+x^(2)) d mu"], "@rnd(nu,{lambda}) = @rnd(mu,{lambda})", No),
        (Both, &["X∼N(0,4)", "Y∼N(2,4)"], "@rnd(P_(Y),P_(X),x) =e^(((x)/(2))-((1)/(2)))", Yes),
        (Both, &["X∼N(0,4)", "Y∼N(2,4)"], "@rnd(P_(Y),P_(X),x) =e^(x-((1)/(2)))", No),
        (Both, &["nu =2 {lambda} +3 {delta}_1"], "@lim(r,0) ((nu ((-r,r)))/(2r))", Is(2.0)),
        (Both, &["nu =2 {lambda} +3 {delta}_1"], "@lim(r,0) ((nu ((1-r,1+r)))/(2r))", Nothing),
    ]);
}

/// 形式
#[test]
fn codifferential_notations() {
    check(&[
        (Both, &["{eta} =xy dx+z dy"], "d^(∗) {eta} =-y", Yes),
        (Both, &["{eta} =xy dx+z dy"], "d^(∗) {eta} =y", No),
        (Both, &["h(x,y)=x^(4)+y"], "(d+ {delta} )^(2)h=- @lap h", Yes),
        (Both, &["h(x,y)=x^(4)+y"], "(d+ {delta} )^(2)h= @lap h", No),
    ]);
}

/// 弱微分・a.e.
#[test]
fn weak_and_almost_everywhere() {
    check(&[
        (Both, &["u(x)= abs(x-1)", "{psi} (x)=e^(-x^(2))"], "@dot(Du,{psi}) =- @dot(u,{psi} ')", Yes),
        (Both, &["u(x)= abs(x-1)", "{psi} (x)=e^(-x^(2))"], "@dot(Du,{psi}) = @dot(u,{psi} ')", No),
        (Both, &["C(x)=x+2 cantor (x)"], "C'(x)=1 a.e.", Yes),
        (Both, &["C(x)=x+2 cantor (x)"], "C'(x)=3 a.e.", No),
        (Both, &["f(x)= abs(x-2)", "g(x)= sign (x-2)"], "f'=g a.e.", Yes),
        (Both, &["f(x)= abs(x-2)", "g(x)= sign (x-2)"], "f'=2g a.e.", No),
    ]);
}

/// 内積は計量で
#[test]
fn inner_products_use_the_metric() {
    check(&[
        (Both, &["g= ⟦1,0;0,r^(2)⟧", "A(r, theta )=(0,1)", "B(r, theta )=(1,2)"], "A*B- {Gamma}_(theta theta)^(r)=2r^(2)+r", Yes),
        (Both, &["g= ⟦1,0;0,r^(2)⟧", "A(r, theta )=(0,1)", "B(r, theta )=(1,2)"], "A*B- {Gamma}_(theta theta)^(r)=2+r", No),
        (Both, &["A(x,y)=(0,1)", "B(x,y)=(1,2)", "h(x,y)=x"], "A*B+A(h)=2", Yes),
        (Both, &["A(x,y)=(0,1)", "B(x,y)=(1,2)", "h(x,y)=x"], "A*B+A(h)=3", No),
        (Both, &["g= ⟦1,0;0,r^(2)⟧", "A(r, theta )=(0,1)", "h(r, theta )= theta"], "A* @grad h+@bdiff(A) h=2", Yes),
        (Both, &["g= ⟦1,0;0,r^(2)⟧", "A(r, theta )=(0,1)", "h(r, theta )= theta"], "A* @grad h+@bdiff(A) h=1+r^(2)", No),
    ]);
}

/// 計量の行と、違う座標の場
#[test]
fn a_metric_in_other_coordinates() {
    check(&[
        (Both, &["ds^(2)=dr^(2)+r^(2)d theta ^(2)", "X(x,y)=(-y,x)", "h(x,y)=x"], "Xh=-y", Yes),
        (Both, &["ds^(2)=dr^(2)+r^(2)d theta ^(2)", "X(x,y)=(-y,x)", "h(x,y)=x"], "Xh=y", No),
        (Both, &["ds^(2)=dr^(2)+r^(2)d theta ^(2)", "X(x,y)=(-y,x)"], "@bdiff(X) X=(-x,-y)", Yes),
        (Both, &["ds^(2)=dr^(2)+r^(2)d theta ^(2)", "X(x,y)=(-y,x)"], "@bdiff(X) X=(x,y)", No),
        (Both, &["ds^(2)=dr^(2)+r^(2)d theta ^(2)", "X(x,y)=(-y,x)"], "@bdiff(i) X^(j)= @diff(i) X^(j)+{Gamma}_(ik)^(j)X^(k)", Nothing),
    ]);
}

/// LaTeX の直しで届く形
#[test]
fn rows_from_the_screen() {
    check(&[
        (Both, &["g= ⟦1,0;0,r^(2)⟧"], "{Gamma}^(r)_(theta theta)=-r", Yes),
        (Both, &["g= ⟦1,0;0,r^(2)⟧"], "{Gamma}^(r)_(theta theta)=r", No),
        (Both, &["g= ⟦1,0;0,sin ^(2) theta⟧", "{gamma} (t)=(((pi)/(2)),t)"], "@bdiff({gamma}') {gamma}'=0", Yes),
        (Both, &["g= ⟦1,0;0,sin ^(2) theta⟧", "{gamma} (t)=(((pi)/(4)),t)"], "@bdiff({gamma} ') {gamma} '=0", No),
        (Both, &["g= ⟦1,0;0,sin ^(2) theta⟧", "c(t)=(((pi)/(2)),t)"], "@bdiff(c') c'=0", Yes),
        (Both, &["g= ⟦1,0;0,sin ^(2) theta⟧", "{gamma} (t)=(((pi)/(4)),t)"], "((D)/(dt)) {gamma}'(t)=(-((1)/(2)),0)", Yes),
        (Both, &["g= ⟦1,0;0,sin ^(2) theta⟧", "{gamma} (t)=(((pi)/(2)),t)"], "((D {gamma}')/(dt))=0", Yes),
        (Both, &["g= ⟦1,0;0,r^(2)⟧"], "R^(k)_(lij)=0", Yes),
        (Both, &["g=((dx^(2)+dy^(2))/(y^(2)))"], "R^(k)_(lij)=0", No),
        (Both, &["X(x,y)=(-y,x)", "h(x,y)=x"], "{scr_L}_(X)h=-y", Yes),
        (Both, &["a(x,y)=(1-x^(2))(1-y^(2))", "{beta} =xy^(2) dx"], "@int(y,-1,1)(@int(x,-1,1)(@dot(da,{beta}))) =-((16)/(45))", Yes),
        (Both, &["a(x,y)=(1-x^(2))(1-y^(2))", "{beta} =xy^(2) dx"], "@int(y,-1,1)(@int(x,-1,1)(@dot(da,{beta}))) =((16)/(45))", No),
        (Both, &["a(x,y)=(1-x^(2))(1-y^(2))", "{beta} =xy^(2) dx", "D=[-1,1]×[-1,1]"], "@intset((x,y),(x,y)∈D; {d_A})(@dot(da,{beta})) = @intset((x,y),(x,y)∈D; {d_A})(a {delta} {beta})", Yes),
        (Both, &["a(x,y)=(1-x^(2))(1-y^(2))", "{beta} =xy^(2) dx", "D=[-1,1]×[-1,1]"], "@intset((x,y),(x,y)∈D; {d_A})(@dot(da,{beta})) =- @intset((x,y),(x,y)∈D; {d_A})(a {delta} {beta})", No),
        (Both, &["g= ⟦1,0;0,r^(2)⟧", "Z(r, theta )=(0,1)", "W=@bdiff(Z) Z"], "W(2,0)=(-2,0)", Yes),
        (Both, &["X(x,y)=(-y,x)", "Y(x,y)=(x^(2),xy)", "Z(x,y)=@bdiff(X) Y"], "Z(1,2)=(-4,-3)", Yes),
    ]);
}
