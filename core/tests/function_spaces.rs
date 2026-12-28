//! 関数を元とする空間の計算（`views/function_spaces/`）: 内積の行のある一覧での直交化・射影・最小の距離・作用素のノルム・ノルムと直交の判定と、写した測度の密度。
//! 答えは手計算。正しい主張と、数・式を少し変えた間違った主張を対にする。行は、画面が打った行を計算エンジンの文に直した形

#[path = "common/view.rs"]
mod view;

use graph_core::equation::Plot;
use view::Sheet;

/// 最後の行の種類の文と、図の注（誤りなら「誤り: 文」）
fn read(rows: &[&str]) -> String {
    match Sheet::new(rows).set("line", "true").read(rows.len() - 1) {
        Err(e) => format!("誤り: {e}"),
        Ok(l) => {
            let own = if let Plot::Scene(s) = &l.plot { s.notes.join(" ／ ") } else { String::new() };
            format!("{} ／ {own}", l.kind)
        }
    }
}

/// 最後の行の数の値
fn value(rows: &[&str]) -> f64 {
    let params = Default::default();
    let mut own = [rows[rows.len() - 1].to_string()];
    let _defs = graph_core::generic::install(&rows.join("\n"), &mut own, &params).unwrap_or_else(|e| panic!("{rows:?}: {e}"));
    graph_core::equation::eval_constant(&own[0]).unwrap_or_else(|e| panic!("{rows:?} → {}: {e}", own[0]))
}

fn near(rows: &[&str], want: f64) {
    let got = value(rows);
    assert!((got - want).abs() < 1e-9 * (1.0 + want.abs()), "{rows:?}: {got}（正しくは {want}）");
}

