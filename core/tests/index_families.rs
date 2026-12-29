//! 文書 42 の ST2: 添字の付いた集合の族。答えは手計算。
//!
//! 行は計算エンジンの文。`定義 ; 定義 ; 見る行`（`a=2` の形はスライダー）
#[path = "common/sets.rs"]
mod sets;

use sets::Sets;

fn ctx(text: &str) -> (Sets, String) {
    let mut parts: Vec<&str> = text.split(" ; ").collect();
    let row = parts.pop().unwrap().to_string();
    let mut c = Sets::new().set("line=true");
    for p in parts {
        c = match p.split_once('=').filter(|(n, _)| n.trim().chars().all(char::is_alphanumeric)).and_then(|(n, v)| Some((n.trim(), v.trim().parse::<f64>().ok()?))) {
            Some((n, v)) => c.slider(n, v),
            None => c.def(p),
        };
    }
    (c, row)
}

/// 種類の文と、図の注（誤りなら、その文）
fn whole(text: &str) -> String {
    let (c, row) = ctx(text);
    match c.plot(&row) {
        Err(e) => format!("誤り: {e}"),
        Ok(p) => {
            let notes = if let graph_core::equation::Plot::Scene(s) = &p { s.notes.join(" ／ ") } else { String::new() };
            format!("{} ／ {notes}", c.read(&row).unwrap_or_default())
        }
    }
}

#[track_caller]
fn truths(rows: &[(&str, bool)]) {
    let wrong: Vec<String> = rows
        .iter()
        .filter_map(|(row, want)| {
            let got = whole(row);
            (!got.starts_with(if *want { "成り立つ（真）" } else { "成り立たない（偽）" })).then(|| format!("{row}\n    答え {want}、判定 {got}"))
        })
        .collect();
    assert!(wrong.is_empty(), "{} 個が違う:\n{}", wrong.len(), wrong.join("\n"));
}

#[track_caller]
fn says(rows: &[(&str, &[&str], &[&str])]) {
    let mut wrong = Vec::new();
    for (row, want, never) in rows {
        let got = whole(row);
        wrong.extend(want.iter().filter(|w| !got.contains(**w)).map(|w| format!("{row}\n    「{w}」が無い: {got}")));
        wrong.extend(never.iter().filter(|w| got.contains(**w)).map(|w| format!("{row}\n    「{w}」がある: {got}")));
    }
    assert!(wrong.is_empty(), "{} 個が違う:\n{}", wrong.len(), wrong.join("\n"));
}

const I: &str = "I=(⦃1,2,3⦄) ; A_(i)=⦃i,i+1⦄";

#[test]
fn empty_index_sets() {
    let no: &[&str] = &[];
    says(&[
        ("A_(i)=⦃i,i+1⦄ ; @bigcup(i; i∈∅) A_(i)", &["空集合"], no),
        ("I=∅ ; A_(i)=⦃i,i+1⦄ ; @bigcup(i; i∈I) A_(i)", &["空集合"], no),
        // 外の集合が無ければ、⋂ は決まらない（ℝ と黙って答えない）
        ("A_(i)=⦃i,i+1⦄ ; @bigcap(i; i∈∅) A_(i)", &["誤り", "添字の集合が空"], &["像集合"]),
        ("I=∅ ; A_(i)=⦃i,i+1⦄ ; @bigcap(i; i∈I) A_(i)", &["誤り", "添字の集合が空"], no),
        ("I=∅ ; X=(⦃1,2,3⦄) ; A_(i)=⦃i,i+1⦄ ; X∩@bigcap(i; i∈I) A_(i)", &["3 個", "1, 2, 3"], &["誤り"]),
    ]);
    truths(&[
        ("I=∅ ; X=(⦃1,2,3⦄) ; A_(i)=⦃i,i+1⦄ ; X∩@bigcap(i; i∈I) A_(i)=X", true),
        ("I=∅ ; X=(⦃1,2,3⦄) ; A_(i)=⦃i,i+1⦄ ; X∩@bigcap(i; i∈I) A_(i)=∅", false),
    ]);
}

