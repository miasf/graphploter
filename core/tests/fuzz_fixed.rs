//! でたらめな行で壊す検査（`core/scripts/fuzz/README.md`）で見つけた、止まる・落ちる・終わらない行の最小の再現。
//! 答えの中身でなく、落ちずに答えか誤りを返すことと、同じ土台を通る正しい行の答えが変わらないことを見る。

use graph_core::equation::{Plot, Space};
use graph_core::eval::Params;
use graph_core::exact::Outcome;
use num_complex::Complex64;

/// 画面と同じ順に、定義を開いて行を読む。種類の文か、誤りの文
fn row(line: &str) -> Result<String, String> {
    graph_core::mesh::set_fixed_timing(true);
    let (sliders, mut rows): (Vec<&str>, Vec<&str>) = line.split(" ; ").partition(|r| r.starts_with('$'));
    let params: Params = sliders.iter().map(|s| s[1..].split_once('=').unwrap()).map(|(n, v)| (n.to_string(), Complex64::new(v.parse().unwrap(), 0.0))).collect();
    let mut own = [rows.pop().unwrap().to_string()];
    let _defs = graph_core::generic::install(&rows.join("\n"), &mut own, &params)?;
    let look = graph_core::views::look(&own[0], &params, &Space::standard(), [-5.0, 5.0, -5.0, 5.0, -5.0, 5.0], true, "")?;
    let count = if let Plot::Scene(s) = &look.plot { s.notes.join(" / ") } else { String::new() };
    Ok(format!("{} {count}", look.kind))
}

/// 大きなスタックの糸で流す（テストの糸は 2 MB。画面の WASM は 4 MB）
fn roomy<T: Send + 'static>(f: impl FnOnce() -> T + Send + 'static) -> T {
    std::thread::Builder::new().stack_size(4 << 20).spawn(f).unwrap().join().unwrap()
}

/// 括弧の閉じ間違い・書き落とし・途中で切れた行。前は、文字列を切り出す所や点の座標を作る所で落ちた
#[test]
fn torn_rows_are_refused_without_a_crash() {
    for line in [
        "@forall⦃x∣(x,y)∈D⦄ @norm(Jv)=@norm(v)",
        "@exists⦃e,(1 2)⦄ x^2=1/9",
        "@forall(i∈⦃1,2,3⦄) @exists)j∈⦃1,2,3⦄) i≠j",
        "@lim(x,0⦄ x^(2)",
        "@lim⟦n,∞⟧ surd(a,n)=1",
        "@lim⦃eps,0⦄ eps^(-2) f(eps x)=x^2",
        "@forall(a>0⦄ @forall(m⦄ a^(m)a=a^(m+1)",
        "@forall⦃A+B+C=pi⦄ sin(A+B)=sin C",
        "b∈",
        "A=(⦃1,2,3,4[,5,6⦄))",
        "@dim @wedgepow(2) ℝ^",
        "X=⦃k∣(k_1^(2)+k_2^(2)+k_3^(2)+k_4^(2))∧(1<=k<=13)⦄",
        "⦃x∣@exists⦃n∣(n∈ℕ)∧(n^2<20)⦄ @exists(t∈(0,1)) x=s+t⦄",
        "{omega} +1=⦃j∣(j∈ℤ)∧(0<=j<={omega})⦄ ; 2* {omega} = (3,4)",
        "(ℂ∪⦃∞⦄)^t∈ℚ",
        "@bigoplus(x∧y;D_(v)f(x,y))",
        "⦃((a)/(b))∣a∈ℕ, bmℤ, b≠0⦄=ℚ∖⦃0⦄",
        "y=@infof(⦃n∣(n∈ℤ)∧⦃(1+i)t∣0<=t<=1⦄⦄)",
        // 2 巡目: 丸括弧の相手が ⦄・⟧、命令の後ろが ⦃
        "⦃F∣(F:ℝ→ℝ)∧(F'(x)=x⦄⦄",
        "E= ⦃1/n∣n∈ℕ⦄ ; ⦃x∣(x∈ℝ⟧∧(x∈ @cl(E∖⦃x⦄))⦄",
        "( @intset((x,y),(x,y)∈∂(D⟧; {d_x})(P) + @intset((x,y),(x,y)∈∂(D); {d_y})(Q) )",
        "@dim {Sym}^⦃2⦄ (ℝ^(3))=6",
        "@dim {Sym}^(2)⦃ℝ^(3)⦄=6",
        "⦃1⦄∈{top}_⦃X⦄",
        "X=⦃1,2⦄ ; {top}_⦃X⦄=⦃∅,X⦄ ; A⊂X",
        "@forall⦃n∈ℕ⦄ (1+sqrt(2))^n+(1-sqrt(2))^n∈ℤ",
        "A=@prodsets⦃n;1⦄ [0,1]",
        "@diff(éx) @diff(y) f(1,2)",
        "⦃∁Ax∣(x∈{vec_F}_9)∧(x=0⦄⦄",
        "@cvol(abs(z-i)<2;⦄(z^(2))",
        "@forall⟦n∈ℕ⟧ N_(K/ℚ)((3+ sqrt(7))^(n)⟩∈ℤ",
        "@eig(⟦1,2,3;4,5,6;7,8,10⟧⦄",
        "⦃z∣(∅z∈ℂ)∧(abs(z)<=1⟧⦄",
        "D=⦃(x,y)∣x^(2)+y^(2)<=1⦄ ; E=⦃(x,y)∣(x-1)^(2)+y^(2)<=1⦄ ; ∂(D∪E⟧=0",
        "P=(⦃⦄,∣)",
        // 引数の数が足りない命令
        "@residue([0,∞)+(1,2))",
        "@cross(1+cos(theta))",
        "@compose(f)",
        "@padicabs(@cases(1,@sum(k,1,3) X_(k)>=8;0)) =2^(-v_3(x))",
        "@padicabs(2,x) ≠ @padicabs(2,y) ⇒ @padicabs(2,x+y) = max ( @padicabs(2,x) , @padicabs(2) )",
        "@forall(x) @rnd(df(X)+1) * @rnd(mu,nu,x) =2",
        "@rnd(nu) = @rnd(nu,mu)",
        "(@iterintin(0,1,X,1,2))=((2)/(3))",
        "f()=2x ; f_(X)(x)= @cases()",
        "R=⟦0.4,0.9;0.7,0.2⟧ ; S=⟦0.6,0.3;0.5,0.8⟧ ; Q_(ij)=@choicemax() min(R_(ik),S_(kj))",
        "(x∣@forall(n∈ℕ) @exists(k∈ℤ∩(n,∞)) x∈A_(k)⦄",
        "$q=3 ; $Q0=0 ; Q_(n+1)=Q_(n)⊕T_(n) ; T_(n)=0^(mod (n,q)) ; f(x)=f(f(x-1)) ; f(0)=1 ; f(1)=1 ; f(0)",
        "X(x,y)=(y,x) ; f(x,y)=x^(2) ; {alpha} =y dx ; {cal_L}_(X)(f {alpha} )=(Xf) {alpha} +f {cal_L}_(é) {alpha}",
    ] {
        let got = row(line);
        assert!(!got.as_ref().is_ok_and(|k| k.starts_with("成り立つ")), "{line}: {got:?}");
    }
}

