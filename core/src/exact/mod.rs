//! 厳密値の道（計画 `docs/plan-exact-core.md`・`docs/plan-exact-areas.md`）。
//!
//! 今までの近似値の道（展開の段 → 命令列 → f64）とは別に、式の値を厳密に求める。
//! 結果は必ず別の道の値と照らし合わせてから出す（計画の 2.4）。画面では別の Worker で動く（EX5）。
//!
//! - [`num`]: 大きな整数・分数（dashu）と、整数の計算（EX1）
//! - [`term`]: 式の形と自動の正規化、[`convert`]: 展開の前の構文木からの変換（EX2）
//! - [`ball`]: 誤差の幅つきの高い精度の値・0 の判定、[`consts`]: 定数と特殊関数の値（EX3）
//! - [`hiprec`]: 元の問題の高い精度の数値（EX10）、[`pslq`]: 形の推定（EX11）

pub mod algebraic;
pub(crate) mod number_field;
pub(crate) mod radical_field;
pub(crate) mod radical_identity;
pub mod angles;
pub mod assume;
pub mod ball;
pub mod bool_forms;
pub mod bool_notation;
pub mod bool_props;
pub mod boolean;
pub mod canonical;
pub mod cells;
pub mod check;
pub mod circle;
pub(crate) mod closed_surfaces;
pub(crate) mod coefficient;
pub(crate) mod fourier;
pub mod commands;
pub mod complex;
pub mod consts;
pub mod convert;
pub mod definite;
pub(crate) mod cube;
pub(crate) mod dense;
pub mod diff;
pub(crate) mod dirichlet;
pub(crate) mod exp_poly;
pub(crate) mod double_sum;
pub mod eigen;
pub mod expression;
pub(crate) mod extremum;
pub mod figures;
pub mod finite_prod;
pub mod finite_sum;
pub mod fractions;
mod gaussian_roots;
pub mod gruntz;
pub(crate) mod growth_parts;
pub(crate) mod half_angle;
pub mod hiprec;
pub mod identities;
pub mod infinite_prod;
pub mod infinite_sum;
pub mod power_series;
pub mod integrate;
pub mod kinks;
pub mod latex;
mod long_sum;
pub mod limit;
pub(crate) mod limit_methods;
pub(crate) mod partial_sums;
pub(crate) mod mellin;
pub(crate) mod series_methods;
pub mod logic_json;
pub mod matfun;
pub mod matrix;
pub mod mpoly;
pub mod terms;
pub mod multilimit;
pub mod multiple;
pub mod nest;
pub mod num;
pub mod ode;
pub mod ode_linear;
mod orthogonal;
pub mod laplace;
pub mod plain;
pub mod poly;
pub mod pslq;
pub mod rational_int;
pub mod recurrence;
pub(crate) mod path_integral;
mod known_poles;
pub(crate) mod laurent_value;
pub mod residue;
mod reversed_parts;
pub mod riemann;
pub mod roots;
pub mod sequential;
pub(crate) mod separation;
pub mod series;
pub mod simplify;
pub mod solve;
pub mod spans;
pub(crate) mod special_integrals;
pub(crate) mod special_zero;
pub mod taylor;
pub mod term;
mod torus;
pub(crate) mod two_sided;
pub(crate) mod uniform;
pub(crate) mod uniform_gap;
mod unit_series;
pub mod values;
pub mod vanish;
pub(crate) mod winding;
pub(crate) mod zassenhaus;
pub mod zero_test;

use crate::eval::Params;
use std::cell::Cell;
use term::Term;

/// 厳密値の計算を途中でやめる理由
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Stop {
    /// 見つからない（扱えない記法・式が大きすぎる など。理由つき）
    NotFound(String),
    /// 存在しないと示せた（理由つき）
    NotExist(String),
    /// 時間切れ
    TimeUp,
}

thread_local! {
    /// 式の正規化で数える仕事の量（使った量、上限）。上限を超えたら [`exhausted`] が真になり、呼び出し側が時間切れにする
    static WORK: Cell<(u64, u64)> = const { Cell::new((0, u64::MAX)) };
}

thread_local! {
    /// [`without_guess`] の間か
    static NO_GUESS: Cell<bool> = const { Cell::new(false) };
}

/// 見つからなかったときの高い精度の数値（60 桁・100 桁の積分）と形の推定をせずに `f` を動かす。
/// 見つかった（[`Outcome::Found`]）答えだけを使う所のため（桁・推定は、捨てるなら計算しない）
pub(crate) fn without_guess<T>(f: impl FnOnce() -> T) -> T {
    struct Back(bool);
    impl Drop for Back {
        fn drop(&mut self) {
            NO_GUESS.with(|g| g.set(self.0));
        }
    }
    let _back = Back(NO_GUESS.with(|g| g.replace(true)));
    f()
}

/// 正規化の仕事を `n` だけ数える（式の関数は Result を返さないので、超えたら印だけ付ける）
pub(crate) fn spend(n: u64) {
    crate::effort::charge(n);
    WORK.with(|w| {
        let (u, l) = w.get();
        w.set((u.saturating_add(n), l));
    });
    DEADLINE.with(|d| {
        let (at, left, out) = d.get();
        if !at.is_finite() || out {
            return;
        }
        if left > n {
            d.set((at, left - n, false));
        } else {
            d.set((at, CLOCK_EVERY, crate::timing::now_ms() > at));
        }
    });
}

/// 今までに数えた仕事の量
pub(crate) fn spent() -> u64 {
    WORK.with(|w| w.get().0)
}

/// 仕事の量が上限を超えたか（[`with_deadline`] の時刻を過ぎたときも）
pub(crate) fn exhausted() -> bool {
    timed_out()
        || crate::effort::over()
        || WORK.with(|w| {
            let (u, l) = w.get();
            u > l
        })
}

thread_local! {
    /// [`with_deadline`] の (締め切りの時刻 [ms]、次に時計を見るまでの仕事の量、締め切りを過ぎたか)。締め切りが無限なら時計を見ない
    static DEADLINE: Cell<(f64, u64, bool)> = const { Cell::new((f64::INFINITY, 0, false)) };
}

/// 締め切りがあるとき、この量の仕事ごとに時計を見る（関係の判定の式の形で、仕事 1 単位が 3 μs ほどの重い式（項 2000 の Σ）でも 10 ms ほど）
const CLOCK_EVERY: u64 = 4096;

/// [`with_deadline`] の時刻を過ぎたか（仕事の量の上限とは別。仕事の量だけで止める所の答えを変えないため）
pub(crate) fn timed_out() -> bool {
    DEADLINE.with(|d| d.get().2)
}