/// 集合の集合の和と共通部分
#[test]
fn unions_of_collections() {
    let t = "T=⦃∅,⦃1⦄,⦃1,2⦄,⦃1,2,3⦄⦄";
    says(&[
        ("{cal_A}=⦃⦃1,2⦄,⦃2,3⦄⦄ ; @cupof {cal_A}", &["有限集合（3 個: 1, 2, 3）"], &["集合の集合"]),
        ("{cal_A}=⦃⦃1,2⦄,⦃2,3⦄⦄ ; @capof {cal_A}", &["有限集合（1 個: 2）"], &["集合の集合"]),
        (&format!("{t} ; x=2 ; @capof ⦃U∣(U∈T)∧(x∈U)⦄"), &["有限集合（2 個: 1, 2）"], &["誤り"]),
        (&format!("{t} ; @capof ⦃U∣(U∈T)∧(5∈U)⦄"), &["誤り", "決まりません"], &[]),
    ]);
    truths(&[
        (&format!("{t} ; @capof ⦃U∣(U∈T)∧(3∈U)⦄=⦃1,2,3⦄"), true),
        (&format!("{t} ; @capof ⦃U∣(U∈T)∧(3∈U)⦄=⦃1,2⦄"), false),
        ("{cal_A}=⦃⦃1,2⦄,⦃2,3⦄⦄ ; @cupof {cal_A}=⦃1,2,3⦄", true),
        ("{cal_A}=⦃⦃1,2⦄,⦃2,3⦄⦄ ; 1∈@capof {cal_A}", false),
    ]);
}

/// 2 重の添字: A_{m,n} = [0, m/n]
#[test]
fn two_indices() {
    let a = "A_(m,n)=([0,((m)/(n))])";
    truths(&[
        (&format!("{a} ; @bigcup(m; 1<=m<=3) @bigcup(n; 1<=n<=2) A_(m,n)=[0,3]"), true),
        (&format!("{a} ; @bigcap(m; 1<=m<=3) @bigcap(n; 1<=n<=2) A_(m,n)=[0,1/2]"), true),
        (&format!("{a} ; @bigcap(m; 1<=m<=3) @bigcup(n; 1<=n<=2) A_(m,n)=[0,1]"), true),
        (&format!("{a} ; @bigcap(m; 1<=m<=3) @bigcup(n; 1<=n<=2) A_(m,n)=[0,2]"), false),
        // ⋃ₙ[0, m/n] = [0, m]、⋂ₘ[0, m] = [0, 1]
        (&format!("{a} ; @bigcap(m; 1<=m<=∞) @bigcup(n; 1<=n<=∞) A_(m,n)=[0,1]"), true),
        (&format!("{a} ; @bigcap(m; 1<=m<=∞) @bigcup(n; 1<=n<=∞) A_(m,n)=⦃0⦄"), false),
        // ⋂ₙ[0, m/n] = {0}
        (&format!("{a} ; @bigcup(m; 1<=m<=∞) @bigcap(n; 1<=n<=∞) A_(m,n)=⦃0⦄"), true),
        (&format!("{a} ; @bigcup(m; 1<=m<=∞) @bigcap(n; 1<=n<=∞) A_(m,n)=[0,1]"), false),
        // 有限の外側と、終わりの無い内側: ⋃ₙ[0, m − 1/n] = [0, m)
        ("B_(m,n)=([0,m-1/n]) ; @bigcup(m; 1<=m<=2) @bigcup(n; 1<=n<=∞) B_(m,n)=[0,2)", true),
        ("B_(m,n)=([0,m-1/n]) ; @bigcup(m; 1<=m<=2) @bigcup(n; 1<=n<=∞) B_(m,n)=[0,2]", false),
        // 並べた集合の族
        ("C_(m,n)=⦃m,n⦄ ; @bigcup(m; 1<=m<=2) @bigcap(n; 1<=n<=3) C_(m,n)=⦃1,2⦄", true),
        ("C_(m,n)=⦃m,n⦄ ; @bigcap(m; 1<=m<=2) @bigcup(n; 1<=n<=3) C_(m,n)=⦃1,2,3⦄", true),
        ("C_(m,n)=⦃m,n⦄ ; @bigcap(m; 1<=m<=2) @bigcup(n; 1<=n<=3) C_(m,n)=⦃1,2⦄", false),
    ]);
    // 端が単調でない族は、断る
    let e = whole("D_(m,n)=([0,m+(-1)^(n)]) ; @bigcap(m; 1<=m<=∞) @bigcup(n; 1<=n<=∞) D_(m,n)");
    assert!(e.starts_with("誤り") && e.contains("単調な分数式"), "{e}");
}

