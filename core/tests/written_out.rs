//! 教科書の定義の式のまま書いた行（点を 1 文字で書いた集合・命題変数の量化・凸の定義）。真の行と偽の行を対で確かめる
#[path = "common/view.rs"]
mod view;
use view::Sheet;

fn kind(lines: &[&str]) -> String {
    match Sheet::new(lines).read(lines.len() - 1) {
        Ok(l) => l.kind,
        Err(e) => format!("誤り: {e}"),
    }
}

fn judged(truth: bool, lines: &[&str]) {
    let k = kind(lines);
    let want = if truth { "成り立つ（真）" } else { "成り立たない（偽）" };
    assert!(k.starts_with(want), "{lines:?}: {k}");
}

const PAIRS: [&str; 2] = ["A=(⦃(0,0),(1,0)⦄)", "B=(⦃(0,0),(0,1)⦄)"];
const DISC: &str = "A=(⦃(x,y)∣x^2+y^2<=1⦄)";

/// 点の集合の和・スカラー倍を、要素の式で書いた定義と比べる
#[test]
fn sums_of_point_sets() {
    let on = |t, last| judged(t, &[PAIRS[0], PAIRS[1], last]);
    on(true, "A+B=⦃a+b∣a∈A, b∈B⦄");
    on(true, "⦃a+b∣a∈A, b∈B⦄=⦃(0,0),(1,0),(0,1),(1,1)⦄");
    on(false, "⦃a+b∣a∈A, b∈B⦄=⦃(0,0),(1,0),(0,1),(2,1)⦄");
    on(true, "⦃a+b∣a∈A, b∈B⦄⊆⦃(0,0),(1,0),(0,1),(1,1),(5,5)⦄");
    on(true, "⦃2a∣a∈A⦄=⦃(0,0),(2,0)⦄");
    on(false, "⦃2a∣a∈A⦄=⦃(0,0),(1,0)⦄");
    judged(true, &[DISC, "⦃2a∣a∈A⦄=⦃(x,y)∣x^2+y^2<=4⦄"]);
    judged(false, &[DISC, "⦃2a∣a∈A⦄=⦃(x,y)∣x^2+y^2<=1⦄"]);
    judged(true, &[DISC, "⦃a+(1,2)∣a∈A⦄=⦃(x,y)∣(x-1)^2+(y-2)^2<=1⦄"]);
    judged(false, &[DISC, "⦃a+(1,2)∣a∈A⦄=⦃(x,y)∣(x+1)^2+(y+2)^2<=1⦄"]);
}

/// {x ∈ ℝ² ∣ Ax = 0}・{v ∣ Av = 2v} と、座標・生成元で書いた集合
#[test]
fn solution_spaces() {
    const V: &str = "(v∈[-∞,∞]×[-∞,∞])";
    let set = |cond: &str| format!("⦃v∣{V}∧({cond})⦄");
    let m = "A=⟦1,2;2,4⟧";
    judged(true, &[m, &format!("{}=⦃t(-2,1)∣t∈ℝ⦄", set("Av=0"))]);
    judged(false, &[m, &format!("{}=⦃t(2,1)∣t∈ℝ⦄", set("Av=0"))]);
    judged(true, &[m, &format!("{}=⦃(x,y)∣x+2y=0⦄", set("Av=0"))]);
    judged(true, &[m, &format!("(-2,1)∈{}", set("Av=0"))]);
    judged(false, &[m, &format!("(2,1)∈{}", set("Av=0"))]);
    judged(true, &["A=⟦1,2;3,4⟧", &format!("{}=⦃(0,0)⦄", set("Av=0"))]);
    judged(true, &["A=⟦1,2;3,4⟧", &format!("{}=⦃(-1,1)⦄", set("Av=(1,1)"))]);
    judged(false, &["A=⟦1,2;3,4⟧", &format!("{}=⦃(1,1)⦄", set("Av=(1,1)"))]);
    judged(true, &["A=⟦2,0;0,3⟧", &format!("{}=⦃t(1,0)∣t∈ℝ⦄", set("Av=2v"))]);
    judged(false, &["A=⟦2,0;0,3⟧", &format!("{}=⦃t(0,1)∣t∈ℝ⦄", set("Av=2v"))]);
    judged(true, &[&format!("{}=⦃(x,y)∣x+2y=0⦄", set("v*(1,2)=0"))]);
    judged(false, &[&format!("{}=⦃(x,y)∣x-2y=0⦄", set("v*(1,2)=0"))]);
}