/// 時刻 `at`（[`crate::timing::now_ms`] の目盛り）を過ぎたら [`exhausted`] を真にして `f` を動かす（BF20。関係の判定の式の形の確かめ
/// [`crate::relation::judge::prove`] を、判定の時間の中に収める）。仕事の量の上限（[`with_work_limit`]）は別に数える。入れ子にしない
pub fn with_deadline<T>(at: f64, f: impl FnOnce() -> T) -> T {
    let before = DEADLINE.with(|d| d.replace((at, CLOCK_EVERY, crate::timing::now_ms() > at)));
    let r = f();
    DEADLINE.with(|d| d.set(before));
    r
}

/// 上限 `limit` で仕事を数えながら `f` を動かす（入れ子にしない）
pub fn with_work_limit<T>(limit: u64, f: impl FnOnce() -> T) -> (T, u64) {
    let before = WORK.with(|w| w.replace((0, limit)));
    let r = f();
    let used = WORK.with(|w| w.replace(before)).0;
    (r, used)
}

/// 既定の仕事の量の上限（計画の D7）。EX5 で測った: ネイティブで 1 秒に約 500 万（数の展開）〜 90 万（大きな分数の和）。
/// WASM はその 1/2〜1/3 なので、500 万でふつうの PC の WASM で約 2 秒
pub const DEFAULT_WORK: u64 = 5_000_000;

/// 変換の結果と、その途中で分かったこと
#[derive(Debug, Clone)]
pub struct Converted {
    pub term: Term,
    pub decimal: bool,
    pub analytic: bool,
    /// 解析の規則は、点の近くの高い精度の値と照らし合わせた多変数の極限だけ
    pub matched: bool,
    pub uses_ln: bool,
    /// 行が不定積分だけなら（中身, 変数）
    pub antiderivative: Option<(Term, String)>,
    /// 不定積分で使った規則の名前（D4）
    pub integral_rules: Vec<&'static str>,
    /// 2^53 を超える整数を整数の関数に渡した（今の道の f64 は相手にならない）
    pub beyond_f64: bool,
    /// 値が跳ぶ関数（⌊x⌋ など）に、ちょうど整数になる引数を渡した（f64 の道では 1 つずれうる）
    pub on_step: bool,
    /// 極限をはさみうちで示した理由の文（[`limit::take_notes`]。文書 8 の LM4）
    pub notes: Vec<String>,
    /// 入れ子の … の厳密値の注（ほかの不動点。[`nest::take_notes`]。文書 19 の EL5）
    pub nest_notes: Vec<String>,
    /// 行列の関数の条件・主値の文（文書 37 の LN4）
    pub matrix_notes: Vec<String>,
    /// 行列の関数を使った
    pub matrix_function: bool,
}

/// 式の文字列を、厳密値の道の式にする（照らし合わせ・書き出しの前の段階）。定義は今入っているもの（`expand::install`）
pub fn convert_source(source: &str, params: &Params) -> (Result<Converted, Stop>, u64) {
    convert_source_with(source, params, DEFAULT_WORK)
}

/// [`convert_source`] の仕事の量の上限を決めた版
pub fn convert_source_with(source: &str, params: &Params, work: u64) -> (Result<Converted, Stop>, u64) {
    let defs = crate::expand::current_defs();
    let names = defs.names();
    let e = match crate::parser::parse_with(source, &names) {
        Ok(e) => e,
        Err(e) => return (Err(Stop::NotFound(format!("式を読めません: {e}"))), 0),
    };

    with_work_limit(work, || {
        // 前の式で残った理由の文を捨てる
        limit::take_notes();
        nest::take_notes();
        let mut c = convert::Converter::new(&defs, params);
        let e = crate::views::coordinate_functions::opened(&e).unwrap_or(e);
        let opened = crate::views::matrix_rows::opened(&e, params);
        let t = c.term(opened.as_ref().unwrap_or(&e))?;
        if exhausted() {
            return Err(Stop::TimeUp);
        }
        let notes = limit::take_notes();
        let nest_notes = nest::take_notes();
        Ok(Converted { term: t, decimal: c.decimal, analytic: c.analytic, matched: c.matched, uses_ln: c.uses_ln, antiderivative: c.antiderivative.take(), integral_rules: std::mem::take(&mut c.integral_rules), beyond_f64: c.beyond_f64, on_step: c.on_step, notes, nest_notes, matrix_notes: std::mem::take(&mut c.matrix_notes), matrix_function: c.matrix_function })
    })
}

/// 展開する前の式の、厳密値の道の項（行列の等式の確かめなど。文書 37 の LN1）。計算できなければ None
pub(crate) fn term_of(e: &crate::parser::Expr, params: &Params) -> Option<Term> {
    let defs = crate::expand::current_defs();
    with_work_limit(DEFAULT_WORK / 5, || {
        let opened = crate::views::matrix_rows::opened(e, params);
        let t = convert::Converter::new(&defs, params).term(opened.as_ref().unwrap_or(e)).ok()?;
        (!exhausted()).then_some(t)
    })
    .0
}

/// [`term_of`] で、`letters` は決めていない実数の文字のまま
pub(crate) fn term_in(e: &crate::parser::Expr, params: &Params, letters: &[String]) -> Option<Term> {
    let defs = crate::expand::current_defs();
    with_work_limit(DEFAULT_WORK / 5, || {
        let t = convert::Converter::new(&defs, params).with_letters(letters, &[], e).ok()?;
        (!exhausted()).then_some(t)
    })
    .0
}

/// [`convert_source`] の式と、入力に小数があったか
pub fn evaluate_term(source: &str, params: &Params) -> Result<(Term, bool), Stop> {
    convert_source(source, params).0.map(|c| (c.term, c.decimal))
}

/// 厳密値の道の結果（計画の 2.3）
#[derive(Debug, Clone)]
pub enum Outcome {
    /// 見つかった（照らし合わせに通った）
    Found(Term),
    /// 推定（EX11）
    Guess(Term),
    /// 見つからない（理由つき）
    NotFound(String),
    /// 照らし合わせで食い違ったので捨てた（理由つき。画面では「見つからない」と同じ）
    Rejected(String),
    /// 存在しないと示せた（理由つき）
    NotExist(String),
}

