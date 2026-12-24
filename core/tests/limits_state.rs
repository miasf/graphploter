//! 積分・級数・極限の値の状態（文書 41 の CG3。`core/src/limits_state.rs`）。答えは手で計算したもの。
//! 真の例と偽の例を同じ数だけ置く。左右のどちらかをもう片方に書き直して「真」と言わないことも見る

use graph_core::equation::Space;
use graph_core::eval::Params;
use graph_core::exact::{self, Outcome};

/// 行の説明（種類の文と注）。頭の `[s=2]` はスライダー
fn kind(row: &str) -> String {
    let (src, params) = read(row);
    graph_core::mesh::set_fixed_timing(true);
    let rows: Vec<&str> = src.split(";;").collect();
    let mut own = [rows[rows.len() - 1].trim().to_string()];
    let _d = graph_core::generic::install(&rows.join("\n"), &mut own, &params).unwrap_or_else(|e| panic!("{row}: {e}"));
    graph_core::views::look(&own[0], &params, &Space::standard(), [-10.0, 10.0, -10.0, 10.0, -10.0, 10.0], true, "").map_or_else(|e| format!("誤り: {e}"), |l| l.kind)
}

fn read(row: &str) -> (&str, Params) {
    let mut params = Params::new();
    let Some((head, tail)) = row.strip_prefix('[').and_then(|l| l.split_once(']')) else { return (row, params) };
    for p in head.split(',') {
        let (n, v) = p.split_once('=').expect("[s=2] の形で");
        params.insert(n.into(), num_complex::Complex64::new(v.parse().expect("数"), 0.0));
    }
    (tail, params)
}

fn says(row: &str, words: &[&str]) {
    let k = kind(row);
    for w in words {
        assert!(k.contains(w), "{row}\n  「{k}」\n  （「{w}」と言うはず）");
    }
}

fn yes(row: &str) {
    says(row, &["成り立つ（真）"]);
}

fn no(row: &str) {
    says(row, &["成り立たない（偽）"]);
}

fn answer(src: &str) -> (Outcome, String) {
    let (src, params) = read(src);
    let _d = graph_core::expand::install(graph_core::expand::Defs::parse("", &params));
    let r = exact::evaluate(src, &params);
    (r.outcome, r.latex)
}

/// 厳密値の欄が「存在しない」と言う理由
fn missing(src: &str, word: &str) {
    match answer(src).0 {
        Outcome::NotExist(w) => assert!(w.contains(word), "{src}: 「{w}」（「{word}」と言うはず）"),
        o => panic!("{src}: {o:?}（存在しないと言うはず）"),
    }
}

/// 開発用: 行の答えを並べる（`LM_PROBE=文のファイル cargo test … probe -- --ignored --nocapture`）
#[test]
#[ignore = "開発用の一覧"]
fn probe() {
    let Ok(path) = std::env::var("LM_PROBE") else { return };
    for line in std::fs::read_to_string(path).expect("文のファイル").lines().map(str::trim).filter(|l| !l.is_empty() && !l.starts_with('#')) {
        let start = std::time::Instant::now();
        println!("■ {line}\n  {} [{} ms]", kind(line), start.elapsed().as_millis());
        if !line.trim_start_matches(|c| c != ']').contains('=') && !read(line).0.contains('=') {
            let start = std::time::Instant::now();
            let (o, latex) = answer(line);
            println!("  厳密: {} [{} ms]", if latex.is_empty() { format!("{o:?}") } else { latex }, start.elapsed().as_millis());
        }
    }
}

// ---------------------------------------------------------------- 前からの答えを変えない

/// 値の出る行・パネルの出る行・文は、前のまま
#[test]
fn earlier_answers_stay() {
    yes("@int(x,0,1)(ln x) =-1");
    yes("@int(x,0,∞)(((sin x)/(x))) =((pi)/(2))");
    yes("@sum(n,1,∞) ((1)/(n^(2)))=((pi ^(2))/(6))");
    yes("@lim(x,0) ((1)/(x^(2)))=∞");
    yes("@pvint(x,-1,1)(((1)/(x))) =0");
    no("@int(x,0,1)(sqrt(x)) =((3)/(4))");
    says("@int(x,1,∞)(((1)/(x)))", &["広義積分（積分の端の極限）"]);
    says("@sum(n,1,∞) ((1)/(n))", &["級数（部分和の極限）"]);
    says("@lim(x,0) ((1)/(x))", &["極限"]);
    missing("@lim(x,0) ((1)/(x))", "左からは −∞、右からは +∞ に近づきます");
    missing("@lim(x,0) ((1)/(x^(2)))", "+∞ に発散します");
}

