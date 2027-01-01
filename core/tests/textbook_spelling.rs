//! 教科書に書いてあるとおりの、∀ や関数の引数を省いた公式。正しい行と、少しだけ違う行（core/src/judge/unsaid.rs・derivatives/leibniz_chain.rs ほか）。
//! 前は、gcd(a,b)·lcm(a,b) = ab を「偽（反例 a = 0.7）」、dy/dx = 2 dx/dy を「0 = 0 で真」、dy/dx = 2 を「偽」と答えていた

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
    let bad: Vec<String> = rows.iter().map(|r| (r, kind(r))).filter(|(_, k)| !k.starts_with(want)).map(|(r, k)| format!("{r:?}\n    {k}")).collect();
    assert!(bad.is_empty(), "{want} でない行が {} 個:\n{}", bad.len(), bad.join("\n"));
}

/// 約数・合同式の文の文字は整数
#[test]
fn whole_numbers() {
    check(
        "成り立つ（真）",
        &[
            &["gcd (a,b) lcm (a,b)=ab"],
            &["gcd (a,b)= gcd (a,b-a)"],
            &["gcd (a,b)= gcd (b,a)"],
            &["a∣b, b∣c⇒a∣c"],
            &["a∣b, a∣c⇒a∣b+c"],
            &["mod((n^(3)-n)-(0),6)=0"],
            &["(mod((n^(2))-(0),4)=0∨mod((n^(2))-(1),4)=0)"],
            &["6∣(n^(3)-n)"],
            &["mod((a)-(b),n)=0⇒mod((a^(2))-(b^(2)),n)=0"],
            &["@forall(a∈ℤ) @forall(b∈ℤ) @forall(n∈ℕ) mod((a)-(b),n)=0⇒mod((a^(3))-(b^(3)),n)=0"],
            &["@forall(a∈ℤ) @forall(b∈ℤ) @forall(c∈ℤ) @forall(d∈ℤ) @forall(n∈ℕ) mod((a)-(b),n)=0∧mod((c)-(d),n)=0⇒mod((ac)-(bd),n)=0"],
            &["@forall(p∈ℤ) @forall(q∈ℤ) @forall(r∈ℤ) @forall(s∈ℤ) @forall(m∈ℕ) mod((p)-(q),m)=0∧mod((r)-(s),m)=0⇒mod((p+r)-(q+s),m)=0"],
        ],
    );
    check(
        "成り立たない（偽）",
        &[
            &["gcd (a,b)=a+b"],
            &["lcm (a,b)=ab"],
            &["a∣b⇒b∣a"],
            &["mod((a^(2))-(b^(2)),n)=0⇒mod((a)-(b),n)=0"],
            &["@forall(a∈ℤ) @forall(b∈ℤ) @forall(c∈ℤ) @forall(d∈ℤ) @forall(n∈ℕ) mod((a)-(b),n)=0∧mod((c)-(d),n)=0⇒mod((ac)-(b+d),n)=0"],
        ],
    );
}

/// 決めていないベクトルの公式
#[test]
fn vectors() {
    check(
        "成り立つ（真）",
        &[
            &["abs( {vec_a} + {vec_b} )^(2)= abs( {vec_a} )^(2)+2 {vec_a} * {vec_b} + abs( {vec_b} )^(2)"],
            &["{vec_a} × {vec_b} =- {vec_b} × {vec_a}"],
            &["{vec_a} *( {vec_b} × {vec_c} )= {vec_b} *( {vec_c} × {vec_a} )"],
            &["{vec_a} * {vec_b} =0⇔ {vec_a} * {vec_b} =0"],
            &["{vec_u} * {vec_v} =0⇒ abs( {vec_u} + {vec_v} )^(2)= abs( {vec_u} )^(2)+ abs( {vec_v} )^(2)"],
            &["abs( {vec_a} * {vec_b} )<= abs( {vec_a} ) abs( {vec_b} )"],
        ],
    );
    check(
        "成り立たない（偽）",
        &[
            &["abs( {vec_a} + {vec_b} )^(2)= abs( {vec_a} )^(2)+ abs( {vec_b} )^(2)"],
            &["{vec_a} × {vec_b} = {vec_b} × {vec_a}"],
            &["{vec_a} *( {vec_b} × {vec_c} )= {vec_b} *( {vec_a} × {vec_c} )"],
        ],
    );
}

/// 微分の比だけで書いた連鎖律
#[test]
fn chain_rules() {
    check(
        "成り立つ（真）",
        &[
            &["@diff(x) y = @diff(u) y @diff(x) u"],
            &["@diff(x) y = @diff(u) y (@diff(v) u) @diff(x) v"],
            &["@diff(x) y =((1)/(dx/dy))"],
            &["@diff(x) y =((1)/(@diff(y) x))"],
            &["@diff(x) y =((dy/dt)/(dx/dt))"],
            &["@diff(x) y =((@diff(t) y)/(@diff(t) x))"],
            &["@diff(x) y * @diff(y) x =1"],
            &["@diff(x) z = @diff(u) z @diff(x) u + @diff(v) z @diff(x) v"],
            &["@diff(t) z = @diff(x) z @diff(t) x + @diff(y) z @diff(t) y"],
            &["@diff(T) P = (@diff(V) P) @diff(T) V"],
            &["@diff(y) x @diff(z) y @diff(x) z =-1"],
        ],
    );
    check(
        "成り立たない（偽）",
        &[
            &["@diff(x) y = (@diff(y) u) @diff(x) u"],
            &["@diff(x) y =((dx/dt)/(dy/dt))"],
            &["@diff(x) z = @diff(u) z @diff(x) u - @diff(v) z @diff(x) v"],
        ],
    );
}

