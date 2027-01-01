//! 体の拡大 ℚ(√2)・添加した環 ℤ[i]、その元で決めた写像、行列・集合・関数の間の関係。どれも真と偽を対で（答えは手計算）
#[path = "common/sets.rs"]
mod sets;

use sets::Sets;

fn read(rows: &[&str]) -> String {
    let (row, defs) = rows.split_last().unwrap();
    defs.iter().fold(Sets::new().set("line=true"), |s, d| s.def(d)).read(row).unwrap_or_else(|e| format!("誤り: {e}"))
}

fn all(defs: &[&str], rows: &[(&str, bool)]) {
    for (row, want) in rows {
        let got = read(&[defs, &[*row]].concat());
        assert!(got.contains(if *want { "（真）" } else { "（偽）" }), "{defs:?} のとき {row}: {got}（正しくは {want}）");
    }
}

/// 前は ℚ(√2) を √2 の有理数倍だけと読み、1+√2 を「入らない」と答えていた
#[test]
fn members_of_fields_and_rings() {
    all(&[], &[
        ("1+sqrt(2)∈ℚ(sqrt(2))", true),
        ("(1)/(2)∈ℚ(sqrt(2))", true),
        ("(1)/(1+sqrt(2))∈ℚ(sqrt(2))", true),
        ("sqrt(3)∈ℚ(sqrt(2))", false),
        ("sqrt(3)∉ℚ(sqrt(2))", true),
        ("sqrt(6)∈ℚ(sqrt(2),sqrt(3))", true),
        ("sqrt(5)∈ℚ(sqrt(2),sqrt(3))", false),
        ("1+i∈ℚ(i)", true),
        ("sqrt(2)∈ℚ(i)", false),
        ("pi ∈ℚ(sqrt(2))", false),
        ("4^((1)/(3))∈ℤ @gauss(2^((1)/(3)))", true),
        ("sqrt(2)∈ℚ(2^((1)/(3)))", false),
        ("(1)/(4)∈ℤ @gauss(((1)/(2)))", true),
        ("(1)/(3)∈ℤ @gauss(((1)/(2)))", false),
        ("sqrt(5)∈ℤ @gauss((1+sqrt(5))/(2))", true),
        ("(1+sqrt(5))/(2)∈ℤ @gauss(sqrt(5))", false),
        ("1+sqrt(-5)∈ℤ @gauss(sqrt(-5))", true),
    ]);
    all(&["K=ℚ(sqrt(2))"], &[("1+sqrt(2)∈K", true), ("sqrt(3)∈K", false)]);
    // 数体の次数（2 次に √(2+√2) を添えると 4 次）
    assert!(read(&["sqrt(2+sqrt(2))∈ℚ(sqrt(2))"]).contains("偽"));
}

#[test]
fn degrees_and_equal_fields() {
    all(&[], &[
        ("ℚ(sqrt(2)+sqrt(3))=ℚ(sqrt(2),sqrt(3))", true),
        ("ℚ(sqrt(2))=ℚ(sqrt(3))", false),
        ("ℚ(sqrt(2))⊂ℚ(sqrt(2),sqrt(3))", true),
        ("ℚ(sqrt(2),sqrt(3))⊆ℚ(sqrt(2))", false),
        ("ℚ(sqrt(2))⊂ℝ", true),
        ("ℚ(i)⊂ℝ", false),
        ("ℚ(e^(2 pi i/3))=ℚ(sqrt(-3))", true),
        ("[ℚ(sqrt(2),sqrt(3)):ℚ]=4", true),
        ("[ℚ(2^((1)/(3))):ℚ]=2", false),
    ]);
    all(&["K=ℚ(sqrt(2))", "L=ℚ(sqrt(2),sqrt(3))"], &[("[L:K][K:ℚ]=[L:ℚ]", true), ("[L:K]=4", false)]);
    assert!(read(&["ℚ(sqrt(2),sqrt(3))"]).contains("次数 4"));
    assert!(read(&["K=ℚ(sqrt(2))"]).contains("K の定義"));
    // ℚ(1,2) は、今までどおりベクトルの有理数倍
    assert!(!read(&["ℚ(1,2)"]).contains("次数"));
}

