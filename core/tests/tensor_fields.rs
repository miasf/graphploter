//! テンソル場・計量・接続・曲率: 名前の行と、定義の和をそのまま書いた行と、名前・次元を変えた行。真の行と偽の行を対にする。答えは手計算。
//! 読み方は `core/src/derivatives/covariant/`・`induced.rs`、図は `core/src/views/matrix_field.rs`
#[path = "common/view.rs"]
mod view;
use graph_core::scene::Role;
use view::{points, Sheet};

#[derive(Clone, Copy, Debug, PartialEq)]
enum Want {
    Yes,
    No,
}
use Want::*;

/// ` ; ` で区切った行の並び（`$a=2` はスライダー）
fn sheet(text: &str) -> (Sheet, usize) {
    let (sliders, rows): (Vec<&str>, Vec<&str>) = text.split(" ; ").partition(|r| r.starts_with('$'));
    let s = sliders.iter().fold(Sheet::new(&rows), |s, p| {
        let (n, v) = p[1..].split_once('=').expect("スライダー");
        s.param(n, v.parse().expect("スライダーの値"))
    });
    (s, rows.len() - 1)
}

/// 種類の文か、誤りの文（保存した行と、新しく打った行が同じ答えになることも見る）
fn kind(text: &str) -> String {
    let (s, last) = sheet(text);
    let read = |s: &Sheet| s.read(last).map_or_else(|e| format!("誤り: {e}"), |l| l.kind);
    let (saved, typed) = (read(&s), read(&s.clone().set("line", "true")));
    assert_eq!(saved, typed, "{text}: 保存した行と打った行の答えが違う");
    saved
}

/// 種類の文と注
fn told(text: &str) -> String {
    let (s, last) = sheet(text);
    let scene = s.scene(last);
    format!("{}\n{}", scene.kind, scene.notes.join("\n"))
}

#[track_caller]
fn has(text: &str, words: &[&str]) {
    let k = kind(text);
    for w in words {
        assert!(k.contains(w), "{text}: 「{w}」が無い: {k}");
    }
}

/// 全部の行を調べて、違うものを並べて落ちる
#[track_caller]
fn check(rows: &[(Want, &str)]) {
    // 深い式のため、画面の計算担当と同じくスタックを広げる
    let wrong: Vec<String> = std::thread::scope(|s| {
        let work = || rows.iter().filter_map(|(want, text)| {
            let k = kind(text);
            let head = if *want == Yes { "成り立つ（真）" } else { "成り立たない（偽）" };
            (!k.starts_with(head)).then(|| format!("{text}\n    正しい答え {want:?}、出た答え {k}"))
        }).collect();
        std::thread::Builder::new().stack_size(64 << 20).spawn_scoped(s, work).unwrap().join().unwrap()
    });
    assert!(wrong.is_empty(), "{} 個が違う:\n{}", wrong.len(), wrong.join("\n"));
}

/// 接続（1: 短い書き方・2: 定義の和・3: 名前と次元を変えた例）
#[test]
fn connections() {
    check(&[
        (Yes, "ds^(2)=dr^(2)+r^(2)d theta ^(2) ; {Gamma}_(theta theta)^(r)=-r"),
        (No, "ds^(2)=dr^(2)+r^(2)d theta ^(2) ; {Gamma}_(theta theta)^(r)=r"),
        (Yes, "ds^(2)=dr^(2)+r^(2)d theta ^(2) ; {Gamma}_22^(1)=((1)/(2))g^(1l)( @diff(2) g_(2l)+ @diff(2) g_(2l)- @diff(l) g_22)"),
        (No, "ds^(2)=dr^(2)+r^(2)d theta ^(2) ; {Gamma}_22^(1)=((1)/(2))g^(1l)( @diff(2) g_(2l)+ @diff(2) g_(2l)+ @diff(l) g_22)"),
        (Yes, "ds^(2)=dr^(2)+r^(2)d theta ^(2) ; ((1)/(2)) @sum(l,1,2) g^(1l)( @diff(2) g_(2l)+ @diff(2) g_(2l)- @diff(l) g_22)=-r"),
        (No, "ds^(2)=dr^(2)+r^(2)d theta ^(2) ; ((1)/(2)) @sum(l,1,2) g^(1l)( @diff(2) g_(2l)+ @diff(2) g_(2l)- @diff(l) g_22)=0"),
        (Yes, "ds^(2)=dr^(2)+r^(2)d theta ^(2) ; {Gamma}_(ij)^(k)= @sumset(l; ⊤) ((1)/(2))g^(kl)( @diff(i) g_(jl)+ @diff(j) g_(il)- @diff(l) g_(ij))"),
        (No, "ds^(2)=dr^(2)+r^(2)d theta ^(2) ; {Gamma}_(ij)^(k)= @sumset(l; ⊤) ((1)/(2))g^(kl)( @diff(i) g_(jl)- @diff(j) g_(il)- @diff(l) g_(ij))"),
        (Yes, "ds^(2)=dr^(2)+r^(2)d theta ^(2) ; {Gamma}_(kij)=((1)/(2))( @diff(i) g_(jk)+ @diff(j) g_(ik)- @diff(k) g_(ij))"),
        (No, "ds^(2)=dr^(2)+r^(2)d theta ^(2) ; {Gamma}_(kij)=((1)/(2))( @diff(i) g_(jk)+ @diff(j) g_(ik))"),
        (Yes, "ds^(2)=dr^(2)+r^(2)d theta ^(2)+dz^(2) ; {Gamma}_(theta theta)^(r)=-r"),
        (Yes, "ds^(2)=dr^(2)+r^(2)d theta ^(2)+dz^(2) ; {Gamma}_22^(3)=0"),
        (No, "ds^(2)=dr^(2)+r^(2)d theta ^(2)+dz^(2) ; {Gamma}_22^(1)=0"),
        (Yes, "ds^(2)=dr^(2)+r^(2)d theta ^(2)+r^(2) sin ^(2) theta d phi ^(2) ; {Gamma}_(phi phi)^(theta)=- sin theta cos theta"),
        (No, "ds^(2)=dr^(2)+r^(2)d theta ^(2)+r^(2) sin ^(2) theta d phi ^(2) ; {Gamma}_(phi phi)^(theta)= sin theta cos theta"),
        (Yes, "ds^(2)=dr^(2)+r^(2)d theta ^(2) ; @forall(i∈ℤ) @forall(j∈ℤ) @forall(k∈ℤ) {Gamma}_(ij)^(k)= {Gamma}_(ji)^(k)"),
        (No, "ds^(2)=dr^(2)+r^(2)d theta ^(2) ; @forall(i∈ℤ) @forall(j∈ℤ) @forall(k∈ℤ) {Gamma}_(ij)^(k)=0"),
        (Yes, "ds^(2)=dr^(2)+r^(2)d theta ^(2) ; @forall(i∈⦃1,2⦄) @forall(j∈⦃1,2⦄) @forall(k∈⦃1,2⦄) {Gamma}_(ij)^(k)= {Gamma}_(ji)^(k)"),
        (No, "ds^(2)=dr^(2)+r^(2)d theta ^(2) ; @forall(i∈⦃1,2⦄) @forall(j∈⦃1,2⦄) g_(ij)=0"),
        (Yes, "ds^(2)=dr^(2)+r^(2)d theta ^(2) ; g^(22)=((1)/(r^(2)))"),
        (No, "ds^(2)=dr^(2)+r^(2)d theta ^(2) ; g^(22)=r^(2)"),
        (Yes, "ds^(2)=dr^(2)+r^(2)d theta ^(2) ; g^(ik)g_(kj)= @cdiff(ij)"),
        (Yes, "ds^(2)=dr^(2)+r^(2)d theta ^(2) ; g^(ik)g_(kj)= @cdiff(ij)"),
        (No, "ds^(2)=dr^(2)+r^(2)d theta ^(2) ; g^(ik)g_(kj)=2 @cdiff(ij)"),
        (Yes, "ds^(2)=dr^(2)+r^(2)d theta ^(2) ; @sum(k,1,2) g^(ik)g_(kj)= @cdiff(ij)"),
        (Yes, "ds^(2)=dr^(2)+r^(2)d theta ^(2) ; g^(ij)g_(ij)=2"),
        (No, "ds^(2)=dr^(2)+r^(2)d theta ^(2) ; g^(ij)g_(ij)=1"),
        (Yes, "ds^(2)=dr^(2)+r^(2)d theta ^(2) ; {Gamma}_(ij)^(i)= @diff(j) ln sqrt(abs(g))"),
        (No, "ds^(2)=dr^(2)+r^(2)d theta ^(2) ; {Gamma}_(ij)^(i)= @diff(j) ln abs(g)"),
        (Yes, "ds^(2)=dr^(2)+r^(2)d theta ^(2) ; @diff(k) g_(ij)= {Gamma}_(ikj)+ {Gamma}_(jki)"),
        (No, "ds^(2)=dr^(2)+r^(2)d theta ^(2) ; @diff(k) g_(ij)= {Gamma}_(ikj)- {Gamma}_(jki)"),
        (Yes, "ds^(2)=dr^(2)+r^(2)d theta ^(2) ; {Gamma}_(ij)^(k)=((1)/(2))g^(kl)(((∂g_(jl))/(∂x^(i)))+((∂g_(il))/(∂x^(j)))-((∂g_(ij))/(∂x^(l))))"),
        (No, "ds^(2)=dr^(2)+r^(2)d theta ^(2) ; {Gamma}_(ij)^(k)=((1)/(2))g^(kl)(((∂g_(jl))/(∂x^(i)))+((∂g_(il))/(∂x^(j)))+((∂g_(ij))/(∂x^(l))))"),
    ]);
}

