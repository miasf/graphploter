//! 代数的位相・極限の構成・関数解析の言葉の行。答えは手計算（真と偽を対で）。式は、画面が作る文（新しく打った行。`latexToSetText`）。

#[path = "common/sets.rs"]
mod sets;

use graph_core::equation::Plot;
use sets::Sets;

fn page(defs: &[&str]) -> Sets {
    defs.iter().fold(Sets::new().half(8.0), |s, d| s.def(d))
}

/// 種類の文と注（誤りなら、その文）
fn whole(s: &Sets, row: &str) -> String {
    match s.plot(row) {
        Ok(Plot::Scene(p)) => format!("{} ／ {}", s.read(row).unwrap_or_default(), p.notes.join(" ／ ")),
        Ok(_) => s.read(row).unwrap_or_default(),
        Err(e) => format!("誤り: {e}"),
    }
}

#[track_caller]
fn truths(defs: &[&str], rows: &[(&str, bool)]) {
    let s = page(defs);
    for (row, v) in rows {
        let got = whole(&s, row);
        assert!(got.starts_with(if *v { "成り立つ（真）" } else { "成り立たない（偽）" }), "{row}: {got}");
    }
}

#[track_caller]
fn says(defs: &[&str], row: &str, words: &[&str]) {
    let got = whole(&page(defs), row);
    for w in words {
        assert!(got.contains(w), "{row}: {got} に {w} が無い");
    }
}

/// 真とも偽とも言わない
#[track_caller]
fn unsure(defs: &[&str], rows: &[&str]) {
    let s = page(defs);
    for row in rows {
        let got = whole(&s, row);
        assert!(!got.contains("（真）") && !got.contains("（偽）"), "{row}: {got}");
        assert!(got.contains("決められません") || got.contains("計算できません") || got.contains("誤り"), "{row}: {got}");
    }
}

// ---- 図形の形 ----

#[test]
fn homeomorphic_or_not() {
    truths(&[], &[
        ("(0,1)≅ℝ", true),
        ("[0,1]≅ℝ", false),
        ("[0,1)≅(0,1)", false),
        ("[0,1]≅S^(1)", false),
        ("[0,1]/⦃0,1⦄≅S^(1)", true),
        ("[0,1]/⦃0,1⦄≅[0,1]", false),
        ("D^(2)/S^(1)≅S^(2)", true),
        ("D^(3)/S^(2)≅S^(3)", true),
        ("D^(3)/S^(2)≅S^(2)", false),
        ("{Sigma} S^(1)≅S^(2)", true),
        ("{Sigma} S^(2)≅S^(2)", false),
        ("S^(1)×S^(1)≅T^(2)", true),
        ("S^(1)∨S^(1)≅S^(1)", false),
        ("S^(2)≇S^(3)", true),
        ("S^(2)≇{Sigma} S^(1)", false),
        ("D^(2)∪_(S^(1))D^(2)≅S^(2)", true),
        ("T^(2)⋕S^(2)/(x∼-x)≅S^(2)/(x∼-x)⋕S^(2)/(x∼-x)⋕S^(2)/(x∼-x)", true),
        ("T^(2)⋕T^(2)≅T^(2)", false),
        ("(0,1)×(0,1)≅ℝ^(2)", true),
        ("[0,1]×[0,1]≅[0,1]", false),
        ("L(5,1)≅L(5,4)", true),
        ("L(5,1)≅L(5,2)", false),
    ]);
}

#[test]
fn glued_squares() {
    let square = "X=⦃(x,y)∣(x,y)∈[0,1]×[0,1]⦄";
    truths(&[square, "(0,t)∼(1,t)", "(s,0)∼(s,1)"], &[("X/(∼)≅T^(2)", true), ("X/(∼)≅S^(2)", false), ("{chi} (X/(∼))=0", true), ("{pi}_1(X/(∼))≅ℤ×ℤ", true)]);
    // クラインの壺: H₁ = ℤ ⊕ ℤ/2
    truths(&[square, "(0,t)∼(1,1-t)", "(s,0)∼(s,1)"], &[("X/(∼)≅T^(2)", false), ("{chi} (X/(∼))=0", true), ("H_1(X/(∼))≅ℤ⊕ℤ/2ℤ", true), ("H_1(X/(∼))≅ℤ×ℤ", false)]);
    truths(&["X=⦃x∣x∈([0,1])⦄", "0∼1"], &[("X/(∼)≅S^(1)", true), ("X/(∼)≅[0,1]", false)]);
}

