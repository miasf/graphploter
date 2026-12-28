//! 一般の定義（文書 29）: 引数に関数・点・集合・関係を取る定義。答えは手計算

#[path = "common/sets.rs"]
mod sets;

use graph_core::exact_eval;
use sets::Sets;

/// 定義の行 `defs`（` ; ` 区切り）を入れた図
fn with(defs: &str) -> Sets {
    defs.split(" ; ").fold(Sets::new(), |s, d| s.def(d))
}

/// 行の数の値（厳密値の道の近似）
fn value(defs: &str, row: &str) -> f64 {
    let r = exact_eval(row, &defs.replace(" ; ", "\n"), "", &[], "", 0.0);
    assert!(r.status() == 1, "{row} の厳密値が出ない: {} {}", r.status(), r.reason());
    r.approx()[0]
}

#[track_caller]
fn same_value(defs: &str, row: &str, want: f64) {
    let got = value(defs, row);
    assert!((got - want).abs() < 1e-9, "{row}: {got} ≠ {want}");
    // 描く道でも読める
    with(defs).read(row).unwrap_or_else(|e| panic!("{row}: {e}"));
}

/// 2 つの書き方が、同じ図になる
#[track_caller]
fn same(defs: &str, a: &str, b: &str) {
    with(defs).same(a, b);
}

const G: &str = "g(x)=x^(2)";

#[test]
fn functions_are_passed_to_functions() {
    let t = &format!("{G} ; T(f,x)=f(f(x))+1");
    same_value(t, "T(g,2)", 17.0);
    same(t, "y=T(g,x)", "y=x^4+1");
    same_value(&format!("{G} ; T(f,a)=f(a)+f(2a)"), "T(g,3)", 45.0);
    // 引数の無い関数の定義・組み込みの関数・関数の式
    same_value(&format!("{G} ; k(x)=x+1 ; h=g+k"), "h(2)", 7.0);
    same_value(&format!("{t} ; k(x)=x+1 ; h=g+k"), "T(h,1)", 14.0);
    same(t, "y=T( sin ,x)", "y= sin ( sin (x))+1");
    same_value(&format!("{t} ; k(x)=x+1"), "T(g∘k,1)", 26.0);
    // 式の途中・入れ子
    same_value(t, "2T(g,T(g,1))-1", 2.0 * 17.0 - 1.0);
    // 使った結果を、ふつうの定義で使う
    same_value(&format!("{t} ; p(x)=T(g,x)-1"), "p(2)", 16.0);
}

#[test]
fn operators_use_derivatives_integrals_and_sums() {
    same_value("g(x)=x^(3) ; N(f,x)=x-((f(x))/(f'(x)))", "N(g,2)", 4.0 / 3.0);
    same_value(&format!("{G} ; M(f)= @int(t,0,1)(f(t))"), "M(g)", 1.0 / 3.0);
    same_value(&format!("{G} ; M(f)= @int(t,0,1)(f(t))"), "6M(g)^(2)", 6.0 / 9.0);
    same_value(&format!("{G} ; M(f,n)= @sum(k,1,n) f(k)"), "M(g,4)", 30.0);
}

#[test]
fn bound_letters_do_not_capture_the_passed_names() {
    // 本体の Σ の文字が、渡した関数の名前と同じ
    same_value(&format!("{G} ; T(f,n)= @sum(g,1,n) f(g)"), "T(g,4)", 30.0);
    // 残る数の引数が、渡した関数の名前と同じ
    same_value(&format!("{G} ; T(f,g)=f(g)+g"), "T(g,3)", 12.0);
}

#[test]
fn general_definitions_use_each_other() {
    let d = &format!("{G} ; T(f,x)=f(f(x)) ; V(f,x)=T(f,x)+T(f,2x)");
    same_value(d, "V(g,1)", 17.0);
    // 自分を大きくしながら呼び続ける定義は、止まって理由を言う
    let e = with(&format!("{G} ; T(f,x)=T(f∘f,x)+f(x)")).error("T(g,1)");
    assert!(e.contains("呼び続けています"), "{e}");
}