/// 曲率
#[test]
fn curvatures() {
    check(&[
        (Yes, "g=((dx^(2)+dy^(2))/(y^(2))) ; R=g^(ij)R_(ij)"),
        (No, "g=((dx^(2)+dy^(2))/(y^(2))) ; R=2g^(ij)R_(ij)"),
        (Yes, "g=((dx^(2)+dy^(2))/(y^(2))) ; R=-2"),
        (No, "g=((dx^(2)+dy^(2))/(y^(2))) ; R=2"),
        (Yes, "g=((dx^(2)+dy^(2))/(y^(2))) ; K=-1"),
        (No, "g=((dx^(2)+dy^(2))/(y^(2))) ; K=1"),
        (Yes, "g=((dx^(2)+dy^(2))/(y^(2))) ; K+1=0"),
        (Yes, "g=((dx^(2)+dy^(2))/(y^(2))) ; R=2K"),
        (No, "g=((dx^(2)+dy^(2))/(y^(2))) ; R=K"),
        (Yes, "g=((dx^(2)+dy^(2))/(y^(2))) ; K=((R_1212)/(@det g))"),
        (Yes, "g=((dx^(2)+dy^(2))/(y^(2))) ; K=((R_1212)/(g_11g_22-g_12^(2)))"),
        (No, "g=((dx^(2)+dy^(2))/(y^(2))) ; K=((R_1221)/(@det g))"),
        (Yes, "g=((dx^(2)+dy^(2))/(y^(2))) ; {Ric} =-g"),
        (No, "g=((dx^(2)+dy^(2))/(y^(2))) ; {Ric} =g"),
        (Yes, "g=((dx^(2)+dy^(2))/(y^(2))) ; {Ric}_(ij)=-g_(ij)"),
        (Yes, "g=((dx^(2)+dy^(2))/(y^(2))) ; R_(ij)-((1)/(2))Rg_(ij)=0"),
        (No, "g=((dx^(2)+dy^(2))/(y^(2))) ; R_(ij)-Rg_(ij)=0"),
        (Yes, "g=((dx^(2)+dy^(2))/(y^(2))) ; R_1212=-((1)/(y^(4)))"),
        (No, "g=((dx^(2)+dy^(2))/(y^(2))) ; R_1212=((1)/(y^(4)))"),
        (Yes, "g=((dx^(2)+dy^(2))/(y^(2))) ; R_(ijkl)+R_(iklj)+R_(iljk)=0"),
        (No, "g=((dx^(2)+dy^(2))/(y^(2))) ; R_(ijkl)+R_(iklj)=0"),
        (Yes, "g=((dx^(2)+dy^(2))/(y^(2))) ; R_(ij)=R^(k)_(ikj)"),
        (No, "g=((dx^(2)+dy^(2))/(y^(2))) ; R_(ij)=R^(k)_(ijk)"),
        (Yes, "g=((dx^(2)+dy^(2))/(y^(2))) ; R_(ij)= @diff(k) {Gamma}_(ij)^(k)- @diff(j) {Gamma}_(ik)^(k)+ {Gamma}_(kl)^(k) {Gamma}_(ij)^(l)- {Gamma}_(jl)^(k) {Gamma}_(ik)^(l)"),
        (No, "ds^(2)=dr^(2)+ sin ^(2)r d theta ^(2) ; R_(ij)= @diff(k) {Gamma}_(ij)^(k)- @diff(j) {Gamma}_(ik)^(k)"),
        (Yes, "$a=2 ; g= ⟦a^(2),0;0,a^(2) sin ^(2) theta⟧ ; K=((1)/(a^(2)))"),
        (No, "$a=2 ; g= ⟦a^(2),0;0,a^(2) sin ^(2) theta⟧ ; K=((2)/(a^(2)))"),
        (Yes, "$a=2 ; g= ⟦a^(2),0;0,a^(2) sin ^(2) theta⟧ ; R=((2)/(a^(2)))"),
        (No, "$a=2 ; g= ⟦a^(2),0;0,a^(2) sin ^(2) theta⟧ ; R=((1)/(a^(2)))"),
        (Yes, "$a=2 ; g= ⟦a^(2),0;0,a^(2) sin ^(2) theta⟧ ; g^(ij)R_(ij)=((2)/(a^(2)))"),
        (Yes, "ds^(2)=dr^(2)+r^(2)d theta ^(2)+dz^(2) ; R^(i)_(jkl)=0"),
        (Yes, "ds^(2)=dr^(2)+r^(2)d theta ^(2) ; K=0"),
        (Yes, "ds^(2)=dr^(2)+dz^(2)+ sinh ^(2)r d theta ^(2) ; R=-2"),
        (No, "ds^(2)=dr^(2)+dz^(2)+ sinh ^(2)r d theta ^(2) ; R=0"),
        (Yes, "g(r, theta )= ⟦1,0;0,sinh ^(2)r⟧ ; K=-1"),
    ]);
}

/// 引き戻し
#[test]
fn metrics_from_surfaces() {
    check(&[
        (Yes, "$a=2 ; S(u,v)=(a cos u sin v,a sin u sin v,a cos v) ; g=S^(∗)(dx^(2)+dy^(2)+dz^(2)) ; K=((1)/(a^(2)))"),
        (Yes, "$a=2 ; S(u,v)=(a cos u sin v,a sin u sin v,a cos v) ; J= ⟦@diff(u) S,@diff(v) S⟧ ; g=J^(T)J ; K=((1)/(a^(2)))"),
        (No, "$a=2 ; S(u,v)=(a cos u sin v,a sin u sin v,a cos v) ; J= ⟦@diff(u) S,@diff(v) S⟧ ; g=J^(T)J ; K=((2)/(a^(2)))"),
        (Yes, "$a=2 ; S(u,v)=(a cos u sin v,a sin u sin v,a cos v) ; g(u,v)=DS(u,v)^(T)DS(u,v) ; K=((1)/(a^(2)))"),
        (Yes, "$a=2 ; S(u,v)=(a cos u sin v,a sin u sin v,a cos v) ; g=(DS)^(T)DS ; g_11=a^(2) sin ^(2)v"),
        (No, "$a=2 ; S(u,v)=(a cos u sin v,a sin u sin v,a cos v) ; g=(DS)^(T)DS ; g_11=a^(2)"),
        (Yes, "$b=3 ; S(u,v)=((b+ cos v) cos u,(b+ cos v) sin u, sin v) ; g_(ij)= @diff(i) S* @diff(j) S ; K=((cos v)/(b+ cos v))"),
        (No, "$b=3 ; S(u,v)=((b+ cos v) cos u,(b+ cos v) sin u, sin v) ; g_(ij)= @diff(i) S* @diff(j) S ; K=((sin v)/(b+ cos v))"),
        (Yes, "$b=3 ; $c=1 ; S(u,v)=((b+c cos v) cos u,(b+c cos v) sin u,c sin v) ; g_(ij)= @dot(@diff(i) S,@diff(j) S) ; K=((cos v)/(c(b+c cos v)))"),
        (Yes, "S(u,v)=( cos u, sin u,v) ; g= ⟦S_(u)*S_(u),S_(u)*S_(v);S_(v)*S_(u),S_(v)*S_(v)⟧ ; K=0"),
        (Yes, "S(u,v)=(v cos u,v sin u,2v) ; g_(ij)=((∂S)/(∂u^(i)))*((∂S)/(∂u^(j))) ; K=0"),
        (No, "S(u,v)=(v cos u,v sin u,v^(2)) ; g_(ij)=((∂S)/(∂u^(i)))*((∂S)/(∂u^(j))) ; K=0"),
        (Yes, "S(u,v)=(u,v,uv) ; E=S_(u)*S_(u) ; F=S_(u)*S_(v) ; G=S_(v)*S_(v) ; g=E du^(2)+2F du dv+G dv^(2) ; K=-((1)/((1+u^(2)+v^(2))^(2)))"),
        (No, "S(u,v)=(u,v,uv) ; E=S_(u)*S_(u) ; F=S_(u)*S_(v) ; G=S_(v)*S_(v) ; g=E du^(2)+2F du dv+G dv^(2) ; K=((1)/((1+u^(2)+v^(2))^(2)))"),
    ]);
}

