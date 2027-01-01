//! 文書 33 の残り（教科書のとおりに書いた値の行）。答えは手計算。文は `latexToText` の出力の形。
//!
//! 真の例・合う例と同じ数だけ、数や符号を 1 つ変えた例を置く。

#[path = "common/sets.rs"]
mod sets;

use graph_core::eval::Params;
use graph_core::exact::Outcome;
use sets::Sets;

/// 定義の行 `defs` のあるシートでの、右下の厳密値（LaTeX・近似値）。無ければ理由
fn exact(defs: &[&str], row: &str) -> Result<(String, Vec<String>), String> {
    let params = Params::new();
    let mut rows = [row.to_string()];
    let _d = graph_core::generic::install(&defs.join("\n"), &mut rows, &params)?;
    let r = graph_core::exact::evaluate(&rows[0], &params);
    match r.outcome {
        Outcome::Found(_) => Ok((r.latex, r.notes)),
        Outcome::Guess(_) => Err(format!("推定 {}", r.latex)),
        Outcome::NotFound(s) | Outcome::Rejected(s) | Outcome::NotExist(s) => Err(s),
    }
}

#[track_caller]
fn values(defs: &[&str], rows: &[(&str, &str)]) {
    for (row, want) in rows {
        assert_eq!(exact(defs, row).map(|r| r.0).as_deref(), Ok(*want), "{defs:?} ; {row}");
    }
}

fn kind(defs: &[&str], row: &str) -> String {
    let s = defs.iter().fold(Sets::new().set("line=true"), |s, d| s.def(d));
    s.read(row).unwrap_or_else(|e| format!("誤り: {e}"))
}

// ---------------------------------------------------------------- 1 点の並び・成分ごとの上限・∪ の重積分

#[test]
fn figures_of_two_intersection_points() {
    // x² + y² = 4 と y = x: (±√2, ±√2)
    let p = "P=@meet(x^2+y^2=4,y=x)";
    values(&[p], &[
        ("P", r"\left[\left(\sqrt{2},\sqrt{2}\right),\left(-\sqrt{2},-\sqrt{2}\right)\right]"),
        ("P_1", r"\left(\sqrt{2},\sqrt{2}\right)"),
        ("@dist(P_1,P_2)", "4"),
        ("abs(P_1-P_2)", "4"),
        ("@mid(P)", r"\left(0,0\right)"),
    ]);
    values(&[p, "A=(0,0)", "B=(3,0)"], &[
        ("@centroid(A,B,P)", r"\left[\left(\frac{3+\sqrt{2}}{3},\frac{\sqrt{2}}{3}\right),\left(\frac{3-\sqrt{2}}{3},-\frac{\sqrt{2}}{3}\right)\right]"),
        ("@circumcenter(A,B,P)", r"\left[\left(\frac{3}{2},\frac{2\sqrt{2}-3}{2}\right),\left(\frac{3}{2},-\frac{3+2\sqrt{2}}{2}\right)\right]"),
        ("@dist(A,P)", r"\left[2,2\right]"),
    ]);
    // 直線 x + 2y = 1 で切る。弦の長さ 2√(4 − 1/5) = 2√95/5、(3, 3) からの高さ 8/√5 なので、面積は 8√19/5
    values(&["Q=@meet(x^2+y^2=4,x+2y=1)", "C=(3,3)"], &[
        ("@dist(Q_1,Q_2)", r"\frac{2\sqrt{95}}{5}"),
        ("1/2*abs(@det(Q_2-Q_1,C-Q_1))", r"\frac{8\sqrt{19}}{5}"),
    ]);
    // 円どうし・放物線と軸に平行な直線（交点 1 つ）
    values(&["R=@meet(x^2+y^2=4,(x-1)^2+y^2=4)", "S=@meet(y=x^2,x=3)"], &[
        ("R", r"\left[\left(\frac{1}{2},-\frac{\sqrt{15}}{2}\right),\left(\frac{1}{2},\frac{\sqrt{15}}{2}\right)\right]"),
        ("S", r"\left(3,9\right)"),
    ]);
    // 交わらない・求められない
    assert!(exact(&[], "@meet(x^2+y^2=1,y=2)").unwrap_err().contains("交わりません"));
    assert!(exact(&[], "@meet(x^2+y^2=1,y=x^3)").is_err());
    assert!(exact(&[], "@meet(x^2+y^2=1,y=x^2)").is_err());
}

