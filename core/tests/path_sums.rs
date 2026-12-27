//! 経路の積分・総和・総積の残り（pa1）: 文字で変わる円の上の積分の場合分け・$\lvert dz\rvert\lvert dw\rvert$・1 の n 乗根の和・条件だけの添字・
//! $\sum_{p\mid n}\nu_p(n)$・添字が 2 つの関数・三角関数とガウス関数の積・拡張した複素平面の上の写像・閉じた曲面を通る流束。
//! 文は `latexToText` の出力。答えは手計算。真の行には、数か条件を変えた偽の行を対で置く

#[path = "common/view.rs"]
mod view;

use graph_core::eval::Params;
use graph_core::exact::Outcome;
use std::f64::consts::PI;
use view::Sheet;

/// 1 行だけ見る: 種類の文か、「誤り: 文」
fn says(rows: &[&str], ps: &[(&str, f64)]) -> String {
    let s = ps.iter().fold(Sheet::new(rows), |s, (n, v)| s.param(n, *v));
    s.read(rows.len() - 1).map_or_else(|e| format!("誤り: {e}"), |l| l.kind)
}

fn exact(rows: &[&str], ps: &[(&str, f64)]) -> graph_core::exact::Report {
    let params: Params = ps.iter().map(|(n, v)| (n.to_string(), num_complex::Complex64::new(*v, 0.0))).collect();
    let mut own = [rows[rows.len() - 1].to_string()];
    let _defs = graph_core::generic::install(&rows.join("\n"), &mut own, &params).unwrap();
    graph_core::exact::evaluate(&own[0], &params)
}

fn value(rows: &[&str], ps: &[(&str, f64)]) -> f64 {
    let params: Params = ps.iter().map(|(n, v)| (n.to_string(), num_complex::Complex64::new(*v, 0.0))).collect();
    let mut own = [rows[rows.len() - 1].to_string()];
    let _defs = graph_core::generic::install(&rows.join("\n"), &mut own, &params).unwrap();
    graph_core::equation::eval_constant_with(&own[0], &params).unwrap_or_else(|e| panic!("{rows:?}: {e}")).0
}

/// 厳密値の LaTeX
fn is(rows: &[&str], ps: &[(&str, f64)], want: &str) {
    let r = exact(rows, ps);
    assert!(matches!(r.outcome, Outcome::Found(_)), "{rows:?} {ps:?}: {:?}", r.outcome);
    assert_eq!(r.latex, want, "{rows:?} {ps:?}");
}

/// `yes` は真、`no` は偽
fn decides(defs: &[&str], yes: &str, no: &str) {
    for (row, want) in [(yes, "成り立つ（真）"), (no, "偽")] {
        let mut rows = defs.to_vec();
        rows.push(row);
        let k = says(&rows, &[]);
        assert!(k.contains(want) && !k.starts_with("誤り") && !k.contains("決められません"), "{defs:?} {row}: {k}");
    }
}

fn contains(rows: &[&str], ps: &[(&str, f64)], words: &[&str]) {
    let k = says(rows, ps);
    for w in words {
        assert!(k.contains(w), "{rows:?} {ps:?}: {k}（{w} が無い）");
    }
}

// ---------------------------------------------------------------- 経路の積分

const RESOLVENT: &str = "@intset((z),abs(z)=2; {d_z})((zI-A)^(-1))";

#[test]
fn matrices_along_a_circle() {
    is(&["A= ⟦1,1;0,1⟧", RESOLVENT], &[], r"\begin{pmatrix}2\pi i & 0\\0 & 2\pi i\end{pmatrix}");
    // 固有値 5 は円の外: 1 の射影だけ残る
    is(&["A= ⟦1,2;0,5⟧", RESOLVENT], &[], r"\begin{pmatrix}2\pi i & -\pi i\\0 & 0\end{pmatrix}");
    decides(&["A= ⟦1,1;0,1⟧"], &format!("{RESOLVENT} =2 pi iI"), &format!("{RESOLVENT} = pi iI"));
    decides(&["A= ⟦1,2;0,5⟧"], &format!("{RESOLVENT} =2 pi i ⟦1,-((1)/(2));0,0⟧"), &format!("{RESOLVENT} =2 pi iI"));
    // 動く z を、値を決める文字に数えない
    assert!(!says(&["A= ⟦1,1;0,1⟧", &format!("{RESOLVENT} =2 pi iI")], &[]).contains("どの z"));
}