#[test]
fn homotopy_equivalence() {
    truths(&[], &[
        ("S^(1)≃ℝ^(2)∖⦃0⦄", true),
        ("S^(1)≃ℝ^(3)∖⦃0⦄", false),
        ("ℝ^(4)∖⦃0⦄≃S^(3)", true),
        ("S^(2)≃D^(2)", false),
        ("S^(2)≄D^(2)", true),
        ("S^(2)∖⦃p,q,r⦄≃S^(1)∨S^(1)", true),
        // (2,0,0) は球面の点でないので、除く点は 1 つ
        ("S^(2)∖⦃(0,0,1),(2,0,0)⦄≅ℝ^(2)", true),
        ("S^(2)∖⦃(0,0,1),(0,1,0)⦄≅ℝ^(2)", false),
        ("ℝ^(2)∖⦃0,(0,0)⦄≃S^(1)", true),
        ("S^(2) は単連結", true),
        ("S^(1) は単連結", false),
        ("S^(1)×[0,1] は可縮", false),
        ("D^(3) は可縮", true),
        ("S^(2)/(x∼-x) は向き付け可能", false),
        ("S^(3)/(x∼-x) は向き付け可能", true),
        ("S^(0) は連結", false),
        ("S^(2) はコンパクト", true),
    ]);
    // S² ∨ S⁴ と ℂP² は、ホモロジーと基本群では分けられない
    unsure(&[], &["S^(2)∨S^(4)≃ℂP^(2)"]);
}

// ---- 基本群・ホモロジー ----

#[test]
fn fundamental_groups() {
    truths(&["X=S^(1)∨S^(1)", "Y=S^(1)×S^(2)"], &[
        ("{pi}_1(S^(1))≅ℤ", true),
        ("{pi}_1(S^(2))≅ℤ", false),
        ("{pi}_1(S^(2))≅0", true),
        ("{pi}_1(X)≅ℤ*ℤ", true),
        ("{pi}_1(X)≅F_2", true),
        ("{pi}_1(X)≅ℤ×ℤ", false),
        ("{pi}_1(X)≅F_3", false),
        ("{pi}_1(Y)≅ℤ", true),
        ("{pi}_1(X×S^(1))≅ℤ×F_2", true),
        ("{pi}_1(S^(3)/(x∼-x))≅ℤ/2ℤ", true),
        ("{pi}_1(T^(2))≅@dot(a,b∣aba^(-1)b^(-1))", true),
        ("{pi}_1(T^(2))≅@dot(a,b∣abab^(-1))", false),
        ("{pi}_1(T^(2)⋕T^(2))≅F_4", false),
        ("{pi}_2(S^(2))≅ℤ", true),
        ("{pi}_2(S^(1))≅ℤ", false),
    ]);
    says(&[], "{pi}_1(S^(1)∨S^(1))", &["ℤ * ℤ", "自由群 F₂"]);
    // 図形でない引数の π₁ は、今までどおり x 成分への射影
    says(&["A=⦃(1,2),(3,4)⦄"], "{pi}_1(A)", &["1, 3"]);
    truths(&["A=⦃(x,y)∣x^(2)+y^(2)<=1⦄"], &[("{pi}_1(A)=[-1,1]", true), ("{pi}_1(A)=[0,1]", false), ("{pi}_1(A)≅ℤ", false)]);
}

#[test]
fn homology_groups() {
    truths(&["X=S^(1)∨S^(2)"], &[
        ("H_2(S^(2))≅ℤ", true),
        ("H_1(S^(2))≅ℤ", false),
        ("H_1(T^(2))≅ℤ×ℤ", true),
        ("H_1(X)≅H_2(X)", true),
        ("H_1(S^(2)/(x∼-x))≅ℤ/2ℤ", true),
        ("H_2(S^(2)/(x∼-x))=0", true),
        ("H_2(S^(2)/(x∼-x);ℤ/2ℤ)≅ℤ/2ℤ", true),
        ("H^(2)(S^(2)/(x∼-x);ℤ)≅ℤ/2ℤ", true),
        ("{tilde_H}_0(S^(1))≅0", true),
        ("H_0(S^(1))≅0", false),
        ("H_2(D^(2),S^(1))≅ℤ", true),
        ("H_2(ℂP^(2))≅ℤ", true),
        ("H^(1)(T^(2))≅ℤ×ℤ", true),
        ("H^(1)(T^(2))≅ℝ^(2)", true),
        ("H^(1)(T^(2))≅ℝ", false),
    ]);
    says(&[], "H_1(T^(3))", &["ℤ³"]);
}