#[test]
fn lists_of_points_as_the_arguments() {
    let p = "P=[(sqrt(2),0),(0,1),(0,0)]";
    values(&[p], &[
        ("@centroid(P)", r"\left(\frac{\sqrt{2}}{3},\frac{1}{3}\right)"),
        ("(P_1+P_2+P_3)/3", r"\left(\frac{\sqrt{2}}{3},\frac{1}{3}\right)"),
        // 直角三角形の外心は、斜辺の真ん中
        ("@circumcenter(P)", r"\left(\frac{\sqrt{2}}{2},\frac{1}{2}\right)"),
        ("@dist(P_1,P_2)", r"\sqrt{3}"),
    ]);
    // 点の数が違えば断る
    assert!(kind(&["Q=[(0,0),(1,0)]"], "@centroid(Q)").contains("誤り"));
    assert!(kind(&["Q=[(0,0),(1,0),(2,5)]"], "@dist(Q)").contains("誤り"));
}

#[test]
fn componentwise_bounds_are_exact() {
    // 混んだ機械で判定の時間が切れると「決められない」になるので、時間では区切らない（切れたときの答えは `time_limits.rs`）
    graph_core::mesh::set_fixed_timing(true);
    for (row, want) in [
        ("@supof(⦃(x,y)∣x^2<=2, y^2<=2⦄)", r"\left(\sqrt{2},\sqrt{2}\right)"),
        ("@supof(⦃(x,y)∣x^2+y^2<=3⦄)", r"\left(\sqrt{3},\sqrt{3}\right)"),
        ("@infof(⦃(x,y)∣x^2+3y^2<5⦄)", r"\left(-\sqrt{5},-\frac{\sqrt{15}}{3}\right)"),
        ("@supof(⦃(x,y)∣x^2+x*y+y^2<=1⦄)", r"\left(\frac{2\sqrt{3}}{3},\frac{2\sqrt{3}}{3}\right)"),
        ("@supof(⦃(x,y)∣x^2<=y<=x+1⦄)", r"\left(\frac{1+\sqrt{5}}{2},\frac{3+\sqrt{5}}{2}\right)"),
    ] {
        values(&[], &[(row, want)]);
    }
    let k = kind(&["S=⦃(x,y)∣x^2+y^2<2⦄"], "@supof(S)");
    assert!(k.contains("sup S = (√2, √2) ≈ (1.414214, 1.414214)") && k.contains("max S は無い"), "{k}");
    // 片方の成分が限りなく続く集合には、値を出さない
    assert!(exact(&[], "@supof(⦃(x,y)∣y<=2-x^2⦄)").is_err());
    assert!(exact(&[], "@supof(⦃(x,y)∣y>=x^2⦄)").is_err());
}

#[test]
fn unions_count_the_overlap_once() {
    let (a, b) = ("A=⦃(x,y)∣x^2+y^2<=1⦄", "B=⦃(x,y)∣(x-1)^2+y^2<=1⦄");
    // レンズの面積 2π/3 − √3/2
    values(&[a, b, "D=A∪B"], &[
        ("@intset((x,y),(x,y)∈A∪B; {d_A})(1)", r"\frac{\sqrt{3}}{2}+\frac{4\pi}{3}"),
        ("@intset((x,y),(x,y)∈A∩B; {d_A})(1)", r"\frac{2\pi}{3}-\frac{\sqrt{3}}{2}"),
        ("@intset((x,y),(x,y)∈A∖B; {d_A})(1)", r"\frac{\sqrt{3}}{2}+\frac{\pi}{3}"),
        // x の積分: B の π から、レンズの分（真ん中 x = 1/2）を引く
        ("@intset((x,y),(x,y)∈D; {d_A})(x)", r"\frac{\sqrt{3}}{4}+\frac{2\pi}{3}"),
        ("@intset((x,y),(x,y)∈A∪A; {d_A})(1)", r"\pi"),
    ]);
    values(&["A=⦃(x,y)∣0<=x<=2,0<=y<=1⦄", "B=⦃(x,y)∣1<=x<=3,0<=y<=2⦄"], &[
        ("@intset((x,y),(x,y)∈A∪B; {d_A})(1)", "5"),
        ("@intset((x,y),(x,y)∈A∪B; {d_A})(x*y)", r"\frac{33}{4}"),
    ]);
    // 放物線の上側 4/3・三角形 2・重なり 1/6
    values(&["A=⦃(x,y)∣x^2<=y<=1⦄", "B=⦃(x,y)∣0<=x<=2,0<=y<=x⦄"], &[("@intset((x,y),(x,y)∈A∪B; {d_A})(1)", r"\frac{19}{6}")]);
    // 離れた円・片方がもう片方の中・絶対値
    values(&[a, "C=⦃(x,y)∣(x-3)^2+y^2<=1⦄", "E=⦃(x,y)∣x^2+y^2<=9⦄"], &[
        ("@intset((x,y),(x,y)∈A∪C; {d_A})(1)", r"2\pi"),
        ("@intset((x,y),(x,y)∈A∪E; {d_A})(1)", r"9\pi"),
        // 重ならない円の ∩ は 0（前は「領域が見つかりません」）
        ("@intset((x,y),(x,y)∈A∩C; {d_A})(1)", "0"),
        ("@intset((x,y),x^2+y^2<=1∨ abs(x)<=1∧ abs(y)<=1; {d_A})(1)", "4"),
    ]);
    // 近似値も、三日月形の先まで合う（√3/2 + π/3。前は 1.91232）
    let near = graph_core::equation::eval_constant("@intset((x,y),x^2+y^2<=1,(x-1)^2+y^2>=1; {d_A})(1)").unwrap();
    assert!((near - (0.75f64.sqrt() + std::f64::consts::FRAC_PI_3)).abs() < 1e-11, "{near}");
    // 有理数の係数の 2 次式でない境目は断る
    assert!(exact(&[], "@intset((x,y),x^4+y^4<=1∨ x^2+y^2<=1/4; {d_A})(1)").is_err());
}

