//! いろいろな微分の点検 dk2（共変・外・余・ラドン–ニコディム・リー・擬）。1 行ずつの LaTeX と出た答えは docs/record-derivatives-dk2.md。
//! 文は、画面と同じ道（`latexToText`・`latexToSetText`）の出力。答えは手計算。正しい主張と間違った主張を対で置く。
//!
//! 今は正しく答えない行は、正しい答えを期待値にして `#[ignore]` のテストに置いた（`wrong_…` は間違った値・真偽、`unread_…` は読めない・断る）。
//! 直したら、落ちた行の一覧を見て、上のテストへ移す。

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

/// A1 クリストッフェル記号
#[test]
#[ignore = "未対応: 読めない・断る（docs/record-derivatives-dk2.md の A1）"]
fn unread_christoffel_symbols() {
    check(&[
        (Both, &["g= ⟦1,0;0,r^(2)⟧"], "{Gamma}_(theta theta)^(r)=-r", Yes),
        (Both, &["g= ⟦1,0;0,r^(2)⟧"], "{Gamma}_(theta theta)^(r)=r", No),
        (Both, &["g= ⟦1,0;0,r^(2)⟧"], "{Gamma}_(r theta)^(theta)=((1)/(r))", Yes),
        (Both, &["g= ⟦1,0;0,r^(2)⟧"], "{Gamma}_(r theta)^(theta)=-((1)/(r))", No),
        (Both, &["g= ⟦1,0;0,r^(2)⟧"], "{Gamma}_22^(1)=-r", Yes),
        (Both, &["g= ⟦1,0;0,r^(2)⟧"], "{Gamma}_22^(1)=r", No),
        (Both, &["g= ⟦1,0;0,r^(2)⟧"], "{Gamma}_(theta theta)^(r)(r, theta )=-r", Yes),
        (Both, &["ds^(2)=dr^(2)+r^(2)d theta ^(2)"], "{Gamma}_(theta theta)^(r)=-r", Yes),
        (Both, &["ds^(2)=dr^(2)+r^(2)d theta ^(2)"], "{Gamma}_(theta theta)^(r)=r", No),
        (Both, &["ds^(2)=dr^(2)+r^(2)d theta ^(2)"], "{Gamma}_(r theta)^(theta)=((1)/(r))", Yes),
        (Both, &["g= ⟦1,0;0,r^(2)⟧"], "{Gamma}_(theta theta)^(r)=-r", Yes),
        (Both, &["g= ⟦1,0;0,r^(2)⟧"], "⟦r;theta theta⟧ =-r", Yes),
        (Both, &["g= ⟦1,0;0,r^(2)⟧"], "{Gamma}_22^(r)=-r", Yes),
        (Both, &["g= ⟦1,0;0,r^(2)⟧"], "{Gamma}_(1,22)=-r", Yes),
    ]);
}

/// A2 クリストッフェルの定義（成分の和）
#[test]
fn christoffel_by_definition() {
    check(&[
        (Both, &["a(r, theta )=1", "b(r, theta )=r^(2)"], "((1)/(2))*((1)/(a(r, theta )))(- @diff(r) b(r, theta ))=-r", Yes),
        (Both, &["a(r, theta )=1", "b(r, theta )=r^(2)"], "((1)/(2))*((1)/(a(r, theta )))(- @diff(r) b(r, theta ))=r", No),
        (Both, &["b(r, theta )=r^(2)"], "((1)/(2b(r, theta ))) @diff(r) b(r, theta )=((1)/(r))", Yes),
        (Both, &["b(r, theta )=r^(2)"], "((1)/(2b(r, theta ))) @diff(r) b(r, theta )=((1)/(r^(2)))", No),
        (Both, &["g_11(r, theta )=1", "g_12(r, theta )=0", "g_22(r, theta )=r^(2)"], "((1)/(2g_11))( @diff(theta) g_12+ @diff(theta) g_12- @diff(r) g_22)=-r", Yes),
        (Both, &["g_11(r, theta )=1", "g_12(r, theta )=0", "g_22(r, theta )=r^(2)"], "((1)/(2g_11))( @diff(theta) g_12+ @diff(theta) g_12- @diff(r) g_22)=r", No),
    ]);
}

/// A2 クリストッフェルの定義（成分の和）
#[test]
#[ignore = "未対応: 読めない・断る（docs/record-derivatives-dk2.md の A2）"]
fn unread_christoffel_by_definition() {
    check(&[
        (Both, &["x_1=r", "g= ⟦1,0;0,x_1^(2)⟧"], "{Gamma}_(ij)^(k)=((1)/(2)) @sum(l,1,2) g^(kl)( @diff(i) g_(jl)+ @diff(j) g_(il)- @diff(l) g_(ij))", Yes),
        (Both, &[], "{Gamma}_(ij)^(k)=((1)/(2)) @sum(l,1,2) g^(kl)( @diff(i) g_(jl)+ @diff(j) g_(il)- @diff(l) g_(ij))", Yes),
    ]);
}

/// A3 ベクトル場の共変微分
#[test]
#[ignore = "未対応: 読めない・断る（docs/record-derivatives-dk2.md の A3）"]
fn unread_covariant_derivatives_of_fields() {
    check(&[
        (Both, &["g=dx^(2)+dy^(2)", "X(x,y)=(-y,x)", "Y(x,y)=(x^(2),xy)"], "@bdiff(X) Y=(-2xy,x^(2)-y^(2))", Yes),
        (Both, &["g=dx^(2)+dy^(2)", "X(x,y)=(-y,x)", "Y(x,y)=(x^(2),xy)"], "@bdiff(X) Y=(2xy,x^(2)-y^(2))", No),
        (Both, &["g=dx^(2)+dy^(2)", "X(x,y)=(-y,x)", "Y(x,y)=(x^(2),xy)"], "@bdiff(X) Y- @bdiff(Y) X=[X,Y]", Yes),
        (Both, &["g=dx^(2)+dy^(2)", "X(x,y)=(-y,x)", "Y(x,y)=(x^(2),xy)"], "@bdiff(X) Y- @bdiff(Y) X=[Y,X]", No),
        (Both, &["g=dx^(2)+dy^(2)", "X(x,y)=(-y,x)", "Y(x,y)=(x^(2),xy)"], "{D_X} Y=(-2xy,x^(2)-y^(2))", Yes),
        (Both, &["X(x,y)=(-y,x)", "Y(x,y)=(x^(2),xy)"], "@bdiff(X) Y=(-2xy,x^(2)-y^(2))", Yes),
        (Both, &["X(x,y)=(-y,x)", "Y(x,y)=(x^(2),xy)"], "@bdiff(X) Y=(2xy,x^(2)-y^(2))", No),
        (Both, &["X(x,y)=(-y,x)", "Y(x,y)=(x^(2),xy)"], "@bdiff(X) Y- @bdiff(Y) X=[X,Y]", Yes),
        (Both, &["X(x,y)=(-y,x)", "Y(x,y)=(x^(2),xy)"], "@bdiff(X) Y- @bdiff(Y) X=[Y,X]", No),
        (Both, &["X(x,y)=(-y,x)", "Y(x,y)=(x^(2),xy)"], "(X* @grad )Y=(-2xy,x^(2)-y^(2))", Yes),
        (Both, &["X(x,y)=(-y,x)", "Y(x,y)=(x^(2),xy)"], "(X* @grad )Y=(2xy,x^(2)-y^(2))", No),
        (Both, &["X(x,y)=(-y,x)", "Y(x,y)=(x^(2),xy)"], "(X* @grad )Y-(Y* @grad )X=[X,Y]", Yes),
        (Both, &["X(x,y)=(-y,x)", "Y(x,y)=(x^(2),xy)"], "(X* @grad )Y-(Y* @grad )X=[Y,X]", No),
        (Both, &["ds^(2)=dr^(2)+r^(2)d theta ^(2)", "V(r, theta )=( cos theta ,-((sin theta)/(r)))"], "@bdiff(i) V^(j)=0", Yes),
        (Both, &["ds^(2)=dr^(2)+r^(2)d theta ^(2)", "V(r, theta )=( cos theta ,-((sin theta)/(r)))"], "@bdiff(r) V=0", Yes),
        (Both, &["ds^(2)=dr^(2)+r^(2)d theta ^(2)", "V(r, theta )=( cos theta ,-((sin theta)/(r)))"], "@bdiff(theta) V=0", Yes),
        (Both, &["ds^(2)=dr^(2)+r^(2)d theta ^(2)", "V(r, theta )=( cos theta ,-((sin theta)/(r)))"], "@grad V=0", Yes),
        (Both, &["ds^(2)=dr^(2)+r^(2)d theta ^(2)", "X(r, theta )=(0,1)"], "@bdiff(X) X=(-r,0)", Yes),
        (Both, &["ds^(2)=dr^(2)+r^(2)d theta ^(2)", "X(r, theta )=(0,1)"], "@bdiff(X) X=(r,0)", No),
        (Both, &["ds^(2)=dr^(2)+r^(2)d theta ^(2)", "X(r, theta )=(0,1)"], "@bdiff(X) X=0", No),
        (Both, &["X(x,y)=(-y,x)", "Y(x,y)=(x^(2),xy)"], "@bdiff(X) Y(x,y)=(-2xy,x^(2)-y^(2))", Yes),
        (Both, &["X(x,y)=(-y,x)", "Y(x,y)=(x^(2),xy)"], "@bdiff(X) Y(x,y)=(2xy,x^(2)-y^(2))", No),
        (Both, &["X(x,y)=(-y,x)", "Y(x,y)=(x^(2),xy)"], "@bdiff(X) Y(1,2)=(-4,-3)", Yes),
        (Both, &["X(x,y)=(-y,x)", "Y(x,y)=(x^(2),xy)"], "@bdiff(X) Y(1,2)=(4,-3)", No),
        (Both, &["X(x,y)=(-y,x)", "Y(x,y)=(x^(2),xy)"], "( @bdiff(X) Y)(1,2)=(-4,-3)", Yes),
        (Both, &["X(x,y)=(-y,x)", "Y(x,y)=(x^(2),xy)"], "(X* @grad Y)(1,2)=(-4,-3)", Yes),
        (Both, &["X(x,y)=(-y,x)", "Y(x,y)=(x^(2),xy)"], "DY(x,y) @gauss(X(x,y)) =(-2xy,x^(2)-y^(2))", Yes),
        (Both, &["X(x,y)=(-y,x)", "Y(x,y)=(x^(2),xy)"], "DY(x,y) @gauss(X(x,y)) =(2xy,x^(2)-y^(2))", No),
        (Both, &["Y(x,y)=(x^(2),xy)"], "DY(1,2) @gauss((-2,1)) =(-4,-3)", Yes),
        (Both, &["Y(x,y)=(x^(2),xy)"], "DY(1,2) @gauss((-2,1)) =(4,-3)", No),
        (Both, &["Y(x,y)=(x^(2),xy)"], "@lim(h,0) ((Y(1-2h,2+h)-Y(1,2))/(h))=(-4,-3)", Yes),
        (Both, &["Y(x,y)=(x^(2),xy)"], "@lim(h,0) ((Y(1-2h,2+h)-Y(1,2))/(h))=(4,-3)", No),
        (Both, &["X(x,y)=(-y,x)", "Y(x,y)=(x^(2),xy)"], "DY(1,2) @gauss((-2,1)) -DX(1,2) @gauss((1,2)) =(-2,-4)", Yes),
        (Both, &["X(x,y)=(-y,x)", "Y(x,y)=(x^(2),xy)"], "DY(1,2) @gauss((-2,1)) -DX(1,2) @gauss((1,2)) =(2,4)", No),
    ]);
}

/// A4 共変微分の成分の式（定義）
#[test]
fn covariant_derivatives_in_components() {
    check(&[
        (Both, &["P(r, theta )= cos theta", "Q(r, theta )=-((sin theta)/(r))"], "@diff(theta) P(r, theta )-rQ(r, theta )=0", Yes),
        (Both, &["P(r, theta )= cos theta"], "@diff(theta) P(r, theta )=0", No),
        (Both, &["P(r, theta )= cos theta", "Q(r, theta )=-((sin theta)/(r))"], "@diff(theta) P(r, theta )+rQ(r, theta )=0", No),
        (Both, &["Q(r, theta )=-((sin theta)/(r))"], "@diff(r) Q(r, theta )+((1)/(r))Q(r, theta )=0", Yes),
        (Both, &["Q(r, theta )=-((sin theta)/(r))"], "@diff(r) Q(r, theta )=0", No),
        (Both, &["P(r, theta )= cos theta", "Q(r, theta )=-((sin theta)/(r))"], "@diff(theta) Q(r, theta )+((1)/(r))P(r, theta )=0", Yes),
        (Both, &["Q(r, theta )=-((sin theta)/(r))"], "@diff(theta) Q(r, theta )=0", No),
        (Both, &["P(r, theta )= cos theta", "Q(r, theta )=-((sin theta)/(r))"], "@diff(theta) P-rQ=0", Yes),
        (Both, &["P(r, theta )= cos theta"], "@diff(theta) P=0", No),
    ]);
}

/// A5 計量は平行
#[test]
fn the_metric_is_parallel() {
    check(&[
        (Both, &["b(r, theta )=r^(2)"], "@diff(r) b(r, theta )-((1)/(r))b(r, theta )-((1)/(r))b(r, theta )=0", Yes),
        (Both, &["b(r, theta )=r^(2)"], "@diff(r) b(r, theta )-((1)/(r))b(r, theta )=0", No),
        (Both, &["b(r, theta )=r^(2)"], "@diff(r) b(r, theta )=0", No),
    ]);
}

/// A5 計量は平行
#[test]
#[ignore = "未対応: 読めない・断る（docs/record-derivatives-dk2.md の A5）"]
fn unread_the_metric_is_parallel() {
    check(&[
        (Both, &["g= ⟦1,0;0,r^(2)⟧"], "@bdiff(k) g_(ij)=0", Yes),
        (Both, &["g= ⟦1,0;0,r^(2)⟧"], "@grad g=0", Yes),
        (Both, &["g= ⟦1,0;0,r^(2)⟧"], "@grad g=g", No),
        (Both, &["g= ⟦1,0;0,r^(2)⟧"], "@bdiff(r) g=0", Yes),
    ]);
}

/// A6 測地線
#[test]
fn geodesics() {
    check(&[
        (Both, &["p(t)=((pi)/(2))", "q(t)=t"], "p''(t)- sin (p(t)) cos (p(t))q'(t)^(2)=0", Yes),
        (Both, &["p(t)=((pi)/(2))", "q(t)=t"], "q''(t)+2((cos (p(t)))/(sin (p(t))))p'(t)q'(t)=0", Yes),
        (Both, &["p(t)=t", "q(t)=1"], "p''(t)- sin (p(t)) cos (p(t))q'(t)^(2)=0", Yes),
        (Both, &["p(t)=t", "q(t)=1"], "q''(t)+2((cos (p(t)))/(sin (p(t))))p'(t)q'(t)=0", Yes),
        (Both, &["p(t)=((pi)/(4))", "q(t)=t"], "p''(t)- sin (p(t)) cos (p(t))q'(t)^(2)=0", No),
        (Both, &["p(t)=((pi)/(4))", "q(t)=t"], "p''(t)- sin (p(t)) cos (p(t))q'(t)^(2)=-((1)/(2))", Yes),
        (Both, &["p(t)=((pi)/(4))", "q(t)=t"], "p''(t)- sin (p(t)) cos (p(t))q'(t)^(2)=((1)/(2))", No),
        (Both, &["g= ⟦1,0;0,sin ^(2) theta⟧", "c(t)=(((cos t)/(sqrt(2))),((sin t)/(sqrt(2))),((1)/(sqrt(2))))"], "@forall(t) abs(c''(t)-(c''(t)*c(t))c(t))=((1)/(2))", Yes),
        (Both, &["g= ⟦1,0;0,sin ^(2) theta⟧", "c(t)=(((cos t)/(sqrt(2))),((sin t)/(sqrt(2))),((1)/(sqrt(2))))"], "@forall(t) abs(c''(t)-(c''(t)*c(t))c(t))=0", No),
        (Both, &["c(t)=(((cos t)/(sqrt(2))),((sin t)/(sqrt(2))),((1)/(sqrt(2))))"], "@forall(t) abs(c''(t)-(c''(t)*c(t))c(t))=((1)/(2))", Yes),
        (Both, &["c(t)=(((cos t)/(sqrt(2))),((sin t)/(sqrt(2))),((1)/(sqrt(2))))"], "@forall(t) abs(c''(t)-(c''(t)*c(t))c(t))=0", No),
        (Both, &["c(t)=(((cos t)/(sqrt(2))),((sin t)/(sqrt(2))),((1)/(sqrt(2))))"], "@forall(t) abs(c''(t)-(c''(t)*c(t))c(t))=1", No),
    ]);
}

/// A6 測地線
#[test]
#[ignore = "未対応: 読めない・断る（docs/record-derivatives-dk2.md の A6）"]
fn unread_geodesics() {
    check(&[
        (Both, &["g= ⟦1,0;0,sin ^(2) theta⟧", "c(t)=(((pi)/(2)),t)"], "((D)/(dt))c'(t)=0", Yes),
    ]);
}

/// A7 平行移動・緯線 1 周
#[test]
fn parallel_transport() {
    check(&[
        (Both, &["$c=1", "f(t)= cos (t cos c)", "h(t)=-((sin (t cos c))/(sin c))"], "f'(t)- sin (c) cos (c)h(t)=0", Yes),
        (Both, &["$c=1", "f(t)= cos (t cos c)", "h(t)=-((sin (t cos c))/(sin c))"], "f'(t)+ sin (c) cos (c)h(t)=0", No),
        (Both, &["$c=1", "f(t)= cos (t cos c)", "h(t)=-((sin (t cos c))/(sin c))"], "h'(t)+((cos c)/(sin c))f(t)=0", Yes),
        (Both, &["$c=1", "f(t)= cos (t cos c)", "h(t)=-((sin (t cos c))/(sin c))"], "h'(t)-((cos c)/(sin c))f(t)=0", No),
        (Both, &["$c=1", "f(t)= cos (t cos c)"], "cos (2 pi (1- cos c))=f(2 pi )", Yes),
        (Both, &["$c=1", "f(t)= cos (t cos c)"], "cos (2 pi (1- sin c))=f(2 pi )", No),
        (Both, &[], "@int(phi,0,2 pi)(@int(theta,0,pi /3)(sin theta))", Is(3.1415926535897931)),
        (Both, &[], "@int(phi,0,2 pi)(@int(theta,0,pi /3)(sin theta)) =2 pi (1- cos ((pi)/(3)))", Yes),
        (Both, &[], "@int(phi,0,2 pi)(@int(theta,0,pi /3)(sin theta)) =2 pi cos ((pi)/(3))+1", No),
        (Both, &["$b=1"], "2 pi (1- cos b)+2 pi cos b=2 pi", Yes),
        (Both, &["$b=1"], "2 pi (1- cos b)-2 pi cos b=2 pi", No),
    ]);
}

/// A8 はめ込んだ曲面の正射影
#[test]
fn projection_to_the_tangent_plane() {
    check(&[
        (Both, &["c(t)=( cos t, sin t,0)", "N(t)=( cos t, sin t,0)"], "c''(t)-(c''(t)*N(t))N(t)=0", Yes),
        (Both, &["c(t)=(((cos t)/(sqrt(2))),((sin t)/(sqrt(2))),((1)/(sqrt(2))))"], "c''(t)-(c''(t)*c(t))c(t)=0", No),
        (Both, &["c(t)=(((cos t)/(sqrt(2))),((sin t)/(sqrt(2))),((1)/(sqrt(2))))"], "c''(t)-(c''(t)*c(t))c(t)=(-((cos t)/(2 sqrt(2))),-((sin t)/(2 sqrt(2))),((1)/(2 sqrt(2))))", Yes),
        (Both, &["c(t)=( sin t,0, cos t)"], "c''(t)-(c''(t)*c(t))c(t)=0", Yes),
        (Both, &["c(t)=( cos t, sin t,t)", "N(t)=( cos t, sin t,0)"], "c''(t)-(c''(t)*N(t))N(t)=0", Yes),
        (Both, &["c(t)=( cos t, sin t,t)", "N(t)=( cos t, sin t,0)"], "c''(t)-(c''(t)*N(t))N(t)=(0,0,1)", No),
    ]);
}

/// A8 はめ込んだ曲面の正射影
#[test]
#[ignore = "未対応: 読めない・断る（docs/record-derivatives-dk2.md の A8）"]
fn unread_projection_to_the_tangent_plane() {
    check(&[
        (Both, &["c(t)=( cos t, sin t,0)"], "c''(t)=0", No),
        (Both, &["c(t)=(((cos t)/(sqrt(2))),((sin t)/(sqrt(2))),((1)/(sqrt(2))))"], "c''(t)-(c''(t)*c(t))c(t)=(((cos t)/(2 sqrt(2))),-((sin t)/(2 sqrt(2))),((1)/(2 sqrt(2))))", No),
        (Both, &["c(t)=( sin t,0, cos t)"], "c''(t)+(c''(t)*c(t))c(t)=0", No),
    ]);
}

