//! 不定積分を関数の集合 {F ∣ F′ = f} として読む（`src/antiderivatives.rs`）。
//!
//! 答えは手計算。1 行は「ほかの行 ; … ; 見る行」で、`$a=2` はスライダー。どの主張も、真の行と偽の行を対にする。

use graph_core::equation::{Plot, Space};
use graph_core::eval::Params;
use graph_core::exact::Outcome;
use num_complex::Complex64;

struct Answer {
    /// 種類の文と注（誤りは「誤り: …」）
    kind: String,
    /// 右下の式（無ければ空）
    exact: String,
    /// 数の値
    value: Option<f64>,
    plot: Option<Plot>,
}

fn look(line: &str, flat: bool, settings: &str) -> Answer {
    graph_core::mesh::set_fixed_timing(true);
    let (sliders, rows): (Vec<&str>, Vec<&str>) = line.split(" ; ").partition(|r| r.starts_with('$'));
    let mut params = Params::new();
    for s in sliders {
        let (n, v) = s[1..].split_once('=').unwrap();
        // `$a=1,2` は 1 + 2i
        let (re, im) = v.split_once(',').unwrap_or((v, "0"));
        params.insert(n.into(), Complex64::new(re.parse().unwrap(), im.parse().unwrap()));
    }
    // 画面と同じに、見る行も一覧の終わりに入れる
    let mut own = [rows.last().unwrap().to_string()];
    let _defs = match graph_core::generic::install(&rows.join("\n"), &mut own, &params) {
        Ok(d) => d,
        Err(e) => return Answer { kind: format!("誤り: {e}"), exact: String::new(), value: None, plot: None },
    };
    let src = own[0].as_str();
    let (kind, plot) = match graph_core::views::look(src, &params, &Space::standard(), [-6.0, 6.0, -4.0, 4.0, -4.0, 4.0], flat, settings) {
        Ok(l) => {
            let notes = if let Plot::Scene(s) = &l.plot { s.notes.join(" / ") } else { String::new() };
            (format!("{} ‖ {notes}", l.kind), Some(l.plot))
        }
        Err(e) => (format!("誤り: {e}"), None),
    };
    let r = graph_core::exact::evaluate(src, &params);
    let exact = if matches!(r.outcome, Outcome::Found(_)) { r.latex } else { String::new() };
    Answer { kind, exact, value: graph_core::equation::eval_constant_with(src, &params).ok().map(|v| v.0), plot }
}

fn see(line: &str) -> Answer {
    look(line, true, "line=true")
}

#[track_caller]
fn holds(line: &str) {
    for settings in ["line=true", ""] {
        let a = look(line, true, settings);
        assert!(a.kind.starts_with("成り立つ（真）"), "{line} [{settings}]: {}", a.kind);
    }
}

#[track_caller]
fn fails(line: &str) {
    for settings in ["line=true", ""] {
        let a = look(line, true, settings);
        assert!(a.kind.starts_with("成り立たない（偽）"), "{line} [{settings}]: {}", a.kind);
    }
}

/// 真とも偽とも言わず、数も答えない
#[track_caller]
fn depends(line: &str, words: &str) {
    let a = see(line);
    assert!(a.kind.contains(words) && !a.kind.starts_with("成り立"), "{line}: {}", a.kind);
    assert_eq!(a.value, None, "{line}");
}

#[track_caller]
fn exact(line: &str, latex: &str) {
    let a = see(line);
    assert_eq!(a.exact.replace(' ', ""), latex.replace(' ', ""), "{line}: {}", a.kind);
}

fn scene(a: &Answer) -> &graph_core::scene::Scene {
    let Some(Plot::Scene(s)) = &a.plot else { panic!("絵でない: {}", a.kind) };
    s
}

// ---------------------------------------------------------------- 式と図

/// 3 つの書き方: 短い書き方・定義の集合・微積分学の基本定理の形が、同じ曲線の族
#[test]
fn three_writings_are_one_family() {
    let rows = [
        "@int({auto})(x)",
        "@int(x)(x)",
        "@int(x)(x) +C",
        "⦃F∣F'=x⦄",
        "⦃G∣G'(x)=x⦄",
        "⦃F∣(F:ℝ→ℝ)∧(F'(x)=x)⦄",
        "⦃F∣dF=x dx⦄",
        "@int(t,0,x)(t) +C",
        "@int(t,a,x)(t) +C",
        "@int({auto})((x dx))",
        "{omega} =x dx ; @int({auto})({omega})",
        "g(x)=x ; @int({auto})(g)",
    ];
    let first = see(rows[0]);
    for r in rows {
        let a = see(r);
        assert!(a.kind.starts_with("不定積分 x²/2 + C（曲線の族）"), "{r}: {}", a.kind);
        assert_eq!(a.exact, r"\frac{x^{2}}{2}+C", "{r}");
        assert_eq!(a.value, None, "{r}");
        let (s, t) = (scene(&a), scene(&first));
        assert_eq!(s.lines.len(), t.lines.len(), "{r}");
        s.lines.iter().zip(&t.lines).for_each(|(p, q)| assert_eq!(format!("{:?}", p.points), format!("{:?}", q.points), "{r}"));
    }
}