// ---------------------------------------------------------------- 2 方程式の解の集合

#[test]
fn solution_sets_say_all_of_the_solutions() {
    for (row, want) in [
        ("⦃x∣sin(x)=0⦄", "限りなく続く集合（x = πn、n は整数）"),
        ("⦃t∣cos(t)=1⦄", "限りなく続く集合（t = 2πn、n は整数）"),
        ("⦃x∣tan(x)=1⦄", "限りなく続く集合（x = π/4 + πn、n は整数）"),
        ("⦃x∣sin(x)/x=0⦄", "限りなく続く集合（x = πn、n は 0 以外の整数）"),
        ("⦃x∣e^x=2⦄", "有限集合（1 個: ln 2）"),
        ("⦃x∣ln(x)=1⦄", "有限集合（1 個: e）"),
        ("⦃x∣2^x=8⦄", "有限集合（1 個: 3）"),
        ("⦃x∣e^x=-1⦄", "空集合"),
        ("⦃x∣sin(x)=2⦄", "空集合"),
        // 合成・倍角で解ける（kc35）
        ("⦃x∣sin(x)=cos(x)⦄", "限りなく続く集合（x = π/4 + πn"),
        // 範囲の中だけ。端の開閉も
        ("⦃x∣sin(x)=0, 0<=x<=π⦄", "有限集合（2 個: 0, π）"),
        ("⦃x∣sin(x)=0, 0<x<=π⦄", "有限集合（1 個: π）"),
        ("⦃x∣sin(x)=0, 0<x<π⦄", "空集合"),
        ("⦃x∣(x∈[0,2π])∧(cos(x)=1/2)⦄", "有限集合（2 個: π/3, 5π/3）"),
        // gcd(n, N) = n は、n が N の約数であること
        ("⦃n∣(n∈ℕ)∧(gcd(n,12)=n)⦄", "有限集合（6 個: 1, 2, 3, 4, 6, 12）"),
        ("⦃k∣(k∈ℕ)∧(k=gcd(18,k))⦄", "有限集合（6 個: 1, 2, 3, 6, 9, 18）"),
        ("⦃n∣(n∈ℕ)∧(lcm(n,10)=10)⦄", "有限集合（4 個: 1, 2, 5, 10）"),
    ] {
        let k = kind(&[], row);
        assert!(k.starts_with(want), "{row}: {k}");
    }
    // 解の全体が式で書けないもの・解でなく範囲になるものは、言い切らない
    for row in ["⦃x∣sin(x)=x⋅cos(x)⦄", "⦃n∣(n∈ℕ)∧(gcd(n,12)=1)⦄", "⦃x∣sin(x)>=0⦄"] {
        let k = kind(&[], row);
        assert!(!k.contains("有限集合") && !k.contains("限りなく続く") && !k.contains("空集合"), "{row}: {k}");
    }
}

