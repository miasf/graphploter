//! 平面の点が共有する添字の「線の長さ」・切り方の階数・2 つの誤差の分解・素数ごとの大きさ・体の埋め込み（`views/shared_index.rs`）。
//! 答えは手計算。正しい主張と間違った主張を対で置く

#[path = "common/rows.rs"]
mod rows;
#[path = "common/view.rs"]
mod view;

use rows::check;
use view::Sheet;

/// 1 辺 1 の正三角形
const TRIANGLE: &str = "P=(0,0) ; Q=(1,0) ; R=(((1)/(2)),((sqrt(3))/(2)))";
/// 1 辺 1 の正方形と中心
const SQUARE: &str = "P=(0,0) ; Q=(1,0) ; R=(1,1) ; S=(0,1) ; T=(((1)/(2)),((1)/(2)))";

fn with(base: &str, more: &str) -> String {
    if more.is_empty() { base.into() } else { format!("{base} ; {more}") }
}

fn all(table: &[(&str, &str, &str, &str)]) {
    let own: Vec<(String, &str, &str)> = table.iter().map(|(b, d, r, w)| (with(b, d), *r, *w)).collect();
    check(&own.iter().map(|(d, r, w)| (d.as_str(), *r, *w)).collect::<Vec<_>>());
}

/// 図の行の、式の一覧（最後の行を見る）
fn sheet(base: &str, more: &[&str]) -> (Sheet, usize) {
    let (sliders, mut list): (Vec<&str>, Vec<&str>) = base.split(" ; ").filter(|d| !d.is_empty()).chain(more.iter().copied()).partition(|d| d.starts_with('$'));
    list.retain(|d| !d.is_empty());
    let s = sliders.iter().filter_map(|s| s[1..].split_once('=')).fold(Sheet::new(&list), |s, (n, v)| s.param(n, v.parse().unwrap()));
    (s, list.len() - 1)
}

fn kind(base: &str, more: &[&str]) -> String {
    let (s, k) = sheet(base, more);
    s.kind(k)
}

fn notes(base: &str, more: &[&str]) -> Vec<String> {
    let (s, k) = sheet(base, more);
    s.scene(k).notes
}

fn error(base: &str, more: &[&str]) -> String {
    let (s, k) = sheet(base, more);
    s.error(k)
}

/// 正三角形: d = 2 は 3/2、d = 16 は 6、3 辺に 1 ビットずつなら 3。正方形は 2（中心を足しても）
#[test]
fn lengths_by_hand() {
    all(&[
        (TRIANGLE, "", "w( @ddir((P,Q,R)) (2))", "=\\frac{3}{2}"),
        (TRIANGLE, "", "w({share} ((P,Q,R),2))", "=\\frac{3}{2}"),
        (TRIANGLE, "", "w({share} (⦃P,Q,R⦄,2))=((3)/(2))", "真"),
        (TRIANGLE, "", "w( @ddir((P,Q,R)) (16))=6", "真"),
        (TRIANGLE, "", "w( @ddir((P,Q,R)) (16))=((3)/(2))", "偽"),
        (TRIANGLE, "Y= @ddir((P,Q)) (2)⊗ @ddir((Q,R)) (2)⊗ @ddir((R,P)) (2)", "w(Y)=3", "真"),
        (TRIANGLE, "Y= @ddir((P,Q)) (2)⊗ @ddir((Q,R)) (2)⊗ @ddir((R,P)) (2)", "w(Y)=((3)/(2))", "偽"),
        (SQUARE, "", " @lap ((P,Q,R,S))", "=2"),
        (SQUARE, "", " @lap ((P,Q,R,S,T))= @lap ((P,Q,R,S))", "真"),
        (SQUARE, "", " @lap ((P,T,R,Q))=2", "偽"),
        // 直角三角形 (1 + 1 + √2)/2
        (SQUARE, "", " @lap ((P,Q,R))=1+(( sqrt(2))/(2))", "真"),
        // d = 1 なら 0、1 点なら 0
        (TRIANGLE, "", "w( @ddir((P,Q,R)) (1))", "=0"),
        (TRIANGLE, "", "w({share} ((P),8))", "=0"),
        // 1 直線の 3 点は、両端の距離
        ("A=(0,0) ; B=(1,2) ; C=(3,6)", "", " @lap ((A,B,C))=3 sqrt(5)", "真"),
        // 名前の付いた集合と、番号の付いた点
        ("P_1=(0,0) ; P_2=(3,0) ; P_3=(3,4) ; J=⦃P_1,P_2,P_3⦄", "", " @lap (J)=6", "真"),
        ("P_1=(0,0) ; P_2=(3,0) ; P_3=(3,4) ; J=⦃P_1,P_2,P_3⦄", "", "w(D_(J)(4))=12", "真"),
        ("P_1=(0,0) ; P_2=(3,0) ; P_3=(3,4) ; J=⦃P_1,…,P_3⦄", "", " @lap (J)=5", "偽"),
        ("P_1=(0,0) ; P_2=(3,0) ; P_3=(3,4) ; J=⦃P_1,P_2,P_3⦄", "", " @lap J=6", "真"),
        // 隣どうしの線 3 + 4、P_1 だけなら 0
        ("P_1=(0,0) ; P_2=(3,0) ; P_3=(3,4) ; Y= @bigotimes(k,1,2) @ddir((P_(k),P_(k+1))) (2)", "", "w(Y)=7", "真"),
        ("P_1=(0,0) ; P_2=(3,0) ; P_3=(3,4) ; Y= @bigotimes(k,1,2) @ddir((P_(k),P_(k+1))) (2)", "", "w(Y)=5", "偽"),
        (TRIANGLE, "", "w(D_( @fracpart(P))(8))=0", "真"),
        // 点を直接書く
        ("", "", "w( @ddir(((0,0),(3,4))) (2))=5", "真"),
    ]);
}