/// 行の並び（`;;` でつなぐ）ごとに、文の中にあるはずの語（`!` で始まるものは、あってはいけない語）
fn check(cases: &[(&str, &[&str])]) {
    let mut wrong = Vec::new();
    for (rows, want) in cases {
        let rows: Vec<&str> = rows.split(";;").collect();
        let got = read(&rows);
        for w in *want {
            if w.strip_prefix('!').map_or_else(|| !got.contains(w), |w| got.contains(w)) {
                wrong.push(format!("{rows:?}\n    「{w}」: {got}"));
            }
        }
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

const YES: &str = "成り立つ（真）";
const NO: &str = "成り立たない（偽）";
const OPEN: &str = "決められません";

/// 内積 $\int_a^bf(x)g(x)w\,dx$ の行
fn inner(a: &str, b: &str, w: &str) -> String {
    format!("@dot(f,g) = @int(x,{a},{b})(f(x)g(x){w})")
}

#[test]
fn the_written_definition_and_the_command_agree() {
    let steps = "f_0(x)=1;;f_1(x)=x;;f_2(x)=x^(2);;e_0(x)=f_0(x);;e_1(x)=f_1(x)-((@dot(f_1,e_0))/(@dot(e_0,e_0)))e_0(x);;e_2(x)=f_2(x)- @sum(j,0,1) ((@dot(f_2,e_(j)))/(@dot(e_(j),e_(j))))e_(j)(x)";
    let short = "f_0=1;;f_1=x;;f_2=x^(2);;e_0=f_0;;e_1=f_1-((@dot(f_1,e_0))/(@dot(e_0,e_0)))e_0;;e_2=f_2- @sum(j,0,1) ((@dot(f_2,e_(j)))/(@dot(e_(j),e_(j))))e_(j)";
    let any = "f_(n)(x)=x^(n);;e_(n)(x)=f_(n)(x)- @sum(j,0,n-1) ((@dot(f_(n),e_(j)))/(@dot(e_(j),e_(j))))e_(j)(x)";
    for (h, want) in [
        (inner("-1", "1", ""), "x² − 1/3"),
        (inner("0", "1", ""), "x² − x + 1/6"),
        (inner("0", "∞", "e^(-x)"), "x² − 4x + 2"),
        ("@dot(f,g) = @int(x,0,∞)(fge^(-x))".to_string(), "x² − 4x + 2"),
        ("@dot(f,g) = @sum(k,0,3) f(k)g(k)".to_string(), "x² − 3x + 1"),
    ] {
        for rows in [format!("{h};;{steps}"), format!("{h};;{short}"), format!("{h};;{any};;e_2"), format!("{h};;@gramschmidt (1,x,x^(2))"), format!("{h};;f_0=1;;f_1=x;;f_2=x^(2);;@gramschmidt (f_0,f_1,f_2)")] {
            check(&[(&rows, &[want])]);
        }
    }
    let h = inner("-1", "1", "");
    check(&[
        (&format!("{h};;{any}"), &["e₂ = x² − 1/3", "e₃ = x³ − (3/5)x"]),
        // 後の行で使う・主張として比べる
        (&format!("{h};;{steps};;e_1⟂e_2"), &[YES, "⟨x, x² − 1/3⟩ = 0"]),
        (&format!("{h};;{steps};;e_2⟂x^(2)"), &[NO, "8/45"]),
        (&format!("{h};;{steps};;e_2(x)=x^(2)-((1)/(3))"), &[YES]),
        (&format!("{h};;{steps};;e_2=x^(2)-((1)/(2))"), &[NO]),
        (&format!("{h};;{any};;@dot(e_3,e_1) =0"), &[YES]),
        (&format!("{h};;{any};;@dot(e_3,f_3) =0"), &[NO, "8/175"]),
        // 名前・変数を変えたもの
        ("@dot(p,q) = @int(t,0,1)(p(t)q(t));;u_1=1;;u_2=t;;v_2=u_2-((@dot(u_2,u_1))/(@dot(u_1,u_1)))u_1", &["x − 1/2"]),
        // 導関数の入った内積（書いた式のとおり）。⟨x², x⟩ = 1/4 + 1、長さ √(1/12 + 1)
        ("@dot(f,g) = @int(x,0,1)(f(x)g(x)) + @int(x,0,1)(f'(x)g'(x));;@gramschmidt (1,x,x^(2))", &["x² − x + 1/6", "√39/6"]),
        // 内積でない行・従属な並び・ベクトルの直交化
        (&format!("{};;@gramschmidt (1,x)", inner("-1", "1", "x")), &["内積ではありません"]),
        ("@gramschmidt (1,x,x^(2))", &["誤り"]),
        (&format!("{h};;@gramschmidt (1,x,1+x)"), &["1 本を除きました"]),
        (&format!("{h};;@gramschmidt ((1,1),(0,1))"), &["正規直交化", "0.707107"]),
        // 式だけで決めた関数の列は、今までの図のまま。その 1 次結合は、計算した式も書く
        ("@dot(f,g) = @int(x,-pi,pi)(f(x)g(x));;s_(k)(x)=sin(kx)", &["s の定義", "関数の列"]),
        ("@dot(f,g) = @int(x,-pi,pi)(f(x)g(x));;f(x)=x;;s_(k)(x)=sin(kx);;y=@sum(k,1,2) ((@dot(f,s_(k)))/(@dot(s_(k),s_(k))))s_(k)(x)", &["2sin(x) − sin(2x)"]),
        // 自分に戻る定義で止まらない
        (&format!("{h};;e_2=x-e_2"), &["自分に戻って"]),
    ]);
    near(&[&h, "P= @gramschmidt (1,x,x^(2))", "P_3(2)"], 11.0 / 3.0);
    near(&[&h, "P= @gramschmidt (1,x,x^(2))", "@dot(P_3,P_3)"], 8.0 / 45.0);
    near(&[&h, "P= @gramschmidt (1,x,x^(2))", "@dot(P_2,P_3)"], 0.0);
    near(&["mu = @restrict({lambda},[0,1])", "f(x)=x", "@dot(f,g) = @int(x,0,1)(f(x)g(x))", "((@dot(f,1))/(@norm(f) @norm(1)))"], 0.75f64.sqrt());
    near(&[&h, "f_(n)(x)=x^(n)", "e_(n)(x)=f_(n)(x)- @sum(j,0,n-1) ((@dot(f_(n),e_(j)))/(@dot(e_(j),e_(j))))e_(j)(x)", "e_2(2)"], 11.0 / 3.0);
}

#[test]
fn projections_and_least_squares() {
    let h = inner("0", "1", "");
    let v = "V= @span(1,x);;f(x)=x^(2)";
    // x² の 1, x への射影は x − 1/6、残差 x² − x + 1/6 の長さは 1/√180
    let r = 1.0 / 180f64.sqrt();
    let rows = |last: &str| -> f64 { value(&format!("{h};;{v};;{last}").split(";;").collect::<Vec<_>>()) };
    for last in ["@norm(f- {proj_V} f)", "@min(a∈ℝ) @min(b∈ℝ) @norm(f-(a+bx))", "@min(b∈ℝ) @min(c∈ℝ) @norm(f-bx-c)", "@choicemin(v∈V) @norm(f-v)", "@choiceinf(v∈V) @norm(f-v)", "@dist (f,V)"] {
        assert!((rows(last) - r).abs() < 1e-12, "{last}: {}", rows(last));
    }
    assert!((rows("@min(a∈ℝ) @min(b∈ℝ) @int(x,0,1)((x^(2)-a-bx)^(2))") - r * r).abs() < 1e-12);
    // 内積の行が無くても、書いた積分の最小
    near(&["@min(a∈ℝ) @min(b∈ℝ) @int(t,0,1)((t^(2)-a-bt)^(2))"], r * r);
    let row = |last: &str| format!("{h};;{v};;{last}");
    check(&[
        (&row("{proj_V} f"), &["x − 1/6"]),
        (&row("p= {proj_V} f"), &["p の定義", "x − 1/6"]),
        (&row("{proj_V} f=x-((1)/(6))"), &[YES]),
        (&row("{proj_V} f=x-((1)/(5))"), &[NO]),
        (&row("f- {proj_V} f⟂V"), &[YES]),
        (&row("f⟂V"), &[NO, "⟨x², 1⟩ = 1/3"]),
        (&row("f∈V"), &[NO, "x² − x + 1/6"]),
        (&row("f∉V"), &[YES]),
        (&row("3-2x∈V"), &[YES]),
        (&row("V= @span(1,x)"), &["2 次元", "x − 1/2"]),
        (&row("@min(a∈ℝ) @min(b∈ℝ) @norm(f-(a+bx)) ^(2)=((1)/(180))"), &[YES]),
        (&row("@min(a∈ℝ) @min(b∈ℝ) @norm(f-(a+bx)) ^(2)=((1)/(181))"), &[NO]),
        (&row("{proj}_(x)(x^(2))"), &["(3/4)x"]),
        (&format!("{};;V= @span(1,cos x,sin x);;f(x)=x;;{{proj_V}} f", inner("0", "2 pi", "")), &["π − 2sin(x)"]),
        (&format!("{};;V= @span(1,x,x^(2));;f(x)=abs(x);;{{proj_V}} f", inner("-1", "1", "")), &["(15/16)x² + 3/16"]),
        // 閉じた形の無い積分は、近似と書く
        (&row("g(x)=e^(-x^(2));;{proj_V} g"), &["0.688221", "近似"]),
        (&row("{proj_V} f"), &["!近似"]),
    ]);
}

#[test]
fn norms_of_operators() {
    let h = inner("0", "1", "");
    let size = |own: &str, want: f64| near(&[&h, own, "@norm(T)"], want);
    size("(Tf)(x)=xf(x)", 1.0);
    size("(Tf)(x)=(x-x^(2))f(x)", 0.25);
    size("(Tf)(t)=3t^(2)f(t)", 3.0);
    size("(Tf)(x)= @int(t,0,x)(f(t))", 2.0 / std::f64::consts::PI);
    size("(Tf)(x)=3 @int(t,x,1)(f(t))", 6.0 / std::f64::consts::PI);
    // ∫|f(x/2)|² = 2∫_0^{1/2}|f|²、∫|f(√x)|² = ∫2u|f(u)|²
    size("(Tf)(x)=f(((x)/(2)))", 2f64.sqrt());
    size("(Tf)(x)=f( sqrt(x))", 2f64.sqrt());
    size("(Tf)(x)=f(1-x)", 1.0);
    // 核 xt は ‖x‖² = 1/3、x + t は 1/2 + 1/√3
    size("(Tf)(x)= @int(t,0,1)(xtf(t))", 1.0 / 3.0);
    size("(Tf)(x)= @int(t,0,1)((x+t)f(t))", 0.5 + 1.0 / 3f64.sqrt());
    size("(Tf)(x)=0", 0.0);
    near(&[&inner("-∞", "∞", ""), "(Tf)(x)= @int(t,-∞,∞)(e^(-x^(2)-t^(2))f(t))", "@norm(T)"], (std::f64::consts::PI / 2.0).sqrt());
    near(&[&inner("-∞", "∞", ""), "(Tf)(x)=f(2x)", "@norm(T)"], 0.5f64.sqrt());
    // 長さを変えた範囲・重み
    near(&["T:L^(2)[0,2]→L^(2)[0,2]", "(Tf)(x)= @int(t,0,x)(f(t))", "@norm(T)"], 4.0 / std::f64::consts::PI);
    near(&[&inner("0", "∞", "e^(-x)"), "(Tf)(x)=f(x+1)", "@norm(T)"], 0.5f64.exp());
    near(&[&inner("0", "2 pi", ""), "(Tf)(x)= @int(t,0,2 pi)(cos(x-t)f(t))", "@norm(T)"], std::f64::consts::PI);
    // 定義の式そのまま（数列の作用素・行列も）
    for sup in ["@sup(f; @norm(f) <=1) @norm(Tf)", "@sup(f; @norm(f) =1) @norm(T(f))", "@sup(f; f≠0) ((@norm(Tf))/(@norm(f)))", "@supof(⦃@norm(Tf)∣@norm(f) <=1⦄)", "@sup(f; @lpnorm(f,2) <=1) @lpnorm(Tf,2)", "@lpnorm(T,op)"] {
        near(&[&h, "(Tf)(x)=xf(x)", sup], 1.0);
        near(&[&h, "(Tf)(x)= @int(t,0,x)(f(t))", sup], 2.0 / std::f64::consts::PI);
    }
    near(&["D @falling(a,n) =((a_(n))/(n+1))", "@sup(a; @lpnorm(a,2) <=1) @lpnorm(D(a),2)"], 0.5);
    near(&["A= ⟦3,0;4,5⟧", "@sup(v; @norm(v) <=1) @norm(Av)"], 45f64.sqrt());
    near(&["A= ⟦3,0;4,5⟧", "f(v)=Av", "@sup(v; @norm(v) =1) @norm(f(v))"], 45f64.sqrt());
    near(&["S(a)=(0,a_1,a_2,…)", "@sup(a; @lpnorm(a,2) =1) @lpnorm(S(a),2)"], 1.0);
}

#[test]
fn bounds_when_the_norm_is_not_known() {
    let row = |own: &str, last: &str| format!("{};;(Tf)(x)={own};;{last}", inner("0", "1", ""));
    let sum = "xf(x)+ @int(t,0,x)(f(t))";
    check(&[
        (&row("xf(x)", "@norm(T)"), &["ちょうどこの倍率になる f は無い"]),
        (&row("abs(x-((1)/(2)))f(x)", "@norm(T)"), &["|x − 1/2|", "!ちょうど"]),
        (&row("xf(x)", "@norm(T) =1"), &[YES]),
        (&row("xf(x)", "@norm(T) =((1)/(2))"), &[NO]),
        (&row("xf(x)", "@norm(T) = @sup(f; @norm(f) <=1) @norm(Tf)"), &["定義の式", "値は 1"]),
        (&row("@int(t,0,x)(f(t))", "@norm(T) =((2)/(pi))"), &[YES]),
        (&row("@int(t,0,x)(f(t))", "@norm(T) =((3)/(5))"), &[NO]),
        (&row(sum, "@norm(T)"), &[OPEN, "少なくとも 1.199669"]),
        (&row(sum, "@norm(T) >=1"), &[YES]),
        (&row(sum, "@norm(T) <=1"), &[NO]),
        (&row(sum, "@norm(T) <=2"), &[OPEN, "!（真）", "!（偽）"]),
        // 核 min(x,t) の本当の値は 4/π² = 0.405284…。下からの見積もりだけなので、等しいとは言わない
        (&row("@int(t,0,1)(min(x,t)f(t))", "@norm(T) =((4)/(pi^(2)))"), &[OPEN, "少なくとも 0.405284"]),
        (&row("@int(t,0,1)(min(x,t)f(t))", "@norm(T) =((2)/(5))"), &[NO]),
        (&row("@int(t,0,x)((x-t)f(t))", "@norm(T) <=((1)/(3))"), &[YES, "多くとも 0.288676"]),
        (&row("f'(x)", "@norm(T)"), &["∞", "有界でない"]),
        (&row("f'(x)", "@norm(T) <∞"), &[NO]),
        (&row("((f(x))/(x))", "@norm(T)"), &["∞"]),
        (&row("xf(((1)/(2)))", "@norm(T)"), &["∞"]),
        (&row("f(x^(2))", "@norm(T)"), &["∞"]),
        (&row("f(x+1)", "@norm(T)"), &["誤り", "範囲 [0, 1] の外"]),
        (&row("f(x)^(2)", "@norm(T)"), &["誤り", "1 次の式でない"]),
        ("(Tf)(x)=xf(x);;@norm(T)", &["誤り", "どの空間の作用素か"]),
        (&row("xf(x)", "f(x)=x^(2);;@norm(Tf) <= @norm(T) @norm(f)"), &[YES]),
        (&row("xf(x)", "f(x)=x^(2);;@norm(Tf) = @norm(T) @norm(f)"), &[NO]),
        (&row("@int(t,0,x)(f(t))", "g(x)=x;;T^(2)g"), &["(1/6)x³"]),
        // 決まっていない f・g の等式は、作用素の道のまま
        (&row("xf(x)", "@dot(Tf,g) = @dot(f,Tg)"), &[YES]),
        (&row("xf(x)", "f(x)=x;;g(x)=x^(2);;@dot(Tf,g) = @dot(f,Tg)"), &[YES, "1/5"]),
        (&row("xf(x)", "f(x)=x;;g(x)=x^(2);;@dot(Tf,g) = @dot(f,g)"), &[NO]),
    ]);
}

#[test]
fn powers_and_right_angles_use_the_written_product() {
    let h = inner("-1", "1", "");
    let w = inner("0", "∞", "e^(-x)");
    near(&[&h, "f(x)=x", "@lpnorm(f,1)"], 1.0);
    near(&[&h, "f(x)=x", "@lpnorm(f,2)"], (2.0f64 / 3.0).sqrt());
    near(&[&h, "f(x)=2x", "@lpnorm(f,∞)"], 2.0);
    near(&[&w, "f(x)=x", "@lpnorm(f,1)"], 1.0);
    near(&[&w, "f(x)=x", "@lpnorm(f,2)"], 2f64.sqrt());
    near(&[&w, "f(x)=x", "@lpnorm(f,3)"], 6f64.cbrt());
    // 範囲を書いたノルム・ベクトルのノルムは、書いたとおり
    near(&[&h, "f(x)=x", "@lpnormon(f,2,[0,1])"], (1.0f64 / 3.0).sqrt());
    near(&[&h, "a=(3,4)", "@lpnorm(a,1)"], 7.0);
    near(&[&h, "a=(3,4)", "@norm(a)"], 5.0);
    let row = |own: &str, last: &str| format!("{h};;f(x)={own};;{last}");
    check(&[
        (&row("x", "f∈L^(2)"), &[YES, "[−1, 1]"]),
        (&row("((1)/(sqrt(abs(x))))", "f∈L^(1)"), &[YES]),
        (&row("((1)/(sqrt(abs(x))))", "f∈L^(2)"), &[NO]),
        (&row("((1)/(sqrt(abs(x))))", "f∉L^(2)"), &[YES]),
        (&row("x", "f∈L^(2)(ℝ)"), &[NO]),
        (&row("x", "f∈C(ℝ)"), &[YES]),
        (&format!("{w};;f(x)=x;;f∈L^(2)"), &[YES, "重み e^(−x)"]),
        (&format!("{w};;f(x)=e^(x);;f∈L^(2)"), &[NO]),
        (&row("x", "g(x)=x^(2);;f⟂g"), &[YES]),
        (&row("x", "g(x)=x^(3);;f⟂g"), &[NO, "2/5"]),
        (&row("x", "¬(f⟂x^(3))"), &[YES]),
        (&format!("{};;f(x)=x;;g(x)=x^(2);;f⟂g", inner("0", "1", "")), &[NO, "1/4"]),
        (&format!("{h};;a=(1,2);;b=(2,-1);;a⟂b"), &[YES]),
        (&format!("{h};;a=(1,2);;b=(2,1);;a⟂b"), &[NO]),
        // ピタゴラス
        (&row("x", "g(x)=x^(2);;@norm(f+g) ^(2)= @norm(f) ^(2)+ @norm(g) ^(2)"), &[YES, "16/15"]),
        (&row("x", "g(x)=x^(3);;@norm(f+g) ^(2)= @norm(f) ^(2)+ @norm(g) ^(2)"), &[NO]),
        (&row("x", "@lpnorm(f,1) =1"), &[YES]),
        (&row("x", "@lpnorm(f,1) =2"), &[NO]),
    ]);
}

#[test]
fn image_measures_have_exact_densities() {
    let on = |set: &str, f: &str| format!("mu = @restrict({{lambda}},{set});;f(x)={f};;f_(*) mu");
    check(&[
        (&on("[0,1]", "x^(2)"), &["密度は 1/(2√y)（0 < y < 1）", "!見積もり"]),
        // 2 つの枝は足す
        (&on("[-1,1]", "x^(2)"), &["1/√y（0 < y < 1）"]),
        (&on("[-1,2]", "x^(2)"), &["1/√y（0 < y < 1）、1/(2√y)（1 < y < 4）"]),
        (&on("[0,1]", "1-2x"), &["1/2（−1 < y < 1）"]),
        (&on("[0,1]", "e^(x)"), &["1/y（1 < y < e）"]),
        (&on("[0,1]", "abs(x-((1)/(4)))"), &["2（0 < y < 1/4）、1（1/4 < y < 3/4）"]),
        (&on("[0,1]", "floor(3x)"), &["点の重みは 0 に 1/3、1 に 1/3、2 に 1/3", "!密度は"]),
        (&on("[0,1]", "max(x,((1)/(2)))"), &["密度は 1（1/2 < y < 1）", "1/2 に 1/2"]),
        (&on("[0,1]", "5"), &["5 に 1"]),
        (&on("[0,1]", "x+x^(5)"), &["g(x)/|f′(x)|"]),
        // 折れ目が終わり無くある写像は、今までの見積もり
        ("mu = {lambda};;f(x)=sin(x);;f_(*) mu", &["見積もり"]),
        (&on("[0,1]", "x^(2)").replace("f_(*) mu", "f_(*) mu (A)= mu (f^(-1)(A))"), &[YES, "定義"]),
        (&on("[0,1]", "x^(2)").replace("f_(*) mu", "@forall(B) mu (f^(-1)(B))=(f_(*) mu)(B)"), &[YES]),
        (&on("[0,1]", "x^(2)").replace("f_(*) mu", "f_(*) mu (A)= mu (f(A))"), &[NO, "反例: A = [0, 1/4]"]),
        (&on("[0,1]", "x^(2)").replace("f_(*) mu", "f_(*) mu (A)= mu (A)"), &[NO]),
        (&on("[0,1]", "x").replace("f_(*) mu", "f_(*) mu (A)= mu (A)"), &[OPEN]),
    ]);
    near(&["mu = @restrict({lambda},[0,1])", "f(x)=x^(2)", "f_(*) mu ([0,((1)/(4))])"], 0.5);
}

/// 密度の曲線の下の面積は、見えている値の範囲の大きさ
#[test]
fn the_drawn_density_has_the_right_height() {
    let mut s = Sheet::new(&["mu = @restrict({lambda},[0,1])", "f(x)=x^(2)", "f_(*) mu"]);
    s.view = [-1.0, 2.0, -1.0, 5.0, -5.0, 5.0];
    let scene = s.scene(2);
    let points: Vec<[f64; 2]> = scene.lines.iter().flat_map(|l| l.points.chunks_exact(3)).filter(|p| p[0].is_finite()).map(|p| [p[0], p[1]]).collect();
    let mut seen = 0;
    for [x, y] in points {
        if (0.05..0.95).contains(&x) && y > 0.0 {
            assert!((y - 0.5 / x.sqrt()).abs() < 1e-3, "x = {x} の高さ {y}");
            seen += 1;
        }
    }
    assert!(seen > 100, "{seen}");
}

/// スライダーを動かしても、説明の行の数は変わらず、計算し直した式になる
#[test]
fn sliders_follow() {
    let h = inner("0", "1", "");
    let project = |a: f64| Sheet::new(&[&h, "f(x)=x^(2)+ax", "V= @span(1,x)", "{proj_V} f"]).param("a", a).kind(3);
    assert!(project(2.0).contains("3x − 1/6"), "{}", project(2.0));
    assert!(project(0.5).contains("(3/2)x − 1/6"), "{}", project(0.5));
    let notes = |a: f64| {
        let s = Sheet::new(&["mu = @restrict({lambda},[0,1])", "f(x)=max(x,a)", "f_(*) mu"]).param("a", a).scene(2);
        s.notes.len()
    };
    assert_eq!([notes(-1.0), notes(0.0), notes(0.25), notes(1.0), notes(2.0)], [2; 5]);
}
