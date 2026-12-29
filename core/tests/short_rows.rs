//! 教科書の細かい記法の残り（`core/src/textbook/short_rows.rs`）: 2 つの番号の漸化式・微分の作用素の行 $D=\frac d{dx}$・命題の ⊃・
//! 離散フーリエ変換とたたみ込み・決めた曲線の上の周回積分・$\min\max$・ずらす作用素・並べ書き。
//!
//! 文は `latexToText`・`latexToSetText` の出力。`$n=3` はスライダー。答えは手計算（二項係数・スターリング数・オイラー数などは定義の表）。
//! 正しい主張には、係数・符号・名前を変えた間違った主張を置く。`…_right` は、直す前から正しかった行

use graph_core::equation::Space;
use graph_core::eval::Params;
use graph_core::exact::Outcome;

/// 行の種類の文と注か誤りの文・右下の LaTeX・番号を入れた値
fn look(rows: &[&str]) -> (String, String, Option<f64>) {
    let mut params = Params::new();
    let mut plain: Vec<String> = Vec::new();
    for r in rows {
        match r.strip_prefix('$').and_then(|r| r.split_once('=')) {
            Some((n, v)) => {
                params.insert(n.into(), num_complex::Complex64::new(v.parse().unwrap(), 0.0));
            }
            None => plain.push(r.to_string()),
        }
    }
    let mut own = [plain.pop().unwrap()];
    let _defs = match graph_core::generic::install(&plain.join("\n"), &mut own, &params) {
        Ok(d) => d,
        Err(e) => return (format!("誤り: {e}"), String::new(), None),
    };
    let kind = graph_core::views::look(&own[0], &params, &Space::standard(), [-10.0, 10.0, -10.0, 10.0, -10.0, 10.0], true, "line=true").map_or_else(|e| format!("誤り: {e}"), |l| l.kind);
    let r = graph_core::exact::evaluate(&own[0], &params);
    let latex = if matches!(r.outcome, Outcome::Found(_) | Outcome::Guess(_)) { r.latex } else { String::new() };
    (kind, latex, graph_core::equation::eval_constant_with(&own[0], &params).ok().map(|v| v.0))
}

fn read(rows: &[&str]) -> String {
    look(rows).0
}

#[track_caller]
fn holds(rows: &[&str]) {
    let got = read(rows);
    assert!(got.starts_with("成り立つ（真）"), "{rows:?}: {got}");
}

#[track_caller]
fn fails(rows: &[&str]) {
    let got = read(rows);
    assert!(got.starts_with("成り立たない（偽）"), "{rows:?}: {got}");
}

#[track_caller]
fn exact(rows: &[&str], want: &str) {
    let got = look(rows);
    assert_eq!(got.1, want, "{rows:?}: {}", got.0);
}

#[track_caller]
fn says(rows: &[&str], words: &[&str]) {
    let got = read(rows);
    assert!(words.iter().all(|w| got.contains(w)), "{rows:?}: {got}");
}

/// 前の行に続けて
fn with<'a>(defs: &[&'a str], row: &'a str) -> Vec<&'a str> {
    defs.iter().copied().chain([row]).collect()
}

// ---------------------------------------------------------------------------
// 2 つの番号の漸化式
// ---------------------------------------------------------------------------

const PASCAL: [&str; 3] = ["c_(i+1,j+1)=c_(i,j)+c_(i,j+1)", "c_(i,0)=1", "c_(0,j)=0,j>=1"];

#[test]
fn a_recurrence_in_two_indices() {
    exact(&with(&PASCAL, "c_(6,3)"), "20");
    holds(&with(&PASCAL, "c_(6,3)=20"));
    fails(&with(&PASCAL, "c_(6,3)=21"));
    holds(&with(&PASCAL, "c_(2,5)=0"));
    holds(&with(&PASCAL, "@sum(k,0,6) c_(6,k)=2^(6)"));
    fails(&with(&PASCAL, "@sum(k,0,6) c_(6,k)=2^(5)"));
    holds(&with(&PASCAL, "c_(5,2)<c_(6,3)"));
    // 1 行に並べても、番号の文字を替えても同じ
    let line = "q_(n+1,k+1)=q_(n,k)+q_(n,k+1), q_(n,0)=1, q_(0,k)=0,k>=1";
    exact(&[line, "q_(6,3)"], "20");
    // スライダーの番号
    exact(&[line, "$m=7", "$r=3", "q_(m,r)"], "35");
    exact(&[line, "$m=8", "$r=3", "q_(m,r)"], "56");
    // 2^53 を超えても丸めない
    exact(&[line, "q_(80,40)"], "107507208733336176461620");
}