/// 教科書の定義の式をそのまま書いた行と、同じ答え
#[test]
fn same_as_the_definition() {
    all(&[
        (TRIANGLE, "$d=5", "w( @ddir((P,Q,R)) (d))=((abs(P-Q)+abs(Q-R)+abs(R-P))/(2)) @logbase(2) d", "真"),
        (TRIANGLE, "$d=5", "w( @ddir((P,Q,R)) (d))=(abs(P-Q)+abs(Q-R)) @logbase(2) d", "偽"),
        (SQUARE, "", " @lap ((P,Q,R))- @lap ((P,Q))=((abs(P-R)+abs(Q-R)-abs(P-Q))/(2))", "真"),
        (SQUARE, "", " @lap ((P,Q))=abs(P-Q)", "真"),
        // テンソル積は足し算、冪は個数倍
        (TRIANGLE, "Y= @ddir((P,Q)) (4) ; X= @ddir((P,Q,R)) (2)", "w(Y⊗X)=w(Y)+w(X)", "真"),
        (TRIANGLE, "Y= @ddir((P,Q)) (4) ; X= @ddir((P,Q,R)) (2)", "w(Y⊗X)=w(Y)*w(X)", "偽"),
        (TRIANGLE, "Y= @ddir((P,Q,R)) (2)", "w(Y^(⊗4))=6", "真"),
        (TRIANGLE, "Y= @bigotimes(k,1,3) @ddir((P,Q)) (2^(k))", "w(Y)=6", "真"),
        (TRIANGLE, "Y= @bigotimes(k,1,3) @ddir((P,Q)) (2^(k))", "w(Y)=8", "偽"),
    ]);
}

/// 平行移動・回転・鏡映で変わらず、c 倍すると c 倍
#[test]
fn motions_and_scaling() {
    for (points, want) in [
        ("P=(5,-2) ; Q=(8,-2) ; R=(8,2)", "6"),
        ("P=(0,0) ; Q=(0,3) ; R=(-4,3)", "6"),
        ("P=(0,0) ; Q=(-3,0) ; R=(-3,4)", "6"),
        ("P=(0,0) ; Q=(6,0) ; R=(6,8)", "12"),
        ("$c=2.5 ; P=(0,0) ; Q=(3c,0) ; R=(3c,4c)", "15"),
    ] {
        all(&[(points, "", &format!(" @lap ((P,Q,R))={want}"), "真"), (points, "", &format!(" @lap ((P,Q,R))={want}+1"), "偽")]);
    }
}

