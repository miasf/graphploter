//! 添字の共有・素数ごとの大きさ・体のトレースの行を、短い書き方・教科書の定義の式のまま・名前と数を変えた例の 3 通りで確かめる
//! （`views/shared_index.rs`）。答えは手計算。真の行と偽の行を対に置く

#[path = "common/rows.rs"]
mod rows;
#[path = "common/view.rs"]
mod view;

use rows::check;
use view::Sheet;

/// 3-4-5 の直角三角形（周の半分 6）
const RIGHT: &str = "A=(0,0) ; B=(4,0) ; C=(4,3)";
const SEGMENT: &str = "P=(0,0) ; Q=(1,0)";
/// 番号つきの点（隣どうしの距離 1）
const STEPS: &str = "P_1=(0,0) ; P_2=(1,0) ; P_3=(1,1) ; P_4=(0,1)";

fn all(table: &[(&str, &str, &str)]) {
    check(table);
}

fn error(rows: &[&str]) -> String {
    Sheet::new(rows).error(rows.len() - 1)
}

/// $w=\sum_\nu\Delta(I_\nu)\log_2d_\nu$: 命令・距離の式・Σ・∀ のどれで書いても同じ
#[test]
fn length_three_ways() {
    all(&[
        (RIGHT, "w( @ddir((A,B,C)) (8))=18", "真"),
        (RIGHT, "w( @ddir((A,B,C)) (8))=12", "偽"),
        (RIGHT, "((abs(A-B)+ abs(B-C)+ abs(C-A))/(2)) @logbase(2) 8=18", "真"),
        (RIGHT, "((abs(A-B)+ abs(B-C)+ abs(C-A))/(2)) @logbase(2) 8=12", "偽"),
        ("I_1=⦃(0,0),(3,4)⦄ ; I_2=⦃(0,0),(1,0)⦄", " @sum(k,1,2) @lap (I_(k)) @logbase(2) (2^(k))=7", "真"),
        ("I_1=⦃(0,0),(3,4)⦄ ; I_2=⦃(0,0),(1,0)⦄", " @sum(k,1,2) @lap (I_(k)) @logbase(2) (2^(k))=8", "偽"),
        ("I_1=⦃(0,0),(3,4)⦄ ; I_2=⦃(0,0),(1,0)⦄ ; Y= @bigotimes(k,1,2) D_(I_(k))(2^(k))", "w(Y)=7", "真"),
        ("I_1=⦃(0,0),(3,4)⦄ ; I_2=⦃(0,0),(1,0)⦄ ; Y= @bigotimes(k,1,2) D_(I_(k))(2^(k))", "w(Y)=8", "偽"),
        (STEPS, " @sum(k,1,3) @lap ((P_(k),P_(k+1)))=3", "真"),
        (STEPS, " @sum(k,1,3) @lap ((P_(k),P_(k+1)))=2", "偽"),
        (STEPS, " @sum(k,1,3) w( @ddir((P_(k),P_(k+1))) (4))=6", "真"),
        (STEPS, " @sum(k,1,3) w( @ddir((P_(k),P_(k+1))) (4))=3", "偽"),
        // 個数 d の全部で
        (SEGMENT, " @forall(d∈ℕ) w( @ddir((P,Q)) (d))=abs(P-Q) @logbase(2) d", "真"),
        (SEGMENT, " @forall(d∈ℕ) w( @ddir((P,Q)) (d))=d", "偽"),
        (SEGMENT, " @forall(d∈ℕ) w( @ddir((P,Q)) (d))=2 @logbase(2) d", "偽"),
        (SEGMENT, " @forall(d∈ℕ) w( @ddir((P,Q)) (d^(2)))=2w( @ddir((P,Q)) (d))", "真"),
        (SEGMENT, " @forall(d∈ℕ) w( @ddir((P,Q)) (2))+w( @ddir((P,Q)) (d))= @logbase(2) d+1", "真"),
        (SEGMENT, " @forall(d∈ℕ) w( @ddir((P,Q)) (d))=( @logbase(2) d)^(2)", "偽"),
        (SEGMENT, " @forall(d∈⦃2,4,8⦄) w( @ddir((P,Q)) (d))= @lap ((P,Q)) @logbase(2) d", "真"),
        (SEGMENT, " @forall(d∈⦃2,4,8⦄) w( @ddir((P,Q)) (d))= @lap ((P,Q))", "偽"),
        // c 倍すると c 倍
        (RIGHT, " @forall(c∈⦃1,2,3⦄) @lap ((cA,cB,cC))=c @lap ((A,B,C))", "真"),
        (RIGHT, " @forall(c∈⦃1,2,3⦄) @lap ((cA,cB,cC))= @lap ((A,B,C))", "偽"),
    ]);
}