#[test]
fn a_recurrence_written_as_a_function() {
    let s2 = ["S(n,k)=kS(n-1,k)+S(n-1,k-1), S(0,0)=1, S(n,0)=0 (n>=1), S(0,k)=0,k>=1"];
    for (row, want) in [("S(5,2)", "15"), ("S(6,3)", "90"), ("S(4,4)", "1"), ("S(3,5)", "0")] {
        exact(&with(&s2, row), want);
    }
    holds(&with(&s2, "S(5,2)=15"));
    fails(&with(&s2, "S(5,2)=10"));
    // 第 1 種（符号つき）
    let s1 = ["s_(n+1,k)=s_(n,k-1)-ns_(n,k), s_(0,0)=1, s_(n,0)=0 (n>=1), s_(0,k)=0,k>=1"];
    holds(&with(&s1, "s_(4,2)=11"));
    holds(&with(&s1, "s_(4,1)=-6"));
    fails(&with(&s1, "s_(4,1)=6"));
    // オイラー数
    let e = ["E(n,k)=(k+1)E(n-1,k)+(n-k)E(n-1,k-1), E(0,0)=1, E(n,0)=1 (n>=1), E(0,k)=0,k>=1"];
    holds(&with(&e, "E(4,1)=11"));
    fails(&with(&e, "E(4,1)=12"));
    // 格子の道
    let p = ["P(i,j)=P(i-1,j)+P(i,j-1)", "P(i,0)=1", "P(0,j)=1"];
    holds(&with(&p, "P(3,4)=35"));
    fails(&with(&p, "P(3,4)=34"));
    holds(&with(&p, "@sum(j,0,4) P(4-j,j)=16"));
}

#[test]
fn starts_on_the_diagonal() {
    let c = ["C(n,k)=C(n-1,k-1)+C(n-1,k), C(n,0)=C(n,n)=1"];
    exact(&with(&c, "C(6,3)"), "20");
    fails(&with(&c, "C(6,3)=19"));
    says(&c, &["2 つの番号の漸化式"]);
    // 三角形の外は、書いた行だけでは決まらない
    says(&with(&c, "C(2,5)"), &["決まっていません"]);
}

#[test]
fn dynamic_programming() {
    let path = ["m_(i,j)= max (m_(i-1,j),m_(i,j-1))+ij, m_(i,0)=0, m_(0,j)=0"];
    exact(&with(&path, "m_(3,3)"), "22");
    // ナップサック: 重さ 2, 3, 4・値段 3, 4, 5・合わせて 6 まで → 2 + 4 で 8
    let bag = ["w=(2,3,4)", "v=(3,4,5)", "m_(i,j)= @cases(m_(i-1,j), (j<w_(i)); max (m_(i-1,j),m_(i-1,j-w_(i))+v_(i)), (j>=w_(i))) , m_(0,j)=0"];
    exact(&with(&bag, "m_(3,6)"), "8");
    exact(&with(&bag, "m_(3,5)"), "7");
    // 最長共通部分列 1232 と 2321
    let same = ["u=(1,2,3,2)", "v=(2,3,2,1)", "L_(i,j)= @cases(L_(i-1,j-1)+1, (u_(i)=v_(j)); max (L_(i-1,j),L_(i,j-1)), (u_(i)≠v_(j))) , L_(i,0)=0, L_(0,j)=0"];
    exact(&with(&same, "L_(4,4)"), "3");
}

#[test]
fn missing_starts_are_named() {
    says(&[PASCAL[0], PASCAL[1], "c_(6,3)"], &["決まっていません", "c_{0,j}", "足してください"]);
    says(&[PASCAL[0], PASCAL[2], "c_(6,3)"], &["決まっていません", "c_{i,0}"]);
    says(&["D(i,j)=D(i-1,j)+D(i,j-1)", "D(i,0)=1", "D(3,4)"], &["D(0, j)"]);
}