#[test]
fn other_letters_and_formulas() {
    for (line, latex) in [
        ("@int({auto})(t)", r"\frac{t^{2}}{2}+C"),
        ("@int(theta)(cos theta)", r"\sin \theta+C"),
        ("@int(u)(((1)/(u^(2)+1)))", r"\arctan u+C"),
        ("$a=2 ; @int(x)(e^(ax))", r"\frac{e^{2x}}{2}+C"),
        ("@int(x)(sqrt(1-x^(2)))", r"\frac{x\sqrt{1-x^{2}}+\arcsin x}{2}+C"),
        ("@int(x)(e^(-x^(2)))", r"\frac{\sqrt{\pi}\operatorname{erf}\left(x\right)}{2}+C"),
        ("@int(x)(0)", "C"),
        ("@int(x)(x) - @int(x)(x)", "C"),
        ("2 @int(x)(x) +3 @int(x)(x^(2))", r"x^{3}+x^{2}+C"),
        ("@int(x)(x^(2)y)", r"\frac{x^{3}y}{3}+C\left(y\right)"),
        ("@int(y)(x)", r"xy+C\left(x\right)"),
        ("@int(x)(x^(2)yz)", r"\frac{x^{3}yz}{3}+C\left(y,z\right)"),
        ("@int(x)(x^(3)) +y^(2)", r"\frac{x^{4}}{4}+C\left(y\right)"),
        ("@int(r)(r cos theta)", r"\frac{r^{2}\cos \theta}{2}+C\left(\theta\right)"),
    ] {
        exact(line, latex);
        assert_eq!(see(line).value, None, "{line}");
    }
}

/// 聞き返す行・スライダーの案内の行は今のまま
#[test]
fn still_asks_back() {
    for (line, words) in [("@int({auto})(xy)", "どの文字で積むかが決まりません"), ("@int({auto})(1)", "積分の変数を dx のように"), ("@int(x)(ax)", "変数 'a' はここでは使えません")] {
        assert!(see(line).kind.contains(words), "{line}: {}", see(line).kind);
    }
}

/// 太い線は C の 1 つ。3D では y = 0 の平面の中。C を変えても注の行の数は変わらない
#[test]
fn thick_curve_follows_the_constant() {
    for flat in [true, false] {
        let at = |settings: &str| look("@int(x)(x)", flat, settings);
        let (a, b) = (at(""), at("primC=1.5"));
        let main = |a: &Answer| {
            let s = scene(a);
            let l = s.lines.iter().find(|l| l.role == graph_core::scene::Role::Main).unwrap();
            l.points.chunks(3).filter(|p| p.iter().all(|v| v.is_finite())).map(|p| [p[0], p[1], p[2]]).collect::<Vec<_>>()
        };
        for (points, c) in [(main(&a), 0.0), (main(&b), 1.5)] {
            assert!(points.len() > 50);
            for [x, y, z] in points {
                let (height, other) = if flat { (y, z) } else { (z, y) };
                assert!((height - x * x / 2.0 - c).abs() < 1e-9 || height.abs() > 3.9, "({x}, {height}) C = {c}");
                assert_eq!(other, 0.0);
            }
        }
        assert_eq!(scene(&a).notes.len(), scene(&b).notes.len());
        assert!(b.kind.contains("C = 1.5"), "{}", b.kind);
        // 向きの場は、入れたときだけ
        assert_eq!(scene(&at("primSlopes=true")).lines.len(), scene(&a).lines.len() + 1);
    }
}

/// 向きの場の線の傾きは、中身の値
#[test]
fn slopes_have_the_slope_of_the_integrand() {
    let a = look("@int(x)(x)", true, "primSlopes=true");
    let l = scene(&a).lines.last().unwrap();
    let points: Vec<[f64; 2]> = l.points.chunks(3).map(|p| [p[0], p[1]]).collect();
    for s in points.chunks(3) {
        let slope = (s[1][1] - s[0][1]) / (s[1][0] - s[0][0]);
        assert!((slope - (s[0][0] + s[1][0]) / 2.0).abs() < 1e-9);
    }
}

// ---------------------------------------------------------------- 定義域が分かれるもの

#[test]
fn constants_per_interval() {
    for (line, words) in [
        ("@int(x)(((1)/(x)))", "x < 0 と x > 0 で別の C でよい"),
        ("@int(x)(((1)/(x^(2)-1)))", "x < −1 と −1 < x < 1 と x > 1 で別の C でよい"),
        ("$a=2 ; @int(x)(((1)/(x-a)))", "x < 2 と x > 2 で別の C でよい"),
        ("@int(x)(tan x)", "区間ごとに、別の C でよい"),
        ("@int(x)(((1)/(sin x)))", "区間ごとに、別の C でよい"),
        ("@int(s)(((1)/(s)))", "s < 0 と s > 0 で別の C でよい"),
    ] {
        assert!(see(line).kind.contains(words), "{line}: {}", see(line).kind);
    }
    // 分かれていないもの
    for line in ["@int(x)(x)", "@int(x)(((1)/(1+x^(2))))", "@int(x)(sqrt(1-x^(2)))", "@int(x)(((1)/(2+cos x)))", "@int(x)(ln x)"] {
        assert!(!see(line).kind.contains("別の C"), "{line}: {}", see(line).kind);
    }
}