/// 式で書いた点 Q + (1, 0) は、ひとまとまりで引く
#[test]
fn points_written_as_sums() {
    all(&[
        (SEGMENT, " @lap ((P,Q+(1,0)))=2", "真"),
        (SEGMENT, " @lap ((P,Q+(1,0)))=0", "偽"),
        (SEGMENT, "w( @ddir((P,Q+(1,0),P-(0,3))) (2))=((5+ sqrt(13))/(2))", "真"),
        (&format!("{RIGHT} ; v=(7,-2)"), " @lap ((A+v,B+v,C+v))= @lap ((A,B,C))", "真"),
        (&format!("{RIGHT} ; v=(7,-2)"), " @lap ((A+v,B+v,C))= @lap ((A,B,C))", "偽"),
    ]);
    let s = Sheet::new(&["P=(0,0)", "Q=(1,0)", "{detour} (P,Q,Q+(2,0))"]);
    assert!(s.kind(2).contains("= 2"), "{}", s.kind(2));
}

/// 動く点 (x, y) の入った長さは、距離の式と同じ図。4 点以上では断る
#[test]
fn moving_point() {
    all(&[
        ("P=(-1,0) ; Q=(1,0)", " @lap ((P,Q,(x,y)))- @lap ((P,Q))=1", "図((sqrt((x+1)^(2)+y^(2))+ sqrt((x-1)^(2)+y^(2))-2)/(2))=1"),
        ("P=(-1,0) ; Q=(1,0)", "z= @lap ((P,Q,(x,y)))", "図z=((sqrt((x+1)^(2)+y^(2))+ sqrt((x-1)^(2)+y^(2))+2)/(2))"),
        ("", " @lap (x^(2)+y^(2))", "=4"),
    ]);
    assert!(error(&["P=(0,0)", "Q=(1,0)", "R=(0,1)", "y= @lap ((P,Q,R,(x,0)))"]).contains("4 点以上"));
    assert!(error(&["P=(0,0)", "Q=(1,0)", "y=w( @ddir((P,Q)) (x))"]).contains("1 以上の整数"));
}

/// $D_I(d)=\sum_j\bigotimes_{x\in I}e_j$ と、共有の積どうしの等式
#[test]
fn equal_tensors() {
    let y = &format!("{RIGHT} ; Y= @ddir((A,B,C)) (3)");
    let i = &format!("{RIGHT} ; I=⦃A,B,C⦄");
    all(&[
        (y, "Y= @sum(j,1,3) e_(j)⊗e_(j)⊗e_(j)", "真"),
        (y, "Y= @sum(j,1,2) e_(j)⊗e_(j)⊗e_(j)", "偽"),
        (i, "D_(I)(3)= @sum(j,1,3) @bigotimes(x; x∈I) e_(j)", "真"),
        (i, "D_(I)(4)= @sum(j,1,3) @bigotimes(x; x∈I) e_(j)", "偽"),
        (RIGHT, "2 @ddir((A,B)) (2)=2e_1⊗e_1+2e_2⊗e_2", "真"),
        (RIGHT, "2 @ddir((A,B)) (2)=e_1⊗e_1+e_2⊗e_2", "偽"),
        (RIGHT, " @ddir((A,B,C)) (2)= @ddir((C,A,B)) (2)", "真"),
        // 点ごとの次元・因子の数が違えば、等しくない
        (RIGHT, " @ddir((A,B,C)) (2)= @ddir((A,B)) (2)", "偽"),
        (RIGHT, " @ddir((A,B)) (2)⊗ @ddir((A,B)) (2)= @ddir((A,B)) (4)", "真"),
        (RIGHT, " @ddir((A,B)) (2)⊗ @ddir((A,B)) (2)= @ddir((A,B)) (5)", "偽"),
        (RIGHT, " @ddir((A,B)) (2)^(⊗2)= @ddir((A,B)) (4)", "真"),
        (RIGHT, " @ddir((A,B)) (2)^(⊗2)= @ddir((A,B)) (2)", "偽"),
    ]);
}