#[test]
fn disjoint_families_covers_and_partitions() {
    let b = "I=(⦃1,2,3⦄) ; B_(i)=⦃2i,2i+1⦄";
    let pair = |a: &str| format!("@forall(i∈I) @forall(j∈I) i≠j⇒{a}_(i)∩{a}_(j)=∅");
    truths(&[
        (&format!("{I} ; {}", pair("A")), false),
        (&format!("{b} ; {}", pair("B")), true),
        (&format!("{b} ; i≠j⇒B_(i)∩B_(j)=∅"), true),
        (&format!("{I} ; i≠j⇒A_(i)∩A_(j)=∅"), false),
        // 被覆
        (&format!("{I} ; X=(⦃1,2,3,4⦄) ; X⊆@bigcup(i; i∈I) A_(i)"), true),
        (&format!("{I} ; X=(⦃1,2,3,4,5⦄) ; X⊆@bigcup(i; i∈I) A_(i)"), false),
        (&format!("{I} ; X=(⦃1,2,3,4⦄) ; @bigcup(i; i∈I) A_(i)=X"), true),
        (&format!("{I} ; X=(⦃1,2,3,4,5⦄) ; @bigcup(i; i∈I) A_(i)=X"), false),
        // 分割: 被覆で、互いに素
        (&format!("{b} ; X=(⦃2,3,4,5,6,7⦄) ; (@bigcup(i; i∈I) B_(i)=X)∧(@forall(i∈I) @forall(j∈I) i≠j⇒B_(i)∩B_(j)=∅)"), true),
        (&format!("{I} ; X=(⦃1,2,3,4⦄) ; (@bigcup(i; i∈I) A_(i)=X)∧(@forall(i∈I) @forall(j∈I) i≠j⇒A_(i)∩A_(j)=∅)"), false),
        // 終わりの無い添字
        ("A_(n)=[n,n+1) ; @forall(m∈ℕ) @forall(n∈ℕ) m≠n⇒A_(m)∩A_(n)=∅", true),
        ("A_(n)=[n,n+1) ; @forall(m∈ℤ) @forall(n∈ℤ) m≠n⇒A_(m)∩A_(n)=∅", true),
        ("A_(n)=([n,n+1]) ; @forall(m∈ℕ) @forall(n∈ℕ) m≠n⇒A_(m)∩A_(n)=∅", false),
        ("A_(n)=(1/(n+1),1/n] ; @forall(m∈ℕ) @forall(n∈ℕ) m≠n⇒A_(m)∩A_(n)=∅", true),
        ("A_(n)=([1/(n+1),1/n]) ; @forall(m∈ℕ) @forall(n∈ℕ) m≠n⇒A_(m)∩A_(n)=∅", false),
        ("A_(n)=[n,n+2) ; @forall(m∈ℕ) @forall(n∈ℕ) m≠n⇒A_(m)∩A_(n)=∅", false),
        // ほかの文: 増える族・どの 2 つも交わる
        ("I=(⦃1,2,3⦄) ; C_(i)=([0,i]) ; @forall(i∈I) @forall(j∈I) i<j⇒C_(i)⊆C_(j)", true),
        ("I=(⦃1,2,3⦄) ; C_(i)=([0,i]) ; @forall(i∈I) @forall(j∈I) C_(i)⊆C_(j)", false),
        (&format!("{I} ; @exists(i∈I) @exists(j∈I) i≠j∧A_(i)∩A_(j)=∅"), true),
    ]);
    says(&[
        (&format!("{I} ; {}", pair("A")), &["反例: i = 1、j = 2", "交わりは {2}"], &[]),
        ("A_(n)=([n,n+1]) ; @forall(m∈ℕ) @forall(n∈ℕ) m≠n⇒A_(m)∩A_(n)=∅", &["反例: m = 1、n = 2"], &[]),
        (&format!("{b} ; i≠j⇒B_(i)∩B_(j)=∅"), &["I のすべての元を動く"], &[]),
        // 20 個より先で初めて重なる族を、真と言わない
        ("A_(n)=[n,n+1+floor(n/20)) ; @forall(m∈ℕ) @forall(n∈ℕ) m≠n⇒A_(m)∩A_(n)=∅", &["決められません"], &["成り立つ（真）"]),
    ]);
}