#[test]
fn euler_numbers() {
    truths(&[], &[
        ("{chi} (S^(2))=2", true),
        ("{chi} (T^(2))=2", false),
        ("{chi} (S^(2)/(x∼-x))=1", true),
        ("{chi} (S^(1)∨S^(1))= {chi} (S^(1))+ {chi} (S^(1))-1", true),
        ("{chi} (S^(2))= @sum(k,0,2) (-1)^(k) @rank H_(k)(S^(2))", true),
        ("{chi} (S^(2))= @sum(k,0,1) (-1)^(k) @rank H_(k)(S^(2))", false),
        ("b_1(T^(2))=2", true),
        ("@dim H_1(S^(2)/(x∼-x);ℚ)=0", true),
    ]);
    says(&[], "{chi} (Q)", &["誤り", "図形と読めません"]);
    truths(&["{chi} (Q)=8-12+6"], &[("{chi} (Q)=2", true), ("{chi} (Q)=3", false)]);
    // 形を決めていない図形
    truths(&[], &[("{chi} (X×Y)= {chi} (X) {chi} (Y)", true), ("{chi} (X×Y)= {chi} (X)+ {chi} (Y)", false), ("{chi} (A∪B)= {chi} (A)+ {chi} (B)- {chi} (A∩B)", true), ("{chi} (A∪B)= {chi} (A)+ {chi} (B)", false)]);
}

#[test]
fn boundary_matrices() {
    let ring = "@diff(1) = ⟦-1,0,1;1,-1,0;0,1,-1⟧";
    truths(&[ring, "@diff(2) = ⟦1;1;1⟧"], &[("@diff(1) @diff(2) =0", true), ("@ker @diff(1) / Im @diff(2) ≅0", true)]);
    truths(&[ring, "@diff(2) = ⟦1;1;-1⟧"], &[("@diff(1) @diff(2) =0", false)]);
    truths(&[ring, "@diff(2) =0"], &[("@ker @diff(1) / Im @diff(2) ≅ℤ", true), ("@ker @diff(1) / Im @diff(2) ≅ℤ×ℤ", false)]);
    // クラインの壺の 1 次: ℤ²/⟨(0, 2)⟩
    says(&["@diff(1) = ⟦0,0⟧", "@diff(2) = ⟦0;2⟧"], "@ker @diff(1) / Im @diff(2)", &["ℤ ⊕ ℤ/2ℤ"]);
    says(&["@diff(1) = ⟦1,1⟧", "@diff(2) = ⟦1;1⟧"], "@ker @diff(1) / Im @diff(2)", &["誤り", "≠ 0"]);
    says(&[ring], "@ker @diff(1) / Im @diff(2)", &["誤り", "∂_2 を決める行がありません"]);
}

#[test]
fn exact_sequences() {
    truths(&[], &[
        ("@sequence(0;;ℤ;2;ℤ;;ℤ/2ℤ;;0) は完全", true),
        ("@sequence(0;;ℤ;2;ℤ;;ℤ/3ℤ;;0) は完全", false),
        ("@sequence(0;;ℤ;0;ℤ;;ℤ;;0) は完全", false),
        ("@sequence(0;;ℤ;;ℤ×ℤ×ℤ;;ℤ;;0) は完全", false),
        ("@sequence(0;;ℤ/2ℤ;;ℤ/8ℤ;;ℤ/2ℤ;;0) は完全", false),
    ]);
    // 写像が書いていないので、ℤ ⊕ ℤ とも決まらない
    unsure(&[], &["@sequence(0;;ℤ;;ℤ×ℤ;;ℤ;;0) は完全"]);
}

#[test]
fn homotopy_ends() {
    let defs = ["f(x)=x", "g(x)=x^(2)", "H(x,t)=(1-t)f(x)+tg(x)"];
    truths(&defs, &[("H(x,0)=f(x)", true), ("H(x,1)=g(x)", true), ("H(x,1)=f(x)", false), ("H(x,0)=g(x)", false)]);
}

// ---- 極限の構成 ----

