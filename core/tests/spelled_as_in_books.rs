//! 教科書の略した書き方: 引数を略した $DF$・$\partial x/\partial r$、対角行列 diag の行、行列を添字に付けた写像 $T_A$、
//! 0 から数える番号、$(1,0,0,\dots)$、成分 1 つの写像の引き戻し、包含写像、媒介変数 $u,v$ の恒等式。
//! どれも真と偽を対で確かめる（答えは手計算）
#[path = "common/sets.rs"]
mod sets;

use sets::Sets;

fn read(rows: &[&str]) -> String {
    let (row, defs) = rows.split_last().unwrap();
    defs.iter().fold(Sets::new().set("line=true"), |s, d| s.def(d)).read(row).unwrap_or_else(|e| format!("誤り: {e}"))
}

fn holds(rows: &[&str]) {
    let got = read(rows);
    assert!(got.contains("（真）"), "{rows:?}: {got}");
}

fn fails(rows: &[&str]) {
    let got = read(rows);
    assert!(got.contains("（偽）"), "{rows:?}: {got}");
}

/// 媒介変数の文字 u・v の恒等式も、a・b と同じに判定する
#[test]
fn identities_in_parameters() {
    holds(&["(u+v)^2=u^2+2u v+v^2"]);
    holds(&["@det(⟦u,v;-v,u⟧)=u^2+v^2"]);
    fails(&["@det(⟦u,v;-v,u⟧)=u^2-v^2"]);
    holds(&["@det(⟦a,b;-b,a⟧)=a^2+b^2"]);
    // 値を決める式は、恒等式の偽と言わない
    assert!(!read(&["u^2+v^2=1"]).contains("（偽）"));
    assert!(!read(&["u=v^2"]).contains("（偽）"));
}

/// 引数を略した導関数は、定義の行の引数で
#[test]
fn derivatives_without_arguments() {
    let f = "F(u,v)=(u,v,uv)";
    holds(&[f, "@det ((DF)^(T)DF)=1+u^(2)+v^(2)"]);
    fails(&[f, "@det ((DF)^(T)DF)=1"]);
    let polar = ["x(r, theta )=r cos theta", "y(r, theta )=r sin theta"];
    let table = "@det(⟦@diff(r) x,@diff(theta) x;@diff(r) y,@diff(theta) y⟧)";
    holds(&[polar[0], polar[1], &format!("{table}=r")]);
    fails(&[polar[0], polar[1], &format!("{table}=r^2")]);
}

/// diag で決めた行列は、成分で書いた行列と同じ
#[test]
fn named_diagonal_matrices() {
    let (c, g) = ("C= {diag} (2,3,5)", "g= {diag} (4,1)");
    holds(&[c, "@tr ( {Lambda} ^(2)C)=31"]);
    fails(&[c, "@tr ( {Lambda} ^(2)C)=30"]);
    holds(&[c, "@det ( {Lambda} ^(2)C)=900"]);
    fails(&[c, "@det ( {Lambda} ^(2)C)=30"]);
    let f = "f(x,y)=x+2y";
    holds(&[f, g, "@bdiff(g) f=(1/4,2)"]);
    fails(&[f, g, "@bdiff(g) f=(1,2)"]);
}

/// 行列に決めた添字の m_D(λ)=… は、最小多項式の等式の主張（番号の族の定義ではない）
#[test]
fn minimal_polynomials_are_claims() {
    for d in ["D={diag}(2,2,5)", "D=⟦2,0,0;0,2,0;0,0,5⟧"] {
        holds(&[d, "m_(D)({lambda})=({lambda}-2)({lambda}-5)"]);
        fails(&[d, "m_(D)({lambda})=({lambda}-2)^2({lambda}-5)"]);
    }
}

/// 名前の付いた集合の中の条件の長さと、その積分（層ごとの積分）
#[test]
fn lengths_inside_named_sets() {
    let (f, x) = ("f(x)=x^2", "X=⦃x∣x∈([0,1])⦄");
    let level = "{lambda} (⦃x∣(x∈X)∧(f(x)<=1/4)⦄)";
    holds(&[f, x, &format!("{level}=1/2")]);
    fails(&[f, x, &format!("{level}=1/4")]);
    let half = "mu(A)={lambda}(A∩X)/2";
    holds(&[f, "X=⦃x∣x∈([-1,1])⦄", half, "F(t)=mu (⦃x∣(x∈X)∧(f(x)<=t)⦄)", "F(1/4)=1/2"]);
    let i = "I= @int(t,0,∞)({lambda} (⦃x∣(x∈X)∧(f(x)>t)⦄))";
    // 値の行 I は、右辺で集合を使っていても、集合ではない（画面はその値をスライダーとして渡す）
    assert!(!read(&[f, x, i, "I+1"]).contains("集合"));

}

/// 自分から作った集合で書いた Y=U∪V は、2 つ目の定義でなく主張
#[test]
fn sets_split_into_their_parts() {
    let rows = ["X=⦃x∣x∈([-1,1])⦄", "Y=(X∖⦃0⦄)", "U=Y∩(-2,0)", "V=Y∩(0,2)"];
    holds(&[&rows[..], &["Y=U∪V"]].concat());
    fails(&[&rows[..], &["X=U∪V"]].concat());
}

