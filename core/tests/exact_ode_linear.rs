//! 2 階以上の線形・連立の常微分方程式とラプラス変換（文書 8 の OD1。`core/src/exact/ode_linear.rs`・`laplace.rs`）

use graph_core::exact::{self, Outcome, Report};

fn run(src: &str) -> Report {
    run_with(src, &[])
}

fn run_with(src: &str, params: &[(&str, f64)]) -> Report {
    let mut p = graph_core::eval::Params::new();
    for (n, v) in params {
        p.insert(n.to_string(), num_complex::Complex64::new(*v, 0.0));
    }
    let _d = graph_core::expand::install(graph_core::expand::Defs::parse("", &p));
    exact::evaluate(src, &p)
}

#[test]
#[ignore = "調べるときだけ"]
fn show() {
    let extra = std::env::var("OD1_SHOW").unwrap_or_default();
    let list: Vec<String> = if extra.is_empty() {
        [
            "y''+2y'+y=0",
            "y''+4y=sin(x)",
            "y''+y=sin(x)",
            "x^2y''-2y=0",
            "y''+y=0",
            "y''-y=0",
            "y''-2y=0",
            "y''+y=0, y(0)=1, y'(0)=0",
            "y''+3y'+2y=e^x",
            "y''-y=x^2",
            "y'''-y=0",
            "y''''+y=0",
            "y''+y=1/cos(x)",
            "x^2y''+x y'+y=0",
            "x^2y''-3x y'+4y=0",
            "y''+y=0, y(0)=0, y(pi/2)=1",
            "x'=-y, y'=x",
            "x'=y, y'=x",
            "x'=x+y, y'=y",
            "x'=-y, y'=x, x(0)=1, y(0)=0",
            "x''=-x",
            "y''+y=0, y(0)={1,2}, y'(0)=0",
        ]
        .iter()
        .map(|s| s.to_string())
        .collect()
    } else {
        extra.split(';').map(|s| s.trim().to_string()).collect()
    };
    for s in &list {
        let t0 = std::time::Instant::now();
        let r = run(s);
        let ms = t0.elapsed().as_secs_f64() * 1e3;
        match &r.outcome {
            Outcome::Found(t) => println!(
                "{s}  →  {}   [{}] add={} eng={} parts={} plot={:?} ({ms:.0} ms)",
                r.latex,
                r.rules.join(" / "),
                r.add_row,
                r.engine,
                match t {
                    graph_core::exact::term::Term::Tuple(v) => v.iter().map(graph_core::exact::latex::to_engine).collect::<Vec<_>>().join(" | "),
                    _ => String::new(),
                },
                r.ode_plot,
            ),
            o => println!("{s}  →  {o:?} [{}] ({ms:.0} ms)", r.rules.join(" / ")),
        }
    }
}

fn latex(src: &str) -> String {
    let r = run(src);
    match r.outcome {
        Outcome::Found(_) => r.latex,
        other => panic!("{src}: 見つからない（{other:?}）"),
    }
}

/// 計画（文書 8 の OD1）の完了の条件の例
#[test]
fn plan_examples() {
    assert_eq!(latex("y''+2y'+y=0"), r"y=\left(C_1+C_2x\right)e^{-x}");
    assert_eq!(latex("y''+4y=sin(x)"), r"y=C_1\cos 2x+C_2\sin 2x+\frac{\sin x}{3}");
    assert_eq!(latex("y''+y=sin(x)"), r"y=C_1\cos x+C_2\sin x-\frac{x\cos x}{2}");
    assert_eq!(latex("x^2y''-2y=0"), r"y=C_1x^{2}+\frac{C_2}{x}");
    assert_eq!(latex("@laplace(t)(t^2e^(-3t))"), r"\frac{2}{\left(s+3\right)^{3}}");
    assert_eq!(latex("@ilaplace(s)((s+1)/(s^2+4s+13))"), r"e^{-2t}\left(\cos 3t-\frac{\sin 3t}{3}\right)");
}

