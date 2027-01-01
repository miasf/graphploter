//! データの平均・分散の公式（core/src/textbook/samples.rs）・∀ を省いた累乗と対数の公式（judge/unsaid.rs・judge/log_laws.rs）・
//! 同じ文字に条件を重ねた量化 ∀a>0, a≠1（judge/pierced.rs）。正しい行と、少しだけ違う行

#[path = "common/view.rs"]
mod view;

use view::Sheet;

fn kind(rows: &[&str]) -> String {
    // 打ち切りの時間は、組み立ての設定（最適化の無い版）で変わる
    graph_core::mesh::set_fixed_timing(true);
    let sheet = Sheet::new(rows).set("line", true);
    // 画面と同じく、上の行から順に読む（前の行で覚えたことが、次の行の答えを変えないように）
    for k in 0..rows.len() - 1 {
        let _ = sheet.read(k);
    }
    match sheet.read(rows.len() - 1) {
        Ok(l) => l.kind,
        Err(e) => format!("誤り: {e}"),
    }
}

fn check(want: &str, rows: &[&[&str]]) {
    let bad: Vec<String> = rows.iter().map(|r| (r, kind(r))).filter(|(_, k)| !k.contains(want)).map(|(r, k)| format!("{r:?}\n    {k}")).collect();
    assert!(bad.is_empty(), "{want} でない行が {} 個:\n{}", bad.len(), bad.join("\n"));
}

