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

/// 結合しない演算（3 つの手の勝ち）: 前は「27 組すべてで確かめた（真）」と答えていた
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

#[track_caller]
fn value(text: &str, want: f64) {
    for line in [true, false] {
        let (c, row) = rows(text, line);
        let k = c.read(&row).unwrap_or_else(|e| panic!("{text}: {e}"));
        let v = c.mesh(&row).values();
        let got = *v.get(5).unwrap_or_else(|| panic!("{text}: 値が無い（{k}）"));
        assert!((got - want).abs() < 1e-9, "{text} = {got}（答え {want}）");
    }
}

/// 2 つの行の絵が同じで、空でない
#[track_caller]
fn same(a: &str, b: &str) {
    let shape = |t: &str| {
        let (c, row) = rows(t, true);
        c.read(&row).unwrap_or_else(|e| panic!("{t}: {e}"));
        c.shape(&row)
    };
    let (x, y) = (shape(a), shape(b));
    assert!(!x.is_empty(), "{a}: 何も描いていない");
    if let Some(what) = x.differs(&y) {
        panic!("{a} と {b} の{what}が違う");
    }
}

/// $\{0,1\}^n$ の元を 1 つの文字で受ける定義。$f=(x\land y)\lor z$ は 5 点で 1。
/// 値の変わる辺は x・y の向きに 1 本ずつ、z の向きに 3 本
#[test]
fn definitions_that_take_a_vertex() {
    const F: &str = "f(x,y,z)=(x∧y)∨z";
    let lap = |head: &str, v: &str| format!("{F} ; {head}({v})=@sum(i,1,3) (f({v})-f({v}⊕e_(i)))");
    value(&format!("{} ; L(1,1,0)", lap("L", "v")), 2.0);
    value(&format!("{} ; M((1,1,0))", lap("M", "p")), 2.0);
    value(&format!("{} ; L(0,0,1)", lap("L", "v")), 1.0);
    // 成分を並べて書いた定義も同じ
    value(&format!("{F} ; M(x,y,z)=@sum(i,1,3) (f(x,y,z)-f((x,y,z)⊕e_(i))) ; M(1,1,0)"), 2.0);
    yes(&format!("{} ; @sumset(v; v∈⦃0,1⦄^(3)) L(v)=0", lap("L", "v")));
    no(&format!("{} ; @sumset(v; v∈⦃0,1⦄^(3)) L(v)=1", lap("L", "v")), "");
    value(&format!("{} ; @sumset(u; u∈⦃0,1⦄^(3)) f(u)L(u)", lap("L", "v")), 5.0);
    // 向きが、別の行で決めた組
    value(&format!("{F} ; w=(1,0,0) ; @sumset(v; v∈⦃0,1⦄^(3)) f(v⊕w)"), 5.0);
    value(&format!("{F} ; w=(0,0,1) ; {{count}} (⦃v∣(v∈⦃0,1⦄^(3))∧(f(v)≠f(v⊕w))⦄)"), 6.0);
    value(&format!("{F} ; q=(1,0,0) ; {{count}} (⦃v∣(v∈⦃0,1⦄^(3))∧(f(v)≠f(v⊕q))⦄)"), 2.0);
    // 2 変数
    value("f(x,y)=x∧y ; g(v)=f(v)-f(v⊕e_2) ; g(1,1)", 1.0);
    value("f(x,y)=x∧y ; g(v)=f(v)-f(v⊕e_2) ; g(1,0)", -1.0);
    // 値が 0・1 なら、微分の立方体と同じ絵
    same(&format!("{F} ; g(v)=f(v)⊕f(v⊕e_2)"), &format!("{F} ; g(x,y,z)=f(x,y,z)⊕f(x,1-y,z)"));
}

