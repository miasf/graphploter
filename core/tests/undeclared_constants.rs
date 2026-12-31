//! 決めていない定数の残る ∀・∃ の文（core/src/judge/constants.rs）: 省いた「どの a でも」を補って決める。正しい行と、少しだけ違う行。
//! 前は $\forall x\ (x+a)^2=x^2+2ax+a^2$ が「等式は、まだ描けません」の誤りだった

#[path = "common/view.rs"]
mod view;

use view::Sheet;

fn kind(rows: &[&str]) -> String {
    match Sheet::new(rows).set("line", true).read(rows.len() - 1) {
        Ok(l) => l.kind,
        Err(e) => format!("誤り: {e}"),
    }
}

/// 1 変数の不等式の行は図も出すので、札は「不等式の領域（どの x でも成り立つ（真））」の形
fn told(want: &str, k: &str) -> bool {
    let (mark, other) = if want.contains("（真）") { ("（真）", "（偽）") } else { ("（偽）", "（真）") };
    k.starts_with(want) || k.starts_with("不等式の領域（") && k.contains(mark) && !k.contains(other)
}

fn check(want: &str, rows: &[&[&str]]) {
    let bad: Vec<String> = rows.iter().map(|r| (r, kind(r))).filter(|(_, k)| !told(want, k)).map(|(r, k)| format!("{r:?}: {k}")).collect();
    assert!(bad.is_empty(), "{want} のはず:\n{}", bad.join("\n"));
}

#[test]
fn formulas_that_hold_for_every_constant() {
    check(
        "成り立つ（真）",
        &[
            &["@forall(x) (x+a)^(2)=x^(2)+2ax+a^(2)"],
            &["@forall(x) (x+a)(x-a)=x^(2)-a^(2)"],
            &["@forall(x) @diff(x) (ax^(2)+bx+c)=2ax+b"],
            &["@forall(r∈(0,∞)) @diff(r) (((k)/(r)))=-((k)/(r^(2)))"],
            &["@forall(r∈(0,∞)) ((k)/(r))*r=k"],
            &["@forall(t) @diff(t) (v_0t-((1)/(2))gt^(2))=v_0-gt"],
            &["@forall(t) @diff(t) (A sin {omega} t)=A {omega} cos {omega} t"],
            &["@forall(theta) (r cos theta )^(2)+(r sin theta )^(2)=r^(2)"],
            &["@forall(n∈ℕ) @sum(k,1,n) c=nc"],
            &["@forall(n∈ℕ) (1-r) @sum(k,1,n) ar^(k-1)=a(1-r^(n))"],
            &["@forall(x) abs(ax)= abs(a) abs(x)"],
            &["@forall(x) ax<= abs(a) abs(x)"],
            &["@forall(x∈(0,∞)) x^(a)x^(b)=x^(a+b)"],
            &["@forall(x) x^(2)+a^(2)>=2ax"],
            &["@forall(t) @diff(t,2) (A cos {omega} t+B sin {omega} t)=- {omega} ^(2)(A cos {omega} t+B sin {omega} t)"],
            &["@forall(t) @diff(t) (Ce^(-kt))=-kCe^(-kt)"],
            &["@exists(x) x^(2)=a^(2)"],
            &["@exists(x) x+a=b"],
            &["@forall(v) @diff(v) (((1)/(2))mv^(2))=mv"],
            &["@forall(h∈[0,∞)) mgh*2=2mgh"],
            &["@forall(z∈ℂ) abs(az)= abs(a) abs(z)"],
            &["@forall(x) sin (x+a)= sin x cos a+ cos x sin a"],
            &["@forall(x∈(0,∞)) @logbase(a) x^(2)=2 @logbase(a) x"],
            &["@forall(x∈(0,∞)) @forall(y∈(0,∞)) @logbase(a) (xy)= @logbase(a) x+ @logbase(a) y"],
            &["@forall(x) ax^(2)+bx+c=a(x+((b)/(2a)))^(2)+c-((b^(2))/(4a))"],
            &["@forall(n∈ℤ∩[2,∞)) x^(n)-1=(x-1) @sum(k,0,n-1) x^(k)"],
            &["@forall(a∈(0,∞)) @forall(b∈(0,∞)) ((a+b)/(2))>= sqrt(ab)"],
            &["@forall(x) @forall(y) x+y=y+x"],
            &["@forall(x∈[0,∞)) @forall(y∈[0,∞)) @forall(z∈[0,∞)) ((x+y+z)/(3))>= surd(xyz,3)"],
            &["@exists(x∈(0,∞)) @exists(y∈(0,∞)) x+y=1"],
            &["@forall(n∈ℕ) @forall(x∈[0,∞)) (1+x)^(n)>=1+nx"],
            &["@forall(x,0,1) @forall(y,0,1) xy<=1"],
            &["@forall({varepsilon}∈(0,∞)) @exists({delta}∈(0,∞)) @forall(x) abs(x-a)< {delta} ⇒ abs(x^(2)-a^(2))< {varepsilon}"],
            &["@forall({varepsilon}∈(0,∞)) @exists({delta}∈(0,∞)) @forall(x) abs(x-a)< {delta} ⇒ abs((cx+d)-(ca+d))< {varepsilon}"],
            &["@forall(x) sqrt(a)* sqrt(a)*x=ax"],
            &["m=((a+b)/(2))", "@forall(a) @forall(b) m-a=b-m"],
            &["m=((a+b)/(2))", "m-a=b-m"],
            &["conj(x) =((x_1+x_2+x_3)/(3))", "@forall(x_1) @forall(x_2) @forall(x_3) (x_1- conj(x) )^(2)+(x_2- conj(x) )^(2)+(x_3- conj(x) )^(2)=x_1^(2)+x_2^(2)+x_3^(2)-3 conj(x) ^(2)"],
            &["s=a+b", "p=ab", "@forall(a) @forall(b) a^(2)+b^(2)=s^(2)-2p"],
            &["s=a+b", "p=ab", "@forall(a) @forall(b) (a-b)^(2)=s^(2)-4p"],
            &["c=a", "@forall(x) x+c=x+a"],
            &["@forall(x) x^(2)>=0"],
            &["@forall(n∈ℤ) 3∣n^(3)-n"],
            &["@exists(x) x^(2)=2"],
            &["x>0⇒x+((1)/(x))>=2"],
            &["⦃a∣(a∈ℝ)∧(@forall(x∈[0,1)) a>=x)⦄=[1,∞)"],
        ],
    );
}