/// 値を決めていないデータの平均・分散・共分散
#[test]
fn data() {
    check(
        "成り立つ（真）",
        &[
            &["conj(x) =((1)/(n)) @sum(i,1,n) x_(i)", "@sum(i,1,n) (x_(i)- conj(x) )=0"],
            &["@sum(i,1,n) (x_(i)- conj(x) )=0"],
            &["((1)/(n)) @sum(i,1,n) (x_(i)- conj(x) )^(2)=((1)/(n)) @sum(i,1,n) x_(i)^(2)- conj(x) ^(2)"],
            &["((1)/(n)) @sum(i,1,n) (x_(i)- conj(x) )^(2)= conj(x^(2)) -( conj(x) )^(2)"],
            &["@sum(i,1,n) (x_(i)- conj(x) )(y_(i)- conj(y) )= @sum(i,1,n) x_(i)y_(i)-n conj(x) conj(y)"],
            &["@sum(i,1,n) (x_(i)-a)^(2)= @sum(i,1,n) (x_(i)- conj(x) )^(2)+n( conj(x) -a)^(2)"],
            &["s^(2)=((1)/(n)) @sum(i,1,n) (x_(i)- conj(x) )^(2)", "s^(2)= conj(x^(2)) -( conj(x) )^(2)"],
            &["s_(xy)=((1)/(n)) @sum(i,1,n) (x_(i)- conj(x) )(y_(i)- conj(y) )", "s_(xy)= conj(xy) - conj(x) conj(y)"],
            &["y_(i)=ax_(i)+b", "conj(y) =((1)/(n)) @sum(i,1,n) y_(i)", "conj(x) =((1)/(n)) @sum(i,1,n) x_(i)", "conj(y) =a conj(x) +b"],
            &["y_(i)=ax_(i)+b", "@sum(i,1,n) (y_(i)- conj(y) )^(2)=a^(2) @sum(i,1,n) (x_(i)- conj(x) )^(2)"],
            &["@sum(i,1,n) @sum(j,1,n) (x_(i)-x_(j))^(2)=2n @sum(i,1,n) (x_(i)- conj(x) )^(2)"],
            &["conj(x) =((x_1+x_2+…+x_(n))/(n))", "@sum(i,1,n) x_(i)=n conj(x)"],
            &["@sumset(i; ⊤) (x_(i)- conj(x) )=0"],
            &["conj(u) =((1)/(N)) @sum(k,1,N) u_(k)", "@sum(k,1,N) (u_(k)- conj(u) )^(2)= @sum(k,1,N) u_(k)^(2)-N conj(u) ^(2)"],
            &["conj(x) =((1)/(n)) @sum(i,1,n) x_(i)", "((1)/(n)) @sum(i,1,n) (x_(i)- conj(x) )^(3)=((1)/(n)) @sum(i,1,n) x_(i)^(3)-3 conj(x) *((1)/(n)) @sum(i,1,n) x_(i)^(2)+2 conj(x) ^(3)"],
            &["s_(x)^(2)=((1)/(n)) @sum(i,1,n) (x_(i)- conj(x) )^(2)", "s_(y)^(2)=((1)/(n)) @sum(i,1,n) (y_(i)- conj(y) )^(2)", "y_(i)=ax_(i)+b", "s_(y)^(2)=a^(2)s_(x)^(2)"],
            &["sigma ^(2)=((1)/(n)) @sum(i,1,n) (x_(i)- conj(x) )^(2)", "sigma ^(2)= conj(x^(2)) - conj(x) ^(2)"],
        ],
    );
    check(
        "成り立たない（偽）",
        &[
            &["conj(x) =((1)/(n)) @sum(i,1,n) x_(i)", "@sum(i,1,n) (x_(i)- conj(x) )=1"],
            &["((1)/(n)) @sum(i,1,n) (x_(i)- conj(x) )^(2)=((1)/(n)) @sum(i,1,n) x_(i)^(2)+ conj(x) ^(2)"],
            &["@sum(i,1,n) (x_(i)- conj(x) )(y_(i)- conj(y) )= @sum(i,1,n) x_(i)y_(i)- conj(x) conj(y)"],
            &["@sum(i,1,n) (x_(i)-a)^(2)= @sum(i,1,n) (x_(i)- conj(x) )^(2)+( conj(x) -a)^(2)"],
            &["s^(2)=((1)/(n-1)) @sum(i,1,n) (x_(i)- conj(x) )^(2)", "s^(2)= conj(x^(2)) -( conj(x) )^(2)"],
            &["y_(i)=ax_(i)+b", "conj(y) =((1)/(n)) @sum(i,1,n) y_(i)", "conj(x) =((1)/(n)) @sum(i,1,n) x_(i)", "conj(y) =a conj(x)"],
            &["y_(i)=ax_(i)+b", "@sum(i,1,n) (y_(i)- conj(y) )^(2)=a @sum(i,1,n) (x_(i)- conj(x) )^(2)"],
            &["@sum(i,1,n) @sum(j,1,n) (x_(i)-x_(j))^(2)=n @sum(i,1,n) (x_(i)- conj(x) )^(2)"],
            &["conj(u) =((1)/(N)) @sum(k,1,N) u_(k)", "@sum(k,1,N) (u_(k)- conj(u) )^(2)= @sum(k,1,N) u_(k)^(2)- conj(u) ^(2)"],
            &["conj(x) =((1)/(n-1)) @sum(i,1,n) x_(i)"],
            &["s_(x)^(2)=((1)/(n)) @sum(i,1,n) (x_(i)- conj(x) )^(2)", "s_(y)^(2)=((1)/(n)) @sum(i,1,n) (y_(i)- conj(y) )^(2)", "y_(i)=ax_(i)+b", "s_(y)^(2)=a^(2)s_(x)^(2)+b"],
        ],
    );
}

/// 累乗・根号・対数の公式の文字は正の数・自然数
#[test]
fn powers_and_logarithms() {
    check(
        "成り立つ（真）",
        &[
            &["@logbase(a) MN= @logbase(a) M+ @logbase(a) N"],
            &["@logbase(a) ((M)/(N))= @logbase(a) M- @logbase(a) N"],
            &["@logbase(a) M^(k)=k @logbase(a) M"],
            &["a^(@logbase(b) c)=c^(@logbase(b) a)"],
            &["a^(@logbase(a) b)=b"],
            &["@logbase(a^(2)) b=((1)/(2)) @logbase(a) b"],
            &["(ab)^(n)=a^(n)b^(n)"],
            &["a^(((m)/(n)))= surd(a^(m),n)"],
            &["surd(ab,n)= surd(a,n) surd(b,n)"],
            &["(a^(m))^(n)=a^(mn)"],
            &["ln (ab)= ln a+ ln b"],
            &["sqrt((a+b)+2 sqrt(ab))= sqrt(a)+ sqrt(b)"],
        ],
    );
    check(
        "成り立たない（偽）",
        &[
            &["@logbase(a) MN= @logbase(a) M @logbase(a) N"],
            &["@logbase(a) ((M)/(N))= @logbase(a) M+ @logbase(a) N"],
            &["@logbase(a) M^(k)=( @logbase(a) M)^(k)"],
            &["@logbase(a^(2)) b=2 @logbase(a) b"],
            &["(a+b)^(n)=a^(n)+b^(n)"],
            &["a^(((m)/(n)))= surd(a^(n),m)"],
            &["(a^(m))^(n)=a^(m+n)"],
            &["ln (a+b)= ln a+ ln b"],
            &["sqrt(a+b)= sqrt(a)+ sqrt(b)"],
        ],
    );
}