#[test]
fn equalities_with_pieces() {
    holds("@int(x)(((1)/(x))) = ln abs(x)+C");
    holds("@int(x)(((1)/(x))) = @cases(ln x+1, x>0; ln (-x)+2, x<0)");
    fails("@int(x)(((1)/(x))) = @cases(ln x+1, x>0; 2ln (-x)+2, x<0)");
    // 1 つの区間の中では、定数を変えられない
    fails("@int(x)(2x) = @cases(x^(2)+1, x>0; x^(2), x<=0)");
    holds("@int(x)(2x) = @cases(x^(2)+1, x>0; x^(2)+1, x<=0)");
    holds("@int(x)(abs(x)) = @cases(((x^(2))/(2)), x>=0; -((x^(2))/(2)), x<0)");
    fails("@int(x)(abs(x)) = @cases(((x^(2))/(2))+1, x>=0; -((x^(2))/(2)), x<0)");
    holds("@int(x)(abs(x-1)) =(((x-1)abs(x-1))/(2))+C");
    fails("@int(x)(abs(x)) =((x^(2))/(2))+C");
    // 見ている範囲の外で違うものを、真と言わない
    assert!(!see("@int(x)(abs(x-20)) =20x-((x^(2))/(2))+C").kind.starts_with("成り立つ（真）"));
}

// ---------------------------------------------------------------- 等式・所属

#[test]
fn equalities() {
    holds("@int(x)(x) =((x^(2))/(2))+C");
    fails("@int(x)(x) =((x^(2))/(3))+C");
    holds("@int(t)(t) =((t^(2))/(2))+C");
    fails("@int(t)(t) =t^(2)+C");
    holds("@int(theta)(cos theta) =sin theta+C");
    fails("@int(theta)(cos theta) =-sin theta+C");
    holds("$a=2 ; @int(x)(e^(ax)) =((e^(ax))/(a))+C");
    fails("$a=2 ; @int(x)(e^(ax)) =ae^(ax)+C");
    holds("@int(x)(e^(-x^(2))) =((sqrt(pi))/(2))erf(x)+C");
    fails("@int(x)(e^(-x^(2))) =erf(x)+C");
    holds("@int(x)(x^(2)y) =((x^(3)y)/(3))+C(y)");
    fails("@int(y)(x^(2)y) =((x^(2)y^(2))/(2))+C(y)");
    holds("@int(y)(x^(2)y) =((x^(2)y^(2))/(2))+C(x)");
    // 文字の無い行は、新しく打った行だけ（保存した行は x の方程式）
    assert!(see("@int(x)(x) =((x^(2))/(2))").kind.contains("積分定数を除いて等しい"));
    // 打ち消し
    holds("@int(x)(x) ≠((x^(2))/(3))+C");
    fails("@int(x)(x) ≠((x^(2))/(2))+C");
    // {G(x) + C ∣ C ∈ ℝ}: 定義域が分かれていれば、区間ごとに別の定数の関数が入らない
    holds("@int(x)(x) =⦃((x^(2))/(2))+C∣C∈ℝ⦄");
    fails("@int(x)(x) =⦃((x^(2))/(3))+C∣C∈ℝ⦄");
    fails("@int(x)(((1)/(x))) =⦃ln abs(x)+C∣C∈ℝ⦄");
}

/// 中身が跳ぶなら、その点をまたぐ原始関数は無い。中身が連続なら言わない
#[test]
fn jumping_integrands() {
    for line in ["@int(x)(floor(x))", "@int(x)(sign(x))", "@int(x)(@cases(1, x>0; -1, x<=0))"] {
        assert!(see(line).kind.contains("被積分関数が跳ぶ点"), "{line}: {}", see(line).kind);
    }
    for line in ["@int(x)(abs(x))", "@int(x)(@cases(x, x>0; 0, x<=0))", "@int(x)(((1)/(x)))", "@int(x)(e^(x))"] {
        assert!(!see(line).kind.contains("被積分関数が跳ぶ点"), "{line}: {}", see(line).kind);
    }
}

/// スライダーの文字のままの公式が使えない値（x^a の a = −1）でも、今の値で
#[test]
fn special_slider_values() {
    assert!(see("$a=2 ; @int(x)(x^(a))").kind.starts_with("不定積分 "));
    assert!(see("$a=-1 ; @int(x)(x^(a))").kind.starts_with("不定積分 ln|x| + C"), "{}", see("$a=-1 ; @int(x)(x^(a))").kind);
    holds("$a=-1 ; F(x)= @int(x)(x^(a)) ; F(2)-F(1)=ln 2");
    fails("$a=-1 ; F(x)= @int(x)(x^(a)) ; F(2)-F(1)=ln 3");
    holds("$a=2 ; F(x)= @int(x)(x^(a)) ; F(2)-F(1)=((7)/(3))");
}