/// 厳密値の道の答え
#[derive(Debug, Clone)]
pub struct Report {
    pub outcome: Outcome,
    /// 答えの LaTeX（見つかったとき・推定のとき）
    pub latex: String,
    /// 答えの、行として読める LaTeX（定数は `\\operatorname{eulergamma}` など。「行に追加」に使う）
    pub input_latex: String,
    /// 答えのエンジンの文字列
    pub engine: String,
    /// 答えの値を f64 に丸めたもの（実部, 虚部）
    pub approx: Option<(f64, f64)>,
    /// 答えの値の 10 進 50 桁（D9）
    pub digits: Option<String>,
    /// 入力に小数があった（答えも小数で出す）
    pub decimal: bool,
    /// 入力に自然対数 `ln` があった
    pub uses_ln: bool,
    /// 使った規則の名前（将来の途中式のため。D4）
    pub rules: Vec<&'static str>,
    /// 示した理由の文（LaTeX。極限のはさみうち「$\lvert\sin\frac1x\rvert \le 1$ と $x^2 \to 0$ から（はさみうち）」。文書 8 の LM4。
    /// 画面は厳密値の下に 1 行で出す。`ExactResult::notes`）
    pub notes: Vec<String>,
    /// 使った仕事の量
    pub work: u64,
    /// 方程式の行の解（`latex` は `x = …` の形。画面では「=」を前に付けず、「行に追加」も出さない）
    pub equation: bool,
    /// 方程式の行の答えでも「行に追加」を出す（`input_latex` を行にする。常微分方程式の解 $y = C_1e^{x^2}$。文書 8 の OD0・D7）
    pub add_row: bool,
    /// 常微分方程式の行の、描き替えに使う陽の形の特殊解（[`ode::plot_spec`]。無ければ空。文書 8 の OD2）
    pub ode_plot: String,
    /// 命題論理の式の行の真理値表（文書 8 の DM3。画面では「真理値表を開く」）
    pub truth: Option<boolean::Truth>,
    /// 論理式の行の「詳しく」の欄（真理値表と形の一覧。[`logic_json::encode`] の JSON。文書 9 の BL2）
    pub logic: Option<String>,
    /// 答えに添える条件（簡約の約分で消えた分母の条件 `x != 1`。EX9）。`latex` にも「（… のとき）」として入っている
    pub conditions: Vec<assume::Condition>,
}

impl Report {
    pub(crate) fn new(outcome: Outcome) -> Report {
        Report { outcome, latex: String::new(), input_latex: String::new(), engine: String::new(), approx: None, digits: None, decimal: false, uses_ln: false, rules: Vec::new(), notes: Vec::new(), work: 0, equation: false, add_row: false, ode_plot: String::new(), truth: None, logic: None, conditions: Vec::new() }
    }
}

/// 式の文字列の厳密値を求め、照らし合わせてから返す（計画の 2.4）
pub fn evaluate(source: &str, params: &Params) -> Report {
    evaluate_with(source, params, DEFAULT_WORK)
}

/// [`evaluate`] の仕事の量の上限を決めた版
pub fn evaluate_with(source: &str, params: &Params, work_limit: u64) -> Report {
    crate::effort::within(&[&"厳密値", &source, params, &work_limit, &crate::expand::current_defs()], || Ok(evaluate_read(source, params, work_limit))).unwrap_or_else(|e| Report::new(Outcome::NotFound(e)))
}

/// [`evaluate_with`] の、仕事の量の守りの中
fn evaluate_read(source: &str, params: &Params, work_limit: u64) -> Report {
    if let Err(e) = crate::depth::check(source) {
        return Report { outcome: Outcome::NotFound(e), ..evaluate_plain("", params, work_limit) };
    }
    // 決めていない関数の等式 f(2)=2f(1) を、数 f の方程式と読まない
    if source.contains('=') && !source.starts_with('@') && !crate::antiderivatives::valued_letters(source, params).is_empty() {
        return Report { outcome: Outcome::NotFound("関数の式が決まっていないので、値は決まりません".into()), ..evaluate_plain("", params, work_limit) };
    }
    // 大きさが文字の行列（文書 37 の LN2）
    if let Some(rep) = crate::family::report(source) {
        return rep;
    }
    // 計算で決まる集合の等式 ⟪supp f⟫ = [-1, 1] は主張（右辺の定義の行ではない）
    if source.trim_start().starts_with('⟪') && source.contains('⟫') && source.split_once('⟫').is_some_and(|(_, r)| r.trim_start().starts_with('=')) {
        let rep = evaluate_plain("", params, work_limit);
        return Report { outcome: Outcome::NotFound("等式・不等式の真偽は、種類の文に出します".into()), ..rep };
    }
    let rep = evaluate_plain(source, params, work_limit);
    // 1 のべき根の和 Σe^{2πik/n} が有理数になるなら、その数で（検算 qa9）
    if let Some((n, d)) = in_unit_roots(&rep) {
        let plain = evaluate_plain(&if d == 1 { n.to_string() } else { format!("({n})/({d})") }, params, work_limit);
        if matches!(plain.outcome, Outcome::Found(_)) {
            return Report { rules: rep.rules, notes: rep.notes, conditions: rep.conditions, uses_ln: rep.uses_ln, work: rep.work, ..plain };
        }
    }
    // 値の無い式は、どう無いのか（+∞・振動・∞ − ∞）を言う。書いた順の計算で値が出れば、今の道の値と照らし合わせて出す（文書 41 の CG3）
    if !matches!(rep.outcome, Outcome::NotFound(_) | Outcome::NotExist(_)) {
        return rep;
    }
    if matches!(rep.outcome, Outcome::NotExist(_)) && crate::limits_state::row::compares(source, params) {
        return Report { outcome: Outcome::NotFound("等式・不等式の真偽は、種類の文に出します".into()), ..rep };
    }
    if let Some(told) = crate::limits_state::row::complex_end(source, params) {
        return Report { outcome: Outcome::NotExist(told), ..rep };
    }
    match crate::limits_state::row::exact(source, params) {
        Some(Err(why)) => {
            let told = match &rep.outcome {
                // もう向きまで言っている・理由の詳しい文は残す
                Outcome::NotExist(old) if !old.starts_with("発散します") && ["+∞", "−∞", "振動"].iter().any(|w| old.contains(w)) => old.clone(),
                Outcome::NotExist(old) if !old.starts_with("発散します") => format!("{why}。{old}"),
                _ => why,
            };
            Report { outcome: Outcome::NotExist(told), ..rep }
        }
        Some(Ok(t)) if matches!(rep.outcome, Outcome::NotFound(_)) && check::against_f64(&t, source, params) == check::Check::Agree => {
            let t = simplify::simplify(&t, &assume::Assumptions::new(), simplify::Prefer::Any, &Budget::new(simplify_budget(work_limit)));
            let value = ball::value(&t, 180).ok();
            Report {
                latex: latex::to_latex(&t, &latex::Style { decimal: rep.decimal, input: false }),
                input_latex: latex::to_latex(&t, &latex::Style { decimal: rep.decimal, input: true }),
                engine: latex::to_engine(&t),
                approx: value.as_ref().map(ball::Ball::to_f64),
                digits: value.filter(ball::Ball::is_real).map(|b| ball::to_decimal(&b.re, 50)),
                outcome: Outcome::Found(t),
                ..rep
            }
        }
        _ => rep,
    }
}