// ---------------------------------------------------------------- 片側ずつ

#[test]
fn one_side_at_a_time() {
    missing("@int(x,1,∞)(((1)/(x)))", "+∞ に発散します");
    missing("@int(x,-∞,-1)(((1)/(x)))", "−∞ に発散します");
    missing("@int(x,0,∞)(cos x)", "振動");
    missing("@int(x,0,∞)(x sin (3x))", "振動");
    missing("@int(x,-∞,∞)(x)", "∞ − ∞");
    missing("@int(x,-∞,∞)(x^(3))", "∞ − ∞");
    missing("@int(x,-1,1)(((1)/(x)))", "∞ − ∞");
    missing("@int(x,0,3)(((1)/((x-2)^(2))))", "+∞ に発散します");
    missing("@int(x,0,3)(-((1)/((x-2)^(2))))", "−∞ に発散します");
    // 区間の中の特異点だけの行（前は誤り）
    says("@int(x,-1,1)(((1)/(x)))", &["∞ − ∞", "主値（PV）なら 0"]);
    says("@int(x,0,3)(((1)/(x-1)))", &["∞ − ∞", "主値（PV）なら ln 2"]);
    says("@int(x,-1,1)(((1)/(x^(2))))", &["値: +∞ に発散"]);
    says("@int(x,-∞,∞)(x)", &["主値（PV）なら 0"]);
}

/// 書き方の誤り・値の定義の外は、状態の答えにしない
#[test]
fn other_errors_stay() {
    for row in ["@lim(x,∞,1) x=∞", "@int(x,-2,-1)(ln x)=∞", "@sum(n,0,∞) ((1)/(n))=∞", "@int(x,0,1)(((g(x))/(x)))=∞"] {
        let k = kind(row);
        assert!(k.starts_with("誤り"), "{row}: {k}");
    }
}

/// 真の行の下の厳密値の欄で「存在しません」と言わない
#[test]
fn a_true_row_is_not_called_missing() {
    for row in ["@int(x,1,∞)(((1)/(x))) =∞", "@lim(x,0) ((1)/(x^(2)))=∞", "@int(x,-∞,∞)(x)=0"] {
        assert!(matches!(answer(row).0, Outcome::NotFound(_)), "{row}: {:?}", answer(row).0);
    }
}

/// 符号の入れ替わる級数（値が式で書けなくても、収束・振動は言える）
#[test]
fn alternating_series() {
    no("@sum(n,1,∞) (((-1)^(n))/(sqrt(n)))=∞");
    // 値の無い項（k = 5）のある級数は、+∞ と言わない
    assert!(kind("@sum(k,1,∞) ((1)/(k-5))=∞").starts_with("誤り"));
    yes("@sum(k,6,∞) ((1)/(k-5))=∞");
    missing("@sum(n,1,∞) (((-1)^(n) n)/(n+1))", "振動");
    missing("@sum(n,1,∞) (((-2)^(n))/(n))", "振動");
    yes("@pvint(x,0,∞)(((1)/(x^(2)-1)))=0");
    no("@pvint(x,0,∞)(((1)/(x^(2)-1)))=1");
}

/// 入れ子の数値が、遅い発散に有限の数を付けていた行
#[test]
fn nested_divergence_has_no_number() {
    says("@sum(n,1,∞) @int(x,0,∞)(e^(-nx))", &["値: +∞"]);
    says("@int(x,0,1)(@int(y,0,x)(((1)/(x^(2)))))", &["値: +∞"]);
    says("@sum(n,1,∞) @int(x,0,∞)(e^(-nx))=5", &["成り立たない（偽）", "左 +∞"]);
    yes("@sum(n,1,∞) @int(x,0,∞)(e^(-nx))=∞");
    // 収束するものは、今までどおり値
    assert!(!kind("@int(x,0,1)(@int(y,0,1)(((1)/(x+y))))").contains("値: "));
    yes("@int(x,0,1)(@int(y,0,1)(((1)/(x+y))))=2ln 2");
    yes("@sum(n,1,∞) @int(x,0,∞)(x e^(-nx))=((pi^(2))/(6))");
    no("@sum(n,1,∞) @int(x,0,∞)(x e^(-nx))=∞");
}