#[test]
fn claims_for_every_index() {
    let line = "c_(n+1,k+1)=c_(n,k)+c_(n,k+1), c_(n,0)=1, c_(0,k)=0,k>=1";
    // 調べた範囲だけを言い、「真」とは言わない
    let got = read(&[line, "c_(n,k)= nCr(n,k)"]);
    assert!(got.starts_with("調べた") && !got.contains("（真）"), "{got}");
    fails(&[line, "c_(n,k)= nCr(k,n)"]);
    fails(&[line, "c_(n,k)=n+k"]);
}

#[test]
fn tables_right() {
    // 今までも読めた、行を分けた表の図
    let rows = ["D(i,j)=D(i-1,j)+D(i,j-1)", "D(i,0)=1", "D(0,j)=1"];
    says(&[rows[0], rows[1], rows[2], rows[0]], &["D の定義", "端から埋めた表"]);
    assert_eq!(look(&with(&rows, "D(3,4)")).2, Some(35.0));
}

// ---------------------------------------------------------------------------
// 微分の作用素
// ---------------------------------------------------------------------------

const D: &str = "D= @diff(x)";

#[test]
fn operators_as_operators() {
    for (yes, no) in [
        ("[D,x]=1", "[D,x]=0"),
        ("Dx-xD=1", "Dx-xD=x"),
        ("xD-Dx=-1", "xD=Dx"),
        ("(xD)^(2)=x^(2)D^(2)+xD", "(xD)^(2)=x^(2)D^(2)"),
        ("(D-1)(D-2)=D^(2)-3D+2", "(D-1)(D-2)=D^(2)+3D+2"),
        ("[D,x^(2)]=2x", "[D,x^(2)]=x"),
        ("[D^(2),x]=2D", "[D^(2),x]=D"),
        ("xD≠Dx", "D(xD)≠(Dx)D"),
        ("(D-a)(D-b)=D^(2)-(a+b)D+ab", "(D-a)(D-b)=D^(2)-(a+b)D-ab"),
    ] {
        holds(&[D, yes]);
        fails(&[D, no]);
    }
    // 名前・変数を替えて
    let theta = "theta =x @diff(x)";
    holds(&[theta, "theta ^(2)=x^(2) @diff(x,2) + theta"]);
    fails(&[theta, "theta ^(2)=x^(2) @diff(x,2)"]);
    holds(&["T= @diff(t)", "[T,t]=1"]);
    holds(&["[ @diff(x) ,x]=1"]);
    exact(&[D, "(xD)^(2)"], "x^{2}D^{2}+xD");
}

#[test]
fn operators_applied_to_functions() {
    for (yes, no) in [
        ("Dx^(3)=3x^(2)", "Dx^(3)=3x^(3)"),
        ("D(x^(3))=3x^(2)", "D(x^(3))=x^(2)"),
        ("(D^(2)+1) sin x=0", "(D^(2)-1) sin x=0"),
        ("D^(2)( sin x)=- sin x", "D^(2)( sin x)= sin x"),
        ("xDx^(2)=2x^(2)", "xDx^(2)=2x"),
        ("D(xD(x^(2)))=4x", "D(xD(x^(2)))=2x"),
    ] {
        holds(&[D, yes]);
        fails(&[D, no]);
    }
    let f = "f(x)=x^(3)";
    exact(&[f, D, "(Df)(2)"], "12");
    exact(&[f, D, "Df(2)"], "12");
    holds(&[f, D, "D^(2)f(2)=12"]);
    holds(&[f, D, "(xD)^(2)f=9x^(3)"]);
    exact(&[f, D, "g(x)=Df(x)", "g(2)"], "12");
    exact(&[D, "@int(x,0,1)(D(x^(2)))"], "1");
    // 振動子 −d²/dx²+x² の基底状態
    let h = "H=- @diff(x,2) +x^(2)";
    holds(&[h, "He^(-x^(2)/2)=e^(-x^(2)/2)"]);
    fails(&[h, "He^(-x^(2)/2)=2e^(-x^(2)/2)"]);
}

