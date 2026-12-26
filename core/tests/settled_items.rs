//! 番号の式で決まる点の数列 $m_k=\frac1n\sum_{j=k}^{k+n-1}x_j$ の下の行 $m_0=m_{17}$ は、もう決まった項についての主張（真・偽）。
//! 漸化式の初めの値・式では決まらない項・まだ決めていない名前の行は、定義
#[path = "common/sets.rs"]
mod sets;

const X: &str = "x_(j)=e_(1+(j%%n))";
const M: &str = "m_(k)=((1)/(n)) @sum(j,k,k+n-1) x_(j)";
const P: &str = "p_(k)=(k,k^2)";
/// 円の上の点（範囲つき。n + 1 番目が初めの点に戻る）
const Q: &str = "q_(j)=(cos(2pi j/n),sin(2pi j/n)),0<=j<=n";
/// 場合分けで決めた点（番号 1〜n は原点、n + 1 だけ w）
const W: &str = "w=(3,1,4,1,5)";
const R: &str = "r_(i)=@cases(0*w,1<=i<=n;w,i=n+1)";

/// 画面と同じに、行そのものも定義の一覧に入れて読む
fn say(defs: &[&str], own: &str, row: &str) -> String {
    let s = defs.iter().chain([&own]).fold(sets::Sets::new().slider("n", 3.0), |s, d| s.def(d));
    s.read(row).unwrap_or_else(|e| e)
}

#[test]
fn a_settled_item_is_judged() {
    let cases: [(&[&str], &str, &str); 12] = [
        (&[X, M], "m_0=m_17", "m_0=2m_17"),
        // どちらも (1/3, 1/3, 1/3)。2⁻⁶⁰ のずれは f64 では見えない
        (&[X, M], "m_0=m_17", "m_0=m_17+e_1/2^(60)"),
        (&[M, X], "m_5=(1/3,1/3,1/3)", "m_5=(1/3,1/3,1/2)"),
        (&[X], "x_4=x_1", "x_4=x_2"),
        (&[P], "p_2=(2,4)", "p_2=(2,5)"),
        (&[P, "q_(k)=p_(k)+p_(k+1)"], "q_1=(3,5)", "q_1=(3,4)"),
        (&[Q], "q_0=(1,0)", "q_0=(1,1)"),
        (&[Q], "q_3=(1,0)", "q_3=(-1,0)"),
        (&[Q], "q_3=q_0", "q_3=q_1"),
        (&[W, R], "r_4=w", "r_1=w"),
        (&[W, R], "r_2=r_3", "r_2=r_4"),
        (&["A_(k)=⟦k,1;0,k⟧"], "A_2=⟦2,1;0,2⟧", "A_2=⟦2,0;0,2⟧"),
    ];
    for (defs, yes, no) in cases {
        let (t, f) = (say(defs, yes, yes), say(defs, no, no));
        assert!(t.contains("（真）"), "{yes}: {t}");
        assert!(f.contains("（偽）"), "{no}: {f}");
        // 行そのものを定義の一覧に入れなくても同じ
        assert_eq!((t, f), (say(defs, "", yes), say(defs, "", no)));
    }
}

/// 偽の行があっても、ほかの行の値は変わらない
#[test]
fn a_false_row_does_not_change_the_item() {
    let cases: [(&[&str], &str, &str); 5] = [
        (&[P, "p_2=(2,5)"], "@norm(p_2)^2=20", "@norm(p_2)^2=29"),
        (&[P, "p_2=(2,5)"], "@norm(p_(2))^2=20", "@norm(p_(2))^2=29"),
        (&[Q, "q_3=(5,0)"], "@norm(q_3)=1", "@norm(q_3)=5"),
        (&[Q, "q_3=(5,0)"], "q_(3)=q_(0)", "q_(3)=5q_(0)"),
        (&[W, R, "r_1=w"], "@sum(i,1,4) r_(i)=w", "@sum(i,1,4) r_(i)=2w"),
    ];
    for (defs, yes, no) in cases {
        let (t, f) = (say(defs, "", yes), say(defs, "", no));
        assert!(t.contains("（真）"), "{defs:?} {yes}: {t}");
        assert!(f.contains("（偽）"), "{defs:?} {no}: {f}");
    }
}

#[test]
fn first_values_and_new_names_stay_definitions() {
    let cases: [(&[&str], &str, &str, &str); 9] = [
        // 漸化式の初めの値
        (&["p_(k+1)=p_(k)+(1,1)"], "p_0=(2,5)", "@norm(p_(3))^2=89", "@norm(p_(3))^2=88"),
        (&["p_(k)=p_(k-1)+(1,1)"], "p_0=(2,5)", "@norm(p_(3))^2=89", "@norm(p_(3))^2=88"),
        (&["p_(k)=p_(k-1)+(1,1),1<=k<=9"], "p_0=(2,5)", "@norm(p_(3))^2=89", "@norm(p_(3))^2=88"),
        // 互いを使う 2 つの数列
        (&["p_(k)=2q_(k-1)", "q_(k)=p_(k-1)", "q_0=(1,0)"], "p_0=(2,5)", "@norm(p_0)^2=29", "@norm(p_0)^2=20"),
        // 式では値の無い番号・範囲の外の番号・どの場合にも入らない番号
        (&["p_(k)=(1/k,1)"], "p_0=(2,5)", "@norm(p_0)^2=29", "@norm(p_0)^2=20"),
        (&[Q], "q_7=(2,5)", "@norm(q_7)^2=29", "@norm(q_7)^2=20"),
        (&[W, R], "r_9=(0,0,2,0,0)", "@norm(r_9)=2", "@norm(r_9)=1"),
        // 座標を使う初項
        (&["a_(k)=(k,1)"], "a_0=(x,y)", "@norm(a_(1))^2=2", "@norm(a_(1))^2=3"),
        // 数列に無い名前
        (&[P], "q_0=(2,5)", "@norm(q_0)^2=29", "@norm(q_0)^2=20"),
    ];
    for (defs, own, yes, no) in cases {
        let row = say(defs, own, own);
        assert!(row.contains("定義") || row.contains("初項"), "{own}: {row}");
        let (t, f) = (say(defs, own, yes), say(defs, own, no));
        assert!(t.contains("（真）"), "{defs:?} {yes}: {t}");
        assert!(f.contains("（偽）"), "{defs:?} {no}: {f}");
    }
}