/// ±∞ との等号
#[test]
fn equal_to_infinity() {
    for row in [
        "@int(x,1,∞)(((1)/(x))) =∞",
        "@int(u,2,∞)(((1)/(u ln u)))=∞",
        "@int(x,-1,1)(((1)/(x^(2)))) =∞",
        "@int(x,0,3)(-((1)/((x-2)^(2))))=-∞",
        "@int(x,-∞,-1)(((1)/(x)))=-∞",
        "@int(x,-∞,∞)(x^(2))=∞",
        "@int(x,1,∞)(((e^(x))/(x)))=∞",
        "@int(x,1,∞)(((1)/(x))) + @int(x,0,1)(x) = ∞",
        "@int(x,1,∞)(((1)/(x))) = @int(x,0,1)(((1)/(x)))",
        "@sum(n,1,∞) ((1)/(n))=∞",
        "@sum(k,1,∞) ((1)/(sqrt(k)))=∞",
        "@int(x,1,∞)(((1)/(x))) > 5",
    ] {
        yes(row);
    }
    for row in [
        "@int(x,1,∞)(((1)/(x))) =-∞",
        "@int(x,1,∞)(((1)/(x))) =5",
        "@int(u,2,∞)(((1)/(u (ln u)^(2))))=∞",
        "@int(x,0,3)(-((1)/((x-2)^(2))))=∞",
        "@int(x,-1,1)(((1)/(x^(2)))) =-2",
        "@int(x,1,∞)(((e^(-x))/(x)))=∞",
        "@int(x,1,∞)(((1)/(x^(2)))) = ∞",
        "@int(x,-1,1)(((1)/(x))) =0",
        "@int(x,-1,1)(((1)/(x))) =∞",
        "@sum(n,1,∞) ((1)/(n))=-((1)/(12))",
        "@sum(n,0,∞) 2^(n)=-1",
        "@int(x,1,∞)(((1)/(x))) < 5",
    ] {
        no(row);
    }
}

/// $\infty-\infty$ と振動は、何とも等しくない（消し合わせて真と言わない）
#[test]
fn nothing_cancels() {
    for (row, word) in [
        ("@int(x,-∞,∞)(x) =0", "主値（PV）なら 0"),
        ("@lebint(ℝ; {dx}; x)(x) =0", "主値（PV）なら 0"),
        ("@int(x,-∞,∞)(x) =∞", "∞ − ∞"),
        ("@int(x,0,∞)(((1)/(x)))-@int(x,0,∞)(((1)/(x))) =0", "∞ − ∞"),
        ("@int(x,1,∞)(((1)/(x)))-@sum(n,1,∞)((1)/(n)) = 0", "∞ − ∞"),
        ("@int(x,0,∞)(cos x) =0", "振動"),
        ("@int(x,0,∞)(sin (2x))=((1)/(2))", "振動"),
        ("@sum(n,1,∞) (-1)^(n)=-((1)/(2))", "振動"),
        ("@lim(x,∞) sin x=0", "振動"),
        ("@lim(n,∞) (-1)^(n)=1", "振動"),
        ("@lim(x,0) ((1)/(x))=∞", "左右で違う"),
        ("@lim(x,0) ((abs(x))/(x))=1", "左右で違う"),
    ] {
        says(row, &["成り立たない（偽）", word]);
    }
    // 主値・収束する形なら真
    for row in [
        "@pvint(x,-∞,∞)(x)=0",
        "@pvint(x,-1,1)(((1)/(x)))=0",
        "@pvint(t,0,3)(((1)/(t-1)))=ln 2",
        "@int(x,-∞,∞)(x e^(-x^(2)))=0",
        "@int(x,0,∞)(e^(-x)cos x)=((1)/(2))",
        "@sum(n,1,∞) (((-1)^(n))/(n))=-ln 2",
    ] {
        yes(row);
    }
}

// ---------------------------------------------------------------- 文字の条件

