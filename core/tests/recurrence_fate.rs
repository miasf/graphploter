//! 漸化式 $a_{n+1}=f(a_n)$ の収束・有界・発散と、範囲を書かない番号 $\forall n$

#[path = "common/view.rs"]
mod view;
use view::Sheet;

/// 漸化式の右辺、初項、収束するか、有界か
const FATES: &[(&str, f64, bool, bool)] = &[
    // 線形（一般項の道）
    ("a_(n)/2+1", 0.0, true, true),
    ("2a_(n)", 1.0, false, false),
    ("-a_(n)+1", 0.0, false, true),
    // 初めの項へちょうど戻る
    ("1-1/a_(n)", 3.0, false, true),
    ("a_(n)^2", 1.0, true, true),
    // 縮小写像
    ("sqrt(a_(n)+2)", 1.0, true, true),
    ("cos(a_(n))", 1.0, true, true),
    ("(a_(n)+2/a_(n))/2", 1.0, true, true),
    ("1/(1+a_(n))", 1.0, true, true),
    // 傾きが 1 の行き先へ単調に
    ("a_(n)-a_(n)^2", 0.5, true, true),
    // 2 個・4 個の値を回る
    ("3.2a_(n)(1-a_(n))", 0.3, false, true),
    ("3.5a_(n)(1-a_(n))", 0.3, false, true),
    // 限りなく大きく・小さく
    ("a_(n)^2+1", 1.0, false, false),
    ("-a_(n)^2-1+a_(n)", -1.0, false, false),
];

#[test]
fn fates_right() {
    for (rule, first, converges, bounded) in FATES {
        for (row, truth) in [
            ("a_(n)は収束する", *converges),
            ("a_(n)は発散する", !*converges),
            ("a_(n)は有界", *bounded),
            ("@exists(M) @forall(n∈ℕ) abs(a_(n))<=M", *bounded),
            ("@exists(M) @forall(n) abs(a_(n))<=M", *bounded),
        ] {
            let rule = format!("a_(n+1)={rule}");
            let s = Sheet::new(&[&rule, row]).set("line", true).param("a1", *first);
            let kind = s.kind(1);
            assert!(kind.contains(if truth { "成り立つ（真）" } else { "成り立たない（偽）" }), "{rule}, a_1 = {first}: {row}\n  {kind}");
        }
    }
}

#[test]
fn chaotic_ones_are_bounded_but_undecided() {
    let rows = |row| Sheet::new(&["a_(n+1)=3.9a_(n)(1-a_(n))", row]).set("line", true).param("a1", 0.3).kind(1);
    assert!(rows("a_(n)は有界").contains("成り立つ（真）"));
    let kind = rows("a_(n)は収束する");
    assert!(kind.contains("決められません"), "{kind}");
}

/// 範囲を書かない番号は、負の数・分数を動かない
#[test]
fn a_bare_index_runs_over_whole_numbers() {
    for (rows, truth) in [
        (["a_(n)=1/n", "@forall(n) a_(n)>0"], true),
        (["a_(n)=1/n", "@forall(n) a_(n)<=1"], true),
        (["a_(n)=1/n", "@forall(n) a_(n)<1"], false),
        (["a_(n)=n^2", "@forall(n) a_(n)<a_(n+1)"], true),
        (["a_(n)=n^2", "@exists(n) a_(n)=2"], false),
        (["a_(n)=n^2", "@exists(n) a_(n)=4"], true),
    ] {
        let kind = Sheet::new(&rows).set("line", true).kind(1);
        assert!(kind.contains(if truth { "成り立つ（真）" } else { "成り立たない（偽）" }), "{rows:?}\n  {kind}");
        assert!(kind.contains("n は 1 から"), "{kind}");
    }
}

/// 項の全部が入る区間から決まる大小
#[test]
fn all_terms_on_one_side() {
    for (rule, first, row, truth) in [
        ("cos(a_(n))", 1.0, "@forall(n) a_(n)>0", true),
        ("cos(a_(n))", 1.0, "@forall(n) 1/2<a_(n)", true),
        ("cos(a_(n))", 1.0, "@forall(n) a_(n)<9/10", false),
        ("3.9a_(n)(1-a_(n))", 0.3, "@forall(n) a_(n)<1", true),
        ("3.9a_(n)(1-a_(n))", 0.3, "@forall(n) a_(n)>1/2", false),
        ("1/(1+a_(n))", 1.0, "@forall(n) a_(n)>=2/5", true),
    ] {
        let rule = format!("a_(n+1)={rule}");
        let kind = Sheet::new(&[&rule, row]).set("line", true).param("a1", first).kind(1);
        assert!(kind.contains(if truth { "成り立つ（真）" } else { "成り立たない（偽）" }), "{rule}: {row}\n  {kind}");
    }
}