#[test]
fn numbers_keep_the_old_reading() {
    // 数を渡した a(x+1) は積
    same_value("f(a,x)=a(x+1)", "f(2,3)", 8.0);
    // 同じ定義に、関数も渡せる
    same_value(&format!("{G} ; f(a,x)=a(x+1)"), "f(g,3)", 16.0);
    // 前から動いていた集合の族
    same("h(x,y)=x+2y ; L(f,c)=⦃(x,y)∣f(x,y)=c⦄", "L(h,1)", "⦃(x,y)∣x+2y=1⦄");
    same(&format!("{G} ; U(f,t)=⦃x∣f(x)>t⦄"), "U(g,1)", "⦃x∣x^2>1⦄");
}

#[test]
fn sliders_stay_arguments() {
    // 具体化した定義と行の文は、スライダーの値によらない
    let opened = |a: f64| {
        let mut rows = ["y=T(g,ax)".to_string()];
        let params = [("a".to_string(), num_complex::Complex64::new(a, 0.0))].into_iter().collect();
        let defs = graph_core::generic::open(&format!("{G}\nT(f,x)=f(f(x))+1"), &mut rows, &params).unwrap().unwrap();
        (defs, rows)
    };
    assert_eq!(opened(2.0), opened(3.0));
    let s = with(&format!("{G} ; T(f,x)=f(f(x))+1")).slider("a", 2.0);
    s.same("y=T(g,ax)", "y=(ax)^4+1");
}

#[test]
fn the_row_knows_the_names_the_user_wrote() {
    let used = |defs: &str, row: &str| {
        let mut u = with(defs).used(row).unwrap();
        u.sort();
        u.join(",")
    };
    let t = &format!("{G} ; T(f,x)=f(f(x))+1 ; M(f)= @int(t,0,1)(f(t))");
    assert_eq!(used(t, "y=T(g,x)"), "T,g");
    assert_eq!(used(t, "M(g)"), "M,g");
    // 直に入った定義も、使う行まで伝わる
    assert_eq!(used(&format!("{t} ; p(x)=x+M(g)"), "y=p(x)"), "M,g,p");
}

#[test]
fn a_general_definition_says_what_it_takes() {
    let s = with(G);
    let kind = |row: &str| s.clone().def(row).read(row).unwrap();
    let k = kind("T(f,x)=f(f(x))+1");
    assert!(k.contains("T(f, x) の定義") && k.contains("f に関数"), "{k}");
    assert!(s.clone().def("T(f,x)=f(f(x))+1").shape("T(f,x)=f(f(x))+1").is_empty());
    // 種類は使われ方で言う: 成分なら点、関数に渡しているだけの x は数、⦃p∣d(p,c)<r⦄ の p と並ぶ c は点
    for (row, takes, not) in [
        ("d(p,q)= abs(p_1-q_1)+ abs(p_2-q_2)", "p に点、q に点を", "数列"),
        ("D(f)(x)=f(x+1)-f(x)", "D(f)(x) の定義（f に関数を", "点"),
        ("B(d,c,r)=⦃p∣d(p,c)<r⦄", "d に関数、c に点を", "r に"),
        ("S(a,N)= @sum(k,1,N) a_(k)", "a に数列を", "N に"),
        ("P(f,S)=⦃x∣f(x)∈S⦄", "f に関数、S に集合を", "点"),
    ] {
        let k = kind(row);
        assert!(k.contains(takes) && !k.contains(not), "{row}: {k}");
    }
    // 共役・累乗・度・積にも読めるもの（渡したものが集合のときだけ、集合と読む）
    for row in ["k(z)= conj(z)^(2)", "k(x)=x^(c)", "k(x)=x^(°)", "k(x)={lambda}(x)"] {
        let s = s.clone().slider("c", 2.0).slider("lambda", 2.0).def(row);
        assert!(!s.read(row).unwrap_or_default().contains("渡して"), "{row}");
    }
    // 使い方の例は、本体が使う番号までの成分
    let notes = |row: &str| match s.clone().def(row).plot(row) {
        Ok(graph_core::equation::Plot::Scene(scene)) => scene.notes.join("、"),
        other => format!("絵の行でない: {}", other.is_ok()),
    };
    for (row, example) in [("q(x)=x_1*x_2+x_3", "q((1, 2, 3))"), ("q(x)=x_1*x_2", "q((1, 2))"), ("q(x)=x_1*x_2+x_20/100", "q((1, 2, …, 20))")] {
        let n = notes(row);
        assert!(n.contains(example), "{row}: {n}");
    }
    // 積に読める a(x+1) は、今までどおり 2 変数の関数
    assert!(!kind("p(a,x)=a(x+1)").contains("渡して"));
}

