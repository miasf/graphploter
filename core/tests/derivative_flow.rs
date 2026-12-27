//! 比で決める微分（弾力性 $\frac{d\ln f}{d\ln x}$・$\frac{df}{dg}$・シュワルツ微分・差分商）と、流れに乗った微分（$\frac{DT}{Dt}$・$(\mathbf u\cdot\nabla)T$）。
//! 記号の書き方と定義の式の両方で、真の主張と偽の主張を対で確かめる

use graph_core::equation::Space;
use graph_core::eval::Params;
use num_complex::Complex64;

/// `$q=0.3 ; 定義 ; 見る行` の、値（数にならなければ NaN）と答えの文
fn look(text: &str) -> (f64, String) {
    let mut params = Params::new();
    let mut rows = Vec::new();
    for l in text.split(" ; ").map(str::trim) {
        match l.strip_prefix('$').and_then(|l| l.split_once('=')) {
            Some((n, v)) => drop(params.insert(n.into(), Complex64::new(v.parse().unwrap(), 0.0))),
            None => rows.push(l.to_string()),
        }
    }
    let mut own = [rows.last().unwrap().clone()];
    let read = graph_core::generic::install(&rows.join("\n"), &mut own, &params);
    let _defs = match read {
        Ok(d) => d,
        Err(e) => return (f64::NAN, e),
    };
    let v = graph_core::equation::eval_constant_with(&own[0], &params).map_or(f64::NAN, |v| v.0);
    let said = graph_core::views::look(&own[0], &params, &Space::standard(), [-10., 10., -10., 10., -10., 10.], true, "").map_or_else(|e| e, |l| l.kind);
    (v, said)
}

#[track_caller]
fn is(text: &str, want: f64) {
    let (v, said) = look(text);
    assert!((v - want).abs() < 1e-8 * (1.0 + want.abs()), "{text}: {v}（正しくは {want}）: {said}");
}

#[track_caller]
fn says(text: &str, want: &str) {
    let (_, said) = look(text);
    assert!(said.starts_with(want), "{text}: {said}");
}

const TRUE: &str = "成り立つ（真）";
const FALSE: &str = "成り立たない（偽）";

/// 右下の式
fn exact(text: &str) -> String {
    let rows: Vec<&str> = text.split(" ; ").collect();
    graph_core::exact_eval(rows[rows.len() - 1], &rows.join("\n"), "", &[], "", 0.0).latex()
}

#[track_caller]
fn shows(text: &str, want: &str) {
    assert_eq!(exact(text).replace(' ', ""), want.replace(' ', ""), "{text}: {}", look(text).1);
}

#[test]
fn dividing_two_small_changes() {
    let f = "f(x)=x^(3)+x ; g(x)=x^(2) ; ";
    // 弾力性 x f'(x)/f(x) = 2·13/10
    is(&format!("{f}@at(@diff(lnx) lnf(lnx),lnx,2)"), 2.6);
    shows(&format!("{f}E(x)=@diff(lnx) lnf(x) ; E(2)"), r"\frac{13}{5}");
    says(&format!("{f}@lim(h,0) ((lnf(2+h)-lnf(2))/(ln(2+h)-ln2))=((13)/(5))"), TRUE);
    says(&format!("{f}@at(@diff(lnx) lnf(lnx),lnx,2)=2.5"), FALSE);
    // df/dg = f'/g'
    is(&format!("{f}@at(@diff(g) f(g),g,2)"), 13.0 / 4.0);
    says(&format!("{f}@lim(h,0) ((f(2+h)-f(2))/(g(2+h)-g(2)))=((13)/(4))"), TRUE);
    // 2 変数（コブ・ダグラスの弾力性は、指数）
    let y = "Y(K,L)=K^(0.3)L^(0.7) ; ";
    says(&format!("{y}@diff(lnK) lnY(K,L)=0.3"), TRUE);
    says(&format!("{y}@diff(lnK) lnY(K,L)=0.7"), FALSE);
    // スライダーは文字のまま
    is("$a=3 ; f(x)=x^(a) ; @diff(lnx) lnf(x)", 3.0);
    // ふつうの微分は、そのまま
    is("f(x)=x^(3) ; f'(2)", 12.0);
}

