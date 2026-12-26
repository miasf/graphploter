//! 番号と範囲で決めた族の値・定義域の付いた関数の値についての主張 $T_{234}=-\frac12$ を、定義でなく真偽として読む
#[path = "common/sets.rs"]
mod sets;

const T: &str = "T_(ijk)=((i(-1)^(j))/(k)),1<=i<=n,1<=j<=n,1<=k<=n";
const S: &str = "s_(j)=j^2,1<=j<=n";
const F: &str = "f(x)= @indicator( @cases(1, 2 @sum(i,1,n)(x_(i))>n; 0) ), x∈ ⦃0,1⦄^(n)";
const U: [&str; 2] = ["u_(i)^((0))=i,0<=i<=n-1", "u_(i)^((k+1))=u_(mod(i-1,n))^((k))"];

/// 画面と同じに、行そのものも定義の一覧に入れて読む
fn say(defs: &[&str], row: &str) -> String {
    let s = defs.iter().chain([&row]).fold(sets::Sets::new().slider("n", 4.0), |s, d| s.def(d));
    s.read(row).unwrap_or_else(|e| e)
}

#[test]
fn a_value_of_a_family_is_judged() {
    let cases: [(&[&str], &str, &str); 6] = [
        (&[T], "T_234=-1/2", "T_234=1/2"),
        (&[T], "T_(1,2,3)=1/3", "T_(1,2,3)=-1/3"),
        (&[S], "s_3=9", "s_3=8"),
        (&U, "u_0^((1))=3", "u_0^((1))=0"),
        (&U, "u_3^((2))=1", "u_3^((2))=2"),
        (&[F], "f((1,1,1,0))=1", "f((1,1,0,0))=1"),
    ];
    for (defs, yes, no) in cases {
        let (t, f) = (say(defs, yes), say(defs, no));
        assert!(t.contains("（真）"), "{yes}: {t}");
        assert!(f.contains("（偽）"), "{no}: {f}");
    }
}

#[test]
fn values_outside_the_range_and_first_values_are_not_claims() {
    // 範囲の外の番号は、初めの値を決める行。漸化式の範囲と重なる点の初めの値は、今までどおり知らせる
    let s = sets::Sets::new().slider("n", 4.0).slider("a0", 5.0).def("a_(j)=a_(j-1)+1,1<=j<=n");
    assert!(s.read("a_(3)<9").unwrap().contains("（真）"));
    // 漸化式でない族の点は、もう決まっているので主張
    assert!(say(&["p_(i)=(cos(i),sin(i)),0<=i<=n"], "p_0=(1,0)").contains("（真）"));
    assert!(say(&["p_(i)=(cos(i),sin(i)),0<=i<=n"], "p_0=(1,1)").contains("（偽）"));
    let p = sets::Sets::new().slider("n", 4.0).def("p_(i)=p_(i-1)+(1,1),0<=i<=n").def("p_0=(1,1)");
    assert!(p.error("p_(0)").contains("どちらかを外して"), "{}", p.error("p_(0)"));
}

#[test]
fn a_first_value_written_as_a_formula_starts_the_recursion() {
    let judged = |defs: &[&str], yes: &str, no: &str| {
        for turned in [false, true] {
            let mut d = defs.to_vec();
            if turned {
                d.reverse();
            }
            let (t, f) = (say(&d, yes), say(&d, no));
            assert!(t.contains("（真）"), "{d:?} {yes}: {t}");
            assert!(f.contains("（偽）"), "{d:?} {no}: {f}");
        }
    };
    judged(&["a_0=2n", "a_(j)=a_(j-1)+1,1<=j<=n"], "a_(3)=11", "a_(3)=10");
    judged(&["a_1=@sum(j,1,n) j", "a_(k)=a_(k-1)+1,k>=2"], "a_(3)=12", "a_(3)=11");
    judged(&["b_0=(1,2)", "b_(j)=b_(j-1)+(1,1),j>=1"], "abs(b_(3))^2=41", "abs(b_(3))^2=40");
    // 漸化式でない族の、範囲の外の点
    judged(&["q_0=(3,4)", "q_(j)=(j,0),1<=j<=n"], "abs(q_(0))=5", "abs(q_(0))=0");
}