/// 各点収束の主張は、文字の範囲ごとの極限と範囲を比べて答える
#[test]
fn pointwise_limits() {
    let (f, g) = ("f_(n)(x)=n x/(1+n^2x^2)", "g_(n)(x)=x^n");
    holds(&[f, "X=⦃x∣x∈([0,1])⦄", "@forall(x∈X) @lim(n,∞) f_(n)(x)=0"]);
    fails(&[f, "X=⦃x∣x∈([0,1])⦄", "@forall(x∈X) @lim(n,∞) f_(n)(x)=1"]);
    holds(&[g, "@forall(x∈[0,1)) @lim(n,∞) g_(n)(x)=0"]);
    // 端 x = 1 だけが違う
    assert!(read(&[g, "@forall(x∈[0,1]) @lim(n,∞) g_(n)(x)=0"]).contains("反例: x = 1"));
    fails(&[g, "@forall(x∈[0,2]) @lim(n,∞) g_(n)(x)=0"]);
    holds(&["@forall(x∈(-1,1)) @sum(n,0,∞) (x^n)=1/(1-x)"]);
    fails(&["@forall(x∈(-1,1]) @sum(n,0,∞) (x^n)=1/(1-x)"]);
}

/// 部分和の極限は、無限級数の値（近い数でなく、式として等しい）
#[test]
fn limits_of_partial_sums() {
    let s = "S(N,x)=@sum(n,1,N) ((x^n)/n)";
    holds(&[s, "@lim(N,∞) S(N,-1)=- ln 2"]);
    fails(&[s, "@lim(N,∞) S(N,-1)=- ln 3"]);
    fails(&[s, "@lim(N,∞) S(N,1)=0"]);
    holds(&["@lim(N,∞) @sum(n,1,N) (1/n^2)=pi^2/6"]);
    holds(&["@lim(N,∞) (1+@sum(n,1,N) (1/2^n))=2"]);
}

/// 教科書で意味の決まっている名前 ℍ・𝔻・B_d(p,r)・proj_u v
#[test]
fn names_known_from_books() {
    let f = "f(z)=(z-i)/(z+i)";
    holds(&[f, "0∈f( {vec_H} )"]);
    fails(&[f, "1∈f( {vec_H} )"]);
    let d = "d(p,q)=abs(p_1-q_1)+abs(p_2-q_2)";
    holds(&[d, "(1/2,1/4)∈B_(d)((0,0),1)"]);
    fails(&[d, "(1/2,1/2)∈B_(d)((0,0),1)"]);
    let (u, v) = ("u=(1,1)", "v=(2,0)");
    holds(&[u, v, "{proj}_(u)v·(v- {proj}_(u)v)=0"]);
    fails(&[u, v, "{proj}_(u)v·u=1"]);
}

/// 場合分けで値を決めた点は、ほかの場合の 0/0 に関わらず決まっている
#[test]
fn chosen_cases_have_their_value() {
    let rows = ["f(z)=sin(z)/z", "g(z)=@cases(f(z),z≠0;1,z=0)"];
    holds(&[rows[0], rows[1], "g(0)=1"]);
    fails(&[rows[0], rows[1], "g(0)=2"]);
    assert!(read(&[rows[0], "f(0)=1"]).contains("0/0"));
}

/// 行列を添字に付けた写像
#[test]
fn maps_named_after_their_matrix() {
    let (a, t) = ("A=⟦1,3;2,4⟧", "T_(A)(x)=Ax");
    // 数直線の表示（⚙）では (1,2) が区間なので、平面の表示で
    let plane = |row: &str| [a, t].iter().fold(Sets::new(), |s, d| s.def(d)).read(row).unwrap();
    assert!(plane("T_(A)((1,0))=(1,2)").contains("（真）"));
    assert!(plane("T_(A)((1,0))=(1,3)").contains("（偽）"));
    let xi = "{xi} =e_1∧e_2";
    holds(&[a, t, xi, "( {Lambda} ^(2) {T_A} )( {xi} )=-2 {xi}"]);
    fails(&[a, t, xi, "( {Lambda} ^(2) {T_A} )( {xi} )=2 {xi}"]);
}

/// 番号を 0 から数える並びと、0 の続く数列
#[test]
fn lists_counted_from_zero() {
    let w = "w=(0,1,0,2)";
    holds(&[w, "@sum(i,0,2) w_(i)(w_(i+1)-w_(i))=-1"]);
    fails(&[w, "@sum(i,0,2) w_(i)(w_(i+1)-w_(i))=2"]);
    holds(&[w, "@sum(i,0,2) (w_(i+1)-w_(i))^(2)=6"]);
    // 1 から数えた行は、そのまま
    holds(&[w, "@sum(i,1,4) w_(i)=3"]);
    let shift = ["S(x)=(0,x_1,x_2,…)", "L(x)=(x_2,x_3,…)", "e=(1,0,0,…)"];
    holds(&[shift[0], shift[1], shift[2], "L(S(e))=e"]);
    fails(&[shift[0], shift[1], shift[2], "S(L(e))=e"]);
}