#[test]
fn the_schwarzian_derivative() {
    says("f(x)=tan x ; ⦃f,x⦄=2", TRUE);
    says("f(x)=tan x ; ⦃f(x),x⦄=2", TRUE);
    // 1 次分数の関数では 0
    says("f(x)=((2x+1)/(x-3)) ; ⦃f,x⦄", "z = ");
    is("f(x)=((2x+1)/(x-3)) ; ⦃f,x⦄", 0.0);
    says("f(x)=x^(3) ; S(f)(2)=-1", TRUE);
    says("f(x)=x^(3) ; S(f)(2)=1", FALSE);
    says("f(x)=x^(3) ; S(f)(2)=((f'''(2))/(f'(2)))-((3)/(2))(((f''(2))/(f'(2))))^(2)", TRUE);
    // 数の集合は、集合のまま
    says("$a=2 ; ⦃a,1⦄=⦃1,2⦄", TRUE);
    says("$a=2 ; 2∈⦃a,1⦄", TRUE);
}

#[test]
fn divided_differences() {
    let f = "f(x)=x^(3) ; ";
    is(&format!("{f}f[0,1,3]"), 4.0);
    is(&format!("{f}f[1,1]"), 3.0);
    says(&format!("{f}f[1,2]=((f(2)-f(1))/(2-1))"), TRUE);
    says(&format!("{f}f[1,2,4]=((f[2,4]-f[1,2])/(4-1))"), TRUE);
    says(&format!("{f}f[1,2,4]=6"), FALSE);
    // 区間の像
    says(&format!("{f}f([0,2])=[0,8]"), TRUE);
}

#[test]
fn carried_by_a_flow() {
    let t = "T(x,y,t)=x^(2)+yt ; {vec_u}(x,y,t)=(y,-x) ; ";
    is(&format!("{t}((DT)/(Dt))(1,2,3)"), 3.0);
    shows(&format!("{t}((DT)/(Dt))"), "2xy-xt+y");
    says(&format!("{t}((DT)/(Dt))=@diff(t) T + {{vec_u}} * @grad T"), TRUE);
    says(&format!("{t}((DT)/(Dt))=@diff(t) T"), FALSE);
    // 流れに乗った点での、値の変わり方の定義
    says(&format!("{t}@lim(h,0) ((T(1+2h,2-h,3+h)-T(1,2,3))/(h))=((DT)/(Dt))(1,2,3)"), TRUE);
    // 速度そのものの加速度（u = (y, −x) は円運動なので、中心を向く）
    let u = "{vec_u}(x,y)=(y,-x) ; ";
    says(&format!("{u}( {{vec_u}} * @grad ) {{vec_u}}=(-x,-y)"), TRUE);
    says(&format!("{u}( {{vec_u}} * @grad ) {{vec_u}}=(x,-y)"), FALSE);
    says(&format!("{u}T(x,y)=x^(2)+y ; ( {{vec_u}} * @grad )T(1,2)=3"), TRUE);
    says(&format!("{u}T(x,y)=x^(2)+y ; ( {{vec_u}} * @grad )T(1,2)=2"), FALSE);
    // 1 次元（交通流・バーガース方程式の u u_x）
    says("u(x,t)=x/(1+t) ; ((Du)/(Dt))=0", TRUE);
    says("u(x,t)=x/(1+2t) ; ((Du)/(Dt))=0", FALSE);
    // 速度の場が無い・2 つある
    says("T(x,t)=xt ; ((DT)/(Dt))", "D/Dt の速度の場が決まっていません");
    says(&format!("{t}{{vec_v}}(x,y,t)=(1,1) ; ((DT)/(Dt))"), "D/Dt の速度の場が 1 つに決まりません");
}
