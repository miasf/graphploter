//! 点とも開区間とも読める $p_k=(k,k^2)$・$F(t)=(\cos t,\sin t)$ の 1 つの大きさ $|p_2|$ は、点の大きさ（名前の組 $A=(2,4)$ の $|A|$ と同じ）。
//! 集合としてだけ使っている列・初めから区間の書き方のものは、今までどおり長さ
#[path = "common/sets.rs"]
mod sets;

const P: &str = "p_(k)=(k,k^2)";
const P3: &str = "p_(k)=(k,k^2,1)";
const F: &str = "F(t)=(cos(t),sin(t))";
const I: &str = "I_(n)=(n,n^2)";

fn say(defs: &[&str], row: &str) -> String {
    defs.iter().fold(sets::Sets::new(), |s, d| s.def(d)).read(row).unwrap_or_else(|e| e)
}

fn judged(cases: &[(&[&str], &str, &str)]) {
    for (defs, yes, no) in cases {
        let (t, f) = (say(defs, yes), say(defs, no));
        assert!(t.contains("（真）"), "{defs:?} {yes}: {t}");
        assert!(f.contains("（偽）"), "{defs:?} {no}: {f}");
    }
}

#[test]
fn the_size_of_a_point_is_its_distance() {
    judged(&[
        (&[P], "abs(p_2)=2*sqrt(5)", "abs(p_2)=2"),
        (&[P], "abs(p_(2))^2=20", "abs(p_(2))^2=4"),
        (&[P], "abs(p_2)=@norm(p_2)", "abs(p_2)=@norm(p_3)"),
        (&["p_(k)=(k,k^2),0<=k<=5"], "abs(p_2)^2=20", "abs(p_2)^2=4"),
        (&["p_(k+1)=p_(k)+(1,1)", "p_0=(1,5)"], "abs(p_2)^2=58", "abs(p_2)^2=16"),
        (&["p_(k)=@cases((k,k^2),k>=1;(0,0),k<1)"], "abs(p_2)^2=20", "abs(p_2)^2=4"),
        (&["A=(2,4)"], "abs(A)^2=20", "abs(A)^2=4"),
        (&[], "abs((2,4))^2=20", "abs((2,4))^2=4"),
        (&["F(t)=(t,t^2)"], "abs(F(2))^2=20", "abs(F(2))^2=4"),
        (&["F(x,y)=(x-y,x+y)"], "abs(F(1,2))^2=10", "abs(F(1,2))^2=16"),
        (&[F], "abs(F(2))=1", "abs(F(2))=2"),
        (&[P], "abs(p_2-p_1)^2=10", "abs(p_2-p_1)^2=4"),
        (&[P], "@sum(k,1,3) abs(p_(k))^2=112", "@sum(k,1,3) abs(p_(k))^2=40"),
        (&[P, "q_(k)=abs(p_(k))"], "q_2^2=20", "q_2^2=4"),
        // 第 2 成分のほうが小さい点（区間なら空集合）
        (&["p_(k)=(k^2,k)"], "abs(p_2)^2=20", "abs(p_2)=0"),
    ]);
}

#[test]
fn three_components() {
    judged(&[
        (&[P3], "abs(p_2)^2=21", "abs(p_2)^2=20"),
        (&["p_(k)=(k,k^2,1),0<=k<=5"], "abs(p_2)^2=21", "abs(p_2)^2=20"),
        (&["p_(k+1)=p_(k)+(1,1,1)", "p_0=(1,5,0)"], "abs(p_2)^2=62", "abs(p_2)^2=58"),
        (&["p_(k)=@cases((k,k^2,1),k>=1;(0,0,0),k<1)"], "abs(p_2)^2=21", "abs(p_2)^2=20"),
        (&["A=(2,4,4)"], "abs(A)=6", "abs(A)=2"),
        (&[], "abs((2,4,4))=6", "abs((2,4,4))=2"),
        (&["F(t)=(t,t^2,1)"], "abs(F(2))^2=21", "abs(F(2))^2=20"),
        (&[P3], "abs(p_2-p_1)^2=10", "abs(p_2-p_1)^2=11"),
        (&[P3], "@sum(k,1,3) abs(p_(k))^2=115", "@sum(k,1,3) abs(p_(k))^2=112"),
    ]);
}