/// 要素の数 n(A) と、命題の上線
#[test]
fn sizes_and_negations() {
    check(
        "成り立つ（真）",
        &[
            &["{count} (A∪B)={count} (A)+ {count} (B)- {count} (A∩B)"],
            &["¬(p∧q)⇔¬p∨¬q"],
        ],
    );
    check(
        "成り立たない（偽）",
        &[
            &["{count} (A∪B)={count} (A)+ {count} (B)"],
            &["¬(p∧q)⇔¬p∧¬q"],
        ],
    );
}

/// 上の行の等式を条件にした等式（textbook/given_equations.rs）
#[test]
fn equations_above() {
    check(
        "成り立つ（真）",
        &[
            &["{alpha} + {beta} =3", "{alpha} {beta} =2", "{alpha} ^(2)+ {beta} ^(2)=5"],
            &["{alpha} + {beta} =3", "{alpha} {beta} =1", "{alpha} ^(3)+ {beta} ^(3)=18"],
            &["a+((1)/(a))=3", "a^(3)+((1)/(a^(3)))=18"],
            &["a+b+c=6", "ab+bc+ca=11", "abc=6", "a^(2)+b^(2)+c^(2)=14"],
            &["a+b+c=0", "((b+c)/(a))+((c+a)/(b))+((a+b)/(c))=-3"],
            &["{alpha} + {beta} =-((b)/(a))", "{alpha} {beta} =((c)/(a))", "{alpha} ^(2)+ {beta} ^(2)=((b^(2)-2ac)/(a^(2)))"],
            &["a+b=1", "a-b=3", "ab=-2"],
            &["p+q=1", "p^(2)+q^(2)=1-2pq"],
            &["((a)/(b))=((c)/(d))", "ad=bc"],
            &["((a)/(b))=((c)/(d))", "((a+b)/(b))=((c+d)/(d))"],
            &["((a)/(b))=((c)/(d))⇒((a+b)/(b))=((c+d)/(d))"],
            &["((a)/(b))=((c)/(d))⇒((a+c)/(b+d))=((a)/(b))"],
            &["((a)/(b))=((c)/(d))⇒((a-b)/(a+b))=((c-d)/(c+d))"],
            &["{omega} ^(3)=1", "{omega} ≠1", "{omega} ^(2)+ {omega} +1=0"],
            &["{omega} ^(2)+ {omega} +1=0", "{omega} ^(3)=1"],
            &["{omega} ^(2)+ {omega} +1=0", "{omega} ^(10)+ {omega} ^(5)+1=0"],
        ],
    );
    check(
        "成り立たない（偽）",
        &[
            &["{alpha} + {beta} =3", "{alpha} {beta} =2", "{alpha} ^(2)+ {beta} ^(2)=6"],
            &["a+((1)/(a))=3", "a^(3)+((1)/(a^(3)))=27"],
            &["a+b+c=0", "((b+c)/(a))+((c+a)/(b))+((a+b)/(c))=3"],
            &["a+b=1", "a+b=2"],
            &["((a)/(b))=((c)/(d))⇒((a+c)/(b+d))=((b)/(a))"],
            &["((a)/(b))=((c)/(d))⇒((a-b)/(a+b))=((c+d)/(c-d))"],
            &["{omega} ^(3)=1", "{omega} ≠1", "{omega} ^(2)- {omega} +1=0"],
            &["{omega} ^(2)+ {omega} +1=0", "{omega} ^(10)+ {omega} ^(5)+1=3"],
        ],
    );
}

