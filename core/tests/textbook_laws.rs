//! 教科書の法則の行の真偽: ∀ の付いたルジャンドルの記号（補充則・相互法則）・単数群の同型・範囲を略した ∃b の剰余類・ヤコビの楕円関数・
//! 第 1 種スターリング数・∀n の中の 1+2+⋯+n・1 行で決めた写像の単射と全射。正しい行と、少しだけ違う行。
//! 前は $\forall p\in\{3,5,7\}\ \left(\frac{-1}p\right)=(-1)^{\frac{p-1}2}$ を分数の等式と読んで「偽」としていた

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

#[test]
fn laws_that_hold() {
    check(
        "成り立つ（真）",
        &[
            &["@forall(p∈⦃3,5,7,11,13⦄) (((-1)/(p)))=(-1)^(((p-1)/(2)))"],
            &["@forall(p∈⦃3,5,7,11,13⦄) (((2)/(p)))=(-1)^(((p^(2)-1)/(8)))"],
            &["@forall(p∈⦃3,5,7,11⦄) @forall(q∈⦃3,5,7,11⦄) p≠q⇒(((p)/(q)))(((q)/(p)))=(-1)^((((p-1)(q-1))/(4)))"],
            &["@forall(a∈⦃1,2,3,4,5,6⦄) @forall(b∈⦃1,2,3,4,5,6⦄) (((ab)/(7)))=(((a)/(7)))(((b)/(7)))"],
            &["@forall(a∈⦃1,2,3,4,5,6⦄) mod(( legendreSymbol (a,7))-(a^(3)),7)=0"],
            &["@forall(a∈⦃1,2,3,4,5,6⦄) (((a^(2))/(7)))=1"],
            &["(((3)/(11)))(((11)/(3)))=1"],
            &["@forall(a∈⦃2,3⦄) @forall(b∈⦃2,3⦄) (((a)/(b)))(((b)/(a)))=1"],
            &["@forall(p∈⦃3,5⦄) (((p+1)/(p)))=1+((1)/(p))"],
            &["@forall(a∈⦃1,2,3⦄) (((a)/(7)))=((a)/(7))"],
            &["{vec_F}_7^(×)≅ℤ/6ℤ"],
            &["{vec_F}_8^(×)≅ℤ/7ℤ"],
            &["{vec_F}_9^(×)≅ℤ/8ℤ"],
            &["ℤ @gauss(i) ^(×)≅ℤ/4ℤ"],
            &["(ℤ @gauss(i) /(3))^(×)≅ℤ/8ℤ"],
            &["(ℤ @gauss(i) /(5))^(×)≅ℤ/4ℤ×ℤ/4ℤ"],
            &["(ℤ/8ℤ)^(×)≅ℤ/2ℤ×ℤ/2ℤ"],
            &["⦃a∣(a∈{vec_F}_7^(×))∧(@exists(b) b^(2)=a)⦄=⦃1,2,4⦄"],
            &["⦃a∣(a∈(ℤ/7ℤ)^(×))∧(@exists(b) b^(2)=a)⦄=⦃1,2,4⦄"],
            &["⦃a∣(a∈{vec_F}_7)∧(@exists(b) b^(2)=a)⦄=⦃0,1,2,4⦄"],
            &["@forall(a∈{vec_F}_7) a≠0⇒ @exists(b) ab=1"],
            &["jacobiSN (0,((1)/(2)))=0"],
            &["jacobiDN (0,((1)/(2)))=1"],
            &["@forall(u) jacobiSN ^(2)(u,((1)/(2)))+ jacobiCN ^(2)(u,((1)/(2)))=1"],
            &["@forall(u) jacobiDN ^(2)(u,((1)/(2)))+((1)/(2)) jacobiSN ^(2)(u,((1)/(2)))=1"],
            &["@forall(u) jacobiSN (-u,((1)/(2)))=- jacobiSN (u,((1)/(2)))"],
            &["@forall(u) jacobiSN (u,0)= sin u"],
            &["@forall(u) jacobiSN (u,1)= tanh u"],
            &["@forall(x) @diff(x) jacobiSN (x,((1)/(2)))= jacobiCN (x,((1)/(2))) jacobiDN (x,((1)/(2)))"],
            &["@diff(x) jacobiSN (x,((1)/(2)))= jacobiCN (x,((1)/(2))) jacobiDN (x,((1)/(2)))"],
            &["y= jacobiSN (x,((1)/(2)))", "y'^(2)=(1-y^(2))(1-((1)/(2))y^(2))"],
            &["stirlingFirst (4,2)=11"],
            &["stirlingFirst (5,3)=35"],
            &["@sum(k,0,4) stirlingFirst (4,k)=4!"],
            &["@forall(n∈ℕ) @sum(k,0,n) stirlingFirst (n,k)=n!"],
            &["@forall(x) x(x+1)(x+2)(x+3)= @sum(k,0,4) stirlingFirst (4,k)x^(k)"],
            &["@forall(x) x(x-1)(x-2)= @sum(k,0,3) (-1)^(3-k) stirlingFirst (3,k)x^(k)"],
            &["2 jacobiSN ^(2)(1,((1)/(2)))>=0"],
            &["2 jacobiSN (1,((1)/(2)))>=0"],
            &["@forall(n∈ℕ) @forall(k∈ℕ) stirlingFirst (n+1,k)=n stirlingFirst (n,k)+ stirlingFirst (n,k-1)"],
            &["@forall(n∈ℕ) @forall(k∈ℕ) stirling (n+1,k)=k stirling (n,k)+ stirling (n,k-1)"],
            &["@sum(k,0,n) stirlingFirst (n,k)=n!"],
            &["@forall(a∈{vec_F}_7) a≠0⇒ @exists(b∈{vec_F}_7) ab=1"],
            &["⦃a∣(a∈{vec_F}_7^(×))∧(@exists(b∈{vec_F}_7) b^(2)=a)⦄=⦃1,2,4⦄"],
            &["⦃a∣(a∈{vec_F}_7^(×))∧(a^(3)=1)⦄=⦃1,2,4⦄"],
            &["@sum(k,1,n) stirlingFirst (n,k)=n!"],
            &["@forall(n∈ℕ) @sum(k,1,n) stirlingFirst (n,k)=n!"],
            &["J_0^(2)(1)=(J_0(1))^(2)"],
            &["Y_1^(0)(0.3,0.2)=((1)/(2)) sqrt(((3)/(pi))) cos 0.3"],
            &["@forall(n∈ℕ) 1^(3)+2^(3)+…+n^(3)=(((n(n+1))/(2)))^(2)"],
            &["@forall(n∈ℕ) 1^(3)+2^(3)+…+n^(3)=(((n(n+1))/(2)))^(2)"],
            &["1^(3)+2^(3)+…+n^(3)=(((n(n+1))/(2)))^(2)"],
            &["@forall(n∈ℕ) 1+2+…+n=((n(n+1))/(2))"],
            &["@forall(n∈ℕ) 1+3+…+(2n-1)=n^(2)"],
            &["@forall(n∈ℕ) 1^(2)+2^(2)+…+n^(2)=((n(n+1)(2n+1))/(6))"],
            &["@forall(n∈ℕ) 1*2+2*3+…+n(n+1)=((n(n+1)(n+2))/(3))"],
            &["@forall(n∈ℕ) 1^(3)+2^(3)+…+n^(3)=(1+2+…+n)^(2)"],
            &["@arrow f=⦃(x,y)∣((x,y)∈ℝ×ℝ)∧(y=x^(3))⦄", "f は全単射"],
            &["@arrow f=⦃(x,y)∣((x,y)∈ℝ×ℝ)∧(y=x^(3))⦄", "f は全単射"],
            &["@mapdecl(f;1;1)", "f(x)=x^(3)", "f は全単射"],
            &["@arrow f=⦃(x,y)∣((x,y)∈ℝ×ℝ)∧(y=x^(3))⦄", "f(2)=8"],
            &["@arrow f=⦃(x,y)∣((x,y)∈ℝ×ℝ)∧(y=x^(3))⦄", "@forall(x) @forall(y) f(x)=f(y)⇒x=y"],
            &["@arrow f=⦃(x,y)∣((x,y)∈ℝ×ℝ)∧(y=x^(3))⦄", "@forall(y) @exists(x) f(x)=y"],
            &["@arrow f=⦃(x,y)∣((x,y)∈[0,1]×ℝ)∧(y=x^(2))⦄", "f は単射"],
            &["f(x)=x^(3)", "f(2)=8"],
            &["@forall(n∈ℕ) 1+2+4+…+2^(n)=2^(n+1)-1"],
            &["@forall(r∈(0,1)) @forall(n∈ℕ) 1+r+r^(2)+…+r^(n)=((1-r^(n+1))/(1-r))"],
            &["@forall(n∈ℕ) 1*2*3…n=n!"],
            &["@exists(n∈ℕ) 1+2+…+n=5050"],
            &["⦃1,2,3,4,5,6,7,8,9,10⦄=⦃n∣(n∈ℕ)∧(n<=10)⦄"],
            &["@forall(n∈ℕ) ((1)/(1*2))+((1)/(2*3))+…+((1)/(n(n+1)))=((n)/(n+1))"],
            &["@forall(n∈ℕ) 1+((1)/(2))+…+((1)/(n))>= ln (n+1)"],
            &["@arrow f=⦃(n,y)∣((n,y)∈ℕ×ℕ)∧(y=2n)⦄", "f は単射"],
            &["@arrow f=⦃(x,y)∣((x,y)∈ℝ×[0,∞))∧(y=x^(2))⦄", "f は全射"],
            &["@arrow f=⦃(x,y)∣((x,y)∈ℝ×ℝ)∧(y=x^(2))⦄", "f は偶関数"],
        ],
    );
}