/// 違う成分の数
#[test]
fn distance_between_vertices() {
    let d = |name: &str, a: &str, b: &str, n: u32| format!("{name}({a},{b})=@sum(i,1,{n}) ({a}_(i)⊕{b}_(i))");
    value(&format!("{} ; d((1,0,1),(0,0,1))", d("d", "u", "v", 3)), 1.0);
    value(&format!("{} ; h((1,0,1,1),(0,1,1,0))", d("h", "p", "q", 4)), 3.0);
    let all = "@forall(u∈⦃0,1⦄^(3)) @forall(v∈⦃0,1⦄^(3))";
    yes(&format!("{} ; {all} @forall(w∈⦃0,1⦄^(3)) d(u,w)<=d(u,v)+d(v,w)", d("d", "u", "v", 3)));
    no(&format!("{} ; {all} @forall(w∈⦃0,1⦄^(3)) d(u,w)=d(u,v)+d(v,w)", d("d", "u", "v", 3)), "v_3 = 1");
    yes(&format!("{} ; {all} d(u,v)=d(v,u)", d("d", "u", "v", 3)));
    no(&format!("{} ; {all} d(u,v)<=2", d("d", "u", "v", 3)), "v_1 = 1、v_2 = 1、v_3 = 1");
}

/// 部分集合の大きさを返す定義を、部分集合の全部を動く文で使う
#[test]
fn sizes_of_subsets_by_name() {
    let two = "@forall(A∈{cal_P} (⦃1,2,3⦄)) @forall(B∈{cal_P} (⦃1,2,3⦄))";
    yes(&format!("d(A,B)=abs(A△B) ; {two} d(A,B)=d(B,A)"));
    no(&format!("m(A,B)=abs(A∖B) ; {two} m(A,B)=m(B,A)"), "");
    yes(&format!("d(A,B)=abs(A∪B)-abs(A∩B) ; {two} @forall(C∈{{cal_P}} (⦃1,2,3⦄)) d(A,C)<=d(A,B)+d(B,C)"));
    no(&format!("c(X)=abs(X) ; {two} c(A∪B)=c(A)+c(B)"), "");
    yes(&format!("c(X)=abs(X) ; {two} c(A∪B)+c(A∩B)=c(A)+c(B)"));
    no("c(X)=abs(X) ; @forall(A∈{cal_P} (⦃1,2,3⦄)) c(A)<=2", "");
    // 定義の行が変わったら計算し直す
    let (c, row) = rows(&format!("d(A,B)=abs(A△B) ; {two} d(A,B)=d(B,A)"), true);
    assert!(c.used(&row).unwrap().contains(&"d".to_string()));
}

/// i を名前にした関数は、虚数単位との積ではない（前は $i(3)$ が $3i$）
#[test]
fn a_function_named_i() {
    value("i(x,y)=x+2y ; i(1,2)", 5.0);
    value("i(x,y)=x+2y ; i(i(1,2),1)", 7.0);
    value("i(x)=x+2 ; i(3)", 5.0);
    let imp = "i(x,y)=min(1,1-x+y)";
    let all = "@forall(x∈⦃0,(1/2),1⦄) @forall(y∈⦃0,(1/2),1⦄)";
    yes(&format!("{imp} ; {all} i(x,i(y,x))=1"));
    yes(&format!("{imp} ; {all} i(i(x,y),y)=max(x,y)"));
    no(&format!("{imp} ; {all} i(i(i(x,y),x),x)=1"), "x = 1/2、y = 0");
    no(&format!("{imp} ; {all} i(x,y)=i(y,x)"), "x = 0、y = 1/2");
    // 行が無ければ、虚数単位のまま
    let (c, row) = rows("i(3)", true);
    assert!(c.read(&row).unwrap().contains("複素"), "{:?}", c.read(&row));
}

/// 行列の成分の等式・不等式は、決まった値の文（前は「座標を使った式に」の誤り）
#[test]
fn entries_of_a_matrix() {
    let r = "R=⟦0.4,0.9;0.7,0.2⟧";
    yes(&format!("{r} ; R_(2,1)=0.7"));
    no(&format!("{r} ; R_(1,2)=0.7"), "左 0.9");
    yes(&format!("{r} ; R_(2,1)<=R_(1,2)"));
    no(&format!("{r} ; R_(1,1)>R_(1,2)"), "");
    let q = "A=⟦0.4,0.9;0.7,0.2⟧ ; B=⟦0.6,0.3;0.5,0.8⟧ ; Q=A∘_(max,min)B";
    yes(&format!("{q} ; Q_(2,1)=0.6"));
    no(&format!("{q} ; Q_(2,2)=0.6"), "左 0.3");
}