/// 中身が点・行列なら、曲線の族でなく成分ごとの不定積分。名前の値は、定数が決まらないので言わない
#[test]
fn points_and_matrices_go_by_components() {
    exact("@int(x)(⟦x,1;0,x⟧)", r"\begin{pmatrix}\frac{x^{2}}{2} & x\\0 & \frac{x^{2}}{2}\end{pmatrix}");
    assert!(see("@int(x)(⟦x,1;0,x⟧)").kind.starts_with("不定積分（2×2 の行列"));
    assert!(see("A(s)=⟦s,1;0,s⟧ ; @int(s)(A(s))").kind.starts_with("不定積分（2×2 の行列"));
    assert!(see("B(x)= @int(x)(⟦x,1;0,x⟧)").kind.starts_with("B の定義"));
    for line in ["B(x)= @int(x)(⟦x,1;0,x⟧) ; B(1)", "r(t)= @int(t)((cos t,sin t)) ; r(1)", "r(t)= @int(t)((cos t,sin t)) ; r(0)=(0,0)"] {
        assert!(see(line).kind.starts_with("積分定数（成分ごとに 1 つ）が決まっていない"), "{line}: {}", see(line).kind);
    }
}

/// 式の無い原始関数の条件（数値で求めた定数）でも、違う値は偽
#[test]
fn numeric_constants_decide() {
    fails("F(x)= @int(x)(e^(sin x)) ; F(1)=2 ; F(2)=7");
    fails("F(x)= @int(x)(sqrt(1+x^(4))) ; F(1)=2 ; F(2)=7");
    let v = see("F(x)= @int(x)(e^(sin x)) ; F(1)=2 ; F(2)").value.unwrap();
    assert!((v - 4.604661548802959).abs() < 1e-9, "{v}");
}

/// 測度の行 dν=2x dx・dμ=dF と、測度の密度 d/dx ν は、関数の集合にしない
#[test]
fn measures_are_not_families() {
    for line in ["d nu =2x dx", "F(x)=x^(2)+floor(x) ; d mu =dF", "d nu =2x dx ; @diff(x) nu =2x"] {
        let k = see(line).kind;
        assert!(!k.contains("不定積分") && !k.contains("積分定数"), "{line}: {k}");
    }
    holds("dF=2x dx ; F(2)-F(1)=3");
    // 行そのものも、曲線の族
    assert!(see("dF=2x dx").kind.contains("不定積分 F(x) = x² + C"), "{}", see("dF=2x dx").kind);
    assert!(see("dG=2x dx").kind.contains("不定積分 G(x) = x² + C"));
    fails("dG=2x dx ; G(0)=1 ; G(2)=4");
    assert!(see("F(0)=1 ; dF=2x dx").kind.contains("不定積分"));
    holds("@diff(x) F(x)=2x ; F(2)-F(1)=3");
    fails("@diff(x) F(x)=2x ; F(2)-F(1)=4");
}

/// 曲線は、極のそばで片方へ伸びるだけ（端の点の桁落ちで、逆へ跳ぶ線を引かない）
#[test]
fn curves_do_not_jump_back_at_poles() {
    // ln|sec x + tan x| は (−π/2, π/2) で増える: 線の中で、高さが下がらない
    let a = look("@int(x)(sec x)", true, "");
    let thick = scene(&a).lines.iter().find(|l| l.role == graph_core::scene::Role::Main).unwrap();
    let inner: Vec<[f64; 2]> = thick.points.chunks(3).map(|p| [p[0], p[1]]).filter(|p| p[0].abs() < std::f64::consts::FRAC_PI_2).collect();
    assert!(inner.len() > 40);
    assert!(inner.windows(2).all(|w| w[1][1] >= w[0][1] - 1e-6), "{inner:?}");
}

/// 行の答えか注記に `words` があるか
fn noted(line: &str, words: &str) -> bool {
    see(line).kind.contains(words)
}

/// 分母の 0 で区切られる 1/cos x・1/sin x は、跳ぶ関数ではない（tan x と同じく、区間ごとに別の C）
#[test]
fn reciprocal_trigonometric_functions() {
    for body in ["sec x", "csc x", "cot x", "((1)/(cos x))", "(sec x)^(2)"] {
        let row = format!("@int(x)({body})");
        assert!(noted(&row, "区切られた区間ごとに、別の C でよい"), "{body}");
        assert!(!noted(&row, "跳ぶ点"), "{body}");
    }
    // 1/cos x + tan x は、cos x ≠ 0 の所では 0 にならない
    assert!(see("@int(x)(sec x)").kind.starts_with("不定積分 ln|"), "{}", see("@int(x)(sec x)").kind);
    holds("F(x)= @int(x)(sec x) ; F(pi/4)-F(0)=ln abs(1+sqrt(2))");
    fails("F(x)= @int(x)(sec x) ; F(pi/4)-F(0)=ln abs(2+sqrt(2))");
    // 途中で切れる式は、数値で積分した値を使う
    holds("F(x)= @int(x)(((1)/(2+cos x))) ; F(2pi)-F(0)=((2pi)/(sqrt(3)))");
    fails("F(x)= @int(x)(((1)/(2+cos x))) ; F(2pi)-F(0)=0");
    assert!(noted("@int(x)(floor(x))", "跳ぶ点"));
    assert!(!noted("@int(x)(cos x)", "区間ごと"));
}