/// 答えが 1 のべき根の有理数倍の和で、有理数になるなら、その分子と分母
fn in_unit_roots(rep: &Report) -> Option<(i128, i128)> {
    let written = rep.engine.contains('π') && ["(e)^", "e^", "exp", "cos", "sin"].iter().any(|w| rep.engine.contains(w));
    if rep.decimal || rep.equation || !written || !matches!(rep.outcome, Outcome::Found(_)) {
        return None;
    }
    crate::unit_roots::rational(&crate::parser::parse(&rep.engine).ok()?)
}

/// 小数の入った成分に計算の残るベクトル・行列 $(1+\cos 1.57,\ 2)$ の、成分ごとの近い値。計算が残っていなければ None
fn rounded(t: &Term) -> Option<Term> {
    let m = matrix::EMat::of_term(t)?;
    if m.a.iter().all(|x| matches!(x, Term::Num(_))) {
        return None;
    }
    let near = |x: &Term| {
        let (re, im) = ball::value(x, 64).ok()?.to_f64();
        let q = num::rat_of_literal(format!("{:.10}", re).parse::<f64>().ok()? + 0.0)?;
        (im == 0.0 && re.abs() < 1e6).then_some(Term::Num(q))
    };
    let a = m.a.iter().map(near).collect::<Option<Vec<_>>>()?;
    Some(matrix::EMat { rows: m.rows, cols: m.cols, a }.into_term())
}