/// 分布の式は、値の動く範囲の中でだけ正しい
#[test]
fn ranges_of_distributions() {
    check(
        "成り立つ（真）",
        &[
            &["X∼ {Exp} (2)", "@forall(x∈[0,∞)) F_(X)(x)=1-e^(-2x)"],
            &["X∼ {Exp} ( {lambda} )", "@forall(t∈(0,∞)) @prob(@cases(1,X>t;0)) =e^(- {lambda} t)"],
            &["U∼U(0,3)", "@forall(u,0,3) @prob(@cases(1,U<=u;0)) =((u)/(3))"],
            &["X∼N( mu , sigma ^(2))", "@forall(x) f_(X)(x)=((1)/(sqrt(2 pi sigma ^(2))))e^(-(((x- mu )^(2))/(2 sigma ^(2))))"],
        ],
    );
    check(
        "成り立たない（偽）",
        &[
            &["X∼ {Exp} (2)", "@forall(x) F_(X)(x)=1-e^(-2x)"],
            &["U∼U(0,3)", "@forall(u) @prob(@cases(1,U<=u;0)) =((u)/(3))"],
        ],
    );
}

/// 実数の不等式・性質の文・展開
#[test]
fn inequalities_and_properties() {
    check(
        "成り立つ（真）",
        &[
            &["a^(2)+b^(2)>=2ab"],
            &["a^(2)+b^(2)+c^(2)>=ab+bc+ca"],
            &["abs( sin a- sin b)<= abs(a-b)"],
            &["(a^(2)+b^(2))(x^(2)+y^(2))>=(ax+by)^(2)"],
            &["ax^(2)+bx+c=0⇔x=((-b± sqrt(b^(2)-4ac))/(2a))"],
            &["@sum(k,1,n) k^(3)=(((1)/(2))n(n+1))^(2)"],
            &["sin x=x-((x^(3))/(6))+o(x^(3))"],
            &["sqrt(x^(2)+x)=x+((1)/(2))+o(1)"],
            &["e^(x)=1+x+O(x^(2))"],
            &["f(x)=x^(3)-3x", "f は x=1 で極小"],
            &["f(x)= abs(x)", "f は x=0 で微分可能でない"],
            &["f(x)= abs(x)", "f は x=0 で連続"],
            &["f(x)= floor(x)", "f は x=((1)/(2)) で連続"],
            &["f(x)=x^(2)", "f は (0,∞) で単調増加"],
            &["f(x)=x^(2)", "f は (0,∞) で増加"],
            &["g(t)= sin t", "g は周期 2 pi"],
            &["f(x)=x^(2)", "f は偶関数"],
            &["sqrt(2)∉ℚ"],
            &["((a+b)/(2))>= sqrt(ab)"],
            &["ln a<=a-1"],
            &["X⟂Y", "V[X+Y]=V[X]+V[Y]"],
            &["J=E_21-E_12", "J^( 2)=-I"],
        ],
    );
    check(
        "成り立たない（偽）",
        &[
            &["@sum(k,1,n) k^(3)=(((1)/(2))n(n-1))^(2)"],
            &["cos x=1+x+o(x)"],
            &["f(x)=x^(3)-3x", "f は x=1 で極大"],
            &["f(x)= abs(x)", "f は x=0 で微分可能"],
            &["f(x)= floor(x)", "f は x=0 で連続"],
            &["f(x)=x^(2)", "f は (-∞,0) で増加"],
            &["f(x)= sin x", "f は周期 pi の周期関数"],
            &["J=E_21-E_12", "J^( 2)=I"],
        ],
    );
}

/// 右辺が数だけの微分方程式と、読み方の案内
#[test]
fn slopes_that_are_numbers() {
    for row in ["@diff(x) y =2", "@diff(t) x =3", "@diff(x,2) y =2", "2 @diff(x) y =3"] {
        let k = kind(&[row]);
        assert!(k.starts_with("常微分方程式"), "{row}: {k}");
    }
    assert!(kind(&["@diff(y) x =0"]).starts_with("成り立つ（真）"));
    // 止めた座標の微分 0 どうしを比べて「真」と言わない
    let k = kind(&["@diff(t) y =3 @diff(t) x"]);
    assert!(k.contains("間の関係が決まっていない"), "{k}");
    let k = kind(&["@diff(x) y =2 @diff(y) x"]);
    assert!(k.contains("逆数"), "{k}");
    // 値を決めれば意味のある式は、真偽を言わない
    for row in ["a^(2)+b^(2)<1", "a+b>c", "mod((n^(2))-(1),3)=0"] {
        let k = kind(&[row]);
        assert!(k.starts_with("誤り: 変数"), "{row}: {k}");
    }
    assert!(kind(&["X⟂Y"]).starts_with("条件: X と Y は独立"));
}
