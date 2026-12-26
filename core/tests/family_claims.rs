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

/// 場合分けの値が、組で決めた名前の点の族。その平均は点の定義
#[test]
fn the_mean_of_a_family_of_named_points_defines_a_point() {
    let d = ["v=(1,2,3)", "p_(i)= @cases(0*v, 1<=i<=n; v, i=n+1)", "q=((1)/(n+1)) @sum(i,1,n+1) p_(i)"];
    assert!(say(&d, "@norm(q) ^(2)=14/25").contains("（真）"), "{}", say(&d, "@norm(q) ^(2)=14/25"));
    assert!(say(&d, "@norm(q) ^(2)=14/24").contains("（偽）"));
}

/// 番号の付いた族の値の、有限集合の上の最大・最小（集合が族の 1 つでも）
#[test]
fn the_largest_value_of_a_family_over_a_finite_set_of_indices() {
    let d = ["s_(j)= @indicator( @cases(1, j%%n=1; 0) ), (j∈ℤ)∧(0<=j<=10n-1)", "I_(k)=⦃j∣(j-(kn)∈ℤ)∧(kn<=j<=kn+n-1)⦄, k=[0,…,9]", "q_(j)=(j-3)^2/3, 0<=j<=9"];
    for (row, yes) in [
        ("@choicemax(j∈I_2) s_(j)=1", true),
        ("@choicemax(j∈I_2) s_(j)=0", false),
        ("@choicemin(j∈I_2) s_(j)=0", true),
        ("@choicemax(j∈⦃1,2,7⦄) q_(j)=16/3", true),
        ("@choicemax(j∈⦃1,2,7⦄) q_(j)=5", false),
        ("@choicemin(j∈⦃1,2,7⦄) q_(j)=1/3", true),
    ] {
        let got = say(&d, row);
        assert!(got.contains(if yes { "（真）" } else { "（偽）" }), "{row}: {got}");
    }
}

/// 丸めの残り（sin π = 1.2 × 10⁻¹⁶）は 0 と書き、本当に小さい数は 0 と書かない
#[test]
fn a_rounding_remainder_is_written_as_zero() {
    let list = |row: &str| match sets::Sets::new().slider("n", 6.0).plot(row) {
        Ok(graph_core::equation::Plot::Scene(s)) => s.notes.join(" "),
        _ => panic!("{row}"),
    };
    let round = list("p_(j)=(cos(2 pi j/n),sin(2 pi j/n)), 0<=j<=n");
    assert!(round.contains("(−1, 0)") && !round.contains("10⁻"), "{round}");
    let small = list("q_(j)=(j,j/10^(17)), 0<=j<=3");
    assert!(small.contains("10⁻¹⁷"), "{small}");
}