/// 決めていない関数のままの公式
#[test]
fn formulas_for_any_functions() {
    holds("@int(x)(F'(x)) =F(x)+C");
    fails("@int(x)(F'(x)) =2F(x)+C");
    // 大文字の F は f の原始関数と読む（src/second_reading.rs。注に書く）。F を決めた行・係数の違う式は、そのまま
    holds("@int(x)(f(x)) =F(x)+C");
    fails("@int(x)(f(x)) =2F(x)+C");
    fails("F(x)=x^(2) ; f(x)=x ; @int(x)(f(x)) =F(x)+C");
    // 部分積分・置換積分・対数微分
    holds("@int(x)(f'(x)g(x)) =f(x)g(x)- @int(x)(f(x)g'(x))");
    fails("@int(x)(f'(x)g(x)) =f(x)g(x)+ @int(x)(f(x)g'(x))");
    holds("@int(x)(f'(g(x))g'(x)) =f(g(x))+C");
    fails("@int(x)(f'(g(x))) =f(g(x))+C");
    holds("@int(x)(((f'(x))/(f(x)))) =ln abs(f(x))+C");
    fails("@int(x)(((f'(x))/(f(x)))) =((1)/(f(x)))+C");
    // 線形性はあり、積にはばらせない
    holds("@int(x)(f(x)+g(x)) = @int(x)(f(x)) + @int(x)(g(x))");
    fails("@int(x)(f(x)g(x)) = @int(x)(f(x)) @int(x)(g(x))");
}

#[test]
fn as_sets() {
    holds("@int(x)(x) =⦃F∣F'=x⦄");
    holds("⦃F∣F'(x)=x⦄=@int(x)(x)");
    fails("⦃F∣F'(x)=x⦄=@int(x)(2x)");
    holds("@int(x)(x) =@int(t)(t)");
    fails("@int(x)(x) =@int(x)(x+1)");
    holds("((x^(2))/(2))+3∈@int(x)(x)");
    fails("((x^(2))/(3))∈@int(x)(x)");
    holds("f(x)=((x^(2))/(2))+7 ; f∈@int(x)(x)");
    fails("f(x)=x^(2) ; f∈⦃G∣G'=x⦄");
}

// ---------------------------------------------------------------- 名前を付けて使う

/// 名前の決め方が違っても、同じ答え
#[test]
fn named_families() {
    for f in ["F(x)= @int(x)(x)", "F= @int(x)(x)", "F∈ @int(x)(x)", "F'(x)=x", "F∈⦃G∣G'=x⦄", "F(x)= @int(t,0,x)(t) +C", "F(x)= @int(x)(x) +C"] {
        depends(&format!("{f} ; F(2)"), "2+C");
        exact(&format!("{f} ; F(2)"), "2+C");
        holds(&format!("{f} ; F(3)-F(1)=4"));
        fails(&format!("{f} ; F(3)-F(1)=5"));
        depends(&format!("{f} ; F(2)=2"), "C = 0 のときだけ成り立ちます");
        depends(&format!("{f} ; F(0)=1"), "C = 1 のときだけ成り立ちます");
        holds(&format!("{f} ; F(0)=1 ; F(2)=3"));
        fails(&format!("{f} ; F(0)=1 ; F(2)=2"));
        exact(&format!("{f} ; F(0)=1 ; F(2)"), "3");
        assert_eq!(see(&format!("{f} ; F(0)=1 ; F(2)")).value, Some(3.0), "{f}");
        exact(&format!("{f} ; F(3)-F(1)"), "4");
    }
    // 1 行に並べても同じ
    for f in ["F(x)= @int(x)(x), F(0)=1", "F'(x)=x, F(0)=1"] {
        holds(&format!("{f} ; F(2)=3"));
        fails(&format!("{f} ; F(2)=2"));
    }
}

#[test]
fn definition_rows() {
    let a = see("F(x)= @int(x)(x)");
    assert!(a.kind.contains("F の定義") && a.kind.contains("曲線の族"), "{}", a.kind);
    assert_eq!(a.exact, r"\frac{x^{2}}{2}+C");
    let a = see("F(0)=1 ; F(x)= @int(x)(x)");
    assert!(a.kind.contains("条件の行から C = 1"), "{}", a.kind);
    assert_eq!(a.exact, r"\frac{x^{2}}{2}+1");
    // 不定積分を使うふつうの定義の行も、定義のまま
    let a = see("F(x)= @int(x)(x) ; G(x)=F(x)+x");
    assert!(a.kind.contains("G の定義") && a.kind.contains("C = 0 の 1 つで描いています"), "{}", a.kind);
    // 力学系の行 q'=∂H/∂p の q は、名前を付けた不定積分ではない
    assert!(see("H(q,p)=((p^(2))/(2))-cos q ; q'=@diff(p) H,p'=-@diff(q) H,q(0)=2,p(0)=0 ; H(q,p)=((p^(2))/(2))-cos q").kind.starts_with("H の定義"));
    // 導関数だけの行は、微分方程式の図のまま
    assert!(see("F'(x)=x").kind.contains("解曲線"));
}

