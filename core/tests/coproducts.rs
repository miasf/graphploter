//! 集合の非交和 $\coprod_{i=1}^3A_i$・$A\sqcup B$（`core/src/textbook/coproducts.rs`）と、元が $p^n$ 個の体の上の和と積（`core/src/rings/folds.rs`）。
//! 真と偽を対で。答えは手計算（$|\coprod A_i|=\sum|A_i|$・$\prod_{x\in\mathbb F_q^\times}x=-1$・$\sum_{x\in\mathbb F_q}x^k$ は $q-1\mid k$ のとき $-1$、ほかは 0）

#[path = "common/sets.rs"]
mod sets;

use sets::Sets;

/// 新しく打った行（`line`）か、保存した行
fn sheet(defs: &[&str], line: bool) -> Sets {
    defs.iter().fold(if line { Sets::new().set("line=true") } else { Sets::new() }, |s, d| s.def(d))
}

fn kind(defs: &[&str], row: &str) -> String {
    sheet(defs, true).read(row).unwrap_or_else(|e| format!("誤り: {e}"))
}

/// 行の真偽。新しい行と保存した行で同じ
#[track_caller]
fn truths(defs: &[&str], rows: &[(&str, bool)]) {
    for (row, want) in rows {
        for line in [true, false] {
            let k = sheet(defs, line).read(row).unwrap_or_else(|e| format!("誤り: {e}"));
            assert!(k.starts_with(if *want { "成り立つ（真）" } else { "成り立たない（偽）" }), "{defs:?} {row}（line {line}）: {k}");
        }
    }
}

#[test]
fn tagged_elements() {
    let sets = &["A_1=(⦃1,2⦄)", "A_2=(⦃2,3⦄)", "A_3=(⦃5⦄)"][..];
    let all = "@coprod(i; 1<=i<=3) A_(i)";
    assert!(kind(sets, all).starts_with("有限集合（5 個: (1, 1), (1, 2), (2, 2), (2, 3), (3, 5)）"), "{}", kind(sets, all));
    assert_eq!(sheet(sets, true).mesh(&format!("abs({all})")).values()[5], 5.0);
    truths(sets, &[
        (&format!("(2,3)∈{all}"), true),
        (&format!("(1,3)∈{all}"), false),
        (&format!("(3,5)∈{all}"), true),
        (&format!("(5,3)∈{all}"), false),
        (&format!("{all}=⦃(1,1),(1,2),(2,2),(2,3),(3,5)⦄"), true),
        (&format!("{all}=⦃(1,1),(1,2),(2,3),(3,5)⦄"), false),
        (&format!("abs({all})=abs(A_1)+abs(A_2)+abs(A_3)"), true),
        (&format!("abs({all})=4"), false),
    ]);
}

/// 番号で決めた族・その場の集合・番号の集合・同じ集合・空集合
#[test]
fn families_and_index_sets() {
    let family = &["B_(n)=⦃n,n+1⦄"][..];
    truths(family, &[
        ("@coprod(k; 1<=k<=3) B_(k)=⦃(1,1),(1,2),(2,2),(2,3),(3,3),(3,4)⦄", true),
        ("@coprod(k; 1<=k<=3) B_(k)=⦃(1,1),(2,2),(3,3)⦄", false),
        // 定義のまま書いた行
        ("@coprod(k; 1<=k<=3) B_(k)=@bigcup(k; 1<=k<=3) ⦃k⦄×B_(k)", true),
        ("@coprod(k; 1<=k<=3) B_(k)=@bigcup(k; 1<=k<=2) ⦃k⦄×B_(k)", false),
    ]);
    truths(&["J=(⦃4,7⦄)", "A=(⦃1,2⦄)"], &[
        ("abs(@coprod(j; j∈J) ⦃j,2j,3j⦄)=6", true),
        ("(7,14)∈@coprod(j; j∈J) ⦃j,2j,3j⦄", true),
        ("(4,14)∈@coprod(j; j∈J) ⦃j,2j,3j⦄", false),
        // 番号に依らない集合は {1,2,3}×A
        ("@coprod(i; 1<=i<=3) A=⦃1,2,3⦄×A", true),
        ("@coprod(i; 1<=i<=2) A=⦃1,2,3⦄×A", false),
        ("abs(@coprod(i; i∈⦃1,1,2⦄) A)=4", true),
        ("abs(@coprod(i; i∈⦃1,1,2⦄) A)=6", false),
    ]);
    let k = kind(&[], "@coprod(i; 1<=i<=2) ⦃i,i^(2)⦄");
    assert!(k.starts_with("有限集合（3 個: (1, 1), (2, 2), (2, 4)）"), "{k}");
}

