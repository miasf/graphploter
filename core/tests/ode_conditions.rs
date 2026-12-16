//! 常微分方程式の初期条件・境界条件を、同じ行の式から読む（#168。docs/plan-ode-conditions.md）

use graph_core::plot;

const D: [f64; 6] = [-6.0, 6.0, -6.0, 6.0, -6.0, 6.0];

struct Solved {
    kind: String,
    /// 点 (x, y) の列（NaN は線の切れ目）
    points: Vec<[f32; 2]>,
    t0: f64,
    states: String,
}

/// 初期値の欄 `init`（`\n` 区切り）・初期時刻の欄 `start`・スライダー `params`（名前, 値）を付けて解く
fn solve_with(src: &str, init: &str, start: &str, params: &[(&str, f64)], d: [f64; 6]) -> Result<Solved, String> {
    graph_core::definitions("");
    graph_core::ode_init(init);
    graph_core::ode_start(start, false);
    let names: Vec<&str> = params.iter().map(|p| p.0).collect();
    let values: Vec<f64> = params.iter().flat_map(|p| [p.1, 0.0]).collect();
    let Ok(m) = plot(src, &d, 40, 24, "", &[], &names.join(","), &values, "", 3, &[0, 1, 2], &[0.0; 3], &[f64::NAN; 6], "", &[], 16, &[0.0; 10], &[0.0; 5], 0.0, 0, false, true, 1, false, 0) else {
        return Err(format!("{src} が描けない"));
    };
    Ok(Solved {
        kind: m.kind().to_string(),
        points: m.positions().chunks_exact(3).map(|p| [p[0], p[1]]).collect(),
        t0: m.ode_t0(),
        states: m.ode_states(),
    })
}

fn solve(src: &str) -> Solved {
    solve_with(src, "", "", &[], D).unwrap_or_else(|e| panic!("{src}: {e}"))
}

/// 誤りの文（plot の誤りは JsError なので、ネイティブのテストでは中身を読めない。同じ文を返す compile で確かめる）
fn error(src: &str) -> String {
    graph_core::definitions("");
    graph_core::expand::set_ode_init(Vec::new());
    graph_core::expand::set_ode_start_from((String::new(), false));
    match graph_core::equation::compile(src) {
        Ok(_) => panic!("{src} が誤りにならない"),
        Err(e) => e,
    }
}

/// いちばん長い解曲線の、x での y（点の間は線形補間。傾きの場の線分は 2 点なので除く）
fn y_at(points: &[[f32; 2]], x: f32) -> f32 {
    let c = &curves(points)[0];
    c.windows(2)
        .find(|w| (w[0][0] - x) * (w[1][0] - x) <= 0.0 && w[0][0] != w[1][0])
        .map(|w| w[0][1] + (w[1][1] - w[0][1]) * (x - w[0][0]) / (w[1][0] - w[0][0]))
        .unwrap_or_else(|| panic!("x = {x} の点が無い"))
}

/// 線の切れ目（NaN）で分けた点の列（長いものから。傾きの場の線分は 2 点）
fn curves(points: &[[f32; 2]]) -> Vec<Vec<[f32; 2]>> {
    let mut out: Vec<Vec<[f32; 2]>> = points.split(|p| !p[0].is_finite()).map(|c| c.to_vec()).filter(|c| c.len() > 2).collect();
    out.sort_by_key(|c| std::cmp::Reverse(c.len()));
    out
}