/// 桁あふれ: 番号の付けられない大きさの対称群、とても細かい分割、端がいちばん小さい整数の和
#[test]
fn huge_sizes_are_counted_or_refused() {
    assert!(row("S_25").is_err_and(|e| e.contains("18")));
    assert!(row("{count} (S_25)=15511210043330985984000000").is_ok_and(|k| k.starts_with("成り立つ（真）")));
    assert!(row("S_5").is_ok_and(|k| k.contains("120")));
    // 番号の入らない項は、数えずに項の数を掛ける
    assert!(row("@forall(n∈ℕ) @sum(k,-9223372036854775808,n) c=nc").is_ok_and(|k| k.starts_with("成り立たない（偽）")));
    assert!(row("@sum(k,1,10000000000) 3=30000000000").is_ok_and(|k| k.starts_with("成り立つ（真）")));
    assert!(row("@sum(k,1,10000000000) 3=30000000001").is_ok_and(|k| k.starts_with("成り立たない（偽）")));
    assert!(row("@prod(k,1,5001) (-1)=-1").is_ok_and(|k| k.starts_with("成り立つ（真）")));
    assert!(row("$n=1e15 ; {Delta} = {partition} ([0,2],n)").is_ok_and(|k| k.contains("1000000000000000 個")));
    assert!(row("$n=1e100 ; {Delta} = {partition} ([0,2],n)").is_err_and(|e| e.contains("大きすぎます")));
    let _ = row("$m=1e100 ; ⦃(2s+mt,s+t)∣0<=s<=1,0<=t<=1⦄");
}

/// 上の行の、書き落としの無い形は今までどおり
#[test]
fn whole_rows_still_answer_right() {
    for (line, want) in [
        ("@forall(i∈⦃1,2,3⦄) @exists(j∈⦃1,2,3⦄) i≠j", "成り立つ（真）"),
        ("@forall(i∈⦃1,2,3⦄) @exists(j∈⦃1,2,3⦄) i<j", "成り立たない（偽）"),
        ("@exists(x∈ℝ) x^2=1/9", "成り立つ（真）"),
        ("@exists(x∈ℤ) x^2=1/9", "成り立たない（偽）"),
        // 2 巡目で直した所を通る行
        ("@dim {Sym}^(2)(ℝ^(3))=6", "成り立つ（真）"),
        ("@dim {Sym}^(3)(ℝ^(2))=6", "成り立たない（偽）"),
        ("@dim {Sym}^(4)(ℝ^(2))=5", "成り立つ（真）"),
        ("@residue(10;3;7)", "成り立つ（真）"),
        ("@residue(10;4;7)", "成り立たない（偽）"),
        ("@forall(n∈ℕ) (1+sqrt(3))^(n)+(1-sqrt(3))^(n)∈ℤ", "成り立つ（真）"),
        ("(1,2,3)×(4,5,6)=(-3,6,-3)", "成り立つ（真）"),
        ("@cross((1,2,3),(4,5,6))=(3,6,-3)", "成り立たない（偽）"),
        ("A=⦃1,2⦄ ; B=A∪⦃3⦄ ; 3∈B", "成り立つ（真）"),
        ("A=⦃1,2⦄ ; B=A∪⦃3⦄ ; 4∈B", "成り立たない（偽）"),
    ] {
        let got = row(line).unwrap();
        assert!(got.contains(want), "{line}: {got}");
    }
}

