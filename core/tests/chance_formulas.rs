//! 確率と期待値の、教科書の公式（core/src/textbook/chance）。正しい行と、少しだけ違う行。
//! 前は、中身を決めていない事象・母数が文字の分布の行は、どれも誤りか「決められません」だった

#[path = "common/view.rs"]
mod view;

use view::Sheet;

fn kind(rows: &[&str]) -> String {
    match Sheet::new(rows).set("line", true).read(rows.len() - 1) {
        Ok(l) => l.kind,
        Err(e) => format!("誤り: {e}"),
    }
}

fn check(want: &str, rows: &[&[&str]]) {
    let bad: Vec<String> = rows.iter().map(|r| (r, kind(r))).filter(|(_, k)| !k.starts_with(want)).map(|(r, k)| format!("{r:?}: {k}")).collect();
    assert!(bad.is_empty(), "{want} のはず:\n{}", bad.join("\n"));
}

/// どの事象でも成り立つ公式
#[test]
fn formulas_for_any_events() {
    check(
        "成り立つ（真）",
        &[
            &["P(A∪B)=P(A)+P(B)-P(A∩B)"],
            &["P(C∪D)=P(C)+P(D)-P(C∩D)"],
            &["P(A∣B)=((P(A∩B))/(P(B)))"],
            &["P(A^(c))=1-P(A)"],
            &["P(A∖B)=P(A)-P(A∩B)"],
            &["P(A△B)=P(A)+P(B)-2P(A∩B)"],
            &["A∩B=∅", "P(A∪B)=P(A)+P(B)"],
            &["A∩B=∅⇒P(A∪B)=P(A)+P(B)"],
            &["A⊂B⇒P(A)<=P(B)"],
            &["P(A∪B)<=P(A)+P(B)"],
            &["P(A_1∪A_2)<=P(A_1)+P(A_2)"],
            &["P(A∩B)>=P(A)+P(B)-1"],
            &["0<=P(A)<=1"],
            &["P(∅)=0"],
            &["P( {Omega} )=1"],
            &["P(A∪B∪C)=P(A)+P(B)+P(C)-P(A∩B)-P(B∩C)-P(C∩A)+P(A∩B∩C)"],
            &["P(A∣B)=((P(B∣A)P(A))/(P(B)))"],
            &["P(A)=P(A∣B)P(B)+P(A∣B^(c))P(B^(c))"],
            &["P(A∣B)+P(A^(c)∣B)=1"],
        ],
    );
    check(
        "成り立たない（偽）",
        &[
            &["P(A∪B)=P(A)+P(B)"],
            &["P(A∣B)=((P(A∩B))/(P(A)))"],
            &["P(A^(c))=P(A)"],
            &["P(A∩B)=P(A)P(B)"],
            &["P(A∖B)=P(A)-P(B)"],
            &["P(A△B)=P(A)+P(B)-P(A∩B)"],
            &["A⊂B⇒P(B)<=P(A)"],
            &["P(A∪B)<P(A)+P(B)"],
            &["P( {Omega} )=2"],
            &["P(A∪B∪C)=P(A)+P(B)+P(C)-P(A∩B)-P(B∩C)-P(C∩A)"],
            &["P(A∣B)=P(B∣A)"],
            &["P(A∣B)+P(A∣B^(c))=1"],
        ],
    );
}