const TWO_POLES: &str = "@intset((z),abs(z)=r; {d_z})(((1)/(z(z-1))))";

#[test]
fn poles_cross_a_moving_circle() {
    let cases = ["r > 1 のとき 0", "0 < r < 1 のとき −2 π i", "r = 1 のとき 値なし"];
    // 決めていない r にも、スライダーの r にも
    contains(&[TWO_POLES], &[], &cases);
    for r in [0.5, 2.0] {
        contains(&[TWO_POLES], &[("r", r)], &cases);
    }
    let on = says(&[TWO_POLES], &[("r", 1.0)]);
    assert!(on.starts_with("誤り") && on.contains("経路の上"), "{on}");
    is(&[TWO_POLES], &[("r", 2.0)], "0");
    is(&[TWO_POLES], &[("r", 0.5)], r"-2\pi i");
    // 文字・式を変えて。1/((z−1)²(z−2)) の留数は、1 で −1・2 で 1
    contains(&["@intset((z),abs(z)=s; {d_z})(((1)/((z-1)^(2)(z-2))))"], &[], &["s > 2 のとき 0", "1 < s < 2 のとき −2 π i", "0 < s < 1 のとき 0"]);
    contains(&["((1)/(2 pi i)) @intset((w),abs(w)=R; {d_w})(((w)/(w^(2)-4)))"], &[], &["R > 2 のとき 1", "0 < R < 2 のとき 0"]);
    // 極が動く・円が動く
    contains(&["@intset((z),abs(z)=2; {d_z})(((e^(z))/(z-a)))"], &[], &["a > 2 のとき 0", "−2 < a < 2 のとき 2 π i e^a", "a < −2 のとき 0"]);
    contains(&["@intset((z),abs(z-a)=1; {d_z})(((1)/(z)))"], &[], &["a > 1 のとき 0", "−1 < a < 1 のとき 2 π i"]);
    // 境目の無い積分は、半径が正の範囲だけ
    contains(&["@intset((z),abs(z)=r; {d_z})(((1)/(z^(2))))"], &[], &["r > 0 のとき 0"]);
}

#[test]
fn equations_with_a_moving_circle() {
    decides(&[], &format!("{TWO_POLES} = @cases(-2 pi i, r<1; 0, r>1)"), &format!("{TWO_POLES} = @cases(2 pi i, r<1; 0, r>1)"));
    // 境目の違う場合分け
    let late = says(&[&format!("{TWO_POLES} = @cases(-2 pi i, r<2; 0, r>2)")], &[]);
    assert!(late.contains("偽") && late.contains("r = 3/2"), "{late}");
    decides(&[], "@intset((w),abs(w)=s; {d_w})(((1)/(w^(2)+4))) =0", "@intset((w),abs(w)=s; {d_w})(((1)/(w^(2)-4w))) =0");
    contains(&[&format!("{TWO_POLES} = @cases(-2 pi i, r<1; 0, r>1)")], &[], &["r = 1 では、経路の上に極がある"]);
}