/// 書いたリストを積分の端・中身に置いた行。リストの 1 つずつに 1 本（前は、… で書いたリストが積分の点の数だけ写されて、5^30 通りになった）
#[test]
fn a_list_with_dots_moves_as_one_list() {
    for (line, n) in [
        ("@int(x,0,([-2,…,2]))(e^(x))", 5),
        ("@int(x,0,([-2,-1,0,1,2]))(e^(x))", 5),
        ("@int(x,0,[1,…,4])(x^(2))", 4),
        ("@int(x,0,[1,3,…,7])(x)", 4),
        ("@int(x,0,2)([1,…,3]x)", 3),
        ("y=[1,…,3]x", 3),
    ] {
        let got = row(line).unwrap();
        assert!(got.contains(&format!("× {n}")), "{line}: {got}");
    }
}

/// 自分を使う定義。前は、行が何本かあると、凸包の段が枝を何億回もたどって終わらなかった
#[test]
fn sets_that_use_themselves_are_refused_at_once() {
    for line in [
        "A=A∪A ; A=A∪A ; A=A∪A ; 1∈A",
        "A=A∪A ; A=A∪A ; A=A∪A ; A=B∪⦃1⦄ ; B=A ; 1∈A",
        "A=B∪B ; B=C∪C ; C=A∪A ; 1∈A",
    ] {
        let line = line.to_string();
        let got = roomy(move || row(&line));
        assert!(got.as_ref().is_err_and(|e| e.contains("自分")), "{got:?}");
    }
    for line in ["K=[0,1]∪K∪K∪K ; K", "d(p,q)=t ; A = A∪A ; A", "A = (A∪A)∖(A∩A) ; @cl(A)"] {
        let line = line.to_string();
        assert!(roomy(move || row(&line)).is_err());
    }
}

/// 値をとても大きくしたときの絵。前は、マスの線・曲率円の点を、画面の外まで全部並べてメモリがあふれた
#[test]
fn huge_figures_keep_only_the_lines_near_the_view() {
    let size = |line: &str| {
        graph_core::mesh::set_fixed_timing(true);
        let mut rows: Vec<&str> = line.split(" ; ").collect();
        let (name, value) = rows.remove(0)[1..].split_once('=').unwrap();
        let params: Params = [(name.to_string(), Complex64::new(value.parse().unwrap(), 0.0))].into_iter().collect();
        let mut own = [rows.pop().unwrap().to_string()];
        let _defs = graph_core::generic::install(&rows.join("\n"), &mut own, &params).unwrap();
        let look = graph_core::views::look(&own[0], &params, &Space::standard(), [-5.0, 5.0, -5.0, 5.0, -5.0, 5.0], true, "").unwrap();
        let Plot::Scene(s) = &look.plot else { panic!("{line}") };
        s.lines.iter().map(|l| l.points.len()).sum::<usize>()
    };
    // 曲率円は、どの大きさの円でも画面での速さで刻む
    for c in ["1", "1000000", "2147483648"] {
        let n = size(&format!("$c={c} ; {{gamma}} (t)=(cos t, sin t,c(((t)/(2 pi))-1)) ; {{frame}} ({{gamma}} ,3)"));
        assert!((1..200_000).contains(&n), "{c}: {n}");
    }
}

/// 分数の合同式は、文の中のどこにあっても、1 つだけの行と同じ読み。前は 1/2 ≡ 3 (mod 5) も 1/2 ≢ 3 (mod 5) も「真」だった
#[test]
fn congruences_of_fractions_mean_the_same_everywhere() {
    for (line, truth) in [
        // 2⁻¹ = 3 (mod 5)・3⁻¹ = 2 (mod 5)・3⁻¹ = 5 (mod 7)
        ("mod((((1)/(2)))-(3),5)=0", true),
        ("mod((((1)/(2)))-(3),5)≠0", false),
        ("mod((((1)/(2)))-(2),5)≠0", true),
        ("¬(mod((((1)/(2)))-(3),5)=0)", false),
        ("¬(mod((((1)/(2)))-(4),5)=0)", true),
        ("mod((((1)/(2)))-(3),5)=0∧mod((((1)/(3)))-(2),5)=0", true),
        ("mod((((1)/(2)))-(3),5)=0∧mod((((1)/(3)))-(3),5)=0", false),
        ("mod((((1)/(2)))-(3),5)=0⇔1=1", true),
        ("mod((((1)/(2)))-(3),5)=0⇒mod((2*3)-(1),5)=0", true),
        ("mod((((1)/(2)))-(3),5)=0⇒mod((2*3)-(2),5)=0", false),
        ("mod((((1)/(3)))-(5),7)=0∨1=2", true),
        ("mod((((2)/(3)))-(((3)/(4))),11)≠0", true),
        ("$m=7 ; mod((((1)/(3)))-(5),m)≠0", false),
        ("$m=5 ; mod((((1)/(3)))-(5),m)≠0", true),
        ("mod((7)-(2),5)≠0", false),
        ("mod((7)-(3),5)≠0", true),
    ] {
        let got = row(line).unwrap();
        assert!(got.starts_with(if truth { "成り立つ（真）" } else { "成り立たない（偽）" }), "{line}: {got}");
    }
    // 分母が法と互いに素でなければ、どこにあっても意味が決まらない
    for line in ["mod((((1)/(2)))-(3),4)=0", "mod((((1)/(2)))-(3),4)≠0", "mod((((1)/(2)))-(3),4)=0∨1=1"] {
        let got = row(line).unwrap();
        assert!(got.starts_with("意味が決まりません"), "{line}: {got}");
    }
}

