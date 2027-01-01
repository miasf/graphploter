//! フーリエ級数の書き方 sin(2k+1)x、和・積の公式の帰納法、フーリエ級数の閉じた形（真と偽を対で）

#[path = "common/view.rs"]
mod view;
use view::Sheet;

fn kind(row: &str) -> String {
    Sheet::new(&[row]).set("line", true).kind(0)
}

fn pairs(rows: &[(&str, &str)]) {
    for (good, bad) in rows {
        let (g, b) = (kind(good), kind(bad));
        assert!(g.contains("（真）"), "{good}: {g}");
        assert!(b.contains("（偽）"), "{bad}: {b}");
    }
}

#[test]
fn an_angle_written_after_a_bracket() {
    // ディリクレ核: 括弧の後ろの x まで角
    let bracket = kind("((1)/(2))+ @sum(k,1,n) cos (kx)=((sin (n+((1)/(2)))x)/(2 sin ((x)/(2))))");
    assert!(!bracket.contains("（偽）"), "{bracket}");
    let wrong = kind("((1)/(2))+ @sum(k,1,n) cos (kx)=((sin (n+((1)/(3)))x)/(2 sin ((x)/(2))))");
    assert!(wrong.contains("（偽）"), "{wrong}");
    // · を書けば積
    let product = kind("@forall(n∈ℤ) @forall(x) sin (n+1)*x= sin ((n+1)x)");
    assert!(product.contains("（偽）"), "{product}");
}

#[test]
fn sums_and_products_by_induction() {
    pairs(&[
        ("@sum(k,1,n) cos (kx)=((sin ((nx)/(2)) cos (((n+1)x)/(2)))/(sin ((x)/(2))))", "@sum(k,1,n) cos (kx)=((sin ((nx)/(2)) cos (((n-1)x)/(2)))/(sin ((x)/(2))))"),
        ("((1)/(2))+ @sum(k,1,n) cos kx=((sin (n+((1)/(2)))x)/(2 sin ((x)/(2))))", "1+ @sum(k,1,n) cos kx=((sin (n+((1)/(2)))x)/(2 sin ((x)/(2))))"),
        ("@sum(k,0,n-1) cos (2k+1)x=((sin 2nx)/(2 sin x))", "@sum(k,0,n) cos (2k+1)x=((sin 2nx)/(2 sin x))"),
        ("@prod(k,1,n) cos ((x)/(2^(k)))=((sin x)/(2^(n) sin ((x)/(2^(n)))))", "@prod(k,1,n) cos ((x)/(2^(k)))=((cos x)/(2^(n) sin ((x)/(2^(n)))))"),
        ("@sum(k,0,n) ((cos kx)/( cos ^(k)x))=((sin (n+1)x)/(sin x cos ^(n)x))", "@sum(k,0,n) ((cos kx)/( cos ^(k)x))=((sin nx)/(sin x cos ^(n)x))"),
        ("@sum(k,1,n) sin (kx)=((sin ((nx)/(2)) sin (((n+1)x)/(2)))/(sin ((x)/(2))))", "@sum(k,1,n) sin (kx)=((sin ((nx)/(2)) sin (((n+2)x)/(2)))/(sin ((x)/(2))))"),
    ]);
}

#[test]
fn closed_forms_of_fourier_series() {
    pairs(&[
        ("@forall(x∈(0,2pi)) @sum(n,1,∞) ((sin (nx))/(n))=((pi-x)/(2))", "@forall(x∈(0,2pi)) @sum(n,1,∞) ((sin (nx))/(n))=((x-pi)/(2))"),
        ("@forall(x∈[0,2pi]) @sum(n,1,∞) ((cos (nx))/(n^(2)))=((x^(2))/(4))-((pi x)/(2))+((pi^(2))/(6))", "@forall(x∈[0,2pi]) @sum(n,1,∞) ((cos (nx))/(n^(2)))=((x^(2))/(4))-((pi x)/(2))+((pi^(2))/(8))"),
        // 奇数の番号だけ（矩形波）
        ("@forall(x∈(0,pi)) @sum(k,0,∞) ((sin ((2k+1)x))/(2k+1))=((pi)/(4))", "@forall(x∈(0,pi)) @sum(k,0,∞) ((sin ((2k+1)x))/(2k+1))=((pi)/(2))"),
        // 交互の符号（のこぎり波）
        ("@forall(x∈(-pi,pi)) @sum(n,1,∞) (((-1)^(n+1) sin (nx))/(n))=((x)/(2))", "@forall(x∈(-pi,pi)) @sum(n,1,∞) (((-1)^(n) sin (nx))/(n))=((x)/(2))"),
    ]);
}