#[test]
fn picture_of_a_shared_bit() {
    assert!(kind(TRIANGLE, &["{share} ((P,Q,R),2)"]).starts_with("添字の共有 1 個: 線の長さ w = 3/2"));
    assert!(kind(TRIANGLE, &["Y= @ddir((P,Q,R)) (16)"]).contains("添字の共有 1 個: w(Y) = 6"));
    let (s, k) = sheet(TRIANGLE, &["{share} ((P,Q,R),2)⊗{share} ((P,Q),4)"]);
    let scene = s.scene(k);
    // 三角形の塗り 1 つと、線の層 2 つ・点 3 つ・名前の札 3 つ
    assert_eq!((scene.fills.len(), scene.lines.len(), scene.points[0].len(), scene.labels.len()), (1, 2, 3, 3));
    // 重なる辺 PQ は並べて描く
    let y = |k: usize| view::points(&scene.lines[k])[0][1];
    assert!((y(0) - y(1)).abs() > 1e-3);
    assert!(scene.notes.iter().any(|n| n.contains("{P, Q, R}") && n.contains("R へも配る分は、1 ビットあたり 1/2")), "{:?}", scene.notes);
}

/// 行列の積の形: 3 本の線（長さの和 3）と、j を 3 点目にも配った形（1/2 増える）
#[test]
fn matrix_multiplication_form() {
    let form = "{share} ( @sumset((i,j,k); ⊤) a_(ij)b_(jk)c_(ki),(P,Q,R),2)";
    assert!(kind(TRIANGLE, &[form]).starts_with("添字の共有 3 個: 線の長さ w = 3"));
    assert!(notes(TRIANGLE, &[form])[1].starts_with("添字 j: {P, Q}（線。距離 1"));
    assert!(kind(TRIANGLE, &["{share} ( @sumset((i,j,k); ⊤) a_(ij)b_(jk)c_(kij),(P,Q,R),2)"]).contains("w = 7/2"));
    // 添字ごとの個数 2, 4, 8 → 1 + 2 + 3
    assert!(kind(TRIANGLE, &["{share} ( @sumset((i,j,k); ⊤) a_(ij)b_(jk)c_(ki),(P,Q,R),(2,4,8))"]).contains("w = 6"));
    assert!(kind(TRIANGLE, &["{share} ( @sum(m,1,4) u_(m)v_(m),(P,Q))"]).contains("w = 2"));
    assert!(error(TRIANGLE, &["{share} ( @sumset((i,j,k); ⊤) a_(ij)b_(jk)c_(ki),(P,Q),2)"]).contains("因子が 3 個"));
}

/// 追加の長さ: 正三角形の頂点で 1/2（長半径 1・短半径 √3/2）。線分の上では 0、端点の先 (3, 0) では 2
#[test]
fn third_point_ellipse() {
    let scene = |r: &str| {
        let (s, k) = sheet("P=(0,0) ; Q=(1,0)", &[r, "{detour} (P,Q,R)"]);
        s.scene(k)
    };
    let s = scene("R=(((1)/(2)),((sqrt(3))/(2)))");
    assert!(s.kind.contains("= 1/2"), "{}", s.kind);
    assert!(s.notes[1].contains("|PQ|/2 + 増え = 1、") && s.notes[1].contains("√3/2 ≈ 0.866"), "{:?}", s.notes);
    // R を通る楕円の点は、どれも |XP| + |XQ| = 2
    for p in view::points(&s.lines[1]) {
        assert!((p[0].hypot(p[1]) + (p[0] - 1.0).hypot(p[1]) - 2.0).abs() < 1e-9);
    }
    assert!(scene("R=(((1)/(4)),0)").kind.contains("= 0"));
    assert!(scene("R=(3,0)").kind.contains("= 2"));
    all(&[
        ("P=(0,0) ; Q=(1,0) ; R=(3,0)", "", " @lap ((P,Q,R))- @lap ((P,Q))=2", "真"),
        ("P=(0,0) ; Q=(1,0) ; R=(((1)/(4)),0)", "", " @lap ((P,Q,R))= @lap ((P,Q))", "真"),
        ("P=(0,0) ; Q=(1,0) ; R=(((1)/(4)),1)", "", " @lap ((P,Q,R))= @lap ((P,Q))", "偽"),
    ]);
}