#[test]
fn other_names_and_sliders() {
    holds("h(t)= @int(t)(cos t) ; h(0)=1 ; h(pi/2)=2");
    fails("h(t)= @int(t)(cos t) ; h(0)=1 ; h(pi/2)=1");
    holds("$a=3 ; F(x)= @int(x)(ax) ; F(0)=a ; F(2)=9");
    fails("$a=3 ; F(x)= @int(x)(ax) ; F(0)=a ; F(2)=8");
    holds("g(x)=x^(3) ; F= @int({auto})(g) ; F(0)=1 ; F(2)=5");
    fails("g(x)=x^(3) ; F= @int({auto})(g) ; F(0)=1 ; F(2)=4");
    // 条件の点もスライダー（F(a) は、F を決め直す行ではない）
    holds("$a=1 ; $b=2 ; F(x)= @int(x)(x) ; F(a)=b ; F(3)=6");
    fails("$a=1 ; $b=2 ; F(x)= @int(x)(x) ; F(a)=b ; F(3)=5");
    depends("$a=1 ; $b=2 ; F(x)= @int(x)(x) ; F(a)=b", "C = 3/2 のときだけ");
    // C がスライダーなら、定数はその値
    exact("$C=1 ; F(x)= @int(x)(x) +C ; F(2)", "3");
    fails("$C=1 ; F(x)= @int(x)(x) +C ; F(2)=2");
    // ほかの定義・積分を通しても
    depends("F(x)= @int(x)(x) ; G(x)=F(x)+x ; G(2)", "4+C");
    holds("F(x)= @int(x)(x) ; G(x)=F(x)-F(0) ; G(2)=2");
    fails("F(x)= @int(x)(x) ; G(x)=F(x)-F(0) ; G(2)=3");
    depends("F(x)= @int(x)(x) ; @int(x,0,1)(F(x))", "1/6+C");
    exact("F(x)= @int(x)(x) ; F(0)=1 ; @int(x,0,1)(F(x))", r"\frac{7}{6}");
    // 微分・大小
    holds("F(x)= @int(x)(x) ; F'(2)=2");
    fails("F(x)= @int(x)(x) ; F'(2)=3");
    holds("F(x)= @int(x)(x) ; F(2)>F(1)");
    fails("F(x)= @int(x)(x) ; F(2)<F(1)");
    depends("F(x)= @int(x)(x) ; F(2)>0", "C > −2 のときだけ");
    depends("F(x)= @int(x)(x) ; F(2)≠2", "C ≠ 0 のときだけ");
    holds("F(x)= @int(x)(x) ; F(0)=1 ; F(2)≠2");
    fails("F(x)= @int(x)(x) ; F(0)=1 ; F(2)≠3");
    depends("F(x)= @int(x)(x) ; (2,F(2))", "(2, 2+C)");
    depends("F(x)= @int(x)(x) ; F(2)^(2)=4", "C = −4、0 のときだけ");
    fails("F(x)= @int(x)(x) ; F(2)^(2)=-1");
    // 2 つの不定積分の定数は、別のもの
    depends("F(x)= @int(x)(x) ; G(x)= @int(x)(2x) ; F(1)+G(1)", "C_1");
    exact("F(x)= @int(x)(x) ; G(x)= @int(x)(2x) ; F(1)=G(1) ; F(0)-G(0)", r"\frac{1}{2}");
    // 数の名前にはできない
    assert!(see("F(x)= @int(x)(x) ; a=F(2)").kind.contains("a は 1 つの数に決まりません"));
    // 並べた条件
    depends("F(x)= @int(x)(x) ; F(0)=1, F(2)=3", "C = 1 のときだけ、全部成り立ちます");
    fails("F(x)= @int(x)(x) ; F(0)=1, F(2)=4");
}

/// 区間ごとの定数・切れる原始関数の式
#[test]
fn named_with_pieces() {
    let f = "F(x)= @int(x)(((1)/(x)))";
    holds(&format!("{f} ; F(2)-F(1)=ln 2"));
    fails(&format!("{f} ; F(2)-F(1)=ln 3"));
    holds(&format!("{f} ; F(1)=0 ; F(2)=ln 2"));
    // x > 0 の条件は、x < 0 の側を決めない
    depends(&format!("{f} ; F(1)=0 ; F(-2)"), "積分定数 C による");
    depends(&format!("{f} ; F(2)-F(-2)=0"), "による");
    exact(&format!("{f} ; F(1)=0 ; F(-1)=5 ; F(-2)"), r"5+\ln 2");
    fails(&format!("{f} ; F(1)=0 ; F(-1)=5 ; F(-2)=ln 2"));
    // tan: 同じ区間の中なら決まる
    let t = "F(x)= @int(x)(tan x)";
    assert!((see(&format!("{t} ; F(0)=0 ; F(1)")).value.unwrap() + 1f64.cos().ln()).abs() < 1e-12);
    depends(&format!("{t} ; F(0)=0 ; F(4)"), "決まりません");
    // ∫dx/(2+cos x) を 1 周: 2π/√3。arctan(tan(x/2)…) の差は 0 で、間違い
    let p = "F(x)= @int(x)(((1)/(2+cos x)))";
    holds(&format!("{p} ; F(2pi)-F(0)=((2pi)/(sqrt(3)))"));
    fails(&format!("{p} ; F(2pi)-F(0)=0"));
}

