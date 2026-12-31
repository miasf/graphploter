//! 剰余類の群の間の写像・整数の間の写像の値と核・像・逆像、行列の核・像を動く文（どれも真偽の対で）
#[path = "common/view.rs"]
mod view;
use view::Sheet;

fn kind(rows: &[&str]) -> String {
    let k = rows.len() - 1;
    match Sheet::new(rows).set("line", true).read(k) {
        Ok(l) => l.kind,
        Err(e) => format!("誤り: {e}"),
    }
}

fn holds(rows: &[&str]) {
    let k = kind(rows);
    assert!(k.starts_with("成り立つ（真"), "{rows:?}: {k}");
}

fn fails(rows: &[&str]) {
    let k = kind(rows);
    assert!(k.starts_with("成り立たない（偽"), "{rows:?}: {k}");
}

const BAR: &str = "@quotmap(f;ℤ;ℤ/4ℤ;n;conj(n))";
const DOUBLE: &str = "@quotmap(f;ℤ/6ℤ;ℤ/6ℤ;x;2x)";

#[test]
fn values_are_compared_in_the_target() {
    // 前は、上線を共役と読んで、数の 5 と 1 を比べていた
    holds(&[BAR, "f(5)= conj(1)"]);
    fails(&[BAR, "f(5)= conj(2)"]);
    holds(&[BAR, "f(8)=0"]);
    holds(&["@quotmap(f;ℤ;ℤ/4ℤ;n;[n])", "f(5)=[1]"]);
    fails(&["@quotmap(f;ℤ;ℤ/4ℤ;n;[n])", "f(5)=[2]"]);
    holds(&[DOUBLE, "f(4)=2"]);
    fails(&[DOUBLE, "f( @gauss(4) )= @gauss(3)"]);
    holds(&["@quotmap(phi;ℤ;ℤ/5ℤ;n;conj(n))", "phi(7)= conj(2)"]);
}

#[test]
fn statements_about_every_class() {
    holds(&[BAR, "@forall(a∈ℤ) @forall(b∈ℤ) f(a+b)=f(a)+f(b)"]);
    holds(&[BAR, "@forall(a∈ℤ) @forall(b∈ℤ) f(a b)=f(a)f(b)"]);
    fails(&["@quotmap(f;ℤ;ℤ/4ℤ;n;conj(n^(2)))", "@forall(a∈ℤ) @forall(b∈ℤ) f(a+b)=f(a)+f(b)"]);
    fails(&[BAR, "@forall(a∈ℤ) @forall(b∈ℤ) f(a)=f(b)⇒a=b"]);
    holds(&[DOUBLE, "@forall(x∈ℤ/6ℤ) f(x+3)=f(x)"]);
    fails(&[DOUBLE, "@forall(x∈ℤ/6ℤ) f(x+2)=f(x)"]);
    let two = ["@quotmap(f;ℤ;ℤ/4ℤ;n;conj(n))", "@quotmap(g;ℤ/4ℤ;ℤ/2ℤ;x;x)"];
    holds(&[two[0], two[1], "(g∘f)(7)= conj(1)"]);
    fails(&[two[0], two[1], "@forall(n∈ℤ) g(f(n))=g(f(n+1))"]);
}

#[test]
fn kernels_images_and_preimages() {
    holds(&[BAR, "@ker f=4ℤ"]);
    fails(&["@quotmap(f;ℤ;ℤ/6ℤ;n;conj(2n))", "@ker f=6ℤ"]);
    holds(&["@quotmap(f;ℤ;ℤ/6ℤ;n;conj(2n))", "@ker f=3ℤ"]);
    holds(&["@quotmap(f;ℤ;ℤ/6ℤ;n;conj(2n))", "Im f=⦃0,2,4⦄"]);
    holds(&[BAR, "f(ℤ)=ℤ/4ℤ"]);
    holds(&["@quotmap(f;ℤ/8ℤ;ℤ/8ℤ;x;x^(2))", "f^(-1)(⦃1⦄)=⦃1,3,5,7⦄"]);
    fails(&["@quotmap(f;ℤ/8ℤ;ℤ/8ℤ;x;x^(2))", "f^(-1)(⦃1⦄)=⦃1,7⦄"]);
    holds(&["@quotmap(f;ℤ/12ℤ;ℤ/12ℤ;x;3x)", "abs(@ker f)*abs(Im f)=12"]);
    holds(&[BAR, "@forall(a∈@ker f) @forall(n∈ℤ) a n∈@ker f"]);
}