/// 付値の定義 $\max\{k\mid p^k\mid n\}$・$\lvert x\rvert_p=p^{-v_p(x)}$・素因数分解の式
#[test]
fn sizes_three_ways() {
    let h = "((45)/(28))";
    all(&[
        ("", "v_3(54)= max ⦃k∣(k∈ℕ)∧(3^(k)∣54)⦄", "真"),
        ("", "v_2(54)= max ⦃k∣(k∈ℕ)∧(3^(k)∣54)⦄", "偽"),
        ("", &format!(" @padicabs(3,{h}) =3^(-v_3({h}))"), "真"),
        ("", &format!(" @padicabs(3,{h}) =3^(v_3({h}))"), "偽"),
        ("", &format!("abs({h}) @prodset(p; isprime (p)=1) p^(-v_(p)({h}))=1"), "真"),
        ("", &format!("abs({h}) @prodset(p; isprime (p)=1) p^(v_(p)({h}))=1"), "偽"),
        ("", &format!(" @prodset(p; p∈⦃2,3,5,7⦄) @padicabs(p,{h}) =((28)/(45))"), "真"),
        ("", &format!(" @prodset(p; p∈⦃2,3,5⦄) @padicabs(p,{h}) =((28)/(45))"), "偽"),
        ("", " @prodset(p; isprime (p)=1) p^(v_(p)(360))=360", "真"),
        ("", " @prodset(p; isprime (p)=1) p^(v_(p)(360))=180", "偽"),
        ("", " @forall(x∈ℚ∖⦃0⦄) abs(x) @prodset(p; isprime (p)=1) p^(-v_(p)(x))=1", "真"),
        ("", " @forall(x∈ℚ∖⦃0⦄) @prodset(p; isprime (p)=1) p^(v_(p)(x))=x", "偽"),
    ]);
    assert!(error(&[" @prodset(p; isprime (p)=1) p^(v_(p)(0))=1"]).contains("+∞"));
}

/// 和が整数であること: ∈ℤ と、定義の ∃m∈ℤ。トレースは、共役との和・二項定理の和とも同じ
#[test]
fn traces_three_ways() {
    let up = "(2+ sqrt(3))^(k)";
    let down = "(2- sqrt(3))^(k)";
    all(&[
        ("", &format!(" @forall(k∈ℕ) {up}+{down}∈ℤ"), "真"),
        ("", &format!(" @forall(k∈ℕ) {up}∈ℤ"), "偽"),
        ("", &format!(" @forall(k∈ℕ) @exists(m∈ℤ) {up}+{down}=m"), "真"),
        ("", &format!(" @forall(k∈ℕ) @exists(m∈ℤ) m={up}+{down}"), "真"),
        ("", &format!(" @forall(k∈ℕ) @exists(m∈ℤ) {up}=m"), "偽"),
        ("$n=6", "{Tr}_(ℚ( sqrt(2))/ℚ)((1+ sqrt(2))^(n))=(1+ sqrt(2))^(n)+(1- sqrt(2))^(n)", "真"),
        ("$n=6", "{Tr}_(ℚ( sqrt(2))/ℚ)((1+ sqrt(2))^(n))=(1+ sqrt(2))^(n)", "偽"),
        ("", "N_(ℚ( sqrt(3))/ℚ)(5+2 sqrt(3))=(5+2 sqrt(3))(5-2 sqrt(3))", "真"),
        ("", "N_(ℚ( sqrt(3))/ℚ)(5+2 sqrt(3))=37", "偽"),
    ]);
}

/// 切り方の階数: 共有・e_j の和・場合分けの成分・δ の積のどれで書いても同じ
#[test]
fn ranks_four_ways() {
    let delta = "T_(ijk)= @cdiff(ij) @cdiff(jk) ,1<=i<=4,1<=j<=4,1<=k<=4";
    for rows in [
        &["A=(0,0)", "B=(4,0)", "C=(4,3)", "{cuts} ( @ddir((A,B,C)) (4))"][..],
        &["S= @sum(m,1,4) e_(m)⊗e_(m)⊗e_(m)", "{cuts} (S)"],
        &["S= @sum(m,2,4) (e_1⊗e_(m)⊗e_(m)+e_(m)⊗e_1⊗e_(m)+e_(m)⊗e_(m)⊗e_1)", "{cuts} (S)"],
        &[delta, "{cuts} (T)"],
    ] {
        let k = Sheet::new(rows).kind(rows.len() - 1);
        assert!(k.contains("どの切り方でも階数 4"), "{rows:?}: {k}");
    }
    let k = Sheet::new(&["S= @sum(m,1,3) e_(m)⊗e_(m)⊗e_(m)", "{cuts} (S)"]).kind(1);
    assert!(k.contains("どの切り方でも階数 3"), "{k}");
}