/// シュワルツシルト
#[test]
fn schwarzschild() {
    check(&[
        (Yes, "$M=1 ; ds^(2)=-(1-((2M)/(r)))dt^(2)+((dr^(2))/(1-((2M)/(r))))+r^(2)d theta ^(2)+r^(2) sin ^(2) theta d phi ^(2) ; {Ric} =0"),
        (Yes, "$M=1 ; ds^(2)=-(1-((2M)/(r)))dt^(2)+((dr^(2))/(1-((2M)/(r))))+r^(2)d theta ^(2)+r^(2) sin ^(2) theta d phi ^(2) ; R_(mu nu)=0"),
        (No, "$M=1 ; ds^(2)=-(1-((2M)/(r)))dt^(2)+((dr^(2))/(1-((2M)/(r))))+r^(2)d theta ^(2)+r^(2) sin ^(2) theta d phi ^(2) ; R^(mu)_(nu rho sigma)=0"),
        (Yes, "$M=1 ; ds^(2)=-(1-((2M)/(r)))dt^(2)+((dr^(2))/(1-((2M)/(r))))+r^(2)d theta ^(2)+r^(2) sin ^(2) theta d phi ^(2) ; R_(mu nu rho sigma)R^(mu nu rho sigma)=((48M^(2))/(r^(6)))"),
        (No, "$M=1 ; ds^(2)=-(1-((2M)/(r)))dt^(2)+((dr^(2))/(1-((2M)/(r))))+r^(2)d theta ^(2)+r^(2) sin ^(2) theta d phi ^(2) ; R_(mu nu rho sigma)R^(mu nu rho sigma)=((12M^(2))/(r^(6)))"),
        (No, "$M=1 ; ds^(2)=-(1-((M)/(r^(2))))dt^(2)+((dr^(2))/(1-((M)/(r^(2)))))+r^(2)d theta ^(2)+r^(2) sin ^(2) theta d phi ^(2) ; {Ric} =0"),
    ]);
}

/// 共変微分
#[test]
fn covariant_derivatives() {
    check(&[
        (Yes, "ds^(2)=dr^(2)+r^(2)d theta ^(2) ; V(r, theta )=(r, theta ) ; @bdiff(1) V^(2)=((theta)/(r))"),
        (No, "ds^(2)=dr^(2)+r^(2)d theta ^(2) ; V(r, theta )=(r, theta ) ; @bdiff(1) V^(2)=0"),
        (Yes, "ds^(2)=dr^(2)+r^(2)d theta ^(2) ; w=r dr+ theta d theta ; @bdiff(1) w_2=-((theta)/(r))"),
        (No, "ds^(2)=dr^(2)+r^(2)d theta ^(2) ; w=r dr+ theta d theta ; @bdiff(1) w_2=((theta)/(r))"),
        (Yes, "ds^(2)=dr^(2)+r^(2)d theta ^(2) ; w=r dr+ theta d theta ; @bdiff(i) w_(j)= @diff(i) w_(j)- {Gamma}_(ij)^(k)w_(k)"),
        (No, "ds^(2)=dr^(2)+r^(2)d theta ^(2) ; w=r dr+ theta d theta ; @bdiff(i) w_(j)= @diff(i) w_(j)+ {Gamma}_(ij)^(k)w_(k)"),
        (Yes, "ds^(2)=dr^(2)+r^(2)d theta ^(2) ; w(r, theta )=(r, theta ) ; @bdiff(i) w_(j)= @diff(i) w_(j)- {Gamma}_(ij)^(k)w_(k)"),
        (Yes, "ds^(2)=dr^(2)+r^(2)d theta ^(2) ; w(r, theta )=(r, theta ) ; @bdiff(1) w_2=r theta"),
        (No, "ds^(2)=dr^(2)+r^(2)d theta ^(2) ; w(r, theta )=(r, theta ) ; @bdiff(1) w_2=-((theta)/(r))"),
        (Yes, "ds^(2)=dr^(2)+r^(2)d theta ^(2) ; V=(1,2) ; g_(ij)V^(i)V^(j)=1+4r^(2)"),
        (No, "ds^(2)=dr^(2)+r^(2)d theta ^(2) ; V=(1,2) ; g_(ij)V^(i)V^(j)=5"),
        (Yes, "ds^(2)=dr^(2)+r^(2)d theta ^(2) ; V(r, theta )=(r, theta ) ; V_(i)V^(i)=r^(2)+r^(2) theta ^(2)"),
        (No, "ds^(2)=dr^(2)+r^(2)d theta ^(2) ; V(r, theta )=(r, theta ) ; V_(i)V^(i)=r^(2)+ theta ^(2)"),
        (Yes, "ds^(2)=dr^(2)+r^(2)d theta ^(2) ; V(r, theta )=(r^(2), theta ) ; @bdiff(i) V^(i)=((1)/(sqrt(abs(g)))) @diff(i) ( sqrt(abs(g))V^(i))"),
        (No, "ds^(2)=dr^(2)+r^(2)d theta ^(2) ; V(r, theta )=(r^(2), theta ) ; @bdiff(i) V^(i)= @diff(i) V^(i)"),
        (Yes, "ds^(2)=dr^(2)+r^(2)d theta ^(2) ; f(r, theta )=r^(3) cos theta ; g^(ij) @bdiff(i) @bdiff(j) f=8r cos theta"),
        (No, "ds^(2)=dr^(2)+r^(2)d theta ^(2) ; f(r, theta )=r^(3) cos theta ; g^(ij) @bdiff(i) @bdiff(j) f=6r cos theta"),
        (Yes, "ds^(2)=dr^(2)+r^(2)d theta ^(2) ; f(r, theta )=r^(3) cos theta ; @bdiff(i) @bdiff(j) f= @diff(i) @diff(j) f- {Gamma}_(ij)^(k) @diff(k) f"),
        (No, "ds^(2)=dr^(2)+r^(2)d theta ^(2) ; f(r, theta )=r^(3) cos theta ; @bdiff(i) @bdiff(j) f= @diff(i) @diff(j) f"),
        (Yes, "g=((dx^(2)+dy^(2))/(y^(2))) ; V(x,y)=(xy,x) ; [ @bdiff(i) , @bdiff(j) ]V^(k)=R^(k)_(lij)V^(l)"),
        (No, "g=((dx^(2)+dy^(2))/(y^(2))) ; V(x,y)=(xy,x) ; [ @bdiff(i) , @bdiff(j) ]V^(k)=0"),
        (Yes, "g=((dx^(2)+dy^(2))/(y^(2))) ; V(x,y)=(xy,x) ; @bdiff(i) @bdiff(j) V^(k)- @bdiff(j) @bdiff(i) V^(k)=R^(k)_(lij)V^(l)"),
        (Yes, "g=((dx^(2)+dy^(2))/(y^(2))) ; @bdiff(k) g_(ij)=0"),
        (No, "g=((dx^(2)+dy^(2))/(y^(2))) ; @diff(k) g_(ij)=0"),
        (Yes, "g=((dx^(2)+dy^(2))/(y^(2))) ; X(x,y)=(1,0) ; @bdiff(i) X_(j)+ @bdiff(j) X_(i)=0"),
        (No, "g=((dx^(2)+dy^(2))/(y^(2))) ; X(x,y)=(0,1) ; @bdiff(i) X_(j)+ @bdiff(j) X_(i)=0"),
        (Yes, "g=((dx^(2)+dy^(2))/(y^(2))) ; X(x,y)=(x,y) ; Y(x,y)=(1,y) ; {Ric} (X,Y)=-g(X,Y)"),
        (No, "g=((dx^(2)+dy^(2))/(y^(2))) ; X(x,y)=(x,y) ; Y(x,y)=(1,y) ; {Ric} (X,Y)=g(X,Y)"),
        (Yes, "ds^(2)=dr^(2)+r^(2)d theta ^(2) ; T(r, theta )= ⟦1,0;0,r^(2)⟧ ; @bdiff(k) T_(ij)=0"),
        (No, "ds^(2)=dr^(2)+r^(2)d theta ^(2) ; T(r, theta )= ⟦1,0;0,1⟧ ; @bdiff(k) T_(ij)=0"),
        (Yes, "ds^(2)=-dt^(2)+dx^(2)+dy^(2)+dz^(2) ; F=x dt∧dx ; F_(mu nu)F^(mu nu)=-2x^(2)"),
        (No, "ds^(2)=-dt^(2)+dx^(2)+dy^(2)+dz^(2) ; F=x dt∧dx ; F_(mu nu)F^(mu nu)=2x^(2)"),
    ]);
}

/// 測地線
#[test]
fn geodesics() {
    check(&[
        (Yes, "ds^(2)=dr^(2)+r^(2)d theta ^(2) ; c(t)=( sqrt(1+t^(2)), arctan t) ; c''^(k)+ {Gamma}_(ij)^(k)c'^(i)c'^(j)=0"),
        (No, "ds^(2)=dr^(2)+r^(2)d theta ^(2) ; c(t)=(1,t) ; c''^(k)+ {Gamma}_(ij)^(k)c'^(i)c'^(j)=0"),
        (Yes, "ds^(2)=dr^(2)+r^(2)d theta ^(2) ; c(t)=( sqrt(1+t^(2)), arctan t) ; ((d^(2)c^(k))/(dt^(2)))+ {Gamma}_(ij)^(k)((dc^(i))/(dt))((dc^(j))/(dt))=0"),
        (Yes, "g=((dx^(2)+dy^(2))/(y^(2))) ; {gamma} (t)=(0,e^(t)) ; {gamma}''^(k)+ {Gamma}_(ij)^(k)( {gamma} (t)) {gamma}'^(i) {gamma}'^(j)=0"),
        (No, "g=((dx^(2)+dy^(2))/(y^(2))) ; {gamma} (t)=(0,1+t) ; {gamma}''^(k)+ {Gamma}_(ij)^(k)( {gamma} (t)) {gamma}'^(i) {gamma}'^(j)=0"),
        (Yes, "g=((dx^(2)+dy^(2))/(y^(2))) ; {gamma} (t)=( tanh t,((1)/(cosh t))) ; g_(ij) {gamma}'^(i) {gamma}'^(j)=1"),
        (No, "g=((dx^(2)+dy^(2))/(y^(2))) ; {gamma} (t)=(t,1) ; g_(ij) {gamma}'^(i) {gamma}'^(j)=2"),
    ]);
}