/// A9 自分の例
#[test]
fn more_covariant() {
    check(&[
        (Both, &["E(x,y)=((1)/(y^(2)))"], "-((1)/(2E(x,y))) @diff(y) E(x,y)=((1)/(y))", Yes),
        (Both, &["E(x,y)=((1)/(y^(2)))"], "((1)/(2E(x,y))) @diff(y) E(x,y)=-((1)/(y))", Yes),
        (Both, &["p(t)= tanh t", "q(t)=((1)/(cosh t))"], "p''(t)-((2)/(q(t)))p'(t)q'(t)=0", Yes),
        (Both, &["p(t)= tanh t", "q(t)=((1)/(cosh t))"], "p''(t)+((2)/(q(t)))p'(t)q'(t)=0", No),
        (Both, &["p(t)= tanh t", "q(t)=((1)/(cosh t))"], "q''(t)+((1)/(q(t)))(p'(t)^(2)-q'(t)^(2))=0", Yes),
        (Both, &["p(t)= tanh t", "q(t)=((1)/(cosh t))"], "q''(t)-((1)/(q(t)))(p'(t)^(2)-q'(t)^(2))=0", No),
        (Both, &["p(t)=t", "q(t)=1"], "q''(t)+((1)/(q(t)))(p'(t)^(2)-q'(t)^(2))=0", No),
        (Both, &["X(x,y)=(1,y)", "f(x,y)=x^(2)y"], "X* @grad f=2xy+x^(2)y", Yes),
        (Both, &["A(u,v)=u^(4)"], "((1)/(2A(u,v))) @diff(u) A(u,v)=((2)/(u))", Yes),
        (Both, &["A(u,v)=u^(4)"], "((1)/(2A(u,v))) @diff(u) A(u,v)=((4)/(u))", No),
        (Both, &["g= ⟦1,0;0,r^(2)⟧", "b(r)=r^(2)"], "((b'(0))/(2b(0)))", Nothing),
    ]);
}

/// A9 自分の例
#[test]
#[ignore = "未対応: 読めない・断る（docs/record-derivatives-dk2.md の A9）"]
fn unread_more_covariant() {
    check(&[
        (Both, &["g=((dx^(2)+dy^(2))/(y^(2)))"], "{Gamma}_(xy)^(x)=-((1)/(y))", Yes),
        (Both, &["g=((dx^(2)+dy^(2))/(y^(2)))"], "{Gamma}_(xy)^(x)=((1)/(y))", No),
        (Both, &["g=((dx^(2)+dy^(2))/(y^(2)))"], "{Gamma}_(xx)^(y)=((1)/(y))", Yes),
        (Both, &["g=((dx^(2)+dy^(2))/(y^(2)))", "Y(x,y)=(1,0)"], "@bdiff(Y) Y=(0,((1)/(y)))", Yes),
        (Both, &["g=((dx^(2)+dy^(2))/(y^(2)))", "Y(x,y)=(1,0)"], "@bdiff(Y) Y=(0,0)", No),
        (Both, &["g=((dx^(2)+dy^(2))/(y^(2)))", "X(x,y)=(0,1)"], "@bdiff(X) X=(0,-((1)/(y)))", Yes),
        (Both, &["g=((dx^(2)+dy^(2))/(y^(2)))", "X(x,y)=(0,1)"], "@bdiff(X) X=(0,0)", No),
        (Both, &["X(x,y)=(1,y)", "Y(x,y)=(y,x)", "f(x,y)=x^(2)y"], "@bdiff(X) (fY)=f @bdiff(X) Y+(Xf)Y", Yes),
        (Both, &["X(x,y)=(1,y)", "Y(x,y)=(y,x)", "f(x,y)=x^(2)y"], "@bdiff(X) (fY)=f @bdiff(X) Y", No),
        (Both, &["X(x,y)=(1,y)", "Y(x,y)=(y,x)", "f(x,y)=x^(2)y"], "@bdiff(fX) Y=f @bdiff(X) Y", Yes),
        (Both, &["X(x,y)=(1,y)", "Y(x,y)=(y,x)", "f(x,y)=x^(2)y"], "@bdiff(fX) Y=2f @bdiff(X) Y", No),
        (Both, &["X(x,y)=(1,y)", "f(x,y)=x^(2)y"], "@bdiff(X) f=2xy+x^(2)y", Yes),
        (Both, &["X(x,y)=(1,y)", "f(x,y)=x^(2)y"], "@bdiff(X) f=2xy", No),
        (Both, &["X(x,y)=(1,y)", "Y(x,y)=(y,x)", "f(x,y)=x^(2)y"], "(X* @grad )(fY)=f(X* @grad )Y+(X* @grad f)Y", Yes),
        (Both, &["X(x,y)=(1,y)", "Y(x,y)=(y,x)", "f(x,y)=x^(2)y"], "(X* @grad )(fY)=f(X* @grad )Y", No),
        (Both, &["X(x,y)=(1,y)", "Y(x,y)=(y,x)"], "@lim(h,0) ((Y((x,y)+hX(x,y))-Y(x,y))/(h))=(y,1)", Yes),
        (Both, &["X(x,y)=(1,y)", "Y(x,y)=(y,x)"], "@lim(h,0) ((Y((x,y)+hX(x,y))-Y(x,y))/(h))=(1,y)", No),
        (Both, &["X(u,v)=(v,1)", "Y(u,v)=(uv,u)"], "@bdiff(X) Y=(v^(2)+u,v)", Yes),
        (Both, &["X(u,v)=(v,1)", "Y(u,v)=(uv,u)"], "@bdiff(X) Y=(v^(2),v)", No),
        (Both, &["g= ⟦1,0;0,r^(2)⟧"], "{Gamma}_(r theta)^(theta)(0,0)", Nothing),
    ]);
}

/// B1 外微分
#[test]
fn exterior_derivatives() {
    check(&[
        (Both, &["{omega} =x dy"], "d {omega} =dx∧dy", Yes),
        (Both, &["{omega} =x dy"], "d {omega} =-dx∧dy", No),
        (Both, &["{omega} =x dy"], "d {omega} =dy∧dx", No),
        (Both, &["{omega} =x dy"], "d(d {omega} )=0", Yes),
        (Both, &["{omega} =x dy"], "d(d {omega} )=dx∧dy", No),
        (Both, &["{omega} =x dy"], "dd {omega} =0", Yes),
        (Both, &["{omega} =x dy", "f(x,y)=x^(2)y"], "d(f {omega} )=df∧ {omega} +f d {omega}", Yes),
        (Both, &["{omega} =x dy", "f(x,y)=x^(2)y"], "d(f {omega} )=df∧ {omega} -f d {omega}", No),
        (Both, &["{omega} =x dy", "f(x,y)=x^(2)y"], "d(f {omega} )=3x^(2)y dx∧dy", Yes),
        (Both, &["{omega} =x dy", "f(x,y)=x^(2)y"], "d(f {omega} )=2x^(2)y dx∧dy", No),
        (Both, &["{omega} =P(x,y) dx+Q(x,y) dy"], "d {omega} =( @diff(x) Q - @diff(y) P )dx∧dy", Yes),
        (Both, &["{omega} =P(x,y) dx+Q(x,y) dy"], "d {omega} =( @diff(x) Q + @diff(y) P )dx∧dy", No),
        (Both, &["f(x,y)=x^(2)y"], "d(df)=0", Yes),
        (Both, &["f(x,y)=x^(2)y"], "d(df)=dx∧dy", No),
        (Both, &["f(x,y)=x^(2)y"], "ddf=0", Yes),
    ]);
}

/// B1 外微分
#[test]
#[ignore = "未対応: 読めない・断る（docs/record-derivatives-dk2.md の B1）"]
fn unread_exterior_derivatives() {
    check(&[
        (Both, &["f(x,y)=x^(2)y"], "d^(2)f=0", Yes),
    ]);
}

/// B2 grad・rot・div
#[test]
fn grad_rot_div() {
    check(&[
        (Both, &["f(x,y,z)=x^(2)y+ sin z"], "df=2xy dx+x^(2) dy+ cos z dz", Yes),
        (Both, &["f(x,y,z)=x^(2)y+ sin z"], "df=2xy dx+x^(2) dy- cos z dz", No),
        (Both, &["f(x,y,z)=x^(2)y+ sin z"], "@grad f=(df)^(♯)", Yes),
        (Both, &["F(x,y,z)=(yz,x^(2),xy+z^(2))"], "@rot F=(⋆dF^(♭))^(♯)", Yes),
        (Both, &["F(x,y,z)=(yz,x^(2),xy+z^(2))"], "@rot F=-(⋆dF^(♭))^(♯)", No),
        (Both, &["F(x,y,z)=(yz,x^(2),xy+z^(2))"], "@div F=⋆d⋆F^(♭)", Yes),
        (Both, &["F(x,y,z)=(yz,x^(2),xy+z^(2))"], "@div F=-⋆d⋆F^(♭)", No),
        (Both, &[], "d(yz dy∧dz+x^(2) dz∧dx+(xy+z^(2)) dx∧dy)=2z dx∧dy∧dz", Yes),
        (Both, &[], "d(yz dy∧dz+x^(2) dz∧dx+(xy+z^(2)) dx∧dy)=(2z+2x) dx∧dy∧dz", No),
        (Both, &["F(x,y,z)=(yz,x^(2),xy+z^(2))"], "@div ( @rot F)=0", Yes),
        (Both, &["f(x,y,z)=x^(2)y+ sin z"], "@rot ( @grad f)=0", Yes),
    ]);
}

/// B3 定義 X(ω(Y))−Y(ω(X))−ω([X,Y])
#[test]
fn exterior_derivative_on_two_fields() {
    check(&[
        (Both, &["X(x,y)=(1,y)", "Y(x,y)=(xy,x)"], "X* @grad (x^(2))-Y* @grad (xy)-x(X* @grad x-Y* @grad y)=x-xy^(2)", Yes),
        (Both, &["{omega} =x dy", "X(x,y)=(1,y)", "Y(x,y)=(xy,x)"], "@forall(x) @forall(y) d {omega} (X,Y)=x-xy^(2)", Yes),
        (Both, &["{omega} =x dy", "X(x,y)=(1,y)", "Y(x,y)=(xy,x)"], "@forall(x) @forall(y) d {omega} (X,Y)=x+xy^(2)", No),
        (Both, &["{omega} =x dy", "X(x,y)=(1,y)", "Y(x,y)=(xy,x)"], "{iota}_(Y) {iota}_(X)d {omega} = {cal_L}_(X)( {iota}_(Y) {omega} )- {cal_L}_(Y)( {iota}_(X) {omega} )- {iota}_([X,Y]) {omega}", Yes),
        (Both, &["{omega} =x dy", "X(x,y)=(1,y)", "Y(x,y)=(xy,x)"], "{iota}_(Y) {iota}_(X)d {omega} = {cal_L}_(X)( {iota}_(Y) {omega} )- {cal_L}_(Y)( {iota}_(X) {omega} )+ {iota}_([X,Y]) {omega}", No),
        (Both, &["X(x,y)=(1,y)", "Y(x,y)=(xy,x)"], "@forall(x) @forall(y) X(x,y)* @grad (x^(2))-Y(x,y)* @grad (xy)-x(1-x)=x-xy^(2)", Yes),
        (Both, &["X(x,y)=(1,y)", "Y(x,y)=(xy,x)"], "@forall(x) @forall(y) X(x,y)* @grad (x^(2))-Y(x,y)* @grad (xy)=x-xy^(2)", No),
    ]);
}

/// B3 定義 X(ω(Y))−Y(ω(X))−ω([X,Y])
#[test]
#[ignore = "未対応: 読めない・断る（docs/record-derivatives-dk2.md の B3）"]
fn unread_exterior_derivative_on_two_fields() {
    check(&[
        (Both, &["{omega} =x dy", "X(x,y)=(1,y)", "Y(x,y)=(xy,x)"], "d {omega} (X,Y)=X( {omega} (Y))-Y( {omega} (X))- {omega} ([X,Y])", Yes),
        (Both, &["{omega} =x dy", "X(x,y)=(1,y)", "Y(x,y)=(xy,x)"], "d {omega} (X,Y)=X( {omega} (Y))-Y( {omega} (X))", No),
        (Both, &["{omega} =x dy", "X(x,y)=(1,y)", "Y(x,y)=(xy,x)"], "d {omega} (X,Y)=X( {omega} (Y))-Y( {omega} (X))+ {omega} ([X,Y])", No),
        (Both, &["{omega} =x dy"], "@falling(d {omega},(2,3)) ((1,3),(6,2))=-16", Yes),
        (Both, &["{omega} =x dy"], "@falling(d {omega},(2,3)) ((1,3),(6,2))=16", No),
        (Both, &["{omega} =x dy"], "@falling(d {omega},(2,3)) ((1,3),(6,2))", Is(-16.0)),
    ]);
}

/// B4 定義（小さな四辺形・円のまわりの積分）
#[test]
fn exterior_derivative_as_a_limit_of_integrals() {
    check(&[
        (Both, &["P(x,y)=0", "Q(x,y)=x"], "@lim(h,0) ((1)/(h^(2)))( @int(t,0,h)(P(t,0)) + @int(t,0,h)(Q(h,t)) - @int(t,0,h)(P(t,h)) - @int(t,0,h)(Q(0,t)) )=1", Yes),
        (Both, &["P(x,y)=0", "Q(x,y)=x"], "@lim(h,0) ((1)/(h^(2)))( @int(t,0,h)(P(t,0)) + @int(t,0,h)(Q(h,t)) - @int(t,0,h)(P(t,h)) - @int(t,0,h)(Q(0,t)) )=-1", No),
        (Both, &["P(x,y)=0", "Q(x,y)=x"], "@lim(h,0) ((1)/(h^(2)))( @int(t,0,h)(P(t,0)) + @int(t,0,h)(Q(h,t)) - @int(t,0,h)(P(t,h)) - @int(t,0,h)(Q(0,t)) )", Is(1.0)),
        (Both, &["P(x,y)=-y^(2)", "Q(x,y)=x^(2)y"], "@lim(h,0) ((1)/(h^(2)))( @int(t,0,h)(P(1+t,2)) + @int(t,0,h)(Q(1+h,2+t)) - @int(t,0,h)(P(1+t,2+h)) - @int(t,0,h)(Q(1,2+t)) )", Is(8.0)),
        (Both, &["P(x,y)=-y^(2)", "Q(x,y)=x^(2)y"], "@lim(h,0) ((1)/(h^(2)))( @int(t,0,h)(P(1+t,2)) + @int(t,0,h)(Q(1+h,2+t)) - @int(t,0,h)(P(1+t,2+h)) - @int(t,0,h)(Q(1,2+t)) )=8", Yes),
        (Both, &["P(x,y)=-y^(2)", "Q(x,y)=x^(2)y"], "@lim(h,0) ((1)/(h^(2)))( @int(t,0,h)(P(1+t,2)) + @int(t,0,h)(Q(1+h,2+t)) - @int(t,0,h)(P(1+t,2+h)) - @int(t,0,h)(Q(1,2+t)) )=0", No),
        (Both, &[], "@lim(r,0) ((1)/(pi r^(2))) @int(t,0,2 pi)((r cos t)(r cos t))", Is(1.0)),
        (Both, &[], "@intset((x,y),x^(2)+y^(2)=1; {d_y})(x) = pi", Yes),
        (Both, &[], "@intset((x,y),x^(2)+y^(2)=1; {d_y})(x) =- pi", No),
    ]);
}

/// B4 定義（小さな四辺形・円のまわりの積分）
#[test]
#[ignore = "未対応: 読めない・断る（docs/record-derivatives-dk2.md の B4）"]
fn unread_exterior_derivative_as_a_limit_of_integrals() {
    check(&[
        (Both, &[], "@lim(r,0) ((1)/(pi r^(2))) @intset((x,y),x^(2)+y^(2)=r^(2); {d_y})(x)", Is(1.0)),
    ]);
}

/// B5 余微分
#[test]
fn codifferentials() {
    check(&[
        (Both, &["{omega} =x^(2) dx+yz dy+xz dz"], "{delta} {omega} =-(2x+z+x)", Yes),
        (Both, &["{omega} =x^(2) dx+yz dy+xz dz"], "{delta} {omega} =2x+z+x", No),
        (Both, &["{omega} =x^(2) dx+yz dy+xz dz"], "{delta} {delta} {omega} =0", Yes),
        (Both, &["{omega} =x^(2) dx+yz dy+xz dz"], "{delta} {omega} =-⋆d⋆ {omega}", Yes),
        (Both, &["{omega} =x^(2) dx+yz dy+xz dz"], "{delta} {omega} =⋆d⋆ {omega}", No),
        (Both, &["{beta} =xy dy∧dz+z^(2) dx∧dy"], "{delta} {delta} {beta} =0", Yes),
        (Both, &["{beta} =xy dy∧dz+z^(2) dx∧dy"], "{delta} {delta} {beta} =x", No),
        (Both, &["{beta} =xy dy∧dz+z^(2) dx∧dy"], "{delta} {beta} =⋆d⋆ {beta}", Yes),
        (Both, &["{beta} =xy dy∧dz+z^(2) dx∧dy"], "{delta} {beta} =-⋆d⋆ {beta}", No),
        (Both, &["{beta} =xy dy∧dz+z^(2) dx∧dy"], "{delta} {beta} =-x dz", Yes),
        (Both, &["{beta} =xy dy∧dz+z^(2) dx∧dy"], "{delta} {beta} =x dz", No),
        (Both, &[], "dirac (xy dy∧dz+z^(2) dx∧dy)=-x dz", Yes),
        (Both, &["f(x,y,z)=x^(2)y+z^(3)"], "{delta} df=- @lap f", Yes),
        (Both, &["f(x,y,z)=x^(2)y+z^(3)"], "{delta} df= @lap f", No),
        (Both, &["f(x,y,z)=x^(2)y+z^(3)"], "{delta} df=-2y-6z", Yes),
        (Both, &["f(x,y,z)=x^(2)y+z^(3)"], "{delta} df=2y+6z", No),
        (Both, &["f(x,y)=x^(3)-3xy^(2)"], "{delta} df=0", Yes),
        (Both, &["f(x,y)=x^(3)-3xy^(2)"], "{delta} df=1", No),
        (Both, &["f(x,y,z)=x^(2)y+z^(3)"], "{delta} f=1", No),
        (Both, &["f(x,y,z)=x^(2)y+z^(3)"], "dirac (df)=- @lap f", Yes),
        (Both, &["f(x,y,z)=x^(2)y+z^(3)"], "dirac (df)= @lap f", No),
        (Both, &["f(x,y,z)=x^(2)y+z^(3)"], "d {delta} f+ {delta} df=- @lap f", Yes),
        (Both, &["f(x,y,z)=x^(2)y+z^(3)"], "d {delta} f+ {delta} df= @lap f", No),
        (Both, &["f(x,y,z)=x^(2)y+z^(3)"], "@fdiff(H) f=- @lap f", Yes),
        (Both, &["f(x,y,z)=x^(2)y+z^(3)"], "@fdiff(H) f= @lap f", No),
        (Both, &["{omega} =x^(2) dx+yz dy+xz dz"], "dirac ( {omega} )=-3x-z", Yes),
        (Both, &["{omega} =x^(2) dx+yz dy+xz dz"], "dirac ( {omega} )=3x+z", No),
        (Both, &["{omega} =x^(2) dx+yz dy+xz dz"], "@fdiff(H) {omega} =-2 dx", Yes),
        (Both, &["{omega} =x^(2) dx+yz dy+xz dz"], "@fdiff(H) {omega} =2 dx", No),
        (Both, &["f(x,y,z)=x^(2)y+z^(3)"], "{delta} f=f", No),
        (Both, &["f(x,y)=x+1"], "{delta} f=1", No),
    ]);
}

/// B5 余微分
#[test]
#[ignore = "未対応: 間違った値・真偽（docs/record-derivatives-dk2.md の B5）"]
fn wrong_codifferentials() {
    check(&[
        (Both, &["f(x,y,z)=x^(2)y+z^(3)"], "{delta} f=0", Yes),
        (Both, &["f(x,y)=x^(2)+y^(2)"], "{delta} f=0", Yes),
        (Both, &["f(x,y)=x+1"], "{delta} f=0", Yes),
    ]);
}

/// B5 余微分
#[test]
#[ignore = "未対応: 読めない・断る（docs/record-derivatives-dk2.md の B5）"]
fn unread_codifferentials() {
    check(&[
        (Both, &["{omega} =x^(2) dx+yz dy+xz dz"], "d^(∗) {omega} =-3x-z", Yes),
        (Both, &["{omega} =x^(2) dx+yz dy+xz dz"], "d^(∗) {omega} =3x+z", No),
        (Both, &["{omega} =x^(2) dx+yz dy+xz dz"], "d^(†) {omega} =-3x-z", Yes),
        (Both, &["f(x,y,z)=x^(2)y+z^(3)"], "(d {delta} + {delta} d)f=- @lap f", Yes),
        (Both, &["f(x,y,z)=x^(2)y+z^(3)"], "(d {delta} + {delta} d)f= @lap f", No),
        (Both, &["f(x,y,z)=x^(2)y+z^(3)"], "dirac (f)=0", Yes),
        (Both, &["f(x,y,z)=x^(2)y+z^(3)"], "⋆d⋆f=0", Yes),
        (Both, &["{omega} =x^(2) dx+yz dy+xz dz"], "d^(∗) {omega} =-3x-z", Yes),
        (Both, &[], "dirac (x^(2) dx)=-2x", Yes),
        (Both, &[], "dirac (x^(2) dx)=2x", No),
    ]);
}