/// 元 a+b√2 で決めた写像
#[test]
fn maps_on_elements() {
    all(&["{sigma}(a+b sqrt(2))=a-b sqrt(2)"], &[
        ("{sigma}(3+2 sqrt(2))*(3+2 sqrt(2))=1", true),
        ("{sigma}(sqrt(2))=sqrt(2)", false),
        ("{sigma}({sigma}(1+sqrt(8)))=1+sqrt(8)", true),
        ("@forall(u∈ℚ(sqrt(2))) @forall(v∈ℚ(sqrt(2))) {sigma}(uv)={sigma}(u){sigma}(v)", true),
        ("@forall(u∈ℚ(sqrt(2))) {sigma}(u)=u", false),
    ]);
    // 積を保たない写像
    all(&["{sigma}(a+b sqrt(2))=a+2b sqrt(2)"], &[("@forall(u∈ℚ(sqrt(2))) @forall(v∈ℚ(sqrt(2))) {sigma}(uv)={sigma}(u){sigma}(v)", false), ("@forall(u∈ℚ(sqrt(2))) @forall(v∈ℚ(sqrt(2))) {sigma}(u+v)={sigma}(u)+{sigma}(v)", true)]);
    all(&["N(a+bi)=a^(2)+b^(2)"], &[("N(3+2i)=13", true), ("N(3+2i)=5", false), ("@forall(u∈ℤ @gauss(i)) @forall(v∈ℤ @gauss(i)) N(uv)=N(u)N(v)", true)]);
    all(&["{phi}(a+bi)=⟦a,-b;b,a⟧"], &[("{phi}(1+2i){phi}(3-i)={phi}((1+2i)(3-i))", true), ("{phi}(1+2i){phi}(3-i)={phi}(4+i)", false)]);
    assert!(read(&["{sigma}(a+b sqrt(2))=a-b sqrt(2)", "{sigma}(sqrt(3))"]).contains("決まっていません"));
}

/// 体の元を動く文は、根が入るかで決める
#[test]
fn quantified_elements() {
    all(&[], &[
        ("@exists(u∈ℚ(sqrt(2))) u^(2)=2", true),
        ("@exists(u∈ℚ(sqrt(2))) u^(2)=3", false),
        ("@forall(u∈ℚ(sqrt(2))) u^(2)≠3", true),
        ("@exists(u∈ℚ(sqrt(5))) u^(2)=u+1", true),
        ("@exists(u∈ℤ @gauss(sqrt(5))) u^(2)=u+1", false),
        ("@exists(u∈ℚ(i)) u^(2)=-1", true),
        ("@forall(u∈ℚ(sqrt(2))∖⦃0⦄) @exists(v∈ℚ(sqrt(2))) uv=1", true),
        ("@forall(u∈ℤ @gauss(i)∖⦃0⦄) @exists(v∈ℤ @gauss(i)) uv=1", false),
        ("(1+sqrt(-5))(1-sqrt(-5))=6", true),
        ("(1+sqrt(-5))(1-sqrt(-5))=-4", false),
        ("sqrt(-3)^(2)=-3", true),
        ("sqrt(-3)^(2)=3", false),
    ]);
}

/// 前は「偽（左辺に値がありません）」だった、行列・集合・関数の間の関係
#[test]
fn relations_between_things() {
    let m = ["A=⟦1,2;3,4⟧", "B=⟦-2,0;0,1⟧", "C=⟦1,0;0,1⟧"];
    all(&[&["X∼Y⇔@det X=@det Y"], &m[..]].concat(), &[("A∼B", true), ("A∼C", false), ("@gauss(A)=@gauss(B)", true), ("@gauss(A)≠@gauss(B)", false)]);
    all(&["X∼Y⇔abs(X)=abs(Y)", "A=(⦃1,2⦄)", "B=(⦃3,4⦄)", "C=(⦃5⦄)"], &[("A∼B", true), ("A∼C", false), ("⦃1,2⦄∼⦃3,4⦄", true)]);
    let f = ["p(x)=x^(2)", "q(x)=x", "r(x)=x^(2)+3"];
    all(&[&["f∼g⇔f(1)=g(1)"], &f[..]].concat(), &[("p∼q", true), ("p∼r", false), ("@gauss(p)=@gauss(q)", true)]);
    all(&[&["f∼g⇔f-g∈ℝ"], &f[..]].concat(), &[("p∼r", true), ("p∼q", false), ("@gauss(p)=@gauss(r)", true)]);
    all(&[&["f∼g⇔f'=g'"], &f[..]].concat(), &[("p∼r", true), ("p∼q", false)]);
    all(&f, &[("p<=r", true), ("p<=q", false)]);
    // 同値関係と言えないものは、類の等しさを答えない
    assert!(read(&["f∼g⇔f(1)<g(1)", f[0], f[1], "@gauss(p)=@gauss(q)"]).contains("確かめられません"));
    assert!(read(&["X∼Y⇔abs(X)=abs(Y)", "A=(⦃1,2⦄)", "b=3", "A∼b"]).contains("同じ種類"));
}