#[test]
fn conditions_on_a_letter() {
    says("[s=2]@int(x,1,∞)(x^(-s))", &["s > 1 のとき 1/(s − 1)", "s ≤ 1 のとき +∞"]);
    says("[a=1]@int(x,0,1)(x^(a))", &["a > −1 のとき 1/(a + 1)", "a ≤ −1 のとき +∞"]);
    says("[k=1]@int(x,0,∞)(e^(-kx))", &["k > 0 のとき 1/k", "k ≤ 0 のとき +∞"]);
    says("[r=0.5]@sum(n,0,∞) r^(n)", &["r ≥ 1 のとき +∞", "−1 < r < 1 のとき", "r ≤ −1 のとき 振動"]);
    says("[r=0.5]@lim(n,∞) r^(n)", &["r > 1 のとき +∞", "r = 1 のとき 1", "−1 < r < 1 のとき 0", "r ≤ −1 のとき 振動"]);
    // 境目が 2 つ（項が 0 に近づくか・絶対値の和が収束するか）あっても、状態の同じ所はまとめる
    says("[s=1]@sum(n,1,∞) (((-1)^(n))/(n^(s)))", &["s > 0 のとき", "s ≤ 0 のとき 振動"]);
    // 文字が 2 つなら、それぞれについて（もう 1 つは今の値で）
    says("[a=1,k=2]@int(x,0,∞)(x^(a) e^(-kx))", &["a > −1 のとき", "k > 0 のとき 1/k^2"]);
    says("@int(x,0,∞)(((1)/(x^(p))))", &["p がいくつでも +∞"]);
    // スライダーの値で切り替わる
    for row in ["[s=2]@int(x,1,∞)(x^(-s))=((1)/(s-1))", "[s=0.5]@int(x,1,∞)(x^(-s))=∞", "[s=1]@int(x,1,∞)(x^(-s))=∞", "[r=-1]@lim(n,∞) r^(2n)=1"] {
        yes(row);
    }
    for row in ["[s=0.5]@int(x,1,∞)(x^(-s))=((1)/(s-1))", "[s=2]@int(x,1,∞)(x^(-s))=∞", "[s=1]@int(x,1,∞)(x^(-s))=0", "[r=-1]@sum(n,0,∞) r^(n)=((1)/(2))"] {
        no(row);
    }
    // 文字がまだスライダーでない行は、足すボタンの文のまま、条件つきの答えを添える
    says("@int(x,1,∞)(x^(-s))", &["変数 's' はここでは使えません", "s > 1 のとき 1/(s − 1)"]);
}

// ---------------------------------------------------------------- 有限部分

#[test]
fn finite_parts() {
    for row in [
        "@fpint(x,0,2)(x^(-3/2))=-sqrt(2)",
        "@fpint(x,-1,1)(((1)/(x^(2))))=-2",
        "@fpint(x,0,2)(((1)/(x)))=ln 2",
        "@fpint(u,1,∞)(u)=-((1)/(2))",
        "@fpint(x,0,1)(x)=((1)/(2))",
        "@fpint(x,-1,2)(((1)/(x)))=@pvint(x,-1,2)(((1)/(x)))",
        "[a=3]@fpint(x,0,1)(x^(-a))=((1)/(1-a))",
    ] {
        yes(row);
    }
    for row in [
        "@fpint(x,0,2)(x^(-3/2))=sqrt(2)",
        "@int(x,0,2)(x^(-3/2))=-sqrt(2)",
        "@fpint(x,-1,1)(((1)/(x^(2))))=0",
        "@fpint(x,0,2)(((1)/(x)))=0",
        "@fpint(u,1,∞)(u)=∞",
        "@fpint(x,0,1)(x)=0",
        "[a=3]@fpint(x,0,1)(x^(-a))=((1)/(a-1))",
    ] {
        no(row);
    }
    // 定義のまま: 発散する分を引いた極限と同じ（短い書き方と定義の対。D8）
    yes("@lim(h,0,1)(@int(x,h,2)(x^(-3/2))-((2)/(sqrt(h))))=@fpint(x,0,2)(x^(-3/2))");
    yes("@lim(h,0,1)(@int(x,h,2)(((1)/(x)))+ln h)=@fpint(x,0,2)(((1)/(x)))");
    yes("@lim(h,0,1)(@int(x,-1,-h)(((1)/(x)))+@int(x,h,2)(((1)/(x))))=@pvint(x,-1,2)(((1)/(x)))");
    // べきでも対数でもない大きくなり方には、有限部分が無い
    says("@fpint(x,0,∞)(e^(x))", &["誤り", "有限部分"]);
}

// ---------------------------------------------------------------- 順番の入れ替え（D4）