#[test]
fn operators_on_any_function() {
    holds(&[D, "(Dx-xD)f=f"]);
    holds(&[D, "Dxf=f+xDf"]);
    // 値を決めていない関数の値は出さない
    says(&[D, "Df"], &["決まっていない"]);
}

#[test]
fn operator_equations_are_differential_equations() {
    exact(&[D, "(D^(2)-3D+2)y=0"], "y=C_1e^{x}+C_2e^{2x}");
    exact(&[D, "(D^(2)-3D+2)y=e^(3x)"], r"y=C_1e^{x}+C_2e^{2x}+\frac{e^{3x}}{2}");
    exact(&[D, "((xD)^(2)-1)y=0"], r"y=C_1x+\frac{C_2}{x}");
    exact(&[D, "D^(2)y=-y"], r"y=C_1\cos x+C_2\sin x");
    exact(&["L= @diff(x,2) -3 @diff(x) +2", "Ly=0"], "y=C_1e^{x}+C_2e^{2x}");
    // D の行が無くても、慣習どおり。読み方を書く
    exact(&["(D^(2)-3D+2)y=0"], "y=C_1e^{x}+C_2e^{2x}");
    says(&["(D^(2)-3D+2)y=0"], &["D は d/dx と読みました"]);
    says(&["D= @diff(t)", "(D^(2)+4)y= sin t"], &["横軸 x が t"]);
}

#[test]
fn other_uses_of_d_right() {
    exact(&["D= ⟦1,0;0,2⟧", "D^( 2)"], r"\begin{pmatrix}1 & 0\\0 & 4\end{pmatrix}");
    says(&["D= ⦃(x,y)∣x^(2)+y^(2)<=1⦄", "D"], &["不等式の領域"]);
    holds(&["D(p)=p'", "M(p)=xp", "DM-MD=1"]);
    says(&["X=x @diff(y)", "Y= @diff(x)", "[X,Y]"], &["(0, −1)"]);
}

// ---------------------------------------------------------------------------
// 命題
// ---------------------------------------------------------------------------

#[test]
fn horseshoes_between_propositions() {
    exact(&["p⊃q"], r"\lnot p\lor q");
    exact(&["(P⊃Q)⇔(¬P∨Q)"], r"\top");
    exact(&["p⊃(q⊃p)"], r"\top");
    exact(&["(p⊃q)⇔(q⊃p)"], r"\left(p\land q\right)\lor \left(\lnot p\land \lnot q\right)");
    exact(&["¬(r⊃s)"], r"r\land \lnot s");
    says(&["p⊃q"], &["命題論理の式", "ならば"]);
}

#[test]
fn horseshoes_between_sets_right() {
    holds(&["A=⦃x∣x∈([0,2])⦄", "B=⦃x∣x∈([0,1])⦄", "A⊃B"]);
    fails(&["A=⦃x∣x∈([0,2])⦄", "B=⦃x∣x∈([0,1])⦄", "B⊃A"]);
    holds(&["p=(⦃1,2⦄)", "q=(⦃1⦄)", "p⊃q"]);
    says(&["A⊃B"], &["集合 A の定義がありません"]);
}

// ---------------------------------------------------------------------------
// 数の並び
// ---------------------------------------------------------------------------

#[test]
fn the_transform_by_its_definition() {
    let x = "x=(0,1,0,0)";
    let hat = "{hat_x}_(k)= @sum(n,0,N-1) x_(n)e^(-2 pi ikn/N)";
    exact(&[x, "$N=4", hat], r"\left(1,\ -i,\ -1,\ i\right)");
    exact(&[x, "$N=4", hat, "{hat_x}_1"], "-i");
    holds(&[x, "$N=4", hat, "{hat_x} =(1,-i,-1,i)"]);
    fails(&[x, "$N=4", hat, "{hat_x} =(1,i,-1,-i)"]);
    // 逆変換の式と、パーセバルの等式
    let back = "x_(n)=((1)/(4)) @sum(k,0,3) {hat_x}_(k)e^(2 pi ikn/4)";
    holds(&[x, "$N=4", hat, back]);
    fails(&[x, "$N=4", hat, "x_(n)=((1)/(2)) @sum(k,0,3) {hat_x}_(k)e^(2 pi ikn/4)"]);
    holds(&[x, "$N=4", hat, "@sum(k,0,3) abs( {hat_x}_(k))^(2)=4 @sum(n,0,3) abs(x_(n))^(2)"]);
    fails(&[x, "$N=4", hat, "@sum(k,0,3) abs( {hat_x}_(k))^(2)= @sum(n,0,3) abs(x_(n))^(2)"]);
    // 名前を替えて
    exact(&["a=(1,2,3,4)", "X_(k)= @sum(n,0,3) a_(n)e^(-2 pi ikn/4)", "X_1"], "-2+2i");
}