const U: &str = "U= @sum(j,2,d) (e_1⊗e_(j)⊗e_(j)+e_(j)⊗e_1⊗e_(j)+e_(j)⊗e_(j)⊗e_1)";

/// 階数の表は同じ、長さの形は違う
#[test]
fn cuts_do_not_see_it() {
    for d in [2, 3, 5] {
        let (s, k) = sheet(&format!("{TRIANGLE} ; $d={d}"), &["Y= @ddir((P,Q,R)) (d)", U, "{cuts} (Y,U)"]);
        let s = s.scene(k);
        assert!(s.kind.contains("Y と U の階数は、どの切り方でも等しい（2 つに分ける切り方 3 通り）"), "{}", s.kind);
        for who in [0, 2] {
            assert_eq!(s.notes[who].matches(&format!("→ {d}")).count(), 3, "{:?}", s.notes);
        }
        assert!(s.notes[3].contains("U は、線 3 組の和"), "{:?}", s.notes);
    }
    // 線 1 本を切らない切り方では、階数が違う
    let k = kind(TRIANGLE, &["Y= @ddir((P,Q,R)) (2)", "X= @ddir((P,Q)) (2)", "{cuts} (Y,X)"]);
    assert!(k.contains("切り方で違う"), "{k}");
    // 3 辺に 2・3・5 個: {P} を切ると 2·5
    let n = notes(TRIANGLE, &["{cuts} ( @ddir((P,Q)) (2)⊗ @ddir((Q,R)) (3)⊗ @ddir((R,P)) (5))"]);
    assert!(n[0].contains("P｜Q,R → 10") && n[0].contains("P,Q｜R → 15") && n[0].contains("P,R｜Q → 6"), "{n:?}");
    // 点を書かない e_j の和。係数が消えて階数が落ちる
    assert!(kind("", &["{cuts} ( @sum(j,1,3) e_(j)⊗e_(j)⊗e_(j)⊗e_(j))"]).contains("どの切り方でも階数 3（2 つに分ける切り方 7 通り）"));
    assert!(kind("", &["{cuts} ((e_1+e_2)⊗(e_1+2e_2))"]).contains("どの切り方でも階数 1"));
    assert!(kind("", &["{cuts} (e_1⊗e_1+e_2⊗e_2-e_2⊗e_2)"]).contains("どの切り方でも階数 1"));
    assert!(kind("", &["{cuts} ( @sum(j,1,3) ((1)/(2)) (e_(j)⊗e_(j)-e_1⊗e_1))"]).contains("どの切り方でも階数 3"));
    assert!(error("", &["{cuts} (x^(2))"]).contains("e_j で書いた和"));
    // 成分で決めたテンソル: i + j + k は、どの切り方でも階数 2。直積は 1
    assert!(kind("", &["T_(ijk)=i+j+k,1<=i<=3,1<=j<=3,1<=k<=3", "{cuts} (T)"]).contains("どの切り方でも階数 2"));
    assert!(kind("a=(1,2) ; b=(3,4) ; c=(5,6)", &["{cuts} (a⊗b⊗c)"]).contains("どの切り方でも階数 1"));
    // 行列は、軸 2 本のテンソル
    assert!(kind("A=⟦1,2;2,4⟧ ; B=⟦1,2;3,4⟧", &["{cuts} (A⊗(1,0)+B⊗(0,1))"]).contains("どの切り方でも階数 2"));
}

/// w は独立な共有の積だけ。d は 1 以上の整数
#[test]
fn refuses_what_is_not_defined() {
    assert!(error(&format!("{TRIANGLE} ; $d=3"), &[U, "w(U)"]).contains("独立な添字の共有の積"));
    assert!(error(TRIANGLE, &["{share} ((P,Q,R),0)"]).contains("1 以上の整数"));
    assert!(error(TRIANGLE, &["{share} ((P,Q,R),((5)/(2)))"]).contains("整数"));
    assert!(error("", &["{share} ((A,B),2)"]).contains("点の集合"));
    assert!(error("P=(0,0,1) ; Q=(1,0,0)", &["{share} ((P,Q),2)"]).contains("平面の点"));
}