/// B6 星・余微分の成分の式
#[test]
fn codifferential_in_components() {
    check(&[
        (Both, &["A(x,y,z)=x^(2)", "B(x,y,z)=yz", "C(x,y,z)=xz"], "⋆d⋆(A(x,y,z) dx+B(x,y,z) dy+C(x,y,z) dz)=3x+z", Yes),
        (Both, &["A(x,y,z)=x^(2)", "B(x,y,z)=yz", "C(x,y,z)=xz"], "⋆d⋆(A(x,y,z) dx+B(x,y,z) dy+C(x,y,z) dz)=-3x-z", No),
        (Both, &["A(x,y,z)=x^(2)", "B(x,y,z)=yz", "C(x,y,z)=xz"], "d(A(x,y,z) dy∧dz+B(x,y,z) dz∧dx+C(x,y,z) dx∧dy)=(3x+z) dx∧dy∧dz", Yes),
        (Both, &["A(x,y,z)=x^(2)", "B(x,y,z)=yz", "C(x,y,z)=xz"], "d(A(x,y,z) dy∧dz+B(x,y,z) dz∧dx+C(x,y,z) dx∧dy)=(x+z) dx∧dy∧dz", No),
        (Both, &["{omega} =P(x,y,z) dx+Q(x,y,z) dy+R(x,y,z) dz"], "{delta} {omega} =- @diff(x) P - @diff(y) Q - @diff(z) R", Yes),
        (Both, &["{omega} =P(x,y,z) dx+Q(x,y,z) dy+R(x,y,z) dz"], "{delta} {omega} = @diff(x) P + @diff(y) Q + @diff(z) R", No),
    ]);
}

/// B7 極座標の星と余微分
#[test]
fn polar_star() {
    check(&[
        (Both, &["ds^(2)=dr^(2)+r^(2)d theta ^(2)"], "⋆dr=r d theta", Yes),
        (Both, &["ds^(2)=dr^(2)+r^(2)d theta ^(2)"], "⋆dr=d theta", No),
        (Both, &["ds^(2)=dr^(2)+r^(2)d theta ^(2)"], "⋆d theta =-((1)/(r)) dr", Yes),
        (Both, &["ds^(2)=dr^(2)+r^(2)d theta ^(2)"], "{delta} dr=-((1)/(r))", Yes),
        (Both, &["ds^(2)=dr^(2)+r^(2)d theta ^(2)"], "{delta} dr=((1)/(r))", No),
        (Both, &["ds^(2)=dr^(2)+r^(2)d theta ^(2)"], "{delta} dr=0", No),
        (Both, &["ds^(2)=dr^(2)+r^(2)d theta ^(2)"], "{delta} d theta =0", Yes),
        (Both, &["ds^(2)=dr^(2)+r^(2)d theta ^(2)"], "dirac (r^(2) dr)=-3r", Yes),
        (Both, &["ds^(2)=dr^(2)+r^(2)d theta ^(2)"], "dirac (r^(2) dr)=-2r", No),
        (Both, &["ds^(2)=dr^(2)+r^(2)d theta ^(2)"], "dirac (r^(2) d theta )=0", Yes),
        (Both, &["ds^(2)=dr^(2)+r^(2)d theta ^(2)", "f(r, theta )=r^(3) cos theta"], "{delta} df=-8r cos theta", Yes),
        (Both, &["ds^(2)=dr^(2)+r^(2)d theta ^(2)", "f(r, theta )=r^(3) cos theta"], "{delta} df=8r cos theta", No),
        (Both, &["ds^(2)=dr^(2)+r^(2)d theta ^(2)", "f(r, theta )=r^(3) cos theta"], "-((1)/(r)) @diff(r) (r @diff(r) f(r, theta ))-((1)/(r^(2))) @diff(theta,2) f(r, theta )=-8r cos theta", Yes),
        (Both, &["ds^(2)=dr^(2)+r^(2)d theta ^(2)", "f(r, theta )=r^(3) cos theta"], "-((1)/(r)) @diff(r) (r @diff(r) f(r, theta ))-((1)/(r^(2))) @diff(theta,2) f(r, theta )=8r cos theta", No),
    ]);
}

/// B8 内積での定義
#[test]
fn codifferential_by_inner_products() {
    check(&[
        (Both, &[], "@int(y,-1,1)(@int(x,-1,1)((-2x(1-y^(2)))(xy^(2)))) = @int(y,-1,1)(@int(x,-1,1)((1-x^(2))(1-y^(2))(-y^(2))))", Yes),
        (Both, &[], "@int(y,-1,1)(@int(x,-1,1)((-2x(1-y^(2)))(xy^(2)))) = @int(y,-1,1)(@int(x,-1,1)((1-x^(2))(1-y^(2))y^(2)))", No),
        (Both, &["a(x)= sin ( pi x)", "b(x)=x^(2)"], "@int(x,0,1)(a'(x)b(x)) =- @int(x,0,1)(a(x)b'(x))", Yes),
        (Both, &["a(x)= sin ( pi x)", "b(x)=x^(2)"], "@int(x,0,1)(a'(x)b(x)) = @int(x,0,1)(a(x)b'(x))", No),
        (Both, &["a(x)=x", "b(x)=x^(2)"], "@int(x,0,1)(a'(x)b(x)) =- @int(x,0,1)(a(x)b'(x))", No),
        (Both, &["a(x,y)=(1-x^(2))(1-y^(2))", "{beta} =xy^(2) dx"], "@dot(da,{beta}) =-2x^(2)y^(2)(1-y^(2))", Yes),
        (Both, &["a(x,y)=(1-x^(2))(1-y^(2))", "{beta} =xy^(2) dx"], "@dot(da,{beta}) =2x^(2)y^(2)(1-y^(2))", No),
        (Both, &["a(x,y)=(1-x^(2))(1-y^(2))", "{beta} =xy^(2) dx"], "da∧⋆ {beta} =-2x^(2)y^(2)(1-y^(2)) dx∧dy", Yes),
        (Both, &["a(x,y)=(1-x^(2))(1-y^(2))", "{beta} =xy^(2) dx"], "da∧⋆ {beta} =2x^(2)y^(2)(1-y^(2)) dx∧dy", No),
        (Both, &["a(x,y)=(1-x^(2))(1-y^(2))", "{beta} =xy^(2) dx"], "d(a⋆ {beta} )=da∧⋆ {beta} -a∧⋆ {delta} {beta}", Yes),
        (Both, &["a(x,y)=(1-x^(2))(1-y^(2))", "{beta} =xy^(2) dx"], "d(a⋆ {beta} )=da∧⋆ {beta} +a∧⋆ {delta} {beta}", No),
    ]);
}

/// B8 内積での定義
#[test]
#[ignore = "未対応: 読めない・断る（docs/record-derivatives-dk2.md の B8）"]
fn unread_codifferential_by_inner_products() {
    check(&[
        (Both, &["a(x,y)=(1-x^(2))(1-y^(2))", "{beta} =xy^(2) dx"], "@intset([-1,1]×[-1,1]; {form})(da∧⋆ {beta}) =-((16)/(45))", Yes),
        (Both, &["a(x,y)=(1-x^(2))(1-y^(2))", "{beta} =xy^(2) dx"], "@intset([-1,1]×[-1,1]; {form})(da∧⋆ {beta}) =((16)/(45))", No),
    ]);
}

/// B9 自分の例
#[test]
fn more_exterior() {
    check(&[
        (Both, &["{omega} =x_1 dx_2+x_3x_4 dx_1"], "d {omega} =dx_1∧dx_2+x_4 dx_3∧dx_1+x_3 dx_4∧dx_1", Yes),
        (Both, &["{omega} =x_1 dx_2+x_3x_4 dx_1"], "d {omega} =dx_1∧dx_2+x_4 dx_1∧dx_3+x_3 dx_4∧dx_1", No),
        (Both, &["{eta} =u^(2) dv"], "d {eta} =2u du∧dv", Yes),
        (Both, &["{eta} =u^(2) dv"], "d {eta} =2u dv∧du", No),
        (Both, &["{eta} =u^(2) dv"], "{delta} {eta} =0", Yes),
        (Both, &["{eta} =v dv"], "d {eta} =0", Yes),
        (Both, &["{eta} =v dv"], "d {eta} =dv", No),
        (Both, &["{omega} =((-y dx+x dy)/(x^(2)+y^(2)))"], "d {omega} =0", Yes),
        (Both, &["{omega} =((-y dx+x dy)/(x^(2)+y^(2)))"], "d {omega} =dx∧dy", No),
        (Both, &["{omega} =((-y dx+x dy)/(x^(2)+y^(2)))"], "{delta} {omega} =0", Yes),
        (Both, &["{omega} =((-y dx+x dy)/(x^(2)+y^(2)))"], "@intset((x,y),x^(2)+y^(2)=1; {form})({omega}) =2 pi", Yes),
        (Both, &["{omega} =((-y dx+x dy)/(x^(2)+y^(2)))"], "@intset((x,y),x^(2)+y^(2)=1; {form})({omega}) =0", No),
        (Both, &["{omega} =((x dx+y dy)/(x^(2)+y^(2)))"], "{delta} {omega} =0", Yes),
        (Both, &["{omega} =((x dx+y dy)/(x^(2)+y^(2)))"], "{delta} {omega} =1", No),
        (Both, &["{omega} =e^(xy) dx"], "d {omega} =-xe^(xy) dx∧dy", Yes),
        (Both, &["{omega} =e^(xy) dx"], "d {omega} =xe^(xy) dx∧dy", No),
        (Both, &["{omega} =e^(xy) dx"], "{delta} {omega} =-ye^(xy)", Yes),
        (Both, &["{omega} =e^(xy) dx"], "{delta} {omega} =ye^(xy)", No),
        (Both, &["$k=3", "{omega} =x^(k) dy"], "d {omega} =3x^(2) dx∧dy", Yes),
        (Both, &["$k=3", "{omega} =x^(k) dy"], "d {omega} =2x^(2) dx∧dy", No),
        (Both, &["{omega} = abs(x) dy"], "d {omega} =dx∧dy", No),
        (Both, &["{omega} = abs(x) dy"], "d {omega} =0", No),
        (Both, &["{eta} =v dv"], "d {eta} =du∧dv", No),
        (Both, &["{omega} =y dx+z dy+x dz"], "⋆d {omega} =-(dx+dy+dz)", Yes),
        (Both, &["{omega} =y dx+z dy+x dz"], "⋆d {omega} =dx+dy+dz", No),
        (Both, &["{omega} =y dx+z dy+x dz"], "{delta} {omega} =0", Yes),
        (Both, &["{omega} =y dx+z dy+x dz"], "{delta} d {omega} =0", Yes),
        (Both, &["{omega} =y dx+z dy+x dz"], "{delta} d {omega} =dx", No),
    ]);
}

/// C1 密度の記号
#[test]
fn densities() {
    check(&[
        (Both, &["mu = {lambda}", "nu (A)= @intset((x,y),(x,y)∈A; {d_x})(2x)"], "@rnd(nu,mu,((1)/(2)))", Is(1.0)),
        (Both, &["mu = {lambda}", "nu (A)= @intset((x,y),(x,y)∈A; {d_x})(2x)"], "@rnd(nu,mu,((1)/(2))) =1", Yes),
        (Both, &["mu = {lambda}", "nu (A)= @intset((x,y),(x,y)∈A; {d_x})(2x)"], "@rnd(nu,mu,((1)/(2))) =((1)/(2))", No),
        (Both, &["mu = {lambda}", "nu (A)= @intset((x,y),(x,y)∈A; {d_x})(2x)"], "@ll((nu),(mu))", Yes),
        (Both, &["mu = {lambda}", "nu (A)= @intset((x,y),(x,y)∈A; {d_x})(2x)"], "nu ⟂ mu", No),
        (Both, &["mu = @restrict({lambda},[0,1])", "d nu =2x d mu"], "@ll((nu),(mu))", Yes),
        (Both, &["mu = @restrict({lambda},[0,1])", "d nu =2x d mu"], "¬(@ll((nu),(mu)))", No),
        (Both, &["d nu =2x dx"], "@rnd(nu,{lambda},3) =6", Yes),
        (Both, &["d nu =2x dx"], "@rnd(nu,{lambda},3) =9", No),
        (Both, &["mu = {lambda}", "nu (A)= @intset((x,y),(x,y)∈A; {d_x})(2x)"], "@rnd(nu,mu) =2x {lambda} -a.e.", Yes),
    ]);
}

/// C1 密度の記号
#[test]
#[ignore = "未対応: 間違った値・真偽（docs/record-derivatives-dk2.md の C1）"]
fn wrong_densities() {
    check(&[
        (Both, &["mu = {lambda}", "nu (A)= @intset((x,y),(x,y)∈A; {d_x})(2x)"], "d nu =2x d mu", Yes),
        (Both, &["mu = {lambda}", "nu (A)= @intset((x,y),(x,y)∈A; {d_x})(2x)"], "d nu =3x d mu", No),
    ]);
}

/// C1 密度の記号
#[test]
#[ignore = "未対応: 読めない・断る（docs/record-derivatives-dk2.md の C1）"]
fn unread_densities() {
    check(&[
        (Both, &["mu = {lambda}", "nu (A)= @intset((x,y),(x,y)∈A; {d_x})(2x)"], "@rnd(nu,mu) =2x", Yes),
        (Both, &["mu = {lambda}", "nu (A)= @intset((x,y),(x,y)∈A; {d_x})(2x)"], "@rnd(nu,mu) =x", No),
        (Both, &["mu = @restrict({lambda},[0,1])", "d nu =2x d mu"], "@rnd(nu,mu) =2x", Yes),
        (Both, &["mu = @restrict({lambda},[0,1])", "d nu =2x d mu"], "@rnd(nu,mu) =x", No),
        (Both, &["d nu =2x dx"], "@rnd(nu,{lambda}) =2x", Yes),
        (Both, &["d nu =2x dx"], "@rnd(nu,{lambda}) =x^(2)", No),
        (Both, &["d nu =2x dx"], "@diff(x) nu =2x", Yes),
        (Both, &["d nu =2x dx"], "nu '(x)=2x", Yes),
        (Both, &["nu (A)= @intset((x,y),(x,y)∈A; {d_x})(2x)"], "d nu =2x dx", Yes),
        (Both, &["nu (A)= @intset((x,y),(x,y)∈A; {d_x})(2x)"], "d nu =3x dx", No),
    ]);
}

/// C2 定義（区間・和・スライダー）
#[test]
fn densities_give_back_the_measure() {
    check(&[
        (Both, &["mu = {lambda}", "nu (A)= @intset((x,y),(x,y)∈A; {d_x})(2x)"], "nu ([0,1])= @lebint([0,1]; mu)(@rnd(nu,mu))", Yes),
        (Both, &["mu = {lambda}", "nu (A)= @intset((x,y),(x,y)∈A; {d_x})(2x)"], "nu ([0,1])=2 @lebint([0,1]; mu)(@rnd(nu,mu))", No),
        (Both, &["mu = {lambda}", "nu (A)= @intset((x,y),(x,y)∈A; {d_x})(2x)"], "nu ([0,((1)/(2))]∪[((3)/(4)),1])= @lebint([0,((1)/(2))]∪[((3)/(4)),1]; mu)(2x)", Yes),
        (Both, &["mu = {lambda}", "nu (A)= @intset((x,y),(x,y)∈A; {d_x})(2x)"], "nu ([0,((1)/(2))]∪[((3)/(4)),1])= @lebint([0,((1)/(2))]∪[((3)/(4)),1]; mu)(x)", No),
        (Both, &["nu (A)= @intset((x,y),(x,y)∈A; {d_x})(2x)"], "nu ([0,((1)/(2))]∪[((3)/(4)),1])", Is(0.6875)),
        (Both, &["nu (A)= @intset((x,y),(x,y)∈A; {d_x})(2x)"], "nu ([0,1])", Is(1.0)),
        (Both, &["mu = {lambda}", "nu (A)= @intset((x,y),(x,y)∈A; {d_x})(2x)"], "@lebint([0,1]; mu)(@rnd(nu,mu))", Is(1.0)),
        (Both, &["$a=0.3", "mu = {lambda}", "nu (A)= @intset((x,y),(x,y)∈A; {d_x})(2x)", "A=⦃x∣x∈([0,a])⦄"], "nu (A)= @intset((x,y),(x,y)∈A; {d_A},{by_mu})(@rnd(nu,mu))", Yes),
        (Both, &["$a=0.3", "mu = {lambda}", "nu (A)= @intset((x,y),(x,y)∈A; {d_x})(2x)", "A=⦃x∣x∈([0,a])⦄"], "nu (A)= @intset((x,y),(x,y)∈A; {d_A},{by_mu})(@rnd(nu,mu)) +1", No),
        (Saved, &["$a=0.3", "nu (A)= @intset((x,y),(x,y)∈A; {d_x})(2x)", "A=[0,a]"], "nu (A)", Is(0.089999999999999997)),
        (Both, &["$a=0.3", "nu (A)= @intset((x,y),(x,y)∈A; {d_x})(2x)", "A=⦃x∣x∈([0,a])⦄"], "nu (A)", Is(0.089999999999999997)),
        (Saved, &["$a=0.3", "nu (A)= @intset((x,y),(x,y)∈A; {d_x})(2x)", "A=[0,a]"], "nu (A)=a^(2)", Yes),
        (Both, &["$a=0.3", "nu (A)= @intset((x,y),(x,y)∈A; {d_x})(2x)", "A=⦃x∣x∈([0,a])⦄"], "nu (A)=a^(2)", Yes),
        (Saved, &["$a=0.3", "nu (A)= @intset((x,y),(x,y)∈A; {d_x})(2x)", "A=[0,a]"], "nu (A)=a", No),
        (Both, &["$a=0.3", "nu (A)= @intset((x,y),(x,y)∈A; {d_x})(2x)", "A=⦃x∣x∈([0,a])⦄"], "nu (A)=a", No),
        (Both, &["$a=0.3"], "@int(x,0,a)(2x)", Is(0.089999999999999997)),
        (Both, &["$a=0.3", "nu (A)= @intset((x,y),(x,y)∈A; {d_x})(2x)"], "nu ([0,a])= @lebint([0,a]; {lambda})(@rnd(nu,{lambda}))", Yes),
        (Both, &["$a=0.3", "nu (A)= @intset((x,y),(x,y)∈A; {d_x})(2x)"], "nu ([0,a])=2 @lebint([0,a]; {lambda})(@rnd(nu,{lambda}))", No),
        (Both, &["$a=0.3", "nu (A)= @intset((x,y),(x,y)∈A; {d_x})(2x)"], "nu ([a,1])=1-a^(2)", Yes),
        (Both, &["$a=0.3", "nu (A)= @intset((x,y),(x,y)∈A; {d_x})(2x)"], "nu ([a,1])=1-a", No),
        (Both, &["$a=0.3", "nu (A)= @intset((x,y),(x,y)∈A; {d_x})(2x)"], "nu ([0,a]∪[((1)/(2)),1])=a^(2)+((3)/(4))", Yes),
        (Both, &["$a=0.3", "nu (A)= @intset((x,y),(x,y)∈A; {d_x})(2x)"], "nu ([0,a]∪[((1)/(2)),1])=a^(2)+((1)/(2))", No),
        (Both, &["$q=0.01"], "{lambda} ([((1)/(2))-q,((1)/(2))+q])", Is(0.02)),
        (Both, &["$q=0.01"], "{lambda} ([0.5-q,0.5+q])", Is(0.02)),
        (Both, &["$q=0.01"], "{lambda} ([-q,q])", Is(0.02)),
        (Both, &["$q=0.01"], "{lambda} ([0,q])", Is(0.01)),
        (Both, &["$q=0.01"], "{lambda} ([0,1+q])", Is(1.01)),
        (Both, &["$q=0.01"], "{lambda} ([((1)/(2))-q,((1)/(2))+q])=2q", Yes),
        (Both, &["$q=0.01"], "{lambda} ([((1)/(2))-q,((1)/(2))+q])=0", No),
        (Both, &["$q=0.3"], "{lambda} ([((1)/(2))-q,((1)/(2))+q])", Is(0.59999999999999998)),
        (Both, &["$q=0.3"], "{lambda} ([((1)/(2))-q,((1)/(2))+q])=2q", Yes),
        (Both, &["$q=0.3"], "{lambda} ([((1)/(2))-q,((1)/(2))+q])=q", No),
        (Both, &["$q=0.05"], "{lambda} ([((1)/(2))-q,((1)/(2))+q])", Is(0.10000000000000001)),
        (Both, &["$q=0.05"], "{lambda} ([2-q,2+q])", Is(0.10000000000000001)),
        (Both, &["nu (A)= @intset((x,y),(x,y)∈A; {d_x})(2x)"], "((nu ([0.4,0.6]))/({lambda} ([0.4,0.6])))", Is(1.0)),
        (Both, &["nu (A)= @intset((x,y),(x,y)∈A; {d_x})(2x)"], "((nu ([0.49,0.51]))/({lambda} ([0.49,0.51])))", Is(1.0)),
        (Both, &[], "{lambda} ([0.49,0.51])", Is(0.02)),
        (Both, &["$q=0.3", "d nu =2x dx"], "nu ([((1)/(2))-q,((1)/(2))+q])", Is(0.59999999999999998)),
        (Both, &["nu (A)= @intset((x,y),(x,y)∈A; {d_x})(2x)"], "nu ([0.2,0.8])", Is(0.59999999999999998)),
        (Both, &["nu (A)= @intset((x,y),(x,y)∈A; {d_x})(2x)"], "nu ([((1)/(2))-0.3,((1)/(2))+0.3])", Is(0.59999999999999998)),
        (Both, &["$a=0.3", "nu (A)= @intset((x,y),(x,y)∈A; {d_x})(2x)"], "nu ([((1)/(2))-a,((1)/(2))+a])", Is(0.59999999999999998)),
        (Both, &["$b=0.3", "nu (A)= @intset((x,y),(x,y)∈A; {d_x})(2x)"], "nu ([0,b])", Is(0.089999999999999997)),
        (Both, &["$c=0.3", "nu (A)= @intset((x,y),(x,y)∈A; {d_x})(2x)"], "nu ([0,c])", Is(0.089999999999999997)),
        (Both, &["$k=0.3", "nu (A)= @intset((x,y),(x,y)∈A; {d_x})(2x)"], "nu ([0,k])", Is(0.089999999999999997)),
        (Both, &["$m=0.3", "nu (A)= @intset((x,y),(x,y)∈A; {d_x})(2x)"], "nu ([0,m])", Is(0.089999999999999997)),
        (Both, &["$p=0.3", "nu (A)= @intset((x,y),(x,y)∈A; {d_x})(2x)"], "nu ([0,p])", Is(0.089999999999999997)),
        (Both, &["$q=0.3"], "@intset(x,0<=x<=q; {d_x})(2x)", Is(0.089999999999999997)),
        (Both, &["$q=0.3"], "@lebint([0,q]; {lambda})(2x)", Is(0.089999999999999997)),
        (Both, &["$s=0.3", "nu (A)= @intset((x,y),(x,y)∈A; {d_x})(2x)"], "nu ([0,s])", Is(0.089999999999999997)),
        (Both, &["$b=0.3", "mu (A)= @intset((x,y),(x,y)∈A; {d_x})(2x)"], "mu ([0,b])", Is(0.089999999999999997)),
        (Saved, &["$b=0.3", "mu (A)= @intset((x,y),(x,y)∈A; {d_x})(2x)", "A=[0,b]"], "mu (A)", Is(0.089999999999999997)),
        (Both, &["$b=0.3", "mu (A)= @intset((x,y),(x,y)∈A; {d_x})(2x)", "A=⦃x∣x∈([0,b])⦄"], "mu (A)", Is(0.089999999999999997)),
        (Both, &["$b=2", "nu (A)= @intset((x,y),(x,y)∈A; {d_x})(2x)"], "nu ([0,b])", Is(4.0)),
    ]);
}