/// 座標の変換
#[test]
fn changes_of_coordinates() {
    check(&[
        (Yes, "g=dx^(2)+dy^(2) ; F(r, theta )=(r cos theta ,r sin theta ) ; {tilde_g}_(ij)=((∂x^(a))/(∂ {tilde_x} ^(i)))((∂x^(b))/(∂ {tilde_x} ^(j)))g_(ab)"),
        (No, "g=dx^(2)+dy^(2) ; F(r, theta )=(r cos theta ,r sin theta ) ; {tilde_g}_(ij)=g_(ij)"),
        (Yes, "g=dx^(2)+dy^(2) ; F(r, theta )=(r cos theta ,r sin theta ) ; {tilde_g}_22=r^(2)"),
        (No, "g=dx^(2)+dy^(2) ; F(r, theta )=(r cos theta ,r sin theta ) ; {tilde_Gamma}_(ij)^(k)=((∂ {tilde_x} ^(k))/(∂x^(a)))((∂x^(b))/(∂ {tilde_x} ^(i)))((∂x^(c))/(∂ {tilde_x} ^(j))) {Gamma}_(bc)^(a)"),
        (Yes, "g=dx^(2)+dy^(2) ; F(r, theta )=(r cos theta ,r sin theta ) ; {tilde_Gamma}_(ij)^(k)=((∂ {tilde_x} ^(k))/(∂x^(a)))((∂x^(b))/(∂ {tilde_x} ^(i)))((∂x^(c))/(∂ {tilde_x} ^(j))) {Gamma}_(bc)^(a)+((∂ {tilde_x} ^(k))/(∂x^(a)))((∂^(2)x^(a))/(∂ {tilde_x} ^(i)∂ {tilde_x} ^(j)))"),
        (Yes, "g=((dx^(2)+dy^(2))/(y^(2))) ; F(u,v)=(u,e^(v)) ; {tilde_Gamma}_(ij)^(k)=((∂ {tilde_x} ^(k))/(∂x^(a)))((∂x^(b))/(∂ {tilde_x} ^(i)))((∂x^(c))/(∂ {tilde_x} ^(j))) {Gamma}_(bc)^(a)+((∂ {tilde_x} ^(k))/(∂x^(a)))((∂^(2)x^(a))/(∂ {tilde_x} ^(i)∂ {tilde_x} ^(j)))"),
        (No, "g=((dx^(2)+dy^(2))/(y^(2))) ; F(u,v)=(u,e^(v)) ; {tilde_Gamma}_(ij)^(k)=((∂ {tilde_x} ^(k))/(∂x^(a)))((∂x^(b))/(∂ {tilde_x} ^(i)))((∂x^(c))/(∂ {tilde_x} ^(j))) {Gamma}_(bc)^(a)"),
        (Yes, "g=((dx^(2)+dy^(2))/(y^(2))) ; F(u,v)=(u,e^(v)) ; {tilde_R} ^(k)_(lij)=((∂ {tilde_x} ^(k))/(∂x^(a)))((∂x^(b))/(∂ {tilde_x} ^(l)))((∂x^(c))/(∂ {tilde_x} ^(i)))((∂x^(d))/(∂ {tilde_x} ^(j)))R^(a)_(bcd)"),
        (Yes, "g=dx^(2)+dy^(2) ; F(r, theta )=(r cos theta ,r sin theta ) ; V(x,y)=(-y,x) ; {tilde_V} ^(k)=((∂ {tilde_x} ^(k))/(∂x^(a)))V^(a)"),
        (Yes, "g=dx^(2)+dy^(2) ; F(r, theta )=(r cos theta ,r sin theta ) ; V(x,y)=(-y,x) ; {tilde_g}_(ij) {tilde_V} ^(i) {tilde_V} ^(j)=g_(ij)V^(i)V^(j)"),
        (No, "g=dx^(2)+dy^(2) ; F(r, theta )=(r cos theta ,r sin theta ) ; V(x,y)=(-y,x) ; g_(ij) {tilde_V} ^(i) {tilde_V} ^(j)=g_(ij)V^(i)V^(j)"),
    ]);
}