/// 論理でつないだ文・否定した文は、部分だけの行の答えと食い違わない。前は、左の文も、それを否定した文も「真」だった
#[test]
fn joined_statements_agree_with_their_parts() {
    // (前の行, 真の文, 偽の文)
    for (rows, yes, no) in [
        ("", "[0, sqrt(8)]=[0,2 sqrt(2)]", "[0, sqrt(8)]=[0,3 sqrt(2)]"),
        ("", "@exists(k∈ℤ) -4=(1+i)^(k)", "@exists(k∈ℤ) -3=(1+i)^(k)"),
        ("", "(1 2)(2 3)=(1 2 3)", "(1 2)(2 3)=(1 3 2)"),
        ("", "(12,18)=6", "(12,18)=4"),
        ("", "mod((((1)/(3)))-(2),5)=0", "mod((((1)/(3)))-(3),5)=0"),
        ("A=⟦1,2;3,4⟧ ; ", "A_(ij)A_(ji)=29", "A_(ij)A_(ji)=30"),
        ("A=⟦1,2;3,4⟧ ; ", "A_(ij)A_(ij)=30", "A_(ij)A_(ij)=29"),
        ("P= ⦃A∣(A∈ℝ^(2×2))∧(A=A^(T), x^(T)Ax>=0 @forall(x))⦄ ; ", "⟦1,2;2,5⟧∈P", "⟦1,2;2,1⟧∈P"),
    ] {
        let judged = |text: String, truth: bool| {
            let got = row(&format!("{rows}{text}")).unwrap();
            assert!(got.starts_with(if truth { "成り立つ（真）" } else { "成り立たない（偽）" }), "{rows}{text}: {got}");
        };
        judged(yes.into(), true);
        judged(format!("¬({yes})"), false);
        judged(format!("({yes})∧(1=1)"), true);
        judged(format!("({yes})∧(1=2)"), false);
        judged(format!("({no})∨({yes})"), true);
        judged(format!("({no})∧({yes})"), false);
        judged(format!("(1=1)⇒({yes})"), true);
        judged(format!("({yes})⇔(1=1)"), true);
        judged(format!("({yes})⇔(1=2)"), false);
        // 偽の文を真とは言わない（決められないことはある）
        for text in [format!("({no})∧(1=1)"), format!("¬(¬({no}))"), format!("({no})⇔(1=1)")] {
            let got = row(&format!("{rows}{text}"));
            assert!(!got.as_ref().is_ok_and(|k| k.starts_with("成り立つ（真）")), "{rows}{text}: {got:?}");
        }
    }
    // 同じ行のほかの文から読みが決まる名前: I_2 は区間 (2,4) で、点ではない
    for (text, truth) in [("(abs(I_2)=2)∧(3∈I_2)", true), ("(abs(I_2)=3)∧(3∈I_2)", false), ("¬((abs(I_2)=2)∧(3∈I_2))", false)] {
        let got = row(&format!("I_(n)=(n,n^2) ; {text}")).unwrap();
        assert!(got.starts_with(if truth { "成り立つ（真）" } else { "成り立たない（偽）" }), "{text}: {got}");
    }
    // ⇔ の行を、左の述語の定義と読まない
    for (s, truth) in [("⟦2,4;1,2⟧", false), ("⟦2,4;1,3⟧", false)] {
        let got = row(&format!("S={s} ; {{invertible}}(S)⇔@det S=0")).unwrap();
        assert_eq!(got.contains("（真）"), truth, "{s}: {got}");
        let got = row(&format!("S={s} ; {{invertible}}(S)⇔@det S≠0")).unwrap();
        assert!(got.contains("（真）"), "{s}: {got}");
    }
    // 文字の残る文: 「いつも成り立つ」の否定も、「いつもは成り立たない」の否定も、真と言わない
    for line in ["(x+1)^(2)≠x^(2)+2x+1", "¬((x+1)^(2)=x^(2)+2x+1)", "¬((x+1)^(2)=x^(2)+1)"] {
        let got = row(line);
        assert!(!got.as_ref().is_ok_and(|k| k.contains("（真）")), "{line}: {got:?}");
    }
}