fn evaluate_plain(source: &str, params: &Params, work_limit: u64) -> Report {
    // 不定積分と、積分定数の残る値
    if let Some(rep) = crate::antiderivatives::report(source) {
        return rep;
    }
    // ベクトルの微分方程式と、その解の値・主張（vector_ode.rs の印）
    if let Some(rep) = crate::vector_ode::report(source) {
        return rep;
    }
    // ベクトルで書いた微分方程式 d/dt (x,y) = B(x,y)
    if let Some((text, _)) = crate::views::matrix_values::flow(source, params) {
        return evaluate_with(&text, params, work_limit);
    }
    // y 以外の名前の未知関数 u と (pu')'（文書 36 の RG2）
    if let Some(o) = crate::ode::prepared(source, params) {
        let mut rep = evaluate_with(&o.text, params, work_limit);
        if o.name != "y" {
            rep.latex = rep.latex.replace("y=", &format!("{}=", o.name));
        }
        return rep;
    }
    // 決めていない文字の固有多項式 χ_A(λ)
    if let Some(rep) = crate::views::matrix_values::report(source, params) {
        return rep;
    }
    // 関数の空間の行
    if let Some(rep) = crate::views::function_spaces::report(source) {
        return rep;
    }
    // 数列・多項式の作用素の行（文書 37 の LN7）
    if let Some(rep) = crate::views::amoebas::report(source) {
        return rep;
    }
    if let Some(rep) = crate::views::operators::report(source) {
        return rep;
    }
    // 式のまま計算した微分の行（文書 41 の CG2）
    if let Some(rep) = crate::derivatives::report(source, params, work_limit) {
        return rep;
    }
    // 空間の行（文書 37 の LN5）。次元だけの行は、数も
    if let Some(s) = crate::space::shown(source) {
        return s.number.map_or_else(
            || Report::new(Outcome::NotFound("答えは式の下に書きました".into())),
            |n| evaluate_with(&n.to_string(), params, work_limit),
        );
    }
    // 縮約の順とテンソルネットワークの行
    if let Some(rep) = crate::views::networks::report(source, params) {
        return rep;
    }
    // 確率積分の行（文書 41 の CG5）
    if let Some(rep) = crate::views::stochastic::report(source, params) {
        return rep;
    }
    // テンソルの階数の行
    if let Some(rep) = crate::tensor_ranks::rows::report(source, params) {
        return rep;
    }
    // 添字つきのテンソルの行
    if let Some(rep) = crate::views::tensors::report(source, params) {
        return rep;
    }
    if let Some(text) = crate::views::symmetry::reworded(source, params) {
        return evaluate_with(&text, params, work_limit);
    }
    // 構造定数で決めた積の行
    if let Some(rep) = crate::views::products::report(source).or_else(|| crate::views::symmetry::report(source, params)) {
        return rep;
    }
    // 外積代数の行（文書 40 の EA1・EA2）
    if let Some(rep) = crate::views::exterior::report(source, params) {
        return rep;
    }
    // 閉じた形式・完全な形式の行（文書 39 の WF8）
    if let Some(rep) = crate::views::closed_forms::report(source, params) {
        return rep;
    }
    // 微分形式の行と、形式の積分・ベクトルの ∧（文書 36 の RG2）
    let opened = match crate::forms::indexed(source, params) {
        Ok(t) => t,
        Err(e) => return Report::new(Outcome::NotFound(e)),
    };
    let source = opened.as_deref().unwrap_or(source);
    if let Some(rep) = crate::views::matrix_forms::report(source, params) {
        return rep;
    }
    if let Some(rep) = crate::views::forms::report(source, params) {
        return rep;
    }
    let integrals = match crate::forms::rewrite_exact(source, params) {
        Ok(t) => t,
        Err(e) => return Report::new(Outcome::NotFound(e)),
    };
    let source = integrals.as_deref().unwrap_or(source);
    // 値としての ∧・∨・⊕・¬（文書 32 の BA1）は、描く道と同じ書き直しをしてから読む
    let opened = crate::value_logic::row(source, params).ok().flatten();
    let source = opened.as_deref().unwrap_or(source);
    let flow = crate::views::matrix_functions::vector_equation(source, params);
    let source = flow.as_deref().unwrap_or(source);
    // 平均・分散 E[X∣X>0]・Var(X) を命令の文に（文書 36 の RG1）
    let means = crate::views::random::exact_row(source, params);
    let source = means.as_deref().unwrap_or(source);
    let powers = crate::set_power::row(source, params);
    let source = powers.as_deref().unwrap_or(source);
    let limits = crate::set_limit::row(source, params);
    let source = limits.as_deref().unwrap_or(source);
    // 2^53 以上の整数の字句を、下の桁を失わない式に
    let split = fractions::long_integers(source);
    let source = split.as_deref().unwrap_or(source);
    if source.contains('∘') && crate::parser::parse_with(source, &crate::expand::names()).is_ok_and(|e| crate::expand::deep_iteration(&e)) {
        return Report::new(Outcome::NotFound(DEEP.into()));
    }
    // 行列の分解の行 (Q,R)=qr(A)（文書 37 の LN6）。左が組なので、方程式の行より先に
    if let Some(rep) = crate::views::decompose::report(source, params, work_limit) {
        return rep;
    }
    if let Some(rep) = sequential::report(source, params, work_limit) {
        return rep;
    }
    if let Some(rep) = bool_notation::report(source, params, work_limit) {
        return rep;
    }
    if let Some(rep) = boolean::report(source, params, work_limit) {
        return rep;
    }
    // 値の定義の行 H = orthocenter(P, Q, R)・S = ∬_D 1 dA は、右辺の値（文書 33 の残りの組 1）
    if let Some(value) = defined_value(source) {
        return evaluate_with(value, params, work_limit);
    }
    if let Some(rep) = recurrence::report(source, params, work_limit) {
        return rep;
    }
    // 端が文字の有限和・有限の積の閉じた形（文書 8 の DM1・文書 19 の EL12）
    if let Some(rep) = finite_sum::report(source, params, work_limit) {
        return rep;
    }
    // 1 階の常微分方程式の行（文書 8 の OD0）。方程式の行より先に（y′ を含む行は方程式の解の道では読めない）
    if let Some(rep) = ode::report(source, params, work_limit) {
        return rep;
    }
    // 2 階以上・連立の常微分方程式の行（文書 8 の OD1）
    if let Some(rep) = ode_linear::report(source, params, work_limit) {
        return rep;
    }
    // ラプラス変換・逆変換の行（文書 8 の OD1）
    if let Some(rep) = laplace::report(source, params, work_limit) {
        return rep;
    }
    if let Some(rep) = solve::equation_report(source, params, work_limit) {
        return rep;
    }
    if let Some(rep) = command_report(source, params, work_limit) {
        return rep;
    }
    // 標準形・係数の体で変わる答え（文書 37 の LN4）
    if let Some(rep) = canonical::report(source, params, work_limit) {
        return rep;
    }
    if let Some(rep) = eigen::report(source, params, work_limit) {
        return rep;
    }
    if let Some(rep) = expression::report(source, params, work_limit) {
        return rep;
    }
    let (r, work) = convert_source_with(source, params, work_limit);
    let c = match r {
        Ok(c) => c,
        Err(Stop::NotFound(s)) => {
            // 有理関数の不定積分で、対数の部分の留数を根号で書けないもの（IG1）: 分母の根の和の形で出す
            if let Some(rep) = rational_int::report(source, params, work_limit) {
                return rep;
            }
            return numeric_fallback(source, params, work_limit, Report { work, ..Report::new(Outcome::NotFound(s)) });
        }
        Err(Stop::NotExist(s)) => return Report { work, ..Report::new(Outcome::NotExist(s)) },
        Err(Stop::TimeUp) => return numeric_fallback(source, params, work_limit, Report { work, ..Report::new(Outcome::NotFound("時間切れ".into())) }),
    };
    let mut rep = Report { decimal: c.decimal, uses_ln: c.uses_ln, work, ..Report::new(Outcome::NotFound(String::new())) };
    if !c.notes.is_empty() {
        rep.rules.push("極限: はさみうち（有界な因子 × 0 に近づく因子）");
        rep.notes = c.notes.clone();
    }
    if !c.nest_notes.is_empty() {
        rep.rules.push("入れ子: ほかの不動点を注に書いた");
        rep.notes.extend(c.nest_notes.iter().cloned());
    }
    rep.notes.extend(c.matrix_notes.iter().cloned());
    let mut t = c.term;
    // 組・リスト（成分が全部数）は成分ごとに照らし合わせる
    let items: Option<Vec<Term>> = match &t {
        Term::Tuple(v) | Term::List(v) | Term::Matrix(_, _, v) if v.iter().all(Term::is_number) => Some(v.clone()),
        // 計算した点の並び（円との交点 2 つなど）。書いた並びそのものは、値を繰り返さない
        Term::List(v) if !source.trim_start().starts_with('[') => figures::flat(v),
        _ => None,
    };
    // 不定積分: 微分して中身に戻ることを、いくつかの点の値で確かめる（計画の 2.4 の 5）
    if let Some((f, x)) = &c.antiderivative {
        // 簡約（EX9）。原始関数の約分の条件は付けない（中身の定義域の話なので）。確かめは簡約した式で微分して戻ること
        let s = simplify::simplify_full(&t, &assume::Assumptions::new(), simplify::Prefer::Any, &Budget::new(simplify_budget(work_limit)));
        rep.work += s.work;
        // 書き出した形が短くなるときだけ使う（根号の中を因数分解した $\sqrt{-(x-1)(x+3)}$ は $\sqrt{3-2x-x^2}$ より長い。IG0）
        let st = latex::Style { decimal: c.decimal, input: false };
        let simplified = integrate::together_logs(&s.term, x);
        // 項の和を 1 本の分数線にまとめた形（$\frac{3-4\cos^2x}{24\cos^8x}$、対数まで分子に入った形）は、短くても採らない
        if s.changed && !(matches!(&t, Term::Add(v) if v.len() >= 2) && single_fraction(&simplified, x))
            && latex::to_latex(&simplified, &st).len() < latex::to_latex(&t, &st).len()
        {
            rep.rules.push("簡約の探索で形を選んだ");
            t = simplified;
        }
        // 中身が有理関数なら、記号でも確かめる（微分した式を根号の係数の有理関数に直し、中身との差がちょうど 0。IG1）
        if let Some((n, d)) = poly::to_rational(f, x) {
            if rational_int::check_symbolic(&t, &[], &n, &d, x) == rational_int::Symbolic::NonZero {
                rep.outcome = Outcome::Rejected("原始関数を微分しても中身に戻りません（記号の確かめ）".into());
                return rep;
            }
        }
        rep.rules.extend(c.integral_rules.iter().copied());
        // 微分して戻ること: まず記号で（IG0 の 7）、示せなければ有理数の点の値で
        let verdict = match zero_test::derivative_is(&t, f, x) {
            zero_test::Verdict::Zero => {
                rep.rules.push("不定積分: 微分して戻ることを記号で確かめた");
                check::Check::Agree
            }
            zero_test::Verdict::NotShown(_) => {
                let v = check::antiderivative(&t, f, x);
                if v == check::Check::Agree {
                    rep.rules.push("不定積分: 微分して戻ることを値で確かめた");
                }
                v
            }
        };
        match verdict {
            check::Check::Agree => {
                let st = latex::Style { decimal: c.decimal, input: false };
                let constant = crate::antiderivatives::constant_latex(f, x);
                let shown = if x == "x" || c.decimal { latex::to_latex(&t, &st) } else { crate::antiderivatives::tex(&t) };
                rep.latex = if t.is_zero() { constant } else { format!("{shown}+{constant}") };
                rep.input_latex = latex::to_latex(&t, &latex::Style { decimal: c.decimal, input: true });
                rep.engine = latex::to_engine(&t);
                rep.outcome = Outcome::Found(t);
            }
            other => {
                rep.outcome = Outcome::Rejected(format!("原始関数を微分しても中身に戻りません（{other:?}）"));
            }
        }
        return rep;
    }
    // e^{tA} の行（文書 37 の LN4）: 成分に t の残る行列のまま出す（t に数を入れた値は [`matfun::exact`] が確かめてある）
    if items.is_none() && c.matrix_function && matches!(t, Term::Matrix(..) | Term::Tuple(_)) {
        rep.latex = latex::to_latex(&t, &latex::Style { decimal: c.decimal, input: false });
        rep.input_latex = latex::to_latex(&t, &latex::Style { decimal: c.decimal, input: true });
        rep.engine = latex::to_engine(&t);
        rep.rules.push("行列・ベクトルの値: 成分ごと（行列の関数は、固有値ごとの射影の和）");
        rep.outcome = Outcome::Found(t);
        return rep;
    }
    if items.is_none() && !t.is_number() {
        rep.outcome = Outcome::NotFound("座標を含む式の厳密値はまだ出しません".into());
        return rep;
    }
    // 実数の式（文書 22 の D11）で、途中の値が実数でないので値が無いのに、答えが実数（√−1 · √−1 = −1）: 値の行と同じく答えを出さない
    // （厳密値の道は複素数で計算するので −1 を出してしまい、「実数の値になりません」と食い違う）。答えが実数でない √−4 = 2i・ln(−1) = πi は、
    // 値が実数にならない理由として今どおり出す。i を書いた式・⚙ の +0i の式は今のまま
    let real_answer = || ball::value(&t, 64).is_ok_and(|b| {
        let (re, im) = b.to_f64();
        im.abs() <= 1e-12 * re.abs().max(1.0)
    });
    if items.is_none() && real_answer() && crate::equation::constant_not_real(source, params) {
        rep.outcome = Outcome::NotFound("実数の値になりません（実数の式で、途中の値が実数でない）".into());
        return rep;
    }
    let tol = if c.analytic || c.matched { check::F64_TOLERANCE } else { check::F64_TOLERANCE_ARITHMETIC };
    // 照らし合わせの相手（計画の 2.4 の 2）: 元の積分・∞ までの和・極限を、規則を使わずに高い精度の数値で計算した値（EX10）が
    // あればそれ（基準 10^{−30}）、無ければ今の f64 の道（基準 10^{−8}）。数値の道の無い記法（微分など）を含む式は f64 の道
    let hi = if c.analytic && !c.beyond_f64 && items.is_none() {
        let budget = Budget::new(hiprec_budget(work_limit));
        let v = hiprec::evaluate(source, params, hiprec::DIGITS, &budget);
        rep.work += budget.used();
        v
    } else {
        None
    };
    let verdict = if c.beyond_f64 {
        // 2^53 を超える整数を mod・gcd などに渡すと、今の道の f64 は下の桁を失った数の余りを出す（mod(3^40, 7) で 6。本当は 4）。
        // 大きな整数の計算は四則と整数の関数だけなら、相手なしで採る（規則の誤りが入る余地がないため。解析の規則を使ったら捨てる）
        check::Check::NoPartner("2^53 を超える整数を整数の関数に渡すので、f64 の道とは比べられません".into())
    } else if let Some(h) = &hi {
        rep.rules.push("元の問題の高い精度の数値と 10^{-30} まで照らし合わせた");
        check::against_hiprec(&t, h)
    } else {
        check::with_tolerance(tol, || match &items {
            Some(v) => check::items_against_f64(v, source, params),
            None => check::against_f64(&t, source, params),
        })
    };
    // 四則と整数の関数だけの式で、f64 が桁落ちしている（2^{100} + 1 − 2^{100} は f64 で 0）: 厳密の値が f64 の丸めの幅の中なら、
    // 食い違いではなく、相手の桁が足りないだけ
    let verdict = match verdict {
        check::Check::Disagree { exact, .. } if !c.analytic && items.is_none() && exact.1 == 0.0 && crate::value::within_rounding(source, params, exact.0) => {
            check::Check::NoPartner("f64 では桁が足りません".into())
        }
        v => v,
    };
    // 分数だけで直接計算できる式なら、f64 でなくその値と比べる（桁落ちする有限和・有理数の行列）
    let verdict = match verdict {
        check::Check::Disagree { exact, other } if !c.analytic && !c.matched => match check::against_fractions(&t, source, params) {
            Some(true) => {
                rep.rules.push("分数の直接の計算と照らし合わせた");
                check::Check::Agree
            }
            Some(false) => check::Check::Disagree { exact, other },
            // 引数がちょうど整数に当たる ⌊log₁₀ 1000⌋: f64 は 1 つ下の整数になりうるので、相手にならない
            None if c.on_step => check::Check::NoPartner("f64 では、引数が整数のどちら側か決まりません".into()),
            None => check::Check::Disagree { exact, other },
        },
        v => v,
    };
    match verdict {
        check::Check::Agree => {}
        check::Check::Disagree { exact, other } => {
            rep.rules.push("照らし合わせで食い違った");
            rep.outcome = Outcome::Rejected(format!("照らし合わせで食い違いました（厳密値の道 {exact:?}、今の道 {other:?}）"));
            return rep;
        }
        check::Check::NoPartner(e) => {
            if c.analytic {
                rep.outcome = Outcome::NotFound(format!("照らし合わせの相手がありません（{e}）"));
                // 高い精度の数値はもう試して出なかった（だから f64 の相手を使った）ので、推定はしない
                return rep;
            }
            rep.rules.push(if c.matched { "点の近くの高い精度の値と照らし合わせた" } else { "四則と整数の関数だけなので、相手なしで採った" });
        }
        check::Check::NoValue(e) => {
            rep.outcome = Outcome::NotFound(format!("値を確かめられません（{e}）"));
            return rep;
        }
    }
    if items.is_none() {
        // 簡約（EX9）: 数の答えは対数をまとめる・2 倍角を減らすなど。値が同じことは simplify の中で高い精度で確かめる
        let s = simplify::simplify_full(&t, &assume::Assumptions::new(), simplify::Prefer::Any, &Budget::new(simplify_budget(work_limit)));
        rep.work += s.work;
        if s.changed {
            rep.rules.push("簡約の探索で形を選んだ");
            t = s.term;
        }
    }
    if items.is_some() {
        let st = latex::Style { decimal: c.decimal, input: false };
        rep.latex = latex::to_latex(&t, &st);
        if let Some(near) = rounded(&t).filter(|_| c.decimal) {
            rep.latex.push_str(&format!("\\approx {}", latex::to_latex(&near, &st)));
        }
        rep.input_latex = latex::to_latex(&t, &latex::Style { decimal: c.decimal, input: true });
        rep.engine = latex::to_engine(&t);
        rep.outcome = Outcome::Found(t);
        return rep;
    }
    if let Some(c) = missed_identity(&t) {
        // 関数が残った答えが、高い精度で簡単な数（有理数・有理数 × π）に一致する: 恒等式の見落とし。
        // 入力を書き直しただけの答えは出さず、その簡単な数を「推定」として出す（EX11 の小さな版）
        rep.rules.push("関数が残った答えが簡単な数に 300 ビットで一致した（推定）");
        rep.approx = ball::value(&c, 64).ok().map(|b| b.to_f64());
        rep.latex = latex::to_latex(&c, &latex::Style { decimal: rep.decimal, input: false });
        rep.input_latex = latex::to_latex(&c, &latex::Style { decimal: false, input: true });
        rep.engine = latex::to_engine(&c);
        rep.outcome = Outcome::Guess(c);
        return rep;
    }
    if let Ok(b) = ball::value(&t, 64) {
        rep.approx = Some(b.to_f64());
    }
    if let Ok(b) = ball::value(&t, 180) {
        let re = ball::to_decimal(&b.re, 50);
        rep.digits = Some(if b.is_real() { re } else { format!("{re} + ({}) i", ball::to_decimal(&b.im, 50)) });
    }
    rep.latex = latex::to_latex(&t, &latex::Style { decimal: c.decimal, input: false });
    rep.input_latex = latex::to_latex(&t, &latex::Style { decimal: c.decimal, input: true });
    rep.engine = latex::to_engine(&t);
    rep.outcome = Outcome::Found(t);
    rep
}