/// ド・モルガンと、像・逆像の決まり
#[test]
fn laws_of_families() {
    let own = "f(x)=x^(2) ; I=(⦃1,2⦄) ; A_(i)=⦃i,-1⦄ ; X=(⦃-1,0,1,2,3⦄)";
    truths(&[
        (&format!("{own} ; (@bigcup(i; i∈I) A_(i))^(c)=@bigcap(i; i∈I) A_(i)^(c)"), true),
        (&format!("{own} ; (@bigcap(i; i∈I) A_(i))^(c)=@bigcup(i; i∈I) A_(i)^(c)"), true),
        (&format!("{own} ; (@bigcup(i; i∈I) A_(i))^(c)=@bigcup(i; i∈I) A_(i)^(c)"), false),
        (&format!("{own} ; X∖@bigcup(i; i∈I) A_(i)=@bigcap(i; i∈I) (X∖A_(i))"), true),
        (&format!("{own} ; X∖@bigcap(i; i∈I) A_(i)=@bigcup(i; i∈I) (X∖A_(i))"), true),
        (&format!("{own} ; X∖@bigcup(i; i∈I) A_(i)=@bigcup(i; i∈I) (X∖A_(i))"), false),
        (&format!("{own} ; f^(-1)(@bigcup(i; i∈I) A_(i))=@bigcup(i; i∈I) f^(-1)(A_(i))"), true),
        (&format!("{own} ; f^(-1)(@bigcap(i; i∈I) A_(i))=@bigcap(i; i∈I) f^(-1)(A_(i))"), true),
        (&format!("{own} ; f^(-1)(@bigcup(i; i∈I) A_(i))=@bigcap(i; i∈I) f^(-1)(A_(i))"), false),
        (&format!("{own} ; f(@bigcup(i; i∈I) A_(i))=@bigcup(i; i∈I) f(A_(i))"), true),
        // f({1,−1} ∩ {2,−1}) = {1}、f({1,−1}) ∩ f({2,−1}) = {1} ∩ {4,1} = {1}: この族では等しい
        (&format!("{own} ; f(@bigcap(i; i∈I) A_(i))=@bigcap(i; i∈I) f(A_(i))"), true),
        // A_1 = {1}・A_2 = {−1} なら、∅ と {1}
        ("f(x)=x^(2) ; I=(⦃1,2⦄) ; A_(i)=⦃3-2i⦄ ; f(@bigcap(i; i∈I) A_(i))=@bigcap(i; i∈I) f(A_(i))", false),
        ("f(x)=x^(2) ; I=(⦃1,2⦄) ; A_(i)=⦃3-2i⦄ ; f(@bigcap(i; i∈I) A_(i))⊆@bigcap(i; i∈I) f(A_(i))", true),
        ("f(x)=x^(2) ; I=(⦃1,2⦄) ; A_(i)=⦃3-2i⦄ ; @bigcap(i; i∈I) f(A_(i))⊆f(@bigcap(i; i∈I) A_(i))", false),
        ("I=(⦃1,2,3⦄) ; A_(i)=[i,i+1/2) ; [0,5]∖@bigcup(i; i∈I) A_(i)=@bigcap(i; i∈I) ([0,5]∖A_(i))", true),
        ("I=(⦃1,2,3⦄) ; A_(i)=[i,i+1/2) ; [0,5]∖@bigcup(i; i∈I) A_(i)=@bigcap(i; i∈I) ([0,4]∖A_(i))", false),
        // 向きを変えた偽の式を、「どの族でも」と言わない
        (&format!("{own} ; (@bigcap(i; i∈I) A_(i))^(c)=@bigcap(i; i∈I) A_(i)^(c)"), false),
        (&format!("{own} ; X∖@bigcap(i; i∈I) A_(i)=@bigcap(i; i∈I) (X∖A_(i))"), false),
        (&format!("{own} ; X∪@bigcup(i; i∈I) A_(i)=@bigcup(i; i∈I) (X∩A_(i))"), false),
        (&format!("{own} ; f^(-1)(@bigcap(i; i∈I) A_(i))=@bigcup(i; i∈I) f^(-1)(A_(i))"), false),
        (&format!("{own} ; f(@bigcup(i; i∈I) A_(i))=@bigcap(i; i∈I) f(A_(i))"), false),
        // 分配
        (&format!("{own} ; X∩@bigcup(i; i∈I) A_(i)=@bigcup(i; i∈I) (X∩A_(i))"), true),
        (&format!("{own} ; X∪@bigcap(i; i∈I) A_(i)=@bigcap(i; i∈I) (X∪A_(i))"), true),
    ]);
    says(&[
        (&format!("{own} ; X∖@bigcup(i; i∈I) A_(i)=@bigcap(i; i∈I) (X∖A_(i))"), &["どの族でも"], &["書いてある族"]),
        (&format!("{own} ; f^(-1)(@bigcup(i; i∈I) A_(i))=@bigcup(i; i∈I) f^(-1)(A_(i))"), &["どの族でも"], &[]),
        (&format!("{own} ; f(@bigcup(i; i∈I) A_(i))=@bigcup(i; i∈I) f(A_(i))"), &["どの族でも"], &[]),
        // この族で等しいだけ
        (&format!("{own} ; f(@bigcap(i; i∈I) A_(i))=@bigcap(i; i∈I) f(A_(i))"), &["書いてある族についての答え"], &["どの族でも"]),
    ]);
}