/// 引き戻し: 成分 1 つの写像、包含写像、範囲つきの積分
#[test]
fn pullbacks() {
    let (f, g) = ("F(t)=(t,t^(2))", "G(x,y)=xy");
    holds(&[f, g, "(G∘F)^(∗)dz=F^(∗)(G^(∗)dz)"]);
    holds(&[f, g, "(G∘F)^(∗)dz=3t^(2)dt"]);
    fails(&[f, g, "(G∘F)^(∗)dz=t^(2)dt"]);
    // 範囲を数で書いた、引き戻しの積分は数の等式
    let (circle, turn) = ("G(t)=( cos t, sin t)", "{alpha} =-y dx+x dy");
    holds(&[circle, turn, "@int({auto},0,2 pi)(G^(∗) {alpha}) =2 pi"]);
    fails(&[circle, turn, "@int({auto},0,2 pi)(G^(∗) {alpha}) =pi"]);
    let ring = "M=⦃(x,y)∣1<=x^(2)+y^(2)<=4⦄";
    let turn = "{omega} =-y dx+x dy";
    let i = "@inclusion({iota};∂M;M)";
    let line = "@intset((x,y),(x,y)∈∂(M); {form})({iota} ^(∗) {omega})";
    holds(&[ring, turn, i, &format!("{line}=6 pi")]);
    fails(&[ring, turn, i, &format!("{line}=10 pi")]);
}

/// 端に引数の入った区間の長さ。両端が動いても、逆さなら 0
#[test]
fn measures_with_moving_ends() {
    holds(&["F(t)={lambda} ([0,t])", "F(3)=3"]);
    holds(&["F(t)={lambda} ([0,t])", "F(-1)=0"]);
    fails(&["F(t)={lambda} ([0,t])", "F(3)=2"]);
    holds(&["F(t)={lambda} (⦃x∣x<=t⦄∩[-1,1])", "F(1/2)=3/2"]);
    let two = "G(s,t)={lambda} ([s,t])";
    holds(&[two, "G(-3,1)=4"]);
    holds(&[two, "G(3,1)=0"]);
    fails(&[two, "G(1,3)=3"]);
    holds(&["H(s)={lambda} ([s,s+1]∩[0,5])", "H(-1/2)=1/2"]);
    holds(&["K(t)={lambda} ([0,t]∪[2,3])", "K(5/2)=3"]);
    // 点の重みのある測度
    let m = "mu={lambda}+ {delta}_0";
    holds(&[m, "P(t)=mu ([-t,t])", "P(1)=3"]);
    fails(&[m, "P(t)=mu ([-t,t])", "P(1)=2"]);
    holds(&[m, "P(t)=mu ([1,1+t])", "P(1)=1"]);
}

/// 決めた関数の 2 つ目の式は、どの値でも等しいかを聞く文。番号の文字は整数だけ
#[test]
fn second_formula_of_a_function() {
    holds(&["g(t)=t^2-1", "g(t)=(t-1)(t+1)"]);
    holds(&["g(t)=t^2-1", "g(s)=(s-1)(s+1)"]);
    fails(&["g(t)=t^2-1", "g(t)=t^2"]);
    holds(&["k(n)=@sum(j,1,n) j", "k(n)=n(n+1)/2"]);
    fails(&["k(n)=@sum(j,1,n) j", "k(n)=n(n+1)/3"]);
    holds(&["h(u,v)=(u+v)^2", "h(u,v)=u^2+2u v+v^2"]);
    fails(&["h(u,v)=(u+v)^2", "h(u,v)=u^2+v^2"]);
    let a = "A=⟦1,2;0,3⟧";
    holds(&[a, "p(t)=@det(t {I}_2-A)", "p(t)=t^2-4t+3"]);
    fails(&[a, "p(t)=@det(t {I}_2-A)", "p(t)=t^2-4t+4"]);
}

/// 計算して決めた行列・ベクトルの N=0
#[test]
fn matrices_that_vanish() {
    fails(&["A=⟦2,1;0,2⟧", "N=A-2 {I}_2", "N=0"]);
    fails(&["A=⟦2,1;0,2⟧", "N=A-2 {I}_2", "N=O"]);
    holds(&["A=⟦2,1;0,2⟧", "N=(A-2 {I}_2)^2", "N=0"]);
}

/// 下付きの文字で動かす族は、文字がギリシャ文字でも、名前が特殊関数（$H_n$・$P_n$）と同じでも、書いたとおりの定義
#[test]
fn families_with_a_moving_subscript() {
    let g = "g_({lambda})(x)=e^(- {lambda} x)";
    holds(&[g, "g_2(0)=1"]);
    holds(&[g, "g_(1/2)(2)=e^(-1)"]);
    fails(&[g, "g_2(1)=1"]);
    let h = "H_(a)(x)= @indicator( @cases(1, a<=x; 0) )";
    holds(&[h, "H_1(3)=1"]);
    holds(&[h, "H_4(3)=0"]);
    holds(&["P_(a)(x)=a x", "P_2(3)=6"]);
    // 番号の文字の特殊関数は、そのまま
    fails(&["P_2(3)=14"]);
}