/// 利用者が決めた名前と、今までの読みが先
#[test]
fn other_readings_stay() {
    check(&[
        ("w(x)=x+1", "w(3)", "=4"),
        ("D(x)=x^(2)", "D(3)", "=9"),
        ("A=⟦0,1;1,0⟧", "A^(⊗2)=A⊗A", "真"),
        ("A=⟦0,1;1,0⟧", "A^(⊗2)⟦1;2;3;4⟧=⟦4;3;2;1⟧", "真"),
        ("D_(n)=n^(2)+1", "D_(3)", "=10"),
        ("P=(1,0)", "y= @ddir(P) (x^(2))", "図y=2x"),
        ("P=(0,0) ; Q=(3,4) ; Y= @ddir((P,Q)) (2)", "abs(Q)", "=5"),
        ("", "y= @ddir((1,0)) (x^(2))", "図y=2x"),
        ("f(x,y)=x^(2)+y^(2)", " @lap f(x,y)", "=4"),
        ("", "{Tr}_(ℚ( sqrt(2))/ℚ)(1+ sqrt(2))", "=2"),
        ("", "N_(ℚ( sqrt(2))/ℚ)(1+ sqrt(2))=-1", "真"),
    ]);
}

// ---------------------------------------------------------------------------
// 2 つの誤差
// ---------------------------------------------------------------------------

/// Y と、同じ点の上の線の積 T（D_{P,Q}(2) を、R では e_1）
const Y: &str = "Y= @ddir((P,Q,R)) (2)";
const LINE: &str = "T= @sum(j,1,2) e_(j)⊗e_(j)⊗e_1";

fn split(n: u32, z: &str, g: &str, l: &str) -> (String, Vec<String>) {
    let (s, k) = sheet(&format!("{TRIANGLE} ; $n={n}"), &[Y, LINE, z, g, l, "Y^(⊗n)=Z_(n)+G_(n)+L_(n)"]);
    let s = s.scene(k);
    (s.kind, s.notes)
}

/// 仮定を 1 つずつ壊すと、どれが使えないかを言う
#[test]
fn each_assumption_can_fail() {
    let good = ("Z_(n)=2^(-n)T^(⊗n)", "G_(n)=2^(n)Y^(⊗n)", "L_(n)=Y^(⊗n)-2^(n)Y^(⊗n)-2^(-n)T^(⊗n)");
    // 等式・割り切れ・分母・線は真。残り L は大きい
    let (k, n) = split(3, good.0, good.1, good.2);
    assert!(n[0].starts_with("真: 等式") && n[1].contains("最大値 = 3") && n[2].contains("b_n = 3") && n[3].starts_with("偽") && n[4].starts_with("真"), "{n:?}");
    assert!(k.contains("L_n が小さくない"), "{k}");
    // 等式を壊す
    let (k, n) = split(3, good.0, good.1, "L_(n)=2^(-n)Y^(⊗n)");
    assert!(n[0].starts_with("偽") && n[3].starts_with("真") && n[3].contains("0.125") && k.contains("等式が成り立たない"), "{k} {n:?}");
    // 割り切れを壊す: Y^{⊗n} の成分は 1
    let (k, n) = split(3, "Z_(n)=0", "G_(n)=Y^(⊗n)", "L_(n)=0");
    assert!(n[1].starts_with("偽") && k.contains("2 で割り切れない") && !k.contains("等式"), "{k} {n:?}");
    // 分母を壊す
    let (k, n) = split(2, "Z_(n)=((1)/(3))T^(⊗n)", "G_(n)=0", "L_(n)=Y^(⊗n)-((1)/(3))T^(⊗n)");
    assert!(n[1].contains("0 なので") && n[2].starts_with("偽") && k.contains("分母が 2 の冪でない"), "{k} {n:?}");
    // 線だけでない Z: 誤差が 0 でも、3 点の共有をそのまま使っている
    let (k, n) = split(4, "Z_(n)=Y^(⊗n)", "G_(n)=0", "L_(n)=0");
    assert!(n[0].starts_with("真") && n[2].contains("b_n = 0") && n[4].starts_with("偽") && k.contains("線だけで書けていない") && !k.contains("、"), "{k} {n:?}");
    // 極限の条件は、いつも別の欄
    assert!(n[5].starts_with("有限個の n では決まらない条件") && n[6].contains("確かめたものではありません"), "{n:?}");
}