/// 引数が座標でない関数の、微分だけの行
#[test]
fn derivatives_in_other_letters() {
    let f = "f(p,q)=p∧q";
    same(&format!("{f} ; @diff(p) f"), &format!("{f} ; g(p,q)=@diff(p) f"));
    same(&format!("{f} ; D_(q)f"), "f(x,y)=x∧y ; g(x,y)=f(x,0)⊕f(x,1)");
    let g = "f(a,b,c)=(a∧b)⊕c";
    same(&format!("{g} ; @diff(a) f"), &format!("{g} ; h(a,b,c)=f(0,b,c)⊕f(1,b,c)"));
    same(&format!("{g} ; @diff(a) @diff(b) f"), "f(x,y,z)=(x∧y)⊕z ; @diff(x) @diff(y) f");
    // ブール関数でなければ、ふつうの偏微分を、決まっていない文字 q のまま（derivatives/letters.rs）
    let (c, row) = rows("f(p,q)=pq ; @diff(p) f", true);
    let kind = c.read(&row).unwrap();
    assert!(kind.starts_with("式のまま計算すると: q"), "{kind}");
    error(&format!("{f} ; f(p,q)"), "変数 'p'");
}

/// 2 つの引数の演算を、関数を渡す定義に
#[test]
fn operations_passed_by_name() {
    let n = "N(F,x,y)=1-F(1-x,1-y)";
    for (op, want) in [("{luk}", 0.7), ("min", 0.4), ("max", 0.3)] {
        value(&format!("{n} ; N({op},0.3,0.4)"), want);
    }
    value(&format!("{n} ; T(x,y)={{luk}}(x,y) ; N(T,0.3,0.4)"), 0.7);
    value("N(F,x)=2F(x) ; N(abs,-1)", 2.0);
}

/// 代数の順序での最大: 台をそのまま書いた範囲・決まっていない文字が 3 つ
#[test]
fn greatest_elements() {
    let p = "P=({cal_P} (⦃1,2,3⦄),∩,∪,()^(c),∅,⦃1,2,3⦄)";
    let best = |range: &str| format!("{p} ; @choicemax(P) ⦃z∣(z∈{range})∧(⦃1,2⦄∧_(P)z<=_(P)⦃2⦄)⦄");
    for range in ["P", "{cal_P} (⦃1,2,3⦄)"] {
        assert!(kind(&best(range)).contains("値は {2, 3}"), "{}", kind(&best(range)));
    }
    let k = |n: u32| format!("D=⦃d∣(d∈ℕ)∧(d∣{n})⦄ ; K=(D,∣) ; h(a,b,c)=@choicemax(K) ⦃z∣(z∈D)∧(a∧_(K)z<=_(K)b∧z<=_(K)c)⦄");
    value(&format!("{} ; h(6,2,12)", k(36)), 4.0);
    value(&format!("{} ; h(6,2,2)", k(12)), 2.0);
    value(&format!("{} ; h(1,3,12)", k(12)), 12.0);
}

/// 読めない理由を言う
#[test]
fn reasons() {
    let lines = "a=@span((1,0)) ; b=@span((0,1)) ; c=@span((1,1))";
    error(&format!("{lines} ; a∩b+c"), "括弧を付けてください");
    error(&format!("{lines} ; a∩b+c=c"), "括弧を付けてください");
    yes(&format!("{lines} ; (a∩b)+c=c"));
    no(&format!("{lines} ; a∩(b+c)=c"), "");
    error("x_(n+2)=x_(n+1)⊕x_(n) ; x_0=0 ; x_1=1 ; {transitions}(x)", "y_(n+1) = …");
    error("q_(n+3)=q_(n)⊕q_(n+1) ; {transitions}(q)", "3 行にすると");
    // 言われたとおりに 2 行にすると、3 歩で戻る
    assert!(kind("x_(n+1)=y_(n) ; y_(n+1)=y_(n)⊕x_(n) ; {transitions}(x,y)").contains("3 周期 1 個"));
}