/// 定義域の外の値は、積分定数より前に、無い
#[test]
fn outside_the_domain() {
    for line in ["F(x)= @int(x)(ln x) ; F(-1)", "F(x)= @int(x)(((1)/(sqrt(1-x^(2))))) ; F(2)"] {
        depends(line, "値がありません");
        assert_eq!(see(line).exact, "", "{line}");
    }
    holds("F(x)= @int(x)(ln x) ; F(e)-F(1)=1");
    fails("F(x)= @int(x)(ln x) ; F(e)-F(1)=2");
}

/// 初等関数で書けないもの
#[test]
fn beyond_elementary() {
    let e = "F(x)= @int(x)(e^(-x^(2)))";
    holds(&format!("{e} ; F(0)=0 ; F(1)=((sqrt(pi))/(2))erf(1)"));
    fails(&format!("{e} ; F(0)=0 ; F(1)=((sqrt(pi))/(3))erf(1)"));
    depends(&format!("{e} ; F(1)"), "erf(1)");
    let near = |line: &str, v: f64| assert!((see(line).value.unwrap() - v).abs() < 1e-8, "{line}: {:?}", see(line).value);
    // ∫₀¹ sin(x²) dx = 0.31026830172…、∫₀¹ e^{sin x} dx = 1.63186960841…（級数・別の求積で）
    near("F(x)= @int(x)(sin (x^(2))) ; F(1)-F(0)", 0.310268301723381);
    near("F(x)= @int(x)(sin (x^(2))) ; F(0)=2 ; F(1)", 2.310268301723381);
    near("F(x)= @int(x)(e^(sin x)) ; F(1)-F(0)", 1.631869608418051);
    depends("F(x)= @int(x)(e^(sin x)) ; F(1)", "1.63187 + C");
    near("F(x)= @int(x)(e^(sin x)) ; F(0)=2 ; F(1)", 3.631869608418051);
    // 図は同じ族
    let a = see("@int(x)(e^(sin x))");
    assert!(a.kind.contains("曲線の族") && a.kind.contains("近似") && !scene(&a).lines[0].is_empty(), "{}", a.kind);
}

// ---------------------------------------------------------------- 1 次形式

#[test]
fn one_forms() {
    // 書き方 4 通り
    for line in ["@int(x)(x) +y dy", "@int({auto})((x dx+y dy))", "@int(y)((x dx)+y)", "{omega} =x dx+y dy ; @int({auto})({omega})"] {
        exact(line, r"\frac{x^{2}+y^{2}}{2}+C");
        assert!(see(line).kind.contains("C = 0 の 1 つ"), "{}", see(line).kind);
    }
    exact("@int(x)(y) +x dy", "xy+C");
    exact("{omega} =2xy dx+x^(2) dy ; @int({auto})({omega})", "x^{2}y+C");
    exact("@int(x)(yz) +xz dy+xy dz", "xyz+C");
    exact("@int(x)(cos x) +e^(y) dy", r"e^{y}+\sin x+C");
    // 無いもの
    for (line, words) in [
        ("@int(y)(x) -y dx", "そのような関数はありません"),
        ("@int(y)(x) -y dx", "2 dx∧dy"),
        ("{eta} =y dx ; @int({auto})({eta})", "そのような関数はありません"),
        ("@int({auto})((((x)/(x^(2)+y^(2))) dy-((y)/(x^(2)+y^(2))) dx))", "1 周した積分が 2π"),
        ("( @int(x)(x) )+y dy", "足せません"),
        ("@int({auto})((dx∧dy))", "1 次形式だけ"),
    ] {
        let a = see(line);
        assert!(a.kind.contains(words), "{line}: {}", a.kind);
        assert_eq!(a.exact, "", "{line}");
    }
}

#[test]
fn one_form_claims() {
    holds("@int(x)(x) +y dy =((x^(2)+y^(2))/(2))+C");
    fails("@int(x)(x) +y dy =((x^(2)-y^(2))/(2))+C");
    holds("@int(x)(y) +x dy =xy+C");
    fails("@int(x)(y) +x dy =xy+x");
    holds("{omega} =2xy dx+x^(2) dy ; @int({auto})({omega}) =x^(2)y+C");
    fails("{omega} =2xy dx+x^(2) dy ; @int({auto})({omega}) =xy^(2)+C");
    holds("@int(x)(yz) +xz dy+xy dz =xyz+C");
    fails("@int(x)(yz) +xz dy+xy dz =xy+z+C");
    let f = "f(x,y)= @int(x)(x) +y dy";
    holds(&format!("{f} ; f(1,1)-f(0,0)=1"));
    fails(&format!("{f} ; f(1,1)-f(0,0)=2"));
    holds(&format!("{f} ; f(0,0)=1 ; f(1,1)=2"));
    fails(&format!("{f} ; f(0,0)=1 ; f(1,1)=1"));
    depends(&format!("{f} ; f(1,1)"), "1+C");
    // 引数を書かない f=∫ω も、座標の並びの順の関数
    holds("f= @int(x)(2x) +2y dy ; f(0,0)=0 ; f(1,2)=5");
    fails("f= @int(x)(2x) +2y dy ; f(0,0)=0 ; f(1,2)=4");
    // C(y): 同じ y の差だけが決まる
    let g = "F(x,y)= @int(x)(x^(2)y)";
    holds(&format!("{g} ; F(3,1)-F(0,1)=9"));
    fails(&format!("{g} ; F(3,1)-F(0,1)=8"));
    depends(&format!("{g} ; F(3,1)-F(0,2)=9"), "C(y) の選び方");
}

