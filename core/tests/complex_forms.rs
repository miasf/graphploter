//! 複素の形式 dz・dz̄ と ∂・∂̄（文書 39 の WF6）: z の見分け・係数・∂ と ∂̄・積分・2 つの複素数。
//! 文は `latexToText` の出力（LaTeX からの読みは web/src/lib/latexForms.test.ts）。答えは手計算。真の行には、符号か係数を 1 つ変えた偽の行を対で置く。

#[path = "common/view.rs"]
mod view;

use graph_core::eval::Params;
use num_complex::Complex64;
use std::f64::consts::PI;
use view::Sheet;

const TRUE: &str = "成り立つ（真）";
const FALSE: &str = "成り立たない（偽）";
const GENERAL: &str = "一般には成り立たない";

fn kind(rows: &[&str]) -> String {
    Sheet::new(rows).kind(rows.len() - 1)
}

fn error(rows: &[&str]) -> String {
    Sheet::new(rows).error(rows.len() - 1)
}

/// 前の行 `before` の下で、真の行と偽の行
fn decided(before: &[&str], yes: &[&str], no: &[&str]) {
    let mut wrong = Vec::new();
    for (list, heads) in [(yes, &[TRUE][..]), (no, &[FALSE, GENERAL][..])] {
        for row in list {
            let mut rows = before.to_vec();
            rows.push(row);
            let said = match Sheet::new(&rows).read(rows.len() - 1) {
                Ok(l) => l.kind,
                Err(e) => format!("誤り: {e}"),
            };
            if !heads.iter().any(|h| said.starts_with(h)) {
                wrong.push(format!("{rows:?} は {} のはず: {said}", heads[0]));
            }
        }
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

/// 最後の行の値（実部と虚部）
fn value_with(rows: &[&str], ps: &[(&str, f64)]) -> Result<Complex64, String> {
    let params: Params = ps.iter().map(|(n, v)| (n.to_string(), Complex64::new(*v, 0.0))).collect();
    let mut own = [rows[rows.len() - 1].to_string()];
    let _defs = graph_core::generic::install(&rows.join("\n"), &mut own, &params)?;
    graph_core::equation::eval_constant_complex(&own[0], &params)
}

fn is_with(rows: &[&str], ps: &[(&str, f64)], re: f64, im: f64) {
    let v = value_with(rows, ps).unwrap_or_else(|e| panic!("{rows:?}: {e}"));
    assert!((v - Complex64::new(re, im)).norm() < 1e-6 * (1.0 + re.hypot(im)), "{rows:?}: {v} ≠ {re} + {im}i");
}

fn is(rows: &[&str], re: f64, im: f64) {
    is_with(rows, &[], re, im);
}

// ---- 1. z の見分け ----

#[test]
fn z_is_complex_only_when_the_row_says_so() {
    for rows in [&["conj(z) dz"][..], &["i z dz"], &["dz∧d conj(z)"], &["f(z)=conj(z)", "f(z) dz"], &["z=x+iy", "z dz"], &["@cl(∂)(z conj(z))"]] {
        let k = kind(rows);
        assert!(k.contains("z = x+iy の複素数と読みました"), "{rows:?}: {k}");
    }
    // 3 次元の実の座標: 読みを変えない
    for (rows, want) in [
        (&["x dy∧dz"][..], "2 次の微分形式 x dy∧dz"),
        (&["z dz"], "1 次の微分形式 z dz"),
        (&["f(z)=z^2", "d f"], "1 次の微分形式 2z dz"),
        (&["z dx+x dz"], "1 次の微分形式 z dx + x dz"),
        (&["dx∧dy∧dz"], "3 次の微分形式 dx∧dy∧dz"),
    ] {
        let k = kind(rows);
        assert!(k.contains(want) && !k.contains("複素"), "{rows:?}: {k}");
    }
    // i があっても、x, y と並べば第 3 の座標
    let k = kind(&["i x dy∧dz"]);
    assert!(k.contains("z は、x, y と並ぶ実の座標と読みました"), "{k}");
    // 境界の ∂ は、集合のまま
    let k = kind(&["B=⦃z∣(z∈ℂ)∧(1<abs(z)<2)⦄", "i∈∂B"]);
    assert!(k.starts_with(TRUE), "{k}");
    assert!(error(&["∂(x+1)"]).contains("∂ の後には集合を書いてください"));
    assert!(!Sheet::new(&["D=⦃(x,y)∣x^2+y^2<=1⦄", "∂(D)"]).read(1).is_ok_and(|l| l.kind.contains("複素")));
}

#[test]
fn a_row_decides_what_z_is() {
    decided(&["z=x+iy"], &["dz∧dx=-i dx∧dy", "dz=dx+i dy"], &["dz∧dx=i dx∧dy", "dz=dx-i dy"]);
    decided(&["z=s+i t"], &["dz∧d conj(z)=-2i ds∧dt", "@cl(∂)(s^2+t^2)=z d conj(z)"], &["dz∧d conj(z)=2i ds∧dt", "@cl(∂)(s^2+t^2)=z dz"]);
    // 極座標: dz = e^{iθ}(dr + i r dθ)
    decided(&["z=r e^(i theta)"], &["dz∧d conj(z)=-2i r dr∧d theta", "dz=e^(i theta)(dr+i r d theta)"], &["dz∧d conj(z)=-2i dr∧d theta", "dz=e^(i theta)(dr-i r d theta)"]);
}

// ---- 2. 複素の係数の形式 ----

#[test]
fn dz_and_its_conjugate() {
    decided(
        &[],
        &[
            "dz∧d conj(z)=-2i dx∧dy",
            "((i)/(2))dz∧d conj(z)=dx∧dy",
            "d conj(z)∧dz=2i dx∧dy",
            "dz=dx+i dy",
            "d conj(z)=dx-i dy",
            "dz∧dz=0",
            "dz+d conj(z)=2dx",
            "conj(dz)=d conj(z)",
            "Re(conj(z) dz)=x dx+y dy",
            "Im(conj(z) dz)=x dy-y dx",
            "d(z^2)=2z dz",
            "d(z conj(z))=conj(z) dz+z d conj(z)",
            "d(conj(z) dz)=d conj(z)∧dz",
            "((d conj(z))/(conj(z)))=((z d conj(z))/(abs(z)^(2)))",
            "dw∧d conj(w)=-2i du∧dv",
            "(x+i y)(dx+i dy)=z dz",
            "d(e^(z))=e^(z) dz",
            "conj(z dw)=conj(z) d conj(w)",
        ],
        &[
            "dz∧d conj(z)=2i dx∧dy",
            "((i)/(2))dz∧d conj(z)=-dx∧dy",
            "d conj(z)∧dz=-2i dx∧dy",
            "dz=dx-i dy",
            "d conj(z)=dx+i dy",
            "dz∧d conj(z)=0",
            "dz+d conj(z)=2i dy",
            "conj(dz)=dz",
            "Re(conj(z) dz)=x dx-y dy",
            "Im(conj(z) dz)=y dx-x dy",
            "d(z^2)=2conj(z) dz",
            "d(z conj(z))=conj(z) dz-z d conj(z)",
            "d(conj(z) dz)=dz∧d conj(z)",
            "((d conj(z))/(conj(z)))=((conj(z) d conj(z))/(abs(z)^(2)))",
            "dw∧d conj(w)=-2i dv∧du",
            "(x+i y)(dx+i dy)=conj(z) dz",
            "d(e^(z))=e^(conj(z)) dz",
            "conj(z dw)=z d conj(w)",
        ],
    );
}

#[test]
fn answers_are_shown_in_both_bases() {
    for (rows, parts) in [
        (&["dz∧d conj(z)"][..], &["(1, 1) 形式", "dz∧dz̄", "−2i dx∧dy"][..]),
        (&["d(z conj(z))∧dz"], &["(1, 1) 形式", "−z dz∧dz̄"]),
        (&["conj(z) dz"], &["(1, 0) 形式", "z̄ dz"]),
        (&["d(z conj(z))"], &["z̄ dz + z dz̄", "2x dx + 2y dy"]),
    ] {
        let k = kind(rows);
        assert!(parts.iter().all(|p| k.contains(p)), "{rows:?}: {k}");
    }
}

// ---- 3. ∂ と ∂̄ ----

#[test]
fn dolbeault_operators() {
    decided(
        &["f(z)=z^2 conj(z)"],
        &[
            "∂f=2abs(z)^(2) dz",
            "@cl(∂)f=z^(2) d conj(z)",
            "d f=∂f+@cl(∂)f",
            "∂^(2)f=0",
            "@cl(∂)^(2)f=0",
            "∂@cl(∂)f=-@cl(∂)∂f",
            "∂@cl(∂)f=2z dz∧d conj(z)",
            "@diff(z) f dz=∂f",
            "@cl(∂)f=(@diff({bar_z}) f) d conj(z)",
            "(@diff({bar_z}) f)=((1)/(2))(@diff(x) f+i @diff(y) f)",
            "@diff(z) f=((1)/(2))(@diff(x) f-i @diff(y) f)",
            "(@diff({bar_z}) f)=z^2",
            "d ∂f=@cl(∂)∂f",
        ],
        &[
            "∂f=abs(z)^(2) dz",
            "@cl(∂)f=z^(2) dz",
            "d f=∂f-@cl(∂)f",
            "∂@cl(∂)f=0",
            "@cl(∂)∂f=0",
            "∂@cl(∂)f=@cl(∂)∂f",
            "∂@cl(∂)f=2conj(z) dz∧d conj(z)",
            "@diff(z) f dz=@cl(∂)f",
            "@cl(∂)f=(@diff({bar_z}) f) dz",
            "(@diff({bar_z}) f)=((1)/(2))(@diff(x) f-i @diff(y) f)",
            "(@diff({bar_z}) f)=(@diff(x) f+i @diff(y) f)",
            "(@diff({bar_z}) f)=conj(z)^2",
            "d ∂f=∂@cl(∂)f",
        ],
    );
}

#[test]
fn holomorphic_is_no_conjugate_part() {
    for f in ["z^(3)-2z", "e^(z)", "sin(z)", "((1)/(z))", "cos(z)+i z", "((z-1)/(z+1))"] {
        decided(&[&format!("f(z)={f}")], &["@cl(∂)f=0", "(@diff({bar_z}) f)=0", "∂f+@cl(∂)f=d f", "∂f+@cl(∂)f=f'(z) dz"], &["@cl(∂)f=dz", "∂f+@cl(∂)f=0"]);
    }
    for f in ["abs(z)^(2)", "conj(z)", "Re(z)", "Im(z)+z", "abs(z)", "e^(conj(z))"] {
        decided(&[&format!("f(z)={f}")], &["d f=∂f+@cl(∂)f"], &["@cl(∂)f=0", "(@diff({bar_z}) f)=0", "∂f=d f"]);
    }
    // x, y で書いた関数（コーシー–リーマン）
    decided(&["f(x,y)=x^2-y^2+2i x y"], &["@cl(∂)f=0"], &["∂f=0"]);
    decided(&["f(x,y)=x^2-y^2-2i x y"], &["∂f=0"], &["@cl(∂)f=0"]);
}

#[test]
fn values_without_parentheses() {
    decided(&[], &["@cl(∂)e^(z)=0", "@cl(∂)sin z=0", "∂sin z=cos z dz", "@cl(∂)e^(conj(z))=e^(conj(z)) d conj(z)"], &["@cl(∂)e^(conj(z))=0", "@cl(∂)sin z=dz", "∂sin z=-cos z dz", "∂e^(z)=0"]);
    // u + iv と書いた関数
    decided(&["u(x,y)=x^2-y^2", "v(x,y)=2x y", "f=u+i v"], &["@cl(∂)f=0"], &["∂f=0"]);
    decided(&["u(x,y)=x^2-y^2", "v(x,y)=-2x y", "f=u+i v"], &["∂f=0"], &["@cl(∂)f=0"]);
    // x, y で書いた行の係数は、x, y のまま
    let k = kind(&["f(x,y)=x^2+y^2", "∂f"]);
    assert!(k.contains("(1, 0) 形式") && k.contains("(x−iy) dz"), "{k}");
}

#[test]
fn vectors_are_put_into_complex_forms() {
    is(&["(dz∧d conj(z))((1,0),(0,1))"], 0.0, -2.0);
    is(&["(dz∧d conj(z))((0,1),(1,0))"], 0.0, 2.0);
    is(&["z=x+iy", "dz((1,2))"], 1.0, 2.0);
    is(&["{omega}=conj(z) dz", "{omega}_((3,4))((1,0))"], 3.0, -4.0);
}

#[test]
fn any_smooth_function() {
    decided(
        &[],
        &["∂@cl(∂)f=-@cl(∂)∂f", "@cl(∂)@cl(∂)f=0", "d f=∂f+@cl(∂)f", "@cl(∂)f=(@diff({bar_z}) f) d conj(z)"],
        &["∂@cl(∂)f=@cl(∂)∂f", "@cl(∂)f=0", "d f=∂f-@cl(∂)f", "@cl(∂)f=(@diff({bar_z}) f) dz"],
    );
}

#[test]
fn operators_on_forms_and_harmonic_functions() {
    decided(
        &["{omega}=conj(z) dz", "h_1(x,y)=x^3-3x y^2", "g(x,y)=x^2+y^2"],
        &["@cl(∂){omega}=d {omega}", "∂{omega}=0", "@cl(∂){omega}=-dz∧d conj(z)", "∂@cl(∂)h_1=0", "2i∂@cl(∂)g=4dx∧dy"],
        &["@cl(∂){omega}=0", "∂{omega}=d {omega}", "@cl(∂){omega}=dz∧d conj(z)", "∂@cl(∂)g=0", "2i∂@cl(∂)g=-4dx∧dy"],
    );
}

// ---- 4. 積分 ----

#[test]
fn an_integral_of_a_form_is_the_contour_integral() {
    let d = "D=⦃(x,y)∣x^2+y^2<=4⦄";
    let c = "C=⦃(x,y)∣x^2+y^2=4⦄";
    // 形式の道（{form}）と、経路の道（{d_z}）
    is(&[c, "{omega}=conj(z) dz", "@intset((x,y),(x,y)∈C;{form})({omega})"], 0.0, 8.0 * PI);
    is(&["@intset((z),abs(z)=2;{d_z})(conj(z))"], 0.0, 8.0 * PI);
    is(&[c, "{omega}=((dz)/(z))", "@intset((x,y),(x,y)∈C;{form})({omega})"], 0.0, 2.0 * PI);
    is(&[c, "{omega}=z^(2) dz", "@intset((x,y),(x,y)∈C;{form})({omega})"], 0.0, 0.0);
    is(&["{gamma}(t)=2e^(i t)", "{omega}=conj(z) dz", "@intset((x,y),(x,y)∈{gamma};{form})({omega})"], 0.0, 8.0 * PI);
    is(&["C=⦃z∣abs(z)=2⦄", "{omega}=conj(z) dz", "@intset((x,y),(x,y)∈C;{form})({omega})"], 0.0, 8.0 * PI);
    // 領域の側
    is(&[d, "@intset((x,y),(x,y)∈D;{form})(d conj(z)∧dz)"], 0.0, 8.0 * PI);
    is(&[d, "f(z)=conj(z)", "@intset((x,y),(x,y)∈D;{form})(@cl(∂)f∧dz)"], 0.0, 8.0 * PI);
    is(&[d, "f(z)=abs(z)^2+conj(z)", "@intset((x,y),(x,y)∈D;{form})(d(f dz))"], 0.0, 8.0 * PI);
    is(&["D=⦃z∣abs(z)<=2⦄", "@intset((x,y),(x,y)∈D;{form})(((i)/(2))dz∧d conj(z))"], 4.0 * PI, 0.0);
    // z∈ℂ と「かつ」のある範囲（円環の面積 3π と、上半円）
    is(&["D=⦃z∣(z∈ℂ)∧(1<=abs(z)<=2)⦄", "@intset((x,y),(x,y)∈D;{form})(((i)/(2))dz∧d conj(z))"], 3.0 * PI, 0.0);
    is(&["D=⦃z∣(abs(z)<=2)∧(Im(z)>=0)⦄", "@intset((x,y),(x,y)∈D;{form})(((i)/(2))dz∧d conj(z))"], 2.0 * PI, 0.0);
    // 向きの無い密度 |dz∧dz̄| = 2 dA
    is(&[d, "@intset((x,y),(x,y)∈D;{form})(abs(dz∧d conj(z)))"], 8.0 * PI, 0.0);
    // 境界の上の {d_z}
    is(&[d, "@intset((x,y),(x,y)∈∂(D);{d_z})(conj(z))"], 0.0, 8.0 * PI);
    // 打ち消し合った実部に、丸めのごみ（−5·10⁻¹⁸）を残さない。小さくても本当の値（面積 10⁻⁶π の 2 倍）は残す
    let clean = value_with(&[d, "@intset((x,y),(x,y)∈∂(D);{d_z})(conj(z))"], &[]).unwrap();
    assert_eq!(clean.re, 0.0, "{clean}");
    let small = value_with(&["D=⦃(x,y)∣x^2+y^2<=1/1000000⦄", "@intset((x,y),(x,y)∈∂(D);{d_z})(1+conj(z))"], &[]).unwrap();
    assert!((small.im / (2e-6 * PI) - 1.0).abs() < 1e-6, "{small}");
}

#[test]
fn both_sides_of_the_theorem() {
    decided(
        &["D=⦃(x,y)∣x^2/4+y^2<=1⦄", "f(z)=conj(z)"],
        &["@intset((x,y),(x,y)∈∂(D);{d_z})(f)=@intset((x,y),(x,y)∈D;{form})(@cl(∂)f∧dz)", "@intset((x,y),(x,y)∈∂(D);{d_z})(conj(z))=4pi i"],
        &["@intset((x,y),(x,y)∈∂(D);{d_z})(f)=-@intset((x,y),(x,y)∈D;{form})(@cl(∂)f∧dz)", "@intset((x,y),(x,y)∈∂(D);{d_z})(conj(z))=2pi i"],
    );
}

#[test]
fn the_cauchy_pompeiu_formula() {
    // f(a) = 1/(2πi) ∮ f/(z−a) dz + 1/(2πi) ∬ (∂f/∂z̄)/(z−a) dz∧dz̄。f = z̄、D は半径 2 の円板、a = 1/2
    let rows = |last: &'static str| vec!["D=⦃(x,y)∣x^2+y^2<=4⦄", "f(z)=conj(z)", last];
    // 円の上では z̄ = 4/z なので、∮ z̄/(z−a) dz = 0
    is_with(&rows("@intset((x,y),(x,y)∈∂(D);{d_z})(((f(z))/(z-a)))"), &[("a", 0.5)], 0.0, 0.0);
    // 等式の行のまま（∂̄f∧dz = −∂f/∂z̄ dz∧dz̄ なので、面の側を引く）
    for (f, yes, no) in [("f(z)=conj(z)", "1/2", "-1/2"), ("f(z)=z^2", "1/4", "1/2")] {
        let formula = |v: &str| format!("((1)/(2pi i))@intset((x,y),(x,y)∈∂(D);{{d_z}})(((f(z))/(z-1/2)))-((1)/(2pi i))@intset((x,y),(x,y)∈D;{{form}})(((1)/(z-1/2))(@cl(∂)f∧dz))={v}");
        decided(&["D=⦃(x,y)∣x^2+y^2<=4⦄", f], &[], &[&formula(no)]);
        // 正しい値とは 10⁻⁹ より近いが、面の積分は数値なので、等しいとは言わない
        let row = formula(yes);
        let said = Sheet::new(&["D=⦃(x,y)∣x^2+y^2<=4⦄", f, &row]).read(2).unwrap().kind;
        assert!(said.starts_with("真か偽か、数値では決められません") || f == "f(z)=z^2" && said.starts_with(TRUE), "{row}: {said}");
    }
    // 残りの面の側だけで f(a) = 1/2
    is_with(&rows("((1)/(2pi i))@intset((x,y),(x,y)∈D;{form})((@diff({bar_z}) f)((1)/(z-a))dz∧d conj(z))"), &[("a", 0.5)], 0.5, 0.0);
}

// ---- 5. 2 つの複素数 ----

#[test]
fn two_complex_variables() {
    decided(
        &["f(z_1,z_2)=z_1 {bar_z2}"],
        &[
            "dz_1∧d {bar_z2}=-d {bar_z2}∧dz_1",
            "∂f={bar_z2} dz_1",
            "@cl(∂)f=z_1 d {bar_z2}",
            "∂@cl(∂)f=dz_1∧d {bar_z2}",
            "@cl(∂)(z_1 z_2)=0",
            "dz_1∧d conj(z_1)=-2i dx_1∧dy_1",
            "dz_1∧d {bar_z1}∧dz_2∧d {bar_z2}=-4dx_1∧dy_1∧dx_2∧dy_2",
        ],
        &[
            "dz_1∧d {bar_z2}=d {bar_z2}∧dz_1",
            "∂f=z_1 d {bar_z2}",
            "@cl(∂)f={bar_z2} dz_1",
            "∂@cl(∂)f=d {bar_z2}∧dz_1",
            "@cl(∂)(z_1 {bar_z2})=0",
            "dz_1∧d conj(z_1)=-2i dx_2∧dy_2",
            "dz_1∧d {bar_z1}∧dz_2∧d {bar_z2}=4dx_1∧dy_1∧dx_2∧dy_2",
        ],
    );
}

#[test]
fn the_laplacian_is_four_times_the_mixed_derivative() {
    for f in ["f(z)=abs(z)^(2)", "f(z)=z^2 conj(z)", "f(x,y)=abs(x+i y)^(4)", "f(z)=e^(conj(z))+Re(z)^3"] {
        decided(&[f], &["(@diff(z) @diff({bar_z}) f)=((1)/(4))@lap f", "d f=∂f+@cl(∂)f"], &["d f=∂f-@cl(∂)f"]);
    }
    decided(&["f(z)=abs(z)^(2)"], &["(@diff(z) @diff({bar_z}) f)=1"], &["(@diff(z) @diff({bar_z}) f)=@lap f", "(@diff(z) @diff({bar_z}) f)=2"]);
    // d だけの行でも、|x+iy| を実数の絶対値と取り違えない
    decided(&["f(x,y)=abs(x+i y)^(2)"], &["d f=2x dx+2y dy"], &["d f=2x dx-2y dy"]);
}

#[test]
fn another_letter_keeps_its_orientation() {
    decided(&[], &["d{zeta}∧d conj({zeta})=-2i d{xi}∧d{eta}"], &["d{zeta}∧d conj({zeta})=2i d{xi}∧d{eta}"]);
    let k = kind(&["d{zeta}∧d conj({zeta})"]);
    assert!(k.contains("−2i dξ∧dη"), "{k}");
}

#[test]
fn fubini_study() {
    decided(
        &[],
        &["∂@cl(∂)ln(1+abs(z)^(2))=((dz∧d conj(z))/((1+abs(z)^(2))^(2)))"],
        &["∂@cl(∂)ln(1+abs(z)^(2))=((dz∧d conj(z))/(1+abs(z)^(2)))"],
    );
    let k = kind(&["∂@cl(∂)ln(1+abs(z_1)^(2)+abs(z_2)^(2))"]);
    assert!(k.contains("(1, 1) 形式"), "{k}");
}

// ---- 断る ----

#[test]
fn what_is_missing_is_said() {
    let e = error(&["z=x+iy", "@cl(∂)(t^2)"]);
    assert!(e.contains("どの複素数の"), "{e}");
    // z = re^{iθ} の行があれば、r, θ のまま計算する
    let k = kind(&["z=r e^(i theta)", "@cl(∂)(z conj(z))"]);
    assert!(k.contains("r dr") && k.contains("r² dθ"), "{k}");
}

/// 自分自身を使う漸化式の行があっても、右辺をたどる手間が枝分かれで増えない（前は 4 分の 1 秒の行が 5 分止まった）
#[test]
fn a_recurrence_does_not_branch() {
    let rows = ["D(i,j)=D(i-1,j)+D(i,j-1)+D(i-1,j-1)+D(j,i)+D(i,i)+D(j,j)", "f(z)=conj(z)", "@cl(∂)f=d conj(z)", "x dy"];
    decided(&rows[..2], &rows[2..3], &[]);
    let _ = Sheet::new(&["D(i,j)=D(i-1,j)+D(i,j-1)+D(i-1,j-1)+D(j,i)+D(i,i)+D(j,j)", "D(2,3) dx"]).read(1);
    // 複素数の関数が自分自身を使えば断る
    assert!(error(&["f(z)=z f(z-1)+f(z-2)", "@cl(∂)f=0"]).contains("自身を使っています"));
}

/// 範囲の定義の中だけにあるスライダーも、答えの条件に書く（値を変えると偽になるのに、条件なしで「真」と言わない）
#[test]
fn a_truth_that_depends_on_a_slider_inside_a_region_says_so() {
    let d = "D=⦃(x,y)∣x^2+y^2<=a⦄";
    let at = |row: &str, a: f64| Sheet::new(&[d, row]).param("a", a).kind(1);
    for row in ["@intset((x,y),(x,y)∈∂(D);{d_z})(conj(z))=4pi i", "@intset((x,y),(x,y)∈D;{d_A})(1)=2pi", "(1,1)∈D"] {
        let (yes, no) = (at(row, 2.0), at(row, 1.0));
        assert!(yes.starts_with("成り立つ（真）") && yes.contains("（a = 2 のとき）"), "{row}: {yes}");
        assert!(no.starts_with("成り立たない（偽）") && no.contains("a = 1 のとき"), "{row}: {no}");
    }
    // 関数・曲線の定義の中のスライダーも
    for rows in [["f(x)=a x", "@int(x,0,1)f(x)=1"], ["{gamma}(t)=(a cos t,a sin t)", "{gamma}(0)=(2,0)"], ["f(x)=a x", "@forall(x∈ℝ) f(x)=2x"]] {
        let at = |a: f64| Sheet::new(&rows).param("a", a).kind(1);
        let (yes, no) = (at(2.0), at(1.0));
        assert!(yes.starts_with("成り立つ（真）（a = 2 のとき）"), "{rows:?}: {yes}");
        assert!(no.starts_with("成り立たない（偽）") && no.contains("a = 1 のとき"), "{rows:?}: {no}");
    }
    // 両辺とも書いた組でも、数だけなら真偽（前は「図形なし（どの点も解）」）
    let pair = |a: f64| Sheet::new(&["(a,0)=(2,0)"]).param("a", a).kind(0);
    assert!(pair(2.0).starts_with("成り立つ（真）（a = 2 のとき）"), "{}", pair(2.0));
    assert!(pair(1.0).starts_with("成り立たない（偽）（a = 1 のとき）"), "{}", pair(1.0));
    // スライダーの無い範囲では、条件を書かない
    let plain = kind(&["D=⦃(x,y)∣x^2+y^2<=2⦄", "@intset((x,y),(x,y)∈D;{d_A})(1)=2pi"]);
    assert!(!plain.contains("のとき"), "{plain}");
}

// ---- 極座標の行・縁ごとの値（文書 39 の「残したもの」の続き） ----

/// z = re^{iθ} の行があるときの ∂・∂̄。x + iy の行と同じ等式が、同じ真偽になる
#[test]
fn dolbeault_in_polar_coordinates() {
    let p = "z=r e^(i theta)";
    decided(
        &[p],
        &[
            "@cl(∂)(r^(2))=z d conj(z)",
            "∂(r^(2))=conj(z) dz",
            "@cl(∂)(z conj(z))=z d conj(z)",
            "@cl(∂)(z^(2))=0",
            "∂(z^(2))=2z dz",
            "∂(r^(2))+@cl(∂)(r^(2))=2r dr",
            "@cl(∂)(z d conj(z))=0",
            "∂(z d conj(z))=-2i r dr∧d theta",
            "@cl(∂)(@cl(∂)(r^(3)))=0",
            "∂@cl(∂)(r^(2))=dz∧d conj(z)",
        ],
        &[
            "@cl(∂)(r^(2))=conj(z) dz",
            "∂(r^(2))=z d conj(z)",
            "@cl(∂)(z conj(z))=conj(z) d conj(z)",
            "@cl(∂)(conj(z)^(2))=0",
            "∂(z^(2))=z dz",
            "∂(r^(2))+@cl(∂)(r^(2))=r dr",
            "@cl(∂)(conj(z) dz)=0",
            "∂(z d conj(z))=2i r dr∧d theta",
            "@cl(∂)(r^(3))=0",
            "∂@cl(∂)(r^(2))=-dz∧d conj(z)",
        ],
    );
    // 別の文字・対数の座標
    decided(&["z=e^(s+i t)"], &["@cl(∂)(z^(3))=0", "∂(s)=((dz)/(2z))"], &["@cl(∂)(conj(z)^(3))=0", "∂(s)=((dz)/(z))"]);
    let k = kind(&[p, "@cl(∂)(r^(2))"]);
    assert!(k.contains("dr") && k.contains("dθ"), "{k}");
}

/// 縁の曲線ごとの値が、1 つの複素数で並ぶ
#[test]
fn each_curve_has_one_complex_value() {
    let ring = "M=⦃z∣1<=abs(z)<=2⦄";
    let rows = [ring, "@intset((x,y),(x,y)∈∂(M); {form})(conj(z) dz)"];
    let k = kind(&rows);
    assert!(k.contains("r = 2 → 8πi") && k.contains("r = 1 → −2πi") && k.contains("合計 6πi"), "{k}");
    assert_eq!(k.matches("ごとの").count(), 1, "{k}");
    is(&rows, 0.0, 6.0 * PI);
    is(&[ring, "@intset((x,y),(x,y)∈∂(M); {d_z})(((1)/(z)))"], 0.0, 0.0);
    let k = kind(&[ring, "@intset((x,y),(x,y)∈∂(M); {d_z})(((1)/(z)))"]);
    assert!(k.contains("r = 2 → 2πi") && k.contains("r = 1 → −2πi"), "{k}");
    // 実部と虚部の両方: ∮ z̄(1+i) dz = 2πi(1+i) = −2π + 2πi
    is(&["D=⦃z∣abs(z)<=1⦄", "@intset((x,y),(x,y)∈∂(D); {form})((1+i)conj(z) dz)"], -2.0 * PI, 2.0 * PI);
    is(&[ring, "@intset((x,y),(x,y)∈∂(M); {form},{rev})(conj(z) dz)"], 0.0, -6.0 * PI);
}

/// 等式の行: 縁ごとの値と、決まらない点の理由
#[test]
fn the_reason_a_residue_appears() {
    let d = "D=⦃z∣abs(z)<=1⦄";
    let row = |by: &str| format!("@intset((x,y),(x,y)∈∂(D); {{form}})(f(z) dz)={by}@intset((x,y),(x,y)∈D; {{form}})(d(f(z) dz))");
    let told = |rows: &[&str]| {
        let s = Sheet::new(rows);
        (s.kind(rows.len() - 1), s.scene(rows.len() - 1).notes.join("\n"))
    };
    let (k, notes) = told(&[d, "f(z)=((1)/(z))", &row("")]);
    assert!(k.starts_with(FALSE) && k.contains("左 = 2πi、右 = 0"), "{k}");
    assert!(notes.contains("原点 (0, 0)") && notes.contains("定理は使えません"), "{notes}");
    let (k, notes) = told(&[d, "f(z)=conj(z)", &row("")]);
    assert!(k.starts_with(TRUE) && k.contains("左 = 2πi、右 = 2πi") && notes.contains("定理が使えます"), "{k}\n{notes}");
    assert!(told(&[d, "f(z)=conj(z)", &row("-")]).0.starts_with(FALSE));
    // 穴を開ければ、使える
    let (k, notes) = told(&["D=⦃z∣1/2<=abs(z)<=1⦄", "f(z)=((1)/(z))", &row("")]);
    assert!(k.starts_with(TRUE) && notes.contains("定理が使えます"), "{k}\n{notes}");
    // 決まらない点が原点でない
    let (_, notes) = told(&[d, "f(z)=((1)/(2z-1))", &row("")]);
    assert!(notes.contains("(1/2, 0)"), "{notes}");
}

/// 円板の縁の上の積分の、式で書いた値
#[test]
fn boundary_integrals_have_exact_values() {
    let exact = |rows: &[&str]| {
        let params = Params::new();
        let mut own = [rows[rows.len() - 1].to_string()];
        let _defs = graph_core::generic::install(&rows.join("\n"), &mut own, &params).unwrap();
        graph_core::exact::evaluate(&own[0], &params).latex
    };
    for (rows, want) in [
        (&["D=⦃(x,y)∣x^(2)+y^(2)<=4⦄", "@intset((x,y),(x,y)∈∂(D); {form})(x dy)"][..], r"4\pi"),
        (&["D=⦃(x,y)∣x^(2)+4y^(2)<=4⦄", "@intset((x,y),(x,y)∈∂(D); {form})(y dx)"], r"-2\pi"),
        (&["D=⦃z∣abs(z)<=1⦄", "@intset((x,y),(x,y)∈∂(D); {form})(conj(z) dz)"], r"2\pi i"),
        (&["D=⦃z∣abs(z)<=1⦄", "@intset((x,y),(x,y)∈∂(D); {d_z})(conj(z)^(2))"], "0"),
    ] {
        let got = exact(rows);
        let tight = |s: &str| s.replace([' ', '{', '}'], "").replace("\\,", "");
        assert_eq!(tight(&got), tight(want), "{rows:?}: {got}");
    }
}