/// 行が、引数の無い定義 `名前 = 式` なら、右辺の文。関数・集合・数列の定義は None
fn defined_value(source: &str) -> Option<&str> {
    let (left, right) = source.split_once('=')?;
    let name = match crate::parser::parse_with(left, &[]).ok()? {
        crate::parser::Expr::Var(name) => name,
        _ => return None,
    };
    let defs = crate::expand::current_defs();
    let same = matches!(defs.get(&name), Some(crate::expand::Def::Value(_)));
    (same && crate::parser::parse_with(right, &defs.names()).is_ok()).then(|| right.trim())
}

/// 照らし合わせの高い精度の数値（EX10）に使ってよい仕事の量: 1 問の予算の 40%（計画の EX10 の「1 問 1 秒以内」）
pub fn hiprec_budget(work_limit: u64) -> u64 {
    work_limit / 10 * 4
}

/// 厳密値が見つからなかった問題の 60 桁の数値（50 桁の表示 D9）に使ってよい仕事の量: 1 問の予算の 40%（照らし合わせと同じ）。
/// 推定（EX11）の 100 桁の数値は、その残り
pub fn guess_budget(work_limit: u64) -> u64 {
    work_limit / 10 * 4
}

/// 高い精度の値の 10 進（信用できる桁まで、多くて 50 桁。D9）
fn hi_digits(v: &hiprec::HiValue) -> String {
    let d = (v.digits as usize).min(50);
    let re = ball::to_decimal(&v.re, d);
    if v.im.repr().significand().is_zero() || ball::mag_of(&v.im).lt(&v.err) {
        re
    } else {
        format!("{re} + ({}) i", ball::to_decimal(&v.im, d))
    }
}