/// 命題変数を動く ∀・∃（反例の値つき）
#[test]
fn quantified_truth_values() {
    judged(true, &["@forall(p,q) ¬(p∧q)⇔¬p∨¬q"]);
    judged(true, &["@forall(p) @forall(q) (p⇒q)⇔(¬q⇒¬p)"]);
    judged(false, &["@forall(p,q) (p⇒q)⇔(q⇒p)"]);
    assert!(kind(&["@forall(p,q) (p⇒q)⇔(q⇒p)"]).contains("反例: p ⊤、q ⊥"), "{}", kind(&["@forall(p,q) (p⇒q)⇔(q⇒p)"]));
    judged(true, &["@forall(p) @exists(q) p⊕q"]);
    judged(false, &["@exists(q) @forall(p) p⊕q"]);
}

/// 凸の定義 (1−t)p + tq ∈ C
#[test]
fn convexity_from_the_definition() {
    let on = |t, c: &str| judged(t, &[&format!("C=({c})"), "@forall(p∈C) @forall(q∈C) @forall(t∈[0,1]) (1-t)p+tq∈C"]);
    on(true, "⦃(x,y)∣x^2+y^2<=1⦄");
    on(true, "⦃(x,y)∣x^2+y^2<1⦄");
    on(true, "⦃(x,y)∣y>=x^2⦄");
    on(true, "⦃(x,y)∣x>=0,y>=0,x+y<=1⦄");
    on(true, "⦃(x,y)∣x^2/4+y^2<=1, y>=0⦄");
    on(false, "⦃(x,y)∣1<=x^2+y^2<=4⦄");
    on(false, "⦃(x,y)∣x^2+y^2=1⦄");
    on(false, "⦃(x,y)∣y<=x^2⦄");
}

/// 集合の比較の中でも、∀y の y は束縛した文字（劣微分の定義）
#[test]
fn bound_letters_named_like_axes() {
    judged(true, &["f(x)=abs(x)", "⦃s∣(s∈ℝ)∧(@forall(y∈ℝ) f(y)>=f(0)+s(y-0))⦄=[-1,1]"]);
    judged(false, &["f(x)=abs(x)", "⦃s∣(s∈ℝ)∧(@forall(y∈ℝ) f(y)>=f(0)+s(y-0))⦄=[0,1]"]);
    judged(true, &["f(x)=x^2", "⦃s∣(s∈ℝ)∧(@forall(y∈ℝ) f(y)>=f(1)+s(y-1))⦄=⦃2⦄"]);
}

/// 存在しない極限を値と結んだ主張は、誤りでなく偽
#[test]
fn claims_about_missing_limits() {
    judged(false, &["@mlim((x,y),(0,0)) ((x*y)/(x^2+y^2))=0"]);
    judged(true, &["@mlim((x,y),(0,0)) ((x^2*y)/(x^2+y^2))=0"]);
    let f = ["f(x,y)=(x^2,x*y)", "A=⟦2,0;2,1⟧", "@mlim((h,k),(0,0)) ((@norm(f(1+h,2+k)-f(1,2)-A ⟦h;k⟧))/(sqrt(h^2+k^2)))=0"];
    judged(true, &f);
    judged(false, &[f[0], "A=⟦2,1;2,1⟧", f[2]]);
}

