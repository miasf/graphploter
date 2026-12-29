//! 物質・劣・分数階・超関数・距離・形状・シュワルツ微分の、書き方の土台のテスト（点検 `derivative_audit_dk3.rs` とは別の、自分の例）。
//!
//! 名前・式・変数・次元を変え、記号の形と定義の式の両方を、正しい主張と間違った主張の対で確かめる。答えは手計算（式の横に書いた）。
//! 表は（ほかの行の定義, 行, 期待する答え）。書き方は `common/rows.rs`

#[path = "common/rows.rs"]
mod rows;

use rows::check;

/// 物質微分: 速度の場は u か v
#[test]
fn carried_by_a_velocity() {
    let t = "T(x,y,t)=yt^(2) ; v(x,y)=(2,3y)";
    let p = "p(x,y,z,t)=xz+t ; u(x,y,z)=(z,0,1)";
    check(&[
        // ∂_tT + 2·0 + 3y·t²
        (t, "((DT)/(Dt))=2yt+3yt^(2)", "真"),
        (t, "((DT)/(Dt))=2yt", "偽"),
        (t, "D_(t)T+v* @grad T=2yt+3yt^(2)", "真"),
        (t, "D_(t)T+v* @grad T=3yt^(2)", "偽"),
        // 1 + z·z + 1·x
        (p, "((Dp)/(Dt))=1+z^(2)+x", "真"),
        (p, "((Dp)/(Dt))=1+z^(2)", "偽"),
        (p, "@diff(t) p +(u* @grad )p=1+z^(2)+x", "真"),
        (p, "@diff(t) p +(u* @grad )p=z^(2)+x", "偽"),
        // 速度を点で入れた向き: Du = [[1, 2y], [0, 1]]、u(1,2) = (5, 2)
        ("u(x,y)=(x+y^(2),y)", "Du(1,2) @gauss(u(1,2)) =(13,2)", "真"),
        ("u(x,y)=(x+y^(2),y)", "Du(1,2) @gauss(u(1,2)) =(5,2)", "偽"),
    ]);
}

/// 名前に添字の付いた、自分で決めた演算子
#[test]
fn an_operator_with_a_subscript() {
    let k = "K_(t)(f)(x,t)= @diff(t) f +2 @diff(x) f ; g(x,t)=(x-2t)^(3)";
    check(&[(k, "K_(t)(g)(x,t)=0", "真"), (k, "K_(t)(g)(x,t)=x", "偽")]);
}

/// 時刻だけの等式（流れに乗った点・端の動く積分）
#[test]
fn equalities_in_time() {
    let c = "u(x,y)=(-y,x) ; X(t)=( cos t, sin t)";
    let i = "@diff(t) @int(x,0,t^(2))(@int(y,0,t)(x+y))";
    check(&[
        (c, "X'(t)=u(X(t))", "真"),
        ("u(x,y)=(y,-x) ; X(t)=( cos t, sin t)", "X'(t)=u(X(t))", "偽"),
        // ∫₀^{t²}∫₀^t (x + y) dy dx = t⁵/2 + t⁴/2
        ("", &format!("{i} =((5t^(4))/(2))+2t^(3)"), "真"),
        ("", &format!("{i} =((5t^(4))/(2))"), "偽"),
        ("G(t)= @int(x,0,t^(3))(x)", "G'(t)= @int(x,0,t)(15x^(4))", "真"),
        ("G(t)= @int(x,0,t^(3))(x)", "G'(t)= @int(x,0,t)(6x^(5))", "偽"),
    ]);
}