/// C2 定義（区間・和・スライダー）
#[test]
#[ignore = "未対応: 間違った値・真偽（docs/record-derivatives-dk2.md の C2）"]
fn wrong_densities_give_back_the_measure() {
    check(&[
        (Both, &["$q=0.01", "nu (A)= @intset((x,y),(x,y)∈A; {d_x})(2x)"], "nu ([((1)/(2))-q,((1)/(2))+q])", Is(0.02)),
        (Both, &["$q=0.01", "nu (A)= @intset((x,y),(x,y)∈A; {d_x})(2x)"], "((nu ([((1)/(2))-q,((1)/(2))+q]))/({lambda} ([((1)/(2))-q,((1)/(2))+q])))=1", Yes),
        (Both, &["$q=0.01", "nu (A)= @intset((x,y),(x,y)∈A; {d_x})(2x)"], "((nu ([((1)/(2))-q,((1)/(2))+q]))/({lambda} ([((1)/(2))-q,((1)/(2))+q])))=2", No),
        (Both, &["$q=0.3", "nu (A)= @intset((x,y),(x,y)∈A; {d_x})(2x)"], "((nu ([((1)/(2))-q,((1)/(2))+q]))/({lambda} ([((1)/(2))-q,((1)/(2))+q])))=1", Yes),
        (Both, &["$q=0.3", "nu (A)= @intset((x,y),(x,y)∈A; {d_x})(2x)"], "((nu ([((1)/(2))-q,((1)/(2))+q]))/({lambda} ([((1)/(2))-q,((1)/(2))+q])))=2", No),
        (Both, &["$q=0.01", "mu = {lambda}", "nu (A)= @intset((x,y),(x,y)∈A; {d_x})(2x)"], "((nu ([((1)/(2))-q,((1)/(2))+q]))/(mu ([((1)/(2))-q,((1)/(2))+q])))=1", Yes),
        (Both, &["$q=0.3", "nu (A)= @intset((x,y),(x,y)∈A; {d_x})(2x)"], "nu ([((1)/(2))-q,((1)/(2))+q])", Is(0.59999999999999998)),
        (Both, &["$q=0.3", "nu (A)= @intset((x,y),(x,y)∈A; {d_x})(2x)"], "nu ([0.5-q,0.5+q])", Is(0.59999999999999998)),
        (Both, &["$q=0.3", "nu (A)= @intset((x,y),(x,y)∈A; {d_x})(2x)"], "nu ([1-q,1+q])", Is(1.2)),
        (Both, &["$q=0.3", "nu (A)= @intset((x,y),(x,y)∈A; {d_x})(2x)"], "nu ([-q,q])", Is(0.0)),
        (Both, &["$q=0.3", "nu (A)= @intset((x,y),(x,y)∈A; {d_x})(2x)"], "nu ([0,q])", Is(0.089999999999999997)),
        (Both, &["$q=0.3", "nu (A)= @intset((x,y),(x,y)∈A; {d_x})(2x)"], "nu ([0,1+q])", Is(1.6899999999999999)),
        (Both, &["$q=0.3", "nu (A)= @intset((x,y),(x,y)∈A; {d_x})(2x)"], "nu ([0.2,q+0.3])+0.08", Is(0.40000000000000002)),
        (Both, &["$q=0.3", "nu (A)= @intset((x,y),(x,y)∈A; {d_x})(2x)"], "nu ((((1)/(2))-q,((1)/(2))+q))", Is(0.59999999999999998)),
        (Both, &["$q=0.3", "nu (A)= @intset((x,y),(x,y)∈A; {d_x})(1)"], "nu ([((1)/(2))-q,((1)/(2))+q])", Is(0.59999999999999998)),
        (Both, &["$q=0.3", "nu (A)= @intset((x,y),(x,y)∈A; {d_x})(2x)"], "nu ([0,q])=q^(2)", Yes),
        (Both, &["$q=0.3", "nu (A)= @intset((x,y),(x,y)∈A; {d_x})(2x)"], "nu ([0,q])=q", No),
    ]);
}

/// C2 定義（区間・和・スライダー）
#[test]
#[ignore = "未対応: 読めない・断る（docs/record-derivatives-dk2.md の C2）"]
fn unread_densities_give_back_the_measure() {
    check(&[
        (Saved, &["$a=0.3", "mu = {lambda}", "nu (A)= @intset((x,y),(x,y)∈A; {d_x})(2x)", "A=[0,a]"], "nu (A)= @intset((x,y),(x,y)∈A; {d_A},{by_mu})(@rnd(nu,mu)) +1", No),
        (Both, &["nu (A)= @intset((x,y),(x,y)∈A; {d_x})(2x)"], "@forall(a,0,1) nu ([0,a])=a^(2)", Yes),
        (Both, &["nu (A)= @intset((x,y),(x,y)∈A; {d_x})(2x)"], "@forall(a,0,1) nu ([0,a])=a", No),
        (Both, &["nu (A)= @intset((x,y),(x,y)∈A; {d_x})(2x)"], "@forall(A) nu (A)= @lebint(A; {lambda})(@rnd(nu,{lambda}))", Yes),
    ]);
}

/// C3 局所の比の極限
#[test]
fn local_ratios() {
    check(&[
        (Both, &["n(a,b)= @int(s,a,b)(2s)", "m(a,b)=b-a"], "@lim(r,0) ((n(c-r,c+r))/(m(c-r,c+r)))=c", No),
        (Both, &["n(a,b)= @int(s,a,b)(2s)", "m(a,b)=b-a"], "@lim(r,0) ((n(((1)/(2))-r,((1)/(2))+r))/(m(((1)/(2))-r,((1)/(2))+r)))", Is(1.0)),
        (Both, &[], "@lim(r,0) ((@int(s,((1)/(2))-r,((1)/(2))+r)(2s))/(2r))=1", Yes),
        (Both, &[], "@lim(r,0) ((@int(s,((1)/(2))-r,((1)/(2))+r)(2s))/(2r))=2", No),
    ]);
}

/// C3 局所の比の極限
#[test]
#[ignore = "未対応: 間違った値・真偽（docs/record-derivatives-dk2.md の C3）"]
fn wrong_local_ratios() {
    check(&[
        (Both, &["nu (A)= @intset((x,y),(x,y)∈A; {d_x})(2x)", "$q=0.01"], "((nu ([((1)/(2))-q,((1)/(2))+q]))/({lambda} ([((1)/(2))-q,((1)/(2))+q])))=1", Yes),
        (Both, &["nu (A)= @intset((x,y),(x,y)∈A; {d_x})(2x)", "$q=0.01"], "((nu ([((1)/(2))-q,((1)/(2))+q]))/({lambda} ([((1)/(2))-q,((1)/(2))+q])))=2", No),
    ]);
}

/// C3 局所の比の極限
#[test]
#[ignore = "未対応: 読めない・断る（docs/record-derivatives-dk2.md の C3）"]
fn unread_local_ratios() {
    check(&[
        (Both, &["mu = {lambda}", "nu (A)= @intset((x,y),(x,y)∈A; {d_x})(2x)"], "@lim(r,0) ((nu ((((1)/(2))-r,((1)/(2))+r)))/(mu ((((1)/(2))-r,((1)/(2))+r))))", Is(1.0)),
        (Both, &["mu = {lambda}", "nu (A)= @intset((x,y),(x,y)∈A; {d_x})(2x)"], "@lim(r,0,1) ((nu ((((1)/(2))-r,((1)/(2))+r)))/(mu ((((1)/(2))-r,((1)/(2))+r))))=1", Yes),
        (Both, &["mu = {lambda}", "nu (A)= @intset((x,y),(x,y)∈A; {d_x})(2x)"], "@lim(r,0,1) ((nu ((((1)/(2))-r,((1)/(2))+r)))/(mu ((((1)/(2))-r,((1)/(2))+r))))=2", No),
        (Both, &["mu = {lambda}", "nu (A)= @intset((x,y),(x,y)∈A; {d_x})(2x)"], "@lim(r,0,1) ((nu ((x-r,x+r)))/(mu ((x-r,x+r))))=2x", Yes),
        (Both, &["nu (A)= @intset((x,y),(x,y)∈A; {d_x})(2x)"], "@lim(r,0) ((nu ([((1)/(2))-r,((1)/(2))+r]))/({lambda} ([((1)/(2))-r,((1)/(2))+r])))", Is(1.0)),
        (Both, &["nu (A)= @intset((x,y),(x,y)∈A; {d_x})(2x)"], "@lim(h,0,1) ((nu ([((1)/(2)),((1)/(2))+h]))/(h))", Is(1.0)),
    ]);
}

/// C4 連鎖・逆数
#[test]
fn chains_and_inverses() {
    check(&[
        (Both, &["d mu =e^(-x) dx", "d nu =2x d mu"], "@rnd(nu,{lambda},1) = @rnd(nu,mu,1) * @rnd(mu,{lambda},1)", Yes),
        (Both, &["d mu =e^(-x) dx", "d nu =2x d mu"], "@rnd(nu,{lambda},1) = @rnd(nu,mu,1)", No),
        (Both, &["d mu =e^(-x) dx", "d nu =2x d mu"], "@rnd(nu,{lambda},1)", Is(0.73575888234288467)),
        (Both, &["d mu =e^(-x) dx", "d nu =2x d mu"], "@rnd(nu,mu,1)", Is(2.0)),
        (Both, &["d mu =e^(-x) dx", "d nu =(1+x^(2)) dx"], "@rnd(mu,nu,1) =((1)/(@rnd(nu,mu,1)))", Yes),
        (Both, &["d mu =e^(-x) dx", "d nu =(1+x^(2)) dx"], "@rnd(mu,nu,1) = @rnd(nu,mu,1)", No),
        (Both, &["d mu =e^(-x) dx", "d nu =(1+x^(2)) dx"], "@rnd(nu,mu,1)", Is(5.4365636569180902)),
        (Both, &["d mu =e^(-x) dx", "d nu =(1+x^(2)) dx"], "@rnd(mu,nu,1)", Is(0.18393972058572117)),
        (Both, &["m(x)=e^(-x)", "n(x)=2xe^(-x)"], "@int(x,0,2)(((n(x))/(m(x)))m(x)) = @int(x,0,2)(n(x))", Yes),
        (Both, &["m(x)=e^(-x)", "n(x)=2xe^(-x)"], "@int(x,0,2)(((n(x))/(m(x)))) = @int(x,0,2)(n(x))", No),
        (Both, &["m(x)=e^(-x)", "n(x)=2xe^(-x)"], "@int(x,0,1)(((n(x))/(m(x)))) =1", Yes),
    ]);
}

/// C4 連鎖・逆数
#[test]
#[ignore = "未対応: 読めない・断る（docs/record-derivatives-dk2.md の C4）"]
fn unread_chains_and_inverses() {
    check(&[
        (Both, &["d mu =e^(-x) dx", "d nu =2x d mu"], "@rnd(nu,{lambda}) = @rnd(nu,mu) @rnd(mu,{lambda})", Yes),
        (Both, &["d mu =e^(-x) dx", "d nu =2x d mu"], "@rnd(nu,{lambda}) = @rnd(nu,mu)", No),
        (Both, &["d mu =e^(-x) dx", "d nu =(1+x^(2)) dx"], "@rnd(mu,nu) =( @rnd(nu,mu) )^(-1)", Yes),
        (Both, &["d mu =e^(-x) dx", "d nu =(1+x^(2)) dx"], "@rnd(mu,nu) = @rnd(nu,mu)", No),
        (Both, &["d mu =e^(-x) dx", "d nu =(1+x^(2)) dx"], "@forall(x) @rnd(nu,mu,x) =(1+x^(2))e^(x)", Yes),
        (Both, &["d mu =e^(-x) dx", "d nu =(1+x^(2)) dx"], "@forall(x) @rnd(nu,mu,x) =(1+x^(2))e^(-x)", No),
        (Both, &["d mu =e^(-x) dx", "d nu =(1+x^(2)) dx"], "@forall(x) @rnd(nu,{lambda},x) = @rnd(nu,mu,x) * @rnd(mu,{lambda},x)", Yes),
        (Both, &["d mu =e^(-x) dx", "d nu =(1+x^(2)) dx"], "@forall(x) @rnd(nu,{lambda},x) = @rnd(nu,mu,x)", No),
        (Both, &["d mu =e^(-x) dx", "d nu =(1+x^(2)) dx"], "@forall(x) @rnd(nu,mu,x) * @rnd(mu,nu,x) =1", Yes),
        (Both, &["d mu =e^(-x) dx", "d nu =(1+x^(2)) dx"], "@forall(x) @rnd(nu,mu,x) * @rnd(mu,nu,x) =2", No),
    ]);
}

/// C5 有限集合の重み
#[test]
fn finite_weights() {
    check(&[
        (Both, &["mu =((1)/(2)) {delta}_0+((1)/(2)) {delta}_1", "nu =((1)/(4)) {delta}_0+((3)/(4)) {delta}_1"], "@rnd(nu,mu,0)", Is(0.5)),
        (Both, &["mu =((1)/(2)) {delta}_0+((1)/(2)) {delta}_1", "nu =((1)/(4)) {delta}_0+((3)/(4)) {delta}_1"], "@rnd(nu,mu,1)", Is(1.5)),
        (Both, &["mu =((1)/(2)) {delta}_0+((1)/(2)) {delta}_1", "nu =((1)/(4)) {delta}_0+((3)/(4)) {delta}_1"], "@rnd(nu,mu,1) =((3)/(2))", Yes),
        (Both, &["mu =((1)/(2)) {delta}_0+((1)/(2)) {delta}_1", "nu =((1)/(4)) {delta}_0+((3)/(4)) {delta}_1"], "@rnd(nu,mu,1) =((3)/(4))", No),
        (Both, &["mu =((1)/(2)) {delta}_0+((1)/(2)) {delta}_1", "nu =((1)/(4)) {delta}_0+((3)/(4)) {delta}_1"], "@ll((nu),(mu))", Yes),
        (Both, &["mu =((1)/(2)) {delta}_0+((1)/(2)) {delta}_1", "nu =((1)/(4)) {delta}_0+((3)/(4)) {delta}_1"], "nu (⦃0,1⦄) = @lebint(⦃0,1⦄; mu)(@rnd(nu,mu))", Yes),
        (Both, &["mu =((1)/(2)) {delta}_0+((1)/(2)) {delta}_1", "nu =((1)/(4)) {delta}_0+((3)/(4)) {delta}_1"], "nu (⦃0,1⦄) = @lebint(⦃0,1⦄; {lambda})(@rnd(nu,mu))", No),
        (Both, &["mu =((1)/(2)) {delta}_0+((1)/(2)) {delta}_1", "nu =((1)/(4)) {delta}_0+((3)/(4)) {delta}_1"], "@lebint(⦃1⦄; mu)(@rnd(nu,mu))", Is(0.75)),
        (Both, &["nu =((1)/(4)) {delta}_0+((3)/(4)) {delta}_1"], "nu (⦃1⦄)", Is(0.75)),
        (Both, &["p=[((1)/(2)),((1)/(4)),((1)/(4))]", "q=[((1)/(3)),((1)/(3)),((1)/(3))]"], "@sum(i,1,3) ((q_(i))/(p_(i)))p_(i)=1", Yes),
        (Both, &["p=[((1)/(2)),((1)/(4)),((1)/(4))]", "q=[((1)/(3)),((1)/(3)),((1)/(3))]"], "@sum(i,1,3) ((q_(i))/(p_(i)))=1", No),
        (Both, &["p=[((1)/(2)),((1)/(4)),((1)/(4))]", "q=[((1)/(3)),((1)/(3)),((1)/(3))]"], "@sum(i,1,3) ((q_(i))/(p_(i)))", Is(3.333333333333333)),
    ]);
}

/// C6 尤度比（正規分布）
#[test]
fn likelihood_ratios() {
    check(&[
        (Both, &["X∼N(0,1)", "Y∼N(1,1)"], "@ll(({P_Y}),({P_X}))", Yes),
        (Both, &["p(x)=((1)/(sqrt(2 pi)))e^(-((x^(2))/(2)))", "q(x)=((1)/(sqrt(2 pi)))e^(-(((x-1)^(2))/(2)))"], "@forall(x) ((q(x))/(p(x)))=e^(x+((1)/(2)))", No),
        (Both, &["p(x)=((1)/(sqrt(2 pi)))e^(-((x^(2))/(2)))", "q(x)=((1)/(sqrt(2 pi)))e^(-(((x-1)^(2))/(2)))"], "@int(x,-∞,∞)(((q(x))/(p(x)))p(x)) =1", Yes),
        (Both, &["p(x)=((1)/(sqrt(2 pi)))e^(-((x^(2))/(2)))", "q(x)=((1)/(sqrt(2 pi)))e^(-(((x-1)^(2))/(2)))"], "@int(x,-∞,∞)(((q(x))/(p(x)))p(x)) =2", No),
        (Both, &["p(x)=((1)/(sqrt(2 pi)))e^(-((x^(2))/(2)))"], "@int(x,-∞,∞)(e^(x-((1)/(2)))p(x)) =1", Yes),
        (Both, &["p(x)=((1)/(sqrt(2 pi)))e^(-((x^(2))/(2)))"], "@int(x,-∞,∞)(e^(x)p(x)) =1", No),
        (Both, &["d mu =((1)/(sqrt(2 pi)))e^(-((x^(2))/(2))) dx", "d nu =((1)/(sqrt(2 pi)))e^(-(((x-1)^(2))/(2))) dx"], "@rnd(nu,mu,0)", Is(0.60653065971263342)),
        (Both, &["X∼N(0,1)", "Y∼N(1,1)", "mu = {P_X}", "nu = {P_Y}"], "@rnd(nu,mu,1)", Is(1.6487212707001282)),
        (Both, &["X∼N(0,1)", "Y∼N(1,1)", "mu = {P_X}", "nu = {P_Y}"], "@rnd(nu,mu,1) = sqrt(e)", Yes),
        (Both, &["X∼N(0,1)", "Y∼N(1,1)", "mu = {P_X}", "nu = {P_Y}"], "@rnd(nu,mu,1) =e", No),
        (Both, &["X∼N(0,1)", "Y∼N(1,1)", "mu = {P_X}", "nu = {P_Y}"], "@ll((nu),(mu))", Yes),
        (Both, &["X∼N(0,1)", "Y∼N(1,1)", "p(x)=((1)/(sqrt(2 pi)))e^(-((x^(2))/(2)))", "q(x)=((1)/(sqrt(2 pi)))e^(-(((x-1)^(2))/(2)))"], "@int(x,-∞,∞)(( ln ((q(x))/(p(x))))q(x)) =((1)/(2))", Yes),
        (Both, &["X∼N(0,1)", "Y∼N(1,1)", "p(x)=((1)/(sqrt(2 pi)))e^(-((x^(2))/(2)))", "q(x)=((1)/(sqrt(2 pi)))e^(-(((x-1)^(2))/(2)))"], "@int(x,-∞,∞)(( ln ((q(x))/(p(x))))q(x)) =1", No),
        (Both, &["X∼N(0,1)", "Y∼N(1,1)", "q(x)=((1)/(sqrt(2 pi)))e^(-(((x-1)^(2))/(2)))"], "@int(x,-∞,∞)((x-((1)/(2)))q(x)) =((1)/(2))", Yes),
        (Both, &["X∼N(0,1)", "Y∼N(1,1)", "p(x)=((1)/(sqrt(2 pi)))e^(-((x^(2))/(2)))", "q(x)=((1)/(sqrt(2 pi)))e^(-(((x-1)^(2))/(2)))"], "((q(1))/(p(1)))", Is(1.6487212707001282)),
        (Both, &["X∼N(0,1)", "Y∼N(1,1)", "p(x)=((1)/(sqrt(2 pi)))e^(-((x^(2))/(2)))", "q(x)=((1)/(sqrt(2 pi)))e^(-(((x-1)^(2))/(2)))"], "((q(1))/(p(1)))= sqrt(e)", Yes),
        (Both, &["X∼N(0,1)", "Y∼N(1,1)", "p(x)=((1)/(sqrt(2 pi)))e^(-((x^(2))/(2)))", "q(x)=((1)/(sqrt(2 pi)))e^(-(((x-1)^(2))/(2)))"], "((q(1))/(p(1)))=e", No),
        (Both, &["d mu =((1)/(sqrt(2 pi)))e^(-((x^(2))/(2))) dx", "d nu =((1)/(sqrt(2 pi)))e^(-(((x-1)^(2))/(2))) dx"], "@lebint([-3,3]; mu)(@rnd(nu,mu)) =2 nu ([-3,3])", No),
        (Both, &["X∼N(0,1)", "Y∼N(1,1)"], "{P_Y} ⟂ {P_X}", No),
        (Both, &["X∼N(0,1)", "Y∼N(1,1)"], "¬(@ll(({P_Y}),({P_X})))", No),
        (Both, &["p(x)=((1)/(sqrt(2 pi)))e^(-((x^(2))/(2)))", "q(x)=((1)/(sqrt(2 pi)))e^(-(((x-1)^(2))/(2)))"], "@int(x,-∞,∞)(( ln ((q(x))/(p(x))))q(x)) =((1)/(2))", Yes),
        (Both, &["p(x)=((1)/(sqrt(2 pi)))e^(-((x^(2))/(2)))", "q(x)=((1)/(sqrt(2 pi)))e^(-(((x-1)^(2))/(2)))"], "@int(x,-∞,∞)(( ln ((q(x))/(p(x))))q(x)) =1", No),
    ]);
}

