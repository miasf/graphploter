//! 担当 ka2: 決めていない関数・場・条件の行の公式の、教科書の書き方のままの行が、正しい真偽になること（正しい式と、符号・係数・引数・端を 1 か所変えた式の対）。
//!
//! 文の答えは `data/any_function.tsv`（番号・分野・行（LaTeX）・答え）。`data/any_function.txt` は、その行を画面が計算エンジンの文に直したもの
//! （同じ順。web の `latexAnyFunction.test.ts` が、今の変換と同じかを見る）。
//!
//! 答えの「条件」は、関数や場を決める条件（微分方程式・$\int_0^1f(x)\,dx=1$・$f(-x)=f(x)$）と読める行と、途中で値を持たない積分の行。
//! 真とも偽とも言わないことを見る

use graph_core::equation::Space;
use graph_core::eval::Params;
use num_complex::Complex64;

/// 行の答えの文。`a=2` のように数を決めた行は、画面と同じくスライダーの値にして渡す
fn answer(line: &str) -> Result<String, String> {
    graph_core::mesh::set_fixed_timing(true);
    let mut rows: Vec<&str> = line.split(" ; ").collect();
    let row = rows.pop().unwrap();
    let mut params = Params::new();
    rows.retain(|r| match r.split_once('=').and_then(|(n, v)| Some((n.trim(), v.trim().parse::<f64>().ok()?))) {
        Some((n, v)) if n.chars().count() == 1 => {
            params.insert(n.into(), Complex64::new(v, 0.0));
            false
        }
        _ => true,
    });
    let mut own = [row.to_string()];
    let _defs = graph_core::generic::install(&rows.join("\n"), &mut own, &params)?;
    let view = [-30.0, 30.0, -30.0, 30.0, -30.0, 30.0];
    graph_core::views::look(&own[0], &params, &Space::standard(), view, true, "line=true").map(|l| l.kind)
}

/// 真・偽・条件（どちらとも言わない）
fn verdict(kind: &str) -> &'static str {
    let head: String = kind.chars().take(40).collect();
    if head.contains("（真）") {
        "真"
    } else if head.contains("（偽）") {
        "偽"
    } else {
        "条件"
    }
}

/// 表を分けて流す（1 つのテストが長くならないように）
fn table(part: usize) {
    const PARTS: usize = 8;
    let pick = |t: &'static str| t.lines().filter(|l| !l.is_empty() && !l.starts_with('#')).skip(part).step_by(PARTS).collect::<Vec<&str>>();
    let (want, rows) = (pick(include_str!("data/any_function.tsv")), pick(include_str!("data/any_function.txt")));
    assert_eq!(want.len(), rows.len(), "表と、直した行の数が違う");
    // 名前の表はスレッドごとなので、行ごとに新しいスレッドで読む（スタックも大きくする）
    let wrong: Vec<String> = want.iter().zip(rows).filter_map(|(w, line)| {
        let w: Vec<&str> = w.split('\t').collect();
        let got = std::thread::Builder::new().stack_size(64 << 20).spawn(move || answer(line).unwrap_or_else(|e| format!("誤り: {e}"))).unwrap().join().unwrap_or("（真）（偽）落ちた".into());
        (verdict(&got) != w[3] || got.contains("落ちた")).then(|| format!("{} 番 {}\n    答え {}、判定 {got}", w[0], w[2], w[3]))
    }).collect();
    assert!(wrong.is_empty(), "{} 個が違う:\n{}", wrong.len(), wrong.join("\n"));
}

macro_rules! parts {
    ($($name:ident $k:literal),*) => { $(#[test] fn $name() { table($k); })* };
}
parts!(any_function_rows_1 0, any_function_rows_2 1, any_function_rows_3 2, any_function_rows_4 3, any_function_rows_5 4, any_function_rows_6 5, any_function_rows_7 6, any_function_rows_8 7);

/// 言い方: 条件の行・逆関数・行列かもしれない関数・関数への条件
#[test]
fn what_the_answers_say() {
    let has = |line: &str, part: &str| {
        let got = answer(line).unwrap_or_else(|e| format!("誤り: {e}"));
        assert!(got.contains(part), "{line}: {got}");
    };
    has("f(-x)=f(x) ; @int(x,-a,a)(f(x)) =0", "反例: f(s) = s² なら、a = 1 で左 0.666667、右 0");
    has("f(-x)=-f(x) ; @int(x,-a,a)(f(x)) =0", "条件の行を満たす関数なら、どんな f でも");
    has("(f^(-1))'(x)=((1)/(f'(f^(-1)(x))))", "逆関数のある関数なら、どんな f でも");
    has("@int(x,0,1)(f(x)) =1", "f への条件です");
    has("@diff(t) (A(t)^(2))=2A(t)A'(t)", "行列の値なら、積の順を変えられない");
    has("@int(x)(f(ax+b)) =((1)/(a)) @int(u)(f(u))", "と置いた置換積分");
    has("@int(x,-1,1)((f'(x)+((1)/(x^(2))))) =f(1)-f(-1)-2", "区間の途中に、被積分関数が値を持たない点");
    has("f(-x)=-f(x)", "条件: f は奇関数。");
    has("@forall(x) g(-x)=g(x)", "条件: g は偶関数。");
    has("f(x)=f(2-x)", "直線 x = 1 について対称");
    has("f(x+2 pi)=f(x)", "周期 2π の周期関数");
    has("f(x+1)=-f(x)", "1 増やすと符号だけが変わる");
    has("f(0)=0 ; f(1)=1 ; @int(x,0,1)(f'(x)) =0", "条件の行と両立しません");
}

/// 読めない条件の行があるときは、「一般には偽」と言わない
#[test]
fn unread_conditions_block_false() {
    for line in ["@forall(x,0,1) f(1-x)=f(x) ; @int(x,0,1)(xf(x)) =((1)/(2)) @int(x,0,1)(f(x))", "f(x)<=g(x) ; @int(x,a,b)(f(x)) = @int(x,a,b)(g(x))", "f(x+y)=f(x)f(y) ; @int(x,a,b)(f(x+c)) =f(c) @int(x,a,b)(f(x))"] {
        let got = answer(line).unwrap_or_default();
        assert!(!got.contains("（偽）"), "{line}: {got}");
    }
}

/// 決めていない関数の値 $f(2)$ を、数 f と 2 の積と読んで、方程式の解を答えない
#[test]
fn values_are_not_numbers() {
    for line in ["f(2)f(3)=f(6)", "f(2)=2f(1)", "g(3)=g(1)+g(2)"] {
        let got = answer(line).unwrap_or_default();
        assert!(!got.contains("方程式"), "{line}: {got}");
        let report = graph_core::exact::evaluate(line, &Params::new());
        assert!(!matches!(report.outcome, graph_core::exact::Outcome::Found(_)), "{line}: {}", report.latex);
    }
    // 括弧の無い所のある f は、数の文字
    assert_eq!(verdict(&answer("f(a+b)=fa+fb").unwrap()), "真");
}
