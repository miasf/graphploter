//! 判定を速くした所（`docs/perf/answer-times.md`）で、正しい主張は真、数や向きを変えた主張は偽のままであること。答えは手計算。
//!
//! 1 本のスレッドで続けて読み、逆の順でも読む: 覚えた積分・和・極限の値を、形の似た次の行に使っていれば、どれかが落ちる

#[path = "common/rows.rs"]
mod rows;

/// 定義・正しい主張・間違った主張
const PAIRS: [(&str, &str, &str); 20] = [
    // 分母のある複素数の等式: 反例を探す点の、両辺の値が同じ
    ("", "((cos {beta} +i sin {beta})/(cos {alpha} +i sin {alpha}))= cos ( {beta} - {alpha} )+i sin ( {beta} - {alpha} )", "((cos {beta} +i sin {beta})/(cos {alpha} +i sin {alpha}))= cos ( {beta} + {alpha} )+i sin ( {beta} + {alpha} )"),
    ("", "@forall(z∈ℂ) z≠0⇒((z^(2)+1)/(z))=z+((1)/(z))", "@forall(z∈ℂ) z≠0⇒((z^(2)+1)/(z))=z-((1)/(z))"),
    // 番号を変えて何度も足す、∞ までの和（ベル数の漸化式）
    ("B_(n)=@sum(k,0,∞) ((k^(n))/(k!))", "@forall(n∈ℕ) B_(n+1)= @sum(j,0,n) nCr(n,j) B_(j)", "@forall(n∈ℕ) B_(n+1)= 2@sum(j,0,n) nCr(n,j) B_(j)"),
    // 標本ごとに積分する極限: 被積分関数・端・答えだけが違う
    ("g(s)=s^(3)", "@lim(m,∞) @int(s,0,1)(g(s) cos (m pi s)) =0", "@lim(m,∞) @int(s,0,1)(g(s) cos (m pi s)) =((1)/(4))"),
    ("", "@lim(k,∞) @int(t,0,pi)(sin ^(2)(kt)) =((pi)/(2))", "@lim(k,∞) @int(t,0,pi)(sin ^(2)(kt)) =pi"),
    ("", "@lim(h,0) ((1)/(h))@int(t,0,h)(cos t) =1", "@lim(h,0) ((1)/(h))@int(t,0,h)(cos t) =0"),
    // 量化を式の計算で消す判定（項の並びの持ち方を変えた所）
    ("", "@forall(s∈ℝ) @forall(t∈ℝ) @forall(u∈ℝ) s^(2)+t^(2)+u^(2)>=st+tu+us", "@forall(s∈ℝ) @forall(t∈ℝ) @forall(u∈ℝ) s^(2)+t^(2)+u^(2)>=2(st+tu+us)"),
    ("", "@forall(p∈(0,∞)) @forall(q∈(0,∞)) @forall(u∈(0,∞)) @forall(v∈(0,∞)) ((p^(2))/(u))+((q^(2))/(v))>=(((p+q)^(2))/(u+v))", "@forall(p∈(0,∞)) @forall(q∈(0,∞)) @forall(u∈(0,∞)) @forall(v∈(0,∞)) ((p^(2))/(u))+((q^(2))/(v))<=(((p+q)^(2))/(u+v))"),
    ("", "@forall(b∈ℝ) @exists(c∈ℝ) @forall(x∈ℝ) x^(2)+b x+c>0", "@exists(c∈ℝ) @forall(b∈ℝ) @forall(x∈ℝ) x^(2)+b x+c>0"),
    ("", "@forall(u∈[-∞,∞]×[-∞,∞]) @forall(w∈[-∞,∞]×[-∞,∞]) abs(u+w)^(2)+ abs(u-w)^(2)=2 abs(u)^(2)+2 abs(w)^(2)", "@forall(u∈[-∞,∞]×[-∞,∞]) @forall(w∈[-∞,∞]×[-∞,∞]) abs(u+w)^(2)+ abs(u-w)^(2)= abs(u)^(2)+ abs(w)^(2)"),
    ("", "@forall(m∈ℤ) @forall(n∈ℤ) 2∣(m^(2)-m)(n^(2)-n)", "@forall(m∈ℤ) @forall(n∈ℤ) 8∣(m^(2)-m)(n^(2)-n)"),
    // m∣n は反射的・反対称的・推移的だが、2 と 3 は比べられない
    ("S= ⦃(x,y)∣((x,y)∈ℕ×ℕ)∧(y∣x)⦄", "S は ℕ 上の半順序", "S は ℕ 上の全順序"),
    // チェビシェフの不等式は 1/9 まで。2σ では 1/4 までしか言えない
    ("E[Y]=mu ; V[Y]=sigma ^(2)", "@prob(@cases(1,abs(Y- mu )>=3 sigma;0)) <=((1)/(9))", "@prob(@cases(1,abs(Y- mu )>=2 sigma;0)) <=((1)/(9))"),
    // 臨界点と端での値: 最大は x = e で 1/e
    ("", "@forall(x∈[1,∞)) ((ln x)/(x))<=((1)/(e))", "@forall(x∈[1,∞)) ((ln x)/(x))<((1)/(e))"),
    // 見ただけで数と分かる等式（行列かを調べない）と、行列の等式
    ("", "@int(x,0,1) x^(3)=1/4", "@int(x,0,1) x^(3)=1/3"),
    ("", "@sum(k,1,4) k^(2)=30", "@sum(k,1,4) k^(2)=29"),
    ("A=⟦1,2;0,1⟧", "A^(2)=⟦1,4;0,1⟧", "A^(2)=⟦1,4;0,2⟧"),
    // 組と、関係の無い Σ の行がある一覧・番号ごとの和で決めた並び
    ("u=(1,2,3) ; W=@sum(j,1,4) j", "@forall(x∈ℝ) x^(2)>=0", "@forall(x∈ℝ) x^(2)>0"),
    ("x=(1,2,3,4) ; X_(k)=@sum(n,0,3) x_(n)e^(-2 pi i k n/4)", "X_(0)=10", "X_(0)=9"),
    // (1 + 2t)(3 + 4t) = 3 + 10t + 8t²
    ("a=(1,2) ; b=(3,4)", "(a⊛b)=(3,10,8)", "(a⊛b)=(3,10,9)"),
];