/// 番号で動く区間の上の積分: 場合分けの変わる点で区間を分けて、厳密に答える
#[test]
fn integrals_over_a_moving_interval() {
    let hump = "f_(n)(x)=n @indicator( @cases(1, 0<x<1/n; 0) )";
    holds(&["@lim(n,∞) @int(x,0,1) (n @indicator( @cases(1, 0<x<1/n; 0) ))=1"]);
    holds(&["@int(x,0,1) (@lim(n,∞) (n @indicator( @cases(1, 0<x<1/n; 0) )))=0"]);
    holds(&[hump, "@lim(n,∞) @int(x,0,1) f_(n)(x)=1"]);
    holds(&[hump, "@int(x,0,1) @lim(n,∞) f_(n)(x)=0"]);
    fails(&[hump, "@int(x,0,1) @lim(n,∞) f_(n)(x)=1"]);
    fails(&[hump, "@lim(n,∞) @int(x,0,1) f_(n)(x)=0"]);
    // 山の動く先が、積分の範囲の外
    holds(&["@lim(n,∞) @int(x,0,5) (@indicator( @cases(1, n<x<n+1; 0) ))=0"]);
    // 多項式でない中身も、区間ごとに
    holds(&["@int(x,0,2) (@cases(e^x, x<1; 0))=e-1"]);
    holds(&["@lim(n,∞) @int(x,0,1) (@cases(e^x, x<1-1/n; 0))=e-1"]);
    holds(&["@lim(k,∞) @int(x,0,1) (k x^k)=1"]);
    fails(&["@lim(k,∞) @int(x,0,1) (k x^k)=0"]);
    let power = "f_(n)(x)=n x^n";
    holds(&[power, "@lim(n,∞) @int(x,0,1) f_(n)(x)=1"]);
    holds(&[power, "@int(x,0,1) @lim(n,∞) f_(n)(x)=0"]);
    fails(&[power, "@int(x,0,1) @lim(n,∞) f_(n)(x)=1"]);
}

/// 上極限・下極限の、もとの定義（後ろの番号だけの上限の下限・その極限）
#[test]
fn limsup_by_its_definition() {
    let a = "a_(n)=(-1)^n (1+1/n)";
    for form in ["@infof(⦃@supof(⦃a_(n)∣n>=N⦄)∣N>=1⦄)", "@infof(⦃@supof(⦃a_(n)∣n>=N⦄)∣N∈ℕ⦄)", "@inf(N∈ℤ∩[1,∞)) @sup(n∈ℤ∩[N,∞)) a_(n)", "@lim(N,∞) @sup(n∈ℤ∩[N,∞)) a_(n)", "@lim(N,∞) @supof(⦃a_(n)∣n>=N⦄)"] {
        holds(&[a, &format!("{form}=1")]);
        fails(&[a, &format!("{form}=2")]);
    }
    for form in ["@supof(⦃@infof(⦃a_(n)∣n>=N⦄)∣N>=1⦄)", "@sup(N∈ℤ∩[1,∞)) @inf(n∈ℤ∩[N,∞)) a_(n)", "@lim(N,∞) @inf(n∈ℤ∩[N,∞)) a_(n)"] {
        holds(&[a, &format!("{form}=-1")]);
        fails(&[a, &format!("{form}=1")]);
    }
    // 全部の番号の上限は、上極限と違う（a_2 = 3/2）
    holds(&[a, "@supof(⦃a_(n)∣n>=1⦄)=3/2"]);
}

/// 番号で書いた偏微分は、関数の行の引数の順
#[test]
fn partials_by_number() {
    let f = "f(x,y)=x^2 y^3";
    holds(&[f, "@diff(1) f(1,2)=16"]);
    fails(&[f, "@diff(1) f(1,2)=12"]);
    holds(&[f, "@diff(1) @diff(2) f(1,2)=24"]);
    holds(&[f, "@diff(2) ^(2)f(1,2)=12"]);
    holds(&["g(p,q)=p^2 q^3", "@diff(2) g(1,2)=12"]);
    holds(&[f, "@at(@pdiff(1) f,x,1,y,2) =16"]);
    fails(&[f, "@at(@pdiff(1) f,x,1,y,2) =12"]);
    // 微分してから、点を入れる
    holds(&[f, "@diff(1) f(x,y)=2x y^3"]);
    assert!(read(&[f, "@diff(3) f(1,2)=0"]).contains("引数は 2 個"));
}

/// 成分で決めた行列の大きさは、右辺の点・偏微分から決まる
#[test]
fn matrices_from_entries_without_ranges() {
    let (f, h) = ("f(x,y)=x^2+3x y+5y^2", "H_(ij)= @diff(i) @diff(j) f(0,0)");
    holds(&[f, h, "@det H=11"]);
    fails(&[f, h, "@det H=10"]);
    holds(&[f, h, "@det H>0"]);
    let (u, v, t) = ("u=(1,2,3)", "v=(4,5,6)", "T_(ij)=u_(i)v_(j)");
    holds(&[u, v, t, "@tr T=32"]);
    fails(&[u, v, t, "@tr T=30"]);
    holds(&[u, v, t, "T_(12)=5"]);
    holds(&[u, v, t, "@rank T=1"]);
}

/// 文字で動かす族に、整数でない値・文字のままの値を入れた等式
#[test]
fn members_of_a_family_at_any_value() {
    let g = "g_({lambda})(x)=e^(-{lambda}x)";
    holds(&[g, "g_(1/2)(2)=e^(-1)"]);
    fails(&[g, "g_(1/2)(2)=e^(-2)"]);
    let f = "f_(a)(x)=a x";
    holds(&[f, "f_(a)(1)=a"]);
    holds(&[f, "f_(2)(3)=6"]);
}