/// 表（`exact_cases/ode.tsv`）の 2 階以上・連立の行で 85% 以上（完了の条件）。ラプラス変換の表（`laplace.tsv`）は全部
#[test]
fn table_rows() {
    let dir = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/exact_cases/");
    let text = std::fs::read_to_string(format!("{dir}ode.tsv")).unwrap() + &std::fs::read_to_string(format!("{dir}laplace.tsv")).unwrap();
    let (mut same, mut all, mut lap_same, mut lap_all) = (0, 0, 0, 0);
    let mut wrong = Vec::new();
    for line in text.lines().filter(|l| !l.starts_with('#') && !l.trim().is_empty()) {
        let cols: Vec<&str> = line.split('\t').collect();
        let laplace = cols[3] == "ラプラス変換";
        let higher = cols[0].contains("''") || cols[0].matches("'=").count() >= 2;
        if !laplace && !higher {
            continue;
        }
        let r = run(cols[0]);
        let ok = matches!(r.outcome, Outcome::Found(_)) && r.latex == cols[1];
        if !ok {
            wrong.push(format!("{}\n  答え: {}\n  期待: {}", cols[0], r.latex, cols[1]));
        }
        if laplace {
            lap_all += 1;
            lap_same += usize::from(ok);
        } else {
            all += 1;
            same += usize::from(ok);
        }
    }
    println!("2 階以上・連立 {same} / {all}、ラプラス変換 {lap_same} / {lap_all}\n{}", wrong.join("\n"));
    assert!(all >= 60 && same * 100 >= all * 85, "2 階以上・連立 {same} / {all}\n{}", wrong.join("\n"));
    assert!(lap_all >= 20 && lap_same == lap_all, "ラプラス変換 {lap_same} / {lap_all}\n{}", wrong.join("\n"));
}

/// 方程式の行として出し、「行に追加」は y・x の 1 本だけ
#[test]
fn rows_and_add() {
    let r = run("y''+y=0");
    assert!(r.equation && r.add_row, "{r:?}");
    assert_eq!(r.engine, "((C_1*cos(x))+(C_2*sin(x)))");
    let r = run("x'=-y, y'=x");
    assert!(r.equation && !r.add_row);
    assert!(matches!(r.outcome, Outcome::Found(graph_core::exact::term::Term::Tuple(_))), "{:?}", r.outcome);
    // 1 階は今までどおり OD0
    assert!(run("y'=y").rules.iter().any(|s| s.contains("変数分離")), "{:?}", run("y'=y").rules);
}

/// 初期値・境界値・リスト
#[test]
fn conditions() {
    assert_eq!(latex("y''+y=0, y(0)=1, y'(0)=0"), r"y=\cos x\quad\left(\text{一般解 }y=C_1\cos x+C_2\sin x\right)");
    assert_eq!(latex("y''+y=0, y(0)=0, y(pi/2)=1"), r"y=\sin x\quad\left(\text{一般解 }y=C_1\cos x+C_2\sin x\right)");
    let r = run("y''+y=0, y(0)=1, y'(0)=0");
    assert_eq!(r.ode_plot, "y\tx\t0.0\t1.0,0.0\tcos(x)\ty=\\cos x\n");
    assert!(r.rules.iter().any(|s| s.contains("数値解と 5 点")), "{:?}", r.rules);
    // 条件が足りない・決まらない境界値問題は一般解だけ
    let r = run("y''+y=0, y(0)=0, y(pi)=0");
    assert_eq!(r.latex, r"y=C_1\cos x+C_2\sin x");
    assert!(r.ode_plot.is_empty());
    let r = run("y''+y=0, y(0)=1");
    assert_eq!(r.latex, r"y=C_1\cos x+C_2\sin x");
    // 初期値のリスト: 一般解と、値ごとの描き替えの一覧
    let r = run("y''+y=0, y(0)=[1,2], y'(0)=0");
    assert_eq!(r.latex, r"y=C_1\cos x+C_2\sin x");
    assert_eq!(r.ode_plot.lines().count(), 2, "{}", r.ode_plot);
    // 連立の初期値
    let r = run("x'=-y, y'=x, x(0)=1, y(0)=0");
    assert!(r.latex.starts_with(r"x=\cos t,\ y=\sin t\quad"), "{}", r.latex);
    assert_eq!(r.ode_plot, "x,y\tt\t0.0\t1.0,0.0\tcos(t)\tx=\\cos t,\\ y=\\sin t\tsin(t)\n");
}

/// 連立
#[test]
fn systems() {
    assert_eq!(latex("x'=-y, y'=x"), r"x=C_1\cos t+C_2\sin t,\ y=-C_2\cos t+C_1\sin t");
    assert_eq!(latex("x'=x+y, y'=y"), r"x=\left(C_1+C_2t\right)e^{t},\ y=C_2e^{t}");
}