/// $A\sqcup B$ は $\coprod_{i=1}^2$ と同じ。同じ元も別々に数える
#[test]
fn two_sets() {
    for (a, b) in [("A", "B"), ("P", "Q")] {
        let defs = [format!("{a}=(⦃1,2⦄)"), format!("{b}=(⦃2,3⦄)")];
        let defs: Vec<&str> = defs.iter().map(String::as_str).collect();
        for sign in ['⊔', '⨿'] {
            truths(&defs, &[
                (&format!("{a}{sign}{b}=⦃(1,1),(1,2),(2,2),(2,3)⦄"), true),
                (&format!("{a}{sign}{b}={b}{sign}{a}"), false),
                (&format!("abs({a}{sign}{b})=abs({a})+abs({b})"), true),
                (&format!("abs({a}∪{b})=abs({a})+abs({b})"), false),
                (&format!("(2,2)∈{a}{sign}{b}"), true),
                (&format!("(2,1)∈{a}{sign}{b}"), false),
            ]);
        }
    }
    truths(&["A_1=(⦃1,2⦄)", "A_2=(⦃2,3⦄)"], &[("A_1⊔A_2=@coprod(i; 1<=i<=2) A_(i)", true), ("A_2⊔A_1=@coprod(i; 1<=i<=2) A_(i)", false)]);
    let three = &["A=(⦃1,2⦄)", "B=(⦃2,3⦄)", "C=(⦃2⦄)"][..];
    assert!(kind(three, "A⊔B⊔C").starts_with("有限集合（5 個"), "{}", kind(three, "A⊔B⊔C"));
    // 名前を付ける・区間・空集合
    truths(&["D=⦃1,2⦄⊔⦃5⦄"], &[("(2,5)∈D", true), ("(1,5)∈D", false), ("abs(D)=3", true)]);
    truths(&["D=⦃1,2⦄⊔ @fracpart(5)"], &[("(2,5)∈D", true), ("(1,5)∈D", false)]);
    truths(&["A=[0,1]", "B=[1,2]"], &[("(2,3/2)∈A⊔B", true), ("(1,3/2)∈A⊔B", false)]);
    truths(&["A=(⦃1,2⦄)", "B=∅"], &[("abs(A⊔B)=2", true), ("abs(A⊔B)=3", false)]);
}

#[test]
fn what_is_not_a_disjoint_union() {
    // 自分で決めた ⊔ は、その演算のまま
    assert_eq!(Sets::new().def("x⊔y=max(x,y)").mesh("2⊔3").values()[5], 3.0);
    // 決められないもの・足りないものは、理由を言って断る
    for (defs, row, word) in [
        (&["A=[0,1]", "B=[1,2]"][..], "abs(A⊔B)", "個数は決められません"),
        (&["A=(⦃1,2⦄)"], "@coprod(i; i∈ℕ) A", "有限個"),
        (&["A=(⦃1,2⦄)"], "@coprod(i; 1<=i<=∞) A", "終わりの無い"),
        (&[], "@coprod(i; 1<=i<=2) B_(i)", "B_1 という集合の行がありません"),
    ] {
        let k = kind(defs, row);
        assert!(k.starts_with("誤り") && k.contains(word), "{defs:?} {row}: {k}");
    }
}