/// 上の行を条件にした、ベクトル・行列・合同式・整除・大小の主張（textbook/above.rs）
#[test]
fn claims_under_rows_above() {
    check(
        "成り立つ（真）",
        &[
            &["{vec_a} * {vec_b} =0", "abs( {vec_a} + {vec_b} )^(2)= abs( {vec_a} )^(2)+ abs( {vec_b} )^(2)"],
            &["{vec_a} ⟂ {vec_b}", "abs( {vec_a} + {vec_b} )= abs( {vec_a} - {vec_b} )"],
            &["@norm({vec_u}) =1", "@norm({vec_v}) =1", "( {vec_u} + {vec_v} )*( {vec_u} - {vec_v} )=0"],
            &["{vec_a} ⟂ {vec_b}", "{vec_a} ⟂ {vec_c}", "{vec_a} *( {vec_b} + {vec_c} )=0"],
            &["{vec_a} ⟂ {vec_b}", "{vec_a} ⟂ {vec_c}", "{vec_a} ⟂(2 {vec_b} -3 {vec_c} )"],
            &["{vec_a} ⟂ {vec_b}", "abs( {vec_a} × {vec_b} )= abs( {vec_a} ) abs( {vec_b} )"],
            &["{vec_a} × {vec_b} =0", "abs( {vec_a} * {vec_b} )= abs( {vec_a} ) abs( {vec_b} )"],
            &["AB=BA", "(A+B)^(2)=A^(2)+2AB+B^(2)"],
            &["AB=BA", "(A+B)(A-B)=A^(2)-B^(2)"],
            &["A^( 2)=A", "(I-A)^(2)=I-A"],
            &["A^( 2)=O", "(I-A)(I+A)=I"],
            &["A^(T)=A", "B^(T)=B", "(A+B)^(T)=A+B"],
            &["A^(T)=A", "B^(T)=B", "AB=BA", "(AB)^(T)=AB"],
            &["mod((a)-(1),3)=0", "mod((a^(2))-(1),3)=0"],
            &["mod((a)-(2),3)=0", "mod((a^(2))-(1),3)=0"],
            &["mod((a)-(b),n)=0", "mod((a^(2))-(b^(2)),n)=0"],
            &["mod((a)-(b),n)=0", "mod((c)-(d),n)=0", "mod((ac)-(bd),n)=0"],
            &["gcd (a,b)=1", "a∣bc", "a∣c"],
            &["a∣b", "b∣c", "a∣c"],
            &["a>b", "a+c>b+c"],
            &["a>b", "c>0", "ac>bc"],
            &["a+b=1", "ab<=((1)/(4))"],
            &["a+b=1", "a^(2)+b^(2)>=((1)/(2))"],
            &["a>0", "b>0", "ab=4", "a+b>=4"],
            &["a>0", "b>0", "a+b=1", "((1)/(a))+((1)/(b))>=4"],
            &["a>b", "b>c", "a>c"],
            &["a^(2)+b^(2)=1", "abs(a+b)<= sqrt(2)"],
            &["a^(2)+b^(2)=1", "c^(2)+d^(2)=1", "abs(ac+bd)<=1"],
        ],
    );
    check(
        "成り立たない（偽）",
        &[
            &["{vec_a} * {vec_b} =0", "abs( {vec_a} + {vec_b} )= abs( {vec_a} )+ abs( {vec_b} )"],
            &["{vec_a} ⟂ {vec_b}", "abs( {vec_a} + {vec_b} )= abs( {vec_a} )"],
            &["AB=BA", "(A-B)^(2)=A^(2)+B^(2)"],
            &["A^( 2)=A", "(I-A)^(2)=I+A"],
            &["A^(T)=A", "B^(T)=B", "(AB)^(T)=AB"],
            &["mod((a)-(b),n)=0", "mod((c)-(d),n)=0", "mod((ac)-(b+d),n)=0"],
            &["a∣bc", "a∣c"],
            &["a>b", "ac>bc"],
            &["a+b=1", "ab<=((1)/(5))"],
            &["a>0", "b>0", "ab=4", "a+b>=5"],
            &["a>b", "c>b", "a>c"],
        ],
    );
}