/// 端に x のある積分の等式（たたみ込みの定義）の、厳密な答え
#[test]
fn integrals_up_to_x() {
    let answer = |lines: &[&str]| {
        let (row, defs) = lines.split_last().unwrap();
        graph_core::exact_eval(row, &defs.join("\n"), "", &[], "", 0.0).latex()
    };
    let has = |lines: &[&str], word: &str| {
        let a = answer(lines);
        assert!(a.contains(word), "{lines:?}: {a}");
    };
    let (f, g) = ("f(x)=x", "g(x)=e^x");
    has(&[f, g, "@int(t,0,x)(f(t)g(x-t))=e^x-x-1"], "\\mathbb{R}");
    has(&[f, g, "@int(t,0,x)(f(t)g(x-t))=e^x-x"], "解はありません");
    has(&["@int(t,0,x)(cos(t))=sin(x)"], "\\mathbb{R}");
    // 途中で発散する中身は、数を入れただけでは確かめられない
    let open = answer(&["@int(t,0,x)(1/(1-t))=-ln(abs(1-x))"]);
    assert!(!open.contains("\\mathbb{R}"), "{open}");
}

/// 数と単位の和で決めた名前は四元数。決めた行の読めない名前では、真偽を言わない
#[test]
fn products_that_do_not_commute() {
    let (p, q) = ("p=1+2i+3j", "q=2-k");
    judged(false, &[p, q, "pq=qp"]);
    judged(true, &[p, q, "conj(pq)=conj(q) conj(p)"]);
    judged(false, &[p, q, "conj(pq)=conj(p) conj(q)"]);
    // 宣言つきでも同じ
    judged(false, &["p,q∈{vec_H}", p, q, "pq=qp"]);
    // 数の無い 2i+3j は、ベクトルの書き方でもあるので決めない。決めた行が読めないなら、真とも言わない
    let unknown = kind(&["p=2i+3j", "pq=qp"]);
    assert!(!unknown.contains("（真）"), "{unknown}");
    // 数の文字だけで決めた名前は、今までどおり数
    judged(true, &["p=a+m", "pr=rp"]);
}

/// 点を動く ∀ の中の、成分の番号を動かす和
#[test]
fn component_sums_under_a_quantifier() {
    judged(true, &["@forall(x∈ℝ^(5)) @forall(y∈ℝ^(5)) x*y= @sum(i,1,5) x_(i)y_(i)"]);
    judged(false, &["@forall(x∈ℝ^(5)) @forall(y∈ℝ^(5)) x*y= @sum(i,1,4) x_(i)y_(i)"]);
    // 名前と次元を変えて
    judged(true, &["@forall(v∈ℝ^(6)) @norm(v)^(2)= @sum(j,1,6) v_(j)^(2)"]);
    judged(false, &["@forall(v∈ℝ^(6)) @norm(v)^(2)= @sum(j,1,5) v_(j)^(2)"]);
}

/// 文字のままの行列式の公式
#[test]
fn determinant_formulas_in_letters() {
    judged(true, &["@det(⟦a,b;c,d⟧)=ad-bc"]);
    let wrong = kind(&["@det(⟦a,b;c,d⟧)=ad+bc"]);
    assert!(wrong.contains("（偽）。反例"), "{wrong}");
    // 右辺に無い文字のある式は、主張でなく方程式のまま
    let equation = kind(&["@det(⟦a,b;c,d⟧)=0"]);
    assert!(!equation.contains("（偽）"), "{equation}");
}

/// 「k 倍」を ∃ で書いた関係の、同値関係の公理
#[test]
fn multiples_written_with_a_quantifier() {
    let three = "R=(⦃(x,y)∣(x∈ℤ)∧(y∈ℤ)∧(@exists(k∈ℤ) x-y=3k)⦄)";
    let sum = "R=(⦃(x,y)∣(x∈ℤ)∧(y∈ℤ)∧(@exists(k∈ℤ) x+y=3k)⦄)";
    let through = "@forall(x∈ℤ) @forall(y∈ℤ) @forall(z∈ℤ) ((x,y)∈R∧(y,z)∈R⇒(x,z)∈R)";
    judged(true, &[three, "@forall(x∈ℤ) (x,x)∈R"]);
    judged(true, &[three, through]);
    judged(true, &[sum, "@forall(x∈ℤ) @forall(y∈ℤ) ((x,y)∈R⇒(y,x)∈R)"]);
    judged(false, &[sum, "@forall(x∈ℤ) (x,x)∈R"]);
    judged(false, &[sum, through]);
}