// ---------------------------------------------------------------------------
// 点（GA2）
// ---------------------------------------------------------------------------

/// 街区の距離・ふつうの距離・最大の距離
const D1: &str = "d(p,q)= abs(p_1-q_1)+ abs(p_2-q_2)";
const D2: &str = "d(p,q)= abs(p-q)";
const DM: &str = "d(p,q)=  max ( abs(p_1-q_1), abs(p_2-q_2))";

#[track_caller]
fn area(s: Sets, row: &str, want: f64) {
    let got = s.shape(row).area;
    assert!((got - want).abs() < 0.03 * want.max(0.1), "{row}: 面積 {got} ≠ {want}");
}

#[test]
fn points_are_passed_to_functions() {
    same_value(D1, "d((1,2),(4,6))", 7.0);
    same_value(D2, "d((1,2),(4,6))", 5.0);
    same_value(&format!("{D2} ; A=(1,2) ; B=(4,6)"), "d(A,B)", 5.0);
    same_value(&format!("{D1} ; A=(1,2) ; B=(4,6)"), "d(A,2B-A)", 14.0);
    same_value(&format!("{D2} ; A=(1,2)"), "d(A,(1,0))+1", 3.0);
    // 添字を文字で書いた成分
    same_value("q(p)=p_(x)p_(y)", "q((3,4))", 12.0);
    same_value("q(u,v)=2u_1v_1+u_2v_2", "q((1,2),(3,4))", 14.0);
    // 座標の組
    same(D2, "d((x,y),(1,0))=2", "(x-1)^2+y^2=4");
    // 空間
    same_value(D2, "d((1,2,2),(0,0,0))", 3.0);
}

#[test]
fn points_come_back_from_functions() {
    let r = "R(p)=(-p_2,p_1) ; q(p)=p_1+10p_2";
    same_value(r, "q(R((1,2)))", 8.0);
    same_value(r, "q(R(R((1,2))))", -21.0);
    let s = with(r).shape("R((1,2))");
    assert_eq!(s.points, vec![[-2.0, 1.0, 0.0]]);
    // 新しい行でも、区間 (−2, 1) でなく点
    assert_eq!(with(r).set("line=true").shape("R((1,2))").points, vec![[-2.0, 1.0, 0.0]]);
    same_value("f(x,y)=x^(2)y ; V(f,p,v,h)=((f(p+hv)-f(p))/(h))", "V(f,(1,2),(3,4),0.5)", 46.0);
    // ふつうの、値が点の関数
    same_value(&format!("{D2} ; c(t)=(3t,4t)"), "d(c(1),(0,0))", 5.0);
}

#[test]
fn balls_follow_the_distance() {
    let b = |d: &str| with(&format!("{d} ; B(c,r)=⦃p∣d(p,c)<r⦄"));
    area(b(D1), "B((1,0),2)", 8.0);
    area(b(D2), "B((1,0),2)", 4.0 * std::f64::consts::PI);
    area(b(DM), "B((1,0),2)", 16.0);
    // 距離も引数に
    let all = with(&format!("{D1} ; m(p,q)= abs(p-q) ; B(d,c,r)=⦃p∣d(p,c)<r⦄"));
    area(all.clone(), "B(d,(1,0),2)", 8.0);
    area(all.clone(), "B(m,(1,0),2)", 4.0 * std::f64::consts::PI);
    // 端は入らない・中心は入る
    all.member("B(d,(1,0),2)", &[(1.0, 0.0), (2.0, 0.9)], &[(3.0, 0.0), (2.0, 1.1)]);
    // 半径のスライダー・空の球
    area(all.clone().slider("r", 1.0), "B(d,(1,0),r)", 2.0);
    assert!(all.clone().slider("r", -1.0).shape("B(d,(1,0),r)").is_empty());
    // 数直線の球
    same(&format!("{D2} ; B(c,r)=⦃p∣d(p,c)<r⦄"), "B(1,2)", "⦃x∣-1<x<3⦄");
}