/// 同じ文字に重ねた条件は、範囲を狭める
#[test]
fn narrowed_ranges() {
    check(
        "成り立つ（真）",
        &[
            &["@forall(a∈(0,∞)∖⦃1⦄) @forall(b∈(0,∞)) a^(@logbase(a) b)=b"],
            &["@forall(a∈(0,∞)∖⦃1⦄) @forall(b∈(0,∞)) a^(@logbase(a) b)=b"],
            &["@forall(a∈(0,∞)∖⦃1⦄) @logbase(a) a=1"],
            &["@forall(x∈ℝ∖⦃0⦄∖⦃1⦄) ((1)/(x(x-1)))=((1)/(x-1))-((1)/(x))"],
            &["@forall(n∈ℤ∖⦃0⦄) n^(2)>=1"],
            &["@forall(x∈(0,1)) x^(2)<x"],
            &["@exists(x∈(0,∞)∖⦃1⦄) x^(2)=4"],
            &["@forall(x∈(0,∞)∖⦃1⦄) @logbase(x) 2* @logbase(2) x=1"],
        ],
    );
    check(
        "成り立たない（偽）",
        &[
            &["@forall(a∈(0,1)∪(1,∞)) @forall(b∈(0,∞)) a^(@logbase(a) b)=2b"],
            &["@forall(a∈(0,∞)∖⦃1⦄) @forall(b∈(0,∞)) @forall(c∈(0,∞)) @logbase(a) (b+c)= @logbase(a) b+ @logbase(a) c"],
            &["@forall(x∈ℝ∖⦃0⦄∖⦃1⦄) ((1)/(x(x-1)))=((1)/(x-1))+((1)/(x))"],
            &["@forall(n∈ℤ∖⦃0⦄) n^(2)>=2"],
            &["@forall(x∈(0,2)) x^(2)<x"],
            &["@exists(x∈(0,∞)∖⦃1⦄) x^(2)=x"],
            &["@forall(a∈(0,∞)) @logbase(a) a=1"],
        ],
    );
}

/// ∀ を省いた整数論の関数の公式と、条件の行・括弧の中の量化
#[test]
fn whole_numbers_and_conditions() {
    check(
        "成り立つ（真）",
        &[
            &["gcd (m,n)=1⇒ phi (mn)= phi (m) phi (n)"],
            &["gcd (m,n)=1⇒ sigma (mn)= sigma (m) sigma (n)"],
            &["gcd (m,n)=1⇒ tau (mn)= tau (m) tau (n)"],
            &["gcd (m,n)=1⇒ mu (mn)= mu (m) mu (n)"],
            &["gcd (a,n)=1⇒mod((a^(phi (n)))-(1),n)=0"],
            &["@forall(m∈ℕ) @forall(n∈ℕ) gcd (m,n)=1⇒ phi (mn)= phi (m) phi (n)"],
            &["phi (12)=4"],
            &["{omega} ^(2)+ {omega} +1=0", "{omega} ^(3)=1"],
            &["{omega} ^(2)+ {omega} +1=0", "{omega} ^(4)+ {omega} ^(2)+1=0"],
            &["X⟂Y", "P(A)=0.3", "E[XY]=E[X]E[Y]"],
            &["S=⦃x∣x∈([0,2))⦄", "( @forall(x∈S) x<=2)∧( @forall({varepsilon}∈(0,∞)) @exists(x∈S) x>2- {varepsilon} )"],
            &["@forall(a∈(0,∞)∖⦃1⦄) @forall(b∈(0,∞)) a^(@logbase(a) b)=b"],
            &["((a)/(b))=((c)/(d))⇒((a+c)/(b+d))=((a)/(b))"],
        ],
    );
    check(
        "成り立たない（偽）",
        &[
            &["gcd (m,n)=1⇒ phi (mn)= phi (m)+ phi (n)"],
            &["@forall(m∈ℕ) @forall(n∈ℕ) phi (mn)= phi (m) phi (n)"],
            &["phi (12)=5"],
            &["{omega} ^(2)+ {omega} +1=0", "{omega} ^(3)=-1"],
            &["S=⦃x∣x∈([0,2))⦄", "( @forall(x∈S) x<=3)∧( @forall({varepsilon}∈(0,∞)) @exists(x∈S) x>3- {varepsilon} )"],
            &["((a)/(b))=((c)/(d))⇒((a+c)/(b+d))=((2a)/(b))"],
        ],
    );
}