#[test]
fn sums_over_fields_with_prime_power_order() {
    let field = |q: u64, units: bool| format!("x∈ {{vec_F}}_{q}{}", if units { "^(×)" } else { "" });
    for (q, minus) in [(4u64, "1"), (8, "1"), (9, "2"), (25, "4"), (27, "2")] {
        let (all, units) = (field(q, false), field(q, true));
        let top = q - 1;
        truths(&[], &[
            (&format!("@sumset(x; {all}) x=0"), true),
            (&format!("@sumset(x; {all}) x=1"), false),
            (&format!("@prodset(x; {units}) x=-1"), true),
            (&format!("@prodset(x; {units}) x={minus}"), true),
            (&format!("@prodset(x; {units}) x=0"), false),
            (&format!("@prodset(x; {all}) x=0"), true),
            // q − 1 で割り切れる指数だけ −1
            (&format!("@sumset(x; {all}) x^({top})=-1"), true),
            (&format!("@sumset(x; {all}) x^({top})=0"), false),
            // 逆元を動かしても同じ
            (&format!("@sumset(x; {units}) x^(-1)=0"), true),
            (&format!("@sumset(x; {all},x≠0) ((1)/(x))=0"), true),
            // 元の個数は、体の中では 0
            (&format!("@sumset(x; {all}) 1=0"), true),
            // 0 と 1 でない元があるので、フェルマーの小定理の指数 p では動く
            (&format!("@sumset(x; {all}) (x^({q})-x)=0"), true),
        ]);
    }
    // 標数 2 では −1 = 1、標数 3 では違う
    truths(&[], &[("@prodset(x; x∈ {vec_F}_4^(×)) x=1", true), ("@prodset(x; x∈ {vec_F}_9^(×)) x=1", false)]);
    assert!(kind(&[], "@prodset(x; x∈ {vec_F}_4^(×)) x").starts_with("値 1（標数 2 なので −1 = 1）"));
    assert!(kind(&[], "@prodset(x; x∈ {vec_F}_9^(×)) x").starts_with("値 −1（= 2）"));
    assert!(kind(&[], "@sumset(x; x∈ {vec_F}_8) x").starts_with("値 0"));
}

/// 体の作り方（既約な式）を書いた行・名前を付けた体でも、同じ答え
#[test]
fn the_same_field_written_out() {
    for f in ["{vec_F}_2 @gauss(t) /(t^(2)+t+1)", "{vec_F}_3 @gauss(t) /(t^(2)+1)", "{vec_F}_3 @gauss(s) /(s^(2)+s+2)"] {
        let def = format!("K= {f}");
        truths(&[&def], &[("@sumset(x; x∈K) x=0", true), ("@sumset(x; x∈K) x=1", false), ("@prodset(x; x∈K^(×)) x=-1", true), ("@prodset(x; x∈K^(×)) x=0", false)]);
        truths(&[], &[(&format!("@sumset(x; x∈ {f}) x=0"), true), (&format!("@sumset(x; x∈ {f}) x=1"), false)]);
    }
    truths(&[], &[("@sumset((x,y); x,y∈ {vec_F}_4) xy=0", true), ("@sumset((x,y); x,y∈ {vec_F}_4) x^(3)y^(3)=1", true), ("@sumset((x,y); x,y∈ {vec_F}_4) x^(3)y^(3)=0", false)]);
}

#[test]
fn orders_that_are_not_prime_powers() {
    for q in [6, 12, 36] {
        let k = kind(&[], &format!("@sumset(x; x∈ {{vec_F}}_{q}) x"));
        assert!(k.starts_with("誤り") && k.contains("素数の冪"), "{q}: {k}");
    }
    let k = kind(&[], "@sumset(x; x∈ {vec_F}_4) e^(2 pi ix/4)");
    assert!(k.starts_with("誤り") && k.contains("体の中の計算"), "{k}");
    // ふつうの集合の上の和は、今までどおり
    assert_eq!(Sets::new().mesh("@sumset(x; x∈⦃1,2,3⦄) x^(2)").values()[5], 14.0);
    assert_eq!(Sets::new().def("A=(⦃1,2,3⦄)").mesh("@sumset(x; x∈A) x").values()[5], 6.0);
}