/// 定義の条件で書いた、支える傾きの集合
#[test]
fn supporting_slopes_by_the_definition() {
    check(&[
        ("", "⦃m∣@forall(u) max (2u,-u)>=m u⦄=[-1,2]", "真"),
        ("", "⦃m∣@forall(u) max (2u,-u)>=m u⦄=[-2,1]", "偽"),
        // 左右を入れ替えて、点を 2 に
        ("", "⦃k∣@forall(t) k(t-2)<=abs(t-2)+3(t-2)⦄=[2,4]", "真"),
        ("", "⦃k∣@forall(t) k(t-2)<=abs(t-2)+3(t-2)⦄=[-1,1]", "偽"),
        // 傾きの符号が逆: −k ∈ [−3, 1]
        ("", "⦃k∣@forall(t) max (t,-3t)+kt>=0⦄=[-1,3]", "真"),
        ("", "⦃k∣@forall(t) max (t,-3t)+kt>=0⦄=[-3,1]", "偽"),
        // t = 1 で 1 ≥ 4 が要るので、空
        ("", "⦃k∣@forall(t) t^(2)>=4+k(t-1)⦄=∅", "真"),
        ("", "⦃k∣@forall(t) t^(2)>=4+k(t-1)⦄=⦃2⦄", "偽"),
        // 2 変数
        ("", "⦃(p,q)∣@forall(s) @forall(t) 2 abs(s)+ abs(t)>=ps+qt⦄=[-2,2]×[-1,1]", "真"),
        ("", "⦃(p,q)∣@forall(s) @forall(t) 2 abs(s)+ abs(t)>=ps+qt⦄=[-1,1]×[-2,2]", "偽"),
        ("", "⦃(p,q)∣@forall(s) @forall(t) sqrt((s-1)^(2)+t^(2))>=p(s-1)+qt⦄=⦃(x,y)∣x^(2)+y^(2)<=1⦄", "真"),
        ("", "⦃(p,q)∣@forall(s) @forall(t) sqrt((s-1)^(2)+t^(2))>=p(s-1)+qt⦄=⦃(x,y)∣x^(2)+y^(2)<=4⦄", "偽"),
        // s(y − 0) は、画面では左からの極限の形で届く
        ("", "⦃s∣@forall(y,-1,0) 0>=( @lim(t,y,-1) s(t))⦄=[0,∞)", "真"),
        ("", "⦃s∣@forall(y,-1,0) 0>=( @lim(t,y,-1) s(t))⦄=(-∞,0]", "偽"),
    ]);
}

/// 名前の無いノルムの劣微分（画面の送る 3 つの形）
#[test]
fn norms_without_a_name() {
    check(&[
        ("", "∂ abs(*)(0)=[-1,1]", "真"),
        ("", "∂ abs(*)(0)=[0,1]", "偽"),
        ("", "∂ abs(* abs((-2)=⦃-1⦄", "真"),
        ("", "∂ @norm(*) (0,0)=⦃(x,y)∣x^(2)+y^(2)<=1⦄", "真"),
        ("", "∂ @norm(*) (0,0)=[-1,1]^(2)", "偽"),
        ("", "(((3)/(5)),((4)/(5)))∈∂ @norm(*) (3,4)", "真"),
    ]);
}

/// 値が ∞ の所・値の無い所・跳びのある関数の劣微分、3 変数の和、余微分
#[test]
fn subdifferentials_at_the_edge() {
    let f = "f(x)= @cases(x^(2), -1<=x<=2; ∞)";
    let g = "g(x,y,z)=x^(2)+ abs(y)+ max (z,0)";
    let d = "f(x,y)=(x^(2)y,y)";
    check(&[
        (f, "∂f(2)=[4,∞)", "真"),
        (f, "∂f(2)=⦃4⦄", "偽"),
        (f, "∂f(-1)=(-∞,-2]", "真"),
        (f, "∂f(0)=⦃0⦄", "真"),
        (f, "∂f(3)=∅", "真"),
        ("f(x)=- ln x", "∂f(2)=⦃-((1)/(2))⦄", "真"),
        ("f(x)=- ln x", "∂f(2)=⦃((1)/(2))⦄", "偽"),
        ("f(x)=2 floor(x)", "∂f(3)=∅", "真"),
        (g, "(2,0.5,1)∈∂g(1,0,0)", "真"),
        (g, "(2,0.5,2)∈∂g(1,0,0)", "偽"),
        (g, "∂g(1,0,0)=⦃2⦄×[-1,1]×[0,1]", "真"),
        (g, "∂g(1,0,0)=⦃2⦄×[-1,1]×[-1,1]", "偽"),
        // Df(1,2) = [[4, 1], [0, 1]]
        (d, "D^(∗)f(1,2)(3,4)=(12,7)", "真"),
        (d, "D^(∗)f(1,2)(3,4)=(16,4)", "偽"),
        ("h(x,y)=xy^(2)", "D^(∗)h(1,2)(3)=(12,12)", "真"),
        ("h(s)=s^(3)", "D^(∗)h(2)(5)= @fracpart(60)", "真"),
        ("h(s)=s^(3)", "D^(∗)h(2)(5)= @fracpart(12)", "偽"),
    ]);
}