#[test]
fn builders_can_name_the_point() {
    same("A=(1,0)", "⦃p∣ abs(p-A)<1⦄", "⦃(x,y)∣(x-1)^2+y^2<1⦄");
    same("A=(1,0)", "⦃p∣p_1<p_2∧ abs(p)<2⦄", "⦃(x,y)∣x<y∧x^2+y^2<4⦄");
    // 数の集合はそのまま（文字が x でなくても同じ）
    same("S=⦃x∣0<x<1⦄", "⦃k∣k-2∈S⦄", "⦃x∣2<x<3⦄");
    same("S=⦃x∣1<x<4⦄ ; g(x)=x^(2)", "⦃k∣g(k)∈S⦄", "⦃x∣1<x^2<4⦄");
    same("a(x)=x", "⦃p∣ abs(p-1)<1⦄", "⦃x∣0<x<2⦄");
}

// ---------------------------------------------------------------------------
// 集合と関係（GA3）
// ---------------------------------------------------------------------------

#[test]
fn sets_are_passed_to_sets() {
    let p = &format!("{G} ; P(f,S)=⦃x∣f(x)∈S⦄");
    same(p, "P(g,[1,4])", "⦃x∣-2<=x<=-1∨1<=x<=2⦄");
    same(p, "P(g,(1,4])", "⦃x∣-2<=x<-1∨1<x<=2⦄");
    same(&format!("{p} ; T=⦃x∣1<=x<=4⦄"), "P(g,T)", "⦃x∣-2<=x<=-1∨1<=x<=2⦄");
    let s = with(p);
    s.clone().slider("a", 4.0).same("P(g,[0,a])", "⦃x∣-2<=x<=2⦄");
    // 集合の演算・閉包
    let f = "F(S)=conj(S)∖S";
    same(f, "F((0,1))", "⦃x∣x=0∨x=1⦄");
    let c = with(&format!("{f} ; A=⦃(x,y)∣x^(2)+y^(2)<1⦄")).shape("F(A)");
    assert!((c.solid - std::f64::consts::TAU).abs() < 0.02, "{c:?}");
    // 像
    same(&format!("{G} ; I(f,S)=⦃f(x)∣x∈S⦄"), "I(g,[1,2])", "⦃x∣1<=x<=4⦄");
    // 渡した集合の文字が、本体の束縛の文字と同じ
    same("H(S,a)=⦃x∣x-a∈S⦄", "H(⦃x∣0<x<1⦄,2)", "⦃x∣2<x<3⦄");
}

#[test]
fn sets_are_passed_to_numbers() {
    same_value("m(S)= {lambda} (S)+1", "m([0,2])", 3.0);
    same_value("m(S)= {lambda} (S)+1", "m([0,2]∪[3,4])", 4.0);
    same_value(&format!("{G} ; K(f,S)= @intset((x,y),(x,y)∈S; {{d_x}})(f(x))"), "K(g,[0,1])", 1.0 / 3.0);
}

#[test]
fn relations_are_passed_to_sets() {
    let e = "x∼y⇔x-y∈ℤ ; E(R,a)=⦃x∣xRa⦄";
    same(e, "E(<=,2)", "⦃x∣x<=2⦄");
    same(e, "E(∼,1/3)", "⦃x∣x-1/3∈ℤ⦄");
    same("S=⦃(x,y)∣y=x+1⦄ ; E(R,a)=⦃x∣xRa⦄", "E(S,3)", "⦃x∣x=2⦄");
}

// ---------------------------------------------------------------------------
// 作用素・名前の無い関数・空けた引数（GA4）
// ---------------------------------------------------------------------------

#[test]
fn operators_give_functions() {
    let d = &format!("{G} ; D(f)(x)=f(x+1)-f(x) ; T(f,x)=f(f(x))+1");
    same_value(d, "D(g)(3)", 7.0);
    same(d, "y=D(g)(x)", "y=2x+1");
    same_value(d, "D(D(g))(5)", 2.0);
    same_value(d, "T(D(g),1)", 8.0);
    // 数を先に取る作用素
    same_value(&format!("{G} ; S(h)(f)(x)=1 ; S(a)(x)=x+a ; T(f,x)=f(f(x))"), "T(S(3),1)", 7.0);
}