/// 段階 1: 同じ行の初期条件 y(0) = 0.5 を初期値にする（今までは「連立の常微分方程式は…」の誤り）
#[test]
fn initial_conditions_in_the_row() {
    // ロジスティック y′ = y(1 − y)、y(0) = 0.5 は y = 1/(1 + e^{−x})
    let s = solve("y'=y(1-y),y(0)=0.5");
    assert_eq!((s.kind.as_str(), s.t0, s.states.as_str()), ("常微分方程式の解曲線と傾きの場", 0.0, "y"));
    let logistic = |x: f32| 1.0 / (1.0 + (-x).exp());
    for x in [-3.0, 0.0, 2.0] {
        assert!((y_at(&s.points, x) - logistic(x)).abs() < 2e-3, "x = {x}: {}", y_at(&s.points, x));
    }
    // \left( \right) の形（変換すると同じ）・空白の命令の後
    assert_eq!(solve("y'=y(1-y), y(0)=0.5").kind, "常微分方程式の解曲線と傾きの場");
    // 行の条件は欄より優先
    let s = solve_with("y'=y(1-y),y(0)=0.5", "0.9", "3", &[], D).unwrap();
    assert_eq!(s.t0, 0.0);
    assert!((y_at(&s.points, 2.0) - logistic(2.0)).abs() < 2e-3);
    // 値のリスト y(0) = {0.2, 0.5, 0.8}（\{ \} は組に変換される）・[ ] のリスト
    assert_eq!(solve("y'=y(1-y),y(0)=(0.2,0.5,0.8)").kind, "常微分方程式の解曲線と傾きの場（3 本）");
    assert_eq!(solve("y'=y(1-y),y(0)=[0.2,0.5,0.8]").kind, "常微分方程式の解曲線と傾きの場（3 本）");
    // 初期時刻 x₀ ≠ 0: y′ = y、y(1) = 2 は y = 2e^{x−1}
    let s = solve("y'=y,y(1)=2");
    assert_eq!(s.t0, 1.0);
    assert!((y_at(&s.points, 0.0) - 2.0 / std::f32::consts::E).abs() < 2e-3);
    assert!((y_at(&s.points, 2.0) - 2.0 * std::f32::consts::E).abs() < 5e-3);
    // d/dx の形・点と値にスライダーの文字
    assert_eq!(solve("@diff(x) y =y,y(1)=2").t0, 1.0);
    let s = solve_with("y'=y,y(a)=b", "", "", &[("a", -1.0), ("b", 3.0)], D).unwrap();
    assert_eq!(s.t0, -1.0);
    assert!((y_at(&s.points, 0.0) - 3.0 * std::f32::consts::E).abs() < 1e-2);
    // 点が π/2 のような式
    assert!((solve("y'=y,y(pi/2)=1").t0 - std::f64::consts::FRAC_PI_2).abs() < 1e-15);
}

/// 2 階の 1 本の形・連立の初期条件
#[test]
fn higher_order_and_system_conditions() {
    // y″ + y = 0、y(0) = 1、y′(0) = 0 は cos x
    let s = solve("y''+y=0,y(0)=1,y'(0)=0");
    assert_eq!((s.kind.as_str(), s.states.as_str()), ("常微分方程式の解曲線", "y,y'"));
    for x in [-2.0f32, 1.0, 3.0] {
        assert!((y_at(&s.points, x) - x.cos()).abs() < 2e-3, "x = {x}: {}", y_at(&s.points, x));
    }
    // y(0) = 0、y′(0) = 1 は sin x（条件の順は問わない）
    let s = solve("y''+y=0,y'(0)=1,y(0)=0");
    assert!((y_at(&s.points, 1.0) - 1f32.sin()).abs() < 2e-3);
    // 条件の無い成分は欄（y′(0) = 2 → 2 sin x）
    let s = solve_with("y''+y=0,y(0)=0", "\n2", "", &[], D).unwrap();
    assert!((y_at(&s.points, 1.0) - 2.0 * 1f32.sin()).abs() < 4e-3);
    // 連立: x′ = −y、y′ = x、x(0) = 0、y(0) = 2 は半径 2 の円
    let s = solve("x'=-y, y'=x, x(0)=0, y(0)=2");
    assert_eq!(s.states, "x,y");
    let pts: Vec<_> = s.points.iter().filter(|p| p[0].is_finite()).collect();
    assert!(!pts.is_empty() && pts.iter().all(|p| (p[0].hypot(p[1]) - 2.0).abs() < 1e-3), "円");
}