#[test]
fn declarations_in_other_words() {
    for row in ["@arrow f=⦃(n,y)∣((n,y)∈ℤ×ℤ/4ℤ)∧(y= conj(n))⦄", "@groupmap(f;ℤ/4ℤ;ℤ/2ℤ, f( conj(n) )= conj(n))"] {
        let k = kind(&[row]);
        assert!(k.contains("準同型"), "{row}: {k}");
    }
    holds(&["f:ℤ→ℤ/4ℤ", "f(n)= conj(n)", "f(6)= conj(2)"]);
    holds(&["G=ℤ/4ℤ", "@spacemap(f;G;G;x;3x)", "f(3)=1"]);
}

#[test]
fn maps_between_the_integers() {
    let triple = "@arrow f=⦃(n,y)∣((n,y)∈ℤ×ℤ)∧(y=3n)⦄";
    holds(&[triple, "f(2)=6"]);
    fails(&[triple, "f(2)=7"]);
    holds(&[triple, "@ker f= @fracpart(0)"]);
    holds(&[triple, "Im f=3ℤ"]);
    fails(&[triple, "f(ℤ)=6ℤ"]);
    holds(&["f(n)=3n", "f(ℤ)=3ℤ"]);
    holds(&[triple, "@forall(y∈Im f) 3∣y"]);
    fails(&[triple, "@forall(y∈Im f) 6∣y"]);
}

#[test]
fn vectors_of_the_kernel_and_the_image() {
    let a = "A=⟦1,2;2,4⟧";
    holds(&[a, "@forall(v∈@ker A) Av=0"]);
    fails(&[a, "@forall(v∈@ker A) v=0"]);
    holds(&[a, "@exists(v∈@ker A) v≠0"]);
    fails(&["A=⟦1,2;3,4⟧", "@exists(v∈@ker A) v≠0"]);
    holds(&[a, "@forall(u∈@ker A) @forall(v∈@ker A) u+v∈@ker A"]);
    holds(&[a, "@forall(y∈Im A) y·(2,-1)=0"]);
    fails(&[a, "@forall(y∈Im A) y·(1,-1)=0"]);
    fails(&["A=⟦3,1;0,2⟧", "@forall(v∈@ker (A-2I)) Av=3v"]);
}

#[test]
fn finite_fields_and_counted_pairs() {
    let square = "@spacemap(f;{vec_F}_7;{vec_F}_7;x;x^(2))";
    // 前は「偽」
    holds(&[square, "f(3)=f(4)"]);
    fails(&[square, "f(3)=f(2)"]);
    fails(&[square, "@forall(a∈{vec_F}_7) @forall(b∈{vec_F}_7) f(a)=f(b)⇒a=b"]);
    holds(&["{count} (⦃x∣(x∈{vec_F}_7)∧(x^(3)=1)⦄)=3"]);
    fails(&["{count} (⦃x∣(x∈{vec_F}_7)∧(x^(3)=1)⦄)=1"]);
    holds(&["{count} (⦃(x,y)∣((x,y)∈{vec_F}_5^(2))∧(x^(2)+y^(2)=1)⦄)=4"]);
    holds(&["{count} (⦃(x,y)∣x,y∈ {vec_F}_5, x^(2)+y^(2)=1⦄)=4"]);
    fails(&["{count} (⦃(x,y)∣x,y∈ {vec_F}_5, x^(2)+y^(2)=1⦄)=5"]);
    holds(&["@forall((x,y)∈{vec_F}_3^(2)) x^(2)+y^(2)=0⇒x=0∧y=0"]);
    fails(&["@forall((x,y)∈{vec_F}_5^(2)) x^(2)+y^(2)=0⇒x=0∧y=0"]);
    holds(&["p(x)=x^(2)+1", "@exists(a∈{vec_F}_5) p(a)=0"]);
    fails(&["p(x)=x^(2)+1", "@exists(a∈{vec_F}_7) p(a)=0"]);
    // 𝔽_4 は ℤ/4ℤ ではない
    assert!(!kind(&["{count} (⦃x∣(x∈{vec_F}_4)∧(2x=0)⦄)=2"]).starts_with("成り立つ"));
}

#[test]
fn kernels_and_images_of_declared_maps() {
    let t = "@spacemap(T;ℝ^(2);ℝ^(2);x,y;(x+y,2x+2y))";
    holds(&[t, "@forall(v∈@ker T) T(v)=0"]);
    fails(&[t, "@forall(v∈@ker T) v=0"]);
    holds(&[t, "@forall(y∈Im T) y_2=2y_1"]);
    fails(&[t, "@forall(y∈Im T) y_2=y_1"]);
    fails(&["@spacemap(T;ℝ^(2);ℝ^(2);x,y;(x+y,x-y))", "@exists(v∈@ker T) v≠0"]);
    // w_1 は 4 次元目の座標でなく、点 w の成分
    fails(&["@forall(w∈ℝ^(2)) w_1=w_2"]);
}