/// n = 40 でも成分を並べない（2⁴⁰ 個）。端の値も厳密
#[test]
fn large_powers() {
    let (k, n) = split(40, "Z_(n)=Y^(⊗n)-2^(n)Y^(⊗n)-2^(-n)Y^(⊗n)", "G_(n)=2^(n)Y^(⊗n)", "L_(n)=((Y^(⊗n))/(2^(n)))");
    assert!(n[0].starts_with("真") && n[1].contains("最大値 = 40") && n[2].contains("b_n = 40") && n[3].starts_with("真"), "{n:?}");
    assert!(k.contains("線だけで書けていない"), "{k}");
    // (Y + 2T)^{⊗n} − Y^{⊗n} の成分は偶数で、4 では割り切れない
    let more = "H=e_1⊗e_1⊗e_1+3e_2⊗e_2⊗e_2";
    let (s, i) = sheet(&format!("{TRIANGLE} ; $n=40"), &[Y, more, "{twoerrors} (Y^(⊗n),Y^(⊗n)-H^(⊗n),H^(⊗n)-Y^(⊗n),0)"]);
    let n = s.scene(i).notes;
    assert!(n[0].starts_with("偽") && n[1].contains("q_n の最大値 = 1）"), "{n:?}");
    let (s, i) = sheet(&format!("{TRIANGLE} ; $n=40"), &[Y, more, "{twoerrors} (Y^(⊗n),2Y^(⊗n)-H^(⊗n),H^(⊗n)-Y^(⊗n),0)"]);
    assert!(s.scene(i).notes[0].starts_with("真"));
}

#[test]
fn equalities_of_powers() {
    let k = |r: &str| kind(&format!("{TRIANGLE} ; $n=6"), &[Y, "H=2e_1⊗e_1⊗e_1+2e_2⊗e_2⊗e_2", r]);
    assert!(k("H^(⊗n)=2^(n)Y^(⊗n)").starts_with("成り立つ（真）"));
    assert!(k("H^(⊗n)=2Y^(⊗n)").starts_with("成り立たない（偽）"));
    assert!(error(&format!("{TRIANGLE} ; $n=6"), &[Y, "Y^(⊗n)=Z_(n)+G_(n)+L_(n)"]).contains("がありません"));
    assert!(error(&format!("{TRIANGLE} ; $n=0"), &[Y, "Y^(⊗n)=2Y^(⊗n)"]).contains("1 以上の整数"));
}

// ---------------------------------------------------------------------------
// 素数ごとの大きさ
// ---------------------------------------------------------------------------

#[test]
fn product_formula() {
    check(&[
        ("", " @padicabs(∞,((45)/(28))) @prodset(p; ⊤) @padicabs(p,((45)/(28))) =1", "真"),
        ("", " @padicabs(∞,((45)/(28))) @prodset(p; ⊤) @padicabs(p,((45)/(28))) =2", "偽"),
        ("", " @prodset(p; ⊤) @padicabs(p,((45)/(28)))", "=\\frac{28}{45}"),
        ("", " @prodset(p; ⊤) @padicabs(p,-12)", "=\\frac{1}{12}"),
        ("", " @prodset(p; ⊤) @padicabs(p,0)", "=0"),
        ("", " @prodset(p; isprime (p)=1) @padicabs(p,12)", "=\\frac{1}{12}"),
        ("", "abs(12) @prodset(p; ⊤) @padicabs(p,12) =1", "真"),
        ("$a=7", " @padicabs(∞,a) @prodset(p; ⊤) @padicabs(p,a) =1", "真"),
        ("$a=0", " @padicabs(∞,a) @prodset(p; ⊤) @padicabs(p,a) =1", "偽"),
        ("", " @forall(x∈ℚ∖⦃0⦄) @padicabs(∞,x) @prodset(p; ⊤) @padicabs(p,x) =1", "真"),
        ("", " @forall(x∈ℚ∖⦃0⦄) @padicabs(∞,x) @prodset(p; ⊤) @padicabs(p,x) =2", "偽"),
        // 素数を動くほかの積は、今までどおり
        ("", " @prodset(p; ⊤) (1- ((1)/(p^(2))))", "=\\frac{6}{\\pi^{2}}"),
    ]);
    assert!(error("", &[" @padicabs(∞,x) @prodset(p; ⊤) @padicabs(p,x) =1"]).contains("0 では積が 0"));
    assert!(error("", &[" @prodset(p; ⊤) @padicabs(p, sqrt(2))"]).contains("有理数"));
}