/// 分数階: 時刻の文字・整数の階・自分で決めたリーマン–リウヴィルの演算子
#[test]
fn fractional_orders() {
    let r = "R(f)(x)=((1)/(gamma (((1)/(2))))) @diff(x) @int(t,0,x)(((f(t))/(sqrt(x-t)))) ; p(x)=x^(2)";
    check(&[
        ("h(t)=t^(2)", "D^(1/2)h(t)=((8)/(3 sqrt(pi)))t^(3/2)", "真"),
        ("h(t)=t^(2)", "D^(1/2)h(t)=((8)/(3 sqrt(pi)))t^(1/2)", "偽"),
        ("", "D^(2)x^(3)=6x", "真"),
        (r, "R(p)(x)=((8)/(3 sqrt(pi)))x^(3/2)", "真"),
        (r, "R(p)(x)=((8)/(3 sqrt(pi)))x^(1/2)", "偽"),
        // C(1/2, 171) は 0 でない（ガンマ関数の桁あふれ）
        ("", "10^(4) nCr(1/2,171)", "~1.264314629389"),
    ]);
}

/// 超関数: ずらした段・段の関数の別の書き方・ln|x| と主値
#[test]
fn distributions() {
    let q = "g(x)=x+ ln abs(x)";
    check(&[
        ("", "@diff(x) H(2x-1)= dirac (x-((1)/(2)))", "真"),
        ("", "@diff(x) H(2x-1)=2 dirac (x-((1)/(2)))", "偽"),
        ("", "@diff(x,2) abs(x-3)=2 dirac (x-3)", "真"),
        ("", "@diff(x,2) abs(x-3)= dirac (x-3)", "偽"),
        ("", "@diff(s) H(s-1)= dirac (s-1)", "真"),
        ("", "sign '(x-1)=2 dirac (x-1)", "真"),
        ("", "sign '(x-1)=2 dirac (x)", "偽"),
        // ln|2x − 4| = ln 2 + ln|x − 2|
        ("", "D( ln abs(2x-4))= p.v. ((1)/(x-2))", "真"),
        ("", "D( ln abs(2x-4))= p.v. ((2)/(x-2))", "偽"),
        (q, "Dg=1+((1)/(x))", "真"),
        (q, "Dg=1+((2)/(x))", "偽"),
        ("", "xD( ln abs(x))=1", "真"),
        ("", "@int(x,-∞,∞)(theta (x)e^(-2x))=((1)/(2))", "真"),
        // ⟨H′, ψ⟩ = −∫₀^∞ ψ′ = ψ(0)
        ("psi (x)=e^(-3x^(2))", "@dot(H',psi) =- @int(x,0,∞)(psi '(x))", "真"),
        ("psi (x)=e^(-3x^(2))", "@dot(H',psi) = @int(x,0,∞)(psi '(x))", "偽"),
    ]);
}

/// δ のある方程式・未知の関数の微分方程式は、主張の真偽でなく、今までの読みのまま
#[test]
fn equations_stay_equations() {
    let read = |r: &str| rows::Sets::new().read(r);
    assert_eq!(read("@diff(t) u = @diff(x,2) u + dirac (x)").as_deref(), Ok("時間発展"));
    assert!(read("@diff(x) y = dirac (x)").is_ok_and(|k| k.contains("微分方程式")));
    assert!(read("@diff(x) (x f'(x))=2x").is_err());
}

/// 距離微分: 記号と、近づく点が文字のままの定義の極限
#[test]
fn metric_speed() {
    let c = "{gamma} (t)=(t^(2),t^(3))";
    let top = "@lim(s,t) ((sqrt((s^(2)-t^(2))^(2)+(s-t)^(2)))/(abs(s-t)))";
    let most = "@lim(s,t) ((max ( abs(s^(2)-t^(2)), abs(s-t)))/(abs(s-t)))";
    let half = "@lim(s,t) ((2 arsinh (((abs(e^(s)-e^(t)))/(2 sqrt(e^(s+t))))))/(abs(s-t)))";
    check(&[
        (c, "abs( {gamma}')(1)", "~3.605551275463989"),
        (c, "abs( {gamma}')(1)=5", "偽"),
        ("", &format!("{top} = sqrt(4t^(2)+1)"), "真"),
        ("", &format!("{top} = sqrt(2t^(2)+1)"), "偽"),
        ("", &format!("{most} = max (2 abs(t),1)"), "真"),
        ("", &format!("{most} =2 abs(t)+1"), "偽"),
        ("", &format!("{half} =1"), "真"),
        ("", &format!("{half} =2"), "偽"),
    ]);
}