/// ほかの例: 次元・座標の名前・関数の入った計量・公式
#[test]
fn other_dimensions_and_identities() {
    check(&[
        (Yes, "g=((dx^(2)+dy^(2))/(y^(2))) ; X(x,y)=(x,y) ; Y(x,y)=(1,y) ; g(X,Y)=((x+y^(2))/(y^(2)))"),
        (No, "g=((dx^(2)+dy^(2))/(y^(2))) ; X(x,y)=(x,y) ; Y(x,y)=(1,y) ; g(X,Y)=x+y^(2)"),
        (Yes, "g=((dx^(2)+dy^(2))/(y^(2))) ; R_(xyxy)=-((1)/(y^(4)))"),
        (Yes, "g=((dx^(2)+dy^(2))/(y^(2))) ; g_12=0"),
        (No, "g=((dx^(2)+dy^(2))/(y^(2))) ; g_11=0"),
        (Yes, "ds^(2)=((dx^(2)+dy^(2)+dz^(2))/(z^(2))) ; R=-6"),
        (No, "ds^(2)=((dx^(2)+dy^(2)+dz^(2))/(z^(2))) ; R=-2"),
        (Yes, "ds^(2)=((dx^(2)+dy^(2)+dz^(2))/(z^(2))) ; {Ric} =-2g"),
        (No, "ds^(2)=((dx^(2)+dy^(2)+dz^(2))/(z^(2))) ; {Ric} =-g"),
        (Yes, "ds^(2)=dr^(2)+ sin ^(2)r d theta ^(2)+ sin ^(2)r sin ^(2) theta d phi ^(2) ; R_(ij)=2g_(ij)"),
        (No, "ds^(2)=dr^(2)+ sin ^(2)r d theta ^(2)+ sin ^(2)r sin ^(2) theta d phi ^(2) ; R_(ij)=g_(ij)"),
        (Yes, "ds^(2)=dr^(2)+ sin ^(2)r d theta ^(2)+ sin ^(2)r sin ^(2) theta d phi ^(2) ; g^(ij)R_(ij)=6"),
        (Yes, "S(u,v)=(u,v,u^(2)+v^(2)) ; g_(ij)= @diff(i) S* @diff(j) S ; K=((4)/((1+4u^(2)+4v^(2))^(2)))"),
        (No, "S(u,v)=(u,v,u^(2)+v^(2)) ; g_(ij)= @diff(i) S* @diff(j) S ; K=((4)/(1+4u^(2)+4v^(2)))"),
        (Yes, "S(u,v)=( cosh v cos u, cosh v sin u,v) ; g=(DS)^(T)DS ; K=-((1)/(cosh ^(4)v))"),
        (No, "S(u,v)=( cosh v cos u, cosh v sin u,v) ; g=(DS)^(T)DS ; K=-((1)/(cosh ^(2)v))"),
        (Yes, "S(u,v)=( sinh v cos u, sinh v sin u,u) ; g=(DS)^(T)DS ; K=-((1)/(cosh ^(4)v))"),
        (Yes, "ds^(2)=du^(2)+e^(2u)dv^(2) ; K=-1"),
        (No, "ds^(2)=du^(2)+e^(2u)dv^(2) ; K=0"),
        (Yes, "f(r)=r^(3)+1 ; ds^(2)=dr^(2)+f(r)^(2)d theta ^(2) ; K=-((f''(r))/(f(r)))"),
        (No, "f(r)=r^(3)+1 ; ds^(2)=dr^(2)+f(r)^(2)d theta ^(2) ; K=((f''(r))/(f(r)))"),
        (Yes, "ds^(2)=du^(2)+e^(2u)dv^(2) ; R_(ij)=Kg_(ij)"),
        (No, "ds^(2)=du^(2)+u^(4)dv^(2) ; R_(ij)=2Kg_(ij)"),
        (Yes, "$R=3 ; $c=1 ; S(u,v)=((R+c cos v) cos u,(R+c cos v) sin u,c sin v) ; g_(ij)= @diff(i) S* @diff(j) S ; K=((cos v)/(c(R+c cos v)))"),
        (No, "$R=3 ; $c=1 ; S(u,v)=((R+c cos v) cos u,(R+c cos v) sin u,c sin v) ; g_(ij)= @diff(i) S* @diff(j) S ; K=((cos v)/(R+ cos v))+1"),
        (Yes, "g=((dx^(2)+dy^(2))/(y^(2))) ; @bdiff(k) R_(ij)=0"),
        (No, "ds^(2)=du^(2)+u^(4)dv^(2) ; @bdiff(k) R_(ij)=0"),
        (Yes, "ds^(2)=du^(2)+u^(4)dv^(2) ; @bdiff(i) (R^(ij)-((1)/(2))Rg^(ij))=0"),
        (Yes, "ds^(2)=du^(2)+u^(4)dv^(2)+dw^(2) ; @bdiff(i) (R^(ij)-((1)/(2))Rg^(ij))=0"),
        (No, "ds^(2)=du^(2)+u^(4)dv^(2) ; @bdiff(i) R^(ij)=0"),
        (Yes, "ds^(2)=-x^(2)dt^(2)+dx^(2) ; R^(i)_(jkl)=0"),
        (No, "ds^(2)=-x^(2)dt^(2)+dx^(2) ; {Gamma}_(ij)^(k)=0"),
        (Yes, "ds^(2)=-dt^(2)+dx^(2) ; g^(tt)=-1"),
        (No, "ds^(2)=-dt^(2)+dx^(2) ; g^(tt)=1"),
        (Yes, "ds^(2)=dr^(2)+r^(2)d theta ^(2) ; {Gamma}_(theta theta)^(r)(3,1)=-3"),
        (No, "ds^(2)=dr^(2)+r^(2)d theta ^(2) ; {Gamma}_(theta theta)^(r)(3,1)=3"),
        (Yes, "ds^(2)=dr^(2)+r^(2)d theta ^(2) ; f(r, theta )=r^(3) cos theta ; @lap f=8r cos theta"),
        (No, "ds^(2)=dr^(2)+r^(2)d theta ^(2) ; f(r, theta )=r^(3) cos theta ; @lap f=6r cos theta"),
        (Yes, "F(r, theta )=(r cos theta ,r sin theta ) ; J=DF ; J^(T)J= ⟦1,0;0,r^(2)⟧"),
        (No, "F(r, theta )=(r cos theta ,r sin theta ) ; J=DF ; J^(T)J= ⟦1,0;0,r⟧"),
        (Yes, "g=dx^(2)+dy^(2) ; F(r, theta )=(r cos theta ,r sin theta ) ; {tilde_g} =dr^(2)+r^(2)d theta ^(2) ; {tilde_g}_(ij)=((∂x^(a))/(∂ {tilde_x} ^(i)))((∂x^(b))/(∂ {tilde_x} ^(j)))g_(ab)"),
        (No, "g=dx^(2)+dy^(2) ; F(r, theta )=(r cos theta ,r sin theta ) ; {tilde_g} =dr^(2)+r^(3)d theta ^(2) ; {tilde_g}_(ij)=((∂x^(a))/(∂ {tilde_x} ^(i)))((∂x^(b))/(∂ {tilde_x} ^(j)))g_(ab)"),
        (Yes, "g=dx^(2)+dy^(2) ; F(r, theta )=(r cos theta ,r sin theta ) ; ((∂x^(a))/(∂ {tilde_x} ^(i)))((∂ {tilde_x} ^(i))/(∂x^(b)))= @cdiff(ab)"),
        (Yes, "ds^(2)=dr^(2)+r^(2)d theta ^(2) ; V(r, theta )=(r, theta ) ; @bdiff(i) V^(j)=((∂V^(j))/(∂x^(i)))+ {Gamma}_(ik)^(j)V^(k)"),
        (No, "ds^(2)=dr^(2)+r^(2)d theta ^(2) ; V(r, theta )=(r, theta ) ; @bdiff(i) V^(j)=((∂V^(j))/(∂x^(i)))"),
        (Yes, "ds^(2)=dr^(2)+r^(2)d theta ^(2) ; v(r, theta )=(r, theta ) ; @forall(i∈⦃1,2⦄) @forall(j∈⦃1,2⦄) @bdiff(i) v^(j)= @diff(i) v^(j)+ @sum(k,1,2) {Gamma}_(ik)^(j)v^(k)"),
        (No, "ds^(2)=dr^(2)+r^(2)d theta ^(2) ; v(r, theta )=(r, theta ) ; @forall(i∈⦃1,2⦄) @forall(j∈⦃1,2⦄) @bdiff(i) v^(j)= @diff(i) v^(j)- @sum(k,1,2) {Gamma}_(ik)^(j)v^(k)"),
        (Yes, "ds^(2)=dr^(2)+r^(2)d theta ^(2) ; @bdiff(theta) @diff(theta) =-r @diff(r)"),
        (No, "ds^(2)=dr^(2)+r^(2)d theta ^(2) ; @bdiff(theta) @diff(theta) =0"),
        (Yes, "ds^(2)=dr^(2)+r^(2)d theta ^(2) ; @bdiff(i) @diff(j) = {Gamma}_(ij)^(k) @diff(k)"),
        (No, "ds^(2)=dr^(2)+r^(2)d theta ^(2) ; @bdiff(i) @diff(j) =0"),
    ]);
}

/// 物理の計量・斜めの計量・大きい次元
#[test]
fn metrics_from_physics() {
    check(&[
        (Yes, "a(t)=t^(2) ; ds^(2)=-dt^(2)+a(t)^(2)(dx^(2)+dy^(2)+dz^(2)) ; R=((36)/(t^(2)))"),
        (No, "a(t)=t^(2) ; ds^(2)=-dt^(2)+a(t)^(2)(dx^(2)+dy^(2)+dz^(2)) ; R=((12)/(t^(2)))"),
        (Yes, "a(t)=t^(2) ; ds^(2)=-dt^(2)+a(t)^(2)(dx^(2)+dy^(2)+dz^(2)) ; R=6(((a''(t))/(a(t)))+(((a'(t))/(a(t))))^(2))"),
        (Yes, "$H=1 ; ds^(2)=-dt^(2)+e^(2Ht)(dx^(2)+dy^(2)+dz^(2)) ; R_(mu nu)=3H^(2)g_(mu nu)"),
        (No, "$H=1 ; ds^(2)=-dt^(2)+e^(2Ht)(dx^(2)+dy^(2)+dz^(2)) ; R_(mu nu)=H^(2)g_(mu nu)"),
        (Yes, "ds^(2)=(1+u^(2))du^(2)+2uv du dv+(1+v^(2))dv^(2) ; K=((1)/((1+u^(2)+v^(2))^(2)))"),
        (No, "ds^(2)=(1+u^(2))du^(2)+2uv du dv+(1+v^(2))dv^(2) ; K=((1)/(1+u^(2)+v^(2)))"),
        (Yes, "ds^(2)=(1+u^(2))du^(2)+2uv du dv+(1+v^(2))dv^(2) ; {Gamma}_11^(1)=((u)/(1+u^(2)+v^(2)))"),
        (Yes, "ds^(2)=(1+u^(2))du^(2)+2uv du dv+(1+v^(2))dv^(2) ; g^(ik)g_(kj)= @cdiff(ij)"),
        (Yes, "ds^(2)=dx^(2)+dy^(2)+dz^(2)+dw^(2) ; R^(i)_(jkl)=0"),
        (Yes, "$q=2 ; g(x,y)= ⟦e^(qx),0;0,e^(qx)⟧ ; K=0"),
        (Yes, "$q=2 ; g(x,y)= ⟦e^(qx),0;0,e^(qy^(2))⟧ ; K=0"),
        (No, "$q=2 ; g(x,y)= ⟦e^(qy),0;0,e^(qx)⟧ ; K=0"),
        (Yes, "ds^(2)=((4(dx^(2)+dy^(2)))/((1+x^(2)+y^(2))^(2))) ; K=1"),
        (No, "ds^(2)=((4(dx^(2)+dy^(2)))/((1+x^(2)+y^(2))^(2))) ; K=-1"),
        (Yes, "ds^(2)=((4(dx^(2)+dy^(2)))/((1-x^(2)-y^(2))^(2))) ; K=-1"),
        (Yes, "ds^(2)=((4(dx^(2)+dy^(2)))/((1-x^(2)-y^(2))^(2))) ; R_(ij)=-g_(ij)"),
        (No, "ds^(2)=((4(dx^(2)+dy^(2)))/((1-x^(2)-y^(2))^(2))) ; {Gamma}_(ij)^(k)= {Gamma}_(kj)^(i)"),
        (Yes, "ds^(2)=dr^(2)+r^(2)d theta ^(2) ; X(r, theta )=( cos theta ,-((sin theta)/(r))) ; @bdiff(i) X^(j)=0"),
        (No, "ds^(2)=dr^(2)+r^(2)d theta ^(2) ; X(r, theta )=( cos theta ,((sin theta)/(r))) ; @bdiff(i) X^(j)=0"),
        (Yes, "ds^(2)=dr^(2)+r^(2)d theta ^(2) ; X(r, theta )=(r, theta ) ; Y(r, theta )=( theta ,r) ; @bdiff(X) Y- @bdiff(Y) X=[X,Y]"),
        (No, "ds^(2)=dr^(2)+r^(2)d theta ^(2) ; X(r, theta )=(r, theta ) ; Y(r, theta )=( theta ,1) ; @bdiff(X) Y= @bdiff(Y) X"),
        (Yes, "ds^(2)=dr^(2)+r^(2)d theta ^(2) ; X(r, theta )=(r, theta ) ; Y(r, theta )=( theta ,r) ; X^(i) @bdiff(i) Y^(j)-Y^(i) @bdiff(i) X^(j)=X^(i) @diff(i) Y^(j)-Y^(i) @diff(i) X^(j)"),
        (Yes, "ds^(2)=dr^(2)+r^(2)d theta ^(2) ; u=(1,2) ; v=(3,4) ; u_(i)v^(i)=3+8r^(2)"),
        (No, "ds^(2)=dr^(2)+r^(2)d theta ^(2) ; u=(1,2) ; v=(3,4) ; u_(i)v^(i)=11"),
    ]);
}