/// 極座標の関数の Δf は、括弧の中・点での値・1 つだけの行でも、計量で計算する（前は ∂²/∂r² + ∂²/∂θ² の値になり、正しい等式を「偽」と言った）
#[test]
fn polar_laplacians_use_the_metric_everywhere() {
    let plane = "ds^(2)=dr^(2)+r^(2)d theta ^(2) ; f(r, theta )=r^(3) cos theta ; ";
    for (text, truth) in [
        ("@lap f=8r cos theta", true),
        ("@lap f=5r cos theta", false),
        ("(@lap f)=8r cos theta", true),
        ("(@lap f)=5r cos theta", false),
        ("(@lap f)/(8)=r cos theta", true),
        ("((@lap f)/(8))=r cos theta", true),
        ("2(@lap f)=16r cos theta", true),
        ("2(@lap f)=10r cos theta", false),
        ("(@lap f)+3=8r cos theta+3", true),
        ("@lap f(r, theta )=8r cos theta", true),
        ("@lap f(r, theta )=5r cos theta", false),
        ("@lap f(1,0)=8", true),
        ("@lap f(1,0)=5", false),
        ("@lap f(2, pi )=-16", true),
    ] {
        let got = row(&format!("{plane}{text}")).unwrap();
        assert!(got.starts_with(if truth { "成り立つ（真）" } else { "成り立たない（偽）" }), "{text}: {got}");
    }
    // x, y の関数は、今までどおり
    for (text, truth) in [("f(x,y)=x^(3)y ; @lap f=6x y", true), ("f(x,y)=x^(3)y ; (@lap f)=6x y", true), ("f(x,y)=x^(3)y ; @lap f(1,2)=12", true), ("f(x,y)=x^(3)y ; @lap f(1,2)=8", false)] {
        let got = row(text).unwrap();
        assert!(got.starts_with(if truth { "成り立つ（真）" } else { "成り立たない（偽）" }), "{text}: {got}");
    }
}

/// 漸化式の遠い項は f64 の値。2⁵² の近くの丸めを、反例と言わない
#[test]
fn rounding_of_far_terms_is_not_a_counterexample() {
    let rule = "$u0=0 ; u_(n+1)=2u_(n)+((1)/(n+1)) ; ";
    for text in ["¬(@forall(n∈ℕ) u_(n)= @sum(j,1,n) ((2^(n-j))/(j)))", "@exists(n∈ℕ) u_(n)≠@sum(j,1,n) ((2^(n-j))/(j))"] {
        let got = row(&format!("{rule}{text}")).unwrap();
        assert!(!got.starts_with("成り立つ（真）"), "{text}: {got}");
    }
    let got = row(&format!("{rule}@exists(n∈ℕ) u_(n)≠@sum(j,1,n) ((2^(n-j))/(j+1))")).unwrap();
    assert!(got.starts_with("成り立つ（真）"), "{got}");
}

/// 等式の左右を入れ替えても、同じ厳密な解（前は、片方だけ解が出なかった）
#[test]
fn turned_equations_have_the_same_solutions() {
    let exact = |s: &str| graph_core::exact::evaluate(s, &Params::new()).latex;
    for (l, r, x) in [
        ("log(x)+log(x-3)", "1", "x=5"),
        ("log(x)+log(x-9)", "1", "x=10"),
        ("ln(x)+ln(x-1)", "ln(2)", "x=2"),
        ("sqrt(x)+sqrt(x-1)", "1", "x=1"),
        ("abs(x-1)", "3", "x=-2,\\ 4"),
        ("x^(2)-5x", "-6", "x=2,\\ 3"),
    ] {
        assert_eq!((exact(&format!("{l}={r}")).as_str(), exact(&format!("{r}={l}")).as_str()), (x, x), "{l}={r}");
    }
}

/// 最大公約数・最小公倍数は整数の値。虚数単位 i を 0 と読んで、gcd(n,i)=n をどの n でも成り立つと言わない
#[test]
fn common_divisors_of_the_imaginary_unit_have_no_value() {
    let value = |s: &str| graph_core::equation::eval_constant(s);
    assert_eq!((value("gcd(6,4)").unwrap(), value("lcm(6,4)").unwrap(), value("gcd(6,0)").unwrap()), (2.0, 12.0, 6.0));
    for s in ["gcd(6,i)", "gcd(6,2+i)", "lcm(6,i)"] {
        assert!(!value(s).is_ok_and(f64::is_finite), "{s}: {:?}", value(s));
    }
    for (line, truth) in [("@forall(n∈ℕ) gcd(n,0)=n", true), ("gcd(12,18)=6", true), ("gcd(12,18)=4", false), ("@forall(n∈ℕ) gcd(n,i)=n", false), ("gcd(6,i)=6", false)] {
        let got = row(line);
        assert_eq!(got.as_ref().is_ok_and(|k| k.contains("（真）") || k.contains("どの点も解")), truth, "{line}: {got:?}");
    }
}