#[test]
fn places_of_a_fraction() {
    let (s, k) = sheet("", &["{places} (((45)/(28)))"]);
    let s = s.scene(k);
    assert!(s.kind.contains("素数 4 個"), "{}", s.kind);
    assert_eq!(s.notes[0], "|x|_∞ = 45/28・|x|_2 = 4 = 2^2（v_2 = −2）・|x|_3 = 1/9 = 3^(−2)（v_3 = 2）・|x|_5 = 1/5（v_5 = 1）・|x|_7 = 7（v_7 = −1）");
    // 棒の高さの和は 0
    let sum: f64 = s.fills.iter().map(|f| view::points(f).iter().map(|p| p[1]).fold(0.0, |a: f64, b| if b.abs() > a.abs() { b } else { a })).sum();
    assert!(sum.abs() < 1e-12);
    assert!(kind("", &["{places} (1)"]).contains("素数 0 個"));
    assert!(error("", &["{places} (0)"]).contains("+∞"));
    assert!(error("", &["{places} (pi)"]).contains("有理数"));
}

/// 式で書いたスライダーは、丸めた小数でなくその式の値で（3 で割れる回数は −1。√2・π は有理数でない）
#[test]
fn sliders_written_as_expressions() {
    let answer = |name_value: &str, row: &str| {
        let (n, v) = name_value.split_once('=').unwrap();
        let value = graph_core::equation::eval_constant_complex(v, &Default::default()).unwrap().re;
        graph_core::exact::convert::set_written(name_value);
        let out = Sheet::new(&[row]).param(n, value).read(0).map(|l| l.kind);
        graph_core::exact::convert::set_written("");
        out
    };
    assert!(answer("a=1/3", "v_3(a)").unwrap().contains("v₃(1/3) = −1"));
    assert!(answer("a=1/3", " @padicabs(3,a)").unwrap().contains("= 3"));
    assert!(answer("a=pi", "v_3(a)").unwrap_err().contains("有理数"));
    assert!(answer("a=sqrt(2)", " @padicabs(3,a)").unwrap_err().contains("有理数"));
    // 書いた桁のままの小数・整数は、今までどおり
    assert!(Sheet::new(&["v_5(a)"]).param("a", 0.1).kind(0).contains("= −1"));
    assert!(Sheet::new(&["v_3(a)"]).param("a", 18.0).kind(0).contains("= 2"));
    // 計算の途中で丸めた小数からは、決めない
    assert!(Sheet::new(&["v_3(a)"]).param("a", 1.0 / 3.0).error(0).contains("有理数"));
}

// ---------------------------------------------------------------------------
// 体の埋め込み
// ---------------------------------------------------------------------------

#[test]
fn embeddings_and_trace() {
    // (1+√2)⁵ = 41 + 29√2
    let (s, k) = sheet("$n=5", &["{embeddings} ((1+ sqrt(2))^(n))"]);
    let s = s.scene(k);
    assert!(s.kind.contains("2 個の埋め込み: Tr = 82、N = −1"), "{}", s.kind);
    assert!(s.notes[0].contains("82.01") && s.notes[0].contains("−0.0121"), "{:?}", s.notes);
    // 1 つは増え、1 つは減る
    let g = &s.graphs[0].series;
    assert!(g[0].ys[3] > g[0].ys[2] && g[1].ys[3] < g[1].ys[2] || g[1].ys[3] > g[1].ys[2] && g[0].ys[3] < g[0].ys[2]);
    // ∛2 は実の埋め込み 1 つと、複素の 2 つ
    let k = kind("", &["{embeddings} (1+surd(2,3))"]);
    assert!(k.contains("3 個の埋め込み: Tr = 3、N = 3"), "{k}");
    // 大きい体の中では、同じ値が 2 回ずつ
    assert!(kind("", &["{embeddings} (ℚ( sqrt(2), sqrt(3)),1+ sqrt(2))"]).contains("4 個の埋め込み: Tr = 4、N = 1"));
    assert!(kind("", &["{embeddings} (2+3i)"]).contains("Tr = 4、N = 13"));
    assert!(error("", &["{embeddings} (ℚ( sqrt(2)), sqrt(3))"]).contains("元ではありません"));
    assert!(error("", &["{embeddings} (pi)"]).contains("有理数と根号"));
}