/// 動く文字のままの $|F(x)|$ も、曲線として描ける（集合の大きさは「決められません」だった）
#[test]
fn the_size_moves_with_the_letter() {
    for (defs, row) in [(&[F][..], "y=abs(F(x))"), (&["F(x,y)=(x-y,x+y)"], "z=abs(F(x,y))"), (&[P], "@max(k∈ℤ∩[1,3]) abs(p_(k))")] {
        let r = defs.iter().fold(sets::Sets::new(), |s, d| s.def(d)).read(row);
        assert!(r.is_ok(), "{row}: {r:?}");
    }
}

#[test]
fn an_interval_keeps_its_length() {
    judged(&[
        // 区間の書き方
        (&["I_(n)=[n,n^2]"], "abs(I_2)=2", "abs(I_2)^2=20"),
        (&["I_(n)=[n,n^2)"], "abs(I_2)=2", "abs(I_2)^2=20"),
        (&["I_(n)=(n,n^2]"], "abs(I_2)=2", "abs(I_2)^2=20"),
        (&["I_(n)=⦃x∣n<x<n^2⦄"], "abs(I_2)=2", "abs(I_2)^2=20"),
        (&["I=[2,4)"], "abs(I)=2", "abs(I)^2=20"),
        (&["I=(2,4)∪(5,6)"], "abs(I)=3", "abs(I)=2"),
        (&["I(t)=[t,t+2)"], "abs(I(2))=2", "abs(I(2))^2=20"),
        // 測度の書き方
        (&[I], "{lambda}(I_2)=2", "{lambda}(I_2)^2=20"),
        (&[I], "mu(I_2)=2", "mu(I_2)^2=20"),
        // 同じ行・定義の行で、集合として使っている
        (&[I], "abs(I_2)={lambda}(I_2)", "abs(I_2)={lambda}(I_2)+1"),
        (&[I], "(abs(I_2)=2)∧(3∈I_2)", "(abs(I_2)=3)∧(3∈I_2)"),
        (&[I, "J=I_(2)∪I_(3)"], "abs(I_2)=2", "abs(I_2)^2=20"),
        (&[I, "J=@bigcup(n; 1<=n<=3) I_(n)"], "abs(I_2)=2", "abs(I_2)^2=20"),
        (&["F(t)=(t,t^2)", "J=F(2)∪F(3)"], "abs(F(2))=2", "abs(F(2))^2=20"),
        // 画面が知らせる使い方（x∈I_2 の行は、計算エンジンに届かない）
        (&[I, "@interval(I_)"], "abs(I_2)=2", "abs(I_2)^2=20"),
        (&["I(t)=(t,t^2)", "@interval(I())"], "abs(I(2))=2", "abs(I(2))^2=20"),
        // ほかの名前の印は関係が無い
        (&[P, "@interval(I_)"], "abs(p_2)^2=20", "abs(p_2)=2"),
        // 点としても使っていれば点
        (&[I, "J=I_(2)∪I_(3)", "q=I_(1)+I_(2)"], "abs(I_2)^2=20", "abs(I_2)=2"),
    ]);
}

/// 大文字の列は、点と読んだことと、長さの書き方を言う
#[test]
fn a_capital_name_says_how_it_was_read() {
    assert!(say(&[I], "abs(I_2)=2").contains("点とも開区間とも読める"));
    assert!(!say(&[P], "abs(p_2)=2").contains("点とも開区間とも読める"));
    assert!(!say(&[I, "@interval(I_)"], "abs(I_2)={lambda}(I_2)").contains("点とも開区間とも読める"));
}