#[test]
fn products_of_arc_lengths() {
    is(&["@intset((z),abs(z)=1; {absd_z})(1)"], &[], r"2\pi");
    let square = "@intset(D; {absd_z},{absd_w})(1)";
    is(&["D= ⦃(z,w)∣abs(z)=1, abs(w)=2⦄", square], &[], r"8\pi^{2}");
    is(&["D= ⦃z∣abs(z)=1⦄ × ⦃w∣abs(w)=2⦄", square], &[], r"8\pi^{2}");
    // 集合の文字が違えば、並びの順で
    is(&["D= ⦃(u,v)∣abs(u)=1, abs(v-1)=3⦄", square], &[], r"12\pi^{2}");
    decides(&["D= ⦃(z,w)∣abs(z)=1, abs(w)=2⦄"], &format!("{square} =8 pi ^(2)"), &format!("{square} =4 pi ^(2)"));
    // 半円と半円
    let half = "{gamma} (t)= @cases(e^(it),0<=t<= pi)";
    is(&[half, "@intset({gamma}; {absd_w})(@intset({gamma}; {absd_z})(1))"], &[], r"\pi^{2}");
    is(&[half, "@intset({gamma} × {gamma}; {absd_z},{absd_w})(1)"], &[], r"\pi^{2}");
    // dz dw は (2πi)²
    is(&["D= ⦃(z,w)∣abs(z)=1, abs(w)=2⦄", "@intset((x,y),(x,y)∈D; {d_z},{d_w})(((1)/(zw)))"], &[], r"-4\pi^{2}");
    // 範囲が決まらない・直積でないときは、断る
    for rows in [&[square][..], &["D= ⦃(z,w)∣abs(z)+abs(w)=1⦄", square]] {
        let e = Sheet::new(rows).read(rows.len() - 1).map(|l| l.kind).unwrap_err();
        assert!(e.contains("経路の直積"), "{e}");
    }
}

// ---------------------------------------------------------------- 総和・総積

#[test]
fn sums_over_roots() {
    is(&["@sumset(z; z^(4)=1) z"], &[], "0");
    is(&["@sumset(z; z^(3)=8) z^(3)"], &[], "24");
    is(&["@sumset(z; z^(2)+z+1=0) z^(2)"], &[], "-1");
    is(&["@sumset(z; z^(4)=1,z≠1) z"], &[], "-1");
    is(&["@sumset(z; z^(2)=i) z^(2)"], &[], "2i");
    is(&["@prodset(z; z^(3)=2) z"], &[], "2");
    decides(&[], "@sumset({zeta}; {zeta} ^(5)=1) {zeta} =0", "@sumset({zeta}; {zeta} ^(5)=1) {zeta} ^(5)=0");
}

#[test]
fn powers_of_unknown_roots_of_unity() {
    let sum = "@sumset(z; z^(n)=1) z^(k)";
    contains(&[sum], &[], &["n ∣ k", "のとき n", "割り切らないとき 0"]);
    contains(&[sum], &[("n", 6.0), ("k", 3.0)], &["n ∣ k"]);
    is(&[sum], &[("n", 6.0), ("k", 3.0)], "0");
    is(&[sum], &[("n", 3.0), ("k", 6.0)], "3");
    contains(&["@sumset(z; z^(n)=1) z"], &[], &["n = 1 のとき 1", "n ≥ 2 の整数なら 0"]);
    // 根を番号で書いた、定義のままの和
    contains(&["@sum(j,0,n-1) e^(2 pi ijk/n)"], &[], &["n ∣ k", "のとき n"]);
    is(&["@sum(j,0,n-1) e^(2 pi ijk/n)"], &[("n", 6.0), ("k", 3.0)], "0");
    is(&["@sum(j,0,n-1) e^(2 pi ijk/n)"], &[("n", 3.0), ("k", 6.0)], "3");
    decides(&[], &format!("{sum}= @cases(n, n∣k; 0, n∤k)"), &format!("{sum}= @cases(1, n∣k; 0, n∤k)"));
    decides(&[], &format!("{sum}= @cases(n, n∣k; 0)"), &format!("{sum}= @cases(0, n∣k; n, n∤k)"));
}