/// アインシュタイン・キリング・縮約の公式・曲面どうしの比べ
#[test]
fn einstein_and_killing() {
    check(&[
        (Yes, "ds^(2)=d theta ^(2)+ sin ^(2) theta d phi ^(2) ; R_(ij)-((1)/(2))Rg_(ij)=0"),
        (No, "ds^(2)=d theta ^(2)+ sin ^(2) theta d phi ^(2) ; R_(ij)-Rg_(ij)=0"),
        (Yes, "ds^(2)=dr^(2)+ sin ^(2)r d theta ^(2)+ sin ^(2)r sin ^(2) theta d phi ^(2) ; R_(ij)-((1)/(2))Rg_(ij)=-g_(ij)"),
        (No, "ds^(2)=dr^(2)+ sin ^(2)r d theta ^(2)+ sin ^(2)r sin ^(2) theta d phi ^(2) ; R_(ij)-((1)/(2))Rg_(ij)=0"),
        (Yes, "ds^(2)=dr^(2)+r^(4)d theta ^(2) ; @bdiff(m) R_(ijkl)+ @bdiff(k) R_(ijlm)+ @bdiff(l) R_(ijmk)=0"),
        (Yes, "ds^(2)=dr^(2)+r^(2)d theta ^(2)+r^(2)dz^(2) ; @bdiff(m) R_(ijkl)+ @bdiff(k) R_(ijlm)+ @bdiff(l) R_(ijmk)=0"),
        (No, "ds^(2)=dr^(2)+r^(2)d theta ^(2)+r^(2)dz^(2) ; @bdiff(m) R_(ijkl)=0"),
        (Yes, "ds^(2)=dr^(2)+r^(2)d theta ^(2)+r^(2)dz^(2) ; g^(ik) @bdiff(k) R_(ij)=((1)/(2)) @diff(j) R"),
        (No, "ds^(2)=dr^(2)+r^(2)d theta ^(2)+r^(2)dz^(2) ; g^(ik) @bdiff(k) R_(ij)= @diff(j) R"),
        (Yes, "ds^(2)=dr^(2)+r^(2)d theta ^(2) ; V=(0,1) ; @bdiff(i) V_(j)+ @bdiff(j) V_(i)=0"),
        (No, "ds^(2)=dr^(2)+r^(2)d theta ^(2) ; V=(1,0) ; @bdiff(i) V_(j)+ @bdiff(j) V_(i)=0"),
        (Yes, "ds^(2)=dr^(2)+r^(2)d theta ^(2) ; V(r, theta )=(r, theta ) ; @bdiff(i) V^(i)=((1)/(sqrt(abs(g)))) @diff(i) ( sqrt(abs(g))V^(i))"),
        (No, "ds^(2)=dr^(2)+r^(2)d theta ^(2) ; V(r, theta )=(r, theta ) ; @bdiff(i) V^(i)= @diff(i) V^(i)"),
        (Yes, "ds^(2)=dr^(2)+r^(2)d theta ^(2) ; {Gamma}_(ij)^(i)= @diff(j) ln sqrt(abs(g))"),
        (No, "ds^(2)=dr^(2)+r^(2)d theta ^(2) ; {Gamma}_(ij)^(i)= @diff(j) ln abs(g)"),
        (Yes, "ds^(2)=d theta ^(2)+ sin ^(2) theta d phi ^(2) ; R_(ijkl)R^(ijkl)=4"),
        (No, "ds^(2)=d theta ^(2)+ sin ^(2) theta d phi ^(2) ; R_(ijkl)R^(ijkl)=2"),
        (Yes, "S(u,v)=( cosh v cos u, cosh v sin u,v) ; g_(ij)= @diff(i) S* @diff(j) S ; K=-((1)/(cosh ^(4)v))"),
        (No, "S(u,v)=( cosh v cos u, cosh v sin u,v) ; g_(ij)= @diff(i) S* @diff(j) S ; K=-((1)/(cosh ^(2)v))"),
        (Yes, "S(u,v)=( sinh v cos u, sinh v sin u,u) ; g_(ij)= @diff(i) S* @diff(j) S ; K=-((1)/(cosh ^(4)v))"),
        (Yes, "$M=1 ; $Q=0.5 ; ds^(2)=-(1-((2M)/(r))+((Q^(2))/(r^(2))))dt^(2)+((dr^(2))/(1-((2M)/(r))+((Q^(2))/(r^(2)))))+r^(2)d theta ^(2)+r^(2) sin ^(2) theta d phi ^(2) ; R=0"),
        (No, "$M=1 ; $Q=0.5 ; ds^(2)=-(1-((2M)/(r))+((Q^(2))/(r^(2))))dt^(2)+((dr^(2))/(1-((2M)/(r))+((Q^(2))/(r^(2)))))+r^(2)d theta ^(2)+r^(2) sin ^(2) theta d phi ^(2) ; R_(mu nu)=0"),
        (Yes, "$L=2 ; ds^(2)=-(1-((r^(2))/(L^(2))))dt^(2)+((dr^(2))/(1-((r^(2))/(L^(2)))))+r^(2)d theta ^(2)+r^(2) sin ^(2) theta d phi ^(2) ; R_(mu nu)=((3)/(L^(2)))g_(mu nu)"),
        (No, "$L=2 ; ds^(2)=-(1-((r^(2))/(L^(2))))dt^(2)+((dr^(2))/(1-((r^(2))/(L^(2)))))+r^(2)d theta ^(2)+r^(2) sin ^(2) theta d phi ^(2) ; R_(mu nu)=((1)/(L^(2)))g_(mu nu)"),
        (Yes, "f(x,y)=x^(2)-y^(3) ; g=e^(2f(x,y))(dx^(2)+dy^(2)) ; K=-e^(-2f(x,y))(f_(xx)(x,y)+f_(yy)(x,y))"),
        (No, "f(x,y)=x^(2)-y^(3) ; g=e^(2f(x,y))(dx^(2)+dy^(2)) ; K=e^(-2f(x,y))(f_(xx)(x,y)+f_(yy)(x,y))"),
        (Yes, "ds^(2)=d theta ^(2)+ sin ^(2) theta d phi ^(2) ; c(t)=(((pi)/(2)),t) ; c''^(k)+ {Gamma}_(ij)^(k)c'^(i)c'^(j)=0"),
        (No, "ds^(2)=d theta ^(2)+ sin ^(2) theta d phi ^(2) ; c(t)=(((pi)/(4)),t) ; c''^(k)+ {Gamma}_(ij)^(k)c'^(i)c'^(j)=0"),
        (Yes, "ds^(2)=-dt^(2)+dx^(2) ; c(t)=(2t,t) ; g_(ij)c'^(i)c'^(j)=-3"),
        (Yes, "ds^(2)=-dt^(2)+dx^(2) ; V=(1,1) ; g_(ij)V^(i)V^(j)=0"),
        (No, "ds^(2)=-dt^(2)+dx^(2) ; V=(1,2) ; g_(ij)V^(i)V^(j)=0"),
    ]);
}