#[test]
fn swapping_the_order() {
    for row in [
        "@lim(n,∞) @int(x,0,1)(x^(n)) = @int(x,0,1)(@lim(n,∞) x^(n))",
        "@lim(n,∞) @int(x,0,1)(nx^(n)) =1",
        "@lim(m,∞) @int(x,0,∞)(m^(2) x e^(-mx)) =1",
        "@lim(n,∞) @int(x,0,1)(((nx)/(1+n x))) = @int(x,0,1)(@lim(n,∞) ((nx)/(1+n x)))",
        "@int(x,0,1)(@lim(n,∞) nx^(n)) =0",
        "@sum(n,1,∞) @int(x,0,1)(((x^(n))/(n))) = @int(x,0,1)(@sum(n,1,∞) ((x^(n))/(n)))",
        "@sum(n,0,∞) @int(x,0,1)(x^(n)) = @int(x,0,1)(@sum(n,0,∞) x^(n))",
        "@int(x,0,1)(@int(y,0,x)(xy)) = @int(y,0,1)(@int(x,y,1)(xy))",
        "@int(x,0,1)(@int(y,0,1)(((x-y)/((x+y)^(3))))) =((1)/(2))",
        "[a=2]@diff(a) @int(x,0,1)(e^(ax))=@int(x,0,1)(@diff(a) e^(ax))",
    ] {
        yes(row);
    }
    for row in [
        "@lim(n,∞) @int(x,0,1)(nx^(n)) = @int(x,0,1)(@lim(n,∞) nx^(n))",
        "@lim(n,∞) @int(x,0,∞)(n^(2) x e^(-nx)) = @int(x,0,∞)(@lim(n,∞) n^(2) x e^(-nx))",
        "@lim(n,∞) @int(x,0,1)(x^(n)) = 1",
        "@lim(m,∞) @int(x,0,∞)(m^(2) x e^(-mx)) =0",
        "@lim(n,∞) @int(x,0,1)(((nx)/(1+n x))) = 0",
        "@int(x,0,1)(@lim(n,∞) nx^(n)) =1",
        "@sum(n,1,∞) @int(x,0,1)(((x^(n))/(n))) = 2",
        "@int(x,0,1)(@int(y,0,1)(((x-y)/((x+y)^(3))))) = @int(y,0,1)(@int(x,0,1)(((x-y)/((x+y)^(3)))))",
        "@int(y,0,1)(@int(x,0,1)(((x-y)/((x+y)^(3))))) =((1)/(2))",
        "@int(x,0,1)(@int(y,0,1)(((x^(2)-y^(2))/((x^(2)+y^(2))^(2))))) = @int(y,0,1)(@int(x,0,1)(((x^(2)-y^(2))/((x^(2)+y^(2))^(2)))))",
    ] {
        no(row);
    }
}

/// 内側の積分の特異点が、外側の変数の値によって区間に入るとき、文字のまま開いた式で「真」「偽」と言わない
#[test]
fn inner_poles_that_move_in() {
    for row in ["@int(x,0,10)(@int(y,0,1)(((1)/((y-x)^(2))))) =-((11)/(90))", "@lim(n,∞) @int(x,0,1)(((1)/((x-((10)/(n)))^(2)))) =5"] {
        let k = kind(row);
        assert!(!k.contains("成り立つ（真）"), "{row}: {k}");
    }
    // 入らないときは、今までどおり
    yes("@int(x,2,3)(@int(y,0,1)(((1)/((y-x)^(2))))) =ln((4)/(3))");
    no("@int(x,2,3)(@int(y,0,1)(((1)/((y-x)^(2))))) =ln((3)/(4))");
}

// ---------------------------------------------------------------- 端が動く積分の微分

#[test]
fn moving_ends() {
    // ∫_t^{2t} x² dx = 7t³/3 の微分は 7t²（端の項 2·4t² − t²）
    for row in [
        "[t=1]@diff(t) @int(x,t,2t)(x^(2))=7",
        "[t=2]@diff(t) @int(x,t,2t)(x^(2))=28",
        "[c=2]@diff(c) @int(x,c,2c)(x^(2))=28",
        "[s=2]@diff(s) @int(x,0,s)(sx)=6",
        "@at(@diff(s) @int(x,0,s)(sx),s,2)=6",
        "[a=1]@diff(a) @int(x,0,1)(a^(2)x)=1",
    ] {
        yes(row);
    }
    // 定義のまま（差分商の極限）でも同じ（D8）
    yes("@lim(h,0)((@int(x,1+h,2+2h)(x^(2))-@int(x,1,2)(x^(2)))/(h))=7");
    yes("[t=1]@lim(h,0)((@int(x,1+h,2+2h)(x^(2))-@int(x,1,2)(x^(2)))/(h))=@diff(t) @int(x,t,2t)(x^(2))");
    for row in [
        "[t=1]@diff(t) @int(x,t,2t)(x^(2))=0",
        "[t=2]@diff(t) @int(x,t,2t)(x^(2))=12",
        "[c=2]@diff(c) @int(x,c,2c)(x^(2))=4",
        "[s=2]@diff(s) @int(x,0,s)(sx)=2",
        "@at(@diff(s) @int(x,0,s)(sx),s,2)=2",
        "[a=1]@diff(a) @int(x,0,1)(a^(2)x)=0",
    ] {
        no(row);
    }
}

