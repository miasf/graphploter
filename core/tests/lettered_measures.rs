//! 文字の入った集合の長さ・ずらす・伸ばす、点の重みの積分、曲面の基本量（どれも真偽の対で）
#[path = "common/view.rs"]
mod view;
use view::Sheet;

fn kind(rows: &[&str]) -> String {
    let k = rows.len() - 1;
    match Sheet::new(rows).set("line", true).read(k) {
        Ok(l) => l.kind,
        Err(e) => format!("誤り: {e}"),
    }
}

fn holds(rows: &[&str]) {
    let k = kind(rows);
    assert!(k.starts_with("成り立つ（真"), "{rows:?}: {k}");
}

fn fails(rows: &[&str]) {
    let k = kind(rows);
    assert!(k.starts_with("成り立たない（偽"), "{rows:?}: {k}");
}

#[test]
fn lengths_with_letters() {
    // m を写像と決めた一覧では、m(A) は像
    let k = kind(&["m(u,v)=(u,v,uv)", "m([0,1]×[0,1])"]);
    assert!(!k.contains("長さで測りました") && !k.contains("面積で測りました"), "{k}");
    holds(&["@forall(a∈(0,∞)) mu ([0,a])=a"]);
    fails(&["@forall(a∈(0,∞)) mu ([0,a])=a^(2)"]);
    holds(&["@forall(a) @forall(b) a<b⇒ {lambda} ([a,b])=b-a"]);
    fails(&["@forall(a) @forall(b) {lambda} ([a,b])=b-a"]);
    holds(&["@forall(a∈(0,∞)) @forall(b∈(0,∞)) mu ([0,a]×[0,b])=ab"]);
    fails(&["@forall(a∈(0,∞)) @forall(b∈(0,∞)) mu ([0,a]×[0,b])=a+b"]);
    holds(&["@lim(n,∞) mu ([0,((1)/(n))])=0"]);
}

#[test]
fn moved_and_stretched_sets() {
    let a = "A=[0,2]";
    holds(&[a, "mu (A+1)=2"]);
    fails(&[a, "mu (A+1)=3"]);
    holds(&[a, "mu (3A)=6"]);
    holds(&["mu ([0,1]-3)=1"]);
    holds(&[a, "@forall(t) mu (A+t)= mu (A)"]);
    holds(&[a, "@forall(c∈(0,∞)) mu (cA)=c mu (A)"]);
    fails(&[a, "@forall(c∈(0,∞)) mu (cA)= mu (A)"]);
    fails(&[a, "@forall(c) mu (cA)=c mu (A)"]);
    // 写像の像は、f 倍ではない
    assert!(!kind(&["f(x)=x^(2)", "mu (f([0,2]))=2"]).starts_with("成り立つ（真"));
}

/// 測度を決めた行・スライダーがあれば、長さと読まない
#[test]
fn a_decided_measure_is_kept() {
    assert!(!kind(&["mu=2{lambda}", "@forall(a∈(0,∞)) mu ([0,a])=a"]).starts_with("成り立つ（真"));
    holds(&["mu=2{lambda}", "mu ([0,3])=6"]);
    fails(&["mu=2{lambda}", "mu ([0,3])=3"]);
}

#[test]
fn integrals_against_a_point_mass() {
    holds(&["@lebint(ℝ; {delta}_3; x)(x^(2))=9"]);
    fails(&["@lebint(ℝ; {delta}_3; x)(x^(2))=3"]);
}

#[test]
fn fundamental_forms_of_the_only_surface() {
    let s = "S(u,v)=(u,v,u^(2)+v^(2))";
    holds(&[s, "EG-F^(2)=1+4u^(2)+4v^(2)"]);
    fails(&[s, "EG-F^(2)=1+4u^(2)"]);
    // 決めた名前はそのまま
    let own = Sheet::new(&[s, "EG-F^(2)=6"]).set("line", true).param("E", 2.0).param("F", 1.0).param("G", 3.0).read(1).map(|l| l.kind);
    assert!(own.as_ref().is_ok_and(|k| k.starts_with("成り立たない（偽")), "{own:?}");
}

/// 座標を式で決めた行の下の関数行列式と、記号で書いたフーリエ変換
#[test]
fn jacobians_of_coordinate_rows_and_transforms() {
    let polar = ["x=r cos theta", "y=r sin theta"];
    holds(&[polar[0], polar[1], "@det(@jacobianof((x,y),r,theta))=r"]);
    fails(&[polar[0], polar[1], "@det(@jacobianof((x,y),r,theta))=r^(2)"]);
    holds(&[polar[0], polar[1], "@diff(r) x= cos theta"]);
    fails(&[polar[0], polar[1], "@diff(theta) x=r sin theta"]);
    holds(&["x=u+v", "y=u-v", "@det(@jacobianof((x,y),u,v))=-2"]);
    holds(&["{cal_F} [e^(- pi x^(2))]( {xi} )=e^(- pi {xi} ^(2))"]);
    fails(&["{cal_F} [e^(- pi x^(2))]( {xi} )=e^(- {xi} ^(2))"]);
    holds(&["f(x)=e^(- abs(x))", "{cal_F} [f]( {omega} )=((2)/(1+ {omega} ^(2)))"]);
    fails(&["f(x)=e^(- abs(x))", "{cal_F} [f]( {omega} )=((1)/(1+ {omega} ^(2)))"]);
    holds(&["{cal_F} ^(-1)[e^(- pi {xi} ^(2))](x)=e^(- pi x^(2))"]);
}

#[test]
fn eigenvectors_without_a_written_space() {
    let a = "A=⟦2,1;1,2⟧";
    holds(&[a, "@exists(v∈ℝ∖⦃0⦄) Av=3v"]);
    fails(&[a, "@exists(v∈ℝ∖⦃0⦄) Av=2v"]);
    holds(&[a, "@forall(v∈ℝ∖⦃0⦄) Av≠0"]);
    fails(&["A=⟦1,2;2,4⟧", "@forall(v∈ℝ∖⦃0⦄) Av≠0"]);
}

/// 多項式の最大公約・最小公倍。整数の gcd はそのまま
#[test]
fn greatest_common_divisors_of_polynomials() {
    holds(&["gcd(x^(2)-1,x^(3)-1)=x-1"]);
    fails(&["gcd(x^(2)-1,x^(3)-1)=x+1"]);
    holds(&["lcm(x-1,x^(2)-1)=x^(2)-1"]);
    fails(&["lcm(x-1,x^(2)-1)=x^(3)-1"]);
    let p = "p(x)=x^(3)-3x+2";
    holds(&[p, "gcd(p(x),p'(x))=x-1"]);
    fails(&[p, "gcd(p(x),p'(x))=x+2"]);
    holds(&["gcd(12,18)=6"]);
    fails(&["@forall(n∈ℤ) gcd(n,n+2)=1"]);
}

/// 部分集合を動く文の A∪B=B を、B=B と A∪(…) に分けない
#[test]
fn unions_beside_an_equality() {
    let all = "@forall(A∈{cal_P} (⦃1,2,3⦄)) @forall(B∈{cal_P} (⦃1,2,3⦄)) ";
    holds(&[&format!("{all}A⊆B⇔A∪B=B")]);
    fails(&[&format!("{all}A⊆B⇔A∩B=B")]);
    holds(&[&format!("{all}A⊆B⇔A∩B=A")]);
}