/// くり返しの合成が深すぎるときの理由
const DEEP: &str = "合成の回数が多いので、分数の桁が大きくなりすぎて厳密には計算できません";

/// 厳密値が見つからなかったとき（`rep` は見つからない）: 元の問題を高い精度の数値で計算し（EX10）、近似値と 50 桁（D9）を付ける。
/// 100 桁の値が出れば、形を推定する（EX11。受け入れの基準は [`pslq`]）。数値の道の無い問題（積分・∞ までの和・極限を含まない）はそのまま
fn numeric_fallback(source: &str, params: &Params, work_limit: u64, mut rep: Report) -> Report {
    if NO_GUESS.with(Cell::get) || !matches!(rep.outcome, Outcome::NotFound(_)) {
        return rep;
    }
    // まず 60 桁（発散・振動する問題はここで値なしになり、100 桁は計算しない）
    let budget = Budget::new(guess_budget(work_limit).min(work_limit.saturating_sub(rep.work)));
    let v = hiprec::evaluate(source, params, hiprec::DIGITS, &budget);
    rep.work += budget.used();
    let Some(v) = v else { return rep };
    // 今の道の値と食い違う・今の道が振動や左右の違いを見つけた値は、推定も桁も出さない（どちらかが誤り。どちらかは決められない）
    if !check::fallback_agrees(v.to_f64(), source, params) {
        rep.rules.push("高い精度の数値が、今の道の値と食い違ったので出さなかった");
        return rep;
    }
    rep.approx = Some(v.to_f64());
    rep.digits = Some(hi_digits(&v));
    rep.rules.push("元の問題の高い精度の数値を出した");
    // 推定には 100 桁の値が要る（計画の EX11 の 4）
    // 1 問の予算の残りを全部使ってよい（重い中身の積分 ∫ arctan(x)/x は 100 桁に 700 万ほど要り、予算の中では推定できない）
    let budget = Budget::new(work_limit.saturating_sub(rep.work));
    let w = hiprec::evaluate_again(source, params, pslq::HI_DIGITS, &budget);
    // 60 桁の値と合うものだけ
    let same = |w: &hiprec::HiValue| {
        let ball = |h: &hiprec::HiValue| ball::Ball::new(h.re.clone(), h.im.clone(), ball::Mag::ZERO, 256);
        ball::add(&ball(w), &ball::neg(&ball(&v))).mag().lt(&w.err.add(v.err).scale(4.0).add(ball::Mag::pow2(-90)))
    };
    let w = w.ok().filter(same);
    let g = w.and_then(|w| pslq::guess(&w, pslq::Area::of_source(source), &budget).map(|g| (g, w)));
    rep.work += budget.used();
    let Some((g, w)) = g else { return rep };
    rep.rules.push("元の問題の 100 桁の値から形を推定した（PSLQ）");
    rep.rules.push(g.how);
    rep.approx = Some(w.to_f64());
    rep.digits = Some(hi_digits(&w));
    rep.latex = latex::to_latex(&g.term, &latex::Style { decimal: rep.decimal, input: false });
    rep.input_latex = latex::to_latex(&g.term, &latex::Style { decimal: false, input: true });
    rep.engine = latex::to_engine(&g.term);
    rep.outcome = Outcome::Guess(g.term);
    rep
}

/// 簡約（EX9）に使ってよい仕事の量: 1 問の予算の 30%（計画の EX9 の完了の条件）
pub fn simplify_budget(work_limit: u64) -> u64 {
    work_limit / 10 * 3
}

/// 1 本の分数線の形（係数 × x を含む和 × x を含む式の負のべき）か
fn single_fraction(t: &Term, x: &str) -> bool {
    let (_, s) = term::split_coeff(t);
    let Term::Mul(v) = &s else { return false };
    let dep = |u: &Term| integrate::has(u, x);
    v.iter().any(|f| matches!(f, Term::Add(_)) && dep(f))
        && v.iter().any(|f| matches!(f, Term::Pow(b, e) if dep(b) && e.as_rat().is_some_and(|q| num::sign(q) < 0)))
}