/// どの確率変数でも成り立つ公式と、母数が文字の分布の平均・分散
#[test]
fn formulas_for_any_random_variables() {
    check(
        "成り立つ（真）",
        &[
            &["V[X]=E[X^(2)]-(E[X])^(2)"],
            &["{Var} (Y)=E[Y^(2)]-E[Y]^(2)"],
            &["E[aX+b]=aE[X]+b"],
            &["V[aX+b]=a^(2)V[X]"],
            &["E[X+Y]=E[X]+E[Y]"],
            &["X⟂Y⇒E[XY]=E[X]E[Y]"],
            &["X⟂Y", "V[X+Y]=V[X]+V[Y]"],
            &["V[X+Y]=V[X]+V[Y]+2 {Cov} (X,Y)"],
            &["{Cov} (X,Y)=E[XY]-E[X]E[Y]"],
            &["{Cov} (X,Y)=E[(X-E[X])(Y-E[Y])]"],
            &["E[(X-E[X])^(2)]=V[X]"],
            &["E[(X+Y)^(2)]=E[X^(2)]+2E[XY]+E[Y^(2)]"],
            &["E[X]^(2)<=E[X^(2)]"],
            &["V[X]>=0"],
            &["E[XY]^(2)<=E[X^(2)]E[Y^(2)]"],
            &["{Cov} (X,Y)^(2)<=V[X]V[Y]"],
            &["X∼B(n,p)", "E[X]=np"],
            &["X∼B(n,p)", "V[X]=np(1-p)"],
            &["X∼B(n,p)", "E[X]=np, V[X]=np(1-p)"],
            &["X∼B(10,((1)/(2)))", "E(X)=5, V(X)=((5)/(2))"],
            &["X∼N( mu , sigma ^(2))", "E[X]=mu"],
            &["X∼N( mu , sigma ^(2))", "V[X]=sigma ^(2)"],
            &["X∼N( mu , sigma ^(2))", "E[X^(2)]=mu ^(2)+ sigma ^(2)"],
            &["X∼N( mu , sigma ^(2))", "V[((X- mu)/(sigma))]=1"],
            &["X_1,X_2∼N( mu , sigma ^(2))", "V[((X_1+X_2)/(2))]=((sigma ^(2))/(2))"],
            &["X∼ Po ( {lambda} )", "E[X]={lambda}"],
            &["X∼ Exp ( {lambda} )", "E[X]=((1)/({lambda}))"],
            &["X∼ Ge (p)", "E[X]=((1)/(p))"],
            &["X∼ Ge (p)", "V[X]=((1-p)/(p^(2)))"],
            &["X∼U(a,b)", "E[X]=((a+b)/(2))"],
            &["X∼U(a,b)", "V[X]=(((b-a)^(2))/(12))"],
            &["@prob(@cases(1,X=0;0)) =((1)/(3)), @prob(@cases(1,X=2;0)) =((2)/(3))", "E[X]=((4)/(3))"],
            &["A= ⦃x∣(x∈ℝ)∧(x^(2)<4)⦄", "A=(-2,2)"],
        ],
    );
    check(
        "成り立たない（偽）",
        &[
            &["V[X]=E[X^(2)]-E[X]"],
            &["E[aX+b]=aE[X]"],
            &["V[aX+b]=aV[X]"],
            &["E[XY]=E[X]E[Y]"],
            &["V[X+Y]=V[X]+V[Y]"],
            &["V[X-Y]=V[X]-V[Y]"],
            &["{Cov} (X,Y)=E[XY]"],
            &["E[X^(2)]>=E[X]"],
            &["V[X]>0"],
            &["E[XY]<=E[X]E[Y]"],
            &["E[X^(2)]=E[X]^(2)"],
            &["X∼B(n,p)", "V[X]=np"],
            &["X∼B(n,p)", "E[X]=np, V[X]=np"],
            &["X∼B(10,((1)/(2)))", "E(X)=5, V(X)=3"],
            &["X∼N( mu , sigma ^(2))", "V[X]=sigma"],
            &["X∼ Exp ( {lambda} )", "E[X]={lambda}"],
            &["X∼U(a,b)", "V[X]=(((b-a)^(2))/(6))"],
            &["@prob(@cases(1,X=0;0)) =((1)/(3)), @prob(@cases(1,X=2;0)) =((2)/(3))", "E[X]=((2)/(3))"],
        ],
    );
}

