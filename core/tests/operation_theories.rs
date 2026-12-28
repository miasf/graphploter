//! 式で書かない演算（文書 43 の OP3・OP6 の残り）: 値を並べた表・文字の元・集合と行列と関数の台・2 つ以上の演算の公理・
//! ∀a∈G と ∃ と ⇒ の公理・文字の回数の冪・台で決まる記号・閉じていない宣言。答えは手で計算したもの。真と偽を対で
#[path = "common/sets.rs"]
mod sets;

use graph_core::equation::Plot;
use graph_core::scene::Scene;
use sets::Sets;

/// `定義 ; 定義 ; 見る行`。`n=5` の形はスライダー、`:draw=graph` は ⚙
fn rows(text: &str) -> (Sets, String) {
    let mut parts: Vec<&str> = text.split(" ; ").collect();
    let row = parts.pop().unwrap().to_string();
    let mut c = Sets::new().set("line=true");
    for p in parts {
        c = match p.strip_prefix(':') {
            Some(set) => c.set(set),
            None => match p.split_once('=').and_then(|(n, v)| Some((n.trim(), v.trim().parse::<f64>().ok()?))) {
                Some((n, v)) if n.chars().all(char::is_alphanumeric) => c.slider(n, v),
                _ => c.def(p),
            },
        };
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

#[track_caller]
fn scenes(text: &str) -> Vec<Scene> {
    let (c, row) = rows(text);
    let own = match c.plot(&row) {
        Ok(Plot::Scene(s)) => Some(*s),
        Ok(_) => None,
        Err(e) => panic!("{text}: {e}"),
    };
    own.into_iter().chain(c.over(&row)).collect()
}

#[track_caller]
fn note(text: &str, part: &str) {
    let n: Vec<String> = scenes(text).into_iter().flat_map(|s| s.notes).collect();
    assert!(n.iter().any(|n| n.contains(part)), "{text}: 「{part}」が無い: {n:#?}");
}

/// `good` の法則が ○、`bad` の法則が ×
#[track_caller]
fn laws(text: &str, head: &str, good: &[&str], bad: &[&str]) {
    let k = kind(text);
    let n: Vec<String> = scenes(text).into_iter().flat_map(|s| s.notes).collect();
    assert!(k.starts_with(head), "{text}: {k}: {n:#?}");
    for (mark, list) in [("○", good), ("×", bad)] {
        for g in list {
            assert!(n.iter().any(|n| n.starts_with(&format!("{mark} {g}"))), "{text}: {mark} {g} のはず: {n:#?}");
        }
    }
}

const ALL: &[&str] = &["閉じている", "結合", "単位元", "逆元", "交換"];
/// 元 3 個の表（$b=a\star a$）
const THREE: &str = "G=(⦃e,a,b⦄) ; e⋆e=e ; e⋆a=a ; e⋆b=b ; a⋆e=a ; a⋆a=b ; a⋆b=e ; b⋆e=b ; b⋆a=e ; b⋆b=a";

/// 値を 1 つずつ書いた演算: 法則・真偽・表の足りない所
#[test]
fn values_written_one_by_one() {
    laws(&format!("{THREE} ; (G,⋆)"), "可換群", ALL, &[]);
    note(&format!("{THREE} ; (G,⋆)"), "ℤ/3ℤ と同じ形");
    yes(&format!("{THREE} ; (a⋆a)⋆a=e"));
    yes(&format!("{THREE} ; a^(⋆3)=e"));
    no(&format!("{THREE} ; a^(⋆4)=b"));
    no(&format!("{THREE} ; (a⋆a)⋆b=e"));
    yes(&format!("{THREE} ; @forall(x∈G) @forall(y∈G) x⋆y=y⋆x"));
    no(&format!("{THREE} ; @forall(x∈G) x⋆x=e"));
    // 値の行そのもの
    assert!(kind(&format!("{THREE} ; a⋆a=b")).starts_with("演算 ⋆ の表の値: a ⋆ a = b"));
    // 1 行に並べても同じ
    laws("G=(⦃e,a⦄) ; e⋆e=e, e⋆a=a, a⋆e=a, a⋆a=e ; (G,⋆)", "可換群", ALL, &[]);
    // 名前を替え、結合でない表: (q⋆q)⋆q = p⋆q = p、q⋆(q⋆q) = q⋆p = q
    let odd = "S=(⦃p,q⦄) ; p⋆p=p ; p⋆q=p ; q⋆p=q ; q⋆q=p";
    laws(&format!("{odd} ; (S,⋆)"), "構造", &["閉じている"], &["結合", "交換"]);
    no(&format!("{odd} ; (q⋆q)⋆q=q⋆(q⋆q)"));
    yes(&format!("{odd} ; (q⋆q)⋆q=p"));
    // 数の元
    laws("G=(⦃0,1,2⦄) ; 0⋆0=0 ; 0⋆1=1 ; 0⋆2=2 ; 1⋆0=1 ; 1⋆1=2 ; 1⋆2=0 ; 2⋆0=2 ; 2⋆1=0 ; 2⋆2=1 ; (G,⋆)", "可換群", ALL, &[]);
    // 足りない値・2 通りの値
    error("G=(⦃p,q⦄) ; p⋆p=p ; q⋆q=p ; (G,⋆)", "p ⋆ q・q ⋆ p");
    error("G=(⦃p,q⦄) ; p⋆p=p ; q⋆q=p ; p⋆q=q ; q⋆p=q ; q⋆q=q ; p⋆q=q⋆p", "q ⋆ q の値が 2 つ");
}

/// 左上に記号を書いた演算表
#[test]
fn a_table_with_its_sign() {
    let t = "⋆=@optable(e,a;e,e,a;a,a,e)";
    yes(&format!("{t} ; a⋆a=e"));
    no(&format!("{t} ; a⋆a=a"));
    laws(&format!("{t} ; (⦃e,a⦄,⋆)"), "可換群", ALL, &[]);
    let own = "∘= @optable(p,q;p,p,q;q,q,q)";
    yes(&format!("{own} ; (q∘p)∘p=q"));
    no(&format!("{own} ; (q∘p)∘p=p"));
    assert!(kind(&format!("{t} ; {t}")).starts_with("演算 ⋆ の表（元 2 個）"));
    laws("∘=@optable(0,1;0,0,1;1,1,1) ; (⦃0,1⦄,∘)", "構造", &["結合", "単位元 0", "交換"], &["逆元"]);
}

/// 決まりの式があれば、元の文字の行は文
#[test]
fn element_letters_after_a_rule() {
    let g = "G=(⦃a,b,c⦄) ; x⋆y=x";
    yes(&format!("{g} ; a⋆b=a"));
    no(&format!("{g} ; a⋆b=b"));
}

/// 場合分けで決めた演算を、ただの掛け算にしない
#[test]
fn rules_by_cases() {
    let c = "a⋆b= @cases(a, a>b; b, a<=b)";
    yes(&format!("{c} ; 3⋆2=3"));
    no(&format!("{c} ; 3⋆2=6"));
    laws("a⋆b= @cases(a, a>b; b, a<=b) ; G=(⦃1,2,3⦄) ; (G,⋆)", "構造", &["閉じている", "結合", "単位元 1", "交換"], &["逆元"]);
}

/// 集合・行列・複素数・関数を並べた台
#[test]
fn carriers_of_other_things() {
    let s = "A⋆B=(A∪B)∖(A∩B)";
    laws(&format!("S= {{cal_P}} (⦃1,2⦄) ; {s} ; (S,⋆)"), "可換群", ALL, &[]);
    laws("A⋆B=A∖B ; ( {cal_P} (⦃1,2⦄),⋆)", "構造", &["閉じている"], &["結合", "単位元", "交換"]);
    // 行列そのもの・行列の名前。90° 回す R は、4 回で元に戻る
    laws("G=(⦃⟦1,0;0,1⟧ , ⟦0,1;1,0⟧⦄) ; A⋆B=AB ; (G,⋆)", "可換群", ALL, &[]);
    laws("G=(⦃⟦1,0;0,1⟧ , ⟦0,-1;1,0⟧⦄) ; A⋆B=AB ; (G,⋆)", "構造", &[], &["閉じている"]);
    let turns = "E=⟦1,0;0,1⟧ ; R=⟦0,-1;1,0⟧ ; S=⟦-1,0;0,-1⟧ ; T=⟦0,1;-1,0⟧ ; G=(⦃E,R,S,T⦄) ; A⋆B=AB ; (G,⋆)";
    laws(turns, "可換群", ALL, &[]);
    note(turns, "ℤ/4ℤ と同じ形");
    laws("G=(⦃1,-1,i,-i⦄) ; a⋆b=ab ; (G,⋆)", "可換群", ALL, &[]);
    // 1 の 3 乗根
    laws("G=(⦃1,e^(2 pi i/3),e^(4 pi i/3)⦄) ; a⋆b=ab ; (G,⋆)", "可換群", ALL, &[]);
    laws("G=(⦃1, sqrt(2)⦄) ; a⋆b=ab ; (G,⋆)", "構造", &["単位元"], &["閉じている"]);
    laws("S=(⦃f,g⦄) ; f(x)=x ; g(x)=1/x ; (S,∘)", "可換群", ALL, &[]);
    laws("G=(⦃1,i⦄) ; a⋆b=ab ; (G,⋆)", "構造", &["単位元"], &["閉じている"]);
    // 関数の合成: x・−x・1/x・−1/x
    let four = "S=(⦃f,g,h,k⦄) ; f(x)=x ; g(x)=-x ; h(x)=1/x ; k(x)=-1/x ; u⋆v=u(v(x)) ; (S,⋆)";
    laws(four, "可換群", &["閉じている", "結合", "単位元 f"], &[]);
    note(four, "ℤ/2ℤ × ℤ/2ℤ と同じ形");
    laws("S=(⦃f,g⦄) ; f(x)=x ; g(x)=x+1 ; u⋆v=u(v(x)) ; (S,⋆)", "構造", &["単位元 f"], &["閉じている"]);
}

/// 行列の全体と、可逆な行列の全体
#[test]
fn carriers_of_all_matrices() {
    laws("A⋆B=AB ; (M_2(ℝ),⋆)", "構造", &["閉じている", "結合", "単位元 [[1, 0], [0, 1]]"], &["逆元", "交換"]);
    laws("A⋆B=A+B ; (M_2(ℝ),⋆)", "可換群", ALL, &[]);
    laws("A⋆B=AB-BA ; (M_2(ℝ),⋆)", "構造", &["閉じている"], &["結合", "単位元", "交換"]);
    laws("A⋆B=((AB+BA)/(2)) ; (M_2(ℝ),⋆)", "構造", &["閉じている", "単位元 [[1, 0], [0, 1]]", "交換"], &["結合"]);
    laws("A⋆B=AB ; (M_3(ℝ),⋆)", "構造", &["閉じている", "結合", "単位元 I"], &["交換"]);
    laws("A⋆B=A+B ; (M_3(ℝ),⋆)", "構造", &["閉じている", "結合", "単位元 O", "交換"], &[]);
    laws("A⋆B=AB ; (GL_2(ℝ),⋆)", "群", &["閉じている", "結合", "単位元", "逆元"], &["交換"]);
    laws("A⋆B=A+B ; (GL_2(ℝ),⋆)", "構造", &["結合", "交換"], &["閉じている", "単位元"]);
}

/// 4 つの成分の組（四元数の積）・e の字を使った組
#[test]
fn longer_tuples() {
    laws("(a,b,c,d)⋆(p,q,r,s)=(ap-bq-cr-ds,aq+bp+cs-dr,ar-bs+cp+dq,as+br-cq+dp) ; (ℝ^(4),⋆)", "構造", &["閉じている", "結合", "単位元 (1, 0, 0, 0)"], &["逆元", "交換"]);
    laws("(a,b,c)⋆(d,e,f)=(a+d,b+e,c+f+ae) ; (ℝ^(3),⋆)", "群", &["結合", "単位元 (0, 0, 0)", "逆元"], &["交換"]);
    yes("(a,b,c)⋆(d,e,f)=(a+d,b+e,c+f+ae) ; (1,2,3)⋆(4,5,6)=(5,7,14)");
    no("(a,b,c)⋆(d,e,f)=(a+d,b+e,c+f+ae) ; (1,2,3)⋆(4,5,6)=(5,7,9)");
}

/// 名前を付けた区間 $V=(-1,1)$
#[test]
fn a_named_open_interval() {
    laws("V=(-1,1) ; @op(⋆;V×V;V)a⋆b=((a+b)/(1+ab)) ; (V,⋆)", "可換群", ALL, &[]);
    laws("V=(-1,1) ; a⋆b=a+b ; (V,⋆)", "構造", &["結合", "交換"], &["閉じている"]);
    // 保存した行の {0, 1}（同じ字）は、2 元の集合のまま
    laws("B=(0,1) ; x⋆y=mod(x+y,2) ; (B,⋆)", "可換群 (B, ⋆)（元 2 個）", ALL, &[]);
}

/// 同じ記号を 2 つの台で
#[test]
fn one_sign_on_two_carriers() {
    let two = "G=(⦃0,1,2,3⦄) ; H=(⦃1,2,3,4⦄) ; a⋆_(G)b=(a+b)%%4 ; a⋆_(H)b=ab%%5";
    laws(&format!("{two} ; (G,⋆_(G))"), "可換群", ALL, &[]);
    laws(&format!("{two} ; (H,⋆_(H))"), "可換群", ALL, &[]);
    yes(&format!("{two} ; 3⋆_(G)3=2"));
    no(&format!("{two} ; 3⋆_(G)3=3⋆_(H)3"));
    yes(&format!("{two} ; 3⋆_(H)3=4"));
    // 文字の台で決まる: G の 2⋆2 = 0、H の 2⋆2 = 4
    yes(&format!("{two} ; @exists(a∈G) a⋆a=0∧a=2"));
    no(&format!("{two} ; @exists(a∈H) a⋆a=0"));
    error(&format!("{two} ; 3⋆3=2"), "G・H");
    // 準同型 2^x mod 5
    yes(&format!("{two} ; f(x)=2^(x)%%5 ; @forall(a∈G) @forall(b∈G) f(a⋆_(G)b)=f(a)⋆_(H)f(b)"));
    no(&format!("{two} ; f(x)=x+1 ; @forall(a∈G) @forall(b∈G) f(a⋆_(G)b)=f(a)⋆_(H)f(b)"));
}

/// 名前の無い 2 つの演算の組
#[test]
fn two_operations_without_a_name() {
    laws("a⊕b=a+b-1 ; a⊙b=a+b-ab ; (ℤ,⊕,⊙)", "可換環", &["和の結合", "和の単位元 1", "積の単位元 0", "分配"], &["0 以外の逆元"]);
    laws("a⊕b= min (a,b) ; a⊙b=a+b ; (ℝ,⊕,⊙)", "構造", &["和の結合", "分配", "積の単位元 0"], &["和の単位元"]);
}

/// 宣言した台で演算になっているか
#[test]
fn declarations_say_whether_they_are_closed() {
    note("@op(⋆;ℕ×ℕ;ℕ)a⋆b=a-b", "演算になっていません（反例 a = 1, b = 1、1 ⋆ 1 = 0");
    note("@op(⋆;ℤ×ℤ;ℤ)a⋆b=a-b", "演算になっています");
    note("@op(⋆;ℤ×ℤ;ℤ)a⋆b=((a+b)/(2))", "演算になっていません");
    note("@op(⋆;ℝ^(2)×[-∞,∞]×[-∞,∞];ℝ^(2))(a,b)⋆(c,d)=(ac,ad+b)", "(ℝ×ℝ) × (ℝ×ℝ) → ℝ² は演算になっています");
    note("V=(-1,1) ; @op(⋆;V×V;V)a⋆b=((a+b)/(1+ab))", "演算になっています");
    note("V=(-1,1) ; @op(⋆;V×V;V)a⋆b=a+b", "演算になっていません");
    note("G=(⦃0,1,2⦄) ; @op(⊞;G×G;G)a⊞b=(a+b)%%3", "演算になっています");
    error("a⋆b=a+b ; @op(⋆;ℕ×ℕ;ℕ)a⋆b=a-b", "⋆ は、ほかの行で別の決まりに");
    // 台を書いていない・台が決まっていない宣言には、何も言わない
    for t in ["a⋆b=a-b", "@op(⋆;G×G;G)a⋆b=a-b"] {
        assert!(scenes(t).iter().all(|s| s.notes.iter().all(|n| !n.contains("演算になって"))), "{t}");
    }
}

/// 関数の演算: 引数なしの行・合成で書いた決まり・名前の長い関数
#[test]
fn operations_on_functions() {
    let c = "f⋆g=@int(t,0,x)(f(t)g(x-t)) ; u(x)=e^(x) ; v(x)=x";
    assert!(kind(&format!("{c} ; u⋆v")).starts_with("y = f(x"), "{}", kind(&format!("{c} ; u⋆v")));
    let o = "f⋆g=f∘g ; p(x)=x+1 ; q(x)=2x";
    yes(&format!("{o} ; (p⋆q)(3)=7"));
    no(&format!("{o} ; (p⋆q)(3)=8"));
    no(&format!("{o} ; p⋆q=q⋆p"));
    yes("f⋆g=g∘f ; p(x)=x+1 ; q(x)=2x ; (p⋆q)(3)=8");
    let id = "{id} (x)=x ; f⋆g=f(g(x)) ; p(x)=2x+3";
    yes(&format!("{id} ; q(x)=((x-3)/(2)) ; p⋆q= {{id}}"));
    no(&format!("{id} ; q(x)=((x-2)/(2)) ; p⋆q= {{id}}"));
}

const RING: &str = "(a⋆b)⋆c=a⋆(b⋆c) ; a⋆b=b⋆a ; a⋆0=a ; a⋆a^(-1)=0 ; a⋄(b⋆c)=(a⋄b)⋆(a⋄c)";

/// 2 つの演算の公理: 環と束
#[test]
fn axioms_with_two_operations() {
    assert!(kind(RING).starts_with("公理") && kind(RING).contains("⋄ の、⋆ への左からの分配"), "{}", kind(RING));
    yes(&format!("{RING} ; a⋄0=0"));
    yes(&format!("{RING} ; a⋄b^(-1)=(a⋄b)^(-1)"));
    // 右からの分配は、書いていない
    no(&format!("{RING} ; 0⋄a=0"));
    no(&format!("{RING} ; a⋄b=b⋄a"));
    // 吸収の 2 つから、べき等が出る
    let lattice = "a⊔b=b⊔a ; a⊓b=b⊓a ; @law(axiom)a⊔(a⊓b)=a ; @law(axiom)a⊓(a⊔b)=a";
    yes(&format!("{lattice} ; a⊔a=a"));
    yes(&format!("{lattice} ; a⊓a=a"));
    no(&format!("{lattice} ; (a⊔b)⊓b=a"));
    // 吸収が 1 つだけなら出ない
    no("a⊔b=b⊔a ; a⊓b=b⊓a ; @law(axiom)a⊔(a⊓b)=a ; a⊓a=a");
    // 分配・吸収の行は、頭の印が無くても公理。右の分配もあれば、−a の掛け算が出る
    yes("a⊔b=b⊔a ; a⊓b=b⊓a ; a⊔(a⊓b)=a ; a⊓(a⊔b)=a ; a⊔a=a");
    let both = "@op(⊕;R×R;R) ; @op(⊙;R×R;R) ; (a⊕b)⊕c=a⊕(b⊕c) ; a⊕b=b⊕a ; a⊕0=a ; a⊕(-a)=0 ; (a⊙b)⊙c=a⊙(b⊙c) ; a⊙(b⊕c)=(a⊙b)⊕(a⊙c) ; (b⊕c)⊙a=(b⊙a)⊕(c⊙a)";
    yes(&format!("{both} ; 0⊙a=0"));
    yes(&format!("{both} ; (-a)⊙b=-(a⊙b)"));
    yes(&format!("{both} ; (-a)⊙(-b)=a⊙b"));
    no(&format!("{both} ; a⊙b=b⊙a"));
    note(&format!("{both} ; (a⊕b)⊕c=a⊕(b⊕c)"), "公理 7 つを");
    // もとの意味のある ⊕ は、式の無い宣言があるときだけ
    let typed = "@op(⊕;R×R;R) ; (a⊕b)⊕c=a⊕(b⊕c) ; a⊕0=a ; a⊕(-a)=0";
    yes(&format!("{typed} ; 0⊕a=a"));
    yes(&format!("{typed} ; -(-a)=a"));
    no(&format!("{typed} ; a⊕b=b⊕a"));
}

const GROUP: &str = "@op(⋆;G×G;G) ; @forall(a∈G) @forall(b∈G) @forall(c∈G) (a⋆b)⋆c=a⋆(b⋆c) ; @exists(e∈G) @forall(a∈G) a⋆e=e⋆a=a ; @forall(a∈G) @exists(b∈G) a⋆b=e";

/// 教科書の群の定義: ∀a∈G と ∃ で
#[test]
fn quantified_axioms() {
    assert!(kind("@op(⋆;G×G;G) ; @forall(a∈G) @forall(b∈G) @forall(c∈G) (a⋆b)⋆c=a⋆(b⋆c)").contains("結合"));
    note(&format!("{GROUP} ; @forall(a∈G) @forall(b∈G) @forall(c∈G) (a⋆b)⋆c=a⋆(b⋆c)"), "元 1 個なら 1 通り、元 2 個なら 1 通り、元 3 個なら 1 通り、元 4 個なら 2 通り");
    // 右の逆元は、左の逆元でもある
    yes(&format!("{GROUP} ; @forall(a∈G) @exists(b∈G) b⋆a=e"));
    no(&format!("{GROUP} ; @forall(a∈G) @forall(b∈G) a⋆b=b⋆a"));
    // 方程式 a⋆x = b の解
    yes(&format!("{GROUP} ; @forall(a∈G) @forall(b∈G) @exists(x∈G) a⋆x=b"));
    no(&format!("{GROUP} ; @exists(x∈G) @forall(a∈G) a⋆x=x"));
    // 結合だけでは、解があるとは言えない
    no("(a⋆b)⋆c=a⋆(b⋆c) ; @forall(a) @forall(b) @exists(x) a⋆x=b");
}

/// 公理の行は、定義の行として覚える（行を足したとき、画面がほかの公理の行と聞いた文を計算し直す）
#[test]
fn rows_of_axioms_depend_on_each_other() {
    let two = "@op(⊕;R×R;R) ; @op(⊙;R×R;R) ; (a⊕b)⊕c=a⊕(b⊕c) ; a⊙(b⊕c)=(a⊙b)⊕(a⊙c) ; a⊙b=b⊙a";
    let (c, row) = rows(two);
    let used = c.used(&row).unwrap();
    assert!(["⊕", "⊙"].iter().all(|n| used.contains(&n.to_string())), "{used:?}");
}

/// ⇒ と ⇔ のある文
#[test]
fn conditional_statements() {
    let g = "(a⋆b)⋆c=a⋆(b⋆c) ; a⋆e=a ; a⋆a^(-1)=e";
    yes(&format!("{g} ; a⋆b=a⋆c⇒b=c"));
    no("(a⋆b)⋆c=a⋆(b⋆c) ; a⋆e=a ; a⋆b=a⋆c⇒b=c");
    yes(&format!("{g} ; a⋆b=e⇒b=a^(-1)"));
    no(&format!("{g} ; a⋆b=e⇒a=b"));
    yes(&format!("{g} ; a⋆a=a⇒a=e"));
    no("(a⋆b)⋆c=a⋆(b⋆c) ; a⋆e=a ; a⋆a=a⇒a=e");
    yes(&format!("{g} ; a⋆b=b⋆a⇔a^(-1)⋆b^(-1)=b^(-1)⋆a^(-1)"));
    // どの元も 2 回で e なら交換できる（前提の中の ∀）
    yes(&format!("{g} ; ( @forall(a) a⋆a=e)⇒( @forall(a) @forall(b) a⋆b=b⋆a)"));
    no(&format!("{g} ; ( @forall(a) (a⋆a)⋆a=e)⇒( @forall(a) a=e)"));
    // 条件つきの公理: 簡約できる半群で、べき等な元は単位元の働きをする
    let cancel = "(a⋆b)⋆c=a⋆(b⋆c) ; @law(axiom)a⋆b=a⋆c⇒b=c";
    assert!(kind(cancel).contains("左からの簡約"), "{}", kind(cancel));
    no(&format!("{cancel} ; a⋆b=b⋆a"));
}

/// 文字の回数の冪
#[test]
fn powers_with_moving_counts() {
    let s = "a⋆b=a+b+ab";
    let mn = "@forall(m∈ℕ) @forall(n∈ℕ)";
    yes(&format!("{s} ; {mn} 2^(⋆(m+n))=2^(⋆m)⋆2^(⋆n)"));
    yes(&format!("{s} ; {mn} @forall(a) a^(⋆(m+n))=a^(⋆m)⋆a^(⋆n)"));
    yes(&format!("{s} ; {mn} @forall(a) (a^(⋆m))^(⋆n)=a^(⋆(mn))"));
    no(&format!("{s} ; {mn} @forall(a) (a^(⋆m))^(⋆n)=a^(⋆(m+n))"));
    yes(&format!("{s} ; @forall(n∈ℕ) @forall(a) @forall(b) (a⋆b)^(⋆n)=a^(⋆n)⋆b^(⋆n)"));
    // 結合でない演算: (a − 2a) − 2a = −3a、a − 2(a − 2a) = 3a
    no(&format!("a⋆b=a-2b ; {mn} @forall(a) a^(⋆(m+n))=a^(⋆m)⋆a^(⋆n)"));
}

/// 名前の無い組の行の誤りに、内部の名前を出さない
#[test]
fn internal_names_stay_inside() {
    error("G=(⦃1,2⦄) ; (G,∘)", "∘ が決まっていません");
    error("S= ⦃⟦a,0;0,a⟧∣a∈ℝ⦄ ; A⋆B=AB ; (S,⋆)", "行列を条件で書いた集合");
    for t in ["a⋆b=a+b ; S= ⦃(x,y)∣x>0⦄ ; (S,⋆)", "A⋆B=AB ; (⦃1,2⦄,⋆)"] {
        let (c, row) = rows(t);
        if let Err(e) = c.read(&row) {
            assert!(!e.contains("nameless") && !e.contains('ǀ'), "{t}: {e}");
        }
    }
}