/// ζ(n) の n がとても大きい行。前は、分母の k^n をそのまま作ってメモリがあふれた
#[test]
fn zeta_far_out_is_almost_one() {
    for (n, off) in [("2147483648", 0.0), ("100000", 0.0), ("60", 2f64.powi(-60)), ("20", 9.5396203387279e-7), ("4", 0.082323233711138)] {
        let v = graph_core::equation::eval_constant(&format!("zeta({n})")).unwrap();
        assert!((v - 1.0 - off).abs() < 1e-15, "{n}: {v}");
        // 厳密値は、π のべきの分数か「見つからない」。「1」とは言わない
        let r = graph_core::exact::evaluate(&format!("zeta({n})"), &Params::new());
        assert_ne!(r.latex, "1", "{n}: {:?}", r.outcome);
    }
}

/// 指数の分母がとても大きいべき（スライダーを 10^16・10^{-9} にした行）。前は 2^(10^16) を作ろうとしてメモリがあふれた
#[test]
fn roots_of_a_huge_degree_stay_as_powers() {
    let exact = |s: &str| graph_core::exact::evaluate(s, &Params::new());
    for s in ["2^(-1/10000000000000000)", "10000000000000001^(-1/10000000000000000)", "3^(-1/1000000000)", "(2/3)^(1/1000000000)"] {
        let r = exact(s);
        assert!(r.work < 100_000_000, "{s}: {}", r.work);
        let v = graph_core::equation::eval_constant(s).unwrap();
        assert!((v - 1.0).abs() < 1e-8, "{s}: {v}");
    }
    // ふつうの根は、分母を払った形のまま
    let Outcome::Found(_) = exact("2^(-1/2)").outcome else { panic!() };
    assert_eq!(exact("2^(-1/2)").latex, "\\frac{\\sqrt{2}}{2}");
}

/// ⇔ をたくさんつなぐと、「かつ」「または」に開いた形が 2 の何乗にもなる。作る前に数えて断る
#[test]
fn long_chains_of_iff_are_refused_before_memory_runs_out() {
    let chain = |n: usize| vec!["y<x"; n].join("⇔");
    let e = row(&chain(40)).unwrap_err();
    assert!(e.contains("条件が複雑すぎます"), "{e}");
    // A⇔A はいつも真、A⇔A⇔A は A
    assert!(row(&chain(2)).unwrap().contains("成り立つ（真）"));
    assert!(!row(&chain(3)).unwrap().contains("成り立つ（真）"));
}

/// 括弧と項の深さ。前は 120 個の和・200 段の括弧でスタックがあふれた。入る深さは読み、入らない深さは理由を書いて断る
#[test]
fn deep_rows_are_read_or_refused_but_never_overflow() {
    let nested = |open: &str, n: usize| format!("{}x{}", open.repeat(n), ")".repeat(n));
    let got = roomy(move || {
        let ok = [vec!["1"; 300].join("+"), format!("y={}", vec!["x"; 300].join("+")), format!("y={}", nested("sin(", 100)), nested("(", 200), vec!["x>0"; 200].join("∧"), format!("x∈{}[0,1]", "[0,1]∪".repeat(80))];
        let deep = [vec!["1"; 20000].join("+"), nested("(", 5000), format!("y={}", nested("sin(", 5000)), format!("x{}", "^2".repeat(5000)), "a".repeat(5000), format!("{}(x>0)", "¬".repeat(5000)), "⦃".repeat(5000)];
        (ok.map(|s| row(&s).err()), deep.map(|s| row(&s).err().unwrap_or_default()))
    });
    assert_eq!(got.0, [const { None }; 6]);
    assert!(got.1.iter().all(|e| e.contains("深すぎます")), "{:?}", got.1);
    let sum = roomy(|| graph_core::equation::eval_constant(&vec!["1"; 300].join("+")));
    assert_eq!(sum, Ok(300.0));
    // 並べた一覧は、長くても深くない
    let list = format!("⦃{}⦄", (0..3000).map(|k| k.to_string()).collect::<Vec<_>>().join(","));
    assert!(!roomy(move || row(&list)).is_err_and(|e| e.contains("深すぎます")));
}

/// 深すぎる行が一覧にあっても、ほかの行は計算できる
#[test]
fn a_row_too_deep_does_not_stop_the_others() {
    let deep = format!("{}1{}", "(".repeat(5000), ")".repeat(5000));
    assert!(roomy(move || row(&format!("$a=2 ; {deep} ; y=a x"))).is_ok());
}

/// 積分の端に書いたリスト。開いた点ごとに別のリストと数えて、組み合わせが 2^100 個になり終わらなかった
#[test]
fn a_list_at_the_end_of_an_integral_is_one_list() {
    for (line, count) in [("@int(x,0,[1,2])(x)", 2), ("@int(x,0,[1,2,3])(x^2+x)", 3), ("@int(x,0,[1,2])(sqrt(17))", 2)] {
        let got = row(line);
        eprintln!("{line}: {got:?} {count}");
        assert!(got.is_ok(), "{line}: {got:?}");
    }
    // 書いた 2 つのリストは、今までどおり組み合わせの全部
    assert!(row("y=[1,2]x+[1,2]").unwrap().contains("× 4"));
}