#[test]
fn functions_without_names() {
    same_value("T(f,x)=f(f(x))+1", "T(x↦x+1,3)", 6.0);
    same_value("M(f)= @int(t,0,1)(f(t))", "M(t↦t^(3))", 0.25);
    same("L(f,c)=⦃(x,y)∣f(x,y)=c⦄", "L((s,k)↦s+2k,1)", "⦃(x,y)∣x+2y=1⦄");
    same_value(&format!("h(a,b)=a+10b ; {G} ; T(f,x)=f(f(x))"), "T(h(*,2),1)", 41.0);
    same(&format!("{D2} ; U(f,t)=⦃p∣f(p)<t⦄"), "U(d(*,(1,0)),1)", "⦃(x,y)∣(x-1)^2+y^2<1⦄");
}

#[test]
fn wrong_kinds_are_explained() {
    let e = with(&format!("{G} ; P(f,S)=⦃x∣f(x)∈S⦄")).error("P(g,2)");
    assert!(e.contains("引数 S には集合") && e.contains("2 は数"), "{e}");
    let e = with(D1).error("d((1,2),3)");
    assert!(e.contains("引数 q には点"), "{e}");
    let e = with("D(f)(x)=f(x+1)-f(x)").error("y=D(x↦ax)(x)");
    assert!(e.contains("a は決まっていません"), "{e}");
    // 隠れた名前は見せない
    for (defs, row) in [("T(f,x)=f(f(x)) ; f(x)=f(x-1)", "T(f,2)"), ("F(S)=conj(S)∖S", "F(2)")] {
        assert!(!with(defs).error(row).contains('ǀ'));
    }
}

// ---------------------------------------------------------------------------
// 本体を止めた試験（GA5）: 定義の行だけで作る概念。ここが通らなくなったら、種類の表か具体化の側を直す（概念ごとの特例を足さない）
// ---------------------------------------------------------------------------

#[test]
fn definitions_alone_make_new_concepts() {
    // 代数: 合成の交換子・剰余類
    same_value("f(x)=x^(2) ; g(x)=x+1 ; K(a,b)(x)=a(b(x))-b(a(x))", "K(f,g)(3)", 6.0);
    with("C(a,H)=⦃x∣x-a∈H⦄").member("C(1/3,ℤ)", &["1/3", "4/3", "-2/3"], &["0", "1/2"]);
    // 解析: ニュートン法の 2 歩・内積・ラプラス変換・動く平均
    same_value("f(x)=x^(2)-2 ; N(f)(x)=x-((f(x))/(f'(x)))", "N(f)(N(f)(1))", 17.0 / 12.0);
    same_value("I(f,g)= @int(t,0,1)(f(t)g(t))", "I(x↦x,x↦x^(2))", 0.25);
    same_value("L(f)(s)= @int(t,0,∞)(f(t)e^(-st))", "L(t↦t)(2)", 0.25);
    // 確率: 密度 2x の分散
    same_value("p(x)=2x ; E(g,p)= @int(x,0,1)(g(x)p(x)) ; V(p)=E(x↦x^(2),p)-E(x↦x,p)^(2)", "V(p)", 1.0 / 18.0);
    // 力学系: 固定点と、周期が 2 を割る点
    let fixed = "g(x)=x^(2)-1 ; P(f)=⦃x∣f(x)=x⦄";
    let gold = 5f64.sqrt() / 2.0;
    for (row, want) in [("P(g)", vec![0.5 - gold, 0.5 + gold]), ("P(g∘g)", vec![-1.0, 0.5 - gold, 0.0, 0.5 + gold])] {
        let xs = with(fixed).shape(row).xs();
        assert!(xs.len() == want.len() && xs.iter().zip(&want).all(|(a, b)| (a - b).abs() < 1e-3), "{row}: {xs:?} ≠ {want:?}");
    }
    // 測度: 集合の距離
    same_value("r(A,B)= {lambda} ((A∖B)∪(B∖A))", "r([0,2],[1,4])", 3.0);
    // 距離: 楕円（2 点からの距離の和）・街区の距離の垂直二等分線
    let q = "m(p,q)= abs(p-q) ; Q(d,a,b,s)=⦃p∣d(p,a)+d(p,b)=s⦄";
    same(q, "Q(m,(-2,0),(2,0),6)", "⦃(x,y)∣x^2/9+y^2/5=1⦄");
    with(&format!("{D1} ; L(d,a,b)=⦃p∣d(p,a)=d(p,b)⦄")).member("L(d,(-1,0),(2,1))", &["(0.5,0.5)", "(0,1)"], &["(0,0)", "(1,1)"]);
    // 線形代数: 90° 回すと直交
    same_value("R(p)=(-p_2,p_1) ; c(p,q)=p_1q_1+p_2q_2", "c((2,1),R((2,1)))", 0.0);
    // 関数の上側・空間の球
    same(&format!("{G} ; U(f)=⦃(x,y)∣y>=f(x)⦄"), "U(g)", "⦃(x,y)∣y>=x^2⦄");
    let ball = with("m(p,q)= abs(p-q) ; B(d,c,r)=⦃p∣d(p,c)<=r⦄").solid();
    ball.member("B(m,(0,0,1),2)", &[(0.0, 0.0, 3.0), (1.0, 1.0, 1.0)], &[(0.0, 0.0, -1.5), (2.0, 0.0, 2.0)]);
}

