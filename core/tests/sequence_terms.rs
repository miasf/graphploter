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
    // 決めていない名前の範囲だけの行は、真偽でなく宣言（high_rows/ranges.rs）
    assert!(sheet(&[]).read("b<5").unwrap().starts_with("b の範囲の宣言"));
}

/// 番号ごとに決めた係数 c_0 = 1・c_1 = 3・c_{-1} = 2 は、数列の式が無くても Σ・Π の中の c_n（前は「c が定義されていません」）
#[test]
fn coefficients_written_one_by_one() {
    let laurent = &["c_neg1=2", "c0=1", "c1=3", "f(z)=@sum(n,-1,1) c_(n)z^(n)"][..];
    for (rows, line, want) in [
        (&["c0=1", "c1=3"][..], "@sum(n,0,1) c_(n)2^(n)", [7.0, 0.0]),
        (&["c0=1", "c1=3", "c=9"], "@sum(n,0,1) c_(n)", [4.0, 0.0]),
        (&["a1=1", "b1=2", "a2=3", "b2=4"], "@sum(i,1,2) a_(i)b_(i)", [14.0, 0.0]),
        (&["x1=1", "x2=3", "x3=5"], "(1/3)@sum(i,1,3) x_(i)", [3.0, 0.0]),
        (&["c1=5", "c2=2"], "@prod(k,1,2) c_(k)", [10.0, 0.0]),
        (&["c_neg1=2"], "3c_(-1)", [6.0, 0.0]),
        // 留数は c_{-1}
        (laurent, "@intset((z),abs(z)=1; {d_z})(f(z))", [0.0, 4.0 * std::f64::consts::PI]),
        (&["a_neg1=0", "a0=1", "a_(n+1)=a_(n)+a_(n-1)"], "a_5", [8.0, 0.0]),
    ] {
        let v = sheet(rows).mesh(line).values();
        assert!(v.len() >= 7 && (v[5] - want[0]).hypot(v[6] - want[1]) < 1e-9, "{rows:?} / {line}: {v:?}（正解 {want:?}）");
    }
    // 負の番号の行もスライダー。決めていない番号は、足す行を言う
    let m = sheet(&["c0=1"]).mesh("c_(-1)=2");
    assert_eq!((m.param_name(), m.values().len()), ("c_neg1".to_string(), 0));
    let e = sheet(&["c0=1", "c1=3"]).read("@sum(n,0,2) c_(n)").unwrap_err();
    assert!(e.contains("c_2 = … の行"), "{e}");
    let exact = |line: &str| graph_core::exact_eval(line, "f(z)=@sum(n,-1,0) c_(n)z^(n)", "c_neg1,c0", &[2.0, 0.0, 1.0, 0.0], "", 0.0).latex();
    assert_eq!(exact("@intset((z),abs(z)=1; {d_z})(f(z))"), "4\\pi i");
}