#[test]
fn the_transform_by_name() {
    exact(&["{dft} ((0,1,0,0))"], r"\left(1,\ -i,\ -1,\ i\right)");
    exact(&["{dft} (0,1,0,0)"], r"\left(1,\ -i,\ -1,\ i\right)");
    let a = "a=(1,2,3,4)";
    exact(&[a, "{dft} (a)"], r"\left(10,\ -2+2i,\ -2,\ -2-2i\right)");
    holds(&[a, "{idft} ( {dft} (a))=a"]);
    fails(&[a, "{dft} ( {dft} (a))=a"]);
    holds(&["{dft} ((1,1,1,1))=(4,0,0,0)"]);
    fails(&["{dft} ((1,1,1,1))=(4,0,0,1)"]);
    // 個数が 4 の倍数でなくても、式のまま
    exact(&["a=(0,1,0)", "{dft} @falling(a,1)"], r"-\frac{1}{2}-\frac{\sqrt{3}}{2}i");
    says(&["b=(1,2,3)", "{dft} @falling(b,3)"], &["3 個の並び", "0 から 2 まで"]);
}

#[test]
fn convolutions() {
    let (a, b) = ("a=(1,2,3)", "b=(4,5,6)");
    exact(&[a, b, "a ⊛ b"], r"\left(4,\ 13,\ 28,\ 27,\ 18\right)");
    exact(&[a, b, "a @cyclic b"], r"\left(31,\ 31,\ 28\right)");
    holds(&[a, b, "a ⊛ b=b ⊛ a"]);
    fails(&[a, b, "a ⊛ b=(4,13,28,27,19)"]);
    // 番号の付いた (a*b)_2 は、内積の下降階乗 992 ではない
    exact(&[a, b, "@falling(a*b,2)"], "28");
    let rule = "@falling(a*b,n) = @sumset(m; ⊤) a_(m)b_(n-m)";
    exact(&[a, b, rule], r"\left(4,\ 13,\ 28,\ 27,\ 18\right)");
    holds(&[a, b, rule, "a*b=(4,13,28,27,18)"]);
    exact(&[a, b, rule, "@falling(a*b,4)"], "18");
    let turned = "c_(n)= @sum(m,0,2) a_(m)b_((n-m)%%3)";
    exact(&[a, b, turned, "c_0"], "31");
    exact(&[a, b, "c_(n)= @sum(m,0,n) a_(m)b_(n-m)", "c_2"], "28");
    // たたみ込みの定理は、巡回のほう
    holds(&[a, b, "{dft} (a @cyclic b)= {dft} (a) {dft} (b)"]);
    fails(&[a, b, "{dft} (a ⊛ b)= {dft} (a) {dft} (b)"]);
    says(&[a, "b=(4,5)", "a @cyclic b"], &["個数の同じ並び"]);
}

#[test]
fn products_of_lists_right() {
    assert_eq!(look(&["a=(1,2,3)", "b=(4,5,6)", "a*b"]).2, Some(32.0));
    says(&["f(x)= exp (-x^(2))", "g(x)= exp (-x^(2))", "f ⊛ g"], &["畳み込み"]);
}

// ---------------------------------------------------------------------------
// 曲線の上の積分
// ---------------------------------------------------------------------------

const RING: &str = "C= ⦃(x,y,z)∣abs(z)=2⦄";

