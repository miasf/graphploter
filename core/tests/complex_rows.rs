//! 複素解析の、行どうしで決まる書き方（`core/src/complex_rows.rs`）: 展開の係数・収束半径・調和共役・リーマン球面・℘・
//! 半径が文字の円の積分・複素数の係数の微分方程式・経路に沿って続けた値・決めていない文字の極限・複素関数の行列式。
//!
//! 文は `latexToText` の出力（画面が使う行に渡す行も一緒に。`web/src/lib/views/complexRows.ts`）。答えは手計算。
//! 真の行には、符号・係数・名前・変数を変えた偽の行を置く。`…_right` は、直す前から正しかった行。

use graph_core::equation::Space;
use graph_core::eval::Params;
use graph_core::exact::Outcome;

fn params(rows: &[&str]) -> (Params, Vec<String>) {
    let mut params = Params::new();
    let mut plain = Vec::new();
    for r in rows {
        match r.strip_prefix('$').and_then(|r| r.split_once('=')) {
            Some((n, v)) => {
                let v = graph_core::equation::eval_constant_complex(v, &params).unwrap();
                params.insert(n.trim_matches(['{', '}']).into(), v);
            }
            None => plain.push(r.to_string()),
        }
    }
    (params, plain)
}

/// 行の種類の文と注か、誤りの文
fn said(rows: &[&str]) -> String {
    let (params, plain) = params(rows);
    let mut own = [plain[plain.len() - 1].clone()];
    let _defs = match graph_core::generic::install(&plain.join("\n"), &mut own, &params) {
        Ok(d) => d,
        Err(e) => return format!("誤り: {e}"),
    };
    graph_core::views::look(&own[0], &params, &Space::standard(), [-10.0, 10.0, -10.0, 10.0, -10.0, 10.0], true, "").map_or_else(|e| format!("誤り: {e}"), |l| l.kind)
}

/// 右下の厳密値の LaTeX（見つからなければ理由）
fn exact(rows: &[&str]) -> String {
    let (params, plain) = params(rows);
    let mut own = [plain[plain.len() - 1].clone()];
    let _defs = match graph_core::generic::install(&plain.join("\n"), &mut own, &params) {
        Ok(d) => d,
        Err(e) => return format!("誤り: {e}"),
    };
    let r = graph_core::exact::evaluate(&own[0], &params);
    match r.outcome {
        Outcome::Found(_) => r.latex,
        o => format!("{o:?}"),
    }
}

fn value(rows: &[&str]) -> num_complex::Complex64 {
    let (params, plain) = params(rows);
    let mut own = [plain[plain.len() - 1].clone()];
    let _defs = graph_core::generic::install(&plain.join("\n"), &mut own, &params).unwrap();
    graph_core::equation::eval_constant_complex(&own[0], &params).unwrap()
}

fn near(rows: &[&str], re: f64, im: f64) {
    let v = value(rows);
    assert!((v - num_complex::Complex64::new(re, im)).norm() < 1e-9 * (1.0 + re.hypot(im)), "{rows:?}: {v} ≠ {re} + {im}i");
}