/// 条件付き確率は、共通部分との比
#[test]
fn conditional_probability() {
    let (a, b) = ("A=⦃2,4,6⦄", "B=⦃4,5,6⦄");
    holds(&[a, b, "P(A∣B)=2/3"]);
    fails(&[a, b, "P(A∣B)=1/2"]);
    // 画面は、集合の定義を括弧で包んで渡す
    holds(&["A=(⦃2,4,6⦄)", "B=(⦃4,5,6⦄)", "P(A∣B)=2/3"]);
    fails(&["A=(⦃2,4,6⦄)", "B=(⦃4,5⦄∪⦃6⦄)", "P(A∣B)=1/2"]);
    let (i, j, p) = ("A=⦃x∣x∈([0,2])⦄", "B=⦃x∣x∈([1,4])⦄", "P(S)=(({lambda} (S))/(6))");
    holds(&[i, j, p, "P(A∣B)=1/3"]);
    fails(&[i, j, p, "P(A∣B)=1/6"]);
}

/// 64 個を超える集合の和も、数直線の区間の並びに
#[test]
fn unions_of_many_intervals() {
    let u = "U_(n)=(n,n+1/2)";
    let got = read(&[u, "@bigcup(n; 1<=n<=100) U_(n)"]);
    assert!(!got.contains("誤り"), "{got}");
    holds(&[u, "50.25∈@bigcup(n; 1<=n<=100) U_(n)"]);
    fails(&[u, "50.75∈@bigcup(n; 1<=n<=100) U_(n)"]);
}

/// 番号の付いた作用素 $(T_af)(x)=f(x-a)$
#[test]
fn operators_with_an_index() {
    let (f, t) = ("f(x)=x^2+x", "(T_(a)f)(x)=f(x-a)");
    holds(&[f, t, "(T_(1)f)(3)=6"]);
    fails(&[f, t, "(T_(1)f)(3)=5"]);
    holds(&[f, t, "(T_(1)(T_(2)f))(x)=(T_(3)f)(x)"]);
    fails(&[f, t, "(T_(1)(T_(2)f))(x)=(T_(2)f)(x)"]);
    holds(&[t, "(T_( pi )sin)(x)=-sin(x)"]);
    // ギリシャ文字の名前（頭を括弧で包んだもの）: f(3−1) = 6
    let shift = "( {tau}_(c)f)(x)=f(x-c)";
    holds(&[f, shift, "( {tau}_(1)f)(3)=6"]);
    fails(&[f, shift, "( {tau}_1f)(3)=12"]);
    holds(&[f, shift, "( {tau}_1( {tau}_2f))(x)=( {tau}_3f)(x)"]);
    // D を決めれば、画面が番号の偏微分にして渡す D_2 f も、決めた作用素: f(2·3) = 42、偏微分なら 0
    let scale = "(D_(c)f)(x)=f(cx)";
    holds(&[f, scale, "( @pdiff(2) f )(3)=42"]);
    fails(&[f, scale, "( @pdiff(2) f )(3)=0"]);
    // 番号がギリシャ文字: 頭の {D_lambda} も、数の D_3（f(3) = 12）も同じ作用素
    let lambda = "( {D_lambda} f)(x)=f( {lambda} x)";
    holds(&[f, lambda, "( @pdiff(3) f )(1)=12"]);
    fails(&[f, lambda, "( @pdiff(3) f )(1)=0"]);
    holds(&[f, lambda, "(D_(2)f)(1)=6"]);
    // ずらしてから縮めると f(2x−1)、縮めてからずらすと f(2x−2)
    holds(&[f, t, scale, "( @pdiff(2) (T_(1)f))(x)=f(2x-1)"]);
    holds(&[f, t, scale, "(T_(1)( @pdiff(2) f ))(x)=f(2x-2)"]);
    fails(&[f, t, scale, "(T_(1)( @pdiff(2) f ))(x)=f(2x-1)"]);
    // 順序で変わる 2 つの作用素
    let d = "(D_(r)f)(x)=f(r x)";
    holds(&[f, t, d, "(D_(2)(T_(1)f))(x)=f(2x-1)"]);
    fails(&[f, t, d, "(D_(2)(T_(1)f))(x)=(T_(1)(D_(2)f))(x)"]);
}

/// 端の動く積分の方程式は、微分した方程式と初期値で解く
#[test]
fn integral_equations() {
    let square = "u(t)=1+@int(s,0,t)(u(s)^2)";
    holds(&[square, "u(1/2)=2"]);
    fails(&[square, "u(1/2)=3/2"]);
    let grow = "y(x)=1+@int(t,0,x)(y(t))";
    holds(&[grow, "y(1)=e"]);
    // 核が t を使う: u'' = −u, u(0) = 0, u'(0) = 1
    let wave = "u(t)=t-@int(s,0,t)((t-s)u(s))";
    holds(&[wave, "u( pi /2)=1"]);
    fails(&[wave, "u( pi /2)=0"]);
    // 残る積分が元の積分と同じ: u' = 2u − 1
    let same = "u(t)=1+@int(s,0,t)(e^(t-s)u(s))";
    holds(&[same, "u(1)=(1+e^2)/2"]);
    fails(&[same, "u(1)=e"]);
}

