//! 微分方程式の行の解の値を、ほかの行で使う（u(1)・u'(0)・y(2)）。条件で 1 つに決まり、そこまで続くと示せる値だけを答える

#[path = "common/sets.rs"]
mod sets;

use sets::Sets;

fn says(s: &Sets, row: &str, want: bool) {
    let got = s.read(row).unwrap_or_else(|e| panic!("{row}: {e}"));
    let right = if want { got.starts_with("成り立つ（真）") } else { got.starts_with("成り立たない（偽）") };
    assert!(right, "{row} は {want} のはず: {got}");
}

/// 答えないこと（誤りか「決められません」）
fn silent(s: &Sets, row: &str) {
    if let Ok(t) = s.read(row) {
        assert!(!t.starts_with("成り立"), "{row}: {t}");
    }
}

#[test]
fn values_of_a_decay() {
    for a in [1.0, 3.0, 1000.0] {
        let s = Sets::new().slider("a", a).def("u'(t)=-a u(t), u(0)=1");
        says(&s, "u(1/a)=e^(-1)", true);
        says(&s, "u(1/a)=1", false);
        says(&s, "u'(0)=-a", true);
        says(&s, "u(1)>0", true);
        says(&s, "u(1)=0", false);
    }
}

/// 名前・書き方が違っても同じ
#[test]
fn any_name_and_any_way_of_writing() {
    for row in ["q'(t)=2q(t), q(0)=3", "q'=2q, q(0)=3", "@diff(t) q =2q, q(0)=3", "q'(s)=2q(s), q(0)=3"] {
        let s = Sets::new().def(row);
        says(&s, "q(1)=3e^(2)", true);
        says(&s, "q(1)=2e^(3)", false);
    }
    let s = Sets::new().def("p''=-p, p(0)=1, p'(0)=0");
    says(&s, "p(pi)=-1", true);
    says(&s, "p'(pi/2)=-1", true);
    says(&s, "p(pi)=1", false);
}

/// 座標と同じ文字の系。括弧の中が座標なら、今までどおり積
#[test]
fn letters_of_the_axes() {
    let s = Sets::new().def("x'(t)=1, y'(t)=t, x(0)=0, y(0)=0");
    says(&s, "y(2)=2", true);
    says(&s, "x(2)=2", true);
    says(&s, "y(2)=4", false);
    let got = s.read("y(1-y)=0").unwrap();
    assert!(!got.starts_with("成り立"), "{got}");
    // 微分方程式の行が無ければ、2y = 4 の直線
    let got = Sets::new().read("y(2)=4").unwrap();
    assert!(!got.starts_with("成り立"), "{got}");
}

/// 途中で発散する解は、その手前まで。1 つに決まらない解の値は言わない
#[test]
fn only_where_the_solution_goes_on() {
    let s = Sets::new().def("v'(t)=v(t)^(2), v(0)=1");
    says(&s, "v(1/2)=2", true);
    says(&s, "v(1/2)=1", false);
    says(&s, "v(-1)=1/2", true);
    silent(&s, "v(2)=-1");
    silent(&s, "v(1)=0");
    let s = Sets::new().def("r'(t)=2sqrt(r(t)), r(0)=0");
    silent(&s, "r(5)=0");
    silent(&s, "r(5)=25");
    // 初期条件が無い・足りない
    silent(&Sets::new().def("g'(t)=g(t)"), "g(1)=0");
    silent(&Sets::new().def("p''=-p, p(0)=1"), "p(pi)=-1");
}