/// 母数が文字の分布の、確率・密度・分布関数
#[test]
fn laws_with_letters() {
    check(
        "成り立つ（真）",
        &[
            &["X∼ Po ( {lambda} )", "@prob(@cases(1,X=0;0)) =e^(- {lambda})"],
            &["X∼ Po ( {lambda} )", "@prob(@cases(1,X=k;0)) =(({lambda} ^(k))/(k!))e^(- {lambda})"],
            &["Y∼ Po ( {lambda} )", "@prob(@cases(1,Y=n;0)) =e^(- {lambda})(({lambda} ^(n))/(n!))"],
            &["X∼B(n,p)", "@prob(@cases(1,X=k;0)) = nCr(n,k) p^(k)(1-p)^(n-k)"],
            &["X∼B(n,p)", "@prob(@cases(1,X=k;0)) = nCr(n,k) p^(k)(1-p)^(n-k)"],
            &["X∼ Ge (p)", "@prob(@cases(1,X=k;0)) =p(1-p)^(k-1)"],
            &["X∼ Ge (p)", "@prob(@cases(1,X>k;0)) =(1-p)^(k)"],
            &["X∼ Exp ( {lambda} )", "@prob(@cases(1,X>t;0)) =e^(- {lambda} t)"],
            &["X∼ Exp ( {lambda} )", "@prob(@cases(1,X<=t;0)) =1-e^(- {lambda} t)"],
            &["X∼ Exp ( {lambda} )", "@prob(@cases(1,X>s+t;0),@cases(1,X>s;0)) = @prob(@cases(1,X>t;0))"],
            &["X∼ Ge (p)", "@prob(@cases(1,X>m+n;0),@cases(1,X>m;0)) = @prob(@cases(1,X>n;0))"],
            &["X∼ Exp ( {lambda} )", "f_(X)(x)= {lambda} e^(- {lambda} x)"],
            &["X∼ Exp ( {lambda} )", "F_(X)(x)=1-e^(- {lambda} x)"],
            &["X∼N( mu , sigma ^(2))", "f_(X)(x)=((1)/(sqrt(2 pi sigma ^(2))))e^(-(((x- mu )^(2))/(2 sigma ^(2))))"],
            &["X∼N( mu , sigma ^(2))", "f_(X)(x)=((1)/(sqrt(2 pi) sigma)) exp (-(((x- mu )^(2))/(2 sigma ^(2))))"],
            &["X∼N( mu , sigma ^(2))", "@prob(@cases(1,X<= mu;0)) =((1)/(2))"],
            &["X∼U(a,b)", "f_(X)(x)=((1)/(b-a))"],
            &["X∼U(a,b)", "F_(X)(x)=((x-a)/(b-a))"],
        ],
    );
    check(
        "成り立たない（偽）",
        &[
            &["X∼ Po ( {lambda} )", "@prob(@cases(1,X=k;0)) =(({lambda} ^(k))/(k!))e^({lambda})"],
            &["X∼B(n,p)", "@prob(@cases(1,X=k;0)) = nCr(n,k) p^(k)(1-p)^(n)"],
            &["X∼ Ge (p)", "@prob(@cases(1,X=k;0)) =p(1-p)^(k)"],
            &["X∼ Ge (p)", "@prob(@cases(1,X>=k;0)) =(1-p)^(k)"],
            &["X∼ Exp ( {lambda} )", "@prob(@cases(1,X<=t;0)) =e^(- {lambda} t)"],
            &["X∼ Exp ( {lambda} )", "@prob(@cases(1,X>s+t;0),@cases(1,X>s;0)) = @prob(@cases(1,X>s;0))"],
            &["X∼ Exp ( {lambda} )", "f_(X)(x)=e^(- {lambda} x)"],
            &["X∼N( mu , sigma ^(2))", "f_(X)(x)=((1)/(sqrt(2 pi)))e^(-(((x- mu )^(2))/(2 sigma ^(2))))"],
            &["X∼N( mu , sigma ^(2))", "@prob(@cases(1,X> mu;0)) =((1)/(3))"],
        ],
    );
}

/// 並べて書いた所属と、条件で決めた集合が区間に等しいという主張
#[test]
fn listed_members_and_intervals() {
    check(
        "成り立つ（真）",
        &[
            &["A=(⦃1,2,3⦄)", "2∈A, 4∉A"],
            &["A= ⦃x∣x^(2)<4⦄", "A=(-2,2)"],
        ],
    );
    check(
        "成り立たない（偽）",
        &[
            &["A=(⦃1,2,3⦄)", "2∈A, 3∉A"],
            &["A= ⦃x∣x^(2)<4⦄", "A=⦃x∣x∈([-2,2])⦄"],
        ],
    );
}

/// 偽の説明には、公式の外れる場合と、成り立つための条件を書く
#[test]
fn reasons_are_told() {
    for (rows, words) in [
        (&["P(A∪B)=P(A)+P(B)"][..], &["どの事象でも成り立つわけではありません", "反例: "][..]),
        (&["P(A∩B)=P(A)P(B)"], &["A と B が独立なら成り立ちます"]),
        (&["V[X+Y]=V[X]+V[Y]"], &["X と Y が独立なら成り立ちます"]),
        (&["V[X]>0"], &["X がいつも 1 を取るとき、左辺 0・右辺 0"]),
    ] {
        let k = kind(rows);
        assert!(words.iter().all(|w| k.contains(w)), "{rows:?}: {k}");
    }
}

/// 値を決めた行があるときは、その値で答える。関数の定義 $P(x)$・$V(r)$ と、決めていない μ には使わない
#[test]
fn given_values_and_other_meanings_stay() {
    check(
        "成り立つ（真）",
        &[
            &["P(A)=((1)/(3))", "P(B)=((1)/(4))", "P(A∩B)=((1)/(12))", "P(A∩B)=P(A)P(B)"],
            &["E[X]=3", "V[X]=4", "E[X^(2)]=13"],
            &["P(x)=x^(2)+1", "P(2)=5"],
        ],
    );
    for rows in [&["V(r)=((4)/(3)) pi r^(3)"][..], &["X∼ {Exp} (1)", "E[X]= mu"]] {
        let k = kind(rows);
        assert!(!k.contains("（真）") && !k.contains("（偽）"), "{rows:?}: {k}");
    }
}