/// 前の行 `before` の下で、行ごとの厳密値
fn values(before: &[&str], list: &[(&str, &str)]) {
    let mut wrong = Vec::new();
    for (row, want) in list {
        let mut rows = before.to_vec();
        rows.push(row);
        let got = exact(&rows);
        if got != *want {
            wrong.push(format!("{rows:?}\n   {got} ≠ {want}"));
        }
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

/// 前の行の下で、真の行と偽の行
fn decided(before: &[&str], yes: &[&str], no: &[&str]) {
    let mut wrong = Vec::new();
    for (list, head) in [(yes, "成り立つ（真）"), (no, "成り立たない（偽）")] {
        for row in list {
            let mut rows = before.to_vec();
            rows.push(row);
            let s = said(&rows);
            if !s.starts_with(head) {
                wrong.push(format!("{rows:?} は {head} のはず: {s}"));
            }
        }
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

fn tells(rows: &[&str], words: &[&str]) {
    let s = said(rows);
    for w in words {
        assert!(s.contains(w), "{rows:?} に「{w}」が無い: {s}");
    }
}

const CUBE: &str = "f(z)=((e^(z))/(z^(3)))";
const SERIES: &str = "f(z)= @sum(n,-∞,∞) c_(n)z^(n)";
const RESIDUE: &str = "((1)/(2 pi i)) @intset((z),abs(z)=1; {d_z})(f(z))";

// ---- 1. 展開の係数 ----

/// e^z/z³ = z⁻³ + z⁻² + z⁻¹/2 + 1/6 + z/24 + …
#[test]
fn laurent_coefficients() {
    for series in [SERIES, "f(z)= @sumset(n; ⊤) c_(n)(z-0)^(n)", "f(z)= @sum(n,-3,∞) c_(n)z^(n)", "@sum(n,-∞,∞) c_(n)z^(n)=f(z)"] {
        values(&[CUBE, series], &[("c_(-1)", r"\frac{1}{2}"), ("c_(-3)", "1"), ("c_(-4)", "0"), ("c_0", r"\frac{1}{6}"), ("c_1", r"\frac{1}{24}"), ("c_(-1)+c_0", r"\frac{2}{3}")]);
    }
    let row = format!("c_(-1)={RESIDUE}");
    decided(&[CUBE, SERIES], &[&row, "c_(-1)=((1)/(2))"], &["c_(-1)=((1)/(2 pi i)) @intset((z),abs(z)=1; {d_z})(zf(z))", "c_(-1)=1"]);
    // 行そのものは、係数を並べる
    tells(&[CUBE, SERIES], &["c_n", "c_{−1} = 1/2", "c_{0} = 1/6"]);
}

/// 名前・文字・中心を変えて。cos w/w² = w⁻² − 1/2 + w²/24、1/(z(z−1)) = (z−1)⁻¹ − 1 + (z−1) − …
#[test]
fn coefficients_with_other_names() {
    values(&["g(w)=((cos w)/(w^(2)))", "g(w)= @sum(k,-2,∞) b_(k)w^(k)"], &[("b_(-2)", "1"), ("b_(-1)", "0"), ("b_0", r"-\frac{1}{2}"), ("b_2", r"\frac{1}{24}")]);
    values(&["f(z)=((1)/(z(z-1)))", "f(z)= @sum(n,-∞,∞) a_(n)(z-1)^(n)"], &[("a_(-1)", "1"), ("a_0", "-1"), ("a_2", "-1"), ("a_3", "1")]);
    // 上の指数の無い展開: 1/(1−z) は |z| > 1 で −Σ_{n≥1} z⁻ⁿ
    values(&["f(z)=((1)/(1-z))", "abs(z)>1", "f(z)= @sum(n,1,∞) ((b_(n))/(z^(n)))"], &[("b_1", "-1"), ("b_5", "-1")]);
    values(&["f(z)= cot z", "f(z)= @sum(n,-1,∞) a_(n)z^(n)"], &[("a_(-1)", "1"), ("a_1", r"-\frac{1}{3}")]);
    // 真性特異点 e^{1/z} = Σ z^{-n}/n!
    values(&["f(z)=e^(1/z)", SERIES], &[("c_(-2)", r"\frac{1}{2}"), ("c_(-3)", r"\frac{1}{6}"), ("c_1", "0")]);
    // べき級数・重みのついた係数・枝のある関数の、特異点でない点
    values(&["f(z)=e^(z)", "f(z)= @sum(n,0,∞) a_(n)z^(n)"], &[("a_3", r"\frac{1}{6}")]);
    values(&["f(z)= sin z", "f(z)= @sum(n,0,∞) ((a_(n))/(n!))z^(n)"], &[("a_3", "-1"), ("a_4", "0"), ("a_5", "1")]);
    values(&["f(x)= ln (1+x)", "f(x)= @sum(n,0,∞) a_(n)x^(n)"], &[("a_3", r"\frac{1}{3}"), ("a_2", r"-\frac{1}{2}")]);
}

/// 主要部を別の和に書く。1/(z²(z−1)) = −z⁻² − z⁻¹ − 1 − z − …
#[test]
fn principal_part_in_another_sum() {
    values(&["f(z)=((1)/(z^(2)(z-1)))", "f(z)= @sum(n,0,∞) a_(n)z^(n)+ @sum(n,1,∞) ((b_(n))/(z^(n)))"], &[("b_1", "-1"), ("b_2", "-1"), ("b_3", "0"), ("a_0", "-1"), ("b_2+a_5", "-2")]);
}

/// 円環ごとの展開。1/((z−1)(z−2)): 1<|z|<2 では −Σ_{n≥1}z⁻ⁿ − Σ_{n≥0}zⁿ/2ⁿ⁺¹、|z|>2 では Σ_{n≥2}(2ⁿ⁻¹−1)z⁻ⁿ
#[test]
fn coefficients_in_a_ring() {
    let e = "((1)/((z-1)(z-2)))= @sum(n,-∞,∞) a_(n)z^(n)";
    values(&[e, "1< abs(z)<2"], &[("a_(-1)", "-1"), ("a_(-3)", "-1"), ("a_0", r"-\frac{1}{2}"), ("a_1", r"-\frac{1}{4}")]);
    values(&[e, "abs(z)>2"], &[("a_(-1)", "0"), ("a_(-2)", "1"), ("a_(-3)", "3"), ("a_0", "0")]);
    // 何も書かなければ、0 のまわり: Σ (1 − 2^{−n−1}) zⁿ
    values(&[e], &[("a_0", r"\frac{1}{2}"), ("a_1", r"\frac{3}{4}"), ("a_(-1)", "0")]);
    // 中に特異点のある円環では、展開が無い
    tells(&[e, "0< abs(z)<2", "a_(-1)"], &["誤り", "特異点 z = 1"]);
}

/// 決まらないものを、決めない
#[test]
fn coefficients_that_are_not_determined() {
    tells(&[CUBE, "c_(-1)"], &["誤り", "c が定義されていません", "展開の係数なら"]);
    tells(&[CUBE, &format!("c_(-1)={RESIDUE}")], &["展開の係数なら"]);
    // 極があるのに、番号が 0 から
    tells(&["g(w)=((cos w)/(w^(2)))", "g(w)= @sum(k,0,∞) b_(k)w^(k)", "b_0"], &["誤り", "2 位の極"]);
}

// ---- 2. 収束半径 ----

#[test]
fn radii_of_convergence() {
    values(
        &[],
        &[
            ("@sum(n,0,∞) (((z-1)^(n))/(3^(n))) の収束半径", "3"),
            ("@sum(n,0,∞) ((z^(n))/(n!)) の収束半径", r"\infty"),
            ("@sum(n,0,∞) n!z^(n) の収束半径", "0"),
            // 4ⁿz²ⁿ/n: |z| < 1/2
            ("@sum(n,1,∞) (((2z)^(2n))/(n)) の収束半径", r"\frac{1}{2}"),
            ("@sum(n,0,∞) nCr(2n,n) z^(n) の収束半径", r"\frac{1}{4}"),
        ],
    );
    values(&["f(z)= @sum(n,0,∞) (((z-i)^(n))/(2^(n)))"], &[("f(z) の収束半径", "2"), ("f の収束半径", "2")]);
    let s = "@sum(n,0,∞) (((z-1)^(n))/(3^(n))) の収束半径";
    decided(&[], &[&format!("{s} =3"), &format!("{s}は3")], &[&format!("{s} =2")]);
    // 定義の式と同じ
    decided(&["a_(n)=((1)/(3^(n)))"], &["@sum(n,0,∞) a_(n)z^(n) の収束半径 =((1)/(@limsup(n,∞) abs(a_(n))^(1/n)))"], &["@sum(n,0,∞) a_(n)z^(n) の収束半径 =((2)/(@limsup(n,∞) abs(a_(n))^(1/n)))"]);
}

/// z のべき級数だけの行は、収束する円板の図
#[test]
fn a_power_series_row_draws_its_disc() {
    tells(&["@sum(n,0,∞) (((z-1)^(n))/(3^(n)))"], &["不等式の領域", "収束半径は 3（中心 1）"]);
    tells(&["@sum(n,1,∞) ((z^(n))/(n^(2)))"], &["収束半径は 1（中心 0）"]);
    // 周の上に確かめられない点があれば、集合とは言わない
    tells(&["@sum(n,1,∞) ((z^(n^(2)))/(n))"], &["誤り"]);
}

#[test]
fn radii_by_definition_right() {
    values(&["a_(n)=((1)/(3^(n)))"], &[("((1)/(@limsup(n,∞) abs(a_(n))^(1/n)))", "3"), ("@lim(n,∞) abs(((a_(n))/(a_(n+1))))", "3")]);
}

// ---- 3. 偏角の原理 ----

#[test]
fn argument_principle_right() {
    values(&["f(z)=z^(3)-1"], &[("((1)/(2 pi i)) @intset((z),abs(z)=2; {d_z})(((f'(z))/(f(z))))", "3")]);
    // 零点 3 つ・|z| < 2 の中の極は 0 だけ
    values(&["f(z)=((z^(3)-1)/((z-3)z))"], &[("((1)/(2 pi i)) @intset((z),abs(z)=2; {d_z})(((f'(z))/(f(z))))", "2")]);
}

// ---- 4. 調和共役 ----

#[test]
fn harmonic_conjugates() {
    let u = "u=x^(2)-y^(2)+x";
    for rows in [
        vec![u, "{invertible} (u+iv)"],
        vec!["u(x,y)=x^(2)-y^(2)+x", "{invertible} (u+iv)"],
        vec![u, "f=u+iv", "{invertible} (f)"],
        vec![u, "u+iv は正則関数"],
        vec![u, "v は u の調和共役"],
        // コーシー・リーマンの方程式そのもの
        vec![u, "@diff(x) u = @diff(y) v", "@diff(y) u =- @diff(x) v"],
        vec![u, "@diff(y) v = @diff(x) u", "@diff(x) v =- @diff(y) u"],
    ] {
        values(&rows, &[("v", "2xy+y+C")]);
    }
    values(&["u(x,y)=e^(x) cos y", "{invertible} (u+iv)"], &[("v", r"e^{x}\sin y+C"), ("v(0,((pi)/(2)))-v(0,0)", "1")]);
    // 実部の方を求める: i(x²−y²) + … → 2xy の相手は x² − y²
    values(&["v=2xy", "{invertible} (u+iv)"], &[("u", "x^{2}-y^{2}+C")]);
    decided(&[u, "{invertible} (u+iv)"], &["@diff(x) v =2y", "@lap v=0"], &[]);
}

/// ln|z| の相手は偏角（arctan）。微分で確かめる: v_y = x/(x²+y²)
#[test]
fn the_conjugate_of_the_logarithm() {
    decided(&["u=((1)/(2)) ln (x^(2)+y^(2))", "{invertible} (u+iv)"], &["@diff(y) v =((x)/(x^(2)+y^(2)))"], &[]);
}

#[test]
fn no_conjugate_of_a_function_that_is_not_harmonic() {
    tells(&["u=x^(2)+y^(2)", "{invertible} (u+iv)", "v"], &["ありません", "ラプラシアンが 4"]);
    tells(&["u=x^(2)y", "v は u の調和共役", "v"], &["ありません", "2y"]);
}

#[test]
fn statements_of_holomorphy() {
    decided(&["u=x^(2)-y^(2)", "v=2xy"], &["{invertible} (u+iv)"], &["{invertible} (v+iu)"]);
    // z̄ の関数
    decided(&["u=x^(2)-y^(2)", "v=-2xy"], &[], &["{invertible} (u+iv)"]);
    decided(&["f(z)=z^(2)"], &["{invertible} (f)", "f は正則関数"], &[]);
    decided(&["f(z)=e^(z) sin z"], &["{invertible} (f(z))"], &[]);
    decided(&["f(z)= conj(z)"], &[], &["{invertible} (f)"]);
    decided(&["h(w)= abs(w)^(2)"], &[], &["{invertible} (h)"]);
    // 式を決めていない f は、仮定の行
    tells(&["{invertible} (f)"], &["f を正則関数とします"]);
    // 決めていない定数があっても
    decided(&["u=x^(2)-y^(2)", "v=2xy+C"], &["{invertible} (u+iv)"], &[]);
    tells(&["u=x^(2)-y^(2)+x", "{invertible} (u+iv)"], &["v = 2xy+y+C", "そのときに限り正則"]);
}

#[test]
fn invertible_matrices_right() {
    decided(&["A= ⟦1,2;3,4⟧"], &["{invertible} (A)"], &[]);
    decided(&["A= ⟦1,2;2,4⟧"], &[], &["{invertible} (A)"]);
}

// ---- 5. リーマン球面 ----

const OUTSIDE: &str = "A= ⦃z∣(z∈(ℂ∪⦃∞⦄))∧(abs(z)>1)⦄";

#[test]
fn sets_on_the_riemann_sphere() {
    for a in [OUTSIDE, "A= ⦃z∣(z∈(ℂ∪⦃∞⦄))∧(abs(z)>1)⦄ ∪⦃∞⦄", "A= ⦃z∣(z∈ℂ)∧(abs(z)>1)⦄ ∪⦃∞⦄", "A=(ℂ∪⦃∞⦄)∖⦃z∣(z∈ℂ)∧(abs(z)<=1)⦄"] {
        decided(&[a], &["∞∈A", "2i∈A", "0∉A"], &["∞∉A", "0∈A", "1∈A"]);
        tells(&[a], &["∞（球の北極）も入ります"]);
    }
    decided(&["B= ⦃z∣(z∈(ℂ∪⦃∞⦄))∧(abs(z)<=2)⦄"], &["∞∉B", "2∈B"], &["∞∈B"]);
    // 1/∞ = 0
    decided(&["B= ⦃z∣(z∈(ℂ∪⦃∞⦄))∧(abs(((1)/(z)))<1)⦄"], &["∞∈B"], &[]);
    // (z−1)/(z+1) → 1
    decided(&["B= ⦃w∣(w∈(ℂ∪⦃∞⦄))∧(abs(((w-1)/(w+1)))<1)⦄"], &[], &["∞∈B"]);
    decided(&[], &["∞∈(ℂ∪⦃∞⦄)"], &["∞∈ℂ"]);
    // 有限個の点を除いた球面・除いた残り
    decided(&["A=(ℂ∪⦃∞⦄)∖⦃0,∞⦄"], &["1∈A", "∞∉A"], &["∞∈A", "0∈A"]);
    decided(&["A=⦃0,∞⦄", "B=(ℂ∪⦃∞⦄)∖A"], &["1∈B"], &["0∈B", "∞∈B"]);
    tells(&["A= ⦃w∣(w∈(ℂ∪⦃∞⦄))∧(w≠0)⦄"], &["A の定義"]);
}

#[test]
fn comparing_sets_on_the_sphere() {
    decided(&[OUTSIDE, "B= ⦃z∣(z∈(ℂ∪⦃∞⦄))∧(abs(z)>2)⦄"], &["B⊆A"], &["A⊆B"]);
    // 平面の部分は入っても、∞ だけが入らない
    decided(&["A= ⦃z∣(z∈ℂ)∧(abs(z)>1)⦄", "B= ⦃z∣(z∈(ℂ∪⦃∞⦄))∧(abs(z)>2)⦄"], &[], &["B⊆A"]);
    decided(&[OUTSIDE, "B=(ℂ∪⦃∞⦄)∖A"], &["1∈B"], &["∞∈B"]);
}

/// 立体射影で球面に写した図
#[test]
fn pictures_on_the_sphere() {
    tells(&[OUTSIDE, "A の球の図"], &["陰関数（不等式で切り取り）", "北極 (0, 0, 1) で、この集合に入ります"]);
    tells(&["B= ⦃z∣(z∈ℂ)∧(abs(z)<1)⦄", "B の球の図"], &["陰関数（不等式で切り取り）", "入りません"]);
}

#[test]
fn infinity_that_is_not_decided() {
    // Re ∞ には値が無い
    tells(&["B= ⦃z∣(z∈(ℂ∪⦃∞⦄))∧(Re z>0)⦄", "∞∈B"], &["誤り", "決まりません"]);
    // 図は描ける
    tells(&["B= ⦃z∣(z∈(ℂ∪⦃∞⦄))∧(Re z>0)⦄"], &["B の定義", "∞ が入るかは決められません"]);
}

// ---- 6. ℘ ----

const SQUARE: &str = "{Lambda} =ℤ+iℤ";
const DEFINITION: &str = "{wp} (z)=((1)/(z^(2)))+ @sumset({omega}; {omega} ∈ {Lambda} ∖⦃0⦄) (((1)/((z- {omega} )^(2)))-((1)/({omega} ^(2))))";

/// 正方形の格子の ℘(1/2) = Γ(1/4)⁴/(8π)（レムニスケートの定数から）、℘(i/2) はその −1 倍
#[test]
fn weierstrass_values() {
    let e1 = 3.625_609_908_221_908_3_f64.powi(4) / (8.0 * std::f64::consts::PI);
    near(&[SQUARE, "{wp_Lambda} (((1)/(2)))"], e1, 0.0);
    near(&[SQUARE, "{wp_Lambda} (((i)/(2)))"], -e1, 0.0);
    // 定義の式をそのまま書いた行でも
    near(&[SQUARE, DEFINITION, "{wp} (((1)/(2)))"], e1, 0.0);
    near(&[SQUARE, DEFINITION, "{wp} (((7)/(2))+3i)"], e1, 0.0);
    // g₂ = 4e₁²、g₃ = 0
    near(&[SQUARE, "60 @sumset({omega}; {omega} ∈ {Lambda} ∖⦃0⦄) ((1)/({omega} ^(4)))"], 4.0 * e1 * e1, 0.0);
    near(&[SQUARE, "@sumset({omega}; {omega} ∈ {Lambda} ∖⦃0⦄) ((1)/({omega} ^(6)))"], 0.0, 0.0);
    // 2 倍の格子では 1/4 倍、横に 2 倍の点で
    near(&["L=2ℤ+2iℤ", "{wp_L} (1)"], e1 / 4.0, 0.0);
}

/// 定義の和を、格子の点を近い順に直に足した値と比べる（400×400 の四角。残りは 1/N² くらい）
#[test]
fn weierstrass_against_the_direct_sum() {
    use num_complex::Complex64 as C;
    for (row, w1, w2) in [(SQUARE, C::new(1.0, 0.0), C::new(0.0, 1.0)), ("{Lambda} =ℤ+(((1)/(3))+2i)ℤ", C::new(1.0, 0.0), C::new(1.0 / 3.0, 2.0))] {
        let z = C::new(0.3, 0.2);
        let mut s = 1.0 / (z * z);
        for m in -400i32..=400 {
            for n in -400i32..=400 {
                if (m, n) != (0, 0) {
                    let w = w1 * m as f64 + w2 * n as f64;
                    s += 1.0 / ((z - w) * (z - w)) - 1.0 / (w * w);
                }
            }
        }
        let v = value(&[row, "{wp_Lambda} (0.3+0.2i)"]);
        assert!((v - s).norm() < 1e-4 * s.norm(), "{row}: {v} と {s}");
    }
}

#[test]
fn weierstrass_identities() {
    decided(
        &[SQUARE],
        &[
            "{wp_Lambda} (z+1)= {wp_Lambda} (z)",
            "{wp_Lambda} (z+3-2i)= {wp_Lambda} (z)",
            "{wp_Lambda} (-z)= {wp_Lambda} (z)",
            "{wp_Lambda} '(-z)=- {wp_Lambda} '(z)",
            // 正方形の格子は i 倍で変わらない
            "{wp_Lambda} (iz)=- {wp_Lambda} (z)",
            "{wp_Lambda} (((1+i)/(2)))=0",
            "{wp_Lambda} '(((1)/(2)))=0",
            "{wp_Lambda} '(z)^(2)=4 {wp_Lambda} (z)^(3)-g_2 {wp_Lambda} (z)-g_3",
            "{wp_Lambda} ''(z)=6 {wp_Lambda} (z)^(2)-((g_2)/(2))",
        ],
        &[
            "{wp_Lambda} (z+((1)/(2)))= {wp_Lambda} (z)",
            "{wp_Lambda} (iz)= {wp_Lambda} (z)",
            "{wp_Lambda} '(-z)= {wp_Lambda} '(z)",
            "{wp_Lambda} (((1)/(2)))=0",
            "{wp_Lambda} '(z)^(2)=4 {wp_Lambda} (z)^(3)-g_2 {wp_Lambda} (z)+1",
            "{wp_Lambda} ''(z)=6 {wp_Lambda} (z)^(2)",
        ],
    );
    decided(&[SQUARE, DEFINITION], &["{wp} (z+1)= {wp} (z)", "{wp} (z+i)= {wp} (z)"], &["{wp} (z+((i)/(2)))= {wp} (z)"]);
    // 正三角形の格子は 60° 回しても変わらない: ℘(ρz) = ρ⁻²℘(z)、g₂ = 0
    let hexagon = "{Lambda} =ℤ+e^(i pi /3)ℤ";
    decided(&[hexagon], &["{wp_Lambda} (e^(i pi /3)z)=e^(-2i pi /3) {wp_Lambda} (z)"], &["{wp_Lambda} (iz)=- {wp_Lambda} (z)"]);
    near(&[hexagon, "g_2"], 0.0, 0.0);
    // 番号で書いた格子・微分の級数
    decided(&["{Lambda} = ⦃m+ni∣m,n∈ℤ⦄"], &["{wp_Lambda} (z+1)= {wp_Lambda} (z)"], &["{wp_Lambda} (z+((1)/(2)))= {wp_Lambda} (z)"]);
    decided(&[SQUARE], &["{wp_Lambda} '(z)=-2 @sumset({omega}; {omega} ∈ {Lambda}) ((1)/((z- {omega} )^(3)))"], &["{wp_Lambda} '(z)=2 @sumset({omega}; {omega} ∈ {Lambda}) ((1)/((z- {omega} )^(3)))"]);
    decided(&["$tau=1+2i", "{Lambda} =ℤ+ tau ℤ"], &["{wp_Lambda} (z+ tau )= {wp_Lambda} (z)"], &["{wp_Lambda} (z+i)= {wp_Lambda} (z)"]);
    // 別の格子: 周期は格子の元だけ
    decided(&["{Lambda} =2ℤ+3iℤ"], &["{wp_Lambda} (z+2)= {wp_Lambda} (z)", "{wp_Lambda} (z+2-3i)= {wp_Lambda} (z)"], &["{wp_Lambda} (z+1)= {wp_Lambda} (z)", "{wp_Lambda} (iz)=- {wp_Lambda} (z)"]);
}

#[test]
fn weierstrass_rows() {
    // z の関数だけの行・定義の行は、x + iy の関数の図
    for row in ["{wp_Lambda} (z)", DEFINITION] {
        tells(&[SQUARE, row], &["z = f(x, y)", "℘ は格子 Λ の関数", "絶対値 |f(x+iy)|"]);
    }
    tells(&["{wp} (z)"], &["誤り", "格子が決まっていません"]);
    // 不変量に名前を付ける行は、値（スライダー）の行
    tells(&[SQUARE, "g_2=60 @sumset({omega}; {omega} ∈ {Lambda} ∖⦃0⦄) ((1)/({omega} ^(4)))"], &["パラメータ"]);
    // 絶対収束しない和には、値を付けない
    tells(&[SQUARE, "@sumset({omega}; {omega} ∈ {Lambda} ∖⦃0⦄) ((1)/({omega} ^(2)))"], &["誤り", "絶対収束しない"]);
    // 冪集合の ℘(A) は、そのまま
    tells(&["A=⦃1,2⦄", "{wp} (A)"], &["冪集合"]);
}

// ---- 7. 番号の付いた座標の微分 ----

#[test]
fn wirtinger_derivatives() {
    let bare = |s: &str| s.split('=').next().unwrap_or_default().to_string();
    for (row, want) in [
        ("@diff(z_1) @diff({bar_z2}) (z_1 {bar_z2} )", "1"),
        ("@diff({bar_z}) abs(z)^(2)", "z"),
        ("@diff({bar_z1}) (z_1 {bar_z1} )", "z_{1}"),
        ("@diff({bar_z1}) (z_1z_2)", "0"),
        ("@diff(z_1) (z_1z_2)", "z_{2}"),
        ("@diff(z) abs(z)^(2)", r"{\bar{z}}"),
    ] {
        assert_eq!(bare(&exact(&[row])), want, "{row}");
    }
}

// ---- 8. 複素数の係数の微分方程式 ----

#[test]
fn complex_differential_equations() {
    for rows in [vec!["y'=iy", "y(0)=1"], vec!["y'=iy, y(0)=1"], vec!["@diff(x) y =iy", "y(0)=1"]] {
        values(&rows, &[("y( pi )", "-1"), ("y(((pi)/(2)))", "i")]);
        decided(&rows, &["y( pi )=-1"], &["y( pi )=1"]);
    }
    // 名前・階数・強制項を変えて
    values(&["u'(t)=(1+i)u(t)", "u(0)=2"], &[("u( pi )", r"-2e^{\pi}")]);
    values(&["y''=-y", "y(0)=1", "y'(0)=i"], &[("y(((pi)/(2)))", "i"), ("y'( pi )", "-i")]);
    // y = i(1 − e^{ix})
    values(&["y'=iy+1, y(0)=0"], &[("y( pi )", "2i")]);
    values(&["y'=2iy, y(0)=3"], &[("y(((pi)/(4)))", "3i")]);
    // 実数の t の関数としても
    decided(&["u'=iu", "u(0)=1"], &["abs(u(t))=1", "u( pi )+1=0"], &["u( pi )-1=0"]);
    // 線形でない方程式も、積 y·1 と読まない。1/(1−i) = (1+i)/2
    decided(&["y'=iy^(2), y(0)=1"], &["y(1)=(1+i)/2"], &["y(1)=i", "y(1)=1"]);
}

#[test]
fn real_differential_equations_right() {
    values(&["y'=-y, y(0)=1"], &[("y(1)", r"\frac{1}{e}")]);
}

// ---- 9. 経路に沿って続けた値 ----

#[test]
fn values_carried_along_a_path() {
    let round = "{gamma} (t)= @cases(e^(it),0<=t<=2 pi)";
    values(&[round], &[("sqrt(z) の {gamma} に沿った解析接続", "-1"), ("log z の {gamma} に沿った解析接続", r"2\pi i"), ("ln z を {gamma} に沿って続けた値", r"2\pi i"), ("z^(1/3) の {gamma} に沿った解析接続", r"-\frac{1}{2}+\frac{\sqrt{3}}{2}i")]);
    decided(&[round], &["ln z の {gamma} に沿った解析接続 =2 pi i", "sqrt(z) の {gamma} に沿った解析接続 =-1"], &["ln z の {gamma} に沿った解析接続 =0", "sqrt(z) の {gamma} に沿った解析接続 =1"]);
    // 主値と分けて言う
    tells(&[round, "sqrt(z) の {gamma} に沿った解析接続"], &["終わりの値は −1", "主値は 1"]);
    // 2 周・逆向き・回らない円・半周
    values(&["{gamma} (t)= @cases(e^(it),0<=t<=4 pi)"], &[("sqrt(z) の {gamma} に沿った解析接続", "1"), ("ln z の {gamma} に沿った解析接続", r"4\pi i")]);
    values(&["C(t)= @cases(e^(-it),0<=t<=2 pi)"], &[("ln z の C に沿った解析接続", r"-2\pi i")]);
    values(&["{gamma} (t)= @cases(3+e^(it),0<=t<=2 pi)"], &[("sqrt(z) の {gamma} に沿った解析接続", "2")]);
    values(&["{gamma} (t)= @cases(e^(it),0<=t<= pi)"], &[("sqrt(z) の {gamma} に沿った解析接続", "i")]);
    // √(z²−1) は、±1 の両方を回ると元に戻り、1 だけを回ると符号が変わる
    values(&["{gamma} (t)= @cases(2e^(it),0<=t<=2 pi)"], &[("sqrt(z^(2)-1) の {gamma} に沿った解析接続", r"\sqrt{3}")]);
    values(&["{gamma} (t)= @cases(1+e^(it),0<=t<=2 pi)"], &[("sqrt(z^(2)-1) の {gamma} に沿った解析接続", r"-\sqrt{3}")]);
    // 主値の切れ目の上（ln(−1) = πi）から出て戻る。0 は回らない
    values(&["{gamma} (t)= @cases(e^(it),0<=t<=2 pi)"], &[("ln (z-2) の {gamma} に沿った解析接続", r"\pi i"), ("z^(i) の {gamma} に沿った解析接続", r"e^{-2\pi}")]);
    // 枝分かれの点を通る道
    tells(&["{gamma} (t)= @cases(t,-1<=t<=1)", "sqrt(z) の {gamma} に沿った解析接続"], &["誤り", "枝分かれの点"]);
    tells(&["sqrt(z) の {gamma} に沿った解析接続"], &["誤り", "経路 γ が決まっていません"]);
}

// ---- 10. 半径が文字の円 ----

const SMALL: &str = "@intset((z),abs(z)= {varepsilon}; {d_z})(((1)/(z(z-1))))";
const ROUND_R: &str = "@intset((z),abs(z)=r; {d_z})(((1)/(z(z-1))))";

/// 1/(z(z−1)) の留数は 0 で −1、1 で 1
#[test]
fn circles_with_a_letter() {
    values(&["0< {varepsilon} <1"], &[(SMALL, r"-2\pi i")]);
    values(&["{varepsilon} ∈(0,1)"], &[(SMALL, r"-2\pi i")]);
    values(&["0<r<1"], &[(ROUND_R, r"-2\pi i"), ("((1)/(2 pi i)) @intset((z),abs(z)=r; {d_z})(((1)/(sin z)))", "1")]);
    values(&["r>1"], &[(ROUND_R, "0")]);
    values(&["R>2"], &[("@intset((z),abs(z)=R; {d_z})(((1)/(z^(2)+1)))", "0"), ("@intset((z),abs(z)=R; {d_z})(((z)/(z^(2)+1)))", r"2\pi i")]);
    decided(&["0< {varepsilon} <1"], &[&format!("{SMALL} =-2 pi i")], &[&format!("{SMALL} =2 pi i")]);
    // 極の方が動く: a が円の中
    values(&["0<a<1"], &[("@intset((z),abs(z)=1; {d_z})(((1)/(z-a)))", r"2\pi i")]);
}

#[test]
fn circles_by_cases() {
    for before in [vec![], vec!["r>0"]] {
        let mut rows = before.clone();
        rows.push(ROUND_R);
        // 範囲の行が無ければ、スライダーのある行と同じ表
        let words = if before.is_empty() { ["0 < r < 1 のとき −2 π i", "r > 1 のとき 0", "r = 1 のとき 値なし"] } else { ["0 < r < 1 のとき −2πi", "r > 1 のとき 0", "r = 1 では"] };
        tells(&rows, &words);
        let zero = format!("{ROUND_R} =0");
        rows.pop();
        rows.push(&zero);
        tells(&rows, &["r > 1 のときだけ成り立つ"]);
    }
    // 端で極が円の上に乗る
    tells(&["0<r<=1", ROUND_R], &["0 < r < 1 のとき −2πi", "r = 1 では"]);
    // 中心が 1: −1 までの距離は 2。留数は 1 で 1/2、−1 で −1/2
    tells(&["r>0", "@intset((z),abs(z-1)=r; {d_z})(((1)/(z^(2)-1)))"], &["0 < r < 2 のとき πi", "r > 2 のとき 0"]);
    tells(&["@intset((z),abs(z-1)=r; {d_z})(((1)/(z^(2)-1)))"], &["0 < r < 2 のとき π i", "r > 2 のとき 0"]);
    // 文字の残る値: 1/((z−a)(az−1)) の a での留数は 1/(a²−1)
    tells(&["0<a<1", "@intset((z),abs(z)=1; {d_z})(((1)/((z-a)(az-1))))"], &["0 < a < 1 のとき", "a²−1"]);
}

// ---- 11. 決めていない文字の残る極限 ----

#[test]
fn limits_with_an_open_letter() {
    for (row, words) in [
        ("@lim(z,0) ((az)/(z))=1", "a = 1 のときだけ成り立つ（真）"),
        ("@lim(z,0) ((az)/(z))=2", "a = 2 のときだけ成り立つ（真）"),
        ("@lim(x,0) ((sin (bx))/(x))=3", "b = 3 のときだけ成り立つ（真）"),
        ("@lim(x,0) (((1+x)^(a)-1)/(x))=5", "a = 5 のときだけ成り立つ（真）"),
        ("@lim(x,2) (x^(2)+c)=1", "c = −3 のときだけ成り立つ（真）"),
        ("@lim(x,1) ((x^(2)-1)/(x-1))=a", "a = 2 のときだけ成り立つ（真）"),
        ("@lim(z,0) ((az)/(z))=b", "a = b のときだけ成り立つ（真）"),
        ("@lim(x,∞) ((ax+1)/(x))=2", "a = 2 のときだけ成り立つ（真）"),
        ("@lim(x,0) ((a^(2)x)/(x))=4", "a = −2, 2 のときだけ成り立つ（真）"),
        ("@lim(x,0) ((a^(2)x)/(x))=-4", "成り立たない（偽）。どの実数 a でも"),
        ("@lim(x,0) ((ax)/(x))=a", "成り立つ（真）"),
        ("@lim(z,0) ((az)/(z))", ": a（"),
        // 文字の値で様子の変わる極限は、前からの答え
        ("@lim(x,∞) e^(ax)=0", "a < 0 のとき成り立つ（真）"),
    ] {
        tells(&[row], &[words]);
    }
    // スライダーがあれば、その値
    decided(&["$a=1"], &["@lim(z,0) ((az)/(z))=1"], &["@lim(z,0) ((az)/(z))=2"]);
}

// ---- 12. 複素関数の、実数の写像としての行列式 ----

#[test]
fn real_determinants_of_complex_functions() {
    decided(&["f(z)=z^(2)"], &["@det Df= abs(f'(z))^(2)"], &["@det Df= abs(f'(z))"]);
    decided(&["g(w)=e^(w)"], &["@det Dg= abs(e^(z))^(2)"], &["@det Dg= abs(e^(z))"]);
    values(&["f(z)=z^(2)"], &[("@det Df(1+i)", "8")]);
    // 向きを裏返す写像は負: z̄ は −1、z + 2z̄ は 1 − 4
    values(&["f(z)= conj(z)"], &[("@det Df", "-1")]);
    values(&["g(z)=z+2 conj(z)"], &[("@det Dg", "-3")]);
    tells(&["g(z)=z+2 conj(z)", "@det Dg= abs(g'(z))^(2)"], &["誤り", "正則でない"]);
    // 式を決めない、正則な f
    values(&["{invertible} (f)"], &[("@det Df", r"\left|f'(z)\right|^{2}")]);
    decided(&["{invertible} (f)"], &["@det Df= abs(f'(z))^(2)"], &[]);
    tells(&["{invertible} (f)", "@det Df= abs(f'(z))"], &["いつも成り立つ式ではありません"]);
}

/// 決めていない関数 f(…) は、文字の積と読まない
#[test]
fn open_functions_are_not_letters() {
    for row in ["@lim(h,0) ((f(1+h)-f(1))/(h))=2", "@intset((z),abs(z)=1; {d_z})(f(z))", "@intset((z),abs(z)=1; {d_z})(((f(z))/(z)))"] {
        tells(&[row], &["誤り", "f"]);
    }
}

/// 前の一覧の注が、同じ文の別の行に残らない
#[test]
fn notes_do_not_leak_between_sheets() {
    let _ = said(&[CUBE, SERIES, "c_(-1)"]);
    let s = said(&["c_(n)=2^(n)", "c_(-1)"]);
    assert!(!s.contains("展開"), "{s}");
}

/// 行列の「正則」は可逆のこと。成分に x や i があっても、正則関数の行と読まない
#[test]
fn invertible_matrices_are_not_holomorphic_rows() {
    for m in ["A=⟦x,1;1,2⟧", "A=⟦i,1;1,2⟧"] {
        let s = said(&[m, "{invertible}(A)"]);
        assert!(s.contains("数とスライダー"), "{m}: {s}");
    }
    let s = said(&["A=⟦2,1;1,2⟧", "{invertible}(A)"]);
    assert!(s.contains("真"), "{s}");
}

// ---- まだ答えられない行（今は、答えを出さずに断る） ----

#[test]
#[ignore = "偶数番と奇数番で大きさの違う係数の、上極限の計算が無い（答えは 1/3）"]
fn radius_of_an_alternating_root() {
    values(&[], &[("@sum(n,0,∞) (2+(-1)^(n))^(n)z^(n) の収束半径", r"\frac{1}{3}")]);
}

#[test]
#[ignore = "半径が文字の円の積分は、留数で計算する。z̄ のある式は、円の上で z̄ = r²/z と直す段が無い（答えは 0）"]
fn conjugates_on_circles_of_letter_radius() {
    values(&["r>0"], &[("@intset((z),abs(z)=r; {d_z})(((conj(z))/(z)))", "0")]);
}

#[test]
#[ignore = "決めていない文字が 2 つとも分母・分子にある条件（a = 2b、b ≠ 0）の言い方が無い"]
fn limits_with_a_condition_on_two_letters() {
    let s = said(&["@lim(x,0) ((sin(a x))/(sin(b x)))=2"]);
    assert!(s.contains("のときだけ成り立つ"), "{s}");
}