/// 階数のとても大きい導関数。前は、式がメモリを使い切るまで微分し続けた
#[test]
fn derivatives_of_a_huge_order_stop_with_a_reason() {
    let f = "f(x)=((2)/(1+x^(2)))+((x)/(4))";
    let e = row(&format!("{f} ; y=f{}(x)", "'".repeat(200))).unwrap_err();
    assert!(e.contains("大きくなりすぎます"), "{e}");
    assert!(row(&format!("{f} ; y=f''(x)")).is_ok());
}

/// 決めていない集合の名前は、何が足りないかを今までどおり言う（集合だけが書いてあるという文に隠れない）
#[test]
fn an_undefined_set_is_still_named() {
    let e = row("@prob(@cases(1,A⊕B=1;0))").unwrap_err();
    assert!(e.contains("集合 A は定義されていません"), "{e}");
}

/// 分割の点 x_k を決める行が無い・その行自身を読むとき。前は、分割と点の文字が互いを読み合ってスタックがあふれた
#[test]
fn nodes_of_a_partition_do_not_chase_their_own_letter() {
    let delta = "$n=4 ; {Delta} = @nodes(x_(k),k,0,n)";
    for line in ["x_(k)=k/n", "y=x_(1)", "x_(2)"] {
        let _ = row(&format!("{delta} ; {line}"));
    }
    // 決める行があれば、点の値
    assert!(row(&format!("$n=4 ; x_(k)=k/n ; {{Delta}} = @nodes(x_(k),k,0,n) ; y=x_(1)")).is_ok());
}

/// めぐり合う定義と、並べるだけでメモリがあふれる大きさ
#[test]
fn circular_and_enormous_rows_are_refused() {
    for line in ["A = A∪A ; A = A∪A", "d(p,q)=t ; A = A∪A ; A", "f(x)=g(x)+1 ; g(x)=f(x) ; y=f(x)", "A=B∪⦃1⦄ ; B=A ; 1∈A"] {
        assert!(row(line).is_err(), "{line}");
    }
    assert!(row("$p=1000000000 ; @tiling (p,3)").unwrap_err().contains("頂点が多すぎて"));
    assert!(row("@tiling (7,3)").is_ok());
    let _ = row("Z∈ℂ^(1000000007)");
    let _ = row("$d=1000000000 ; U= @sum(j,2,d) (e_1⊗e_(j)⊗e_(j)) ; U");
}

/// スライダーを動かして戻すと、3D の面の縁の線も前と同じ並びになる
#[test]
fn the_edges_of_a_surface_come_in_the_same_order() {
    graph_core::mesh::set_fixed_timing(true);
    let draw = || {
        let view = [-5.0, 5.0, -5.0, 5.0, -5.0, 5.0];
        let mut m = graph_core::plot("y=x", &view, 60, 40, "", &[], "", &[], "", 3, &[0, 1, 2], &[0.0; 3], &[f64::NAN; 6], "", &[], 16, &[0.0; 10], &[0.0; 5], 0.0, 0, false, false, 1, false, 0).ok().unwrap();
        m.take_outline().iter().map(|v| v.to_bits()).collect::<Vec<_>>()
    };
    let first = draw();
    assert!(!first.is_empty());
    assert!((0..4).all(|_| draw() == first));
}

/// 何万個もの「かつ」（∀n ∈ ℕ を整数ごとに開いた条件）の、同じ原子・矛盾する原子の見つけ方が、短いときと同じ
#[test]
fn long_conjunctions_drop_the_same_atoms_as_short_ones() {
    use graph_core::logic::clauses;
    let list = (0..200).map(|k| format!("x≠{k}")).collect::<Vec<_>>().join("∧");
    let read = |text: &str| {
        let f = graph_core::parser::parse_formula(text, &[]).unwrap();
        clauses(&f, &["x".to_string()], &|_| None).unwrap()
    };
    // 同じ原子は 1 つに
    let twice = read(&format!("{list}∧{list}"));
    assert_eq!((twice.len(), twice[0].len()), (1, 200));
    assert_eq!(read(&format!("{list}∧x=-7"))[0].len(), 201);
    // 矛盾すれば、空集合の式として初めのかたまりをそのまま残す（刈り込まれない長さ）
    assert_eq!(read(&format!("{list}∧{list}∧x=7"))[0].len(), 401);
}