#[test]
fn indices_given_by_conditions_only() {
    is(&["@prodset(p; p∣n) (1-((1)/(p)))"], &[("n", 12.0)], r"\frac{1}{3}");
    is(&["@sumset(d; d∣n) mu (d)"], &[("n", 12.0)], "0");
    is(&["@sumset(d; d∣n) mu (d)"], &[("n", 1.0)], "1");
    // 1·5 + 2·4
    is(&["@sumset((i,j); i<j,i+j=6) ij"], &[], "13");
    decides(&[], "@sumset((i,j); i<j,i+j=6) ij=13", "@sumset((i,j); i<j,i+j=6) ij=14");
    is(&["@sumset((i,j); i<j,i+j=n) ij"], &[("n", 6.0)], "13");
    // 1·2·6 + 1·3·5 + 2·3·4
    is(&["@sumset((i,j,k); i<j<k,i+j+k=9) ijk"], &[], "51");
    // 下の端を書けば、0 も動く
    is(&["@sumset((i,j); 0<=i<j,i+j=6) 1"], &[], "3");
    is(&["@sumset((a,b); ab=12) a"], &[], "28");
    // (6 − 1)·(3 − 2)
    is(&["@prodset((i,j); i<j,ij=6) (j-i)"], &[], "5");
    // 書いた条件だけで有限個に決まるものは、負の数も（今までどおり）
    is(&["@sumset((i,j); i^(2)+j^(2)=25) 1"], &[], "12");
    is(&["@sumset(d; 1<=d<=12,d∤12) d"], &[], "50");
    // 0 から始めると値の変わる和は、範囲を聞く（二項係数の和は 0 からの 2^n）
    for row in ["@sumset((i,j); i+j=6) 1", "@sumset((i,j); i+j=7) nCr(7,i)", "@sumset((i,j); i<=j,i+j=6) 1"] {
        contains(&[row], &[], &["誤り", "範囲を", "0 から始めるか 1 から始めるか"]);
    }
    is(&["@sumset((i,j); i>=0,j>=0,i+j=7) nCr(7,i)"], &[], "128");
    // 1 以上としても決まらないものと、決めていない文字は、断る
    contains(&["@sumset((i,j); i-j=2) ij"], &[], &["誤り", "範囲を"]);
    contains(&["@sumset((i,j); i<j,i+j=n) ij"], &[], &["誤り", "変数 'n'"]);
    decides(&[], "5∤12", "5∤15");
}

#[test]
fn valuations_inside_sums() {
    // 360 = 2³·3²·5
    is(&["@sumset(p; p∣n) {nu}_(p)(n)"], &[("n", 360.0)], "6");
    is(&["@prodset(p; p∣360) p^({nu}_(p)(360))"], &[], "360");
    // 約数の個数 (3+1)(2+1)(1+1)
    is(&["@prodset(p; p∣n) ( {nu}_(p)(n)+1)"], &[("n", 360.0)], "24");
    decides(&[], "@sumset(p; p∣360) {nu}_(p)(360)=6", "@sumset(p; p∣360) {nu}_(p)(360)=5");
    // ルジャンドルの公式 ν₂(8!) = 4 + 2 + 1
    decides(&[], "@sum(k,1,8) {nu}_2(k)= {nu}_2(8!)", "@sum(k,1,8) {nu}_2(k)= {nu}_2(7!)");
}

#[test]
fn functions_with_two_indices() {
    let f = "f_(a,b)(x)=ax+b";
    is(&[f, "f_(2,1)(3)"], &[], "7");
    is(&[f, "@sum(a,1,3) f_(a,1)(2)"], &[], "15");
    is(&[f, "@sum(a,1,3) @sum(b,1,2) f_(a,b)(2)"], &[], "33");
    decides(&[f], "@sum(a,1,3) f_(a,1)(2)=15", "@sum(a,1,3) f_(a,1)(2)=16");
    // 整数でない番号・文字のままの番号も、右辺に入れるだけ
    is(&[f, "f_(((1)/(2)),1)(3)"], &[], r"\frac{5}{2}");
    is(&[f, "@sum(a,1,∞) ((f_(a,0)(1))/(2^(a)))"], &[], "2");
    let g = "g_(m,k)(t)=mt^(k)";
    decides(&[g], "@sum(k,0,3) g_(2,k)(3)=80", "@sum(k,0,3) g_(2,k)(3)=81");
}