/// C6 尤度比（正規分布）
#[test]
#[ignore = "未対応: 読めない・断る（docs/record-derivatives-dk2.md の C6）"]
fn unread_likelihood_ratios() {
    check(&[
        (Both, &["X∼N(0,1)", "Y∼N(1,1)"], "@rnd(P_(Y),P_(X),x) =e^(x-((1)/(2)))", Yes),
        (Both, &["X∼N(0,1)", "Y∼N(1,1)"], "@rnd(P_(Y),P_(X),x) =e^(x+((1)/(2)))", No),
        (Both, &["X∼N(0,1)", "Y∼N(1,1)"], "@rnd(P_(Y),P_(X),1) = sqrt(e)", Yes),
        (Both, &["X∼N(0,1)", "Y∼N(1,1)"], "@rnd(P_(Y),P_(X),1) =e", No),
        (Both, &["X∼N(0,1)", "Y∼N(1,1)"], "@rnd(P_(Y),P_(X),1)", Is(1.6487212707001282)),
        (Both, &["p(x)=((1)/(sqrt(2 pi)))e^(-((x^(2))/(2)))", "q(x)=((1)/(sqrt(2 pi)))e^(-(((x-1)^(2))/(2)))"], "@int(x,-∞,∞)(ln (((q(x))/(p(x)))q(x))) =((1)/(2))", Yes),
        (Both, &["d mu =((1)/(sqrt(2 pi)))e^(-((x^(2))/(2))) dx", "d nu =((1)/(sqrt(2 pi)))e^(-(((x-1)^(2))/(2))) dx"], "@lebint(ℝ; mu)(@rnd(nu,mu)) =1", Yes),
        (Both, &["d mu =((1)/(sqrt(2 pi)))e^(-((x^(2))/(2))) dx", "d nu =((1)/(sqrt(2 pi)))e^(-(((x-1)^(2))/(2))) dx"], "@lebint(ℝ; mu)(@rnd(nu,mu)) =2", No),
        (Both, &["X∼N(0,1)", "Y∼N(1,1)", "p(x)=((1)/(sqrt(2 pi)))e^(-((x^(2))/(2)))", "q(x)=((1)/(sqrt(2 pi)))e^(-(((x-1)^(2))/(2)))"], "@int(x,-∞,∞)(( ln ((q(x))/(p(x))))q(x))", Is(0.5)),
        (Both, &["d mu =((1)/(sqrt(2 pi)))e^(-((x^(2))/(2))) dx", "d nu =((1)/(sqrt(2 pi)))e^(-(((x-1)^(2))/(2))) dx"], "@forall(x) @rnd(nu,mu,x) =e^(x-((1)/(2)))", Yes),
        (Both, &["d mu =((1)/(sqrt(2 pi)))e^(-((x^(2))/(2))) dx", "d nu =((1)/(sqrt(2 pi)))e^(-(((x-1)^(2))/(2))) dx"], "@forall(x) @rnd(nu,mu,x) =e^(x+((1)/(2)))", No),
        (Both, &["p(x)=((1)/(sqrt(2 pi)))e^(-((x^(2))/(2)))", "q(x)=((1)/(sqrt(2 pi)))e^(-(((x-1)^(2))/(2)))"], "@int(x,-∞,∞)(( ln ((q(x))/(p(x))))q(x))", Is(0.5)),
    ]);
}

/// C7 絶対連続でない例・分解
#[test]
fn measures_without_a_density() {
    check(&[
        (Both, &["nu = {delta}_0"], "@ll((nu),({lambda}))", No),
        (Both, &["nu = {delta}_0"], "¬(@ll((nu),({lambda})))", Yes),
        (Both, &["nu = {delta}_0"], "nu ⟂ {lambda}", Yes),
        (Both, &["nu = {delta}_0"], "@ll(({lambda}),(nu))", No),
        (Both, &["nu = {delta}_0"], "@rnd(nu,{lambda},0)", Nothing),
        (Both, &["nu = {delta}_0"], "@rnd(nu,{lambda})", Nothing),
        (Both, &["nu = {delta}_0"], "@rnd(nu,{lambda},1)", Nothing),
        (Both, &[], "{lambda} (⦃0⦄)", Is(0.0)),
        (Both, &[], "@ll(({delta}_0),({lambda}))", No),
        (Both, &[], "¬(@ll(({delta}_0),({lambda})))", Yes),
        (Both, &[], "{delta}_0⟂ {lambda}", Yes),
        (Both, &[], "@rnd({delta}_0,{lambda},0)", Nothing),
        (Both, &[], "@rnd({delta}_0,{lambda})", Nothing),
        (Both, &["nu =((1)/(2)) {lambda} +((1)/(2)) {delta}_0"], "@ll((nu),({lambda}))", No),
        (Both, &["nu =((1)/(2)) {lambda} +((1)/(2)) {delta}_0"], "nu ⟂ {lambda}", No),
        (Both, &["nu =((1)/(2)) {lambda} +((1)/(2)) {delta}_0"], "{nu}_(ac)([0,1])", Is(0.5)),
        (Both, &["nu =((1)/(2)) {lambda} +((1)/(2)) {delta}_0"], "{nu}_(s)([0,1])", Is(0.5)),
        (Both, &["nu =((1)/(2)) {lambda} +((1)/(2)) {delta}_0"], "{nu}_(pp) (⦃0⦄)", Is(0.5)),
        (Both, &["nu =((1)/(2)) {lambda} +((1)/(2)) {delta}_0"], "nu ([0,1])= {nu}_(ac)([0,1])+ {nu}_(s)([0,1])", Yes),
        (Both, &["nu =((1)/(2)) {lambda} +((1)/(2)) {delta}_0"], "nu ([0,1])= {nu}_(ac)([0,1])", No),
        (Both, &["nu =((1)/(2)) {lambda} +((1)/(2)) {delta}_0"], "@ll(({lambda}),(nu))", Yes),
        (Both, &["nu =((1)/(2)) {lambda} +((1)/(2)) {delta}_0"], "@rnd({lambda},nu,1)", Is(2.0)),
        (Both, &["nu =((1)/(2)) {lambda} +((1)/(2)) {delta}_0"], "@rnd({lambda},nu,0)", Is(0.0)),
        (Both, &["nu =((1)/(2)) {lambda} +((1)/(2)) {delta}_0"], "@rnd(nu,{lambda},1)", Nothing),
        (Both, &["nu =((1)/(2)) {lambda} +((1)/(2)) {delta}_0"], "nu ([0,1])", Is(1.0)),
        (Both, &["nu =((1)/(2)) {lambda} +((1)/(2)) {delta}_0"], "nu ((0,1])", Is(0.5)),
        (Both, &["mu = {delta}_0"], "mu (⦃0⦄)", Is(1.0)),
        (Both, &["mu = {delta}_0"], "mu (⦃1⦄)", Is(0.0)),
        (Both, &["mu = {delta}_0"], "mu (⦃0⦄) =1", Yes),
        (Both, &["mu = {delta}_0"], "mu (⦃0⦄) =0", No),
        (Saved, &[], "{lambda} (⦃0⦄) =0", Yes),
        (Typed, &[], "{lambda} (⦃0⦄)=0", Yes),
        (Saved, &[], "{lambda} (⦃0⦄) =1", No),
        (Typed, &[], "{lambda} (⦃0⦄)=1", No),
        (Both, &[], "@lebint(⦃0⦄; {lambda}; x)(f(x)) =0", Yes),
        (Both, &["nu =((1)/(2)) {lambda} +((1)/(2)) {delta}_0"], "{nu}_(ac)([1,2])", Is(0.5)),
        (Both, &["nu =((1)/(2)) {lambda} +((1)/(2)) {delta}_0"], "{nu}_(s) (⦃0⦄) =((1)/(2))", Yes),
        (Both, &["nu =((1)/(2)) {lambda} +((1)/(2)) {delta}_0"], "{nu}_(s) (⦃0⦄) =1", No),
        (Both, &["nu =((1)/(2)) {lambda} +((1)/(2)) {delta}_0"], "@rnd(nu,{lambda},0)", Nothing),
    ]);
}

/// C7 絶対連続でない例・分解
#[test]
#[ignore = "未対応: 間違った値・真偽（docs/record-derivatives-dk2.md の C7）"]
fn wrong_measures_without_a_density() {
    check(&[
        (Both, &["nu =((1)/(2)) {lambda} +((1)/(2)) {delta}_0"], "((d {nu}_(ac))/(d {lambda}))(1)", Is(0.5)),
    ]);
}

/// C7 絶対連続でない例・分解
#[test]
#[ignore = "未対応: 読めない・断る（docs/record-derivatives-dk2.md の C7）"]
fn unread_measures_without_a_density() {
    check(&[
        (Both, &[], "{lambda} (⦃0⦄) =0∧ {delta}_0( @fracpart(0) )=1", Yes),
        (Saved, &[], "{lambda} (⦃0⦄) = {delta}_0( @fracpart(0) )", No),
        (Typed, &[], "{lambda} (⦃0⦄)={delta}_0( @fracpart(0) )", No),
        (Both, &["nu =((1)/(2)) {lambda} +((1)/(2)) {delta}_0"], "@lim(r,0) ((nu ((-r,r)))/(2r))", Nothing),
    ]);
}

/// C8 自分の例
#[test]
fn more_densities() {
    check(&[
        (Both, &["mu =2 {lambda} +3 {delta}_1", "nu = {lambda} + {delta}_1"], "@rnd(nu,mu,0)", Is(0.5)),
        (Both, &["mu =2 {lambda} +3 {delta}_1", "nu = {lambda} + {delta}_1"], "@rnd(nu,mu,1)", Is(0.33333333333333331)),
        (Both, &["mu =2 {lambda} +3 {delta}_1", "nu = {lambda} + {delta}_1"], "@rnd(nu,mu,1) =((1)/(3))", Yes),
        (Both, &["mu =2 {lambda} +3 {delta}_1", "nu = {lambda} + {delta}_1"], "@rnd(nu,mu,1) =((1)/(2))", No),
        (Both, &["mu =2 {lambda} +3 {delta}_1", "nu = {lambda} + {delta}_1"], "nu ([0,2])= @lebint([0,2]; mu)(@rnd(nu,mu))", Yes),
        (Both, &["mu =2 {lambda} +3 {delta}_1", "nu = {lambda} + {delta}_1"], "nu ([0,2])= @lebint([0,2]; {lambda})(@rnd(nu,mu))", No),
        (Both, &["C(x)= cantor (x)", "nu = {mu_C}"], "@ll((nu),({lambda}))", No),
        (Both, &["C(x)= cantor (x)", "nu = {mu_C}"], "nu ⟂ {lambda}", Yes),
        (Both, &["C(x)= cantor (x)", "nu = {mu_C}"], "@rnd(nu,{lambda},((1)/(2)))", Nothing),
        (Both, &["nu = {delta}_0", "mu = {delta}_1"], "@ll((nu),(mu))", No),
        (Both, &["nu = {delta}_0", "mu = {delta}_1"], "nu ⟂ mu", Yes),
        (Both, &["nu = {delta}_0", "mu = {delta}_1"], "@rnd(nu,mu,0)", Nothing),
        (Both, &["nu = @restrict({lambda},[0,1])", "mu = @restrict({lambda},[0,2])"], "@ll((nu),(mu))", Yes),
        (Both, &["nu = @restrict({lambda},[0,1])", "mu = @restrict({lambda},[0,2])"], "@ll((mu),(nu))", No),
        (Both, &["nu = @restrict({lambda},[0,1])", "mu = @restrict({lambda},[0,2])"], "@rnd(nu,mu,((1)/(2)))", Is(1.0)),
        (Both, &["nu = @restrict({lambda},[0,1])", "mu = @restrict({lambda},[0,2])"], "@rnd(nu,mu,((3)/(2)))", Is(0.0)),
        (Both, &["nu = @restrict({lambda},[0,1])", "mu = @restrict({lambda},[0,2])"], "@rnd(mu,nu,((3)/(2)))", Nothing),
        (Both, &["nu =-3 {lambda}"], "@rnd(nu,{lambda},1)", Is(-3.0)),
        (Both, &["nu =-3 {lambda}"], "@rnd(nu,{lambda},x) =-3", Yes),
        (Both, &["nu =-3 {lambda}"], "@rnd(nu,{lambda},x) =3", No),
        (Both, &["$k=2", "d nu =kx dx"], "@rnd(nu,{lambda},3)", Is(6.0)),
        (Both, &["$k=2", "d nu =kx dx"], "@rnd(nu,{lambda},3) =3k", Yes),
        (Both, &["$k=2", "d nu =kx dx"], "@rnd(nu,{lambda},3) =k", No),
        (Both, &["mu (A)= @intset((x,y),(x,y)∈A; {d_A})((x+y))"], "mu ([0,1]×[0,1])", Is(1.0)),
        (Both, &["nu (A)= @intset((x,y),(x,y)∈A; {d_x})(abs(x))"], "@rnd(nu,{lambda},-2)", Is(2.0)),
        (Both, &["nu (A)= @intset((x,y),(x,y)∈A; {d_x})(abs(x))"], "@ll((nu),({lambda}))", Yes),
        (Both, &["nu (A)= @intset((x,y),(x,y)∈A; {d_x})(abs(x))"], "nu ([-1,1])", Is(1.0)),
        (Both, &["m(A)= @intset((x,y),(x,y)∈A; {d_x})(3x^(2))"], "m([0,2])", Is(8.0)),
        (Both, &["mu (E)= @intset((x,y),(x,y)∈E; {d_x})(3x^(2))"], "mu ([0,2])", Is(8.0)),
        (Both, &["mu (E)= @intset((x,y),(x,y)∈E; {d_x})(3x^(2))"], "@rnd(mu,{lambda},2)", Is(12.0)),
        (Both, &["mu (E)= @intset((x,y),(x,y)∈E; {d_x})(3x^(2))"], "@rnd(mu,{lambda},2) =0", No),
        (Both, &["nu (A)= @intset((x,y),(x,y)∈A; {d_t})(3t^(2))"], "nu ([0,2])", Is(8.0)),
    ]);
}

/// C8 自分の例
#[test]
#[ignore = "未対応: 間違った値・真偽（docs/record-derivatives-dk2.md の C8）"]
fn wrong_more_densities() {
    check(&[
        (Both, &["rho (A)= @intset((x,y),(x,y)∈A; {d_x})(3x^(2))"], "((d rho)/(d {lambda}))(2)", Is(12.0)),
        (Both, &["rho (A)= @intset((x,y),(x,y)∈A; {d_x})(3x^(2))"], "((d rho)/(d {lambda}))(2)=0", No),
        (Both, &["m(A)= @intset((x,y),(x,y)∈A; {d_x})(3x^(2))"], "((dm)/(d {lambda}))(2)", Is(12.0)),
        (Both, &["nu = {lambda} + {delta}_0"], "((d {nu}_(ac))/(d {lambda}))(1)", Is(1.0)),
        (Both, &["nu = {lambda} + {delta}_0"], "((d {nu}_(ac))/(d {lambda}))(1)", Is(1.0)),
        (Both, &["nu = {lambda} + {delta}_0"], "((d {nu}_(ac))/(d {lambda}))(1)=0", No),
    ]);
}

/// C8 自分の例
#[test]
#[ignore = "未対応: 読めない・断る（docs/record-derivatives-dk2.md の C8）"]
fn unread_more_densities() {
    check(&[
        (Both, &["d rho =3t^(2) dt"], "((d rho)/(d {lambda}))(t)=3t^(2)", Yes),
        (Both, &["d rho =3t^(2) dt"], "((d rho)/(d {lambda}))(t)=2t^(2)", No),
        (Both, &["d rho =3t^(2) dt"], "((d rho)/(d {lambda}))(2)", Is(12.0)),
        (Both, &["d rho =3t^(2) dt"], "rho ([0,2])", Is(8.0)),
        (Both, &["mu (A)= @intset((x,y),(x,y)∈A; {d_A})((x+y))"], "@rnd(mu,{lambda}) (1,2)", Is(3.0)),
        (Both, &["mu (A)= @intset((x,y),(x,y)∈A; {d_A})((x+y))"], "@rnd(mu,{lambda}) (x,y)=x+y", Yes),
        (Both, &["d nu =3t^(2) dt"], "@rnd(nu,{lambda},2)", Is(12.0)),
        (Both, &["d nu =3t^(2) dt"], "nu ([0,2])", Is(8.0)),
        (Both, &["d nu =3t^(2) dt"], "@rnd(nu,{lambda},2) =12", Yes),
        (Both, &["d nu =3t^(2) dt"], "@rnd(nu,{lambda},2) =8", No),
        (Both, &["nu (E)= @intset((x,y),(x,y)∈E; {d_t})(3t^(2))"], "@rnd(nu,{lambda},2)", Is(12.0)),
        (Both, &["rho (A)= @intset((x,y),(x,y)∈A; {d_x})(3x^(2))"], "rho ([0,2])", Is(8.0)),
        (Both, &["rho (A)= @intset((x,y),(x,y)∈A; {d_x})(3x^(2))"], "((d rho)/(d {lambda}))(2)=12", Yes),
        (Both, &["d rho =3x^(2) dx"], "rho ([0,2])", Is(8.0)),
        (Both, &["d rho =3x^(2) dx"], "((d rho)/(d {lambda}))(2)", Is(12.0)),
        (Both, &["nu (A)= @intset((x,y),(x,y)∈A; {d_t})(3t^(2))"], "@rnd(nu,{lambda},2)", Is(12.0)),
        (Both, &["nu = {lambda} + {delta}_0"], "((d {nu}_(ac))/(d {lambda}))(1)=1", Yes),
    ]);
}

/// D1 関数
#[test]
fn lie_derivatives_of_functions() {
    check(&[
        (Both, &["X(x,y)=(-y,x)", "f(x,y)=x^(2)+y^(2)"], "{cal_L}_(X)f=0", Yes),
        (Both, &["X(x,y)=(-y,x)", "f(x,y)=x^(2)+y^(2)"], "{cal_L}_(X)f=1", No),
        (Both, &["X(x,y)=(-y,x)", "h(x,y)=x"], "{cal_L}_(X)h=-y", Yes),
        (Both, &["X(x,y)=(-y,x)", "h(x,y)=x"], "{cal_L}_(X)h=y", No),
        (Both, &["X(x,y)=(-y,x)", "h(x,y)=x"], "X* @grad h=-y", Yes),
        (Both, &["X(x,y)=(-y,x)", "f(x,y)=x^(2)+y^(2)"], "{cal_L}_(X)f=df(X)", Yes),
        (Both, &["X(x,y)=(-y,x)", "f(x,y)=x^(2)+y^(2)"], "{cal_L}_(X)f=df(X)+1", No),
        (Both, &["X=(-y,x)", "f(x,y)=x"], "{cal_L}_(X)f=-y", Yes),
        (Both, &["X=(-y,x)", "f(x,y)=x"], "{cal_L}_(X)f=y", No),
        (Both, &["X(x,y)=(-y,x)", "f(x,y)=x^(2)+y^(2)"], "X* @grad f=0", Yes),
        (Both, &["X(x,y)=(-y,x)", "f(x,y)=x^(2)+y^(2)"], "X* @grad f=1", No),
        (Both, &["X(x,y)=(-y,x)", "f(x,y)=x^(2)+y^(2)"], "X(x,y)* @grad f(x,y)=0", Yes),
        (Both, &["X(x,y)=(-y,x)", "f(x,y)=x^(2)+y^(2)"], "X(x,y)* @grad f(x,y)=1", No),
    ]);
}