/// 1 周期より広い範囲は境目で分け、跳ぶ点は別に見る
#[test]
fn ranges_over_several_periods() {
    pairs(&[
        ("@forall(x∈(-pi,pi)) ((4)/(pi)) @sum(k,0,∞) ((sin (2k+1)x)/(2k+1))= sign (x)", "@forall(x∈(-pi,pi)) ((4)/(pi)) @sum(k,0,∞) ((sin (2k+1)x)/(2k+1))=1"),
        ("@forall(x∈[-2pi,2pi]) @sum(n,1,∞) ((cos nx)/(n^(2)))=((x^(2))/(4))-((pi abs(x))/(2))+((pi^(2))/(6))", "@forall(x∈[-2pi,2pi]) @sum(n,1,∞) ((cos nx)/(n^(2)))=((x^(2))/(4))-((pi x)/(2))+((pi^(2))/(6))"),
        ("@forall(x∈(-pi,pi)) @sum(n,1,∞) (((-1)^(n-1) sin nx)/(n))=((x)/(2))", "@forall(x∈[0,pi]) @sum(n,1,∞) (((-1)^(n-1) sin nx)/(n))=((x)/(2))"),
    ]);
}

/// 番号の入った角の公式は、座標 x が入っていても公式の主張。文字を求める式は、文字の値を決める案内のまま
#[test]
fn identities_with_an_index_and_x() {
    for row in ["sin (n+1)x= sin nx cos x+ cos nx sin x", "cos (n+1)x+ cos (n-1)x=2 cos nx cos x", "(x+a)^(2)=x^(2)+2ax+a^(2)"] {
        let k = kind(row);
        assert!(k.contains("（真）"), "{row}: {k}");
    }
    // 符号の違う公式は、両辺に同じ文字のある角の公式なので、反例の値を書いて偽と答える（core/src/late/letters.rs）
    let k = kind("cos (n+1)x- cos (n-1)x=2 sin nx sin x");
    assert!(k.contains("（偽）") && k.contains("反例: n = 2"), "{k}");
    for row in ["x^(2)+ax=ax+1", "ax+b=0", "sin nx=0", "cos mx= cos nx"] {
        assert!(Sheet::new(&[row]).set("line", true).read(0).is_err(), "{row}");
    }
}

#[test]
fn the_jump_at_a_full_turn_is_not_hidden() {
    // x = 0 では左辺 0、右辺 π/2
    let k = kind("@forall(x∈[0,2pi]) @sum(n,1,∞) ((sin (nx))/(n))=((pi-x)/(2))");
    assert!(!k.contains("（真）"), "{k}");
    // 1 周期より広い範囲では成り立たない
    let k = kind("@forall(x∈(0,4pi)) @sum(n,1,∞) ((cos (nx))/(n^(2)))=((x^(2))/(4))-((pi x)/(2))+((pi^(2))/(6))");
    assert!(!k.contains("（真）"), "{k}");
    // 角が x の 1 次式でなければ、端の間で周期をまたぐ（x = 0 の近くは u = x² が 0 に戻る）
    let k = kind("@forall(x∈[-3,3]) @sum(n,1,∞) ((sin (nx^(2)))/(n))=((pi-x^(2))/(2))");
    assert!(!k.contains("（真）"), "{k}");
}