#[test]
fn right_and_wrong_claims_stay_apart() {
    let all: Vec<(&str, &str, &str)> = PAIRS.iter().flat_map(|(defs, yes, no)| [(*defs, *yes, "真"), (*defs, *no, "偽")]).collect();
    let back: Vec<_> = all.iter().rev().copied().collect();
    let bad: Vec<String> = all.iter().chain(&back).filter_map(|(defs, row, want)| rows::wrong(defs, row, want).map(|e| format!("[{defs}] {row}: {want} のはずが {e}"))).collect();
    assert!(bad.is_empty(), "{}", bad.join("\n"));
}

/// $\sum\frac{\sin kt}k=\frac{\pi-t}2$（$0<t<2\pi$）は、遅く収束するので途中で打ち切って描く。打ち切った和は 0 の近くで $\frac\pi2$ を超え（ギブスの現象）、
/// 零点も極値も 400 個ある。その式の上限・零点で、元の和の真偽を決めない（前は 1 行に 30 秒を超えた）
#[test]
fn a_cut_off_sum_proves_nothing() {
    for (row, truth) in [
        ("@forall(t∈(0,2 pi)) @sum(k,1,∞) ((sin kt)/(k))<((pi)/(2))", true),
        ("@forall(x∈(0,2 pi)) @sum(n,1,∞) ((sin nx)/(n))<=2", true),
        ("@forall(x∈(0,2 pi)) @sum(n,1,∞) ((sin nx)/(n))<=1", false),
        ("@forall(t∈(0,2 pi)) @sum(k,1,∞) ((sin kt)/(k))>0", false),
    ] {
        let kind = rows::Sets::new().set("line=true").read(row).unwrap();
        let wrong = if truth { "（偽）" } else { "（真）" };
        assert!(!kind.contains(wrong), "{row}: {kind}");
    }
}