/// 長さに付けた名前・関数・点の集合の和と差
#[test]
fn named_lengths() {
    let f = "f(x,y)= @lap (((0,0),(1,0),(x,y)))";
    let sets = &format!("{RIGHT} ; I=⦃A,B⦄ ; J=⦃B,C⦄");
    all(&[
        (f, "f(3,0)=3", "真"),
        (f, "f(3,0)=2", "偽"),
        (f, "f(x,y)=2", "図((1+ sqrt(x^(2)+y^(2))+ sqrt((x-1)^(2)+y^(2)))/(2))=2"),
        ("g(s,t)= @lap (((0,0),(s,t)))", "g(3,4)=5", "真"),
        ("g(s,t)= @lap (((0,0),(s,t)))", "g(3,4)=7", "偽"),
        ("L= @lap (((0,0),(3,4)))", "2L=10", "真"),
        ("L= @lap (((0,0),(3,4)))", "2L=5", "偽"),
        (sets, " @lap (I∪J)= @lap ((A,B,C))", "真"),
        (sets, " @lap (I∪J)= @lap (I)", "偽"),
        (sets, " @lap (I∩J)=0", "真"),
        (sets, " @lap (I∪J)=6", "真"),
        (sets, " @lap (I∖J)=6", "偽"),
    ]);
    // 内部の書き方を文に出さない
    let s = Sheet::new(&["A=(0,0)", "B=(4,0)", " @ddir((A,B)) (2)= @ddir((A,B)) (3)"]).scene(2);
    assert!(s.notes[0].contains("D_{A,B}(2) と D_{A,B}(3)") && !s.notes[0].contains('@'), "{:?}", s.notes);
    assert!(error(&["A=(0,0)", "B=(4,0)", "I=⦃A,B⦄", " @lap (I∖I)=0"]).contains("空集合"));
}

/// 成分で決めたテンソルとの等式と、共有の積の成分 Y_{222}
#[test]
fn components_of_a_shared_tensor() {
    let t = &format!("T_(ijk)= @cases(1, i=j=k; 0) ,1<=i<=3,1<=j<=3,1<=k<=3 ; {RIGHT}");
    let y = &format!("{RIGHT} ; Y= @ddir((A,B,C)) (3)");
    // 4 番目の成分が 0 の、次元 4 の軸: 次元 3 のものとは等しくない
    let wide = &format!("T_(ijk)= @cases(1, (i=j)∧(j=k)∧(k<=3); 0) ,1<=i<=4,1<=j<=4,1<=k<=4 ; {RIGHT}");
    all(&[
        (t, " @ddir((A,B,C)) (3)=T", "真"),
        (t, " @ddir((A,B,C)) (4)=T", "偽"),
        (wide, " @ddir((A,B,C)) (3)=T", "偽"),
        (y, "Y_222=1", "真"),
        (y, "Y_221=1", "偽"),
        (y, "Y_221=0", "真"),
        // 同じ名前の T を前に読んでいても、今の行の T で答える
        (t, " @ddir((A,B,C)) (3)=T", "真"),
        (wide, " @ddir((A,B,C)) (3)=T", "偽"),
    ]);
    for (d, n) in [(3, 3), (4, 4), (2, 2)] {
        let k = Sheet::new(&[&format!("T_(ijk)= @cases(1, i=j=k; 0) ,1<=i<={d},1<=j<={d},1<=k<={d}"), "{cuts} (T)"]).kind(1);
        assert!(k.contains(&format!("どの切り方でも階数 {n}")), "{k}");
    }
}

/// 有理数の全部を動く a, b の a + b√m と、行列（√m を掛ける写像）のトレース・行列式
#[test]
fn traces_with_letters() {
    let k = "K=ℚ( sqrt(5))";
    let q = " @forall(a∈ℚ) @forall(b∈ℚ) ";
    all(&[
        (k, &format!("{q}{{Tr}}_(K/ℚ)(a+b sqrt(5))=2a"), "真"),
        (k, &format!("{q}{{Tr}}_(K/ℚ)(a+b sqrt(5))=2b"), "偽"),
        (k, &format!("{q}N_(K/ℚ)(a+b sqrt(5))=a^(2)-5b^(2)"), "真"),
        (k, &format!("{q}N_(K/ℚ)(a+b sqrt(5))=a^(2)+5b^(2)"), "偽"),
        ("", "{Tr}_(ℚ( sqrt(5))/ℚ)(1+2 sqrt(5))= @tr ⟦1,10;2,1⟧", "真"),
        ("", "N_(ℚ( sqrt(5))/ℚ)(1+2 sqrt(5))= @det ⟦1,10;2,1⟧", "真"),
        ("", "N_(ℚ( sqrt(5))/ℚ)(1+2 sqrt(5))= @det ⟦1,2;2,1⟧", "偽"),
    ]);
}