/// 決めた演算の法則を、∀ を書かずに文字のまま書いた行。右辺でも同じ演算を使う行は、決め直しではない
#[test]
fn laws_of_a_chosen_operation() {
    let (minus, sum) = ("a⊛b=a-b", "x⊛y=x+y+x*y");
    let through = "(a⊛b)⊛c=a⊛(b⊛c)";
    for (rule, truth) in [(minus, false), (sum, true)] {
        for law in ["a⊛b=b⊛a", through] {
            let k = kind(&[rule, law]);
            assert!(k.contains(if truth { "（真）" } else { "（偽）" }), "{rule}, {law}: {k}");
        }
    }
}

/// 座標の名前で決めた変数変換 $x(r,\theta)=r\cos\theta$ のヤコビアンを、偏微分の式で書いた行
#[test]
fn jacobians_of_named_coordinates() {
    let polar = ["x(r,theta)=r cos(theta)", "y(r,theta)=r sin(theta)"];
    let whole = "@diff(r) x @diff(theta) y - @diff(theta) x @diff(r) y";
    let k = |rows: [&str; 2], claim: String| kind(&[rows[0], rows[1], &claim]);
    assert!(k(polar, format!("{whole}=r")).contains("（真）"), "{}", k(polar, format!("{whole}=r")));
    assert!(k(polar, format!("{whole}=2r")).contains("（偽）"));
    // 偏微分 1 つだけの等式も
    assert!(k(polar, "@diff(r) x =cos(theta)".into()).contains("（真）"), "{}", k(polar, "@diff(r) x =cos(theta)".into()));
    assert!(k(polar, "@diff(theta) x =r sin(theta)".into()).contains("（偽）"));
    let linear = ["x(u,v)=u+v", "y(u,v)=u-v"];
    let whole = "@diff(u) x @diff(v) y - @diff(v) x @diff(u) y";
    assert!(k(linear, format!("{whole}=-2")).contains("（真）"));
    assert!(k(linear, format!("{whole}=2")).contains("（偽）"));
}

/// 角の文字のある偏微分の等式（関数の名前を付けずに書いた式）
#[test]
fn partial_derivatives_by_polar_letters() {
    let says = |claim: &str, truth: bool| {
        let k = kind(&[claim]);
        assert!(k.contains(if truth { "（真）" } else { "（偽）" }), "{claim}: {k}");
    };
    says("@diff(r) (r cos(theta))=cos(theta)", true);
    says("@diff(r) (r cos(theta))=sin(theta)", false);
    says("@diff(theta) (r cos(theta))=-r sin(theta)", true);
    says("@diff(theta) (r^2 theta)=r", false);
}

/// 特異点の定義: 値と勾配がどちらも 0
#[test]
fn value_and_gradient_together() {
    let (cusp, smooth) = ("f(x,y)=y^2-x^3", "f(x,y)=y-x^3");
    for claim in ["f(0,0)=0∧ @grad f(0,0)=(0,0)", "f(0,0)=0∧f_(x)(0,0)=0∧f_(y)(0,0)=0"] {
        judged(true, &[cusp, claim]);
        judged(false, &[smooth, claim]);
    }
}

fn all_judged(rows: &[(&str, bool)]) {
    for (claim, truth) in rows {
        let k = kind(&[claim]);
        assert!(k.contains(if *truth { "（真）" } else { "（偽）" }), "{claim}: {k}");
    }
}

/// 指数・三角関数の方程式の解の全体（一般角の答え）は、見えている範囲でなく 1 周期を比べる
#[test]
fn general_solutions_of_periodic_equations() {
    all_judged(&[
        ("⦃z∣z∈ℂ, e^z=1⦄=⦃2pi i n∣n∈ℤ⦄", true),
        ("⦃z∣z∈ℂ, e^z=1⦄=⦃pi i n∣n∈ℤ⦄", false),
        ("⦃z∣z∈ℂ, sin(z)=0⦄=⦃pi n∣n∈ℤ⦄", true),
        ("⦃z∣z∈ℂ, sin(z)=2⦄=⦃pi n∣n∈ℤ⦄", false),
        ("⦃x∣x∈ℝ, sin(x)=1/2⦄=⦃pi/6+2pi n∣n∈ℤ⦄∪⦃5pi/6+2pi n∣n∈ℤ⦄", true),
        ("⦃x∣x∈ℝ, sin(x)=1/2⦄=⦃pi/6+2pi n∣n∈ℤ⦄", false),
        ("⦃x∣x∈ℝ, e^(i x)=1⦄=⦃2pi n∣n∈ℤ⦄", true),
        ("⦃4pi n∣n∈ℤ⦄=⦃x∣x∈ℝ, cos(x)=1⦄", false),
        ("⦃2pi n∣n∈ℤ⦄⊆⦃x∣x∈ℝ, sin(x)=0⦄", true),
    ]);
    let named = |second: &str| kind(&["A=⦃z∣z∈ℂ, e^z=-1⦄", second, "A=B"]);
    assert!(named("B=⦃(2n+1) pi i∣n∈ℤ⦄").contains("（真）"));
    assert!(named("B=⦃2n pi i∣n∈ℤ⦄").contains("（偽）"));
}