#[test]
fn traces_of_other_fields() {
    check(&[
        ("", "{Tr}_(ℚ( sqrt(2), sqrt(3))/ℚ)(1+ sqrt(2)+ sqrt(6))", "=4"),
        ("", "N_(ℚ(surd(2,3))/ℚ)(1+surd(2,3))", "=3"),
        ("", "{Tr}_(ℚ(i)/ℚ)((1+i)^(3))=-4", "真"),
        ("K=ℚ( sqrt(2), sqrt(5))", "{Tr}_(K/ℚ)( sqrt(10))=0", "真"),
        ("K=ℚ( sqrt(2), sqrt(5))", "{Tr}_(K/ℚ)( sqrt(10))=1", "偽"),
        ("$n=5", "{Tr}_(ℚ( sqrt(2))/ℚ)((1+ sqrt(2))^(n))∈ℤ", "真"),
        ("$n=5", "{Tr}_(ℚ( sqrt(2))/ℚ)((((1+ sqrt(2))/(2)))^(n))∈ℤ", "偽"),
    ]);
    assert!(error("", &["{Tr}_(ℚ( sqrt(2), sqrt(3))/ℚ)( sqrt(5))"]).contains("元ではありません"));
}

/// 和はいつも整数・片方だけは整数でない
#[test]
fn always_an_integer() {
    check(&[
        ("", " @forall(n∈ℕ) (1+ sqrt(2))^(n)+(1- sqrt(2))^(n)∈ℤ", "真"),
        ("", " @forall(n∈ℕ) (1+ sqrt(2))^(n)∈ℤ", "偽"),
        ("", " @forall(n∈ℕ) (1+ sqrt(2))^(n)-(1- sqrt(2))^(n)∈ℤ", "偽"),
        ("", " @forall(n∈ℕ) (((1+ sqrt(2))^(n)-(1- sqrt(2))^(n))/(2 sqrt(2)))∈ℤ", "真"),
        ("", " @forall(n∈ℕ) (((1+ sqrt(5))/(2)))^(n)+(((1- sqrt(5))/(2)))^(n)∈ℤ", "真"),
        ("", " @forall(n∈ℕ) (((1+ sqrt(3))/(2)))^(n)+(((1- sqrt(3))/(2)))^(n)∈ℤ", "偽"),
        ("", " @forall(m∈ℕ) (3+ sqrt(5))^(2m)+(3- sqrt(5))^(2m)∈ℤ", "真"),
        ("", " @forall(n∈ℕ) {Tr}_(ℚ( sqrt(2))/ℚ)((1+ sqrt(2))^(n))∈ℤ", "真"),
        ("", " @forall(n∈ℕ) {Tr}_(ℚ( sqrt(2))/ℚ)((((1+ sqrt(2))/(2)))^(n))∈ℤ", "偽"),
        ("", " @forall(n∈ℕ) 2^(n)+3^(n)∈ℤ", "真"),
        ("", " @forall(n∈(ℤ∩[0,∞))) (1+ sqrt(2))^(n)+(1- sqrt(2))^(n)∈ℤ", "真"),
        // n = 0 では 1/2 + 1/2、n = 1 で 1
        ("", " @forall(n∈(ℤ∩[0,∞))) ((1)/(2))*(1+ sqrt(2))^(n)+((1)/(2))*(1- sqrt(2))^(n)∈ℤ", "真"),
        ("{alpha} =1+ sqrt(2)", " @forall(n∈ℕ) {Tr}_(ℚ( sqrt(2))/ℚ)( {alpha} ^(n))∈ℤ", "真"),
        ("", " @forall(n∈ℕ) ((2^(n)+3^(n))/(5))∈ℤ", "偽"),
        ("K=ℚ( sqrt(7))", " @forall(n∈ℕ) N_(K/ℚ)((3+ sqrt(7))^(n))∈ℤ", "真"),
    ]);
}