/// OD1 の続き: 三角関数の中身のずらし・n 階の定数変化法・同次解に入る項を落とす簡約・連立の共鳴
#[test]
fn od1_followup() {
    // sin(x − 2) のずらしは解の三角関数の中身に戻す（前は sin 2・cos 2 を含む 6 項）
    assert_eq!(latex("y''+y=x sin(x-2)"), r"y=C_1\cos x+C_2\sin x+\frac{-x^{2}\cos\left(x-2\right)+x\sin\left(x-2\right)}{4}");
    assert_eq!(latex("y''+4y=cos(2x+1)"), r"y=C_1\cos 2x+C_2\sin 2x+\frac{x\sin\left(2x+1\right)}{4}");
    // 定数変化法の積和を指数多項式にまとめて、同次解の cos 3x を落とす
    assert_eq!(latex("y''+9y=1/cos(x)"), r"y=C_1\cos 3x+C_2\sin 3x+\frac{-x\sin 3x-\cos 3x\ln\left|\cos x\right|+\cos x}{3}");
    // 4 階の定数変化法（ロンスキアンの余因子）。x³ の項は同次解に入る
    assert_eq!(latex("y''''=1/x"), r"y=C_1+C_2x+C_3x^{2}+C_4x^{3}+\frac{x^{3}\ln\left|x\right|}{6}");
    let r = run("y'''+y'=1/cos(x)");
    assert!(matches!(r.outcome, Outcome::Found(_)) && r.rules.iter().any(|s| s.contains("定数変化法")), "{r:?}");
    // 連立の共鳴: (λI − A) が正則でない λ も、多項式の係数の連立 1 次方程式で
    assert_eq!(latex("x'=y, y'=-x+cos(t)"), r"x=C_1\cos t+C_2\sin t+\frac{t\sin t}{2},\ y=C_2\cos t-C_1\sin t+\frac{t\cos t+\sin t}{2}");
    assert_eq!(latex("x'=x, y'=x+y+e^t"), r"x=C_2e^{t},\ y=\left(C_1+C_2t\right)e^{t}+te^{t}");
    // 共鳴の連立の初期値問題も、数値解と照らし合わせて特殊解を出す
    let r = run("x'=y, y'=-x+cos(t), x(0)=0, y(0)=0");
    assert!(r.latex.starts_with(r"x=\frac{t\sin t}{2},\ y=\frac{t\cos t+\sin t}{2}\quad"), "{}", r.latex);
    assert!(!r.ode_plot.is_empty());
}

/// スライダーの文字は値を入れて解く
#[test]
fn parameters() {
    let r = run_with("y''+a y=0", &[("a", 4.0)]);
    assert_eq!(r.latex, r"y=C_1\cos 2x+C_2\sin 2x");
}

/// 2 階以上でも、線形でない・係数が変数の行は出さない（今までの数値解だけ）
#[test]
fn not_handled() {
    for src in ["y''=y^2", "y''+x y=0", "y''+sin(y)=0"] {
        let r = run(src);
        assert!(!matches!(r.outcome, Outcome::Found(_)), "{src}: {:?}", r.outcome);
    }
    // 根を根号で書けない特性方程式
    let r = run("y''''+y'+1y=0");
    assert!(!matches!(r.outcome, Outcome::Found(_)), "{:?}", r.outcome);
}

/// 数の関数の因子は後ろに（\sin 2x^{2} と読めないように）。オイラー型の右辺の ln x は ln|x| で解く
#[test]
fn display_and_logs() {
    assert_eq!(latex("y''=sin(2)"), r"y=C_1+C_2x+\frac{x^{2}\sin 2}{2}");
    assert_eq!(latex("x^2y''-2x y'+2y=ln(x)"), r"y=C_1x+C_2x^{2}+\frac{\ln\left|x\right|}{2}+\frac{3}{4}");
    // 右辺が sinh・cosh なら特殊解も sinh・cosh で
    assert_eq!(latex("y''-49y=sinh(3x)"), r"y=C_1e^{7x}+C_2e^{-7x}-\frac{\sinh 3x}{40}");
}