// ---------------------------------------------------------------- 3 比べる和・回数が文字の導関数

#[track_caller]
fn truths(yes: &[&str], no: &[&str], open: &[&str]) {
    for (rows, want) in [(yes, "成り立つ（真）"), (no, "成り立たない（偽）"), (open, "")] {
        for row in rows {
            let k = kind(&[], row);
            if want.is_empty() {
                assert!(k.contains("決められません"), "{row}: {k}");
            } else {
                assert!(k.starts_with(want), "{row}: {k}");
            }
        }
    }
}

#[test]
fn sums_without_a_closed_form_are_squeezed() {
    truths(
        &[
            "@forall(n∈ℕ) @sum(k,1,n) 1/k^2<2",
            "@forall(n∈ℕ) @sum(k,1,n) 1/k^2<π^2/6",
            "@forall(n∈ℕ) @sum(k,1,n) 1/k^2<=π^2/6",
            "@forall(m∈ℕ) 2-@sum(j,1,m) 1/j^2>1/3",
            "@forall(n∈ℕ) @sum(k,1,n) 1/k^3<5/4",
            "@forall(n∈ℕ) @sum(k,1,n) 1/k^3<12021/10000",
            "@forall(n∈ℕ) @sum(k,1,n) 1/k!<e-1",
            "@forall(n∈ℕ) @sum(k,0,n) 1/k!<3",
            "@forall(n∈ℕ) @sum(k,1,n) 1/(k*2^k)<7/10",
            "@forall(n∈ℕ) @sum(k,1,n) 1/(k^2+1)<11/10",
            "@forall(n∈ℕ) 1<=@sum(k,1,n) 1/k^2",
            "@forall(n∈ℕ) @sum(k,1,n) (-1)/k^2>-2",
        ],
        &[
            "@forall(n∈ℕ) @sum(k,1,n) 1/k^2<8/5",
            "@forall(n∈ℕ) @sum(k,1,n) 1/k^2<π^2/6-1/1000",
            "@forall(n∈ℕ) @sum(k,1,n) 1/k^2<=1644/1000",
            "@forall(m∈ℕ) 2-@sum(j,1,m) 1/j^2>2/5",
            "@forall(n∈ℕ) @sum(k,1,n) 1/k^3<6/5",
            "@forall(n∈ℕ) @sum(k,1,n) 1/k^3<1202/1000",
            "@forall(n∈ℕ) @sum(k,1,n) 1/k!<17/10",
            "@forall(n∈ℕ) @sum(k,0,n) 1/k!<5/2",
            "@forall(n∈ℕ) @sum(k,1,n) 1/(k*2^k)<69/100",
            // 初めの番号でちょうど 1
            "@forall(n∈ℕ) 1<@sum(k,1,n) 1/k^2",
            "@forall(n∈ℕ) @sum(k,1,n) (-1)/k^2>-3/2",
            // 限りなく大きくなる和
            "@forall(n∈ℕ) @sum(k,1,n) 1/k<100",
            "@forall(n∈ℕ) @sum(k,1,n) 2^k/k^2<1000",
        ],
        // 符号の決まらない項・閉じた形の分からない ζ(3) のすぐそば
        &["@forall(n∈ℕ) @sum(k,1,n) sin(k)/k^2<2"],
    );
    truths(
        &["@exists(n∈ℕ) @sum(k,1,n) 1/k>10", "@exists(n∈ℕ) @sum(k,1,n) 1/k^2>8/5", "@forall(n∈ℕ) @sum(k,1,n) 1/(k*2^k)<ln(2)"],
        &["@exists(n∈ℕ) @sum(k,1,n) 1/k^2>2", "@exists(n∈ℕ) @sum(k,1,n) 1/k^2>=π^2/6", "@forall(n∈ℕ) @sum(k,1,n) 1/(k*2^k)<ln(2)-1/1000"],
        &[],
    );
    // 反例の番号: 1 + 1/4 + … が 8/5 を超える初めの番号は 22
    assert!(kind(&[], "@forall(n∈ℕ) @sum(k,1,n) 1/k^2<8/5").contains("反例: n = 22"));
    // 自作の名前でも同じ
    assert!(kind(&["S(n)=@sum(k,1,n) 1/k^2"], "@forall(n∈ℕ) S(n)<2").starts_with("成り立つ（真）"));
}