/// 決めていない d の等式 1 行だけなら、外微分
#[test]
fn the_exterior_derivative_twice() {
    holds(&["d(d(x y z))=0"]);
    holds(&["d(d(x^2 y))=0"]);
    // ほかの行が d を決めていれば、その d
    assert!(!read(&["d(t)=t+1", "d(d(x))=0"]).contains("係数"));
}

/// 決めた数列の収束 $a_n\to L$
#[test]
fn a_sequence_tends_to_a_number() {
    holds(&["a_(n)=1/n", "@tends((a_(n)),(0))"]);
    fails(&["a_(n)=1/n", "@tends((a_(n)),(1))"]);
    fails(&["a_(n)=(-1)^(n)", "@tends((a_(n)),(1))"]);
    holds(&["a_(n)=(1+1/n)^(n)", "@tends((a_(n)),(e))"]);
}

/// 減衰する振動のエネルギー: 指数関数と三角関数の積の和の符号
#[test]
fn the_energy_of_a_damped_oscillation_decreases() {
    let rows = ["u(t)=e^(-t)sin(t)", "E(t)=u'(t)^(2)/2+u(t)^(2)"];
    let with = |last: &'static str| [rows[0], rows[1], last];
    for t in ["@forall(t) E'(t)<=0", "@forall(t) E(t)>=0", "@forall(t) E(t)>0", "@forall(t∈[0,∞)) E'(t)<=0", "@forall(t) E'(t)=-2u'(t)^(2)", "@forall(t) u''(t)+2u'(t)+2u(t)=0", "@forall(t) sin(t)+cos(t)<=3/2", "@forall(t) sin(2 pi t)^(2)<=1"] {
        holds(&with(t));
    }
    for t in ["@forall(t) E'(t)<0", "@forall(t) E'(t)<=-1", "@forall(t) sin(t)+cos(t)<=7/5", "@forall(t) sin(t)<1"] {
        fails(&with(t));
    }
}

/// 名前を付けた剰余の群を、部分集合の集合・位相・核の台に
#[test]
fn a_named_residue_group_is_a_set_of_sets() {
    let got = read(&["G=ℤ/6ℤ", "⦃H⊆G∣0∈H∧ @forall(x∈H) @forall(y∈H) (x-y)%%6∈H⦄"]);
    assert!(got.contains("4 個") && got.contains("{0, 2, 4}"), "{got}");
    let got = read(&["G=ℤ/6ℤ", "⦃H⊆G∣0∈H∧ @forall(x∈H) @forall(y∈H) x-y∈H⦄"]);
    assert!(got.contains("4 個"), "{got}");
    let got = read(&["G=ℤ/6ℤ", "f(x)=x%%3", "@ker f"]);
    assert!(got.contains("0, 3"), "{got}");
    let topology = ["G=ℤ/2ℤ", "T=(⦃∅,⦃0⦄,G⦄)", "m(x,y)=(x+y)%%2", "P(a,U)=⦃x∣(x∈G)∧(m(a,x)∈U)⦄"];
    let with = |last: &'static str| topology.iter().copied().chain([last]).collect::<Vec<_>>();
    holds(&with("P(0,⦃0⦄)∈T"));
    fails(&with("P(1,⦃0⦄)∈T"));
}

/// 台と族だけを書いた位相の中の閉包 $\overline A$（空間の行 $(X,T)$ が無くても）
#[test]
fn closures_in_a_listed_topology() {
    let space = ["X=(⦃a,b,c⦄)", "T=(⦃∅,⦃a⦄,⦃a,b⦄,X⦄)", "A=(⦃b⦄)"];
    let with = |last: &'static str| read(&[space[0], space[1], space[2], last]);
    for t in ["conj(A)", "@cl(A)"] {
        assert!(with(t).contains("b, c") && with(t).contains("(X, T)"), "{t}: {}", with(t));
    }
    assert!(with("@interior(A)").contains("空集合"), "{}", with("@interior(A)"));
    assert!(read(&["X=(⦃a,b,c⦄)", "A=(⦃b⦄)", "@cl(A)"]).contains("誤り"));
    // 族を書いていなければ、数直線の閉包のまま
    assert!(!read(&["X=(⦃1,2,3⦄)", "A=(⦃2⦄)", "@cl(A)"]).contains("(X, T)"));
}