/// ↦ の後ろの、括弧の無い論理の式
#[test]
fn arrows_without_parentheses() {
    assert!(kind("{transitions}(p↦p∨1)").contains("固定点 1 個"));
    assert!(kind("{transitions}(p↦¬p)").contains("2 周期 1 個"));
    assert!(kind("{transitions}((a,b,c,d)↦(b,c,d,a⊕b))").contains("15 周期 1 個"));
}

/// 元が値の無い文字の台でも、引数そのもの・いつも同じ元の演算は式で書ける。4 元の体（a² = b = a + 1）
#[test]
fn operations_on_letters() {
    let sum = "P=@optable(0,1,a,b;0,0,1,a,b;1,1,0,b,a;a,a,b,0,1;b,b,a,1,0)";
    let times = "T=@optable(0,1,a,b;0,0,0,0,0;1,0,1,a,b;a,0,a,b,1;b,0,b,1,a)";
    let field = |row: &str| format!("F=(⦃0,1,a,b⦄) ; {sum} ; {times} ; K=(F,T,P,x↦x,0,1) ; K⊨{row}");
    yes(&field("x∧(y∨z)=(x∧y)∨(x∧z)"));
    no(&field("x∨(y∧z)=(x∨y)∧(x∨z)"), "x = 1、y = 0、z = 1");
    yes(&field("x∨x=0"));
    no(&field("x∧x=x"), "x = a");
    let m = |row: &str| format!("F=(⦃0,1,a,b⦄) ; {times} ; M=(F,T) ; M⊨{row}");
    yes(&m("x^(4)=x"));
    no(&m("x^(3)=1"), "x = 0");
    let l = |rule: &str, row: &str| format!("L=(⦃p,q,r⦄,{rule}) ; L⊨{row}");
    yes(&l("(x,y)↦x", "x⋆y=x"));
    no(&l("(x,y)↦y", "x⋆y=x"), "x = p、y = q");
    yes(&l("(s,t)↦q", "x⋆y=y⋆x"));
    no(&l("(s,t)↦s", "x⋆y=y⋆x"), "x = p、y = q");
    error(&l("(x,y)↦xy", "x⋆y=x"), "値の無い文字");
    error(&format!("F=(⦃0,1,a,b⦄) ; {times} ; T(a,b)"), "a ⋆_K b");
    error("R=(⦃0,1,2⦄) ; @forall(x∈R) x⊕_(R)x=x", "集合だけの行なので");
}

/// 自分で決める記号 ⊞・⊠
#[test]
fn boxed_signs() {
    let (sum, times) = ("x⊞y=min(1,x+y)", "x⊠y=max(0,x+y-1)");
    value(&format!("{sum} ; 0.25⊞0.5"), 0.75);
    value(&format!("{times} ; 0.75⊠0.5"), 0.25);
    let m = "M=(⦃0,(1/4),(1/2),(3/4),1⦄)";
    yes(&format!("{m} ; {sum} ; @forall(x∈M) @forall(y∈M) (1-((1-x)⊞y))⊞y=max(x,y)"));
    no(&format!("{m} ; {sum} ; @forall(x∈M) x⊞x=x"), "x = 1/4");
    let l = |set: &str, row: &str| format!("{sum} ; {times} ; L=({set},⊠,⊞,x↦1-x,0,1) ; L⊨{row}");
    yes(&l("[0,1]", "x∨¬x=1"));
    no(&l("⦃0,(1/2),1⦄", "x∨x=x"), "x = 1/2");
    yes(&l("⦃0,(1/2),1⦄", "¬(x∧y)=¬x∨¬y"));
    no(&l("⦃0,(1/2),1⦄", "x∧(y∨z)=(x∧y)∨(x∧z)"), "x = 1/2");
    error("0.5⊞0.7", "定義の行");
}