/// 範囲を書かない z が、複素数にしか使わない形で使われている集合
#[test]
fn letters_used_only_as_complex_numbers() {
    all_judged(&[
        ("⦃z+conj(z)∣abs(z)=1⦄=[-2,2]", true),
        ("⦃z+conj(z)∣abs(z)=1⦄=[-1,1]", false),
        ("⦃i z∣abs(z)=1⦄=⦃z∣abs(z)=1⦄", true),
        ("⦃Re(z)∣abs(z)=1⦄=[-1,1]", true),
        ("⦃Re(z)∣abs(z)=1⦄=[0,1]", false),
    ]);
    // 答えは決められなくてもよいが、z を実数と読んで「偽」と言わない
    let log = kind(&["⦃{Log} z∣abs(z)=1⦄=⦃i y∣-pi<y<=pi⦄"]);
    assert!(log.contains("複素数") && !log.contains("（偽）"), "{log}");
    // 印の無い集合と、大小を書いた文字は、実数のまま
    assert!(!kind(&["⦃z∣abs(z)<2⦄"]).contains("複素"), "{}", kind(&["⦃z∣abs(z)<2⦄"]));
    assert!(!kind(&["⦃e^(i z)∣0<=z<=pi⦄"]).contains("複素数（z"), "{}", kind(&["⦃e^(i z)∣0<=z<=pi⦄"]));
}

/// 2 つの文字を動かす像（射影）
#[test]
fn projections_of_plane_sets() {
    all_judged(&[
        ("⦃a∣a∈ℝ, b∈ℝ, a^2+b^2=1⦄=[-1,1]", true),
        ("⦃a∣a∈ℝ, b∈ℝ, a^2+b^2=1⦄=[0,1]", false),
        ("⦃a+b∣a∈ℝ, b∈ℝ, a^2+b^2=1⦄=[-sqrt(2),sqrt(2)]", true),
        ("⦃a+b∣a∈ℝ, b∈ℝ, a^2+b^2=1⦄=[-2,2]", false),
    ]);
}

/// 複素数の値の恒等式（2 つの文字を動かすと、1 分以上止まっていた）
#[test]
fn identities_of_complex_values() {
    let f = "f(x)=e^(i x)";
    let says = |claim: &str| kind(&[f, claim]);
    assert!(says("@forall(x∈ℝ) @forall(y∈ℝ) f(x+y)=f(x)f(y)").contains("（真）"));
    assert!(says("@forall(x∈ℝ) @forall(y∈ℝ) f(x+y)=f(x)+f(y)").contains("（偽）"));
    all_judged(&[
        ("@forall(x∈ℝ) @forall(y∈ℝ) e^(i(x+y))=e^(i x)e^(i y)", true),
        ("@forall(x∈ℝ) @forall(y∈ℝ) e^(i x)/e^(i y)=e^(i(x-y))", true),
        ("@forall(z∈ℂ) @forall(w∈ℂ) sin(z+w)=sin(z)cos(w)+cos(z)sin(w)", true),
        ("@forall(z∈ℂ) @forall(w∈ℂ) sin(z+w)=sin(z)cos(w)-cos(z)sin(w)", false),
        ("@forall(r∈ℝ) abs(r)=r", false),
    ]);
}