#[test]
fn laws_that_fail() {
    check(
        "成り立たない（偽）",
        &[
            &["@forall(p∈⦃3,5,7,11,13⦄) (((-1)/(p)))=1"],
            &["@forall(p∈⦃3,5,7,11,13⦄) (((2)/(p)))=(-1)^(((p-1)/(2)))"],
            &["@forall(p∈⦃3,5,7,11⦄) @forall(q∈⦃3,5,7,11⦄) p≠q⇒(((p)/(q)))=(((q)/(p)))"],
            &["@forall(a∈⦃1,2,3,4,5,6⦄) @forall(b∈⦃1,2,3,4,5,6⦄) (((ab)/(7)))=-(((a)/(7)))(((b)/(7)))"],
            &["@forall(p∈{vec_P}) p>2⇒(((-1)/(p)))=1"],
            &["{vec_F}_7^(×)≅S_3"],
            &["{vec_F}_9^(×)≅ℤ/2ℤ×ℤ/4ℤ"],
            &["ℤ @gauss(i) ^(×)≅ℤ/2ℤ×ℤ/2ℤ"],
            &["⦃a∣(a∈{vec_F}_7^(×))∧(@exists(b) b^(2)=a)⦄=⦃1,3,4⦄"],
            &["@forall(a∈ℤ/6ℤ) a≠0⇒ @exists(b) ab=1"],
            &["@forall(u) jacobiDN ^(2)(u,((1)/(2)))+((1)/(4)) jacobiSN ^(2)(u,((1)/(2)))=1"],
            &["@forall(u) jacobiSN (u,1)= sin u"],
            &["@forall(x) @diff(x) jacobiCN (x,((1)/(2)))= jacobiSN (x,((1)/(2))) jacobiDN (x,((1)/(2)))"],
            &["stirlingFirst (4,2)=7"],
            &["stirlingFirst (n+1,k)=k stirlingFirst (n,k)+ stirlingFirst (n,k-1)"],
            &["@forall(x) x(x-1)(x-2)= @sum(k,0,3) stirlingFirst (3,k)x^(k)"],
            &["@forall(n∈ℕ) @sum(k,0,n) stirling (n,k)=n!"],
            &["@forall(a∈{vec_F}_7) @exists(b) ab=1"],
            &["@forall(n∈ℕ) @sum(k,1,n) stirlingFirst (n,k)=2^(n)"],
            &["J_0^(2)(1)=J_0(1)"],
            &["@forall(n∈ℕ) 1*2+2*3+…+n(n+1)=((n(n+1)(n+2))/(6))"],
            &["@arrow f=⦃(x,y)∣((x,y)∈ℝ×ℝ)∧(y=x^(2))⦄", "f は単射"],
            &["@arrow f=⦃(x,y)∣((x,y)∈ℝ×ℝ)∧(y=x^(2))⦄", "@forall(x) @forall(y) f(x)=f(y)⇒x=y"],
            &["@arrow f=⦃(x,y)∣((x,y)∈ℝ×ℝ)∧(y=x^(2))⦄", "@forall(y) @exists(x) f(x)=y"],
            &["@forall(n∈ℕ) 1+2+…+n=((n(n-1))/(2))"],
            &["@forall(n∈ℕ) 1+2+4+…+2^(n)=2^(n+1)"],
            &["@arrow f=⦃(n,y)∣((n,y)∈ℕ×ℕ)∧(y=2n)⦄", "f は全射"],
            &["@arrow f=⦃(x,y)∣((x,y)∈ℝ×ℝ)∧(y=x^(2))⦄", "f は全射"],
        ],
    );
}