/// 拡張の試験: 数列は、種類の表に 1 項目を足して入れた（呼び出し・付け替え・名前付けは触っていない）
#[test]
fn sequences_are_one_more_kind() {
    const SD: &str = "b_(n)=n^(2) ; S(a,N)= @sum(k,1,N) a_(k) ; D(a)(n)=a_(n+1)-a_(n)";
    same_value(SD, "S(b,4)", 30.0);
    same_value(SD, "D(b)(3)", 7.0);
    // 作用素の結果も、名前の無い関数も、関数の名前も、数列として渡せる
    same_value(SD, "D(D(b))(3)", 2.0);
    same_value(SD, "S(D(b),3)", 15.0);
    same_value(SD, "S(n↦1/n,4)", 25.0 / 12.0);
    same_value(&format!("{SD} ; g(x)=x^(2)"), "S(g,3)", 14.0);
    same_value("b_(n)=n^(2) ; T(a)=a_1+a_2", "T(b)", 5.0);
    // 番号の式で成分を引く: 次元によらない内積
    same_value("A=(1,2,3) ; I(p,q,n)= @sum(k,1,n) p_(k)q_(k)", "I(A,(4,5,6),3)", 32.0);
    let e = with(SD).error("S(3,4)");
    assert!(e.contains("数列を渡してください"), "{e}");
}

/// 描ける次元より多い成分の箱は、集合の行の印が無くても、次元の案内（「w を使うには」ではない）
#[test]
fn boxes_beyond_the_space_say_how_many_components() {
    for (row, want) in [("x∈[-1,1]^(5)", "成分が 5 個の点の集合（次元を 5 に"), ("p∈[-1,1]^(20)", "成分が 20 個の点の集合"), ("x∈[-1,1]^(20)", "10 次元まで")] {
        let k = with("").read(row).unwrap_or_else(|e| panic!("{row}: {e}"));
        assert!(k.contains(want), "{row}: {k}");
    }
}

/// 4 成分以上の点を取る関数（成分の番号に、3 までの決め打ちは無い）
#[test]
fn points_may_have_many_components() {
    let q = "q(x)=x_1*x_2+x_4";
    same_value(q, "q((1,2,3,4))", 6.0);
    same_value(q, "q(1,2,3,4)", 6.0);
    same_value(&format!("{q} ; v=(1,2,3,4)"), "q(v)", 6.0);
    same_value(&format!("{q} ; v=(1,2,3,4)"), "q(2v)", 16.0);
    same_value("q(x)=x_1*x_2+x_20/100", "q((1,2,3,4,5,6,7,8,9,10,11,12,13,14,15,16,17,18,19,20))", 2.2);
    same_value("d(p,q)=sqrt((p_1-q_1)^(2)+(p_2-q_2)^(2)+(p_3-q_3)^(2)+(p_4-q_4)^(2))", "d((0,0,0,0),(1,1,1,1))", 2.0);
    // 残りの成分を止めた、片方だけの切り口: y = q(x, 2, 0, 1)
    same(q, "y=q((x,2,0,1))", "y=2x+1");
    // 足りない成分は、どれだけ要るかを言う
    let e = with(q).read("q((1,2))").unwrap_err();
    assert!(e.contains("4 成分の点を渡してください"), "{e}");
}
