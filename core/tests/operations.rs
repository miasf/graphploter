//! 自分で決めた演算（文書 43 の OP1〜OP3）。答えは手で計算したもの。宣言の書き方が違っても、同じ答えになることを見る
#[path = "common/sets.rs"]
mod sets;

use sets::Sets;

/// `定義 ; 定義 ; 見る行`
fn rows(text: &str) -> (Sets, String) {
    let mut parts: Vec<&str> = text.split(" ; ").collect();
    let row = parts.pop().unwrap().to_string();
    let mut c = Sets::new().set("line=true");
    for p in parts {
        c = c.def(p);
    }
    (c.def(&row), row)
}

#[track_caller]
fn kind(text: &str) -> String {
    let (c, row) = rows(text);
    c.read(&row).unwrap_or_else(|e| panic!("{text}: {e}"))
}

#[track_caller]
fn yes(text: &str) {
    let k = kind(text);
    assert!(k.contains("（真）"), "{text} は真のはず: {k}");
}

#[track_caller]
fn no(text: &str) {
    let k = kind(text);
    assert!(k.contains("（偽）"), "{text} は偽のはず: {k}");
}

#[track_caller]
fn error(text: &str, shown: &str) {
    let (c, row) = rows(text);
    let e = c.error(&row);
    assert!(e.contains(shown), "{text}: {e}");
}

/// どの書き方の宣言でも、2 ⋆ 3 = 11（ただの掛け算の 6 ではない）
#[test]
fn every_declaration_gives_the_same_value() {
    for d in [
        "x⋆y=x+y+xy",
        "x⋆y=x+y+xy, x,y∈ℝ",
        "⋆(x,y)=x+y+xy",
        "@forall(x) @forall(y) x⋆y=x+y+xy",
        "@op(⋆;ℝ×ℝ;ℝ)x⋆y=x+y+xy",
        "@op(⋆;ℝ×ℝ;ℝ) ; x⋆y=x+y+xy",
        "x⋆y=x+y+xy ; @op(⋆;ℝ×ℝ;ℝ)",
    ] {
        yes(&format!("{d} ; 2⋆3=11"));
        no(&format!("{d} ; 2⋆3=6"));
        yes(&format!("{d} ; @forall(a) @forall(b) @forall(c) (a⋆b)⋆c=a⋆(b⋆c)"));
    }
}

/// どの記号でも。宣言が無ければ、もとの意味のまま
#[test]
fn any_sign_can_be_declared() {
    for s in ["⋆", "•", "⋄", "⊞", "⊠", "⊖", "⊘", "⊕", "⊗", "⊙", "△", "∘", " ⊛ ", " {op} "] {
        yes(&format!("x{s}y=x+2y ; 2{s}3=8"));
        no(&format!("x{s}y=x+2y ; 2{s}3=3{s}2"));
    }
    yes("a^(∗)=1-a ; 3^(∗)=-2");
    yes("2•3=6");
    yes("1⊕1=0");
}

/// 台の名前を付けた演算は、互いに別のもの。添字なしは、1 つに決まるときだけ
#[test]
fn an_index_keeps_operations_apart() {
    let two = "G=⦃0,1,2,3⦄ ; H=⦃1,2,3,4⦄ ; x⋆_(G)y= mod (x+y,4) ; x⋆_(H)y= mod (x y,5)";
    yes(&format!("{two} ; 3⋆_(G)3=2"));
    yes(&format!("{two} ; 3⋆_(H)3=4"));
    no(&format!("{two} ; 3⋆_(G)3=3⋆_(H)3"));
    yes(&format!("{two} ; (3⋆_(G)3)+(3⋆_(H)3)=6"));
    error(&format!("{two} ; 3⋆3"), "G・H の 2 つにあります");
    yes("x⋆_(G)y= mod (x+y,4) ; 3⋆3=2");
    // + は、添字の付いたものだけ
    yes("a+_(K)b=a+b+1 ; 3+_(K)4=8");
    yes("a+_(K)b=a+b+1 ; 3+4=7");
    // $a\cdot_Kb$ は $+_K$ より強い: 2 +_K (3 ·_K 4) = 2 + 24 + 1
    yes("a+_(K)b=a+b+1 ; a*_(K)b=2a b ; 2+_(K)3*_(K)4=27");
}

/// 宣言の文字が x, y で、y=x⊕v のグラフの行があっても、宣言のまま（⊕ を 0・1 の計算と読まない）
#[test]
fn a_graph_row_does_not_take_the_letters() {
    for s in ["⊕", "⋆", "⊗"] {
        // グラフの行は、定義の行として渡らない
        let own = Sets::new().def(&format!("x{s}y=(x+y)/(1+xy)"));
        for row in [format!("y=x{s}0.5"), format!("y=x{s}0.5, -1<x<1")] {
            let k = own.read(&row).unwrap_or_else(|e| panic!("{row}: {e}"));
            assert!(k.starts_with("y = f(x"), "{row}: {k}");
        }
    }
    // 宣言が無ければ、⊕ は前のまま
    assert!(Sets::new().read("y=x⊕0.5").unwrap().contains("0・1 の値"));
}

/// 2 つの演算の分配（max と +）。⊕ は和の強さ
#[test]
fn a_tropical_pair_distributes_one_way() {
    let two = "a⊕b= max (a,b) ; a⊗b=a+b";
    yes(&format!("{two} ; 2⊗(3⊕4)=(2⊗3)⊕(2⊗4)"));
    yes(&format!("{two} ; 2⊗(3⊕4)=2⊗3⊕2⊗4"));
    no(&format!("{two} ; 2⊕(1⊗1)=(2⊕1)⊗(2⊕1)"));
}

/// 点・集合・行列の演算。行列の括弧積を、ただの積にしない
#[test]
fn operations_on_points_sets_and_matrices() {
    let p = "(a,b)⋆(c,d)=(ac,ad+b)";
    yes(&format!("{p} ; (2,1)⋆(3,4)=(6,9)"));
    no(&format!("{p} ; (2,1)⋆(3,4)=(3,4)⋆(2,1)"));
    yes(&format!("{p} ; u=(2,1) ; v=(3,4) ; w=(1,5) ; (u⋆v)⋆w=u⋆(v⋆w)"));
    let s = "A⋆B=(A∪B)∖(A∩B)";
    yes(&format!("{s} ; ⦃1,2⦄⋆⦃2,3⦄=⦃1,3⦄"));
    no(&format!("{s} ; ⦃1,2⦄⋆⦃2,3⦄=⦃1,2⦄"));
    let m = "A⋆B=AB-BA ; P=⟦0,1;0,0⟧ ; Q=⟦0,0;1,0⟧";
    yes(&format!("{m} ; P⋆Q=⟦1,0;0,-1⟧"));
    no(&format!("{m} ; P⋆Q=Q⋆P"));
}

/// 式の無い宣言は、ほかの意味で計算しない
#[test]
fn a_declaration_without_a_rule_is_not_a_product() {
    error("@op(⋆;ℝ×ℝ;ℝ) ; 2⋆3", "式がまだありません");
    error("@op(⋆;ℝ×ℝ;ℝ)", "式がまだありません");
}