/// ∀ の文字は、同じ名前のスライダーがあっても、別のもの
#[test]
fn sliders_with_the_same_name() {
    all(&[
        ("$n=10", " @forall(n∈ℕ) (1+ sqrt(2))^(n)+(1- sqrt(2))^(n)∈ℤ", "真"),
        ("$n=10", " @forall(n∈ℕ) (1+ sqrt(2))^(n)∈ℤ", "偽"),
        (&format!("{SEGMENT} ; $d=4"), " @forall(d∈ℕ) w( @ddir((P,Q)) (d))= @logbase(2) d", "真"),
        (&format!("{SEGMENT} ; $d=4"), " @forall(d∈ℕ) w( @ddir((P,Q)) (d))=2", "偽"),
        (&format!("{RIGHT} ; $c=5"), " @forall(c∈⦃1,2,3⦄) @lap ((cA,cB,cC))=c @lap ((A,B,C))", "真"),
        (&format!("{RIGHT} ; $c=1"), " @forall(c∈⦃1,2,3⦄) @lap ((cA,cB,cC))= @lap ((A,B,C))", "偽"),
    ]);
}

/// 新しく打った行は、集合の波括弧のまま `D_(⦃P,Q⦄)(2)` で届く。保存した行と同じ答え
#[test]
fn freshly_typed_rows() {
    let y = &format!("{RIGHT} ; Y=D_(⦃A,B,C⦄)(2)");
    all(&[
        (y, "w(Y)=6", "真"),
        (y, "w(Y)=5", "偽"),
        (y, "Y= @sum(j,1,2) e_(j)⊗e_(j)⊗e_(j)", "真"),
        (y, "w(Y⊗D_(⦃A,B⦄)(4))=14", "真"),
        (RIGHT, "w(D_(⦃A,B⦄)(2)⊗D_(⦃B,C⦄)(4))=10", "真"),
        (RIGHT, "w(D_(⦃A,B⦄)(2)⊗D_(⦃B,C⦄)(4))=8", "偽"),
        (RIGHT, "w(D_(⦃A⦄)(8))=0", "真"),
        ("I_1=(⦃(0,0),(3,4)⦄) ; I_2=(⦃(0,0),(1,0)⦄)", " @sum(k,1,2) @lap (I_(k)) @logbase(2) (2^(k))=7", "真"),
        ("I_1=(⦃(0,0),(3,4)⦄) ; I_2=(⦃(0,0),(1,0)⦄) ; Y= @bigotimes(k,1,2) D_(I_(k))(2^(k))", "w(Y)=8", "偽"),
        (&format!("{RIGHT} ; I=(⦃A,B⦄) ; J=(⦃B,C⦄)"), " @lap (I∪J)=6", "真"),
        (&format!("{RIGHT} ; I=(⦃A,B⦄) ; J=(⦃B,C⦄)"), " @lap (I)<= @lap (J)", "偽"),
        (&format!("{RIGHT} ; I=(⦃A,B,C⦄)"), "D_(I)(3)= @sum(j,1,3) @bigotimes(x; x∈I) e_(j)", "真"),
    ]);
    let s = Sheet::new(&["A=(0,0)", "B=(4,0)", "C=(4,3)", "Y=D_(⦃A,B,C⦄)(2)", "Z_(n)=(1-2^(n))Y^(⊗n)", "G_(n)=2^(n)Y^(⊗n)", "L_(n)=0", "Y^(⊗n)=Z_(n)+G_(n)+L_(n)"]).param("n", 2.0);
    assert!(s.kind(3).contains("w(Y) = 6"), "{}", s.kind(3));
    assert!(s.kind(7).contains("n = 2"), "{}", s.kind(7));
    assert!(s.kind(4).contains("定義"), "{}", s.kind(4));
}

/// 冪の形の図は、横が冪・縦が log₂。スライダーで説明の行の数が変わらない
#[test]
fn powers_are_drawn_on_a_log_scale() {
    let at = |n: f64| {
        let s = Sheet::new(&["{embeddings} ((1+ sqrt(2))^(n))"]).param("n", n);
        s.scene(0)
    };
    let s = at(12.0);
    let last = |k: usize| *view::points(&s.points[k]).last().unwrap();
    let slope = (1.0 + 2f64.sqrt()).log2();
    let (up, down) = if last(0)[1] > 0.0 { (last(0), last(1)) } else { (last(1), last(0)) };
    assert!((up[0] - 12.0).abs() < 1e-6 && (up[1] - 12.0 * slope).abs() < 1e-5, "{up:?}");
    assert!((down[1] + 12.0 * slope).abs() < 1e-5, "{down:?}");
    assert_eq!(at(1.0).notes.len(), s.notes.len());
}