/// 上極限・下極限（下を省いた形は、画面が n → ∞ にして送る）
#[test]
fn upper_and_lower_limits() {
    let s = Sets::new().set("line=true").def("A_(n)=([0,2+(-1)^(n)])");
    // 奇数番目は [0, 1]、偶数番目は [0, 3]
    s.member("@limsup(n,∞) A_(n)", &[0.0, 0.5, 1.0, 2.0, 3.0], &[-0.5, 3.5]);
    s.member("@liminf(n,∞) A_(n)", &[0.0, 0.5, 1.0], &[-0.5, 1.5, 3.0]);
}

/// 1 重の族の行は、今までの道のまま
#[test]
fn single_families_keep_their_answers() {
    truths(&[
        ("A_(n)=([0,1/n]) ; @bigcap(n; n∈ℕ) A_(n)=⦃0⦄", true),
        ("A_(n)=([1/n,2]) ; @bigcup(n; n∈ℕ) A_(n)=(0,2]", true),
        ("A_(n)=([1/n,2]) ; @bigcup(n; n∈ℕ) A_(n)=[0,2]", false),
        ("A_(n)=[n,n+1) ; @bigcup(n; n∈ℤ) A_(n)=ℝ", true),
    ]);
    says(&[
        (&format!("{I} ; @bigcup(i; i∈I) A_(i)"), &["有限集合（4 個: 1, 2, 3, 4）"], &[]),
        // 長さの中の ⋃・条件で書いた集合の 2 重の ⋃・集合の段の文は、書き並べない
        ("{lambda} ( @bigcup(k; 1<=k<=3) (k,k+1/2))", &["z ="], &["誤り"]),
        ("⦃x∣@bigcap(n; 1<=n<=2) @bigcup(k; 0<=k<=2) (k/n<=x<=(k+1)/n)⦄", &["集合"], &["誤り"]),
        ("@bigcup(j; 0<=j<=2) @bigcup(k; 1<=k<=2) ⦃(j+t,kt)∣0<=t<=1⦄", &["曲線の族（6 本）"], &[]),
        ("V_(0)=∅ ; V_(n+1)={cal_P}(V_(n)) ; n=3 ; @forall(y∈V_(n)) y⊆V_(n)", &["成り立つ（真）"], &[]),
    ]);
}
