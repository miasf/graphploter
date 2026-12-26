//! 番号の範囲つきの族 $p_k=(k,k^2),\ 1\le k\le n$ の値を集めた集合 $\{p_j\mid1\le j\le n\}$: 番号を並べた有限集合。
//! 範囲の外の番号があれば、抜かさずにそう言う
#[path = "common/sets.rs"]
mod sets;

const P: &str = "p_(k)=(k,k^2),1<=k<=n";
const A: &str = "a_(k)=k^2,1<=k<=n";

fn read(defs: &[&str], row: &str) -> Result<String, String> {
    defs.iter().fold(sets::Sets::new().slider("n", 3.0), |s, d| s.def(d)).read(row)
}

#[test]
fn the_values_are_a_finite_set() {
    for (defs, row, want) in [
        (&[P][..], "⦃p_(j)∣1<=j<=n⦄", "3 個"),
        (&[P], "⦃p_(j)∣(1<=j)∧(j<n)⦄", "2 個"),
        (&[P], "⦃p_(j)+p_(1)∣1<=j<=n⦄", "3 個"),
        (&["p_(k)=(k,k^2,1),1<=k<=n"], "⦃p_(j)∣1<=j<=n⦄", "3 個"),
        (&[A], "⦃a_(j)∣1<=j<=n⦄", "3 個: 1, 4, 9"),
        (&[A], "⦃j∣(j∈ℤ)∧(1<=j<=n)∧(a_(j)>2)⦄", "2 個: 2, 3"),
    ] {
        let r = read(defs, row);
        assert!(r.as_ref().is_ok_and(|t| t.contains(want)), "{row}: {r:?}");
    }
}

#[test]
fn a_member_is_judged() {
    for (defs, yes, no) in [
        (&[P][..], "(2,4)∈⦃p_(j)∣1<=j<=n⦄", "(2,5)∈⦃p_(j)∣1<=j<=n⦄"),
        (&[P, "S=⦃p_(j)∣1<=j<=n⦄"], "(3,9)∈S", "(4,16)∈S"),
        (&[P], "abs(⦃p_(j)∣1<=j<=n⦄)=3", "abs(⦃p_(j)∣1<=j<=n⦄)=4"),
    ] {
        let (t, f) = (read(defs, yes).unwrap(), read(defs, no).unwrap());
        assert!(t.contains("（真）") && f.contains("（偽）"), "{yes}: {t} / {no}: {f}");
    }
}

/// 値の無い番号を黙って除いた集合は、答えない
#[test]
fn an_index_outside_the_range_is_said() {
    for row in ["⦃p_(j)∣1<=j<=5⦄", "(2,4)∈⦃p_(j)∣1<=j<=5⦄", "abs(⦃p_(j)∣1<=j<=5⦄)", "⦃p_(j)∣j∈ℕ⦄"] {
        let r = read(&[P], row);
        assert!(r.as_ref().is_err_and(|e| e.contains("p_4 は範囲の外です")), "{row}: {r:?}");
    }
}