/// D1 関数
#[test]
#[ignore = "未対応: 読めない・断る（docs/record-derivatives-dk2.md の D1）"]
fn unread_lie_derivatives_of_functions() {
    check(&[
        (Both, &["X(x,y)=(-y,x)", "f(x,y)=x^(2)+y^(2)"], "{L_X} f=0", Yes),
        (Both, &["X(x,y)=(-y,x)", "h(x,y)=x"], "{L_X} h=-y", Yes),
        (Both, &["X(x,y)=(-y,x)", "h(x,y)=x"], "{L_X} h=y", No),
        (Both, &["X(x,y)=(-y,x)", "h(x,y)=x"], "X(h)=-y", Yes),
        (Both, &["X(x,y)=(-y,x)", "h(x,y)=x"], "Xh=-y", Yes),
        (Both, &["X=-y @diff(x) +x @diff(y)", "f(x,y)=x^(2)+y^(2)"], "{cal_L}_(X)f=0", Yes),
        (Both, &["X=-y @diff(x) +x @diff(y)", "f(x,y)=x^(2)+y^(2)"], "{cal_L}_(X)f=1", No),
        (Both, &["X=-y @diff(x) +x @diff(y)", "f(x,y)=x^(2)+y^(2)"], "Xf=0", Yes),
        (Both, &["X=-y @diff(x) +x @diff(y)"], "{cal_L}_(X)(dx∧dy)=0", Yes),
        (Both, &["X(x,y)=(-y,x)", "h(x,y)=x"], "{L_X} h=-y", Yes),
        (Both, &["X(x,y)=(-y,x)", "h(x,y)=x"], "L_(X)(h)=-y", Yes),
        (Both, &["X(x,y)=(-y,x)", "h(x,y)=x"], "L_(X)(h)=y", No),
        (Both, &["X(x,y)=(-y,x)", "h(x,y)=x"], "{scr_L}_(X)h=-y", Yes),
    ]);
}

/// D2 ベクトル場
#[test]
fn lie_derivatives_of_fields() {
    check(&[
        (Both, &["X(x,y)=(-y,x)", "Y(x,y)=(x,0)"], "{cal_L}_(X)Y=[X,Y]", Yes),
        (Both, &["X(x,y)=(-y,x)", "Y(x,y)=(x,0)"], "{cal_L}_(X)Y=[Y,X]", No),
        (Both, &["X(x,y)=(-y,x)", "Y(x,y)=(x,0)"], "{cal_L}_(X)Y=(-y,-x)", Yes),
        (Both, &["X(x,y)=(-y,x)", "Y(x,y)=(x,0)"], "{cal_L}_(X)Y=(y,x)", No),
        (Both, &["X(x,y)=(-y,x)", "Y(x,y)=(x,0)"], "{L_X} Y=[Y,X]", No),
        (Both, &["X(x,y)=(-y,x)"], "{cal_L}_(X)X=0", Yes),
        (Both, &["X(x,y)=(-y,x)", "{omega} =x dy"], "{L_X} {omega} = {omega}", No),
        (Both, &["X(x,y)=(-y,x)", "{omega} =x dy"], "{cal_L}_(X) {omega} = {omega}", No),
        (Both, &["X(x,y)=(-y,x)", "{omega} =x dy"], "{L_X} {omega} =x dx+y dy", No),
        (Both, &["X(x,y)=(-y,x)"], "L_(X)(x dy)=x dx+y dy", No),
        (Both, &["X(x,y)=(-y,x)", "g=dx^(2)+dy^(2)"], "{L_X} g=g", No),
    ]);
}

/// D2 ベクトル場
#[test]
#[ignore = "未対応: 間違った値・真偽（docs/record-derivatives-dk2.md の D2）"]
fn wrong_lie_derivatives_of_fields() {
    check(&[
        (Both, &["X(x,y)=(-y,x)", "Y(x,y)=(x,0)"], "{L_X} Y=[X,Y]", Yes),
        (Both, &["X(x,y)=(-y,x)", "Y(x,y)=(x,0)"], "{L_X} Y=[X,Y]", Yes),
        (Both, &["X(x,y)=(-y,x)", "{omega} =x dy"], "{L_X} {omega} = {cal_L}_(X) {omega}", Yes),
        (Both, &["X(x,y)=(-y,x)", "{omega} =x dy"], "{L_X} {omega} =x dx-y dy", Yes),
        (Both, &["X(x,y)=(-y,x)"], "L_(X)(x dy)=x dx-y dy", Yes),
    ]);
}

/// D2 ベクトル場
#[test]
#[ignore = "未対応: 読めない・断る（docs/record-derivatives-dk2.md の D2）"]
fn unread_lie_derivatives_of_fields() {
    check(&[
        (Both, &["X(x,y)=(-y,x)", "Y(x,y)=(x,0)"], "[X,Y]=(X* @grad )Y-(Y* @grad )X", Yes),
        (Both, &["X(x,y)=(-y,x)", "Y(x,y)=(x,0)"], "[X,Y]=(X* @grad )Y+(Y* @grad )X", No),
        (Both, &["X=-y @diff(x) +x @diff(y)", "Y=x @diff(x)"], "[X,Y]=-y @diff(x) -x @diff(y)", Yes),
        (Both, &["X=-y @diff(x) +x @diff(y)", "Y=x @diff(x)"], "[X,Y]=y @diff(x) +x @diff(y)", No),
        (Both, &["X(x,y)=(-y,x)", "Y(x,y)=(x,0)"], "{L_X} Y=(-y,-x)", Yes),
        (Both, &["X(x,y)=(-y,x)", "Y(x,y)=(x,0)"], "{L_X} Y=Y", No),
        (Both, &["X(x,y)=(-y,x)", "Y(x,y)=(x,0)"], "[X,Y](1,2)=(-2,-1)", Yes),
        (Both, &["X(x,y)=(-y,x)", "Y(x,y)=(x,0)"], "[X,Y](1,2)=(2,1)", No),
    ]);
}

/// D3 形式・計量
#[test]
fn lie_derivatives_of_forms() {
    check(&[
        (Both, &["X(x,y)=(-y,x)", "{omega} =x dy", "g=dx^(2)+dy^(2)"], "{cal_L}_(X) {omega} =d( {i_X} {omega} )+ {i_X} d {omega}", Yes),
        (Both, &["X(x,y)=(-y,x)", "{omega} =x dy", "g=dx^(2)+dy^(2)"], "{cal_L}_(X) {omega} =d( {i_X} {omega} )- {i_X} d {omega}", No),
        (Both, &["X(x,y)=(-y,x)", "{omega} =x dy", "g=dx^(2)+dy^(2)"], "{cal_L}_(X) {omega} =d( {iota}_(X) {omega} )+ {iota}_(X)(d {omega} )", Yes),
        (Both, &["X(x,y)=(-y,x)", "{omega} =x dy", "g=dx^(2)+dy^(2)"], "{cal_L}_(X) {omega} =d( {iota}_(X) {omega} )- {iota}_(X)(d {omega} )", No),
        (Both, &["X(x,y)=(-y,x)", "{omega} =x dy", "g=dx^(2)+dy^(2)"], "{cal_L}_(X) {omega} =x dx-y dy", Yes),
        (Both, &["X(x,y)=(-y,x)", "{omega} =x dy", "g=dx^(2)+dy^(2)"], "{cal_L}_(X) {omega} =x dx+y dy", No),
        (Both, &["X(x,y)=(-y,x)", "g=dx^(2)+dy^(2)"], "{cal_L}_(X)(dx∧dy)=0", Yes),
        (Both, &["X(x,y)=(-y,x)", "g=dx^(2)+dy^(2)"], "{cal_L}_(X)(dx∧dy)=dx∧dy", No),
        (Both, &["X(x,y)=(-y,x)", "g=dx^(2)+dy^(2)"], "{cal_L}_(X)g=0", Yes),
        (Both, &["X(x,y)=(-y,x)", "g=dx^(2)+dy^(2)"], "{cal_L}_(X)g=g", No),
        (Both, &["X(x,y)=(x,y)", "g=dx^(2)+dy^(2)"], "{cal_L}_(X)g=2g", Yes),
        (Both, &["X(x,y)=(x,y)", "g=dx^(2)+dy^(2)"], "{cal_L}_(X)g=0", No),
        (Both, &["X(x,y)=(x,y)", "g=dx^(2)+dy^(2)"], "{cal_L}_(X)g=g", No),
        (Both, &["X(x,y)=(x,y)", "g=dx^(2)+dy^(2)"], "{cal_L}_(X)(dx∧dy)=2 dx∧dy", Yes),
        (Both, &["X(x,y)=(x,y)", "g=dx^(2)+dy^(2)"], "{cal_L}_(X)(dx∧dy)=dx∧dy", No),
        (Both, &["X(x,y)=(x,y)", "g=dx^(2)+dy^(2)"], "{cal_L}_(X)g=2dx⊗dx+2dy⊗dy", Yes),
    ]);
}

/// D3 形式・計量
#[test]
#[ignore = "未対応: 間違った値・真偽（docs/record-derivatives-dk2.md の D3）"]
fn wrong_lie_derivatives_of_forms() {
    check(&[
        (Both, &["X(x,y)=(-y,x)", "{omega} =x dy", "g=dx^(2)+dy^(2)"], "{L_X} {omega} =d( {i_X} {omega} )+ {i_X} d {omega}", Yes),
        (Both, &["X(x,y)=(-y,x)", "g=dx^(2)+dy^(2)"], "{L_X} g=0", Yes),
    ]);
}

/// D3 形式・計量
#[test]
#[ignore = "未対応: 読めない・断る（docs/record-derivatives-dk2.md の D3）"]
fn unread_lie_derivatives_of_forms() {
    check(&[
        (Both, &["X(x,y)=(-y,x)", "g=dx^(2)+dy^(2)"], "L_(X)(dx∧dy)=0", Yes),
    ]);
}

/// D4 流れの定義（関数・形式）
#[test]
fn flows_of_forms() {
    check(&[
        (Both, &["$t=0.7", "F(x,y)=(x cos t-y sin t,x sin t+y cos t)"], "F^(∗)(dx∧dy)=dx∧dy", Yes),
        (Both, &["$t=0.7", "F(x,y)=(x cos t-y sin t,x sin t+y cos t)"], "F^(∗)(dx∧dy)=2 dx∧dy", No),
        (Both, &["$t=0.7", "F(x,y)=(x cos t-y sin t,x sin t+y cos t)"], "F^(∗)(x^(2)+y^(2))=x^(2)+y^(2)", Yes),
        (Both, &["$t=0.7", "F(x,y)=(x cos t-y sin t,x sin t+y cos t)"], "F^(∗)(x^(2)+y^(2))=x^(2)-y^(2)", No),
        (Both, &["$t=0.7", "F(x,y)=(x cos t-y sin t,x sin t+y cos t)", "{omega} =x dy"], "F^(∗) {omega} =(x cos t-y sin t)( sin t dx+ cos t dy)", Yes),
        (Both, &["$t=0.7", "F(x,y)=(x cos t-y sin t,x sin t+y cos t)", "{omega} =x dy"], "F^(∗) {omega} =(x cos t-y sin t)( sin t dx- cos t dy)", No),
        (Both, &["f(x,y)=x", "p(t,x,y)=x cos t-y sin t", "q(t,x,y)=x sin t+y cos t"], "@lim(t,0) ((f(p(t,2,3),q(t,2,3))-f(2,3))/(t))", Is(-3.0)),
        (Both, &["p(t,x,y)=x cos t-y sin t", "q(t,x,y)=x sin t+y cos t"], "@lim(t,0) ((p(t,2,3)^(2)+q(t,2,3)^(2)-13)/(t))=1", No),
        (Both, &["$t=0.4", "F(x,y)=(e^(t)x,e^(t)y)"], "F^(∗)(dx∧dy)=e^(2t) dx∧dy", Yes),
        (Both, &["$t=0.4", "F(x,y)=(e^(t)x,e^(t)y)"], "F^(∗)(dx∧dy)=e^(t) dx∧dy", No),
        (Both, &[], "@lim(s,0) ((e^(2s)-1)/(s))=2", Yes),
        (Both, &[], "@lim(s,0) ((e^(2s)-1)/(s))=1", No),
        (Both, &["{omega} =x dy", "$t=0.000001", "F(x,y)=(x cos t-y sin t,x sin t+y cos t)"], "F^(∗) {omega} =(x cos t-y sin t) d(x sin t+y cos t)", Yes),
        (Both, &["{omega} =x dy", "$t=0.000001", "F(x,y)=(x cos t-y sin t,x sin t+y cos t)"], "F^(∗) {omega} = {omega}", No),
        (Both, &[], "@lim(s,0) (((a cos s-b sin s) cos s-a)/(s))=-b", Yes),
        (Both, &[], "@at(@diff(s) ((a cos s-b sin s) cos s),s,0) =-b", Yes),
        (Both, &[], "@at(@diff(s) ((2 cos s-3 sin s) cos s),s,0)", Is(-3.0)),
        (Both, &[], "@lim(s,0) (((2 cos s-3 sin s)^(2)+(2 sin s+3 cos s)^(2)-13)/(s))=1", No),
    ]);
}

/// D4 流れの定義（関数・形式）
#[test]
#[ignore = "未対応: 読めない・断る（docs/record-derivatives-dk2.md の D4）"]
fn unread_flows_of_forms() {
    check(&[
        (Both, &["{omega} =x dy", "F(x,y)=(x cos t-y sin t,x sin t+y cos t)"], "@at(@diff(t) F^(∗) {omega},t,0) =x dx-y dy", Yes),
        (Both, &["{omega} =x dy", "{phi}_(t)(x,y)=(x cos t-y sin t,x sin t+y cos t)"], "@lim(t,0) (({phi}_(t)^(∗) {omega} - {omega})/(t))=x dx-y dy", Yes),
        (Both, &["{omega} =x dy", "{phi}_(t)(x,y)=(x cos t-y sin t,x sin t+y cos t)"], "@lim(t,0) (({phi}_(t)^(∗) {omega} - {omega})/(t))=x dx+y dy", No),
        (Both, &["{omega} =x dy", "{phi}_(t)(x,y)=(x cos t-y sin t,x sin t+y cos t)", "X(x,y)=(-y,x)"], "@lim(t,0) (({phi}_(t)^(∗) {omega} - {omega})/(t))= {cal_L}_(X) {omega}", Yes),
        (Both, &[], "@lim(s,0) (((a cos s-b sin s) cos s-a)/(s))=b", No),
        (Both, &[], "@at(@diff(s) ((a cos s-b sin s) cos s),s,0) =b", No),
    ]);
}

/// D5 流れの定義（ベクトル場）
#[test]
fn flows_of_fields() {
    check(&[
        (Both, &["R(t)= ⟦cos t,- sin t;sin t,cos t⟧"], "@lim(t,0) ((R(-t) ⟦2 cos t-3 sin t;0⟧ - ⟦2;0⟧)/(t))= ⟦-3;-2⟧", Yes),
        (Both, &["R(t)= ⟦cos t,- sin t;sin t,cos t⟧"], "@lim(t,0) ((R(-t) ⟦2 cos t-3 sin t;0⟧ - ⟦2;0⟧)/(t))= ⟦3;-2⟧", No),
    ]);
}

/// D5 流れの定義（ベクトル場）
#[test]
#[ignore = "未対応: 読めない・断る（docs/record-derivatives-dk2.md の D5）"]
fn unread_flows_of_fields() {
    check(&[
        (Both, &["X(x,y)=(-y,x)", "Y(x,y)=(x,0)", "{phi}_(t)(x,y)=(x cos t-y sin t,x sin t+y cos t)"], "@lim(t,0) (((d {phi}_(-t))Y( {phi}_(t)(p))-Y(p))/(t))=[X,Y](p)", Yes),
    ]);
}

/// D6 ヤコビの恒等式
#[test]
fn jacobi() {
    check(&[
        (Both, &["X(x,y)=(-y,x)", "Y(x,y)=(x,0)", "Z(x,y)=(xy,y^(2))"], "[X,[Y,Z]]+[Y,[Z,X]]+[Z,[X,Y]]=0", Yes),
        (Both, &["X(x,y)=(-y,x)", "Y(x,y)=(x,0)", "Z(x,y)=(xy,y^(2))"], "[X,[Y,Z]]-[Y,[Z,X]]+[Z,[X,Y]]=0", No),
        (Both, &["X(x,y)=(-y,x)", "Y(x,y)=(x,0)", "Z(x,y)=(xy,y^(2))"], "{cal_L}_(X)[Y,Z]=[ {cal_L}_(X)Y,Z]+[Y, {cal_L}_(X)Z]", Yes),
        (Both, &["X(x,y)=(-y,x)", "Y(x,y)=(x,0)", "Z(x,y)=(xy,y^(2))"], "{cal_L}_(X)[Y,Z]=[ {cal_L}_(X)Y,Z]-[Y, {cal_L}_(X)Z]", No),
        (Both, &["X(x,y)=(A(x,y),B(x,y))", "Y(x,y)=(C(x,y),D(x,y))", "Z(x,y)=(E(x,y),F(x,y))"], "[X,[Y,Z]]+[Y,[Z,X]]+[Z,[X,Y]]=0", Yes),
        (Both, &["X(x,y)=(A(x,y),B(x,y))", "Y(x,y)=(C(x,y),D(x,y))", "Z(x,y)=(E(x,y),F(x,y))"], "[X,[Y,Z]]+[Y,[Z,X]]-[Z,[X,Y]]=0", No),
    ]);
}

/// D7 自分の例
#[test]
fn more_lie() {
    check(&[
        (Both, &["X(x,y,z)=(y,-x,1)", "{omega} =z dx∧dy"], "{cal_L}_(X) {omega} =dx∧dy", Yes),
        (Both, &["X(x,y,z)=(y,-x,1)", "{omega} =z dx∧dy"], "{cal_L}_(X) {omega} =0", No),
        (Both, &["X(x,y,z)=(y,-x,1)", "{omega} =z dx∧dy"], "{cal_L}_(X) {omega} =d( {iota}_(X) {omega} )+ {iota}_(X)(d {omega} )", Yes),
        (Both, &["X(x,y,z)=(y,-x,1)"], "{cal_L}_(X)(dx∧dy∧dz)=0", Yes),
        (Both, &["X(x,y,z)=(y,-x,1)"], "{cal_L}_(X)(dx∧dy∧dz)=dx∧dy∧dz", No),
        (Both, &["V(u,v)=(u^(2),uv)", "{eta} =v du"], "{cal_L}_(V) {eta} =3uv du", Yes),
        (Both, &["V(u,v)=(u^(2),uv)", "{eta} =v du"], "{cal_L}_(V) {eta} =2uv du", No),
        (Both, &["V(u,v)=(u^(2),uv)"], "{cal_L}_(V)(du∧dv)=3u du∧dv", Yes),
        (Both, &["V(u,v)=(u^(2),uv)"], "{cal_L}_(V)(du∧dv)=2u du∧dv", No),
        (Both, &["g=dr^(2)+r^(2)d theta ^(2)", "T(r, theta )=(0,1)"], "{cal_L}_(T)g=0", Yes),
        (Both, &["g=dr^(2)+r^(2)d theta ^(2)", "T(r, theta )=(0,1)"], "{cal_L}_(T)g=g", No),
        (Both, &["g=dr^(2)+r^(2)d theta ^(2)", "U(r, theta )=(1,0)"], "{cal_L}_(U)g=0", No),
        (Both, &["g=dr^(2)+r^(2)d theta ^(2)", "U(r, theta )=(1,0)"], "{cal_L}_(U)g=2r d theta ⊗d theta", Yes),
        (Both, &["g=dr^(2)+r^(2)d theta ^(2)", "U(r, theta )=(1,0)"], "{cal_L}_(U)g=r d theta ⊗d theta", No),
        (Both, &["X(x,y)=(x^(2),0)", "f(x,y)= sin x"], "{cal_L}_(X)f=x^(2) cos x", Yes),
        (Both, &["X(x,y)=(x^(2),0)", "f(x,y)= sin x"], "{cal_L}_(X)f=x cos x", No),
        (Both, &["X(x,y)=(x^(2),0)", "f(x,y)= sin x"], "{cal_L}_(X)(f dy)=x^(2) cos x dy", Yes),
        (Both, &["X(x,y)=(1,0)", "f(x,y)= abs(x)"], "{cal_L}_(X)f=1", No),
        (Both, &["X(x,y)=(1,0)", "f(x,y)= abs(x)"], "{cal_L}_(X)f=0", No),
        (Both, &["$k=2", "X(x,y)=(kx,-ky)"], "{cal_L}_(X)(dx∧dy)=0", Yes),
        (Both, &["$k=2", "X(x,y)=(kx,-ky)"], "{cal_L}_(X)(dx∧dy)=k dx∧dy", No),
        (Both, &["$k=2", "X(x,y)=(kx,-ky)"], "{cal_L}_(X)(xy)=0", Yes),
        (Both, &["$k=2", "X(x,y)=(kx,-ky)"], "{cal_L}_(X)(xy)=2xy", No),
        (Both, &["$k=2", "X(x,y)=(kx,-ky)"], "{cal_L}_(X)(x^(2))=4x^(2)", Yes),
        (Both, &["$k=2", "X(x,y)=(kx,-ky)"], "{cal_L}_(X)(x^(2))=2x^(2)", No),
        (Both, &["X(x,y)=(1,0)", "{omega} =A(x,y) dx+B(x,y) dy"], "{cal_L}_(X) {omega} =A_(x) dx+B_(x) dy", Yes),
        (Both, &["X(x,y)=(1,0)", "{omega} =A(x,y) dx+B(x,y) dy"], "{cal_L}_(X) {omega} =A_(y) dx+B_(y) dy", No),
        (Both, &["X(x,y,z)=(1,0,y)", "Y(x,y,z)=(0,1,0)"], "[X,Y]=(0,0,-1)", Yes),
        (Both, &["X(x,y,z)=(1,0,y)", "Y(x,y,z)=(0,1,0)"], "[X,Y]=(0,0,1)", No),
        (Both, &["X(x,y,z)=(1,0,y)"], "{cal_L}_(X)(dz-y dx)=0", No),
        (Both, &["X(x,y,z)=(1,0,y)"], "{cal_L}_(X)(dz-y dx)=dx", No),
        (Both, &["Y(x,y,z)=(0,1,0)"], "{cal_L}_(Y)(dz-y dx)=-dx", Yes),
        (Both, &["X(x,y)=(y,x)", "g=dx^(2)-dy^(2)"], "{cal_L}_(X)g=0", Yes),
        (Both, &["X(x,y)=(y,x)", "g=dx^(2)-dy^(2)"], "{cal_L}_(X)g=2g", No),
        (Both, &["X(x,y,z)=(1,0,y)"], "{cal_L}_(X)(dz-y dx)=dy", Yes),
    ]);
}

