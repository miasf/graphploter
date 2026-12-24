//! 集合の代数・ブール環・イデアル・商・準同型・表現（文書 32 の BA6）。答えは手で計算したもの。
//! 短い書き方と、定義をそのまま書いた行が同じ答えになることを、いつも対で見る（LaTeX からの対は `boolean_pairs.rs`）
#[path = "common/sets.rs"]
mod sets;

use sets::Sets;

/// `定義 ; 定義 ; 見る行`。`a=0.5` の形はスライダー。`line`: 新しく打った行の印
fn rows(text: &str, line: bool) -> (Sets, String) {
    let mut parts: Vec<&str> = text.split(" ; ").collect();
    let row = parts.pop().unwrap().to_string();
    let mut c = if line { Sets::new().set("line=true") } else { Sets::new() };
    for p in parts {
        c = match p.split_once('=').and_then(|(n, v)| Some((n.trim(), v.trim().parse::<f64>().ok()?))).filter(|(n, _)| n.chars().all(char::is_alphanumeric)) {
            Some((n, v)) => c.slider(n, v),
            None => c.def(p),
        };
    }
    (c.def(&row), row)
}

#[track_caller]
fn kind(text: &str) -> String {
    let (c, row) = rows(text, true);
    let new = c.read(&row).unwrap_or_else(|e| panic!("{text}: {e}"));
    let (c, row) = rows(text, false);
    let old = c.read(&row).unwrap_or_else(|e| panic!("{text}（保存した行）: {e}"));
    assert_eq!(new, old, "{text}: 新しい行と保存した行で違う");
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
    for line in [true, false] {
        let (c, row) = rows(text, line);
        let e = c.error(&row);
        assert!(e.contains(shown), "{text}: {e}");
    }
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

/// 種類の文に `shown` がある
#[track_caller]
fn says(text: &str, shown: &str) {
    let k = kind(text);
    assert!(k.contains(shown), "{text}: {k}（{shown} のはず）");
}

/// 部分集合を動く ∀ の頭
fn all(letters: &str, set: &str) -> String {
    letters.chars().map(|c| format!("@forall({c}∈{{cal_P}} ({set})) ")).collect()
}

// ---------------------------------------------------------------------------
// 集合を引数に取る関数の値を、文の中で集合として読む（前からの誤りの直し）
// ---------------------------------------------------------------------------

/// $h(S)=S\cap T$ は ∪・∩ を保ち、$h(S)=S\cup T$ は ∅ を保たない
#[test]
fn functions_of_sets_in_statements() {
    let ab = all("AB", "⦃1,2,3⦄");
    yes(&format!("h(S)=S∩⦃1,2⦄ ; {ab}h(A∪B)=h(A)∪h(B)"));
    yes(&format!("h(S)=S∩⦃1,2⦄ ; {ab}h(A∩B)=h(A)∩h(B)"));
    // 定義をそのまま書いた行
    yes(&format!("{ab}(A∪B)∩⦃1,2⦄=(A∩⦃1,2⦄)∪(B∩⦃1,2⦄)"));
    no(&format!("{ab}(A∩B)∪⦃3⦄=(A∩⦃3⦄)∪(B∩⦃1,2⦄)"), "A = ∅、B = ∅");
    // 名前と元を変えて。f(U)=U△{2}: U = ∅、V = {2} で、左は {2}、右は ∅
    no("a=2 ; f(X)=X△⦃a⦄ ; @forall(U∈{cal_P} (⦃1,2,3⦄)) @forall(V∈{cal_P} (⦃1,2,3⦄)) f(U∩V)=f(U)∩f(V)", "U = ∅、V = {2}");
    yes("T=(⦃4,5⦄) ; h(S)=S∩T ; @forall(X∈{cal_P} (⦃3,4,5,6⦄)) h(h(X))=h(X)");
    // 引数が 2 つ・入れ子
    yes(&format!("h(S,T)=(S∪T)∖(S∩T) ; {ab}h(A,B)=A△B"));
    no(&format!("h(S,T)=(S∪T)∖(S∩T) ; {ab}h(A,B)=A∪B"), "A = {1}、B = {1}");
}

/// $h(\varnothing)=\varnothing$ など、関数の値と集合の等式・包含・所属
#[test]
fn values_of_functions_of_sets() {
    no("h(S)=S∪⦃3⦄ ; h(∅)=∅", "3 は左にあって右にありません");
    yes("h(S)=S∪⦃3⦄ ; h(∅)= @fracpart(3)");
    yes("h(S)=S∩⦃1,2⦄ ; h(∅)=∅");
    yes("h(S)=S∪⦃3⦄ ; h(⦃1⦄)=⦃1,3⦄");
    no("h(S)=S∪⦃3⦄ ; h(⦃1⦄)=⦃1,4⦄", "3 は左にあって右にありません");
    yes("h(S)=S∪⦃3⦄ ; h(⦃1⦄)⊆⦃1,3,5⦄");
    yes("h(S)=S∪⦃3⦄ ; 3∈h( @fracpart(1) )");
    no("h(S)=S∪⦃3⦄ ; 2∈h( @fracpart(1) )", "");
    yes("A=(⦃1,2,3⦄) ; c(S)=A∖S ; c(c(⦃1⦄))=⦃1⦄");
    no("A=(⦃1,2,3⦄) ; c(S)=A∖S ; c(⦃1,2⦄)=⦃2⦄", "3 は左にあって右にありません");
    yes("h(S)=S∩⦃1,2⦄ ; k(S)=h(S)∪⦃9⦄ ; k(⦃1,3⦄)=⦃1,9⦄");
    yes("h(S)=S∩[0,1] ; h([0,3])=[0,1]");
    no("h(S)=S∩[0,1] ; h([0,3])=[0,2]", "");
    // 値だけの行は、点の図
    for text in ["h(S)=S∪⦃3⦄ ; h(∅)", "h(S)=S∩⦃3⦄ ; h(⦃1,3⦄)"] {
        for line in [true, false] {
            let (c, row) = rows(text, line);
            assert_eq!(c.shape(&row).points, vec![[3.0, 0.0, 0.0]], "{text}");
        }
    }
}

/// 数を引数に取り、値が集合の関数。$a(x)$ は $x$ を割る素数の全部
#[test]
fn set_valued_functions_of_numbers() {
    let a = "D=(⦃1,2,3,5,6,10,15,30⦄) ; a(x)=⦃p∣(p∈⦃2,3,5⦄)∧(p∣x)⦄";
    let d = "@forall(x∈D) @forall(y∈D)";
    yes(&format!("{a} ; {d} a( gcd (x,y))=a(x)∩a(y)"));
    yes(&format!("{a} ; {d} a( lcm (x,y))=a(x)∪a(y)"));
    yes(&format!("{a} ; {d} a(x)=a(y)⇒x=y"));
    // 12 の約数では 1 対 1 でない: a(2) = a(4)
    no(&format!("D=(⦃1,2,3,4,6,12⦄) ; a(x)=⦃p∣(p∈⦃2,3⦄)∧(p∣x)⦄ ; {d} a(x)=a(y)⇒x=y"), "x = 2、y = 4");
    // 約数の全部 b(x) は ∩ を保つが、∪ は保たない: b(6) に 6 が入る
    yes(&format!("D=(⦃1,2,3,4,6,12⦄) ; b(x)=⦃d∣(d∈D)∧(d∣x)⦄ ; {d} b( gcd (x,y))=b(x)∩b(y)"));
    no(&format!("D=(⦃1,2,3,4,6,12⦄) ; b(x)=⦃d∣(d∈D)∧(d∣x)⦄ ; {d} b( lcm (x,y))=b(x)∪b(y)"), "x = 2、y = 3");
    yes(&format!("{a} ; a(6)⊆a(30)"));
    no(&format!("{a} ; a(10)⊆a(6)"), "5 は左にあって右にありません");
}

/// ∃ と、⊆・かつ・ならばの入った文
#[test]
fn other_shapes_of_statements() {
    let c = "A=(⦃1,2,3⦄) ; c(S)=A∖S";
    yes(&format!("{c} ; {}c(X)⊆A∧X∪c(X)=A", all("X", "A")));
    yes(&format!("{c} ; {}X⊆Y⇒c(Y)⊆c(X)", all("XY", "A")));
    no(&format!("{c} ; {}X⊆Y⇒c(X)⊆c(Y)", all("XY", "A")), "X = ∅、Y = {1}");
    let k = kind(&format!("{c} ; @exists(X∈{{cal_P}} (A)) c(X)=⦃2⦄"));
    assert!(k.contains("（真）") && k.contains("X = {1, 3}"), "{k}");
    no(&format!("{c} ; @exists(X∈{{cal_P}} (A)) c(X)=X"), "");
    // 今までの道で答えられる行は、そのまま
    yes("F(x)=⦃y∣0<=y<=x⦄ ; F(3)=[0,3]");
    yes("F(x)=⦃y∣0<=y<=x⦄ ; @forall(x) F(x)⊆F(x+1)");
    // 空の範囲・空集合だけの範囲
    yes("h(S)=S∪⦃3⦄ ; @forall(X∈{cal_P} (∅)) h(X)=⦃3⦄");
}

// ---------------------------------------------------------------------------
// 有限の関係の商（前からの誤りの直し）と、イデアルで割った商の類
// ---------------------------------------------------------------------------

const D4: &str = "D=(⦃1,2,3,4⦄)";
const EVEN: &str = "x∼y⇔ mod (x-y,2)=0";
const D30: &str = "D=(⦃1,2,3,5,6,10,15,30⦄) ; K=(D, gcd , lcm ,x↦((30)/(x)),1,30)";
const P3: &str = "K=( {cal_P} (⦃1,2,3⦄),∩,∪,()^(c),∅,⦃1,2,3⦄)";

/// 商は、類の集まり $\{\{y\in D\mid x\sim y\}\mid x\in D\}$ と同じ
#[test]
fn quotients_by_finite_relations() {
    let two = "（2 個: {1, 3}, {2, 4}）";
    says(&format!("{D4} ; {EVEN} ; D/(∼)"), two);
    says(&format!("{D4} ; {EVEN} ; ⦃⦃y∣(y∈D)∧( mod (x-y,2)=0)⦄∣x∈D⦄"), two);
    says(&format!("{D4} ; R=⦃(x,y)∣((x,y)∈D×D)∧( mod (x-y,2)=0)⦄ ; D/R"), two);
    says(&format!("{D4} ; R=⦃(x,y)∣((x,y)∈D×D)∧( mod (x-y,2)=0)⦄ ; ((D)/(R))"), two);
    says(&format!("{D4} ; p∼q⇔2∣p-q ; D/(∼)"), two);
    says(&format!("{D4} ; a R b⇔abs(a-b)∈⦃0,2⦄ ; D/R"), two);
    says("⦃1,2,3⦄/(∼) ; x∼y⇔x=y ; ⦃1,2,3⦄/(∼)", "（3 個: {1}, {2}, {3}）");
    // 同じ図
    let shape = |t: &str| {
        let (c, row) = rows(t, true);
        c.shape(&row)
    };
    let (a, b) = (shape(&format!("{D4} ; {EVEN} ; D/(∼)")), shape(&format!("{D4} ; {EVEN} ; ⦃⦃y∣(y∈D)∧( mod (x-y,2)=0)⦄∣x∈D⦄")));
    assert!(!a.is_empty() && a.differs(&b).is_none(), "{:?}", a.differs(&b));
    // 個数・所属・等式・名前
    value(&format!("{D4} ; {EVEN} ; {{count}} (D/(∼))"), 2.0);
    value(&format!("{D4} ; {EVEN} ; 10+abs(D/(∼))"), 12.0);
    yes(&format!("{D4} ; {EVEN} ; ⦃1,3⦄∈D/(∼)"));
    no(&format!("{D4} ; {EVEN} ; ⦃1,2⦄∈D/(∼)"), "");
    yes(&format!("{D4} ; {EVEN} ; D/(∼)=⦃⦃2,4⦄,⦃1,3⦄⦄"));
    no(&format!("{D4} ; {EVEN} ; D/(∼)=⦃⦃2,4⦄,⦃1⦄,⦃3⦄⦄"), "");
    yes(&format!("{D4} ; {EVEN} ; Q=D/(∼) ; ⦃2,4⦄∈Q"));
    // スライダーの入った関係: mod 3 なら 3 類
    value(&format!("n=3 ; {D4} ; x∼y⇔ mod (x-y,n)=0 ; {{count}} (D/(∼))"), 3.0);
}

/// 同値関係でなければ、破れた律と元を言う。値だけを使う行も、黙って数を出さない
#[test]
fn relations_that_do_not_divide() {
    error(&format!("{D4} ; x∼y⇔x<=y ; D/(∼)"), "対称律をみたしません（1 と 2 の片方の向きだけ）");
    error(&format!("{D4} ; x∼y⇔abs(x-y)<=1 ; D/(∼)"), "推移律をみたしません（1 と 2、2 と 3 は仲間なのに、1 と 3 は仲間でない）");
    error(&format!("{D4} ; x∼y⇔x+y=4 ; D/(∼)"), "反射律をみたしません（1 が");
    error(&format!("{D4} ; R=(⦃(1,1),(2,2),(3,3)⦄) ; D/R"), "反射律をみたしません（4 が");
    error(&format!("{D4} ; x∼y⇔x<=y ; {{count}} (D/(∼))"), "対称律");
    error(&format!("{D30} ; {{count}} (K/⦃1,2,3⦄)"), "x ⊕ y ∈ {1,2,3} が推移律");
    // 数の集合を割る商は、今までどおり
    says("ℝ/ℤ", "周の長さ 1 の円");
    says("[0,1]/(0∼1)", "周の長さ 1 の円");
}

/// $K/I$ は $x\sim y\iff x\oplus y\in I$ の類。$\{\varnothing,\{2\}\}$ で割ると 4 類、各 2 元
#[test]
fn cosets_of_ideals() {
    let i = "I=(⦃1,2⦄)";
    says(&format!("{D30} ; {i} ; x∼y⇔x⊕_(K)y∈I ; D/(∼)"), "（4 個: {1, 2}, {3, 6}, {5, 10}, {15, 30}）");
    says(&format!("{D30} ; {i} ; x∼y⇔(( lcm (x,y))/( gcd (x,y)))∈I ; D/(∼)"), "（4 個: {1, 2}, {3, 6}, {5, 10}, {15, 30}）");
    yes(&format!("{D30} ; {i} ; x∼y⇔x⊕_(K)y∈I ; K/I=D/(∼)"));
    value(&format!("{D30} ; {i} ; {{count}} (K/I)"), 4.0);
    yes(&format!("{D30} ; ⦃5,10⦄∈K/⦃1,2⦄"));
    no(&format!("{D30} ; ⦃5,15⦄∈K/⦃1,2⦄"), "");
    let j = "I=(⦃∅,⦃2⦄⦄)";
    value(&format!("{P3} ; {j} ; {{count}} (K/I)"), 4.0);
    yes(&format!("{P3} ; {j} ; P= {{cal_P}} (⦃1,2,3⦄) ; X∼Y⇔X△Y∈I ; P/(∼)=K/I"));
    yes(&format!("{P3} ; {j} ; ⦃⦃1⦄,⦃1,2⦄⦄∈K/I"));
    no(&format!("{P3} ; {j} ; ⦃⦃1⦄,⦃1,3⦄⦄∈K/I"), "");
}