/// ラプラス変換・逆変換
#[test]
fn laplace() {
    assert_eq!(latex("@laplace(t)(sin(2t))"), r"\frac{2}{s^{2}+4}");
    assert_eq!(latex("@laplace(t)(e^(-2t)cos(3t))"), r"\frac{s+2}{\left(s+2\right)^{2}+9}");
    assert_eq!(latex("@ilaplace(s)(1/(s^2-4))"), r"\frac{\sinh 2t}{2}");
    // 単項式は指数関数の前に（e^{-3t}t^{2} でなく）
    assert_eq!(latex("@ilaplace(s)(2/(s+3)^3)"), r"t^{2}e^{-3t}");
    // σ の大きい変換も、溢れずに確かめる
    assert_eq!(latex("@laplace(t)(e^(40t))"), r"\frac{1}{s-40}");
    let r = run("@laplace(t)(t^2e^(-3t))");
    assert!(!r.equation);
    // 「行に追加」は曲線の形 y = F(x)（式だけの行は z の値の塗り分けになる）
    assert_eq!(r.engine, "y=(2*((x+3))^((-3)))");
    assert_eq!(r.input_latex, r"y=\frac{2}{\left(x+3\right)^{3}}");
    assert!(r.rules.iter().any(|s| s.contains("数値積分")), "{:?}", r.rules);
    // y = 𝓛[…] の行も同じ答え
    assert_eq!(latex("y=@laplace(t)(t^2e^(-3t))"), r"\frac{2}{\left(s+3\right)^{3}}");
    assert_eq!(latex("y=@ilaplace(s)(1/(s^2+4))"), r"\frac{\sin 2t}{2}");
    // 有理関数でない・分子の次数が大きい逆変換は出さない
    for src in ["@ilaplace(s)(e^(s)/s)", "@ilaplace(s)(s^2/(s+1))", "@laplace(t)(1/(1+t))", "@ilaplace(s)(e^(-s^2)/s)"] {
        let r = run(src);
        assert!(!matches!(r.outcome, Outcome::Found(_)), "{src}: {:?}", r.outcome);
    }
}

/// 今の道（グラフ）: 変換の答えを x の関数として描く（変換は x > σ だけ）
#[test]
fn laplace_numeric_path() {
    let p = graph_core::eval::Params::new();
    let at = |src: &str, x: f64| {
        let prog = graph_core::equation::compile_1var(src, "x", &p).unwrap_or_else(|e| panic!("{src}: {e}"));
        let mut out = [num_complex::Complex64::new(0.0, 0.0)];
        prog.eval_batch(&[&[x][..]], &mut out);
        out[0].re
    };
    let v = at("@laplace(t)(t^2e^(-3t))", 1.0);
    assert!((v - 2.0 / 64.0).abs() < 1e-12, "{v}");
    assert!(at("@laplace(t)(t^2e^(-3t))", -4.0).is_nan(), "収束しない所は描かない");
    let v = at("@ilaplace(s)((s+1)/(s^2+4s+13))", 1.0);
    let want = (-2.0f64).exp() * (3.0f64.cos() - 3.0f64.sin() / 3.0);
    assert!((v - want).abs() < 1e-12, "{v} {want}");
    // 厳密な形の無い変換は数値積分: ∫_0^∞ e^{−xt}/(1+t) dt（x = 1 で e·E₁(1) = 0.596347…）
    let v = at("@laplace(t)(1/(1+t))", 1.0);
    assert!((v - 0.596_347_362_323_194_1).abs() < 1e-6, "{v}");
    // 逆変換は有理関数だけ
    assert!(graph_core::equation::compile_1var("@ilaplace(s)(e^(s)/s)", "x", &p).is_err());
}

/// ヘヴィサイド関数・デルタ関数（OD1 の続き）: 第 2 移動定理、e^{−as} を含む逆変換、分子の次数が分母と同じ逆変換（デルタ関数の項）
#[test]
fn laplace_step() {
    assert_eq!(latex("@laplace(t)(heaviside(t-2)sin(t-2))"), r"\frac{e^{-2s}}{s^{2}+1}");
    assert_eq!(latex("@laplace(t)(heaviside(t-1)(t-1)^2)"), r"\frac{2e^{-s}}{s^{3}}");
    assert_eq!(latex("@laplace(t)(dirac(t-3))"), r"e^{-3s}");
    assert_eq!(latex("@laplace(t)(dirac(t))"), "1");
    assert_eq!(latex("@ilaplace(s)(e^(-s)/(s^2+1))"), r"\operatorname{H}\left(t-1\right)\sin\left(t-1\right)");
    assert_eq!(latex("@ilaplace(s)(e^(-2s)/s)"), r"\operatorname{H}\left(t-2\right)");
    assert_eq!(latex("@ilaplace(s)(s/(s+1))"), r"\delta\left(t\right)-e^{-t}");
    assert_eq!(latex("@ilaplace(s)(1)"), r"\delta\left(t\right)");
    // 「行に追加」は今の道の名前・LaTeX の入力（latex.ts が \operatorname{H}・\delta( を読む）
    let r = run("@ilaplace(s)(e^(-2s)/s)");
    assert_eq!(r.engine, "y=heaviside((x+(-2)))");
    assert_eq!(r.input_latex, r"y=\operatorname{H}\left(x-2\right)");
    assert!(r.rules.iter().any(|s| s.contains("記号で同じ")), "{:?}", r.rules);
    // 定積分・不定積分
    assert_eq!(latex("@int(x,0,3) heaviside(x-1)x"), "4");
    assert_eq!(latex("@int(x,0,3) dirac(x-1)x^2"), "1");
    assert_eq!(latex("@int(x) heaviside(x-2)x"), r"\frac{\operatorname{H}\left(x-2\right)\left(x^{2}-4\right)}{2}+C");
    assert_eq!(latex("@int(x) dirac(x-1)"), r"\operatorname{H}\left(x-1\right)+C");
    assert_eq!(latex("heaviside(0)"), r"\frac{1}{2}");
    // δ′ が要る・e^{as}（a > 0）は出さない
    for src in ["@ilaplace(s)(s^2/(s+1))", "@ilaplace(s)(e^(2s)/s)", "@int(x,0,1) dirac(x)"] {
        let r = run(src);
        assert!(!matches!(r.outcome, Outcome::Found(_)), "{src}: {:?}", r.outcome);
    }
}