/// 虚部のあるスライダーの点での値は、初めの条件から続けた値（実数のスライダーなら、今までどおり）
#[test]
fn values_at_a_complex_slider() {
    let w = "w'(t)=((1)/(1+t)) ; w(0)=0";
    holds(&format!("$a=1,1 ; {w} ; w(a)=ln(2+i)"));
    fails(&format!("$a=1,1 ; {w} ; w(a)=ln(3+i)"));
    holds(&format!("$a=1 ; {w} ; w(a)=ln(2)"));
    fails(&format!("$a=1 ; {w} ; w(a)=ln(3)"));
    holds("$b=0,1 ; F'(x)=x^(2) ; F(0)=0 ; F(b)=-i/3");
    fails("$b=0,1 ; F'(x)=x^(2) ; F(0)=0 ; F(b)=i/3");
}

/// 式で決めた f の導関数の行は、確かめる等式（f を不定積分として決め直さない）
#[test]
fn a_derivative_of_a_written_function_is_a_claim() {
    for f in ["f(x)=x^(2)", "g(s)=s^(2)"] {
        let (n, x) = (&f[..1], &f[2..3]);
        assert!(see(&format!("{n}'({x})=2{x} ; {n}(0)=0 ; {f}")).kind.contains("の定義"), "{f}");
        assert!(see(&format!("{f} ; {n}(0)=0 ; {n}'({x})=2{x}")).kind.starts_with("成り立つ（真）"));
        assert!(!see(&format!("{f} ; {n}(0)=0 ; {n}'({x})=3{x}")).kind.starts_with("成り立つ（真）"));
        holds(&format!("{f} ; {n}'({x})=2{x} ; {n}(0)=0"));
        fails(&format!("{f} ; {n}'({x})=2{x} ; {n}(0)=1"));
    }
}

/// 部分積分・∫ f dg・d(…) の不定積分。f(x) を積 f·x と読むと、f が 1 次式のときだけ正しい式まで真になる
#[test]
fn integrals_against_differentials_of_functions() {
    let kind = |rows: &str| see(&rows.replace(";;", " ; ")).kind;
    for r in [
        "@int(v)(u) =u v- @int(u)(v)",
        "@int(g)(f) =f g- @int(f)(g)",
        "f(x)=x^(2);;g(x)=x^(3);;@int(g)(f) =f g- @int(f)(g)",
        "@int({auto})((f(x)) d(g(x)))=f(x)g(x)- @int({auto})((g(x)) d(f(x)))",
        "@int({auto})(x d(f(x)))=x f(x)- @int(x)(f(x))",
        "@int({auto})(d(f(x)^(2)))=f(x)^(2)+C",
        "@int(x)(f(x) @diff(x) (f(x)))=f(x)^(2)/2+C",
        "@int(x)(@diff(x,2) (f(x)))=f'(x)+C",
        "f(x)=x^(3);;@int(f)(1) =x^(3)+C",
        "@int({auto})(d(x^(2)))=x^(2)+C",
        "@diff(x) @int(x)(sin(x^(2)))=sin(x^(2))",
    ] {
        assert!(kind(r).starts_with("成り立つ（真）"), "{r}: {}", kind(r));
    }
    for r in [
        "@int(v)(u) =u v+ @int(u)(v)",
        "@int({auto})((f(x)) d(g(x)))=f(x)g(x)+ @int({auto})((g(x)) d(f(x)))",
        // f が 1 次式なら正しい式
        "@int({auto})(x d(f(x)))=x f(x)/2+C",
        "@int(x)(x @diff(x) (f(x)))=x f(x)/2+C",
        "@int({auto})(d(f(x)^(2)))=2f(x)+C",
        "f(x)=x^(3);;@int(f)(f) =f^(2)+C",
        "@int({auto})(d(x^(2)))=2x+C",
    ] {
        assert!(kind(r).starts_with("成り立たない（偽）"), "{r}: {}", kind(r));
    }
    assert!(kind("@int({auto})(x d(x^(2)))").starts_with("不定積分 2x³/3 + C"));
    assert!(kind("f(x)=x^(2);;g(x)=x^(3);;@int(g)(f)").starts_with("不定積分 3x⁵/5 + C"));
}