/// 形状微分と、境界・動かした領域
#[test]
fn shape_derivatives() {
    let j = "{Omega} = ⦃(x,y)∣x^(2)+y^(2)<=4⦄ ; J(D)= @intset((x,y),(x,y)∈D; {d_A})(x^(2)+y^(2)) ; V(x,y)=(x,y)";
    let b = "B= ⦃(x,y)∣0<=x<=2,0<=y<=1⦄ ; V(x,y)=(x^(2),y)";
    let s = "D= ⦃(x,y)∣x^(2)+y^(2)<=1⦄ ; T(x,y)=(x+2y,3y)";
    check(&[
        // J = 8π(1 + t)⁴
        (j, "dJ( {Omega} ) @gauss(V) =32 pi", "真"),
        (j, "dJ( {Omega} ) @gauss(V) =8 pi", "偽"),
        // ∬ (2x + 1) = 4 + 2
        (b, "@intset((x,y),(x,y)∈∂(B); {d_s})(V*n)", "~6"),
        (b, "@intset((x,y),(x,y)∈∂(B); {d_s})(V*n) = @intset((x,y),(x,y)∈B; {d_A})(@div V)", "真"),
        (b, "@intset((x,y),(x,y)∈∂(B); {d_s})(V*n) = @intset((x,y),(x,y)∈B; {d_A})(x)", "偽"),
        ("g(x,y)=xy ; W(x,y)=(x,y^(2))", "@div (gW)=2xy+3xy^(2)", "真"),
        ("F(x,y,z)=(yz,x^(2),xy)", "@div ( @rot F)=0", "真"),
        (s, "{area} (T(D))", "~9.42477796076938"),
        (s, "abs(T(D))=3 pi", "真"),
        (s, "abs(T(D))= pi", "偽"),
    ]);
}

/// 領域・場の足りない形状微分は、何が足りないかを言って断る
#[test]
fn missing_shapes_are_refused() {
    let read = |d: &[&str], r: &str| d.iter().fold(rows::Sets::new(), |s, d| s.def(d)).read(r);
    let e = read(&["J(a)= pi a^(2)"], "dJ( {Omega} ) @gauss(V)").unwrap_err();
    assert!(e.contains("領域 Omega") && e.contains("V"), "{e}");
}

/// シュワルツ微分の書き方と、決まっていない関数の微分の規則
#[test]
fn schwarzians() {
    let g = "g(s)=s^(3)";
    let s = "S(p)(x)=((1)/(p(x)+2))";
    check(&[
        (g, "S_(g)(1)", "=-4"),
        (g, "(g,s)=-((4)/(s^(2)))", "真"),
        (g, "(g,s)=((4)/(s^(2)))", "偽"),
        (g, "S(g)(s)=-((4)/(s^(2)))", "真"),
        ("", "S( tan x)=2", "真"),
        // 定数の倍率 a なら −a²/2
        ("", "S(e^(3x))=-((9)/(2))", "真"),
        ("", "S(e^(3x))=((9)/(2))", "偽"),
        ("", "@diff(t) (q'(t)q''(t))=q''(t)^(2)+q'(t)q'''(t)", "真"),
        ("", "@diff(t) (q'(t)q''(t))=q''(t)^(2)-q'(t)q'''(t)", "偽"),
        (s, "S(f)(x)=((1)/(2+f(x)))", "真"),
        (s, "S(f)(x)=((1)/(f(x)))", "偽"),
    ]);
}

/// 1 点での微分の値の等式 $Df(3)=6$ は、超関数の等式でなく、ふつうの導関数の値で比べる（$Df=0$ は今までどおり）
#[test]
fn values_of_d_f_at_a_point_are_compared() {
    let f = "f(t)=t^(2)";
    check(&[
        (f, "Df(3)=6", "真"),
        (f, "Df(3)=5", "偽"),
        (f, "D^(2)f(3)=2", "真"),
        (f, "D^(2)f(3)=6", "偽"),
        (f, "Df(3)=2f(1)+4", "真"),
        ("f(t)=t^(2) ; g(t)=6t", "Df(3)=g(1)", "真"),
        ("f(t)=t^(2) ; g(t)=t^(3)", "Df(3)=Dg(3)", "偽"),
        ("u(s)=e^(2s)", "Du(0)=2", "真"),
        ("u(s)=e^(2s)", "Du(0)=1", "偽"),
    ]);
}