/// 範囲つきの恒等式（対数・累乗・逆三角関数）と、三角関数の和の上下
#[test]
fn identities_on_a_range() {
    all_judged(&[
        ("@forall(a∈(0,∞)) @forall(b∈(0,∞)) ln(a b)=ln(a)+ln(b)", true),
        ("@forall(a∈(0,∞)) @forall(b∈(0,∞)) ln(a+b)=ln(a)+ln(b)", false),
        ("@forall(a∈(0,∞)) @forall(b∈(0,∞)) ln(a^2/sqrt(b))=2ln(a)-1/2 ln(b)", true),
        ("@forall(a∈(0,∞)) @forall(b∈(0,∞)) (a b)^(1/3)=a^(1/3) b^(1/3)", true),
        ("@forall(a∈(0,∞)) @forall(b∈(0,∞)) (a+b)^(1/3)=a^(1/3)+b^(1/3)", false),
        ("@forall(x,-1,1) arcsin(x)+arccos(x)=pi/2", true),
        ("@forall(x,-1,1) arcsin(x)+arccos(x)=pi", false),
        ("@forall(x,-1,1) cos(arcsin(x))=sqrt(1-x^2)", true),
        ("@forall(x∈(-pi/2,pi/2)) 1+tan(x)^2=1/cos(x)^2", true),
        ("@forall(x∈(-pi/2,pi/2)) 1+tan(x)^2=1/cos(x)", false),
        ("@forall(x∈ℝ) -sqrt(2)<=sin(x)+cos(x)<=sqrt(2)", true),
        ("@forall(x∈ℝ) 3sin(x)+4cos(x)<=5", true),
        ("@forall(x∈ℝ) 3sin(x)+4cos(x)<=4", false),
        ("@forall(x∈ℝ) 3sin(x)+4cos(x)<5", false),
    ]);
    // 値の無い所のある式は、「どの x でも」とは言わない
    for claim in ["@forall(x∈ℝ) tan(x)=sin(x)/cos(x)", "@forall(x∈ℝ) ln(x^2)=2ln(x)", "@forall(x∈ℝ) x^2/x=x"] {
        assert!(!kind(&[claim]).contains("（真）"), "{claim}: {}", kind(&[claim]));
    }
}

/// 部分集合を動く ∀ の中の補集合は、動く範囲の中で取る
#[test]
fn complements_inside_a_range_of_subsets() {
    all_judged(&[
        ("@forall(A∈{cal_P} (⦃1,2,3⦄)) @forall(B∈{cal_P} (⦃1,2,3⦄)) (A∪B)ᶜ=A^(c)∩B^(c)", true),
        ("@forall(A∈{cal_P} (⦃1,2,3⦄)) @forall(B∈{cal_P} (⦃1,2,3⦄)) (A∪B)ᶜ=A^(c)∪B^(c)", false),
        ("@forall(P∈{cal_P} (⦃0,5⦄)) (P^(c))^(c)=P", true),
        ("@forall(P∈{cal_P} (⦃0,5⦄)) P^(c)=P", false),
        ("@forall(P∈{cal_P} (⦃0,5⦄)) P^(c)∩P=∅", true),
        ("@forall(P∈{cal_P} (⦃0,5⦄)) @forall(Q∈{cal_P} (⦃0,5⦄)) (P⊆Q⇔Q^(c)⊆P^(c))", true),
        ("@forall(P∈{cal_P} (⦃0,5⦄)) @forall(Q∈{cal_P} (⦃0,5⦄)) (P⊆Q⇔P^(c)⊆Q^(c))", false),
    ]);
}