/// 名前を付けた数の環 R=ℤ とイデアル I=4ℤ、単元の全部 R^×
#[test]
fn named_number_rings() {
    let ring = ["R=ℤ", "I=4ℤ"];
    let with = |more: &[&'static str]| ring.iter().copied().chain(more.iter().copied()).collect::<Vec<_>>();
    let shows = |more: &[&'static str], mark: &str| {
        let got = read(&with(more));
        assert!(got.contains(mark), "{more:?}: {got}");
    };
    shows(&["R/I"], "4 個の類");
    shows(&["R^(×)"], "−1, 1");
    shows(&["⦃a∣(a∈R)∧(@exists(b∈R) ab=1)⦄"], "−1, 1");
    holds(&with(&["a∼b⇔a-b∈I", "@gauss(3)^(2)= @gauss(1)"]));
    fails(&with(&["a∼b⇔a-b∈I", "@gauss(2)^(2)= @gauss(2)"]));
    holds(&["2∈ℝ^(×)"]);
    fails(&["0∈ℝ^(×)"]);
    holds(&with(&["8∈I"]));
    fails(&with(&["6∈I"]));
}

/// 根の集合 V_K(p) の p が、決めた関数の名前
#[test]
fn zeros_of_a_named_polynomial() {
    for (rows, mark) in [
        (&["p(x)=x^2+1", "V_(ℂ)(p)"][..], "{−i, i}"),
        (&["p(x)=x^2+1", "V_(ℝ)(p)"], "∅（0 個）"),
        (&["p(x)=x^2-2", "V_(ℝ)(p)"], "2 個"),
        (&["q(t)=t^2-4", "V_(ℚ)(q)"], "{−2, 2}"),
        // (A-2I)²v=0 の解の全部
        (&["A=⟦2,1;0,2⟧", "⦃v∣(v∈[-∞,∞]×[-∞,∞])∧((A-2I)^(2)v=0)⦄"], "2 次元"),
        (&["A=⟦2,1;0,2⟧", "⦃v∣(v∈[-∞,∞]×[-∞,∞])∧((A-2I)v=0)⦄"], "1 次元"),
    ] {
        let got = read(rows);
        assert!(got.contains(mark), "{rows:?}: {got}");
    }
}

/// 単位円周 S^1・単位球面 S^2 の標準の記号
#[test]
fn standard_spheres() {
    holds(&["(1,0,0)∈S^( 2)"]);
    fails(&["(1,1,0)∈S^( 2)"]);
    holds(&["C=S^(1)", "(0,1)∈C"]);
    holds(&["S=S^( 2)", "(0,0,1)∈S"]);
    fails(&["S= {vec_S} ^(2)", "(0,0,2)∈S"]);
    // 数の式の S は、累乗のまま
    assert!(read(&["y=S^(2)"]).contains("'S'"), "{}", read(&["y=S^(2)"]));
}

/// 留数の公式: 極の分母を払った式の微分の、極での値と極限
#[test]
fn residues_by_the_derivative() {
    let f = "f(z)=((e^(z))/(z^(2)))";
    holds(&[f, "@at(@diff(z) (z^(2)f(z)),z,0)=1"]);
    fails(&[f, "@at(@diff(z) (z^(2)f(z)),z,0)=2"]);
    holds(&["@lim(z,i) (@diff(z) ((z-i)^(2)/(z^(2)+1)^(2)))=-i/4"]);
    fails(&["@lim(z,i) (@diff(z) ((z-i)^(2)/(z^(2)+1)^(2)))=i/4"]);
    // 近づく向きで値が違うものは、今までどおり値を出さない
    let k = read(&["@lim(z,0) conj(z)/z"]);
    assert!(k.contains("極限は存在しません"), "{k}");
}

/// 決めたベクトルを、同じ名前の引数に渡した値の主張
#[test]
fn a_map_at_the_decided_vectors() {
    let rows = ["u=(1,2)", "v=(2,1)", "P(u,v)=((u·v)/(u·u))u"];
    let with = |row: &'static str| rows.iter().copied().chain([row]).collect::<Vec<_>>();
    holds(&with("P(u,v)=(4/5,8/5)"));
    fails(&with("P(u,v)=v"));
    holds(&with("P(u,u)=u"));
}

/// 階段図は、関数と始まりの値からも
#[test]
fn a_cobweb_of_a_function() {
    use graph_core::equation::{Plot, Space};
    let params = graph_core::eval::Params::new();
    let of = |row: &str| {
        let _d = graph_core::generic::install("f(x)=3x*(1-x)", &mut [row.to_string()], &params).unwrap();
        graph_core::equation::compile_with(row, &params, &Space::standard())
    };
    let Ok(Plot::Points { points, line: true, .. }) = of("@cobweb (f,0.5,2)") else { panic!("階段図") };
    assert_eq!(points, vec![[0.5, 0.5, 0.0], [0.5, 0.75, 0.0], [0.75, 0.75, 0.0], [0.75, 0.5625, 0.0], [0.5625, 0.5625, 0.0]]);
    assert!(of("@cobweb (g,0.5,2)").is_err());
}

/// 事象の独立 A ⟂ B
#[test]
fn independent_events() {
    let (a, b, c, p) = ("A=(⦃1,2⦄)", "B=(⦃1,3⦄)", "C=(⦃1,2,3⦄)", "P(S)= {count} (S) /4");
    holds(&[a, b, p, "A⟂B"]);
    fails(&[a, c, p, "A⟂C"]);
    holds(&["{Omega}=(⦃1,2,3,4⦄)", a, b, "A⟂B"]);
    fails(&["{Omega}=(⦃1,2,3,4⦄)", a, c, "A⟂C"]);
    assert!(read(&[a, b, "A⟂B"]).contains("Ω"), "{}", read(&[a, b, "A⟂B"]));
    // ベクトルなら直交
    holds(&["u=(1,2)", "v=(2,-1)", "u⟂v"]);
    fails(&["u=(1,2)", "v=(2,1)", "u⟂v"]);
}

/// 小数を n 桁で切った列と、⌊nx⌋/n の極限
#[test]
fn truncated_decimals() {
    let a = "a_(n)=((floor(10^(n) sqrt(2)))/(10^(n)))";
    holds(&[a, "@tends((a_(n)),(sqrt(2)))"]);
    fails(&[a, "@tends((a_(n)),(1.4142))"]);
    holds(&["@lim(n,∞) (floor(n*π)/n)=π"]);
    fails(&["@lim(n,∞) (floor(n*π)/n)=3"]);
    // 分母が大きくならなければ、段は残る
    fails(&["@lim(x,∞) (floor(x)/x-floor(1/2)/2)=1/2"]);
}

/// 平面の写像で生成した群の位数・軌道・固定部分群（正方形の対称は 8 個）
#[test]
fn a_group_generated_by_maps_of_the_plane() {
    let base = ["r(x,y)=(-y,x)", "s(x,y)=(x,-y)", "G= @dot(r,s)", "p=(1,0)", "O(p)=⦃g(p)∣g∈G⦄", "H(p)=⦃g∣(g∈G)∧(g(p)=p)⦄"];
    let with = |row: &'static str| base.iter().copied().chain([row]).collect::<Vec<_>>();
    for row in ["abs(G)=8", "abs(O(p))=4", "abs(H(p))=2", "abs(G)= abs(O(p)) abs(H(p))", "abs(O((1,2)))=8", "abs(O((0,0)))=1", "O(p)=⦃(1,0),(0,1),(-1,0),(0,-1)⦄", "(0,-1)∈O(p)"] {
        holds(&with(row));
    }
    for row in ["abs(G)=4", "abs(O(p))=8", "abs(H(p))=1", "abs(O((1,2)))=4", "O(p)=⦃(1,0),(0,1)⦄", "(1,1)∈O(p)"] {
        fails(&with(row));
    }
    // 生成元 3 つ: 群の行も読む（前は「@dot の引数は 2 個です」）。座標の入れかえと符号は 3!·2³ = 48 個
    let cube = ["r(x,y,z)=(y,z,x)", "s(x,y,z)=(y,x,z)", "q(x,y,z)=(-x,y,z)", "K= @dot(r,s,q)"];
    // 画面は、群の行も定義として渡す
    let row = |rows: &[&str]| read(&[rows, &rows[rows.len() - 1..]].concat());
    assert!(row(&cube).starts_with("K の定義") && row(&cube).contains("48 個の元の群"), "{}", row(&cube));
    holds(&[cube[0], cube[1], cube[2], cube[3], "abs(K)=48"]);
    fails(&[cube[0], cube[1], cube[2], cube[3], "abs(K)=24"]);
    // 平面の 3 つの折り返し（四元群 V₄ は 2 つで足りるので、3 つ目を足しても 4 個）
    let four = ["a(x,y)=(x,-y)", "b(x,y)=(-x,y)", "c(x,y)=(-x,-y)", "V= @dot(a,b,c)"];
    assert!(row(&four).contains(" 4 個の元の群"), "{}", row(&four));
    // 終わらない 3 つは、元の数を言わない
    let endless = row(&["a(x,y)=(x+1,y)", "b(x,y)=(-x,y)", "c(x,y)=(x,-y)", "V= @dot(a,b,c)"]);
    assert!(endless.contains("並べられません"), "{endless}");
    // 60° の回転 1 つは 6 個、1 ラジアンの回転は終わらない
    let turn = "r(x,y)=(cos(π/3)x-sin(π/3)y,sin(π/3)x+cos(π/3)y)";
    holds(&[turn, "G= @gen(r)", "abs(G)=6"]);
    let endless = read(&["r(x,y)=(cos(1)x-sin(1)y,sin(1)x+cos(1)y)", "G= @gen(r)", "abs(G)=6"]);
    assert!(endless.contains("並べられません"), "{endless}");
}

/// 決めた集合の、数える測度と長さの等式
#[test]
fn measures_of_a_named_set() {
    let (a, m) = ("A=(ℤ∩[-2,2])", "mu = {count}");
    holds(&[a, m, "mu (A)=5"]);
    fails(&[a, m, "mu (A)=6"]);
    holds(&[a, "{lambda} (A)=0"]);
    fails(&[a, "{lambda} (A)=5"]);
}

/// 名前を付けない構造 (G,m)・(ℝ,d)
#[test]
fn a_structure_given_by_a_function() {
    let z6 = read(&["G=(⦃0,1,2,3,4,5⦄)", "m(a,b)=(a+b)%%6", "(G,m)"]);
    assert!(z6.contains("可換群 (G, m)") && z6.contains("元 6 個"), "{z6}");
    let less = read(&["G=(⦃0,1,2,3,4,5⦄)", "m(a,b)=(a b)%%6", "(G,m)"]);
    assert!(!less.contains("群 (G, m)"), "{less}");
    let d = read(&["d(x,y)=abs(x-y)", "(ℝ,d)"]);
    assert!(d.contains("距離"), "{d}");
}

/// 商の行 X/∼ を書く前の、はり合わせの問い
#[test]
fn a_gluing_before_its_quotient() {
    let (x, g) = ("X=⦃(x,y)∣(x,y)∈[0,1]×[-1,1]⦄", "(0,t)∼(1,-t)");
    holds(&[x, g, "(0,1)∼(1,-1)"]);
    fails(&[x, g, "(0,1)∼(1,1)"]);
    let row = read(&[x, g]);
    assert!(row.contains("はり合わせ"), "{row}");
}