/// 書き方のゆれ・定義のまま・名前と次元を変えた例
#[test]
fn other_spellings() {
    check(&[
        (Yes, "ds^(2)=dr^(2)+r^(2)d theta ^(2) ; G_(ij)=R_(ij)-((1)/(2))Rg_(ij) ; G_(ij)=0"),
        (Yes, "h(x,y)=xy ; ds^(2)=(1+h_(x)^(2))dx^(2)+2h_(x)h_(y)dxdy+(1+h_(y)^(2))dy^(2) ; K=((h_(xx)h_(yy)-h_(xy)^(2))/((1+h_(x)^(2)+h_(y)^(2))^(2)))"),
        (No, "h(x,y)=xy ; ds^(2)=(1+h_(x)^(2))dx^(2)+2h_(x)h_(y)dxdy+(1+h_(y)^(2))dy^(2) ; K=((h_(xx)h_(yy)-h_(xy)^(2))/(1+h_(x)^(2)+h_(y)^(2)))"),
        (Yes, "f(r)= sinh r ; ds^(2)=dr^(2)+f(r)^(2)d theta ^(2) ; K=-((f''(r))/(f(r)))"),
        (No, "f(r)= sinh r ; ds^(2)=dr^(2)+f(r)^(2)d theta ^(2) ; K=((f''(r))/(f(r)))"),
        (Yes, "f(r)= sinh r ; ds^(2)=dr^(2)+f(r)^(2)d theta ^(2) ; {Gamma}_22^(1)=-f(r)f'(r)"),
        (Yes, "ds^(2)=E(u,v)du^(2)+G(u,v)dv^(2) ; E(u,v)=1 ; G(u,v)=u^(2) ; K=0"),
        (Yes, "g= ⟦1,0;0,x^(2)⟧ ; K=0"),
        (Yes, "ds^(2)=dr^(2)+r^(2)d theta ^(2) ; {Gamma} ^(r)_(theta theta)=-r"),
        (Yes, "ds^(2)=dr^(2)+r^(2)d theta ^(2) ; {Gamma}_(theta theta)^(r)=-r"),
        (Yes, "ds^(2)=dr^(2)+r^(2)d theta ^(2) ; ⟦1;22⟧ =-r"),
        (Yes, "ds^(2)=dr^(2)+r^(2)d theta ^(2) ; g_(ij;k)=0"),
        (Yes, "ds^(2)=dr^(2)+r^(2)d theta ^(2) ; V=(0,1) ; V^(i)_(;j)= @diff(j) V^(i)+ {Gamma}_(jk)^(i)V^(k)"),
        (Yes, "ds^(2)=dr^(2)+r^(2)d theta ^(2) ; {Gamma}_(ij)^(k)=((1)/(2))g^(kl)(g_(jl,i)+g_(il,j)-g_(ij,l))"),
        (Yes, "ds^(2)=d theta ^(2)+ sin ^(2) theta d phi ^(2) ; R^(theta)_(phi theta phi)= sin ^(2) theta"),
        (No, "ds^(2)=d theta ^(2)+ sin ^(2) theta d phi ^(2) ; R^(theta)_(phi theta phi)=- sin ^(2) theta"),
        (Yes, "ds^(2)=d theta ^(2)+ sin ^(2) theta d phi ^(2) ; R^(i)_(jkl)= @diff(k) {Gamma}_(lj)^(i)- @diff(l) {Gamma}_(kj)^(i)+ {Gamma}_(km)^(i) {Gamma}_(lj)^(m)- {Gamma}_(lm)^(i) {Gamma}_(kj)^(m)"),
        (Yes, "ds^(2)=d theta ^(2)+ sin ^(2) theta d phi ^(2) ; @bdiff(theta) @diff(phi) = cot theta @diff(phi)"),
        (Yes, "ds^(2)=d theta ^(2)+ sin ^(2) theta d phi ^(2) ; @bdiff(phi) @diff(phi) =- sin theta cos theta @diff(theta)"),
        (No, "ds^(2)=d theta ^(2)+ sin ^(2) theta d phi ^(2) ; @bdiff(phi) @diff(phi) =0"),
        (Yes, "ds^(2)=dr^(2)+r^(2)d theta ^(2) ; f(r, theta )=r^(2) ; @lap f=4"),
        (Yes, "ds^(2)=dr^(2)+r^(2)d theta ^(2) ; f(r, theta )=r^(2) ; @backdiff(i) @bdiff(i) f=4"),
        (No, "ds^(2)=dr^(2)+r^(2)d theta ^(2) ; f(r, theta )=r^(2) ; @backdiff(i) @bdiff(i) f=2"),
        (Yes, "ds^(2)=dr^(2)+r^(2)d theta ^(2) ; f(r, theta )=r^(2) ; ((1)/(sqrt(@det g))) @diff(i) ( sqrt(@det g) g^(ij) @diff(j) f)=4"),
        (Yes, "ds^(2)=dr^(2)+r^(2)d theta ^(2) ; f(r, theta )=r^(2) ; g^(ij) @diff(i) f @diff(j) f=4r^(2)"),
        (Yes, "$a=3 ; $b=2 ; S(u,v)=(a cos u,b sin u,v) ; g_(ij)= @diff(i) S* @diff(j) S ; K=0"),
        (Yes, "ds^(2)=((dx^(2)+dy^(2))/(y^(2))) ; @sum(i,1,2) @sum(j,1,2) g^(ij)R_(ij)=-2"),
        (Yes, "ds^(2)=((dx^(2)+dy^(2))/(y^(2))) ; @forall(i∈⦃1,2⦄) @forall(j∈⦃1,2⦄) @sum(k,1,2) g^(ik)g_(kj)= @cdiff(ij)"),
    ]);
}

const POLAR: &str = "ds^(2)=dr^(2)+r^(2)d theta ^(2)";
const HALF: &str = "g=((dx^(2)+dy^(2))/(y^(2)))";
const HOLE: &str = "$M=1 ; ds^(2)=-(1-((2M)/(r)))dt^(2)+((dr^(2))/(1-((2M)/(r))))+r^(2)d theta ^(2)+r^(2) sin ^(2) theta d phi ^(2)";

/// 番号を決めない行は、0 でない成分を並べる
#[test]
fn lists_of_components() {
    has(&format!("{POLAR} ; {{Gamma}}_(ij)^(k)"), &["8 個の成分", "Γ^r_{θθ} = −r", "Γ^θ_{rθ} = 1/r", "Γ^θ_{θr} = 1/r", "ほかの成分は 0"]);
    has(&format!("{POLAR} ; g^(ij)"), &["4 個の成分", "g^{θθ} = 1/r²"]);
    has(&format!("{POLAR} ; R^(i)_(jkl)"), &["16 個の成分が、すべて 0"]);
    has(&format!("{POLAR} ; V(r, theta )=(r, theta ) ; @bdiff(i) V^(j)"), &["∇_rV^r = 1", "∇_rV^θ = θ/r"]);
    has(&format!("{HALF} ; R_(ij)"), &["R_{xx} = −1/y²", "R_{yy} = −1/y²"]);
    // 右下の式は、番号 2 つなら行列
    let rows = [POLAR, "g^(ij)"];
    assert!(graph_core::exact_eval(rows[1], POLAR, "", &[], "", 0.0).latex().contains("pmatrix"));
}

/// 和を取るのは、上と下に 1 回ずつ出る番号だけ
#[test]
fn only_one_above_and_one_below() {
    let v = format!("{POLAR} ; V(r, theta )=(r, theta )");
    has(&format!("{v} ; V_(i)V_(i)=r^(2)"), &["誤り", "番号 i が下に 2 回"]);
    has(&format!("{v} ; g_(ij)V^(i)V^(i)=r^(2)"), &["誤り", "番号 i が、1 つの項に 3 回"]);
    has(&format!("{v} ; V^(i)V^(i)"), &["誤り", "番号 i が上に 2 回"]);
    // Σ を書けば足す
    has(&format!("{v} ; @sum(i,1,2) V^(i)V^(i)=r^(2)+theta^(2)"), &["成り立つ（真）"]);
}

/// 自分で決めた R・K は、曲率でない
#[test]
fn own_letters_stay() {
    for text in ["$R=3 ; g=dx^(2)+R dy^(2) ; R", "$K=2 ; g=dx^(2)+dy^(2) ; K x", "g=dx^(2)+dy^(2) ; K(x,y)=x+y ; K(1,2)=3"] {
        let k = kind(text);
        assert!(!k.contains("曲率"), "{text}: {k}");
    }
    // 行列・集合を決める行も
    for text in [format!("{POLAR} ; K=⟦1,2;3,4⟧"), format!("{POLAR} ; R=(⦃(x,y)∣x<y⦄)")] {
        let k = kind(&text);
        assert!(!k.contains("曲率") && !k.contains("決められません"), "{text}: {k}");
    }
    // 計量の行の無い一覧では、今までの読み
    assert!(!kind("R=-2").contains("曲率"));
    assert!(kind("{Ric}=-2").contains("パラメータ") || !kind("{Ric}=-2").contains("曲率"));
    // 座標が 3 つなら、ガウス曲率は無い
    has("ds^(2)=dr^(2)+r^(2)d theta ^(2)+dz^(2) ; K", &["誤り", "ガウス曲率"]);
}

/// 写像と計量と関数の 2 乗: f(r)^2 は (f(r))^2
#[test]
fn squares_of_functions_in_a_metric() {
    let k = kind("f(r)=r^(3)+1 ; ds^(2)=dr^(2)+f(r)^(2)d theta ^(2)");
    assert!(k.contains("(r³+1)² dθ²"), "{k}");
    let k = kind("f(x)=x+1 ; ds^(2)=f(x)^(2)dx^(2)+dy^(2)");
    assert!(k.contains("(x+1)² dx²"), "{k}");
}