#[test]
fn where_the_pole_is() {
    let f = "@intset(C; {d_z})(((1)/(z-a)))";
    let both = ["|a| < 2 のとき 2πi", "|a| > 2 のとき 0", "|a| = 2 では"];
    says(&[RING, f], &both);
    // 同じ円の、ほかの書き方
    for c in ["C(t)=2e^(it)", "C= ⦃(x,y)∣x^(2)+y^(2)=4⦄", "C= ⦃z∣(z∈ℂ)∧(abs(z)=2)⦄"] {
        says(&[c, f], &both);
    }
    let edge = "@intset((x,y),(x,y)∈∂(D); {d_z})(((1)/(z-a)))";
    says(&["D= ⦃z∣abs(z)<=2⦄", edge], &both);
    // 逆回り・楕円
    says(&["C(t)= @cases(2e^(-it),0<=t<=2 pi)", f], &["|a| < 2 のとき −2πi"]);
    says(&["C= ⦃(x,y)∣((x^(2))/(4))+y^(2)=1⦄", f], &["a が C の内側のとき 2πi", "外側のとき 0"]);
    // 中の関数
    says(&[RING, "@intset(C; {d_z})(((e^(z))/(z-a)))"], &["|a| < 2 のとき 2πie^a"]);
    says(&[RING, "@intset(C; {d_z})(((1)/((z-1)(z-a))))"], &["|a| < 2 のとき 0", "|a| > 2 のとき −2πi/(a−1)"]);
    says(&[RING, "@intset(C; {d_z})(((1)/(2z-a)))"], &["|a| < 4 のとき πi"]);
    says(&[RING, "@intset(C; {d_z})(((1)/((z-a)(z-b))))"], &["|a| < 2 かつ |b| < 2 のとき 0", "2πi/(a−b)"]);
}

#[test]
fn claims_about_contours() {
    says(&[RING, "@intset(C; {d_z})(((1)/(z-a))) =2 pi i"], &["|a| < 2 のときだけ成り立つ（真）"]);
    says(&[RING, "((1)/(2 pi i)) @intset(C; {d_z})(((cos z)/(z-a))) = cos a"], &["|a| < 2 のときだけ成り立つ（真）"]);
    holds(&[RING, "abs(a)<2", "@intset(C; {d_z})(((1)/(z-a))) =2 pi i"]);
    fails(&[RING, "abs(a)>2", "@intset(C; {d_z})(((1)/(z-a))) =2 pi i"]);
    says(&[RING, "@intset(C; {d_z})(((1)/((z-2)(z-a))))"], &["z = 2 が C の上"]);
}

#[test]
fn contours_right() {
    exact(&[RING, "@intset(C; {d_z})(((1)/(z-1)))"], r"2\pi i");
    exact(&[RING, "$a=5", "@intset(C; {d_z})(((1)/(z-a)))"], "0");
    exact(&["D= ⦃z∣abs(z)<=2⦄", "@intset((x,y),(x,y)∈∂(D); {d_z})(((1)/(z-1)))"], r"2\pi i");
}

// ---------------------------------------------------------------------------
// 最小の最大
// ---------------------------------------------------------------------------

#[test]
fn a_minimum_of_maxima() {
    let f = "f(x,y)=(x-y)^(2)";
    let (up, down) = ("@min(x,0,1) @max(y,0,1) f(x,y)", "@max(y,0,1) @min(x,0,1) f(x,y)");
    exact(&[f, up], r"\frac{1}{4}");
    exact(&[f, down], "0");
    says(&[f, up], &["x = 1/2、y = 0, 1 で取る", "順を替えた max_y min_x は 0"]);
    fails(&[f, &format!("{up}= {down}")]);
    holds(&[f, &format!("{down}<= {up}")]);
    // 集合の名前・有限集合
    let sets = ["A=⦃x∣x∈([0,1])⦄", "B=⦃x∣x∈([0,1])⦄", f];
    exact(&with(&sets, "@choicemin(x∈A) @choicemax(y∈B) f(x,y)"), r"\frac{1}{4}");
    exact(&["@choicemin(x∈⦃0,1,2⦄) @choicemax(y∈⦃0,1⦄) (x^(2)-3xy)"], "0");
    exact(&["@min(x,0,2) @choicemax(y∈⦃0,1⦄) (x^(2)-3xy+y)"], r"\frac{1}{9}");
    // 鞍点のある式は、順を替えても同じ
    let g = "g(x,y)=x^(2)-y^(2)";
    holds(&[g, "@min(x∈ℝ) @max(y∈ℝ) g(x,y)= @max(y∈ℝ) @min(x∈ℝ) g(x,y)"]);
    // 括弧の無い中身も、束縛した文字のある所まで
    exact(&["@min(x,0,1) @max(y,0,1) x^(2)-y^(2)"], "0");
}