/// 指標（ルジャンドル・ヤコビの記号）の文。名前を付けて決めた $\chi(n)$ でも、式のままでも
#[test]
fn characters_are_settled_by_one_period() {
    let chi = "{chi} (n)= legendreSymbol (n,7)";
    check(
        "成り立つ（真）",
        &[
            &["@forall(m∈ℤ) @forall(n∈ℤ) legendreSymbol (mn,7)= legendreSymbol (m,7) legendreSymbol (n,7)"],
            &["@forall(m∈ℤ) @forall(n∈ℤ) jacobiSymbol (mn,15)= jacobiSymbol (m,15) jacobiSymbol (n,15)"],
            &["@forall(n∈ℤ) legendreSymbol (3n,7)=- legendreSymbol (n,7)"],
            &["@forall(n∈ℤ) mod(( legendreSymbol (n,7))-(n^(3)),7)=0"],
            &[chi, "@forall(m∈ℤ) @forall(n∈ℤ) {chi} (mn)= {chi} (m) {chi} (n)"],
            &[chi, "@forall(n∈ℤ) {chi} (n+7)= {chi} (n)"],
            &[chi, "@forall(n∈ℤ) {chi} (-n)=- {chi} (n)"],
            &[chi, "@forall(n∈ℤ) {chi} (n)=0⇔7∣n"],
        ],
    );
    check(
        "成り立たない（偽）",
        &[
            &["@forall(m∈ℤ) @forall(n∈ℤ) legendreSymbol (mn,7)=- legendreSymbol (m,7) legendreSymbol (n,7)"],
            &["@forall(m∈ℤ) @forall(n∈ℤ) jacobiSymbol (m+n,15)= jacobiSymbol (m,15) jacobiSymbol (n,15)"],
            &["@forall(n∈ℤ) legendreSymbol (3n,7)= legendreSymbol (n,7)"],
            &["@forall(n∈ℤ) mod(( legendreSymbol (n,7))-(n^(2)),7)=0"],
            &[chi, "@forall(m∈ℤ) @forall(n∈ℤ) {chi} (m+n)= {chi} (m) {chi} (n)"],
            &[chi, "@forall(n∈ℤ) {chi} (n+3)= {chi} (n)"],
            &[chi, "@forall(n∈ℤ) {chi} (-n)= {chi} (n)"],
            &[chi, "@forall(n∈ℤ) {chi} (n)=0⇔5∣n"],
        ],
    );
}