/// 書いた行列との比べと、det g・√|g|
#[test]
fn tables_and_volumes() {
    check(&[
        (Yes, "g=((dx^(2)+dy^(2))/(y^(2))) ; {Ric}=⟦-((1)/(y^(2))),0;0,-((1)/(y^(2)))⟧"),
        (No, "g=((dx^(2)+dy^(2))/(y^(2))) ; {Ric}=⟦-((1)/(y^(2))),0;0,((1)/(y^(2)))⟧"),
        (Yes, "ds^(2)=dr^(2)+r^(2)d theta ^(2) ; @det g=r^(2)"),
        (No, "ds^(2)=dr^(2)+r^(2)d theta ^(2) ; @det g=r"),
        (Yes, "ds^(2)=dr^(2)+r^(2)d theta ^(2) ; sqrt(@det g)=r"),
        (Yes, "ds^(2)=-dt^(2)+dx^(2) ; @det g=-1"),
        (Yes, "ds^(2)=-dt^(2)+dx^(2) ; sqrt(abs(g))=1"),
        (Yes, "ds^(2)=-dt^(2)+dx^(2) ; sqrt(-@det g)=1"),
    ]);
    has("ds^(2)=-dt^(2)+dx^(2) ; sqrt(@det g)=1", &["誤り", "det g の符号が負"]);
}

/// 曲線を決めていなければ、真偽でなく方程式
#[test]
fn equations_of_geodesics() {
    for row in ["x''^(k)+ {Gamma}_(ij)^(k)x'^(i)x'^(j)=0", "((d^(2)x^(k))/(dt^(2)))+ {Gamma}_(ij)^(k)((dx^(i))/(dt))((dx^(j))/(dt))=0", "@bdiff({gamma}') {gamma}'=0"] {
        has(&format!("{POLAR} ; {row}"), &["の満たす方程式", "r″", "θ′²", "θ″"]);
        assert!(!kind(&format!("{POLAR} ; {row}")).contains("（真）"));
    }
}

/// 接続はテンソルでない: 外れる成分が付く
#[test]
fn a_connection_is_not_a_tensor() {
    let sheet = "g=dx^(2)+dy^(2) ; F(r, theta )=(r cos theta ,r sin theta )";
    let law = "{tilde_Gamma}_(ij)^(k)=((∂ {tilde_x} ^(k))/(∂x^(a)))((∂x^(b))/(∂ {tilde_x} ^(i)))((∂x^(c))/(∂ {tilde_x} ^(j))) {Gamma}_(bc)^(a)";
    has(&format!("{sheet} ; {law}"), &["成り立たない（偽）", "k = r", "i = θ", "j = θ"]);
    // 変換の行が無ければ、足りないものを言う
    has(&format!("g=dx^(2)+dy^(2) ; {law}"), &["誤り", "座標の変換が決まっていません"]);
}

/// 退化する所・成分の発散する所と、そこでの曲率
#[test]
fn places_where_a_metric_ends() {
    let t = told(HOLE);
    assert!(t.contains("r = 2M") && t.contains("有限なので、座標の取り方のせい"), "{t}");
    assert!(t.contains("r = 0") && t.contains("も発散するので"), "{t}");
    let t = told("ds^(2)=x^(2)dx^(2)+dy^(2)");
    assert!(t.contains("退化する所（det g = 0）: x = 0"), "{t}");
    let t = told("ds^(2)=dx^(2)+dy^(2)");
    assert!(!t.contains("退化") && !t.contains("発散"), "{t}");
    has(&format!("{HOLE} ; {{Ric}}=0"), &["r = 2M", "の所は除きます"]);
}

/// 不定の計量は双曲線と光円錐
#[test]
fn indefinite_metrics_have_cones() {
    let cones = |t: &str| {
        let (s, last) = sheet(t);
        s.scene(last).lines.iter().filter(|l| l.name.contains("光円錐")).map(|l| points(l)).next()
    };
    let p = cones("ds^(2)=-dt^(2)+dx^(2)").expect("光円錐の線");
    // 45 度の線
    for w in p.chunks(3) {
        assert!(((w[1][0] - w[0][0]).abs() - (w[1][1] - w[0][1]).abs()).abs() < 1e-9, "{w:?}");
    }
    // −t² + 4x² の円錐は、横（t）の幅が縦（x）の 2 倍
    let p = cones("ds^(2)=-dt^(2)+4dx^(2)").expect("光円錐の線");
    assert!(((p[1][0] - p[0][0]).abs() - 2.0 * (p[1][1] - p[0][1]).abs()).abs() < 1e-9);
    assert!(cones("ds^(2)=dt^(2)+4dx^(2)").is_none());
}

fn field(text: &str) -> graph_core::scene::Scene {
    let (s, last) = sheet(text);
    s.scene(last)
}

/// 主軸: 正と負で線を分け、負の固有値を長さにしない
#[test]
fn principal_axes() {
    let f = field("S(x,y)=⟦2+0x,0;0,-1+0y⟧");
    let long = |role: Role| -> f64 {
        let l = f.lines.iter().find(|l| l.role == role).expect("主軸の線");
        let p = points(l);
        // 1 つの点の線の端から端まで（破線は、点の間の切れ目もまたぐ）
        let near: Vec<_> = p.iter().filter(|q| q[0].abs() < 0.7 && q[1].abs() < 0.7).collect();
        let far = |k: usize| near.iter().map(|q| q[k]).fold(f64::MIN, f64::max) - near.iter().map(|q| q[k]).fold(f64::MAX, f64::min);
        far(0).max(far(1))
    };
    let (plus, minus) = (long(Role::Main), long(Role::Warn));
    assert!((plus / minus - 2.0).abs() < 1e-6, "{plus} {minus}");
    assert!(!f.lines.iter().any(|l| l.name.contains("楕円")));
    // 正定値なら楕円があり、破線は無い
    let f = field("S(x,y)=⟦20,x;x,20+y⟧");
    assert!(f.lines.iter().any(|l| l.name.contains("楕円")) && !f.lines.iter().any(|l| l.role == Role::Warn));
}

/// 固有値の重なる点と、周りを一周したときの主軸の回転
#[test]
fn turns_around_a_double_eigenvalue() {
    let turn = |t: &str| field(t).labels.iter().map(|l| l.text.clone()).collect::<Vec<_>>();
    assert_eq!(turn("S(x,y)=⟦x,y;y,-x⟧"), ["1 周で主軸が半回転"]);
    assert_eq!(turn("S(x,y)=⟦x,-y;-y,-x⟧"), ["1 周で主軸が逆向きに半回転"]);
    assert_eq!(turn("S(x,y)=⟦x^(2)-y^(2),2x y;2x y,y^(2)-x^(2)⟧"), ["1 周で主軸が 1 回転"]);
    assert_eq!(turn("$a=2 ; S(x,y)=⟦5+x-a,y;y,5-x+a⟧"), ["1 周で主軸が半回転"]);
    assert!(turn("S(x,y)=⟦2+x^(2),0;0,-1⟧").is_empty());
    let f = field("$a=2 ; S(x,y)=⟦5+x-a,y;y,5-x+a⟧");
    assert!(f.notes.iter().any(|n| n.starts_with("固有値が重なり、主軸が決まらない点: (2, 0)（1 周で主軸が半回転）")), "{:?}", f.notes);
    // スライダーを動かして点が表示範囲の外へ出ても、注の数は同じ
    let count = |a: &str| field(&format!("$a={a} ; S(x,y)=⟦5+x-a,y;y,5-x+a⟧")).notes.len();
    assert_eq!(count("2"), count("30"));
    // 重なる点そのものには、主軸の線が無い
    let f = field("S(x,y)=⟦x,y;y,-x⟧");
    for l in f.lines.iter().filter(|l| l.role == Role::Main || l.role == Role::Warn) {
        assert!(points(l).iter().all(|p| p[0].is_nan() || p[0].hypot(p[1]) > 0.3), "{}", l.name);
    }
    // 対称でない行列・数だけの行列は、今までの行
    for t in ["S(x,y)=⟦x,y;-y,x⟧", "S=⟦2,1;1,3⟧"] {
        assert!(!kind(t).contains("対称行列の場"), "{}", kind(t));
    }
}

/// 決めていない V の V^i を、V の i 乗と読んで偽と言わない
#[test]
fn undecided_vectors_are_refused() {
    for row in ["g_(ij)V^(i)V^(j)=1+4r^(2)", "g_(ij)V^(i)V^(j)", "g_(ij)V^(i)=0", "g_(ij)V^(i)V^(j)=R"] {
        has(&format!("ds^(2)=dr^(2)+r^(2)d theta ^(2) ; {row}"), &["V が決まっていません"]);
    }
    // 平らな計量はリッチが 0 なので、どの V でも成り立つ
    has("ds^(2)=dr^(2)+r^(2)d theta ^(2) ; R_(ij)V^(i)V^(j)=0", &["成り立つ（真）", "どの V でも"]);
    has("ds^(2)=dr^(2)+r^(2)d theta ^(2) ; V=(1,2) ; g_(ij)V^(i)V^(j)=1+4r^(2)", &["成り立つ（真）"]);
}

/// 引数を付けて決めた K(x,y)=… は自分の関数、K=… は曲率の主張
#[test]
fn own_functions_named_like_curvatures() {
    let said = |rows: &str| kind(rows);
    assert!(said("g=dx^(2)+dy^(2) ; K(x,y)=x+y").starts_with("K の定義"));
    assert!(said("g=dx^(2)+dy^(2) ; K=x+y").starts_with("成り立たない（偽）"));
}