/// 整除と合同の、教科書の性質（∈ 3ℤ・∣・自分で決めた関係・∃ のどれで書いても）
#[test]
fn divisibility_with_letters() {
    all_judged(&[
        ("@forall(a∈ℤ) @forall(b∈ℤ) (a-b∈3ℤ⇒b-a∈3ℤ)", true),
        ("@forall(p∈ℤ) @forall(q∈ℤ) @forall(r∈ℤ) (p-q∈5ℤ∧q-r∈5ℤ⇒p-r∈5ℤ)", true),
        ("@forall(a∈ℤ) @forall(b∈ℤ) (a-b∈3ℤ⇒a+b∈3ℤ)", false),
        ("@forall(a∈ℤ) @forall(b∈ℤ) @forall(c∈ℤ) (a∣b∧b∣c⇒a∣c)", true),
        ("@forall(a∈ℤ) @forall(b∈ℤ) @forall(c∈ℤ) (a∣b∧a∣c⇒a∣2b-3c)", true),
        ("@forall(a∈ℤ) @forall(b∈ℤ) @forall(c∈ℤ) (a∣b∧a∣c⇒b∣c)", false),
        ("@forall(a∈ℤ) @forall(b∈ℤ) @forall(c∈ℤ) (a∣b c⇒a∣b∨a∣c)", false),
        ("@forall(p∈ℤ) @forall(q∈ℤ) (p∣q⇒p^2∣q^2)", true),
        ("@forall(p∈ℤ) @forall(q∈ℤ) (p∣q⇒p^2∣q)", false),
        ("@forall(a∈ℕ) @forall(b∈ℕ) (a∣b∧b∣a⇒a=b)", true),
        ("@forall(a∈ℤ) @forall(b∈ℤ) (a∣b∧b∣a⇒a=b)", false),
        ("@forall(a∈ℤ) @forall(b∈ℤ) (a∣b∧b∣a⇒abs(a)=abs(b))", true),
        ("@forall(a∈ℤ) @forall(b∈ℤ) @forall(c∈ℤ) ((@exists(k∈ℤ) b=a k)∧(@exists(k∈ℤ) c=b k)⇒(@exists(k∈ℤ) c=a k))", true),
    ]);
    all_judged(&[
        ("@forall(x∈6ℤ) x∈3ℤ", true),
        ("@forall(x∈3ℤ) x∈6ℤ", false),
        ("@forall(x∈1+2ℤ) x^2∈1+8ℤ", true),
        ("@forall(x∈2ℤ+1) x^2∈16ℤ+1", false),
        ("@forall(u∈4ℤ) @forall(v∈4ℤ) u-v∈4ℤ", true),
        ("@forall(u∈4ℤ) @forall(n∈ℤ) u n∈4ℤ", true),
        ("@forall(u∈4ℤ+1) @forall(v∈4ℤ+1) u v∈4ℤ+1", true),
        ("@forall(u∈4ℤ+1) @forall(v∈4ℤ+1) u+v∈4ℤ+1", false),
    ]);
    let relation = "a∼b⇔3∣a-b";
    for (row, truth) in [("@forall(a∈ℤ) @forall(b∈ℤ) (a∼b⇒b∼a)", true), ("@forall(a∈ℤ) @forall(b∈ℤ) @forall(c∈ℤ) (a∼b∧b∼c⇒a∼c)", true), ("@forall(a∈ℤ) @forall(b∈ℤ) (a∼b⇒a=b)", false)] {
        let k = kind(&[relation, row]);
        assert!(k.contains(if truth { "（真）" } else { "（偽）" }), "{row}: {k}");
    }
}

/// 無理数の成分のベクトルで張った格子（六角格子など）への所属
#[test]
fn lattices_with_irrational_vectors() {
    all_judged(&[
        ("(-1/2, sqrt(3)/2)∈ ⦃m(1,0)+n(1/2, sqrt(3)/2)∣m,n∈ℤ⦄", true),
        ("(1/2, sqrt(3))∈ ⦃m(1,0)+n(1/2, sqrt(3)/2)∣m,n∈ℤ⦄", false),
        ("(4,3+sqrt(2))∈ ⦃p(1,1)+q(1,sqrt(2))∣p,q∈ℤ⦄", true),
        ("(3,3+sqrt(2))∈ ⦃p(1,1)+q(1,sqrt(2))∣p,q∈ℤ⦄", false),
        ("(1,sqrt(2),2+sqrt(5))∈ ⦃p(1,0,2)+q(0,sqrt(2),0)+r(0,0,sqrt(5))∣p,q,r∈ℤ⦄", true),
        ("(1,sqrt(2),1+sqrt(5))∈ ⦃p(1,0,2)+q(0,sqrt(2),0)+r(0,0,sqrt(5))∣p,q,r∈ℤ⦄", false),
    ]);
}