/// D7 自分の例
#[test]
#[ignore = "未対応: 読めない・断る（docs/record-derivatives-dk2.md の D7）"]
fn unread_more_lie() {
    check(&[
        (Both, &["X(x)=(x^(2))"], "{cal_L}_(X) sin x=x^(2) cos x", Yes),
    ]);
}

/// E1 フーリエで書いた iξ・−ξ²
#[test]
fn symbols_of_derivatives() {
    check(&[
        (Both, &["F( {xi} )= @int(x,-∞,∞)(e^(-ix {xi})e^(-x^(2)))"], "F(1)= sqrt(pi)e^(-((1)/(4)))", Yes),
        (Both, &["F( {xi} )= @int(x,-∞,∞)(e^(-ix {xi})e^(-x^(2)))"], "F(1)= sqrt(pi)e^(-((1)/(2)))", No),
        (Both, &["h(k)= sqrt(pi)e^(-((k^(2))/(4)))", "T(x)=((1)/(2 pi)) @int(k,-∞,∞)(e^(ixk)ik h(k))"], "T(1)", Is(-0.73575888234288467)),
        (Both, &["h(k)= sqrt(pi)e^(-((k^(2))/(4)))", "T(x)=((1)/(2 pi)) @int(k,-∞,∞)(e^(ixk)ik h(k))", "u(x)=e^(-x^(2))"], "T(1)=u'(1)", Yes),
        (Both, &["h(k)= sqrt(pi)e^(-((k^(2))/(4)))", "T(x)=((1)/(2 pi)) @int(k,-∞,∞)(e^(ixk)ik h(k))", "u(x)=e^(-x^(2))"], "T(1)=u(1)", No),
        (Both, &["h(k)= sqrt(pi)e^(-((k^(2))/(4)))"], "((1)/(2 pi)) @int(k,-∞,∞)(e^(ik)ik h(k))", Is(-0.73575888234288467)),
        (Both, &["h(k)= sqrt(pi)e^(-((k^(2))/(4)))"], "((1)/(2 pi)) @int(k,-∞,∞)(e^(ik)(-k^(2))h(k))", Is(0.73575888234288467)),
        (Both, &["h(k)= sqrt(pi)e^(-((k^(2))/(4)))"], "((1)/(2 pi)) @int(k,-∞,∞)(e^(ik)ik h(k)) =-((2)/(e))", Yes),
        (Both, &["h(k)= sqrt(pi)e^(-((k^(2))/(4)))"], "((1)/(2 pi)) @int(k,-∞,∞)(e^(ik)ik h(k)) =((2)/(e))", No),
        (Both, &["h(k)= sqrt(pi)e^(-((k^(2))/(4)))"], "((1)/(2 pi)) @int(k,-∞,∞)(e^(ik)(-k^(2))h(k)) =((2)/(e))", Yes),
        (Both, &["h(k)= sqrt(pi)e^(-((k^(2))/(4)))"], "((1)/(2 pi)) @int(k,-∞,∞)(e^(ik)(-k^(2))h(k)) =-((2)/(e))", No),
        (Both, &["h(k)= sqrt(pi)e^(-((k^(2))/(4)))"], "@forall(x) ((1)/(2 pi)) @int(k,-∞,∞)(e^(ixk)ik h(k)) =-2xe^(-x^(2))", Yes),
        (Both, &["h(k)= sqrt(pi)e^(-((k^(2))/(4)))"], "@forall(x) ((1)/(2 pi)) @int(k,-∞,∞)(e^(ixk)ik h(k)) =2xe^(-x^(2))", No),
        (Both, &[], "@int(theta,-∞,∞)(e^(-((theta ^(2))/(4))))", Is(3.5449077018110318)),
        (Both, &["F(k)= @int(x,-∞,∞)(e^(-ikx)e^(-x^(2)))"], "F(1)", Is(1.3803884470431429)),
        (Both, &["F(k)= @int(x,-∞,∞)(e^(-ikx)e^(-x^(2)))"], "F(4)", Is(0.032463624680131718)),
        (Both, &["F(k)= @int(x,-∞,∞)(e^(-ikx)e^(-x^(2)))"], "F(8)", Is(1.9946340379347587e-7)),
        (Both, &["F(k)= @int(x,-∞,∞)(e^(-ikx)e^(-x^(2)))"], "F(10)", Is(2.4615739584615114e-11)),
        (Both, &["h(k)= sqrt(pi)e^(-((k^(2))/(4)))"], "@int(k,-10,10)(ike^(ik)h(k))", Is(-4.6229093991636869)),
        (Both, &["h(k)= sqrt(pi)e^(-((k^(2))/(4)))"], "((1)/(2 pi)) @int(k,-10,10)(e^(ik)ik h(k))", Is(-0.73575888234288467)),
        (Both, &["G(k)= @int(x,0,∞)(e^(-kx))"], "@int(k,1,2)(G(k))", Is(0.69314718055994529)),
        (Both, &[], "@int(k,-10,10)(@int(x,-∞,∞)(e^(-x^(2)) cos (kx)))", Is(6.2831853071795862)),
        (Both, &[], "@int(k,-10,10)(@int(x,-∞,∞)(e^(-x^(2)) cos (kx))) =6", No),
        (Both, &["F(k)= @int(x,-∞,∞)(e^(-ikx)e^(-x^(2)))"], "@int(k,-10,10)(F(k)) =6", No),
    ]);
}

/// E1 フーリエで書いた iξ・−ξ²
#[test]
#[ignore = "未対応: 間違った値・真偽（docs/record-derivatives-dk2.md の E1）"]
fn wrong_symbols_of_derivatives() {
    check(&[
        (Both, &["F(k)= @int(x,-∞,∞)(e^(-ikx)e^(-x^(2)))"], "((1)/(2 pi)) @int(k,-10,10)(e^(ik)ik F(k))", Is(-0.73575888234288467)),
        (Both, &["F(k)= @int(x,-∞,∞)(e^(-ikx)e^(-x^(2)))"], "@int(k,-10,10)(F(k))", Is(6.2831853071795862)),
        (Both, &["F(k)= @int(x,-∞,∞)(e^(-ikx)e^(-x^(2)))"], "@int(k,-10,10)(e^(ik)F(k))", Is(2.3114546995818435)),
        (Both, &["F(k)= @int(x,-∞,∞)(e^(-ikx)e^(-x^(2)))"], "@int(k,-10,10)(cos (k)F(k))", Is(2.3114546995818435)),
        (Both, &["F(k)= @int(x,-∞,∞)(e^(-ikx)e^(-x^(2)))"], "@int(k,-10,10)(-k sin (k)F(k))", Is(-4.6229093991636869)),
        (Both, &["F(k)= @int(x,-∞,∞)(e^(-ikx)e^(-x^(2)))"], "@int(k,-10,10)(ike^(ik)F(k))", Is(-4.6229093991636869)),
        (Both, &["F(k)= @int(x,-∞,∞)(e^(-ikx)e^(-x^(2)))"], "@int(k,-8,8)(ike^(ik)F(k))", Is(-4.6229093991636869)),
        (Both, &["F(k)= @int(x,-∞,∞)(e^(-ikx)e^(-x^(2)))"], "@int(k,-1,1)(abs(k)F(k))", Is(1.5682616154494919)),
        (Both, &["F(k)= @int(x,-∞,∞)(e^(-x^(2)) cos (kx))"], "@int(k,-10,10)(F(k))", Is(6.2831853071795862)),
        (Both, &["G(k)= @int(x,0,∞)(e^(-x) cos (kx))"], "@int(k,-3,3)(G(k))", Is(2.4980915447965089)),
        (Both, &["G(k)= @int(x,0,∞)(e^(-x) cos (kx))"], "@int(k,0,3)(G(k))", Is(1.2490457723982544)),
        (Both, &["G(k)= @int(x,0,10)(e^(-x) cos (kx))"], "@int(k,0,3)(G(k))", Is(1.2490460486845565)),
        (Both, &["G(k)= @int(x,-∞,∞)(e^(-kx^(2)))"], "@int(k,1,2)(G(k))", Is(1.4683488474509692)),
        (Both, &["F(k)= @int(x,-∞,∞)(e^(-ikx)e^(-x^(2)))"], "@int(k,-5,5)(F(k))", Is(6.2806283522285913)),
    ]);
}

/// E1 フーリエで書いた iξ・−ξ²
#[test]
#[ignore = "未対応: 読めない・断る（docs/record-derivatives-dk2.md の E1）"]
fn unread_symbols_of_derivatives() {
    check(&[
        (Both, &["F( {xi} )= @int(x,-∞,∞)(e^(-ix {xi})e^(-x^(2)))"], "((1)/(2 pi)) @int({auto},-∞,∞)(e^(i {xi})i {xi} F( {xi} ) d {xi})", Is(-0.73575888234288467)),
        (Both, &["F( {xi} )= @int(x,-∞,∞)(e^(-ix {xi})e^(-x^(2)))"], "((1)/(2 pi)) @int({auto},-∞,∞)(e^(i {xi})(- {xi} ^(2))F( {xi} ) d {xi})", Is(0.73575888234288467)),
        (Both, &["F( {xi} )= @int(x,-∞,∞)(e^(-ix {xi})e^(-x^(2)))"], "((1)/(2 pi)) @int({auto},-∞,∞)(e^(i {xi})F( {xi} ) d {xi})", Is(0.36787944117144233)),
        (Both, &["h( {xi} )= sqrt(pi)e^(-(({xi} ^(2))/(4)))"], "((1)/(2 pi)) @int({auto},-∞,∞)(e^(i {xi})i {xi} h( {xi} ) d {xi})", Is(-0.73575888234288467)),
        (Both, &["h( {xi} )= sqrt(pi)e^(-(({xi} ^(2))/(4)))"], "((1)/(2 pi)) @int({auto},-∞,∞)(e^(i {xi})i {xi} h( {xi} ) d {xi}) =-((2)/(e))", Yes),
        (Both, &["h( {xi} )= sqrt(pi)e^(-(({xi} ^(2))/(4)))"], "((1)/(2 pi)) @int({auto},-∞,∞)(e^(i {xi})i {xi} h( {xi} ) d {xi}) =((2)/(e))", No),
        (Both, &["h( {xi} )= sqrt(pi)e^(-(({xi} ^(2))/(4)))"], "((1)/(2 pi)) @int({auto},-∞,∞)(e^(i {xi})(- {xi} ^(2))h( {xi} ) d {xi}) =((2)/(e))", Yes),
        (Both, &["h( {xi} )= sqrt(pi)e^(-(({xi} ^(2))/(4)))"], "((1)/(2 pi)) @int({auto},-∞,∞)(e^(i {xi})(- {xi} ^(2))h( {xi} ) d {xi}) =-((2)/(e))", No),
        (Both, &["h( {xi} )= sqrt(pi)e^(-(({xi} ^(2))/(4)))"], "((1)/(2 pi)) @int({auto},-∞,∞)(e^(ix {xi})i {xi} h( {xi} ) d {xi}) =-2xe^(-x^(2))", Yes),
        (Both, &["h( {xi} )= sqrt(pi)e^(-(({xi} ^(2))/(4)))"], "((1)/(2 pi)) @int({auto},-∞,∞)(e^(ix {xi})i {xi} h( {xi} ) d {xi}) =2xe^(-x^(2))", No),
        (Both, &["h( {xi} )= sqrt(pi)e^(-(({xi} ^(2))/(4)))"], "@forall(x) ((1)/(2 pi)) @int({auto},-∞,∞)(e^(ix {xi})i {xi} h( {xi} ) d {xi}) =-2xe^(-x^(2))", Yes),
        (Both, &["h( {xi} )= sqrt(pi)e^(-(({xi} ^(2))/(4)))"], "@forall(x) ((1)/(2 pi)) @int({auto},-∞,∞)(e^(ix {xi})i {xi} h( {xi} ) d {xi}) =2xe^(-x^(2))", No),
        (Both, &[], "@int({auto},-∞,∞)(e^(-(({xi} ^(2))/(4))) d {xi})", Is(3.5449077018110318)),
        (Both, &[], "@int({auto},-∞,∞)(e^(-(({xi} ^(2))/(4))) d {xi})", Is(3.5449077018110318)),
        (Both, &[], "@int({auto},-∞,∞)(e^(-(({xi} ^(2))/(4)))d {xi})", Is(3.5449077018110318)),
        (Both, &[], "@int({auto},-∞,∞)(e^(-(({omega} ^(2))/(4))) d {omega})", Is(3.5449077018110318)),
        (Both, &[], "@int({auto},-∞,∞)(e^(-(({eta} ^(2))/(4))) d {eta})", Is(3.5449077018110318)),
        (Both, &[], "@int({auto},-∞,∞)(e^(-(({zeta} ^(2))/(4))) d {zeta})", Is(3.5449077018110318)),
    ]);
}

/// E2 |D| の記号
#[test]
#[ignore = "未対応: 読めない・断る（docs/record-derivatives-dk2.md の E2）"]
fn unread_abs_d() {
    check(&[
        (Both, &["u(x)=e^(-x^(2))"], "( abs(D)u)(0)", Is(1.1283791670955126)),
        (Both, &["u(x)=e^(-x^(2))"], "abs(D)u(0)", Is(1.1283791670955126)),
        (Both, &[], "abs(D) cos (3x)=3 cos (3x)", Yes),
        (Both, &[], "abs(D) cos (3x)=9 cos (3x)", No),
        (Both, &[], "(- {Delta} )^(1/2) cos (3x)=3 cos (3x)", Yes),
        (Both, &[], "(- {Delta} )^(1/2) cos (3x)=9 cos (3x)", No),
        (Both, &["u(x)=e^(-x^(2))"], "(- {Delta} )^(((1)/(2)))u(0)=((2)/(sqrt(pi)))", Yes),
        (Both, &["u(x)=e^(-x^(2))"], "((- {Delta} )^(((1)/(2)))u)(0)", Is(1.1283791670955126)),
        (Both, &[], "sqrt(- {Delta}) cos (3x)=3 cos (3x)", Yes),
        (Both, &["u(x)=e^(-x^(2))"], "abs(D)( abs(D)u)=-u''", Yes),
        (Both, &["u(x)=e^(-x^(2))"], "abs(D)( abs(D)u)=u''", No),
    ]);
}

/// E3 |D| の定義
#[test]
fn abs_d_by_definition() {
    check(&[
        (Both, &[], "((1)/(pi)) @int(y,-∞,∞)(((1-e^(-y^(2)))/(y^(2))))", Is(1.1283791670955126)),
        (Both, &[], "((1)/(pi)) @int(y,-∞,∞)(((1-e^(-y^(2)))/(y^(2)))) =((1)/(sqrt(pi)))", No),
        (Both, &["u(x)=e^(-x^(2))"], "((1)/(pi)) @pvint(y,-∞,∞)(((u(0)-u(y))/((0-y)^(2))))", Is(1.1283791670955126)),
        (Both, &["u(x)=e^(-x^(2))"], "((1)/(pi)) @int(s,0,∞)(((2u(0)-u(s)-u(-s))/(s^(2))))", Is(1.1283791670955126)),
        (Both, &[], "((2)/(pi)) @int(s,0,∞)(((1- cos (3s))/(s^(2))))", Is(3.0)),
        (Both, &[], "((2)/(pi)) @int(s,0,∞)(((1- cos (3s))/(s^(2)))) =9", No),
        (Both, &["A(x)=((1)/(2 pi)) @int(k,-∞,∞)(e^(ixk) abs(k) sqrt(pi)e^(-((k^(2))/(4))))"], "A(0)", Is(1.1283791670955126)),
        (Both, &["A(x)=((1)/(2 pi)) @int(k,-∞,∞)(e^(ixk) abs(k) sqrt(pi)e^(-((k^(2))/(4))))"], "A(1)", Is(-0.085936244587274849)),
        (Both, &[], "((1)/(2 pi)) @int(k,-∞,∞)(abs(k) sqrt(pi)e^(-((k^(2))/(4))))", Is(1.1283791670955126)),
        (Both, &[], "((1)/(2 pi)) @int(k,-∞,∞)(abs(k) sqrt(pi)e^(-((k^(2))/(4)))) =((2)/(sqrt(pi)))", Yes),
        (Both, &[], "((1)/(2 pi)) @int(k,-∞,∞)(abs(k) sqrt(pi)e^(-((k^(2))/(4)))) =((1)/(sqrt(pi)))", No),
        (Both, &[], "((1)/(2 pi)) @int(k,-∞,∞)(abs(k)^(2) sqrt(pi)e^(-((k^(2))/(4)))) =2", Yes),
        (Both, &[], "((1)/(2 pi)) @int(k,-∞,∞)(abs(k)^(2) sqrt(pi)e^(-((k^(2))/(4)))) =-2", No),
        (Both, &[], "@int(s,0,∞)(((2e^(-1)-e^(-(1+s)^(2))-e^(-(1-s)^(2)))/(s^(2))))", Is(-0.26997667467247827)),
        (Both, &["K(x)= @int(s,0,1)(((1- cos (xs))/(s^(2))))"], "K(1)", Is(0.48638537495050549)),
        (Both, &["K(x)= @int(s,0,1)(((sin (xs))/(s)))"], "K(1)", Is(0.94608307036718298)),
        (Both, &["B(x)= @int(s,0,∞)(((1-e^(-x^(2)s^(2)))/(s^(2))))"], "B(1)", Is(1.7724538509055159)),
        (Both, &["B(x)= @int(s,0,∞)(((1-e^(-x^(2)s^(2)))/(s^(2))))"], "B(2)", Is(3.5449077018110318)),
        (Both, &["B(x)= @int(s,0,1)(((x-x cos s)/(s^(2))))"], "B(1)", Is(0.48638537495050549)),
        (Both, &["G(x)= @int(s,0,∞)(((1-e^(-s^(2)))/(s^(2)))) +x"], "G(0)", Is(1.7724538509055159)),
    ]);
}

/// E3 |D| の定義
#[test]
#[ignore = "未対応: 間違った値・真偽（docs/record-derivatives-dk2.md の E3）"]
fn wrong_abs_d_by_definition() {
    check(&[
        (Both, &["B(x)=((1)/(pi)) @int(s,0,∞)(((2e^(-x^(2))-e^(-(x+s)^(2))-e^(-(x-s)^(2)))/(s^(2))))"], "B(0)", Is(1.1283791670955126)),
        (Both, &["B(x)=((1)/(pi)) @int(s,0,∞)(((2e^(-x^(2))-e^(-(x+s)^(2))-e^(-(x-s)^(2)))/(s^(2))))"], "B(1)", Is(-0.085936244587274849)),
        (Both, &["B(x)= @int(s,0,∞)(((2e^(-x^(2))-e^(-(x+s)^(2))-e^(-(x-s)^(2)))/(s^(2))))"], "B(0)", Is(3.5449077018110318)),
        (Both, &["B(x)= @int(s,0,∞)(((2e^(-x^(2))-e^(-(x+s)^(2))-e^(-(x-s)^(2)))/(s^(2))))"], "B(1)", Is(-0.26997667467247827)),
        (Both, &["B(x)= @int(s,0,∞)(((2e^(-x^(2))-e^(-(x+s)^(2))-e^(-(x-s)^(2)))/(s^(2))))"], "B(0)=2 sqrt(pi)", Yes),
        (Both, &["B(x)= @int(s,0,∞)(((2e^(-x^(2))-e^(-(x+s)^(2))-e^(-(x-s)^(2)))/(s^(2))))"], "B(0)=1", No),
        (Both, &["H(x)= @int(s,0,∞)(((2e^(-x^(2))-e^(-(x+s)^(2))-e^(-(x-s)^(2)))/(s^(2))))"], "H(0)", Is(3.5449077018110318)),
        (Both, &["u(x)=e^(-x^(2))", "A(x)= @int(s,0,∞)(((2u(x)-u(x+s)-u(x-s))/(s^(2))))"], "A(0)", Is(3.5449077018110318)),
        (Both, &["E(x)= @int(s,0,1)(((2e^(-x^(2))-e^(-(x+s)^(2))-e^(-(x-s)^(2)))/(s^(2))))"], "E(0)", Is(1.7230554135925926)),
    ]);
}