// ---------------------------------------------------------------- 厳密な等号

#[test]
fn exact_equalities() {
    for row in [
        "@int(x,0,1)(@int(y,0,1)(((x^(2)-y^(2))/((x^(2)+y^(2))^(2))))) =((pi)/(4))",
        "@lim(a,∞) @int(x,0,a)(((1)/(1+x^(2)))) =((pi)/(2))",
        "@lim(n,∞) @int(x,0,n)((1-((x)/(n)))^(n)) =1",
        "@int(x,0,1)(((1)/(1+x^(3)))) =((ln 2)/(3))+((pi)/(3 sqrt(3)))",
        "@int(x,0,1)(@int(y,0,1)(((1)/(1+x+y)))) =3ln 3-4ln 2",
    ] {
        yes(row);
    }
    for row in [
        "@int(x,0,1)(@int(y,0,1)(((x^(2)-y^(2))/((x^(2)+y^(2))^(2))))) =-((pi)/(4))",
        "@lim(a,∞) @int(x,0,a)(((1)/(1+x^(2)))) =1.5",
        "@lim(n,∞) @int(x,0,n)((1-((x)/(n)))^(n)) =e",
        "@int(x,0,1)(((1)/(1+x^(3)))) =((ln 2)/(3))",
        "@int(x,0,1)(@int(y,0,1)(((1)/(1+x+y)))) =((1)/(2))",
    ] {
        no(row);
    }
}

/// 0 以上の波の掛かった積分は、周期ごとに波の無い積分と比べる（文書 41 の CG9）。部分和の大きさでは決めない
#[test]
fn absolute_waves_up_to_infinity() {
    for f in ["abs( sin x)", "abs( cos 2x)", "((abs( sin x))/(x+1))", "abs(((sin x)/(x)))", "((sin ^(2)x)/(x))", "((abs( sin x))/(sqrt(x)))", "1- cos x", "x abs( cos x)"] {
        yes(&format!("@int(x,1,∞)({f}) =∞"));
        no(&format!("@int(x,1,∞)({f}) =5"));
    }
    yes("@int(x,2,∞)(((abs( sin x))/(x ln x))) =∞");
    yes("@int(x,-∞,∞)(abs( sin x)) =∞");
    yes("@int(x,1,∞)(((- abs( sin x))/(x))) =-∞");
    no("@int(x,1,∞)(((- abs( sin x))/(x))) =∞");
    // 波が無くても収束するもの・符号の変わる波は、発散しない
    for f in ["((abs( sin x))/(x^(2)))", "((sin ^(2)x)/(x^(2)))", "((sin x)/(x))"] {
        no(&format!("@int(x,1,∞)({f}) =∞"));
    }
    missing("@int(x,0,∞)(abs( sin x))", "+∞");
}

/// 指数の減り方なら、1 つの周期から値も決まる: ∫_0^∞ e^(−x)|sin x| dx = (1 + e^(−π))/(2(1 − e^(−π)))
#[test]
fn a_damped_absolute_wave_has_a_value() {
    let f = "@int(x,0,∞)(abs( sin x)e^(-x))";
    yes(&format!("{f} =((1+e^(- pi))/(2(1-e^(- pi))))"));
    no(&format!("{f} =((1+e^(- pi))/(1-e^(- pi)))"));
    // 係数 2 と、後ろの和の括弧（前は 21-e^{-\pi} と読める式を出した）
    let (o, latex) = answer(f);
    assert!(matches!(o, Outcome::Found(_)), "{o:?}");
    assert!(latex.contains(r"\frac{1}{2\left(1-e^{-\pi}\right)}"), "{latex}");
}