/// 中身を決めていない有限集合の、直積・冪集合・写像の全体の要素の数（textbook/set_sizes.rs）
#[test]
fn sizes_of_products_and_power_sets() {
    check(
        "成り立つ（真）",
        &[
            &["abs( {cal_P} (A))=2^(abs(A))"],
            &["{count} {cal_P} (A)=2^({count} (A))"],
            &["abs( {cal_P} (A))> abs(A)"],
            &["abs(A×B)= abs(A) abs(B)"],
            &["abs(A×B)= abs(B×A)"],
            &["{count} (A×B)= {count} (A) * {count} (B)"],
            &["{count} (A×B)= {count} (A) {count} (B)"],
            &["abs(A×B×C)= abs(A) abs(B) abs(C)"],
            &["abs(A×A)= abs(A)^(2)"],
            &["abs(B^(A))= abs(B)^(abs(A))"],
            &["abs(2^(A))=2^(abs(A))"],
            &["abs(Y^(X))= abs(Y)^(abs(X))"],
            &["abs( {cal_P} (A×B))=2^(abs(A) abs(B))"],
            &["abs( {cal_P} ( {cal_P} (A)))=2^(2^(abs(A)))"],
            &["abs(A^(B)×A^(C))= abs(A)^(abs(B)+ abs(C))"],
            &["abs(A×B)>=0"],
            &["A=(⦃1,2,3⦄)", "abs( {cal_P} (A))=8"],
            &["A=(⦃1,2⦄)", "B=(⦃3,4,5⦄)", "abs(A×B)= abs(A) abs(B)"],
            &["abs(ab)= abs(a) abs(b)"],
            &["abs(a^(2))= abs(a)^(2)"],
            &["abs(B^( 4))=((pi ^(2))/(2))"],
        ],
    );
    check(
        "成り立たない（偽）",
        &[
            &["abs( {cal_P} (A))= abs(A)^(2)"],
            &["abs( {cal_P} (A))=2 abs(A)"],
            &["abs( {cal_P} (A))> abs(A)+1"],
            &["abs(A×B)= abs(A)+ abs(B)"],
            &["{count} (A×B)= {count} (A)+ {count} (B)"],
            &["abs(A×A)=2 abs(A)"],
            &["abs(B^(A))= abs(A)^(abs(B))"],
            &["abs( {cal_P} (A×B))=2^(abs(A)+ abs(B))"],
            &["A=(⦃1,2,3⦄)", "abs( {cal_P} (A))=9"],
            &["A=(⦃1,2⦄)", "B=(⦃3,4,5⦄)", "abs(A×B)=5"],
            &["abs(ab)= abs(a)+ abs(b)"],
        ],
    );
}

/// 公約数の公式（judge/divisors.rs）と、∀ を省いた最大・最小・床の等式
#[test]
fn common_divisors_and_piecewise_laws() {
    check(
        "成り立つ（真）",
        &[
            &["gcd (a,b)= gcd (b,a%%b)"],
            &["gcd (a,b)= gcd (a-b,b)"],
            &["gcd (a,b)= gcd (a+b,b)"],
            &["gcd (a,b)= gcd (a+3b,b)"],
            &["gcd (ka,kb)=k gcd (a,b)"],
            &["gcd (a,ab)=a"],
            &["@forall(n∈ℕ) gcd (2n+1,n)=1"],
            &["@forall(n∈ℕ) gcd (n,n+1)=1"],
            &["gcd (a,b)=1⇒ gcd (a^(2),b^(2))=1"],
            &["a=qb+r⇒ gcd (a,b)= gcd (b,r)"],
            &["@forall(a∈ℕ) @forall(b∈ℕ) @forall(c∈ℕ) gcd (a,b)=1∧a∣bc⇒a∣c"],
            &["gcd (a,b)=1, a∣bc⇒a∣c"],
            &["gcd (a,b)=1, a∣c, b∣c⇒ab∣c"],
            &["mod((a)-(b),n)=0⇒ gcd (a,n)= gcd (b,n)"],
            &["d∣a, d∣b⇒d∣ gcd (a,b)"],
            &["gcd (a,bc)=1⇒ gcd (a,b)=1"],
            &["gcd (a,b)=1, gcd (a,c)=1⇒ gcd (a,bc)=1"],
            &["max (a,b)=((a+b+ abs(a-b))/(2))"],
            &["min (a,b)=((a+b- abs(a-b))/(2))"],
            &["max (a,b)+ min (a,b)=a+b"],
            &["max (a,b)- min (a,b)= abs(a-b)"],
            &["max (a,b) min (a,b)=ab"],
            &["max (a, max (b,c))= max ( max (a,b),c)"],
            &["max (a+c,b+c)= max (a,b)+c"],
            &["floor(-a)=- ceil(a)"],
            &["floor(x+n)= floor(x)+n"],
            &["floor(a+n)= floor(a)+n"],
            &["n=2 floor(((n)/(2)))+(n%%2)"],
        ],
    );
    check(
        "成り立たない（偽）",
        &[
            &["gcd (a,b)= gcd (a,a%%b)"],
            &["gcd (a,b)= gcd (a+1,b)"],
            &["gcd (a,b)= gcd (a+b,a-b)"],
            &["@forall(a∈ℕ) @forall(b∈ℕ) @forall(k∈ℕ) gcd (ka,kb)= gcd (a,b)"],
            &["gcd (ka,b)=k gcd (a,b)"],
            &["@forall(a∈ℕ) @forall(b∈ℕ) gcd (a,ab)=b"],
            &["d∣a⇒d∣ gcd (a,b)"],
            &["@forall(n∈ℕ) gcd (n,n+2)=1"],
            &["gcd (a,b)=2⇒ gcd (a^(2),b^(2))=2"],
            &["a=qb+r⇒ gcd (a,b)= gcd (a,r)"],
            &["@forall(a∈ℕ) @forall(b∈ℕ) @forall(c∈ℕ) a∣bc⇒a∣c"],
            &["a∣c, b∣c⇒ab∣c"],
            &["a∣b^(2)⇒a∣b"],
            &["gcd (a,b)=1⇒ gcd (a,bc)=1"],
            &["max (a,b)=((a+b- abs(a-b))/(2))"],
            &["max (a,b)- min (a,b)=a-b"],
            &["max (ca,cb)=c max (a,b)"],
            &["floor(a+b)= floor(a)+ floor(b)"],
        ],
    );
}