#[test]
fn inverse_and_direct_limits() {
    let threads = "L= ⦃(x_(n))∣((x_(n))∈@prod(n,1,∞) ℤ/3^(n)ℤ)∧({pi}_(n)(x_(n+1))=x_(n))⦄";
    truths(&[threads], &[("(1,1,1,…)∈L", true), ("(1,2,3,…)∈L", false), ("(1,4,13,40,…)∈L", true)]);
    truths(&["L= ⦃(x_(n))∣x_(n)∈ℤ/5^(n)ℤ,mod(( x_(n+1))-(x_(n)),5^(n))=0⦄"], &[("(1,6,31,156,…)∈L", true), ("(1,7,31,156,…)∈L", false)]);
    truths(&["X_(n)=([0,1+((1)/(n))])"], &[("@invlim(n) X_(n)=[0,1]", true), ("@invlim(n) X_(n)=[0,2]", false)]);
    truths(&["X_(n)=([0,1-((1)/(n))])"], &[("@colim(n) X_(n)=⦃x∣0<=x<1⦄", true), ("@colim(n) X_(n)=⦃x∣0<=x<=1⦄", false)]);
    truths(&[], &[("@colim(n) ((1)/(2^(n)))ℤ=ℤ @gauss(((1)/(2)))", true), ("@colim(n) ((1)/(2^(n)))ℤ=ℚ", false), ("@invlim(n) ℤ/p^(n)ℤ=@adic(ℤ,p)", true), ("@invlim(n) ℤ/2^(n)ℤ=@adic(ℤ,3)", false)]);
}

#[test]
fn fibre_products() {
    // {(x, y) ∣ x ≡ y (mod 2)}: 6·4/2 = 12 個、ℤ/12 と同型（(1, 1) の位数が 12）
    truths(&[], &[("ℤ/6ℤ×_(ℤ/2ℤ)ℤ/4ℤ≅ℤ/12ℤ", true), ("ℤ/6ℤ×_(ℤ/2ℤ)ℤ/4ℤ≅ℤ/2ℤ×ℤ/6ℤ", false), ("ℤ/4ℤ×_(ℤ/2ℤ)ℤ/4ℤ≅ℤ/8ℤ", false)]);
    truths(&[], &[("abs( ⦃(a,b)∣((a,b)∈ℤ/4ℤ×ℤ/6ℤ)∧(mod((a)-(b),2)=0)⦄ )=12", true)]);
}

// ---- 位相の定義 ----

#[test]
fn open_balls() {
    // 決めていない B(2,3) は、数との等号ならベータ関数、集合との関係なら開いた球
    truths(&[], &[("B(2,3)=((1)/(12))", true), ("B(1,2)⊆(-2,4)", true), ("B(1,2)⊆(0,4)", false), ("B(0,1)=(-1,1)", true), ("B((0,0),2)⊆B((0,0),1)", false)]);
    let row = "@forall(p∈V) @exists({varepsilon}∈(0,∞)) B(p, {varepsilon} )⊆V";
    for (set, v) in [("V=⦃(x,y)∣x^(2)+y^(2)<1⦄", true), ("V=⦃(x,y)∣x^(2)+y^(2)<=1⦄", false), ("V=⦃(x,y)∣y>x^(2)⦄", true), ("V=(0,1)", true), ("V=⦃x∣x∈([0,1])⦄", false)] {
        truths(&[set], &[(row, v)]);
    }
    truths(&["V=⦃(x,y)∣x^(2)+y^(2)<1⦄"], &[("@forall(p∈V) @exists(r∈(0,∞)) @forall(y∈[-∞,∞]×[-∞,∞]) @norm(p-y) <r⇒y∈V", true)]);
}

#[test]
fn finite_spaces_in_words() {
    let chain = ["X=(⦃1,2,3⦄)", "T=(⦃∅,⦃1⦄,⦃1,2⦄,X⦄)"];
    truths(&chain, &[
        ("(X,T) はハウスドルフ", false),
        ("(X,T) は T_0", true),
        ("(X,T) は T_1", false),
        ("(X,T) は連結", true),
        ("(X,T) はコンパクト", true),
        ("T は X の位相", true),
        ("⦃2,3⦄ は T の閉集合", true),
        ("⦃2,3⦄ は (X,T) で開", false),
    ]);
    truths(&["X=(⦃1,2⦄)", "T=(⦃∅,⦃1⦄,⦃2⦄,X⦄)"], &[("(X,T) はハウスドルフ", true), ("(X,T) は連結", false), ("(X,T) は連結でない", true)]);
    truths(&["X=(⦃1,2,3⦄)", "T=(⦃∅,⦃1⦄,⦃2⦄,X⦄)"], &[("T は X の位相", false), ("(X,T) は位相空間", false)]);
}