/// 書けない条件は誤りの文で知らせる。条件でない掛け算 y(1 − y) は今までどおり
#[test]
fn condition_errors() {
    assert!(error("y''+y=0,y''(0)=1").starts_with("条件 y''(…) は書けません（条件に書けるのは y・y' です）"), "{}", error("y''+y=0,y''(0)=1"));
    assert!(error("y'=y,z(0)=1").contains("z は未知関数ではありません"));
    assert!(error("y'=y,y(0)=1,y(0)=2").contains("2 回書かれています"));
    assert!(error("y'=y,y((1,2))=1").contains("数を 1 つ"));
    // 条件の無い行は今までどおり
    let s = solve("y'=y(1-y)");
    assert_eq!((s.kind.as_str(), s.t0), ("常微分方程式の解曲線と傾きの場", 0.0));
    assert!((y_at(&s.points, 0.0) - 1.0).abs() < 1e-3, "既定の初期値 1");
    // 点が座標を含めば条件ではない（今までどおり連立として読んで誤り）
    assert!(error("y'=y,y(x)=1").contains("連立の常微分方程式は"));
}

/// 段階 2: 条件が 2 つの点にあれば境界値問題。撃ち込み法で解き、解が 1 つ・無数・無しを説明に出す
#[test]
fn boundary_value_problems() {
    // 解は 1 つ: y″ + y = 0、y(0) = 1、y(π/2) = 0 は y = cos x
    let s = solve("y''+y=0,y(0)=1,y(pi/2)=0");
    assert_eq!(s.kind, "常微分方程式の境界値問題の解曲線（線形で、解は 1 つ。撃ち込み法: y′(0) = 0 にすると y(π/2) = 0 に合う）");
    assert_eq!((s.t0, s.states.as_str()), (0.0, ""), "初期値の欄は出さない");
    for x in [-2.0f32, 1.0, 3.0] {
        assert!((y_at(&s.points, x) - x.cos()).abs() < 2e-3, "x = {x}: {}", y_at(&s.points, x));
    }
    // 終点の値を変えると y = cos x + 2 sin x
    let s = solve("y''+y=0,y(0)=1,y(pi/2)=2");
    assert!(s.kind.contains("y′(0) = 2 にすると y(π/2) = 2 に合う"), "{}", s.kind);
    assert!((y_at(&s.points, 1.0) - (1f32.cos() + 2.0 * 1f32.sin())).abs() < 3e-3);
    // 解は無数: y(0) = 0、y(π) = 0 は c sin x。9 本を重ねる
    let s = solve("y''+y=0,y(0)=0,y(pi)=0");
    assert_eq!(s.kind, "常微分方程式の境界値問題の解曲線（9 本）（線形で、y′(0) をどう選んでも y(π) = 0 を満たすので、解は無数にあります。y′(0) = −2, −1.5, …, 2 の 9 本を重ねています）");
    assert_eq!(curves(&s.points).len(), 9);
    // 解は無い: y(0) = 0、y(π) = 1
    let s = solve("y''+y=0,y(0)=0,y(pi)=1");
    assert_eq!(s.kind, "常微分方程式の境界値問題（線形で、y(π) は y′(0) によらず 0 なので、y(π) = 1 にはできません。解はありません）");
    assert!(s.points.is_empty());
    // 始点で決まらないのが値のほう: y″ = y、y′(0) = 0、y(1) = 2 は y = 2 cosh x / cosh 1
    let s = solve("y''=y,y'(0)=0,y(1)=2");
    assert!(s.kind.contains("撃ち込み法: y(0) = 1.2961 にすると y(1) = 2 に合う"), "{}", s.kind);
    assert!((y_at(&s.points, 0.0) - (2.0 / 1f64.cosh()) as f32).abs() < 2e-3);
    // 3 階: 始点は条件の多いほう（y‴ = 0、y(0) = 0、y′(0) = 1、y(2) = 0 は y = x − x²/2）
    let s = solve("y'''=0,y(0)=0,y'(0)=1,y(2)=0");
    assert!(s.kind.contains("y″(0) = −1 にすると y(2) = 0 に合う"), "{}", s.kind);
    // 連立でも同じ（x′ = y、y′ = −x、x(0) = 1、x(π/2) = 0 は x = cos t）
    let s = solve("x'=y, y'=-x, x(0)=1, x(pi/2)=0");
    assert!(s.kind.contains("線形で、解は 1 つ。撃ち込み法: y(0) = 0 にすると x(π/2) = 0 に合う"), "{}", s.kind);
    // 非線形（ブラトゥ問題 y″ = −e^y、y(0) = y(1) = 0）: 解は 2 つ。λ = 4 では見つからない（無いとは言わない）
    let s = solve("y''=-e^(y),y(0)=0,y(1)=0");
    assert!(s.kind.starts_with("常微分方程式の境界値問題の解曲線（2 本）（非線形。撃ち込み法: y′(0) = 0.549"), "{}", s.kind);
    assert!(s.kind.ends_with("で y(1) = 0 に合う。ほかにも解があるかもしれません）"), "{}", s.kind);
    let s = solve("y''=-4e^(y),y(0)=0,y(1)=0");
    assert_eq!(s.kind, "常微分方程式の境界値問題（非線形。撃ち込み法で y′(0) を −100〜100 で探しましたが、y(1) = 0 に合う解は見つかりませんでした。解が無いとは言い切れません）");
    // 解けない形は誤りの文
    assert!(error("y''+y=0,y(0)=1,y'(0)=0,y(1)=0").starts_with("境界値問題は、条件を 2 つ"));
    assert!(error("y'=y,y(0)=1,y(1)=2").starts_with("境界値問題は、条件を 1 つ"));
    assert!(error("y''+y=0,y(0)=1,y(1)=(0,1)").contains("リストは使えません"));
    assert!(error("y'''=0,y(0)=0,y(1)=0,y(2)=0").starts_with("条件の点は 1 つ"));
}