/// 今の道: H(0) = 1/2、δ は 0 でない所で 0・0 で値なし、δ を含む定積分は定義どおり、逆変換の H は描ける
#[test]
fn step_numeric_path() {
    let p = graph_core::eval::Params::new();
    let at = |src: &str, x: f64| {
        let prog = graph_core::equation::compile_1var(src, "x", &p).unwrap_or_else(|e| panic!("{src}: {e}"));
        let mut out = [num_complex::Complex64::new(0.0, 0.0)];
        prog.eval_batch(&[&[x][..]], &mut out);
        out[0].re
    };
    assert_eq!(at("heaviside(x-1)", 0.5), 0.0);
    assert_eq!(at("heaviside(x-1)", 1.0), 0.5);
    assert_eq!(at("heaviside(x-1)", 2.0), 1.0);
    assert_eq!(at("dirac(x-1)", 3.0), 0.0);
    assert!(at("dirac(x-1)", 1.0).is_nan());
    assert!((at("@int(t,0,3) dirac(t-1)t^2", 0.0) - 1.0).abs() < 1e-12);
    assert!((at("@int(t,-1,x) (dirac(t)+t)", 2.0) - 2.5).abs() < 1e-9);
    assert_eq!(at("@int(t,-1,x) dirac(t)", -0.5), 0.0);
    assert_eq!(at("@int(t,-1,x) dirac(t)", 0.0), 0.5);
    assert!((at("@int(t,0,2) dirac(2t-1)cos(t)", 0.0) - 0.5f64.cos() / 2.0).abs() < 1e-12);
    assert!(graph_core::equation::compile_1var("@int(t,0,1) dirac(t)", "x", &p).is_err(), "端の上のデルタ関数");
    assert_eq!(at("@ilaplace(s)(e^(-s)/s)", 0.5), 0.0);
    assert_eq!(at("@ilaplace(s)(e^(-s)/s)", 2.0), 1.0);
    let v = at("@laplace(t)(heaviside(t-2))", 1.0);
    assert!((v - (-2.0f64).exp()).abs() < 1e-12, "{v}");
}

/// オイラー型で、条件の点（x = 0）で基底 1/x が定義されなくても、一般解は出す（初期値問題の x₀ = 0 と同じ扱い）
#[test]
#[ignore = "#313: オイラー型の境界条件の点で基底が定義されないと、一般解まで消える"]
fn euler_bvp_at_singular_point_keeps_general_solution() {
    let r = run("x^2y''-2y=0,y(0)=0,y(1)=1");
    assert!(matches!(r.outcome, Outcome::Found(_)), "{:?}", r.outcome);
    assert!(r.latex.contains("C_1x^{2}"), "{}", r.latex);
}

/// 係数の小さい式のラプラス変換（|F(s)| < 10^{−6}）も照らし合わせる
#[test]
#[ignore = "#314: ラプラス変換の照らし合わせが絶対値 10^-6 で点を捨て、小さい係数の変換が見つからない"]
fn laplace_of_small_coefficients() {
    assert!(latex("@laplace(t)(10^(-7))").contains("s"));
    assert!(latex("@laplace(t)(10^(-7) sin(t))").contains("s"));
}