#[test]
fn derivatives_of_letter_order_in_endless_sums() {
    // 値: 知られている和（右辺は手計算）
    for (def, row, want) in [
        ("f(x)=e^x", "@sum(k,0,∞) f^((k))(0)/k!", "e"),
        ("f(x)=e^x", "@sum(k,2,∞) f^((k))(0)/k!", "e-2"),
        ("f(x)=x*e^x", "@sum(k,0,∞) f^((k))(0)/k!", "e"),
        ("g(t)=1/(1+t^2)", "@sum(n,0,∞) g^((n))(0)/n!*(1/2)^n", r"\frac{4}{5}"),
        ("f(x)=1/(1-x)", "@sum(k,0,∞) f^((k))(0)/k!*(1/3)^k", r"\frac{3}{2}"),
        ("f(x)=ln(1+x)", "@sum(k,0,∞) f^((k))(0)/k!*(1/2)^k", r"\ln\left(\frac{3}{2}\right)"),
        ("f(x)=x^3+1", "@sum(k,0,∞) f^((k))(1)/k!", "9"),
    ] {
        values(&[def], &[(row, want)]);
    }
    // 描く行: 収束する範囲
    for (def, row, want) in [
        ("f(x)=1/(1-x)", "y=@sum(k,0,∞) f^((k))(0)/k!*x^k", "−1 < x < 1"),
        ("f(x)=ln(1+x)", "y=@sum(k,0,∞) f^((k))(0)/k!*x^k", "−1 < x ≤ 1"),
        ("f(x)=arctan(x)", "y=@sum(k,0,∞) f^((k))(0)/k!*x^k", "−1 ≤ x ≤ 1"),
        ("f(x)=ln(x)", "y=@sum(k,0,∞) f^((k))(1)/k!*(x-1)^k", "0 < x ≤ 2"),
        ("f(x)=sin(x)", "y=@sum(k,0,∞) f^((k))(0)/k!*x^k", "すべて"),
    ] {
        let k = kind(&[def], row);
        assert!(k.contains(want), "{def} ; {row}: {k}");
    }
    // k の式で書けない・点で値が無い: 断る。黙って途中までの和にしない
    for (def, row, why) in [
        ("f(x)=tan(x)", "y=@sum(k,0,∞) f^((k))(0)/k!*x^k", "k の式で書けません"),
        ("f(x)=e^(-1/x^2)", "y=@sum(k,0,∞) f^((k))(0)/k!*x^k", "値がありません"),
        ("f(x)=1/x", "y=@sum(k,0,∞) f^((k))(0)/k!*x^k", "値がありません"),
    ] {
        let k = kind(&[def], row);
        assert!(k.starts_with("誤り") && k.contains(why), "{def}: {k}");
    }
}

// ---------------------------------------------------------------- 4 区分求積・行列の累乗の点

#[test]
fn limits_of_sums_and_products_by_integrals() {
    values(&[], &[
        // exp ∫₀¹ ln(1 + x) dx = 4/e
        ("@lim(n,∞) (@prod(k,1,n) (1+k/n))^(1/n)", r"\frac{4}{e}"),
        ("@lim(n,∞) surd(@prod(k,1,n) (1+k/n),n)", r"\frac{4}{e}"),
        ("@lim(n,∞) 1/n*(@prod(j,1,n) (n+j))^(1/n)", r"\frac{4}{e}"),
        ("@lim(n,∞) 1/n*@sum(k,1,n) ln(1+k/n)", r"2\ln 2-1"),
        ("@lim(n,∞) @sum(k,1,n) 1/(n+k)", r"\ln 2"),
        ("@lim(n,∞) @sum(k,1,n) n/(n^2+k^2)", r"\frac{\pi}{4}"),
        ("@lim(n,∞) 1/n*@sum(k,1,n) sin(k*π/n)", r"\frac{2}{\pi}"),
        ("@lim(n,∞) @prod(j,1,n) (1+j/n)^(1/n)", r"\frac{4}{e}"),
        ("@lim(n,∞) @sum(k,n+1,2n) 1/k", r"\ln 2"),
        // 端が 2n（∫₀² eˣ dx）
        ("@lim(n,∞) 1/n*@sum(k,1,2n) e^(k/n)", r"e^{2}-1"),
    ]);
    // R − ∫ に n を掛けた、打ち消し合う極限（ln 2 の誤差の項 −1/4）は、0 と言わない
    assert_ne!(exact(&[], "@lim(n,∞) n*(@sum(k,1,n) 1/(n+k)-ln(2))").map(|r| r.0).as_deref(), Ok("0"));
}

