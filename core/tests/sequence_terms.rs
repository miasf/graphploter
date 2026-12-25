//! 決めた数列の項の行 $a_5=32$・$a_5<33$ と、値の決まったスライダーの不等式

#[path = "common/sets.rs"]
mod sets;

use sets::Sets;

/// `a5=1` の形はスライダー、ほかは定義の行
fn sheet(rows: &[&str]) -> Sets {
    rows.iter().fold(Sets::new(), |s, r| match r.split_once('=').and_then(|(n, v)| Some((n, v.parse::<f64>().ok()?))) {
        Some((n, v)) if !n.contains('(') => s.slider(n, v),
        _ => s.def(r),
    })
}

/// 期待: Some(真偽)・None（真偽を言わない）
fn check(rows: &[&str], line: &str, want: Option<bool>) {
    let got = sheet(rows).read(line);
    let text = got.clone().unwrap_or_else(|e| format!("Err: {e}"));
    let said = if text.contains("（真）") { Some(true) } else if text.contains("（偽）") { Some(false) } else { None };
    assert!(got.is_ok() && said == want, "{rows:?} / {line}: {text}（期待 {want:?}）");
}

#[test]
fn a_term_fixed_by_the_rule_is_checked() {
    for (rows, line, want) in [
        (&["a_(n)=2^n"][..], "a_5=32", true),
        (&["a_(n)=2^n"], "a_5=31", false),
        (&["a_(n)=2^n", "a5=31"], "a_5=31", false),
        (&["a_(n)=1/n"], "a_3=1/3", true),
        (&["a_(n)=1/n"], "a_3=1/4", false),
        (&["a_(n+1)=2a_(n)+1", "a1=1"], "a_5=31", true),
        (&["a_(n+1)=2a_(n)+1", "a1=1"], "a_5=30", false),
        (&["F_(n+2)=F_(n+1)+F_(n)", "F0=0", "F1=1"], "F_10=55", true),
        (&["F_(n+2)=F_(n+1)+F_(n)", "F0=0", "F1=1"], "F_10=54", false),
        (&["X_(k)= @sum(n,0,3) i^(kn)"], "X_4=4", true),
        (&["X_(k)= @sum(n,0,3) i^(kn)"], "X_4=0", false),
        (&["a_(n)=2^n"], "a_5<33", true),
        (&["a_(n)=2^n"], "a_5<=31", false),
        (&["a_(n)=2^n"], "a_2<a_3", true),
        (&["a_(n)=2^n"], "a_3<a_2", false),
        (&["a_(n)=2^n"], "a_5≠32", false),
        (&["a_(n)=2^n"], "a_5≠31", true),
    ] {
        check(rows, line, Some(want));
    }
}

/// 初項は、式から決まらない。真偽を言わずに、今までどおり値を決める行
#[test]
fn first_terms_stay_definitions() {
    for (rows, line) in [
        (&["a_(n+1)=2a_(n)+1"][..], "a_1=1"),
        (&["a_(n+1)=2a_(n)+1"], "a_0=1"),
        (&["a_(n+1)=2n+1"], "a_1=5"),
        (&["a_(n+1)=n"], "a_0=1"),
        (&["F_(n+2)=F_(n+1)+F_(n)", "F0=0"], "F_1=1"),
        (&["a_(n)=1/n"], "a_0=1"),
        (&[], "a_5=3"),
    ] {
        check(rows, line, None);
    }
}

/// 書いた行の値が勝つのは、今までどおり
#[test]
fn a_written_term_still_wins() {
    let v = sheet(&["a_(n)=2^n", "a0=5"]).mesh("@sum(n,0,2) a_(n)").values();
    assert_eq!(v[5], 11.0);
}

#[test]
fn a_slider_alone_on_the_left() {
    check(&["a=2"], "a<5", Some(true));
    check(&["a=2"], "a>=3", Some(false));
    check(&["a=2"], "a≠2", Some(false));
    // 決めていない名前は、今までどおり断る
    assert!(sheet(&[]).read("b<5").is_err());
}