#[test]
fn single_point_sets() {
    truths(&["A=⦃x∣x∈([0,1))⦄"], &[("∂A= @fracpart(0)", false), ("∂A=⦃0,1⦄", true)]);
    truths(&["A=⦃x∣x∈([0,∞))⦄"], &[("∂A= @fracpart(0)", true)]);
}

// ---- 関数解析 ----

#[test]
fn complete_spaces() {
    truths(&[], &[
        ("ℝ は完備", true),
        ("ℚ は完備", false),
        ("(0,1) は完備", false),
        ("[0,1] は完備", true),
        ("L^(2)(ℝ) は完備", true),
        ("{ell} ^(2) はヒルベルト空間", true),
        ("{ell} ^(1) はヒルベルト空間", false),
        ("{ell} ^(1) はバナッハ空間", true),
        ("C([0,1]) は @lpnorm(*,∞) で完備", true),
        ("C([0,1]) は @lpnorm(*,1) で完備", false),
        ("ℚ は ℝ で稠密", true),
        ("ℤ は ℝ で稠密", false),
    ]);
}

#[test]
fn inclusions_of_power_spaces() {
    truths(&[], &[
        ("{ell} ^(1)⊆ {ell} ^(2)", true),
        ("{ell} ^(2)⊆ {ell} ^(1)", false),
        ("{ell} ^(3)⊂ {ell} ^(∞)", true),
        ("L^(2)([0,1])⊆L^(1)([0,1])", true),
        ("L^(1)([0,1])⊆L^(2)([0,1])", false),
        ("L^(2)(ℝ)⊆L^(1)(ℝ)", false),
        ("L^(1)(ℝ)⊆L^(2)(ℝ)", false),
        ("C([0,1])⊆L^(2)([0,1])", true),
    ]);
    unsure(&[], &["L^(2)([0,1])⊆L^(1)([0,2])"]);
}

#[test]
fn weak_and_strong_limits() {
    truths(&[], &[("e_(n)⇀0 in {ell} ^(2)", true), ("e_(n)⇀1 in {ell} ^(2)", false), ("e_(n)⇀0 in {ell} ^(1)", false), ("@tends((e_(n)),(0 in {ell} ^(2)))", false)]);
    truths(&["f_(n)(x)= sin nx"], &[("f_(n)⇀0 in L^(2)([0,2 pi ])", true), ("f_(n)⇀1 in L^(2)([0,2 pi ])", false), ("@tends((f_(n)),(0 in L^(2)([0,2 pi ])))", false)]);
    truths(&["f_(n)(x)=x^(n)"], &[("@tends((f_(n)),(0 in L^(2)([0,1])))", true)]);
    unsure(&["f_(n)(x)=x^(n)"], &["f_(n)⇀0 in L^(2)([0,1])"]);
}

#[test]
fn operators_in_words() {
    truths(&["T(x_1,x_2,…)=(x_1,((x_2)/(2)),((x_3)/(3)),…)"], &[("T はコンパクト作用素", true), ("T は有界", true)]);
    truths(&["T(x_1,x_2,…)=(x_1,x_2,x_3,…)"], &[("T はコンパクト作用素", false), ("T は有界作用素", true)]);
    truths(&["T(x_1,x_2,…)=(x_1,2x_2,3x_3,…)"], &[("T は有界作用素", false)]);
    truths(&["T(x_1,x_2,…)=(0,x_1,x_2,…)"], &[("@forall(x∈{ell} ^(2)) @norm(Tx) = @norm(x)", true), ("@forall(x∈{ell} ^(2)) @norm(Tx) <=((1)/(2)) @norm(x)", false), ("T はコンパクト", false)]);
    truths(&["T(x_1,x_2,…)=(x_2,x_3,…)"], &[("@forall(x∈{ell} ^(2)) @norm(Tx) = @norm(x)", false), ("@forall(x∈{ell} ^(2)) @norm(Tx) <= @norm(x)", true)]);
}