#[test]
fn powers_of_a_matrix_as_a_set_of_points() {
    let a = "A=⟦1/2,-1/2;1/2,1/2⟧";
    let k = kind(&[a, "v=(4,0)"], "⦃A^(n)v∣n∈ℕ⦄");
    assert!(k.starts_with("点の族（200 個）") && k.contains("初めの 200 個"), "{k}");
    // 番号を書いた集合と同じ点から始まる: Av = (2, 2)、A²v = (0, 2)、A³v = (−1, 1)
    let s = Sets::new().set("line=true").def(a).def("v=(4,0)");
    let g = s.shape("⦃A^(n)v∣n∈ℕ⦄");
    for want in [[2.0, 2.0], [0.0, 2.0], [-1.0, 1.0]] {
        assert!(g.points.iter().any(|p| (p[0] - want[0]).hypot(p[1] - want[1]) < 1e-9), "{want:?}: {:?}", g.points.len());
    }
    assert!(!g.points.iter().any(|p| (p[0] - 4.0).hypot(p[1]) < 1e-9), "n = 0 の点は入らない");
}

// ---------------------------------------------------------------- 5 折れ目のある関数の導関数

#[test]
fn derivatives_with_corners() {
    let note = |row: &str| exact(&[], row).unwrap_or_else(|e| panic!("{row}: {e}"));
    let (latex, notes) = note("@diff(x) abs(x)");
    assert_eq!(latex, r"\frac{x}{\left|x\right|}");
    assert_eq!(notes, ["$x=0$ では微分できません（左からの微分係数は $-1$、右からは $1$）"]);
    let (latex, notes) = note("@diff(x) max(x,x^2)");
    assert_eq!(latex, r"\begin{cases}2x & \left(x<0\right)\\1 & \left(0<x<1\right)\\2x & \left(1<x\right)\end{cases}");
    assert_eq!(notes.len(), 2, "{notes:?}");
    let (latex, notes) = note("@diff(x) max(x,x^2,1)");
    // −1 より左は 2x、1 より右も 2x、間は 0
    assert!(latex.starts_with(r"\begin{cases}2x & \left(x<-1\right)\\0 & ") && notes.len() == 2, "{latex} {notes:?}");
    // 折れ目でも微分できる: |x|³・x|x|・max(x², 2x − 1)（接する）
    let (_, notes) = note("@diff(x) abs(x)^3");
    assert!(notes.is_empty(), "{notes:?}");
    let (latex, notes) = note("@diff(x) max(x^2,2x-1)");
    assert!(notes.is_empty() && latex == "2x", "{latex} {notes:?}");
    let (latex, notes) = note("@diff(t) max(0,t)");
    assert!(latex.contains(r"\left(t<0\right)") && notes.len() == 1, "{latex} {notes:?}");
    // √|x| は、傾きが限りなく大きくなる
    assert!(note("@diff(x) sqrt(abs(x))").1[0].contains("限りなく大きく"));
    assert_eq!(note("@diff(x) x^x").0, r"x^{x}\left(\ln x+1\right)");
}

// ---------------------------------------------------------------- 6 値として取り出す命令

#[test]
fn values_of_commands() {
    // 並べた値の間を 1 次式でつなぐ: 1 + 3p 番目
    values(&["L=[4,1,7,2]"], &[("{quantile}(L,1/2)", "3"), ("{quantile}(L,1/3)", "2"), ("{quantile}(L,1/4)", r"\frac{7}{4}")]);
    let k = kind(&["L=[1,2,4,7]"], "{quantile}(L,1/2)");
    assert!(k.contains("1 次式でつなぐ") && k.contains("なら 2"), "{k}");
    // 絡んだ輪と、離れた輪
    let ring = "{alpha}(t)=(cos(t),sin(t),0)";
    values(&[ring, "{beta}(t)=(3+cos(t),0,sin(t))"], &[("@lk({alpha},{beta})+1", "1"), ("@lk({alpha}(t),{beta}(t))", "0")]);
    let one = exact(&[ring, "{beta}(t)=(1+cos(t),0,sin(t))"], "2*@lk({alpha},{beta})").unwrap().0;
    assert!(one == "2" || one == "-2", "{one}");
}