// ---------------------------------------------------------------- ガウス関数と三角関数

#[test]
fn cosines_against_a_gaussian() {
    let row = "@int(x,-∞,∞)(cos (ax)e^(-bx^(2)))";
    is(&[row], &[("a", 1.0), ("b", 2.0)], r"\frac{\sqrt{2}\sqrt{\pi}e^{-\frac{1}{8}}}{2}");
    is(&["@int(x,-∞,∞)(cos (3x)e^(-2x^(2)))"], &[], r"\frac{\sqrt{2}\sqrt{\pi}e^{-\frac{9}{8}}}{2}");
    is(&["@int(x,0,∞)(cos (3x)e^(-2x^(2)))"], &[], r"\frac{\sqrt{2}\sqrt{\pi}e^{-\frac{9}{8}}}{4}");
    is(&["@int(x,-∞,∞)(sin (3x)e^(-2x^(2)))"], &[], "0");
    // 広義積分の定義のままの極限
    is(&["@lim(R,∞) @int(x,-R,R)(cos (3x)e^(-2x^(2)))"], &[], r"\frac{\sqrt{2}\sqrt{\pi}e^{-\frac{9}{8}}}{2}");
    for (rows, want) in [("@int(x,-∞,∞)(x sin (3x)e^(-2x^(2)))", 0.305168645290934), ("@int(x,-∞,∞)(x^(2) cos (3x)e^(-2x^(2)))", -0.12715360220455588), ("@int(x,-∞,∞)(cos (3x+1)e^(-2x^(2)))", 0.21984443030579745)] {
        let r = exact(&[rows], &[]);
        assert!(matches!(r.outcome, Outcome::Found(_)), "{rows}: {:?}", r.outcome);
        assert!((r.digits.unwrap().parse::<f64>().unwrap() - want).abs() < 1e-12, "{rows}");
    }
    contains(&[row], &[], &["b > 0 のとき √π e^(−a^2/(4 b))/√b", "b ≤ 0 では発散"]);
    contains(&[row], &[("a", 1.0), ("b", 2.0)], &["b > 0 のとき"]);
    // b ≤ 0 には値が無い
    for b in [0.0, -1.0] {
        assert!(matches!(exact(&[row], &[("a", 1.0), ("b", b)]).outcome, Outcome::NotExist(_)), "{b}");
    }
    decides(&[], &format!("{row} = sqrt(((pi)/(b)))e^(-((a^(2))/(4b)))"), &format!("{row} = sqrt(((pi)/(b)))e^(-((a^(2))/(2b)))"));
}

// ---------------------------------------------------------------- 拡張した複素平面

#[test]
fn infinity_is_a_value_only_when_declared() {
    let map = "T:ℂ∪⦃∞⦄→ℂ∪⦃∞⦄";
    for defs in [&["T(z)=((1)/(z)) @sphere"][..], &[map, "T(z)=((1)/(z))"]] {
        decides(defs, "T(0)=∞", "T(0)=0");
        decides(defs, "T(∞)=0", "T(∞)=1");
    }
    decides(&["S(w)=((w+i)/(w-i)) @sphere"], "S(i)=∞", "S(∞)=i");
    // 宣言が無ければ、値が無い
    for row in ["T(0)=∞", "T(0)=0", "T(∞)=0"] {
        contains(&["T(z)=((1)/(z))", row], &[], &["誤り", "定義されません"]);
    }
    // 宣言の行: 1 次分数変換は全単射。ほかの式では、標本の点から単射・全射を言わない
    let line = |rule: &str| Sheet::new(&[map, rule]).kind(0);
    assert!(line("T(z)=((1)/(z))").contains("全単射"), "{}", line("T(z)=((1)/(z))"));
    assert!(line("T(z)=((2z+i)/(z-3))").contains("全単射"));
    for rule in ["T(z)=z^(2)", "T(z)=((2z+2)/(z+1))"] {
        let k = line(rule);
        assert!(!k.contains("射でない") && !k.contains("全単射"), "{rule}: {k}");
    }
    // 値の側だけの宣言では、∞ は引数にならない
    let half = "T(z)=((1)/(z)) @tosphere";
    contains(&[half, "T(0)=∞"], &[], &["成り立つ（真）"]);
    contains(&[half, "T(∞)=0"], &[], &["定義されません"]);
    // 値のある点は、宣言が無くても今までどおり
    decides(&["T(z)=((1)/(z))"], "T(2)=((1)/(2))", "T(2)=∞");
}