/// 段差の関数（sign・heaviside）を含む右辺は線形とみなさない。撃ち込んだ解が終点の条件に合う
/// （y″ = sign y、y(0) = 0、y(1) = 1 は y = x/2 + x²/2）
#[test]
#[ignore = "#310: 段差の関数を含む右辺を線形とみなし、撃ち込み法が条件に合わない初期値を「解は 1 つ」と返す"]
fn step_functions_are_not_linear() {
    for src in ["y''=sign(y),y(0)=0,y(1)=1", "y''=heaviside(y),y(0)=0,y(1)=1"] {
        let s = solve(src);
        assert!(!s.kind.contains("（線形で"), "{src}: {}", s.kind);
        assert!((y_at(&s.points, 1.0) - 1.0).abs() < 2e-3, "{src}: y(1) = {}", y_at(&s.points, 1.0));
        assert!((y_at(&s.points, 0.5) - 0.375).abs() < 2e-3, "{src}: y(0.5) = {}", y_at(&s.points, 0.5));
    }
}

/// 終点が π に近いだけ（sin 3.1416 ≈ −7.3 × 10^{−6}）なら、解は 1 つ（y = sin x / sin 3.1416・y ≡ 0）
#[test]
#[ignore = "#311: 線形の境界値問題で、終点が π に近いと「解はありません」「解は無数」と断定する"]
fn near_resonance_has_one_solution() {
    for src in ["y''+y=0,y(0)=0,y(3.1416)=1", "y''+y=0,y(0)=0,y(3.1416)=0"] {
        let s = solve(src);
        assert!(s.kind.contains("解は 1 つ"), "{src}: {}", s.kind);
    }
}

/// 線形の境界値問題は、斉次解が 10^{12} を超えるほど育っても解ける（y″ = 100y、y(0) = 0、y(3) = 1 は sinh 10x / sinh 30）
#[test]
#[ignore = "#312: 線形の境界値問題で、斉次解が 10^12 を超えると「撃ち込み法が使えませんでした」になる"]
fn linear_bvp_with_fast_growth() {
    let s = solve("y''=100y,y(0)=0,y(3)=1");
    assert!(s.kind.contains("解は 1 つ"), "{}", s.kind);
    let want = (25f64.sinh() / 30f64.sinh()) as f32;
    assert!((y_at(&s.points, 2.5) - want).abs() < 1e-3, "y(2.5) = {}（正しくは {want}）", y_at(&s.points, 2.5));
    assert!(solve("y''=y,y(0)=0,y(30)=1").kind.contains("解は 1 つ"));
}