/// 式に関数の呼び出しが残っているか
fn has_call(t: &Term) -> bool {
    match t {
        Term::Fn(..) => true,
        Term::Add(v) | Term::Mul(v) | Term::Tuple(v) | Term::List(v) | Term::Matrix(_, _, v) => v.iter().any(has_call),
        Term::Pow(a, b) => has_call(a) || has_call(b),
        _ => false,
    }
}

/// x に近い分数 p/q（q ≤ 1000。連分数の近似分数）
fn small_fraction(x: f64) -> Option<num::Rat> {
    if !x.is_finite() || x.abs() > 1e6 {
        return None;
    }
    let (mut h0, mut h1, mut k0, mut k1) = (0i64, 1i64, 1i64, 0i64);
    let mut y = x;
    for _ in 0..40 {
        let a = y.floor();
        let (h2, k2) = (a as i64 * h1 + h0, a as i64 * k1 + k0);
        if k2 > 1000 {
            return None;
        }
        (h0, h1, k0, k1) = (h1, h2, k1, k2);
        if (x - h1 as f64 / k1 as f64).abs() <= 1e-12 * x.abs().max(1.0) {
            return Some(num::Rat::from_parts(num::Int::from(h1), num::Nat::from(k1 as u64)));
        }
        let f = y - a;
        if f.abs() < 1e-15 {
            return None;
        }
        y = 1.0 / f;
    }
    None
}

/// 関数の呼び出しが残った数の答え t が、有理数か「有理数 × π」に（実部・虚部それぞれ）300 ビットで一致すれば、その数
fn missed_identity(t: &Term) -> Option<Term> {
    if !t.is_number() || !has_call(t) {
        return None;
    }
    let (re, im) = ball::value(t, 64).ok()?.to_f64();
    let part = |x: f64| -> Option<Term> {
        if x == 0.0 {
            return Some(Term::zero());
        }
        if let Some(q) = small_fraction(x) {
            return Some(Term::Num(q));
        }
        small_fraction(x / std::f64::consts::PI).map(|q| term::mul(vec![Term::Num(q), Term::Atom(term::Atom::Pi)]))
    };
    let c = term::add(vec![part(re)?, term::mul(vec![part(im)?, Term::Atom(term::Atom::I)])]);
    let d = term::add(vec![t.clone(), term::neg(c.clone())]);
    let b = ball::value(&d, 420).ok()?;
    (b.contains_zero() && b.mag().add(b.rad).log2() < -300.0).then_some(c)
}

/// 行がまるごと命令 `@factor(…)`・`@expand(…)`・`@apart(…)` なら、その答え（文書 8 の SC2）。命令の行でなければ None
fn command_report(source: &str, params: &Params, work_limit: u64) -> Option<Report> {
    let defs = crate::expand::current_defs();
    let names = defs.names();
    let e = crate::parser::parse_with(source, &names).ok()?;
    let crate::parser::Expr::Op { op, args } = &e else { return None };
    if !commands::COMMANDS.contains(&op.as_str()) || args.len() != 1 {
        return None;
    }
    let (r, work) = with_work_limit(work_limit, || -> Result<(commands::Shaped, bool, Term, assume::Assumptions), Stop> {
        let mut c = convert::Converter::new(&defs, params);
        let t = c.term(&args[0])?;
        let shaped = commands::run(op, &t, c.decimal, &Budget::new(work_limit))?;
        Ok((shaped, c.decimal, t, c.assume))
    });
    let (shaped, decimal, inner, assumptions) = match r {
        Ok(v) => v,
        Err(Stop::NotFound(s)) => return Some(Report { work, ..Report::new(Outcome::NotFound(s)) }),
        Err(Stop::NotExist(s)) => return Some(Report { work, ..Report::new(Outcome::NotExist(s)) }),
        Err(Stop::TimeUp) => return Some(Report { work, ..Report::new(Outcome::NotFound("時間切れ".into())) }),
    };
    let mut rep = Report { decimal, work, ..Report::new(Outcome::NotFound(String::new())) };
    // 照らし合わせ: 答えのエンジンの文字列を読み直した式が、中身と同じ値（文字の式は、性質に合う 4 組の有理数の点で。EX8）
    let back = match convert_source(&shaped.engine, params).0 {
        Ok(b) => b.term,
        Err(_) => {
            rep.outcome = Outcome::Rejected("答えの式を読み直せません".into());
            return Some(rep);
        }
    };
    let diff = term::add(vec![back, term::neg(inner.clone())]);
    let mut vars = Vec::new();
    solve::collect_syms(&diff, &mut vars);
    let same = if vars.is_empty() {
        ball::is_zero(&diff, &mut rep.rules) == Some(true)
    } else {
        assume::sample_points(&vars, &assumptions, 4).iter().all(|point| {
            let mut t = diff.clone();
            for (v, value) in point {
                t = diff::subst(&t, v, value);
            }
            ball::is_zero(&t, &mut Vec::new()) == Some(true)
        })
    };
    if !same {
        rep.outcome = Outcome::Rejected("命令の答えが中身と同じ値になりません".into());
        return Some(rep);
    }
    if inner.is_number() {
        if let Ok(b) = ball::value(&inner, 64) {
            rep.approx = Some(b.to_f64());
        }
    }
    rep.latex = shaped.latex;
    rep.input_latex = shaped.input_latex;
    rep.engine = shaped.engine;
    rep.rules.push("命令で形を変え、読み直して中身と同じ値か確かめた");
    rep.outcome = Outcome::Found(shaped.value);
    Some(rep)
}

/// 時間切れ（仕事の量が予算を超えた）。同じ入力なら同じ所で止まる（計画の 2.5）
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TimeUp;

/// 仕事の量の予算。大きな整数の掛け算・規則の適用などで [`Budget::charge`] を呼んで数える
#[derive(Debug)]
pub struct Budget {
    limit: u64,
    used: Cell<u64>,
}

impl Budget {
    pub fn new(limit: u64) -> Self {
        Budget { limit, used: Cell::new(0) }
    }

    /// 予算の上限なし（テスト用）
    pub fn unlimited() -> Self {
        Budget::new(u64::MAX)
    }

    /// 仕事を `n` だけ数える。上限を超えたら [`TimeUp`]
    pub fn charge(&self, n: u64) -> Result<(), TimeUp> {
        let u = self.used.get().saturating_add(n);
        self.used.set(u);
        if u > self.limit {
            return Err(TimeUp);
        }
        // 予算に収まらずにやめた仕事は、していないので数えない
        crate::effort::charge(n);
        if crate::effort::over() { Err(TimeUp) } else { Ok(()) }
    }

    pub fn used(&self) -> u64 {
        self.used.get()
    }

    /// 残りの量
    pub fn remaining(&self) -> u64 {
        self.limit.saturating_sub(self.used.get())
    }
}
