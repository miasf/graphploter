//! ブール代数の仕上げ（文書 32 の BA12）: 残していた読みと、定義の行だけで書いた題材で見つけた誤りの直し。答えは手で計算したもの。
//! 真の文と、名前・数・向きを変えて偽になる文を、同じ数だけ置く（LaTeX からの対は `boolean_pairs.rs`）
#[path = "common/sets.rs"]
mod sets;

use sets::Sets;

/// `定義 ; 定義 ; 見る行`。`a=0.5` の形はスライダー。`line`: 新しく打った行の印
fn rows(text: &str, line: bool) -> (Sets, String) {
    let mut parts: Vec<&str> = text.split(" ; ").collect();
    let row = parts.pop().unwrap().to_string();
    let mut c = if line { Sets::new().set("line=true") } else { Sets::new() };
    for p in parts {
        c = match p.split_once('=').and_then(|(n, v)| Some((n.trim(), v.trim().parse::<f64>().ok()?))) {
            Some((n, v)) => c.slider(n, v),
            None => c.def(p),
        };
    }
    (c.def(&row), row)
}

/// 種類の文（新しい行と保存した行で同じこと）
#[track_caller]
fn kind(text: &str) -> String {
    let read = |line| {
        let (c, row) = rows(text, line);
        c.read(&row).unwrap_or_else(|e| panic!("{text}（新しい行: {line}）: {e}"))
    };
    let new = read(true);
    assert_eq!(new, read(false), "{text}: 新しい行と保存した行で違う");
    new
}

#[track_caller]
fn yes(text: &str) {
    let k = kind(text);
    assert!(k.contains("（真）"), "{text} は真のはず: {k}");
}

/// 偽で、種類の文に `shown`（反例）がある
#[track_caller]
fn no(text: &str, shown: &str) {
    let k = kind(text);
    assert!(k.contains("（偽）") && k.contains(shown), "{text} は偽（{shown}）のはず: {k}");
}

#[track_caller]
fn error(text: &str, shown: &str) {
    let (c, row) = rows(text, true);
    let e = c.error(&row);
    assert!(e.contains(shown), "{text}: {e}");
}

/// ⊨ の中の + ・⋆・並べて書いた積・べき・数の 0 と 1 は、その構造の演算と元（前は、数の足し算・掛け算で調べて、真偽を間違えていた）
#[test]
fn formulas_of_a_group_use_its_operation() {
    let g = |row: &str| format!("G=(ℤ/4ℤ,+) ; G⊨{row}");
    yes(&g("x+x+x+x=0"));
    no(&g("x+x=0"), "x = 1");
    yes(&g("4x=0"));
    no(&g("2x=0"), "x = 1");
    yes(&g("x-x=0"));
    no(&g("-x=x"), "x = 1");
    yes(&g("-(x+y)=-x-y"));
    no(&g("x-y=y-x"), "x = 0、y = 1");
    yes(&g("x+y=y+x"));
    no(&g("x+y=x"), "x = 0、y = 1");
    error(&g("xy=yx"), "x + y と書いてください");
    error(&g("x^(2)=x"), "2x と書いてください");

    // かけ算の群: 3·3 = 9 = 1 (mod 8)、3·3 = 9 (mod 10)
    let h = |n: u32, all: &str, row: &str| format!("H=(⦃{all}⦄,(a,b)↦mod(ab,{n})) ; H⊨{row}");
    let (eight, ten) = (|r: &str| h(8, "1,3,5,7", r), |r: &str| h(10, "1,3,7,9", r));
    yes(&eight("a^(2)=1"));
    no(&ten("a^(2)=1"), "a = 3");
    yes(&ten("a^(4)=1"));
    no(&ten("a^(3)=1"), "a = 3");
    yes(&ten("(ab)^(-1)=b^(-1)a^(-1)"));
    no(&ten("a^(-1)=a"), "a = 3");
    yes(&ten("a⋆e=a"));
    no(&eight("a⋆3=a"), "a = 1");
    yes(&eight("a*b=b*a"));
    no(&eight("ab=a"), "a = 1、b = 3");
    error(&eight("a+b=b+a"), "x ⋆ y と書いてください");
    error(&eight("a⋆2=a"), "台の元ではありません");

    // 単位元が 3 の群。数の 0 は、数の 0 のまま
    let s = |row: &str| format!("S=(⦃0,1,2,3⦄,(p,q)↦mod(p+q+1,4)) ; S⊨{row}");
    yes(&s("x⋆3=x"));
    no(&s("x⋆0=x"), "x = 0");
    yes(&s("(x⋆y)⋆z=x⋆(y⋆z)"));
    no(&s("x⋆x=x"), "x = 0");
}

/// 結合しない演算（3 つの手の勝ち）: 前は「27 組の全部で確かめた（真）」と答えていた
#[test]
fn an_operation_that_is_not_associative() {
    let w = |name: &str, row: &str| format!("w(x,y)=@cases(x,mod(x-y,3)=1;y,mod(x-y,3)≠1) ; {name}=(⦃0,1,2⦄,w) ; {name}⊨{row}");
    yes(&w("W", "x⋆y=y⋆x"));
    no(&w("W", "(x⋆y)⋆z=x⋆(y⋆z)"), "x = 0、y = 1、z = 2");
    yes(&w("J", "aa=a"));
    no(&w("J", "ab=a"), "a = 0、b = 1");
    // 札と演算表でも同じ答え
    let t = |row: &str| format!("S=(⦃g,c,p⦄) ; T=@optable(g,c,p;g,g,g,p;c,g,c,c;p,p,c,p) ; K=(S,T) ; K⊨{row}");
    yes(&t("x⋆y=y⋆x"));
    no(&t("(x⋆y)⋆z=x⋆(y⋆z)"), "x = g、y = c、z = p");
    yes(&t("x⋆g=g⋆x"));
    no(&t("x⋆g=g"), "x = p");
    // 決めた記号の名前の群は、前と同じ
    yes("x⋆y=mod(x+y,3) ; K=(⦃0,1,2⦄,⋆) ; K⊨x⋆y=y⋆x");
    no("x⋆y=mod(x+y,3) ; K=(⦃0,1,2⦄,⋆) ; K⊨x⋆x=x", "x = 1");
    error("K=(⦃0,1,2⦄,min,max,x↦2-x,0,2) ; K⊨x⋆y=y⋆x", "⋆ が何の演算か決まっていません");
}

/// 環の + と積
#[test]
fn formulas_of_a_ring() {
    let r = |n: u32, row: &str| format!("R=(ℤ/{n}ℤ,+,*) ; R⊨{row}");
    yes(&r(6, "6x=0"));
    no(&r(6, "3x=0"), "x = 1");
    yes(&r(6, "x^(3)=x"));
    no(&r(4, "x^(3)=x"), "x = 2");
    yes(&r(2, "(x+y)^(2)=x^(2)+y^(2)"));
    no(&r(3, "(x+y)^(2)=x^(2)+y^(2)"), "x = 1、y = 1");
    yes(&r(5, "x(y+z)=xy+xz"));
    no(&r(5, "x+yz=(x+y)(x+z)"), "x = 1、y = 0、z = 1");
    yes(&r(7, "x*1=x"));
    no(&r(7, "x+1=x"), "x = 0");
    error(&r(7, "x-y=0"), "差は読めません");
}