/// 乱数の道の値は、前にどの時刻を計算したかによらない（前は、覚えた値だけ 32 ビットに丸めていて、スライダーを戻すと 10⁻⁸ ずれた）
#[test]
fn a_brownian_path_does_not_depend_on_what_was_asked_before() {
    graph_core::mesh::set_fixed_timing(true);
    let value = |a: f64| {
        let params: Params = [("a".to_string(), Complex64::new(a, 0.0))].into();
        let mut own = ["I".to_string()];
        let _defs = graph_core::generic::install("W_(t)∼ {Brown}\nI= @ito(t,W,0,a)(t)", &mut own, &params).unwrap();
        graph_core::equation::eval_constant_with(&own[0], &params).unwrap().0
    };
    let first = value(1.0);
    assert_ne!(first, value(1.01));
    assert_eq!(first.to_bits(), value(1.0).to_bits());
}

/// 括弧を何重にもくくった微分（前は、段の数だけ時間が 2 倍になった）と、何千倍にも引き伸ばす写像の群の図（前は、分け続けてメモリがあふれた）
#[test]
fn nested_operators_and_stretching_maps_finish() {
    let deep = format!("{}@diff(r) x{}", "(".repeat(200), ")".repeat(200));
    let _ = roomy(move || row(&deep));
    // ⚙ の長さを決めない群の図は、画面と同じ持ち時間の中で（続きの頼みで進む）
    let _ = roomy(|| graph_core::timing::with_test_clock(1.0, || {
        let _slice = graph_core::timing::begin_slice();
        let params: Params = [("c".to_string(), Complex64::new(10.0, 0.0))].into();
        let mut own = ["{act} (S,h)".to_string()];
        let _defs = graph_core::generic::install("S= ⦃(x,y)∣(x-0.5)^(2)+y^(2)<=0.015⦄\nh(x,y)=(y,-x+2cy+y^(2))", &mut own, &params);
        graph_core::views::look(&own[0], &params, &Space::standard(), [-5.0, 5.0, -5.0, 5.0, -5.0, 5.0], true, "").is_ok()
    }));
}

/// 2027-01-01 の種 901〜903（33,000 行）で落ちた行: 成分の数の違う集合の和・自分の中へ戻る呼び出し・波括弧の中の ∈ の位置
#[test]
fn mixed_sets_and_unreadable_calls_are_refused_without_a_crash() {
    for line in [
        "⦃x∣x∈ℝ,x(2)<2⦄∪0=y",
        "⦃x∣x∈ℝ,x^(2)<2⦄∪0<=y<=4",
        "J(p)=@int(t,0)(p(t,t))",
        "J(p)= @int(t,0,x)(p(t,t))",
        "⦃∈()∣ℂ⦄",
        "⦃(∈1)/(z)∣z∈ℂ∖⦃0⦄⦄",
    ] {
        let _ = roomy(move || row(line));
    }
}

/// 何億個も並べる文は、並べる前に断る（前はメモリがあふれた）。成分の足りない組は、何番目が無いかを書く
#[test]
fn endless_listings_are_refused_before_they_are_written_out() {
    let chain = row("$n=2147483648 ; x=(1,2,3) ; x_1<x_2<…<x_(n)");
    assert!(chain.as_ref().is_err_and(|e| e.contains("3 個")), "{chain:?}");
    let system = row("$n=1000000000 ; x_(i)'=x_(i+1)-x_(i-1), i=[1,…],n, 0<=t<=10");
    assert!(system.as_ref().is_err_and(|e| e.contains("多すぎ")), "{system:?}");
}

/// 倍精度に収まらない係数の、行列の指数関数の確かめ（前は 2³¹ 回の 2 乗で終わらなかった）
#[test]
fn an_overflowing_matrix_is_not_squared_forever() {
    let _ = roomy(|| row("$k=1e+308 ; $c=0.2 ; {vec_r} ''=-k {vec_r} -c {vec_r} ' ; {vec_r} (0)=(2,0) ; {vec_r} '(0)=(0,3) ; E(t)=((1)/(2)) abs( {vec_r} '(t))^(2)+((k)/(2)) abs( {vec_r} (t))^(2) ; E'(t)=-c abs( {vec_r} '(t))^(2)"));
}

/// {0,1}ⁿ の条件つきの個数は、2ⁿ 個の点を並べない
#[test]
fn counting_points_of_a_cube_does_not_list_them() {
    assert!(row("{count} (⦃v∣(v∈⦃0,1⦄^(30))∧(@sum(j,1,30) v_(j)=3)⦄) =4060").is_ok_and(|k| k.contains("（真）")));
    assert!(row("{count} (⦃v∣(v∈⦃0,1⦄^(30))∧(@sum(j,1,30) v_(j)=3)⦄) =4061").is_ok_and(|k| k.contains("（偽）")));
    let _ = row("$n=100 ; {count} (⦃v∣(v∈⦃0,1⦄^(n))∧(@choicemin(j) v_(j)=0)⦄) =15");
}

/// 分母が … だけの商は、鎖に分けられない（前は、同じ節を書き直し続けてスタックがあふれた）
#[test]
fn an_ellipsis_alone_under_a_fraction_is_refused() {
    for line in ["1/…=2", "4π/3*32/5/…=(4π/15)*32"] {
        let got = roomy(move || row(line));
        assert!(got.as_ref().is_err_and(|e| e.contains("…")), "{line}: {got:?}");
    }
}