#[test]
fn formulas_that_fail_for_some_constant() {
    check(
        "成り立たない（偽）",
        &[
            &["@forall(x) (x+a)^(2)=x^(2)+a^(2)"],
            &["@forall(x) (x+a)(x-a)=x^(2)+a^(2)"],
            &["@forall(x) @diff(x) (ax^(2)+bx+c)=2ax"],
            &["@forall(r∈(0,∞)) @diff(r) (((k)/(r)))=((k)/(r^(2)))"],
            &["@forall(t) @diff(t) (v_0t-((1)/(2))gt^(2))=v_0+gt"],
            &["@forall(t) @diff(t) (A sin {omega} t)=A cos {omega} t"],
            &["@forall(theta) (r cos theta )^(2)+(r sin theta )^(2)=r"],
            &["@forall(n∈ℕ) @sum(k,1,n) c=c"],
            &["@forall(x) abs(a+x)= abs(a)+ abs(x)"],
            &["@forall(x) abs(ax)=a abs(x)"],
            &["@forall(x∈(0,∞)) x^(a)x^(b)=x^(ab)"],
            &["@forall(t) @diff(t,2) (A cos {omega} t+B sin {omega} t)= {omega} ^(2)(A cos {omega} t+B sin {omega} t)"],
            &["@forall(t) @diff(t) (Ce^(-kt))=kCe^(-kt)"],
            &["@exists(x) x^(2)=-1-a^(2)"],
            &["@exists(x) x^(2)+a^(2)+1=0"],
            &["@forall(x) sin (x+a)= sin x+ sin a"],
            &["@forall(x∈(0,∞)) @forall(y∈(0,∞)) @logbase(a) (x+y)= @logbase(a) x+ @logbase(a) y"],
            &["@forall(x) ax^(2)+bx+c=a(x+((b)/(2a)))^(2)+c+((b^(2))/(4a))"],
            &["@forall(n∈ℤ∩[2,∞)) x^(n)-1=(x-1) @sum(k,0,n) x^(k)"],
            &["@forall(a∈(0,∞)) @forall(b∈(0,∞)) ((a+b)/(2))> sqrt(ab)"],
            &["@forall(x) @forall(y) x-y=y-x"],
            &["@exists(x∈(0,∞)) @exists(y∈(0,∞)) x+y=-1"],
            &["@forall(n∈ℕ) @forall(x∈[0,∞)) (1+x)^(n)>=1+n^(2)x"],
            &["m=((a+b)/(2))", "@forall(a) @forall(b) m-a=b+m"],
            &["s=a+b", "p=ab", "@forall(a) @forall(b) a^(2)+b^(2)=s^(2)-p"],
            &["@forall(x) x^(2)>0"],
            &["@forall(n∈ℤ) 4∣n^(3)-n"],
            &["@exists(x) x^(2)=-2"],
            &["x>0⇒x+((1)/(x))>=3"],
            &["⦃a∣(a∈ℝ)∧(@forall(x∈[0,1)) a>=x)⦄=(1,∞)"],
        ],
    );
}

/// 不等式・∃ の文は、定数の値しだいなら、成り立つ値と成り立たない値の両方を言う
#[test]
fn statements_that_depend_on_the_constant() {
    for (row, good, bad) in [
        ("@forall(x) x^(2)+a>=0", "a = 0 なら成り立ち", "a = -1"),
        ("@exists(x) x^(2)=a", "a = 0", "a = -1 では成り立ちません"),
        ("@exists(x) ax=b", "なら成り立ち", "a = 0、b = 1 では成り立ちません"),
        ("@forall(n∈ℕ) x^(n)=x", "x = 0 なら成り立ち", "x = 2"),
    ] {
        let k = kind(&[row]);
        assert!(k.contains("の値によります") && k.contains(good) && k.contains(bad), "{row}: {k}");
    }
}

/// 決めた定数（スライダー）の値があれば、その値だけで答える。座標の残る不等式は、今までどおり図になる
#[test]
fn given_constants_and_pictures_stay() {
    let k = Sheet::new(&["@forall(x) x^(2)+a>=0"]).set("line", true).param("a", 1.0).read(0).map(|l| l.kind);
    assert!(k.as_ref().is_ok_and(|k| k.starts_with("成り立つ（真）") && !k.contains("によります")), "{k:?}");
    assert_eq!(kind(&["@forall(t,0,1) x^(2)+y^(2)>=t"]), "不等式の領域");
    // 大文字どうしの積は、行列かもしれないので答えない
    let k = kind(&["@forall(x) (AB)x=(BA)x"]);
    assert!(!k.contains("（真）") && !k.contains("（偽）"), "{k}");
}