#[test]
fn a_dual_problem() {
    holds(&["@min(x∈[1,∞)) x^(2)= @max({lambda}∈[0,∞)) @min(x∈ℝ) (x^(2)+ {lambda} (1-x))"]);
    fails(&["@min(x∈[1,∞)) x^(2)= @max({lambda}∈[0,∞)) @min(x∈ℝ) (x^(2)+ {lambda} (2-x))"]);
    says(&["@max({lambda}∈[0,∞)) @min(x∈ℝ) (x^(2)+ {lambda} (1-x))"], &["λ = 2、x = 1 で取る", "等しい"]);
    let g = "g( {lambda} )= @min(x∈ℝ) (x^(2)+ {lambda} (1-x))";
    exact(&[g, "@max({lambda}∈[0,∞)) g( {lambda} )"], "1");
    // 等式の条件: 乗数は負にもなる
    holds(&["@max(mu∈ℝ) @min(x∈ℝ) (x^(2)+ mu (x-3))=9"]);
    fails(&["@max(mu∈ℝ) @min(x∈ℝ) (x^(2)+ mu (x-3))=8"]);
}

#[test]
fn where_the_minimum_is() {
    says(&["{argmin}_(x)x^(2)-4x"], &["有限集合（1 個: 2）", "実数全体"]);
    holds(&["{argmin}_(x∈ℝ)(x^(2)-4x)=2"]);
    fails(&["{argmin}_(x∈ℝ)(x^(2)-4x)=3"]);
    // 取る点が 2 つなら、片方だけとは等しくない
    fails(&["{argmin}_(x∈ℝ)(x^(4)-2x^(2))=1"]);
    says(&["{argmin}_(x∈[0,1]) @max(y,0,1) (x-y)^(2)"], &["0.5"]);
}

#[test]
fn unbounded_right() {
    says(&["f(x,y)=x+y", "@min(x∈ℝ) @max(y,0,1) f(x,y)"], &["最小値は無い"]);
    says(&["{argmin}_(x∈ℝ)e^(x)"], &["空集合"]);
    holds(&["{argmin}_(x∈ℝ)(x^(4)-2x^(2))=⦃-1,1⦄"]);
}

// ---------------------------------------------------------------------------
// 差分・並べ書き
// ---------------------------------------------------------------------------

#[test]
fn shift_operators() {
    holds(&["E-1= {Delta}"]);
    fails(&["E+1= {Delta}"]);
    holds(&["@lap @grad = @lap - @grad"]);
    fails(&["@lap @grad = @lap + @grad"]);
    let a = "a_(n)=2^(n)";
    holds(&[a, "(E-1)^(2)a_(n)=a_(n)"]);
    fails(&[a, "(E-1)^(2)a_(n)=2a_(n)"]);
    holds(&["b_(n)=3^(n)", "(E-3)b_(n)=0"]);
    fails(&["b_(n)=3^(n)", "(E-2)b_(n)=0"]);
}

#[test]
fn sums_with_no_lower_end() {
    // 0 から数えるか 1 から数えるかで変わる等式を、「偽」と言わない
    let got = read(&["@sumset(k; k<n) 2^(k)=2^(n)-1"]);
    assert!(got.contains("0 からなら成り立つ、1 からなら成り立たない") && !got.contains("（偽）"), "{got}");
    // どちらでも同じなら、今までどおり
    holds(&["@sumset(k; k<n) k=((n(n-1))/(2))"]);
    fails(&["@sumset(k; k<n) k=((n(n+1))/(2))"]);
    holds(&["@sumset(k; 0<=k<n) 2^(k)=2^(n)-1"]);
}