/// E3 |D| の定義
#[test]
#[ignore = "未対応: 読めない・断る（docs/record-derivatives-dk2.md の E3）"]
fn unread_abs_d_by_definition() {
    check(&[
        (Both, &[], "((1)/(2 pi)) @int({auto},-∞,∞)(abs( {xi} ) sqrt(pi)e^(-(({xi} ^(2))/(4))) d {xi})", Is(1.1283791670955126)),
        (Both, &[], "((1)/(2 pi)) @int({auto},-∞,∞)(abs( {xi} ) sqrt(pi)e^(-(({xi} ^(2))/(4))) d {xi}) =((2)/(sqrt(pi)))", Yes),
        (Both, &[], "((1)/(2 pi)) @int({auto},-∞,∞)(abs( {xi} ) sqrt(pi)e^(-(({xi} ^(2))/(4))) d {xi}) =((1)/(sqrt(pi)))", No),
        (Both, &["A(x)=((1)/(2 pi)) @int(k,-∞,∞)(e^(ixk) abs(k) sqrt(pi)e^(-((k^(2))/(4))))", "B(x)=((1)/(pi)) @int(s,0,∞)(((2e^(-x^(2))-e^(-(x+s)^(2))-e^(-(x-s)^(2)))/(s^(2))))"], "A(1)=B(1)", Yes),
        (Both, &["A(x)=((1)/(2 pi)) @int(k,-∞,∞)(e^(ixk) abs(k) sqrt(pi)e^(-((k^(2))/(4))))", "B(x)=((1)/(pi)) @int(s,0,∞)(((2e^(-x^(2))-e^(-(x+s)^(2))-e^(-(x-s)^(2)))/(s^(2))))"], "A(1)=B(1)+1", No),
        (Both, &[], "((1)/(2 pi)) @int({auto},-∞,∞)(abs( {xi} )* abs( {xi} ) sqrt(pi)e^(-(({xi} ^(2))/(4))) d {xi})", Is(2.0)),
        (Both, &[], "((1)/(2 pi)) @int({auto},-∞,∞)(abs( {xi} )^(2) sqrt(pi)e^(-(({xi} ^(2))/(4))) d {xi}) =2", Yes),
        (Both, &[], "((1)/(2 pi)) @int({auto},-∞,∞)(abs( {xi} )^(2) sqrt(pi)e^(-(({xi} ^(2))/(4))) d {xi}) =-2", No),
        (Both, &["B(x)= @int(s,0,∞)(((1- cos (xs))/(s^(2))))"], "B(3)=((3 pi)/(2))", Yes),
        (Both, &["B(x)= @int(s,0,∞)(((1- cos (xs))/(s^(2))))"], "B(3)=((9 pi)/(2))", No),
    ]);
}

/// E4 (1−Δ)⁻¹
#[test]
fn resolvents() {
    check(&[
        (Both, &[], "((1)/(2)) @int(y,-∞,∞)(e^(- abs(y)) cos (2y)) =((1)/(5))", Yes),
        (Both, &[], "((1)/(2)) @int(y,-∞,∞)(e^(- abs(y)) cos (2y)) =5", No),
        (Both, &[], "((1)/(2)) @int(y,-∞,∞)(e^(- abs(y))e^(-y^(2)))", Is(0.54564136076504699)),
        (Both, &[], "((1)/(2 pi)) @int(k,-∞,∞)(((sqrt(pi)e^(-((k^(2))/(4))))/(1+k^(2))))", Is(0.54564136076504699)),
        (Both, &[], "((1)/(2)) @int(y,-∞,∞)(e^(- abs(y))e^(-y^(2))) =((1)/(pi)) @int(k,-∞,∞)(((sqrt(pi)e^(-((k^(2))/(4))))/(1+k^(2))))", No),
        (Both, &["w(x)=((cos (2x))/(5))"], "@forall(x) w(x)-w''(x)= cos (2x)", Yes),
        (Both, &["w(x)=((cos (2x))/(5))"], "@forall(x) w(x)+w''(x)= cos (2x)", No),
        (Both, &[], "@forall(x) ((1)/(2 pi)) @int(k,-∞,∞)(((e^(ixk))/(1+k^(2)))) =((1)/(2))e^(- abs(x))", Yes),
        (Both, &[], "@forall(x) ((1)/(2 pi)) @int(k,-∞,∞)(((e^(ixk))/(1+k^(2)))) =e^(- abs(x))", No),
        (Both, &[], "((1)/(2 pi)) @int(k,-∞,∞)(((cos (2k))/(1+k^(2)))) =((1)/(2))e^(-2)", Yes),
        (Both, &[], "((1)/(2 pi)) @int(k,-∞,∞)(((cos (2k))/(1+k^(2)))) =e^(-2)", No),
    ]);
}

/// E4 (1−Δ)⁻¹
#[test]
#[ignore = "未対応: 読めない・断る（docs/record-derivatives-dk2.md の E4）"]
fn unread_resolvents() {
    check(&[
        (Both, &[], "(1- {Delta} )^(-1) cos (2x)=((cos (2x))/(5))", Yes),
        (Both, &[], "(1- {Delta} )^(-1) cos (2x)=5 cos (2x)", No),
        (Both, &["u(x)=e^(-x^(2))"], "((1- {Delta} )^(-1)u)(0)", Is(0.54564136076504699)),
        (Both, &[], "((1)/(2 pi)) @int({auto},-∞,∞)(((e^(ix {xi}))/(1+ {xi} ^(2))) d {xi}) =((1)/(2))e^(- abs(x))", Yes),
        (Both, &[], "((1)/(2 pi)) @int({auto},-∞,∞)(((e^(ix {xi}))/(1+ {xi} ^(2))) d {xi}) =e^(- abs(x))", No),
        (Both, &[], "(I- {Delta} )^(-1) cos (2x)=((cos (2x))/(5))", Yes),
        (Both, &[], "(1-D^(2))^(-1) cos (2x)=((cos (2x))/(5))", Yes),
    ]);
}

/// E5 半分の微分
#[test]
fn half_derivatives() {
    check(&[
        (Both, &[], "D_(-∞)^(1/2) sin x= sin (x+((pi)/(4)))", Yes),
        (Both, &["f(x)= sin x"], "D_(-∞)^(1/2)f(1)", Is(0.97706126389947567)),
        (Both, &["f(x)= sin x"], "D_(-∞)^(1/2)f(0)=((sqrt(2))/(2))", Yes),
        (Both, &["f(x)= sin x"], "D_(-∞)^(1/2)f(0)=1", No),
        (Both, &[], "((1)/(sqrt(pi))) @int(s,0,∞)(((cos s)/(sqrt(s))))", Is(0.70710678118654757)),
        (Both, &[], "((1)/(sqrt(pi))) @int(s,0,∞)(((cos s)/(sqrt(s)))) =1", No),
        (Both, &[], "@forall(x) Im (e^(((i pi)/(4)))e^(ix))= sin (x+((pi)/(4)))", Yes),
        (Both, &[], "@forall(x) Im (e^(((i pi)/(4)))e^(ix))= sin (x-((pi)/(4)))", No),
        (Both, &["f(x)= sin x"], "@forall(x) D_(-∞)^(1/2)f(x)= sin (x+((pi)/(4)))", Yes),
        (Both, &["f(x)= sin x"], "@forall(x) D_(-∞)^(1/2)f(x)= sin (x+((pi)/(2)))", No),
        (Both, &["f(x)= sin x"], "D_(-∞)^(1/2)D_(-∞)^(1/2)f(1)= cos 1", Yes),
        (Both, &["f(x)= sin x"], "D_(-∞)^(1/2)D_(-∞)^(1/2)f(1)= sin 1", No),
        (Both, &[], "D_(-∞)^(1/2)e^(2x)= sqrt(2)e^(2x)", Yes),
    ]);
}

/// E6 x の係数と順序
#[test]
fn order_of_operators() {
    check(&[
        (Both, &["D(f)(x)=f'(x)", "M(f)(x)=xf(x)"], "D(M(p))(x)=M(D(p))(x)", No),
        (Both, &["u(x)=e^(-x^(2))"], "@forall(x) @diff(x) (xu(x))-xu'(x)=u(x)", Yes),
        (Both, &["u(x)=e^(-x^(2))"], "@forall(x) @diff(x) (xu(x))=xu'(x)", No),
        (Both, &["L(f)(x)= @lim(h,0) ((f(x+h)-f(x))/(h))", "M(f)(x)=xf(x)"], "L(M(p))(x)-M(L(p))(x)=p(x)", Yes),
        (Both, &["L(f)(x)= @lim(h,0) ((f(x+h)-f(x))/(h))", "M(f)(x)=xf(x)"], "L(M(p))(x)=M(L(p))(x)", No),
        (Both, &["L(f)(x)= @lim(h,0) ((f(x+h)-f(x))/(h))", "M(f)(x)=xf(x)"], "L(M(p))(x)-M(L(p))(x)=2p(x)", No),
    ]);
}

/// E6 x の係数と順序
#[test]
#[ignore = "未対応: 読めない・断る（docs/record-derivatives-dk2.md の E6）"]
fn unread_order_of_operators() {
    check(&[
        (Both, &["u(x)=e^(-x^(2))"], "[D,x]u=u", Yes),
        (Both, &["u(x)=e^(-x^(2))"], "xDu=D(xu)", No),
        (Both, &["D(f)(x)=f'(x)", "M(f)(x)=xf(x)"], "D(M(p))(x)-M(D(p))(x)=p(x)", Yes),
        (Both, &[], "((1)/(2 pi)) @int({auto},-∞,∞)(e^(i {xi})*1*i {xi} sqrt(pi)e^(-(({xi} ^(2))/(4))) d {xi})", Is(-0.73575888234288467)),
        (Both, &[], "((1)/(2 pi)) @int({auto},-∞,∞)(e^(2i {xi})*2*i {xi} sqrt(pi)e^(-(({xi} ^(2))/(4))) d {xi})", Is(-0.14652511110987343)),
    ]);
}

/// E7 弱微分
#[test]
fn weak_derivatives() {
    check(&[
        (Both, &["u(x)= abs(x)", "f(x)=(1-x^(2))^(2)(1+x)", "s(x)= sign (x)"], "@int(x,-1,1)(u(x)f'(x)) = @int(x,-1,1)(s(x)f(x))", No),
        (Both, &["u(x)= abs(x)", "f(x)=(1-x^(2))^(2)(1+x)"], "@int(x,-1,1)(u(x)f'(x))", Is(-0.33333333333333331)),
        (Both, &["f(x)=(1-x^(2))^(2)(1+x)", "s(x)= sign (x)"], "@int(x,-1,1)(s(x)f(x))", Is(0.33333333333333331)),
        (Both, &["u(x)= abs(x)"], "Du= sign (x)", Yes),
        (Both, &["u(x)= abs(x)"], "Du=- sign (x)", No),
        (Both, &["u(x)= abs(x)"], "D^(2)u=2 {delta}", Yes),
        (Both, &["u(x)= abs(x)"], "D^(2)u= {delta}", No),
        (Both, &["u(x)= abs(x)"], "D^(2)u=0", No),
        (Both, &["s(x)= sign (x)", "f(x)=(1-x^(2))^(2)"], "@int(x,-1,1)(s(x)f'(x))", Is(-2.0)),
        (Both, &["s(x)= sign (x)", "f(x)=(1-x^(2))^(2)"], "@int(x,-1,1)(s(x)f'(x)) =-2f(0)", Yes),
        (Both, &["s(x)= sign (x)", "f(x)=(1-x^(2))^(2)"], "@int(x,-1,1)(s(x)f'(x)) =0", No),
        (Both, &["s(x)= sign (x)"], "Ds=2 {delta}", Yes),
        (Both, &["s(x)= sign (x)"], "Ds=0", No),
        (Both, &["u(x)= abs(x-1)"], "D^(2)u=2 {delta}_1", Yes),
        (Both, &["u(x)= abs(x-1)"], "D^(2)u=2 {delta}_0", No),
        (Both, &["u(x)= abs(x-1)"], "D^(2)u=2 dirac (x-1)", Yes),
        (Both, &["u(x)= abs(x-1)"], "D^(2)u=2 dirac (x)", No),
        (Both, &["u(x)= max (x,0)"], "Du=H(x)", Yes),
        (Both, &["u(x)= max (x,0)"], "Du=1", No),
        (Both, &["u(x)= max (x,0)"], "D^(2)u= {delta}", Yes),
        (Both, &["u(x)= max (x,0)"], "D^(2)u=2 {delta}", No),
        (Both, &["u(x)=x abs(x)"], "Du=2 abs(x)", Yes),
        (Both, &["u(x)=x abs(x)"], "Du=2x", No),
        (Both, &["u(x)=x abs(x)"], "D^(3)u=4 {delta}", Yes),
        (Both, &["u(x)=x abs(x)"], "D^(3)u=2 {delta}", No),
        (Both, &["u(x)=((1)/(x))"], "Du", Nothing),
    ]);
}

/// E7 弱微分
#[test]
#[ignore = "未対応: 読めない・断る（docs/record-derivatives-dk2.md の E7）"]
fn unread_weak_derivatives() {
    check(&[
        (Both, &["u(x)= abs(x)"], "@dot(Du,phi) =- @dot(u,phi ')", Yes),
        (Both, &["u(x)= abs(x)"], "@dot(Du,phi) = @dot(u,phi ')", No),
        (Both, &["u(x)= abs(x)", "f(x)=(1-x^(2))^(2)(1+x)"], "@dot(Du,f) =- @dot(u,f')", Yes),
        (Both, &["u(x)= abs(x)", "f(x)=(1-x^(2))^(2)(1+x)"], "@dot(Du,f) = @dot(u,f')", No),
        (Both, &["u(x)= abs(x)", "f(x)=e^(-(x-1)^(2))"], "@dot(Du,f) =- @dot(u,f')", Yes),
        (Both, &["u(x)= abs(x)", "f(x)=e^(-(x-1)^(2))"], "@dot(Du,f) = @dot(u,f')", No),
        (Both, &["u(x)= abs(x)", "f(x)=e^(-(x-1)^(2))"], "@dot(Du,f)", Is(1.493648265624854)),
        (Both, &["u(x)= abs(x)", "phi (x)=e^(-(x-1)^(2))"], "@dot(Du,phi) =- @dot(u,phi ')", Yes),
        (Both, &["u(x)= abs(x)", "phi (x)=e^(-(x-1)^(2))"], "@dot(Du,phi) = @dot(u,phi ')", No),
        (Both, &["u(x)= abs(x)", "phi (x)=e^(-(x-1)^(2))"], "@dot(Du,phi)", Is(1.493648265624854)),
        (Both, &["u(x)= abs(x)", "phi (x)=e^(-(x-1)^(2))"], "@dot(u,phi ')", Is(-1.493648265624854)),
        (Both, &["C(x)= cantor (x)"], "DC=0", No),
    ]);
}

/// E8 ペティス・ほとんど至る所の微分
#[test]
fn almost_everywhere() {
    check(&[
        (Both, &["f(t)=( cos t, sin t)", "g(t)=(- sin t, cos t)", "a=(2,3)"], "@forall(t) @diff(t) (a*f(t))=a*g(t)", Yes),
        (Both, &["f(t)=( cos t, sin t)", "g(t)=(- sin t, cos t)", "a=(2,3)"], "@forall(t) @diff(t) (a*f(t))=a*f(t)", No),
        (Both, &["g(t)=(- sin t, cos t)", "$p=2", "$q=3"], "@forall(t) @diff(t) (p cos t+q sin t)=-p sin t+q cos t", Yes),
        (Both, &["g(t)=(- sin t, cos t)", "$p=2", "$q=3"], "@forall(t) @diff(t) (p cos t+q sin t)=p sin t+q cos t", No),
        (Both, &["C(x)= cantor (x)", "f(x)=x(1-x)"], "@int(x,0,1)(C(x)f'(x))", Is(-0.125)),
        (Both, &["C(x)= cantor (x)", "f(x)=x(1-x)"], "@int(x,0,1)(C(x)f'(x)) =0", No),
        (Both, &["f(x)= abs(x)", "g(x)= sign (x)"], "f'(x)=g(x) a.e.", Yes),
        (Both, &["f(x)= abs(x)", "g(x)= sign (x)"], "f'(x)=-g(x) a.e.", No),
        (Both, &["f(t)=(t, abs(t))", "g(t)=(1, sign (t))", "$a=2", "$b=3"], "at+b abs(t)=(a,b)*f(t)", Yes),
        (Both, &["f(t)=(t, abs(t))", "g(t)=(1, sign (t))", "$a=2", "$b=3"], "@int(t,-1,2)((a,b)*g(t)) =(a,b)*f(2)-(a,b)*f(-1)", Yes),
        (Both, &["f(t)=(t, abs(t))", "g(t)=(1, sign (t))", "$a=2", "$b=3"], "@int(t,-1,2)((a,b)*g(t)) =(a,b)*f(2)+(a,b)*f(-1)", No),
        (Both, &["h(x)=2x+3 abs(x)", "k(x)=2+3 sign (x)"], "h'(x)=k(x) a.e.", Yes),
        (Both, &["h(x)=2x+3 abs(x)", "k(x)=2+3 sign (x)"], "h'(x)=2k(x) a.e.", No),
    ]);
}

/// E8 ペティス・ほとんど至る所の微分
#[test]
#[ignore = "未対応: 読めない・断る（docs/record-derivatives-dk2.md の E8）"]
fn unread_almost_everywhere() {
    check(&[
        (Both, &["f(t)=( cos t, sin t)", "g(t)=(- sin t, cos t)", "a=(2,3)"], "@diff(t) (a*f(t))=a*g(t)", Yes),
        (Both, &["f(t)=( cos t, sin t)", "g(t)=(- sin t, cos t)", "a=(2,3)"], "@diff(t) (a*f(t))=a*f(t)", No),
        (Both, &["f(x)= abs(x)", "g(x)= sign (x)"], "f'=g a.e.", Yes),
        (Both, &["f(x)= abs(x)", "g(x)= sign (x)"], "f'=-g a.e.", No),
        (Both, &["g(x)= sign (x)", "C(x)= cantor (x)"], "C'(x)=0 a.e.", Yes),
        (Both, &["g(x)= sign (x)", "C(x)= cantor (x)"], "C'(x)=1 a.e.", No),
        (Both, &["g(t)=(1, sign (t))", "$a=2", "$b=3", "h(t)=at+b abs(t)", "k(t)=a+b sign (t)"], "h'(t)=k(t) a.e.", Yes),
        (Both, &["g(t)=(1, sign (t))", "$a=2", "$b=3", "h(t)=at+b abs(t)", "k(t)=a+b sign (t)"], "h'(t)=2k(t) a.e.", No),
    ]);
}

/// E9 自分の例
#[test]
fn more_pseudo() {
    check(&[
        (Both, &[], "((1)/(2 pi)) @int(k,-∞,∞)(e^(ik) sqrt(pi)e^(-((k^(2))/(4))))", Is(0.36787944117144233)),
        (Both, &[], "((1)/(2 pi)) @int(k,-∞,∞)(e^(-k^(2)) sqrt(pi)e^(-((k^(2))/(4))))", Is(0.44721359549995793)),
        (Both, &[], "((1)/(2 pi)) @int(k,-∞,∞)(abs(k) pi e^(- abs(k)))", Is(1.0)),
        (Both, &[], "((1)/(2 pi)) @int(k,-∞,∞)(abs(k) pi e^(- abs(k))) =1", Yes),
        (Both, &[], "((1)/(pi)) @int(y,-∞,∞)(((1)/(1+y^(2))))", Is(1.0)),
        (Both, &[], "((1)/(pi)) @int(y,-∞,∞)(((1-((1)/(1+y^(2))))/(y^(2))))", Is(1.0)),
        (Both, &[], "((1)/(pi)) @int(s,0,∞)(((2 sin s)/(s))) =1", Yes),
        (Both, &[], "((1)/(pi)) @int(s,0,∞)(((2 sin s)/(s))) =0", No),
        (Both, &[], "((1)/(2 pi)) @int(k,-∞,∞)(e^(k^(2)) sqrt(pi)e^(-((k^(2))/(4))))", Nothing),
        (Both, &[], "((1)/(pi)) @int(y,-∞,∞)(((1)/(y^(2))))", Nothing),
        (Both, &["u(x)=e^(- abs(x))"], "((1)/(pi)) @int(s,0,∞)(((2u(0)-2u(s))/(s^(2))))", Nothing),
        (Both, &[], "((1)/(2 pi)) @int(k,-∞,∞)(abs(k)((2)/(1+k^(2))))", Nothing),
    ]);
}

/// E9 自分の例
#[test]
#[ignore = "未対応: 読めない・断る（docs/record-derivatives-dk2.md の E9）"]
fn unread_more_pseudo() {
    check(&[
        (Both, &[], "abs(D) sin (5t)=5 sin (5t)", Yes),
        (Both, &[], "abs(D) sin (5t)=5 cos (5t)", No),
        (Both, &[], "(- {Delta} )^(((1)/(4))) cos (16x)=4 cos (16x)", Yes),
        (Both, &[], "(- {Delta} )^(((1)/(4))) cos (16x)=16 cos (16x)", No),
        (Both, &[], "e^(- abs(D)) cos x=((cos x)/(e))", Yes),
    ]);
}