// ---------------------------------------------------------------- 閉じた曲面

#[test]
fn flux_through_closed_surfaces() {
    let s = "S= ⦃(x,y,z)∣x^(2)+y^(2)+z^(2)=1⦄";
    let flux = "@intset((x,y),(x,y)∈S; {vec},{d_S})(F)";
    let near = |rows: &[&str], want: f64| assert!((value(rows, &[]) - want).abs() < 1e-12 * (1.0 + want.abs()), "{rows:?}: {}", value(rows, &[]));
    is(&[s, "F(x,y,z)=(x^(3),y^(3),z^(3))", flux], &[], r"\frac{12\pi}{5}");
    near(&[s, "F(x,y,z)=(x^(3),y^(3),z^(3))", flux], 12.0 * PI / 5.0);
    // div = 3x² + 2xy + 3z²
    is(&[s, "F(x,y,z)=(x^(3)+y,xy^(2),z^(3)-x)", flux], &[], r"\frac{8\pi}{5}");
    // 太字の F を、太字でない行で決めても
    is(&[s, "F(x,y,z)=(x,y,z)", "@intset((x,y),(x,y)∈S; {vec},{d_S})({vec_F})"], &[], r"4\pi");
    // 中心が (1, 0, 0)・半径 2: div = 2x + 2 の平均 4 に、体積 32π/3 を掛ける
    let moved = "S= ⦃(x,y,z)∣(x-1)^(2)+y^(2)+z^(2)=4⦄";
    is(&[moved, "F(x,y,z)=(x^(2),y,z)", flux], &[], r"\frac{128\pi}{3}");
    // 楕円面: 3 × 体積 8π/3
    decides(&["S= ⦃(x,y,z)∣((x^(2))/(4))+y^(2)+z^(2)=1⦄", "F(x,y,z)=(x,y,z)"], &format!("{flux} =8 pi"), &format!("{flux} =4 pi"));
    // 面積分: x の平均 1 に、面積 16π を掛ける
    is(&[moved, "@intset((x,y),(x,y)∈S; {d_S})(x)"], &[], r"16\pi");
    near(&["@intset((x,y,z),x^(2)+y^(2)+z^(2)=1; {d_S})(x^(2)+y^(3))"], 4.0 * PI / 3.0);
    // 左辺と右辺を入れ替えると、内向き
    is(&["@intset((x,y,z),1=x^(2)+y^(2)+z^(2); {vec},{d_S})((x,y,z))"], &[], r"-4\pi");
    // 半球（端のある曲面）は、今までの道のまま
    is(&["@intset((x,y,z),x^(2)+y^(2)+z^(2)=1, z>=0; {vec},{d_S})((x^(3),y^(3),z^(3)))"], &[], r"\frac{6\pi}{5}");
}

/// 成分が複素数の行列だけの行は、図が無くても誤りにしない（値は厳密値の道が出す）
#[test]
fn a_complex_matrix_alone_is_not_an_error() {
    for row in ["@intset((z),abs(z)=2; {d_z})((z*I-A)^(-1))", "⟦i,1;0,i⟧", "2 i ⟦1,1;0,1⟧"] {
        let k = says(&["A=⟦0,1;0,1⟧", row], &[]);
        assert!(k.contains("2×2 の行列") && !k.contains("描けません"), "{row}: {k}");
    }
}