#[test]
fn differences_right() {
    holds(&["@lap n^(@under(3))=3n^(@under(2))"]);
    fails(&["@lap n^(@under(3))=3n^(2)"]);
    assert_eq!(look(&["f(x,y)=x^(2)+y^(2)", "@lap f"]).2, Some(4.0));
    holds(&["a_(n)=n^(2)", "@lap a_(n)=2n+1"]);
}

#[test]
fn chains_with_dots() {
    let rise = "a_1<a_2<…<a_(n)";
    holds(&["a=(1,2,3)", "$n=3", rise]);
    fails(&["a=(1,3,2)", "$n=3", rise]);
    // n を書いていなければ、並びの個数
    says(&["a=(1,2,3)", rise], &["（真）", "個数 3"]);
    fails(&["a=(1,2,2)", rise]);
    holds(&["a=(1,2,2)", "a_1<=a_2<=…<=a_(n)"]);
    fails(&["a=(1,2,3)", "a_1=a_2=…=a_(n)"]);
    fails(&["a=(3,2,1)", "0<a_1<a_2<…<a_(n)"]);
    // 座標と同じ字の並び
    holds(&["x=(1,2,3)", "$n=3", "x_1<x_2<…<x_(n)"]);
    fails(&["x=(1,3,2)", "$n=3", "x_1<x_2<…<x_(n)"]);
    // 一般項の数列は、どの n でも
    holds(&["b_(n)=n^(2)", "b_1<b_2<…<b_(n)"]);
    fails(&["b_(n)=(-1)^(n)", "b_1<b_2<…<b_(n)"]);
    says(&["p_1<p_2<…<p_(n)"], &["決まっていません"]);
}

#[test]
fn sums_and_products_with_dots() {
    exact(&["a=(3,1,4)", "a_1a_2…a_(n)"], "12");
    exact(&["x=(1,2,3)", "x_1+x_2+…+x_(n)"], "6");
    exact(&["a=(1,2)", "b=(3,4)", "a_1b_1+a_2b_2+…+a_(n)b_(n)"], "11");
    // 個数の違う並びが混ざれば、決めない
    says(&["a=(1,2,3,4)", "b=(1,2)", "a_1b_1+a_2b_2+…+a_(n)b_(n)"], &["'n'"]);
    // 決めた並びの、番号の付いた項
    exact(&["x=(3,1,4,1,5)", "x_3"], "4");
    exact(&["x=(1,2,3)", "y=(1,0,1)", "@sum(k,1,3) x_(k)y_(k)"], "4");
}

#[test]
fn listed_sums_right() {
    let a = "a_(n)=n^(2)";
    assert_eq!(look(&["$n=5", a, "a_1+a_2+…+a_(n)"]).2, Some(55.0));
    holds(&[a, "a_1+a_2+…+a_(n)=((n(n+1)(2n+1))/(6))"]);
    fails(&[a, "a_1+a_2+…+a_(n)=((n(n+1))/(2))"]);
}

/// データの並び x=[1,2,3,4] の項・平均・分散
#[test]
fn data_and_the_mean() {
    let x = "x=[1,2,3,4]";
    holds(&[x, "conj(x) =((5)/(2))"]);
    fails(&[x, "conj(x) =3"]);
    holds(&[x, "((1)/(4)) @sum(i,1,4) x_(i)=((5)/(2))"]);
    fails(&[x, "((1)/(4)) @sum(i,1,4) x_(i)=2"]);
    holds(&[x, "((1)/(4)) @sum(i,1,4) (x_(i)- conj(x) )^(2)=((5)/(4))"]);
    fails(&[x, "((1)/(4)) @sum(i,1,4) (x_(i)- conj(x) )^(2)=1"]);
    holds(&["a=[2,4,9]", "conj(a) =5"]);
    fails(&["a=[2,4,9]", "conj(a) =4"]);
    holds(&[x, "y=[2,4,6,8]", "@sum(i,1,4) (x_(i)- conj(x) )(y_(i)- conj(y) )=10"]);
    fails(&[x, "y=[2,4,6,8]", "@sum(i,1,4) (x_(i)- conj(x) )(y_(i)- conj(y) )=5"]);
    // 使う行が無ければ直線。複素数の共役もそのまま
    says(&[x], &["x = f(y"]);
    fails(&["$a=2", "conj(a) =3"]);
}
