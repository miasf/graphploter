//! 終わりが束縛の文字の ⋂・⋃（$\forall N$ の中）と、縮む閉区間の共通部分（文書 42 の ST9）。答えは手計算（真と偽を対で）。

#[path = "common/sets.rs"]
mod sets;

use sets::Sets;

#[track_caller]
fn truths(family: &str, rows: &[(&str, bool)]) {
    let s = Sets::new().set("line=true").def(family);
    for (row, v) in rows {
        let got = s.read(row).unwrap_or_else(|e| panic!("{family} ; {row}: {e}"));
        assert!(got.contains(if *v { "（真）" } else { "（偽）" }), "{family} ; {row}: {got}");
    }
}

#[test]
fn up_to_a_bound_letter() {
    truths("U_(n)=(-((1)/(n)),((1)/(n)))", &[
        ("@forall(N∈ℕ) @bigcap(n; 1<=n<=N) U_(n)≠∅", true),
        ("@forall(N∈ℕ) @bigcap(n; 1<=n<=N) U_(n)=∅", false),
        ("@forall(N∈ℕ) @bigcap(n; 1<=n<=N) U_(n)= {U_N}", true),
        ("@forall(N∈ℕ) @bigcap(n; 1<=n<=N) U_(n)=U_(N)", true),
        ("@forall(N∈ℕ) @bigcup(n; 1<=n<=N) U_(n)=U_(N)", false),
        ("@forall(N∈ℕ) @bigcup(n; 1<=n<=N) U_(n)=(-1,1)", true),
        ("@forall(N∈ℕ) @bigcup(n; 1<=n<=N) U_(n)=[-1,1]", false),
        ("@forall(N∈ℕ) 0∈ @bigcap(n; 1<=n<=N) U_(n)", true),
        ("@forall(N∈ℕ) ((1)/(10))∈ @bigcap(n; 1<=n<=N) U_(n)", false),
        ("@exists(N∈ℕ) ((1)/(10))∉ @bigcap(n; 1<=n<=N) U_(n)", true),
        ("@forall(k∈ℕ) @bigcap(n; 1<=n<=k) U_(n)⊆[-1,1]", true),
        ("@forall(k∈ℕ) @bigcap(n; 1<=n<=k) U_(n)⊆(0,1)", false),
    ]);
}

/// 端が開いているか・有界か・ずれていくか
#[test]
fn other_families() {
    truths("F_(j)=(0,((1)/(j)))", &[("@forall(N∈ℕ) @bigcap(j; 1<=j<=N) F_(j)≠∅", true), ("@bigcap(j; 1<=j<=∞) F_(j)≠∅", false)]);
    truths("F_(j)=[j,∞)", &[("@forall(N∈ℕ) @bigcap(j; 1<=j<=N) F_(j)≠∅", true), ("@forall(N∈ℕ) @bigcap(j; 1<=j<=N) F_(j)=[N,∞)", true), ("@forall(N∈ℕ) @bigcap(j; 1<=j<=N) F_(j)=[1,∞)", false)]);
    // [1,2]∩[2,3] = {2} は空でないが、3 つ目で空になる
    truths("F_(j)=([j,j+1])", &[("@forall(N∈ℕ) @bigcap(j; 1<=j<=N) F_(j)≠∅", false)]);
    truths("F_(j)=([-j,j])", &[("@forall(N∈ℕ) @bigcup(j; 1<=j<=N) F_(j)=[-N,N]", true), ("@forall(N∈ℕ) @bigcap(j; 1<=j<=N) F_(j)=[-1,1]", true), ("@forall(N∈ℕ) @bigcap(j; 1<=j<=N) F_(j)=[-N,N]", false)]);
    // 縮みも広がりもしない族の ⋃ は、1 つの区間と限らない
    let e = Sets::new().set("line=true").def("F_(j)=([j,j+1])").read("@forall(N∈ℕ) @bigcup(j; 1<=j<=N) F_(j)≠∅").unwrap_err();
    assert!(e.contains("いつも同じ向き"), "{e}");
}

/// 縮む閉区間の共通部分は空でない。閉でない・有界でないと、空になりうる
#[test]
fn nested_closed_intervals() {
    let all = "@bigcap(n; 1<=n<=∞) F_(n)";
    for (family, one, empty) in [
        ("F_(n)=([0,((1)/(n))])", "⦃0⦄", false),
        ("F_(n)=([1-((1)/(n)),2+((1)/(n))])", "[1,2]", false),
        ("F_(n)=([2-((1)/(n)),2+((1)/(n))])", "⦃2⦄", false),
        ("F_(n)=(0,((1)/(n)))", "∅", true),
        ("F_(n)=(0,((1)/(n))]", "∅", true),
        ("F_(n)=[n,∞)", "∅", true),
    ] {
        truths(family, &[(&format!("{all}≠∅"), !empty), (&format!("{all}=∅"), empty), (&format!("{all}={one}"), true), (&format!("{all}=⦃7⦄"), false), (&format!("{all}≠⦃7⦄"), true)]);
    }
}