/// 角の和・三角関数の値を条件にした等式（textbook/angle_equations.rs）
#[test]
fn triangles_and_values_of_sines() {
    check(
        "成り立つ（真）",
        &[
            &["A+B+C= pi", "sin (A+B)= sin C"],
            &["A+B+C= pi", "cos (A+B)=- cos C"],
            &["A+B+C= pi", "tan A+ tan B+ tan C= tan A tan B tan C"],
            &["A+B+C= pi", "sin ((A+B)/(2))= cos ((C)/(2))"],
            &["A+B+C= pi", "sin A+ sin B+ sin C=4 cos ((A)/(2)) cos ((B)/(2)) cos ((C)/(2))"],
            &["A+B+C= pi", "sin 2A+ sin 2B+ sin 2C=4 sin A sin B sin C"],
            &["A+B+C= pi", "cos ^(2)A+ cos ^(2)B+ cos ^(2)C+2 cos A cos B cos C=1"],
            &["A+B+C= pi ⇒ sin (A+B)= sin C"],
            &["@forall(A∈(0,pi)) @forall(B∈(0,pi)) @forall(C∈(0,pi)) A+B+C= pi ⇒ sin (A+B)= sin C"],
            &["{alpha} + {beta} =((pi)/(2))", "sin {alpha} = cos {beta}"],
            &["{alpha} + {beta} =((pi)/(2))", "sin ^(2) {alpha} + sin ^(2) {beta} =1"],
            &["{alpha} + {beta} =((pi)/(4))", "(1+ tan {alpha} )(1+ tan {beta} )=2"],
            &["sin theta + cos theta =((1)/(2))", "sin theta cos theta =-((3)/(8))"],
            &["sin theta + cos theta =((1)/(2))", "sin ^(3) theta + cos ^(3) theta =((11)/(16))"],
            &["sin theta =((3)/(5))", "cos ^(2) theta =((16)/(25))"],
            &["sin theta =((3)/(5))", "cos 2 theta =((7)/(25))"],
            &["tan theta =2", "((1)/(cos ^(2) theta))=5"],
            &["tan theta =2", "cos 2 theta =-((3)/(5))"],
            &["tan ((theta)/(2))=t", "sin theta =((2t)/(1+t^(2)))"],
            &["tan ((theta)/(2))=t", "cos theta =((1-t^(2))/(1+t^(2)))"],
            &["A+B+C= pi", "((a)/(sin A))=((b)/(sin B))", "((b)/(sin B))=((c)/(sin C))", "c^(2)=a^(2)+b^(2)-2ab cos C"],
            &["A+B+C= pi", "((a)/(sin A))=((b)/(sin B))=((c)/(sin C))", "a=b cos C+c cos B"],
            &["a=2R sin A", "b=2R sin B", "c=2R sin C", "A+B+C= pi", "c^(2)=a^(2)+b^(2)-2ab cos C"],
            &["sin ^(2) theta + cos ^(2) theta =1"],
            &["A+B+C= pi", "((a)/(sin A))=2R", "((b)/(sin B))=2R", "((c)/(sin C))=2R", "a^(2)=b^(2)+c^(2)-2bc cos A"],
            &["{omega} ≠1", "{omega} ^(3)=1", "{omega} ^(2)+ {omega} +1=0"],
            &["A+B+C= pi", "((a)/(sin A))=((b)/(sin B))=((c)/(sin C))", "c^(2)=a^(2)+b^(2)-2ab cos C", "tan A+ tan B+ tan C= tan A tan B tan C", "cos (A+B)=- cos C"],
            &["A+B+C= pi", "((a)/(sin A))=((b)/(sin B))=((c)/(sin C))", "cos A=((b^(2)+c^(2)-a^(2))/(2bc))"],
        ],
    );
    check(
        "成り立たない（偽）",
        &[
            &["A+B+C= pi", "sin (A+B)= cos C"],
            &["A+B+C= pi", "cos (A+B)= cos C"],
            &["A+B+C= pi", "tan A+ tan B+ tan C=- tan A tan B tan C"],
            &["A+B+C= pi", "sin ((A+B)/(2))= sin ((C)/(2))"],
            &["A+B+C= pi", "sin A+ sin B+ sin C=4 sin ((A)/(2)) sin ((B)/(2)) sin ((C)/(2))"],
            &["A+B+C= pi", "cos ^(2)A+ cos ^(2)B+ cos ^(2)C=1+2 cos A cos B cos C"],
            &["A+B+C= pi ⇒ sin (A+B)= cos C"],
            &["{alpha} + {beta} =((pi)/(2))", "sin {alpha} = sin {beta}"],
            &["{alpha} + {beta} =((pi)/(4))", "(1+ tan {alpha} )(1+ tan {beta} )=3"],
            &["sin theta + cos theta =((1)/(2))", "sin theta cos theta =((3)/(8))"],
            &["sin theta =((3)/(5))", "cos ^(2) theta =((9)/(25))"],
            &["tan theta =2", "((1)/(cos ^(2) theta))=3"],
            &["A+B+C= pi", "((a)/(sin A))=((b)/(sin B))", "((b)/(sin B))=((c)/(sin C))", "c^(2)=a^(2)+b^(2)+2ab cos C"],
            &["sin ( pi + theta )= sin theta"],
            &["A+B+C= pi", "((a)/(sin A))=((b)/(sin B))=((c)/(sin C))", "a=b cos C-c cos B"],
            &["A+B+C= pi", "((a)/(sin A))=((b)/(sin B))=((c)/(sin C))", "c^(2)=a^(2)+b^(2)-2ab cos C", "tan A+ tan B+ tan C= tan A tan B tan C", "sin (A+B)= cos C"],
        ],
    );
}

/// 名前を決める行と、真偽を言わない行
#[test]
fn rows_that_define() {
    assert!(kind(&["conj(x) =((1)/(n)) @sum(i,1,n) x_(i)"]).starts_with("x̄ の定義"));
    assert!(kind(&["s^(2)=((1)/(n)) @sum(i,1,n) (x_(i)- conj(x) )^(2)"]).starts_with("s² の定義"));
    // 項を式で決めた数列の平均も、平均の定義（前は「偽（反例 n = 1、x = 0.8）」）
    assert!(kind(&["x_(n)=1/n", "conj(x) =((1)/(n)) @sum(i,1,n) x_(i)"]).starts_with("x̄ の定義"));
    assert!(kind(&["x=[1,2,3]", "conj(x) =((1)/(3)) @sum(i,1,3) x_(i)"]).starts_with("成り立つ（真）"));
    for row in ["conj(x) =3", "conj(z) =x-iy"] {
        assert_eq!(kind(&[row]), "陰関数", "{row}");
    }
}
